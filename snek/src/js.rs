//! `snek js`: TypeScript, which `mir2js` makes of proven MIR. Only this module uses `mir2js`, so no edit to it makes a proof stale.

use crate::repo::Repo;
use anyhow::{Result, anyhow};
use clap::Args;
use std::path::PathBuf;

#[derive(Args)]
pub struct Emit {
    #[arg(value_name = "CRATE")]
    program: String,
    /// Write it there instead of .tmp/typescript/CRATE
    #[arg(long, value_name = "FOLDER")]
    out: Option<PathBuf>,
    /// Also check what Rattle proved as it runs, which is slow
    #[arg(long)]
    debug: bool,
}

pub fn run(it: Emit) -> Result<()> {
    let repo = Repo::find()?;
    let folder = repo.manifest()?.folder(&it.program)?.to_owned();
    let folder = repo.root.join("rattle").join(folder);
    let out = it
        .out
        .unwrap_or_else(|| repo.root.join(".tmp/typescript").join(&it.program));
    mir2js::write(&folder, &out, it.debug).map_err(|it| anyhow!(it))?;
    let shown = out.strip_prefix(&repo.root).unwrap_or(&out);
    println!("wrote {}", shown.display());
    Ok(())
}
