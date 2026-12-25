//! The same random readers against a publisher of ours: two endpoints, of which one follows a track of the other's, over streams
//! that hold little and arrive in any order.

use super::publisher::{Group as Made, byte};
use super::session_endpoints::Pair;
use super::world::{Begin, Follower, Input, Want, World};
use super::{Loses, Random, runs_of};
use moq_session::{Endpoint, Event, Group, Identity, Info, Limits, Track};
use std::collections::BTreeSet;

/// A group that isn't whole yet.
struct Open {
    key: u64,
    group: Group,
    size: usize,
}

struct Both {
    random: Random,
    loses: Loses,
    /// The track has up to three subscriptions by hand besides.
    has_others: bool,
    /// Where those started. No group covers one behind its own start, for the publisher wouldn't say so of one that was open then:
    /// <https://github.com/kixel-ai/rattle2/issues/340>.
    starts: BTreeSet<u64>,
    /// The publisher, and the endpoint that `follower` has while it is told something.
    pair: Pair,
    follower: Follower,
    source: Track,
    is_timed: bool,
    has_begun: bool,
    open: Vec<Open>,
    /// What there is, as in the runs against a scripted publisher. Nothing else of it is used.
    world: World,
    live: Vec<Option<u64>>,
    now: u64,
    /// What both asked for so far.
    moves: usize,
}

impl Both {
    fn new(seed: u64, loses: Loses, has_others: bool) -> Both {
        let mut random = Random(seed);
        let mut limits = || Limits {
            streams: match random.below(3) {
                // Each subscription may have a group's stream that waits for another one's.
                0 if has_others => 48,
                0 => 24,
                _ => 256,
            },
            groups: if random.one_in(3) { 2 } else { 32 },
        };
        let capacity = if loses == Loses::Anything {
            super::SMALL
        } else {
            super::LARGE
        };
        let is_timed = seed.is_multiple_of(2);
        let mut end = Endpoint::with_limits(capacity, 64, 4096, limits());
        let source = end.open_track().expect("room");
        let mut info = Info::new();
        info.timescale = is_timed.then_some(1000);
        let name = Identity::named("a").expect("it is short");
        assert!(end.publish("a", &name, "v", info, source));
        let mut follower = Follower::new(capacity, limits());
        let none = Endpoint::new(1, 64, 1);
        let mut pair = Pair::new(end, std::mem::replace(&mut follower.end, none));
        pair.room = [None, Some(9), Some(40)][random.below(3) as usize];
        Both {
            random,
            loses,
            has_others,
            starts: BTreeSet::new(),
            pair,
            follower,
            source,
            is_timed,
            has_begun: false,
            open: Vec::new(),
            world: World::default(),
            live: Vec::new(),
            now: 0,
            moves: 0,
        }
    }

    fn says(&self, what: impl FnOnce() -> String) {
        if std::env::var("SEED").is_ok() {
            println!("{}", what());
        }
    }

    fn tell(&mut self, input: Input) {
        self.says(|| format!("{input:?}"));
        std::mem::swap(&mut self.pair.ends[1], &mut self.follower.end);
        let found = self.follower.tell(&input);
        std::mem::swap(&mut self.pair.ends[1], &mut self.follower.end);
        if let (Input::Subscribe(start, ..), Some(name)) = (&input, found) {
            self.world.manual.insert(name);
            if let Begin::At(at) = start {
                self.starts.insert(*at);
            }
        }
        self.drive();
    }

    fn drive(&mut self) {
        while self.pair.drive(0) | self.pair.drive(1) {}
        self.moves += self.pair.events.len();
        for (side, event) in self.pair.events.drain(..) {
            match event {
                Event::Close(code) => panic!("{side} closed the session with {code:#x}"),
                Event::Over(_, code) => panic!("the track is over with {code:#x}"),
                Event::Complete(it) | Event::Unsubscribed(it) => {
                    let is_new = self.world.manual.remove(&it.serial());
                    assert!(is_new, "a subscription ended twice");
                }
                Event::Refused(_, code) => panic!("a subscription is refused with {code:#x}"),
                _ => {}
            }
        }
    }

    /// After all that there is or never will be.
    fn next_key(&self) -> u64 {
        let publisher = &self.world.publisher;
        let newest = publisher.groups.values().next_back().map_or(0, |it| it.end);
        newest.max(publisher.never.last().map_or(0, |it| it + 1))
    }

    fn publish(&mut self) {
        let publisher = &self.world.publisher;
        let next = self.next_key();
        let mut key = next + self.random.below(3).saturating_sub(1);
        if self.random.one_in(4) && self.has_begun && next > publisher.oldest {
            // One that comes late.
            let late = publisher.oldest + self.random.below(next - publisher.oldest);
            if !publisher.is_settled(late) {
                key = late;
            }
        }
        if key > 60 || publisher.end.is_some() {
            return;
        }
        let Some(group) = self.pair.ends[0].begin(self.source, key) else {
            assert!(self.loses == Loses::Anything, "no room for {key}");
            return;
        };
        self.says(|| format!("group {key}"));
        if !std::mem::replace(&mut self.has_begun, true) {
            // From here on nobody is told of an earlier one.
            self.world.publisher.oldest = key;
        }
        let made = Made {
            size: 0,
            is_whole: false,
            end: key + 1,
        };
        self.world.publisher.groups.insert(key, made);
        self.open.push(Open {
            key,
            group,
            size: 0,
        });
        self.grow(self.open.len() - 1);
        if !self.random.one_in(3) {
            self.finish(self.open.len() - 1);
        }
    }

    /// Writes a frame.
    fn grow(&mut self, at: usize) {
        let count = 1 + self.random.below(30) as usize;
        let it = &mut self.open[at];
        let bytes: Vec<u8> = (it.size..it.size + count)
            .map(|place| byte(it.key, place))
            .collect();
        let end = &mut self.pair.ends[0];
        let wrote = if self.is_timed {
            end.write_at(it.group, it.key, &bytes, 0)
        } else {
            end.write(it.group, &bytes, 0)
        };
        assert!(wrote == Some(count) || self.loses == Loses::Anything);
        it.size += count;
    }

    fn finish(&mut self, at: usize) {
        let Open { key, group, size } = self.open.swap_remove(at);
        let publisher = &self.world.publisher;
        let mut most = key + 1;
        while self.is_timed
            && most < key + 4
            && !publisher.is_settled(most)
            && !self.starts.contains(&most)
        {
            most += 1;
        }
        let until = key + 1 + self.random.below(most - key);
        self.says(|| format!("group {key} is whole and ends before {until}"));
        let end = &mut self.pair.ends[0];
        let is_whole = if self.is_timed {
            end.finish_at(group, until)
        } else {
            end.finish(group)
        };
        assert!(is_whole || self.loses == Loses::Anything);
        let made = Made {
            size,
            is_whole,
            end: until,
        };
        self.world.publisher.groups.insert(key, made);
    }

    fn reader(&mut self) -> Option<usize> {
        let readers = self.follower.readers.iter().enumerate();
        let all: Vec<usize> = readers.filter(|it| !it.1.has_left).map(|it| it.0).collect();
        self.random.pick(&all)
    }

    fn want(&mut self) -> Want {
        let near = self.next_key() + 3;
        super::want(&mut self.random, near)
    }

    fn step(&mut self) {
        let others = if self.has_others { 3 } else { 0 };
        match self.random.below(40 + others) {
            40.. => {
                let near = self.next_key() + 3;
                for input in super::others(&mut self.random, &self.world.manual, near) {
                    self.tell(input);
                }
            }
            0..=3 => self.publish(),
            4 | 5 if !self.open.is_empty() => {
                let at = self.random.below(self.open.len() as u64) as usize;
                if self.random.one_in(2) {
                    self.grow(at);
                } else {
                    self.finish(at);
                }
            }
            6 if self.loses != Loses::Nothing && !self.open.is_empty() => {
                let at = self.random.below(self.open.len() as u64) as usize;
                let it = self.open.swap_remove(at);
                self.says(|| format!("group {} breaks off", it.key));
                self.pair.ends[0].abort(it.group);
                let publisher = &mut self.world.publisher;
                publisher.groups.remove(&it.key);
                publisher.never.insert(it.key);
                // Whoever comes from here on is told of the first one that is left, or of the next one.
                match publisher.groups.keys().next() {
                    Some(first) => publisher.oldest = publisher.oldest.max(*first),
                    None => self.has_begun = false,
                }
            }
            7 => {
                let next = self.next_key();
                let key = self.random.below(next + 1);
                if self.world.publisher.end.is_none() && !self.world.publisher.is_settled(key) {
                    self.never(key);
                }
            }
            8 | 9 => {
                let is_here = |it: &&super::world::Reading| !it.has_left;
                if self.follower.readers.iter().filter(is_here).count() < 4 {
                    let start = match self.random.below(6) {
                        0 => None,
                        1 => Some(self.random.below(self.next_key() + 2)),
                        _ => Some(0),
                    };
                    let want = (!self.random.one_in(8)).then(|| self.want());
                    self.live.push(None);
                    self.tell(Input::Come(start, want));
                }
            }
            10 => {
                if let Some(at) = self.reader() {
                    let want = (!self.random.one_in(5)).then(|| self.want());
                    self.live[at] = None;
                    self.tell(Input::Change(at, want));
                }
            }
            11 => {
                if let Some(at) = self.reader() {
                    self.tell(Input::Leave(at));
                }
            }
            12 | 13 => {
                if let Some(at) = self.reader() {
                    self.tell(Input::Read(at));
                }
            }
            14 => {
                self.pair.is_stuck = !self.pair.is_stuck;
                self.write_all();
            }
            15 if self.loses == Loses::Anything => {
                let most = self.random.below(1500);
                self.advance(most);
            }
            _ => {
                if !self.pair.lanes.is_empty() {
                    let at = self.random.below(self.pair.lanes.len() as u64) as usize;
                    self.deliver(at);
                }
            }
        }
        self.drive();
    }

    /// No group ever starts here.
    fn never(&mut self, key: u64) {
        self.says(|| format!("nothing is at {key}"));
        self.pair.ends[0].declare_gap(self.source, key, key + 1);
        self.world.publisher.never.insert(key);
    }

    fn write_all(&mut self) {
        for at in 0..self.pair.lanes.len() {
            let lane = &self.pair.lanes[at];
            if lane.is_group && !lane.is_over && !lane.fin && lane.reset.is_none() {
                self.pair.write(at);
            }
        }
    }

    fn deliver(&mut self, at: usize) -> bool {
        let lane = &self.pair.lanes[at];
        if !lane.is_over && (!lane.bytes.is_empty() || lane.fin || lane.reset.is_some()) {
            let end = if lane.bytes.is_empty() {
                lane.reset
            } else {
                None
            };
            let (from, name, bytes) = (lane.from, lane.sender.serial(), &lane.bytes);
            self.says(|| format!("    from {from} on {name}: {bytes:?} {end:?}"));
        }
        self.pair.deliver(at)
    }

    /// All that is under way arrives.
    fn settle(&mut self) {
        loop {
            let mut is_moving = self.pair.drive(0) | self.pair.drive(1);
            for at in 0..self.pair.lanes.len() {
                is_moving |= self.deliver(at);
            }
            if !is_moving {
                return;
            }
        }
    }

    fn advance(&mut self, by: u64) {
        self.now += by;
        self.says(|| format!("now {}", self.now));
        for end in &mut self.pair.ends {
            end.advance(self.now);
        }
        self.drive();
    }

    /// All that was begun is whole, all of it arrives, and everybody reads it.
    fn rest(&mut self) {
        self.says(|| "rest".into());
        while !self.open.is_empty() {
            self.finish(0);
        }
        if self.world.publisher.end.is_none() {
            for key in 0..self.next_key() {
                if !self.world.publisher.is_settled(key) {
                    self.never(key);
                }
            }
        }
        self.pair.is_stuck = false;
        self.write_all();
        for round in 0.. {
            assert!(round < 500, "it never comes to rest");
            let before = self.moves;
            self.settle();
            self.drive();
            for at in 0..self.follower.readers.len() {
                self.tell(Input::Read(at));
            }
            if self.moves == before {
                return;
            }
        }
    }

    /// Whether every reader has what it wants. Nothing got too old if there was no time, but for whoever waits for none. The publisher
    /// stops a group that no range has any more, also if the reader in it wants it again soon after.
    fn check(&mut self) {
        let next = self.next_key();
        for (at, it) in self.follower.readers.iter().enumerate() {
            let is_fine = |want: &Want, key: u64| {
                want.max() == Some(0) || it.cut.contains(&key) || it.inside == Some((key, None))
            };
            if let Some(key) = self.world.lacks(it, self.live[at], is_fine) {
                let (want, whole, cut) = (it.want, it.whole.clone(), it.cut.clone());
                std::mem::swap(&mut self.pair.ends[1], &mut self.follower.end);
                panic!(
                    "reader {at} wants {want:?} and lacks {key}: it has {whole:?} and {cut:?} of {:?}, and there is {}",
                    self.world.publisher.groups,
                    self.follower.finds(0..next + 1)
                );
            }
        }
    }

    fn end(&mut self) {
        self.world.publisher.end = Some(self.next_key());
        self.pair.ends[0].finish_track(self.source);
        self.rest();
        if self.loses == Loses::Anything {
            // A group that got nowhere is given up after a second, and so is what a subscription lacks that ended.
            for _ in 0..4 {
                self.advance(1000);
                self.rest();
            }
        }
        let next = self.next_key();
        for (at, it) in self.follower.readers.iter().enumerate() {
            if !it.has_left && it.want.is_some() && !it.is_over {
                let (want, whole) = (it.want, it.whole.clone());
                std::mem::swap(&mut self.pair.ends[1], &mut self.follower.end);
                panic!(
                    "reader {at} waits for a track that ended: {want:?} after {whole:?}, for there is {}",
                    self.follower.finds(0..next + 1)
                );
            }
        }
        if self.loses != Loses::Anything {
            self.check();
        }
        let manual = &self.world.manual;
        assert!(manual.is_empty(), "{manual:?} go on after the track's end");
        self.tell(Input::Unfollow);
        self.rest();
        assert!(
            self.pair.ends.iter().all(Endpoint::is_quiet),
            "a stream stays"
        );
    }
}

fn run(seed: u64, loses: Loses, has_others: bool) {
    let mut both = Both::new(seed, loses, has_others);
    both.drive();
    for _ in 0..3 {
        for _ in 0..both.random.below(200) {
            both.step();
        }
        both.rest();
        if loses != Loses::Anything {
            both.check();
        }
        let newest = (!both.world.publisher.groups.is_empty()).then(|| both.next_key());
        both.live.fill(newest);
    }
    both.end();
}

#[test]
fn readers_get_what_our_publisher_has() {
    runs_of(|seed| run(seed, Loses::Nothing, false));
}

/// Groups break off at the publisher, for good.
#[test]
fn readers_get_what_our_publisher_didnt_lose() {
    runs_of(|seed| run(seed, Loses::Once, false));
}

/// Neither side has room for the track, and time goes by.
#[test]
fn nobody_waits_for_our_publisher() {
    runs_of(|seed| run(seed, Loses::Anything, false));
}

/// Subscriptions by hand come, change and end besides, on the same track.
#[test]
fn readers_get_what_our_publisher_has_besides_others() {
    runs_of(|seed| run(seed, Loses::Nothing, true));
}

#[test]
fn readers_get_what_our_publisher_didnt_lose_besides_others() {
    runs_of(|seed| run(seed, Loses::Once, true));
}

#[test]
fn nobody_waits_for_our_publisher_besides_others() {
    runs_of(|seed| run(seed, Loses::Anything, true));
}
