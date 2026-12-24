//! Has `loom` try every order in which a publisher and its workers can run, and every old value that an atomic may still
//! show them. If a wake got lost, a worker would sleep forever, which `loom` reports as a deadlock.
//!
//! This is a model: it has the steps of `rattle/fanout/src/{home,bell,reader}.rt`, and not their code. Contracts say nothing
//! of wakes, so without it only the other tests would. Each `Bug` has to fail.
//!
//! AddressSanitizer doesn't know the stacks that `loom` switches between, and on ARM64 it takes the unwinder's writes there for
//! overflows. There is no translated code here for it to check.
#![cfg(all(
    target_os = "linux",
    target_pointer_width = "64",
    not(miri),
    not(mir2rs_asan)
))]

use loom::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use loom::sync::{Arc, Condvar, Mutex};
use loom::thread;
use std::process::Command;

const ENTRIES: usize = 2;

#[derive(Clone, Copy, PartialEq)]
enum Bug {
    None,
    /// Only loads and stores how many bells there are.
    LoadsRingers,
    /// Doesn't ring a bell that looks rung.
    SkipsRungBell,
    /// Takes the ring by a store.
    StoresTake,
    /// Takes the ring only once it has read, right before it sleeps.
    ReadsFirst,
    /// Doesn't look again once it sees that the log is closed.
    ClosesEarly,
}

struct Bell {
    is_rung: AtomicBool,
    /// Whether the worker was woken, and what it sleeps on.
    is_woken: Mutex<bool>,
    sleeper: Condvar,
}

struct Home {
    /// Whether each slot is filled. What it then has is `std`'s to get right.
    slots: [AtomicBool; ENTRIES],
    bells: Mutex<Vec<Arc<Bell>>>,
    ringers: AtomicUsize,
    is_closed: AtomicBool,
    bug: Bug,
}

impl Home {
    fn ring(&self, known: &mut Vec<Arc<Bell>>) {
        let ringers = match self.bug {
            Bug::LoadsRingers => self.ringers.load(Ordering::Acquire),
            _ => self.ringers.fetch_add(0, Ordering::AcqRel),
        };
        if ringers != known.len() {
            let bells = self.bells.lock().unwrap();
            known.extend(bells[known.len()..].iter().cloned());
        }
        for bell in known {
            if self.bug == Bug::SkipsRungBell && bell.is_rung.load(Ordering::Acquire) {
                continue;
            }
            if !bell.is_rung.swap(true, Ordering::AcqRel) {
                *bell.is_woken.lock().unwrap() = true;
                bell.sleeper.notify_one();
            }
        }
    }

    fn publish_all(&self, closes: bool) {
        let mut known = Vec::new();
        for slot in &self.slots {
            slot.store(true, Ordering::Release);
            self.ring(&mut known);
        }
        if closes {
            self.is_closed.store(true, Ordering::Release);
            self.ring(&mut known);
        }
    }

    fn join(&self) -> Arc<Bell> {
        let bell = Arc::new(Bell {
            is_rung: AtomicBool::new(false),
            is_woken: Mutex::new(false),
            sleeper: Condvar::new(),
        });
        let mut bells = self.bells.lock().unwrap();
        bells.push(bell.clone());
        match self.bug {
            Bug::LoadsRingers => self.ringers.store(bells.len(), Ordering::Release),
            _ => {
                self.ringers.swap(bells.len(), Ordering::AcqRel);
            }
        }
        bell
    }

    /// Reads what there is, and says whether the log is closed.
    fn drain(&self, cursor: &mut usize) -> bool {
        let mut was_closed = false;
        loop {
            if let Some(slot) = self.slots.get(*cursor)
                && slot.load(Ordering::Acquire)
            {
                *cursor += 1;
                continue;
            }
            if was_closed {
                return true;
            }
            if !self.is_closed.load(Ordering::Acquire) {
                return false;
            }
            if self.bug == Bug::ClosesEarly {
                return true;
            }
            was_closed = true;
        }
    }

    fn take(&self, bell: &Bell) {
        match self.bug {
            Bug::StoresTake => bell.is_rung.store(false, Ordering::Release),
            _ => {
                bell.is_rung.swap(false, Ordering::AcqRel);
            }
        }
    }

    /// Joins at any time, and reads until it has everything, or until the log closes if it does.
    fn work(&self, closes: bool) {
        let bell = self.join();
        let mut cursor = 0;
        loop {
            if self.bug != Bug::ReadsFirst {
                self.take(&bell);
            }
            let is_closed = self.drain(&mut cursor);
            if is_closed {
                assert_eq!(cursor, ENTRIES, "it closed before the last entry");
            }
            if is_closed || (!closes && cursor == ENTRIES) {
                return;
            }
            if self.bug == Bug::ReadsFirst {
                self.take(&bell);
            }
            let mut is_woken = bell.is_woken.lock().unwrap();
            while !*is_woken {
                is_woken = bell.sleeper.wait(is_woken).unwrap();
            }
            *is_woken = false;
        }
    }
}

fn check(workers: usize, closes: bool, bug: Bug) {
    let mut model = loom::model::Builder::new();
    // Every order in which no thread is interrupted more often than this, as moq's own model has it.
    model.preemption_bound = Some(3);
    model.check(move || {
        let home = Arc::new(Home {
            slots: std::array::from_fn(|_| AtomicBool::new(false)),
            bells: Mutex::new(Vec::new()),
            ringers: AtomicUsize::new(0),
            is_closed: AtomicBool::new(false),
            bug,
        });
        let threads: Vec<_> = (0..workers)
            .map(|_| {
                let home = home.clone();
                thread::spawn(move || home.work(closes))
            })
            .collect();
        home.publish_all(closes);
        for it in threads {
            it.join().unwrap();
        }
    });
}

#[test]
fn an_open_log_strands_nobody() {
    check(1, false, Bug::None);
}

#[test]
fn a_closing_log_strands_nobody() {
    check(1, true, Bug::None);
}

#[test]
fn two_workers_are_not_stranded() {
    check(2, false, Bug::None);
}

/// `loom` aborts after a deadlock, so each of these has a process of its own.
#[test]
fn each_bug_is_seen() {
    let deadlock = "deadlock; threads =";
    let broken = [
        ("loads_ringers", deadlock),
        ("skips_rung_bell", deadlock),
        ("stores_take", deadlock),
        ("reads_first", deadlock),
        ("closes_early", "it closed before the last entry"),
    ];
    for (name, message) in broken {
        let output = Command::new(std::env::current_exe().unwrap())
            .args(["--ignored", "--nocapture", "--exact", name])
            .env("RUST_BACKTRACE", "0")
            .output()
            .unwrap();
        let printed = String::from_utf8_lossy(&output.stderr);
        assert!(!output.status.success(), "{name} passed");
        assert!(
            printed.contains(message),
            "{name} failed otherwise: {printed}"
        );
    }
}

#[test]
#[ignore = "it has to fail"]
fn loads_ringers() {
    check(1, false, Bug::LoadsRingers);
}

#[test]
#[ignore = "it has to fail"]
fn skips_rung_bell() {
    check(1, false, Bug::SkipsRungBell);
}

#[test]
#[ignore = "it has to fail"]
fn stores_take() {
    check(1, false, Bug::StoresTake);
}

#[test]
#[ignore = "it has to fail"]
fn reads_first() {
    check(1, false, Bug::ReadsFirst);
}

#[test]
#[ignore = "it has to fail"]
fn closes_early() {
    check(1, true, Bug::ClosesEarly);
}
