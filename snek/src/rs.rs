//! `snek rs`: Rust, which `mir2rs` makes of proven MIR. Only this module uses `mir2rs`, for `snek test` too, so no edit to it makes a proof stale.

use crate::mir::{self, Kind, Mirs};
use crate::repo::Repo;
use crate::store::Limits;
use anyhow::{Context, Result, anyhow, bail, ensure};
use clap::{Args, Subcommand};
use mir2rs::Goal;
use rattle_lower::library::{Library, MANIFEST};
use serde::Deserialize;
use serde::de::IntoDeserializer;
use serde::de::value::Error;
use snek::Digest;
use snek::manifest::{Manifest, Runner};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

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
    programs: Vec<String>,
    /// Write it there instead of .tmp/generated/CRATE (for multiple crates, writes into FOLDER/CRATE)
    #[arg(long, value_name = "FOLDER", requires = "programs")]
    out: Option<PathBuf>,
    /// Make only these functions callable from safe Rust, instead of its [rs]'s exports. Give it again for more
    #[arg(long, value_name = "PATH", requires = "programs")]
    export: Vec<String>,
    /// Write what its build for size makes instead
    #[arg(long, requires = "programs")]
    size: bool,
    /// Allow translating stale MIR for local debugging. Materialization and
    /// package verification never accept this bypass.
    #[arg(long)]
    allow_stale_mir: bool,
    /// Print only the unsafe functions at these paths, and those that they call, of the program whose MIR is on stdin
    #[arg(long, value_name = "PATH", num_args = 1.., conflicts_with = "programs")]
    entries: Vec<String>,
}

fn runner(word: &str) -> Result<Runner, String> {
    Runner::deserialize(word.into_deserializer()).map_err(|it: Error| it.to_string())
}

/// The cache's limits are for what `emit` keeps.
pub fn run(task: Task, limits: Limits) -> Result<()> {
    let open = || Repo::find().and_then(|it| Ok((it.manifest()?, it)));
    match task {
        Task::Emit(it) => match it.programs.as_slice() {
            [] => {
                let mut json = Vec::new();
                std::io::stdin().read_to_end(&mut json)?;
                print!("{}", translate(&json, &it.entries)?);
                Ok(())
            }
            [program] => {
                let (manifest, repo) = open()?;
                let goal = if it.size { Goal::Size } else { Goal::Speed };
                let exports = Some(&it.export[..]).filter(|it| !it.is_empty());
                let target = target(&repo, &manifest, program)?;
                stage_generated(&repo, &manifest, &target)?;
                if !it.allow_stale_mir {
                    fresh_target(&repo, &manifest, &target)?;
                }
                let (out, files) = match target {
                    Target::Crate { folder } => {
                        let out = it
                            .out
                            .unwrap_or_else(|| repo.root.join(".tmp/generated").join(program));
                        let files = rust(&folder, program, goal, exports, Some(limits))?.files;
                        (out, files)
                    }
                    Target::Library { folder, name } => {
                        ensure!(
                            exports.is_none(),
                            "--export cannot be used with a library.toml folder; its manifest selects the exports"
                        );
                        let out = it
                            .out
                            .unwrap_or_else(|| repo.root.join(".tmp/generated").join(name));
                        (out, library_rust(&folder, goal, Some(limits))?)
                    }
                };
                write_output(&out, &files)?;
                println!("wrote {}", shown(&out, &repo.root));
                Ok(())
            }
            programs => {
                ensure!(
                    it.export.is_empty(),
                    "--export cannot be used with multiple crates"
                );
                let (manifest, repo) = open()?;
                let goal = if it.size { Goal::Size } else { Goal::Speed };
                emit_many(
                    &repo,
                    &manifest,
                    programs,
                    it.out.as_deref(),
                    goal,
                    it.allow_stale_mir,
                    limits,
                )
            }
        },
        Task::Materialize { program } => {
            let (manifest, repo) = open()?;
            let Target::Crate { folder } = target(&repo, &manifest, &program)? else {
                bail!(
                    "{program} is a library.toml folder; snek rs materialize only accepts a single crate"
                )
            };
            let target = Target::Crate { folder };
            stage_generated(&repo, &manifest, &target)?;
            let Target::Crate { folder } = target else {
                unreachable!()
            };
            crate::ensure_named_fresh(&repo, &manifest, std::slice::from_ref(&program))?;
            let made = rust(&folder, &program, Goal::Speed, None, Some(limits))?;
            let out = package::materialize(&folder, &package::packaged(made, TRANSLATOR)?)?;
            println!("wrote {}", shown(&out, &repo.root));
            Ok(())
        }
        Task::VerifyPackage { program } => {
            let (manifest, repo) = open()?;
            let Target::Crate { folder } = target(&repo, &manifest, &program)? else {
                bail!(
                    "{program} is a library.toml folder; snek rs verify-package only accepts a single crate"
                )
            };
            let target = Target::Crate { folder };
            stage_generated(&repo, &manifest, &target)?;
            let Target::Crate { folder } = target else {
                unreachable!()
            };
            crate::ensure_named_fresh(&repo, &manifest, std::slice::from_ref(&program))?;
            let made = rust(&folder, &program, Goal::Speed, None, Some(limits))?;
            let size = package::verify(&folder, &package::packaged(made, TRANSLATOR)?)?;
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
            done.gate(&words)?;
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

/// Replace the whole output directory together, and leave no files from an
/// earlier translation in it.
fn write_output(out: &Path, files: &cache::Files) -> Result<()> {
    let parent = out.parent().context("an output folder has no parent")?;
    fs::create_dir_all(parent)?;
    let _lock = crate::store::output_lock(out)?;
    const OWNED: [&str; 6] = ["api.rs", "lib.rs", "mir.rs", "mir.map", "rt.rs", "simd.rs"];
    if out.exists() {
        ensure!(out.is_dir(), "{} is not an output folder", out.display());
        for entry in fs::read_dir(out)? {
            let entry = entry?;
            let owned = entry
                .file_name()
                .to_str()
                .is_some_and(|name| OWNED.contains(&name));
            let stale_generated = !owned
                && entry.file_type()?.is_file()
                && fs::read_to_string(entry.path()).is_ok_and(|text| {
                    text.starts_with("// Written by mir2rs.")
                        || text.starts_with("// Generated by snek from proven Rattle MIR")
                });
            ensure!(
                owned || stale_generated,
                "{} contains files that snek rs emit does not own",
                out.display()
            );
        }
    }
    let new = tempfile::tempdir_in(parent)?;
    for (name, text) in files {
        let path = new.path().join(name);
        fs::write(&path, text).with_context(|| format!("can't write {}", path.display()))?;
    }
    if out.exists() {
        let old = tempfile::tempdir_in(parent)?;
        fs::rename(out, old.path().join("previous"))?;
        if let Err(error) = fs::rename(new.path(), out) {
            // Restore the original on a failed replacement.
            fs::rename(old.path().join("previous"), out)?;
            return Err(error).with_context(|| format!("can't replace {}", out.display()));
        }
    } else {
        fs::rename(new.path(), out)?;
    }
    Ok(())
}

fn fresh_target(repo: &Repo, manifest: &Manifest, target: &Target) -> Result<()> {
    match target {
        Target::Crate { folder } => {
            let relative = folder
                .strip_prefix(&repo.root)
                .context("crate is outside the repository")?;
            let name = relative
                .to_str()
                .context("crate folder isn't UTF-8")?
                .to_owned();
            crate::ensure_named_fresh(repo, manifest, std::slice::from_ref(&name))
        }
        Target::Library { folder, .. } => {
            let text = fs::read_to_string(folder.join(MANIFEST))?;
            let listed: LibraryManifest = toml::from_str(&text)?;
            let names: Vec<_> = listed.crates.into_iter().map(|it| it.name).collect();
            crate::ensure_named_fresh(repo, manifest, &names)
        }
    }
}

/// The Rust of these functions, whose MIR `mirtext program` printed.
fn translate(json: &[u8], entries: &[String]) -> Result<String> {
    let program = rattle_ir::pkg::program(json).map_err(|it| anyhow!(it))?;
    mir2rs::translate_for_testing(&program, entries).map_err(|it| anyhow!(it))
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
    cache::Cache::new(&crate::cache()?).tidy(limits)
}

enum Target {
    Crate { folder: PathBuf },
    Library { folder: PathBuf, name: String },
}

fn target_names(repo: &Repo, target: &Target) -> Result<Vec<String>> {
    match target {
        Target::Crate { folder } => {
            let relative = folder
                .strip_prefix(&repo.root)
                .context("crate is outside the repository")?;
            Ok(vec![
                relative
                    .to_str()
                    .context("crate folder isn't UTF-8")?
                    .to_owned(),
            ])
        }
        Target::Library { folder, .. } => {
            let text = fs::read_to_string(folder.join(MANIFEST))?;
            let listed: LibraryManifest = toml::from_str(&text)?;
            Ok(listed.crates.into_iter().map(|it| it.name).collect())
        }
    }
}

fn emit_many(
    repo: &Repo,
    manifest: &Manifest,
    programs: &[String],
    out_root: Option<&Path>,
    goal: Goal,
    allow_stale_mir: bool,
    limits: Limits,
) -> Result<()> {
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicUsize, Ordering};

    let mut resolved = Vec::with_capacity(programs.len());
    let mut all_names = Vec::new();
    for program in programs {
        let found = target(repo, manifest, program)?;
        all_names.extend(target_names(repo, &found)?);
        resolved.push((program.as_str(), found));
    }
    crate::glue::stage_for_names(repo, manifest, &all_names)?;
    if !allow_stale_mir {
        crate::ensure_named_fresh(repo, manifest, &all_names)?;
    }
    let models = rattle_lower::library::config::model_only_in(&repo.root)
        .map_err(|it| anyhow!(it))?
        .join(" ");
    let workers = crate::jobs::workers(16)?.min(resolved.len().max(1));
    let next = AtomicUsize::new(0);
    let results: Mutex<Vec<(usize, Result<PathBuf>)>> = Mutex::new(Vec::with_capacity(resolved.len()));
    std::thread::scope(|scope| {
        for _ in 0..workers {
            let resolved = &resolved;
            let next = &next;
            let results = &results;
            let models = &models;
            scope.spawn(move || {
                loop {
                    let index = next.fetch_add(1, Ordering::Relaxed);
                    let Some((program, target)) = resolved.get(index) else {
                        return;
                    };
                    let outcome = (|| -> Result<PathBuf> {
                        let (out, files) = match target {
                            Target::Crate { folder } => {
                                let out = match out_root {
                                    Some(base) => base.join(program),
                                    None => repo.root.join(".tmp/generated").join(program),
                                };
                                let files = rust_with_models(
                                    folder,
                                    program,
                                    goal,
                                    None,
                                    None,
                                    Some(models.as_str()),
                                )?
                                .files;
                                (out, files)
                            }
                            Target::Library { folder, name } => {
                                let out = match out_root {
                                    Some(base) => base.join(name),
                                    None => repo.root.join(".tmp/generated").join(name),
                                };
                                (out, library_rust(folder, goal, None)?)
                            }
                        };
                        write_output(&out, &files)?;
                        Ok(out)
                    })()
                    .with_context(|| format!("mir2rs refuses {program}"));
                    results
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner)
                        .push((index, outcome));
                }
            });
        }
    });
    let mut results = results
        .into_inner()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    results.sort_by_key(|(index, _)| *index);
    let mut errors = Vec::new();
    let mut outputs = Vec::with_capacity(results.len());
    for (_, outcome) in results {
        match outcome {
            Ok(out) => outputs.push(out),
            Err(error) => errors.push(format!("{error:#}")),
        }
    }
    ensure!(errors.is_empty(), "{}", errors.join("\n"));
    tidy(limits)?;
    for out in outputs {
        println!("wrote {}", shown(&out, &repo.root));
    }
    Ok(())
}

fn stage_generated(repo: &Repo, manifest: &Manifest, target: &Target) -> Result<()> {
    let names = target_names(repo, target)?;
    crate::glue::stage_for_names(repo, manifest, &names)
}

#[derive(Deserialize)]
struct LibraryHeader {
    name: String,
}

/// Resolve a crate name or a repository-relative folder containing `library.toml`.
fn target(repo: &Repo, manifest: &Manifest, program: &str) -> Result<Target> {
    let library = repo.root.join(program);
    let is_library = library.join(MANIFEST).is_file();
    let crate_folder = manifest.folder(program).ok();
    ensure!(
        !(is_library && crate_folder.is_some()),
        "both a crate and a library are called {program}"
    );
    if is_library {
        let path = library.join(MANIFEST);
        let text =
            fs::read_to_string(&path).with_context(|| format!("can't read {}", path.display()))?;
        let header: LibraryHeader =
            toml::from_str(&text).with_context(|| format!("can't read {}", path.display()))?;
        return Ok(Target::Library {
            folder: library,
            name: header.name,
        });
    }
    Ok(Target::Crate {
        folder: repo
            .folder(crate_folder.with_context(|| format!("unknown crate or library {program}"))?),
    })
}

#[derive(Deserialize)]
struct LibraryManifest {
    crates: Vec<ListedCrate>,
}

#[derive(Deserialize)]
struct ListedCrate {
    #[serde(rename = "crate")]
    name: String,
}

struct LibraryCrate {
    name: String,
    manifest: Vec<u8>,
    mir: Option<Digest>,
    trusted: String,
}

/// Read the bytes that decide a library translation, resolving every listed crate before invoking
/// `Library::read`. A listed crate may lack its own MIR when another proof contains its items.
fn library_inputs(folder: &Path) -> Result<(Vec<u8>, Vec<LibraryCrate>)> {
    let manifest_path = folder.join(MANIFEST);
    let library = fs::read(&manifest_path)
        .with_context(|| format!("can't read {}", manifest_path.display()))?;
    let listed: LibraryManifest = toml::from_slice(&library)
        .with_context(|| format!("can't read {}", manifest_path.display()))?;
    let mut crates = Vec::with_capacity(listed.crates.len());
    for listed in listed.crates {
        let folder = rattle_lower::library::config::named(folder, &listed.name)
            .map_err(|error| anyhow!(error))?;
        let manifest_path = folder.join("snek.toml");
        let manifest = fs::read(&manifest_path)
            .with_context(|| format!("can't read {}", manifest_path.display()))?;
        let hash = folder.join("mir").join(mir::HASH_FILE);
        let mir = hash
            .is_file()
            .then(|| mir::committed(&folder))
            .transpose()?;
        crates.push(LibraryCrate {
            name: listed.name,
            manifest,
            mir,
            trusted: trusted(&folder)?,
        });
    }
    Ok((library, crates))
}

fn library_key(library: &[u8], crates: &[LibraryCrate], goal: Goal) -> Digest {
    let word: &[u8] = match goal {
        Goal::Speed => b"speed",
        Goal::Size => b"size",
    };
    let mut parts: Vec<Vec<u8>> = vec![
        b"snek-rs-library-v2".to_vec(),
        library.to_vec(),
        TRANSLATOR.as_bytes().to_vec(),
        word.to_vec(),
    ];
    for it in crates {
        parts.push(b"crate".to_vec());
        parts.push(it.name.as_bytes().to_vec());
        parts.push(it.manifest.clone());
        parts.push(it.trusted.as_bytes().to_vec());
        if let Some(mir) = it.mir {
            parts.push(b"mir".to_vec());
            parts.push(mir.as_bytes().to_vec());
        } else {
            parts.push(b"no-mir".to_vec());
        }
    }
    Digest::of_parts(parts.iter().map(Vec::as_slice))
}

/// The files that `mir2rs` writes for a `library.toml` folder, with one cache entry for all crates.
fn library_rust(folder: &Path, goal: Goal, limits: Option<Limits>) -> Result<cache::Files> {
    let (library_manifest, crates) = library_inputs(folder)?;
    let key = library_key(&library_manifest, &crates, goal);
    let own = crate::cache()?;
    let cache = cache::Cache::new(&own);
    if let Some(files) = cache.get(key) {
        return Ok(files);
    }
    let mirs = Mirs::new(&own, Kind::Mir);
    let missing: Vec<_> = crates
        .iter()
        .filter_map(|it| {
            it.mir
                .filter(|mir| !mirs.path(*mir).exists())
                .map(|_| it.name.as_str())
        })
        .collect();
    ensure!(
        missing.is_empty(),
        "this host lacks the MIR of {}, which `snek fetch {}` gets",
        missing.join(", "),
        missing.join(" ")
    );
    let library = Library::read(folder).map_err(|error| anyhow!(error))?;
    let files = mir2rs::files(&library, goal).map_err(|error| anyhow!(error))?;
    let files = files
        .into_iter()
        .map(|(name, text)| (name.to_owned(), text))
        .collect();
    // An edit meanwhile leaves it open which files these are of.
    let (again, crates_again) = library_inputs(folder)?;
    ensure!(
        library_key(&again, &crates_again, goal) == key,
        "{} changed meanwhile",
        folder.display()
    );
    cache.put(key, &files)?;
    if let Some(limits) = limits {
        cache.tidy(limits)?;
    }
    Ok(files)
}

/// What else decides whether a crate has a translation: the contracts of its stand-ins, and which crates are `model-only`. An edit of
/// either may refuse one that the cache has.
fn trusted(folder: &Path) -> Result<String> {
    trusted_with_models(folder, None)
}

fn trusted_with_models(folder: &Path, precomputed_models: Option<&str>) -> Result<String> {
    let axioms = folder.join(rattle_lower::stand_ins::AXIOMS);
    let axioms = match axioms.exists() {
        true => Digest::of(&fs::read(axioms)?).to_string(),
        false => "none".to_owned(),
    };
    let models = match precomputed_models {
        Some(models) => models.to_owned(),
        None => rattle_lower::library::config::model_only(folder)
            .map_err(|it| anyhow!(it))?
            .join(" "),
    };
    Ok(format!("{axioms} {models}"))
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
    rust_with_models(folder, program, goal, exports, limits, None)
}

fn rust_with_models(
    folder: &Path,
    program: &str,
    goal: Goal,
    exports: Option<&[String]>,
    limits: Option<Limits>,
    precomputed_models: Option<&str>,
) -> Result<Made> {
    let mir = mir::committed(folder)?;
    let path = folder.join("snek.toml");
    let read =
        || fs::read_to_string(&path).with_context(|| format!("can't read {}", path.display()));
    let manifest = read()?;
    let trusted = trusted_with_models(folder, precomputed_models)?;
    let word: &[u8] = match goal {
        Goal::Speed => b"speed",
        Goal::Size => b"size",
    };
    let parts = [
        mir.as_bytes(),
        TRANSLATOR.as_bytes(),
        manifest.as_bytes(),
        trusted.as_bytes(),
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
    let package = mir2rs::load(folder).map_err(failed)?;
    let files = mir2rs::generate(package, goal, exports).map_err(failed)?;
    let files = files.map(|(name, text)| (name.to_owned(), text)).to_vec();
    // An edit meanwhile leaves it open which files these are of.
    ensure!(
        read()? == manifest
            && mir::committed(folder)? == mir
            && self::trusted(folder)? == trusted,
        "{} changed meanwhile",
        folder.display()
    );
    cache.put(key, &files)?;
    if let Some(limits) = limits {
        cache.tidy(limits)?;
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
