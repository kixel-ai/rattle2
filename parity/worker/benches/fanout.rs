//! What a chat message costs for each reader, for `just worker-bench`. `sim` counts the instructions of all workers in turn
//! on one thread, so without contention, and `bench` times them on threads of their own.

use parity_worker::{DESIGNS, Design, MESSAGE, Side, config, run, sides};
use rattle_worker::{Worker, mesh};
use std::fmt;
use std::hint::black_box;
use std::time::Duration;
use swole::{Iterations, bench};

const WORKERS: [usize; 3] = [1, 4, 16];
/// In all, and not for each worker.
const READERS: [usize; 2] = [64, 512];
/// For one count.
const GROUPS: usize = 16;

#[derive(Clone, Copy)]
struct Shape {
    design: Design,
    workers: usize,
    readers: usize,
}

impl fmt::Display for Shape {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}/{}w/{}r", self.design, self.workers, self.readers)
    }
}

fn shapes() -> Vec<Shape> {
    let mut all = Vec::new();
    for readers in READERS {
        for design in DESIGNS {
            for workers in WORKERS {
                all.push(Shape { design, workers, readers });
            }
        }
    }
    all
}

/// What a sender does with the bytes: it hands them on, and here only looks at both ends.
fn read(bytes: &[u8]) {
    let bytes = black_box(bytes);
    black_box(bytes[0] ^ bytes[bytes.len() - 1]);
}

/// Warm, so that what a first group allocates is there.
fn warm(shape: Shape) -> (Vec<Box<dyn Side>>, usize) {
    // A ring never evicts, so it has room for the groups of both.
    let mut all = sides(shape.design, shape.workers, shape.readers, 200 * GROUPS);
    for _ in 0..8 {
        round(&mut all, shape.readers);
    }
    (all, shape.readers)
}

fn round(all: &mut [Box<dyn Side>], readers: usize) {
    for _ in 0..GROUPS {
        all[0].publish(&[7; MESSAGE]);
        let served: u64 = all.iter_mut().map(|it| it.serve(&mut read)).sum();
        assert_eq!(served as usize, readers);
    }
}

/// 16 messages to all readers.
#[bench(args = shapes(), setup = warm)]
fn fanout(input: &mut (Vec<Box<dyn Side>>, usize)) {
    round(&mut input.0, input.1);
}

const SIZES: [usize; 4] = [64, 300, 1200, 16_000];

struct Pair {
    workers: Vec<Worker>,
    message: Vec<u8>,
}

fn pair(size: usize, remote: usize) -> Pair {
    let mut workers = mesh(1 + remote as u32, config());
    for it in &mut workers {
        it.engine.track(0).expect("a track");
        it.engine.open(0).expect("a reader");
    }
    while workers.iter_mut().map(Worker::pump).filter(|it| *it).count() > 0 {}
    let mut it = Pair {
        workers,
        message: vec![7; size],
    };
    for _ in 0..8 {
        hops(&mut it);
    }
    it
}

fn alone(size: usize) -> Pair {
    pair(size, 0)
}

fn beside(size: usize) -> Pair {
    pair(size, 1)
}

fn hops(it: &mut Pair) {
    for _ in 0..GROUPS {
        it.workers[0].engine.publish(0, &it.message);
        for worker in &mut it.workers {
            worker.pump();
            while let Some(reader) = worker.engine.poll() {
                read(worker.engine.bytes(reader).expect("a group"));
                worker.engine.done(reader);
            }
        }
    }
}

/// 16 messages of a size, to one reader on the worker that publishes.
#[bench(args = SIZES, setup = alone)]
fn stay(it: &mut Pair) {
    hops(it);
}

/// The same, and to one reader on another worker. What it takes more than `stay` is what a worker costs.
#[bench(args = SIZES, setup = beside)]
fn cross(it: &mut Pair) {
    hops(it);
}

/// Time for a message, which up to 16 may overlap in, to 2048 readers on threads.
#[bench(args = threads())]
fn threaded(shape: Shape, iterations: Iterations) -> Duration {
    let groups = iterations.get();
    let all = sides(shape.design, shape.workers, shape.readers, groups as usize);
    run(all, shape.readers, groups, |_, _| true, || (), |(), bytes| read(bytes), |()| ()).0
}

fn threads() -> Vec<Shape> {
    let readers = 2048;
    let shape = |design| WORKERS.map(|workers| Shape { design, workers, readers });
    DESIGNS.into_iter().flat_map(shape).collect()
}

fn main() {
    swole::main();
}
