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
use moq_session as session;
use moq_session::{
    Announced, Config, DatagramReader, DatagramTrack, Endpoint, Event, Found, Head, HeadersReader,
    Identity, Inflated, Inflater, Info, Limits, Listed, Origin, Probing, RangeLimits, Reader,
    Rights, Sending, Start, Step, Stream, Token, Track, Written,
};

#[path = "../../session_model.rs"]
mod session_model;

#[path = "model/followed.rs"]
mod followed;

use session_model::{Ended, FEW, Lane, NOTHING_SAID, Name, PUBLISHER, SUBSCRIBER, frame, group};

/// What both sides call their Announce Stream, after the one with their SETUP.
const ANNOUNCE: u64 = 1;

/// What the publisher calls the first stream that has a group.
const FIRST_GROUP: u64 = 2;

/// What the subscriber calls its Subscribe Stream.
const SUBSCRIBE: u64 = 2;

/// The same if it follows the track.
const FOLLOW: u64 = 4;

/// What a peer says that has no such broadcast.
const UNROUTABLE: u32 = 0x36;

/// Why it resets a track of datagrams that failed.
const INTERNAL: u32 = 0x0;

/// What it says of a listing that a newer one replaces.
const CANCEL: u32 = 0x1;

/// The same without rights, and while the publisher goes away.
const UNAUTHORIZED: u32 = 0x3b;
const GOING_AWAY: u32 = 0x4;

/// How long rights last, and a drain. The timer may fire right away, as nobody says how long anything else takes.
const WHILE: u64 = 100;

/// The only group of the other broadcast's track.
const RIVAL: u64 = 9;

const OTHER_SHOWN: &str = "an end shows something else than what the other announces";
const OTHER_HEARD: &str = "a listing has other tracks than the broadcast";
const OTHER_FED: &str = "a datagram is missing, or came when nobody waited for it";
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
    /// A reader of a followed track comes, or the one with this number wants something else, or leaves.
    Come(followed::Wants),
    Change(usize, Option<followed::Wants>),
    Rid(usize),
}

/// The tracks of datagrams that the broadcast has, by their names.
type Feeds = BTreeMap<&'static str, DatagramTrack>;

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
    /// It is one of datagrams, and each of its groups is one of those. They get lost, come in any order, and one comes twice.
    is_fed: bool,
    /// The subscriber follows the track for its readers instead, which say at any time what they want.
    is_followed: bool,
    /// Which ends carry the announcements of others. Two that do trade routes.
    forwards: [bool; 2],
    /// What each application says, in this order, and each of it at any time. If there is a track too that nobody
    /// follows, it is said at the start, as there would be too many orders.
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
    is_fed: false,
    is_followed: false,
    forwards: [false; 2],
    says: [&[]; 2],
    shown: [&[]; 2],
    first: &[],
    heard: &[],
    life: Life::Forever,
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
    Datagram(Vec<u8>),
    /// The subscriber may have the track now.
    Subscribe,
    /// The publisher decides on the token of this stream.
    Grant(u64, Option<u64>),
    Refuse(u64),
    Withdraw,
    Goaway(u64),
    Finish,
    Unfollow,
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
    /// One of the datagrams under way comes, and may come again.
    Arrive(usize, bool),
    Lose(usize),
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
    /// The datagrams under way, how many the publisher sent, whether one came twice, and which the subscriber has to have.
    wire: Vec<Vec<u8>>,
    sent: usize,
    has_repeated: bool,
    owed: Vec<u64>,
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
    /// How long each frame is.
    size: u64,
    carries: Carries,
    names: Option<Identity>,
    subscription: Option<Stream>,
    token: Option<Token>,
    reader: Option<Reader>,
    /// What it reads a timed track with, and the group that it is in.
    timed: Option<Timed>,
    key: u64,
    /// What the reader has of a group, the groups that it had, and whether it saw the end.
    bytes: Vec<u8>,
    groups: Vec<u64>,
    is_read: bool,
    /// The readers of a followed track, but for those that left.
    readers: Vec<Option<followed::Reading>>,
    /// What is announced here.
    shown: BTreeMap<String, u64>,
    listings: Vec<Listing>,
    feeds: Feeds,
    /// The track of datagrams, what this end sent of it, and who reads it.
    feed: Option<DatagramTrack>,
    sent: Vec<Vec<u8>>,
    input: Option<DatagramReader>,
    broken: Option<&'static str>,
}

/// What a subscriber reads a timed track with.
enum Timed {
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
            ranges: RangeLimits::new(),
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
        let mut timed = None;
        if has_tokens && side == SUBSCRIBER {
            token = Some(end.present(b"t").expect("room"));
        }
        end.set_datagram_max(1200);
        let mut feeds = Feeds::new();
        let (mut feed, mut input) = (None, None);
        if side == PUBLISHER {
            for it in scene.first {
                assert!(say(&mut end, &mut feeds, it), "{it:?}");
            }
        }
        if !scene.has_track {
        } else if scene.is_fed {
            let it = end.open_datagrams().expect("room");
            feed = Some(it);
            if side == SUBSCRIBER {
                input = end.read_datagrams(it);
                if !has_tokens {
                    subscription = end.subscribe_datagrams("a", names.as_ref(), "v", 0, it);
                }
            } else if scene.is_offered {
                assert!(end.publish_datagrams("a", &named("a"), "v", 0, None, it));
            }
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
                match scene.carries {
                    Carries::Payloads => group(&mut end, track, key, scene.size),
                    _ => timed_group(&mut end, track, key, scene.size),
                }
            }
            if scene.is_over {
                end.finish_track(track);
            }
            if let Some(name) = scene.rival {
                let other = end.open_track().expect("room");
                assert!(end.publish("a", &named("b"), name, Info::new(), other));
                group(&mut end, other, RIVAL, scene.size);
                end.finish_track(other);
            }
        } else if scene.is_followed {
            assert!(end.follow("a", names.as_ref(), "v", track, None));
        } else if scene.carries == Carries::Headers {
            let headers = end.open_headers().expect("room");
            let reads = end.open_headers_reader(headers, Some(0)).expect("room");
            timed = Some(Timed::Headers(reads));
            let (names, start) = (names.as_ref(), Start::Oldest);
            subscription = end.subscribe_headers("a", names, "v", start, None, 0, headers);
        } else {
            let reads = end.open_reader(track, Some(0)).expect("room");
            if scene.carries == Carries::Timed {
                timed = Some(Timed::Inflated(reads, Inflater::new(scene.size)));
            } else {
                reader = Some(reads);
            }
            if !has_tokens {
                subscription =
                    end.subscribe("a", names.as_ref(), "v", Start::Oldest, None, 0, track);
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
            timed,
            key: 0,
            bytes: Vec::new(),
            groups: Vec::new(),
            is_read: false,
            readers: Vec::new(),
            shown: BTreeMap::new(),
            listings: Vec::new(),
            feeds,
            feed,
            sent: Vec::new(),
            input,
            broken: None,
        }
    }

    /// Gives how many bytes it took.
    fn tell(&mut self, groups: &mut u64, input: &Input) -> u64 {
        if let Some(feed) = self.feed
            && self.tell_feed(feed, groups, input)
        {
            return 0;
        }
        let stream = |name: &u64| self.streams[name];
        match input {
            Input::Say(Say::List) => {
                let stream = self.end.list("a", Some(&named("a"))).expect("room");
                self.listings.push(Listing::new(stream));
            }
            Input::Say(Say::Unlist) => {
                let it = self.listings.last_mut().expect("it asked");
                it.how = How::Left;
                self.end.unlist(it.stream);
            }
            Input::Say(Say::Come(wants)) => {
                let it = followed::come(&mut self.end, self.track, *wants);
                self.readers.push(Some(it));
            }
            Input::Say(Say::Change(at, wants)) => {
                let it = self.readers[*at].as_mut().expect("it is here");
                it.change(&mut self.end, *wants);
            }
            Input::Say(Say::Rid(at)) => {
                let it = self.readers[*at].take().expect("it is here");
                it.leave(&mut self.end);
            }
            Input::Unfollow => {
                self.end.unfollow(self.track);
                for it in self.readers.drain(..).flatten() {
                    it.leave(&mut self.end);
                }
            }
            Input::Say(it) => assert!(say(&mut self.end, &mut self.feeds, it), "{it:?}"),
            Input::Close => self.end.close_track(self.track),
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
            Input::Group if self.carries != Carries::Payloads => {
                timed_group(&mut self.end, self.track, *groups, self.size);
                *groups += 1;
            }
            _ => return self.tell_any(groups, input),
        }
        0
    }

    /// What it does with a track of datagrams instead. False if that is the same as with any other.
    fn tell_feed(&mut self, feed: DatagramTrack, groups: &mut u64, input: &Input) -> bool {
        match input {
            Input::Group => {
                let bytes = frame(*groups, self.size);
                let sent = self.end.write_datagram(feed, *groups, &bytes);
                assert!(sent == Written::Held || sent == Written::Unread);
                *groups += 1;
            }
            Input::End => self.end.finish_datagrams(feed),
            Input::Close => self.end.abort_datagrams(feed),
            Input::Update(_) => {
                self.end
                    .update_datagrams(self.subscription.expect("it did"), 1);
            }
            Input::Subscribe => {
                let names = self.names.as_ref();
                self.subscription = self.end.subscribe_datagrams("a", names, "v", 0, feed);
            }
            Input::Datagram(bytes) => self.end.recv_datagram(bytes),
            _ => return false,
        }
        true
    }

    /// Takes the datagrams that it has for the peer.
    fn send(&mut self) {
        loop {
            match self.end.next_datagram() {
                Sending::Idle => return,
                Sending::Busy => {}
                Sending::Ready { .. } => self.sent.push(self.end.datagram().to_vec()),
            }
        }
    }

    /// Reads the datagrams that came.
    fn read_feed(&mut self) {
        let Some(input) = self.input else { return };
        loop {
            match self.end.poll_datagram(input, 0) {
                Found::Wait => return,
                Found::End => {
                    self.is_read = true;
                    return;
                }
                Found::Failed => {
                    self.broken = Some("our side of the track failed");
                    return;
                }
                Found::Datagram { time, .. } => {
                    if self.end.datagram_bytes(input) != Some(&frame(time, self.size)) {
                        self.broken = Some("a datagram has other bytes");
                    }
                    self.groups.push(time);
                }
            }
        }
    }

    /// The next thing that the driver has to do.
    fn next(&mut self) -> Option<Event> {
        loop {
            match self.end.next() {
                Event::Busy | Event::DatagramsInfo(_) => {}
                Event::Datagrams => self.send(),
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
        self.read_track();
        self.read_feed();
        for it in self.readers.iter_mut().flatten() {
            if let Err(error) = it.read(&mut self.end, self.size) {
                self.broken = Some(error);
            }
        }
        if self.groups.contains(&RIVAL) {
            self.broken = Some(OTHER_GIVEN);
        }
        if let Some(mut timed) = self.timed.take() {
            while self.read_timed(&mut timed) {}
            self.timed = Some(timed);
        }
    }

    /// Reads one step of a timed track. False if there is nothing now.
    fn read_timed(&mut self, timed: &mut Timed) -> bool {
        match timed {
            Timed::Inflated(reader, inflater) => match self.end.poll(*reader, 0) {
                Step::Wait => return false,
                Step::End => {
                    self.is_read = true;
                    return false;
                }
                Step::Group(key) => self.enter(key),
                Step::Chunk { left, .. } => {
                    if self.end.time(*reader) != Some(self.key) {
                        self.broken = Some("a frame has another time");
                    }
                    match self.end.inflate(*reader, left, inflater) {
                        Inflated::More => {}
                        Inflated::Frame(_) => self.bytes.extend(inflater.next_part().expect("one")),
                        _ => self.broken = Some("a frame can't be inflated"),
                    }
                }
                Step::Finished(_) => {
                    let is_right = self.bytes == frame(self.key / APART, self.size);
                    self.finish(is_right);
                }
                Step::Cut(_) => self.broken = Some("a whole group ended as if it was cut"),
                Step::Lost => {}
            },
            Timed::Headers(reader) => match self.end.poll_headers(reader, 0) {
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
            },
        }
        true
    }

    fn enter(&mut self, key: u64) {
        self.key = key;
        self.bytes.clear();
    }

    fn finish(&mut self, is_right: bool) {
        if is_right {
            self.groups.push(self.key / APART);
        } else {
            self.broken = Some("a group has other bytes");
        }
    }
}

/// The same group on a timed track, compressed.
fn timed_group(end: &mut Endpoint, track: Track, number: u64, size: u64) {
    let time = number * APART;
    let group = end.append(track, time).expect("room");
    let bytes = end.deflate(group, &frame(number, size)).expect("room");
    assert_eq!(end.write_at(group, time, &bytes, 0), Some(bytes.len()));
    assert!(end.finish_at(group, time + 1));
}

fn say(end: &mut Endpoint, feeds: &mut Feeds, it: &Say) -> bool {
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
        Say::Offer(name) => {
            let track = end.open_datagrams().expect("room");
            feeds.insert(name, track);
            end.publish_datagrams("a", &named("a"), name, 0, Some(1000), track)
        }
        Say::Withhold(name) => {
            end.abort_datagrams(feeds.remove(name).expect("it was offered"));
            true
        }
        Say::Complete(is_complete) => end.set_complete("a", &named("a"), is_complete),
        Say::List | Say::Unlist | Say::Come(_) | Say::Change(..) | Say::Rid(_) => {
            unreachable!("it is for its application")
        }
    }
}

impl World {
    /// Whether these bytes, which are the next on this lane, get lost.
    fn loses(&mut self, name: Name) -> bool {
        let is_ours = name.0 == PUBLISHER;
        let is_bidi = self.lanes[&name].is_bidi;
        match self.scene.bug {
            Bug::LostAnswer => {
                let is_followed = self.scene.is_followed;
                let stream = if is_followed { FOLLOW } else { SUBSCRIBE };
                is_ours && self.lanes[&name].receiver == Some(stream)
            }
            Bug::LostNews(before) if name == (PUBLISHER, ANNOUNCE) => {
                self.news += 1;
                self.news - 1 == before
            }
            Bug::LostTracks(before) if is_ours && is_bidi && !self.scene.heard.is_empty() => {
                self.news += 1;
                self.news - 1 == before
            }
            _ => false,
        }
    }

    /// Whether nothing may be sent on it now, as it has a group and the peer has no rights.
    fn is_barred(&self, name: Name) -> bool {
        name.0 == PUBLISHER
            && name.1 >= FIRST_GROUP
            && !self.lanes[&name].is_bidi
            && self.clocks[name.0] >= self.until
    }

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
            wire: Vec::new(),
            sent: 0,
            has_repeated: false,
            owed: Vec::new(),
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
        if scene.has_track && !scene.is_followed {
            for side in [PUBLISHER, SUBSCRIBER] {
                for say in scene.says[side] {
                    world.act(side, Input::Say(*say));
                }
            }
            world.said = scene.says.map(<[Say]>::len);
        }
        // An end that never says anything of announcements opens its Announce Stream all the same.
        if scene.says == SCENE.says || scene.is_followed || !scene.heard.is_empty() {
            for side in [PUBLISHER, SUBSCRIBER] {
                world.deliver((side, ANNOUNCE)).expect("it opened it");
            }
        }
        // Of the scenes in which more than one thing is said, none has the track's properties late.
        if scene.is_followed && scene.says[SUBSCRIBER].len() > 1 {
            let say = Act::Say(SUBSCRIBER);
            world.step(say, &mut Vec::new()).expect("one is there");
            for name in [(SUBSCRIBER, FOLLOW + 1), (PUBLISHER, FOLLOW)] {
                world.deliver(name).expect("it asks for them");
            }
        }
        world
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
        for it in &end.sent[self.sent.min(end.sent.len())..] {
            if self.clocks[side] >= self.until {
                self.broken = Some("a datagram went to a peer without rights");
            }
            self.wire.push(it.clone());
            self.sent += 1;
        }
        // Their order is nobody's.
        self.wire.sort_unstable();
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
            let Some(event) = self.carry(side, end, event) else {
                continue;
            };
            match event {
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
                // Which stream goes first is up to the scene, whatever an update makes of it.
                Event::Priority { .. } => {}
                Event::Over(..) => self.broken = Some("a followed track is over by itself"),
                Event::Estimate(_) | Event::Target(_) => self.broken = Some("nobody probes"),
                _ => unreachable!("`next` or `carry` handles it"),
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
}

impl Machine for World {
    type Event = Act;
    type Output = ();

    fn step(&mut self, event: Act, _: &mut Vec<()>) -> Result<(), Disabled> {
        if !self.can(&event) {
            return Err(Disabled);
        }
        match event {
            Act::Close => {
                self.has_closed = true;
                self.act(PUBLISHER, Input::Close);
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
            Act::Arrive(at, is_kept) => {
                let bytes = self.wire[at].clone();
                if is_kept {
                    self.has_repeated = true;
                } else {
                    self.wire.remove(at);
                }
                let mut end = self.end(SUBSCRIBER);
                let is_live = (end.subscription)
                    .is_some_and(|it| end.end.datagrams_info(it).is_some())
                    && self.outcome.is_none();
                if is_live {
                    // Its type, its ID, and then its time.
                    self.owed.push(bytes[2].into());
                }
                self.tell(SUBSCRIBER, &mut end, Input::Datagram(bytes));
                if end.groups != self.owed {
                    self.broken = Some(OTHER_FED);
                }
            }
            Act::Lose(at) => {
                self.wire.remove(at);
            }
            _ => return self.step_any(event),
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
        self.broken.is_none()
            && self.closed.is_none()
            && match act {
                Act::Group | Act::End if !scene.has_track || self.has_closed => false,
                Act::Close => scene.closes && !self.has_closed,
                Act::Say(side) => self.said[*side] < scene.says[*side].len(),
                // A reader that waits for a gap also has a timer, after which it goes on without. So has nobody else in
                // `Forever`.
                Act::Tick(_) => scene.life != Life::Forever,
                Act::Withdraw => scene.life == Life::Retries && !self.has_withdrawn,
                Act::Depart => {
                    matches!(scene.life, Life::Drains(_) | Life::Closes(_))
                        && self.deadline.is_none()
                }
                Act::Arrive(at, is_kept) => {
                    *at < self.wire.len() && !(*is_kept && self.has_repeated)
                }
                Act::Lose(at) => *at < self.wire.len(),
                _ => self.can_any(act),
            }
    }

    /// The subscriber heard what became of its subscription, or has none, or nobody can tell it any more.
    fn is_settled(&self) -> bool {
        match self.scene.life {
            Life::Drains(PUBLISHER) | Life::Closes(PUBLISHER) if self.closed.is_some() => true,
            _ if self.scene.is_followed => self.is_followed(),
            _ => self.outcome.is_some() || !self.has_asked || !self.scene.has_track,
        }
    }

    /// Nothing is under way, and no endpoint has a stream but for announcements, the tokens that it presents and a listing that
    /// goes on, or the connection is closed.
    fn is_at_rest(&self) -> bool {
        if self.closed.is_some() || !self.wire.is_empty() {
            return self.closed.is_some();
        }
        // It hears all again to get there, which is most of what a scene costs.
        let subscriber = self.end(SUBSCRIBER);
        let is_open = |it: &Listing| matches!(it.how, How::Open | How::Synced);
        let mut says = self.scene.says.iter().copied().flatten();
        // The endpoint may keep a subscription for the readers.
        let has_control = subscriber.readers.iter().any(Option::is_some)
            || says.any(|it| *it == Say::Ask)
            || subscriber.listings.iter().any(is_open);
        let are_done = self.lanes.iter().all(|(name, it)| {
            let is_over = it.is_over && (it.fin || it.reset.is_some());
            let may_stay = if it.is_bidi {
                has_control
            } else {
                name.1 == ANNOUNCE
            };
            let stays = may_stay && !it.fin && it.reset.is_none();
            it.stop.is_none() && (is_over || stays && it.bytes.is_empty() && !it.is_full)
        });
        let are_quiet = || subscriber.end.is_quiet() && self.end(PUBLISHER).end.is_quiet();
        are_done && (has_control || are_quiet())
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
        self.acts(out);
        out.push(Act::Close);
        out.extend([Act::Say(PUBLISHER), Act::Say(SUBSCRIBER)]);
        out.extend([Act::Tick(PUBLISHER), Act::Tick(SUBSCRIBER)]);
        out.extend([Act::Withdraw, Act::Depart]);
        for at in 0..self.wire.len() {
            out.extend([Act::Arrive(at, false), Act::Arrive(at, true), Act::Lose(at)]);
        }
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
        if self.scene.is_followed {
            return self.rests_followed();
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
        if self.scene.is_fed && outcome == Ended::Complete {
            return if groups == self.owed {
                Ok(())
            } else {
                Err(OTHER_FED)
            };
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
                    // A track of datagrams that ended has nothing left for whoever asks then.
                    _ if self.scene.is_fed && self.is_ended && code == UNROUTABLE => true,
                    _ if self.has_closed && self.scene.is_fed => {
                        [UNROUTABLE, INTERNAL].contains(&code)
                    }
                    _ if self.has_closed => code == UNROUTABLE,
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
            Act::Close | Act::Leave | Act::Update | Act::Depart | Act::Arrive(_, true) => None,
            _ => Some(*event),
        }
    }

    fn strong(_: &Act) -> bool {
        false
    }
}

/// What a run may come to, told whether nothing more can happen.
type Goal = Box<dyn Fn(&World, bool) -> bool + Sync>;

fn live(scene: Scene) -> Result<Stats, Error<World>> {
    comes_to(scene, vec![])
}

/// Some run comes to each of `goals` too. The search that checks the rules looks for them, as each search of its own would
/// cost as much again.
fn comes_to(scene: Scene, goals: Vec<Goal>) -> Result<Stats, Error<World>> {
    const NAMES: [&str; 5] = ["1", "2", "3", "4", "5"];
    assert!(goals.len() <= NAMES.len());
    let mut checker = klaw::checker(World::new(scene)).cover("any state", |_, _| true);
    for (name, goal) in NAMES.into_iter().zip(goals) {
        checker = checker.cover(name, goal);
    }
    let covered = checker.live(&[Property::eventually(
        "the subscription ends and both endpoints come to rest",
        |it: &World| it.is_settled() && it.is_at_rest(),
    )])?;
    Ok(covered.stats)
}

/// Every order keeps the rules and comes to rest, and some come to each of these.
fn passes(scene: Scene, goals: Vec<Goal>) {
    let stats = comes_to(scene, goals).unwrap_or_else(|error| panic!("{scene:?}: {error}"));
    println!("{scene:?}: {stats:?}");
}

/// The same, and some end in each of these ways.
fn holds(scene: Scene, outcomes: &[Ended]) {
    let ends = |it: &Ended| -> Goal {
        let outcome = Some(*it);
        Box::new(move |it, is_quiet| is_quiet && it.outcome == outcome)
    };
    passes(scene, outcomes.iter().map(ends).collect());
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
    holds(scene, &[Ended::Complete, Ended::Refused(UNROUTABLE)]);
}

/// Only announcements.
const NEWS: Scene = Scene {
    has_track: false,
    ..FEW
};

/// Every order keeps the rules and comes to rest with the right broadcasts on both sides.
fn shows(scene: Scene) {
    passes(scene, vec![]);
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
        let shows = Box::new(|it: &World, _| !it.end(SUBSCRIBER).shown.is_empty());
        passes(scene, vec![shows]);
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
    let ends = |heard: &'static &[Heard]| -> Goal {
        Box::new(move |it, is_quiet| is_quiet && it.has_heard(heard))
    };
    passes(scene, scene.heard.iter().map(ends).collect());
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

/// A track of two datagrams, whose subscriber is there from the start.
const FED: Scene = Scene {
    is_fed: true,
    before: 0,
    later: 2,
    ..SCENE
};

/// Each datagram that comes after DATAGRAMS_INFO is read once for each time that it comes, and no other. The stream ends for both
/// sides, however few streams or bytes there is room for.
#[test]
fn a_track_of_datagrams_comes_as_it_comes() {
    let few = Scene {
        streams: FEW.streams,
        later: 1,
        ..FED
    };
    for scene in [FED, few, Scene { room: 3, ..few }] {
        passes(
            scene,
            vec![
                Box::new(|it, is_quiet| is_quiet && it.outcome == Some(Ended::Complete)),
                Box::new(|it, _| it.owed.is_empty()),
                Box::new(|it, _| it.owed == [0]),
                Box::new(|it, _| it.owed == [0, 0]),
                // Only of two datagrams can the later one come first.
                Box::new(move |it, _| scene.later == 1 || it.owed == [1, 0]),
            ],
        );
    }
}

#[test]
fn a_track_of_datagrams_can_end_early() {
    let one = Scene { later: 1, ..FED };
    let leaves = Scene {
        leaves: true,
        ends: Some(0),
        ..one
    };
    holds(leaves, &[Ended::Complete, Ended::Unsubscribed]);
    let closes = Scene {
        closes: true,
        ..one
    };
    let refused = [UNROUTABLE, INTERNAL].map(Ended::Refused);
    holds(closes, &[Ended::Complete, refused[0], refused[1]]);
    let unknown = Scene {
        is_offered: false,
        later: 0,
        is_setup_late: true,
        ..FED
    };
    holds(unknown, &[Ended::Refused(UNROUTABLE)]);
}

/// No datagram leaves once the rights to it ended.
#[test]
fn rights_to_datagrams_end_at_the_worst_moment() {
    let scene = Scene {
        life: Life::Expires,
        later: 1,
        ..FED
    };
    holds(scene, &[Ended::Complete, Ended::Refused(UNAUTHORIZED)]);
}

#[test]
fn a_session_can_end_with_a_track_of_datagrams() {
    for side in [PUBLISHER, SUBSCRIBER] {
        let scene = Scene {
            life: Life::Closes(side),
            later: 1,
            ..FED
        };
        holds(scene, &[Ended::Complete]);
    }
}

#[test]
fn a_lost_answer_about_datagrams_is_found() {
    let scene = Scene {
        bug: Bug::LostAnswer,
        ..FED
    };
    assert!(live(scene).is_err());
}
