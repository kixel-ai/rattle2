//! `snek release plan`: every publishable crate's next version, and why.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use anyhow::{Context, Result, bail, ensure};
use semver::Version;
use serde::{Deserialize, Serialize};

use crate::api::{self, Checks, Finding, Source};
use crate::archive;
use crate::detect::{Changes, Commit, Repo, vcs};
use crate::external::{self, Bump};
use crate::git;
use crate::grouping::{self, Flow};
use crate::index::{self, Index};
use crate::rattle;
use crate::scope::Scope;
use crate::solve::{self, Input, Level};
use crate::workspace::{Ceiling, Crate, PathDependency, Workspace};

/// The release plan, as `plan --json` prints it.
#[derive(Debug, Serialize, Deserialize)]
pub struct Plan {
    pub crates: Vec<CratePlan>,
    pub units: Vec<ReleaseUnit>,
    pub blocked: Vec<BlockedCrate>,
    /// Crates the registry lacks entirely, whose first upload needs a token because Trusted
    /// Publishing can be configured only for an existing crate. A crate with only prereleases
    /// published is `new` but already exists.
    #[serde(skip)]
    pub bootstrap: Vec<String>,
    #[serde(skip)]
    pub entries: BTreeMap<String, Vec<index::Entry>>,
}

/// A plan that nothing held to its ceilings. It can be shown, and nothing can edit or publish by it.
#[derive(Debug)]
pub struct RawPlan(Plan);

/// A plan within its ceilings, which only [`RawPlan::enforce`] makes. `bump` and `publish` take no other.
#[derive(Debug)]
pub struct CheckedPlan(Plan);

impl std::ops::Deref for CheckedPlan {
    type Target = Plan;

    fn deref(&self) -> &Plan {
        &self.0
    }
}

impl RawPlan {
    /// The plan, only to print.
    pub fn unchecked_for_plan_display(&self) -> &Plan {
        &self.0
    }

    /// Narrow the plan to its one unblocked release unit with this slug, whose crates alone then count.
    pub fn unit(self, slug: &str) -> Result<RawPlan> {
        let mut plan = self.0;
        let Some(selected) = plan.units.iter().position(|unit| unit.slug == slug) else {
            let ready: Vec<_> = plan.units.iter().map(|u| u.slug.as_str()).collect();
            bail!("no unblocked release unit named {slug:?}; available units: {ready:?}");
        };
        let selected = plan.units.swap_remove(selected);
        plan.crates.clone_from(&selected.crates);
        plan.bootstrap
            .retain(|name| selected.crates.iter().any(|c| &c.name == name));
        plan.units = vec![selected];
        plan.blocked.clear();
        Ok(RawPlan(plan))
    }

    /// Hold every crate to its `[release.policy]` ceiling, when `policy` is set, and to `max`.
    pub fn enforce(self, policy: bool, max: Option<Ceiling>) -> Result<CheckedPlan> {
        self.0.check(policy, max)?;
        Ok(CheckedPlan(self.0))
    }
}

/// A batch that can release independently.
#[derive(Debug, Serialize, Deserialize)]
pub struct ReleaseUnit {
    pub slug: String,
    pub flow: Flow,
    pub auto_merge: bool,
    pub crates: Vec<CratePlan>,
    pub commits: Vec<Commit>,
    pub additions: Vec<Finding>,
    pub breaks: Vec<Finding>,
}

/// A crate held back until its upstream release units publish.
#[derive(Debug, Serialize, Deserialize)]
pub struct BlockedCrate {
    pub name: String,
    pub blocked_by: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CratePlan {
    pub name: String,
    pub group: Option<String>,
    /// The latest non-yanked stable version on crates.io, if any.
    pub published: Option<String>,
    /// The manifest's version.
    pub current: String,
    pub next: String,
    pub kind: Kind,
    /// `next` is SemVer-incompatible with `published`.
    pub breaking: bool,
    /// How far the release moves the API: `fix`, `additive` (a compatible addition, a patch on
    /// `0.x`), or `breaking`. A first release is `additive`, and an unchanged crate `none`.
    pub level: Level,
    pub reasons: Vec<String>,
    /// Packaged code files changed since `published`, relative to the crate.
    pub changed_files: Vec<String>,
    /// Published manifest fields changed since `published`.
    pub manifest_changes: Vec<String>,
    /// Workspace requirements that reject the dependency's next version, for the bumper to raise.
    pub requirement_updates: Vec<RequirementUpdate>,
    /// A workspace dependency left this crate's requirement, so its public API needs a semver re-check.
    pub recheck: bool,
    /// Its library API was checked against the published one, as a changed library or a
    /// dependent of a breaking one.
    pub api_checked: bool,
    /// Show the per-set findings alongside the compact version table.
    #[serde(skip)]
    feature_matrix: bool,
    /// Each way `next` breaks callers of `published`, from the API checks and the check command.
    pub breaks: Vec<Finding>,
    /// Each compatible addition `next` makes to `published`'s API, from the same sources.
    pub additions: Vec<Finding>,
    /// Informational API notes, including skipped baselines and unexported changes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
    /// Commits touching the crate since `published`, newest first.
    pub commits: Vec<Commit>,
    /// The `[release.policy]` ceiling on it.
    #[serde(skip)]
    pub policy: Option<Ceiling>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RequirementUpdate {
    pub dependency: String,
    pub req: String,
    pub version: String,
}

/// Which part of the version moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    None,
    Patch,
    Minor,
    Major,
    /// Never published: no bump is required beyond the workspace's version constraints.
    New,
}

impl std::fmt::Display for Kind {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(match self {
            Kind::None => "none",
            Kind::Patch => "patch",
            Kind::Minor => "minor",
            Kind::Major => "major",
            Kind::New => "new",
        })
    }
}

fn kind(published: Option<&Version>, next: &Version) -> Kind {
    match published {
        None => Kind::New,
        Some(p) if p.major != next.major => Kind::Major,
        Some(p) if p.minor != next.minor => Kind::Minor,
        Some(p) if p != next => Kind::Patch,
        Some(_) => Kind::None,
    }
}

/// A crate's published entries, and its changes since the latest.
type Found = (Vec<index::Entry>, Changes);

/// Plan the workspace at `manifest` against `index`.
#[derive(Clone, Default)]
pub(crate) struct PlanOptions {
    pub(crate) all_checks: bool,
    pub(crate) policy: bool,
    pub(crate) max: Option<Ceiling>,
    pub(crate) allow_missing_tags: BTreeSet<(String, Version)>,
}

#[derive(Debug)]
pub struct CeilingViolation(pub String);

impl std::fmt::Display for CeilingViolation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for CeilingViolation {}

/// Plan with the command's fail-fast controls.
#[allow(clippy::too_many_arguments)]
pub fn with_options(
    manifest: Option<&Path>,
    index: &Index,
    scope: &Scope,
    checks: Checks,
    all_checks: bool,
    policy: bool,
    max: Option<Ceiling>,
    allow_missing_tags: BTreeSet<(String, Version)>,
) -> Result<RawPlan> {
    plan_workspace_options(
        &Workspace::load(manifest)?,
        index,
        None,
        scope,
        checks,
        PlanOptions {
            all_checks,
            policy,
            max,
            allow_missing_tags,
        },
    )
}

/// Plan the workspace at `manifest` as promoting `rev` would leave it: a trial merge of `rev`
/// into `HEAD`, checked out in a scratch worktree, so the history scan sees `rev`'s commits.
/// The merge itself is no commit a release could cite, so no crate lists it.
/// A [`Scope::Changed`] compares that merge too.
pub fn candidate(
    manifest: Option<&Path>,
    index: &Index,
    rev: &str,
    scope: &Scope,
    checks: Checks,
    options: PlanOptions,
) -> Result<RawPlan> {
    let here = Workspace::load(manifest)?;
    let root = git::toplevel(&here.root)?;
    let relative = crate::workspace::strip_prefix(&here.root, &root)
        .context("the workspace is outside its repository")?;
    let scope = scope.pinned(&root)?;
    let merge = git::trial_merge(&root, "HEAD", rev)?;
    let checkout = git::Checkout::worktree(&root, &merge)?;
    let mut workspace = Workspace::load(Some(&checkout.dir().join(relative).join("Cargo.toml")))?;
    // The worktree builds and caches into the workspace's own target directory, warm.
    workspace.target_dir = here.target_dir.clone();
    let mut plan =
        plan_workspace_options(&workspace, index, Some(&merge), &scope, checks, options)?;
    for krate in &mut plan.0.crates {
        // The branch being promoted into sets the ceilings, not the promotion's own policy.
        krate.policy = here.ceiling(&krate.name);
    }
    Ok(plan)
}

/// Plan against the same workspace snapshot that the bumper will edit.
pub(crate) fn plan_workspace_options(
    workspace: &Workspace,
    index: &Index,
    trial: Option<&str>,
    scope: &Scope,
    checks: Checks,
    options: PlanOptions,
) -> Result<RawPlan> {
    let toplevel = std::process::Command::new("git")
        .arg("-C")
        .arg(&workspace.root)
        .args(["rev-parse", "--show-toplevel"])
        .output()?;
    if !toplevel.status.success() {
        bail!("{} is not in a git repository", workspace.root.display());
    }
    let git_root = crate::workspace::canonicalize(String::from_utf8(toplevel.stdout)?.trim())?;
    let selection = scope.select(workspace, &git_root)?;
    let mut published_entries = workspace.validate(index)?;
    // Only these are read. Of one that isn't planned, only its published versions count.
    let crates: Vec<_> = workspace
        .releasable()
        .filter(|c| selection.needed.contains(&c.name))
        .collect();
    let planned: Vec<bool> = crates
        .iter()
        .map(|c| selection.planned.contains(&c.name))
        .collect();
    let planned_crates: Vec<&Crate> = crates
        .iter()
        .zip(&planned)
        .filter_map(|(krate, planned)| (*planned).then_some(*krate))
        .collect();
    // Before anything is compared, as the generated Rust ships too: a crate changes with its translator. `snek` refuses stale MIR
    // here. The guard deletes what it wrote, so a plan never dirties the caller's checkout.
    let materialized = rattle::materialize(workspace, &planned_crates)?;
    let repo = Repo {
        root: &git_root,
        workspace: &workspace.root,
    };

    // Each crate's index lookup is independent, so they run at once.
    let entries: Vec<Vec<index::Entry>> = std::thread::scope(|scope| {
        let handles: Vec<_> = crates
            .iter()
            .map(|krate| {
                scope.spawn(move || {
                    index
                        .versions(&krate.name)
                        .with_context(|| format!("looking up {} in the index", krate.name))
                })
            })
            .collect();
        handles.into_iter().map(crate::join).collect::<Result<_>>()
    })?;
    let mut published: Vec<(String, index::Entry)> = crates
        .iter()
        .zip(&entries)
        .filter_map(|(krate, entries)| Some((krate.name.clone(), index::latest(entries)?.clone())))
        .collect();
    // The scratch workspace patches published path dependencies back in by name.
    // Parked dependencies can supply an archive, but never a solver input.
    let mut parked = BTreeMap::new();
    for (krate, entries) in crates.iter().zip(&entries) {
        if published_entries.is_empty() || index::latest(entries).is_none() {
            continue;
        }
        for dep in workspace.stage_edges(krate)? {
            if let Some(entries) = published_entries.get(&dep.package)
                && let Some(entry) = index::matching(entries, &dep.req, &dep.features)
            {
                parked.insert(dep.package, entry.clone());
            }
        }
    }
    published.extend(parked);
    let baselines = archive::load(
        index,
        &workspace.root,
        &crate::workspace::release_cache()?.join("crates"),
        &published,
    )?;

    // The git reads every crate's comparison shares, made once for them all.
    let compared: Vec<(&Crate, &Version)> = crates
        .iter()
        .zip(&entries)
        .zip(&planned)
        .filter(|((krate, _), planned)| **planned && baselines.crates.contains_key(&krate.name))
        .filter_map(|((krate, entries), _)| Some((*krate, &index::latest(entries)?.vers)))
        .collect();
    let history = repo.history(&compared)?;
    let allow_missing_tags = &options.allow_missing_tags;

    // Each crate's comparison is independent too.
    let found: Vec<Result<Found>> = std::thread::scope(|scope| {
        let handles: Vec<_> = crates
            .iter()
            .zip(entries)
            .zip(&planned)
            .map(|((krate, entries), planned)| {
                let (repo, baselines, history) = (&repo, &baselines, &history);
                scope.spawn(move || -> Result<_> {
                    let (Some(latest), Some(baseline)) =
                        (index::latest(&entries), baselines.crates.get(&krate.name))
                    else {
                        return Ok((entries, Changes::default()));
                    };
                    if !planned {
                        return Ok((entries, Changes::default()));
                    }
                    let nested: Vec<&Path> = workspace
                        .crates
                        .iter()
                        .filter(|c| {
                            c.dir != krate.dir
                                && crate::workspace::strip_prefix(&c.dir, &krate.dir).is_some()
                        })
                        .map(|c| c.dir.as_path())
                        .collect();
                    let changes = repo
                        .changes(
                            history,
                            krate,
                            &nested,
                            &latest.vers,
                            baseline,
                            allow_missing_tags.contains(&(krate.name.clone(), latest.vers.clone())),
                        )
                        .with_context(|| format!("detecting changes in {}", krate.name))?;
                    Ok((entries, changes))
                })
            })
            .collect();
        handles.into_iter().map(crate::join).collect()
    });

    let mut inputs = Vec::new();
    let mut details = Vec::new();
    let normal = crates
        .iter()
        .map(|c| workspace.edges(c))
        .collect::<Result<Vec<_>>>()?;
    let dev = crates
        .iter()
        .map(|c| workspace.dev_edges(c))
        .collect::<Result<Vec<_>>>()?;
    let ahead = ahead(&crates, &planned, &published, &normal, &dev)?;
    for (i, ((krate, found), deps)) in crates.iter().zip(found).zip(&normal).enumerate() {
        let (entries, changes) = found?;
        let published = index::latest(&entries).map(|e| e.vers.clone());
        if let Some(p) = &published
            && krate.version < *p
        {
            bail!(
                "{} is at {} in its manifest, behind {p} on crates.io",
                krate.name,
                krate.version
            );
        }
        // One outside the plan stays at the version that a planned crate gets of it, whatever its manifest, its own
        // dependencies, or those it shares a version with say.
        let is_planned = planned[i];
        let (current, deps) = match &published {
            Some(p) if !is_planned && !ahead[i] => (p.clone(), &[][..]),
            _ => (krate.version.clone(), deps.as_slice()),
        };
        inputs.push(Input {
            name: krate.name.clone(),
            current,
            published: published.clone(),
            inherits_version: is_planned && krate.inherits_version,
            group: workspace
                .group_of(&krate.name)
                .filter(|_| is_planned)
                .map(str::to_string),
            artifact: is_planned && krate.artifact,
            deps: deps
                .iter()
                .map(|d| (d.package.clone(), d.req.clone()))
                .collect(),
            changed: changes.changed(),
            breaking: changes.breaking(),
            floors: Vec::new(),
            exposes: Vec::new(),
        });
        details.push((entries, changes));
    }

    let mut breaks: Vec<Vec<Finding>> = vec![Vec::new(); inputs.len()];
    let mut additions: Vec<Vec<Finding>> = vec![Vec::new(); inputs.len()];
    let external = |message| Finding {
        source: Source::External,
        id: None,
        message,
        items: Vec::new(),
    };
    let mut released = BTreeMap::new();
    for (name, entry) in &published {
        if let Some(baseline) = baselines.crates.get(name) {
            let place = vcs(&baseline.dir)?.and_then(|it| it.path_in_vcs);
            released.insert(
                name.clone(),
                rattle::Released {
                    version: entry.vers.clone(),
                    path_in_vcs: place,
                },
            );
        }
    }
    let rattle_reports = rattle::check(
        workspace,
        &planned_crates,
        &released,
        &options.allow_missing_tags,
        &materialized,
    )
    .context("checking Rattle interfaces")?;
    let mut notes: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut rattle_breaking = vec![false; inputs.len()];
    for (name, report) in rattle_reports {
        notes.insert(name.clone(), report.notes);
        let Some(i) = inputs.iter().position(|input| input.name == name) else {
            continue;
        };
        for finding in report.breaks {
            rattle_breaking[i] = true;
            inputs[i]
                .floors
                .push((Level::Breaking, "Rattle interface compatibility".into()));
            breaks[i].push(finding);
        }
        for finding in report.additions {
            inputs[i]
                .floors
                .push((Level::Additive, "Rattle interface added".into()));
            additions[i].push(finding);
        }
    }
    if !options.all_checks && rattle_breaking.iter().any(|it| *it) {
        let outputs = solve::solve(&inputs);
        for (i, breaking) in rattle_breaking.iter().enumerate() {
            if !breaking {
                continue;
            }
            let ceiling = [
                options
                    .policy
                    .then_some(workspace.ceiling(&inputs[i].name))
                    .flatten(),
                options.max,
            ]
            .into_iter()
            .flatten()
            .min();
            if let Some(ceiling) =
                ceiling.filter(|ceiling| outputs[i].level > Level::from(*ceiling))
            {
                return Err(anyhow::Error::new(CeilingViolation(format!(
                    "{} {} -> {} is {}, above its {ceiling} ceiling: Rattle interface compatibility",
                    inputs[i].name,
                    inputs[i]
                        .published
                        .as_ref()
                        .map_or_else(|| "-".to_owned(), ToString::to_string),
                    outputs[i].next,
                    outputs[i].level,
                ))));
            }
        }
    }
    if let Some(command) = &workspace.config.check {
        for (package, finding) in external::run(command, &workspace.root, &workspace.target_dir)? {
            ensure!(
                !workspace.excluded(&package),
                "the check command names {package}, which is excluded by release = false"
            );
            ensure!(
                workspace
                    .get(&package)
                    .is_some_and(|c| workspace.is_releasable(c)),
                "the check command names {package}, which is not a published workspace crate"
            );
            let Some(i) = inputs
                .iter()
                .zip(&planned)
                .position(|(input, planned)| *planned && input.name == package)
            else {
                continue;
            };
            let (level, bump) = match finding.bump {
                Bump::None => continue,
                Bump::Patch => (Level::Fix, "patch"),
                Bump::Minor => (Level::Additive, "minor"),
                Bump::Major => (Level::Breaking, "major"),
            };
            inputs[i].floors.push((level, format!("check: {bump}")));
            breaks[i].extend(finding.breaks.into_iter().map(external));
            additions[i].extend(finding.additions.into_iter().map(external));
        }
    }

    // A crate on a nightly other than its release's, as a `rustc_private` crate after a nightly
    // bump, may have a baseline that no longer builds.
    let nightly = repo.nightly()?;
    let nightly_moved: Vec<bool> = crates
        .iter()
        .zip(&inputs)
        .zip(&planned)
        .map(
            |((krate, input), planned)| match (&nightly, &input.published) {
                (Some(nightly), Some(published))
                    if *planned
                        && baselines.crates.contains_key(&krate.name)
                        && !options
                            .allow_missing_tags
                            .contains(&(krate.name.clone(), published.clone())) =>
                {
                    repo.nightly_moved(nightly, &history, &krate.name, published)
                }
                _ => Ok(false),
            },
        )
        .collect::<Result<_>>()?;

    // Check each changed library's API, then each library depending on one that breaks, until
    // no break reaches a crate not yet checked. A crate already releasing as `breaking` on a
    // nightly other than its release's skips them: they cannot raise its level, and its
    // published archive may not build on the new toolchain.
    let deps = solve::closure(&inputs);
    let included: BTreeSet<&str> = crates.iter().map(|c| c.name.as_str()).collect();
    let mut checked = vec![false; inputs.len()];
    let mut no_baseline = BTreeSet::new();
    let mut exposures = vec![Vec::new(); inputs.len()];
    let has_api =
        |krate: &crate::workspace::Crate| krate.targets.iter().any(|t| api::has_api(&t.kind));
    // A library dropped since its release breaks every caller; one added breaks none, and adds API.
    for (i, krate) in crates.iter().enumerate().filter(|(i, _)| planned[*i]) {
        let Some(base) = baselines.crates.get(&krate.name) else {
            continue;
        };
        for (set, name) in &details[i].1.removed_features {
            // The implicit all-public check already reports a public feature removal.
            if workspace.feature_sets(&krate.name).is_none() && !crate::rustdoc::private(name) {
                continue;
            }
            inputs[i]
                .floors
                .push((Level::Breaking, "feature compatibility".into()));
            breaks[i].push(Finding {
                source: Source::Feature,
                id: None,
                message: format!("features {set:?}: feature `{name}` removed"),
                items: Vec::new(),
            });
        }
        // A package without a library still has features `cargo install --features` selects;
        // a library's are checked with its API.
        if !has_api(&base.krate) && !has_api(krate) {
            let report = api::feature_report(workspace, &base.krate, krate);
            if !report.breaks.is_empty() {
                inputs[i]
                    .floors
                    .push((Level::Breaking, "feature compatibility".into()));
            }
            if !report.additions.is_empty() {
                inputs[i]
                    .floors
                    .push((Level::Additive, "feature added".into()));
            }
            breaks[i].extend(report.breaks);
            additions[i].extend(report.additions);
        }
        let (level, why, found, list) = match (has_api(&base.krate), has_api(krate)) {
            (true, false) => (Level::Breaking, "library removed", "removed", &mut breaks),
            (false, true) => (Level::Additive, "library added", "added", &mut additions),
            _ => continue,
        };
        inputs[i].floors.push((level, why.into()));
        list[i].push(Finding {
            source: Source::Library,
            id: None,
            message: format!("the library target was {found}"),
            items: Vec::new(),
        });
    }
    let mut outputs = loop {
        let outputs = solve::solve(&inputs);
        let breaking: Vec<bool> = inputs
            .iter()
            .zip(&outputs)
            .map(|(input, output)| {
                input
                    .published
                    .as_ref()
                    .is_some_and(|p| solve::incompatible(p, &output.next))
            })
            .collect();
        let todo: Vec<usize> = (0..inputs.len())
            .filter(|&i| {
                planned[i]
                    && !checked[i]
                    && !(nightly_moved[i] && outputs[i].level == Level::Breaking)
                    && baselines
                        .crates
                        .get(&crates[i].name)
                        .is_some_and(|b| has_api(&b.krate))
                    && has_api(crates[i])
                    && (details[i].1.changed()
                        || outputs[i].recheck
                        || deps[i].iter().any(|&j| breaking[j]))
            })
            .collect();
        if todo.is_empty() {
            break outputs;
        }
        let selected: Vec<_> = todo.iter().map(|&i| crates[i]).collect();
        let mut reports = api::check(workspace, &baselines, &included, &selected, checks)?;
        for i in todo {
            checked[i] = true;
            let report = reports
                .remove(&crates[i].name)
                .context("every checked crate reports")?;
            if report.no_baseline {
                no_baseline.insert(crates[i].name.as_str());
                notes.entry(crates[i].name.clone()).or_default().push(
                    "all configured feature sets are new, so no published Rust API could be compared".into()
                );
            }
            for found in &report.breaks {
                let why = match found.source {
                    Source::CargoSemverChecks => {
                        format!("API: {}", found.id.as_deref().unwrap_or_default())
                    }
                    Source::Feature => "feature compatibility".into(),
                    Source::PublicDependency => "public dependency moved".into(),
                    Source::RattleInterface => "Rattle interface compatibility".into(),
                    Source::External | Source::Library | Source::Rustdoc => {
                        unreachable!("the API checks report no {:?} break", found.source)
                    }
                };
                inputs[i].floors.push((Level::Breaking, why));
            }
            for found in &report.additions {
                let why = match found.source {
                    Source::CargoSemverChecks => {
                        format!("API: {}", found.id.as_deref().unwrap_or_default())
                    }
                    Source::Rustdoc => "API added".into(),
                    Source::Feature => "feature added".into(),
                    Source::RattleInterface => "Rattle interface added".into(),
                    Source::PublicDependency | Source::External | Source::Library => {
                        unreachable!("the API checks report no {:?} addition", found.source)
                    }
                };
                inputs[i].floors.push((Level::Additive, why));
            }
            breaks[i].extend(report.breaks);
            additions[i].extend(report.additions);
            for (dep, req, _) in &report.exposes {
                let constraint = (dep.clone(), req.clone());
                if !inputs[i].exposes.contains(&constraint) {
                    inputs[i].exposes.push(constraint);
                }
            }
            exposures[i] = report.exposes;
        }
    };
    if !published_entries.is_empty()
        && let Some((_, output)) = inputs
            .iter()
            .zip(&outputs)
            .find(|(input, output)| input.inherits_version && input.current != output.next)
    {
        workspace.validate_inherited(&output.next, &published_entries)?;
    }
    for (i, output) in outputs.iter_mut().enumerate() {
        if nightly_moved[i] && !checked[i] && output.level == Level::Breaking && has_api(crates[i])
        {
            output
                .reasons
                .push("API checks skipped: nightly changed since release".into());
        }
    }
    for (exposed, crate_breaks) in exposures.iter().zip(&mut breaks) {
        for (dep, req, label) in exposed {
            let next = inputs
                .iter()
                .zip(&outputs)
                .find(|(i, _)| &i.name == dep)
                .map(|(_, output)| &output.next)
                .with_context(|| format!("the plan covers no {dep}, which an API exposes"))?;
            if !req.matches(next) {
                crate_breaks.push(Finding {
					source: Source::PublicDependency,
					id: None,
					message: format!(
						"{label}public API exposes {dep}, whose next version {next} is outside the published API's {req}"
					),
					items: Vec::new(),
				});
            }
        }
    }

    drop(materialized);

    let entries: Vec<_> = details
        .iter()
        .map(|(entries, _)| entries.as_slice())
        .collect();
    let dependencies: Vec<_> = normal
        .into_iter()
        .zip(dev)
        .map(|(mut normal, dev)| {
            normal.extend(dev);
            normal
        })
        .collect();
    let (units, blocked) =
        grouping::partition(&inputs, &outputs, &planned, &dependencies, &entries);
    let mut plans = Vec::new();
    let mut bootstrap = Vec::new();
    for (
        (((((input, output), (entries, mut changes)), breaks), additions), api_checked),
        is_planned,
    ) in inputs
        .into_iter()
        .zip(outputs)
        .zip(details)
        .zip(breaks)
        .zip(additions)
        .zip(checked)
        .zip(&planned)
    {
        let name = input.name.clone();
        if entries.is_empty() {
            bootstrap.push(input.name.clone());
        }
        let published = input.published.as_ref();
        if *is_planned
            && published != Some(&output.next)
            && let Some(taken) = entries.iter().find(|e| e.vers == output.next)
        {
            // The stable line is planned; a prerelease already published, or a yanked version,
            // cannot publish again.
            let state = if taken.yanked {
                "yanked"
            } else {
                "a prerelease no plan covers"
            };
            bail!(
                "{} {} is already on crates.io ({state}); bump its manifest past it",
                input.name,
                output.next
            );
        }
        let breaking = published.is_some_and(|p| solve::incompatible(p, &output.next));
        if let Some(trial) = trial {
            changes.commits.retain(|c| c.sha != trial);
        }
        published_entries.insert(input.name.clone(), entries);
        plans.push(CratePlan {
            feature_matrix: workspace.feature_sets(&input.name).is_some(),
            kind: kind(published, &output.next),
            breaking,
            // A first release breaks no one but adds its whole API.
            level: if published.is_some() {
                output.level
            } else {
                Level::Additive
            },
            policy: workspace.ceiling(&input.name),
            published: published.map(Version::to_string),
            current: input.current.to_string(),
            next: output.next.to_string(),
            name,
            group: input.group,
            reasons: output.reasons,
            changed_files: changes.files,
            manifest_changes: changes.manifest,
            requirement_updates: output
                .updates
                .into_iter()
                .map(|u| RequirementUpdate {
                    dependency: u.dependency,
                    req: u.req.to_string(),
                    version: u.version.to_string(),
                })
                .collect(),
            recheck: output.recheck,
            api_checked: api_checked && !no_baseline.contains(input.name.as_str()),
            breaks,
            additions,
            notes: notes.remove(&input.name).unwrap_or_default(),
            commits: changes.commits,
        });
    }
    let units = units
        .into_iter()
        .map(|unit| {
            let crates: Vec<_> = unit.members.iter().map(|&i| plans[i].clone()).collect();
            let mut pulls = BTreeSet::new();
            let mut shas = BTreeSet::new();
            let commits = crates
                .iter()
                .flat_map(|c| &c.commits)
                .filter(|c| match c.pr {
                    Some(pr) => pulls.insert(pr),
                    None => shas.insert(c.sha.as_str()),
                })
                .cloned()
                .collect();
            ReleaseUnit {
                slug: unit.slug,
                flow: unit.flow,
                auto_merge: unit.flow.auto_merge(),
                commits,
                additions: crates
                    .iter()
                    .flat_map(|c| c.additions.iter().cloned())
                    .collect(),
                breaks: crates
                    .iter()
                    .flat_map(|c| c.breaks.iter().cloned())
                    .collect(),
                crates,
            }
        })
        .collect();
    bootstrap.retain(|name| selection.planned.contains(name));
    plans.retain(|plan| selection.planned.contains(&plan.name));
    Ok(RawPlan(Plan {
        crates: plans,
        units,
        blocked: blocked
            .into_iter()
            .map(|(i, blocked_by)| BlockedCrate {
                name: crates[i].name.clone(),
                blocked_by,
            })
            .collect(),
        bootstrap,
        entries: published_entries,
    }))
}

/// The crates outside the plan whose published version a planned crate's manifest rejects, itself or through another such
/// crate. Each has to release its manifest's version first.
fn ahead(
    crates: &[&Crate],
    planned: &[bool],
    published: &[(String, index::Entry)],
    normal: &[Vec<PathDependency>],
    dev: &[Vec<PathDependency>],
) -> Result<Vec<bool>> {
    let mut ahead = vec![false; crates.len()];
    let mut pending: Vec<usize> = (0..crates.len()).filter(|&i| planned[i]).collect();
    while let Some(i) = pending.pop() {
        // Only what releases now is packaged now, which its dev-dependencies have to resolve for.
        let dev = dev[i].iter().filter(|_| planned[i]);
        for dep in normal[i].iter().chain(dev) {
            let j = crates
                .iter()
                .position(|c| c.name == dep.package)
                .with_context(|| format!("the plan reads no {}", dep.package))?;
            let is_met = published
                .iter()
                .any(|(name, entry)| *name == dep.package && dep.req.matches(&entry.vers));
            if !planned[j] && !ahead[j] && !is_met {
                ahead[j] = true;
                pending.push(j);
            }
        }
    }
    Ok(ahead)
}

impl Plan {
    /// A table of every crate, then the crates whose bump breaks and those released first.
    pub fn summary(&self) -> String {
        let rows: Vec<[String; 8]> = self
            .crates
            .iter()
            .map(|c| {
                let kind = c.kind.to_string();
                let level = c.level.to_string();
                [
                    c.name.clone(),
                    c.published.clone().unwrap_or_else(|| "-".into()),
                    c.current.clone(),
                    c.next.clone(),
                    kind,
                    level,
                    c.group.clone().unwrap_or_else(|| "-".into()),
                    if c.reasons.is_empty() {
                        "-".into()
                    } else {
                        c.reasons.join("; ")
                    },
                ]
            })
            .collect();
        let header = [
            "crate",
            "published",
            "current",
            "next",
            "kind",
            "level",
            "group",
            "reason",
        ]
        .map(String::from);
        let mut widths = header.clone().map(|h| h.len());
        for row in &rows {
            for (width, cell) in widths.iter_mut().zip(row) {
                *width = (*width).max(cell.len());
            }
        }
        let mut out = String::new();
        for row in std::iter::once(&header).chain(&rows) {
            let line: Vec<String> = row
                .iter()
                .zip(widths)
                .map(|(cell, width)| format!("{cell:width$}"))
                .collect();
            out += &format!("{}\n", line.join("  ").trim_end());
        }
        let breaking: Vec<&str> = self
            .crates
            .iter()
            .filter(|c| c.breaking)
            .map(|c| c.name.as_str())
            .collect();
        if !breaking.is_empty() {
            out += &format!("\nbreaking: {}\n", breaking.join(", "));
        }
        if !self.bootstrap.is_empty() {
            out += &format!(
                "\nfirst publish, with a token and then a Trusted Publishing registration: {}\n",
                self.bootstrap.join(", ")
            );
        }
        for unit in &self.units {
            let names: Vec<_> = unit.crates.iter().map(|c| c.name.as_str()).collect();
            out += &format!("\n{}: {}\n", unit.slug, names.join(", "));
        }
        for held in &self.blocked {
            out += &format!("\n{} waits for {}\n", held.name, held.blocked_by.join(", "));
        }
        for krate in &self.crates {
            if krate.feature_matrix {
                for (kind, findings) in [("break", &krate.breaks), ("addition", &krate.additions)] {
                    for finding in findings {
                        out += &format!("\n{}: {kind}: {}\n", krate.name, finding.message);
                    }
                }
            }
            for note in &krate.notes {
                out += &format!("\n{}: note: {note}\n", krate.name);
            }
        }
        out
    }

    /// Fail naming every crate whose level exceeds its ceiling: its `policy` entry when `policy`
    /// is set, `max` when given, and the stricter of the two when both apply.
    fn check(&self, policy: bool, max: Option<Ceiling>) -> Result<()> {
        let mut offenders = Vec::new();
        for c in &self.crates {
            let ceiling = [policy.then_some(c.policy).flatten(), max]
                .into_iter()
                .flatten()
                .min();
            let Some(ceiling) = ceiling.filter(|ceiling| c.level > Level::from(*ceiling)) else {
                continue;
            };
            let mut why: Vec<String> = Vec::new();
            let list = |findings: &[Finding]| -> Vec<String> {
                findings
                    .iter()
                    .map(|f| match f.items.as_slice() {
                        [] => f.message.clone(),
                        items => format!("{} ({})", f.message, items.join(", ")),
                    })
                    .collect()
            };
            if c.kind == Kind::New {
                why.push("first release".into());
            }
            if !c.breaks.is_empty() {
                why.push(format!("breaks: {}", list(&c.breaks).join("; ")));
            }
            if c.level < Level::Breaking && !c.additions.is_empty() {
                why.push(format!("additions: {}", list(&c.additions).join("; ")));
            }
            if why.is_empty() {
                why.push(format!("reasons: {}", c.reasons.join("; ")));
            }
            offenders.push(format!(
                "{} {} -> {} is {}, above its {ceiling} ceiling: {}",
                c.name,
                c.published.as_deref().unwrap_or("-"),
                c.next,
                c.level,
                why.join("; ")
            ));
        }
        if !offenders.is_empty() {
            bail!(
                "the plan exceeds its ceilings:\n  {}",
                offenders.join("\n  ")
            );
        }
        Ok(())
    }
}
