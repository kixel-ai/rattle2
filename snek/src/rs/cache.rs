//! The Rust that `mir2rs` made before, in `~/.cache/snek/rs`: a folder for each key, with its files and their hashes.
//!
//! The key has all that decides the Rust, so nothing here goes stale. A damaged entry is as good as none.

use crate::store::Limits;
use anyhow::{Context, Result};
use snek::Digest;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// Names and texts.
pub type Files = Vec<(String, String)>;

/// The file with the hash and the name of each other one, which is new whenever the entry is used.
pub(crate) const SUMS: &str = "sums";

/// The part of the cache's size that this can have. A crate has a few megabytes, and takes a fraction of a second to make again.
pub(crate) const SHARE: u64 = 10;

/// What a collection did, or would.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Collected {
    pub files: usize,
    pub freed: u64,
    pub left: u64,
}

pub struct Cache {
    pub(crate) root: PathBuf,
}

impl Cache {
    /// In the folder of `snek`'s cache.
    pub fn new(cache: &Path) -> Self {
        Cache {
            root: cache.join("rs"),
        }
    }

    /// The files of this key, if all of them are there as they were written.
    pub fn get(&self, key: Digest) -> Option<Files> {
        let folder = self.root.join(key.to_string());
        let sums = fs::read_to_string(folder.join(SUMS)).ok()?;
        let (seal, body) = sums.split_once("  __sums__\n")?;
        if Digest::of(body.as_bytes()).to_string() != seal {
            return None;
        }
        let read = |line: &str| {
            let (digest, name) = line.split_once("  ")?;
            let text = fs::read_to_string(folder.join(name)).ok()?;
            let is_whole = Digest::of(text.as_bytes()).to_string() == digest;
            is_whole.then(|| (name.to_owned(), text))
        };
        let files: Files = body.lines().map(read).collect::<Option<_>>()?;
        // Without it, the entry is only deleted earlier.
        let used = fs::File::options().write(true).open(folder.join(SUMS));
        let _ = used.and_then(|it| it.set_modified(SystemTime::now()));
        (!files.is_empty()).then_some(files)
    }

    /// Keeps these files, which move into their place together.
    pub fn put(&self, key: Digest, files: &Files) -> Result<()> {
        let failed = || format!("can't write to {}", self.root.display());
        fs::create_dir_all(&self.root).with_context(failed)?;
        // A collector can evict even brand-new entries under size pressure.
        // A single short publication lock also serializes damaged replacements.
        let _lock = self.lock()?;
        let new = tempfile::tempdir_in(&self.root).with_context(failed)?;
        let mut sums = String::new();
        for (name, text) in files {
            fs::write(new.path().join(name), text).with_context(failed)?;
            sums.push_str(&format!("{}  {name}\n", Digest::of(text.as_bytes())));
        }
        let sealed = format!("{}  __sums__\n{sums}", Digest::of(sums.as_bytes()));
        fs::write(new.path().join(SUMS), sealed).with_context(failed)?;
        let place = self.root.join(key.to_string());
        if fs::rename(new.path(), &place).is_err() && self.get(key).is_none() {
            // A damaged one is in its place.
            fs::remove_dir_all(&place).with_context(failed)?;
            fs::rename(new.path(), &place).with_context(failed)?;
        }
        Ok(())
    }

    fn lock(&self) -> Result<crate::store::Held> {
        let file = crate::store::open_lock(self.root.with_extension("lock"))?;
        Ok(crate::store::Held::lock(file)?)
    }

    #[cfg(feature = "rs")]
    pub fn tidy(&self, limits: Limits) -> Result<()> {
        if self.root.is_dir() {
            let now = SystemTime::now();
            crate::store::throttled(&self.root, limits, now, || self.collect(limits, now, false))?;
        }
        Ok(())
    }

    /// Deletes what nobody used for too long, and then what was used longest ago, until the rest fits. Whoever reads an entry
    /// meanwhile finds it damaged.
    pub fn collect(&self, limits: Limits, now: SystemTime, is_dry: bool) -> Result<Collected> {
        if !self.root.try_exists()? {
            return Ok(Collected::default());
        }
        let _lock = self.lock()?;
        let mut found = Vec::new();
        for entry in fs::read_dir(&self.root)? {
            let folder = entry?.path();
            // Another run may delete it first.
            if let Ok(it) = measure(&folder) {
                found.push((it, folder));
            }
        }
        found.sort_by_key(|((at, ..), _)| std::cmp::Reverse(*at));
        let (mut done, most) = (Collected::default(), limits.size / SHARE);
        for ((at, size, files), folder) in found {
            let is_old = now.duration_since(at).is_ok_and(|it| it > limits.age);
            if !is_old && done.left.saturating_add(size) <= most {
                done.left = done.left.saturating_add(size);
                continue;
            }
            if !is_dry && let Err(error) = fs::remove_dir_all(&folder) {
                let is_gone = error.kind() == std::io::ErrorKind::NotFound;
                if !is_gone {
                    return Err(error)
                        .with_context(|| format!("can't delete {}", folder.display()));
                }
            }
            done.files = done.files.saturating_add(files);
            done.freed = done.freed.saturating_add(size);
        }
        Ok(done)
    }
}

/// When an entry was last used, or what a killed run left was made. Also its size and how many files it has.
pub(crate) fn measure(folder: &Path) -> std::io::Result<(SystemTime, u64, usize)> {
    let used = fs::metadata(folder.join(SUMS)).or_else(|_| fs::metadata(folder))?;
    let (mut size, mut files) = (0_u64, 0_usize);
    for entry in fs::read_dir(folder)? {
        size = size.saturating_add(entry?.metadata()?.len());
        files = files.saturating_add(1);
    }
    Ok((used.modified()?, size, files))
}
