//! `snek parity`, `snek record` and `snek drift`: a port beside what it was ported from.

use crate::repo::Repo;
use crate::upstream;
use anyhow::{Context, Result, bail, ensure};
use clap::Args;
use snek::answers::Wanted;
use snek::cases;
use snek::manifest::{Manifest, Oracle, name_of};
use std::fs::{self, File};
use std::path::Path;
use std::process::{Command, Stdio};

#[cfg(test)]
mod test;

#[derive(Args)]
pub struct Parity {
    /// Those to compare. All that have a `harness` in their snek.toml, without one
    #[arg(value_name = "CRATE")]
    crates: Vec<String>,
    /// How many random inputs of each kind to compare, instead of what the crate's snek.toml says
    #[arg(long)]
    count: Option<u64>,
}

/// Compares each with its original, and says at the end which differ.
pub fn parity(repo: &Repo, words: &Parity) -> Result<()> {
    let manifest = repo.manifest()?;
    let mut failed = Vec::new();
    let chosen = chosen(&manifest, &words.crates)?;
    ensure!(
        !chosen.is_empty(),
        "snek parity matched no crates with an [oracle] harness"
    );
    if words.count.is_some()
        && !words.crates.is_empty()
        && let Some((folder, ..)) = chosen.iter().find(|it| it.1.test.is_some())
    {
        bail!(
            "{} is compared by a test, which takes no --count",
            repo.path(folder)
        );
    }
    for (folder, oracle, harness) in chosen {
        upstream::prepare(&repo.root, &manifest, harness)?;
        eprintln!("comparing {} with {harness}", repo.path(folder));
        let work = Work::Compare(words.count.or(oracle.count));
        let mut command = work.command(&repo.root, folder, oracle, harness)?;
        let status = command.status();
        if !status
            .with_context(|| format!("can't start {command:?}"))?
            .success()
        {
            failed.push(repo.path(folder));
        }
    }
    ensure!(
        failed.is_empty(),
        "no agreement with its original: {}",
        failed.join(", ")
    );
    Ok(())
}

/// Records the inputs of these crates, or of all that have any, with what their originals answer. Each file is written whole, or
/// stays as it was.
pub fn record(repo: &Repo, names: &[String]) -> Result<()> {
    record_on(repo, names, std::env::consts::ARCH, std::env::consts::OS)
}

fn record_on(repo: &Repo, names: &[String], arch: &str, os: &str) -> Result<()> {
    let manifest = repo.manifest()?;
    let selected: Vec<_> = if names.is_empty() {
        manifest
            .crates()
            .filter_map(|folder| Some((folder, recorded(&manifest, folder)?)))
            .collect()
    } else {
        names
            .iter()
            .map(|name| {
                let folder = manifest.folder(name)?;
                let recorded = recorded(&manifest, folder).with_context(|| {
                    format!(
                        "{} has no function that the interpreter runs, and records no `answers`",
                        repo.path(folder)
                    )
                })?;
                Ok((folder, recorded))
            })
            .collect::<Result<_>>()?
    };
    ensure!(
        !selected.is_empty(),
        "snek record matched no crates with interpreter cases or oracle answers"
    );
    let chooser = repo.root.join("record/choose.py");
    let manual = format!(
        "add `FUNCTION HEX miri` lines to {}/CRATE/{} and run `snek prove --write CRATE`",
        repo.crates_dir,
        cases::PATH
    );
    ensure!(
        manifest.root().repository.as_deref() == Some("kixel-ai/snek") && chooser.is_file(),
        "snek record requires a kixel-ai/snek checkout with record/choose.py. Outside it, {manual}"
    );
    ensure!(
        (arch, os) == ("x86_64", "linux"),
        "snek record requires x86-64 Linux, unsupported host {arch}-{os}. Instead, {manual}"
    );
    for (folder, recorded) in selected {
        let mut said = None;
        if let Some((oracle, harness, answers)) = recorded.original {
            upstream::prepare(&repo.root, &manifest, harness)?;
            eprintln!(
                "recording what the original of {} answers",
                repo.path(folder)
            );
            let command = Work::Record.command(&repo.root, folder, oracle, harness)?;
            let new = repo.root.join(".tmp").join(name_of(harness));
            let new = new.join(name_of(folder)).with_extension("answers");
            write_whole(command, &new)?;
            if answers == cases::PATH {
                said = Some(new);
            } else {
                let file = repo.folder(folder).join(answers);
                let is_new = fs::read(&file).ok() != Some(fs::read(&new)?);
                fs::rename(&new, &file)?;
                let state = if is_new {
                    "new answers"
                } else {
                    "the same answers as before"
                };
                println!("{}/{answers} has {state}", repo.path(folder));
            }
        }
        if let Some((package, wanted)) = recorded.program {
            let mut choose = Command::new("python3");
            choose.arg("-I").arg(&chooser);
            choose.args([folder, package]).arg(said.unwrap_or_default());
            choose
                .args(cases::functions(&wanted))
                .current_dir(&repo.root);
            let status = choose.status();
            let status = status.with_context(|| format!("can't start {choose:?}"))?;
            ensure!(
                status.success(),
                "no cases were chosen for {}",
                repo.path(folder)
            );
        }
    }
    Ok(())
}

/// What is recorded of a crate.
struct Recorded<'a> {
    /// The original's harness, and the file in the crate's folder with what it answers.
    original: Option<(&'a Oracle, &'a str, &'a str)>,
    /// The package in Rust of what the interpreter runs.
    program: Option<(&'a str, Wanted)>,
}

fn recorded<'a>(manifest: &'a Manifest, folder: &str) -> Option<Recorded<'a>> {
    let original = manifest.oracle(folder).and_then(|oracle| {
        let answers = oracle.answers.as_deref()?;
        Some((oracle, oracle.harness.as_deref()?, answers))
    });
    let program = manifest.programs().find(|it| it.1 == folder);
    let program = program.and_then(|(package, _)| {
        let wanted = manifest.wanted(folder)?;
        (!wanted.interpreted.is_empty()).then_some((package, wanted))
    });
    (original.is_some() || program.is_some()).then_some(Recorded { original, program })
}

/// Fails if a file that we port changed, or is gone.
pub fn drift(repo: &Repo, names: &[String]) -> Result<()> {
    let manifest = repo.manifest()?;
    let folders: Result<Vec<_>, _> = names.iter().map(|it| manifest.folder(it)).collect();
    let folders = folders?;
    let files = manifest.ported();
    let files: Vec<_> = files
        .filter(|it| folders.is_empty() || folders.contains(&it.folder))
        .collect();
    ensure!(!files.is_empty(), "none of these ports any file");
    let lines = upstream::drift(&repo.root, &manifest, &files)?;
    for it in &lines {
        println!("{it}");
    }
    ensure!(
        lines.is_empty(),
        "{} of the {} files changed that we ported",
        lines.len(),
        files.len()
    );
    println!("none of the {} files changed that we ported", files.len());
    Ok(())
}

/// These crates, or all that have a harness, each with it.
fn chosen<'a>(
    manifest: &'a Manifest,
    names: &[String],
) -> Result<Vec<(&'a str, &'a Oracle, &'a str)>> {
    let harness = |folder| {
        let oracle = manifest.oracle(folder)?;
        Some((folder, oracle, oracle.harness.as_deref()?))
    };
    if names.is_empty() {
        return Ok(manifest.crates().filter_map(harness).collect());
    }
    let found = names.iter().map(|name| {
        let folder = manifest.folder(name)?;
        harness(folder).with_context(|| {
            format!(
                "the snek.toml of {} has no [oracle] with a `harness`",
                manifest.path(folder)
            )
        })
    });
    found.collect()
}

/// What a harness is asked for.
#[derive(Debug, Clone, Copy)]
enum Work {
    /// To compare this many random inputs of each kind.
    Compare(Option<u64>),
    /// To print what the original answers.
    Record,
}

impl Work {
    fn command(self, root: &Path, folder: &str, oracle: &Oracle, harness: &str) -> Result<Command> {
        let package = root.join(harness).join("Cargo.toml");
        let mut command = if let Some(test) = &oracle.test {
            let mut cargo = Command::new("cargo");
            cargo.arg("test").arg("--manifest-path").arg(package);
            cargo.args(["--test", test]);
            cargo
        } else if package.exists() {
            let mut cargo = Command::new("cargo");
            let profile = oracle.profile.as_deref().unwrap_or("fuzz");
            cargo.args(["run", "--profile", profile, "--manifest-path"]);
            cargo.arg(package).arg("--");
            cargo
        } else {
            let mut script = Command::new("bash");
            script.arg(root.join(harness).join("run.sh"));
            script
        };
        if oracle.test.is_none() {
            let name = name_of(folder);
            match self {
                Work::Compare(count) => {
                    let count = count.with_context(|| {
                        format!("the [oracle] of `{folder}` has no `count`; give --count")
                    })?;
                    command.args(["compare", name, &count.to_string()]);
                }
                Work::Record => {
                    command.args(["record", name]);
                }
            }
        }
        command.current_dir(root);
        Ok(command)
    }
}

/// Has a new file hold what the command prints.
fn write_whole(mut command: Command, new: &Path) -> Result<()> {
    fs::create_dir_all(new.parent().context("oracle output has no parent")?)?;
    let status = command.stdout(Stdio::from(File::create(new)?)).status();
    let status = status.with_context(|| format!("can't start {command:?}"))?;
    ensure!(
        status.success(),
        "{command:?} failed, so nothing was written"
    );
    ensure!(
        fs::metadata(new)?.len() > 0,
        "{command:?} printed nothing, so nothing was written"
    );
    Ok(())
}
