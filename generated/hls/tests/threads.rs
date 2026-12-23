//! Real threads use every lock at once. A deadlock would hang this.
#![cfg(not(target_family = "wasm"))]

use hls::Exporter;
use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;

const KEYS: u64 = 3;
const PLAYERS: u64 = 3;
/// How many rows a playlist has.
const MOST: usize = 4;

/// A catalog replaces renditions, and their last owner is now the set, then a player, then the feed. A replacement goes on
/// where the one before it stopped, so no segment is listed twice.
#[test]
fn hls_threads_list_each_segment_once() {
    let segments = if cfg!(miri) { 12 } else { 5_000 };
    let exporter = Exporter::new(MOST);
    for key in 0..KEYS {
        exporter.configure(key, 0, 0);
    }
    let is_done = AtomicBool::new(false);
    let listed: Vec<(u64, u64)> = thread::scope(|scope| {
        scope.spawn(|| {
            let mut i = 0;
            while !is_done.load(Ordering::Relaxed) {
                exporter.configure(i % KEYS, i, i);
                exporter.refresh((i + 1) % KEYS, i, i);
                exporter.set_generation(i % 5);
                exporter.snapshot();
                i += 1;
            }
        });
        let players: Vec<_> = (0..PLAYERS)
            .map(|_| {
                scope.spawn(|| {
                    let mut listed = Vec::new();
                    for segment in 0..segments {
                        for key in 0..KEYS {
                            // It may be retired by now, and this then its last owner.
                            let cursor = exporter.cursor(key).expect("no key is ever removed");
                            cursor.demand();
                            if cursor.list(segment, segment % 7 == 0) {
                                listed.push((key, segment));
                            }
                            cursor.bandwidth();
                            cursor.release();
                            cursor.expire();
                        }
                    }
                    listed
                })
            })
            .collect();
        let listed = players
            .into_iter()
            .flat_map(|it| it.join().expect("a player"))
            .collect();
        is_done.store(true, Ordering::Relaxed);
        listed
    });
    let distinct: HashSet<_> = listed.iter().collect();
    assert_eq!(distinct.len(), listed.len(), "a segment was listed twice");
    assert!(!listed.is_empty());

    // The feed reaches a rendition that only a cursor still has.
    exporter.configure(0, 0, 0);
    let cursor = exporter.cursor(0).expect("just added");
    assert!(cursor.list(u64::MAX - 1, false));
    assert!(exporter.remove(0));
    exporter.cut();
    let words = cursor.snapshot();
    let [.., segment, _, is_closed, failed] = words.words() else {
        panic!("it has a row")
    };
    assert_eq!((*segment, *is_closed, *failed), (u64::MAX - 1, 1, u64::MAX));
}
