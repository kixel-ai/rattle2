//! Deletes what no run used for a while, and what is over the cache's size.
//!
//! A deleted entry is a miss, after which its step runs again. So this can cost time, and never changes what is proven.

use super::{Entry, Lease, PINS, TOOLS, UNPACKED, UNPACKING, gate, leases, sweep, there};
use crate::mir::Kind;
use anyhow::{Context, Result, bail};
use serde::Serialize;
use snek::Digest;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

mod extras;

/// The end of the names that an older snek gave the MIR, which this one has no use for.
const OLD_MIR: &str = ".mir";

#[cfg(test)]
mod test;

/// How much the cache may keep.
#[derive(Debug, Clone, Copy, Serialize, serde::Deserialize)]
pub struct Limits {
    /// How long an entry stays that no run uses.
    pub age: Duration,
    /// How many bytes all files may have. What was used last stays longest.
    pub size: u64,
}

/// What a collection did.
#[derive(Debug, Default, PartialEq, Eq, Serialize)]
pub struct Collected {
    /// How many entries it deleted.
    pub entries: usize,
    /// How many objects it deleted.
    pub objects: usize,
    /// How many other files it deleted, including unpacked copies, native tools and emitted Rust.
    pub copies: usize,
    /// How many bytes all of those had.
    pub freed: u64,
    /// How many bytes are left.
    pub left: u64,
}

/// An entry, as far as this needs it.
#[derive(Debug, Clone)]
struct Used {
    key: Digest,
    at: SystemTime,
    size: u64,
    objects: Vec<Digest>,
}

/// What the cache has, as far as this needs it.
#[derive(Debug, Clone, Default)]
struct Held {
    entries: Vec<Used>,
    /// The size of each.
    objects: BTreeMap<Digest, u64>,
    /// When each was last used, and its size.
    copies: BTreeMap<Digest, (SystemTime, u64)>,
}

/// What goes.
#[derive(Debug, Default)]
struct Gone {
    entries: Vec<Digest>,
    objects: Vec<Digest>,
    copies: Vec<Digest>,
}

/// One successful automatic pass per hour. A tighter budget applies immediately. The lock is
/// independent of opening, so a write never queues behind another run's scan.
pub fn throttled<T>(
    root: &Path,
    limits: Limits,
    now: SystemTime,
    run: impl FnOnce() -> Result<T>,
) -> Result<()> {
    let stamp = root.join(".collect-stamp");
    let lock = super::open_lock(root.join(".collect-lock"))?;
    let Some(_held) = super::Held::take(lock)? else {
        return Ok(());
    };
    if let Some(file) = there(fs::File::open(&stamp))?
        && now
            .duration_since(file.metadata()?.modified()?)
            .is_ok_and(|age| age < Duration::from_secs(3600))
        && let Ok(last) = serde_json::from_reader::<_, Limits>(file)
        && limits.size >= last.size
        && limits.age >= last.age
    {
        return Ok(());
    }
    run()?;
    crate::repo::place(&stamp, |file| {
        serde_json::to_writer(&mut *file, &limits)?;
        Ok(file.as_file().set_modified(now)?)
    })
}

/// An observation made before taking the gate. Compare the identity too, since a run
/// may replace a file with one stamped with its own (earlier) start time.
#[derive(PartialEq, Eq)]
struct Version {
    at: SystemTime,
    size: u64,
    stamp: Option<crate::seen::Stamp>,
}

impl Version {
    fn of(meta: &fs::Metadata) -> io::Result<Self> {
        Ok(Self {
            at: meta.modified()?,
            size: meta.len(),
            stamp: crate::seen::Stamp::of(meta),
        })
    }

    fn read(path: &Path) -> io::Result<Option<Self>> {
        there(path.symlink_metadata())?
            .as_ref()
            .map(Self::of)
            .transpose()
    }

    fn unchanged(&self, path: &Path) -> io::Result<bool> {
        Ok(Self::read(path)?.as_ref() == Some(self))
    }
}

struct Scan {
    held: Held,
    steps: Option<Version>,
    entries: BTreeMap<Digest, Version>,
    objects: BTreeMap<Digest, Version>,
    copies: BTreeMap<Digest, Version>,
    markers: Vec<(PathBuf, Version, Option<crate::checked::Dependencies>)>,
    extras: extras::Extras,
}

impl Scan {
    /// No opening lock while walking the cache, hashing receipts, or parsing JSON.
    fn read(root: &Path, limits: Limits, now: SystemTime) -> Result<Self> {
        let mut held = Held::default();
        let folder = root.join("steps");
        let steps = Version::read(&folder)?;
        let mut entries = BTreeMap::new();
        for (key, meta) in files(&folder, "")? {
            let Some(bytes) = there(fs::read(folder.join(key.to_string())))? else {
                continue;
            };
            let version = Version::of(&meta)?;
            // A damaged one names nothing, as no run will take it.
            let objects = Entry::parse(key, &bytes).map(|it| it.objects().into_iter().collect());
            held.entries.push(Used {
                key,
                at: version.at,
                size: version.size,
                objects: objects.unwrap_or_default(),
            });
            entries.insert(key, version);
        }
        let mut objects = BTreeMap::new();
        for (key, meta) in files(&root.join("objects"), ".zst")? {
            held.objects.insert(key, meta.len());
            objects.insert(key, Version::of(&meta)?);
        }
        let mut copies = BTreeMap::new();
        for (key, meta) in files(&root.join(UNPACKED), "")? {
            held.copies.insert(key, (meta.modified()?, meta.len()));
            copies.insert(key, Version::of(&meta)?);
        }
        let mut markers = Vec::new();
        let folder = root.join(crate::checked::FOLDER);
        for (key, meta) in files(&folder, "")? {
            let path = folder.join(key.to_string());
            let Some(bytes) = there(fs::read(&path))? else {
                continue;
            };
            let used = crate::checked::Marker::parse(key, &bytes).map(|it| it.dependencies);
            markers.push((path, Version::of(&meta)?, used));
        }
        Ok(Self {
            held,
            steps,
            entries,
            objects,
            copies,
            markers,
            extras: extras::Extras::read(root, limits, now)?,
        })
    }

    fn finish(
        self,
        root: &Path,
        limits: Limits,
        now: SystemTime,
        is_dry: bool,
    ) -> Result<Collected> {
        let runs = root.join("runs");
        let gate = gate(root)?;
        gate.lock()?;
        let (live, dead) = if runs.is_dir() {
            leases(&runs)?
        } else {
            Default::default()
        };
        let pins = pins(&live)?;
        if !is_dry {
            sweep(&runs, dead);
        }
        let (mut gone, mut done) = choose(self.held, &pins, limits, now);
        // A writer can publish a new receipt and exit during the scan, leaving no live
        // pin. If the directory changed, its new references are unknown. Leave objects
        // for the next pass, even those that looked orphaned.
        let steps = root.join("steps");
        let changed = self.steps != Version::read(&steps)?;
        let mut recheck = |keys: &mut Vec<Digest>,
                           versions: &BTreeMap<Digest, Version>,
                           folder: &Path,
                           suffix: &str,
                           spare: bool|
         -> Result<()> {
            let mut keep = Vec::new();
            for key in keys.drain(..) {
                let version = versions.get(&key).context("missing snapshot")?;
                if spare || !version.unchanged(&folder.join(format!("{key}{suffix}")))? {
                    done.left = done.left.saturating_add(version.size);
                    done.freed = done.freed.saturating_sub(version.size);
                } else {
                    keep.push(key);
                }
            }
            *keys = keep;
            Ok(())
        };
        recheck(&mut gone.entries, &self.entries, &steps, "", false)?;
        let spared = gone.entries.len() != done.entries;
        recheck(
            &mut gone.objects,
            &self.objects,
            &root.join("objects"),
            ".zst",
            changed || spared,
        )?;
        recheck(
            &mut gone.copies,
            &self.copies,
            &root.join(UNPACKED),
            "",
            false,
        )?;
        done.entries = gone.entries.len();
        done.objects = gone.objects.len();
        done.copies = gone.copies.len();
        if !is_dry {
            let entries = BTreeSet::from_iter(gone.entries);
            let objects = BTreeSet::from_iter(gone.objects);
            for (path, version, used) in self.markers {
                if (is_old(version.at, limits, now)
                    || used.is_none_or(|it| {
                        !it.steps.is_disjoint(&entries) || !it.objects.is_disjoint(&objects)
                    }))
                    && version.unchanged(&path)?
                {
                    there(fs::remove_file(path))?;
                }
            }
            // Remove receipts first, so interruption can leave only unreferenced objects.
            for key in entries {
                there(fs::remove_file(steps.join(key.to_string())))?;
            }
            for key in gone.copies {
                there(fs::remove_file(root.join(UNPACKED).join(key.to_string())))?;
            }
            for key in objects {
                there(fs::remove_file(
                    root.join("objects").join(format!("{key}.zst")),
                ))?;
            }
        }
        self.extras
            .remove(&pins, &mut done, is_dry, gate, limits, now)?;
        Ok(done)
    }
}

/// Deletes what is over the limits and pinned by no live run. Fails before deleting
/// anything if it cannot tell what a run pins. Explicit prune always scans.
pub fn collect(root: &Path, limits: Limits, now: SystemTime, is_dry: bool) -> Result<Collected> {
    if !root.try_exists()? {
        return Ok(Collected::default());
    }
    Scan::read(root, limits, now)?.finish(root, limits, now, is_dry)
}

/// What `snek release` keeps: the documented APIs of published crates, and their archives.
const RELEASES: [&str; 2] = ["release/rustdoc", "release/crates"];

/// All that live runs pin.
fn pins(live: &[Lease]) -> Result<BTreeSet<Digest>> {
    let mut pins = BTreeSet::new();
    for it in live {
        let text = match fs::read_to_string(it.folder.join(PINS)) {
            // It deletes its lock before its folder, so this one just ended.
            Err(error) if error.kind() == io::ErrorKind::NotFound && !it.lock.exists() => continue,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                bail!("a run of an older snek goes on, which doesn't say what it uses")
            }
            text => text?,
        };
        for line in text.lines() {
            let digest = line.parse().ok();
            pins.insert(
                digest
                    .with_context(|| format!("the pins of {} are cut off", it.folder.display()))?,
            );
        }
    }
    Ok(pins)
}

/// The files of a folder that are named by a hash. Others aren't ours to delete.
pub(super) fn files(folder: &Path, suffix: &str) -> Result<Vec<(Digest, fs::Metadata)>> {
    let mut found = Vec::new();
    let Some(entries) = there(fs::read_dir(folder))? else {
        return Ok(found);
    };
    for entry in entries {
        let Some(entry) = there(entry)? else { continue };
        let name = entry.file_name();
        let digest = name.to_str().and_then(|it| it.strip_suffix(suffix));
        if let Some(digest) = digest.and_then(|it| it.parse().ok())
            && let Some(meta) = there(entry.metadata())?
        {
            found.push((digest, meta));
        }
    }
    Ok(found)
}

/// Whether nothing used it for too long. A clock that was ahead once makes nothing old.
fn is_old(at: SystemTime, limits: Limits, now: SystemTime) -> bool {
    now.duration_since(at).is_ok_and(|it| it > limits.age)
}

/// Which files go: entries that are old, and while the rest is too large, first the copies and then the entries that were
/// used longest ago. An object goes that is then named by no entry, and a copy goes with its object. What is pinned stays.
fn choose(
    held: Held,
    pins: &BTreeSet<Digest>,
    limits: Limits,
    now: SystemTime,
) -> (Gone, Collected) {
    let Held {
        mut entries,
        objects,
        mut copies,
    } = held;
    let mut names = BTreeMap::<Digest, usize>::new();
    for digest in entries.iter().flat_map(|it| &it.objects).chain(pins) {
        let count = names.entry(*digest).or_default();
        *count = count.saturating_add(1);
    }
    let sizes = entries.iter().map(|it| it.size);
    let sizes = sizes.chain(objects.values().copied());
    let total = sizes
        .chain(copies.values().map(|it| it.1))
        .fold(0, u64::saturating_add);
    let mut left = total;
    let mut gone = Gone::default();
    // An older snek leaves the copy when it deletes an object.
    let is_kept =
        |it: &Digest| pins.contains(it) || objects.contains_key(it) && names.contains_key(it);
    for (digest, (_, size)) in copies.extract_if(.., |digest, _| !is_kept(digest)) {
        gone.copies.push(digest);
        left = left.saturating_sub(size);
    }
    for (digest, size) in &objects {
        if !names.contains_key(digest) {
            gone.objects.push(*digest);
            left = left.saturating_sub(*size);
        }
    }
    entries.retain(|it| !pins.contains(&it.key));
    entries.sort_by_key(|it| (it.at, it.key));
    let young = entries.partition_point(|it| is_old(it.at, limits, now));
    let young = entries.split_off(young);
    let mut drop_entry = |entry: Used, copies: &mut BTreeMap<_, (_, u64)>, gone: &mut Gone| {
        let mut freed = entry.size;
        gone.entries.push(entry.key);
        for digest in entry.objects {
            let Some(count) = names.get_mut(&digest) else {
                continue;
            };
            *count = count.saturating_sub(1);
            if *count > 0 {
                continue;
            }
            if let Some(size) = objects.get(&digest) {
                gone.objects.push(digest);
                freed = freed.saturating_add(*size);
            }
            if let Some((_, size)) = copies.remove(&digest) {
                gone.copies.push(digest);
                freed = freed.saturating_add(size);
            }
        }
        freed
    };
    for entry in entries {
        left = left.saturating_sub(drop_entry(entry, &mut copies, &mut gone));
    }
    // A run only has to unpack these again.
    let unpinned = copies.iter().filter(|it| !pins.contains(it.0));
    let mut unpinned: Vec<_> = unpinned.map(|(digest, it)| (it.0, *digest, it.1)).collect();
    unpinned.sort_unstable();
    for (_, digest, size) in unpinned {
        if left > limits.size {
            copies.remove(&digest);
            gone.copies.push(digest);
            left = left.saturating_sub(size);
        }
    }
    for entry in young {
        if left > limits.size {
            left = left.saturating_sub(drop_entry(entry, &mut copies, &mut gone));
        }
    }
    let collected = Collected {
        entries: gone.entries.len(),
        objects: gone.objects.len(),
        copies: gone.copies.len(),
        freed: total.saturating_sub(left),
        left,
    };
    (gone, collected)
}
