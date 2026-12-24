//! What a group costs to write and to read, in the translated engine and in moq-net, for `just rs-bench moq_track`.
//!
//! Both write the same frames to one track and evict old groups, and every reader takes every frame. Whoever is woken
//! asks until it has to wait, after each write, as its task would.
//!
//! They don't do the same work. moq-net's frames carry a timestamp, by which it judges how late a reader is, its `Bytes`
//! are shared and not copied, and it locks, since its readers may be on other threads. The engine copies each frame into a
//! slab, and is for one thread.

use bytes::Bytes;
use moq_net::{Timestamp, broadcast, cache, frame::Frame, group, track};
use moq_track::{Config, Engine, Reader, Step, Taken, Track};
use std::fmt;
use std::hint::black_box;
use std::sync::{Arc, Mutex};
use std::task::{Poll, Wake, Waker};
use swole::bench;

/// As moq-net's own benches have it, so that both evict all the time.
const CAPACITY: u64 = 64 * 1024;
const READERS: [usize; 3] = [1, 64, 512];

#[derive(Clone, Copy)]
struct Case {
    readers: usize,
    /// How many frames a group has, and the bytes of each.
    frames: usize,
    size: usize,
    is_moq: bool,
}

impl fmt::Display for Case {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let by = if self.is_moq { "moq" } else { "port" };
        write!(f, "{}x{}B/{}/{by}", self.frames, self.size, self.readers)
    }
}

fn cases() -> Vec<Case> {
    let mut all = Vec::new();
    for (frames, size) in [(1, 64), (30, 64), (30, 1200)] {
        for readers in READERS {
            all.extend([true, false].map(|is_moq| Case {
                readers,
                frames,
                size,
                is_moq,
            }));
        }
    }
    all
}

/// Notes who was woken.
struct Task {
    index: usize,
    queue: Arc<Mutex<Vec<usize>>>,
}

impl Wake for Task {
    fn wake(self: Arc<Self>) {
        self.wake_by_ref();
    }

    fn wake_by_ref(self: &Arc<Self>) {
        self.queue.lock().unwrap().push(self.index);
    }
}

struct Viewer {
    track: track::Subscriber,
    group: Option<group::Consumer>,
    waiter: kio::Waiter,
}

impl Viewer {
    /// Reads until there is nothing. Gives how many frames there were.
    fn read(&mut self) -> usize {
        let mut count = 0;
        loop {
            match &mut self.group {
                Some(group) => match group.poll_read_frame(&self.waiter) {
                    Poll::Ready(Ok(Some(frame))) => {
                        black_box(&frame);
                        count += 1;
                    }
                    Poll::Ready(_) => self.group = None,
                    Poll::Pending => return count,
                },
                None => match self.track.poll_recv_group(&self.waiter) {
                    Poll::Ready(Ok(Some(group))) => self.group = Some(group),
                    Poll::Ready(_) => unreachable!("the track is open"),
                    Poll::Pending => return count,
                },
            }
        }
    }
}

struct Moq {
    _broadcast: broadcast::Producer,
    track: track::Producer,
    viewers: Vec<Viewer>,
    queue: Arc<Mutex<Vec<usize>>>,
    payload: Bytes,
    next: u64,
}

impl Moq {
    fn new(case: &Case) -> Self {
        let mut info = broadcast::Info::default();
        let config = cache::Config::default()
            .with_capacity(CAPACITY)
            .with_expiry(cache::DEFAULT_EXPIRY);
        info.pool = cache::Pool::new(config);
        let broadcast = broadcast::Producer::new(info);
        let timed = track::Info::default()
            .with_max_age(None)
            .with_timescale(moq_net::Timescale::MILLI);
        let track = broadcast.create_track("bench", timed).unwrap();
        let queue = Arc::new(Mutex::new(Vec::new()));
        let viewers = (0..case.readers).map(|index| {
            let queue = queue.clone();
            Viewer {
                track: track.subscribe(None),
                group: None,
                waiter: kio::Waiter::new(Waker::from(Arc::new(Task { index, queue }))),
            }
        });
        let mut moq = Self {
            viewers: viewers.collect(),
            _broadcast: broadcast,
            track,
            queue,
            payload: Bytes::from(vec![0; case.size]),
            next: 0,
        };
        for viewer in &mut moq.viewers {
            assert_eq!(viewer.read(), 0);
        }
        moq
    }

    fn wake(&mut self) -> usize {
        let woken = std::mem::take(&mut *self.queue.lock().unwrap());
        woken.into_iter().map(|it| self.viewers[it].read()).sum()
    }

    fn group(&mut self, frames: usize) -> usize {
        let time = Timestamp::from_millis(self.next).unwrap();
        self.next += 1;
        let first = Frame::new(time, self.payload.clone());
        let mut group = self.track.append_group(first).unwrap();
        let mut count = self.wake();
        for _ in 1..frames {
            group
                .write_frame(Frame::new(time, self.payload.clone()))
                .unwrap();
            count += self.wake();
        }
        group.finish().unwrap();
        count + self.wake()
    }
}

struct Port {
    engine: Engine,
    track: Track,
    readers: Vec<Reader>,
    payload: Vec<u8>,
    next: u64,
}

impl Port {
    fn new(case: &Case) -> Self {
        // What moq-net bills, so that both keep the same groups.
        let [entry, lost, gap, slot, segment, _] = moq_net::open::cached::costs();
        let config = Config::new(CAPACITY).with_costs(entry, lost, gap, slot, segment);
        let mut engine = Engine::new(config);
        let track = engine.open_track(None, 0, false).unwrap();
        let readers =
            (0..case.readers).map(|_| engine.open_reader(track, None, u64::MAX, u64::MAX).unwrap());
        let mut port = Self {
            readers: readers.collect(),
            engine,
            track,
            payload: vec![0; case.size],
            next: 0,
        };
        for index in 0..port.readers.len() {
            assert_eq!(port.read(index), 0);
        }
        port
    }

    fn read(&mut self, index: usize) -> usize {
        let reader = self.readers[index];
        let mut count = 0;
        loop {
            match self.engine.poll(reader, index as u64) {
                Step::Wait => return count,
                Step::Chunk { left, .. } => {
                    black_box(self.engine.bytes(reader).unwrap());
                    count += usize::from(left == 0);
                }
                Step::Group(_) | Step::Finished(_) => {}
                _ => unreachable!("no reader is late"),
            }
        }
    }

    fn wake(&mut self) -> usize {
        let mut count = 0;
        while let Some(index) = self.engine.pop_woken() {
            count += self.read(index as usize);
        }
        while let Some(event) = self.engine.pop_event() {
            black_box(event);
        }
        count
    }

    fn group(&mut self, frames: usize) -> usize {
        let group = self.engine.begin(self.track, self.next).unwrap();
        self.next += 1;
        let mut count = 0;
        for _ in 0..frames {
            let written = self.engine.write(group, &self.payload, 0);
            assert!(matches!(written, Some(Taken::All)));
            count += self.wake();
        }
        self.engine.finish(group);
        count + self.wake()
    }
}

enum Side {
    Moq(Moq),
    Port(Port),
}

/// Evicts already.
fn warm(case: Case) -> (Case, Side) {
    let mut side = match case.is_moq {
        true => Side::Moq(Moq::new(&case)),
        false => Side::Port(Port::new(&case)),
    };
    for _ in 0..200 {
        let read = group(&mut side, case.frames);
        assert_eq!(read, case.readers * case.frames);
    }
    if let Side::Port(port) = &side {
        assert_eq!(port.engine.group_size(port.track, 0), 0);
    }
    (case, side)
}

fn group(side: &mut Side, frames: usize) -> usize {
    match side {
        Side::Moq(it) => it.group(frames),
        Side::Port(it) => it.group(frames),
    }
}

/// Writes a group, and has all readers read it.
#[bench(args = cases(), setup = warm, items = |case| case.frames)]
fn live((case, side): &mut (Case, Side)) -> usize {
    group(side, case.frames)
}

/// Who gets the groups of `given`.
#[derive(Clone, Copy)]
enum By {
    /// What the track costs alone, which is to be taken from the others.
    Nobody,
    /// `track_subscriber`, and `poll_recv_group`.
    Subscription,
    /// As `session_tracks` finds them.
    Finder,
}

#[derive(Clone, Copy)]
struct Given {
    by: By,
    /// All groups are there before the first one is read.
    is_backlog: bool,
    is_moq: bool,
}

impl fmt::Display for Given {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let when = if self.is_backlog { "backlog" } else { "live" };
        let by = match self.by {
            By::Nobody => "nobody",
            By::Subscription => "subscription",
            By::Finder => "finder",
        };
        let side = match self.by {
            _ if self.is_moq => "moq",
            // moq-net has none, and `snek` looks for one beside each port.
            By::Finder => "alone",
            By::Nobody | By::Subscription => "port",
        };
        write!(f, "{when}/{by}/{side}")
    }
}

const GROUPS: usize = 1024;

fn givens() -> Vec<Given> {
    let mut all = Vec::new();
    for is_backlog in [false, true] {
        for by in [By::Nobody, By::Subscription, By::Finder] {
            for is_moq in [true, false] {
                if !is_moq || !matches!(by, By::Finder) {
                    all.push(Given {
                        by,
                        is_backlog,
                        is_moq,
                    });
                }
            }
        }
    }
    all
}

fn given_by_moq(case: &Given) -> usize {
    let mut info = broadcast::Info::default();
    info.pool = cache::Pool::new(cache::Config::default().with_capacity(1 << 30));
    let broadcast = broadcast::Producer::new(info);
    let timed = track::Info::default()
        .with_max_age(None)
        .with_timescale(moq_net::Timescale::MILLI);
    let track = broadcast.create_track("bench", timed).unwrap();
    let any = track::Start::Live {
        min: None,
        max: None,
    };
    let mut reader = matches!(case.by, By::Subscription).then(|| track.subscribe(any));
    let waiter = kio::Waiter::noop();
    let mut take = || {
        let mut count = 0;
        if let Some(reader) = &mut reader {
            while let Poll::Ready(Ok(Some(group))) = reader.poll_recv_group(&waiter) {
                black_box(&group);
                count += 1;
            }
        }
        count
    };
    let mut count = take();
    for key in 0..GROUPS as u64 {
        let time = Timestamp::from_millis(key).unwrap();
        let frame = Frame::new(time, Bytes::from_static(b"x"));
        track.append_group(frame).unwrap().finish().unwrap();
        if !case.is_backlog {
            count += take();
        }
    }
    count + take()
}

/// Makes groups of a frame each, and gives a reader each of them.
#[bench(args = givens(), items = |_| GROUPS)]
fn given(case: Given) -> usize {
    let count = match (case.is_moq, case.by) {
        (true, _) => given_by_moq(&case),
        (false, by) => moq_track::given_groups(GROUPS as u64, by as u64, case.is_backlog) as usize,
    };
    let is_read = !matches!(case.by, By::Nobody);
    assert_eq!(count, if is_read { GROUPS } else { 0 });
    count
}

fn main() {
    swole::main();
}
