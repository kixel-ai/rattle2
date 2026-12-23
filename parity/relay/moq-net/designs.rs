//! The logs that `fast.rs` can read a track's live groups from, one of which `configure` picks for the process: the ring of
//! moq's own spike, `rattle/fanout` in two ways, or an engine per worker of `rattle/worker`.
//!
//! What Rattle proved takes bytes, so a message is a whole group, sent once that is finished. A group that gets a second
//! frame first, or that isn't finished when the next one lands, closes the log, and its readers go back to moq-net's own
//! path. Each worker makes the bytes a group again once, for all of its readers.

use super::fast::Landed;
use super::ring::{self, Next};
use super::{Info, cache, group};
use crate::{Timestamp, frame};
use bytes::{Buf, Bytes};
use kio::{Waiter, WaiterList};
use rattle_worker::{Config, Worker, mesh};
use std::cell::Cell;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, RwLock};
use std::task::{Poll, Waker};

/// What the live groups of each track come through.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Design {
    /// `moq-net` as it is.
    MoqNet,
    /// The ring of https://github.com/moq-dev/moq/pull/13172.
    MoqRing,
    /// `rattle/fanout`, with a subscription for each reader.
    Fanout,
    /// `rattle/fanout`, with one subscription for each worker, which hands each message to its readers.
    FanoutPerWorker,
    /// `rattle/worker`, with an engine for each worker.
    Engines,
}

impl Design {
    /// Each of them.
    pub const ALL: [Design; 5] = [
        Design::MoqNet,
        Design::MoqRing,
        Design::Fanout,
        Design::FanoutPerWorker,
        Design::Engines,
    ];

    /// As the benchmarks have it.
    pub fn name(self) -> &'static str {
        match self {
            Design::MoqNet => "moq-net",
            Design::MoqRing => "moq-ring",
            Design::Fanout => "fanout",
            Design::FanoutPerWorker => "fanout-per-worker",
            Design::Engines => "engines",
        }
    }
}

static DESIGN: AtomicUsize = AtomicUsize::new(0);
static MESH: RwLock<Option<Arc<Mesh>>> = RwLock::new(None);
/// How many groups readers took from a log, so that a benchmark can tell that they did.
static TAKEN: AtomicU64 = AtomicU64::new(0);

/// Picks what every later log of this process is.
pub fn configure(design: Design, workers: usize) {
    DESIGN.store(design as usize, Ordering::Relaxed);
    let new = (design == Design::Engines).then(|| Arc::new(Mesh::new(workers)));
    *MESH.write().unwrap_or_else(PoisonError::into_inner) = new;
}

/// How many groups readers took from a log so far.
pub fn taken() -> u64 {
    TAKEN.load(Ordering::Relaxed)
}

pub(super) fn count_taken() {
    TAKEN.fetch_add(1, Ordering::Relaxed);
}

#[inline]
fn design() -> Design {
    Design::ALL[DESIGN.load(Ordering::Relaxed)]
}

/// Whether a log takes groups once they are whole, and not when they land.
#[inline]
pub(crate) fn takes_whole() -> bool {
    !matches!(design(), Design::MoqNet | Design::MoqRing)
}

#[derive(Clone, Copy)]
enum Thread {
    Unknown,
    /// It has no log, as whatever isn't the relay.
    Outside,
    Worker(usize),
}

thread_local! {
    static THREAD: Cell<Thread> = const { Cell::new(Thread::Unknown) };
}

/// Says which worker runs on this thread from now on, or that none does.
pub fn enter(worker: Option<usize>) {
    THREAD.set(worker.map_or(Thread::Outside, Thread::Worker));
}

/// The number of this thread's worker. A thread that never said so gets the next one.
pub(super) fn worker() -> usize {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    match THREAD.get() {
        Thread::Worker(it) => it,
        Thread::Outside => usize::MAX,
        Thread::Unknown => {
            let it = NEXT.fetch_add(1, Ordering::Relaxed);
            THREAD.set(Thread::Worker(it));
            it
        }
    }
}

pub(super) fn is_on() -> bool {
    design() != Design::MoqNet && !matches!(THREAD.get(), Thread::Outside)
}

fn lock<T>(it: &Mutex<T>) -> MutexGuard<'_, T> {
    it.lock().unwrap_or_else(PoisonError::into_inner)
}

// ---- A message

const GROUP: u8 = 0;
const SKIPPED: u8 = 1;

/// A group as bytes: a tag, a number of the log's own, the arrival, the start, the end if there is one, and the frames.
fn encode_group(seq: u64, group: &group::Handle, arrivals: usize) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(64 + 512);
    out.push(GROUP);
    out.extend(seq.to_le_bytes());
    out.extend((arrivals as u64).to_le_bytes());
    out.extend(group.start.to_le_bytes());
    let end = group.end();
    out.push(end.is_some() as u8);
    out.extend(end.unwrap_or(0).to_le_bytes());
    let mut frames = group.peek();
    loop {
        let Poll::Ready(frame) = frames.poll_read_frame(&Waiter::noop()) else {
            return None;
        };
        let Some(frame) = frame.ok()? else {
            return Some(out);
        };
        out.extend(frame.timestamp.value().to_le_bytes());
        out.extend((frame.payload.len() as u64).to_le_bytes());
        out.extend(&frame.payload[..]);
    }
}

fn encode_skipped(seq: u64, groups: &std::ops::Range<u64>) -> Vec<u8> {
    let mut out = Vec::with_capacity(32);
    out.push(SKIPPED);
    out.extend(seq.to_le_bytes());
    out.extend(groups.start.to_le_bytes());
    out.extend(groups.end.to_le_bytes());
    out
}

fn take_u64(bytes: &mut Bytes) -> u64 {
    word(&bytes.split_to(8), 0)
}

fn word(bytes: &[u8], at: usize) -> u64 {
    u64::from_le_bytes(bytes[at..at + 8].try_into().expect("8 bytes"))
}

/// What the groups that workers make are billed to, and what they are like.
#[derive(Clone)]
struct Maker {
    info: Info,
    account: Arc<cache::Track>,
}

/// The newest groups that a worker made of messages, by their number.
#[derive(Default)]
struct Made(VecDeque<(u64, Landed)>);

impl Made {
    const KEPT: usize = 8;

    /// `own` is only called for a group that isn't there yet.
    fn landed<B: AsRef<[u8]>>(
        &mut self,
        maker: &Maker,
        message: B,
        own: impl FnOnce(B) -> Bytes,
    ) -> Landed {
        let bytes = message.as_ref();
        if bytes[0] == SKIPPED {
            return Landed::Skipped(word(bytes, 9)..word(bytes, 17));
        }
        let seq = word(bytes, 1);
        if let Some((_, it)) = self.0.iter().rev().find(|it| it.0 == seq) {
            return it.clone();
        }
        let made = maker.group(own(message));
        if self.0.len() == Self::KEPT {
            self.0.pop_front();
        }
        self.0.push_back((seq, made.clone()));
        made
    }
}

impl Maker {
    fn group(&self, mut bytes: Bytes) -> Landed {
        bytes.advance(9);
        let arrivals = take_u64(&mut bytes) as usize;
        let start = take_u64(&mut bytes);
        let has_end = bytes[0] == 1;
        bytes.advance(1);
        let end = take_u64(&mut bytes);
        let mut group = group::Producer::new(
            group::Info { start },
            self.info.clone(),
            self.account.clone(),
        );
        while !bytes.is_empty() {
            let value = take_u64(&mut bytes);
            let size = take_u64(&mut bytes) as usize;
            let timestamp = match self.info.timescale {
                Some(scale) => Timestamp::new(value, scale).expect("it was one"),
                None => Timestamp::unscaled(value),
            };
            group
                .write_frame(frame::Frame::new(timestamp, bytes.split_to(size)))
                .expect("it was a group");
        }
        let handle = group.handle();
        match has_end {
            true => group.finish_at(end),
            false => group.finish(),
        }
        .expect("it was a group");
        Landed::Group {
            group: handle,
            arrivals,
        }
    }
}

// ---- Waking

/// Where a worker's readers of a log wait. As in moq's ring, a message wakes one, which wakes the others on their own thread.
#[derive(Default)]
struct Door {
    parked: Mutex<Parked>,
}

#[derive(Default)]
struct Parked {
    readers: WaiterList,
    leader: Option<(usize, Waker)>,
    next_id: usize,
}

impl Door {
    fn id(&self) -> usize {
        let mut parked = lock(&self.parked);
        parked.next_id += 1;
        parked.next_id
    }

    fn wake_leader(&self) {
        let leader = lock(&self.parked)
            .leader
            .as_ref()
            .map(|(_, waker)| waker.clone());
        if let Some(leader) = leader {
            kio::wake(leader);
        }
    }

    fn wake_all(&self) {
        let mut readers = lock(&self.parked).readers.take();
        readers.wake();
    }

    fn park(&self, id: usize, waiter: &Waiter) {
        let mut parked = lock(&self.parked);
        waiter.register(&mut parked.readers);
        if parked.leader.as_ref().is_none_or(|(it, _)| *it == id)
            && !parked
                .leader
                .as_ref()
                .is_some_and(|(_, waker)| waker.will_wake(waiter.waker()))
        {
            parked.leader = Some((id, waiter.waker().clone()));
        }
    }

    /// The others may be owed the wake that this reader took, and have to pick another.
    fn leave(&self, id: usize) {
        let mut parked = lock(&self.parked);
        if parked.leader.as_ref().is_some_and(|(it, _)| *it == id) {
            parked.leader = None;
            drop(parked);
            self.wake_all();
        }
    }
}

// ---- rattle/fanout

/// How many messages a log keeps. A reader that misses one goes back to moq-net's own path, which still has the groups.
const KEPT: usize = 256;

/// One worker's side of a log.
struct Shard {
    worker: usize,
    door: Door,
    alarm: rattle_fanout::Alarm,
    made: Mutex<Made>,
    hub: Mutex<Hub>,
}

/// The worker's one subscription, and what its readers have yet to take of it.
#[derive(Default)]
struct Hub {
    subscription: Option<rattle_fanout::Subscription>,
    made: Made,
    /// Each with how many readers have yet to take it.
    entries: VecDeque<(Landed, usize)>,
    /// The number of the first of these.
    base: u64,
    readers: usize,
    is_over: bool,
}

struct FanoutShared {
    log: rattle_fanout::Log,
    shards: Mutex<Vec<Arc<Shard>>>,
    maker: Maker,
    is_per_worker: bool,
}

pub(super) struct FanoutWriter {
    publisher: rattle_fanout::Publisher,
    shared: Arc<FanoutShared>,
    seq: u64,
}

pub(super) struct FanoutReader {
    shared: Arc<FanoutShared>,
    shard: Arc<Shard>,
    id: usize,
    from: From,
}

enum From {
    Own(rattle_fanout::Subscription),
    /// The number of the next one in the worker's `Hub`.
    Hub(u64),
}

/// The log's clock, which is only read for a track whose messages expire.
fn now(maker: &Maker) -> u64 {
    if maker.info.max_age.is_none() {
        return 0;
    }
    kio::clock::now()
        .saturating_duration_since(kio::clock::Instant::ZERO)
        .as_millis() as u64
}

struct Payload(rattle_fanout::Message);

impl AsRef<[u8]> for Payload {
    fn as_ref(&self) -> &[u8] {
        self.0.payload()
    }
}

impl FanoutWriter {
    fn new(maker: Maker, is_per_worker: bool) -> Self {
        let max_age = maker
            .info
            .max_age
            .map_or(u64::MAX, |it| it.as_millis() as u64);
        let publisher = rattle_fanout::Publisher::new(KEPT, max_age).expect("not 0");
        let shared = Arc::new(FanoutShared {
            log: publisher.log(),
            shards: Mutex::default(),
            maker,
            is_per_worker,
        });
        Self {
            publisher,
            shared,
            seq: 0,
        }
    }

    fn publish(&mut self, message: Vec<u8>) {
        let shards = &self.shared.shards;
        let wake = &mut |worker: u64| wake_shard(shards, worker);
        // The log's own order is that of the messages, and the groups' keys are in these.
        let now = now(&self.shared.maker);
        let done = self.publisher.publish(0, self.seq, now, message, wake);
        assert!(done.is_ok(), "messages are in order");
        self.seq += 1;
    }

    fn reader(&self) -> FanoutReader {
        let worker = worker();
        let shard = {
            let mut shards = lock(&self.shared.shards);
            match shards.iter().find(|it| it.worker == worker) {
                Some(it) => it.clone(),
                None => {
                    let it = Arc::new(Shard {
                        worker,
                        door: Door::default(),
                        alarm: self.shared.log.alarm(worker as u64),
                        made: Mutex::default(),
                        hub: Mutex::default(),
                    });
                    shards.push(it.clone());
                    it
                }
            }
        };
        let from = match self.shared.is_per_worker {
            false => From::Own(self.shared.log.subscribe_live()),
            true => {
                let mut hub = lock(&shard.hub);
                if hub.readers == 0 {
                    hub.subscription = Some(self.shared.log.subscribe_live());
                    hub.base += hub.entries.len() as u64;
                    hub.entries.clear();
                    hub.is_over = false;
                } else {
                    // What is there by now isn't for this reader.
                    hub.fill(&self.shared.maker);
                }
                hub.readers += 1;
                From::Hub(hub.base + hub.entries.len() as u64)
            }
        };
        FanoutReader {
            id: shard.door.id(),
            shared: self.shared.clone(),
            shard,
            from,
        }
    }
}

fn wake_shard(shards: &Mutex<Vec<Arc<Shard>>>, worker: u64) {
    let shard = lock(shards)
        .iter()
        .find(|it| it.worker as u64 == worker)
        .cloned();
    if let Some(it) = shard {
        it.door.wake_leader();
    }
}

impl Drop for FanoutWriter {
    fn drop(&mut self) {
        let shards = &self.shared.shards;
        self.publisher
            .close(&mut |worker: u64| wake_shard(shards, worker));
    }
}

/// The next message, or that a reader has to leave, since the log is over or it missed one.
fn next_message(it: &mut rattle_fanout::Subscription, now: u64) -> Next<rattle_fanout::Message> {
    match it.poll(now) {
        rattle_fanout::Polled::Message(_) if it.missed() + it.expired() > 0 => Next::Closed,
        rattle_fanout::Polled::Message(message) => Next::Entry(message),
        rattle_fanout::Polled::Empty if it.missed() + it.expired() > 0 => Next::Closed,
        rattle_fanout::Polled::Empty => Next::Parked,
        rattle_fanout::Polled::Closed => Next::Closed,
    }
}

impl Hub {
    /// Takes in all that there is.
    fn fill(&mut self, maker: &Maker) {
        let Some(subscription) = &mut self.subscription else {
            return;
        };
        while !self.is_over {
            match next_message(subscription, now(maker)) {
                Next::Entry(message) => {
                    let landed = self.made.landed(maker, Payload(message), Bytes::from_owner);
                    self.entries.push_back((landed, self.readers));
                }
                Next::Parked => return,
                Next::Closed => self.is_over = true,
            }
        }
    }

    fn take(&mut self, at: &mut u64) -> Option<Landed> {
        let (landed, left) = self.entries.get_mut((*at - self.base) as usize)?;
        *at += 1;
        *left -= 1;
        let landed = landed.clone();
        self.trim();
        Some(landed)
    }

    fn trim(&mut self) {
        while self.entries.front().is_some_and(|(_, left)| *left == 0) {
            self.entries.pop_front();
            self.base += 1;
        }
    }

    fn leave(&mut self, at: u64) {
        self.readers -= 1;
        for (_, left) in self.entries.iter_mut().skip((at - self.base) as usize) {
            *left -= 1;
        }
        self.trim();
    }
}

impl FanoutReader {
    fn relay(&self) {
        if self.shard.alarm.take() {
            self.shard.door.wake_all();
        }
    }

    fn look(&mut self) -> Option<Next<Landed>> {
        let maker = &self.shared.maker;
        match &mut self.from {
            From::Own(subscription) => match next_message(subscription, now(maker)) {
                Next::Entry(message) => {
                    let mut made = lock(&self.shard.made);
                    Some(Next::Entry(made.landed(
                        maker,
                        Payload(message),
                        Bytes::from_owner,
                    )))
                }
                Next::Closed => Some(Next::Closed),
                Next::Parked => None,
            },
            From::Hub(at) => {
                let mut hub = lock(&self.shard.hub);
                if let Some(it) = hub.take(at) {
                    return Some(Next::Entry(it));
                }
                hub.fill(maker);
                match hub.take(at) {
                    Some(it) => Some(Next::Entry(it)),
                    None => hub.is_over.then_some(Next::Closed),
                }
            }
        }
    }

    fn poll(&mut self, waiter: &Waiter) -> Next<Landed> {
        loop {
            if let Some(next) = self.look() {
                return next;
            }
            self.relay();
            self.shard.door.park(self.id, waiter);
            // What came before this parked may have woken nobody.
            if self.shard.alarm.take() {
                self.shard.door.wake_all();
                continue;
            }
            return self.look().unwrap_or(Next::Parked);
        }
    }
}

impl Drop for FanoutReader {
    fn drop(&mut self) {
        if let From::Hub(at) = self.from {
            lock(&self.shard.hub).leave(at);
        }
        self.shard.door.leave(self.id);
    }
}

// ---- rattle/worker

/// The engines of all workers. A lock is only ever contended when a log is made, or if a group lands on another worker than
/// the ones before it: a relay that is built for engines would need none.
struct Mesh {
    nodes: Vec<Node>,
    /// So that each engine gives a track the same number.
    making: Mutex<()>,
}

struct Node {
    worker: Mutex<Worker>,
    door: Door,
    is_rung: AtomicBool,
    readers: AtomicUsize,
}

struct EnginesShared {
    mesh: Arc<Mesh>,
    maker: Maker,
    is_closed: AtomicBool,
    /// By each worker.
    made: Vec<Mutex<Made>>,
}

pub(super) struct EnginesWriter {
    shared: Arc<EnginesShared>,
    source: usize,
    track: u32,
    seq: u64,
}

pub(super) struct EnginesReader {
    shared: Arc<EnginesShared>,
    worker: usize,
    reader: rattle_worker::Reader,
    id: usize,
}

impl Mesh {
    fn new(workers: usize) -> Self {
        let node = |worker| Node {
            worker: Mutex::new(worker),
            door: Door::default(),
            is_rung: AtomicBool::new(false),
            readers: AtomicUsize::new(0),
        };
        Self {
            nodes: mesh(workers as u32, Config::default())
                .into_iter()
                .map(node)
                .collect(),
            making: Mutex::default(),
        }
    }
}

/// Lends each reader that waits for one its next group.
fn lend(worker: &mut Worker) {
    while worker.engine.poll().is_some() {}
}

impl Node {
    fn notify(&self) {
        if self.readers.load(Ordering::Acquire) > 0 && !self.is_rung.swap(true, Ordering::AcqRel) {
            self.door.wake_leader();
        }
    }

    fn turn(&self) {
        let mut worker = lock(&self.worker);
        worker.pump();
        lend(&mut worker);
    }

    fn relay(&self) {
        if self.is_rung.load(Ordering::Acquire) && self.is_rung.swap(false, Ordering::AcqRel) {
            self.turn();
            self.door.wake_all();
        }
    }
}

impl EnginesWriter {
    fn new(maker: Maker, source: usize) -> Self {
        let mesh = MESH.read().unwrap_or_else(PoisonError::into_inner).clone();
        let mesh = mesh.expect("configured");
        let making = lock(&mesh.making);
        let mut track = 0;
        for node in &mesh.nodes {
            track = lock(&node.worker)
                .engine
                .track(source as u32)
                .expect("few tracks");
        }
        drop(making);
        let shared = Arc::new(EnginesShared {
            made: mesh.nodes.iter().map(|_| Mutex::default()).collect(),
            mesh,
            maker,
            is_closed: AtomicBool::new(false),
        });
        Self {
            shared,
            source,
            track,
            seq: 0,
        }
    }

    fn publish(&mut self, message: Vec<u8>) {
        self.seq += 1;
        let nodes = &self.shared.mesh.nodes;
        {
            let mut worker = lock(&nodes[self.source].worker);
            // Whoever subscribed since then.
            worker.pump();
            worker
                .engine
                .publish(self.track, &message)
                .expect("its track");
            worker.pump();
        }
        nodes.iter().for_each(Node::notify);
    }

    fn reader(&self) -> EnginesReader {
        let worker = worker();
        let node = &self.shared.mesh.nodes[worker];
        let reader = {
            let mut worker = lock(&node.worker);
            let reader = worker.engine.open(self.track).expect("few readers");
            worker.pump();
            lend(&mut worker);
            reader
        };
        node.readers.fetch_add(1, Ordering::AcqRel);
        EnginesReader {
            shared: self.shared.clone(),
            worker,
            reader,
            id: node.door.id(),
        }
    }
}

impl Drop for EnginesWriter {
    fn drop(&mut self) {
        self.shared.is_closed.store(true, Ordering::Release);
        self.shared.mesh.nodes.iter().for_each(Node::notify);
    }
}

impl EnginesReader {
    fn node(&self) -> &Node {
        &self.shared.mesh.nodes[self.worker]
    }

    fn take(&mut self) -> Option<Next<Landed>> {
        let mut worker = lock(&self.node().worker);
        let engine = &mut worker.engine;
        if engine.lost(self.reader).is_some_and(|it| it > 0) {
            return Some(Next::Closed);
        }
        let bytes = engine.bytes(self.reader)?;
        let mut made = lock(&self.shared.made[self.worker]);
        // An engine only lends, and a stream has to own what it sends.
        let landed = made.landed(&self.shared.maker, bytes, Bytes::copy_from_slice);
        drop(made);
        engine.done(self.reader);
        lend(&mut worker);
        Some(Next::Entry(landed))
    }

    fn look(&mut self) -> Option<Next<Landed>> {
        if let Some(it) = self.take() {
            return Some(it);
        }
        if !self.shared.is_closed.load(Ordering::Acquire) {
            return None;
        }
        self.node().turn();
        Some(self.take().unwrap_or(Next::Closed))
    }

    fn poll(&mut self, waiter: &Waiter) -> Next<Landed> {
        loop {
            if let Some(next) = self.look() {
                return next;
            }
            self.node().relay();
            self.node().door.park(self.id, waiter);
            if !self.node().is_rung.load(Ordering::Acquire) {
                return self.look().unwrap_or(Next::Parked);
            }
        }
    }
}

impl Drop for EnginesReader {
    fn drop(&mut self) {
        let node = self.node();
        {
            let mut worker = lock(&node.worker);
            worker.engine.close(self.reader);
            worker.pump();
        }
        node.readers.fetch_sub(1, Ordering::AcqRel);
        node.door.leave(self.id);
    }
}

// ---- What `fast.rs` has

enum Writer {
    Ring(ring::Writer<Landed>),
    Fanout(FanoutWriter),
    Engines(EnginesWriter),
}

pub(super) struct Log {
    writer: Writer,
    /// The group that landed last, until it is whole, with its arrival.
    open: Option<(u64, usize)>,
}

pub(super) enum Reader {
    Ring(ring::Reader<Landed>),
    Fanout(FanoutReader),
    Engines(EnginesReader),
}

impl Log {
    /// `source` is the worker that the track's groups come to.
    pub(super) fn new(info: &Info, pool: &cache::Pool, source: usize) -> Self {
        let maker = Maker {
            info: info.clone(),
            account: cache::Track::routed(pool.clone()),
        };
        let writer = match design() {
            Design::MoqNet => unreachable!("it has no log"),
            Design::MoqRing => Writer::Ring(ring::Writer::new()),
            Design::Fanout => Writer::Fanout(FanoutWriter::new(maker, false)),
            Design::FanoutPerWorker => Writer::Fanout(FanoutWriter::new(maker, true)),
            Design::Engines => Writer::Engines(EnginesWriter::new(maker, source)),
        };
        Self { writer, open: None }
    }

    pub(super) fn is_read(&self) -> bool {
        match &self.writer {
            Writer::Ring(it) => it.is_read(),
            Writer::Fanout(it) => Arc::strong_count(&it.shared) > 1,
            Writer::Engines(it) => Arc::strong_count(&it.shared) > 1,
        }
    }

    pub(super) fn reader(&self) -> Reader {
        match &self.writer {
            Writer::Ring(it) => Reader::Ring(it.reader()),
            Writer::Fanout(it) => Reader::Fanout(it.reader()),
            Writer::Engines(it) => Reader::Engines(it.reader()),
        }
    }

    /// A group lands. False if the log has to close.
    pub(super) fn land(&mut self, group: &group::Handle, arrivals: usize) -> bool {
        if let Writer::Ring(it) = &mut self.writer {
            it.push(Landed::Group {
                group: group.clone(),
                arrivals,
            });
            return true;
        }
        self.open.replace((group.start, arrivals)).is_none()
    }

    /// The group is whole. False if the log has to close.
    pub(super) fn finish(&mut self, group: &group::Handle) -> bool {
        let Some((start, arrivals)) = self.open else {
            return true;
        };
        if start != group.start {
            return true;
        }
        self.open = None;
        match &mut self.writer {
            Writer::Ring(_) => true,
            Writer::Fanout(it) => encode_group(it.seq, group, arrivals)
                .map(|bytes| it.publish(bytes))
                .is_some(),
            Writer::Engines(it) => encode_group(it.seq, group, arrivals)
                .map(|bytes| it.publish(bytes))
                .is_some(),
        }
    }

    /// Whether it still waits for this group.
    pub(super) fn awaits(&self, start: u64) -> bool {
        self.open.is_some_and(|it| it.0 == start)
    }

    pub(super) fn skip(&mut self, groups: std::ops::Range<u64>) {
        match &mut self.writer {
            Writer::Ring(it) => it.push(Landed::Skipped(groups)),
            Writer::Fanout(it) => it.publish(encode_skipped(it.seq, &groups)),
            Writer::Engines(it) => it.publish(encode_skipped(it.seq, &groups)),
        }
    }
}

impl Reader {
    pub(super) fn relay(&self) {
        match self {
            Reader::Ring(it) => it.relay(),
            Reader::Fanout(it) => it.relay(),
            Reader::Engines(it) => it.node().relay(),
        }
    }

    pub(super) fn poll(&mut self, waiter: &Waiter) -> Next<Landed> {
        match self {
            Reader::Ring(it) => it.poll(waiter),
            Reader::Fanout(it) => it.poll(waiter),
            Reader::Engines(it) => it.poll(waiter),
        }
    }
}
