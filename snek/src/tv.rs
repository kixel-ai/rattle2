//! Validate the pre-optimization LLVM of a repository's proven MIR packages.

use crate::{Repo, jobs, mir_of, programs};
use anyhow::{Context, Result, anyhow, ensure};
use clap::Args;
use mir2llvm::{NativeTarget, Target};
use mir2llvm_tv::coverage::{self, Run};
use rattle_ir::pkg::Package;
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::process::{Command, ExitCode};

// Z3 takes an unsigned 32-bit timeout in milliseconds.
const MAX_SECONDS: u64 = u32::MAX as u64 / 1000;

#[derive(Args)]
pub struct Task {
    /// Check these [rs] programs, or all in the coverage file or repository
    #[arg(value_name = "CRATE")]
    crates: Vec<String>,
    /// linux-x64, linux-arm64 or wasm32. Repeat or separate with commas
    #[arg(long = "target", value_name = "TARGET", value_parser = target, value_delimiter = ',', default_value = "linux-x64,wasm32")]
    targets: Vec<Target>,
    /// Write tab-separated verdicts and findings
    #[arg(long, value_name = "FILE")]
    report: Option<PathBuf>,
    /// Write unsettled and refuted goals to a new or empty directory
    #[arg(long, value_name = "DIR")]
    dump_smt: Option<PathBuf>,
    /// Time per solver per goal, in seconds. A timeout fails validation
    #[arg(long, value_name = "SECS", default_value_t = coverage::SECONDS, value_parser = clap::value_parser!(u64).range(1..=MAX_SECONDS))]
    timeout: u64,
    /// Require exactly the listed exceptions for each selected path and target
    #[arg(long, value_name = "FILE")]
    coverage: Option<PathBuf>,
}

fn target(name: &str) -> Result<Target, String> {
    match Target::named(name) {
        Ok(
            it @ (Target::Native(NativeTarget::LinuxX64 | NativeTarget::LinuxArm64)
            | Target::Wasm32),
        ) => Ok(it),
        _ => Err(format!(
            "cannot validate target `{name}`, expected linux-x64, linux-arm64 or wasm32"
        )),
    }
}

fn solvers() -> Result<()> {
    for solver in ["z3", "bitwuzla"] {
        let help = || {
            format!(
                "can't run {solver} --version. Install Z3 and Bitwuzla on PATH or use `nix develop .#tv` in snek"
            )
        };
        let output = Command::new(solver)
            .arg("--version")
            .output()
            .with_context(help)?;
        ensure!(output.status.success(), "{}", help());
    }
    Ok(())
}

pub fn run(task: Task) -> Result<ExitCode> {
    solvers()?;
    let repo = Repo::find()?;
    let manifest = repo.manifest()?;
    let mut wanted = BTreeSet::new();
    if task.coverage.is_none() || !task.crates.is_empty() {
        let names: Vec<_> = task
            .crates
            .iter()
            .map(|name| repo.inside(name).unwrap_or(name).to_owned())
            .collect();
        for folder in programs(&manifest, &names)? {
            wanted.insert(repo.path(&folder));
        }
    }
    let run = Run {
        root: &repo.root,
        targets: &task.targets,
        coverage: task.coverage.as_deref(),
        report: task.report.as_deref(),
        dump_smt: task.dump_smt.as_deref(),
        seconds: task.timeout,
        walk_jobs: jobs::workers(usize::MAX)?,
        solver_jobs: jobs::explicit()?,
    };
    let entries = run.select(&wanted).map_err(|it| anyhow!(it))?;
    let ok = run
        .check(&entries, |path| {
            let name = repo
                .inside(path)
                .and_then(|folder| manifest.program_in(folder))
                .ok_or_else(|| format!("{path} is not an [rs] program of this repository"))?;
            let bytes = mir_of(&repo, &manifest, name).map_err(|it| format!("{it:#}"))?;
            Package::read(&bytes)
        })
        .map_err(|it| anyhow!(it))?;
    Ok(if ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}
