//! `snek ffi`: bindings that `snek-ffi` writes for a proven crate, or for a library of several. Only this module uses `snek-ffi`, so no edit to it makes a
//! proof stale.

use crate::bundle;
use crate::repo::Repo;
use anyhow::{Context, Result, anyhow, bail, ensure};
use clap::{Args, ValueEnum};
use snek_ffi::lock::Lock;
use snek_ffi::{Files, Goal, Library};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq, Eq, ValueEnum)]
enum Language {
    /// The C ABI and its header
    C,
    /// C++23 over the C ABI, with that
    Cpp,
    /// Go over the C ABI, with that, through cgo
    Go,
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
    /// Write them there instead of .tmp/ffi/CRATE
    #[arg(long, value_name = "FOLDER")]
    out: Option<PathBuf>,
    /// Also write what the crate exports now to its api.json, against which each later run compares it. This refuses a change
    /// that breaks a caller of what that file has
    #[arg(long)]
    lock: bool,
    /// Let it break them
    #[arg(long, requires = "lock")]
    breaking: bool,
    /// Have the Rust be for size, if this writes it: of a library of several crates, or of a crate that no folder of generated/ is of
    #[arg(long)]
    size: bool,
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
        (false, it) => repo.folder(it?),
    };
    let out = (task.out).unwrap_or_else(|| repo.root.join(".tmp/ffi").join(&task.program));
    let library = snek_ffi::read(&folder).map_err(|it| anyhow!(it))?;
    locked(
        &folder.join(snek_ffi::lock::FILE),
        &library,
        task.lock,
        task.breaking,
    )?;
    // The package of the crate's Rust, which a repository can have, as ours does, and which this writes otherwise.
    let packages = repo.root.join("generated");
    let has_own = !is_several && packages.join(&library.name).join("Cargo.toml").exists();
    ensure!(
        !has_own || !task.size,
        "generated/{} has the Rust of this crate, so none is written here: `snek rs emit --size` does that",
        library.name
    );
    let goal = if task.size { Goal::Size } else { Goal::Speed };
    if !has_own && task.lang.iter().any(|it| *it != Language::Python) {
        let runtime = bundle::runtime(&repo.root, "snek-std")?;
        let runtime = runtime.display().to_string();
        write(&out, snek_ffi::cargo(&folder, &runtime, goal))?;
    }
    for lang in task.lang {
        match lang {
            Language::C => write(&out, snek_ffi::files(&library))?,
            Language::Cpp => {
                write(&out, snek_ffi::files(&library))?;
                write(&out, snek_ffi::cpp::files(&library))?;
            }
            Language::Go => {
                write(&out, snek_ffi::files(&library))?;
                write(&out, snek_ffi::go::files(&library))?;
            }
            Language::Python => {
                let out = out.join("python");
                let crates = match has_own {
                    true => packages.display().to_string(),
                    false => {
                        let own = out.join("crates").join(&library.name);
                        write(&own, snek_ffi::plain(&folder, goal))?;
                        "crates".to_owned()
                    }
                };
                let paths = snek_ffi::python::Paths {
                    runtime: bundle::runtime(&repo.root, "snek-python")?
                        .display()
                        .to_string(),
                    crates,
                };
                let files = snek_ffi::python::files(&library, &paths);
                write(&out, files)?;
            }
        }
    }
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
