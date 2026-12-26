//! A peer of plain bytes asks moq-net's publisher and ours for the same ranges of the same track, and changes them. Both have to say
//! the same of each group, at the same time. Time is tokio's, and passes at once when nobody has anything to do.

use super::common::during;
use super::driver::Driver;
use super::port::VERSION;
use super::session_wire::{
    Anchor, Answer, Asked, Edge, Edit, Slice, Why, answers, slice, subscribe, update,
};
use moq_net::frame::Frame;
use moq_net::transport::Error as _;
use moq_net::transport::memory;
use moq_net::transport::poll::{RecvStream as _, SendOptions, SendStream as _, Session as _};
use moq_net::{Server, Session, Timescale, Timestamp, Version, cache, group, origin, track};
use moq_session::{
    Config, Endpoint, Group, Identity, Info, Limits, Origin, Probing, RangeLimits, Rights, Track,
};
use std::collections::{BTreeMap, BTreeSet};
use std::future::poll_fn;
use std::task::Poll;
use std::time::Duration;

/// How many milliseconds a step takes that isn't about time. A few of moq-net's words come after a pause.
const PAUSE: u64 = 10;

const CANCEL: u32 = 0x1;
const NOT_FOUND: u32 = 0x33;
const OLD: u32 = 0x34;
const EVICTED: u32 = 0x35;

type Sender = <memory::Session as moq_net::transport::poll::Session>::SendStream;
type Receiver = <memory::Session as moq_net::transport::poll::Session>::RecvStream;

/// What happens at the publisher, or what the peer says.
#[derive(Clone, Debug)]
enum Step {
    /// A whole group.
    Put(u64),
    /// A group with one frame, which goes on.
    Begin(u64),
    /// Another frame of it.
    Frame(u64),
    Finish(u64),
    /// The next whole group, which goes until the second time, or a group that is open and ends there. Only on a track with times.
    Span(u64, u64),
    /// Nobody gets the rest of it.
    Abort(u64),
    /// These groups never come, and the publisher says so.
    Gap(u64, u64),
    /// So many milliseconds pass.
    Wait(u64),
    End,
    Update(Edit),
    Fin,
}

impl Step {
    fn time(&self) -> u64 {
        if let Step::Wait(time) = self {
            *time
        } else {
            PAUSE
        }
    }
}

/// How a stream ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Over {
    Fin,
    Reset(u32),
    /// The connection is closed.
    Closed,
}

/// What has come of one of the publisher's streams.
struct Incoming {
    stream: Receiver,
    bytes: Vec<u8>,
    over: Option<Over>,
}

impl Incoming {
    fn new(stream: Receiver) -> Incoming {
        Incoming {
            stream,
            bytes: Vec::new(),
            over: None,
        }
    }

    fn read(&mut self) {
        while self.over.is_none() {
            match self
                .stream
                .poll_read_chunk(&kio::Waiter::noop(), usize::MAX)
            {
                Poll::Ready(Ok(Some(it))) => self.bytes.extend(it),
                Poll::Ready(Ok(None)) => self.over = Some(Over::Fin),
                Poll::Ready(Err(it)) => {
                    self.over = Some(it.stream_error().map_or(Over::Closed, Over::Reset));
                }
                Poll::Pending => return,
            }
        }
    }
}

/// The peer.
struct Peer {
    session: memory::Session,
    ask: Sender,
    answers: Incoming,
    streams: Vec<Incoming>,
}

fn write(stream: &mut Sender, bytes: &[u8]) {
    let written = stream.poll_write(&kio::Waiter::noop(), bytes);
    assert!(matches!(written, Poll::Ready(Ok(count)) if count == bytes.len()));
}

impl Peer {
    /// It says its SETUP.
    fn greet(session: &memory::Session) {
        let opened = session.poll_open_uni(&kio::Waiter::noop(), SendOptions::default());
        let Poll::Ready(Ok(mut setup)) = opened else {
            unreachable!("there is no limit")
        };
        write(&mut setup, &[1, 1, 0]);
        setup.finish().unwrap();
    }

    fn new(session: memory::Session, ranges: &[Asked]) -> Peer {
        let opened = session.poll_open_bi(&kio::Waiter::noop(), SendOptions::default());
        let Poll::Ready(Ok((mut ask, answers))) = opened else {
            unreachable!("there is no limit")
        };
        write(&mut ask, &subscribe(3, "a", "v", ranges));
        Peer {
            session,
            ask,
            answers: Incoming::new(answers),
            streams: Vec::new(),
        }
    }

    fn read(&mut self) {
        while let Poll::Ready(Ok(it)) = self.session.poll_accept_uni(&kio::Waiter::noop()) {
            self.streams.push(Incoming::new(it));
        }
        self.answers.read();
        for it in &mut self.streams {
            it.read();
        }
    }

    fn said(&self) -> Said {
        let mut said = Said {
            over: self.answers.over,
            ..Said::default()
        };
        for it in answers(&self.answers.bytes) {
            match it {
                Answer::Start(id, start, edge) => {
                    let before = said.starts.insert(id, (start, edge));
                    said.check(before.is_none(), || format!("a second START for {id}"));
                }
                Answer::End(end) => {
                    said.check(said.end.is_none(), || "a second END".to_string());
                    said.end = Some(end);
                }
                Answer::Lost(why, from, end) => {
                    said.check(!said.starts.is_empty(), || {
                        "a name before the first START".to_string()
                    });
                    for key in from..end {
                        // The first word counts.
                        if let Some(before) = said.lost.get(&key) {
                            let twice = format!("{key} is lost twice: {before:?} {why:?}");
                            said.repeats.get_or_insert(twice);
                        } else {
                            said.lost.insert(key, why);
                        }
                    }
                }
            }
        }
        for it in self
            .streams
            .iter()
            .filter(|it| it.bytes.first() == Some(&0))
        {
            if let Some(slice) = slice(&it.bytes) {
                said.check(slice.subscription == 3, || "another's group".to_string());
                let key = slice.key;
                if said.streams.contains_key(&key) {
                    said.repeats.get_or_insert(format!("{key} has two streams"));
                } else {
                    said.streams.insert(key, (slice, it.over));
                }
            }
        }
        said
    }
}

/// All that a publisher said so far.
#[derive(Clone, Debug, Default)]
struct Said {
    starts: BTreeMap<u64, (Option<u64>, Edge)>,
    end: Option<u64>,
    lost: BTreeMap<u64, Why>,
    streams: BTreeMap<u64, (Slice, Option<Over>)>,
    over: Option<Over>,
    /// The first rule that it broke, whatever the other one says.
    broken: Option<String>,
    /// A group that it named a second time, or gave another stream.
    repeats: Option<String>,
}

impl Said {
    fn check(&mut self, is_right: bool, what: impl FnOnce() -> String) {
        if !is_right && self.broken.is_none() {
            self.broken = Some(what());
        }
    }

    /// Its streams, without what the draft leaves to a publisher.
    fn sent(&self) -> BTreeMap<u64, (Slice, Option<Over>)> {
        let mut streams = self.streams.clone();
        for (slice, over) in streams.values_mut() {
            // Nobody has to say how far the next group is.
            slice.end = slice.end.map(|_| slice.key + 1);
            // Whoever lost a group may say why, or not.
            if let Some(Over::Reset(CANCEL | NOT_FOUND | EVICTED)) = over {
                *over = Some(Over::Reset(CANCEL));
            }
        }
        streams
    }

    /// Whether some range has this group. None is at the track's end or after it. `ends` are those of all ranges.
    fn has(&self, key: u64, ends: &[u64]) -> bool {
        let is_in = |(id, (start, _)): (&u64, &(Option<u64>, Edge))| {
            start.is_some_and(|it| it <= key) && key < ends[*id as usize]
        };
        self.end.is_none_or(|end| key < end) && self.starts.iter().any(is_in)
    }

    fn is_cut(&self, key: u64) -> bool {
        matches!(self.streams.get(&key), Some((_, Some(Over::Reset(_)))))
    }

    /// Whether the stream of a group said that this key is in its time. moq-net may name such a key as well.
    fn is_covered(&self, key: u64) -> bool {
        let group = self.streams.range(..key).next_back();
        group.is_some_and(|(_, (slice, _))| slice.end.is_some_and(|end| key < end))
    }

    /// The first group of a range that isn't lost, of those that were `made`. Of the others, one may owe what the other said already.
    fn first(&self, id: u64, ends: &[u64], made: &BTreeSet<u64>) -> Option<u64> {
        let end = ends[id as usize].min(self.end.unwrap_or(u64::MAX));
        let mut all = made.range(self.starts.get(&id)?.0?..);
        let first = all.find(|it| !self.lost.contains_key(it) && !self.is_cut(**it))?;
        Some(*first).filter(|it| *it < end)
    }

    /// Takes our word for what the two judge differently: with `joins`, whether a group that was too old where a live range starts
    /// before the newest group is lost for good, and what comes of the `late` groups, which weren't there after an update, when there was a newer one.
    /// With `changes`, there were updates of several ranges, and whether that makes a group too old that is under way.
    /// Each is still needed with moq at e5e2533b. Those without an issue beside them aren't reported.
    fn agree(
        &mut self,
        ours: &Said,
        ends: &[u64],
        (joins, changes): (bool, bool),
        late: &BTreeSet<u64>,
    ) {
        for (key, (_, over)) in &self.streams {
            // At the end they name some groups that they sent, too: https://github.com/moq-dev/moq/issues/13861
            if *over == Some(Over::Fin) {
                self.lost.remove(key);
            }
        }
        for (key, its) in &ours.streams {
            let is_cut = |it: &(Slice, Option<Over>)| it.0.end.is_none() && it.1 == Some(Over::Fin);
            // Of several ranges, they may end one where a range ends that has no group, or go on behind the end of the only one that
            // has it: https://github.com/moq-dev/moq/issues/13864
            let is_other = self.streams.get(key).is_some_and(|their| {
                ends.len() > 1
                    && (is_cut(their) && its.0.frames.starts_with(&their.0.frames)
                        || is_cut(its) && their.0.frames.starts_with(&its.0.frames))
            });
            if is_other {
                self.streams.insert(*key, its.clone());
            }
        }
        for (key, its) in ours.streams.iter().filter(|_| changes) {
            let is_old = |it: Option<&(Slice, Option<Over>)>| {
                it.is_some_and(|(_, over)| *over == Some(Over::Reset(OLD)))
            };
            if is_old(Some(its)) || is_old(self.streams.get(key)) {
                self.streams.insert(*key, its.clone());
                // The name goes with the stream: they may name a group that they reset, which we may send whole.
                self.lost.remove(key);
                if let Some(why) = ours.lost.get(key) {
                    self.lost.insert(*key, *why);
                }
            }
        }
        for (key, why) in &ours.lost {
            // A joined range starts behind these and doesn't name them, https://github.com/moq-dev/moq/issues/13863, so that another
            // range may have them sent, or named for another reason once the track ends.
            let is_old = joins && matches!(why, Why::Old(_)) && !ours.streams.contains_key(key);
            if is_old {
                self.streams.remove(key);
                self.lost.insert(*key, *why);
            }
        }
        for key in late {
            // After a mere retune they say nothing of one, unless an update or the end has them look again.
            if ours.streams.contains_key(key)
                && matches!(self.lost.get(key), Some(Why::Drop | Why::Old(_)))
            {
                self.lost.remove(key);
            }
            if !self.streams.contains_key(key) && !self.lost.contains_key(key) {
                self.streams
                    .extend(ours.streams.get(key).map(|it| (*key, it.clone())));
                self.lost.extend(ours.lost.get(key).map(|it| (*key, *it)));
            }
        }
        let has_ended = self.end.is_some() && ours.end.is_some();
        let is_cut = |it: &Said| matches!(it.over, Some(Over::Reset(_)));
        let is_empty = self.starts.values().any(|(start, _)| start.is_none());
        if (is_empty || !late.is_empty()) && !has_ended && !is_cut(self) && !is_cut(ours) {
            // They don't wait for late groups, and we do. But they wait on once a range has no group:
            // https://github.com/moq-dev/moq/issues/13865
            (self.end, self.over) = (ours.end, ours.over);
        }
    }

    /// Whether ours, the `other`, sent the same as they did. moq-net sends a whole group where another range `may` have it, and we go by where that one really starts.
    fn is_sent(&self, other: &Said, may: bool) -> bool {
        let (theirs, ours) = (self.sent(), other.sent());
        let is_part = |(slice, over): &(Slice, Option<Over>)| {
            slice.first > 0 || slice.end.is_none() && *over == Some(Over::Fin)
        };
        theirs.keys().eq(ours.keys())
            && theirs
                .iter()
                .zip(ours.values())
                .all(|((_, their), our)| their == our || may && their.0.first == 0 && is_part(our))
    }

    /// Whether ours says the same as theirs, given which groups were `made` and not aborted. Until the last step one of them may still owe the other's words: where a range starts whose first
    /// group isn't there, and what is lost.
    fn is_like(
        &self,
        other: &Said,
        ends: &[u64],
        made: &BTreeSet<u64>,
        may: bool,
        is_last: bool,
    ) -> bool {
        let starts = (0..ends.len() as u64).all(|id| {
            let both = (self.starts.get(&id), other.starts.get(&id));
            let (first, their) = (self.first(id, ends, made), other.first(id, ends, made));
            match both {
                (Some((start, edge)), Some((other_start, other))) => {
                    // The first of them had no group there yet, or they said it only once that group came, as nobody answers what
                    // they ask for.
                    let is_early = first.is_none_or(|it| edge.group() < Some(it))
                        || other.group() <= edge.group();
                    let is_same = first == their || !is_last && start == other_start;
                    is_same && (edge == other || is_early)
                }
                _ => !is_last || first == their,
            }
        });
        let mut keys = self.lost.keys().chain(other.lost.keys());
        let lost = keys.all(|key| match (self.lost.get(key), other.lost.get(key)) {
            // A reset may take the group's name with it, so one may say it again.
            _ if self.is_cut(*key) => true,
            // One that never came may have been too old before its publisher gave it up, or after that.
            (Some(Why::Old(_)), Some(_)) | (Some(_), Some(Why::Old(_))) if !made.contains(key) => {
                true
            }
            (Some(why), Some(other)) => why == other,
            (Some(_), None) => !is_last || other.is_covered(*key) || !other.has(*key, ends),
            _ => !is_last || self.is_covered(*key) || !self.has(*key, ends),
        });
        starts
            && lost
            && self.is_sent(other, may)
            && (self.end, self.over) == (other.end, other.over)
    }
}

/// moq-net's publisher, or ours.
enum Side {
    Theirs {
        requests: Option<track::Requests>,
        track: Option<track::Producer>,
        finished: Option<track::Finished>,
        groups: BTreeMap<u64, group::Producer>,
        /// Which were made or declared as gaps.
        known: BTreeSet<u64>,
        /// Before which key all groups are that were made.
        next: u64,
        /// What readers miss. Nobody else has it.
        misses: Vec<track::FillGroups>,
        /// The last poll's. `kio` wakes nobody whose waiter is gone.
        waiter: kio::Waiter,
        is_timed: bool,
        _origin: (origin::Producer, origin::Route, Session),
    },
    Ours {
        driver: Box<Driver>,
        track: Track,
        groups: BTreeMap<u64, Group>,
        is_timed: bool,
    },
}

/// The frames of a group are all of this size.
fn payload(key: u64) -> Vec<u8> {
    vec![key as u8; 3]
}

/// With times, a group's frames are all at the time that it starts at.
fn frame(key: u64, is_timed: bool) -> Frame {
    let time = if is_timed {
        Timestamp::new(key, Timescale::new(1000).unwrap()).unwrap()
    } else {
        Timestamp::unscaled(key)
    };
    Frame::new(time, payload(key))
}

impl Side {
    async fn theirs(is_timed: bool) -> (Side, memory::Session) {
        // By default its cache gives up an open group that nobody touched for 30 s, and asks for the rest of it again. Our tracks keep theirs.
        let mut config = origin::Config::default();
        config.pool = cache::Pool::new(cache::Config::default());
        let (origin, driver) = origin::Producer::new(config);
        tokio::spawn(moq_net::clock::run(driver));
        let route = origin.route("a", origin::RouteOptions::hidden()).unwrap();
        let mut info = track::Info::default().with_max_age(None);
        if is_timed {
            info = info.with_timescale(Timescale::new(1000).unwrap());
        }
        let track = route.broadcast().create_track("v", info).unwrap();
        route.announce().unwrap();
        let version: Version = VERSION.parse().unwrap();
        let mut config = memory::Config::default();
        config.protocol = Some(version.alpn().to_string());
        let (transport, peer) = memory::pair(config);
        Peer::greet(&peer);
        let server = Server::new()
            .with_versions(version.into())
            .with_publisher(origin.consume());
        let (session, driver) = server.accept(kio::clock::now(), transport).await.unwrap();
        tokio::spawn(moq_net::clock::run(driver));
        let side = Side::Theirs {
            requests: Some(track.requests()),
            track: Some(track),
            finished: None,
            groups: BTreeMap::new(),
            known: BTreeSet::new(),
            next: 0,
            misses: Vec::new(),
            waiter: kio::Waiter::noop(),
            is_timed,
            _origin: (origin, route, session),
        };
        (side, peer)
    }

    fn ours(is_timed: bool) -> (Side, memory::Session) {
        let config = Config {
            limits: Limits {
                streams: 256,
                groups: 32,
            },
            ranges: RangeLimits::new(),
            is_client: false,
            takes_tokens: false,
            probing: Probing::None,
            origin: Origin::new(7),
        };
        let mut endpoint =
            Endpoint::with_config(1 << 22, 64, 1024, config, Rights::all(), None, None);
        let track = endpoint.open_track().unwrap();
        let identity = Identity::named("i").unwrap();
        let info = Info {
            timescale: is_timed.then_some(1000),
            ..Info::new()
        };
        assert!(endpoint.publish("a", &identity, "v", info, track));
        let (transport, peer) = memory::pair(memory::Config::default());
        Peer::greet(&peer);
        let side = Side::Ours {
            driver: Box::new(Driver::new(endpoint, transport)),
            track,
            groups: BTreeMap::new(),
            is_timed,
        };
        (side, peer)
    }

    /// Whether it could do that.
    fn act(&mut self, step: &Step) {
        match self {
            Side::Theirs {
                requests,
                track,
                finished,
                groups,
                known,
                next,
                misses,
                is_timed,
                ..
            } => {
                let its = |key: &u64| groups.contains_key(key);
                match step {
                    Step::Put(key) | Step::Begin(key) if !its(key) => {
                        let Some(requests) = requests else { return };
                        let Ok(it) = requests.create_group(frame(*key, *is_timed)) else {
                            return;
                        };
                        known.insert(*key);
                        *next = (key + 1).max(*next);
                        if matches!(step, Step::Put(_)) {
                            it.finish_at(key + 1).unwrap();
                        } else {
                            groups.insert(*key, it);
                        }
                    }
                    Step::Frame(key) => {
                        if let Some(it) = groups.get_mut(key) {
                            let _ = it.write_frame(frame(*key, *is_timed));
                        }
                    }
                    Step::Finish(key) => {
                        if let Some(it) = groups.remove(key) {
                            let _ = it.finish_at(key + 1);
                        }
                    }
                    Step::Span(key, end) => {
                        if let Some(it) = groups.remove(key) {
                            it.finish_at(*end).unwrap();
                        } else if let Some(track) = track {
                            let it = track.append_group(frame(*key, *is_timed)).unwrap();
                            it.finish_at(*end).unwrap();
                            known.extend(*next..*end);
                        }
                        *next = (*end).max(*next);
                        known.extend(*key..*end);
                    }
                    Step::Abort(key) => {
                        if let Some(it) = groups.remove(key) {
                            drop(it);
                            // It is lost for good.
                            if let Some(requests) = requests {
                                let _ = requests.drop_groups(*key..key + 1);
                            }
                        }
                    }
                    Step::Gap(from, end) => {
                        if let Some(requests) = requests {
                            requests.skip_groups(*from..*end);
                            known.extend(*from..*end);
                        }
                    }
                    Step::End => {
                        // It would call the others gaps that were declared.
                        for key in 0..*next {
                            if let Some(requests) =
                                requests.as_ref().filter(|_| !known.contains(&key))
                            {
                                requests.drop_groups(key..key + 1).unwrap();
                            }
                        }
                        *finished = track.take().map(|it| it.finish().unwrap());
                        // Nobody makes what isn't there.
                        *requests = None;
                        misses.clear();
                    }
                    _ => {}
                }
            }
            Side::Ours {
                driver,
                track,
                groups,
                is_timed,
            } => {
                let put = |end: &mut Endpoint, it: Group, key: u64| {
                    let bytes = payload(key);
                    if *is_timed {
                        end.write_at(it, key, &bytes, 0)
                    } else {
                        end.write(it, &bytes, 0)
                    }
                };
                let close = |end: &mut Endpoint, it: Group, key: u64| {
                    if *is_timed {
                        end.finish_at(it, key + 1)
                    } else {
                        end.finish(it)
                    }
                };
                let end = &mut driver.endpoint;
                match step {
                    Step::Put(key) | Step::Begin(key) if !groups.contains_key(key) => {
                        let Some(it) = end.begin(*track, *key) else {
                            return;
                        };
                        assert_eq!(put(end, it, *key), Some(3));
                        if matches!(step, Step::Put(_)) {
                            assert!(close(end, it, *key));
                        } else {
                            groups.insert(*key, it);
                        }
                    }
                    Step::Frame(key) => {
                        if let Some(it) = groups.get(key) {
                            let _ = put(end, *it, *key);
                        }
                    }
                    Step::Finish(key) => {
                        if let Some(it) = groups.remove(key) {
                            close(end, it, *key);
                        }
                    }
                    Step::Span(key, until) => {
                        let it = groups.remove(key).unwrap_or_else(|| {
                            let it = end.append(*track, *key).unwrap();
                            assert_eq!(put(end, it, *key), Some(3));
                            it
                        });
                        assert!(end.finish_at(it, *until));
                    }
                    Step::Abort(key) => {
                        if let Some(it) = groups.remove(key) {
                            end.abort(it);
                        }
                    }
                    Step::Gap(from, to) => end.declare_gap(*track, *from, *to),
                    Step::End => end.finish_track(*track),
                    _ => {}
                }
            }
        }
    }

    /// Until so many milliseconds have passed.
    async fn wait(&mut self, time: u64) {
        let sleep = tokio::time::sleep(Duration::from_millis(time));
        match self {
            Side::Theirs {
                requests,
                misses,
                waiter,
                ..
            } => {
                let mut sleep = std::pin::pin!(sleep);
                loop {
                    let miss = poll_fn(|cx| {
                        let next = kio::Waiter::new(cx.waker().clone());
                        let fill = requests.as_ref().map(|it| it.poll_requested_fill(&next));
                        // Only now may the one before go.
                        *waiter = next;
                        if let Some(Poll::Ready(Ok(Some(it)))) = fill {
                            return Poll::Ready(Some(it));
                        }
                        sleep.as_mut().poll(cx).map(|()| None)
                    })
                    .await;
                    match miss {
                        // No group starts between the newest one before that time and that time.
                        Some(it) if it.is_time_start() => {
                            it.drop_groups(it.floor()..it.start().group + 1)
                        }
                        Some(it) => misses.push(it),
                        None => return,
                    }
                }
            }
            Side::Ours { driver, .. } => during(driver, sleep).await,
        }
    }
}

/// What a peer hears that asks for these ranges after the first steps, after each of the other steps.
async fn play(
    (mut side, session): (Side, memory::Session),
    before: &[Step],
    ranges: &[Asked],
    after: &[Step],
) -> Vec<Said> {
    side.wait(PAUSE).await;
    let mut has_group = false;
    let mut act = |side: &mut Side, step: &Step| {
        if let Step::Put(key) | Step::Begin(key) | Step::Span(key, _) = step
            && !std::mem::replace(&mut has_group, true)
        {
            // Otherwise moq-net takes the lowest for one that may still come, and we take the first for the oldest.
            side.act(&Step::Gap(0, *key));
        }
        side.act(step);
    };
    for it in before {
        act(&mut side, it);
        side.wait(it.time()).await;
    }
    let mut peer = Peer::new(session, ranges);
    side.wait(PAUSE).await;
    peer.read();
    let mut all = vec![peer.said()];
    for it in after {
        match it {
            // A peer may say nothing more after the end.
            Step::Update(edit) if peer.answers.over.is_none() => {
                write(&mut peer.ask, &update(edit))
            }
            Step::Fin => {
                let _ = peer.ask.finish();
            }
            _ => act(&mut side, it),
        }
        side.wait(it.time()).await;
        peer.read();
        all.push(peer.said());
    }
    all
}

fn run<T>(test: impl Future<Output = T>) -> T {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .start_paused(true)
        .build()
        .unwrap();
    runtime.block_on(async {
        let time = Duration::from_secs(3600);
        tokio::time::timeout(time, test)
            .await
            .expect("somebody waits for nothing")
    })
}

/// Both publishers' words after each step.
fn both(case: &Case) -> [Vec<Said>; 2] {
    let Case {
        is_timed,
        before,
        ranges,
        after,
    } = case;
    let theirs = run(async { play(Side::theirs(*is_timed).await, before, ranges, after).await });
    let ours = run(async { play(Side::ours(*is_timed), before, ranges, after).await });
    [theirs, ours]
}

fn puts(keys: impl IntoIterator<Item = u64>) -> Vec<Step> {
    keys.into_iter().map(Step::Put).collect()
}

fn live(priority: i8, max: Option<u64>) -> Asked {
    Asked {
        priority,
        start: Anchor::Live(Some(0), max),
        ..Asked::ALL
    }
}

fn show(said: &Said) -> String {
    let streams: Vec<String> = said
        .streams
        .iter()
        .map(|(key, (it, over))| {
            let end = it.end.map_or(String::new(), |end| format!("..{end}"));
            let (first, count) = (it.first, it.frames.len());
            format!("{key} from {first} {count}{end} {over:?}")
        })
        .collect();
    let Said {
        starts,
        end,
        lost,
        over,
        ..
    } = said;
    format!(
        "{starts:?} end {end:?} over {over:?}\n      lost {lost:?}\n      {}",
        streams.join(", ")
    )
}

#[derive(Clone, Debug)]
struct Case {
    is_timed: bool,
    before: Vec<Step>,
    ranges: Vec<Asked>,
    after: Vec<Step>,
}

impl Case {
    /// All ranges, also those that the updates add.
    fn asked(&mut self) -> impl Iterator<Item = &mut Asked> {
        let added = self.after.iter_mut().filter_map(|it| match it {
            Step::Update(edit) => Some(&mut edit.add),
            _ => None,
        });
        self.ranges.iter_mut().chain(added.flatten())
    }

    /// Whether each step is one that a publisher and a peer may take, and that [`Dice`] would: so a shorter case differs for the same
    /// kind of reason.
    fn is_fair(&self) -> bool {
        let is_live = |it: &Asked| {
            it.end == Anchor::None && matches!(it.start, Anchor::Live(..) | Anchor::Joined(..))
        };
        let mut known = BTreeSet::new();
        let mut open = BTreeSet::new();
        let mut made: BTreeSet<u64> = BTreeSet::new();
        let mut live: BTreeMap<u64, bool> = BTreeMap::new();
        let mut next = 0;
        let mut ask = |live: &mut BTreeMap<u64, bool>, it: &Asked, newest: u64| {
            live.insert(next, is_live(it));
            next += 1;
            match it.start {
                Anchor::Joined(key, _, age) => {
                    key <= newest && (age.is_none() || it.end == Anchor::None)
                }
                Anchor::Live(_, age) => age.is_none() || it.end == Anchor::None,
                _ => true,
            }
        };
        if !self.ranges.iter().all(|it| ask(&mut live, it, 0)) {
            return false;
        }
        let is_fair = self
            .before
            .iter()
            .chain(&self.after)
            .all(|step| match step {
                Step::Put(key) | Step::Begin(key) => {
                    if made.is_empty() {
                        known.extend(0..*key);
                    }
                    if matches!(step, Step::Begin(_)) {
                        open.insert(*key);
                    }
                    made.insert(*key);
                    known.insert(*key)
                }
                Step::Gap(from, end) => (*from..*end).all(|key| known.insert(key)),
                Step::Frame(key) => open.contains(key),
                Step::Finish(key) => open.remove(key),
                // No random case has times.
                Step::Span(..) => false,
                // If the newest group is lost, we join at the one before it, and moq-net after it.
                Step::Abort(key) => open.remove(key) && made.last() > Some(key),
                Step::Update(edit) => {
                    let newest = known.last().copied().unwrap_or(0);
                    let is_removed = edit.remove.iter().all(|id| live.remove(id).is_some());
                    let is_retuned = edit.retune.iter().all(|(id, _, _, age)| {
                        live.get(id)
                            .is_some_and(|is_live| *is_live || age.is_none())
                    });
                    let is_added = edit.add.iter().all(|it| ask(&mut live, it, newest));
                    is_added && is_removed && is_retuned && !live.is_empty()
                }
                Step::Wait(_) | Step::End | Step::Fin => true,
            });
        is_fair && open.is_empty()
    }

    /// The first step after which the two publishers said something else, and what.
    fn differs(&self) -> Option<String> {
        let Case {
            before,
            ranges,
            after,
            ..
        } = self;
        let asked = || {
            let added = after.iter().filter_map(|it| match it {
                Step::Update(edit) => Some(&edit.add),
                _ => None,
            });
            ranges.iter().chain(added.flatten())
        };
        let made = before.iter().chain(after).filter_map(|it| match it {
            Step::Put(key) | Step::Begin(key) | Step::Span(key, _) => Some(*key),
            _ => None,
        });
        let first = made.min();
        let is_lost = |it: &Step| matches!(it, Step::Abort(key) if Some(*key) == first);
        let is_back = |it: &Asked| matches!(it.start, Anchor::Live(min, _) if min != Some(0));
        if before.iter().chain(after).any(is_lost) && asked().any(is_back) {
            // If the first group was aborted, a join that goes back to it may start there, after it or with the next one. The draft
            // doesn't say.
            return None;
        }
        let [mut theirs, ours] = both(self);
        // The draft names or sends each group at most once, so ours has to.
        if let Some(it) = ours.iter().find_map(|it| it.repeats.as_ref()) {
            return Some(format!("ours: {it}"));
        }
        for (name, all) in [("theirs", &theirs), ("ours", &ours)] {
            for (at, it) in all.iter().enumerate() {
                if let Some(broken) = &it.broken {
                    return Some(format!("after {at}, {name}: {broken}\n  {}", show(it)));
                }
            }
        }
        let joins = asked().any(|it| is_back(it) || matches!(it.start, Anchor::Joined(..)));
        let (mut next, mut has_update) = (0, false);
        let (mut known, mut late) = (BTreeSet::new(), BTreeSet::new());
        for it in before.iter().chain(after) {
            match it {
                Step::Put(key) | Step::Begin(key) => {
                    known.insert(*key);
                    next = next.max(key + 1);
                }
                Step::Gap(from, end) => known.extend(*from..*end),
                Step::Span(_, end) => {
                    known.extend(next..*end);
                    next = next.max(*end);
                }
                Step::Update(_) => has_update = true,
                _ => {}
            }
            if has_update {
                late.extend((0..next).filter(|it| !known.contains(it)));
            }
        }
        let changes = asked().count() > 1 && has_update;
        let count = after.len();
        let has = |what: fn(&Step) -> bool| after.iter().any(what);
        // While a group is open, we wait with what may be in it.
        let is_closed = |key: &u64| {
            let mut all = before.iter().chain(after);
            all.any(|it| matches!(it, Step::Finish(it) | Step::Abort(it) | Step::Span(it, _) if it == key))
        };
        let mut all = before.iter().chain(after);
        let is_over = has(|it| matches!(it, Step::End))
            && has(|it| matches!(it, Step::Fin))
            && all.all(|it| !matches!(it, Step::Begin(key) if !is_closed(key)));
        let end = |it: &Asked| match it.end {
            Anchor::At(group, 0) => group,
            Anchor::At(it, _) | Anchor::Time(it) => it + 1,
            _ => u64::MAX,
        };
        let mut ends: Vec<u64> = ranges.iter().map(end).collect();
        for it in after {
            if let Step::Update(edit) = it {
                // Nobody has to answer one that is wanted no more.
                for id in &edit.remove {
                    if let Some(it) = ends.get_mut(*id as usize) {
                        *it = 0;
                    }
                }
                ends.extend(edit.add.iter().map(end));
            }
        }
        for (it, ours) in theirs.iter_mut().zip(&ours) {
            it.agree(ours, &ends, (joins, changes), &late);
        }
        let made = before.iter().chain(after).filter_map(|it| match it {
            Step::Put(key) | Step::Begin(key) | Step::Span(key, _) => Some(*key),
            _ => None,
        });
        let mut made: BTreeSet<u64> = made.collect();
        for it in before.iter().chain(after) {
            if let Step::Abort(key) = it {
                // It may be gone before a range starts there.
                made.remove(key);
            }
        }
        let may = asked().count() > 1;
        let (at, (theirs, ours)) =
            theirs
                .iter()
                .zip(&ours)
                .enumerate()
                .find(|(at, (theirs, ours))| {
                    !theirs.is_like(ours, &ends, &made, may, is_over && *at == count)
                })?;
        let step = at.checked_sub(1).map(|it| &after[it]);
        let (theirs, ours) = (show(theirs), show(ours));
        Some(format!(
            "after {at} {step:?}\n  theirs {theirs}\n  ours {ours}"
        ))
    }
}

/// Each of these is one thing that the draft says, or that moq-net tests.
#[test]
fn we_answer_as_they_do() {
    use Step::*;
    let edit = |remove: &[u64], add: &[Asked]| {
        Update(Edit {
            remove: remove.to_vec(),
            add: add.to_vec(),
            ..Edit::default()
        })
    };
    let from = |start| Asked {
        start,
        ..Asked::ALL
    };
    let within = |start, end| Asked {
        start,
        end,
        ..Asked::ALL
    };
    let cases: Vec<(&str, Vec<Step>, Vec<Asked>, Vec<Step>)> = vec![
        (
            "ranges that overlap",
            puts(0..10),
            vec![
                Asked::groups(0, 3),
                Asked::groups(2, 5),
                Asked::groups(8, 20),
            ],
            vec![Fin, Put(10), End],
        ),
        (
            "a live join",
            puts(0..5),
            vec![live(0, None)],
            vec![Put(5), Put(6), End, Fin],
        ),
        (
            "an empty track, which goes on",
            vec![],
            vec![live(0, None), Asked::ALL],
            vec![Put(3), Put(5), End, Fin],
        ),
        (
            "an empty track, which ends",
            vec![],
            vec![live(0, None), Asked::ALL],
            vec![End, Fin],
        ),
        (
            "groups that aren't there yet",
            vec![],
            vec![Asked::groups(2, 4)],
            vec![Put(1), Put(2), Put(6), End, Fin],
        ),
        (
            "gaps that nobody declared",
            puts([0, 1, 5]),
            vec![Asked::ALL],
            vec![Put(3), Put(8), End, Fin],
        ),
        (
            "gaps that were declared",
            vec![Put(0), Gap(1, 4), Put(4)],
            vec![Asked::ALL],
            vec![Gap(5, 7), Put(7), End, Fin],
        ),
        (
            "a gap over the end of a range",
            vec![Put(0), Gap(1, 4), Put(4)],
            vec![Asked::groups(0, 3)],
            vec![Fin, End],
        ),
        (
            "a group that is lost under way",
            vec![Put(0), Begin(1)],
            vec![Asked::ALL],
            vec![Abort(1), Put(2), End, Fin],
        ),
        (
            "one that was lost before",
            vec![Put(0), Begin(1), Abort(1), Put(2)],
            vec![Asked::ALL],
            vec![Put(3), End, Fin],
        ),
        (
            "parts of groups",
            vec![Put(0), Begin(1)],
            vec![within(Anchor::At(1, 1), Anchor::At(3, 2))],
            vec![
                Frame(1),
                Finish(1),
                Put(2),
                Begin(3),
                Frame(3),
                Frame(3),
                Finish(3),
                End,
                Fin,
            ],
        ),
        (
            "a slice that ends with its group",
            puts(0..2),
            vec![within(Anchor::At(0, 0), Anchor::At(1, 1))],
            vec![End, Fin],
        ),
        (
            "another range in place of one",
            puts(0..10),
            vec![Asked::groups(0, 2)],
            vec![
                edit(&[0], &[Asked::groups(1, 4), Asked::groups(20, 30)]),
                Put(20),
                Fin,
                End,
            ],
        ),
        (
            "a group under way that no range has any more",
            vec![Put(0), Begin(1)],
            vec![Asked::ALL],
            vec![
                edit(&[0], &[Asked::groups(3, 5)]),
                Frame(1),
                Finish(1),
                Put(3),
                Fin,
                End,
            ],
        ),
        (
            "no range left",
            puts(0..2),
            vec![Asked::ALL],
            vec![edit(&[0], &[]), Put(2)],
        ),
        (
            "groups that get too old",
            puts(0..3),
            vec![live(0, Some(1000))],
            vec![
                Begin(3),
                Begin(4),
                Wait(2000),
                Frame(3),
                Put(5),
                Put(6),
                Wait(2000),
                Finish(3),
                Finish(4),
                End,
                Fin,
            ],
        ),
        (
            "groups that come late",
            puts(0..3),
            vec![live(0, Some(1000))],
            vec![Put(6), Wait(300), Put(5), Wait(2000), Put(4), End, Fin],
        ),
        (
            "history that a live join passes",
            puts(0..3),
            vec![live(0, Some(1000)), Asked::groups(3, 6)],
            vec![
                Begin(3),
                Begin(4),
                Wait(2000),
                Frame(3),
                Put(6),
                Begin(7),
                Wait(2000),
                Put(8),
                Wait(2000),
                Finish(3),
                Finish(4),
                Finish(7),
                End,
                Fin,
            ],
        ),
        (
            "a join that goes on from a group",
            puts(0..6),
            vec![from(Anchor::Joined(2, 0, Some(1000)))],
            vec![Put(6), Wait(2000), Put(7), End, Fin],
        ),
        (
            "two live joins, of which one waits longer",
            puts(0..3),
            vec![live(0, Some(1000)), live(1, Some(10_000))],
            vec![
                Begin(3),
                Begin(4),
                Wait(2000),
                Frame(3),
                Wait(12_000),
                Put(5),
                Finish(3),
                Finish(4),
                End,
                Fin,
            ],
        ),
        (
            "a max age that changes",
            puts(0..3),
            vec![live(0, Some(10_000))],
            vec![
                Begin(3),
                Begin(4),
                Wait(2000),
                Update(Edit {
                    retune: vec![(0, 3, true, Some(1000))],
                    ..Edit::default()
                }),
                Frame(3),
                Put(5),
                Finish(3),
                Finish(4),
                End,
                Fin,
            ],
        ),
        (
            "times",
            vec![Gap(0, 5), Put(5), Put(6), Put(7)],
            vec![
                within(Anchor::Time(5), Anchor::At(6, 0)),
                within(Anchor::Time(6), Anchor::Time(7)),
                from(Anchor::Time(8)),
            ],
            vec![Put(8), End, Fin],
        ),
        (
            "a time after the end of a group",
            vec![Put(10), Gap(11, 20), Put(20)],
            vec![from(Anchor::Time(19))],
            vec![Put(40), End, Fin],
        ),
        (
            "an end at a time after the end of a group",
            vec![Put(10), Gap(11, 20), Put(20)],
            vec![within(Anchor::Time(10), Anchor::Time(19))],
            vec![Put(40), End, Fin],
        ),
        (
            "a track that ended before",
            vec![Put(0), Put(1), End],
            vec![Asked::groups(1, 4), live(0, None), Asked::groups(7, 9)],
            vec![Fin],
        ),
        (
            "a declared gap at the end",
            puts(0..3),
            vec![Asked::ALL],
            vec![Gap(3, 6), End, Fin],
        ),
        (
            "a live join with an end",
            puts(0..3),
            vec![within(Anchor::Live(Some(0), None), Anchor::At(4, 0))],
            vec![Put(3), Put(4), Fin, End],
        ),
        (
            "a second live join in place of one",
            puts(0..3),
            vec![live(0, None)],
            vec![Put(3), edit(&[0], &[live(0, None)]), Put(4), Fin, End],
        ),
        (
            "a wider range",
            puts([0, 1, 3, 5]),
            vec![Asked::groups(3, 4)],
            vec![edit(&[], &[Asked::groups(0, 6)]), End, Fin],
        ),
        (
            "a joined range of nothing but gaps, beside another",
            puts([5, 6]),
            vec![
                within(Anchor::Joined(0, 0, None), Anchor::At(5, 0)),
                Asked::groups(6, 7),
            ],
            vec![Fin, Wait(6000), Put(7), End],
        ),
        (
            // moq-net's cache would give group 5 up by default.
            "an open group that nobody touches for longer than a cache keeps it",
            vec![],
            vec![Asked::ALL],
            vec![
                Begin(5),
                Wait(12_000),
                Put(11),
                Wait(36_000),
                edit(&[], &[from(Anchor::At(2, 1))]),
                Put(14),
                Finish(5),
            ],
        ),
        (
            // moq-net resets group 2 as too old, and names it at the end.
            "a group that gets too old while the ranges change",
            vec![Begin(2), Put(4)],
            vec![
                from(Anchor::Live(Some(10_850), None)),
                from(Anchor::Joined(0, 0, Some(0))),
                Asked::ALL,
            ],
            vec![
                edit(&[1], &[]),
                edit(
                    &[0],
                    &[within(Anchor::Joined(4, 0, None), Anchor::At(3, 0))],
                ),
                Wait(12_000),
                edit(&[2], &[]),
                edit(
                    &[],
                    &[live(0, Some(10_850)), from(Anchor::Joined(0, 0, None))],
                ),
                edit(&[5], &[]),
                edit(&[], &[from(Anchor::At(2, 1))]),
                Finish(2),
                Fin,
                End,
            ],
        ),
    ];
    for (name, before, ranges, after) in cases {
        let case = Case {
            is_timed: false,
            before,
            ranges,
            after,
        };
        if let Some(it) = case.differs() {
            panic!("{name}: {it}");
        }
    }
}

/// On a track with times a key is a time, a group goes on until it says otherwise, and the media says how late one is.
#[test]
fn we_answer_as_they_do_with_times() {
    use Step::*;
    let back = |min, max| Asked {
        start: Anchor::Live(Some(min), max),
        ..Asked::ALL
    };
    let within = |start, end| Asked {
        start,
        end,
        ..Asked::ALL
    };
    let spans = |keys: std::ops::Range<u64>| {
        keys.map(|it| Span(100 * it, 100 * it + 100))
            .collect::<Vec<_>>()
    };
    let cases: Vec<(&str, Vec<Step>, Vec<Asked>, Vec<Step>)> = vec![
        (
            "groups that follow each other",
            spans(0..5),
            vec![Asked::groups(100, 300), Asked::groups(400, 1000)],
            vec![Span(500, 600), Span(600, 700), End, Fin],
        ),
        (
            "gaps that the publisher says",
            vec![Span(0, 50), Span(100, 130)],
            vec![Asked::ALL],
            vec![Span(200, 210), Span(300, 400), End, Fin],
        ),
        (
            "a group that goes on",
            vec![Span(0, 100), Begin(100)],
            vec![Asked::groups(0, 400)],
            vec![Span(100, 180), Span(200, 300), Span(400, 500), End, Fin],
        ),
        (
            "a group that ends before the next",
            vec![Span(0, 100), Begin(100)],
            vec![Asked::ALL],
            vec![
                Span(100, 180),
                Begin(200),
                Abort(200),
                Begin(300),
                Finish(300),
                End,
                Fin,
            ],
        ),
        (
            "a time in a group",
            spans(0..5),
            vec![
                within(Anchor::Time(250), Anchor::Time(320)),
                within(Anchor::Time(450), Anchor::None),
            ],
            vec![Span(500, 600), End, Fin],
        ),
        (
            "a time in a gap",
            vec![Span(0, 100), Span(200, 300), Span(300, 400)],
            vec![within(Anchor::Time(150), Anchor::None)],
            vec![Span(400, 500), End, Fin],
        ),
        (
            // moq-net asks whether a group starts in there, and has to wake up for the answer.
            "a time in a gap that nobody declared",
            vec![Put(0), Put(200)],
            vec![within(Anchor::Time(150), Anchor::None)],
            vec![Wait(5000), Put(300)],
        ),
        (
            "a live join at the newest group",
            spans(0..5),
            vec![live(0, None)],
            vec![Span(500, 600), End, Fin],
        ),
        (
            "live joins that go back",
            spans(0..8),
            vec![back(150, None), back(320, None)],
            vec![Span(800, 900), End, Fin],
        ),
        (
            "a live join before all groups",
            spans(0..3),
            vec![back(5000, None)],
            vec![Span(300, 400), End, Fin],
        ),
        (
            "an update that goes back",
            spans(0..5),
            vec![live(0, None)],
            vec![
                Update(Edit {
                    add: vec![Asked::groups(100, 300)],
                    ..Edit::default()
                }),
                Span(500, 600),
                End,
                Fin,
            ],
        ),
        (
            "a group that the media makes late",
            vec![Span(0, 100), Begin(100)],
            vec![back(0, Some(250))],
            vec![
                Span(200, 300),
                Span(300, 400),
                Span(400, 500),
                Span(600, 700),
                Wait(500),
                Abort(100),
                End,
                Fin,
            ],
        ),
        (
            "a range in the time of an open group",
            vec![Span(0, 100), Begin(140)],
            vec![Asked::groups(150, 160)],
            vec![Span(140, 160), Wait(2000), Span(200, 300), End, Fin],
        ),
        (
            "a range that starts in the time of an open group and goes on",
            vec![Span(0, 100), Begin(140)],
            vec![Asked::groups(150, 1000)],
            vec![Span(140, 160), Wait(2000), Span(200, 300), End, Fin],
        ),
        (
            "a range that ends in the time of an open group",
            vec![Span(0, 100), Begin(140)],
            vec![Asked::groups(150, 155)],
            vec![Span(140, 160), Wait(2000), Span(200, 300), End, Fin],
        ),
        (
            "a range from where an open group ends",
            vec![Span(0, 100), Begin(140)],
            vec![Asked::groups(160, 1000)],
            vec![Span(140, 160), Wait(2000), Span(200, 300), End, Fin],
        ),
        (
            "a range in the time of a group that ended before",
            vec![Span(0, 100), Span(140, 160)],
            vec![Asked::groups(150, 160), Asked::groups(155, 1000)],
            vec![Wait(2000), Span(200, 300), End, Fin],
        ),
    ];
    let mut wrong = Vec::new();
    for (name, before, ranges, after) in cases {
        let case = Case {
            is_timed: true,
            before,
            ranges,
            after,
        };
        wrong.extend(case.differs().map(|it| format!("{name}: {it}")));
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// A range that starts in the time of a group hears where it starts, and that no group starts before that, as soon as this group ends.
/// `we_answer_as_they_do` lets one publisher say so later than the other, or not at all, so here both have to say just this.
#[test]
fn a_range_in_the_time_of_a_group_is_answered_once_that_ends() {
    use Step::*;
    let open = || vec![Span(0, 100), Begin(140)];
    let ended = || vec![Span(0, 100), Span(140, 160)];
    // From where on each range has groups, and which keys are skipped, once group 140 ended and nothing came after it.
    let cases: Vec<(
        Vec<Step>,
        Vec<Asked>,
        Vec<Option<u64>>,
        std::ops::Range<u64>,
    )> = vec![
        (open(), vec![Asked::groups(150, 160)], vec![None], 150..160),
        (
            open(),
            vec![Asked::groups(150, 1000)],
            vec![Some(160)],
            150..160,
        ),
        (open(), vec![Asked::groups(150, 155)], vec![None], 150..155),
        (
            ended(),
            vec![Asked::groups(150, 160), Asked::groups(155, 1000)],
            vec![None, Some(160)],
            150..160,
        ),
    ];
    for (before, ranges, starts, skipped) in cases {
        let is_open = matches!(before.last(), Some(Begin(_)));
        let first = if is_open { Span(140, 160) } else { Wait(PAUSE) };
        let case = Case {
            is_timed: true,
            before,
            ranges,
            after: vec![first, Wait(2000), Span(200, 300), End, Fin],
        };
        let edge = Edge::Largest(140, 0, true);
        let starts = (0..).zip(starts.into_iter().map(|it| (it, edge)));
        let starts = BTreeMap::from_iter(starts);
        for (name, all) in ["theirs", "ours"].into_iter().zip(both(&case)) {
            let what = |at: usize| format!("{name} after {at}: {case:?}\n{}", show(&all[at]));
            assert_eq!(all[0].starts.is_empty(), is_open, "{}", what(0));
            for (at, said) in all.iter().enumerate().take(3).skip(1) {
                let lost = BTreeMap::from_iter(skipped.clone().map(|key| (key, Why::Skip)));
                assert_eq!(said.starts, starts, "{}", what(at));
                assert_eq!(said.lost, lost, "{}", what(at));
                assert!(said.streams.is_empty(), "{}", what(at));
            }
            let last = all.last().unwrap();
            assert_eq!(last.starts, starts, "{}", what(all.len() - 1));
            assert_eq!(last.over, Some(Over::Fin), "{}", what(all.len() - 1));
            assert_eq!((&last.broken, &last.repeats), (&None, &None));
        }
    }
}

struct Dice(u64);

impl Dice {
    /// SplitMix64, below `most`.
    fn below(&mut self, most: u64) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut it = self.0;
        it = (it ^ (it >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        it = (it ^ (it >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        (it ^ (it >> 31)) % most
    }

    fn pick<T: Copy>(&mut self, from: &[T]) -> T {
        from[self.below(from.len() as u64) as usize]
    }

    /// No sum of waits and pauses is within 100 ms of one: that is how exactly we count.
    fn age(&mut self) -> Option<u64> {
        self.pick(&[None, Some(0), Some(1350), Some(10_850)])
    }

    /// A join starts at the newest group at the latest, and one with a max age has no end: the two judge differently which newer group makes one old that no range has, https://github.com/moq-dev/moq/issues/13862.
    fn range(&mut self, newest: u64) -> Asked {
        let key = self.below(12);
        let frame = self.pick(&[0, 0, 0, 1, 2]);
        let end = match self.below(3) {
            0 => Anchor::None,
            _ => Anchor::At(key + self.below(6), self.pick(&[0, 0, 0, 1, 2])),
        };
        let age = if end == Anchor::None {
            self.age()
        } else {
            None
        };
        Asked {
            priority: self.pick(&[-1, 0, 1]),
            is_ascending: self.below(2) == 0,
            start: match self.below(8) {
                0 => Anchor::None,
                1..=3 => Anchor::At(key, frame),
                4 => Anchor::Joined(self.below(newest + 1), frame, age),
                5 => Anchor::Live(self.pick(&[Some(1350), Some(10_850), None]), age),
                _ => Anchor::Live(Some(0), age),
            },
            end,
        }
    }

    fn case(&mut self) -> Case {
        let ranges: Vec<Asked> = (0..1 + self.below(3)).map(|_| self.range(0)).collect();
        // What an update may name, and whether it may give it a max age.
        let mut live: Vec<(u64, bool)> = Vec::new();
        let is_live = |it: &Asked| {
            it.end == Anchor::None && matches!(it.start, Anchor::Live(..) | Anchor::Joined(..))
        };
        live.extend((0..).zip(ranges.iter().map(is_live)));
        let mut next = ranges.len() as u64;
        let (mut known, mut made) = (BTreeSet::new(), BTreeSet::new());
        let mut open = BTreeSet::new();
        let mut steps = Vec::new();
        let (quiet, count) = (self.below(8), 4 + self.below(16));
        for at in 0..count {
            // Most groups come in order.
            let newest = known.last().map_or(0, |it| it + 1);
            let key = match self.below(4) {
                0 => self.below(newest + 1),
                1 => newest + self.below(3),
                _ => newest,
            };
            let kind = self.below(if at < quiet { 8 } else { 12 });
            let before = steps.len();
            match kind {
                0..=2 if known.insert(key) => steps.push(Step::Put(key)),
                3 if known.insert(key) => {
                    open.insert(key);
                    steps.push(Step::Begin(key));
                }
                4 => {
                    if let Some(key) = open.iter().next().copied() {
                        steps.push(Step::Frame(key));
                    }
                }
                5 => {
                    if let Some(key) = open.pop_first() {
                        let is_lost = self.below(3) == 0;
                        if is_lost && made.last() == Some(&key) {
                            // If the newest group is lost, we join at the one before it, and moq-net after it.
                            known.insert(newest);
                            steps.push(Step::Put(newest));
                        }
                        steps.push(if is_lost {
                            Step::Abort(key)
                        } else {
                            Step::Finish(key)
                        });
                    }
                }
                6 => steps.push(Step::Wait(self.pick(&[500, 2000, 12_000]))),
                7 => {
                    let end = key + 1 + self.below(3);
                    if (key..end).all(|it| !known.contains(&it)) {
                        known.extend(key..end);
                        steps.push(Step::Gap(key, end));
                    }
                }
                8..=10 if at >= quiet => {
                    let mut edit = Edit::default();
                    for _ in 0..self.below(3) {
                        edit.add.push(self.range(newest.saturating_sub(1)));
                    }
                    if self.below(2) == 0 && live.len() + edit.add.len() > 1 {
                        let at = self.below(live.len() as u64) as usize;
                        edit.remove.push(live.remove(at).0);
                    }
                    if let Some((id, is_live)) = live.first().copied() {
                        let age = if is_live { self.age() } else { None };
                        edit.retune.push((id, self.pick(&[-1, 0, 2]), true, age));
                    }
                    for it in &edit.add {
                        live.push((next, is_live(it)));
                        next += 1;
                    }
                    steps.push(Step::Update(edit));
                }
                _ => {}
            }
            for it in &steps[before..] {
                if let Step::Put(key) | Step::Begin(key) = it {
                    if made.is_empty() {
                        // `play` calls those before the first group a gap.
                        known.extend(0..*key);
                    }
                    made.insert(*key);
                }
            }
        }
        let first = steps.iter().position(|it| matches!(it, Step::Update(_)));
        let after = steps.split_off(first.unwrap_or(steps.len()).min(self.below(8) as usize));
        let mut case = Case {
            is_timed: false,
            before: steps,
            ranges,
            after,
        };
        case.after.extend(open.into_iter().map(Step::Finish));
        if self.below(2) == 0 {
            case.after.extend([Step::Fin, Step::End]);
        } else {
            case.after.extend([Step::End, Step::Fin]);
        }
        case
    }
}

/// The shortest case of these that still differs.
fn shrink(mut case: Case) -> Case {
    loop {
        let mut others = Vec::new();
        for at in 0..case.after.len() {
            let mut it = case.clone();
            it.after.remove(at);
            others.push(it);
        }
        for at in 0..case.before.len() {
            let mut it = case.clone();
            it.before.remove(at);
            others.push(it);
        }
        // A whole group in place of one that goes on.
        for at in 0..case.before.len() + case.after.len() {
            let mut it = case.clone();
            let begun = it.before.iter_mut().chain(&mut it.after).nth(at).unwrap();
            let Step::Begin(key) = *begun else { continue };
            *begun = Step::Put(key);
            for steps in [&mut it.before, &mut it.after] {
                steps.retain(
                    |it| !matches!(it, Step::Frame(its) | Step::Finish(its) | Step::Abort(its) if *its == key),
                );
            }
            others.push(it);
        }
        for at in 0..case.ranges.len() {
            let mut it = case.clone();
            it.ranges.remove(at);
            others.push(it);
        }
        for at in 0..case.after.len() {
            let Step::Update(edit) = &case.after[at] else {
                continue;
            };
            let mut simpler = vec![edit.clone(); 3];
            simpler[0].retune.clear();
            simpler[1].remove.clear();
            simpler[2].add.pop();
            for it in simpler.into_iter().filter(|it| it != edit) {
                others.push(case.clone());
                others.last_mut().unwrap().after[at] = Step::Update(it);
            }
        }
        for at in 0..case.asked().count() {
            let ways: [fn(&mut Asked); 3] = [
                |it| it.priority = 0,
                |it| it.is_ascending = true,
                |it| it.end = Anchor::None,
            ];
            for simplify in ways {
                let mut it = case.clone();
                let asked = it.asked().nth(at).unwrap();
                let before = *asked;
                simplify(asked);
                if *asked != before {
                    others.push(it);
                }
            }
        }
        let smaller = others
            .into_iter()
            .find(|it| !it.ranges.is_empty() && it.is_fair() && it.differs().is_some());
        match smaller {
            Some(it) => case = it,
            None => return case,
        }
    }
}

/// Random ranges, updates, groups and losses. `SCRIPTS` says how many, and `SEED` which is the first.
#[test]
fn we_answer_anything_as_they_do() {
    let number = |name: &str, or: u64| std::env::var(name).map_or(or, |it| it.parse().unwrap());
    let first = number("SEED", 0);
    for seed in first..first + number("SCRIPTS", 300) {
        let case = Dice(seed).case();
        assert!(case.is_fair(), "{seed}: {case:?}");
        if case.differs().is_some() {
            let case = shrink(case);
            panic!("{seed}: {case:?}\n{}", case.differs().unwrap());
        }
    }
}
