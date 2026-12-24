//! `snek ffi`: bindings that `snek-ffi` writes for a proven crate. Only this module uses `snek-ffi`, so no edit to it makes a
//! proof stale.

use crate::repo::Repo;
use anyhow::{Context, Result, anyhow, ensure};
use clap::{Args, ValueEnum};
use snek_ffi::Library;
use snek_ffi::lock::Lock;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq, Eq, ValueEnum)]
enum Language {
    /// The C ABI, which each other language's needs and writes too
    C,
    /// C++23 over it
    Cpp,
    /// Go over it, through cgo
    Go,
}

#[derive(Args)]
pub struct Task {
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
}

pub fn run(task: Task) -> Result<()> {
    let repo = Repo::find()?;
    let folder = repo.manifest()?.folder(&task.program)?.to_owned();
    let folder = repo.root.join("rattle").join(folder);
    let out = (task.out).unwrap_or_else(|| repo.root.join(".tmp/ffi").join(&task.program));
    let library = snek_ffi::read(&folder).map_err(|it| anyhow!(it))?;
    locked(
        &folder.join(snek_ffi::lock::FILE),
        &library,
        task.lock,
        task.breaking,
    )?;
    let mut files = snek_ffi::files(&library).map_err(|it| anyhow!(it))?;
    for lang in task.lang {
        files.extend(match lang {
            Language::C => Vec::new(),
            Language::Cpp => snek_ffi::cpp::files(&library).map_err(|it| anyhow!(it))?,
            Language::Go => snek_ffi::go::files(&library).map_err(|it| anyhow!(it))?,
        });
    }
    for (path, text) in files {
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
