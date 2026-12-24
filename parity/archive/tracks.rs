//! What `tracks_cases` in `rattle/moq_archive_objects/src/cases.rt` does, with the index of moq's own reader. `fetch.sh` adds it to
//! moq-archive.

use std::ops::Range;

use kio::clock::Manual;

use super::*;
use crate::consumer::track::Hole;
use crate::layout::{Entry, Frame, Object};
use crate::parity::{Random, SEED, check, fold, fold_option};

thread_local! {
    static CLOCK: (tokio::runtime::Runtime, kio::clock::Installed) = {
        let runtime = tokio::runtime::Builder::new_current_thread().build().expect("a runtime");
        let clock = Manual::new().install(runtime.handle());
        (runtime, clock)
    };
}

fn small_start(byte: u8) -> Start {
    (u64::from(byte / 4 % 8), u64::from(byte % 4))
}

fn time_of(at: u8, ordered: bool, shift: u8) -> u64 {
    match ordered {
        true => u64::from(at) * 4 + u64::from(shift % 4),
        false if (at ^ shift) % 16 == 15 => u64::MAX - 3,
        false => u64::from((at ^ shift) % 32) * 3,
    }
}

fn wall(at: u64) -> Wall {
    Wall::UNIX_EPOCH
        .checked_add(Duration::from_nanos(at))
        .expect("a time")
}

fn nanos(at: Wall) -> u64 {
    at.checked_duration_since(Wall::UNIX_EPOCH)
        .expect("a time")
        .as_nanos() as u64
}

fn listing(at: u8, ordered: bool, shift: u8) -> Listing {
    let (group, frame) = small_start(at);
    let name = layout::Start { group, frame }.name().expect("a name");
    let stored = Stored {
        path: Path::from(format!("a/{name}")),
        modified: wall(time_of(at, ordered, shift)),
    };
    ((group, frame), stored)
}

fn listings(set: u32, ordered: bool, shift: u8) -> Vec<Listing> {
    let some = (0..32).filter(|at| (set >> at) & 1 == 1);
    some.map(|at| listing(at, ordered, shift)).collect()
}

fn runs(set: u16) -> Vec<Range<u64>> {
    let mut runs = SkipSet::default();
    (0..16)
        .filter(|at| (set >> at) & 1 == 1)
        .for_each(|at| runs.insert(at..at + 1));
    runs.into_vec()
}

fn beside(kind: u8, runs: Vec<Range<u64>>) -> Option<Object> {
    let skips = match kind % 4 {
        0 => return None,
        1 => None,
        _ => Some(runs),
    };
    let frames = vec![Frame {
        timestamp: None,
        payload: Default::default(),
    }];
    let entry = Entry {
        sequence: 99,
        frames,
        end: None,
    };
    Some(Object {
        frame_start: 0,
        entries: vec![entry],
        skips,
    })
}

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

fn fold_start(hash: u64, (group, frame): Start) -> u64 {
    fold(fold(hash, group), frame)
}

fn fold_place(hash: u64, start: Option<Start>) -> u64 {
    match start {
        Some(start) => fold_start(fold(hash, 1), start),
        None => fold(hash, 0),
    }
}

fn fold_starts(hash: u64, starts: &[(Start, Path)]) -> u64 {
    let hash = starts.iter().fold(hash, |hash, it| fold_start(hash, it.0));
    fold(hash, starts.len() as u64)
}

/// As `refresh_skips` takes in one record.
fn take_record(index: &mut Index, path: Path, runs: Vec<Range<u64>>) -> Vec<Range<u64>> {
    let mut late = Vec::new();
    if index.records.contains_key(&path) {
        return late;
    }
    for run in &runs {
        index.skips.insert(run.clone());
        late.extend(index.lost.take_range(run.clone()));
    }
    index.records.insert(path, runs);
    late
}

/// As `refresh_skips` drops the records that a whole listing lacks.
fn keep_records(index: &mut Index, listed: &[Path]) -> bool {
    let before = index.records.len();
    index
        .records
        .retain(|path, _| listed.binary_search(path).is_ok());
    let gone = index.records.len() < before;
    if gone {
        index.skips = SkipSet::default();
        for run in index.records.values().flatten() {
            index.skips.insert(run.clone());
        }
    }
    gone
}

fn fold_index(mut hash: u64, index: &Index, ordered: bool, other: Start) -> u64 {
    for byte in 0..32 {
        hash = fold(hash, index.contains(small_start(byte)).into());
        // The marks depend on the order in which objects expired.
        if ordered {
            hash = fold_option(hash, index.torn(small_start(byte)));
        }
    }
    let now = Wall::now();
    for group in 0..9 {
        let none = index.at((group, 0)).is_none();
        hash = match index.deadline(group) {
            None => fold(hash, 0),
            Some(at) if none => {
                assert_eq!(at, now);
                fold(hash, 1)
            }
            Some(at) => fold(fold(hash, 2), nanos(at)),
        };
    }
    for group in 0..16 {
        let is_lost = index.lost.within(group..group + 1).next().is_some();
        hash = fold(hash, is_lost.into());
    }
    hash = fold(hash, index.len() as u64);
    hash = fold(hash, index.due().is_some().into());
    hash = fold_place(hash, index.known);
    hash = fold_place(hash, index.newest().map(|it| it.0));
    hash = fold_place(hash, index.at(other).map(|it| it.0));
    let (holding, after) = index.holding(other.0, other.1);
    hash = fold_place(fold_starts(hash, &holding), after);
    fold_starts(hash, &index.around(other.0))
}

/// Arms the deadline of each object that the newest group doesn't need, by its latest time. moq does so only as newer objects
/// come. So if the store deletes the newest group's first object, or the newest object, moq may never give up one that is too old,
/// or may do so by a time that a later listing replaced.
fn arm(index: &mut Index) {
    let (Some(age), Some(protected)) = (index.retention, index.protected()) else {
        return;
    };
    let old = index.objects.range(..protected);
    let deadlines = old.filter_map(|(start, it)| Some((it.modified.checked_add(age)?, *start)));
    index.deadlines = deadlines.collect();
}

fn tracks(bytes: &[u8]) -> u64 {
    CLOCK.with(|(runtime, clock)| {
        let _entered = runtime.enter();
        run(bytes, clock)
    })
}

fn run(bytes: &[u8], clock: &kio::clock::Installed) -> u64 {
    let Some((mode, bytes)) = bytes.split_first() else {
        return 0;
    };
    let ordered = *mode >= 128;
    let info = Info::new(0, None).expect("valid");
    let mut index = Index::new(Path::from("a"), Path::from(".skips/a"), &info).expect("an index");
    index.retention = (mode % 4 != 0).then(|| Duration::from_nanos(u64::from(mode / 4 % 16) * 4));
    let mut hash = SEED;
    let mut now = 0;
    for it in bytes.as_chunks::<9>().0 {
        let [step, a, b, c, d, e, f, g, elapsed] = *it;
        now += u64::from(elapsed % 32);
        clock.step_wall(wall(now));
        let (at, other) = (small_start(a), small_start(f));
        let set = u32::from_le_bytes([b, c, d, e]);
        let record = |sequence: u64| {
            let name = layout::skip_name(sequence).expect("a name");
            Path::from(format!(".skips/a/{name}"))
        };
        match step % 16 {
            0..6 => {
                let before = index.objects.clone();
                index.add(&match step % 16 {
                    0..4 => vec![listing(a % 32, ordered, g)],
                    _ => listings(set, ordered, g),
                });
                let new = index.objects.keys().filter(|it| !before.contains_key(it));
                hash = fold(hash, new.count() as u64);
            }
            6 | 7 => {
                let through = if a % 4 == 0 { Some(other) } else { index.known };
                index.skips_due = false;
                index.reconcile(through, &listings(set, ordered, g));
                hash = fold(hash, index.skips_due.into());
            }
            8 => {
                hash = fold(hash, index.remove(at).into());
            }
            9 | 10 => {
                let mut sum = 0u64;
                let before: Vec<_> = index
                    .objects
                    .iter()
                    .map(|it| (*it.0, it.1.path.clone()))
                    .collect();
                index.expire(|path| {
                    let start = before
                        .iter()
                        .find(|it| it.1 == *path)
                        .expect("it was here")
                        .0;
                    sum = sum.wrapping_add(fold_start(SEED, start));
                });
                hash = fold(hash, sum);
            }
            11 | 12 => {
                let runs = runs(u16::from_le_bytes([b, c]) & u16::from_le_bytes([d, e]));
                let path = record(u64::from(a % 8));
                hash = fold(hash, index.records.contains_key(&path).into());
                for run in take_record(&mut index, path, runs) {
                    hash = fold(fold(hash, run.start), run.end);
                }
            }
            13 => {
                let listed = (0..8).filter(|at| (a >> at) & 1 == 1);
                let listed: Vec<_> = listed.map(record).collect();
                hash = fold(hash, keep_records(&mut index, &listed).into());
            }
            _ => {
                let lower = beside(g, runs(u16::from_le_bytes([b, c])));
                let upper = beside(g / 4, runs(u16::from_le_bytes([d, e])));
                let (one, two) = (u64::from(a % 16), u64::from(f % 16));
                let range = one.min(two)..one.max(two);
                let hole = Hole::new(range, lower.as_ref(), upper.as_ref(), &mut index);
                hash = fold_hole(hash, &hole);
            }
        }
        arm(&mut index);
        hash = fold_index(hash, &index, ordered, other);
    }
    hash
}

#[test]
fn tracks_agree() {
    let input = |random: &mut Random| {
        let mut bytes = random.bytes(1);
        for _ in 0..1 + random.below(14) {
            let mut it = random.bytes(9);
            // Mostly adds that rise, and listings that miss a few.
            if random.below(2) == 0 {
                it[0] = random.below(4) as u8;
                it[1] = (bytes.len() / 9 * 2) as u8 + random.below(5) as u8;
            } else if random.below(2) == 0 {
                (2..6).for_each(|at| it[at] |= random.next() as u8);
            }
            bytes.extend(it);
        }
        bytes
    };
    check(
        "tracks",
        500,
        Vec::new(),
        input,
        tracks,
        translated::tracks_cases,
    );
}
