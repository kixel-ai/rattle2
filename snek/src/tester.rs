//! `snek test`: builds and tests the crates in generated/ and those that use them, on each target. What decides is
//! `snek::testing`, and this does it.

mod attempt;
mod checkout;
mod cli;
mod deciding;
mod environment;
mod miri;
mod passes;
mod process;
mod scratch;
#[cfg(test)]
mod test;

use crate::repo::Repo;
use crate::store::Limits;
use anyhow::{Context, Result, anyhow, ensure};
use attempt::Tester;
use checkout::Checkout;
pub use cli::Words;
use deciding::{GateReport, Part};
use environment::inherited;
use passes::Passes;
use process::Processes;
use scratch::Scratch;
use snek::testing::targets::{Host, Target, Tool};
use snek::testing::workspace::TRANSLATOR;
use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::thread;

fn target_lanes(cpus: usize, job_count: usize) -> usize {
    if job_count == 0 {
        0
    } else {
        cpus.div_euclid(4).max(1).min(job_count)
    }
}

/// What each lane takes at once. All targets of Miri are one, as each of them starts as many interpreters as the whole run may have.
/// It is the first, since it takes the longest.
fn queues<T>(jobs: Vec<T>, is_miri: impl Fn(&T) -> bool) -> Vec<Vec<T>> {
    let (miri, others): (Vec<_>, Vec<_>) = jobs.into_iter().partition(is_miri);
    let others = others.into_iter().map(|it| vec![it]);
    let miri = (!miri.is_empty()).then_some(miri);
    miri.into_iter().chain(others).collect()
}

impl GateReport {
    fn text(&self) -> String {
        if !self.good {
            return format!("{}: FAILED\n{}", self.name, self.problems.join("\n"));
        }
        let summary = &self.summary;
        if self.passed.is_empty() {
            return format!("{summary}. All {} passed before", self.count);
        }
        let did = if self.only_built {
            "built".to_owned()
        } else {
            format!("{} tests of", self.tests)
        };
        let shown: Vec<_> = self.passed.iter().map(Part::to_string).collect();
        let mut text = format!(
            "{summary}. {did} {}. {} others passed before",
            shown.join(", "),
            self.cached
        );
        if self.changed {
            text.push_str(&format!(
                "\n{}: a file changed meanwhile, so none of these passes count for a later run",
                self.name
            ));
        }
        text
    }
}

#[cfg(test)]
use checkout::Written;
#[cfg(test)]
use process::Environment;
#[cfg(test)]
use snek::Digest;
#[cfg(test)]
use snek::testing::targets::named;
#[cfg(test)]
use std::ffi::OsStr;

/// Runs the tests that these words ask for. `caches` is the folder with all caches of this user.
pub fn run(
    words: &Words,
    caches: &Path,
    limits: Limits,
    host: Host,
    rustc: String,
) -> Result<ExitCode> {
    if !words.cargo.is_empty() {
        return cli::run_cargo(words, &host);
    }
    let mut environment = inherited();
    let mut chosen = words.choose(&host, &environment)?;
    let repo = Repo::find()?;
    let cpus = crate::jobs::workers(thread::available_parallelism()?.get())?;
    let has_miri = chosen.targets.iter().any(|it| it.tool == Tool::Miri);
    // Without Miri nothing reads it, and a host whose memory is unknown can still run the rest.
    let interpreters = if has_miri {
        crate::jobs::miri()?.interpreters
    } else {
        1
    };
    let most = queues(chosen.targets.iter().collect(), |it| it.tool == Tool::Miri).len();
    let scratch = Scratch::new(&repo.root, cpus, target_lanes(cpus, most))?;
    scratch.join(&mut environment);
    let folder: PathBuf = scratch.folder.clone();
    let processes = Processes::new(environment, move || scratch::remove(&folder))?;
    let debug = words
        .allow_stale_mir
        .then(|| scratch.folder.join("workspace"));
    let checkout = Checkout::open(&repo, &processes, debug)?;
    words.select_simd128(&mut chosen, checkout.workspace.has_translator())?;
    let packages = deciding::packages(&checkout, &words.crates)?;
    let programs = checkout.programs(&packages)?;
    if !words.allow_stale_mir {
        crate::glue::stage_for_names(&repo, &checkout.manifest, &programs)?;
        crate::ensure_named_fresh(&repo, &checkout.manifest, &programs)?;
    }
    let passes = Passes::new(
        caches.join("snek/tests"),
        words.no_cache || words.allow_stale_mir,
        &checkout,
        &processes,
        &rustc,
        miri::version(&processes, &checkout.root, &chosen.targets)?,
    )?;
    // With more, they slow each other down, and all take a third more CPU time.
    let translators = cpus.div_euclid(4).max(1).min(cpus);
    let tester = Tester {
        checkout: &checkout,
        processes: &processes,
        scratch: &scratch,
        is_arm_linux: host.arch == "aarch64" && host.os == "linux",
        lanes: cpus.div_euclid(8).max(1).min(cpus),
        interpreters,
    };
    if !chosen.skipped.is_empty() {
        let skipped = chosen
            .skipped
            .iter()
            .map(|it| format!("\n  {}: {}", it.0, it.1));
        println!(
            "{} of {} targets are skipped on this host{}",
            chosen.skipped.len(),
            chosen.skipped.len().saturating_add(chosen.targets.len()),
            skipped.collect::<String>()
        );
    }
    let mut jobs = Vec::new();
    for it in &chosen.targets {
        let parts = deciding::parts(&checkout, it, &packages)?;
        if parts.is_empty() {
            let names: Vec<_> = packages.iter().map(String::as_str).collect();
            // Someone who names a target wants a test there.
            let is_asked = words.targets.iter().any(|word| word == it.name);
            ensure!(
                !is_asked && !words.strict_targets,
                "{} has no test of {}",
                it.name,
                names.join(", ")
            );
        } else {
            jobs.push((it, parts));
        }
    }
    ensure!(!jobs.is_empty(), "no tests or builds selected");
    for it in &packages {
        let is_tested = jobs.iter().any(|(_, parts)| {
            parts.contains(&Part::Crate(it.clone()))
                || (it == TRANSLATOR && parts.contains(&Part::Runtime))
                || parts
                    .iter()
                    .any(|part| matches!(part, Part::Refusal(name) if name == it))
        });
        ensure!(is_tested, "none of these targets tests {it}");
    }
    if let Some(target) = chosen.targets.iter().find(|it| it.name == "asan") {
        environment::probe_asan(&processes.environment, &target.environment)?;
    }
    let mut written = BTreeMap::new();
    for is_for_size in [false, true] {
        if jobs.iter().any(|it| it.0.is_for_size() == is_for_size) {
            written.insert(
                is_for_size,
                checkout.translate(is_for_size, translators, &programs, limits)?,
            );
        }
    }
    let gate = |(target, parts): &(&Target, BTreeSet<Part>)| {
        let report = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            deciding::gate(&tester, &passes, target, parts.clone(), &written)
        }))
        .unwrap_or_else(|_| Err(anyhow!("it panicked")))
        .with_context(|| target.name.to_owned());
        if let Ok(report) = &report {
            println!("{}", report.text());
        }
        report
    };
    let queues = queues(jobs, |it| it.0.tool == Tool::Miri);
    let lanes = target_lanes(cpus, queues.len());
    let results = process::each(&queues, lanes, |queue| {
        Ok(queue.iter().map(gate).collect::<Vec<_>>())
    })?;
    passes.forget();
    let (mut is_good, mut broken) = (true, Vec::new());
    for it in results.into_iter().flatten() {
        match it {
            Ok(it) => is_good &= it.good,
            Err(error) => broken.push(format!("{error:#}")),
        }
    }
    std::io::stdout().flush()?;
    ensure!(broken.is_empty(), "{}", broken.join("\n"));
    Ok(if is_good {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}
