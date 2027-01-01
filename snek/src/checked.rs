//! That `snek prove --check` of everything passed on this host, and nothing that decides it has changed since.
//!
//! Such a run shows the same again, and takes seconds to read all that the cache has. So this keeps what it said under the hash of
//! all that it read. Only this host writes and believes that: nothing fetches or uploads it. It proves nothing new, and a run
//! after any edit still checks each file in the cache against its hash.

use crate::glue;
use crate::repo::{walk, write};
use crate::seen::Stamp;
use crate::store::{Store, hash};
use crate::{Host, parallel};
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use snek::Digest;
use std::collections::BTreeSet;
use std::ffi::OsString;
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

#[cfg(test)]
mod test;

/// Its folder in `snek`'s cache.
pub const FOLDER: &str = "checked";

/// How long a pass counts. The whole run marks what it uses in the cache as used, whose entries `snek cache prune` would delete
/// otherwise, by days, and finds what a disk lost.
const LASTS: Duration = Duration::from_secs(24 * 60 * 60);

/// A build may replace the executable during a proof, and only Linux keeps a path to the running image. So this has its hash from the
/// start, and no open file, whose offset all threads would share.
#[cfg(target_os = "macos")]
static OWN: std::sync::OnceLock<Digest> = std::sync::OnceLock::new();

#[cfg(target_os = "macos")]
pub fn open_own() -> Result<()> {
    let path = std::env::current_exe().context("can't locate the running snek")?;
    let file = File::open(path).context("can't read the running snek")?;
    let digest = hash(&file).context("can't read the running snek")?;
    OWN.get_or_init(|| digest);
    Ok(())
}

#[cfg(target_os = "macos")]
fn own() -> Result<Digest> {
    OWN.get()
        .copied()
        .context("the running snek was not hashed")
}

#[cfg(not(target_os = "macos"))]
fn own() -> Result<Digest> {
    hash(&File::open("/proc/self/exe").context("can't read the running snek")?)
}

/// Only reusable steps that passed or were reused, across both halves of a split proof.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Dependencies {
    pub steps: BTreeSet<Digest>,
    pub objects: BTreeSet<Digest>,
}

/// Bind the answer and both lists to the tree. A damaged but still parseable list must miss too.
#[derive(Serialize, Deserialize)]
pub struct Marker {
    version: u8,
    seal: Digest,
    said: String,
    #[serde(flatten)]
    pub dependencies: Dependencies,
}

impl Marker {
    fn seal(key: Digest, said: &str, used: &Dependencies) -> Digest {
        Digest::of_parts(
            [key.as_bytes(), said.as_bytes()]
                .into_iter()
                .chain(used.steps.iter().map(Digest::as_bytes))
                .chain([b"objects".as_slice()])
                .chain(used.objects.iter().map(Digest::as_bytes)),
        )
    }

    pub fn parse(key: Digest, bytes: &[u8]) -> Option<Self> {
        let marker: Self = serde_json::from_slice(bytes).ok()?;
        (marker.version == 1
            && !marker.dependencies.steps.is_empty()
            && marker.seal == Self::seal(key, &marker.said, &marker.dependencies))
        .then_some(marker)
    }
}

/// All that decides what such a run shows.
#[derive(Debug, PartialEq, Eq)]
pub struct Tree {
    key: Digest,
    /// So that an edit that was undone before the run ended shows too.
    stamps: Vec<Option<Stamp>>,
}

impl Tree {
    pub fn of(host: &Host) -> Result<Self> {
        Self::with(host, |name| std::env::var_os(name))
    }

    /// The same with these environment variables.
    pub(crate) fn with(host: &Host, env: impl Fn(&str) -> Option<OsString>) -> Result<Self> {
        let (repo, manifest, tools) = (&host.repo, &host.manifest, &host.tools);
        // Steps read what is there, whether Git ignores it or not, and `sources.sha256` has what Git lists.
        let listed = repo.listed_in(manifest.crates())?;
        let mut paths = BTreeSet::from(["snek.toml".to_owned()]);
        for folder in manifest.crates() {
            if !repo.folder(folder).is_dir() {
                continue;
            }
            walk(&repo.root, folder, &mut |path, _| {
                let inside = path.strip_prefix(folder).unwrap_or(path);
                if !has_ignored_target(inside) {
                    paths.insert(path.to_owned());
                }
                Ok(())
            })?;
        }
        // This `snek` writes the rest of them from those and from the MIR that Git has the hashes of.
        paths.extend(glue::read(repo, manifest));
        for (folder, foreign) in manifest
            .crates()
            .filter_map(|folder| manifest.foreign(folder).map(|foreign| (folder, foreign)))
        {
            paths.extend(repo.listed_in(foreign.sources.iter().chain([&foreign.image]))?);
            if let Some(hosted) = &foreign.hosted {
                let hosted_paths = hosted
                    .c
                    .iter()
                    .chain(&hosted.drivers)
                    .flat_map(|path| [path.clone(), format!("{folder}/{path}")])
                    .chain(std::iter::once(format!("{folder}/{}", hosted.axioms)));
                paths.extend(repo.listed_in(hosted_paths)?);
            }
        }

        let toolchain = &host.toolchain;
        let mut parts: Vec<Vec<u8>> = vec![
            b"snek checked 3".to_vec(),
            host.runner
                .as_ref()
                .map(|it| it.digest.as_bytes().to_vec())
                .unwrap_or_default(),
            own()?.as_bytes().to_vec(),
            toolchain.compiler.as_bytes().to_vec(),
            toolchain.stdlib.as_bytes().to_vec(),
            toolchain.checkout.as_bytes().to_vec(),
            toolchain.sandbox.as_bytes().to_vec(),
            toolchain.image_tools.as_bytes().to_vec(),
            // Each list has its length, so that none can pass for a part of another.
            format!("{:?}", (&host.logic.crates, &host.logic.linux)).into_bytes(),
            format!("{listed:?}").into_bytes(),
            // What this run goes by, also if its files changed since it read them. It has the hashes of other repositories' files.
            format!("{manifest:?}").into_bytes(),
        ];
        parts.extend(hosted_codegen(env)?);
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
    pub fn said(&self, folder: &Path, store: &Store, now: SystemTime) -> Option<String> {
        let path = self.path(folder);
        let mut file = File::open(path).ok()?;
        let at = file.metadata().and_then(|it| it.modified()).ok()?;
        // One from the future is from another clock.
        let age = now.duration_since(at).ok()?;
        if age >= LASTS {
            return None;
        }
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes).ok()?;
        let marker = Marker::parse(self.key, &bytes)?;
        store.verify_pass(&marker.dependencies).ok()?;
        Some(marker.said)
    }

    /// Notes that a run passed, and what it said.
    /// Nor does it if some of it came from a seed, as a later run takes a pass for what this host's own cache shows.
    pub fn passed(
        &self,
        folder: &Path,
        store: &Store,
        said: String,
        dependencies: Dependencies,
    ) -> Result<()> {
        if dependencies.steps.is_empty() || store.used_seed() {
            return Ok(());
        }
        let marker = Marker {
            version: 1,
            seal: Marker::seal(self.key, &said, &dependencies),
            said,
            dependencies,
        };
        write(&self.path(folder), &serde_json::to_vec(&marker)?)
    }
}

/// The choices that go into each hosted build, also when one names an object by its path and that changes.
fn hosted_codegen(env: impl Fn(&str) -> Option<OsString>) -> Result<Vec<Vec<u8>>> {
    let allocator = env("MIR2LLVM_HOSTED_ALLOCATOR");
    let object = allocator.as_ref().and_then(|it| it.to_str());
    let object = object.and_then(|it| it.split_once(':')).map(|it| it.1);
    let object = object.map(|path| -> Result<_> {
        let file = File::open(path).with_context(|| format!("can't read the allocator {path}"))?;
        hash(&file)
    });
    let object = object.transpose()?;
    let said = |it: Option<OsString>| it.map(OsString::into_encoded_bytes);
    // One that is set to nothing isn't one that is unset.
    let parts = [
        said(allocator),
        object.map(|it| it.as_bytes().to_vec()),
        said(env("MIR2LLVM_HOSTED_CGUS")),
        said(env("MIR2LLVM_HOSTED_FEATURES")),
    ];
    let parts = parts
        .into_iter()
        .flat_map(|it| [vec![it.is_some().into()], it.unwrap_or_default()]);
    Ok(parts.collect())
}

fn has_ignored_target(path: &str) -> bool {
    let path = path.trim_start_matches('/');
    let is_proof_input = matches!(
        path.split('/').next(),
        Some("src" | "specs" | "lemmas" | "proofs" | "mir")
    );
    !is_proof_input && path.split('/').any(|part| part == "target")
}
