//! What earlier runs proved, for all checkouts of this host: `~/.cache/snek`.
//!
//! Only this process writes there, never a sandbox. Each file moves into its place whole, and is checked against its hash
//! whenever it is read, so a damaged one is as good as none.
//!
//! `objects` has each file compressed, and `unpacked` a copy of those that a run needed. A run links a copy into its own
//! folder, and then checks the hash of what it linked, once. So whatever happens to the copy's name after that, the run
//! keeps the file that it checked. Only a write into that file itself would change it, and nothing here does that.
//!
//! A look that runs nothing only checks that an object is the file that an earlier run wrote or read whole, by [`Seen`]. Nothing
//! that a sandbox reads goes by that.
//!
//! A run pins what it looks up or keeps until it ends, and [`collect`] deletes only what no live run pins.

use crate::seen::{Reading, Seen, Stamp};
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};
use snek::Digest;
use snek::session::{Found, Outputs};
use std::collections::{BTreeSet, HashMap};
use std::ffi::OsStr;
use std::fs::{self, File};
use std::io::{self, BufReader, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::SystemTime;
use tempfile::NamedTempFile;

mod collect;
#[cfg(test)]
pub mod test;
mod verify;

pub use collect::{Limits, collect, throttled};

/// Bound contention on the shared cache even on hosts with hundreds of cores.
pub fn lookers() -> usize {
    std::thread::available_parallelism().map_or(1, |n| n.get().min(16))
}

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

/// The plan key stays available to offline status. Executing a hosted
/// build also requires a match on the selected LLVM programs.
#[derive(Clone, Copy)]
pub struct Receipt {
    pub key: Digest,
    pub llvm: Option<Digest>,
}

impl From<Digest> for Receipt {
    fn from(key: Digest) -> Self {
        Self { key, llvm: None }
    }
}

/// What a step made, by its key.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    key: Digest,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    llvm: Option<Digest>,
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

/// How sure a look has to be that an object is as it was.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trust {
    /// It reads all its bytes, as something may be built on them.
    Bytes,
    /// Nothing changed the file since a run read all its bytes.
    Stamps,
}

/// The shared cache, and this run's own folder in it.
pub struct Store {
    root: PathBuf,
    /// Optional read-only seed cache (e.g. `SNEK_SEED_CACHE`) consulted only on local misses.
    /// Never written to, locked, stamped, or pruned; every read is verified against its SHA-256.
    seed: Option<PathBuf>,
    /// Whether anything that this run found came from there.
    used_seed: AtomicBool,
    // After Drop saves seen, fields drop in declaration order. Close the handle before
    // unlinking the lease, then close pins before removing the folder (Windows).
    _lock: (File, tempfile::TempPath),
    /// The keys and objects that no collection may delete while that is held, one on each line.
    pins: Mutex<File>,
    /// Files by their hashes, which the sandboxes see: what this run made, and links to unpacked copies. It goes when the
    /// run ends.
    scratch: tempfile::TempDir,
    /// Held through lease removal, so probes cannot open a file pending deletion on Windows.
    gate: File,
    /// When this run started, which is when all that it uses was last used.
    now: SystemTime,
    has_grown: AtomicBool,
    /// Whether a file is in that folder, with the hash that this run checked.
    unpacked: Slots<bool>,
    /// What the check of an object said that has no copy.
    checked: Slots<Option<bool>>,
    /// What `add_lazy` got, and nothing asked for yet.
    lazy: Mutex<HashMap<Digest, Vec<u8>>>,
    /// The objects that some run wrote or read whole.
    seen: Seen,
}

impl Drop for Store {
    fn drop(&mut self) {
        // Without it, the next look reads them again.
        let _ = self.seen.save(|it| self.object(it).exists());
        let _ = self.gate.lock_shared();
    }
}

type Slots<T> = Mutex<HashMap<Digest, Arc<Mutex<T>>>>;

fn slot<T: Default>(slots: &Slots<T>, digest: Digest) -> Arc<Mutex<T>> {
    let mut slots = slots.lock().unwrap_or_else(PoisonError::into_inner);
    slots.entry(digest).or_default().clone()
}

impl Store {
    pub fn tidy(&self, limits: Limits, now: SystemTime) -> Result<()> {
        if self.has_grown() {
            throttled(&self.root, limits, now, || {
                collect(&self.root, limits, now, false)
            })?;
        }
        Ok(())
    }

    /// Pin before inspecting or installing the toolchain, including on a cache hit.
    pub fn toolchain(&self, commit: &str) -> Result<()> {
        self.uses("rattle", commit, crate::toolchain::commit_key(commit))
    }

    /// The same for the bundle of LLVM and Binaryen with this hash. Gives the folder that it is in, or goes to.
    #[cfg(feature = "llvm")]
    pub fn tools(&self, sha256: Digest) -> Result<PathBuf> {
        let name = sha256.to_string();
        self.uses(TOOLS, &name, sha256)?;
        Ok(self.root.join(TOOLS).join(name))
    }

    /// Pins what is in this folder by this name, and stamps that it was used now.
    pub(crate) fn uses(&self, folder: &str, name: &str, key: Digest) -> Result<()> {
        let gate = gate(&self.root)?;
        gate.lock_shared()?;
        self.pin(&gate, [key])?;
        let folder = self.root.join(folder);
        if !folder.is_symlink() {
            crate::repo::write(&folder.join(format!("{name}.used")), &[])?;
        }
        Ok(())
    }

    /// Pin the complete pass at once, then check it without holding up collection.
    pub fn verify_pass(&self, used: &crate::checked::Dependencies) -> Result<()> {
        let gate = gate(&self.root)?;
        gate.lock_shared()?;
        self.pin(&gate, used.steps.iter().chain(&used.objects).copied())?;
        drop(gate);
        let work = Mutex::new(
            used.steps
                .iter()
                .map(|it| (*it, true))
                .chain(used.objects.iter().map(|it| (*it, false))),
        );
        crate::chains::in_threads(
            lookers().min(used.steps.len().saturating_add(used.objects.len())),
            || {
                loop {
                    let next = work.lock().unwrap_or_else(PoisonError::into_inner).next();
                    let Some((key, step)) = next else {
                        return Ok(());
                    };
                    if step {
                        let bytes = fs::read(self.entry(key))?;
                        let entry = Entry::parse(key, &bytes)?;
                        ensure!(
                            entry.outputs.values().all(|it| used.objects.contains(it)),
                            "changed step {key}"
                        );
                    } else {
                        // Never substitute an unpacked copy for a missing or changed packed object.
                        let meta = self.object(key).symlink_metadata()?;
                        ensure!(meta.is_file(), "missing object {key}");
                        if self.seen.get(key, Stamp::of(&meta)) != Some(key) {
                            let packed = File::open(self.object(key))
                                .with_context(|| format!("the cache lacks {key}"))?;
                            self.unpack(&packed, key, &mut io::sink())?;
                        }
                    }
                }
            },
        )
    }

    /// Opens the cache in this folder for a run that starts now, and deletes what runs that were killed left.
    /// Reads `SNEK_SEED_CACHE` as an optional read-only fallback store.
    pub fn open(root: &Path, now: SystemTime) -> Result<Self> {
        let named = std::env::var_os("SNEK_SEED_CACHE").filter(|it| !it.is_empty());
        Self::open_with_seed(root, named.map(PathBuf::from), now)
    }

    /// Opens the cache in `root` with an explicit optional read-only `seed` cache consulted on local misses.
    ///
    /// What came from a seed is this run's alone. Its receipts go to a folder that ends with the run, and never to `steps`, so that
    /// no later run takes them for what this host proved.
    pub fn open_with_seed(root: &Path, seed: Option<PathBuf>, now: SystemTime) -> Result<Self> {
        let runs = root.join("runs");
        for folder in ["objects", UNPACKED, UNPACKING, "steps", "roots", "runs"] {
            let folder = root.join(folder);
            fs::create_dir_all(&folder)
                .with_context(|| format!("can't create {}", folder.display()))?;
        }
        let seed = seed.map(|it| seed_of(root, &it)).transpose()?.flatten();
        // Only one run opens at a time, or another could sweep this one's lock before it is held.
        let opening = gate(root)?;
        opening.lock()?;
        sweep(&runs, leases(&runs)?.1);
        let lock = tempfile::Builder::new()
            .suffix(".lock")
            .tempfile_in(&runs)?;
        lock.as_file().lock()?;
        let scratch = tempfile::Builder::new()
            .prefix(lock.path().file_stem().context("missing lease name")?)
            .rand_bytes(0)
            .tempdir_in(&runs)?;
        let pins = File::create_new(scratch.path().join(PINS))?;
        if seed.is_some() {
            fs::create_dir(scratch.path().join(OVERLAY))?;
        }
        opening.unlock()?;
        Ok(Store {
            root: root.to_owned(),
            seed,
            used_seed: AtomicBool::new(false),
            _lock: lock.into_parts(),
            pins: Mutex::new(pins),
            scratch,
            gate: opening,
            now,
            has_grown: AtomicBool::new(false),
            unpacked: Mutex::default(),
            checked: Mutex::default(),
            lazy: Mutex::default(),
            seen: Seen::new(root.join("seen")),
        })
    }

    /// A new file, for a step's output or for something that moves into its place later.
    pub fn temporary(&self) -> Result<NamedTempFile> {
        Ok(NamedTempFile::new_in(self.scratch.path())?)
    }

    fn object(&self, digest: Digest) -> PathBuf {
        self.root.join("objects").join(format!("{digest}.zst"))
    }

    fn seed_object(&self, digest: Digest) -> Option<PathBuf> {
        self.seed
            .as_ref()
            .map(|seed| seed.join("objects").join(format!("{digest}.zst")))
    }

    /// Where the copy of an object is that all runs link to.
    fn copy(&self, digest: Digest) -> PathBuf {
        self.root.join(UNPACKED).join(digest.to_string())
    }

    fn entry(&self, key: Digest) -> PathBuf {
        self.root.join("steps").join(key.to_string())
    }

    fn seed_entry(&self, key: Digest) -> Option<PathBuf> {
        self.seed
            .as_ref()
            .map(|seed| seed.join("steps").join(key.to_string()))
    }

    /// Where a run with a seed has the receipts that it found or made.
    fn overlay(&self) -> Option<PathBuf> {
        self.seed
            .as_ref()
            .map(|_| self.scratch.path().join(OVERLAY))
    }

    /// Whether this run took anything from a seed, so that what it says isn't all known to this host's own cache.
    pub fn used_seed(&self) -> bool {
        self.used_seed.load(Ordering::Relaxed)
    }

    /// Adds a file to this run's folder.
    pub fn add(&self, digest: Digest, file: NamedTempFile) -> Result<()> {
        let slot = slot(&self.unpacked, digest);
        let mut is_there = slot.lock().unwrap_or_else(PoisonError::into_inner);
        if !*is_there {
            self.place(digest, file)?;
            *is_there = true;
        }
        Ok(())
    }

    fn place(&self, digest: Digest, file: NamedTempFile) -> Result<PathBuf> {
        // A sandbox may run it, and none can write to it.
        set_mode(file.path(), 0o555)?;
        let path = self.scratch.path().join(digest.to_string());
        file.persist(&path)?;
        Ok(path)
    }

    /// The same for bytes that no step may need. They stay in memory until something asks for their file.
    pub fn add_lazy(&self, bytes: Vec<u8>) -> Digest {
        let digest = Digest::of(&bytes);
        let mut lazy = self.lazy.lock().unwrap_or_else(PoisonError::into_inner);
        lazy.entry(digest).or_insert(bytes);
        digest
    }

    /// The same for bytes.
    pub fn add_bytes(&self, bytes: &[u8]) -> Result<Digest> {
        let digest = Digest::of(bytes);
        let slot = slot(&self.unpacked, digest);
        let mut is_there = slot.lock().unwrap_or_else(PoisonError::into_inner);
        // Each crate reads those below it again.
        if !*is_there {
            let mut file = self.temporary()?;
            file.write_all(bytes)?;
            self.place(digest, file)?;
            *is_there = true;
        }
        Ok(digest)
    }

    /// Where the file with this hash is, which it unpacks if no run has yet.
    pub fn file(&self, digest: Digest) -> Result<PathBuf> {
        let slot = slot(&self.unpacked, digest);
        let mut is_there = slot.lock().unwrap_or_else(PoisonError::into_inner);
        if !*is_there {
            let bytes = self
                .lazy
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .remove(&digest);
            if let Some(bytes) = bytes {
                let mut file = self.temporary()?;
                file.write_all(&bytes)?;
                self.place(digest, file)?;
                *is_there = true;
            }
        }
        if !*is_there && !self.link(digest)? {
            // Even a direct caller must pin the lock before opening it, so collection
            // cannot unlink it under a waiter. Windows locks would also block readers
            // of the object itself, including verify.
            let gate = gate(&self.root)?;
            gate.lock_shared()?;
            self.pin(&gate, [digest])?;
            drop(gate);
            let lock = open_lock(self.root.join(UNPACKING).join(digest.to_string()))?;
            lock.lock()?;
            if !self.link(digest)? {
                let packed = File::open(self.object(digest))
                    .with_context(|| format!("the cache lacks {digest}"))?;
                let mut file = self.temporary()?;
                self.unpack(&packed, digest, &mut file)?;
                self.share(digest, &self.place(digest, file)?)?;
            }
        }
        *is_there = true;
        Ok(self.scratch.path().join(digest.to_string()))
    }

    /// Links the copy into this run's folder, if there is one and it has all bytes as they were.
    fn link(&self, digest: Digest) -> Result<bool> {
        let (copy, path) = (
            self.copy(digest),
            self.scratch.path().join(digest.to_string()),
        );
        if !unless(io::ErrorKind::NotFound, fs::hard_link(&copy, &path))? {
            return Ok(false);
        }
        let file = for_stamp(&path)?;
        // Not the copy, which another run may have replaced by now.
        if hash(&file)? == digest {
            self.stamp(&file);
            return Ok(true);
        }
        fs::remove_file(path)?;
        // No collection is looking at it now. Another run may have deleted it first, or put a good one there, which then
        // only has to be unpacked again.
        let gate = gate(&self.root)?;
        gate.lock_shared()?;
        unless(io::ErrorKind::NotFound, fs::remove_file(copy))?;
        Ok(false)
    }

    /// Lets all runs link to a file of this run's folder, which is whole.
    fn share(&self, digest: Digest, path: &Path) -> Result<()> {
        self.stamp(&for_stamp(path)?);
        // If another run was first, its copy is as good.
        if unless(
            io::ErrorKind::AlreadyExists,
            fs::hard_link(path, self.copy(digest)),
        )? {
            self.has_grown.store(true, Ordering::Relaxed);
        }
        Ok(())
    }

    /// Whether the cache has all bytes of this file, as they were: in its copy, or else in the object, which this doesn't
    /// write anywhere.
    fn check(&self, digest: Digest) -> Result<()> {
        {
            let slot = slot(&self.unpacked, digest);
            let mut is_there = slot.lock().unwrap_or_else(PoisonError::into_inner);
            *is_there = *is_there || self.link(digest)?;
            if *is_there {
                return Ok(());
            }
        }
        let slot = slot(&self.checked, digest);
        let mut is_whole = slot.lock().unwrap_or_else(PoisonError::into_inner);
        if is_whole.is_none() {
            let packed = File::open(self.object(digest))
                .with_context(|| format!("the cache lacks {digest}"));
            let checked = packed.and_then(|it| self.unpack(&it, digest, &mut io::sink()));
            *is_whole = Some(checked.is_ok());
            return checked;
        }
        ensure!(*is_whole == Some(true), "{digest} is damaged");
        Ok(())
    }

    /// The same for a look that runs nothing, which believes the stamp of an object.
    fn check_stamp(&self, digest: Digest) -> Result<()> {
        let stamp = fs::metadata(self.object(digest));
        let stamp = stamp.ok().and_then(|it| Stamp::of(&it));
        if self.seen.get(digest, stamp).is_some() {
            return Ok(());
        }
        {
            // The object first, as a copy's times change with each link to it.
            let slot = slot(&self.checked, digest);
            let mut is_whole = slot.lock().unwrap_or_else(PoisonError::into_inner);
            if is_whole.is_none() {
                let packed = File::open(self.object(digest))
                    .with_context(|| format!("the cache lacks {digest}"));
                let checked = packed.and_then(|it| self.unpack(&it, digest, &mut io::sink()));
                *is_whole = Some(checked.is_ok());
            }
            if *is_whole == Some(true) {
                return Ok(());
            }
        }
        self.check(digest)
    }

    /// Verifies an object from `self.seed` and publishes it into `self.root` so both local
    /// readers and the native runner can read it without depending on the live seed.
    fn import_seed_object(&self, digest: Digest) -> Result<()> {
        let slot = slot(&self.checked, digest);
        let mut is_whole = slot.lock().unwrap_or_else(PoisonError::into_inner);
        if *is_whole == Some(true) && self.object(digest).is_file() {
            return Ok(());
        }
        if let Ok(local) = File::open(self.object(digest))
            && self.unpack(&local, digest, &mut io::sink()).is_ok()
        {
            *is_whole = Some(true);
            return Ok(());
        }
        let seed = self
            .seed_object(digest)
            .with_context(|| format!("the cache lacks {digest}"))?;
        let mut source = File::open(&seed).with_context(|| format!("the cache lacks {digest}"))?;
        let mut tmp = self.temporary()?;
        io::copy(&mut source, tmp.as_file_mut())?;
        drop(source);
        tmp.as_file_mut().seek(SeekFrom::Start(0))?;
        unpack(tmp.as_file(), digest, &mut io::sink())?;
        self.has_grown.store(true, Ordering::Relaxed);
        let packed = publish(tmp, &self.object(digest))?;
        self.seen
            .note(digest, Stamp::of(&packed.metadata()?), digest);
        *is_whole = Some(true);
        Ok(())
    }

    /// Puts a receipt, all of whose objects are local and whole, where the native runner of a run with a seed reads it.
    fn lay_over(&self, key: Digest, bytes: &[u8]) -> Result<()> {
        if let Some(overlay) = self.overlay() {
            let mut file = self.temporary()?;
            file.write_all(bytes)?;
            publish(file, &overlay.join(key.to_string()))?;
        }
        Ok(())
    }

    /// Keeps the receipt that the native runner wrote of a step that it just ran, whose files `pack` kept. Without a seed it wrote that
    /// in its place.
    pub fn keep_ran(&self, key: Digest) -> Result<()> {
        let Some(overlay) = self.overlay() else {
            return Ok(());
        };
        let bytes = fs::read(overlay.join(key.to_string()))
            .with_context(|| format!("the runner left no receipt of {key}"))?;
        Entry::parse(key, &bytes)?;
        let mut file = self.temporary()?;
        file.write_all(&bytes)?;
        self.stamp(file.as_file());
        publish(file, &self.entry(key))?;
        Ok(())
    }

    /// Writes what an object has, if that has its hash, and notes whether it did.
    fn unpack(&self, packed: &File, digest: Digest, to: &mut impl Write) -> Result<()> {
        let reading = Reading::start(packed, SystemTime::now())?;
        if let Err(error) = unpack(packed, digest, to) {
            self.seen.forget(digest);
            return Err(error);
        }
        self.seen.note(digest, reading.end(packed)?, digest);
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

    /// Under what a run that the native runner doesn't drive keeps the step with this key. That runner looks up no such receipt.
    pub fn isolated(key: Digest) -> Digest {
        Digest::of_parts([b"not the native runner".as_slice(), key.as_bytes()])
    }

    /// What a step with this key made, if all of it is still as it was.
    pub fn look(&self, receipt: impl Into<Receipt>, trust: Trust) -> Found {
        let Receipt { key, llvm } = receipt.into();
        let checked = self.find(key).and_then(|found| {
            let Some((entry, bytes, from_seed)) = found else {
                return Ok(None);
            };
            if trust == Trust::Bytes && entry.llvm != llvm {
                return Ok(None);
            }
            for digest in entry.objects() {
                match trust {
                    _ if from_seed => self.import_seed_object(digest)?,
                    Trust::Bytes => self.check(digest)?,
                    Trust::Stamps => self.check_stamp(digest)?,
                }
            }
            self.lay_over(key, &bytes)?;
            Ok(Some(entry.outputs))
        });
        match checked {
            Ok(Some(outputs)) => Found::Whole(outputs),
            Ok(None) => Found::Nothing,
            Err(error) => Found::Damaged(format!("{error:#}")),
        }
    }

    /// Reads an entry, and pins it with all that it names before a collection can come between.
    /// Returns its bytes too, and whether they came from `self.seed`.
    fn find(&self, key: Digest) -> Result<Option<(Entry, Vec<u8>, bool)>> {
        let gate = gate(&self.root)?;
        gate.lock_shared()?;
        let (mut file, from_seed) = match for_stamp(&self.entry(key)) {
            Ok(file) => (file, false),
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                let Some(seed) = self.seed_entry(key) else {
                    return Ok(None);
                };
                match File::open(&seed) {
                    Ok(file) => {
                        self.used_seed.store(true, Ordering::Relaxed);
                        (file, true)
                    }
                    Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
                    Err(error) => return Err(error.into()),
                }
            }
            Err(error) => return Err(error.into()),
        };
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes)?;
        let entry = Entry::parse(key, &bytes)?;
        self.pin(&gate, entry.objects().into_iter().chain([key]))?;
        if !from_seed {
            self.stamp(&file);
        }
        Ok(Some((entry, bytes, from_seed)))
    }

    /// Notes that this run used an entry or a copy.
    fn stamp(&self, file: &File) {
        // Without it, that is only deleted earlier.
        let _ = file.set_modified(self.now);
    }

    /// This run's own folder.
    pub fn scratch(&self) -> &Path {
        self.scratch.path()
    }

    /// The per-user cache root, for host-wide coordination files.
    pub fn cache_root(&self) -> &Path {
        &self.root
    }

    /// The folder where the native runner reads and writes the entry of each key. With a seed it is this run's own, which has what `look`
    /// found, and `keep_ran` takes from it what ran.
    pub fn steps(&self) -> PathBuf {
        self.overlay().unwrap_or_else(|| self.root.join("steps"))
    }

    /// Pin the runner before opening either its folder or its setup lock. Setup itself runs another
    /// snek, so it must let go of the gate before waiting for the lock or starting that process.
    pub fn runner(&self, key: Digest) -> Result<PathBuf> {
        let gate = gate(&self.root)?;
        gate.lock_shared()?;
        self.pin(&gate, [key])?;
        Ok(self.root.join("runners").join(key.to_string()))
    }

    /// Keeps what a step made, all of which is in this run's folder.
    pub fn keep(&self, receipt: impl Into<Receipt>, step: &str, outputs: &Outputs) -> Result<()> {
        let Receipt { key, llvm } = receipt.into();
        let digests: Vec<_> = outputs.values().copied().collect();
        self.pack(key, &digests)?;
        let entry = serde_json::to_string(&Entry {
            key,
            llvm,
            step: step.to_owned(),
            outputs: outputs.clone(),
        })?;
        self.seal(&self.entry(key), &entry)
    }

    /// Keeps these files, for an entry with this key that comes next.
    pub fn pack(&self, key: Digest, digests: &[Digest]) -> Result<()> {
        let gate = gate(&self.root)?;
        gate.lock_shared()?;
        // Nothing names the objects until their entry is there.
        self.pin(&gate, digests.iter().copied().chain([key]))?;
        drop(gate);
        self.has_grown.store(true, Ordering::Relaxed);
        for digest in digests {
            let mut packed = self.temporary()?;
            let mut encoder = zstd::Encoder::new(&mut packed, 1)?;
            copy(&mut File::open(self.file(*digest)?)?, &mut encoder)?;
            encoder.finish()?;
            // It replaces one that is damaged.
            let packed = publish(packed, &self.object(*digest))?;
            // Only a run writes there, and never into a file that is in its place.
            self.seen
                .note(*digest, Stamp::of(&packed.metadata()?), *digest);
            let slot = slot(&self.checked, *digest);
            *slot.lock().unwrap_or_else(PoisonError::into_inner) = Some(true);
        }
        Ok(())
    }

    /// Writes a text with its own hash.
    fn seal(&self, path: &Path, text: &str) -> Result<()> {
        let mut file = self.temporary()?;
        write!(file, "{}\n{text}", Digest::of(text.as_bytes()))?;
        self.stamp(file.as_file());
        publish(file, path)?;
        Ok(())
    }

    /// The legacy root lease used by cache collection. It is unrelated to snek's staged runner.
    #[cfg(test)]
    pub fn root(&self, flake: Digest) -> Option<String> {
        let path = self.root.join("roots").join(flake.to_string());
        let mut file = for_stamp(&path).ok()?;
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes).ok()?;
        let root = unsealed(&bytes).ok()?.to_owned();
        self.stamp(&file);
        Some(root)
    }

    #[cfg(test)]
    pub fn set_root(&self, flake: Digest, root: &str) -> Result<()> {
        self.seal(&self.root.join("roots").join(flake.to_string()), root)
    }
}

/// The stores in a cache of what something other than the installed native runner decided.
const ISOLATED: [&str; 2] = ["unsafe-rust-runner", "custom-runner"];

/// The folder of a seed, whatever links name it. The cache itself adds nothing to itself, so it is none.
///
/// The Rust override gets none either: what it proves of the native runner is installed for later runs, which a seed must not decide.
fn seed_of(root: &Path, named: &Path) -> Result<Option<PathBuf>> {
    let seed = fs::canonicalize(named).with_context(|| {
        format!(
            "SNEK_SEED_CACHE names {}, which isn't there",
            named.display()
        )
    })?;
    ensure!(
        seed.is_dir(),
        "SNEK_SEED_CACHE names {}, which is no folder",
        named.display()
    );
    let isolated = seed.components().find(|it| {
        ISOLATED
            .iter()
            .any(|name| it.as_os_str() == OsStr::new(name))
    });
    ensure!(
        isolated.is_none(),
        "SNEK_SEED_CACHE refuses {}, as the native runner didn't decide what is there",
        seed.display()
    );
    let root = fs::canonicalize(root)?;
    Ok((seed != root && !root.ends_with(ISOLATED[0])).then_some(seed))
}

/// Windows needs write access to set the time. On Unix the copies are 0555.
fn for_stamp(path: &Path) -> io::Result<File> {
    File::options().read(true).write(cfg!(windows)).open(path)
}

/// Windows can deny replacement while another run has the target open. Only
/// accept its publication if it wrote exactly what we would have written.
fn publish(file: NamedTempFile, path: &Path) -> Result<File> {
    match file.persist(path) {
        Ok(file) => Ok(file),
        #[cfg(windows)]
        Err(error) if matches!(error.error.raw_os_error(), Some(5 | 32)) => {
            if let Ok(existing) = File::open(path)
                && hash(&existing)? == hash(&error.file.reopen()?)?
            {
                return Ok(existing);
            }
            Err(error.into())
        }
        Err(error) => Err(error.into()),
    }
}

/// Writes what this object has, if that has its hash.
fn unpack(packed: &File, digest: Digest, to: &mut impl Write) -> Result<()> {
    let mut hashing = Hashing::new(to);
    let mut unpacked = zstd::Decoder::new(packed)?;
    copy(&mut unpacked, &mut hashing).with_context(|| format!("{digest} is damaged"))?;
    ensure!(
        hashing.digest() == digest,
        "{digest} has other bytes than it had"
    );
    Ok(())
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

/// Whether it was done, or false if this kept it from that.
pub fn unless(reason: io::ErrorKind, done: io::Result<()>) -> io::Result<bool> {
    match done {
        Err(error) if error.kind() == reason => Ok(false),
        done => done.map(|()| true),
    }
}

/// The hash of what is in a file.
pub fn hash(mut file: &File) -> Result<Digest> {
    let mut hashing = Hashing::new(io::sink());
    copy(&mut file, &mut hashing)?;
    Ok(hashing.digest())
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

/// The folder of the bundles of LLVM and Binaryen, each by the hash of its archive.
const TOOLS: &str = "tools";

/// The folder of the copies.
const UNPACKED: &str = "unpacked";

/// Per-object locks, independent of the packed bytes.
const UNPACKING: &str = "unpacking";

/// The folder in that of a run with a seed that has the receipts of that run.
const OVERLAY: &str = "steps";

/// The file in a run's folder that lists what it pins. No object has this name.
const PINS: &str = "pins";

/// The file whose lock a run shares while it pins something, and that a run that opens the cache or a collection has alone.
fn gate(root: &Path) -> Result<File> {
    let path = root.join("opening");
    open_lock(path)
}

/// Truncating a lock file on open conflicts with an existing lock on Windows.
pub fn open_lock(path: impl AsRef<Path>) -> Result<File> {
    let path = path.as_ref();
    File::options()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(path)
        .with_context(|| format!("can't open {}", path.display()))
}

/// Serialize replacement of an output directory on a stable inode outside
/// the tree being renamed. Unix can lock its parent without leaving a file.
#[cfg(any(feature = "rs", feature = "ffi"))]
pub(crate) fn output_lock(path: &Path) -> Result<Held> {
    #[cfg(unix)]
    let file = {
        let parent = path.parent().context("output has no parent")?;
        File::open(if parent.as_os_str().is_empty() {
            Path::new(".")
        } else {
            parent
        })?
    };
    #[cfg(not(unix))]
    let file = open_lock(path.with_added_extension("snek-lock"))?;
    Ok(Held::lock(file)?)
}

/// A file that this has locked alone, and unlocks before it closes. A process that another thread starts has a copy of each open file
/// until it runs its program, and closing ours alone would leave the lock to that copy.
pub struct Held(File);

impl Held {
    pub(crate) fn lock(file: File) -> io::Result<Self> {
        file.lock()?;
        Ok(Self(file))
    }

    #[cfg(feature = "rs")]
    pub(crate) fn shared(file: File) -> io::Result<Self> {
        file.lock_shared()?;
        Ok(Self(file))
    }

    /// `None` if someone else has it.
    pub fn take(file: File) -> io::Result<Option<Self>> {
        match file.try_lock() {
            Ok(()) => Ok(Some(Self(file))),
            Err(fs::TryLockError::WouldBlock) => Ok(None),
            Err(fs::TryLockError::Error(error)) => Err(error),
        }
    }

    pub fn file(&self) -> &File {
        &self.0
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        // Closing it comes next, which is all that would be left to do.
        let _ = self.0.unlock();
    }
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
        let lock = match File::options().read(true).write(true).open(&path) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
            result => result.with_context(|| format!("can't probe {}", path.display()))?,
        };
        let held = Held::take(lock)?;
        let is_live = held.is_none();
        let mut folder = path.with_extension("");
        // Older runs wrote their unrelated scratch path into the lock. Only a
        // dead lease can be read, through the handle that won the lock.
        if let Some(held) = &held
            && held.file().metadata()?.len() != 0
        {
            let mut legacy = String::new();
            held.file().read_to_string(&mut legacy)?;
            folder = PathBuf::from(legacy);
        }
        let lease = Lease { folder, lock: path };
        if is_live { &mut live } else { &mut dead }.push(lease);
    }
    Ok((live, dead))
}

/// Lets this user delete what is below a frozen folder.
pub fn thaw(path: &Path) -> io::Result<()> {
    if !fs::symlink_metadata(path)?.is_dir() {
        return Ok(());
    }
    set_mode(path, 0o700)?;
    for entry in fs::read_dir(path)? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            thaw(&entry.path())?;
        }
    }
    Ok(())
}

/// Deletes the folders of runs that ended without doing so.
fn sweep(runs: &Path, dead: Vec<Lease>) {
    for it in dead {
        let removed = if it.folder.parent() == Some(runs) {
            match thaw(&it.folder).and_then(|()| fs::remove_dir_all(&it.folder)) {
                Ok(()) => true,
                Err(error) if error.kind() == io::ErrorKind::NotFound => true,
                Err(_) => false,
            }
        } else {
            true
        };
        if removed {
            let _ = fs::remove_file(it.lock);
        }
    }
}

/// None if a collection deleted it meanwhile.
fn there<T>(read: io::Result<T>) -> io::Result<Option<T>> {
    match read {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        read => read.map(Some),
    }
}
