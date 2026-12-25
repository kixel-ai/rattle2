//! What `moq-net` and we ask a peer for when the same readers come, change and leave: a scripted publisher at the other end of each,
//! which are told the same.

#[path = "../../../../generated/moq_session/tests/follow/publisher.rs"]
mod publisher;

use super::port::{Endpoint, Event, Reader, Step, Stream, Track};
use moq_net::track::{self, Order, Start, Subscription};
use moq_net::transport::poll::{RecvStream as _, SendOptions, SendStream as _, Session as _};
use moq_net::transport::{memory, poll};
use moq_net::{Client, Version, broadcast};
use moq_session::{Since, Wish};
use publisher::{Anchor, Group, Lane, Publisher, Range};
use rand::{RngExt, SeedableRng};
use rand_pcg::Pcg64Mcg;
use std::collections::BTreeMap;
use std::task::Poll;
use std::time::Duration;

type Sender = <memory::Session as poll::Session>::SendStream;
type Receiver = <memory::Session as poll::Session>::RecvStream;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum From {
    Oldest,
    Time(u64),
    /// How far behind the newest group, and how late, in milliseconds.
    Live(Option<u64>, Option<u64>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Want {
    from: From,
    end: Option<u64>,
    priority: i8,
    is_ascending: bool,
}

impl Want {
    /// One that wants the newest groups only if some `are_live`.
    fn random(random: &mut Pcg64Mcg, near: u64, are_live: bool) -> Want {
        let ages = [None, Some(0), Some(500), Some(2000)];
        let age = ages[random.random_range(0..ages.len())];
        let from = match random.random_range(0..if are_live { 8 } else { 6 }) {
            0..=2 => From::Oldest,
            3 | 4 => From::Time(random.random_range(0..near)),
            5 => From::Live(None, age),
            6 => From::Live(Some(0), age),
            _ => From::Live(Some(300), age),
        };
        // Whoever wants nothing has nobody asked, and then `moq-net` goes on from the newest group that it has.
        let first = if let From::Time(at) = from { at } else { 0 };
        Want {
            from,
            end: random
                .random_bool(0.25)
                .then(|| random.random_range(first..near + 4)),
            priority: random.random_range(0..2),
            is_ascending: random.random_bool(0.25),
        }
    }

    fn ours(self) -> Wish {
        Wish {
            start: match self.from {
                From::Oldest => Since::Oldest,
                From::Time(at) => Since::Time(at),
                From::Live(min, max) => Since::Live { min, max },
            },
            end: self.end,
            priority: self.priority,
            is_ascending: self.is_ascending,
        }
    }

    fn theirs(self) -> Subscription {
        let millis = |it: Option<u64>| it.map(Duration::from_millis);
        let start = match self.from {
            From::Oldest => Start::Oldest,
            From::Time(at) => Start::Time(at),
            From::Live(min, max) => Start::Live {
                min: millis(min),
                max: millis(max),
            },
        };
        let order = match self.is_ascending {
            true => Order::Ascending,
            false => Order::Descending,
        };
        let range = track::Range::from(start)
            .with_end(self.end)
            .with_priority(self.priority)
            .with_order(order);
        Subscription::default().with_ranges([range])
    }
}

/// A reader of ours, and the same of `moq-net`'s.
struct Pair {
    ours: Reader,
    theirs: track::Subscriber,
    want: Want,
    /// Ours is past all groups before this one, and never goes back.
    past: u64,
}

impl Pair {
    /// Whether ours may still want a group.
    fn waits(&self, key: u64) -> bool {
        let is_after = !matches!(self.want.from, From::Time(at) if key < at);
        self.past <= key && is_after && self.want.end.is_none_or(|end| key <= end)
    }

    /// Whether ours has no use for a group, or gets it as urgently as it wants and for as long.
    fn is_met(&self, key: u64, owed: Option<Wanted>) -> bool {
        let policy = (self.want.priority as u8 ^ 128, !self.want.is_ascending);
        let max = match self.want.from {
            From::Live(_, Some(max)) => max,
            _ => u64::MAX,
        };
        !self.waits(key) || owed.is_some_and(|it| it.policy >= policy && it.max >= max)
    }
}

/// Moves what a publisher says to `moq-net`, and back.
struct Wire {
    session: memory::Session,
    /// Those that `moq-net` opened, both ways, by the names that the publisher has for them.
    open: BTreeMap<u64, (Option<Sender>, Option<Receiver>)>,
    /// Those of groups.
    sent: Vec<Option<Sender>>,
    next: u64,
    /// Those with one direction, whose bytes nobody needs.
    alone: Vec<Receiver>,
}

impl Wire {
    fn new(session: memory::Session, setup: &[u8]) -> Wire {
        let waiter = kio::Waiter::noop();
        let Poll::Ready(Ok(mut send)) = session.poll_open_uni(&waiter, SendOptions::default())
        else {
            unreachable!("the test sets no limit")
        };
        assert!(
            matches!(send.poll_write(&waiter, setup), Poll::Ready(Ok(count)) if count == setup.len())
        );
        let _ = send.finish();
        Wire {
            session,
            open: BTreeMap::new(),
            sent: Vec::new(),
            next: 0,
            alone: Vec::new(),
        }
    }

    /// Whether anything moved.
    fn pump(&mut self, to: &mut Publisher) -> bool {
        let waiter = kio::Waiter::noop();
        let mut is_moving = false;
        while let Poll::Ready(Ok(it)) = self.session.poll_accept_uni(&waiter) {
            self.alone.push(it);
            is_moving = true;
        }
        for it in &mut self.alone {
            while let Poll::Ready(Ok(Some(_))) = it.poll_read_chunk(&waiter, usize::MAX) {}
        }
        while let Poll::Ready(Ok((send, recv))) = self.session.poll_accept_bi(&waiter) {
            to.open(self.next);
            self.open.insert(self.next, (Some(send), Some(recv)));
            self.next += 1;
            is_moving = true;
        }
        for (name, (send, recv)) in &mut self.open {
            while let Some(it) = recv {
                let how = match it.poll_read_chunk(&waiter, usize::MAX) {
                    Poll::Pending => break,
                    Poll::Ready(Ok(Some(chunk))) => {
                        is_moving = true;
                        to.write(*name, &chunk);
                        continue;
                    }
                    Poll::Ready(Ok(None)) => Ok(()),
                    Poll::Ready(Err(_)) => Err(1),
                };
                is_moving = true;
                to.close(*name, how);
                *recv = None;
            }
            let lane = to.answers.get_mut(name).unwrap();
            is_moving |= flush(send, lane);
            if lane.is_over {
                for sub in to.subs.iter_mut().filter(|it| it.stream == *name) {
                    sub.is_over = true;
                }
            }
        }
        for at in 0..to.sent.len() {
            if self.sent.len() == at {
                let opened = self.session.poll_open_uni(&waiter, SendOptions::default());
                let Poll::Ready(Ok(send)) = opened else {
                    unreachable!("the test sets no limit")
                };
                self.sent.push(Some(send));
            }
            is_moving |= flush(&mut self.sent[at], &mut to.sent[at]);
        }
        is_moving
    }
}

/// Sends what is on its way on a stream. Whether there was anything.
fn flush(send: &mut Option<Sender>, lane: &mut Lane) -> bool {
    let waiter = kio::Waiter::noop();
    let Some(it) = send else { return false };
    if let Poll::Ready(Err(_)) = it.poll_closed(&waiter) {
        lane.is_over = true;
        *send = None;
        return true;
    }
    if !lane.bytes.is_empty() {
        let Poll::Ready(Ok(count)) = it.poll_write(&waiter, &lane.bytes) else {
            return false;
        };
        lane.bytes.drain(..count);
        return count > 0;
    }
    if let Some(code) = lane.reset {
        it.reset(code);
    } else if lane.fin {
        let _ = it.finish();
    } else {
        return false;
    }
    *send = None;
    true
}

/// Who asks: each hears a publisher of its own, and both publishers are told the same.
struct End {
    wire: Wire,
    publisher: Publisher,
}

impl End {
    fn new(session: memory::Session, setup: &[u8]) -> End {
        End {
            wire: Wire::new(session, setup),
            publisher: Publisher::default(),
        }
    }

    /// Whether anything moved.
    fn turn(&mut self) -> bool {
        let mut is_moving = self.wire.pump(&mut self.publisher);
        for stream in self.publisher.unread() {
            // What it says besides, such as what it asks the connection for, has another kind.
            let read = self.publisher.read(stream);
            assert!(read.is_ok() || !self.is_ours(stream), "{read:?}");
            is_moving |= read.is_ok();
        }
        is_moving
    }

    fn is_ours(&self, stream: u64) -> bool {
        self.publisher.subs.iter().any(|it| it.stream == stream)
    }

    /// Answers all ranges that it can.
    fn answer(&mut self, live: u64) {
        for sub in 0..self.publisher.subs.len() {
            for range in 0..self.publisher.subs[sub].ranges.len() {
                let it = &self.publisher.subs[sub];
                if it.is_over || it.ranges[range].from.is_some() {
                    continue;
                }
                if let Some(from) = self.publisher.place(&it.ranges[range].range, live) {
                    self.publisher.start(sub, range, from);
                }
            }
        }
    }

    /// Those that have a group, of all subscriptions that go on.
    fn having(&self, key: u64) -> impl Iterator<Item = &Range> {
        let subs = self.publisher.subs.iter().filter(|it| !it.is_over);
        let all = subs.flat_map(|it| it.ranges.iter());
        all.filter(move |it| it.from.is_some_and(|from| from <= key) && key < it.range.high())
            .map(|it| &it.range)
    }

    /// Where a reader who wants this goes on after it left some out. Each time has a group.
    fn starts(&self, want: Want) -> u64 {
        let (min, max) = match want.from {
            From::Live(Some(min), max) => (min, max),
            From::Time(at) => return at,
            _ => return 0,
        };
        let subs = self.publisher.subs.iter().filter(|it| !it.is_over);
        subs.flat_map(|it| it.ranges.iter())
            .filter(|it| it.range.start == Anchor::Live(Some(min), max))
            .filter_map(|it| it.from)
            .min()
            .unwrap_or(0)
    }

    fn is_live(&self, key: u64) -> bool {
        self.having(key).any(Range::is_live)
    }

    /// Whether it was sent.
    fn had(&self, key: u64) -> bool {
        let mut sent = self.publisher.sent.iter();
        sent.any(|it| it.group.is_some_and(|it| it.1 == key))
    }

    /// Whether it was asked for by its own key.
    fn is_alone(&self, key: u64) -> bool {
        self.having(key)
            .any(|it| matches!(it.start, Anchor::Position(..)))
    }

    /// What it has of each subscription that goes on.
    fn says(&self, who: &str) -> String {
        let subs = self
            .publisher
            .subs
            .iter()
            .enumerate()
            .filter(|it| !it.1.is_over);
        let mut text = String::new();
        for (at, sub) in subs {
            text += &format!(
                "  {who} on {at}, final {}, settled {:?}:\n",
                sub.is_final, sub.settled
            );
            for it in &sub.ranges {
                let Range {
                    start,
                    end,
                    priority,
                    is_ascending,
                } = it.range;
                text += &format!(
                    "    {start:?} to {end:?} at {priority} {is_ascending}, from {:?}\n",
                    it.from
                );
            }
        }
        text
    }

    /// The subscription that a group is owed on, and how it is wanted there.
    fn owes(&self, key: u64) -> Option<(usize, Wanted)> {
        let mut found: Option<(usize, Wanted)> = None;
        for (at, sub) in self.publisher.subs.iter().enumerate() {
            if !sub.is_owed(key) {
                continue;
            }
            for it in &sub.ranges {
                let is_in = it.from.is_some_and(|from| from <= key) && key < it.range.high();
                if !is_in {
                    continue;
                }
                let is_newest = !it.range.is_ascending;
                let policy = (it.range.priority, is_newest);
                let max = it.range.max().unwrap_or(u64::MAX);
                let wanted = found.get_or_insert((at, Wanted { policy, max }));
                wanted.1.policy = wanted.1.policy.max(policy);
                wanted.1.max = wanted.1.max.max(max);
            }
        }
        found
    }
}

/// The most urgent way in which some range has a group, and for how long it is of use.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Wanted {
    /// The priority, and whether the newest goes first.
    policy: (u8, bool),
    max: u64,
}

struct Both {
    driver: super::driver::Driver,
    track: Track,
    ours: End,
    theirs: End,
    /// Keeps the session.
    _session: moq_net::Session,
    remote: broadcast::Consumer,
    readers: Vec<Pair>,
}

/// The SETUP of an endpoint of ours, which is on its first stream.
fn setup() -> Vec<u8> {
    let mut end = Endpoint::new(1 << 16, 64, 1024);
    let mut bytes = Vec::new();
    let mut first: Option<Stream> = None;
    loop {
        match end.next() {
            Event::Idle => return bytes,
            Event::Open { stream, .. } => first = first.or(Some(stream)),
            Event::Write(stream) => {
                if first.map(|it| it.serial()) == Some(stream.serial()) {
                    bytes.extend_from_slice(end.bytes(stream));
                }
                let count = end.bytes(stream).len();
                end.wrote(stream, count);
            }
            _ => {}
        }
    }
}

fn pair() -> (memory::Session, memory::Session) {
    let version: Version = "moq-lite-07".parse().unwrap();
    let mut config = memory::Config::default();
    config.protocol = Some(version.alpn().to_string());
    memory::pair(config)
}

impl Both {
    async fn new() -> Both {
        let setup = setup();
        let (ours, peer) = pair();
        let mut endpoint = Endpoint::new(1 << 22, 4096, 1024);
        let track = endpoint.open_track().unwrap();
        assert!(endpoint.follow("a/b", None, "video", track, None));
        let driver = super::driver::Driver::new(endpoint, ours);
        let ours = End::new(peer, &setup);
        let (transport, peer) = pair();
        let theirs = End::new(peer, &setup);
        let version: Version = "moq-lite-07".parse().unwrap();
        let client = Client::new().with_versions(version.into());
        let connecting = client.connect(kio::clock::now(), transport);
        let (session, clock) = connecting.await.unwrap();
        tokio::spawn(moq_net::clock::run(clock));
        let remote = session.consume_broadcast("a/b").unwrap();
        Both {
            driver,
            track,
            ours,
            theirs,
            _session: session,
            remote,
            readers: Vec::new(),
        }
    }

    /// All that was said arrives, and `moq-net` does what it does without time.
    async fn settle(&mut self) {
        let mut quiet = 0;
        while quiet < 20 {
            self.driver.run();
            let is_moving = self.ours.turn() | self.theirs.turn();
            quiet = if is_moving { 0 } else { quiet + 1 };
            tokio::task::yield_now().await;
        }
    }

    async fn come(&mut self, want: Want) {
        let end = &mut self.driver.endpoint;
        let reader = end.open_reader(self.track, Some(0)).unwrap();
        end.ask(reader, Some(want.ours()));
        let subscribing = self.remote.track("video").unwrap().subscribe(want.theirs());
        let mut subscribing = std::pin::pin!(subscribing);
        let theirs = loop {
            let settled = self.settle();
            tokio::select! {
                biased;
                it = &mut subscribing => break it.unwrap(),
                () = settled => {}
            }
        };
        self.readers.push(Pair {
            ours: reader,
            theirs,
            want,
            past: 0,
        });
        self.settle().await;
    }

    async fn change(&mut self, at: usize, want: Want) {
        let it = &mut self.readers[at];
        it.want = want;
        self.driver.endpoint.ask(it.ours, Some(want.ours()));
        it.theirs.update(want.theirs()).unwrap();
        self.settle().await;
    }

    async fn leave(&mut self, at: usize) {
        let it = self.readers.remove(at);
        self.driver.endpoint.close_reader(it.ours);
        self.settle().await;
    }
}

impl Both {
    fn publishers(&mut self) -> [&mut Publisher; 2] {
        [&mut self.ours.publisher, &mut self.theirs.publisher]
    }

    fn next_key(&self) -> u64 {
        let groups = &self.ours.publisher.groups;
        groups.iter().next_back().map_or(0, |(_, it)| it.end)
    }

    /// Each publisher has a new group.
    async fn publish(&mut self) {
        let key = self.next_key();
        let group = Group {
            size: 1,
            is_whole: true,
            end: key + 1,
        };
        for it in self.publishers() {
            it.groups.insert(key, group);
        }
        self.rest().await;
    }

    /// The ranges get their answers, and all of that arrives.
    async fn rest(&mut self) {
        for _ in 0..3 {
            self.settle().await;
            self.ours.answer(0);
            self.theirs.answer(0);
        }
        self.settle().await;
        for it in &mut self.readers {
            loop {
                match self.driver.endpoint.poll(it.ours, 0) {
                    Step::Wait | Step::End => break,
                    Step::Group(key) => it.past = it.past.max(key),
                    Step::Finished(key) | Step::Cut(key) => it.past = it.past.max(key + 1),
                    Step::Lost => it.past = it.past.max(self.ours.starts(it.want)),
                    Step::Chunk { .. } => {}
                }
            }
            while let Poll::Ready(Ok(Some(_))) = it.theirs.poll_recv_group(&kio::Waiter::noop()) {}
        }
        self.settle().await;
    }

    /// Both are owed the same. With readers of the newest groups we may be owed more: each has all since it came, for we ask where that
    /// is even if others want those groups too. `moq-net` only asks once they don't any more. We may also be owed less, if each of
    /// our readers still gets what it wants: they never go back, but those of `moq-net` have no order, and a new range may have them
    /// do so.
    fn check(&self, are_live: bool) {
        for key in 0..self.next_key() {
            let ours = self.ours.owes(key).map(|it| it.1);
            let theirs = self.theirs.owes(key).map(|it| it.1);
            let is_as_much = match (ours, theirs) {
                (Some(ours), Some(theirs)) if are_live => {
                    // It asks for one that it lost sight of without an age.
                    ours.policy >= theirs.policy
                        && (ours.max >= theirs.max || self.theirs.is_alone(key))
                }
                // We end a subscription whose readers need nothing more, and the next one may bring what is between others again.
                (Some(_), None) => {
                    are_live && self.ours.is_live(key) || self.ours.had(key) && self.theirs.had(key)
                }
                (ours, theirs) => ours == theirs,
            };
            let is_fine = is_as_much
                || are_live
                    && theirs.is_some()
                    && self.readers.iter().all(|it| it.is_met(key, ours));
            assert!(
                is_fine,
                "group {key} is wanted as {ours:?} by us and as {theirs:?} by them:\n{}{}",
                self.ours.says("we"),
                self.theirs.says("they")
            );
        }
    }
}

fn compare(seed: u64, are_live: bool) {
    paused(async {
        let says = std::env::var("SEED").is_ok();
        let mut both = Both::new().await;
        let mut random = Pcg64Mcg::seed_from_u64(seed);
        for _ in 0..random.random_range(0..5) {
            both.publish().await;
        }
        for _ in 0..20 {
            let count = both.readers.len();
            let near = both.next_key() + 3;
            match random.random_range(0..8) {
                0 if count > 1 => {
                    let at = random.random_range(0..count);
                    if says {
                        println!("{at} leaves");
                    }
                    both.leave(at).await;
                }
                1 | 2 if count > 0 => {
                    let want = Want::random(&mut random, near, are_live);
                    let at = random.random_range(0..count);
                    if says {
                        println!("{at} wants {want:?}");
                    }
                    both.change(at, want).await;
                }
                3 | 4 if count < 5 => {
                    let want = Want::random(&mut random, near, are_live);
                    if says {
                        println!("{count} comes for {want:?}");
                    }
                    both.come(want).await;
                }
                5 => {
                    if says {
                        println!("group {} is new", both.next_key());
                    }
                    both.publish().await;
                }
                _ => {
                    let owed: Vec<u64> = (0..both.next_key())
                        .filter(|it| {
                            both.ours.owes(*it).is_some() && both.theirs.owes(*it).is_some()
                        })
                        .collect();
                    if owed.is_empty() {
                        continue;
                    }
                    let key = owed[random.random_range(0..owed.len())];
                    if says {
                        println!("group {key} is sent");
                    }
                    for end in [&mut both.ours, &mut both.theirs] {
                        let at = end.owes(key).unwrap().0;
                        end.publisher.send(at, key);
                    }
                }
            }
            both.rest().await;
            if says {
                print!("{}{}", both.ours.says("we"), both.theirs.says("they"));
            }
            both.check(are_live);
        }
    });
}

fn compare_all(are_live: bool) {
    if let Ok(seed) = std::env::var("SEED") {
        return compare(seed.parse().unwrap(), are_live);
    }
    let count = std::env::var("RUNS").map_or(300, |it| it.parse().unwrap());
    for seed in 0..count {
        let found = std::panic::catch_unwind(|| compare(seed, are_live));
        assert!(found.is_ok(), "SEED={seed}");
    }
}

/// Readers come, change and leave as groups are made and sent, and each publisher owes the same groups as the other, as urgently.
#[test]
fn both_ask_for_the_same() {
    compare_all(false);
}

/// The same with readers of the newest groups. We never ask for less that they may still read.
#[test]
fn we_ask_for_all_that_they_do() {
    compare_all(true);
}

fn paused(test: impl Future<Output = ()>) {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .start_paused(true)
        .build()
        .unwrap()
        .block_on(test);
}
