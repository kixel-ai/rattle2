//! API checks on each changed library against its published baseline: `cargo-semver-checks`
//! lints, the public API surface, Cargo features, and the dependencies its public API exposes.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

use anyhow::{Context, Result, bail};
use semver::{Version, VersionReq};
use serde::{Deserialize, Serialize};

use crate::archive::{Baseline, Baselines};
use crate::rustdoc::{self, Artifacts, FeatureSet, Instance, Request};
use crate::surface;
use crate::workspace::{Crate, Workspace};

/// One way a crate's next release breaks its callers, or adds to its API.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Finding {
    pub source: Source,
    /// The lint's id, for `cargo-semver-checks`, or the item kind, for `rustdoc`.
    pub id: Option<String>,
    pub message: String,
    /// Where it happened, such as `function alpha::f, previously in file src/lib.rs:1`.
    pub items: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Source {
    CargoSemverChecks,
    Feature,
    PublicDependency,
    External,
    /// The crate no longer ships a library, or newly ships one.
    Library,
    /// The public API surface diff over each side's rustdoc JSON.
    Rustdoc,
    /// The public interface recorded in a Rattle MIR package.
    RattleInterface,
}

/// One crate's verdict.
#[derive(Debug, Default)]
pub struct Report {
    pub breaks: Vec<Finding>,
    /// Each compatible addition to the public API.
    pub additions: Vec<Finding>,
    /// Workspace dependencies the published or current public API exposes, with the published
    /// requirement on each, for the solver to hold against their next versions.
    pub exposes: Vec<(String, VersionReq, String)>,
    /// All configured rows are new, so only their current APIs were built.
    pub no_baseline: bool,
}

impl Report {
    /// Keep the set in diagnostics, even for a dependency the solver breaks later.
    fn extend(&mut self, mut other: Report, set: FeatureSet) {
        if let Some(set) = set {
            let label = format!("features {set:?}: ");
            for finding in other.breaks.iter_mut().chain(&mut other.additions) {
                finding.message.insert_str(0, &label);
            }
            for (_, _, prefix) in &mut other.exposes {
                prefix.clone_from(&label);
            }
        }
        self.breaks.extend(other.breaks);
        self.additions.extend(other.additions);
        self.exposes.extend(other.exposes);
    }
}

/// How to check a changed library's API.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Checks {
    /// With rustdoc and `cargo-semver-checks`.
    All,
    /// Only its Cargo features, for a test of the planner. Any other change of the API goes unseen.
    FeaturesOnly,
}

/// Compare each requested API against its baseline, as many at once as the host has cores.
/// `included` names the crates whose next versions the caller solves for.
pub fn check(
    workspace: &Workspace,
    baselines: &Baselines,
    included: &BTreeSet<&str>,
    crates: &[&Crate],
    checks: Checks,
) -> Result<BTreeMap<String, Report>> {
    let mut reports = BTreeMap::new();
    let mut builds = Vec::new();
    for &krate in crates {
        let base = baselines
            .crates
            .get(&krate.name)
            .with_context(|| format!("{} has no baseline", krate.name))?;
        reports.insert(
            krate.name.clone(),
            feature_report(workspace, &base.krate, krate),
        );
        if checks == Checks::FeaturesOnly {
            continue;
        }
        let Some(rows) = workspace.feature_sets(&krate.name) else {
            builds.push((krate, base, None, true));
            continue;
        };
        // A new feature has no baseline. Still compare the existing part of a
        // combined row on both sides, once, even if no other row selects it.
        let mut seen: BTreeSet<_> = rows.iter().cloned().collect();
        let mut comparable = false;
        for row in rows {
            let existing: Vec<_> = row
                .iter()
                .filter(|f| *f == "default" || base.krate.features.contains_key(*f))
                .cloned()
                .collect();
            builds.push((krate, base, Some(row.clone()), existing.len() == row.len()));
            comparable |= row.is_empty() || !existing.is_empty();
            if !existing.is_empty() && seen.insert(existing.clone()) {
                builds.push((krate, base, Some(existing), true));
            }
        }
        if !comparable {
            reports
                .get_mut(&krate.name)
                .context("every crate has a report")?
                .no_baseline = true;
        }
    }
    let mut current_requests = Vec::new();
    let mut base_requests = Vec::new();
    let mut comparisons = Vec::new();
    for (krate, base, row, comparable) in &builds {
        let set = row.as_deref();
        current_requests.push(request(krate, set, None)?);
        if *comparable {
            base_requests.push(request(&base.krate, set, Some(&base.cksum))?);
            comparisons.push((*krate, *base, set));
        }
    }
    if current_requests.is_empty() {
        return Ok(reports);
    }
    // Both sides write each API to a path that names no version, so another plan could replace one before this reads it, such
    // as that of a candidate, and the cache would keep the wrong API.
    let _lock = workspace.lock("plan")?;
    let toolchain = rustdoc::toolchain(&workspace.root)?;
    let cache = crate::workspace::release_cache()?;
    let dirs: BTreeMap<String, PathBuf> = baselines
        .crates
        .iter()
        .map(|(name, b)| (name.clone(), b.dir.clone()))
        .collect();
    let current_side = rustdoc::Side {
        root: &workspace.root,
        manifest: workspace.root.join("Cargo.toml"),
        target: workspace.target_dir.clone(),
        locked: true,
    };
    let baseline_target = workspace.target_dir.join("snek-release/baseline-target");
    let base_side = rustdoc::Side {
        root: &workspace.root,
        manifest: baselines.root().join("Cargo.toml"),
        target: baseline_target,
        locked: false,
    };

    // Each side builds into its own target directory, so the two run at once.
    let (current, published) = std::thread::scope(|scope| {
        let published = scope.spawn(|| {
            rustdoc::baselines(
                &base_side,
                baselines.root(),
                &dirs,
                &cache.join("rustdoc"),
                &toolchain,
                &base_requests,
            )
        });
        let current = rustdoc::build(&current_side, &current_requests);
        (current, crate::join(published))
    });
    let (current, published) = (
        current.context("documenting the workspace")?,
        published.context("documenting the published baselines")?,
    );

    let one = |krate: &Crate, base: &Baseline, set: FeatureSet| -> Result<Report> {
        let key = (krate.name.as_str(), set);
        let (current, published) = (&current[&key], &published[&key]);
        let (mut breaks, mut additions) = semver_checks(&published.json, &current.json)
            .with_context(|| format!("running cargo-semver-checks on {}", krate.name))?;
        // Spans name files from each side's workspace root; make them crate-relative.
        let prefixes = [
            base.dir.strip_prefix(baselines.root()).ok(),
            crate::workspace::strip_prefix(&krate.dir, &workspace.root),
        ];
        for item in breaks
            .iter_mut()
            .chain(&mut additions)
            .flat_map(|b| &mut b.items)
        {
            // Windows spans read `src\lib.rs`; report `/`, as on every other host, touching only
            // the span (`... in [file ]src\lib.rs:1` or `... at src\lib.rs:1`, always last) so a
            // quoted value keeps its backslashes.
            if cfg!(windows)
                && let Some(at) = item.rfind(" in ").max(item.rfind(" at "))
            {
                let span = item.split_off(at).replace('\\', "/");
                item.push_str(&span);
            }
            for prefix in prefixes
                .iter()
                .flatten()
                .filter(|p| !p.as_os_str().is_empty())
            {
                *item = item.replace(
                    &format!(" {}/", prefix.display().to_string().replace('\\', "/")),
                    " ",
                );
            }
        }
        // Each side's JSON parses once, for both the surface diff and the exposure walk.
        let (published_doc, current_doc) = (read_json(&published.json)?, read_json(&current.json)?);
        additions.extend(
            surface::added(&published_doc, &current_doc)
                .with_context(|| format!("diffing {}'s public API", krate.name))?,
        );
        let before = rustdoc::exposed(&published_doc)
            .with_context(|| format!("walking {}", published.json.display()))?;
        let mut after = rustdoc::exposed(&current_doc)
            .with_context(|| format!("walking {}", current.json.display()))?;
        drop((published_doc, current_doc));
        rustdoc::align(&before, &mut after);
        let before = instances(&before, &published.artifacts);
        let after = instances(&after, &current.artifacts);
        let mut report = dependencies(workspace, included, &base.krate, krate, &before, &after)?;
        breaks.append(&mut report.breaks);
        report.breaks = breaks;
        report.additions = additions;
        Ok(report)
    };
    // Each check holds two whole rustdoc JSON files, so at most one per core runs at once.
    let width = std::thread::available_parallelism().map_or(1, |n| n.get());
    for chunk in comparisons.chunks(width) {
        let done: Vec<Result<Report>> = std::thread::scope(|scope| {
            let handles: Vec<_> = chunk
                .iter()
                .map(|(krate, base, set)| scope.spawn(|| one(krate, base, *set)))
                .collect();
            handles.into_iter().map(crate::join).collect()
        });
        for ((krate, _, set), report) in chunk.iter().zip(done) {
            reports
                .get_mut(&krate.name)
                .context("every crate has a report")?
                .extend(report?, *set);
        }
    }
    Ok(reports)
}

fn sets<'a>(workspace: &'a Workspace, krate: &Crate) -> Vec<FeatureSet<'a>> {
    match workspace.feature_sets(&krate.name) {
        Some(sets) => sets.iter().map(|s| Some(s.as_slice())).collect(),
        None => vec![None],
    }
}

/// The same Cargo contract applies to libraries and installable binaries.
pub fn feature_report(workspace: &Workspace, base: &Crate, krate: &Crate) -> Report {
    let feature = |message| Finding {
        source: Source::Feature,
        id: None,
        message,
        items: Vec::new(),
    };
    let mut report = Report::default();
    for set in sets(workspace, krate) {
        let (lost, gained) = features(
            &base.features,
            &krate.features,
            set,
            workspace.feature_sets(&krate.name),
        );
        report.extend(
            Report {
                breaks: lost.into_iter().map(feature).collect(),
                additions: gained.into_iter().map(feature).collect(),
                ..Report::default()
            },
            set,
        );
    }
    report
}

fn request<'a>(
    krate: &'a Crate,
    set: FeatureSet<'a>,
    cksum: Option<&'a str>,
) -> Result<Request<'a>> {
    let target = krate
        .targets
        .iter()
        .find(|t| has_api(&t.kind))
        .with_context(|| format!("{} has no library", krate.name))?;
    Ok(Request {
        name: &krate.name,
        dir: &krate.dir,
        version: &krate.version,
        lib: target.name.replace('-', "_"),
        features: &krate.features,
        set,
        cksum,
    })
}

/// Whether a target of these kinds has a Rust API callers link against.
pub fn has_api(kind: &[String]) -> bool {
    kind.iter()
        .any(|k| matches!(k.as_str(), "lib" | "rlib" | "dylib" | "proc-macro"))
}

fn read_json(path: &Path) -> Result<serde_json::Value> {
    let text = std::fs::read(path).with_context(|| format!("reading {}", path.display()))?;
    serde_json::from_slice(&text).with_context(|| format!("parsing {}", path.display()))
}

/// What to do without the tool.
const MISSING: &str = "can't run cargo-semver-checks, which has to be on PATH: use the shell of `nix develop`, or `cargo install --locked cargo-semver-checks`";

/// Run `cargo-semver-checks` on two rustdoc JSON files, reading each failed lint it prints, as
/// breaks and additions. A patch release is assumed, so every lint needing a minor or a major
/// fails, and its type in `--list` sorts it.
fn semver_checks(baseline: &Path, current: &Path) -> Result<(Vec<Finding>, Vec<Finding>)> {
    let types = lint_types()?;
    let output = Command::new("cargo-semver-checks")
        .args([
            "semver-checks",
            "check-release",
            "--release-type",
            "patch",
            "--color",
            "never",
        ])
        .arg("--baseline-rustdoc")
        .arg(baseline)
        .arg("--current-rustdoc")
        .arg(current)
        // It reads no manifest when given both files, so it runs where none is.
        .current_dir(baseline.parent().context("a file has a directory")?)
        .output()
        .context(MISSING)?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    match output.status.code() {
        Some(0) => Ok(Default::default()),
        // Its exit code for failed lints.
        Some(100) => {
            let failed = parse(&stdout);
            if failed.is_empty() {
                bail!(
                    "cargo-semver-checks failed lints but printed none:\n{stdout}{}",
                    String::from_utf8_lossy(&output.stderr)
                );
            }
            let (mut breaks, mut additions) = (Vec::new(), Vec::new());
            for finding in failed {
                let id = finding.id.as_deref().context("a lint has an id")?;
                match types.get(id).map(String::as_str) {
                    Some("major") => breaks.push(finding),
                    Some("minor") => additions.push(finding),
                    _ => bail!(
                        "cargo-semver-checks failed lint {id}, which its --list names neither major nor minor"
                    ),
                }
            }
            Ok((breaks, additions))
        }
        _ => bail!(
            "cargo-semver-checks failed ({}):\n{}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
        ),
    }
}

/// Each lint's type, `major` or `minor`, from `cargo-semver-checks --list`, read once.
fn lint_types() -> Result<&'static BTreeMap<String, String>> {
    static TYPES: OnceLock<Result<BTreeMap<String, String>, String>> = OnceLock::new();
    TYPES
        .get_or_init(|| {
            let output = Command::new("cargo-semver-checks")
                .args(["semver-checks", "--list"])
                .output()
                .map_err(|e| format!("{MISSING}: {e}"))?;
            if !output.status.success() {
                return Err(format!(
                    "cargo-semver-checks --list failed ({}):\n{}",
                    output.status,
                    String::from_utf8_lossy(&output.stderr)
                ));
            }
            let types = list(&String::from_utf8_lossy(&output.stdout));
            if types.is_empty() {
                return Err("cargo-semver-checks --list named no lints".into());
            }
            Ok(types)
        })
        .as_ref()
        .map_err(|e| anyhow::anyhow!("{e}"))
}

/// Each `<id> <type> <description>` row of `--list`'s table whose type is `major` or `minor`.
fn list(stdout: &str) -> BTreeMap<String, String> {
    stdout
        .lines()
        .filter_map(|line| {
            let mut words = line.split_whitespace();
            let (id, kind) = (words.next()?, words.next()?);
            matches!(kind, "major" | "minor").then(|| (id.to_string(), kind.to_string()))
        })
        .collect()
}

/// Each `--- failure <id>: <name> ---` block and the items under its `Failed in:`.
fn parse(stdout: &str) -> Vec<Finding> {
    let mut breaks: Vec<Finding> = Vec::new();
    // The failure whose `Failed in:` lines are being read, if any.
    let mut open = false;
    let mut items = false;
    for line in stdout.lines() {
        if let Some(header) = line
            .strip_prefix("--- ")
            .and_then(|l| l.strip_suffix(" ---"))
        {
            (open, items) = (false, false);
            if let Some((id, name)) = header
                .strip_prefix("failure ")
                .and_then(|h| h.split_once(": "))
            {
                open = true;
                breaks.push(Finding {
                    source: Source::CargoSemverChecks,
                    id: Some(id.to_string()),
                    message: name.to_string(),
                    items: Vec::new(),
                });
            }
        } else if line == "Failed in:" {
            items = open;
        } else if items && let Some(item) = line.strip_prefix("  ") {
            // Only an open failure lists items.
            if let Some(open) = breaks.last_mut() {
                open.items.push(item.trim().to_string());
            }
        } else {
            items = false;
        }
    }
    breaks
}

/// What enabling a feature turns on, transitively: features, dependencies (`dep:x`), and
/// dependency features (`x?/f`, active once `x` is). `x/f` is both `dep:x` and `x?/f`, so each
/// spelling of one activation compares equal.
fn closure(features: &BTreeMap<String, Vec<String>>, start: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let mut stack = vec![start.to_string()];
    while let Some(atom) = stack.pop() {
        if let Some((dep, feature)) = atom.split_once('/') {
            if let Some(dep) = dep.strip_suffix('?') {
                out.insert(format!("{dep}?/{feature}"));
            } else {
                out.insert(format!("{dep}?/{feature}"));
                out.insert(format!("dep:{dep}"));
                // It also turns on a feature named for the dependency, implicit or not.
                if features.contains_key(dep) {
                    stack.push(dep.to_string());
                }
            }
            continue;
        }
        if !out.insert(atom.clone()) {
            continue;
        }
        if let Some(implied) = features.get(&atom) {
            stack.extend(implied.iter().cloned());
        }
    }
    out
}

/// Each way `current`'s features break a caller of `baseline`'s: a public feature removed, or
/// one (`default` included) that no longer turns on something it did; and each way they add to
/// it: a public feature added, or one that turns on a public atom it did not.
fn features(
    baseline: &BTreeMap<String, Vec<String>>,
    current: &BTreeMap<String, Vec<String>>,
    set: FeatureSet,
    matrix: Option<&[Vec<String>]>,
) -> (Vec<String>, Vec<String>) {
    let covered = |f: &&String| set.map_or_else(|| !rustdoc::private(f), |s| s.contains(f));
    let public_atom = |atom: &String| match matrix {
        None => !rustdoc::private(atom),
        Some(rows) => {
            atom.starts_with("dep:") || atom.contains('/') || rows.iter().any(|s| s.contains(atom))
        }
    };
    let mut additions = Vec::new();
    for feature in current.keys().filter(covered) {
        if feature != "default" && !baseline.contains_key(feature) {
            additions.push(format!("feature `{feature}` added"));
            continue;
        }
        let then = if baseline.contains_key(feature) {
            closure(baseline, feature)
        } else {
            BTreeSet::new()
        };
        let gained: Vec<String> = closure(current, feature)
            .difference(&then)
            .filter(|atom| *atom != feature && public_atom(atom))
            .map(|a| format!("`{a}`"))
            .collect();
        if !gained.is_empty() {
            additions.push(format!(
                "feature `{feature}` now enables {}",
                gained.join(", ")
            ));
        }
    }
    let mut breaks = Vec::new();
    for feature in baseline.keys().filter(covered) {
        if feature != "default" && !current.contains_key(feature) {
            breaks.push(format!("feature `{feature}` removed"));
            continue;
        }
        let now = if current.contains_key(feature) {
            closure(current, feature)
        } else {
            BTreeSet::new()
        };
        let then = closure(baseline, feature);
        let lost: Vec<&String> = then
            .difference(&now)
            .filter(|atom| *atom != feature && public_atom(atom))
            .collect();
        if !lost.is_empty() {
            let lost: Vec<String> = lost.iter().map(|a| format!("`{a}`")).collect();
            breaks.push(format!(
                "feature `{feature}` no longer enables {}",
                lost.join(", ")
            ));
        }
    }
    (breaks, additions)
}

/// The package instances each public item exposes, by package.
type Exposure = BTreeMap<String, BTreeMap<String, BTreeSet<Instance>>>;

/// The package instances behind the artifacts each public item exposes.
fn instances(exposed: &rustdoc::Exposed, artifacts: &Artifacts) -> Exposure {
    let mut out = Exposure::new();
    for (item, exposure) in exposed {
        for instance in exposure.files.iter().filter_map(|file| artifacts.get(file)) {
            out.entry(item.clone())
                .or_default()
                .entry(instance.package.clone())
                .or_default()
                .insert(instance.clone());
        }
    }
    out
}

/// The SemVer line a version belongs to: its major, or its minor on `0.x`, or its patch on `0.0.x`.
fn line(v: &Version) -> Version {
    match (v.major, v.minor) {
        (0, 0) => Version::new(0, 0, v.patch),
        (0, minor) => Version::new(0, minor, 0),
        (major, _) => Version::new(major, 0, 0),
    }
}

/// The lines among `candidates` that some requirement in `reqs` accepts a version of.
fn lines(reqs: &[VersionReq], candidates: &BTreeSet<Version>) -> BTreeSet<Version> {
    candidates
        .iter()
        .filter(|v| reqs.iter().any(|r| r.matches(v)))
        .map(line)
        .collect()
}

/// Versions probing each line `reqs` bound: every comparator's version, the next patch, minor,
/// and major after it, and each line's start, so a line any requirement accepts holds one.
fn probes<'a>(reqs: impl IntoIterator<Item = &'a VersionReq>) -> BTreeSet<Version> {
    let mut out = BTreeSet::from([Version::new(0, 0, 0)]);
    for c in reqs.into_iter().flat_map(|r| &r.comparators) {
        let (major, minor, patch) = (c.major, c.minor.unwrap_or(0), c.patch.unwrap_or(0));
        for v in [
            Version::new(major, minor, patch),
            Version::new(major, minor, patch + 1),
            Version::new(major, minor + 1, 0),
            Version::new(major + 1, 0, 0),
        ] {
            out.insert(line(&v));
            out.insert(v);
        }
    }
    out
}

/// Hold each package instance the published API exposed at an item to the line it exposed,
/// against the current instances at that item, or anywhere when the item no longer names the
/// package (whether that item or its signature changed is the lints' to judge). A
/// current registry instance on the same line keeps it. Otherwise, when the workspace's own member
/// supplies it now, the solver breaks the crate once that member's next version leaves the line,
/// and the crate breaks now when nothing does. A direct requirement that no longer accepts a
/// line it did breaks the crate too.
fn dependencies(
    workspace: &Workspace,
    included: &BTreeSet<&str>,
    baseline: &Crate,
    current: &Crate,
    before: &Exposure,
    after: &Exposure,
) -> Result<Report> {
    let anywhere = |exposure: &Exposure| {
        let mut out: BTreeMap<String, BTreeSet<Instance>> = BTreeMap::new();
        for (package, instances) in exposure.values().flatten() {
            out.entry(package.clone())
                .or_default()
                .extend(instances.iter().cloned());
        }
        out
    };
    let (published, anywhere) = (anywhere(before), anywhere(after));
    // The workspace's own publishable member, as the current side builds it. The solver has no next version for one outside
    // the plan, which a crate can reach through a registry's crate and a `[patch]`, so that counts as it was built.
    let local = |n: &Instance| {
        n.path
            && included.contains(n.package.as_str())
            && workspace
                .get(&n.package)
                .is_some_and(|m| workspace.is_releasable(m) && m.version == n.version)
    };
    let mut report = Report::default();
    // Each package's published versions no current instance carries on, the versions now at the
    // places that exposed them, and those places.
    type Moved<'a> = (
        BTreeSet<&'a Version>,
        BTreeSet<&'a Version>,
        BTreeSet<&'a str>,
    );
    let mut moved: BTreeMap<&str, Moved> = BTreeMap::new();
    for (item, packages) in before {
        for (package, then) in packages {
            let Some(elsewhere) = anywhere.get(package) else {
                // The API names it nowhere now; removing what named it is the lints' to judge.
                continue;
            };
            let now = after
                .get(item)
                .and_then(|p| p.get(package))
                .unwrap_or(elsewhere);
            for t in then {
                if now
                    .iter()
                    .any(|n| !local(n) && !crate::solve::incompatible(&t.version, &n.version))
                {
                    continue;
                }
                if now.iter().any(&local) {
                    let req = VersionReq::parse(&format!("^{}", t.version))
                        .context("a version is a requirement")?;
                    if !report
                        .exposes
                        .iter()
                        .any(|(p, r, _)| p == package && *r == req)
                    {
                        report.exposes.push((package.clone(), req, String::new()));
                    }
                    continue;
                }
                let (versions, current, items) = moved.entry(package).or_default();
                versions.insert(&t.version);
                current.extend(now.iter().map(|n| &n.version));
                items.insert(item);
            }
        }
    }
    for (package, (versions, current, items)) in &moved {
        let then: Vec<String> = versions.iter().map(|v| v.to_string()).collect();
        let now: Vec<String> = current.iter().map(|v| v.to_string()).collect();
        report.breaks.push(Finding {
            source: Source::PublicDependency,
            id: None,
            message: format!(
                "public API exposes {package} {} where it exposed {}",
                now.join(", "),
                then.join(", ")
            ),
            items: items.iter().map(|i| i.to_string()).collect(),
        });
    }

    // A declaration on an exposed package can drop a line even when the resolved version
    // stays the same.
    // A declaration's rename and target.
    type Declared = (Option<String>, Option<String>);
    let declarations = |krate: &Crate, package: &str| -> Result<BTreeMap<Declared, VersionReq>> {
        let mut out = BTreeMap::new();
        for dep in krate
            .deps
            .iter()
            .filter(|d| d.kind == "normal" && d.package == package)
        {
            let req = VersionReq::parse(&dep.req)
                .with_context(|| format!("{}'s requirement on {package}", krate.name))?;
            out.insert((dep.rename.clone(), dep.target.clone()), req);
        }
        Ok(out)
    };
    for package in published.keys() {
        // The solver holds a workspace member's line, and a moved package already broke.
        let Some(supplied) = anywhere.get(package) else {
            continue;
        };
        if moved.contains_key(package.as_str()) || supplied.iter().any(&local) {
            continue;
        }
        let before = declarations(baseline, package)?;
        let now = declarations(current, package)?;
        let mut dropped = BTreeSet::new();
        let mut items = Vec::new();
        for (key @ (rename, target), then) in &before {
            let unconditional = (rename.clone(), None);
            let mut compare = |target: Option<&str>, reqs: &[VersionReq]| {
                let candidates = probes(reqs.iter().chain([then]));
                let old = lines(std::slice::from_ref(then), &candidates);
                let new = lines(reqs, &candidates);
                let mut lost = old.difference(&new).peekable();
                if lost.peek().is_none() {
                    return;
                }
                let name = rename.as_ref().unwrap_or(package);
                let item = target.map_or_else(|| name.clone(), |t| format!("{name} ({t})"));
                let reqs: Vec<String> = reqs.iter().map(|r| format!("\"{r}\"")).collect();
                items.push(format!("{item} = {}", reqs.join(" | ")));
                dropped.extend(lost.cloned());
            };
            if let Some(req) = now.get(key) {
                compare(target.as_deref(), std::slice::from_ref(req));
            } else if target.is_none() {
                // A wider declaration on one target cannot cover a split's narrowing on another.
                for ((_, target), req) in now.iter().filter(|((r, _), _)| r == rename) {
                    compare(target.as_deref(), std::slice::from_ref(req));
                }
            } else if let Some(req) = now.get(&unconditional) {
                // If the unconditional declaration already existed, its own comparison
                // covers the change.
                if !before.contains_key(&unconditional) {
                    compare(target.as_deref(), std::slice::from_ref(req));
                }
            } else {
                // A target selector can change spelling or scope. Without comparing cfg
                // expressions, take the union of the remaining declarations.
                let counterparts: Vec<_> = now
                    .iter()
                    .filter(|((r, _), _)| r == rename)
                    .map(|(_, req)| req.clone())
                    .collect();
                if !counterparts.is_empty() {
                    compare(target.as_deref(), &counterparts);
                }
            }
        }
        if !dropped.is_empty() {
            let dropped: Vec<String> = dropped
                .iter()
                .map(|l| match (l.major, l.minor) {
                    (0, 0) => l.to_string(),
                    (0, minor) => format!("0.{minor}"),
                    (major, _) => major.to_string(),
                })
                .collect();
            report.breaks.push(Finding {
                source: Source::PublicDependency,
                id: None,
                message: format!(
                    "public API exposes {package}, whose requirement no longer accepts {}",
                    dropped.join(", ")
                ),
                items,
            });
        }
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn features_of(pairs: &[(&str, &[&str])]) -> BTreeMap<String, Vec<String>> {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.iter().map(|s| s.to_string()).collect()))
            .collect()
    }

    #[test]
    fn feature_breaks_follow_what_each_feature_enables() {
        let base = features_of(&[
            ("default", &["client", "server"]),
            ("client", &["dep:reqwest"]),
            ("server", &["_internal"]),
            ("_internal", &["dep:hyper"]),
            ("full", &["tokio/full"]),
            ("serve", &["dep:tokio", "tokio/net"]),
            ("gone", &[]),
            ("_scratch", &[]),
        ]);
        // Refactored without loss: `server` reaches hyper directly, `serve` spells tokio once, and
        // `_scratch` may go.
        let same = features_of(&[
            ("default", &["client", "server"]),
            ("client", &["dep:reqwest"]),
            ("server", &["dep:hyper"]),
            ("full", &["tokio/full", "tokio/extra"]),
            ("serve", &["tokio/net"]),
            ("gone", &[]),
        ]);
        assert_eq!(features(&base, &same, None, None).0, Vec::<String>::new());
        let broken = features_of(&[
            ("default", &["server"]),
            ("client", &["dep:reqwest"]),
            ("server", &["_internal"]),
            ("_internal", &[]),
            ("full", &["tokio?/full"]),
            ("serve", &["tokio?/net"]),
        ]);
        assert_eq!(
            features(&base, &broken, None, None).0,
            [
                "feature `default` no longer enables `client`, `dep:hyper`, `dep:reqwest`",
                "feature `full` no longer enables `dep:tokio`",
                "feature `gone` removed",
                "feature `serve` no longer enables `dep:tokio`",
                "feature `server` no longer enables `dep:hyper`",
            ]
        );
    }

    fn krate(name: &str, version: &str, deps: &[(&str, &str, bool)]) -> Crate {
        Crate {
            name: name.into(),
            version: Version::parse(version).unwrap(),
            inherits_version: false,
            dir: PathBuf::from("/w").join(name),
            crates_io: true,
            artifact: false,
            deps: deps
                .iter()
                .map(|(package, req, path)| crate::workspace::Dep {
                    package: package.to_string(),
                    rename: None,
                    req: req.to_string(),
                    kind: "normal".into(),
                    optional: false,
                    default_features: true,
                    features: Vec::new(),
                    target: None,
                    path: *path,
                    versioned: true,
                })
                .collect(),
            features: BTreeMap::new(),
            edition: "2024".into(),
            rust_version: None,
            links: None,
            targets: BTreeSet::new(),
        }
    }

    /// An item and the instances it exposes: package, version, and whether built from a path.
    type Item<'a> = (&'a str, &'a [(&'a str, &'a str, bool)]);

    fn exposure(items: &[Item]) -> Exposure {
        let mut out = Exposure::new();
        for (item, instances) in items {
            for (package, version, path) in *instances {
                out.entry(item.to_string())
                    .or_default()
                    .entry(package.to_string())
                    .or_default()
                    .insert(Instance {
                        package: package.to_string(),
                        version: Version::parse(version).unwrap(),
                        path: *path,
                    });
            }
        }
        out
    }

    #[test]
    fn exposed_instances_hold_their_published_lines() {
        let workspace = Workspace {
            root: "/w".into(),
            target_dir: "/w/target".into(),
            crates: vec![krate("types", "2.1.0", &[])],
            config: Default::default(),
        };
        let included = workspace.crates.iter().map(|c| c.name.as_str()).collect();
        let deps = [("http", ">=1, <3", false), ("types", "2.1", true)];
        let base = krate("lib", "0.4.0", &deps);
        let check = |current: &Crate, before: &[Item], after: &[Item]| {
            dependencies(
                &workspace,
                &included,
                &base,
                current,
                &exposure(before),
                &exposure(after),
            )
            .unwrap()
        };
        let messages = |r: &Report| {
            r.breaks
                .iter()
                .map(|b| b.message.clone())
                .collect::<Vec<_>>()
        };

        // Two lines of http resolve; the API exposed 0.2, so moving it to 1 breaks even though 1 was
        // already in the graph, while still exposing a 0.2 does not.
        let lines: &[_] = &[("http", "0.2.12", false), ("http", "1.3.0", false)];
        let moved = check(
            &base,
            &[("lib::f", lines)],
            &[("lib::f", &[("http", "1.3.0", false)])],
        );
        assert_eq!(
            messages(&moved),
            ["public API exposes http 1.3.0 where it exposed 0.2.12"]
        );
        assert_eq!(moved.breaks[0].items, ["lib::f"]);
        assert!(
            check(&base, &[("lib::f", lines)], &[("lib::f", lines)])
                .breaks
                .is_empty()
        );

        // `send` moves to http 1 while `receive` still takes 0.2: `send`'s callers break.
        let old: &[_] = &[("http", "0.2.12", false)];
        let new: &[_] = &[("http", "1.3.0", false)];
        let split = check(
            &base,
            &[("lib::send", old), ("lib::receive", old)],
            &[("lib::send", new), ("lib::receive", old)],
        );
        assert_eq!(
            messages(&split),
            ["public API exposes http 1.3.0 where it exposed 0.2.12"]
        );
        assert_eq!(split.breaks[0].items, ["lib::send"]);
        // Within one signature too: `merge(dst, src)` moving only `dst` breaks at `dst`.
        let merge = check(
            &base,
            &[
                ("lib::merge at sig.inputs.0", old),
                ("lib::merge at sig.inputs.1", old),
            ],
            &[
                ("lib::merge at sig.inputs.0", new),
                ("lib::merge at sig.inputs.1", old),
            ],
        );
        assert_eq!(merge.breaks[0].items, ["lib::merge at sig.inputs.0"]);
        // An item that went, or no longer names http, is matched anywhere; the lints judge the rest.
        assert!(
            check(&base, &[("lib::old", old)], &[("lib::new", old)])
                .breaks
                .is_empty()
        );
        let local: &[_] = &[("types", "1.0.0", false)];
        assert!(
            check(
                &base,
                &[("lib::send", old), ("lib::receive", old)],
                &[("lib::send", local), ("lib::receive", old)]
            )
            .breaks
            .is_empty()
        );

        // A requirement narrowed to `^2` or `^1` drops a line even when both sides resolved the same
        // version, while widening one drops none.
        let resolved: &[_] = &[("http", "2.0.1", false)];
        let narrowed = krate("lib", "0.4.0", &[("http", "^2", false)]);
        assert_eq!(
            messages(&check(
                &narrowed,
                &[("lib::f", resolved)],
                &[("lib::f", resolved)]
            )),
            ["public API exposes http, whose requirement no longer accepts 1"]
        );
        let resolved: &[_] = &[("http", "1.0.1", false)];
        let narrowed = krate("lib", "0.4.0", &[("http", "^1", false)]);
        assert_eq!(
            messages(&check(
                &narrowed,
                &[("lib::f", resolved)],
                &[("lib::f", resolved)]
            )),
            ["public API exposes http, whose requirement no longer accepts 2"]
        );
        // Declarations pair by name, rename, and target. Dropping `http1`, used privately beside the
        // exposed 0.2, drops nothing.
        let declared = |deps: &[(&str, Option<&str>, Option<&str>)]| {
            let mut krate = krate("lib", "0.4.0", &[]);
            krate.deps = deps
                .iter()
                .map(|(req, rename, target)| {
                    let mut dep = crate::workspace::Dep {
                        req: req.to_string(),
                        rename: rename.map(String::from),
                        target: target.map(String::from),
                        ..base.deps[0].clone()
                    };
                    dep.package = "http".into();
                    dep
                })
                .collect();
            krate
        };
        let exposed: &[_] = &[("http", "1.0.1", false)];
        let (before, after) = (
            exposure(&[("lib::f", exposed)]),
            exposure(&[("lib::f", exposed)]),
        );
        let aliased = declared(&[("1", None, None), ("2", Some("http2"), None)]);
        let private_dropped = declared(&[("1", None, None)]);
        let report = dependencies(
            &workspace,
            &included,
            &aliased,
            &private_dropped,
            &before,
            &after,
        )
        .unwrap();
        assert!(report.breaks.is_empty());
        // Exposed on Unix and private on Windows: narrowing only the Unix requirement breaks, though
        // the Windows one still accepts 2.
        let split = declared(&[
            (">=1, <3", None, Some("cfg(unix)")),
            (">=1, <3", None, Some("cfg(windows)")),
        ]);
        let narrowed = declared(&[
            ("^1", None, Some("cfg(unix)")),
            (">=1, <3", None, Some("cfg(windows)")),
        ]);
        let report =
            dependencies(&workspace, &included, &split, &narrowed, &before, &after).unwrap();
        assert_eq!(
            messages(&report),
            ["public API exposes http, whose requirement no longer accepts 2"]
        );
        assert_eq!(report.breaks[0].items, ["http (cfg(unix)) = \"^1\""]);
        let unconditional = declared(&[(">=1, <3", None, None)]);
        let report = dependencies(
            &workspace,
            &included,
            &unconditional,
            &narrowed,
            &before,
            &after,
        )
        .unwrap();
        assert_eq!(
            messages(&report),
            ["public API exposes http, whose requirement no longer accepts 2"]
        );
        assert_eq!(report.breaks[0].items, ["http (cfg(unix)) = \"^1\""]);
        assert!(
            dependencies(
                &workspace,
                &included,
                &unconditional,
                &split,
                &before,
                &after
            )
            .unwrap()
            .breaks
            .is_empty()
        );

        let unix = declared(&[(">=1, <3", None, Some("cfg(unix)"))]);
        let moved_wider = declared(&[
            (">=1, <3", None, Some("cfg(any(unix, wasi))")),
            ("^1", None, Some("cfg(windows)")),
        ]);
        assert!(
            dependencies(&workspace, &included, &unix, &moved_wider, &before, &after)
                .unwrap()
                .breaks
                .is_empty()
        );
        let moved_narrower = declared(&[("^1", None, Some("cfg(any(unix, windows))"))]);
        let report = dependencies(
            &workspace,
            &included,
            &unix,
            &moved_narrower,
            &before,
            &after,
        )
        .unwrap();
        assert_eq!(
            messages(&report),
            ["public API exposes http, whose requirement no longer accepts 2"]
        );
        let private_target =
            declared(&[("^1", None, None), (">=1, <3", None, Some("cfg(windows)"))]);
        let private_dropped = declared(&[("^1", None, None)]);
        assert!(
            dependencies(
                &workspace,
                &included,
                &private_target,
                &private_dropped,
                &before,
                &after
            )
            .unwrap()
            .breaks
            .is_empty()
        );
        // Moved from the Unix table to every target while narrowing: still compared.
        let moved = declared(&[("^1", None, None)]);
        let report = dependencies(&workspace, &included, &split, &moved, &before, &after).unwrap();
        assert_eq!(
            messages(&report),
            ["public API exposes http, whose requirement no longer accepts 2"]
        );
        let widened = krate("lib", "0.4.0", &[("http", ">=0.2, <4", false)]);
        assert!(
            check(&widened, &[("lib::f", resolved)], &[("lib::f", resolved)])
                .breaks
                .is_empty()
        );

        // The workspace's own types goes to the solver; types 1.x from a registry does not, even
        // beside the workspace's.
        let member = check(
            &base,
            &[("lib::f", &[("types", "2.0.3", true)])],
            &[("lib::f", &[("types", "2.1.0", true)])],
        );
        assert_eq!(
            member.exposes,
            [(
                "types".to_string(),
                VersionReq::parse("^2.0.3").unwrap(),
                String::new()
            )]
        );
        let registry = check(
            &base,
            &[("lib::f", &[("types", "1.4.0", false)])],
            &[("lib::f", &[("types", "1.5.0", false)])],
        );
        assert!(registry.exposes.is_empty() && registry.breaks.is_empty());
        let both = check(
            &base,
            &[(
                "lib::f",
                &[("types", "1.4.0", false), ("types", "2.0.3", true)],
            )],
            &[(
                "lib::f",
                &[("types", "1.5.0", false), ("types", "2.1.0", true)],
            )],
        );
        assert!(both.breaks.is_empty());
        assert_eq!(
            both.exposes,
            [(
                "types".to_string(),
                VersionReq::parse("^2.0.3").unwrap(),
                String::new()
            )]
        );
    }

    #[test]
    fn a_member_outside_the_plan_counts_as_it_was_built() {
        let workspace = Workspace {
            root: "/w".into(),
            target_dir: "/w/target".into(),
            crates: vec![krate("types", "2.1.0", &[])],
            config: Default::default(),
        };
        let lib = krate("lib", "0.4.0", &[]);
        let check = |included: &BTreeSet<&str>, before: &str| {
            let before = exposure(&[("lib::f", &[("types", before, false)])]);
            let after = exposure(&[("lib::f", &[("types", "2.1.0", true)])]);
            dependencies(&workspace, included, &lib, &lib, &before, &after).unwrap()
        };
        let planned = check(&BTreeSet::from(["types"]), "1.4.0");
        assert_eq!((planned.breaks.len(), planned.exposes.len()), (0, 1));
        // The solver has no version of it to hold to a requirement.
        let kept = check(&BTreeSet::new(), "2.0.3");
        assert!(kept.breaks.is_empty() && kept.exposes.is_empty());
        let moved = check(&BTreeSet::new(), "1.4.0");
        assert!(moved.exposes.is_empty());
        assert_eq!(
            moved.breaks[0].message,
            "public API exposes types 2.1.0 where it exposed 1.4.0"
        );
    }

    #[test]
    fn accepted_lines() {
        let lines_of = |s: &str| {
            let req = VersionReq::parse(s).unwrap();
            lines(std::slice::from_ref(&req), &probes([&req]))
                .iter()
                .map(Version::to_string)
                .collect::<Vec<_>>()
        };
        assert_eq!(lines_of("0.1"), ["0.1.0"]);
        assert_eq!(lines_of(">=1, <3"), ["1.0.0", "2.0.0"]);
        assert_eq!(lines_of("=0.0.7"), ["0.0.7"]);
        assert_eq!(lines_of(">1.5"), ["1.0.0", "2.0.0"]);
    }

    #[test]
    fn parses_failed_lints() {
        let out = "
--- failure function_missing: pub fn removed or renamed ---

Description:
A publicly-visible function cannot be imported by its prior path.
        ref: https://doc.rust-lang.org/cargo/reference/semver.html#item-remove

Failed in:
  function x::g, previously in file src/lib.rs:1
  function x::h, previously in file src/lib.rs:2

--- warning function_marked_deprecated: function #[deprecated] added ---

Failed in:
  function x::k in src/lib.rs:3
";
        let breaks = parse(out);
        assert_eq!(breaks.len(), 1);
        assert_eq!(breaks[0].id.as_deref(), Some("function_missing"));
        assert_eq!(breaks[0].message, "pub fn removed or renamed");
        assert_eq!(
            breaks[0].items,
            [
                "function x::g, previously in file src/lib.rs:1",
                "function x::h, previously in file src/lib.rs:2"
            ]
        );
    }
}
