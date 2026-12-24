//! What earlier runs proved, for all checkouts of this host: `~/.cache/snek`.
//!
//! Only this process writes there, never a sandbox. Each file moves into its place whole, and is checked against its hash
//! whenever it is read, so a damaged one is as good as none.
//!
//! A run pins what it looks up or keeps until it ends, and [`collect`] deletes only what no live run pins.

use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};
use snek::Digest;
use snek::session::{Found, Outputs};
use std::collections::{BTreeSet, HashMap};
use std::fs::{self, File};
use std::io::{self, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::SystemTime;
use tempfile::NamedTempFile;

mod collect;
#[cfg(test)]
mod test;

pub use collect::{Limits, collect};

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

impl Entry {
    fn parse(key: Digest, bytes: &[u8]) -> Result<Self> {
        let entry: Entry = serde_json::from_str(unsealed(bytes)?)?;
        ensure!(entry.key == key, "its entry is another step's");
        Ok(entry)
    }

    /// The objects that it names, each once.
    fn objects(&self) -> BTreeSet<Digest> {
        self.outputs.values().copied().collect()
    }
}

/// The shared cache, and this run's own folder in it.
pub struct Store {
    root: PathBuf,
    /// Unpacked files by their hashes, which the sandboxes see. It goes when the run ends.
    scratch: tempfile::TempDir,
    /// Held as long as the folder is in use.
    lock: (PathBuf, File),
    /// The keys and objects that no collection may delete while that is held, one on each line.
    pins: Mutex<File>,
    /// When this run started, which is when all that it uses was last used.
    now: SystemTime,
    has_grown: AtomicBool,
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
    /// Opens the cache in this folder for a run that starts now, and deletes what runs that were killed left.
    pub fn open(root: &Path, now: SystemTime) -> Result<Self> {
        let runs = root.join("runs");
        for folder in ["objects", "steps", "roots", "runs"] {
            let folder = root.join(folder);
            fs::create_dir_all(&folder)
                .with_context(|| format!("can't create {}", folder.display()))?;
        }
        // Only one run opens at a time, or another could sweep this one's lock before it is held.
        let opening = gate(root)?;
        opening.lock()?;
        sweep(&runs, leases(&runs)?.1);
        let lock = tempfile::Builder::new()
            .suffix(".lock")
            .tempfile_in(&runs)?;
        lock.as_file().lock()?;
        let (file, path) = lock.keep()?;
        let scratch = tempfile::Builder::new().prefix("").tempdir_in(&runs)?;
        let pins = File::create_new(scratch.path().join(PINS))?;
        // The lock's file names the folder that it guards.
        fs::write(&path, scratch.path().as_os_str().as_encoded_bytes())?;
        Ok(Store {
            root: root.to_owned(),
            scratch,
            lock: (path, file),
            pins: Mutex::new(pins),
            now,
            has_grown: AtomicBool::new(false),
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

    /// Whether this run added to the cache, so that it may be over its limits now.
    pub fn has_grown(&self) -> bool {
        self.has_grown.load(Ordering::Relaxed)
    }

    /// Keeps these until the run ends. The caller holds the gate, so that no collection has read the pins already and
    /// deletes them after this.
    fn pin(&self, _gate: &File, digests: impl IntoIterator<Item = Digest>) -> Result<()> {
        let lines: String = digests.into_iter().map(|it| format!("{it}\n")).collect();
        let mut pins = self.pins.lock().unwrap_or_else(PoisonError::into_inner);
        Ok(pins.write_all(lines.as_bytes())?)
    }

    /// What a step with this key made, if all of it is still as it was.
    pub fn look(&self, key: Digest) -> Found {
        let checked = self.find(key).and_then(|entry| {
            let Some(entry) = entry else { return Ok(None) };
            for digest in entry.objects() {
                self.check(digest)?;
            }
            Ok(Some(entry.outputs))
        });
        match checked {
            Ok(Some(outputs)) => Found::Whole(outputs),
            Ok(None) => Found::Nothing,
            Err(error) => Found::Damaged(format!("{error:#}")),
        }
    }

    /// Reads an entry, and pins it with all that it names before a collection can come between.
    fn find(&self, key: Digest) -> Result<Option<Entry>> {
        let gate = gate(&self.root)?;
        gate.lock_shared()?;
        let mut file = match File::open(self.entry(key)) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            file => file?,
        };
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes)?;
        let entry = Entry::parse(key, &bytes)?;
        self.pin(&gate, entry.objects().into_iter().chain([key]))?;
        self.stamp(&file);
        Ok(Some(entry))
    }

    /// Notes that this run used an entry.
    fn stamp(&self, file: &File) {
        // Without it, the entry is only deleted earlier.
        let _ = file.set_modified(self.now);
    }

    /// Keeps what a step made, all of which is in this run's folder.
    pub fn keep(&self, key: Digest, step: &str, outputs: &Outputs) -> Result<()> {
        let gate = gate(&self.root)?;
        gate.lock_shared()?;
        // Nothing names the objects until their entry is there.
        self.pin(&gate, outputs.values().copied().chain([key]))?;
        drop(gate);
        self.has_grown.store(true, Ordering::Relaxed);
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
        self.stamp(file.as_file());
        file.persist(path)?;
        Ok(())
    }

    /// Where Nix's store has the sandbox's root for a flake with this hash, if an earlier run asked.
    pub fn root(&self, flake: Digest) -> Option<String> {
        let mut file = File::open(self.root.join("roots").join(flake.to_string())).ok()?;
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes).ok()?;
        let root = unsealed(&bytes).ok()?.to_owned();
        self.stamp(&file);
        Some(root)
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

/// The file in a run's folder that lists what it pins. No object has this name.
const PINS: &str = "pins";

/// The file whose lock a run shares while it pins something, and that a run that opens the cache or a collection has alone.
fn gate(root: &Path) -> Result<File> {
    let path = root.join("opening");
    File::create(&path).with_context(|| format!("can't open {}", path.display()))
}

/// A run's lock and its folder. The kernel frees the lock when the run ends, however it does.
struct Lease {
    lock: PathBuf,
    folder: PathBuf,
}

/// The runs that still go on, and those that ended without deleting their folders. The caller has the gate alone.
fn leases(runs: &Path) -> Result<(Vec<Lease>, Vec<Lease>)> {
    let (mut live, mut dead) = (Vec::new(), Vec::new());
    for entry in fs::read_dir(runs)? {
        let path = entry?.path();
        if path.extension().is_none_or(|it| it != "lock") {
            continue;
        }
        // Its run may delete it first.
        let Ok(lock) = File::open(&path) else {
            continue;
        };
        let is_live = lock.try_lock().is_err();
        let lease = Lease {
            folder: PathBuf::from(fs::read_to_string(&path).unwrap_or_default()),
            lock: path,
        };
        if is_live { &mut live } else { &mut dead }.push(lease);
    }
    Ok((live, dead))
}

/// Deletes the folders of runs that ended without doing so.
fn sweep(runs: &Path, dead: Vec<Lease>) {
    for it in dead {
        if it.folder.parent() == Some(runs) {
            let _ = fs::remove_dir_all(it.folder);
        }
        let _ = fs::remove_file(it.lock);
    }
}
