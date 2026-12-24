//! Deletes what no run used for a while, and what is over the cache's size.
//!
//! A deleted entry is a miss, after which its step runs again. So this can cost time, and never changes what is proven.

use super::{Entry, Lease, PINS, gate, leases, sweep};
use anyhow::{Context, Result, bail};
use serde::Serialize;
use snek::Digest;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::Path;
use std::time::{Duration, SystemTime};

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
    /// How many bytes those had.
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

    let mut entries = Vec::new();
    for (key, meta) in files(&root.join("steps"), "")? {
        let bytes = fs::read(root.join("steps").join(key.to_string()))?;
        // A damaged one names nothing, as no run will take it.
        let objects = Entry::parse(key, &bytes).map(|it| it.objects().into_iter().collect());
        entries.push(Used {
            key,
            at: meta.modified()?,
            size: meta.len(),
            objects: objects.unwrap_or_default(),
        });
    }
    let objects: BTreeMap<_, _> = files(&root.join("objects"), ".zst")?
        .into_iter()
        .map(|(digest, meta)| (digest, meta.len()))
        .collect();
    let (entries, objects, collected) = choose(entries, &objects, &pins, limits, now);
    if is_dry {
        return Ok(collected);
    }
    // The entries go first, so that if this is killed, none is left that names a deleted object.
    for key in entries {
        fs::remove_file(root.join("steps").join(key.to_string()))?;
    }
    for digest in objects {
        fs::remove_file(root.join("objects").join(format!("{digest}.zst")))?;
    }
    for (flake, meta) in files(&root.join("roots"), "")? {
        if is_old(meta.modified()?, limits, now) {
            fs::remove_file(root.join("roots").join(flake.to_string()))?;
        }
    }
    // Whoever needs that MIR again proves or fetches it.
    let mirs = root.join("mir");
    let mirs = if mirs.exists() {
        files(&mirs, ".mir")?
    } else {
        Vec::new()
    };
    for (digest, meta) in mirs {
        if is_old(meta.modified()?, limits, now) {
            fs::remove_file(root.join("mir").join(format!("{digest}.mir")))?;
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
fn files(folder: &Path, suffix: &str) -> Result<Vec<(Digest, fs::Metadata)>> {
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

/// Which entries and objects go: those that are old, then those that were used longest ago until the rest fits, and each
/// object that is then named by no entry.
fn choose(
    mut entries: Vec<Used>,
    objects: &BTreeMap<Digest, u64>,
    pins: &BTreeSet<Digest>,
    limits: Limits,
    now: SystemTime,
) -> (Vec<Digest>, Vec<Digest>, Collected) {
    let mut names = BTreeMap::<Digest, usize>::new();
    for digest in entries.iter().flat_map(|it| &it.objects).chain(pins) {
        let count = names.entry(*digest).or_default();
        *count = count.saturating_add(1);
    }
    let sizes = entries
        .iter()
        .map(|it| it.size)
        .chain(objects.values().copied());
    let total = sizes.fold(0, u64::saturating_add);
    let mut left = total;
    let (mut old, mut unnamed) = (Vec::new(), Vec::new());
    for (digest, size) in objects {
        if !names.contains_key(digest) {
            unnamed.push(*digest);
            left = left.saturating_sub(*size);
        }
    }
    entries.sort_by_key(|it| (it.at, it.key));
    for entry in entries {
        if pins.contains(&entry.key) || !(is_old(entry.at, limits, now) || left > limits.size) {
            continue;
        }
        old.push(entry.key);
        left = left.saturating_sub(entry.size);
        for digest in entry.objects {
            let Some(count) = names.get_mut(&digest) else {
                continue;
            };
            *count = count.saturating_sub(1);
            if let (0, Some(size)) = (*count, objects.get(&digest)) {
                unnamed.push(digest);
                left = left.saturating_sub(*size);
            }
        }
    }
    let collected = Collected {
        entries: old.len(),
        objects: unnamed.len(),
        freed: total.saturating_sub(left),
        left,
    };
    (old, unnamed, collected)
}
