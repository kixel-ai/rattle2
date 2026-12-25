//! Two translated endpoints over a network that loses, repeats and reorders packets, in both engines of `sim`. No proof about one
//! of them says that they go on together: that each byte arrives, once and in order, and that nobody sleeps for good.
//!
//! A task sleeps until its endpoint says to call it again. The one that sends also goes on after what arrives, an ACK, a loss and a
//! timeout, as those calls come from it. A packet counts as lost if no ACK of it came for some time, so one can arrive after all.
//! ACKs are packets too, and get lost. At most so many packets wait for an ACK, as with a congestion window.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use kuic_streams::{Config, End, Endpoint, VarInt, Wake};
use sim::{
    Budget, Env, Faults, Input, Node, Order, Random, Refused, Schedule, Seeded, Sent, World,
};

const IN_ORDER: &str = "every byte arrives once and in order";
const WHOLE: &str = "a stream ends after all of it";
const CREDIT: &str = "a writer that waits for credit gets some";
const NO_SLEEP: &str = "nobody sleeps with work left";

/// What breaks, as if the one who calls the endpoint had this bug.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Bug {
    None,
    /// Doesn't send the credit that a reader gave back.
    LostCredit,
    /// Never notices that a packet is lost.
    NoTimer,
}

/// What one side tells its peer that it takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct Limits {
    streams: u64,
    window: u64,
    send_window: u64,
    receive_rate: Option<u64>,
    is_fair: bool,
}

/// How many bytes each stream gets.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Sizes {
    All(usize),
    Random(u64),
}

/// All that makes a side.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct Setup {
    side: usize,
    limits: [Limits; 2],
    /// How many streams that go both ways, and one way, each side opens.
    opens: [[u64; 2]; 2],
    sizes: Sizes,
    /// How many packets wait for an ACK at most, and for how long in nanoseconds.
    packets: usize,
    patience: u64,
    bug: Bug,
}

fn varint(number: u64) -> VarInt {
    VarInt::new(number).expect("it is below 2^62")
}

/// The byte at `offset` of a stream that a `side` writes.
fn byte(side: usize, id: u64, offset: usize) -> u8 {
    (side as u64 * 101 + id * 7 + offset as u64 % 251) as u8
}

impl Setup {
    /// How many bytes a side writes to a stream.
    fn size(&self, side: usize, id: u64) -> usize {
        match self.sizes {
            Sizes::All(size) => size,
            Sizes::Random(seed) => {
                let mut random = Random::new(seed ^ ((id << 1 | side as u64) << 32));
                let most = [1, 100, 3000][random.below(3) as usize];
                random.below(most) as usize
            }
        }
    }

    fn config(&self, side: usize) -> Config {
        let it = self.limits[side];
        Config {
            is_server: side == 1,
            max_bi: varint(it.streams),
            max_uni: varint(it.streams),
            // As much as all of its streams may send, so that none is evicted for one that stopped reading.
            receive_window: varint(2 * it.streams.max(32) * it.window),
            stream_receive_window: varint(it.window),
            first_bi_window: varint(it.window),
            send_window: it.send_window,
            receive_rate: it.receive_rate,
            send_fairness: it.is_fair,
            resets_at: true,
            datagram_receive_buffer: None,
            datagram_send_buffer: 0,
            packet_size: 1200,
        }
    }
}

/// What an application waits for, or the one that sends.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
enum Task {
    Open(bool),
    Accept(bool),
    Write(u64),
    Read(u64),
    /// The peer has to have all of it.
    End(u64),
    Transmit,
}

/// A task goes on, with at most so many bytes. A stream is opened with that priority.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct Act(Task, usize);

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Packet {
    Data { number: u64, bytes: Arc<[u8]> },
    Ack(u64),
}

impl sim::Packet for Packet {
    fn size(&self) -> usize {
        match self {
            Packet::Data { bytes, .. } => bytes.len(),
            Packet::Ack(_) => 40,
        }
    }
}

/// What others may know of a side.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct Seen {
    written: usize,
    read: usize,
    is_blocked: bool,
    /// Whether a packet counted as lost.
    has_lost: bool,
}

struct Side {
    setup: Setup,
    it: Endpoint,
    awake: BTreeSet<Task>,
    /// How many streams of each kind are left to open.
    left: [u64; 2],
    /// How many are left to accept.
    comes: [u64; 2],
    /// How many bytes each stream has got that isn't finished.
    writers: BTreeMap<u64, usize>,
    /// Those that wait for credit.
    blocked: BTreeSet<u64>,
    /// Those of which the peer doesn't have all yet, though all is written.
    ending: BTreeSet<u64>,
    /// How many bytes came on each stream that didn't end.
    readers: BTreeMap<u64, usize>,
    /// The packets that it didn't hear of yet, and when each was sent.
    open: BTreeMap<u64, u64>,
    /// The number of the next packet.
    next: u64,
    out: Vec<Sent<Packet>>,
    seen: Seen,
    broken: Option<&'static str>,
}

impl Side {
    fn new(setup: Setup) -> Side {
        let mut it = Endpoint::new(setup.config(setup.side)).expect("the limits are fine");
        it.start(setup.config(1 - setup.side));
        let mut side = Side {
            setup,
            it,
            awake: BTreeSet::from([
                Task::Accept(false),
                Task::Accept(true),
                Task::Open(false),
                Task::Open(true),
                Task::Transmit,
            ]),
            left: setup.opens[setup.side],
            comes: setup.opens[1 - setup.side],
            writers: BTreeMap::new(),
            blocked: BTreeSet::new(),
            ending: BTreeSet::new(),
            readers: BTreeMap::new(),
            open: BTreeMap::new(),
            next: 0,
            out: Vec::new(),
            seen: Seen {
                written: 0,
                read: 0,
                is_blocked: false,
                has_lost: false,
            },
            broken: None,
        };
        side.wake(Bug::None);
        side
    }

    fn wake(&mut self, bug: Bug) {
        while let Some(wake) = self.it.next_wake() {
            self.awake.insert(match wake {
                Wake::Read(id) => Task::Read(id),
                Wake::Write(id) => Task::Write(id),
                Wake::End(id) => Task::End(id),
                Wake::Accept(uni) => Task::Accept(uni),
                Wake::Open(uni) => Task::Open(uni),
                Wake::Transmit if bug == Bug::LostCredit => continue,
                Wake::Transmit => Task::Transmit,
                Wake::Acked(_) | Wake::Datagram | Wake::Ended | Wake::Closed => continue,
            });
        }
    }

    fn size(&self, id: u64) -> usize {
        self.setup.size(self.setup.side, id)
    }

    /// Whether a task that is awake has something to do.
    fn can(&self, task: Task) -> bool {
        match task {
            Task::Open(uni) => self.left[usize::from(uni)] > 0,
            Task::Accept(uni) => self.comes[usize::from(uni)] > 0,
            Task::Write(id) => self.writers.contains_key(&id),
            Task::Read(id) => self.readers.contains_key(&id),
            Task::End(id) => self.ending.contains(&id),
            Task::Transmit => self.open.len() < self.setup.packets,
        }
    }

    fn writes(&mut self, id: u64) {
        self.writers.insert(id, 0);
        self.awake.insert(Task::Write(id));
    }

    fn reads(&mut self, id: u64) {
        self.readers.insert(id, 0);
        self.awake.insert(Task::Read(id));
    }

    /// Makes one call for a task, and says whether it goes on at once. Otherwise its endpoint wakes it, or it is done.
    fn run(&mut self, Act(task, most): Act, now: u64) -> bool {
        match task {
            Task::Open(uni) => {
                let opened = self.it.open(uni, None, most as i64);
                let Some(id) = opened.ok().expect("nothing ended") else {
                    return false;
                };
                self.left[usize::from(uni)] -= 1;
                self.writes(id.get());
                if !uni {
                    self.reads(id.get());
                }
                true
            }
            Task::Accept(uni) => {
                let accepted = self.it.accept(uni);
                let Some(id) = accepted.ok().expect("nothing ended") else {
                    return false;
                };
                self.comes[usize::from(uni)] -= 1;
                self.reads(id.get());
                if !uni {
                    self.writes(id.get());
                }
                true
            }
            Task::Write(id) => {
                let (size, at) = (self.size(id), self.writers[&id]);
                self.blocked.remove(&id);
                if at < size {
                    let end = size.min(at.saturating_add(most));
                    let bytes: Vec<u8> =
                        (at..end).map(|it| byte(self.setup.side, id, it)).collect();
                    let written = self.it.write(varint(id), &bytes);
                    let Some(count) = written.ok().expect("it is open") else {
                        self.blocked.insert(id);
                        return false;
                    };
                    assert!(count > 0);
                    self.writers.insert(id, at + count);
                    self.seen.written += count;
                    return true;
                }
                assert!(self.it.finish(varint(id)).is_ok());
                self.writers.remove(&id);
                self.ending.insert(id);
                self.awake.insert(Task::End(id));
                false
            }
            Task::Read(id) => {
                let lease = self.it.lease(varint(id), 1);
                let Some(lease) = lease.ok().expect("the peer finishes it") else {
                    return false;
                };
                let (count, at) = (most.min(lease.len), self.readers[&id]);
                let bytes = self.it.leased(varint(id));
                assert_eq!(bytes.len(), lease.len);
                let peer = 1 - self.setup.side;
                let sent = (at..).map(|it| byte(peer, id, it));
                if !bytes.iter().copied().zip(sent).all(|(a, b)| a == b) {
                    self.broken = Some(IN_ORDER);
                }
                self.it.give_back(varint(id), count, None);
                self.readers.insert(id, at + count);
                self.seen.read += count;
                if lease.fin && count == lease.len {
                    if at + count != self.setup.size(peer, id) {
                        self.broken = Some(WHOLE);
                    }
                    self.readers.remove(&id);
                    return false;
                }
                true
            }
            Task::End(id) => {
                let ended = self.it.ended(varint(id));
                if let Some(end) = ended.ok().expect("it is known") {
                    assert!(matches!(end, End::Finished));
                    let progress = self.it.progress(varint(id));
                    assert_eq!(progress.acked as usize, self.size(id));
                    self.it.release(varint(id));
                    self.ending.remove(&id);
                }
                false
            }
            Task::Transmit => {
                let Some(packet) = self.it.transmit(most, now) else {
                    return false;
                };
                // The three bytes of a header come before the frames.
                assert!(packet.bytes.len() <= most + 3);
                self.next = packet.number + 1;
                self.open.insert(packet.number, now);
                self.out.push(Sent {
                    to: 1 - self.setup.side,
                    packet: Packet::Data {
                        number: packet.number,
                        bytes: packet.bytes.into(),
                    },
                });
                true
            }
        }
    }
}

impl Node for Side {
    type Action = Act;
    type Packet = Packet;
    type Seen = Seen;

    /// Each takes all that it can at once.
    fn actions(&self, out: &mut Vec<Act>) {
        let can = self.awake.iter().filter(|it| self.can(**it));
        out.extend(can.map(|it| match it {
            Task::Open(_) => Act(*it, 0),
            Task::Transmit => Act(*it, 1200),
            _ => Act(*it, usize::MAX),
        }));
    }

    fn sample(&self, random: &mut Random) -> Option<Act> {
        // The one that sends has as many turns as all others.
        let tasks: Vec<Task> = match random.one_in(2) {
            true => vec![Task::Transmit],
            false => self.awake.iter().copied().collect(),
        };
        let task = *random.pick(&tasks)?;
        let most = match task {
            Task::Open(_) => random.below(3),
            Task::Transmit => 40 + random.below(1200),
            _ => 1 + random.below(900),
        };
        Some(Act(task, most as usize))
    }

    fn step(&mut self, input: Input<Act, Packet>, env: &Env) -> Result<(), Refused> {
        let mut bug = Bug::None;
        match input {
            Input::Act(act) => {
                if !self.can(act.0) || !self.awake.remove(&act.0) {
                    return Err(Refused);
                }
                if self.run(act, env.now) {
                    self.awake.insert(act.0);
                }
                if matches!(act.0, Task::Read(_)) {
                    bug = self.setup.bug;
                }
            }
            Input::Packet {
                from,
                packet: Packet::Data { number, bytes },
            } => {
                assert!(self.it.receive(&bytes, env.now).is_ok());
                self.awake.insert(Task::Transmit);
                self.out.push(Sent {
                    to: from,
                    packet: Packet::Ack(number),
                });
            }
            Input::Packet {
                packet: Packet::Ack(number),
                ..
            } => {
                // It may have counted as lost already.
                self.open.remove(&number).ok_or(Refused)?;
                self.it.acked(number);
                self.it.end_acks();
                self.awake.insert(Task::Transmit);
            }
            Input::Timer => {
                let patience = self.setup.patience;
                let is_late = |at: &u64| at + patience <= env.now;
                let late = self.open.iter().filter(|(_, at)| is_late(at));
                let late: Vec<u64> = late.map(|(number, _)| *number).collect();
                for number in late {
                    self.open.remove(&number);
                    self.it.lost(number);
                    self.seen.has_lost = true;
                }
                self.it.handle_timeout(env.now);
                self.awake.insert(Task::Transmit);
            }
            Input::Memory | Input::Drain | Input::Connected(_) | Input::Disconnected(_) => {
                return Err(Refused);
            }
        }
        self.wake(bug);
        self.seen.is_blocked = !self.blocked.is_empty();
        Ok(())
    }

    fn poll_out(&mut self) -> Option<Sent<Packet>> {
        // It sends at most one in each step.
        self.out.pop()
    }

    fn next_deadline(&self) -> Option<u64> {
        let stats = self.it.stats();
        // Later packets were sent later.
        let lost = match self.setup.bug {
            Bug::NoTimer => None,
            _ => (self.open.values().next()).map(|at| at + self.setup.patience),
        };
        let all = [stats.grant_deadline, stats.rate_deadline, lost];
        all.into_iter().flatten().min()
    }

    fn seen(&self) -> Seen {
        self.seen
    }

    fn invariant(&self) -> Result<(), &'static str> {
        self.broken.map_or(Ok(()), Err)
    }

    fn together(all: &[Seen]) -> Result<(), &'static str> {
        let is_whole = (all.iter().zip(all.iter().rev())).all(|(a, b)| a.read <= b.written);
        is_whole.then_some(()).ok_or(IN_ORDER)
    }

    fn quiet(&self) -> Result<(), &'static str> {
        let is_done = self.left == [0, 0]
            && self.comes == [0, 0]
            && self.writers.is_empty()
            && self.ending.is_empty()
            && self.readers.is_empty();
        match is_done {
            true => Ok(()),
            false if !self.blocked.is_empty() => Err(CREDIT),
            false => Err(NO_SLEEP),
        }
    }
}

/// As the network likes, for ever.
const BAD: Faults = Faults {
    drops: Budget::Unlimited,
    duplicates: Budget::Unlimited,
    early: Budget::Unlimited,
    ..Faults::NONE
};

const SCHEDULE: Schedule = Schedule {
    steps: 200_000,
    settle: 5_000_000,
    trouble: 0,
    rare: 1000,
    tick: 400_000,
    shrinks: 1000,
};

fn setup(seed: u64) -> [Setup; 2] {
    let random = &mut Random::new(seed);
    let limits = [0, 1].map(|_| Limits {
        streams: 1 + random.below(4),
        window: [40, 700, 1 << 18][random.below(3) as usize],
        send_window: [50, 2000, 1 << 20][random.below(3) as usize],
        receive_rate: random.one_in(4).then_some(20_000),
        is_fair: random.one_in(2),
    });
    let opens = [0, 1].map(|_| [random.below(6), random.below(12)]);
    let packets = [2, 16, 256][random.below(3) as usize];
    let patience = [1, 10, 100][random.below(3) as usize] * 1_000_000;
    [0, 1].map(|side| Setup {
        side,
        limits,
        opens,
        sizes: Sizes::Random(seed),
        packets,
        patience,
        bug: Bug::None,
    })
}

fn pair(setups: [Setup; 2]) -> World<Side> {
    World::new(setups.map(Side::new).into(), Order::Any, BAD)
}

/// Up to half of all packets get lost, and up to half come twice.
fn seeded(seed: u64) -> Seeded<impl Fn(u64) -> World<Side>> {
    let trouble = 2 + Random::new(!seed).below(20);
    let schedule = Schedule {
        trouble,
        ..SCHEDULE
    };
    Seeded::new(schedule, |seed| pair(setup(seed)))
}

/// Runs a pair until all is done, and says how many bytes were read.
fn run(seed: u64) -> usize {
    let world = seeded(seed).run(seed).unwrap_or_else(|it| panic!("{it}"));
    world.nodes().iter().map(|it| it.seen.read).sum()
}

/// How many pairs each test runs. Debug builds and Miri take long for each.
const PAIRS: u64 = if cfg!(miri) {
    1
} else if cfg!(debug_assertions) {
    100
} else {
    1000
};

fn all_bytes_arrive(part: u64) {
    let seeds = part * PAIRS..(part + 1) * PAIRS;
    let sum: usize = seeds.map(run).sum();
    assert!(
        sum > 1000 * PAIRS as usize || cfg!(miri),
        "only {sum} bytes"
    );
}

/// In four parts, which run at the same time.
macro_rules! once_and_in_order {
    ($($name:ident $part:literal)*) => {$(
        #[test]
        fn $name() {
            all_bytes_arrive($part);
        }
    )*};
}

once_and_in_order! { all_bytes_arrive_0 0 all_bytes_arrive_1 1 all_bytes_arrive_2 2 all_bytes_arrive_3 3 }

/// Hundreds of streams at once, with as many packets under way as a fast path has.
#[test]
fn hundreds_of_streams_go_on_together() {
    let limits = Limits {
        streams: 300,
        window: 700,
        send_window: 1 << 20,
        receive_rate: None,
        is_fair: true,
    };
    let make = |seed| {
        pair([0, 1].map(|side| Setup {
            side,
            limits: [limits; 2],
            opens: [[200, 100]; 2],
            sizes: Sizes::Random(seed),
            packets: 256,
            patience: 10_000_000,
            bug: Bug::None,
        }))
    };
    let schedule = Schedule {
        trouble: 20,
        ..SCHEDULE
    };
    for seed in 0..PAIRS.div_ceil(100) {
        let run = Seeded::new(schedule, make).run(seed);
        let world = run.unwrap_or_else(|it| panic!("{it}"));
        assert!(world.nodes().iter().all(|it| it.seen.read > 100_000));
    }
}

/// Each part of an endpoint is full of something when it goes away, for a sanitizer to see what stays.
#[test]
fn endpoints_that_stop_midway_free_all() {
    for seed in 0..5 * PAIRS {
        seeded(seed).midway(seed, 10 + seed as usize % 400);
    }
}

/// A window of a byte, and one stream each way it can go.
fn tight(bug: Bug, opens: [[u64; 2]; 2], bytes: usize) -> [Setup; 2] {
    let limits = Limits {
        streams: 1,
        window: 1,
        send_window: 100,
        receive_rate: None,
        is_fair: true,
    };
    [0, 1].map(|side| Setup {
        side,
        limits: [limits; 2],
        opens,
        sizes: Sizes::All(bytes),
        packets: 2,
        patience: 1_000_000,
        bug,
    })
}

/// The seeded engine sees the bugs too, and says what it takes in a few steps.
#[test]
fn seeds_see_a_lost_wake() {
    for (bug, rule, steps) in [(Bug::LostCredit, CREDIT, 20), (Bug::NoTimer, NO_SLEEP, 20)] {
        let make = |_| pair(tight(bug, [[0, 1], [0, 0]], 3));
        let schedule = Schedule {
            trouble: 5,
            ..SCHEDULE
        };
        let mut found = (0..50).filter_map(|seed| Seeded::new(schedule, make).run(seed).err());
        let failure = found.find(|it| it.rule == rule).expect("a seed finds it");
        assert!(failure.trace.len() <= steps, "{failure}");
    }
}

/// Every schedule of a few bytes, in `klaw`. Endpoints can't be cloned or compared, so a state has what they were told, and two are the
/// same if their endpoints answer the same to all that [`Setup::key`] asks.
///
/// Only in release builds, as it takes much longer in debug.
#[cfg(all(target_pointer_width = "64", not(debug_assertions), not(miri)))]
mod exhaustive {
    use super::*;
    use klaw::{Error, Property, Stats};
    use sim::{Recipe, Replayed, Told, check_keys};
    use std::fmt::Write;

    impl Recipe for Setup {
        type Node = Side;
        type Key = String;

        fn make(&self) -> Side {
            Side::new(*self)
        }

        /// What it answers to all that it can be asked: what it sends now, after each loss and each ACK, and after its application
        /// did all that it can.
        fn key(&self, told: &[Told<Setup>]) -> String {
            let now = told.last().map_or(0, |(_, env)| env.now);
            let mut key = String::new();
            let mut side = self.again(told);
            side.describe(&mut key);
            let open: Vec<u64> = side.open.keys().copied().collect();
            side.drain(now, &mut key);
            for lost in 0..1 << open.len() {
                let mut side = self.again(told);
                for (index, number) in open.iter().enumerate() {
                    if lost >> index & 1 == 1 {
                        side.it.lost(*number);
                    } else {
                        side.it.acked(*number);
                        side.it.end_acks();
                    }
                }
                side.drain(now, &mut key);
            }
            let mut side = self.again(told);
            side.awake = side.all();
            side.drain(now, &mut key);
            key
        }
    }

    impl Side {
        /// Every task that has something to do, awake or not.
        fn all(&self) -> BTreeSet<Task> {
            let both = [false, true].into_iter();
            let mut all: BTreeSet<Task> = both
                .flat_map(|it| [Task::Open(it), Task::Accept(it)])
                .chain(self.writers.keys().map(|it| Task::Write(*it)))
                .chain(self.readers.keys().map(|it| Task::Read(*it)))
                .chain(self.ending.iter().map(|it| Task::End(*it)))
                .collect();
            all.retain(|it| self.can(*it));
            all
        }

        fn describe(&self, key: &mut String) {
            let own = (&self.awake, self.left, self.comes, &self.writers);
            let more = (&self.blocked, &self.ending, &self.readers, &self.open);
            let stats = self.it.stats();
            let limits = (stats.available, stats.held, stats.evicted);
            let deadlines = (stats.grant_deadline, stats.rate_deadline);
            let seen = (self.next, self.seen, self.broken);
            write!(key, "{own:?} {more:?} {limits:?} {deadlines:?} {seen:?}").expect("room");
        }

        /// Has it send and do all that it can.
        fn drain(&mut self, now: u64, key: &mut String) {
            loop {
                while let Some(packet) = self.it.transmit(1200, now) {
                    write!(key, " {:?}", packet.bytes).expect("room");
                }
                self.wake(Bug::None);
                let mut tasks = self.awake.iter().copied();
                let Some(task) = tasks.find(|it| *it != Task::Transmit && self.can(*it)) else {
                    break;
                };
                self.awake.remove(&task);
                if self.run(Act(task, usize::MAX), now) {
                    self.awake.insert(task);
                }
                self.wake(Bug::None);
                self.describe(key);
            }
            self.describe(key);
        }
    }

    type Small = World<Replayed<Setup>>;

    fn world(setups: [Setup; 2], faults: Faults) -> Small {
        World::new(setups.map(Replayed::new).into(), Order::Any, faults)
    }

    const NONE: Faults = Faults::NONE;
    const ONE: Budget = Budget::Times(1);
    const LOSS: Faults = Faults { drops: ONE, ..NONE };

    /// A stream from the client to the server, and one each way.
    const ONE_WAY: [[u64; 2]; 2] = [[0, 1], [0, 0]];
    const BOTH_WAYS: [[u64; 2]; 2] = [[1, 0], [0, 0]];

    fn is_blocked(world: &Small) -> bool {
        world.nodes().iter().any(|it| it.seen().is_blocked)
    }

    fn live(world: Small) -> Result<Stats, Box<Error<Small>>> {
        let rest = Property::settles(NO_SLEEP, Small::is_settled);
        let credit = Property::leads_to(CREDIT, is_blocked, |it| !is_blocked(it));
        Ok(klaw::checker(world).live(&[rest, credit])?)
    }

    #[track_caller]
    fn holds(opens: [[u64; 2]; 2], bytes: usize, faults: Faults) {
        let stats = live(world(tight(Bug::None, opens, bytes), faults));
        let stats = stats.unwrap_or_else(|it| panic!("{it}"));
        println!("{stats:?}");
    }

    #[test]
    fn a_stream_arrives() {
        holds(ONE_WAY, 2, NONE);
    }

    #[test]
    fn a_stream_that_goes_both_ways_arrives() {
        holds(BOTH_WAYS, 0, NONE);
    }

    #[test]
    fn a_stream_arrives_though_a_packet_is_lost() {
        holds(ONE_WAY, 2, LOSS);
    }

    #[test]
    fn a_stream_arrives_though_packets_come_twice() {
        let faults = Faults {
            duplicates: ONE,
            ..LOSS
        };
        holds(ONE_WAY, 1, faults);
    }

    #[test]
    fn a_stream_arrives_though_a_packet_only_seems_lost() {
        holds(ONE_WAY, 1, Faults { early: ONE, ..NONE });
    }

    /// The runs above have in them what they are about, and the model keeps `klaw`'s own rules.
    #[test]
    fn writers_wait_and_packets_get_lost() {
        let checked = klaw::checker(world(tight(Bug::None, ONE_WAY, 2), LOSS))
            .audit()
            .cover("a writer waits for credit", |it, _| is_blocked(it))
            .cover("it waits while a packet is lost", |it, _| {
                is_blocked(it) && it.nodes().iter().any(|it| it.seen().has_lost)
            })
            .cover("all is done after a loss", |it, quiet| {
                quiet && it.nodes()[0].seen().has_lost
            })
            .check();
        checked.unwrap_or_else(|it| panic!("{it}"));
    }

    #[test]
    fn a_lost_wake_is_found() {
        let found = live(world(tight(Bug::LostCredit, ONE_WAY, 3), NONE));
        let error = found.expect_err("the credit stays there");
        assert_eq!(error.rule(), Some(CREDIT), "{error}");
        let found = live(world(tight(Bug::NoTimer, ONE_WAY, 1), LOSS));
        let error = found.expect_err("nobody sends it again");
        assert_eq!(error.rule(), Some(NO_SLEEP), "{error}");
    }

    #[test]
    fn endpoints_that_answer_the_same_go_on_alike() {
        let faults = Faults {
            duplicates: ONE,
            ..LOSS
        };
        for (opens, bytes) in [(ONE_WAY, 2), (BOTH_WAYS, 1)] {
            let world = world(tight(Bug::None, opens, bytes), faults);
            let pairs = check_keys(world, 4000).unwrap_or_else(|it| panic!("{it}"));
            println!("{pairs} other ways to a state");
            assert!(pairs > 1000, "only {pairs}");
        }
    }
}
