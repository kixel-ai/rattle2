//! What it costs to publish a message that 64 readers read, for `just rs-bench fanout`.

use parity_fanout::{By, Fanout, READERS, Worker};
use std::fmt;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::thread::{self, JoinHandle, Thread};
use swole::bench;

const WORKERS: [usize; 3] = [1, 4, 16];

#[derive(Clone, Copy)]
struct Case {
    by: By,
    workers: usize,
}

impl fmt::Display for Case {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}/{}", self.by.name(), self.workers)
    }
}

fn cases() -> Vec<Case> {
    By::ALL
        .into_iter()
        .flat_map(|by| WORKERS.map(|workers| Case { by, workers }))
        .collect()
}

fn alone(case: Case) -> Fanout {
    Fanout::new(case.by, case.workers)
}

/// A message that is published, evicted some time later, and read by everyone, with one thread as every worker. This
/// counts what the workers have to do, and not what they cost each other.
#[bench(args = cases(), setup = alone)]
fn frame(it: &mut Fanout) {
    it.frame();
}

/// How many messages are published before the publisher waits for everyone, and how often.
const BURST: usize = 16;
const BURSTS: usize = 200;

struct Shared {
    /// How many workers have yet to read the burst.
    left: AtomicUsize,
    is_done: AtomicBool,
    publisher: Thread,
}

struct Threads {
    fanout: Fanout,
    shared: Arc<Shared>,
    threads: Vec<JoinHandle<()>>,
}

/// The publisher would wait forever for a worker that panicked.
struct AbortsOnPanic;

impl Drop for AbortsOnPanic {
    fn drop(&mut self) {
        if thread::panicking() {
            std::process::abort();
        }
    }
}

fn work(mut worker: Box<dyn Worker>, readers: usize, shared: &Shared) {
    let _guard = AbortsOnPanic;
    let mut read = 0;
    while !shared.is_done.load(Ordering::Acquire) {
        read += worker.run();
        if read == BURST * readers {
            read = 0;
            if shared.left.fetch_sub(1, Ordering::AcqRel) == 1 {
                shared.publisher.unpark();
            }
        }
        thread::park();
    }
}

impl Threads {
    fn new(case: Case) -> Threads {
        let mut fanout = Fanout::new(case.by, case.workers);
        let shared = Arc::new(Shared {
            left: AtomicUsize::new(0),
            is_done: AtomicBool::new(false),
            publisher: thread::current(),
        });
        let threads = fanout.workers.drain(..).map(|worker| {
            let shared = shared.clone();
            thread::spawn(move || work(worker, READERS / case.workers, &shared))
        });
        let threads: Vec<_> = threads.collect();
        for (door, thread) in fanout.doors.iter().zip(&threads) {
            door.thread.set(thread.thread().clone()).expect("the first");
        }
        Threads {
            fanout,
            shared,
            threads,
        }
    }

    fn run(&mut self) {
        for _ in 0..BURSTS {
            self.shared
                .left
                .store(self.threads.len(), Ordering::Release);
            for _ in 0..BURST {
                self.fanout.publisher.publish();
            }
            while self.shared.left.load(Ordering::Acquire) > 0 {
                thread::park();
            }
        }
    }
}

impl Drop for Threads {
    fn drop(&mut self) {
        self.shared.is_done.store(true, Ordering::Release);
        for it in self.threads.drain(..) {
            it.thread().unpark();
            it.join().unwrap();
        }
    }
}

/// The same with a thread for each worker, which sleeps until its wake. Messages come in bursts of 16.
#[bench(args = cases(), setup = Threads::new, items = |_| BURST * BURSTS)]
fn threads(it: &mut Threads) {
    it.run();
}

fn main() {
    swole::main();
}
