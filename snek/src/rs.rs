//! `snek rs`: Rust, which `mir2rs` makes of proven MIR. Only this module uses `mir2rs`, for `snek test` too, so no edit to it makes a proof stale.

use crate::repo::Repo;
use anyhow::{Result, anyhow, ensure};
use clap::{Args, Subcommand};
use mir2rs::Goal;
use serde::Deserialize;
use serde::de::IntoDeserializer;
use serde::de::value::Error;
use snek::manifest::{Manifest, Runner};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

pub mod bench;
pub mod inspect;
#[cfg(test)]
mod test;

#[derive(Subcommand)]
pub enum Task {
    /// Write the Rust that the build of a program for speed makes of its MIR
    Emit(Emit),
    /// Measure ports through rustc and LLVM beside what they were ported from, with swole
    ///
    /// What is fast here needn't be in Rattle's own binaries, which `snek bench` measures. A speed is measured, and never
    /// proven.
    Bench(bench::Bench),
    /// Show the hot instructions of ports through rustc and LLVM, or what a change did to them, with swole
    ///
    /// Each line of generated Rust comes with the line of Rattle that it was made of, or with its function if that isn't
    /// known.
    Inspect(inspect::Inspect),
    /// List the packages whose tests run on a target, for `cargo test -p`
    Packages {
        /// host, asan, tsan, wasm32, armv7 or simd
        #[arg(value_parser = runner)]
        target: Runner,
        /// Also those by hand around a package that is tested there, which have to build
        #[arg(long)]
        build: bool,
    },
}

#[derive(Args)]
pub struct Emit {
    #[arg(value_name = "CRATE", required_unless_present = "entries")]
    program: Option<String>,
    /// Write it there instead of .tmp/generated/CRATE
    #[arg(long, value_name = "FOLDER", requires = "program")]
    out: Option<PathBuf>,
    /// Make only these functions callable from safe Rust, instead of its [rs]'s exports. Give it again for more
    #[arg(long, value_name = "PATH", requires = "program")]
    export: Vec<String>,
    /// Write what its build for size makes instead
    #[arg(long, requires = "program")]
    size: bool,
    /// Print only the unsafe functions at these paths, and those that they call, of the program whose MIR is on stdin
    #[arg(long, value_name = "PATH", num_args = 1.., conflicts_with = "program")]
    entries: Vec<String>,
}

fn runner(word: &str) -> Result<Runner, String> {
    Runner::deserialize(word.into_deserializer()).map_err(|it: Error| it.to_string())
}

pub fn run(task: Task) -> Result<()> {
    let open = || Repo::find().and_then(|it| Ok((it.manifest()?, it)));
    match task {
        Task::Emit(it) => match it.program {
            Some(program) => {
                let (manifest, repo) = open()?;
                let goal = if it.size { Goal::Size } else { Goal::Speed };
                let exports = Some(&it.export[..]).filter(|it| !it.is_empty());
                emit(&repo, &manifest, &program, it.out, goal, exports)
            }
            None => {
                let mut json = Vec::new();
                std::io::stdin().read_to_end(&mut json)?;
                print!("{}", translate(&json, &it.entries)?);
                Ok(())
            }
        },
        Task::Bench(words) => {
            let (manifest, repo) = open()?;
            let done = bench::run(&repo, &manifest, &words)?;
            if words.json {
                println!("{}", crate::json(&done)?);
            } else {
                print!("{}", done.text()?);
            }
            Ok(())
        }
        Task::Inspect(words) => inspect::run(&words),
        Task::Packages { target, build } => {
            let (manifest, _) = open()?;
            let packages = if build {
                manifest.built_for(target)
            } else {
                manifest.tested_on(target)
            };
            ensure!(!packages.is_empty(), "no snek.toml has this target");
            for it in packages {
                // Crates that ours are compared with have the same names.
                println!("{it}@0.0.0");
            }
            Ok(())
        }
    }
}

/// The Rust of these functions, whose MIR `mirtext program` printed.
fn translate(json: &[u8], entries: &[String]) -> Result<String> {
    let program = rattle_ir::pkg::program(json).map_err(|it| anyhow!(it))?;
    mir2rs::translate(&program, entries).map_err(|it| anyhow!(it))
}

/// The files of a program of Rust around this function, which the driver of `snek bench` adds to a crate.
pub fn program(json: &[u8], entry: &str) -> Result<Vec<(&'static str, String)>> {
    let translated = translate(json, &[entry.to_owned()])?;
    let mut files = vec![
        ("main.rs", snek::bench::MAIN.to_owned()),
        ("mir.rs", translated),
    ];
    files.extend(mir2rs::runtime());
    Ok(files)
}

/// Writes what the build of the crate in this folder makes, for `snek test`.
#[cfg(unix)]
pub fn write(folder: &Path, out: &Path, is_for_size: bool) -> Result<()> {
    let goal = if is_for_size { Goal::Size } else { Goal::Speed };
    mir2rs::write(folder, out, goal, None).map_err(|it| anyhow!(it))
}

fn emit(
    repo: &Repo,
    manifest: &Manifest,
    program: &str,
    out: Option<PathBuf>,
    goal: Goal,
    exports: Option<&[String]>,
) -> Result<()> {
    let folder = repo.root.join("rattle").join(manifest.folder(program)?);
    let out = out.unwrap_or_else(|| repo.root.join(".tmp/generated").join(program));
    fs::create_dir_all(&out)?;
    mir2rs::write(&folder, &out, goal, exports).map_err(|it| anyhow!(it))?;
    println!("wrote {}", shown(&out, &repo.root));
    Ok(())
}

fn shown(path: &Path, root: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .display()
        .to_string()
}
