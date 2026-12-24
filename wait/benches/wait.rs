//! What waiting costs, beside `kio`, for `just rs-bench wait`.
//!
//! `channel` is a value with a lock of its own beside the engine that Rattle proved, and keeps a `Waker` for each reader
//! as `kio` does. `engine` is only the engine, for tasks that are numbers, such as those of a `Scheduler`.

use rattle_wait::{Channel, Key, Notifier, Numbers, Poll, Registered, Scheduler, Wait};
use std::hint::black_box;
use std::num::NonZeroUsize;
use std::sync::atomic::{AtomicU32, Ordering};
use std::task::{self, Waker};
use std::thread;
use swole::bench;

const FANOUT: [usize; 3] = [1, 8, 128];

fn newer(seen: u64) -> impl FnMut(&u64) -> task::Poll<u64> {
    move |it| match *it > seen {
        true => task::Poll::Ready(*it),
        false => task::Poll::Pending,
    }
}

// ---- Each reader sees a value, and waits for the next

struct Kio {
    producer: kio::Producer<u64>,
    readers: Vec<(kio::Consumer<u64>, kio::Waiter)>,
    seen: u64,
}

impl Kio {
    fn new(readers: usize) -> Kio {
        let producer = kio::Producer::new(0);
        let new = |_| (producer.consume(), kio::Waiter::new(Waker::noop().clone()));
        let mut it = Kio {
            readers: (0..readers).map(new).collect(),
            producer,
            seen: 0,
        };
        it.park();
        it
    }

    fn poll(&self, at: usize) -> bool {
        let (consumer, waiter) = &self.readers[at];
        let mut look = newer(self.seen);
        consumer.poll(waiter, |it| look(it)).is_ready()
    }

    fn park(&mut self) {
        for at in 0..self.readers.len() {
            assert!(!self.poll(at));
        }
    }

    fn write(&mut self) {
        let Ok(mut value) = self.producer.write() else {
            panic!("it is open")
        };
        *value += 1;
    }
}

struct Rattle {
    channel: Channel<u64>,
    readers: Vec<rattle_wait::Reader<u64>>,
    seen: u64,
}

impl Rattle {
    fn new(readers: usize) -> Rattle {
        let channel = Channel::new(0);
        let mut it = Rattle {
            readers: (0..readers).map(|_| channel.reader()).collect(),
            channel,
            seen: 0,
        };
        it.park();
        it
    }

    fn poll(&mut self, at: usize) -> bool {
        self.readers[at]
            .poll(Waker::noop(), newer(self.seen))
            .is_ready()
    }

    fn park(&mut self) {
        for at in 0..self.readers.len() {
            assert!(!self.poll(at));
        }
    }

    fn write(&mut self) {
        self.channel.write(|it| *it += 1).expect("it is open");
    }
}

#[bench(args = FANOUT, setup = Kio::new, items = |readers| readers)]
fn notify_kio(it: &mut Kio) {
    it.write();
    for at in 0..it.readers.len() {
        assert!(it.poll(at));
    }
    it.seen += 1;
    it.park();
}

#[bench(args = FANOUT, setup = Rattle::new, items = |readers| readers)]
fn notify_channel(it: &mut Rattle) {
    it.write();
    for at in 0..it.readers.len() {
        assert!(it.poll(at));
    }
    it.seen += 1;
    it.park();
}

struct Engine {
    notifier: Notifier,
    readers: u64,
    woken: Vec<u64>,
}

impl Engine {
    fn new(readers: usize) -> Engine {
        let it = Engine {
            notifier: Notifier::new(),
            readers: readers as u64,
            woken: Vec::with_capacity(readers),
        };
        for reader in 0..it.readers {
            it.park(reader, 0);
        }
        it
    }

    fn park(&self, reader: u64, seen: u64) {
        let Poll::Pending(wait) = self.notifier.poll(Key::VersionGt(seen)) else {
            panic!("it is newer already")
        };
        assert_eq!(self.notifier.register(reader, wait), Registered::Waiting);
    }
}

#[bench(args = FANOUT, setup = Engine::new, items = |readers| readers)]
fn notify_engine(it: &mut Engine) {
    it.woken.clear();
    let woken = &mut it.woken;
    let version = it.notifier.publish(|id| woken.push(id)).expect("open");
    assert_eq!(it.woken.len() as u64, it.readers);
    for &reader in &it.woken {
        let Poll::Ready(state) = it.notifier.poll(Key::VersionGt(version - 1)) else {
            panic!("it isn't newer")
        };
        it.park(reader, state.version);
    }
}

// ---- Something else woke a reader that waits

fn one_kio() -> Kio {
    Kio::new(1)
}

fn one_rattle() -> Rattle {
    Rattle::new(1)
}

#[bench(setup = one_kio)]
fn repoll_kio(it: &mut Kio) {
    assert!(!it.poll(0));
}

#[bench(setup = one_rattle)]
fn repoll_channel(it: &mut Rattle) {
    assert!(!it.poll(0));
}

// ---- Of 128 readers, each change is for one

const SPARSE: u64 = 128;

fn sparse_readers() -> Kio {
    Kio::new(SPARSE as usize)
}

/// Reader `at` waits for the change after which `value % SPARSE` is `at`.
#[bench(setup = sparse_readers)]
fn sparse_kio(it: &mut Kio) {
    it.write();
    it.seen += 1;
    let (seen, mut met) = (it.seen, 0);
    for (at, (consumer, waiter)) in it.readers.iter().enumerate() {
        let look = |value: &kio::Ref<'_, u64>| match **value % SPARSE == at as u64 {
            true => task::Poll::Ready(()),
            false => task::Poll::Pending,
        };
        met += usize::from(consumer.poll(waiter, look).is_ready());
    }
    assert_eq!((met, seen > 0), (1, true));
    // Whoever was met waits for its next turn.
    assert!(!it.poll((seen % SPARSE) as usize));
}

struct Sparse(Engine);

impl Sparse {
    fn new() -> Sparse {
        let it = Engine::new(0);
        for reader in 0..SPARSE {
            it.park(reader, reader);
        }
        Sparse(it)
    }
}

#[bench(setup = Sparse::new)]
fn sparse_engine(it: &mut Sparse) {
    let it = &mut it.0;
    it.woken.clear();
    let woken = &mut it.woken;
    let version = it.notifier.publish(|id| woken.push(id)).expect("open");
    let [reader] = it.woken[..] else {
        panic!("only one was to be woken")
    };
    it.park(reader, version + SPARSE - 1);
}

// ---- A pop waits, a push wakes it

struct KioQueue(kio::Queue<u64>, kio::Waiter);

fn kio_queue() -> KioQueue {
    let it = KioQueue(
        kio::Queue::bounded(8),
        kio::Waiter::new(Waker::noop().clone()),
    );
    assert!(it.0.poll_pop(&it.1).is_pending());
    it
}

#[bench(setup = kio_queue)]
fn queue_kio(it: &mut KioQueue) {
    let KioQueue(queue, waiter) = it;
    assert!(queue.poll_push_with(waiter, || 7).is_ready());
    assert!(matches!(queue.poll_pop(waiter), task::Poll::Ready(Ok(7))));
    assert!(queue.poll_pop(waiter).is_pending());
}

fn parked_pop(numbers: &Numbers, wake: impl FnMut(u64)) -> Wait {
    match numbers.poll_pop(wake) {
        Poll::Pending(wait) => wait,
        Poll::Ready(_) => panic!("it isn't empty"),
    }
}

fn numbers() -> Numbers {
    let it = Numbers::new(NonZeroUsize::new(8).expect("not 0"));
    let wait = parked_pop(&it, |_| ());
    assert_eq!(it.register(0, wait), Registered::Waiting);
    it
}

#[bench(setup = numbers)]
fn queue_engine(it: &mut Numbers) {
    let mut woken = None;
    let pushed = it.poll_push(7, |id| woken = Some(id));
    assert_eq!((pushed, woken), (Poll::Ready(Ok(())), Some(0)));
    assert_eq!(it.poll_pop(|_| ()), Poll::Ready(Some(7)));
    let wait = parked_pop(it, |_| ());
    assert_eq!(it.register(0, wait), Registered::Waiting);
}

fn scheduler() -> Scheduler {
    let it = Scheduler::new();
    let id = it.spawn().expect("it is the first");
    assert_eq!(it.next(), Some(id));
    it.park(id);
    it
}

/// What a wake costs a task that is a number, on top of `engine`.
#[bench(setup = scheduler)]
fn scheduler_cycle(it: &mut Scheduler) {
    assert!(it.wake(0));
    assert_eq!(it.next(), Some(0));
    assert!(!it.park(0));
}

// ---- Threads that write to one channel

const THREADS: usize = 4;
const WRITES: usize = 2_000;

fn from_threads(write: impl Fn() + Sync) {
    thread::scope(|scope| {
        for _ in 0..THREADS {
            scope.spawn(|| (0..WRITES).for_each(|_| write()));
        }
    });
}

#[bench(items = THREADS * WRITES)]
fn contended_kio() {
    let producer = kio::Producer::new(0u64);
    from_threads(|| match producer.write() {
        Ok(mut value) => *value += 1,
        Err(_) => panic!("it is open"),
    });
}

#[bench(items = THREADS * WRITES)]
fn contended_channel() {
    let channel = Channel::new(0u64);
    from_threads(|| channel.write(|it| *it += 1).expect("it is open"));
}

/// Only the engine's own lock, which sleeps by `mir2rs`'s futex.
#[bench(items = THREADS * WRITES)]
fn contended_engine() {
    let notifier = Notifier::new();
    from_threads(|| {
        black_box(notifier.publish(|_| ()).expect("it is open"));
    });
}

/// Pairs of threads that each have an engine of their own, so only what all locks share can slow one pair for another.
#[bench(args = [1, 4], items = |pairs| pairs * 2 * WRITES)]
fn contended_pairs(pairs: usize) {
    let engines: Vec<_> = (0..pairs).map(|_| Notifier::new()).collect();
    thread::scope(|scope| {
        for at in 0..pairs * 2 {
            let engine = &engines[at / 2];
            scope.spawn(move || {
                for _ in 0..WRITES {
                    black_box(engine.publish(|_| ()).expect("it is open"));
                }
            });
        }
    });
}

// ---- What Rattle's memory model costs

const PAIRS: usize = 1_000;

/// Takes and gives back a lock that nobody else wants, by the two compare-and-swaps of Rattle's lock. MIR has no weaker
/// order than acquire and release together, and a lock needs only one of them each time.
#[bench(args = ["rattle", "needed", "relaxed"], items = |_| PAIRS)]
fn lock_order(order: &str) {
    use Ordering::{AcqRel, Acquire, Relaxed, Release};
    fn run(word: &AtomicU32, take: (Ordering, Ordering), give: (Ordering, Ordering)) {
        for _ in 0..PAIRS {
            assert!(word.compare_exchange(0, 1, take.0, take.1).is_ok());
            assert!(word.compare_exchange(1, 0, give.0, give.1).is_ok());
        }
    }
    let word = &AtomicU32::new(0);
    match order {
        "rattle" => run(word, (AcqRel, Acquire), (AcqRel, Acquire)),
        "needed" => run(word, (Acquire, Relaxed), (Release, Relaxed)),
        _ => run(word, (Relaxed, Relaxed), (Relaxed, Relaxed)),
    }
}

fn main() {
    swole::main();
}
