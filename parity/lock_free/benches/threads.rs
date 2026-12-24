//! The same with threads that run at once, for `just rs-bench lock_free --wall`. Each has a core, so this measures how often
//! they fight for a cache line, and the scheduler moves it.

use lock_free::Costs;
use parity_lock_free::{DESIGNS, Design, ring};
use std::fmt;
use std::sync::Barrier;
use std::thread;
use std::time::{Duration, Instant};
use swole::{Iterations, bench};

const LEN: usize = 480;

/// One frame of 480 samples from a thread to another, which both spin.
#[bench(args = DESIGNS)]
fn stream(design: Design, iterations: Iterations) -> Duration {
    let (mut writer, mut reader) = ring(design);
    let total = iterations.get() as usize * LEN;
    let start = Barrier::new(2);
    thread::scope(|scope| {
        scope.spawn(|| {
            let samples = [7; LEN];
            start.wait();
            let mut done = 0;
            while done < total {
                done += writer.push(&samples[..LEN.min(total - done)]);
            }
        });
        let mut out = [0; LEN];
        start.wait();
        let began = Instant::now();
        let mut done = 0;
        while done < total {
            done += reader.read(&mut out);
        }
        began.elapsed()
    })
}

#[derive(Clone, Copy, Debug)]
enum Count {
    Mutex,
    Keyed,
    Semaphore,
    Add,
    /// Each thread has its own, on a cache line of its own.
    Own,
}

impl fmt::Display for Count {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

#[repr(align(128))]
struct Apart(Costs);

/// One count by each of 4 threads.
#[bench(args = [Count::Mutex, Count::Keyed, Count::Semaphore, Count::Add, Count::Own])]
fn count(way: Count, iterations: Iterations) -> Duration {
    const THREADS: usize = 4;
    let all: [Apart; THREADS] = std::array::from_fn(|_| Apart(Costs::new()));
    let start = Barrier::new(THREADS);
    thread::scope(|scope| {
        let work = |at: usize| {
            let (all, start) = (&all, &start);
            move || {
                start.wait();
                let began = Instant::now();
                for _ in 0..iterations.get() {
                    match way {
                        Count::Mutex => all[0].0.mutex(),
                        Count::Keyed => all[0].0.keyed(),
                        Count::Semaphore => all[0].0.write(),
                        Count::Add => all[0].0.add(),
                        Count::Own => all[at].0.publish(),
                    };
                }
                began.elapsed()
            }
        };
        let threads = [0, 1, 2, 3].map(|at| scope.spawn(work(at)));
        let times = threads.map(|it| it.join().expect("no panic"));
        times.into_iter().max().expect("4")
    })
}

fn main() {
    swole::main();
}
