//! `snek rs`: Rust, which `mir2rs` makes of proven MIR. Only this module uses `mir2rs`, for `snek test` too, so no edit to it makes a proof stale.

use crate::mir::{self, Kind, Mirs};
use crate::repo::Repo;
use crate::store::Limits;
use anyhow::{Context, Result, anyhow, ensure};
use clap::{Args, Subcommand};
use mir2rs::Goal;
use serde::Deserialize;
use serde::de::IntoDeserializer;
use serde::de::value::Error;
use snek::Digest;
use snek::manifest::{Manifest, Runner};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

pub mod bench;
pub mod cache;
pub mod inspect;
mod package;
#[cfg(test)]
mod test;

#[derive(Subcommand)]
pub enum Task {
    /// Write the Rust that the build of a program for speed makes of its MIR
    ///
    /// It keeps what it wrote in ~/.cache/snek/rs, and takes it from there while the MIR, the snek.toml and snek are the same.
    Emit(Emit),
    /// Write a crate's Rust into src/generated of its package, for `cargo publish`
    ///
    /// The package is the crate's own folder, with a Cargo.toml. What is published then builds without snek. Git should ignore
    /// src/generated. Delete it after, since a build takes it as it is while it is there.
    Materialize {
        #[arg(value_name = "CRATE")]
        program: String,
    },
    /// Pack a package that `materialize` wrote to, and build and test it with no snek and no cache
    VerifyPackage {
        #[arg(value_name = "CRATE")]
        program: String,
    },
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

/// The cache's limits are for what `emit` keeps.
pub fn run(task: Task, limits: Limits) -> Result<()> {
    let open = || Repo::find().and_then(|it| Ok((it.manifest()?, it)));
    match task {
        Task::Emit(it) => match it.program {
            Some(program) => {
                let (manifest, repo) = open()?;
                let goal = if it.size { Goal::Size } else { Goal::Speed };
                let exports = Some(&it.export[..]).filter(|it| !it.is_empty());
                let folder = folder(&repo, &manifest, &program)?;
                let out = it.out;
                let out = out.unwrap_or_else(|| repo.root.join(".tmp/generated").join(&program));
                let (files, _) = rust(&folder, &program, goal, exports, limits)?;
                fs::create_dir_all(&out)?;
                for (name, text) in files {
                    let path = out.join(name);
                    fs::write(&path, text)
                        .with_context(|| format!("can't write {}", path.display()))?;
                }
                println!("wrote {}", shown(&out, &repo.root));
                Ok(())
            }
            None => {
                let mut json = Vec::new();
                std::io::stdin().read_to_end(&mut json)?;
                print!("{}", translate(&json, &it.entries)?);
                Ok(())
            }
        },
        Task::Materialize { program } => {
            let (manifest, repo) = open()?;
            let folder = folder(&repo, &manifest, &program)?;
            let (files, mir) = rust(&folder, &program, Goal::Speed, None, limits)?;
            let out = package::materialize(&folder, &package::packaged(files, mir))?;
            println!("wrote {}", shown(&out, &repo.root));
            Ok(())
        }
        Task::VerifyPackage { program } => {
            let (manifest, repo) = open()?;
            let folder = folder(&repo, &manifest, &program)?;
            let (files, mir) = rust(&folder, &program, Goal::Speed, None, limits)?;
            let size = package::verify(&folder, &package::packaged(files, mir))?;
            println!(
                "tested the package of {program}, which has {size} bytes, without snek. This proves nothing"
            );
            Ok(())
        }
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

fn folder(repo: &Repo, manifest: &Manifest, program: &str) -> Result<PathBuf> {
    Ok(repo.root.join("rattle").join(manifest.folder(program)?))
}

/// The files that `mir2rs` writes for the crate in this folder, from the cache if they are there, and the hash of its MIR.
fn rust(
    folder: &Path,
    program: &str,
    goal: Goal,
    exports: Option<&[String]>,
    limits: Limits,
) -> Result<(cache::Files, Digest)> {
    let mir = mir::committed(folder)?;
    // Any other build of `snek` may translate otherwise.
    let snek = Digest::of(&own_bytes()?);
    let key = || -> Result<Digest> {
        let manifest = folder.join("snek.toml");
        let manifest =
            fs::read(&manifest).with_context(|| format!("can't read {}", manifest.display()))?;
        let goal: &[u8] = match goal {
            Goal::Speed => b"speed",
            Goal::Size => b"size",
        };
        let parts = [mir.as_bytes(), snek.as_bytes(), &manifest, goal];
        let exports = exports.unwrap_or_default().iter().map(|it| it.as_bytes());
        Ok(Digest::of_parts(parts.into_iter().chain(exports)))
    };
    let own = crate::cache()?;
    let (cache, before) = (cache::Cache::new(&own), key()?);
    if let Some(files) = cache.get(before) {
        return Ok((files, mir));
    }
    ensure!(
        Mirs::new(&own, Kind::Mir).path(mir).exists(),
        "this host lacks the MIR of {program}, which `snek fetch {program}` gets"
    );
    let failed = |error| anyhow!("{}: {error}", folder.display());
    let package = mir2rs::package(folder).map_err(failed)?;
    let files = mir2rs::generate(folder, package, goal, exports).map_err(failed)?;
    let files = files.map(|(name, text)| (name.to_owned(), text)).to_vec();
    // An edit meanwhile leaves it open which files these are of.
    ensure!(
        key()? == before && mir::committed(folder)? == mir,
        "{} changed meanwhile",
        folder.display()
    );
    cache.put(before, &files)?;
    cache.collect(limits, SystemTime::now(), false)?;
    Ok((files, mir))
}

/// The bytes of the program that runs. A build may have put another in its place since it started, or none yet, so on Linux it is
/// the kernel that knows it.
fn own_bytes() -> Result<Vec<u8>> {
    let path = if cfg!(target_os = "linux") {
        PathBuf::from("/proc/self/exe")
    } else {
        std::env::current_exe()?
    };
    fs::read(&path).with_context(|| format!("can't read {}", path.display()))
}

fn shown(path: &Path, root: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .display()
        .to_string()
}
