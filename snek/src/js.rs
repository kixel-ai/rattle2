//! `snek js`: TypeScript, which `mir2js` makes of proven MIR. Only this module uses `mir2js`, so no edit to it makes a proof stale.

use crate::bundle;
use crate::mir::{self, Mirs, Releases};
use crate::repo::Repo;
use anyhow::{Context, Result, anyhow};
use clap::Args;
use std::path::{Path, PathBuf};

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
const LIBRARY: &str = bundle::JS_STD;

/// Writes the one that `snek` brings below this folder, and gets its MIR if this host lacks it.
fn brought(to: &Path) -> Result<PathBuf> {
    let library = bundle::unpack_js_std(to)?;
    let digest = mir::committed(&library)?;
    let ours: toml::Table = toml::from_str(bundle::text("snek.toml")?)?;
    let repository = ours.get("repository").and_then(toml::Value::as_str);
    let releases = Releases::of(repository.context("ours has one")?);
    let named = [(LIBRARY.to_owned(), digest)].into();
    releases.fetch(&named, &Mirs::new(&crate::cache()?, mir::Kind::Mir))?;
    Ok(library)
}

pub fn run(it: Emit) -> Result<()> {
    let repo = Repo::find()?;
    let manifest = repo.manifest()?;
    let folder = |name: &str| -> Result<PathBuf> { Ok(repo.folder(manifest.folder(name)?)) };
    let out = it.out.unwrap_or_else(|| repo.root.join(".tmp/typescript"));
    let own = folder(&it.program)?;
    let temporary = tempfile::tempdir()?;
    let library = match manifest.folder(LIBRARY) {
        Ok(it) => repo.folder(it),
        Err(_) => brought(temporary.path())?,
    };
    mir2js::write(&own, &library, &out, it.debug).map_err(|it| anyhow!(it))?;
    let shown = out.strip_prefix(&repo.root).unwrap_or(&out);
    println!("wrote {}", shown.join(&it.program).display());
    if it.program != LIBRARY {
        println!("wrote {}", shown.join(LIBRARY).display());
    }
    Ok(())
}
