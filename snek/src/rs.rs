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
pub(crate) use crate::rs_cache as cache;
#[cfg(test)]
#[path = "rs/cache/test.rs"]
mod cache_test;
pub mod inspect;
mod package;
#[cfg(test)]
mod test;

/// The hash of all that decides the Rust besides a crate's MIR and `snek.toml`, which `build.rs` computes.
const TRANSLATOR: &str = env!("SNEK_TRANSLATOR_DIGEST");

#[derive(Subcommand)]
pub enum Task {
    /// Write the Rust that the build of a program for speed makes of its MIR
    ///
    /// It keeps what it wrote in ~/.cache/snek/rs, and takes it from there while the MIR, the snek.toml and the translator are the same.
    Emit(Emit),
    /// Write a crate's Rust into src/generated of its package, for `cargo publish`
    ///
    /// The package is the crate's own folder, with a Cargo.toml. What is published then builds without snek. Git should ignore
    /// src/generated. Delete it after, since a build takes it while it is there, and fails once it is stale.
    Materialize {
        #[arg(value_name = "CRATE")]
        program: String,
    },
    /// Pack a package that `materialize` wrote to, and build and test it with no snek and no cache
    VerifyPackage {
        #[arg(value_name = "CRATE")]
        program: String,
    },
    /// Print the hash of the translator to Rust in this snek, and then the path of this snek
    ///
    /// The build of a package compares it with that in src/generated. It reads no MIR.
    TranslatorDigest,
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
                let files = rust(&folder, &program, goal, exports, Some(limits))?.files;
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
            let made = rust(&folder, &program, Goal::Speed, None, Some(limits))?;
            let out = package::materialize(&folder, &package::packaged(made, TRANSLATOR))?;
            println!("wrote {}", shown(&out, &repo.root));
            Ok(())
        }
        Task::VerifyPackage { program } => {
            let (manifest, repo) = open()?;
            let folder = folder(&repo, &manifest, &program)?;
            let made = rust(&folder, &program, Goal::Speed, None, Some(limits))?;
            let size = package::verify(&folder, &package::packaged(made, TRANSLATOR))?;
            println!(
                "tested the package of {program}, which has {size} bytes, without snek. This proves nothing"
            );
            Ok(())
        }
        Task::TranslatorDigest => {
            println!("{TRANSLATOR}\n{}", std::env::current_exe()?.display());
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

/// Gets the cached Rust for a crate without writing it into a per-run directory.
#[cfg(unix)]
pub fn cached_files(folder: &Path, program: &str, is_for_size: bool) -> Result<cache::Files> {
    let goal = if is_for_size { Goal::Size } else { Goal::Speed };
    Ok(rust(folder, program, goal, None, None)?.files)
}

pub fn tidy(limits: Limits) -> Result<()> {
    cache::Cache::new(&crate::cache()?).collect(limits, SystemTime::now(), false)?;
    Ok(())
}

fn folder(repo: &Repo, manifest: &Manifest, program: &str) -> Result<PathBuf> {
    Ok(repo.folder(manifest.folder(program)?))
}

/// The files that `mir2rs` writes for a crate, and what they are of.
struct Made {
    files: cache::Files,
    /// The hash of its MIR.
    mir: Digest,
    /// The text of its `snek.toml`.
    manifest: String,
}

/// What `mir2rs` writes for the crate in this folder, from the cache if it is there.
fn rust(
    folder: &Path,
    program: &str,
    goal: Goal,
    exports: Option<&[String]>,
    limits: Option<Limits>,
) -> Result<Made> {
    let mir = mir::committed(folder)?;
    let path = folder.join("snek.toml");
    let read =
        || fs::read_to_string(&path).with_context(|| format!("can't read {}", path.display()));
    let manifest = read()?;
    let word: &[u8] = match goal {
        Goal::Speed => b"speed",
        Goal::Size => b"size",
    };
    let parts = [
        mir.as_bytes(),
        TRANSLATOR.as_bytes(),
        manifest.as_bytes(),
        word,
    ];
    let words = exports.unwrap_or_default().iter().map(|it| it.as_bytes());
    let key = Digest::of_parts(parts.into_iter().chain(words));
    let own = crate::cache()?;
    let cache = cache::Cache::new(&own);
    if let Some(files) = cache.get(key) {
        return Ok(Made {
            files,
            mir,
            manifest,
        });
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
        read()? == manifest && mir::committed(folder)? == mir,
        "{} changed meanwhile",
        folder.display()
    );
    cache.put(key, &files)?;
    if let Some(limits) = limits {
        cache.collect(limits, SystemTime::now(), false)?;
    }
    Ok(Made {
        files,
        mir,
        manifest,
    })
}

fn shown(path: &Path, root: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .display()
        .to_string()
}
