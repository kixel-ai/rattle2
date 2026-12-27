//! What the tests of endpoints have in common: two of them over lanes that a test can block, or one with a peer that says what the
//! test wants.
#![allow(dead_code, reason = "each test program uses some of it")]

pub use moq_ietf_session as session;
use moq_ietf_session::{Endpoint, Event, Start, Stream, Track};

#[path = "../../../session_endpoints.rs"]
mod session_endpoints;

pub use session_endpoints::{Pair, Read, put, read};

/// What an endpoint calls the first of its streams with one direction that has a group.
pub const FIRST_GROUP: u64 = 1;

pub fn endpoint(is_client: bool) -> Endpoint {
    Endpoint::new(1 << 16, 64, 256, is_client)
}

/// What happened, in words.
pub fn say(event: &Event) -> String {
    match event {
        Event::Open { stream, .. } => format!("open {}", stream.serial()),
        Event::Write(it) => format!("write {}", it.serial()),
        Event::Finish(it) => format!("finish {}", it.serial()),
        Event::Reset(it, code) => format!("reset {} {code:#x}", it.serial()),
        Event::Stop(it, code) => format!("stop {} {code:#x}", it.serial()),
        Event::Read(it) => format!("read {}", it.serial()),
        Event::Complete(it) => format!("complete {}", it.serial()),
        Event::Unsubscribed(it) => format!("unsubscribed {}", it.serial()),
        Event::Refused(it, code) => format!("refused {} {code:#x}", it.serial()),
        Event::Close(code) => format!("close {code:#x}"),
        Event::GoAway => "goaway".into(),
        Event::Accepted(it) => format!("accepted {}", it.serial()),
        Event::Offered(it) => format!("offered {}", it.serial()),
        Event::Skipped(it) => format!("skipped {}", it.serial()),
        Event::Announced => "announced".into(),
        Event::Busy | Event::Idle => unreachable!("nobody is told of these"),
    }
}

pub fn log(pair: &Pair) -> Vec<String> {
    let events = pair.events.iter();
    events
        .map(|(at, it)| format!("{at}: {}", say(it)))
        .collect()
}

/// One endpoint, and a peer that says what the test wants.
pub struct Alone {
    pub end: Endpoint,
    /// What the endpoint wrote to each stream, by its name.
    pub said: std::collections::BTreeMap<u64, Vec<u8>>,
    pub log: Vec<String>,
    /// The streams that the endpoint opened.
    pub streams: Vec<Stream>,
    /// The track that it publishes, or subscribes to.
    pub track: Track,
    pub now: u64,
    /// The peer sent something on a stream of one direction that starts like a SETUP.
    is_greeted: bool,
}

/// The peer's SETUP, without an option.
pub const SETUP: [u8; 3] = [0xaf, 0, 0];

/// What an endpoint calls its subscription, which it opens after its SETUP's stream.
pub const ASKED: u64 = 1;

/// SUBSCRIBE_OK for a track with this alias, and none of its objects.
pub fn accepts(alias: u8) -> [u8; 4] {
    [4, 2, alias, 0]
}

/// PUBLISH_DONE as the track ended, after so many streams.
pub fn done(count: u8) -> [u8; 5] {
    [0xb, 3, 2, count, 0]
}

/// A group's stream with one object of these bytes, and then its end.
pub fn stream(alias: u8, key: u8, object: &[u8]) -> Vec<u8> {
    let head = [0x50, alias, key, 0, 0, object.len() as u8];
    [&head[..], object, &[0, 0, 3]].concat()
}

/// SUBSCRIBE to `a` and `v` with these parameters, whose count goes first.
pub fn asks(request: u8, parameters: &[u8]) -> Vec<u8> {
    let body = [&[request, 1, 1, b'a', 1, b'v'][..], parameters].concat();
    [&[3, body.len() as u8][..], &body].concat()
}

/// REQUEST_UPDATE with these parameters.
pub fn changes(request: u8, parameters: &[u8]) -> Vec<u8> {
    let body = [&[request][..], parameters].concat();
    [&[2, body.len() as u8][..], &body].concat()
}

impl Alone {
    pub fn new(mut end: Endpoint) -> Alone {
        let track = end.open_track().unwrap();
        let mut it = Alone {
            end,
            said: Default::default(),
            log: Vec::new(),
            streams: Vec::new(),
            track,
            now: 0,
            is_greeted: false,
        };
        it.turn();
        it
    }

    /// It opened the connection, and subscribes to all of a track.
    pub fn subscriber() -> (Alone, Stream) {
        Alone::limited(endpoint(true))
    }

    pub fn limited(end: Endpoint) -> (Alone, Stream) {
        let mut it = Alone::new(end);
        let stream = it
            .end
            .subscribe("a", "v", Start::Oldest, None, 0, it.track)
            .unwrap();
        assert_eq!(stream.serial(), ASKED);
        it.turn();
        (it, stream)
    }

    /// The peer opened the connection, and this has the track's groups up to `count`.
    pub fn publisher(count: u64) -> Alone {
        let mut it = Alone::new(endpoint(false));
        assert!(it.end.publish("a", "v", it.track));
        for key in 0..count {
            put(&mut it.end, it.track, key, &[key as u8]);
        }
        it
    }

    /// Does what it asks for.
    pub fn turn(&mut self) {
        loop {
            let event = self.end.next();
            match event {
                Event::Busy => continue,
                Event::Idle => return,
                Event::Write(stream) => loop {
                    let bytes = self.end.bytes(stream).to_vec();
                    self.end.wrote(stream, bytes.len());
                    if bytes.is_empty() {
                        break;
                    }
                    self.said.entry(stream.serial()).or_default().extend(bytes);
                },
                _ => {
                    if let Event::Open { stream, .. } = event {
                        self.streams.push(stream);
                    }
                    self.log.push(say(&event));
                }
            }
        }
    }

    /// Opens a stream with these bytes, and says how many of them it took. A SETUP goes before the first request.
    pub fn open(&mut self, is_bidi: bool, bytes: &[u8]) -> (Stream, usize) {
        if is_bidi && !self.is_greeted {
            self.open(false, &SETUP);
        }
        self.open_early(is_bidi, bytes)
    }

    /// The same, but whether there was a SETUP or not.
    pub fn open_early(&mut self, is_bidi: bool, bytes: &[u8]) -> (Stream, usize) {
        self.is_greeted |= !is_bidi && bytes.starts_with(&SETUP[..2]);
        let stream = self
            .end
            .accept(is_bidi)
            .unwrap_or_else(|| panic!("it has room: {:?}", self.log));
        let taken = self.end.recv(stream, bytes);
        self.turn();
        (stream, taken)
    }

    /// The same for one direction, and ends it if it took all.
    pub fn send(&mut self, bytes: &[u8]) -> Stream {
        let (stream, taken) = self.open(false, bytes);
        if taken == bytes.len() {
            self.end.fin(stream);
            self.turn();
        }
        stream
    }

    pub fn tell(&mut self, stream: Stream, bytes: &[u8]) {
        assert_eq!(self.end.recv(stream, bytes), bytes.len());
        self.turn();
    }

    pub fn wait(&mut self, millis: u64) {
        self.now += millis;
        self.end.advance(self.now);
        self.turn();
    }

    /// The groups that a reader finds, and which of them are whole.
    pub fn groups(&mut self) -> Vec<(u64, bool)> {
        let reader = self.end.open_reader(self.track, Some(0)).unwrap();
        let mut all = Vec::new();
        for it in read(&mut self.end, reader) {
            match it {
                Read::Group(key) => all.push((key, false)),
                Read::Finished => all.last_mut().unwrap().1 = true,
                Read::Frame(_) | Read::Cut | Read::Lost => {}
            }
        }
        self.end.close_reader(reader);
        all
    }

    /// The stream that it opened under this name.
    pub fn opened(&self, name: u64) -> Stream {
        let mut streams = self.streams.iter();
        *streams.find(|it| it.serial() == name).unwrap()
    }

    pub fn has(&self, event: &str) -> bool {
        self.log.iter().any(|it| it == event)
    }

    /// The code with which it closed the connection.
    pub fn closed(&self) -> Option<&str> {
        self.log.iter().find_map(|it| it.strip_prefix("close "))
    }
}
