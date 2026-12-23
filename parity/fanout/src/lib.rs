//! One publisher and 64 readers on some workers, by `rattle/fanout` and by what moq has. Each worker polls its readers only
//! when woken, as a runtime does.

use bytes::Bytes;
use kio::Waiter;
use moq_net::{Timestamp, broadcast, cache, frame::Frame, group, track};
use std::hint::black_box;
use std::sync::{Arc, Mutex, OnceLock};
use std::task::{Poll, Wake, Waker};
use std::thread::Thread;
use std::time::Duration;

#[path = "../../../.tmp/fanout/ring.rs"]
#[allow(warnings)]
mod ring;
mod ring_sync;

pub const READERS: usize = 64;
const PAYLOAD: usize = 64;
/// How many messages our log keeps, so that each publish evicts one.
const KEPT: usize = 256;

const MAX_AGE: Duration = Duration::from_secs(30);
/// How many bytes `moq-net` keeps.
const CACHE: u64 = 1 << 20;

/// Where a worker sleeps, and which of its readers were woken.
#[derive(Default)]
pub struct Door {
    woken: Mutex<Vec<usize>>,
    pub thread: OnceLock<Thread>,
}

impl Door {
    fn wake(&self, reader: usize) {
        self.woken.lock().unwrap().push(reader);
        if let Some(it) = self.thread.get() {
            it.unpark();
        }
    }

    fn take(&self, woken: &mut Vec<usize>) {
        woken.clear();
        std::mem::swap(&mut *self.woken.lock().unwrap(), woken);
    }
}

struct Task {
    door: Arc<Door>,
    reader: usize,
}

impl Wake for Task {
    fn wake(self: Arc<Self>) {
        self.door.wake(self.reader);
    }
}

pub trait Publisher: Send {
    fn publish(&mut self);
}

pub trait Worker: Send {
    /// Polls whichever of its readers were woken, and returns how many messages they read.
    fn run(&mut self) -> usize;
}

pub struct Fanout {
    pub publisher: Box<dyn Publisher>,
    pub workers: Vec<Box<dyn Worker>>,
    pub doors: Vec<Arc<Door>>,
}

#[derive(Clone, Copy, PartialEq)]
pub enum By {
    /// `moq-net`'s track, with a group for each message.
    MoqNet,
    /// The ring of https://github.com/moq-dev/moq/pull/13172, which keeps every message as long as a reader is behind it.
    MoqRing,
    /// `rattle/fanout`, with a subscription for each reader.
    Rattle,
    /// `rattle/fanout`, with one subscription for each worker, which hands each message to its readers.
    RattlePerWorker,
}

impl By {
    pub const ALL: [By; 4] = [By::MoqNet, By::MoqRing, By::Rattle, By::RattlePerWorker];

    pub fn name(self) -> &'static str {
        match self {
            By::MoqNet => "moq-net",
            By::MoqRing => "moq-ring",
            By::Rattle => "rattle",
            By::RattlePerWorker => "rattle-per-worker",
        }
    }
}

impl Fanout {
    pub fn new(by: By, workers: usize) -> Fanout {
        let doors: Vec<Arc<Door>> = (0..workers).map(|_| Arc::default()).collect();
        let (publisher, workers) = match by {
            By::MoqNet => moq_net(&doors),
            By::MoqRing => moq_ring(&doors),
            By::Rattle => rattle(&doors, READERS / workers),
            By::RattlePerWorker => rattle_per_worker(&doors, READERS / workers),
        };
        let mut it = Fanout {
            publisher,
            workers,
            doors,
        };
        // Past what only the first messages cost, and until our log evicts.
        for _ in 0..2 * KEPT {
            it.frame();
        }
        it
    }

    /// Publishes a message, which every worker then reads, all on this thread.
    pub fn frame(&mut self) {
        self.publisher.publish();
        let read: usize = self.workers.iter_mut().map(|it| it.run()).sum();
        assert_eq!(read, READERS);
    }
}

type Sides = (Box<dyn Publisher>, Vec<Box<dyn Worker>>);

fn consume(payload: &[u8]) {
    assert_eq!(black_box(payload).len(), PAYLOAD);
}

fn waiters(door: &Arc<Door>, count: usize) -> Vec<Waiter> {
    let new = |reader| {
        let door = door.clone();
        Waiter::new(Waker::from(Arc::new(Task { door, reader })))
    };
    (0..count).map(new).collect()
}

// ---- moq-net

struct Track {
    _broadcast: broadcast::Producer,
    track: track::Producer,
    payload: Bytes,
    next: u64,
}

impl Publisher for Track {
    fn publish(&mut self) {
        let at = Timestamp::from_millis(self.next).unwrap();
        self.next += 1;
        let group = self
            .track
            .append_group(Frame::new(at, self.payload.clone()));
        group.unwrap().finish().unwrap();
    }
}

struct Subscriber {
    track: track::Subscriber,
    /// The group that it reads. It may come before its frame does.
    group: Option<group::Consumer>,
    waiter: Waiter,
}

struct Subscribers {
    door: Arc<Door>,
    woken: Vec<usize>,
    readers: Vec<Subscriber>,
}

impl Subscribers {
    fn poll(&mut self, reader: usize) -> usize {
        let it = &mut self.readers[reader];
        let mut read = 0;
        loop {
            if let Some(group) = &mut it.group {
                let Poll::Ready(frame) = group.poll_read_frame(&it.waiter) else {
                    return read;
                };
                consume(&frame.unwrap().expect("each group has one").payload);
                read += 1;
            }
            let Poll::Ready(group) = it.track.poll_recv_group(&it.waiter) else {
                it.group = None;
                return read;
            };
            it.group = Some(group.unwrap().expect("it is live"));
        }
    }
}

impl Worker for Subscribers {
    fn run(&mut self) -> usize {
        let mut woken = std::mem::take(&mut self.woken);
        self.door.take(&mut woken);
        let read = woken.iter().map(|&it| self.poll(it)).sum();
        self.woken = woken;
        read
    }
}

/// Every group from now on, in order. By default a reader skips each as soon as a newer one comes, and ours doesn't.
fn every() -> track::Subscription {
    let mut range = track::Range::from(track::Start::Live {
        min: Some(Duration::ZERO),
        max: Some(MAX_AGE),
    });
    range.order = track::Order::Ascending;
    track::Subscription::default().with_ranges([range])
}

fn moq_net(doors: &[Arc<Door>]) -> Sides {
    let mut info = broadcast::Info::default();
    // Its own `track_fanout_group` benchmark has 64 KiB, which evicts what a slower thread has yet to read.
    let config = cache::Config::default()
        .with_capacity(CACHE)
        .with_expiry(cache::DEFAULT_EXPIRY);
    info.pool = cache::Pool::new(config);
    let broadcast = broadcast::Producer::new(info);
    let info = track::Info::default()
        .with_max_age(MAX_AGE)
        .with_timescale(moq_net::Timescale::MILLI);
    let track = broadcast.create_track("bench", info).unwrap();
    let count = READERS / doors.len();
    let workers = doors.iter().map(|door| {
        let mut it = Subscribers {
            door: door.clone(),
            woken: Vec::new(),
            readers: waiters(door, count)
                .into_iter()
                .map(|waiter| Subscriber {
                    track: track.subscribe(every()),
                    group: None,
                    waiter,
                })
                .collect(),
        };
        for reader in 0..count {
            assert_eq!(it.poll(reader), 0);
        }
        Box::new(it) as Box<dyn Worker>
    });
    let workers = workers.collect();
    let publisher = Track {
        _broadcast: broadcast,
        track,
        payload: Bytes::from(vec![0; PAYLOAD]),
        next: 0,
    };
    (Box::new(publisher), workers)
}

// ---- moq's ring

/// About what our entries have.
#[derive(Clone)]
struct Entry(Arc<([u64; 4], Bytes)>);

struct RingWriter {
    writer: ring::Writer<Entry>,
    payload: Bytes,
    next: u64,
}

impl Publisher for RingWriter {
    fn publish(&mut self) {
        let stamp = [self.next, self.next, 0, self.next];
        self.next += 1;
        self.writer
            .push(Entry(Arc::new((stamp, self.payload.clone()))));
    }
}

struct RingReaders {
    door: Arc<Door>,
    woken: Vec<usize>,
    readers: Vec<(ring::Reader<Entry>, Waiter)>,
}

impl RingReaders {
    fn poll(&mut self, reader: usize) -> usize {
        let (reader, waiter) = &mut self.readers[reader];
        reader.relay();
        let mut read = 0;
        while let ring::Next::Entry(it) = reader.poll(waiter) {
            black_box(it.0.0);
            consume(&it.0.1);
            read += 1;
        }
        read
    }
}

impl Worker for RingReaders {
    fn run(&mut self) -> usize {
        let mut read = 0;
        let mut woken = std::mem::take(&mut self.woken);
        loop {
            // The first of them wakes the others.
            self.door.take(&mut woken);
            if woken.is_empty() {
                break;
            }
            read += woken.iter().map(|&it| self.poll(it)).sum::<usize>();
        }
        self.woken = woken;
        read
    }
}

fn moq_ring(doors: &[Arc<Door>]) -> Sides {
    let writer = ring::Writer::new();
    let count = READERS / doors.len();
    let workers = doors.iter().enumerate().map(|(worker, door)| {
        ring_sync::WORKER.set(worker);
        let mut it = RingReaders {
            door: door.clone(),
            woken: Vec::new(),
            readers: waiters(door, count)
                .into_iter()
                .map(|waiter| (writer.reader(), waiter))
                .collect(),
        };
        for reader in 0..count {
            assert_eq!(it.poll(reader), 0);
        }
        Box::new(it) as Box<dyn Worker>
    });
    let workers = workers.collect();
    let publisher = RingWriter {
        writer,
        payload: Bytes::from(vec![0; PAYLOAD]),
        next: 0,
    };
    (Box::new(publisher), workers)
}

// ---- rattle/fanout

struct Log {
    publisher: rattle_fanout::Publisher,
    doors: Vec<Arc<Door>>,
    next: u64,
}

impl Publisher for Log {
    fn publish(&mut self) {
        let doors = &self.doors;
        let wake = &mut |worker: u64| doors[worker as usize].wake(0);
        // The payload moves in, so unlike `Bytes` each message has an allocation of its own.
        let payload = vec![0; PAYLOAD];
        let done = self
            .publisher
            .publish(0, self.next, self.next, payload, wake);
        assert!(done.is_ok());
        self.next += 1;
    }
}

struct Subscriptions {
    door: Arc<Door>,
    woken: Vec<usize>,
    alarm: rattle_fanout::Alarm,
    subscriptions: Vec<rattle_fanout::Subscription>,
    /// How many readers take what each subscription has.
    readers: usize,
    now: u64,
}

impl Worker for Subscriptions {
    fn run(&mut self) -> usize {
        self.door.take(&mut self.woken);
        if self.woken.is_empty() {
            return 0;
        }
        self.alarm.take();
        let mut read = 0;
        for it in &mut self.subscriptions {
            while let rattle_fanout::Polled::Message(message) = it.poll(self.now) {
                for _ in 0..self.readers {
                    black_box([
                        message.seq(),
                        message.group(),
                        message.route(),
                        message.time(),
                    ]);
                    consume(message.payload());
                    read += 1;
                }
                self.now = message.time();
            }
        }
        read
    }
}

fn rattle_with(doors: &[Arc<Door>], subscriptions: usize, readers: usize) -> Sides {
    let publisher = rattle_fanout::Publisher::new(KEPT, MAX_AGE.as_millis() as u64).expect("not 0");
    let log = publisher.log();
    let workers = doors.iter().enumerate().map(|(worker, door)| {
        Box::new(Subscriptions {
            door: door.clone(),
            woken: Vec::new(),
            alarm: log.alarm(worker as u64),
            subscriptions: (0..subscriptions).map(|_| log.subscribe()).collect(),
            readers,
            now: 0,
        }) as Box<dyn Worker>
    });
    let workers = workers.collect();
    let doors = doors.to_vec();
    let publisher = Log {
        publisher,
        doors,
        next: 0,
    };
    (Box::new(publisher), workers)
}

fn rattle(doors: &[Arc<Door>], readers: usize) -> Sides {
    rattle_with(doors, readers, 1)
}

fn rattle_per_worker(doors: &[Arc<Door>], readers: usize) -> Sides {
    rattle_with(doors, 1, readers)
}
