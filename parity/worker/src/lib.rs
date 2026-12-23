//! One chat track with many readers, spread over worker threads, by three designs: an engine per worker, moq-net's shared
//! track, and the least that a shared ring could cost.

use bytes::Bytes;
use moq_net::{Timestamp, broadcast, cache, frame::Frame, group, track};
use rattle_worker::{Config, Worker, mesh};
use std::hint::black_box;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, OnceLock};
use std::task::{Poll, Wake, Waker};
use std::thread::Thread;
use std::time::Duration;

/// A `chat` message of moq-bench has 200 to 400 bytes, and is a group of its own.
pub const MESSAGE: usize = 300;

/// What one worker thread does.
pub trait Side: Send {
    /// Publishes a group. Only the first worker does.
    fn publish(&mut self, bytes: &[u8]);
    /// Gives each reader here all that there is by now, and returns how many groups that were, over all readers.
    fn serve(&mut self, read: &mut dyn FnMut(&[u8])) -> u64;
    /// Sleeps until there may be more, or for `most`. An `unpark` ends it too.
    fn wait(&mut self, most: Duration);
}

const NAP: Duration = Duration::from_millis(5);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Design {
    Engines,
    Moq,
    /// Each reader takes a `Bytes` of its own, as moq's do, so all threads count in one place.
    Ring,
    /// A reader only borrows from the ring, so nothing says when a group could go.
    Lent,
}

pub const DESIGNS: [Design; 4] = [Design::Engines, Design::Moq, Design::Ring, Design::Lent];

impl std::fmt::Display for Design {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(match self {
            Design::Engines => "engines",
            Design::Moq => "moq",
            Design::Ring => "ring",
            Design::Lent => "lent",
        })
    }
}

/// `readers` in all, spread over so many workers.
#[derive(Clone, Copy)]
pub struct Shape {
    pub design: Design,
    pub workers: usize,
    pub readers: usize,
}

impl std::fmt::Display for Shape {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}/{}w/{}r", self.design, self.workers, self.readers)
    }
}

/// What a sender does with the bytes: it hands them on, and here only looks at both ends.
pub fn read(bytes: &[u8]) {
    let bytes = black_box(bytes);
    black_box(bytes[0] ^ bytes[bytes.len() - 1]);
}

/// `readers` in all, on so many workers. A ring has room for `groups` in all, for it never evicts.
pub fn sides(design: Design, workers: usize, readers: usize, groups: usize) -> Vec<Box<dyn Side>> {
    assert_eq!(readers % workers, 0);
    let each = readers / workers;
    match design {
        Design::Engines => engines(workers, each),
        Design::Moq => moq(workers, each),
        Design::Ring => ring(workers, each, groups, false),
        Design::Lent => ring(workers, each, groups, true),
    }
}

// ---- An engine per worker

pub struct Engines(pub Worker);

pub fn config() -> Config {
    let mut config = Config::default();
    config.slab = 16 * 1024;
    config
}

fn engines(workers: usize, each: usize) -> Vec<Box<dyn Side>> {
    let mut all = mesh(workers as u32, config());
    for it in &mut all {
        it.engine.track(0).expect("a track");
        for _ in 0..each {
            it.engine.open(0).expect("a reader");
        }
    }
    // They subscribe.
    while all.iter_mut().map(Worker::pump).filter(|it| *it).count() > 0 {}
    all.into_iter()
        .map(|it| Box::new(Engines(it)) as Box<dyn Side>)
        .collect()
}

impl Side for Engines {
    fn publish(&mut self, bytes: &[u8]) {
        self.0.engine.publish(0, bytes).expect("the source");
        self.0.pump();
    }

    fn serve(&mut self, read: &mut dyn FnMut(&[u8])) -> u64 {
        self.0.pump();
        let mut count = 0;
        while let Some(reader) = self.0.engine.poll() {
            read(self.0.engine.bytes(reader).expect("a group"));
            self.0.engine.done(reader);
            count += 1;
        }
        count
    }

    fn wait(&mut self, most: Duration) {
        self.0.wait(most);
    }
}

// ---- moq-net's track, which all workers share

/// One wake for all readers of a thread, which is less than moq's relay does: that wakes a task for each.
#[derive(Default)]
struct Alarm {
    is_set: AtomicBool,
    thread: OnceLock<Thread>,
}

impl Wake for Alarm {
    fn wake(self: Arc<Self>) {
        self.wake_by_ref();
    }

    fn wake_by_ref(self: &Arc<Self>) {
        if !self.is_set.swap(true, Ordering::AcqRel)
            && let Some(thread) = self.thread.get()
        {
            thread.unpark();
        }
    }
}

struct Reader {
    track: track::Subscriber,
    waiter: kio::Waiter,
    /// A group whose frame wasn't there yet.
    open: Option<group::Consumer>,
}

struct Moq {
    track: Arc<(broadcast::Producer, track::Producer)>,
    readers: Vec<Reader>,
    alarm: Arc<Alarm>,
    published: u64,
}

fn moq(workers: usize, each: usize) -> Vec<Box<dyn Side>> {
    let mut info = broadcast::Info::default();
    // Room for the groups of the longest window, and those are what an engine keeps too.
    info.pool = cache::Pool::new(
        cache::Config::default()
            .with_capacity(128 * 1024)
            .with_expiry(cache::DEFAULT_EXPIRY),
    );
    let broadcast = broadcast::Producer::new(info);
    let info = track::Info::default()
        .with_timescale(moq_net::Timescale::MILLI)
        // By default, here and in a subscription, a reader skips each group that has a newer one. `run` needs them all.
        .with_max_age(None);
    let track = broadcast.create_track("chat", info).expect("a track");
    let shared = Arc::new((broadcast, track));
    let every =
        track::Subscription::default().with_ranges([track::Range::from(track::Start::Live {
            min: Some(Duration::ZERO),
            max: None,
        })]);
    (0..workers)
        .map(|_| {
            let alarm = Arc::new(Alarm::default());
            let readers = (0..each)
                .map(|_| {
                    let mut track = shared.1.subscribe(every.clone());
                    let waiter = kio::Waiter::new(Waker::from(alarm.clone()));
                    assert!(track.poll_recv_group(&waiter).is_pending());
                    Reader {
                        track,
                        waiter,
                        open: None,
                    }
                })
                .collect();
            Box::new(Moq {
                track: shared.clone(),
                readers,
                alarm,
                published: 0,
            }) as Box<dyn Side>
        })
        .collect()
}

impl Side for Moq {
    fn publish(&mut self, bytes: &[u8]) {
        let at = Timestamp::from_millis(self.published).expect("a time");
        self.published += 1;
        // A relay's bytes come out of its receive buffer, so they are copied once here too.
        let frame = Frame::new(at, Bytes::copy_from_slice(bytes));
        self.track
            .1
            .append_group(frame)
            .expect("open")
            .finish()
            .expect("open");
    }

    fn serve(&mut self, read: &mut dyn FnMut(&[u8])) -> u64 {
        self.alarm.is_set.store(false, Ordering::Release);
        std::sync::atomic::fence(Ordering::SeqCst);
        let mut count = 0;
        for it in &mut self.readers {
            loop {
                let mut group = match it.open.take() {
                    Some(group) => group,
                    None => match it.track.poll_recv_group(&it.waiter) {
                        Poll::Ready(group) => group.expect("open").expect("a group"),
                        Poll::Pending => break,
                    },
                };
                match group.poll_read_frame(&it.waiter) {
                    Poll::Ready(frame) => {
                        read(&frame.expect("not evicted").expect("a frame").payload)
                    }
                    Poll::Pending => {
                        it.open = Some(group);
                        break;
                    }
                }
                count += 1;
            }
        }
        count
    }

    fn wait(&mut self, most: Duration) {
        self.alarm.thread.get_or_init(std::thread::current);
        if !self.alarm.is_set.load(Ordering::Acquire) {
            std::thread::park_timeout(most);
        }
    }
}

// ---- The least that a shared ring costs

/// It has no eviction, no expiry, no subscriptions and one wake for a thread, so a real one only costs more.
struct Log {
    slots: Box<[OnceLock<Bytes>]>,
    next: AtomicUsize,
    threads: Vec<OnceLock<Thread>>,
}

struct Ring {
    log: Arc<Log>,
    worker: usize,
    is_lent: bool,
    /// Where each reader is.
    readers: Vec<usize>,
}

fn ring(workers: usize, each: usize, groups: usize, is_lent: bool) -> Vec<Box<dyn Side>> {
    let log = Arc::new(Log {
        slots: (0..groups).map(|_| OnceLock::new()).collect(),
        next: AtomicUsize::new(0),
        threads: (0..workers).map(|_| OnceLock::new()).collect(),
    });
    (0..workers)
        .map(|worker| {
            Box::new(Ring {
                log: log.clone(),
                worker,
                is_lent,
                readers: vec![0; each],
            }) as Box<dyn Side>
        })
        .collect()
}

impl Side for Ring {
    fn publish(&mut self, bytes: &[u8]) {
        let next = self.log.next.load(Ordering::Relaxed);
        self.log.slots[next]
            .set(Bytes::copy_from_slice(bytes))
            .expect("one writer");
        self.log.next.store(next + 1, Ordering::Release);
        for thread in self.log.threads.iter().filter_map(OnceLock::get) {
            thread.unpark();
        }
    }

    fn serve(&mut self, read: &mut dyn FnMut(&[u8])) -> u64 {
        let mut count = 0;
        for at in &mut self.readers {
            while *at < self.log.next.load(Ordering::Acquire) {
                let bytes = self.log.slots[*at].get().expect("published");
                if self.is_lent {
                    read(bytes);
                } else {
                    read(&bytes.clone());
                }
                *at += 1;
                count += 1;
            }
        }
        count
    }

    fn wait(&mut self, most: Duration) {
        self.log.threads[self.worker].get_or_init(std::thread::current);
        if self
            .readers
            .first()
            .is_none_or(|at| *at == self.log.next.load(Ordering::Acquire))
        {
            std::thread::park_timeout(most);
        }
    }
}

// ---- Threads

/// How many groups the slowest reader may be behind before the next is published, so nobody loses one.
pub const WINDOW: u64 = 16;

/// Far longer than any group takes. A reader that never gets one would keep the run here for good.
const STUCK: Duration = Duration::from_secs(10);

/// Runs each side on its own thread until all readers have all `groups`, and aborts if they stop short of it. `next` writes the next group, or says how
/// long that has to wait, and `read` gets what each reader does. Returns the time that took.
pub fn run<S: Send, R: Send>(
    sides: Vec<Box<dyn Side>>,
    readers: usize,
    groups: u64,
    mut next: impl FnMut(u64, &mut [u8]) -> Result<(), Duration> + Send,
    state: impl Fn() -> S + Sync,
    read: impl Fn(&mut S, &[u8]) + Sync,
    end: impl Fn(S) -> R + Sync,
) -> (Duration, Vec<R>) {
    let workers = sides.len();
    let each = (readers / workers) as u64;
    let progress: Vec<Progress> = sides.iter().map(|_| Progress::default()).collect();
    let publisher = OnceLock::<Thread>::new();
    let start = std::sync::Barrier::new(workers);
    let (progress, publisher, start) = (&progress, &publisher, &start);
    let (state, read, end) = (&state, &read, &end);
    std::thread::scope(|scope| {
        let mut sides = sides.into_iter();
        let mut first = sides.next().expect("a worker");
        let others: Vec<_> = (1..)
            .zip(sides)
            .map(|(number, mut side): (usize, _)| {
                scope.spawn(move || {
                    let mut state = state();
                    let mut served = 0;
                    start.wait();
                    while served < groups * each {
                        let count = side.serve(&mut |bytes| read(&mut state, bytes));
                        if count == 0 {
                            side.wait(NAP);
                            continue;
                        }
                        served += count;
                        progress[number].0.store(served / each, Ordering::Release);
                        publisher.get().expect("it started").unpark();
                    }
                    end(state)
                })
            })
            .collect();
        let mut state = state();
        publisher.get_or_init(std::thread::current);
        start.wait();
        let begin = std::time::Instant::now();
        let mut message = [7; MESSAGE];
        let (mut published, mut served) = (0, 0);
        let mut last = (0, begin);
        loop {
            let count = first.serve(&mut |bytes| read(&mut state, bytes));
            served += count;
            progress[0].0.store(served / each, Ordering::Release);
            let slowest = progress.iter().map(|it| it.0.load(Ordering::Acquire)).min();
            let slowest = slowest.expect("a worker");
            if slowest == groups {
                break;
            }
            if last.0 != slowest + published {
                last = (slowest + published, std::time::Instant::now());
            } else if last.1.elapsed() > STUCK {
                let all: Vec<u64> = progress
                    .iter()
                    .map(|it| it.0.load(Ordering::Acquire))
                    .collect();
                eprintln!(
                    "stuck: {published} of {groups} groups published, and each worker's readers have {all:?}"
                );
                // The other threads would never end, so there is nothing to unwind to.
                std::process::abort();
            }
            let mut is_busy = count > 0;
            let mut most = NAP;
            while published < groups && published < slowest + WINDOW {
                if let Err(early) = next(published, &mut message) {
                    most = most.min(early);
                    break;
                }
                first.publish(&message);
                published += 1;
                is_busy = true;
            }
            // A timer is late by some of this, so the rest of the time it looks again and again.
            const SLACK: Duration = Duration::from_micros(200);
            if !is_busy && most > SLACK {
                first.wait(most - SLACK);
            }
        }
        let took = begin.elapsed();
        let mut results = vec![end(state)];
        results.extend(others.into_iter().map(|it| it.join().expect("no panic")));
        (took, results)
    })
}

/// How many groups all readers of a worker have, on a cache line of its own.
#[derive(Default)]
#[repr(align(128))]
struct Progress(AtomicU64);
