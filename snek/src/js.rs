//! Compile an app's crates together, with one copy of the standard library.

use crate::repo::Repo;
use anyhow::{Result, anyhow};
use clap::Args;
use mir2wasmgc::Source;
use std::path::PathBuf;

#[derive(Args)]
pub struct Task {
    /// Crates whose values can pass between them without copying
    #[arg(required = true, value_name = "CRATE")]
    crates: Vec<String>,
    /// Destination for index.wasm, index.json, index.mjs, index.d.ts and index.d.mts
    #[arg(long, value_name = "FOLDER", default_value = ".tmp/js")]
    out: PathBuf,
}

pub fn run(task: Task) -> Result<()> {
    let repo = Repo::find()?;
    let manifest = repo.manifest()?;
    let mut sources = Vec::new();
    for name in &task.crates {
        let path = repo.folder(manifest.folder(name)?);
        sources.push(Source::read(&path).map_err(|it| anyhow!(it))?);
    }
    mir2wasmgc::package(sources, &task.out).map_err(|it| anyhow!(it))
}
