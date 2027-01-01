//! Compare the same callers twice. Only the selected libraries and their
//! library dependencies can come from the candidate commit.

mod stage;

use crate::{Answers, Host, Limits, Mode, O3Options, Policy, Repo, can_prove, json, lookup, tidy};
use anyhow::{Context, Result, ensure};
use clap::Subcommand;
use serde::Serialize;
use snek::ledger::Standing;
use snek::manifest::module_name;
use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Subcommand)]
pub enum Audit {
    /// Re-prove frozen callers against two local Git revisions. Exit 1 for new failure sites.
    Callers {
        /// Baseline revision supplying callers and the original libraries
        #[arg(long, value_name = "REF")]
        against: String,
        /// Revision supplying only the replacement libraries and their dependencies
        #[arg(long, default_value = "HEAD", value_name = "REF")]
        candidate: String,
        /// Also freeze callers from this trusted local checkout (repeatable)
        #[arg(long, value_name = "PATH")]
        caller_repo: Vec<PathBuf>,
        /// Local libraries to transplant together
        #[arg(required = true, value_name = "LIBRARY")]
        libraries: Vec<String>,
        #[arg(long)]
        json: bool,
    },
}

#[derive(Serialize)]
struct AuditReport {
    schema_version: u8,
    baseline: String,
    candidate: String,
    libraries: BTreeSet<String>,
    callers: Vec<Caller>,
    complete: bool,
    ok: bool,
}

#[derive(Serialize)]
struct Caller {
    repo: PathBuf,
    #[serde(rename = "crate")]
    name: String,
    rattle: String,
    #[serde(flatten)]
    verdict: Verdict,
}

#[derive(Serialize)]
#[serde(untagged)]
enum Verdict {
    Compared(Box<Comparison>),
    Unsupported { status: &'static str, error: String },
}

#[derive(Serialize)]
struct Comparison {
    status: &'static str,
    baseline: Proof,
    candidate: Proof,
    regressions: Vec<Site>,
}

#[derive(Serialize, Default)]
struct Proof {
    open_goals: usize,
    omitted: usize,
    failures: BTreeSet<Site>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    conditional: Vec<crate::report::Line>,
    /// A caller audit never links or verifies a foreign image.
    #[serde(skip_serializing_if = "Option::is_none")]
    unchecked_image_axioms: Option<PathBuf>,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
struct Site {
    #[serde(rename = "crate")]
    name: String,
    file: String,
    line: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    column: Option<usize>,
    #[serde(rename = "fn")]
    function: Option<String>,
    error: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    details: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    goal: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    source_line: Option<String>,
}

impl Site {
    // Diagnostic prose, counterexamples and fresh binder names can all change
    // without changing which obligation failed.
    fn same_site(&self, old: &Self, replaced: &BTreeSet<String>) -> bool {
        self.name == old.name
            && self.file == old.file
            && self.function == old.function
            && self.goal == old.goal
            && (self.line == old.line || (self.function.is_some() && replaced.contains(&self.name)))
    }
}

// The lowering checks return text. Only their contract comparison diagnostic
// is a located incompatibility. Keep I/O and other failures inconclusive.
fn contract_failure(repo: &Repo, folder: &str, error: anyhow::Error) -> Result<Proof> {
    let message = error.to_string();
    for file in [
        rattle_lower::binding::AXIOMS,
        rattle_lower::stand_ins::AXIOMS,
    ] {
        let path = repo.folder(folder).join(file);
        let prefix = format!(
            "{}: {}: the proof takes other contracts as given",
            repo.path(folder),
            path.display()
        );
        let Some((_, expected)) = message
            .strip_prefix(&prefix)
            .and_then(|text| text.split_once("These are all:\n"))
        else {
            continue;
        };
        let committed = if path.try_exists()? {
            fs::read_to_string(path)?
        } else {
            String::new()
        };
        let mut actual = committed
            .lines()
            .enumerate()
            .filter(|(_, text)| !text.starts_with("    // Why: "));
        let mut wanted = expected.lines();
        let mut function = None;
        loop {
            let (next, want) = (actual.next(), wanted.next());
            if next.is_none() && want.is_none() {
                break;
            }
            let source = next.map(|(_, text)| text);
            if let Some(name) = want.or(source).and_then(|text| text.strip_prefix("axiom ")) {
                function = name.split(',').next().map(str::to_owned);
            }
            if source == want {
                continue;
            }
            let site = Site {
                name: module_name(folder),
                file: format!("{folder}/{file}"),
                line: next
                    .map_or_else(|| committed.lines().count(), |(index, _)| index)
                    .saturating_add(1),
                column: None,
                function,
                error: "the proof takes other contracts as given".into(),
                details: vec![format!("expected {}", want.unwrap_or("end of file"))],
                goal: None,
                source_line: source.map(str::to_owned),
            };
            return Ok(Proof {
                failures: [site].into(),
                ..Proof::default()
            });
        }
    }
    Err(error)
}

fn prove(host: &Host, folder: &str) -> Result<Proof> {
    let chain = host.chain(folder)?;
    let mode = if host.declared(&chain).is_some() {
        // A caller audit never builds an image or runs a checkout's link script.
        Mode::HostedLinked { executable: None }
    } else {
        Mode::Prove { executable: None }
    };
    let outcome = match host.run(
        &[chain],
        &mode,
        Policy::Reuse,
        Answers::Skip,
        O3Options::default(),
    ) {
        Ok((outcome, _)) => outcome,
        Err(error) => return contract_failure(&host.repo, folder, error),
    };
    let mut proof = Proof::default();
    if let Some(foreign) = host.manifest.foreign(folder) {
        let list = foreign.hosted.as_ref().map_or_else(
            || PathBuf::from(folder).join(&foreign.axioms),
            |hosted| PathBuf::from(folder).join(&hosted.axioms),
        );
        ensure!(
            host.repo.root.join(&list).is_file(),
            "missing {}",
            list.display()
        );
        proof.unchecked_image_axioms = Some(list);
    }
    for failure in outcome.failures {
        ensure!(
            failure.broken.is_none(),
            "{}: {:?}",
            failure.step,
            failure.broken
        );
        let report = failure.report;
        proof.omitted = proof.omitted.saturating_add(report.omitted);
        ensure!(
            !report.problems.is_empty() && report.unparsed.is_empty(),
            "{}: incomplete proof diagnostics: {}",
            failure.step,
            failure.text
        );
        for problem in report.problems {
            let place = problem
                .place
                .with_context(|| format!("{}: unlocated error: {}", failure.step, problem.text))?;
            ensure!(
                std::path::Path::new(&place.file)
                    .components()
                    .all(|it| matches!(it, std::path::Component::Normal(_))),
                "unexpected diagnostic path {}",
                place.file
            );
            if problem.goals.is_empty() {
                let source = fs::read_to_string(host.repo.root.join(&place.file))
                    .with_context(|| format!("{}: {}", place.file, problem.text))?;
                proof.failures.insert(Site {
                    name: failure.crate_name.clone(),
                    function: problem
                        .function
                        .or_else(|| lookup::declaration(&place.file, &source, place.line)),
                    file: place.file,
                    line: place.line,
                    column: Some(place.column),
                    error: problem.message,
                    details: problem.details,
                    goal: None,
                    source_line: source
                        .lines()
                        .nth(place.line.saturating_sub(1))
                        .map(|it| it.trim().to_owned()),
                });
            } else {
                proof.open_goals = proof.open_goals.saturating_add(problem.goals.len());
                for goal in problem.goals {
                    proof.failures.insert(Site {
                        name: failure.crate_name.clone(),
                        file: place.file.clone(),
                        line: goal.line.unwrap_or(place.line),
                        column: None,
                        function: goal.function,
                        error: goal.claim,
                        details: Vec::new(),
                        goal: Some(goal.goal),
                        source_line: goal.source_line,
                    });
                }
            }
        }
    }
    ensure!(
        outcome.ok == proof.failures.is_empty(),
        "{folder}: no conclusive proof result: {:?}",
        outcome.crates
    );
    proof.conditional = outcome
        .crates
        .into_iter()
        .filter(|line| matches!(line.standing, Standing::Conditional(_)))
        .collect();
    Ok(proof)
}

fn compare(pair: &stage::Pair, folder: &str, replaced: &BTreeSet<String>) -> Result<Comparison> {
    let baseline = prove(&pair.before, folder).context("baseline")?;
    let candidate = prove(&pair.after, folder).context("candidate")?;
    let status = match (baseline.failures.is_empty(), candidate.failures.is_empty()) {
        (true, true) => "pass",
        (true, false) => "regressed",
        (false, true) => "fixed",
        (false, false) => "still-failing",
    };
    let regressions = candidate
        .failures
        .iter()
        .filter(|site| {
            !baseline
                .failures
                .iter()
                .any(|old| site.same_site(old, replaced))
        })
        .cloned()
        .collect();
    Ok(Comparison {
        status,
        baseline,
        candidate,
        regressions,
    })
}

pub(crate) fn run(command: Audit, limits: Limits) -> Result<ExitCode> {
    ensure!(
        can_prove(),
        "snek audit callers requires a proving host (x86_64-linux, aarch64-linux, aarch64-darwin) with the pinned toolchain and the llvm feature on ARM64"
    );
    ensure!(
        std::env::var_os("SNEK_SEED_CACHE").is_none_or(|it| it.is_empty()),
        "unset SNEK_SEED_CACHE before auditing caller proofs"
    );
    let Audit::Callers {
        against,
        candidate,
        caller_repo,
        libraries,
        json: as_json,
    } = command;
    let repo = Repo::find()?;
    let baseline = stage::Revision::open(&repo, &against)?;
    let candidate = stage::Revision::open(&repo, &candidate)?;
    baseline.check_toolchain(&candidate)?;
    let targets = baseline.targets(&libraries)?;
    let replacements = candidate.replacements(&targets)?;
    let replaced = replacements.iter().map(|it| module_name(it)).collect();
    let mut report = AuditReport {
        schema_version: 1,
        baseline: baseline.commit.clone(),
        candidate: candidate.commit.clone(),
        libraries: targets,
        callers: Vec::new(),
        complete: true,
        ok: true,
    };
    let mut audit = |path: PathBuf, workspace: &stage::Workspace| -> Result<()> {
        let callers = workspace.callers(&baseline, &report.libraries)?;
        ensure!(
            path == std::path::Path::new(".") || !callers.is_empty(),
            "no matching callers in --caller-repo {}",
            path.display()
        );
        let inputs = workspace.freeze(&callers)?;
        let pair = (!inputs.available.is_empty())
            .then(|| workspace.stage(&baseline, &candidate, &inputs, &replacements))
            .transpose()?;
        for folder in callers {
            let result = match inputs.unsupported.get(&folder) {
                Some(why) => Err(anyhow::anyhow!("{why}")),
                None => compare(
                    pair.as_ref().context("missing proof workspaces")?,
                    &folder,
                    &replaced,
                ),
            };
            let verdict = match result {
                Ok(comparison) => {
                    report.complete &=
                        comparison.baseline.omitted == 0 && comparison.candidate.omitted == 0;
                    report.ok &= comparison.regressions.is_empty();
                    Verdict::Compared(Box::new(comparison))
                }
                Err(error) => {
                    report.complete = false;
                    Verdict::Unsupported {
                        status: "unsupported",
                        error: format!("{error:#}"),
                    }
                }
            };
            report.callers.push(Caller {
                repo: path.clone(),
                name: module_name(&folder),
                rattle: workspace.compiler().to_owned(),
                verdict,
            });
        }
        if let Some(pair) = pair {
            tidy(&pair.before.store, limits);
        }
        Ok(())
    };
    audit(".".into(), &baseline.workspace)?;
    let mut seen = BTreeSet::new();
    for path in caller_repo {
        let root = fs::canonicalize(&path).with_context(|| path.display().to_string())?;
        ensure!(
            root != repo.root && seen.insert(root.clone()),
            "duplicate caller repository {}",
            path.display()
        );
        let workspace = stage::Workspace::open(root, Some(&baseline))
            .with_context(|| format!("--caller-repo {}", path.display()))?;
        audit(path, &workspace)?;
    }
    report.ok &= report.complete;
    if as_json {
        println!("{}", json(&report)?);
    } else {
        println!(
            "{} -> {} ({} callers)",
            report.baseline,
            report.candidate,
            report.callers.len()
        );
        for caller in &report.callers {
            let result = match &caller.verdict {
                Verdict::Compared(result) => result,
                Verdict::Unsupported { status, error } => {
                    println!(
                        "{} {} {status}: {error}",
                        caller.repo.display(),
                        caller.name
                    );
                    continue;
                }
            };
            if result.baseline.omitted != 0 || result.candidate.omitted != 0 {
                println!(
                    "  omitted errors: {} baseline, {} candidate",
                    result.baseline.omitted, result.candidate.omitted
                );
            }
            let trust = if result.candidate.conditional.is_empty() {
                ""
            } else {
                " (conditional)"
            };
            println!(
                "{} {} {}{trust}",
                caller.repo.display(),
                caller.name,
                result.status
            );
            if let Some(list) = &result.candidate.unchecked_image_axioms {
                println!("  foreign image unchecked ({})", list.display());
            }
            for line in &result.candidate.conditional {
                if let Standing::Conditional(assumptions) = &line.standing {
                    println!(
                        "  assumes contracts of {}",
                        assumptions
                            .foreign()
                            .iter()
                            .chain(assumptions.axioms())
                            .cloned()
                            .collect::<Vec<_>>()
                            .join(", ")
                    );
                }
            }
            for site in &result.candidate.failures {
                let tag = if result.regressions.contains(site) {
                    "new"
                } else {
                    "existing"
                };
                println!(
                    "  {tag} {}:{} {} {}",
                    site.file,
                    site.line,
                    site.function.as_deref().unwrap_or("-"),
                    site.error
                );
            }
        }
    }
    Ok(if !report.complete {
        ExitCode::from(2)
    } else if report.ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}
