//! What `rattle/moq_archive/src/cases.rt` does with an index, with moq's own code. `fetch.sh` adds it to moq-archive.

use std::ops::Range;

use super::*;
use crate::consumer::track::Hole;
use crate::layout::Object;
use crate::parity::{Random, SEED, check, fold};

fn small_start(byte: u8) -> Start {
    (u64::from(byte / 2 % 16), u64::from(byte % 2))
}

fn starts(set: u32) -> Vec<Start> {
    (0..32)
        .filter(|at| (set >> at) & 1 == 1)
        .map(|at| small_start(at as u8))
        .collect()
}

fn listing(start: Start) -> Listing {
    let (group, frame) = start;
    let name = layout::Start { group, frame }.name().expect("a name");
    let stored = Stored {
        path: Path::from(format!("a/{name}")),
        modified: Wall::UNIX_EPOCH,
    };
    (start, stored)
}

fn runs(set: u16) -> Vec<Range<u64>> {
    let mut runs = SkipSet::default();
    (0..16)
        .filter(|at| (set >> at) & 1 == 1)
        .for_each(|at| runs.insert(at..at + 1));
    runs.into_vec()
}

fn bound(kind: u8, runs: Vec<Range<u64>>) -> Option<Object> {
    let skips = match kind % 4 {
        0 => return None,
        1 => None,
        _ => Some(runs),
    };
    Some(Object {
        skips,
        ..Object::default()
    })
}

/// What became of groups 0 to 15.
fn fold_hole(hash: u64, hole: &Hole) -> u64 {
    let (skipped, lost) = match hole {
        Hole::Unrecorded(_) => (&[][..], &[][..]),
        Hole::Recorded { skipped, lost } => (&skipped[..], &lost[..]),
    };
    (0..16).fold(hash, |hash, group| {
        let within = |runs: &[Range<u64>]| runs.iter().find(|it| it.contains(&group)).cloned();
        match (within(skipped), within(lost)) {
            (None, None) => fold(hash, 0),
            (Some(run), None) => fold(fold(fold(hash, 1), run.start), run.end),
            (None, Some(run)) => fold(fold(fold(hash, 2), run.start), run.end),
            _ => panic!("moq gives group {group} two fates"),
        }
    })
}

fn fold_place(hash: u64, start: Option<Start>) -> u64 {
    match start {
        Some((group, frame)) => fold(fold(fold(hash, 1), group), frame),
        None => fold(hash, 0),
    }
}

/// As `missing` reads a listing.
fn is_gone(path: &Path, listing: &[Start], exhausted: bool) -> bool {
    let paths: Vec<_> = listing.iter().map(|it| self::listing(*it).1.path).collect();
    for next in &paths {
        if let Some(gone) = confirmation(path, Some(next)) {
            return gone;
        }
    }
    exhausted && confirmation(path, None).expect("a verdict")
}

fn indexes(bytes: &[u8]) -> u64 {
    let info = Info::new(0, None).expect("valid");
    let mut index = Index::new(Path::from("a"), Path::from(".skips/a"), &info).expect("an index");
    let mut hash = SEED;
    for it in bytes.as_chunks::<8>().0 {
        let [operation, a, b, c, d, e, f, g] = *it;
        let (at, other) = (small_start(a), small_start(f));
        let set = u32::from_le_bytes([b, c, d, e]);
        match operation % 8 {
            0 | 1 => {
                let before = index.len();
                index.add(&[listing(at)]);
                hash = fold(hash, (index.len() > before).into());
            }
            2 | 3 => {
                let through = if g % 4 == 0 { Some(other) } else { index.known };
                let found: Vec<_> = starts(set).into_iter().map(listing).collect();
                index.skips_due = false;
                index.reconcile(through, &found);
                hash = fold(hash, index.skips_due.into());
            }
            4 => {
                let gone = is_gone(&listing(at).1.path, &starts(set), g % 2 == 1);
                if gone {
                    index.remove(at);
                }
                hash = fold(hash, gone.into());
            }
            5 => {
                for run in runs(u16::from_le_bytes([b, c])) {
                    index.skips.insert(run);
                }
            }
            _ => {
                let lower = bound(g, runs(u16::from_le_bytes([b, c])));
                let upper = bound(g / 4, runs(u16::from_le_bytes([d, e])));
                let (one, two) = (u64::from(a % 16), u64::from(f % 16));
                let range = one.min(two)..one.max(two);
                hash = fold_hole(
                    hash,
                    &Hole::new(range, lower.as_ref(), upper.as_ref(), &mut index),
                );
            }
        }
        for byte in 0..32 {
            hash = fold(hash, index.contains(small_start(byte)).into());
        }
        hash = fold(hash, index.len() as u64);
        hash = fold(hash, index.due().is_some().into());
        hash = fold_place(hash, index.known);
        hash = fold_place(hash, index.newest().map(|it| it.0));
        hash = fold_place(hash, index.at(other).map(|it| it.0));
    }
    hash
}

#[test]
fn indexes_agree() {
    let input = |random: &mut Random| {
        let mut bytes = Vec::new();
        for _ in 0..1 + random.below(12) {
            let mut it = random.bytes(8);
            // Mostly adds that rise, and listings that miss a few.
            if random.below(2) == 0 {
                it[0] = random.below(2) as u8;
                it[1] = (bytes.len() / 8 * 2) as u8 + random.below(4) as u8;
            } else if random.below(2) == 0 {
                (1..5).for_each(|at| it[at] |= random.next() as u8);
            }
            bytes.extend(it);
        }
        bytes
    };
    check(
        "indexes",
        400,
        Vec::new(),
        input,
        indexes,
        translated::indexes_cases,
    );
}
