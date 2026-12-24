//! What each way costs on one thread, so without contention: for `just lock-free-bench sim` in instructions, and with
//! `bench` in time. `threads.rs` has two and more threads.

use lock_free::{Costs, Secret};
use parity_lock_free::{DESIGNS, Design, Once, Push, Read, UnderLock, derive, ring, secret};
use std::fmt;
use std::hint::black_box;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock, RwLock};
use swole::bench;

/// Samples of a callback: a block, 10 ms of mono, and 10 ms of stereo, at 48 kHz.
const FRAMES: [usize; 3] = [128, 480, 960];

struct Shape {
    design: Design,
    len: usize,
}

impl fmt::Display for Shape {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}, {}", self.design, self.len)
    }
}

fn frames() -> Vec<Shape> {
    let shapes = |design| FRAMES.map(|len| Shape { design, len });
    DESIGNS.into_iter().flat_map(shapes).collect()
}

struct Ends {
    writer: Box<dyn Push>,
    reader: Box<dyn Read>,
    samples: Vec<u32>,
    out: Vec<u32>,
}

fn warm(Shape { design, len }: Shape) -> Ends {
    let (writer, reader) = ring(design);
    let mut ends = Ends {
        writer,
        reader,
        samples: vec![7; len],
        out: vec![0; len],
    };
    for _ in 0..100 {
        pass(&mut ends);
    }
    ends
}

fn pass(ends: &mut Ends) {
    assert_eq!(ends.writer.push(&ends.samples), ends.samples.len());
    assert_eq!(ends.reader.read(&mut ends.out), ends.out.len());
}

/// One frame in and out.
#[bench(args = frames(), setup = warm)]
fn frame(ends: &mut Ends) {
    pass(ends);
}

/// A callback that finds nothing.
#[bench(args = DESIGNS.map(|design| Shape { design, len: 480 }), setup = warm)]
fn silence(ends: &mut Ends) {
    assert_eq!(ends.reader.read(&mut ends.out), 0);
}

// ---- What a key determines, 100 times

const TIMES: usize = 100;
const KEY: [u8; 32] = [7; 32];

fn known() -> Secret {
    let it = secret(&KEY);
    black_box(lock_free::pads(&it));
    it
}

#[bench(setup = known)]
fn pads_rattle(it: &mut Secret) {
    for _ in 0..TIMES {
        black_box(lock_free::pads(black_box(it)));
    }
}

fn once() -> Once {
    Once {
        secret: KEY.to_vec(),
        pads: OnceLock::from(derive(&KEY)),
    }
}

#[bench(setup = once)]
fn pads_once_lock(it: &mut Once) {
    for _ in 0..TIMES {
        black_box(black_box(&*it).pads());
    }
}

fn under_lock() -> UnderLock {
    UnderLock {
        secret: KEY.to_vec(),
        pads: Mutex::new(Some(derive(&KEY))),
    }
}

#[bench(setup = under_lock)]
fn pads_mutex(it: &mut UnderLock) {
    for _ in 0..TIMES {
        black_box(black_box(&*it).pads());
    }
}

#[bench]
fn pads_each_time() {
    for _ in 0..TIMES {
        black_box(derive(black_box(&KEY)));
    }
}

// ---- A shared number, 100 times

#[derive(Default)]
struct Rust {
    mutex: Mutex<u64>,
    rw_lock: RwLock<u64>,
    atomic: AtomicU64,
}

struct Shared {
    way: Way,
    /// Through `mir2rs`.
    rattle: Costs,
    rust: Rust,
    once: OnceLock<u64>,
}

fn shared(way: Way) -> Shared {
    Shared {
        way,
        rattle: Costs::new(),
        rust: Rust::default(),
        once: OnceLock::from(1),
    }
}

macro_rules! ways {
    ($($name:ident: $call:expr;)*) => {
        #[derive(Clone, Copy, Debug)]
        enum Way { $($name),* }

        const WAYS: &[Way] = &[$(Way::$name),*];

        fn run(it: &Shared) {
            match it.way {
                $(Way::$name => {
                    let call: fn(&Shared) -> u64 = $call;
                    for _ in 0..TIMES {
                        black_box(call(black_box(it)));
                    }
                })*
            }
        }
    };
}

ways! {
    CountMutexRattle: |it| it.rattle.mutex();
    CountMutexRust: |it| {
        let mut it = it.rust.mutex.lock().expect("no panic");
        *it += 1;
        *it
    };
    CountKeyedMutex: |it| it.rattle.keyed();
    CountSemaphore: |it| it.rattle.write();
    CountRwLockRust: |it| {
        let mut it = it.rust.rw_lock.write().expect("no panic");
        *it += 1;
        *it
    };
    CountAddRattle: |it| it.rattle.add();
    CountAddRelaxed: |it| it.rust.atomic.fetch_add(1, Ordering::Relaxed);
    CountOwnRattle: |it| it.rattle.publish();
    CountOwnRelaxed: |it| {
        let next = it.rust.atomic.load(Ordering::Relaxed) + 1;
        it.rust.atomic.store(next, Ordering::Relaxed);
        next
    };
    LookSemaphore: |it| it.rattle.read();
    LookRwLockRust: |it| *it.rust.rw_lock.read().expect("no panic");
    LookLoadRattle: |it| it.rattle.load();
    LookLoadRelaxed: |it| it.rust.atomic.load(Ordering::Relaxed);
    LookSetOnce: |it| it.rattle.once().expect("set");
    LookOnceLock: |it| *it.once.get().expect("set");
    TakeOnce: |_| Costs::take(7).expect("the first");
}

impl fmt::Display for Way {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

#[bench(args = WAYS.iter().copied(), setup = shared)]
fn number(it: &mut Shared) {
    run(it);
}

fn main() {
    swole::main();
}
