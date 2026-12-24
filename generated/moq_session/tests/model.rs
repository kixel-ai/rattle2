//! Checks with `klaw` that two endpoints come to rest over a bounded transport: whatever order the transport picks, the
//! subscriber gets the whole track or a reason, each shows what the other announces, and has the tracks that a broadcast has,
//! and no other stream stays open.
//!
//! An endpoint is a function of what it was told, so a state has both lists of inputs and what is under way. Each step
//! replays an endpoint, so this runs the translated code itself, and no copy of its rules. Orders in which only different
//! endpoints did something merge.
//!
//! Only in release builds, as it takes 7 times as long in debug.
#![cfg(all(not(debug_assertions), not(miri), target_pointer_width = "64"))]
#![expect(
    clippy::result_large_err,
    reason = "an error has the trace that a failure prints"
)]

use std::collections::{BTreeMap, BTreeSet};

use klaw::{Disabled, Error, Explore, Fair, Machine, Property, Stats};
use moq_session::{
    Announced, Config, Endpoint, Event, Head, HeadersReader, Identity, Inflated, Inflater, Info,
    Limits, Listed, Origin, Probing, Reader, Rights, Start, Step, Stream, Token, Track,
};

const PUBLISHER: usize = 0;
const SUBSCRIBER: usize = 1;

/// What both sides call their Announce Stream, after the one with their SETUP.
const ANNOUNCE: u64 = 1;

/// What the subscriber calls its Subscribe Stream.
const SUBSCRIBE: u64 = 2;

/// What a peer says that has no such broadcast.
const UNROUTABLE: u32 = 0x36;

/// What it says of a listing that a newer one replaces.
const CANCEL: u32 = 0x1;

/// The same without rights, and while the publisher goes away.
const UNAUTHORIZED: u32 = 0x3b;
const GOING_AWAY: u32 = 0x4;

/// How long rights last, and a drain. The timer may fire right away, as nobody says how long anything else takes.
const WHILE: u64 = 100;

/// What it says to a subscriber of a track that it closed.
const EVICTED: u32 = 0x35;

/// The only group of the other broadcast's track.
const RIVAL: u64 = 9;

/// What the publisher writes into each group: one frame.
fn frame(key: u64, size: u64) -> Vec<u8> {
    (0..size).map(|it| (key * 50 + it) as u8).collect()
}

/// The rule that the planted bugs break.
const NOTHING_SAID: &str = "the subscriber got neither the track nor a reason";
const OTHER_SHOWN: &str = "an end shows something else than what the other announces";
const OTHER_HEARD: &str = "a listing has other tracks than the broadcast";
const CLOSED: &str = "the connection was closed";
const OTHER_GIVEN: &str = "the subscriber got a group of another broadcast";

/// What the track's frames have.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Carries {
    Payloads,
    /// They have times and are compressed, and a group's key is when it starts. It ends before the next one starts, so there is a hole
    /// after each.
    Timed,
    /// The same, of which the subscriber gets the headers alone.
    Headers,
}

/// How far the groups of a timed track are apart.
const APART: u64 = 3;

/// What breaks, as if the publisher had this bug.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Bug {
    None,
    /// Its first answer to SUBSCRIBE, a START, is lost.
    LostAnswer,
    /// It resets a group's stream where it should end it.
    EarlyReset,
    /// Something of its Announce Stream is lost: so many times it writes there before.
    LostNews(u8),
    /// The same of its answer to a TRACKS.
    LostTracks(u8),
    /// The subscriber doesn't say which broadcast it wants.
    Unnamed,
}

fn named(text: &str) -> Identity {
    Identity::named(text).unwrap()
}

/// What an application does with announcements. Every broadcast has the path as its identity too.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Say {
    Announce(&'static str, u64),
    Unannounce(&'static str),
    Want(&'static str),
    Unwant(&'static str),
    /// The connection gives the peer other rights.
    Permit {
        subscribe: &'static [&'static str],
        publish: &'static [&'static str],
    },
    /// It asks the peer for its own rights, by the empty token.
    Ask,
    Leave,
    /// The broadcast has this track of datagrams, or has it no more, and all of its tracks or not.
    Offer(&'static str),
    Withhold(&'static str),
    Complete(bool),
    /// It asks which tracks the broadcast has, and then no more.
    List,
    Unlist,
}

/// What became of a listing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum How {
    /// More tracks may be there.
    Open,
    Synced,
    /// The broadcast ended.
    Ended,
    Refused(u32),
    /// The application left it.
    Left,
}

/// The tracks that a listing has while it goes on.
type Heard = (&'static [&'static str], How);

/// What happens to the session besides its track.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Life {
    /// Nothing, and all may do all.
    Forever,
    /// The subscriber has rights by a token only, and only for a while.
    Expires,
    /// Its token is refused at first, as nobody could decide. It presents it again, and may withdraw it at any time.
    Retries,
    /// This side leaves at some time, and its session has an end.
    Drains(usize),
    /// This side closes the session at some time, once it owes nothing.
    Closes(usize),
}

/// Who does what.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct Scene {
    bug: Bug,
    /// The publisher offers the track.
    is_offered: bool,
    /// How many groups are there from the start, and how many come later.
    before: u64,
    later: u64,
    /// The track ended before anybody asked for it.
    is_over: bool,
    /// Which broadcast of the path the subscriber asks for. The track is in `a`.
    names: Option<&'static str>,
    /// A newer broadcast of the path, `b`, has a track of this name.
    rival: Option<&'static str>,
    /// The broadcast with the track may end, and `b` stays.
    closes: bool,
    /// The subscriber may leave, or ask for an end before this group.
    leaves: bool,
    ends: Option<u64>,
    /// How many bytes a direction of a stream holds, and a group's frame has.
    room: usize,
    size: u64,
    carries: Carries,
    /// How many streams an endpoint has, and groups at once for the subscription.
    streams: u32,
    at_once: u32,
    /// SETUP may come after anything else, and not only first.
    is_setup_late: bool,
    /// There is a track.
    has_track: bool,
    /// Which ends carry the announcements of others. Two that do trade routes.
    forwards: [bool; 2],
    /// What each application says, in this order, and each of it at any time. If there is a track too, it is said at the
    /// start, as there would be too many orders.
    says: [&'static [Say]; 2],
    /// The paths that each shows once all was said, with the epochs.
    shown: [&'static [(&'static str, u64)]; 2],
    /// What the publisher says before all that.
    first: &'static [Say],
    /// What the subscriber's listings may have in the end, each in any of these ways.
    heard: &'static [&'static [Heard]],
    life: Life,
}

const SCENE: Scene = Scene {
    bug: Bug::None,
    is_offered: true,
    before: 1,
    later: 1,
    is_over: false,
    names: None,
    rival: None,
    closes: false,
    leaves: false,
    ends: None,
    room: 64,
    size: 12,
    carries: Carries::Payloads,
    streams: 256,
    at_once: 32,
    is_setup_late: false,
    has_track: true,
    forwards: [false; 2],
    says: [&[]; 2],
    shown: [&[]; 2],
    first: &[],
    heard: &[],
    life: Life::Forever,
};

/// As few streams as an endpoint works with: three of each kind, and one group at once.
const FEW: Scene = Scene {
    streams: 12,
    at_once: 1,
    ..SCENE
};

/// What an endpoint was told.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum Input {
    Accept(bool),
    Recv(u64, Vec<u8>),
    Fin(u64),
    Reset(u64, u32),
    Stopped(u64, u32),
    Wrote(u64, usize),
    Group,
    End,
    Close,
    Leave,
    Update(u64),
    Say(Say),
    Advance(u64),
    /// The subscriber may have the track now.
    Subscribe,
    /// The publisher decides on the token of this stream.
    Grant(u64, Option<u64>),
    Refuse(u64),
    Withdraw,
    Goaway(u64),
    Finish,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Ended {
    Complete,
    Unsubscribed,
    Refused(u32),
}

/// One direction of a stream, by who sends and its name there.
type Name = (usize, u64);

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Lane {
    /// What the receiver calls it, once it knows of it.
    receiver: Option<u64>,
    /// Its place among those that the sender opened.
    order: usize,
    is_bidi: bool,
    bytes: Vec<u8>,
    /// The sender has more.
    is_full: bool,
    /// The receiver takes nothing now.
    is_held: bool,
    fin: bool,
    reset: Option<u32>,
    stop: Option<u32>,
    /// Its opener wants no answer, and the peer hasn't heard of the stream.
    answer: Option<u32>,
    /// The receiver knows its end, or wants no more.
    is_over: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Act {
    /// The bytes of a lane come, or its end.
    Deliver(Name),
    /// Its reset comes, maybe before its bytes.
    Cut(Name),
    /// The sender hears that the receiver wants no more.
    Stop(Name),
    /// There is room again.
    Write(Name),
    Group,
    End,
    Close,
    Leave,
    Update,
    /// The next thing that this application says of announcements.
    Say(usize),
    /// The next timer of an endpoint fires.
    Tick(usize),
    Withdraw,
    Depart,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct World {
    scene: Scene,
    told: [Vec<Input>; 2],
    lanes: BTreeMap<Name, Lane>,
    groups: u64,
    is_ended: bool,
    has_closed: bool,
    has_left: bool,
    has_updated: bool,
    has_lost: bool,
    /// How much each application said, and how often the publisher wrote to its Announce Stream if some of it gets lost.
    said: [usize; 2],
    news: u8,
    outcome: Option<Ended>,
    /// The time of each endpoint. They may differ by any amount, as a timer can fire late.
    clocks: [u64; 2],
    /// The peer was refused once.
    has_refused: bool,
    /// Until when the subscriber may have the track.
    until: u64,
    has_asked: bool,
    /// Its reader may have gone on without a group that was late.
    has_skipped: bool,
    has_withdrawn: bool,
    /// When the session of the side that leaves has to end.
    deadline: Option<u64>,
    closed: Option<u32>,
    /// An endpoint closed the connection, or gave a stream two ends.
    broken: Option<&'static str>,
}

/// An endpoint as its inputs left it.
struct End {
    end: Endpoint,
    streams: BTreeMap<u64, Stream>,
    track: Track,
    /// How long each frame is, and what it carries.
    size: u64,
    carries: Carries,
    names: Option<Identity>,
    subscription: Option<Stream>,
    token: Option<Token>,
    reader: Option<Reads>,
    /// The group that the reader is in, what it has of that, the groups that it had, and whether it saw the end.
    key: u64,
    bytes: Vec<u8>,
    groups: Vec<u64>,
    is_read: bool,
    /// What is announced here.
    shown: BTreeMap<String, u64>,
    listings: Vec<Listing>,
    broken: Option<&'static str>,
}

/// What a subscriber reads with.
enum Reads {
    Payloads(Reader),
    Inflated(Reader, Inflater),
    Headers(HeadersReader),
}

/// A listing as its application has it.
struct Listing {
    stream: Stream,
    names: BTreeSet<String>,
    how: How,
    /// The endpoint said that there is something to read.
    is_told: bool,
}

impl Listing {
    fn new(stream: Stream) -> Listing {
        Listing {
            stream,
            names: BTreeSet::new(),
            how: How::Open,
            is_told: false,
        }
    }

    /// Reads all that is there. Gives how much that was, and what was wrong with it.
    fn read(&mut self, end: &mut Endpoint) -> Result<usize, &'static str> {
        let mut count = 0;
        while let Some(news) = end.listed(self.stream) {
            count += 1;
            if !self.is_told {
                return Err("nobody said that a listing has news");
            }
            let name = end.listed_name(self.stream).to_string();
            let is_right = match news {
                Listed::Datagrams { .. } => self.names.insert(name),
                Listed::Removed(_) => self.names.remove(&name),
                _ => true,
            };
            if !is_right || !matches!(self.how, How::Open | How::Synced) {
                return Err("a listing says what can't be");
            }
            match news {
                Listed::Synced => self.how = How::Synced,
                Listed::Incomplete => self.how = How::Open,
                Listed::Ended => self.how = How::Ended,
                Listed::Refused(code) => self.how = How::Refused(code),
                _ => {}
            }
        }
        self.is_told = false;
        Ok(count)
    }
}

impl End {
    fn new(scene: Scene, side: usize) -> End {
        let limits = Limits {
            streams: scene.streams,
            groups: scene.at_once,
        };
        let has_tokens = matches!(scene.life, Life::Expires | Life::Retries);
        let config = Config {
            limits,
            is_client: side == SUBSCRIBER,
            takes_tokens: has_tokens,
            probing: Probing::None,
            origin: Origin {
                forwards: scene.forwards[side],
                ..Origin::new(side as u64 + 1)
            },
        };
        let rights = if has_tokens && side == PUBLISHER {
            Rights::none()
        } else {
            Rights::all()
        };
        // An encoder alone takes 210 KiB.
        let capacity = match scene.carries {
            Carries::Payloads => 1 << 16,
            Carries::Timed | Carries::Headers => 1 << 20,
        };
        let mut end = Endpoint::with_config(capacity, 256, 16, config, rights, None, None);
        let track = end.open_track().expect("room");
        let names = scene.names.filter(|_| scene.bug != Bug::Unnamed);
        let names = names.map(named);
        let (mut reader, mut subscription, mut token) = (None, None, None);
        if has_tokens && side == SUBSCRIBER {
            token = Some(end.present(b"t").expect("room"));
        }
        if side == PUBLISHER {
            for it in scene.first {
                assert!(say(&mut end, it), "{it:?}");
            }
        }
        if !scene.has_track {
        } else if side == PUBLISHER {
            if scene.is_offered {
                let mut info = Info::new();
                if scene.carries != Carries::Payloads {
                    info.timescale = Some(1000);
                    info.is_compressed = true;
                }
                assert!(end.publish("a", &named("a"), "v", info, track));
            }
            for key in 0..scene.before {
                group(&mut end, track, key, scene.size, scene.carries);
            }
            if scene.is_over {
                end.finish_track(track);
            }
            if let Some(name) = scene.rival {
                let other = end.open_track().expect("room");
                assert!(end.publish("a", &named("b"), name, Info::new(), other));
                group(&mut end, other, RIVAL, scene.size, Carries::Payloads);
                end.finish_track(other);
            }
        } else {
            if scene.carries == Carries::Headers {
                let headers = end.open_headers().expect("room");
                let reads = end.open_headers_reader(headers, Some(0)).expect("room");
                reader = Some(Reads::Headers(reads));
                let (names, start) = (names.as_ref(), Start::Oldest);
                subscription = end.subscribe_headers("a", names, "v", start, None, 0, headers);
            } else {
                let reads = end.open_reader(track, Some(0)).expect("room");
                reader = Some(match scene.carries {
                    Carries::Timed => Reads::Inflated(reads, Inflater::new(scene.size)),
                    _ => Reads::Payloads(reads),
                });
                if !has_tokens {
                    subscription =
                        end.subscribe("a", names.as_ref(), "v", Start::Oldest, None, 0, track);
                }
            }
        }
        End {
            end,
            streams: BTreeMap::new(),
            track,
            size: scene.size,
            carries: scene.carries,
            names,
            subscription,
            token,
            reader,
            key: 0,
            bytes: Vec::new(),
            groups: Vec::new(),
            is_read: false,
            shown: BTreeMap::new(),
            listings: Vec::new(),
            broken: None,
        }
    }

    /// Accepts a stream, if it has room for one.
    fn accept(&mut self, is_bidi: bool) -> Option<u64> {
        let stream = self.end.accept(is_bidi)?;
        self.streams.insert(stream.serial(), stream);
        Some(stream.serial())
    }

    /// Gives how many bytes it took.
    fn tell(&mut self, groups: &mut u64, input: &Input) -> u64 {
        let stream = |name: &u64| self.streams[name];
        match input {
            Input::Accept(is_bidi) => {
                self.accept(*is_bidi).expect("it had room");
            }
            Input::Recv(name, bytes) => return self.end.recv(stream(name), bytes) as u64,
            Input::Fin(name) => self.end.fin(stream(name)),
            Input::Reset(name, code) => self.end.reset(stream(name), *code),
            Input::Stopped(name, code) => self.end.stopped(stream(name), *code),
            Input::Wrote(name, count) => self.end.wrote(stream(name), *count),
            Input::Group => {
                group(&mut self.end, self.track, *groups, self.size, self.carries);
                *groups += 1;
            }
            Input::End => self.end.finish_track(self.track),
            Input::Close => self.end.close_track(self.track),
            Input::Leave => self.end.unsubscribe(self.subscription.expect("it did")),
            Input::Update(end) => {
                self.end
                    .update(self.subscription.expect("it did"), 1, Some(*end));
            }
            Input::Say(Say::List) => {
                let stream = self.end.list("a", Some(&named("a"))).expect("room");
                self.listings.push(Listing::new(stream));
            }
            Input::Say(Say::Unlist) => {
                let it = self.listings.last_mut().expect("it asked");
                it.how = How::Left;
                self.end.unlist(it.stream);
            }
            Input::Say(it) => assert!(say(&mut self.end, it), "{it:?}"),
            Input::Advance(now) => self.end.advance(*now),
            Input::Subscribe => {
                let (names, start) = (self.names.as_ref(), Start::Oldest);
                self.subscription =
                    (self.end).subscribe("a", names, "v", start, None, 0, self.track);
            }
            Input::Grant(name, until) => {
                let mut rights = Rights::none();
                assert!(rights.subscribe("a"));
                assert!(self.end.grant(stream(name), rights, *until));
            }
            Input::Refuse(name) => assert!(self.end.refuse(stream(name), 1, "later")),
            Input::Withdraw => self.end.withdraw(self.token.expect("it had one")),
            Input::Goaway(millis) => assert!(self.end.goaway("", Some(*millis))),
            Input::Finish => self.end.finish_session(),
        }
        0
    }

    /// The next thing that the driver has to do.
    fn next(&mut self) -> Option<Event> {
        loop {
            match self.end.next() {
                Event::Busy => {}
                Event::Idle => {
                    self.read();
                    // To read may lead to more.
                    if self.read_listings() == 0 {
                        return None;
                    }
                }
                event => {
                    if let Event::Open { stream, .. } = event {
                        self.streams.insert(stream.serial(), stream);
                    }
                    let Event::Listed(stream) = event else {
                        return Some(event);
                    };
                    let mut listings = self.listings.iter_mut();
                    match listings.find(|it| it.stream.serial() == stream.serial()) {
                        Some(it) => it.is_told = true,
                        None => self.broken = Some("a listing that nobody asked for has news"),
                    }
                }
            }
        }
    }

    fn read_listings(&mut self) -> usize {
        let mut count = 0;
        for it in &mut self.listings {
            match it.read(&mut self.end) {
                Ok(more) => count += more,
                Err(error) => self.broken = Some(error),
            }
        }
        count
    }

    /// Reads all that is there, as an application would after each step.
    fn read(&mut self) {
        while let Some(news) = self.end.announced() {
            let path = self.end.path().to_string();
            match news {
                Announced::Live { epoch, .. } => {
                    self.shown.insert(path, epoch);
                }
                Announced::Ended | Announced::Lost => {
                    if self.shown.remove(&path).is_none() {
                        self.broken = Some("something ended that was never announced");
                    }
                }
            }
        }
        let Some(mut reads) = self.reader.take() else {
            return;
        };
        while self.read_one(&mut reads) {}
        self.reader = Some(reads);
    }

    /// Reads one step of the track. False if there is nothing now.
    fn read_one(&mut self, reads: &mut Reads) -> bool {
        let (reader, inflater) = match reads {
            Reads::Payloads(it) => (*it, None),
            Reads::Inflated(it, inflater) => (*it, Some(inflater)),
            Reads::Headers(it) => {
                match self.end.poll_headers(it, 0) {
                    Head::Wait => return false,
                    Head::End => {
                        self.is_read = true;
                        return false;
                    }
                    Head::Group(key) => self.enter(key),
                    // As if it had come.
                    Head::Frame { time, size } => {
                        let is_right = size == self.size && time == Some(self.key);
                        self.bytes = vec![0; if is_right { size as usize } else { 0 }];
                    }
                    Head::Finished(_) => {
                        let is_whole = self.bytes.len() as u64 == self.size;
                        self.finish(is_whole);
                    }
                    Head::Cut(_) => self.broken = Some("a whole group ended as if it was cut"),
                    Head::Lost => {}
                }
                return true;
            }
        };
        match self.end.poll(reader, 0) {
            Step::Wait => return false,
            Step::End => {
                self.is_read = true;
                return false;
            }
            Step::Group(key) => self.enter(key),
            Step::Chunk { left, .. } => match inflater {
                Some(inflater) => {
                    if self.end.time(reader) != Some(self.key) {
                        self.broken = Some("a frame has another time");
                    }
                    match self.end.inflate(reader, left, inflater) {
                        Inflated::More => {}
                        Inflated::Frame(_) => self.bytes.extend(inflater.next_part().expect("one")),
                        _ => self.broken = Some("a frame can't be inflated"),
                    }
                }
                None => {
                    let chunk = self.end.chunk(reader).expect("it is there");
                    self.bytes.extend(chunk);
                }
            },
            Step::Finished(RIVAL) => self.broken = Some(OTHER_GIVEN),
            Step::Finished(_) => {
                let is_right = self.bytes == frame(self.number(), self.size);
                self.finish(is_right);
            }
            Step::Cut(_) => self.broken = Some("a whole group ended as if it was cut"),
            Step::Lost => {}
        }
        true
    }

    fn enter(&mut self, key: u64) {
        self.key = key;
        self.bytes.clear();
    }

    /// Which group it reads, counted from the first.
    fn number(&self) -> u64 {
        match self.carries {
            Carries::Payloads => self.key,
            Carries::Timed | Carries::Headers => self.key / APART,
        }
    }

    fn finish(&mut self, is_right: bool) {
        if is_right {
            self.groups.push(self.number());
        } else {
            self.broken = Some("a group has other bytes");
        }
    }
}

fn say(end: &mut Endpoint, it: &Say) -> bool {
    match *it {
        Say::Announce(path, epoch) => end.announce(path, &named(path), epoch),
        Say::Unannounce(path) => end.unannounce(path, &named(path)),
        Say::Want(path) => end.want(path),
        Say::Unwant(path) => end.unwant(path),
        Say::Permit { subscribe, publish } => {
            let mut rights = Rights::none();
            assert!(subscribe.iter().all(|it| rights.subscribe(it)));
            assert!(publish.iter().all(|it| rights.publish(it)));
            end.permit(rights, None);
            true
        }
        Say::Ask => end.present(&[]).is_some(),
        Say::Leave => {
            end.leave();
            true
        }
        Say::Offer(name) => end.publish_datagrams("a", &named("a"), name, 0, Some(1000)),
        Say::Withhold(name) => end.unpublish_datagrams("a", &named("a"), name, false),
        Say::Complete(is_complete) => end.set_complete("a", &named("a"), is_complete),
        Say::List | Say::Unlist => unreachable!("it is for its application"),
    }
}

fn group(end: &mut Endpoint, track: Track, key: u64, size: u64, carries: Carries) {
    let bytes = frame(key, size);
    if carries == Carries::Payloads {
        let group = end.begin(track, key).expect("room");
        assert_eq!(end.write(group, &bytes, 0), Some(bytes.len()));
        assert!(end.finish(group));
        return;
    }
    let time = key * APART;
    let group = end.append(track, time).expect("room");
    let bytes = end.deflate(group, &bytes).expect("room");
    assert_eq!(end.write_at(group, time, &bytes, 0), Some(bytes.len()));
    assert!(end.finish_at(group, time + 1));
}

impl World {
    fn new(scene: Scene) -> World {
        let mut world = World {
            scene,
            told: [Vec::new(), Vec::new()],
            lanes: BTreeMap::new(),
            groups: scene.before,
            is_ended: scene.is_over,
            has_closed: false,
            has_left: false,
            has_updated: false,
            has_lost: false,
            said: [0; 2],
            news: 0,
            outcome: None,
            clocks: [0; 2],
            has_refused: false,
            until: match scene.life {
                Life::Expires | Life::Retries => 0,
                _ => u64::MAX,
            },
            has_asked: !matches!(scene.life, Life::Expires | Life::Retries),
            has_skipped: false,
            has_withdrawn: false,
            deadline: None,
            closed: None,
            broken: None,
        };
        for side in [PUBLISHER, SUBSCRIBER] {
            let mut end = End::new(scene, side);
            world.drive(side, &mut end);
        }
        if !scene.is_setup_late {
            for side in [PUBLISHER, SUBSCRIBER] {
                world.deliver((side, 0)).expect("it said SETUP");
            }
        }
        if scene.has_track {
            for side in [PUBLISHER, SUBSCRIBER] {
                for say in scene.says[side] {
                    world.act(side, Input::Say(*say));
                }
            }
            world.said = scene.says.map(<[Say]>::len);
        }
        // An end that never says anything of announcements opens its Announce Stream all the same.
        if scene.says == SCENE.says || !scene.heard.is_empty() {
            for side in [PUBLISHER, SUBSCRIBER] {
                world.deliver((side, ANNOUNCE)).expect("it opened it");
            }
        }
        world
    }

    /// An endpoint as it is now.
    fn end(&self, side: usize) -> End {
        let mut end = End::new(self.scene, side);
        let mut groups = self.scene.before;
        while end.next().is_some() {}
        for input in &self.told[side] {
            end.tell(&mut groups, input);
            while end.next().is_some() {}
        }
        end
    }

    /// Tells an endpoint, and does what it asks for.
    fn tell(&mut self, side: usize, end: &mut End, input: Input) -> u64 {
        let mut groups = self.groups;
        let answer = end.tell(&mut groups, &input);
        self.told[side].push(input);
        self.drive(side, end);
        answer
    }

    fn drive(&mut self, side: usize, end: &mut End) {
        loop {
            let answers = self.drive_once(side, end);
            if answers.is_empty() {
                break;
            }
            for answer in answers {
                end.tell(&mut 0, &answer);
                self.told[side].push(answer);
            }
        }
        if self.closed.is_none() && end.end.due() <= self.clocks[side] {
            self.broken = Some("something is due already");
        }
    }

    /// Does what an endpoint asks for, and gives what its application then says.
    fn drive_once(&mut self, side: usize, end: &mut End) -> Vec<Input> {
        let mut answers = Vec::new();
        while let Some(event) = end.next() {
            if self.closed.is_some() {
                self.broken = Some("a closed session goes on");
            }
            match event {
                Event::Open {
                    stream, is_bidi, ..
                } => {
                    let is_its =
                        |(name, it): &(&Name, &Lane)| name.0 == side && it.is_bidi == is_bidi;
                    let order = self.lanes.iter().filter(is_its).count();
                    self.lanes
                        .insert((side, stream.serial()), Lane::new(None, is_bidi, order));
                }
                Event::Write(stream) => self.write(side, end, stream),
                Event::Finish(stream) => self.end_lane((side, stream.serial()), None),
                Event::Reset(stream, code) => {
                    self.end_lane((side, stream.serial()), Some(code));
                }
                Event::Stop(stream, code) => {
                    let Some(lane) = self.incoming(side, stream.serial()) else {
                        self.lane((side, stream.serial())).answer = Some(code);
                        continue;
                    };
                    if !lane.is_over {
                        lane.is_over = true;
                        lane.stop = Some(code);
                        lane.bytes.clear();
                    }
                }
                Event::Read(stream) => {
                    self.incoming(side, stream.serial())
                        .expect("it sent some")
                        .is_held = false;
                }
                Event::Complete(_) => self.end_with(Ended::Complete),
                Event::Unsubscribed(_) => self.end_with(Ended::Unsubscribed),
                Event::Refused(_, code) => self.end_with(Ended::Refused(code)),
                Event::Close(code) => self.close(side, code),
                Event::Token(stream) => {
                    let is_late = self.scene.life == Life::Retries;
                    answers.push(if is_late && !self.has_refused {
                        self.has_refused = true;
                        Input::Refuse(stream.serial())
                    } else {
                        let until = (!is_late).then_some(self.clocks[side] + WHILE);
                        self.until = until.unwrap_or(u64::MAX);
                        Input::Grant(stream.serial(), until)
                    });
                }
                Event::Granted(_) if !self.has_asked && self.scene.has_track => {
                    self.has_asked = true;
                    answers.push(Input::Subscribe);
                }
                Event::Granted(_) | Event::Denied(_, _) | Event::Goaway(_) | Event::Setup(_) => {}
                Event::Estimate(_) | Event::Target(_) => self.broken = Some("nobody probes"),
                Event::Listed(_) | Event::Busy | Event::Idle => unreachable!("`next` handles it"),
            }
        }
        answers
    }

    fn close(&mut self, side: usize, code: u32) {
        let is_right = match self.scene.life {
            Life::Drains(it) => {
                it == side && code == 0x10 && self.deadline == Some(self.clocks[side])
            }
            Life::Closes(it) => {
                it == side && code == 0 && self.deadline.is_some_and(|it| self.clocks[side] <= it)
            }
            _ => false,
        };
        if !is_right {
            self.broken = Some(CLOSED);
        }
        self.closed = Some(code);
    }

    /// The sender finished a lane, or reset it.
    fn end_lane(&mut self, name: Name, reset: Option<u32>) {
        let bug = self.scene.bug;
        let lane = self.lane(name);
        let is_group = name.0 == PUBLISHER && name.1 > ANNOUNCE && !lane.is_bidi;
        if lane.fin || lane.reset.is_some() {
            self.broken = Some("a stream ended twice");
        } else if reset.is_none() && !(bug == Bug::EarlyReset && is_group) {
            lane.fin = true;
        } else {
            lane.reset = Some(reset.unwrap_or(1));
        }
    }

    fn end_with(&mut self, outcome: Ended) {
        if self.outcome.replace(outcome).is_some() {
            self.broken = Some("the subscription ended twice");
        }
    }

    fn lane(&mut self, name: Name) -> &mut Lane {
        self.lanes.get_mut(&name).expect("it was opened")
    }

    /// The lane on which `side` receives what it calls so, unless the peer hasn't heard of the stream.
    fn incoming(&mut self, side: usize, name: u64) -> Option<&mut Lane> {
        self.lanes
            .iter_mut()
            .find(|((from, _), lane)| *from != side && lane.receiver == Some(name))
            .map(|(_, lane)| lane)
    }

    /// Writes as much as there is room for.
    fn write(&mut self, side: usize, end: &mut End, stream: Stream) {
        let room = self.scene.room;
        // Each later stream with one direction has a group.
        let is_group = side == PUBLISHER
            && stream.serial() > ANNOUNCE
            && !self.lanes[&(side, stream.serial())].is_bidi;
        let is_answer =
            side == PUBLISHER && self.lanes[&(side, stream.serial())].receiver == Some(SUBSCRIBE);
        let is_tracks = side == PUBLISHER
            && !self.scene.heard.is_empty()
            && self.lanes[&(side, stream.serial())].is_bidi;
        loop {
            let bytes = end.end.bytes(stream).to_vec();
            if is_group && !bytes.is_empty() && self.clocks[side] >= self.until {
                self.broken = Some("a group went to a peer without rights");
            }
            let lane = self.lane((side, stream.serial()));
            let count = bytes.len().min(room - lane.bytes.len());
            lane.is_full = count < bytes.len();
            if lane.is_full && count == 0 {
                return;
            }
            let is_news = (side, stream.serial()) == (PUBLISHER, ANNOUNCE) && count > 0;
            let is_lost = match self.scene.bug {
                Bug::LostAnswer => is_answer && count > 0,
                Bug::LostNews(before) => is_news && self.news == before,
                Bug::LostTracks(before) => is_tracks && count > 0 && self.news == before,
                _ => false,
            };
            match self.scene.bug {
                Bug::LostNews(_) if is_news => self.news += 1,
                Bug::LostTracks(_) if is_tracks && count > 0 => self.news += 1,
                _ => {}
            }
            if is_lost && !self.has_lost {
                self.has_lost = true;
            } else {
                self.lane((side, stream.serial()))
                    .bytes
                    .extend(&bytes[..count]);
            }
            let input = Input::Wrote(stream.serial(), count);
            end.tell(&mut 0, &input);
            self.told[side].push(input);
            if bytes.is_empty() {
                return;
            }
        }
    }

    /// What the receiver calls a lane, which it accepts if it has to and can. Before that it accepts those of the same kind
    /// that were opened earlier, as QUIC gives them in order. `None` if it had room for some of them only.
    fn accept(&mut self, name: Name, end: &mut End) -> Result<Option<u64>, Disabled> {
        if let Some(receiver) = self.lanes[&name].receiver {
            return Ok(Some(receiver));
        }
        let (to, is_bidi) = (1 - name.0, self.lanes[&name].is_bidi);
        let mut before: Vec<(usize, Name)> = (self.lanes.iter())
            .filter(|(it, lane)| it.0 == name.0 && lane.is_bidi == is_bidi)
            .filter(|(_, lane)| lane.receiver.is_none())
            .map(|(it, lane)| (lane.order, *it))
            .collect();
        before.sort_unstable();
        for (index, (_, it)) in before.into_iter().enumerate() {
            let Some(receiver) = end.accept(is_bidi) else {
                return if index > 0 { Ok(None) } else { Err(Disabled) };
            };
            self.told[to].push(Input::Accept(is_bidi));
            self.lane(it).receiver = Some(receiver);
            if is_bidi {
                let stop = self.lane(it).answer.take();
                let mut lane = Lane::new(Some(it.1), true, 0);
                lane.stop = stop;
                lane.is_over = stop.is_some();
                self.lanes.insert((to, receiver), lane);
            }
            self.drive(to, end);
            if it == name {
                return Ok(Some(receiver));
            }
        }
        unreachable!("it isn't accepted yet")
    }

    fn deliver(&mut self, name: Name) -> Result<(), Disabled> {
        if !self.can(&Act::Deliver(name)) {
            return Err(Disabled);
        }
        let is_end = self.lanes[&name].bytes.is_empty();
        let to = 1 - name.0;
        let mut end = self.end(to);
        let Some(receiver) = self.accept(name, &mut end)? else {
            return Ok(());
        };
        if !is_end {
            self.receive(name, receiver, &mut end);
        }
        // The end comes with the last bytes.
        let lane = self.lane(name);
        if lane.fin && !lane.is_over && !lane.is_full && lane.bytes.is_empty() {
            lane.is_over = true;
            self.tell(to, &mut end, Input::Fin(receiver));
        }
        Ok(())
    }

    fn receive(&mut self, name: Name, receiver: u64, end: &mut End) {
        let to = 1 - name.0;
        // Before the endpoint asks for the rest.
        let bytes = std::mem::take(&mut self.lane(name).bytes);
        self.lane(name).is_held = true;
        let input = Input::Recv(receiver, bytes.clone());
        let taken = end.tell(&mut 0, &input) as usize;
        self.told[to].push(input);
        let lane = self.lane(name);
        lane.is_held = taken < bytes.len();
        lane.bytes = bytes[taken..].to_vec();
        self.drive(to, end);
    }

    fn act(&mut self, side: usize, input: Input) {
        let mut end = self.end(side);
        self.tell(side, &mut end, input);
    }
}

impl Lane {
    fn new(receiver: Option<u64>, is_bidi: bool, order: usize) -> Lane {
        Lane {
            receiver,
            order,
            is_bidi,
            bytes: Vec::new(),
            is_full: false,
            is_held: false,
            fin: false,
            reset: None,
            stop: None,
            answer: None,
            is_over: false,
        }
    }
}

impl Machine for World {
    type Event = Act;
    type Output = ();

    fn step(&mut self, event: Act, _: &mut Vec<()>) -> Result<(), Disabled> {
        if !self.can(&event) {
            return Err(Disabled);
        }
        match event {
            Act::Deliver(name) => self.deliver(name)?,
            Act::Cut(name) => {
                let to = 1 - name.0;
                let mut end = self.end(to);
                let Some(receiver) = self.accept(name, &mut end)? else {
                    return Ok(());
                };
                let lane = self.lane(name);
                let code = lane.reset.expect("it was reset");
                lane.is_over = true;
                lane.bytes.clear();
                self.tell(to, &mut end, Input::Reset(receiver, code));
            }
            Act::Stop(name) => {
                let lane = self.lane(name);
                let code = lane.stop.take().expect("it was stopped");
                // A sender that ended already has nothing to stop.
                if !lane.fin && lane.reset.is_none() {
                    self.act(name.0, Input::Stopped(name.1, code));
                }
            }
            Act::Write(name) => {
                let mut end = self.end(name.0);
                let stream = end.streams[&name.1];
                self.write(name.0, &mut end, stream);
                self.drive(name.0, &mut end);
            }
            Act::Group => {
                self.act(PUBLISHER, Input::Group);
                self.groups += 1;
            }
            Act::End => {
                self.is_ended = true;
                self.act(PUBLISHER, Input::End);
            }
            Act::Close => {
                self.has_closed = true;
                self.act(PUBLISHER, Input::Close);
            }
            Act::Leave => {
                self.has_left = true;
                self.act(SUBSCRIBER, Input::Leave);
            }
            Act::Update => {
                let end = self.scene.ends.expect("it asks for one");
                self.has_updated = true;
                self.act(SUBSCRIBER, Input::Update(end));
            }
            Act::Say(side) => {
                let say = self.scene.says[side][self.said[side]];
                self.said[side] += 1;
                self.act(side, Input::Say(say));
            }
            Act::Tick(side) => {
                let mut end = self.end(side);
                let due = end.end.due();
                if due == u64::MAX {
                    return Err(Disabled);
                }
                self.clocks[side] = due;
                self.has_skipped |= side == SUBSCRIBER;
                self.tell(side, &mut end, Input::Advance(due));
            }
            Act::Withdraw => {
                self.has_withdrawn = true;
                self.act(SUBSCRIBER, Input::Withdraw);
            }
            Act::Depart => {
                let (side, most, input) = match self.scene.life {
                    Life::Drains(side) => (side, WHILE, Input::Goaway(WHILE)),
                    Life::Closes(side) => (side, 1000, Input::Finish),
                    _ => return Err(Disabled),
                };
                self.deadline = Some(self.clocks[side] + most);
                self.act(side, input);
            }
        }
        Ok(())
    }

    fn invariant(&self) -> Result<(), &'static str> {
        self.broken.map_or(Ok(()), Err)
    }
}

impl World {
    /// Whether this may happen now, but for a stream that the receiver has no room for yet, and a timer that isn't set.
    fn can(&self, act: &Act) -> bool {
        let scene = &self.scene;
        let groups = scene.before + scene.later;
        let lane = |name| self.lanes.get(name);
        self.broken.is_none()
            && self.closed.is_none()
            && match act {
                Act::Deliver(name) => lane(name).is_some_and(|it| {
                    let has_more = !it.bytes.is_empty() || it.fin && !it.is_full;
                    has_more && !it.is_over && !it.is_held
                }),
                Act::Cut(name) => lane(name).is_some_and(|it| it.reset.is_some() && !it.is_over),
                Act::Stop(name) => lane(name).is_some_and(|it| it.stop.is_some()),
                Act::Write(name) => lane(name).is_some_and(|it| {
                    let has_room = it.bytes.len() < scene.room;
                    it.is_full && has_room && !it.is_over && it.reset.is_none()
                }),
                Act::Group => {
                    scene.has_track && self.groups < groups && !self.is_ended && !self.has_closed
                }
                Act::End => {
                    scene.has_track && self.groups == groups && !self.is_ended && !self.has_closed
                }
                Act::Close => scene.closes && !self.has_closed,
                Act::Leave => scene.leaves && !self.has_left && self.outcome.is_none(),
                Act::Update => scene.ends.is_some() && !self.has_updated && self.outcome.is_none(),
                Act::Say(side) => self.said[*side] < scene.says[*side].len(),
                // A reader that waits for a gap also has a timer, after which it goes on without. So has nobody else in
                // `Forever`.
                Act::Tick(_) => scene.life != Life::Forever,
                Act::Withdraw => scene.life == Life::Retries && !self.has_withdrawn,
                Act::Depart => {
                    matches!(scene.life, Life::Drains(_) | Life::Closes(_))
                        && self.deadline.is_none()
                }
            }
    }

    /// The subscriber heard what became of its subscription, or has none, or nobody can tell it any more.
    fn is_settled(&self) -> bool {
        match self.scene.life {
            Life::Drains(PUBLISHER) | Life::Closes(PUBLISHER) if self.closed.is_some() => true,
            _ => self.outcome.is_some() || !self.has_asked || !self.scene.has_track,
        }
    }

    /// Nothing is under way, and no endpoint has a stream but for announcements, the tokens that it presents and a listing that
    /// goes on, or the connection is closed.
    fn is_at_rest(&self) -> bool {
        let mut says = self.scene.says.iter().copied().flatten();
        let mut listings = self.end(SUBSCRIBER).listings.into_iter();
        let has_control = says.any(|it| *it == Say::Ask)
            || listings.any(|it| matches!(it.how, How::Open | How::Synced));
        self.closed.is_some()
            || self.lanes.iter().all(|(name, it)| {
                let is_over = it.is_over && (it.fin || it.reset.is_some());
                let may_stay = if it.is_bidi {
                    has_control
                } else {
                    name.1 == ANNOUNCE
                };
                let stays = may_stay && !it.fin && it.reset.is_none();
                it.stop.is_none() && (is_over || stays && it.bytes.is_empty() && !it.is_full)
            }) && [PUBLISHER, SUBSCRIBER]
                .into_iter()
                .all(|side| has_control || self.end(side).end.is_quiet())
    }

    /// What an end shows once nothing is under way. Rights that ended and a session that did take it all away.
    fn wanted(&self, side: usize) -> BTreeMap<String, u64> {
        let is_over =
            side == SUBSCRIBER && (self.has_withdrawn || self.clocks[PUBLISHER] >= self.until);
        if is_over || self.closed.is_some() {
            return BTreeMap::new();
        }
        let shown = self.scene.shown[side].iter();
        shown
            .map(|(path, epoch)| ((*path).into(), *epoch))
            .collect()
    }

    /// Whether the subscriber's listings ended in this way.
    fn has_heard(&self, heard: &[Heard]) -> bool {
        let listings = self.end(SUBSCRIBER).listings;
        listings.len() == heard.len()
            && listings.iter().zip(heard).all(|(it, (names, how))| {
                // Who left it or was refused can't tell.
                let is_told = !matches!(how, How::Left | How::Refused(_));
                it.how == *how && (!is_told || it.names.iter().eq(names.iter()))
            })
    }

    /// Who ends the session.
    fn leaver(&self) -> Option<usize> {
        match self.scene.life {
            Life::Drains(side) | Life::Closes(side) => Some(side),
            _ => None,
        }
    }
}

impl Explore for World {
    fn events(&self, out: &mut Vec<Act>) {
        for name in self.lanes.keys() {
            out.extend([
                Act::Deliver(*name),
                Act::Cut(*name),
                Act::Stop(*name),
                Act::Write(*name),
            ]);
        }
        out.extend([Act::Group, Act::End, Act::Close, Act::Leave, Act::Update]);
        out.extend([Act::Say(PUBLISHER), Act::Say(SUBSCRIBER)]);
        out.extend([Act::Tick(PUBLISHER), Act::Tick(SUBSCRIBER)]);
        out.extend([Act::Withdraw, Act::Depart]);
        // To refuse one has `klaw` compare whole states.
        out.retain(|it| self.can(it));
    }

    fn quiet(&self) -> Result<(), &'static str> {
        for side in [PUBLISHER, SUBSCRIBER] {
            if self.closed.is_some() && self.leaver() != Some(side) {
                // It doesn't know yet.
                continue;
            }
            let mut end = self.end(side);
            // Now that nothing else happens, time does: a claim that is lost stays for a while.
            while self.closed.is_none() && end.end.due() < u64::MAX {
                end.end.advance(end.end.due());
                if end.next().is_some() {
                    return Err("time alone has an end say something");
                }
            }
            if end.shown != self.wanted(side) {
                return Err(OTHER_SHOWN);
            }
        }
        let heard = self.scene.heard;
        if !heard.is_empty() && !heard.iter().any(|it| self.has_heard(it)) {
            return Err(OTHER_HEARD);
        }
        if !self.is_settled() {
            return Err(NOTHING_SAID);
        }
        if !self.is_at_rest() {
            return Err("a stream stays open");
        }
        let Some(outcome) = self.outcome else {
            return Ok(());
        };
        let End {
            groups,
            is_read,
            broken,
            ..
        } = self.end(SUBSCRIBER);
        broken.map_or(Ok(()), Err)?;
        if !is_read {
            return Err("a reader waits for a track that is over");
        }
        // What an update left out may have come before.
        let owed = match self.has_updated {
            true => self.groups.min(self.scene.ends.expect("it had one")),
            false => self.groups,
        };
        match outcome {
            Ended::Complete if !self.scene.is_offered => Err("nobody has that track"),
            Ended::Complete if self.has_skipped => Ok(()),
            Ended::Complete if !groups.iter().copied().eq(0..groups.len() as u64) => {
                Err("the groups are out of order")
            }
            Ended::Complete if (groups.len() as u64) < owed => {
                Err("the track is complete without all of its groups")
            }
            Ended::Unsubscribed if !self.has_left => Err("it never left"),
            Ended::Refused(code) => {
                let is_right = match self.scene.life {
                    _ if self.has_closed => [UNROUTABLE, EVICTED].contains(&code),
                    Life::Forever => !self.scene.is_offered && code == UNROUTABLE,
                    Life::Expires | Life::Retries => code == UNAUTHORIZED,
                    // Until then it serves all.
                    Life::Drains(PUBLISHER) => false,
                    Life::Closes(PUBLISHER) => code == GOING_AWAY,
                    Life::Drains(_) | Life::Closes(_) => self.closed.is_some(),
                };
                is_right.then_some(()).ok_or("it was refused for no reason")
            }
            _ => Ok(()),
        }
    }
}

/// What is under way comes at some time, and the publisher's track ends. The subscriber may stay as it is.
impl Fair for World {
    type Class = Act;

    fn fairness(&self, event: &Act) -> Option<Act> {
        match event {
            Act::Close | Act::Leave | Act::Update | Act::Depart => None,
            _ => Some(*event),
        }
    }

    fn strong(_: &Act) -> bool {
        false
    }
}

fn live(scene: Scene) -> Result<Stats, Error<World>> {
    klaw::checker(World::new(scene)).live(&[Property::eventually(
        "the subscription ends and both endpoints come to rest",
        |it: &World| it.is_settled() && it.is_at_rest(),
    )])
}

/// Every order keeps the rules and comes to rest, and some end in each of these ways. `quiet` lets it end in no other.
fn holds(scene: Scene, outcomes: &[Ended]) {
    let stats = live(scene).unwrap_or_else(|error| panic!("{scene:?}: {error}"));
    println!("{scene:?}: {stats:?}");
    for outcome in outcomes {
        let end = klaw::checker(World::new(scene))
            .find(|it, is_quiet| is_quiet && it.outcome == Some(*outcome))
            .expect("no bound");
        assert!(end.is_some(), "{scene:?}: {outcome:?}");
    }
}

#[test]
fn a_track_comes_whole() {
    holds(SCENE, &[Ended::Complete]);
}

#[test]
fn an_empty_track_ends() {
    let scene = Scene {
        before: 0,
        later: 0,
        is_setup_late: true,
        ..SCENE
    };
    holds(scene, &[Ended::Complete]);
}

#[test]
fn an_unknown_track_is_refused() {
    let scene = Scene {
        is_offered: false,
        later: 0,
        is_setup_late: true,
        ..SCENE
    };
    holds(scene, &[Ended::Refused(UNROUTABLE)]);
}

/// Another broadcast of the path is newer, and has a track of that name or of another. A subscriber that names the older one
/// gets just that.
const NAMED: Scene = Scene {
    names: Some("a"),
    rival: Some("v"),
    later: 0,
    ..SCENE
};

/// Without that track, a TRACK that names nobody is refused.
const LACKS: Scene = Scene {
    rival: Some("w"),
    ..NAMED
};

#[test]
fn a_subscriber_gets_the_broadcast_that_it_names() {
    for scene in [NAMED, LACKS] {
        holds(scene, &[Ended::Complete]);
    }
}

#[test]
fn no_other_broadcast_stands_in_for_an_unknown_one() {
    let scene = Scene {
        is_offered: false,
        ..NAMED
    };
    holds(scene, &[Ended::Refused(UNROUTABLE)]);
}

/// The subscription ends with it or fails, and never goes over to the other one.
#[test]
fn no_other_broadcast_takes_over_from_one_that_ends() {
    let scene = Scene {
        closes: true,
        ..NAMED
    };
    let refused = [UNROUTABLE, EVICTED].map(Ended::Refused);
    holds(scene, &[&[Ended::Complete], &refused[..]].concat());
}

/// A lane holds less than a message, so that every sender has to wait for room.
#[test]
fn a_full_lane_stops_nobody() {
    let scene = Scene {
        later: 0,
        room: 9,
        ..SCENE
    };
    holds(scene, &[Ended::Complete]);
}

/// A timed track of compressed frames, with holes that nobody waits for: if only a timer got the reader past one, it would never end.
#[test]
fn a_timed_track_comes_whole() {
    let scene = Scene {
        carries: Carries::Timed,
        ..SCENE
    };
    holds(scene, &[Ended::Complete]);
}

#[test]
fn few_streams_stop_no_timed_track() {
    let scene = Scene {
        carries: Carries::Timed,
        ..FEW
    };
    holds(scene, &[Ended::Complete]);
}

#[test]
fn headers_alone_come_whole() {
    let scene = Scene {
        carries: Carries::Headers,
        ..SCENE
    };
    holds(scene, &[Ended::Complete]);
}

/// Every group waits for the stream of the one before it.
#[test]
fn few_streams_stop_nobody() {
    holds(FEW, &[Ended::Complete]);
}

/// Two groups, of which the subscriber then wants those before `end`. Each is longer than its lane, so the one that has the
/// subscription's stream ends only once the subscriber reads it, and it does so after an answer.
fn updated(end: u64) -> Scene {
    Scene {
        before: 2,
        later: 0,
        is_over: true,
        ends: Some(end),
        size: 70,
        ..FEW
    }
}

/// Nor do they once the subscriber asks for another end, in whatever order both hear of it.
#[test]
fn few_streams_stop_no_update() {
    holds(updated(2), &[Ended::Complete]);
}

#[test]
fn few_streams_stop_no_update_to_less() {
    holds(updated(1), &[Ended::Complete]);
}

/// Here the session has no stream left before the subscription has all that it may.
#[test]
fn a_full_table_stops_no_update() {
    let scene = Scene {
        before: 3,
        later: 0,
        is_over: true,
        ends: Some(3),
        at_once: 32,
        ..FEW
    };
    holds(scene, &[Ended::Complete]);
}

#[test]
fn a_subscriber_can_leave() {
    let scene = Scene {
        leaves: true,
        later: 0,
        ..SCENE
    };
    holds(scene, &[Ended::Complete, Ended::Unsubscribed]);
}

#[test]
fn a_subscriber_can_ask_for_less() {
    let scene = Scene {
        ends: Some(1),
        later: 0,
        ..SCENE
    };
    holds(scene, &[Ended::Complete]);
}

/// Only announcements.
const NEWS: Scene = Scene {
    has_track: false,
    ..FEW
};

/// Every order keeps the rules and comes to rest with the right broadcasts on both sides.
fn shows(scene: Scene) {
    let stats = live(scene).unwrap_or_else(|error| panic!("{scene:?}: {error}"));
    println!("{scene:?}: {stats:?}");
}

/// A broadcast ends, and another one comes in two runs, while the other side asks for them.
const ONE_WAY: Scene = Scene {
    says: [
        &[
            Say::Announce("b", 1),
            Say::Unannounce("b"),
            Say::Announce("a", 1),
            Say::Announce("a", 2),
        ],
        &[Say::Want("")],
    ],
    shown: [&[], &[("a", 2)]],
    ..NEWS
};

#[test]
fn announcements_arrive() {
    shows(ONE_WAY);
}

/// One that forwards waits for the other's SETUP before it says anything, and that may come late.
#[test]
fn announcements_wait_for_setup() {
    shows(Scene {
        forwards: [true, false],
        is_setup_late: true,
        says: [&[Say::Announce("a", 1)], &[Say::Want("")]],
        shown: [&[], &[("a", 1)]],
        ..NEWS
    });
}

/// Both sides announce, and want what the other does.
const BOTH_WAYS: Scene = Scene {
    says: [
        &[Say::Announce("a", 1), Say::Want("b")],
        &[Say::Want("a"), Say::Announce("b", 1)],
    ],
    shown: [&[("b", 1)], &[("a", 1)]],
    ..NEWS
};

#[test]
fn announcements_go_both_ways() {
    shows(BOTH_WAYS);
}

/// A lane holds less than most messages, so that both wait for room.
#[test]
fn announcements_pass_full_lanes() {
    shows(Scene {
        room: 9,
        ..BOTH_WAYS
    });
}

#[test]
fn relays_trade_routes() {
    shows(Scene {
        forwards: [true; 2],
        says: [
            &[
                Say::Announce("a", 1),
                Say::Announce("a", 2),
                Say::Unannounce("a"),
            ],
            &[Say::Announce("b", 1), Say::Announce("c", 1)],
        ],
        shown: [&[("b", 1), ("c", 1)], &[]],
        ..NEWS
    });
}

/// Each of these edits may cross what the last one led to.
#[test]
fn wants_can_change() {
    shows(Scene {
        says: [
            &[Say::Announce("a/b", 1), Say::Announce("c", 1)],
            &[Say::Want("a"), Say::Want("c"), Say::Unwant("a")],
        ],
        shown: [&[], &[("c", 1)]],
        ..NEWS
    });
}

/// It may subscribe to these only.
const fn may(subscribe: &'static [&'static str]) -> Say {
    Say::Permit {
        subscribe,
        publish: &[""],
    }
}

/// And here, announce these only.
const fn may_announce(publish: &'static [&'static str]) -> Say {
    Say::Permit {
        subscribe: &[""],
        publish,
    }
}

/// The other end knows of its rights or doesn't, and both get to the same.
#[test]
fn rights_can_change() {
    const NARROWS: &[Say] = &[Say::Announce("a/b", 1), may(&["c"]), may(&["a/b"])];
    const LIMITS: &[Say] = &[Say::Want(""), may_announce(&["a/b"])];
    for subscriber in [&[Say::Want("a")][..], &[Say::Ask, Say::Want("a")]] {
        shows(Scene {
            says: [NARROWS, subscriber],
            shown: [&[], &[("a/b", 1)]],
            ..NEWS
        });
    }
    for publisher in [
        &[Say::Announce("a", 1), Say::Announce("c", 1)][..],
        &[Say::Ask, Say::Announce("a", 1)],
    ] {
        shows(Scene {
            says: [publisher, LIMITS],
            shown: [&[], &[("a/b", 1)]],
            ..NEWS
        });
    }
}

/// The rights of a token end, and with them all that they let through. So does all once the session is closed.
#[test]
fn announcements_end_with_what_they_need() {
    for life in [
        Life::Expires,
        Life::Drains(PUBLISHER),
        Life::Drains(SUBSCRIBER),
        Life::Closes(SUBSCRIBER),
    ] {
        let scene = Scene {
            life,
            says: [&[Say::Announce("a", 1)], &[Say::Want("")]],
            shown: [&[], &[("a", 1)]],
            ..NEWS
        };
        shows(scene);
        let shown = klaw::checker(World::new(scene))
            .find(|it, _| !it.end(SUBSCRIBER).shown.is_empty())
            .expect("no bound");
        assert!(shown.is_some(), "{life:?}: it never shows the broadcast");
    }
}

/// Its stream ends, and with it all that it announced.
#[test]
fn an_end_can_leave() {
    shows(Scene {
        says: [
            &[Say::Announce("a", 1), Say::Leave],
            &[Say::Want(""), Say::Announce("b", 1)],
        ],
        ..NEWS
    });
}

/// Every order leaves the subscriber's listings in one of these ways, and some in each.
fn hears(scene: Scene) {
    shows(scene);
    for heard in scene.heard {
        let end = klaw::checker(World::new(scene))
            .find(|it, is_quiet| is_quiet && it.has_heard(heard))
            .expect("no bound");
        assert!(end.is_some(), "{scene:?}: {heard:?}");
    }
}

/// A track goes and others come, before the subscriber asks or while it hears the answer.
const LISTS: Scene = Scene {
    first: &[Say::Offer("v"), Say::Offer("w")],
    says: [
        &[Say::Withhold("v"), Say::Offer("x"), Say::Offer("v")],
        &[Say::List],
    ],
    heard: &[&[(&["v", "w", "x"], How::Synced)]],
    ..NEWS
};

#[test]
fn a_listing_has_what_there_is() {
    hears(LISTS);
    hears(Scene {
        is_setup_late: true,
        ..LISTS
    });
}

/// A lane holds less than most messages, so changes meet while the publisher waits for room.
#[test]
fn a_listing_passes_full_lanes() {
    hears(Scene { room: 9, ..LISTS });
}

/// Another broadcast then has its place, which isn't in this listing.
#[test]
fn a_listing_ends_with_its_broadcast() {
    hears(Scene {
        first: &[Say::Offer("v")],
        says: [&[Say::Withhold("v"), Say::Offer("w")], &[Say::List]],
        heard: &[
            &[(&[], How::Ended)],
            &[(&[], How::Refused(UNROUTABLE))],
            &[(&["w"], How::Synced)],
        ],
        ..LISTS
    });
}

/// The publisher may hear of the second one first.
#[test]
fn a_newer_listing_takes_the_place_of_an_older_one() {
    const SYNCED: Heard = (&["w"], How::Synced);
    hears(Scene {
        says: [&[Say::Withhold("v")], &[Say::List, Say::List]],
        heard: &[&[(&[], How::Refused(CANCEL)), SYNCED]],
        ..LISTS
    });
    hears(Scene {
        says: [&[Say::Withhold("v")], &[Say::List, Say::Unlist, Say::List]],
        heard: &[&[(&[], How::Left), SYNCED]],
        ..LISTS
    });
}

#[test]
fn a_listing_ends_with_the_rights_to_it() {
    const NARROWS: &[Say] = &[Say::Withhold("v"), may(&["c"])];
    hears(Scene {
        says: [NARROWS, &[Say::List]],
        heard: &[&[(&[], How::Refused(UNAUTHORIZED))]],
        ..LISTS
    });
}

/// The publisher says that there may be more only once both know that the other can hear it, and until then it says nothing.
#[test]
fn a_listing_is_whole_or_says_so() {
    for is_setup_late in [false, true] {
        hears(Scene {
            is_setup_late,
            says: [
                &[Say::Complete(false), Say::Offer("x"), Say::Complete(true)],
                &[Say::List],
            ],
            ..LISTS
        });
        hears(Scene {
            is_setup_late,
            says: [&[Say::Complete(false), Say::Withhold("v")], &[Say::List]],
            heard: &[&[(&["w"], How::Open)]],
            ..LISTS
        });
    }
}

/// Neither waits for the other.
#[test]
fn announcements_pass_a_track() {
    let scene = Scene {
        later: 0,
        is_over: true,
        says: [&[Say::Announce("a", 1)], &[Say::Want("a")]],
        shown: [&[], &[("a", 1)]],
        ..FEW
    };
    holds(scene, &[Ended::Complete]);
}

/// The subscriber's rights end while its groups are on their way, or before it asked. Whatever comes first, no group is sent
/// after that, and it hears why it gets no more.
#[test]
fn rights_end_at_the_worst_moment() {
    let scene = Scene {
        life: Life::Expires,
        later: 0,
        is_over: true,
        ..SCENE
    };
    holds(scene, &[Ended::Complete, Ended::Refused(UNAUTHORIZED)]);
}

/// So does the time at which a token is presented again.
#[test]
fn a_token_is_presented_again_or_withdrawn() {
    let scene = Scene {
        life: Life::Retries,
        before: 0,
        later: 0,
        is_over: true,
        ..SCENE
    };
    holds(scene, &[Ended::Complete, Ended::Refused(UNAUTHORIZED)]);
}

#[test]
fn a_publisher_drains_in_time() {
    let scene = Scene {
        life: Life::Drains(PUBLISHER),
        later: 0,
        is_over: true,
        ..SCENE
    };
    holds(scene, &[Ended::Complete]);
}

#[test]
fn a_subscriber_drains_in_time() {
    let scene = Scene {
        life: Life::Drains(SUBSCRIBER),
        later: 0,
        is_over: true,
        ..SCENE
    };
    holds(scene, &[Ended::Complete]);
}

#[test]
fn either_side_can_close_the_session() {
    for (side, outcomes) in [
        (
            PUBLISHER,
            &[Ended::Complete, Ended::Refused(GOING_AWAY)][..],
        ),
        (SUBSCRIBER, &[Ended::Complete][..]),
    ] {
        let scene = Scene {
            life: Life::Closes(side),
            later: 0,
            is_over: true,
            ..SCENE
        };
        holds(scene, outcomes);
    }
}

/// The model keeps `klaw`'s own rules, and no two states share a fingerprint.
#[test]
fn the_model_is_sound() {
    let scene = Scene { later: 0, ..SCENE };
    klaw::checker(World::new(scene))
        .audit()
        .exact()
        .check()
        .unwrap_or_else(|error| panic!("{error}"));
}

#[test]
fn a_lost_answer_is_found() {
    let error = live(Scene {
        bug: Bug::LostAnswer,
        ..SCENE
    })
    .expect_err("the bug passes");
    assert_eq!(error.rule(), Some(NOTHING_SAID), "{error}");
}

/// Without the identity, the publisher chooses the newer broadcast, or one that hasn't the track.
#[test]
fn a_lost_identity_is_found() {
    for (scene, rule) in [
        (NAMED, OTHER_GIVEN),
        (LACKS, "it was refused for no reason"),
    ] {
        let error = live(Scene {
            bug: Bug::Unnamed,
            ..scene
        })
        .expect_err("the bug passes");
        assert_eq!(error.rule(), Some(rule), "{error}");
    }
}

/// Whichever part of its stream gets lost, one side then shows something else, or the other closes the connection.
#[test]
fn lost_news_is_found() {
    for before in 0..4 {
        let error = live(Scene {
            bug: Bug::LostNews(before),
            ..ONE_WAY
        })
        .expect_err("the bug passes");
        let rules = [Some(OTHER_SHOWN), Some(CLOSED)];
        assert!(rules.contains(&error.rule()), "{error}");
    }
}

/// Whichever part of the answer gets lost, the subscriber then has other tracks, or closes the connection.
#[test]
fn lost_tracks_are_found() {
    for before in 0..3 {
        let error = live(Scene {
            bug: Bug::LostTracks(before),
            ..LISTS
        })
        .expect_err("the bug passes");
        let rules = [Some(OTHER_HEARD), Some(CLOSED)];
        assert!(rules.contains(&error.rule()), "{error}");
    }
}

/// A reset may overtake the GROUP, and then the subscriber can't tell what it lost.
#[test]
fn an_early_reset_is_found() {
    let error = live(Scene {
        bug: Bug::EarlyReset,
        ..SCENE
    })
    .expect_err("the bug passes");
    assert_eq!(error.rule(), Some(NOTHING_SAID), "{error}");
}
