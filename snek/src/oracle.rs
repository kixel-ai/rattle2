//! `snek parity`, `snek record` and `snek drift`: a port beside what it was ported from.

use crate::repo::Repo;
use crate::upstream;
use anyhow::{Context, Result, bail, ensure};
use clap::Args;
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

/// Writes what the originals answer into the crates' folders. Each file is written whole, or stays as it was.
pub fn record(repo: &Repo, names: &[String]) -> Result<()> {
    let manifest = repo.manifest()?;
    for (folder, oracle, harness) in chosen(&manifest, names)? {
        let Some(answers) = &oracle.answers else {
            let shown = repo.path(folder);
            ensure!(names.is_empty(), "{shown} records no `answers`");
            continue;
        };
        upstream::prepare(&repo.root, &manifest, harness)?;
        eprintln!(
            "recording what the original of {} answers",
            repo.path(folder)
        );
        let command = Work::Record.command(&repo.root, folder, oracle, harness)?;
        let new = repo.root.join(".tmp").join(name_of(harness));
        let file = repo.folder(folder).join(answers);
        match write_whole(
            command,
            &new.join(name_of(folder)).with_extension("answers"),
            &file,
        )? {
            true => {
                // A library's answers are for the tests of the programs above it.
                let answers = format!("{}/{answers}", repo.path(folder));
                let mut programs = Vec::new();
                for (_, program) in manifest.programs() {
                    if manifest.answers(program)?.contains(&answers) {
                        programs.push(name_of(program));
                    }
                }
                println!(
                    "{folder} has new answers. Run `snek prove --write --affected {}`",
                    programs.join(" ")
                );
            }
            false => println!("{folder} has the same answers as before"),
        }
    }
    Ok(())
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

/// Has the file hold what the command prints if that succeeds, and says whether that is new. `new` is a file beside it until then.
fn write_whole(mut command: Command, new: &Path, file: &Path) -> Result<bool> {
    let status = command.stdout(Stdio::from(File::create(new)?)).status();
    let status = status.with_context(|| format!("can't start {command:?}"))?;
    ensure!(
        status.success(),
        "{command:?} failed, so nothing was written"
    );
    let answers = fs::read(new)?;
    ensure!(
        !answers.is_empty(),
        "{command:?} printed nothing, so nothing was written"
    );
    let is_new = fs::read(file).ok().as_ref() != Some(&answers);
    fs::rename(new, file)?;
    Ok(is_new)
}
