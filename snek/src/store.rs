//! What earlier runs proved, for all checkouts of this host: `~/.cache/snek`.
//!
//! Only this process writes there, never a sandbox. Each file moves into its place whole, and is checked against its hash
//! whenever it is read, so a damaged one is as good as none.

use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};
use snek::Digest;
use snek::session::{Found, Outputs};
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{self, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use tempfile::NamedTempFile;

#[cfg(test)]
mod test;

/// Reads or writes, and hashes what goes by.
pub struct Hashing<T> {
    inner: T,
    hasher: Sha256,
}

impl<T> Hashing<T> {
    pub fn new(inner: T) -> Self {
        Hashing {
            inner,
            hasher: Sha256::new(),
        }
    }

    pub fn digest(self) -> Digest {
        Digest::from_hash(self.hasher.finalize().into())
    }
}

impl<T: Write> Write for Hashing<T> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let count = self.inner.write(bytes)?;
        self.hasher.update(bytes.get(..count).unwrap_or(bytes));
        Ok(count)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.inner.flush()
    }
}

/// What a step made, by its key.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    key: Digest,
    step: String,
    outputs: Outputs,
}

/// The shared cache, and this run's own folder in it.
pub struct Store {
    root: PathBuf,
    /// Unpacked files by their hashes, which the sandboxes see. It goes when the run ends.
    scratch: tempfile::TempDir,
    /// Held as long as the folder is in use.
    lock: (PathBuf, File),
    /// The files that were unpacked, or checked, each once.
    unpacked: Slots<bool>,
    checked: Slots<Option<bool>>,
}

impl Drop for Store {
    fn drop(&mut self) {
        // Another run would sweep it later.
        let _ = fs::remove_file(&self.lock.0);
    }
}

type Slots<T> = Mutex<HashMap<Digest, Arc<Mutex<T>>>>;

fn slot<T: Default>(slots: &Slots<T>, digest: Digest) -> Arc<Mutex<T>> {
    let mut slots = slots.lock().unwrap_or_else(PoisonError::into_inner);
    slots.entry(digest).or_default().clone()
}

impl Store {
    /// Opens the cache in this folder, and deletes what runs that were killed left.
    pub fn open(root: &Path) -> Result<Self> {
        let runs = root.join("runs");
        for folder in ["objects", "steps", "roots", "runs"] {
            let folder = root.join(folder);
            fs::create_dir_all(&folder)
                .with_context(|| format!("can't create {}", folder.display()))?;
        }
        // Only one run opens at a time, or another could sweep this one's lock before it is held.
        let opening = File::create(root.join("opening"))?;
        opening.lock()?;
        sweep(&runs)?;
        let lock = tempfile::Builder::new()
            .suffix(".lock")
            .tempfile_in(&runs)?;
        lock.as_file().lock()?;
        let (file, path) = lock.keep()?;
        let scratch = tempfile::Builder::new().prefix("").tempdir_in(&runs)?;
        // The lock's file names the folder that it guards.
        fs::write(&path, scratch.path().as_os_str().as_encoded_bytes())?;
        Ok(Store {
            root: root.to_owned(),
            scratch,
            lock: (path, file),
            unpacked: Mutex::default(),
            checked: Mutex::default(),
        })
    }

    /// A new file, for a step's output or for something that moves into its place later.
    pub fn temporary(&self) -> Result<NamedTempFile> {
        Ok(NamedTempFile::new_in(self.scratch.path())?)
    }

    fn object(&self, digest: Digest) -> PathBuf {
        self.root.join("objects").join(format!("{digest}.zst"))
    }

    fn entry(&self, key: Digest) -> PathBuf {
        self.root.join("steps").join(key.to_string())
    }

    /// Adds a file to this run's folder.
    pub fn add(&self, digest: Digest, file: NamedTempFile) -> Result<()> {
        let slot = slot(&self.unpacked, digest);
        let mut is_there = slot.lock().unwrap_or_else(PoisonError::into_inner);
        if !*is_there {
            // A sandbox may run it, and none can write to it.
            set_mode(file.path(), 0o555)?;
            file.persist(self.scratch.path().join(digest.to_string()))?;
            *is_there = true;
        }
        Ok(())
    }

    /// The same for bytes.
    pub fn add_bytes(&self, bytes: &[u8]) -> Result<Digest> {
        let digest = Digest::of(bytes);
        let mut file = self.temporary()?;
        file.write_all(bytes)?;
        self.add(digest, file)?;
        Ok(digest)
    }

    /// Where the file with this hash is, which it unpacks if this run hasn't yet.
    pub fn file(&self, digest: Digest) -> Result<PathBuf> {
        let path = self.scratch.path().join(digest.to_string());
        let is_there = *slot(&self.unpacked, digest)
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if !is_there {
            let mut file = self.temporary()?;
            self.unpack(digest, &mut file)?;
            self.add(digest, file)?;
        }
        Ok(path)
    }

    fn unpack(&self, digest: Digest, to: &mut impl Write) -> Result<()> {
        let packed =
            File::open(self.object(digest)).with_context(|| format!("the cache lacks {digest}"))?;
        let mut hashing = Hashing::new(to);
        let mut unpacked = zstd::Decoder::new(packed)?;
        copy(&mut unpacked, &mut hashing).with_context(|| format!("{digest} is damaged"))?;
        ensure!(
            hashing.digest() == digest,
            "{digest} has other bytes than it had"
        );
        Ok(())
    }

    /// Whether the cache has all bytes of this file, as they were.
    fn check(&self, digest: Digest) -> Result<()> {
        let slot = slot(&self.checked, digest);
        let mut is_whole = slot.lock().unwrap_or_else(PoisonError::into_inner);
        if is_whole.is_none() {
            let checked = self.unpack(digest, &mut io::sink());
            *is_whole = Some(checked.is_ok());
            return checked;
        }
        ensure!(*is_whole == Some(true), "{digest} is damaged");
        Ok(())
    }

    /// What a step with this key made, if all of it is still as it was.
    pub fn look(&self, key: Digest) -> Found {
        let bytes = match fs::read(self.entry(key)) {
            Ok(it) => it,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Found::Nothing,
            Err(error) => return Found::Damaged(error.to_string()),
        };
        match self.read_entry(key, &bytes) {
            Ok(outputs) => Found::Whole(outputs),
            Err(error) => Found::Damaged(format!("{error:#}")),
        }
    }

    fn read_entry(&self, key: Digest, bytes: &[u8]) -> Result<Outputs> {
        let entry: Entry = serde_json::from_str(unsealed(bytes)?)?;
        ensure!(entry.key == key, "its entry is another step's");
        for digest in entry.outputs.values() {
            self.check(*digest)?;
        }
        Ok(entry.outputs)
    }

    /// Keeps what a step made, all of which is in this run's folder.
    pub fn keep(&self, key: Digest, step: &str, outputs: &Outputs) -> Result<()> {
        for digest in outputs.values() {
            let mut packed = self.temporary()?;
            let mut encoder = zstd::Encoder::new(&mut packed, 1)?;
            copy(&mut File::open(self.file(*digest)?)?, &mut encoder)?;
            encoder.finish()?;
            // It replaces one that is damaged.
            packed.persist(self.object(*digest))?;
            let slot = slot(&self.checked, *digest);
            *slot.lock().unwrap_or_else(PoisonError::into_inner) = Some(true);
        }
        let entry = serde_json::to_string(&Entry {
            key,
            step: step.to_owned(),
            outputs: outputs.clone(),
        })?;
        self.seal(&self.entry(key), &entry)
    }

    /// Writes a text with its own hash.
    fn seal(&self, path: &Path, text: &str) -> Result<()> {
        let mut file = self.temporary()?;
        write!(file, "{}\n{text}", Digest::of(text.as_bytes()))?;
        file.persist(path)?;
        Ok(())
    }

    /// Where Nix's store has the sandbox's root for a flake with this hash, if an earlier run asked.
    pub fn root(&self, flake: Digest) -> Option<String> {
        let bytes = fs::read(self.root.join("roots").join(flake.to_string())).ok()?;
        Some(unsealed(&bytes).ok()?.to_owned())
    }

    /// Remembers that.
    pub fn set_root(&self, flake: Digest, root: &str) -> Result<()> {
        self.seal(&self.root.join("roots").join(flake.to_string()), root)
    }
}

/// The text of a file that `seal` wrote, if it is still as it was.
fn unsealed(bytes: &[u8]) -> Result<&str> {
    let (digest, text) = str::from_utf8(bytes)?
        .split_once('\n')
        .context("its entry was cut off")?;
    ensure!(
        digest.parse() == Ok(Digest::of(text.as_bytes())),
        "its entry has other bytes than it had"
    );
    Ok(text)
}

/// Sets who may write to a file and run it. Windows has no such thing, and proves nothing.
pub fn set_mode(path: &Path, mode: u32) -> io::Result<()> {
    #[cfg(unix)]
    fs::set_permissions(path, std::os::unix::fs::PermissionsExt::from_mode(mode))?;
    #[cfg(not(unix))]
    let _ = (path, mode);
    Ok(())
}

/// `io::copy` with room for more bytes at once.
pub fn copy(from: &mut impl Read, to: &mut impl Write) -> Result<u64> {
    Ok(io::copy(&mut BufReader::with_capacity(1 << 20, from), to)?)
}

/// Deletes the folders of runs that ended without doing so.
fn sweep(runs: &Path) -> Result<()> {
    for entry in fs::read_dir(runs)? {
        let path = entry?.path();
        if path.extension().is_none_or(|it| it != "lock") {
            continue;
        }
        // Another run may delete it first.
        let Ok(lock) = File::open(&path) else {
            continue;
        };
        if lock.try_lock().is_err() {
            continue;
        }
        let folder = PathBuf::from(fs::read_to_string(&path).unwrap_or_default());
        if folder.parent() == Some(runs) {
            let _ = fs::remove_dir_all(folder);
        }
        let _ = fs::remove_file(&path);
    }
    Ok(())
}
