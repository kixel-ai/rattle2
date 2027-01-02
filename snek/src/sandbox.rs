//! The pinned compiler and the programs we execute are trusted. A fresh directory
//! catches accidental relative reads and keeps writes away from the shared store.
use anyhow::{Context, Result, bail, ensure};
use snek_manifest::Digest;
use std::{
    collections::BTreeMap,
    fs::{self, File},
    io::{self, Write},
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
    thread,
};
use tempfile::NamedTempFile;

mod execute;
mod interpret;
mod marks;
mod parent;
mod print;
pub mod process;
mod run;
mod stage;
#[cfg(test)]
pub(crate) mod test;
mod tool;
pub(crate) mod worker;

pub(crate) use execute::finish;
use execute::{code, destination};
pub use parent::Sandbox;
pub(crate) use stage::{Work, relative};
use stage::{remove_work, report_cleanup};

// This marker is embedded in the executable so a copied worker cannot hide a
// change to the sandbox implementation from the cache key.
#[used]
static SOURCE_MARKER: &[u8] =
    concat!("SNEK_SANDBOX_DIGEST=", env!("SNEK_SANDBOX_DIGEST")).as_bytes();

fn source() -> Result<Digest> {
    let source = SOURCE_MARKER
        .strip_prefix(b"SNEK_SANDBOX_DIGEST=")
        .context("invalid sandbox source marker")?;
    std::str::from_utf8(source)
        .context("sandbox source marker isn't UTF-8")?
        .parse()
        .context("invalid sandbox source digest")
}
pub struct Done {
    pub status: u8,
    pub outputs: BTreeMap<String, Digest>,
    pub text: String,
    pub kept: Option<NamedTempFile>,
}
pub(crate) struct Sealed {
    stdlib: PathBuf,
    checkout: PathBuf,
    commit: String,
    work_root: PathBuf,
    worker: Digest,
    image_tools: Digest,
    source: Digest,
}
