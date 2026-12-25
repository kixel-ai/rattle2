//! An endpoint that follows a track for its readers, against a publisher as the draft has it: random readers come, change and
//! leave while groups come, get lost and never were.

mod both;
mod direct;
#[cfg(all(not(debug_assertions), not(miri), target_pointer_width = "64"))]
mod model;
mod publisher;
#[path = "../../../session_endpoints.rs"]
#[expect(dead_code, reason = "the tests of endpoints use the rest")]
mod session_endpoints;
mod several;
mod world;

use moq_session as session;
use moq_session::Limits;
use publisher::Group;
use std::collections::{BTreeMap, BTreeSet};
use world::{At, Begin, Follower, From, Input, Want, World};

/// What an endpoint calls the first stream of its own that has a group.
const FIRST_GROUP: u64 = 2;

struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        // SplitMix64
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut it = self.0;
        it = (it ^ (it >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        it = (it ^ (it >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        it ^ (it >> 31)
    }

    fn below(&mut self, most: u64) -> u64 {
        self.next() % most
    }

    fn one_in(&mut self, count: u64) -> bool {
        self.below(count) == 0
    }

    fn pick<T: Copy>(&mut self, all: &[T]) -> Option<T> {
        (!all.is_empty()).then(|| all[self.below(all.len() as u64) as usize])
    }
}

const DROP: u8 = 2;
const SKIP: u8 = 3;
const OLD: u8 = 5;

/// What a publisher gives up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Loses {
    Nothing,
    /// Anything, but for what is asked for again.
    Once,
    Anything,
}

/// What ends the subscription that follows the readers before the track ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ends {
    Nobody,
    /// The application, which follows the track again.
    Switch,
    /// The publisher.
    Refuse,
}

#[derive(Clone, Copy)]
struct Scene {
    loses: Loses,
    ends: Ends,
    /// The application has subscriptions besides that go to the same track.
    has_others: bool,
    /// How many bytes the subscriber keeps.
    capacity: u64,
}

/// What a reader may want of groups that are mostly before `near`.
fn want(random: &mut Random, near: u64) -> Want {
    let ages = [None, None, Some(0), Some(500), Some(2000)];
    let from = match random.below(8) {
        0..=2 => From::Oldest,
        3 | 4 => From::Time(random.below(near)),
        5 => From::Live(None, random.pick(&ages).unwrap()),
        6 => From::Live(Some(0), random.pick(&ages).unwrap()),
        _ => From::Live(Some(300), random.pick(&ages).unwrap()),
    };
    let end = random.one_in(4).then(|| random.below(near + 4));
    let priority = random.below(2) as i8;
    Want {
        from,
        end,
        priority,
        is_ascending: random.one_in(4),
    }
}

struct Run {
    random: Random,
    ends: Ends,
    has_others: bool,
    world: World,
    follower: Follower,
    loses: Loses,
    now: u64,
    /// For each reader, the newest group when all that it wants was last on its way.
    live: Vec<Option<u64>>,
    /// Where the last `follow` was told to go on.
    resume: Option<u64>,
    /// The groups that were called too old, and for how long a time.
    olds: BTreeMap<u64, u64>,
    says: bool,
}

impl Run {
    fn new(
        seed: u64,
        Scene {
            loses,
            ends,
            has_others,
            capacity,
        }: Scene,
    ) -> Run {
        let limits = Limits {
            streams: match seed % 3 {
                // Those by hand take two each, and nobody follows without room for as many.
                0 if has_others => 48,
                0 => 24,
                _ => 256,
            },
            groups: 32,
        };
        let mut follower = Follower::new(capacity, limits);
        let mut world = World::default();
        world.drive(&mut follower);
        world.publisher.is_timed = seed.is_multiple_of(2);
        world.publisher.is_deaf = seed.is_multiple_of(4);
        world.publisher.width = if has_others && seed.is_multiple_of(5) {
            9
        } else {
            1
        };
        let says = std::env::var("SEED").is_ok();
        Run {
            random: Random(seed),
            ends,
            has_others,
            world,
            follower,
            loses,
            now: 0,
            live: Vec::new(),
            resume: None,
            olds: BTreeMap::new(),
            says,
        }
    }

    fn tell(&mut self, input: Input) {
        if self.says {
            println!("{input:?}");
        }
        self.world.tell(&mut self.follower, input);
    }

    fn say(&self, what: impl FnOnce() -> String) {
        if self.says {
            println!("  {}", what());
        }
    }

    fn is_past(&self, key: u64) -> bool {
        self.world.publisher.end.is_some_and(|end| key >= end)
    }

    /// After all groups.
    fn next_key(&self) -> u64 {
        let groups = &self.world.publisher.groups;
        let newest = groups.iter().next_back().map_or(0, |(_, it)| it.end);
        let never = self.world.publisher.never.last().map_or(0, |it| it + 1);
        newest.max(never)
    }

    fn want(&mut self) -> Want {
        let near = self.next_key() + 3;
        want(&mut self.random, near)
    }

    /// Whether the publisher may lose what this subscription asks for.
    fn may_lose(&self, at: usize) -> bool {
        let sub = &self.world.publisher.subs[at];
        match self.loses {
            Loses::Nothing => false,
            Loses::Once => !sub.is_final && !self.world.publisher.has_ended(sub.stream),
            Loses::Anything => true,
        }
    }

    fn step(&mut self) {
        let others = if self.has_others { 2 } else { 0 };
        match self
            .random
            .below(50 + others + u64::from(self.ends != Ends::Nobody))
        {
            51 | 52 if self.has_others => self.other(),
            50 if self.has_others && self.ends == Ends::Nobody => self.other(),
            0..=2 => self.publish(),
            50 if self.ends == Ends::Switch => self.switch(),
            50 => {
                let is_open = |at: &usize| {
                    let sub = &self.world.publisher.subs[*at];
                    !sub.is_over
                };
                let all: Vec<usize> = (0..self.world.publisher.subs.len())
                    .filter(is_open)
                    .collect();
                if let Some(at) = self.random.pick(&all) {
                    self.say(|| format!("sub {at} breaks off"));
                    self.world.publisher.refuse(at, 0x35);
                }
            }
            3 => {
                let open: Vec<u64> = self.open_groups();
                if let Some(key) = self.random.pick(&open) {
                    let end = self.end_of(key);
                    let group = self.world.publisher.groups.get_mut(&key).unwrap();
                    if self.random.one_in(2) {
                        group.size += 1;
                    } else {
                        group.is_whole = true;
                        group.end = key + 1 + self.random.below(end - key);
                    }
                    let group = *group;
                    self.say(|| format!("group {key} is {group:?}"));
                }
            }
            4 => {
                let next = self.next_key();
                if self.world.publisher.end.is_none() && self.random.one_in(4) {
                    self.say(|| format!("the track ends at {next}"));
                    self.world.publisher.end = Some(next);
                    return;
                }
                // Nothing will ever be there, or no more.
                let key = self.random.below(next + 1);
                if self.is_past(key) {
                    return;
                }
                let group = self.world.publisher.groups.get(&key).copied();
                if group.is_some_and(|it| it.is_whole)
                    || group.is_none() && self.world.publisher.is_settled(key)
                {
                    return;
                }
                self.retract(key);
            }
            5 | 6 => {
                let is_here = self
                    .follower
                    .readers
                    .iter()
                    .filter(|it| !it.has_left)
                    .count();
                if is_here < 4 {
                    let start = match self.random.below(6) {
                        0 => None,
                        1 => Some(self.random.below(self.next_key() + 2)),
                        _ => Some(0),
                    };
                    let want = (!self.random.one_in(8)).then(|| self.want());
                    self.tell(Input::Come(start, want));
                    self.live.push(None);
                }
            }
            7 => {
                if let Some(at) = self.reader() {
                    let want = (!self.random.one_in(5)).then(|| self.want());
                    self.live[at] = None;
                    self.tell(Input::Change(at, want));
                }
            }
            8 => {
                if let Some(at) = self.reader() {
                    self.tell(Input::Leave(at));
                }
            }
            9 => {
                if let Some(at) = self.reader() {
                    self.tell(Input::Read(at));
                }
            }
            10..=15 => {
                let unread = self.world.publisher.unread();
                if let Some(stream) = self.random.pick(&unread) {
                    self.read(stream);
                }
            }
            16..=20 => self.answer(),
            21..=27 => self.serve(),
            28 => {
                if let Some(at) = self.lane() {
                    self.world.publisher.grow(at);
                }
            }
            29 => {
                let Some(at) = self.lane() else { return };
                let (id, key) = self.world.publisher.sent[at].group.unwrap();
                let sub = self
                    .world
                    .publisher
                    .subs
                    .iter()
                    .position(|it| it.id == id)
                    .unwrap();
                if self.may_lose(sub) && !self.world.publisher.subs[sub].is_over {
                    // Its head may be gone by now or not, and it says so either way.
                    self.say(|| format!("cuts group {key} on {id}"));
                    self.world.publisher.cut(at, 0x35, true);
                }
            }
            30..=44 => {
                let full = self.world.full();
                if let Some(at) = self.random.pick(&full) {
                    let most = if self.random.one_in(2) {
                        usize::MAX
                    } else {
                        1 + self.random.below(20) as usize
                    };
                    self.deliver(at, most);
                }
            }
            45 => {
                self.world.is_stuck = !self.world.is_stuck;
                self.world.write(&mut self.follower);
                self.world.drive(&mut self.follower);
            }
            _ => {
                // A stream that a subscription still has may come much later than its end.
                if self.loses == Loses::Anything || self.world.full().is_empty() {
                    self.now += self.random.below(1500);
                    self.tell(Input::Advance(self.now));
                }
            }
        }
    }

    fn other(&mut self) {
        let near = self.next_key() + 3;
        for input in others(&mut self.random, &self.world.manual, near) {
            self.tell(input);
        }
    }

    /// The application follows the track by another subscription.
    fn switch(&mut self) {
        self.tell(Input::Unfollow);
        // Where the first of the readers of the newest groups is.
        let is_live = |it: &&world::Reading| {
            !it.has_left
                && it
                    .want
                    .is_some_and(|it| matches!(it.from, From::Live(Some(_), _)))
        };
        let live = self
            .follower
            .readers
            .iter()
            .filter(is_live)
            .filter_map(|it| it.next)
            .min();
        let resume = live
            .filter(|_| self.random.one_in(2))
            .map(|it| it.min(self.next_key()));
        // Nobody else knows it for a reader that got nothing since.
        let mut readers = self.follower.readers.iter().filter(is_live);
        let is_needed = readers.any(|it| it.next.is_none());
        self.resume = resume
            .into_iter()
            .chain(self.resume.filter(|_| is_needed))
            .min();
        self.tell(Input::Follow(self.resume));
    }

    fn deliver(&mut self, at: At, most: usize) -> bool {
        self.say(|| format!("{at:?} up to {most}"));
        self.world.deliver(&mut self.follower, at, most)
    }

    fn read(&mut self, stream: u64) {
        let is_known = self.world.publisher.subs.len();
        if let Err(wrong) = self.world.publisher.read(stream) {
            panic!("{wrong}");
        }
        if let Some(it) = self
            .world
            .publisher
            .subs
            .iter()
            .find(|it| it.stream == stream)
        {
            let is_new = self.world.publisher.subs.len() > is_known;
            self.say(|| {
                format!(
                    "{} {} asks for {:?}{}",
                    if is_new { "new" } else { "sub" },
                    it.id,
                    it.ranges,
                    if it.is_final { ", and no more" } else { "" }
                )
            });
        }
    }

    fn reader(&mut self) -> Option<usize> {
        let readers = self.follower.readers.iter().enumerate();
        let all: Vec<usize> = readers.filter(|it| !it.1.has_left).map(|it| it.0).collect();
        self.random.pick(&all)
    }

    /// A group's stream that isn't over.
    fn lane(&mut self) -> Option<usize> {
        let is_open = |it: &publisher::Lane| {
            !it.is_over && it.reset.is_none() && !(it.fin && it.bytes.is_empty())
        };
        let lanes = self.world.publisher.sent.iter().enumerate();
        let all: Vec<usize> = lanes.filter(|it| is_open(it.1)).map(|it| it.0).collect();
        self.random.pick(&all)
    }

    fn open_groups(&self) -> Vec<u64> {
        self.world
            .publisher
            .groups
            .iter()
            .filter(|it| !it.1.is_whole)
            .map(|it| *it.0)
            .collect()
    }

    /// Up to where a group may go.
    fn end_of(&self, key: u64) -> u64 {
        let publisher = &self.world.publisher;
        let mut end = key + 1;
        while end < key + 4
            && !self.is_past(end)
            && !publisher.groups.contains_key(&end)
            && !publisher.never.contains(&end)
        {
            end += 1;
        }
        end
    }

    fn publish(&mut self) {
        let publisher = &self.world.publisher;
        let first = publisher.groups.keys().next().copied().unwrap_or(0);
        let next = self.next_key();
        let mut key = next
            + if self.random.one_in(3) {
                self.random.below(4)
            } else {
                0
            };
        if self.random.one_in(5) && next > first {
            // One that comes late.
            let late = first + self.random.below(next - first);
            if !self.world.publisher.is_settled(late) {
                key = late;
            }
        }
        if key > 60 || self.is_past(key) {
            return;
        }
        let is_whole = !self.random.one_in(3);
        self.world.publisher.groups.insert(
            key,
            Group {
                size: 1 + self.random.below(3) as usize,
                is_whole: false,
                end: key + 1,
            },
        );
        let end = self.end_of(key);
        let end = if is_whole {
            key + 1 + self.random.below(end - key)
        } else {
            key + 1
        };
        let group = self.world.publisher.groups.get_mut(&key).unwrap();
        (group.is_whole, group.end) = (is_whole, end);
        let group = *group;
        self.say(|| format!("group {key} is new: {group:?}"));
    }

    fn retract(&mut self, key: u64) {
        self.say(|| format!("nothing is at {key}"));
        let publisher = &mut self.world.publisher;
        publisher.groups.remove(&key);
        publisher.never.insert(key);
        for at in 0..publisher.sent.len() {
            let lane = &publisher.sent[at];
            if lane.group.unwrap().1 == key && !lane.fin && lane.reset.is_none() && !lane.is_over {
                publisher.cut(at, 0x3a, true);
            }
        }
    }

    /// Answers a range, if one can be.
    fn answer(&mut self) {
        let mut all = Vec::new();
        for (at, sub) in self
            .world
            .publisher
            .subs
            .iter()
            .enumerate()
            .filter(|it| !it.1.is_over)
        {
            let live = self.now % 40;
            for (index, it) in sub
                .ranges
                .iter()
                .enumerate()
                .filter(|it| it.1.from.is_none())
            {
                if let Some(from) = self.world.publisher.place(&it.range, live) {
                    all.push((at, index, from));
                }
            }
        }
        if let Some((at, index, from)) = self.random.pick(&all) {
            self.say(|| format!("sub {at} range {index} starts at {from:?}"));
            self.world.publisher.start(at, index, from);
        }
    }

    /// Does the next thing for a start that is asked for.
    fn serve(&mut self) {
        let mut all = Vec::new();
        for (at, sub) in self.world.publisher.subs.iter().enumerate() {
            all.extend(
                (0..self.next_key())
                    .filter(|key| sub.is_owed(*key))
                    .map(|key| (at, key)),
            );
        }
        let Some((at, key)) = self.random.pick(&all) else {
            return self.finish();
        };
        self.serve_one(at, key, true);
    }

    fn finish(&mut self) {
        for at in 0..self.world.publisher.subs.len() {
            let sub = &self.world.publisher.subs[at];
            if sub.is_over {
                continue;
            }
            if self.world.publisher.end.is_some() && !sub.has_end {
                self.say(|| format!("sub {at} hears the end"));
                self.world.publisher.say_end(at);
            }
            if self.world.publisher.is_through(at) {
                self.say(|| format!("sub {at} is through"));
                self.world.publisher.finish(at);
            }
        }
    }

    fn serve_one(&mut self, at: usize, key: u64, may_lose: bool) {
        let may_lose = may_lose && self.may_lose(at) && self.random.one_in(4);
        let publisher = &self.world.publisher;
        let Some(group) = publisher.groups.get(&key).copied() else {
            if publisher.is_settled(key) || publisher.end.is_some() {
                self.say(|| format!("sub {at} skips {key}"));
                if !publisher.is_settled(key) {
                    self.world.publisher.never.insert(key);
                }
                self.world.publisher.lose(at, SKIP, key, key + 1, 0);
            }
            return;
        };
        if !may_lose {
            self.say(|| format!("sub {at} gets {key}"));
            self.world.publisher.send(at, key);
            return;
        }
        let to = if group.is_whole { group.end } else { key + 1 };
        let is_newest = publisher.groups.keys().next_back() == Some(&key);
        match publisher.subs[at].stale(key) {
            Some(max) if !is_newest => {
                self.say(|| format!("sub {at} finds {key} older than {max}"));
                self.world.publisher.lose(at, OLD, key, to, max);
                let old = self.olds.entry(key).or_insert(max);
                *old = max.max(*old);
            }
            _ => {
                self.say(|| format!("sub {at} drops {key}"));
                self.world.publisher.lose(at, DROP, key, to, 0);
            }
        }
    }

    /// Everything arrives, and the publisher serves all that is asked for.
    fn rest(&mut self) {
        self.come_to_rest();
        // What a subscription lacks that the peer ended may still come for so long, and what the peer didn't say of a group that
        // was lost may still be said.
        let has_unheard = std::mem::take(&mut self.world.publisher.has_unheard);
        let subs = &self.world.publisher.subs;
        if has_unheard || subs.iter().any(|it| it.is_over && it.is_final) {
            self.now += 1000;
            self.tell(Input::Advance(self.now));
            self.come_to_rest();
        }
    }

    fn come_to_rest(&mut self) {
        self.say(|| "rest".into());
        self.world.is_stuck = false;
        self.world.write(&mut self.follower);
        self.world.drive(&mut self.follower);
        for key in self.open_groups() {
            self.world.publisher.groups.get_mut(&key).unwrap().is_whole = true;
        }
        for key in 0..self.next_key() {
            if !self.world.publisher.is_settled(key) {
                self.world.publisher.never.insert(key);
            }
        }
        for round in 0.. {
            assert!(round < 500, "it never comes to rest");
            let mut is_moving = false;
            for stream in self.world.publisher.unread() {
                self.read(stream);
                is_moving = true;
            }
            for at in 0..self.world.publisher.sent.len() {
                self.world.publisher.grow(at);
            }
            for at in 0..self.world.publisher.subs.len() {
                for index in 0..self.world.publisher.subs[at].ranges.len() {
                    let sub = &self.world.publisher.subs[at];
                    if sub.is_over || sub.ranges[index].from.is_some() {
                        continue;
                    }
                    if let Some(from) = self.world.publisher.place(&sub.ranges[index].range, 0) {
                        self.say(|| format!("sub {at} range {index} starts at {from:?}"));
                        self.world.publisher.start(at, index, from);
                        is_moving = true;
                    }
                }
                for key in 0..self.next_key() {
                    if self.world.publisher.subs[at].is_owed(key) {
                        self.serve_one(at, key, false);
                    }
                }
            }
            self.finish();
            for at in self.world.full() {
                is_moving |= self.deliver(at, usize::MAX);
            }
            for at in 0..self.follower.readers.len() {
                self.tell(Input::Read(at));
            }
            if !is_moving && self.world.is_quiet() {
                break;
            }
        }
        assert_eq!(self.world.closed, None);
        assert!(
            self.world.over.is_none() || self.ends == Ends::Refuse,
            "it ended by itself: {:?}",
            self.world.over
        );
        let open = self
            .world
            .publisher
            .subs
            .iter()
            .filter(|it| !it.is_over)
            .count();
        let most = 1 + self.world.manual.len();
        assert!(open <= most, "{open} subscriptions stay");
    }

    /// Whether every reader has what it wants.
    fn check(&self) {
        for (at, it) in self.follower.readers.iter().enumerate() {
            let is_fine = |want: &Want, key: u64| {
                let is_cut = self.loses != Loses::Nothing
                    && (it.cut.contains(&key) || it.inside == Some((key, None)));
                let may_be_late = want.max().is_some_and(|max| {
                    self.now > 0
                        || max == 0
                        || want.end.is_none() && self.olds.get(&key).is_some_and(|old| max <= *old)
                });
                is_cut || may_be_late
            };
            if let Some(key) = self.world.lacks(it, self.live[at], is_fine) {
                panic!(
                    "reader {at} wants {:?} and lacks {key}: it has {:?} and {:?} of {:?}",
                    it.want, it.whole, it.cut, self.world.publisher.groups
                );
            }
        }
    }

    /// The publisher refused the track or broke it off, so each reader hears that it ended.
    fn over(&mut self) {
        for name in self.world.manual.clone() {
            self.tell(Input::Unsubscribe(name));
        }
        self.rest();
        for (at, it) in self.follower.readers.iter().enumerate() {
            assert!(
                it.has_left || it.is_over,
                "reader {at} waits for a track that is over: {:?} after {:?}",
                it.want,
                it.whole
            );
        }
        assert!(self.follower.end.is_quiet(), "a stream stays");
    }

    fn end(&mut self) {
        self.world.publisher.end = Some(self.next_key());
        self.rest();
        let next = self.next_key();
        for (at, it) in self.follower.readers.iter().enumerate() {
            if !it.has_left && it.want.is_some() && !it.is_over {
                let (want, whole) = (it.want, it.whole.clone());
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
        assert!(self.follower.end.is_quiet(), "a stream stays");
    }
}

/// What the application does by hand: it subscribes, or changes such a subscription or leaves it, and maybe opens another one right after.
fn others(random: &mut Random, manual: &BTreeSet<u64>, near: u64) -> Vec<Input> {
    let mut inputs = Vec::new();
    let end = (random.one_in(3)).then(|| 1 + random.below(near + 4));
    let priority = random.below(3) as i8;
    let all: Vec<u64> = manual.iter().copied().collect();
    let mut count = all.len();
    if let Some(it) = random.pick(&all)
        && (count == 3 || random.one_in(2))
    {
        if random.one_in(2) {
            inputs.push(Input::Update(it, priority, end));
        } else {
            inputs.push(Input::Unsubscribe(it));
            count -= 1;
        }
        if random.one_in(2) {
            return inputs;
        }
    }
    if count < 3 {
        let start = match random.below(4) {
            0 => Begin::Oldest,
            1 => Begin::Newest,
            _ => Begin::At(random.below(near)),
        };
        inputs.push(Input::Subscribe(start, end, priority));
    }
    inputs
}

fn run(seed: u64, scene: Scene) {
    let mut run = Run::new(seed, scene);
    for _ in 0..3 {
        for _ in 0..run.random.below(150) {
            run.step();
            if run.world.over.is_some() {
                break;
            }
        }
        run.rest();
        if run.world.over.is_some() {
            return run.over();
        }
        if scene.loses != Loses::Anything {
            run.check();
        }
        // Before the first group nobody knows yet where a range of the newest ones starts.
        let newest = (!run.world.publisher.groups.is_empty()).then(|| run.next_key());
        run.live.fill(newest);
    }
    run.end();
}

/// So many random runs, each of which says its seed if it fails. `SEED` picks one, and has it say all that happens. `FROM` is the first.
fn runs(scene: Scene) {
    runs_of(|seed| run(seed, scene));
}

fn runs_of(run: impl Fn(u64) + std::panic::RefUnwindSafe) {
    if let Ok(seed) = std::env::var("SEED") {
        return run(seed.parse().unwrap());
    }
    let count = if cfg!(miri) {
        1
    } else if cfg!(debug_assertions) || option_env!("SNEK_SMOKE").is_some() {
        200
    } else {
        2000
    };
    let count = std::env::var("RUNS").map_or(count, |it| it.parse().unwrap());
    let first: u64 = std::env::var("FROM").map_or(0, |it| it.parse().unwrap());
    for seed in first..first + count {
        let found = std::panic::catch_unwind(|| run(seed));
        assert!(found.is_ok(), "SEED={seed}");
    }
}

/// More than all groups need.
const LARGE: u64 = 1 << 20;
/// Room for a few groups.
const SMALL: u64 = 1 << 11;

#[test]
fn readers_get_what_they_want() {
    runs(Scene {
        loses: Loses::Nothing,
        ends: Ends::Nobody,
        has_others: false,
        capacity: LARGE,
    });
}

/// What a subscription doesn't bring, another does.
#[test]
fn readers_get_what_was_lost() {
    runs(Scene {
        loses: Loses::Once,
        ends: Ends::Nobody,
        has_others: false,
        capacity: LARGE,
    });
}

/// The same if the application follows the track by another subscription.
#[test]
fn readers_go_on_with_another_subscription() {
    runs(Scene {
        loses: Loses::Once,
        ends: Ends::Switch,
        has_others: false,
        capacity: LARGE,
    });
}

#[test]
fn nobody_waits_for_what_is_lost_for_good() {
    runs(Scene {
        loses: Loses::Anything,
        ends: Ends::Nobody,
        has_others: false,
        capacity: LARGE,
    });
}

#[test]
fn nobody_waits_for_a_peer_that_breaks_off() {
    runs(Scene {
        loses: Loses::Anything,
        ends: Ends::Refuse,
        has_others: false,
        capacity: SMALL,
    });
}

#[test]
fn readers_get_on_with_little_room() {
    runs(Scene {
        loses: Loses::Anything,
        ends: Ends::Nobody,
        has_others: false,
        capacity: SMALL,
    });
}

/// Whatever else brings the track: a group that comes twice counts once, and one subscription's end costs the readers nothing.
#[test]
fn readers_get_what_they_want_besides_others() {
    runs(Scene {
        loses: Loses::Nothing,
        ends: Ends::Nobody,
        has_others: true,
        capacity: LARGE,
    });
}

#[test]
fn readers_get_what_was_lost_besides_others() {
    runs(Scene {
        loses: Loses::Once,
        ends: Ends::Switch,
        has_others: true,
        capacity: LARGE,
    });
}

#[test]
fn nobody_waits_besides_others() {
    runs(Scene {
        loses: Loses::Anything,
        ends: Ends::Refuse,
        has_others: true,
        capacity: SMALL,
    });
}
