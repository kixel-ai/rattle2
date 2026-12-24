//! The files that earlier runs left where this one writes its results.
//!
//! No older result may stand there while a run goes on, or after one that failed. So they are renamed until it ends, and
//! one that this run would write again byte for byte then only gets its name back.

use crate::store::{hash, set_mode, unless};
use anyhow::{Context, Result};
use snek::Digest;
use std::fs::{self, File};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use tempfile::NamedTempFile;

#[cfg(test)]
mod test;

/// They are deleted with this. A run that is killed leaves them, and the next one takes them.
#[derive(Default)]
pub struct Older {
    files: Vec<PathBuf>,
}

impl Older {
    /// Takes the file with this path away, if there is one.
    pub fn take(&mut self, path: &Path) -> Result<()> {
        let aside = aside(path)?;
        unless(ErrorKind::NotFound, fs::rename(path, &aside))
            .with_context(|| format!("can't move the older {}", path.display()))?;
        self.files.push(aside);
        Ok(())
    }

    /// Puts back what had this path, if it is a file with this hash.
    pub fn restore(&self, path: &Path, digest: Digest, mode: u32) -> Result<bool> {
        let folder = path.parent().context("a file has a folder")?;
        if !folder.exists() {
            return Ok(false);
        }
        // Under a name that only this run knows, so that nobody replaces it after the check.
        let mine = NamedTempFile::new_in(folder)?.into_temp_path();
        if !unless(ErrorKind::NotFound, fs::rename(aside(path)?, &mine))?
            || !fs::symlink_metadata(&mine)?.is_file()
            || hash(&File::open(&mine)?)? != digest
        {
            return Ok(false);
        }
        set_mode(&mine, mode)?;
        mine.persist(path)?;
        Ok(true)
    }
}

impl Drop for Older {
    fn drop(&mut self) {
        for path in &self.files {
            // The next run would take it. Most are gone already.
            let _ = fs::remove_file(path);
        }
    }
}

/// Another name in the same folder, which nothing else looks for.
fn aside(path: &Path) -> Result<PathBuf> {
    let name = path.file_name().context("a file has a name")?;
    Ok(path.with_file_name(format!(".{}.older", name.display())))
}
