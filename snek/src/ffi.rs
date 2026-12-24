//! `snek ffi`: bindings that `snek-ffi` writes for a proven crate. Only this module uses `snek-ffi`, so no edit to it makes a
//! proof stale.

use crate::repo::Repo;
use anyhow::{Context, Result, anyhow};
use clap::{Args, ValueEnum};
use std::fs;
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Eq, ValueEnum)]
enum Language {
    C,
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
}

pub fn run(task: Task) -> Result<()> {
    let repo = Repo::find()?;
    let folder = repo.manifest()?.folder(&task.program)?.to_owned();
    let out = (task.out).unwrap_or_else(|| repo.root.join(".tmp/ffi").join(&task.program));
    let library =
        snek_ffi::read(&repo.root.join("rattle").join(folder)).map_err(|it| anyhow!(it))?;
    let files = snek_ffi::files(&library).map_err(|it| anyhow!(it))?;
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
