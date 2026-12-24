//! What `retained_cases` in `rattle/moq_archive_objects/src/cases.rt` does, with the DVR of moq's own recorder. `fetch.sh` adds it
//! to moq-archive.

use std::cell::RefCell;

use kio::clock::Manual;
use object_store::memory::InMemory;

use super::*;
use crate::layout::{Name, Start as Key};
use crate::parity::{Random, SEED, check, fold, fold_option};
use crate::producer::resume::{Stored, StoredSkip};
use crate::producer::{Config, Dvr};

/// A runtime on this thread with a clock of its own, which only a case moves.
struct Host {
    runtime: tokio::runtime::Runtime,
    clock: kio::clock::Installed,
    broadcast: moq_net::broadcast::Producer,
}

thread_local! {
    static HOST: RefCell<Option<Host>> = const { RefCell::new(None) };
}

fn host() -> Host {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .build()
        .expect("a runtime");
    let clock = Manual::new().install(runtime.handle());
    let broadcast = {
        let _entered = runtime.enter();
        moq_net::broadcast::Info::new().produce()
    };
    Host {
        runtime,
        clock,
        broadcast,
    }
}

fn next(bytes: &mut &[u8]) -> u8 {
    let Some((first, rest)) = bytes.split_first() else {
        return 0;
    };
    *bytes = rest;
    *first
}

fn object_path(group: u64, frame: u64) -> Path {
    Path::from(format!(
        "rec/a/{}",
        Key { group, frame }.name().expect("a name")
    ))
}

fn fold_paths(hash: u64, paths: &[Path]) -> u64 {
    let hash = paths.iter().fold(hash, |hash, path| {
        let name = Name::parse(path.filename().expect("a name")).expect("its own");
        let Name::Object(start) = name else {
            panic!("{path} is no object");
        };
        fold(fold(hash, start.group), start.frame)
    });
    fold(hash, paths.len() as u64)
}

fn building(frame: u64, groups: &[u64]) -> Building {
    let entries = groups.iter().map(|&sequence| Entry {
        sequence,
        frames: vec![Frame {
            timestamp: None,
            payload: Bytes::new(),
        }],
        end: None,
    });
    Building {
        object: Object {
            frame_start: frame,
            entries: entries.collect(),
            skips: None,
        },
        skips: SkipSet::default(),
        opened: kio::clock::now(),
        unstored: kio::clock::now(),
        run_pts: 0,
        run_at: kio::clock::now(),
    }
}

fn retained(bytes: &[u8]) -> u64 {
    HOST.with_borrow_mut(|it| {
        let host = it.get_or_insert_with(host);
        let _entered = host.runtime.enter();
        run(bytes, host)
    })
}

fn run(mut bytes: &[u8], host: &Host) -> u64 {
    let bytes = &mut bytes;
    let (keep, found, records) = (next(bytes) % 32, next(bytes) % 4, next(bytes));
    let begun = kio::clock::now();
    let second = Duration::from_secs(1);
    let dvr = Dvr::new(
        second * u32::from(keep / 2),
        second * u32::from(keep - keep / 2),
    );
    let shared = Arc::new(Shared {
        store: crate::Store::new(InMemory::new(), "rec"),
        broadcast: host.broadcast.consume(),
        config: Config {
            dvr: Some(dvr),
            version: 3,
            ..Config::default()
        },
        finish: kio::Producer::new(false),
    });
    let info = Info::new(0, None).expect("valid");
    let groups: Vec<u64> = (0..u64::from(found)).map(|it| it * 2).collect();
    let mut group = 2 * u64::from(found);
    let skips: Vec<_> = (0..u64::from(records % 3))
        .filter(|_| found > 0)
        .map(|at| {
            let seq = at * (1 + u64::from(records / 32));
            StoredSkip {
                seq,
                high: u64::from(records / 3 % 8),
                path: Path::from(format!("rec/.skips/a/{seq:019}")),
            }
        })
        .collect();
    let stored = groups.split_last().map(|(newest, superseded)| {
        Resumed::Held(Stored {
            info_bytes: info.encode().expect("bytes"),
            info,
            superseded: superseded
                .iter()
                .map(|&it| (it, object_path(it, 0)))
                .collect(),
            newest: vec![object_path(*newest, 0)],
            next_skip: skips.last().map_or(0, |it| it.seq + 1),
            skips,
            next: None,
            flushed_high: Some(*newest),
            end: None,
        })
    });
    let mut track = Track::new(shared, "a", stored).expect("a track");
    let mut hash = SEED;
    let mut frame = 0;
    while !bytes.is_empty() {
        let (step, a, b) = (next(bytes), next(bytes), next(bytes));
        host.clock.advance(second * u32::from(next(bytes) % 8));
        match step % 8 {
            0..3 => {
                if a % 4 == 0 {
                    frame += 1;
                } else {
                    group += u64::from(a % 4);
                    frame = 0;
                }
                let last = group + u64::from(b % 3);
                let mut held = vec![group];
                held.extend((last > group).then_some(last));
                track.object = Some(building(frame, &held));
                group = last;
                track.close().expect("it is valid");
            }
            3 => {
                frame += 1;
                track.keep_newest((object_path(group, frame), Bytes::new()));
            }
            4 | 5 => {
                let high = (group + 2).saturating_sub(u64::from(a % 8));
                let sequence = track.next_skip;
                track.skips.insert(high..high + 1);
                track.flush_skips(kio::clock::now()).expect("it is valid");
                hash = fold_option(hash, Some(sequence));
            }
            _ => {
                let paths = |it: &VecDeque<SupersededMedia>| -> Vec<Path> {
                    it.iter().map(|it| it.path.clone()).collect()
                };
                let sequences =
                    |it: &[RetainedSkip]| -> Vec<u64> { it.iter().map(|it| it.seq).collect() };
                let (mut old, skips) = (paths(&track.superseded), sequences(&track.retained_skips));
                host.runtime
                    .block_on(track.prune())
                    .expect("a store in memory");
                let left = sequences(&track.retained_skips);
                assert!(paths(&track.superseded)[..] == old[old.len() - track.superseded.len()..]);
                old.truncate(old.len() - track.superseded.len());
                hash = fold_paths(hash, &old);
                let gone = skips.iter().filter(|it| !left.contains(it));
                let sum = gone.fold(0u64, |sum, &it| sum.wrapping_add(fold(SEED, it)));
                hash = fold(hash, sum);
            }
        }
        track.puts.clear();
        let due = track
            .prune_at()
            .map(|at| at.duration_since(begun).as_secs());
        hash = fold_option(hash, due);
    }
    hash
}

#[test]
fn retained_agree() {
    let input = |random: &mut Random| {
        let mut bytes = random.bytes(3);
        let some = 4 * (1 + random.below(24));
        bytes.extend(random.bytes(some));
        bytes
    };
    check(
        "retained",
        300,
        Vec::new(),
        input,
        retained,
        translated::retained_cases,
    );
}
