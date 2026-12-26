//! That `snek prove --check` of everything passed on this host, and nothing that decides it has changed since.
//!
//! Such a run shows the same again, and takes seconds to read all that the cache has. So this keeps what it said under the hash of
//! all that it read. Only this host writes and believes that: nothing fetches or uploads it. It proves nothing new, and a run
//! after any edit still checks each file in the cache against its hash.

use crate::repo::{walk, write};
use crate::seen::Stamp;
use crate::store::hash;
use crate::{Host, parallel};
use anyhow::{Context, Result};
use snek::Digest;
use std::collections::BTreeSet;
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

#[cfg(test)]
mod test;

/// Its folder in `snek`'s cache.
pub const FOLDER: &str = "checked";

/// How long a pass counts. The whole run marks what it uses in the cache as used, whose entries `snek cache prune` would delete
/// otherwise, by days, and finds what a disk lost.
const LASTS: Duration = Duration::from_secs(24 * 60 * 60);

/// The program that runs, also if a build replaced its file since it started.
const OWN: &str = "/proc/self/exe";

/// All that decides what such a run shows.
#[derive(Debug, PartialEq, Eq)]
pub struct Tree {
    key: Digest,
    /// So that an edit that was undone before the run ended shows too.
    stamps: Vec<Option<Stamp>>,
}

impl Tree {
    pub fn of(host: &Host) -> Result<Self> {
        let (repo, manifest, tools) = (&host.repo, &host.manifest, &host.tools);
        // Steps read what is there, whether Git ignores it or not, and `sources.sha256` has what Git lists.
        let listed = repo.listed(&repo.crates_dir)?;
        let mut paths = BTreeSet::from(["snek.toml".to_owned()]);
        walk(&repo.root, &repo.crates_dir, &mut |path, _| {
            paths.insert(path.to_owned());
            Ok(())
        })?;
        for foreign in manifest.crates().filter_map(|it| manifest.foreign(it)) {
            paths.extend(repo.listed_in(foreign.sources.iter().chain([&foreign.image]))?);
        }

        let toolchain = &host.toolchain;
        let mut parts: Vec<Vec<u8>> = vec![
            b"snek checked 2".to_vec(),
            host.runner
                .as_ref()
                .map(|it| it.digest.as_bytes().to_vec())
                .unwrap_or_default(),
            hash(&File::open(OWN).context("can't read the running snek")?)?
                .as_bytes()
                .to_vec(),
            toolchain.compiler.as_bytes().to_vec(),
            toolchain.stdlib.as_bytes().to_vec(),
            toolchain.checkout.as_bytes().to_vec(),
            toolchain.sandbox.as_bytes().to_vec(),
            // Each list has its length, so that none can pass for a part of another.
            format!("{:?}", (&host.logic.crates, &host.logic.linux)).into_bytes(),
            format!("{listed:?}").into_bytes(),
            // What this run goes by, also if its files changed since it read them. It has the hashes of other repositories' files.
            format!("{manifest:?}").into_bytes(),
        ];
        let known = [
            &tools.harness,
            &tools.printing,
            &tools.joining,
            &tools.marking,
        ];
        for (path, digest) in known.into_iter().flatten() {
            parts.push(path.as_bytes().to_vec());
            parts.push(digest.as_bytes().to_vec());
        }
        Self::new(&repo.root, parts, paths)
    }

    /// Of these files in this folder, and the other parts.
    fn new(root: &Path, mut parts: Vec<Vec<u8>>, paths: BTreeSet<String>) -> Result<Self> {
        let paths: Vec<_> = paths.into_iter().collect();
        let read = |path: &String| -> Result<_> {
            let whole = root.join(path);
            let failed = || format!("can't read {}", whole.display());
            let file = File::open(&whole).with_context(failed)?;
            let stamp = Stamp::of(&file.metadata().with_context(failed)?);
            Ok((hash(&file).with_context(failed)?, stamp))
        };
        let mut stamps = Vec::with_capacity(paths.len());
        parts.push(paths.len().to_string().into_bytes());
        for (path, done) in paths.iter().zip(parallel(&paths, read)) {
            let (digest, stamp) = done?;
            parts.push(path.as_bytes().to_vec());
            parts.push(digest.as_bytes().to_vec());
            stamps.push(stamp);
        }
        Ok(Tree {
            key: Digest::of_parts(parts.iter().map(Vec::as_slice)),
            stamps,
        })
    }

    fn path(&self, folder: &Path) -> PathBuf {
        folder.join(self.key.to_string())
    }

    /// What the run said that passed with all this, if one did here not long ago.
    pub fn said(&self, folder: &Path, now: SystemTime) -> Option<String> {
        let path = self.path(folder);
        let at = fs::metadata(&path).and_then(|it| it.modified()).ok()?;
        // One from the future is from another clock.
        let age = now.duration_since(at).ok()?;
        (age < LASTS).then(|| fs::read_to_string(path).ok())?
    }

    /// Notes that a run passed, and what it said.
    pub fn passed(&self, folder: &Path, said: &str) -> Result<()> {
        write(&self.path(folder), said.as_bytes())
    }
}
