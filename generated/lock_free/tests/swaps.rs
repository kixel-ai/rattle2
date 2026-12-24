//! Has `loom` try every order in which the ends of an audio ring can run, and every old value that an atomic may still show
//! them. A block that both ends touch at once, a sample that gets lost or a reader that waits forever fails it.
//!
//! This is a model: it has the steps of `rattle/lock_free/src/{ring,exchange}.rt`, and not their code. Rattle's proof covers
//! the swap and what a reader gets, but not that every block arrives. Each `Bug` has to fail.
#![cfg(all(
    any(target_os = "linux", target_os = "macos"),
    target_pointer_width = "64",
    not(miri)
))]

use loom::cell::UnsafeCell;
use loom::sync::Arc;
use loom::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use loom::thread;
use std::process::Command;

#[derive(Clone, Copy, PartialEq)]
enum Bug {
    None,
    /// Swaps without `Acquire` and `Release`.
    RelaxedSwap,
    /// Loads and stores, in place of one swap.
    LoadsAndStores,
    /// The reader says that it took a block before it has.
    CountsFirst,
    /// The writer doesn't look whether there is room.
    IgnoresRoom,
    /// The reader takes whatever block it finds.
    IgnoresSeq,
}

/// A block's position, where 0 is that of an empty one.
struct Ring {
    blocks: Vec<UnsafeCell<u64>>,
    /// Which block is at each place.
    places: Vec<AtomicUsize>,
    taken: AtomicU64,
    bug: Bug,
}

// SAFETY: `loom` checks each access of a block.
unsafe impl Sync for Ring {}

impl Ring {
    fn trade(&self, place: usize, mine: usize) -> usize {
        match self.bug {
            Bug::RelaxedSwap => self.places[place].swap(mine, Ordering::Relaxed),
            Bug::LoadsAndStores => {
                let theirs = self.places[place].load(Ordering::Acquire);
                self.places[place].store(mine, Ordering::Release);
                theirs
            }
            _ => self.places[place].swap(mine, Ordering::AcqRel),
        }
    }

    fn write(&self, sent: u64) {
        let count = self.places.len() as u64;
        let mut spare = self.places.len();
        let mut next = 1;
        while next <= sent {
            if self.bug != Bug::IgnoresRoom
                && next - 1 - self.taken.load(Ordering::Acquire) >= count
            {
                thread::yield_now();
                continue;
            }
            // SAFETY: `spare` is this end's until the swap.
            self.blocks[spare].with_mut(|it| unsafe { *it = next });
            spare = self.trade(((next - 1) % count) as usize, spare);
            next += 1;
        }
    }

    fn read(&self, sent: u64) {
        let count = self.places.len() as u64;
        let mut held = self.places.len() + 1;
        let mut next = 1;
        while next <= sent {
            if self.bug == Bug::CountsFirst {
                self.taken.store(next, Ordering::Release);
            }
            held = self.trade(((next - 1) % count) as usize, held);
            // SAFETY: `held` is this end's since the swap.
            let seq = self.blocks[held].with(|it| unsafe { *it });
            if seq != next && self.bug != Bug::IgnoresSeq {
                assert!(seq < next, "block {next} got lost");
                thread::yield_now();
                continue;
            }
            assert_eq!(seq, next);
            self.taken.store(next, Ordering::Release);
            next += 1;
        }
    }
}

fn check(count: usize, sent: u64, bug: Bug) {
    let mut model = loom::model::Builder::new();
    // Every order in which no thread is interrupted more often than this.
    model.preemption_bound = Some(3);
    model.check(move || {
        let ring = Arc::new(Ring {
            blocks: (0..count + 2).map(|_| UnsafeCell::new(0)).collect(),
            places: (0..count).map(AtomicUsize::new).collect(),
            taken: AtomicU64::new(0),
            bug,
        });
        let writer = {
            let ring = ring.clone();
            thread::spawn(move || ring.write(sent))
        };
        ring.read(sent);
        writer.join().unwrap();
    });
}

#[test]
fn a_ring_of_one_loses_nothing() {
    check(1, 3, Bug::None);
}

#[test]
fn a_ring_of_two_loses_nothing() {
    check(2, 4, Bug::None);
}

/// Only for `each_bug_fails`, as a panic amid `loom`'s threads ends the process.
#[test]
#[ignore = "each_bug_fails runs it"]
fn one_bug() {
    let bug = match std::env::var("BUG").as_deref() {
        Ok("RelaxedSwap") => Bug::RelaxedSwap,
        Ok("LoadsAndStores") => Bug::LoadsAndStores,
        Ok("CountsFirst") => Bug::CountsFirst,
        Ok("IgnoresRoom") => Bug::IgnoresRoom,
        Ok("IgnoresSeq") => Bug::IgnoresSeq,
        _ => Bug::None,
    };
    check(2, 4, bug);
}

#[test]
fn each_bug_fails() {
    let run = |bug: &str| {
        Command::new(std::env::current_exe().expect("this program"))
            // At once, as AddressSanitizer can't follow a panic through `loom`'s stacks, and may end the process amid it.
            .args(["--ignored", "--nocapture", "--exact", "one_bug"])
            .env("RUST_BACKTRACE", "0")
            .env("BUG", bug)
            .output()
            .expect("it starts")
    };
    assert!(run("None").status.success());
    for (bug, says) in [
        ("RelaxedSwap", "Causality violation"),
        ("LoadsAndStores", "Causality violation"),
        ("CountsFirst", "block 1 got lost"),
        ("IgnoresRoom", "block 1 got lost"),
        ("IgnoresSeq", "left: 0"),
    ] {
        let out = run(bug);
        let said = String::from_utf8_lossy(&out.stderr) + String::from_utf8_lossy(&out.stdout);
        assert!(!out.status.success(), "{bug} went unnoticed");
        assert!(said.contains(says), "{bug}: {said}");
    }
}
