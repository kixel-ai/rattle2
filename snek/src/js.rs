//! `snek js`: TypeScript, which `mir2js` makes of proven MIR. Only this module uses `mir2js`, so no edit to it makes a proof stale.

use crate::repo::Repo;
use anyhow::{Result, anyhow};
use clap::Args;
use std::path::PathBuf;

#[derive(Args)]
pub struct Emit {
    #[arg(value_name = "CRATE")]
    program: String,
    /// Write both packages there instead of in .tmp/typescript, the crate's in CRATE and the shared one in js_std
    #[arg(long, value_name = "FOLDER")]
    out: Option<PathBuf>,
    /// Also check what Rattle proved as it runs, which is slow
    #[arg(long)]
    debug: bool,
}

/// The crate whose package all others import.
const LIBRARY: &str = "js_std";

pub fn run(it: Emit) -> Result<()> {
    let repo = Repo::find()?;
    let manifest = repo.manifest()?;
    let folder = |name: &str| -> Result<PathBuf> {
        Ok(repo.root.join("rattle").join(manifest.folder(name)?))
    };
    let out = it.out.unwrap_or_else(|| repo.root.join(".tmp/typescript"));
    let [own, library] = [folder(&it.program)?, folder(LIBRARY)?];
    mir2js::write(&own, &library, &out, it.debug).map_err(|it| anyhow!(it))?;
    let shown = out.strip_prefix(&repo.root).unwrap_or(&out);
    println!("wrote {}", shown.join(&it.program).display());
    if it.program != LIBRARY {
        println!("wrote {}", shown.join(LIBRARY).display());
    }
    Ok(())
}
