//! `snek ffi`: bindings that `snek-ffi` writes for a proven crate, or for a library of several. Only this module uses `snek-ffi`, so no edit to it makes a
//! proof stale.

use crate::repo::Repo;
use anyhow::{Context, Result, anyhow, bail, ensure};
use clap::{Args, ValueEnum};
use snek::manifest::{Manifest, name_of};
use snek_ffi::lock::Lock;
use snek_ffi::rattle::names::Names;
use snek_ffi::{Caller, Files, Library};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq, Eq, ValueEnum)]
enum Language {
    /// The C functions, as Rattle in `rattle/CRATE_c`, and their header
    C,
    /// C++23 over the C ABI, with that
    Cpp,
    /// Go over the C ABI, with that, through cgo
    Go,
    /// Swift over the C ABI, with its Clang module
    Swift,
    /// A CPython extension, which calls the Rust directly
    Python,
}

#[derive(Args)]
pub struct Task {
    /// A proven crate, or the folder of a library of several, which has a library.toml
    #[arg(value_name = "CRATE")]
    program: String,
    /// What to write bindings for
    #[arg(long, value_delimiter = ',', required = true)]
    lang: Vec<Language>,
    /// Write all of it there, instead of the C functions to rattle/ and the rest to .tmp/ffi/CRATE
    #[arg(long, value_name = "FOLDER")]
    out: Option<PathBuf>,
    /// Also write what the crate exports now to its api.json, against which each later run compares it. This refuses a change
    /// that breaks a caller of what that file has
    #[arg(long)]
    lock: bool,
    /// Let it break them
    #[arg(long, requires = "lock")]
    breaking: bool,
}

pub fn run(task: Task) -> Result<()> {
    let repo = Repo::find()?;
    let several = repo.root.join(&task.program);
    let is_several = several.join(snek_ffi::MANIFEST).exists();
    ensure!(
        !is_several || !task.lang.contains(&Language::Python),
        "no Python yet for a library of several crates"
    );
    let manifest = repo.manifest()?;
    let folder = match (is_several, manifest.folder(&task.program)) {
        (true, Ok(_)) => bail!("both a crate and a library are called {}", task.program),
        (true, Err(_)) => several,
        (false, it) => repo.root.join("rattle").join(it?),
    };
    // Git has the C functions, as `snek prove` needs them there.
    let glue = match &task.out {
        Some(out) => out.join("rattle"),
        None => repo.root.join("rattle"),
    };
    let out = (task.out).unwrap_or_else(|| repo.root.join(".tmp/ffi").join(&task.program));
    let read = |caller| snek_ffi::read(&folder, caller).map_err(|it| anyhow!(it));
    let library = read(Caller::C)?;
    locked(
        &folder.join(snek_ffi::lock::FILE),
        &library,
        task.lock,
        task.breaking,
    )?;
    for lang in task.lang {
        match lang {
            Language::C => {
                write(&out, snek_ffi::files(&library))?;
                let names = names(&repo, &manifest, &library)?;
                let files = snek_ffi::crossing(&library, &names).map_err(|it| anyhow!(it))?;
                forget(&glue, &library, &files)?;
                write(&glue, Ok(files))?;
            }
            Language::Cpp => {
                write(&out, snek_ffi::files(&library))?;
                write(&out, snek_ffi::cpp::files(&library))?;
            }
            Language::Go => {
                write(&out, snek_ffi::files(&library))?;
                write(&out, snek_ffi::go::files(&library))?;
            }
            Language::Swift => {
                let swift = snek_ffi::swift::files(&library).map_err(|it| anyhow!(it))?;
                write(&out, snek_ffi::files(&library))?;
                write(&out, Ok(swift))?;
            }
            Language::Python => {
                let paths = snek_ffi::python::Paths {
                    runtime: repo.root.join("snek-python").display().to_string(),
                    crates: repo.root.join("generated").display().to_string(),
                };
                let files = snek_ffi::python::files(&read(Caller::Rust)?, &paths);
                write(&out.join("python"), files)?;
            }
        }
    }
    Ok(())
}

/// How another crate names what these have, and those below them.
fn names(repo: &Repo, manifest: &Manifest, library: &Library) -> Result<Names> {
    let mut names = Names::default();
    let mut folders = BTreeSet::new();
    for name in &library.api.crates {
        let chain = manifest.chain(manifest.folder(name)?);
        folders.extend(chain.with_context(|| format!("no crate is named {name}"))?);
    }
    for it in folders {
        let folder = repo.root.join("rattle").join(&it);
        let added = names.add(name_of(&it), &folder);
        added.map_err(|it| anyhow!(it))?;
    }
    Ok(names)
}

/// Deletes the proofs that an earlier run wrote, if the C functions need none now: Rattle refuses one that it didn't ask for.
fn forget(glue: &Path, library: &Library, files: &Files) -> Result<()> {
    let own = format!(
        "{}/proofs/Invariants.antt",
        snek_ffi::rattle::crate_of(&library.name)
    );
    let path = glue.join(&own);
    if files.iter().any(|it| it.0 == own) || !path.exists() {
        return Ok(());
    }
    let text = fs::read_to_string(&path).with_context(|| path.display().to_string())?;
    ensure!(
        text.starts_with("-- Written by `snek ffi`."),
        "{} isn't of `snek ffi`, which writes none for these functions: move it away",
        path.display()
    );
    fs::remove_file(&path).with_context(|| path.display().to_string())?;
    println!("deleted {}", path.display());
    Ok(())
}

fn write(out: &Path, files: Result<Files, String>) -> Result<()> {
    for (path, text) in files.map_err(|it| anyhow!(it))? {
        let path = out.join(path);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&path, text).with_context(|| path.display().to_string())?;
        println!("wrote {}", path.display());
    }
    Ok(())
}

/// Compares the library with the lock that Git has of it, if any, and writes that anew if asked to.
fn locked(path: &Path, library: &Library, writes: bool, is_breaking: bool) -> Result<()> {
    let now = library.lock();
    if path.exists() && !is_breaking {
        let old = fs::read_to_string(path).with_context(|| path.display().to_string())?;
        let old = Lock::read(&old).map_err(|it| anyhow!(it))?;
        let breaks = old.breaks(&now).map_err(|it| anyhow!(it))?;
        ensure!(
            breaks.is_empty(),
            "this breaks callers of what {} has. Run it with --lock --breaking if it has to:\n{}",
            path.display(),
            breaks.join("\n")
        );
    }
    if writes {
        fs::write(path, now.text().map_err(|it| anyhow!(it))?)
            .with_context(|| path.display().to_string())?;
        println!("wrote {}", path.display());
    }
    Ok(())
}
