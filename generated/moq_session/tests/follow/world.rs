//! An endpoint that follows a track, its readers, and the transport between it and a [`Publisher`].

use super::publisher::{Lane, Publisher, byte};
use moq_session::{Endpoint, Event, Limits, Reader, Since, Step, Stream, Track, Wish};
use std::collections::{BTreeMap, BTreeSet};

/// What an endpoint and its application are told.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Input {
    Accept,
    Recv(u64, Vec<u8>),
    Fin(u64),
    Reset(u64, u32),
    Wrote(u64),
    /// A reader comes, from this group on.
    Come(Option<u64>, Option<Want>),
    /// The one with this number wants something else, or nothing.
    Change(usize, Option<Want>),
    Leave(usize),
    /// It reads all that is there.
    Read(usize),
    Advance(u64),
    Unfollow,
    Follow(Option<u64>),
}

/// A [`Wish`] that a model can compare.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum From {
    Oldest,
    Time(u64),
    /// How far behind the newest group, and how late, in milliseconds.
    Live(Option<u64>, Option<u64>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Want {
    pub from: From,
    pub end: Option<u64>,
    pub priority: i8,
    pub is_ascending: bool,
}

impl Want {
    pub const ALL: Want = Want {
        from: From::Oldest,
        end: None,
        priority: 0,
        is_ascending: false,
    };

    pub fn max(&self) -> Option<u64> {
        match self.from {
            From::Live(_, max) => max,
            _ => None,
        }
    }

    fn wish(self) -> Wish {
        let start = match self.from {
            From::Oldest => Since::Oldest,
            From::Time(at) => Since::Time(at),
            From::Live(min, max) => Since::Live { min, max },
        };
        Wish {
            start,
            end: self.end,
            priority: self.priority,
            is_ascending: self.is_ascending,
        }
    }
}

/// A reader, and what it got.
pub struct Reading {
    reader: Reader,
    pub want: Option<Want>,
    /// The groups that it got whole, and the one that it is in.
    pub whole: Vec<u64>,
    /// Where it is there isn't known once its front is gone.
    pub inside: Option<(u64, Option<usize>)>,
    /// Those that ended early.
    pub cut: Vec<u64>,
    pub is_over: bool,
    pub has_left: bool,
    /// It goes on after this group, unless it lost some since.
    pub next: Option<u64>,
    /// The group that it was in as it didn't want it.
    unwanted: Option<u64>,
    /// Since it wants what it does, it gets all from this group on. `None` as long as nobody can tell.
    pub since: Option<u64>,
}

impl Reading {
    fn took(&mut self, key: u64) {
        self.next = Some(key);
        self.since = self.since.or(self.next);
    }
}

pub struct Follower {
    pub end: Endpoint,
    pub track: Track,
    streams: BTreeMap<u64, Stream>,
    pub readers: Vec<Reading>,
}

impl Follower {
    pub fn new(capacity: u64, limits: Limits) -> Follower {
        let mut end = Endpoint::with_limits(capacity, 64, 4096, limits);
        let track = end.open_track().expect("room");
        assert!(end.follow("a", None, "v", track, None));
        Follower {
            end,
            track,
            streams: BTreeMap::new(),
            readers: Vec::new(),
        }
    }

    /// Gives how many bytes it took, or the name of a stream.
    pub fn tell(&mut self, input: &Input) -> Option<u64> {
        match input {
            Input::Accept => {
                let stream = self.end.accept(false)?;
                self.streams.insert(stream.serial(), stream);
                return Some(stream.serial());
            }
            Input::Recv(name, bytes) => {
                return Some(self.end.recv(self.streams[name], bytes) as u64);
            }
            Input::Fin(name) => self.end.fin(self.streams[name]),
            Input::Reset(name, code) => self.end.reset(self.streams[name], *code),
            Input::Wrote(name) => {
                let count = self.end.bytes(self.streams[name]).len();
                self.end.wrote(self.streams[name], count);
            }
            Input::Come(start, want) => {
                let reader = self.end.open_reader(self.track, *start).expect("room");
                self.end.ask(reader, want.map(Want::wish));
                self.readers.push(Reading {
                    reader,
                    want: *want,
                    whole: Vec::new(),
                    inside: None,
                    cut: Vec::new(),
                    is_over: false,
                    has_left: false,
                    next: *start,
                    unwanted: None,
                    since: *start,
                });
            }
            Input::Change(at, want) => {
                let it = &mut self.readers[*at];
                self.end.ask(it.reader, want.map(Want::wish));
                // Once nobody wants the rest of a group that it is in, that may not come.
                let has = |want: &Option<Want>, key| {
                    want.is_some_and(|it| it.end.is_none_or(|end| key <= end))
                };
                if let Some((key, _)) = it
                    .inside
                    .filter(|(key, _)| !has(&it.want, *key) || !has(want, *key))
                {
                    it.unwanted = Some(key);
                }
                it.since = match it.inside {
                    // Unless it went on past others meanwhile, which it didn't want either.
                    Some((key, _)) if it.unwanted == Some(key) => it.next.map(|_| key + 1),
                    _ => it.next,
                };
                it.want = *want;
                it.is_over = false;
            }
            Input::Leave(at) => {
                self.end.close_reader(self.readers[*at].reader);
                self.readers[*at].has_left = true;
            }
            Input::Read(at) => self.read(*at),
            Input::Advance(now) => self.end.advance(*now),
            Input::Unfollow => self.end.unfollow(self.track),
            Input::Follow(resume) => assert!(self.end.follow("a", None, "v", self.track, *resume)),
        }
        None
    }

    /// What a new reader finds at each key, to say why another one waits.
    pub fn finds(&mut self, keys: std::ops::Range<u64>) -> String {
        let mut found = String::new();
        for key in keys {
            let reader = self.end.open_reader(self.track, Some(key)).expect("room");
            found += &format!("{key}: {:?} ", self.end.poll(reader, 0));
            self.end.close_reader(reader);
        }
        found
    }

    fn read(&mut self, at: usize) {
        let it = &mut self.readers[at];
        if it.has_left {
            return;
        }
        for _ in 0..100_000 {
            let step = self.end.poll(it.reader, 0);
            if std::env::var("SEED").is_ok() {
                match step {
                    Step::Wait => {}
                    Step::Group(key) => println!("  reader {at} is in {key}"),
                    Step::Chunk { len, left } => println!("  reader {at} has {len}, {left} left"),
                    Step::Finished(key) => println!("  reader {at} finished {key}"),
                    Step::Cut(key) => println!("  reader {at} is cut in {key}"),
                    Step::Lost => println!("  reader {at} lost some"),
                    Step::End => println!("  reader {at} is through"),
                }
            }
            match step {
                Step::Wait => return,
                Step::End => {
                    it.is_over = true;
                    return;
                }
                Step::Lost => {
                    it.next = None;
                    if let Some((_, count)) = &mut it.inside {
                        *count = None;
                    }
                }
                Step::Group(key) => {
                    if let Some((cut, _)) = it.inside {
                        // Its stream broke off while the reader was in it.
                        it.cut.push(cut);
                    }
                    it.took(key);
                    it.inside = Some((key, Some(0)));
                }
                Step::Chunk { .. } => {
                    let Some((key, Some(count))) = it.inside.as_mut() else {
                        continue;
                    };
                    for byte_ in self.end.chunk(it.reader).expect("it is there") {
                        assert_eq!(
                            *byte_,
                            byte(*key, *count),
                            "group {key} has another byte at {count}"
                        );
                        *count += 1;
                    }
                }
                Step::Finished(key) => {
                    let inside = it.inside.take().expect("it is in a group");
                    it.next = Some(key + 1);
                    if inside.1.is_none() {
                        it.cut.push(key);
                        continue;
                    }
                    assert!(
                        it.whole.last().is_none_or(|last| *last < key),
                        "{key} after {:?}",
                        it.whole
                    );
                    it.whole.push(key);
                }
                Step::Cut(key) => {
                    it.inside = None;
                    it.next = Some(key + 1);
                    it.cut.push(key);
                }
            }
        }
        panic!("a reader finds more and more");
    }
}

/// A stream to the subscriber.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum At {
    /// The answers to one of its streams.
    Answer(u64),
    /// That of a group.
    Group(usize),
}

/// Everything but the endpoint.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct World {
    pub publisher: Publisher,
    /// What the endpoint calls the groups' streams that it accepted.
    names: Vec<u64>,
    /// Those of which it takes no more now.
    held: BTreeSet<At>,
    /// The endpoint's own streams with one direction.
    alone: BTreeSet<u64>,
    /// The transport takes nothing of what the endpoint has to write, and which streams wait for that.
    pub is_stuck: bool,
    waiting: BTreeSet<u64>,
    /// What it was told, if that is kept.
    pub told: Option<Vec<Input>>,
    pub over: Option<u32>,
    pub closed: Option<u32>,
}

impl World {
    pub fn tell(&mut self, follower: &mut Follower, input: Input) -> Option<u64> {
        let found = follower.tell(&input);
        if let Some(told) = &mut self.told {
            told.push(input);
        }
        self.drive(follower);
        found
    }

    /// Does what the endpoint asks for.
    pub fn drive(&mut self, follower: &mut Follower) {
        for _ in 0..100_000 {
            match follower.end.next() {
                Event::Busy => {}
                Event::Idle => return,
                Event::Open {
                    stream, is_bidi, ..
                } => {
                    follower.streams.insert(stream.serial(), stream);
                    if is_bidi {
                        self.publisher.open(stream.serial());
                    } else {
                        self.alone.insert(stream.serial());
                    }
                }
                Event::Write(stream) => {
                    self.waiting.insert(stream.serial());
                    self.write(follower);
                }
                Event::Finish(stream) => self.publisher.close(stream.serial(), Ok(())),
                Event::Reset(stream, code) => self.publisher.close(stream.serial(), Err(code)),
                Event::Stop(stream, _) => {
                    let lane = match self.names.iter().position(|it| *it == stream.serial()) {
                        Some(at) => {
                            self.publisher.stopped(at);
                            &mut self.publisher.sent[at]
                        }
                        None => {
                            // It hears no answer any more, so the subscription is over.
                            for sub in self
                                .publisher
                                .subs
                                .iter_mut()
                                .filter(|it| it.stream == stream.serial())
                            {
                                sub.is_over = true;
                            }
                            self.publisher
                                .answers
                                .get_mut(&stream.serial())
                                .expect("it is open")
                        }
                    };
                    lane.is_over = true;
                    lane.bytes.clear();
                }
                Event::Read(stream) => {
                    let at = match self.names.iter().position(|it| *it == stream.serial()) {
                        Some(at) => At::Group(at),
                        None => At::Answer(stream.serial()),
                    };
                    self.held.remove(&at);
                }
                Event::Over(_, code) => {
                    assert!(self.over.replace(code).is_none(), "it ended twice")
                }
                Event::Close(code) => self.closed = Some(code),
                Event::Setup(_) => {}
                _ => panic!("nobody asked for that"),
            }
        }
        panic!("the endpoint is busy for good");
    }

    /// Takes what the endpoint has to write, unless it `is_stuck`.
    pub fn write(&mut self, follower: &mut Follower) {
        let held: Vec<u64> = (self.waiting.iter().copied())
            .filter(|it| !self.is_stuck || self.alone.contains(it))
            .collect();
        for name in held {
            self.waiting.remove(&name);
            loop {
                let bytes = follower.end.bytes(follower.streams[&name]).to_vec();
                self.publisher.write(name, &bytes);
                let input = Input::Wrote(name);
                follower.tell(&input);
                if let Some(told) = &mut self.told {
                    told.push(input);
                }
                if bytes.is_empty() {
                    break;
                }
            }
        }
    }

    /// The streams that have something for the endpoint.
    pub fn full(&self) -> Vec<At> {
        let has_more =
            |it: &Lane| !it.is_over && (!it.bytes.is_empty() || it.fin || it.reset.is_some());
        let answers = self.publisher.answers.iter().filter(|it| has_more(it.1));
        let groups = self
            .publisher
            .sent
            .iter()
            .enumerate()
            .filter(|it| has_more(it.1));
        answers
            .map(|it| At::Answer(*it.0))
            .chain(groups.map(|it| At::Group(it.0)))
            .filter(|it| !self.held.contains(it))
            .collect()
    }

    fn lane(&mut self, at: At) -> &mut Lane {
        match at {
            At::Answer(name) => self.publisher.answers.get_mut(&name).expect("it is open"),
            At::Group(at) => &mut self.publisher.sent[at],
        }
    }

    /// Lets `most` bytes of a stream arrive, or its end. False if the endpoint has no room for the stream.
    pub fn deliver(&mut self, follower: &mut Follower, at: At, most: usize) -> bool {
        let name = match at {
            At::Answer(name) => name,
            At::Group(at) => {
                while self.names.len() <= at {
                    let Some(name) = follower.tell(&Input::Accept) else {
                        return false;
                    };
                    if let Some(told) = &mut self.told {
                        told.push(Input::Accept);
                    }
                    self.names.push(name);
                }
                self.names[at]
            }
        };
        let lane = self.lane(at);
        if lane.bytes.is_empty() {
            lane.is_over = true;
            let input = match lane.reset {
                Some(code) => Input::Reset(name, code),
                None => Input::Fin(name),
            };
            self.tell(follower, input);
            return true;
        }
        let count = lane.bytes.len().min(most);
        let bytes = lane.bytes[..count].to_vec();
        self.held.insert(at);
        let input = Input::Recv(name, bytes);
        let taken = follower.tell(&input).expect("it says so") as usize;
        if let Some(told) = &mut self.told {
            told.push(input);
        }
        self.lane(at).bytes.drain(..taken);
        if taken == count {
            self.held.remove(&at);
        }
        self.drive(follower);
        true
    }

    /// Whether the endpoint has no stream left that the publisher knows of.
    pub fn is_quiet(&self) -> bool {
        self.waiting.is_empty() && self.full().is_empty() && self.publisher.unread().is_empty()
    }
}
