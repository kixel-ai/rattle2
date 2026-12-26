//! Deletes what no run used for a while, and what is over the cache's size.
//!
//! A deleted entry is a miss, after which its step runs again. So this can cost time, and never changes what is proven.

use super::{Entry, Lease, PINS, UNPACKED, gate, leases, sweep};
use crate::mir::Kind;
use anyhow::{Context, Result, bail};
use serde::Serialize;
use snek::Digest;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::Path;
use std::time::{Duration, SystemTime};

/// The end of the names that an older snek gave the MIR, which this one has no use for.
const OLD_MIR: &str = ".mir";

#[cfg(test)]
mod test;

/// How much the cache may keep.
#[derive(Debug, Clone, Copy)]
pub struct Limits {
    /// How long an entry stays that no run uses.
    pub age: Duration,
    /// How many bytes all files may have. What was used last stays longest.
    pub size: u64,
}

/// What a collection did.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Collected {
    /// How many entries it deleted.
    pub entries: usize,
    /// How many objects it deleted.
    pub objects: usize,
    /// How many files it deleted that are quick to make again: unpacked copies of objects, and the Rust of `snek rs emit`.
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

/// Deletes what is over the limits at this time and pinned by no live run. With `is_dry` it only says what that would be.
///
/// It fails without deleting anything if it can't tell what a live run pins.
pub fn collect(root: &Path, limits: Limits, now: SystemTime, is_dry: bool) -> Result<Collected> {
    let runs = root.join("runs");
    if !runs.exists() {
        // No run opened it yet.
        return Ok(Collected {
            entries: 0,
            objects: 0,
            copies: 0,
            freed: 0,
            left: 0,
        });
    }
    // No run pins anything until this is over, so the pins stay as they are.
    let gate = gate(root)?;
    gate.lock()?;
    let (live, dead) = leases(&runs)?;
    let pins = pins(&live)?;
    if !is_dry {
        sweep(&runs, dead);
    }

    let mut held = Held::default();
    for (key, meta) in files(&root.join("steps"), "")? {
        let bytes = fs::read(root.join("steps").join(key.to_string()))?;
        // A damaged one names nothing, as no run will take it.
        let objects = Entry::parse(key, &bytes).map(|it| it.objects().into_iter().collect());
        held.entries.push(Used {
            key,
            at: meta.modified()?,
            size: meta.len(),
            objects: objects.unwrap_or_default(),
        });
    }
    for (digest, meta) in files(&root.join("objects"), ".zst")? {
        held.objects.insert(digest, meta.len());
    }
    let unpacked = root.join(UNPACKED);
    // An older snek makes none.
    if unpacked.exists() {
        for (digest, meta) in files(&unpacked, "")? {
            held.copies.insert(digest, (meta.modified()?, meta.len()));
        }
    }
    let (gone, collected) = choose(held, &pins, limits, now);
    if is_dry {
        return Ok(collected);
    }
    // The entries go first, so that if this is killed, none is left that names a deleted object.
    for key in gone.entries {
        fs::remove_file(root.join("steps").join(key.to_string()))?;
    }
    for digest in gone.copies {
        fs::remove_file(unpacked.join(digest.to_string()))?;
    }
    for digest in gone.objects {
        fs::remove_file(root.join("objects").join(format!("{digest}.zst")))?;
    }
    for (flake, meta) in files(&root.join("roots"), "")? {
        if is_old(meta.modified()?, limits, now) {
            fs::remove_file(root.join("roots").join(flake.to_string()))?;
        }
    }
    let checked = root.join(crate::checked::FOLDER);
    // An older snek makes none.
    if checked.exists() {
        for (tree, meta) in files(&checked, "")? {
            if is_old(meta.modified()?, limits, now) {
                fs::remove_file(checked.join(tree.to_string()))?;
            }
        }
    }
    // Whoever needs such a file again makes or fetches it.
    let mirs = root.join("mir");
    let kinds = Kind::ALL.map(Kind::suffix).into_iter().chain([OLD_MIR]);
    for suffix in kinds.filter(|_| mirs.exists()) {
        for (digest, meta) in files(&mirs, suffix)? {
            if is_old(meta.modified()?, limits, now) {
                fs::remove_file(mirs.join(format!("{digest}{suffix}")))?;
            }
        }
    }
    Ok(collected)
}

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
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        let name = entry.file_name();
        let digest = name.to_str().and_then(|it| it.strip_suffix(suffix));
        if let Some(digest) = digest.and_then(|it| it.parse().ok()) {
            found.push((digest, entry.metadata()?));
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
