//! Two translated endpoints over a network that loses, repeats and reorders packets. No proof about one of them says that they go
//! on together: that each byte arrives, once and in order, and that nobody sleeps for good.
//!
//! A task sleeps until its endpoint says to call it again. The one that sends also goes on after what arrives, an ACK, a loss and a
//! timeout, as those calls come from it. A run fails once nothing is on its way and nobody is awake, but some
//! task isn't done.

use std::collections::{BTreeMap, BTreeSet};

use kuic_streams::{Config, End, Endpoint, Packet, VarInt, Wake};

/// Numbers that a seed picks.
struct Random(u64);

impl Random {
    fn below(&mut self, most: u64) -> u64 {
        // SplitMix64.
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut it = self.0;
        it = (it ^ (it >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        it = (it ^ (it >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        (it ^ (it >> 31)) % most
    }

    fn one_in(&mut self, many: u64) -> bool {
        self.below(many) == 0
    }
}

fn varint(number: u64) -> VarInt {
    VarInt::new(number).expect("it is below 2^62")
}

/// The byte at `offset` of a stream that a `side` writes.
fn byte(side: usize, id: u64, offset: usize) -> u8 {
    (side as u64 * 101 + id * 7 + offset as u64 % 251) as u8
}

/// What an application waits for.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Task {
    Open(bool),
    Accept(bool),
    Write(u64),
    Read(u64),
    /// The peer has to have all of it.
    End(u64),
    Transmit,
}

struct Side {
    side: usize,
    it: Endpoint,
    awake: BTreeSet<Task>,
    /// How many streams of each kind are left to open.
    left: [u64; 2],
    /// How many bytes each stream gets, and how many it got.
    writers: BTreeMap<u64, (usize, usize)>,
    /// What came on each stream, and whether it ended.
    readers: BTreeMap<u64, (usize, bool)>,
    /// The streams whose end the peer has.
    ended: BTreeSet<u64>,
    /// The packets that it didn't hear of yet, and whether each got lost.
    open: Vec<(u64, bool)>,
}

impl Side {
    fn new(side: usize, config: Config, peer: Config, left: [u64; 2]) -> Side {
        let mut it = Endpoint::new(config).expect("the limits are fine");
        it.start(peer);
        let all = [
            Task::Open(false),
            Task::Open(true),
            Task::Accept(false),
            Task::Accept(true),
            Task::Transmit,
        ];
        Side {
            side,
            it,
            awake: all.into(),
            left,
            writers: BTreeMap::new(),
            readers: BTreeMap::new(),
            ended: BTreeSet::new(),
            open: vec![],
        }
    }

    fn add_writer(&mut self, id: u64, random: &mut Random) {
        let most = [1, 100, 3000][random.below(3) as usize];
        self.writers.insert(id, (random.below(most) as usize, 0));
        self.awake.insert(Task::Write(id));
    }

    fn wakes(&mut self) {
        while let Some(wake) = self.it.next_wake() {
            self.awake.insert(match wake {
                Wake::Read(id) => Task::Read(id),
                Wake::Write(id) => Task::Write(id),
                Wake::End(id) => Task::End(id),
                Wake::Accept(uni) => Task::Accept(uni),
                Wake::Open(uni) => Task::Open(uni),
                Wake::Transmit => Task::Transmit,
                Wake::Acked(_) | Wake::Datagram | Wake::Ended | Wake::Closed => continue,
            });
        }
    }

    /// Has an application's task go on until it waits.
    fn run(&mut self, task: Task, random: &mut Random) {
        match task {
            Task::Open(uni) => {
                while self.left[usize::from(uni)] > 0 {
                    let Some(id) = self
                        .it
                        .open(uni, None, random.below(3) as i64)
                        .ok()
                        .expect("nothing ended")
                    else {
                        return;
                    };
                    self.left[usize::from(uni)] -= 1;
                    self.add_writer(id.get(), random);
                    if !uni {
                        self.readers.insert(id.get(), (0, false));
                        self.awake.insert(Task::Read(id.get()));
                    }
                }
            }
            Task::Accept(uni) => {
                while let Some(id) = self.it.accept(uni).ok().expect("nothing ended") {
                    self.readers.insert(id.get(), (0, false));
                    self.awake.insert(Task::Read(id.get()));
                    if !uni {
                        self.add_writer(id.get(), random);
                    }
                }
            }
            Task::Write(id) => {
                let (size, mut at) = self.writers[&id];
                while at < size {
                    let end = size.min(at + 1 + random.below(900) as usize);
                    let bytes: Vec<u8> = (at..end).map(|it| byte(self.side, id, it)).collect();
                    let Some(count) = self.it.write(varint(id), &bytes).ok().expect("it is open")
                    else {
                        return;
                    };
                    assert!(count > 0);
                    at += count;
                    self.writers.insert(id, (size, at));
                }
                assert!(self.it.finish(varint(id)).is_ok());
                self.awake.insert(Task::End(id));
            }
            Task::Read(id) => {
                let (mut at, is_done) = self.readers[&id];
                if is_done {
                    return;
                }
                loop {
                    let Some(lease) = self
                        .it
                        .lease(varint(id), 1)
                        .ok()
                        .expect("the peer finishes it")
                    else {
                        return;
                    };
                    let count = 1 + random.below(lease.len.max(1) as u64) as usize;
                    let count = count.min(lease.len);
                    let bytes = self.it.leased(varint(id));
                    assert_eq!(bytes.len(), lease.len);
                    for (index, it) in bytes[..count].iter().enumerate() {
                        assert_eq!(
                            *it,
                            byte(1 - self.side, id, at + index),
                            "{id} at {}",
                            at + index
                        );
                    }
                    let is_done = lease.fin && count == lease.len;
                    self.it.give_back(varint(id), count, None);
                    at += count;
                    self.readers.insert(id, (at, is_done));
                    if is_done {
                        return;
                    }
                }
            }
            Task::End(id) => {
                if self.ended.contains(&id) {
                    return;
                }
                if let Some(end) = self.it.ended(varint(id)).ok().expect("it is known") {
                    assert!(matches!(end, End::Finished));
                    let progress = self.it.progress(varint(id));
                    assert_eq!(progress.acked as usize, self.writers[&id].0);
                    self.it.release(varint(id));
                    self.ended.insert(id);
                }
            }
            Task::Transmit => {}
        }
    }

    fn is_done(&self) -> bool {
        self.left == [0, 0]
            && self.writers.keys().all(|id| self.ended.contains(id))
            && self.readers.values().all(|(_, is_done)| *is_done)
    }
}

struct Network {
    /// What is on its way to each side.
    to: [Vec<Packet>; 2],
    /// One in so many is lost, or arrives twice.
    trouble: u64,
}

fn config(is_server: bool, random: &mut Random) -> Config {
    let streams = 1 + random.below(4);
    let window = [40, 700, 1 << 18][random.below(3) as usize];
    Config {
        is_server,
        max_bi: varint(streams),
        max_uni: varint(streams),
        // As much as all of its streams may send, so that none is evicted for one that stopped reading.
        receive_window: varint(64 * window),
        stream_receive_window: varint(window),
        first_bi_window: varint(window),
        send_window: [50, 2000, 1 << 20][random.below(3) as usize],
        receive_rate: if random.one_in(4) { Some(20_000) } else { None },
        send_fairness: random.one_in(2),
        resets_at: true,
        datagram_receive_buffer: None,
        datagram_send_buffer: 0,
        packet_size: 1200,
    }
}

/// Runs a pair until all is done, or for `most` steps. Says how many bytes were read, or `None` if it isn't done.
fn run(seed: u64, most: u64) -> Option<usize> {
    let random = &mut Random(seed);
    let configs = [config(false, random), config(true, random)];
    let mut sides = [0, 1].map(|side| {
        let left = [random.below(6), random.below(12)];
        Side::new(side, configs[side], configs[1 - side], left)
    });
    let mut network = Network {
        to: [vec![], vec![]],
        trouble: 2 + random.below(20),
    };
    let mut now = 0;
    for _ in 0..most {
        let side = random.below(2) as usize;
        let this = &mut sides[side];
        now += random.below(100_000);
        match random.below(4) {
            0 => {
                let tasks: Vec<Task> = this
                    .awake
                    .iter()
                    .copied()
                    .filter(|it| *it != Task::Transmit)
                    .collect();
                if !tasks.is_empty() {
                    let task = tasks[random.below(tasks.len() as u64) as usize];
                    this.awake.remove(&task);
                    this.run(task, random);
                }
            }
            1 => {
                if this.awake.contains(&Task::Transmit) {
                    let size = 40 + random.below(1200) as usize;
                    match this.it.transmit(size, now) {
                        Some(packet) => {
                            assert!(packet.bytes.len() <= size + 3);
                            let is_lost = random.one_in(network.trouble);
                            this.open.push((packet.number, is_lost));
                            if !is_lost {
                                if random.one_in(network.trouble) {
                                    let bytes = packet.bytes.clone();
                                    network.to[1 - side].push(Packet {
                                        number: packet.number,
                                        bytes,
                                    });
                                }
                                network.to[1 - side].push(packet);
                            }
                        }
                        None => {
                            this.awake.remove(&Task::Transmit);
                        }
                    }
                }
            }
            2 => {
                let way = &mut network.to[side];
                if !way.is_empty() {
                    let packet = way.swap_remove(random.below(way.len() as u64) as usize);
                    assert!(this.it.receive(&packet.bytes, now).is_ok());
                    this.awake.insert(Task::Transmit);
                }
            }
            _ => {
                // It hears of a packet that arrived. Now and then it takes one for lost that wasn't.
                if !this.open.is_empty() {
                    let (number, is_lost) = this
                        .open
                        .swap_remove(random.below(this.open.len() as u64) as usize);
                    let is_on_its_way = network.to[1 - side].iter().any(|it| it.number == number);
                    if is_lost || random.one_in(network.trouble) {
                        this.it.lost(number);
                    } else if is_on_its_way {
                        this.open.push((number, is_lost));
                    } else {
                        this.it.acked(number);
                        this.it.end_acks();
                    }
                    this.awake.insert(Task::Transmit);
                }
            }
        }
        let stats = this.it.stats();
        if [stats.grant_deadline, stats.rate_deadline]
            .iter()
            .flatten()
            .any(|it| *it <= now)
        {
            this.it.handle_timeout(now);
            this.awake.insert(Task::Transmit);
        }
        this.wakes();
        if sides.iter().all(Side::is_done) {
            return Some(
                sides
                    .iter()
                    .flat_map(|it| it.readers.values())
                    .map(|it| it.0)
                    .sum(),
            );
        }
        if sides
            .iter()
            .all(|it| it.awake.is_empty() && it.open.is_empty())
            && network.to.iter().all(Vec::is_empty)
        {
            let stats = sides.iter().map(|it| it.it.stats());
            match stats
                .flat_map(|it| [it.grant_deadline, it.rate_deadline])
                .flatten()
                .min()
            {
                Some(at) => now = now.max(at),
                None => {
                    for it in &sides {
                        eprintln!(
                            "{} {:?} {:?} {:?} {:?}",
                            it.side, it.left, it.writers, it.readers, it.ended
                        );
                    }
                    panic!("seed {seed}: everyone sleeps");
                }
            }
        }
    }
    None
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
    let sum: usize = seeds
        .map(|seed| run(seed, 5_000_000).unwrap_or_else(|| panic!("seed {seed} goes on for long")))
        .sum();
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

/// Each part of an endpoint is full of something when it goes away, for a sanitizer to see what stays.
#[test]
fn endpoints_that_stop_midway_free_all() {
    for seed in 0..5 * PAIRS {
        run(seed, 10 + seed % 400);
    }
}
