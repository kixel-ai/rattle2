//! Workers on threads of their own, while a track moves between them and groups are evicted. ThreadSanitizer runs this too.
#![cfg(not(target_family = "wasm"))]

use rattle_worker::{Config, Reader, Worker, mesh};
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

const WORKERS: u32 = 4;
const TRACKS: u32 = 2;
const READERS: usize = 5;
const GROUPS: u64 = if cfg!(miri) { 24 } else { 6_000 };

/// A track, a group's number, and its bytes in short.
type Seen = HashMap<(u32, u64), u64>;

fn digest(bytes: &[u8]) -> u64 {
    bytes.iter().fold(bytes.len() as u64, |sum, it| {
        sum.wrapping_mul(0x100_0000_01b3) ^ u64::from(*it)
    })
}

fn payload(state: &mut u64) -> Vec<u8> {
    *state = state.wrapping_mul(0x5851_f42d_4c95_7f2d).wrapping_add(1);
    vec![(*state >> 56) as u8; (*state >> 40) as usize % 400]
}

/// Publishes what it can and reads until each reader has a track's last group. Returns what it published, and what each
/// reader got, which has to be in order.
fn run(mut worker: Worker, number: u32, left: &AtomicUsize) -> (Seen, Vec<Seen>) {
    let mut published = Seen::new();
    let mut state = u64::from(number);
    let mut readers: Vec<(Reader, u32, Seen, Option<u64>)> = Vec::new();
    for track in 0..TRACKS {
        for _ in 0..READERS {
            let reader = worker.engine.open(track).expect("a reader");
            readers.push((reader, track, Seen::new(), None));
        }
    }
    // Every tenth reader is slow, and holds its group for a while.
    let mut slow: Vec<Reader> = Vec::new();
    let mut last = vec![None; TRACKS as usize];
    while left.load(Ordering::Acquire) > 0 {
        let mut is_busy = worker.pump();
        for track in 0..TRACKS {
            if last[track as usize] == Some(GROUPS - 1) {
                continue;
            }
            let bytes = payload(&mut state);
            let Some(sequence) = worker.engine.publish(track, &bytes) else {
                continue;
            };
            is_busy = true;
            last[track as usize] = Some(sequence);
            assert_eq!(published.insert((track, sequence), digest(&bytes)), None);
            if sequence % 1000 == 500 {
                assert!(worker.engine.evict(track, sequence - 3));
            }
            if sequence % (GROUPS / 4) == GROUPS / 8 {
                assert!(worker.engine.switch(track, (number + 1) % WORKERS));
            }
        }
        while let Some(reader) = worker.engine.poll() {
            is_busy = true;
            let sequence = worker.engine.sequence(reader).expect("a group");
            let found = digest(worker.engine.bytes(reader).expect("its bytes"));
            let (index, (_, track, seen, before)) = readers
                .iter_mut()
                .enumerate()
                .find(|(_, it)| {
                    worker.engine.sequence(it.0) == Some(sequence) && it.3 < Some(sequence)
                })
                .expect("one of ours");
            assert!(*before < Some(sequence));
            *before = Some(sequence);
            seen.insert((*track, sequence), found);
            if sequence == GROUPS - 1 {
                left.fetch_sub(1, Ordering::AcqRel);
            }
            if index % 10 == 0 {
                slow.push(reader);
            } else {
                assert!(worker.engine.done(reader));
            }
        }
        if !is_busy || slow.len() > 1 {
            for reader in slow.drain(..) {
                assert!(worker.engine.done(reader));
            }
        }
        if !is_busy {
            worker.wait(Duration::from_millis(20));
        }
    }
    for (reader, _, seen, _) in &readers {
        assert_eq!(worker.engine.taken(*reader), Some(seen.len() as u64));
    }
    (published, readers.into_iter().map(|it| it.2).collect())
}

#[test]
fn workers_on_threads() {
    let mut config = Config::default();
    config.depth = 16;
    config.slab = 4096;
    config.room = 4;
    let mut workers = mesh(WORKERS, config);
    for worker in &mut workers {
        for track in 0..TRACKS {
            assert_eq!(worker.engine.track(track), Some(track));
        }
    }
    let left = AtomicUsize::new((WORKERS * TRACKS) as usize * READERS);
    let results: Vec<_> = std::thread::scope(|scope| {
        let threads: Vec<_> = (0..)
            .zip(workers)
            .map(|(number, worker)| {
                let left = &left;
                scope.spawn(move || run(worker, number, left))
            })
            .collect();
        threads
            .into_iter()
            .map(|it| it.join().expect("no panic"))
            .collect()
    });
    let mut published = Seen::new();
    for (theirs, _) in &results {
        for (group, digest) in theirs {
            assert_eq!(published.insert(*group, *digest), None, "published twice");
        }
    }
    assert_eq!(published.len() as u64, GROUPS * u64::from(TRACKS));
    for (_, readers) in results {
        for seen in readers {
            for (group, digest) in seen {
                assert_eq!(published.get(&group), Some(&digest), "{group:?}");
            }
        }
    }
}

#[test]
fn a_worker_can_move_between_waits() {
    let mut workers = mesh(2, Config::default());
    let mut waiting = workers.pop().expect("a worker");
    let mut publishing = workers.pop().expect("a worker");
    assert_eq!(waiting.engine.track(0), Some(0));
    assert_eq!(publishing.engine.track(0), Some(0));
    waiting.engine.open(0).expect("a reader");
    assert!(waiting.pump());
    assert!(publishing.pump());
    waiting.wait(Duration::ZERO);

    let (started, ready) = std::sync::mpsc::channel();
    let handle = std::thread::spawn(move || {
        started.send(()).expect("the test is listening");
        loop {
            waiting.wait(Duration::from_secs(30));
            if waiting.pump() {
                break;
            }
        }
        let reader = waiting.engine.poll().expect("a published group");
        assert_eq!(waiting.engine.bytes(reader), Some(&b"wake"[..]));
    });
    ready.recv().expect("the moved worker started");
    assert_eq!(publishing.engine.publish(0, b"wake"), Some(0));
    assert!(publishing.pump());
    handle.join().expect("the moved worker did not panic");
}
