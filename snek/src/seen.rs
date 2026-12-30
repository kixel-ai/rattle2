//! The hashes of files that an earlier run read whole, for as long as nothing about them changed since. Only what leaves nothing for a
//! proof goes by them: `snek status`, a `snek prove` that finds every step in the cache, and the trials of `snek check`. Rattle's
//! library is read whole before the first step that others may reuse, for `--no-cache`, `--write` and `--upload` before anything
//! else, and by `snek toolchain` and `snek cache verify`.
//!
//! A write changes a file's `ctime`, which no program can set, and so does a chmod or a rename. What changes nothing there, such as
//! a disk that loses a bit, shows only when a run reads the bytes, as those do.

use anyhow::Result;
use snek::Digest;
use std::collections::{BTreeMap, HashMap};
use std::fs::{self, File, Metadata};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, SystemTime};

#[cfg(test)]
pub mod test;

/// What a file of these starts with. Another version of it is as good as none.
const HEADER: &[u8] = b"snek seen 1\n";
/// A digest, and what `Stamp` has.
const RECORD: usize = 2 * 32 + 6 * 8;
/// How old a file's last change has to be before its hash is noted. A second change in the same tick of the kernel's clock, of up to
/// 10 ms, could leave the same times.
const SETTLED: Duration = Duration::from_millis(100);

/// All that a write to a file, or another file in its place, would change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stamp {
    /// Its device, inode, size, `mtime`, `ctime` and mode.
    parts: [i64; 6],
}

impl Stamp {
    /// None where the system doesn't say, and then every run reads the file.
    #[cfg(unix)]
    pub fn of(meta: &Metadata) -> Option<Self> {
        use std::os::unix::fs::MetadataExt;
        let time = |seconds: i64, rest: i64| seconds.checked_mul(1_000_000_000)?.checked_add(rest);
        Some(Stamp {
            parts: [
                meta.dev().cast_signed(),
                meta.ino().cast_signed(),
                meta.size().cast_signed(),
                time(meta.mtime(), meta.mtime_nsec())?,
                time(meta.ctime(), meta.ctime_nsec())?,
                meta.mode().into(),
            ],
        })
    }

    #[cfg(not(unix))]
    pub fn of(_: &Metadata) -> Option<Self> {
        None
    }

    /// Whether another change after this time would show.
    fn is_settled(&self, at: SystemTime) -> bool {
        let [_, _, _, _, changed, _] = self.parts;
        let at = at.duration_since(SystemTime::UNIX_EPOCH).ok();
        let at = at.and_then(|it| i64::try_from(it.checked_sub(SETTLED)?.as_nanos()).ok());
        at.is_some_and(|it| changed <= it)
    }
}

/// A file while it is read, whose hash is only noted if nothing changed it meanwhile.
pub struct Reading {
    stamp: Option<Stamp>,
}

impl Reading {
    /// Before the first byte is read, at this time.
    pub fn start(file: &File, now: SystemTime) -> Result<Self> {
        let stamp = Stamp::of(&file.metadata()?);
        Ok(Reading {
            stamp: stamp.filter(|it| it.is_settled(now)),
        })
    }

    /// After the last one.
    pub fn end(self, file: &File) -> Result<Option<Stamp>> {
        let now = Stamp::of(&file.metadata()?);
        Ok(self.stamp.filter(|it| now == Some(*it)))
    }
}

type Known = HashMap<Digest, (Stamp, Digest)>;

#[derive(Default)]
struct State {
    /// What the file has, once something asked.
    known: Option<Known>,
    /// What this run found, or found wrong.
    changes: BTreeMap<Digest, Option<(Stamp, Digest)>>,
}

/// A file with the stamps and hashes of others, each under a digest that names it.
pub struct Seen {
    path: PathBuf,
    state: Mutex<State>,
}

impl Seen {
    pub fn new(path: PathBuf) -> Self {
        Seen {
            path,
            state: Mutex::default(),
        }
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The hash that this file had, if it is still as it was then.
    pub fn get(&self, name: Digest, now: Option<Stamp>) -> Option<Digest> {
        let mut state = self.state();
        let State { known, changes } = &mut *state;
        let known = known.get_or_insert_with(|| load(&self.path));
        let noted = match changes.get(&name) {
            Some(it) => it.as_ref(),
            None => known.get(&name),
        };
        noted
            .filter(|it| Some(it.0) == now)
            .map(|(_, digest)| *digest)
    }

    /// Notes a hash that this run took of all bytes, if there is a stamp for it.
    pub fn note(&self, name: Digest, stamp: Option<Stamp>, digest: Digest) {
        if let Some(stamp) = stamp {
            self.state().changes.insert(name, Some((stamp, digest)));
        }
    }

    /// Forgets a file whose bytes aren't what they were, whatever its stamp says.
    pub fn forget(&self, name: Digest) {
        self.state().changes.insert(name, None);
    }

    /// Writes what this run found, beside what others wrote meanwhile, and leaves out what is gone.
    pub fn save(&self, is_there: impl Fn(Digest) -> bool) -> Result<()> {
        let changes = std::mem::take(&mut self.state().changes);
        if changes.is_empty() {
            return Ok(());
        }
        if let Some(folder) = self.path.parent() {
            fs::create_dir_all(folder)?;
        }
        let lock = crate::store::open_lock(self.path.with_extension("lock"))?;
        lock.lock()?;
        let mut known = load(&self.path);
        for (name, noted) in changes {
            match noted {
                Some(it) => known.insert(name, it),
                None => known.remove(&name),
            };
        }
        known.retain(|name, _| is_there(*name));
        let mut records = Vec::with_capacity(known.len().saturating_mul(RECORD));
        for (name, (stamp, digest)) in &known {
            records.extend_from_slice(name.as_bytes());
            records.extend_from_slice(digest.as_bytes());
            records.extend(stamp.parts.iter().flat_map(|it| it.to_le_bytes()));
        }
        let seal = Digest::of(&records);
        crate::repo::write(&self.path, &[HEADER, seal.as_bytes(), &records].concat())
    }
}

/// What a file of these has, or nothing if it isn't as it was written. Then all that it named is read again.
fn load(path: &Path) -> Known {
    let bytes = fs::read(path).unwrap_or_default();
    parse(&bytes).unwrap_or_default()
}

fn parse(bytes: &[u8]) -> Option<Known> {
    let (seal, records) = bytes.strip_prefix(HEADER)?.split_first_chunk()?;
    if Digest::of(records) != Digest::from_hash(*seal) {
        return None;
    }
    let record = |it: &[u8]| {
        let (name, rest) = it.split_first_chunk()?;
        let (digest, rest) = rest.split_first_chunk()?;
        let mut parts = [0; 6];
        for (part, bytes) in parts.iter_mut().zip(rest.as_chunks().0) {
            *part = i64::from_le_bytes(*bytes);
        }
        let digest = Digest::from_hash(*digest);
        Some((Digest::from_hash(*name), (Stamp { parts }, digest)))
    };
    records.chunks(RECORD).map(record).collect()
}
