//! Real threads ring, sleep and close at once, on the translation itself. A lost wake would hang these.
#![cfg(not(target_family = "wasm"))]

use doorbell::{Doorbell, News};
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;

fn rounds() -> u64 {
    if cfg!(miri) { 60 } else { 20_000 }
}

/// Two threads take turns, so each sleeps in nearly every round, and one lost wake stops both.
#[test]
fn a_ring_always_wakes() {
    let (there, back) = (Doorbell::new(), Doorbell::new());
    thread::scope(|scope| {
        scope.spawn(|| {
            while there.next() {
                back.raise();
            }
            back.close();
        });
        for _ in 0..rounds() {
            there.raise();
            assert!(back.next());
        }
        there.close();
        assert!(!back.next());
    });
}

/// Whatever was written before a ring is there for whoever hears it, also if several rings became one.
#[test]
fn the_last_ring_is_heard() {
    let bell = Doorbell::new();
    let written = [const { AtomicU64::new(0) }; 3];
    thread::scope(|scope| {
        for place in &written {
            let bell = &bell;
            scope.spawn(move || {
                for round in 1..=rounds() {
                    place.store(round, Ordering::Relaxed);
                    bell.raise();
                }
            });
        }
        // It never polls: after the last ring, nothing else could wake it.
        while written
            .iter()
            .any(|it| it.load(Ordering::Relaxed) < rounds())
        {
            assert!(bell.next());
        }
    });
}

/// One mark stands for all who sleep.
#[test]
fn a_close_wakes_everyone() {
    for _ in 0..rounds() / 60 {
        let bell = Doorbell::new();
        thread::scope(|scope| {
            for _ in 0..4 {
                scope.spawn(|| while bell.next() {});
            }
            bell.raise();
            bell.close();
        });
        assert!(matches!(bell.try_next(), News::Closed));
    }
}
