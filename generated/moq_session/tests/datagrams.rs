//! One endpoint, and a peer that takes tracks of datagrams from it or gives it some. What each contract leaves open: what is said
//! and when, and what a peer can cost.

use std::collections::BTreeMap;

use moq_session::{
    Config, DatagramReader, DatagramTrack, DatagramsInfo, Endpoint, Event, Found, Identity, Info,
    Limits, Origin, Probing, RangeLimits, Rights, Sending, Start, Stream, Written,
};

/// Whether to take few inputs, as Miri does and a build without optimizations. `snek test` sets the variable.
const IS_SMOKE: bool = cfg!(miri) || option_env!("SNEK_SMOKE").is_some();

const VIOLATION: u32 = 0x3;

const INTERNAL: u32 = 0x0;
const CANCEL: u32 = 0x1;
const GOING_AWAY: u32 = 0x4;
const MALFORMED_TRACK: u32 = 0x12;
const NOT_SUPPORTED: u32 = 0x30;
const NOT_FOUND: u32 = 0x33;
const UNROUTABLE: u32 = 0x36;
const UNAUTHORIZED: u32 = 0x3b;

/// The largest datagram, with all before its payload.
const LIMIT: usize = 1200;

/// The last time of a track with units.
const MAX_TIME: u64 = (1 << 61) - 1;

/// DATAGRAMS_INFO with a priority of 0 and 1,000 units per second.
const INFO: &[u8] = &[3, 128, 0x83, 0xe8];

fn named(text: &str) -> Identity {
    Identity::named(text).unwrap()
}

/// In moq-lite-07's form, where the leading ones count the bytes that follow.
fn varint(value: u64) -> Vec<u8> {
    let more = (0..8).find(|it| value < 1 << (7 * it + 7)).unwrap_or(8);
    let all = value.to_be_bytes();
    let first = 0xff00_u16.wrapping_shr(more as u32) as u8;
    if more == 8 {
        return [&[first], &all[..]].concat();
    }
    let mut wire = all[7 - more..].to_vec();
    wire[0] |= first;
    wire
}

/// A DATAGRAMS, after the number of its stream.
fn asking(id: u64, broadcast: &str, name: &str, priority: i8) -> Vec<u8> {
    let mut body = varint(id);
    body.push(broadcast.len() as u8);
    body.extend(broadcast.as_bytes());
    body.extend([0, 0, 0, name.len() as u8]);
    body.extend(name.as_bytes());
    body.push(biased(priority));
    [&[9, body.len() as u8], &body[..]].concat()
}

/// A SUBSCRIBE for all groups of a track.
fn subscribing(id: u64) -> Vec<u8> {
    let body = [
        &varint(id)[..],
        &[1, b'a', 0, 0, 0, 1, b'v', 1, 128, 0, 0, 0, 0],
    ]
    .concat();
    [&[2, body.len() as u8], &body[..]].concat()
}

fn biased(priority: i8) -> u8 {
    (i16::from(priority) + 128) as u8
}

fn datagram(id: u64, time: u64, payload: &[u8]) -> Vec<u8> {
    [&[0], &varint(id)[..], &varint(time), payload].concat()
}

struct Peer {
    end: Endpoint,
    /// What the endpoint wrote on each stream, and how its halves ended. The code of a FIN is 0, and it is also in `finished`.
    said: BTreeMap<u64, Vec<u8>>,
    ended: Vec<(u64, u32)>,
    finished: Vec<u64>,
    stopped: Vec<(u64, u32)>,
    opened: Vec<(Stream, bool)>,
    /// Which subscriptions had their answer, and how they ended. `None` if they are complete.
    infos: Vec<u64>,
    done: Vec<(u64, Option<u32>)>,
    /// What the endpoint sent, with the priority of each.
    datagrams: Vec<(i8, Vec<u8>)>,
    /// The transport takes no bytes of streams.
    is_stuck: bool,
    closed: Option<u32>,
}

fn endpoint(rights: Rights) -> Endpoint {
    let config = Config {
        limits: Limits {
            streams: 256,
            groups: 32,
        },
        ranges: RangeLimits::new(),
        is_client: true,
        takes_tokens: false,
        probing: Probing::None,
        origin: Origin::new(7),
    };
    let mut end = Endpoint::with_config(1 << 16, 256, 16, config, rights, None, None);
    end.set_datagram_max(LIMIT);
    end
}

impl Peer {
    fn new() -> Peer {
        Peer::with(endpoint(Rights::all()))
    }

    fn with(end: Endpoint) -> Peer {
        let mut peer = Peer {
            end,
            said: BTreeMap::new(),
            ended: Vec::new(),
            finished: Vec::new(),
            stopped: Vec::new(),
            opened: Vec::new(),
            infos: Vec::new(),
            done: Vec::new(),
            datagrams: Vec::new(),
            is_stuck: false,
            closed: None,
        };
        peer.drive();
        peer
    }

    /// Does what the endpoint asks for.
    fn drive(&mut self) {
        while self.drive_streams() {
            self.send();
        }
    }

    /// The same, until there may be datagrams. Whether there may.
    fn drive_streams(&mut self) -> bool {
        loop {
            match self.end.next() {
                Event::Idle => return false,
                Event::Datagrams => return true,
                Event::Open {
                    stream, is_bidi, ..
                } => self.opened.push((stream, is_bidi)),
                Event::Write(stream) if !self.is_stuck => self.write(stream),
                Event::Finish(it) => {
                    self.ended.push((it.serial(), 0));
                    self.finished.push(it.serial());
                }
                Event::Reset(it, code) => self.ended.push((it.serial(), code)),
                Event::Stop(it, code) => self.stopped.push((it.serial(), code)),
                Event::DatagramsInfo(it) => self.infos.push(it.serial()),
                Event::Complete(it) => self.done.push((it.serial(), None)),
                Event::Refused(it, code) => self.done.push((it.serial(), Some(code))),
                Event::Unsubscribed(it) => self.done.push((it.serial(), Some(0))),
                Event::Close(code) => self.closed = Some(code),
                _ => {}
            }
        }
    }

    fn write(&mut self, stream: Stream) {
        loop {
            let bytes = self.end.bytes(stream);
            let count = bytes.len();
            self.said.entry(stream.serial()).or_default().extend(bytes);
            self.end.wrote(stream, count);
            if count == 0 {
                return;
            }
        }
    }

    /// Takes all datagrams.
    fn send(&mut self) {
        loop {
            match self.end.next_datagram() {
                Sending::Idle => return,
                Sending::Busy => {}
                Sending::Ready { priority } => {
                    let bytes = self.end.datagram().to_vec();
                    assert!(!bytes.is_empty());
                    self.datagrams.push((priority, bytes));
                }
            }
        }
    }

    /// What it sent since the last time.
    fn sent(&mut self) -> Vec<Vec<u8>> {
        self.drive();
        let all = std::mem::take(&mut self.datagrams);
        all.into_iter().map(|it| it.1).collect()
    }

    /// Opens a stream that says this.
    fn ask(&mut self, wire: &[u8]) -> Stream {
        let stream = self.end.accept(true).unwrap();
        self.say(stream, wire);
        stream
    }

    fn say(&mut self, stream: Stream, wire: &[u8]) {
        assert_eq!(self.end.recv(stream, wire), wire.len());
        self.drive();
    }

    fn end_of(&self, stream: Stream) -> Option<u32> {
        let mut ends = self.ended.iter().filter(|it| it.0 == stream.serial());
        let end = ends.next().map(|it| it.1);
        assert_eq!(ends.next(), None, "it can't end twice");
        end
    }

    fn done(&self, stream: Stream) -> Vec<Option<u32>> {
        let all = self.done.iter().filter(|it| it.0 == stream.serial());
        all.map(|it| it.1).collect()
    }

    /// Offers a track of datagrams of `a`.
    fn offer(&mut self, name: &str, priority: i8) -> DatagramTrack {
        let track = self.end.open_datagrams().unwrap();
        let is_offered =
            self.end
                .publish_datagrams("a", &named("i"), name, priority, Some(1000), track);
        assert!(is_offered);
        track
    }

    fn put(&mut self, track: DatagramTrack, time: u64, payload: &[u8]) {
        assert!(self.end.write_datagram(track, time, payload) == Written::Held);
    }

    /// Subscribes to a track of the peer's, whose first subscription has the ID 0.
    fn subscribe(&mut self) -> (Stream, DatagramTrack, DatagramReader) {
        let sink = self.end.open_datagrams().unwrap();
        let reader = self.end.read_datagrams(sink).unwrap();
        let stream = (self.end)
            .subscribe_datagrams("a", None, "v", 5, sink)
            .unwrap();
        self.drive();
        (stream, sink, reader)
    }

    /// What a reader finds until it has to wait, and then whether its track is over.
    fn read(&mut self, reader: DatagramReader) -> (Vec<(u64, Vec<u8>)>, Option<bool>) {
        let mut all = Vec::new();
        loop {
            match self.end.poll_datagram(reader, 3) {
                Found::Wait => return (all, None),
                Found::End => return (all, Some(true)),
                Found::Failed => return (all, Some(false)),
                Found::Datagram { time, len } => {
                    let bytes = self.end.datagram_bytes(reader).unwrap();
                    assert_eq!(bytes.len(), len as usize);
                    all.push((time, bytes.to_vec()));
                }
            }
        }
    }
}

// ---- What we send

#[test]
fn a_subscriber_gets_what_comes_from_then_on() {
    let mut peer = Peer::new();
    let track = peer.offer("v", -3);
    assert!(peer.end.write_datagram(track, 1, b"early") == Written::Unread);
    let stream = peer.ask(&asking(300, "a", "v", 7));
    let said = [&[3, 125][..], &INFO[2..]].concat();
    assert_eq!(peer.said[&stream.serial()], said);
    assert_eq!(peer.sent(), [[0; 0]; 0]);
    let times = [0, 127, 128, 1 << 14, (1 << 56) - 1, 1 << 56, MAX_TIME];
    for time in times {
        peer.put(track, time, b"one");
    }
    // `moq-net` has no such time, but for a track without units.
    peer.put(track, MAX_TIME + 1, b"late");
    peer.put(track, u64::MAX, b"late");
    peer.put(track, 5, b"");
    let mut wanted: Vec<_> = times.iter().map(|it| datagram(300, *it, b"one")).collect();
    wanted.push(datagram(300, 5, b""));
    assert_eq!(peer.sent(), wanted);
    assert_eq!((peer.end_of(stream), peer.closed), (None, None));
    // Its end comes after what was written before.
    peer.put(track, 6, b"last");
    peer.end.finish_datagrams(track);
    assert_eq!(peer.sent(), [datagram(300, 6, b"last")]);
    assert_eq!(peer.finished.last(), Some(&stream.serial()));
    assert!(peer.end.write_datagram(track, 7, b"late") == Written::Refused);
    // The peer ends its half too, and nothing is left.
    peer.end.fin(stream);
    peer.drive();
    assert_eq!((peer.end.held(), peer.closed), (0, None));
}

/// Each datagram that is too large is dropped, and those after it aren't held up.
#[test]
fn only_what_fits_leaves() {
    for most in [100, LIMIT - 1, LIMIT, LIMIT + 1, 65_535, usize::MAX] {
        for time in [0, 1 << 20, MAX_TIME] {
            let mut peer = Peer::new();
            peer.end.set_datagram_max(most);
            let track = peer.offer("v", 0);
            peer.ask(&asking(200, "a", "v", 0));
            let before = datagram(200, time, b"").len();
            let limit = most.min(LIMIT);
            for size in [limit - 1, limit, limit + 1, limit + 500, 65_535 + before] {
                peer.put(track, time, &vec![7; size - before]);
            }
            peer.put(track, time, b"small");
            let sizes: Vec<usize> = peer.sent().iter().map(Vec::len).collect();
            assert_eq!(sizes, [limit - 1, limit, before + 5], "{most} {time}");
        }
    }
}

/// The path may take less than it did. The driver says so, and the next datagram heeds it.
#[test]
fn the_limit_can_change() {
    let mut peer = Peer::new();
    let track = peer.offer("v", 0);
    let stream = peer.ask(&asking(0, "a", "v", 0));
    for (most, count) in [(50, 1), (49, 0), (0, 0), (50, 1)] {
        peer.end.set_datagram_max(most);
        peer.put(track, 1, &[1; 47]);
        assert_eq!(peer.sent().len(), count, "{most}");
    }
    assert_eq!(peer.end_of(stream), None);
}

/// Nothing leaves before DATAGRAMS_INFO is on its way. What waits for that is still fresh, or gone.
#[test]
fn nothing_leaves_before_its_info() {
    for (later, count) in [(20, 1), (21, 0)] {
        let mut peer = Peer::new();
        let track = peer.offer("v", 0);
        peer.is_stuck = true;
        let stream = peer.ask(&asking(0, "a", "v", 0));
        peer.put(track, 1, b"early");
        peer.drive();
        // Some of it isn't enough.
        assert_eq!(peer.end.bytes(stream), INFO);
        peer.end.wrote(stream, 3);
        peer.drive();
        assert_eq!(peer.datagrams, []);
        peer.end.advance(later);
        peer.is_stuck = false;
        peer.write(stream);
        assert_eq!(peer.sent().len(), count, "{later}");
        assert_eq!(peer.closed, None);
    }
}

/// The subscribers' priorities come first, then the publisher's, and equals take turns.
#[test]
fn urgent_datagrams_go_first() {
    let mut peer = Peer::new();
    let tracks = [("a", 0), ("b", 9), ("c", 0), ("d", 0)].map(|(name, own)| peer.offer(name, own));
    let mut streams = Vec::new();
    for (id, priority) in [(0, 1), (1, 1), (2, 5), (3, 1)] {
        let name = ["a", "b", "c", "d"][id];
        streams.push(peer.ask(&asking(id as u64, "a", name, priority)));
    }
    let round = |peer: &mut Peer| {
        for time in 0..2 {
            for track in tracks {
                peer.put(track, time, b"x");
            }
        }
        let ids: Vec<u8> = peer.sent().iter().map(|it| it[1]).collect();
        ids
    };
    assert_eq!(round(&mut peer), [2, 2, 1, 1, 0, 3, 0, 3]);
    // An update holds at once.
    peer.say(streams[3], &[1, biased(-9)]);
    peer.say(streams[0], &[1, biased(127)]);
    assert_eq!(round(&mut peer), [0, 0, 2, 2, 1, 1, 3, 3]);
    assert_eq!(peer.closed, None);
}

#[test]
fn a_datagram_needs_the_rights_as_they_are_now() {
    // They end while the driver has it in hand.
    let mut peer = Peer::new();
    let track = peer.offer("v", 0);
    let stream = peer.ask(&asking(0, "a", "v", 0));
    peer.put(track, 1, b"one");
    peer.put(track, 2, b"two");
    peer.drive_streams();
    assert!(matches!(peer.end.next_datagram(), Sending::Ready { .. }));
    assert_eq!(peer.end.datagram(), datagram(0, 1, b"one"));
    // Others that still cover the path change nothing.
    let mut some = Rights::none();
    assert!(some.subscribe("a"));
    peer.end.permit(some, None);
    assert_eq!(peer.end.datagram(), datagram(0, 1, b"one"));
    peer.end.permit(Rights::none(), None);
    assert_eq!(peer.end.datagram(), b"");
    peer.send();
    assert_eq!(peer.datagrams, []);
    peer.drive();
    assert_eq!(peer.end_of(stream), Some(UNAUTHORIZED));
    // They come back, but not the subscription.
    peer.end.permit(Rights::all(), None);
    assert_eq!(peer.sent(), [[0; 0]; 0]);

    // The time does the same.
    let mut peer = Peer::new();
    let track = peer.offer("v", 0);
    peer.end.permit(Rights::all(), Some(1000));
    peer.ask(&asking(0, "a", "v", 0));
    peer.end.advance(999);
    peer.put(track, 1, b"one");
    peer.drive_streams();
    assert!(matches!(peer.end.next_datagram(), Sending::Ready { .. }));
    assert_eq!(peer.end.datagram().len(), 6);
    peer.end.advance(1000);
    assert_eq!(peer.end.datagram(), b"");
}

/// How a subscription ends.
type End = fn(&mut Endpoint, Stream);

#[test]
fn nothing_leaves_after_a_subscription() {
    let ends: [(End, Option<u32>); 3] = [
        (|end, it| end.fin(it), Some(0)),
        (|end, it| end.reset(it, 9), Some(CANCEL)),
        (|end, it| end.stopped(it, 9), Some(CANCEL)),
    ];
    for (at, (end, code)) in ends.into_iter().enumerate() {
        let mut peer = Peer::new();
        let track = peer.offer("v", 0);
        let stream = peer.ask(&asking(0, "a", "v", 0));
        peer.put(track, 1, b"one");
        peer.put(track, 2, b"two");
        peer.drive_streams();
        assert!(matches!(peer.end.next_datagram(), Sending::Ready { .. }));
        end(&mut peer.end, stream);
        assert_eq!(peer.end.datagram(), b"", "{at}");
        assert_eq!(peer.sent(), [[0; 0]; 0]);
        assert_eq!((peer.end_of(stream), peer.closed), (code, None), "{at}");
        // The track has no readers any more.
        assert!(peer.end.write_datagram(track, 3, b"x") == Written::Unread);
        peer.end.fin(stream);
        peer.drive();
        assert_eq!(peer.end.held(), 0);
        // The ID is free, and the track goes on.
        peer.ask(&asking(0, "a", "v", 0));
        peer.put(track, 4, b"x");
        assert_eq!(peer.sent().len(), 1);
    }
}

#[test]
fn a_failed_track_resets_its_stream() {
    let mut peer = Peer::new();
    let track = peer.offer("v", 0);
    let stream = peer.ask(&asking(0, "a", "v", 0));
    peer.put(track, 1, b"one");
    peer.end.abort_datagrams(track);
    assert_eq!(peer.sent(), [[0; 0]; 0]);
    let end = peer.ended.last().copied();
    assert_eq!(
        (end, peer.closed),
        (Some((stream.serial(), INTERNAL)), None)
    );
    assert!(!peer.finished.contains(&stream.serial()));
}

#[test]
fn we_say_why_nobody_gets_a_track() {
    let mut few = Rights::none();
    assert!(few.subscribe("b"));
    let cases = [
        (LIMIT, Rights::all(), "a", "x", NOT_FOUND),
        (LIMIT, Rights::all(), "x", "v", UNROUTABLE),
        (LIMIT, few, "a", "v", UNAUTHORIZED),
        // Over QMux nobody may send one.
        (0, Rights::all(), "a", "v", NOT_SUPPORTED),
    ];
    for (most, rights, broadcast, name, code) in cases {
        let mut peer = Peer::with(endpoint(rights));
        peer.end.set_datagram_max(most);
        peer.offer("v", 0);
        // A track of groups has a name of its own.
        let other = peer.end.open_track().unwrap();
        (peer.end).publish("a", &named("i"), "x", Info::new(), other);
        let stream = peer.ask(&asking(0, broadcast, name, 0));
        assert_eq!((peer.end_of(stream), peer.closed), (Some(code), None));
        assert!(!peer.said.contains_key(&stream.serial()));
    }
    let mut peer = Peer::new();
    peer.offer("v", 0);
    peer.ask(&asking(0, "a", "v", 0));
    peer.end.finish_session();
    let stream = peer.ask(&asking(1, "a", "v", 0));
    assert_eq!(peer.end_of(stream), Some(GOING_AWAY));
}

/// The two kinds of tracks have their own names, and their own numbers in the endpoint. Neither ends with the other.
#[test]
fn both_kinds_can_have_a_name() {
    let mut peer = Peer::new();
    let feed = peer.offer("v", 0);
    let track = peer.end.open_track().unwrap();
    assert!(peer.end.publish("a", &named("i"), "v", Info::new(), track));
    let stream = peer.ask(&asking(0, "a", "v", 0));
    peer.end.unpublish(track);
    peer.end.close_track(track);
    peer.put(feed, 1, b"x");
    assert_eq!(peer.sent().len(), 1);
    peer.ask(&asking(1, "a", "v", 0));
    let track = peer.end.open_track().unwrap();
    assert!(peer.end.publish("a", &named("i"), "v", Info::new(), track));
    peer.end.finish_datagrams(feed);
    peer.drive();
    assert_eq!(peer.end_of(stream), Some(0));
    // This one is still offered.
    assert!(!peer.end.publish("a", &named("i"), "v", Info::new(), track));
}

// ---- What a peer may not

/// An ID names one live subscription of either kind.
#[test]
fn an_id_can_only_be_used_once() {
    for (first, second) in [
        (asking(4, "a", "v", 0), asking(4, "a", "v", 0)),
        (asking(4, "a", "v", 0), subscribing(4)),
        (subscribing(4), asking(4, "a", "v", 0)),
        (subscribing(4), subscribing(4)),
        // It is one that nobody would get, too.
        (subscribing(4), asking(4, "x", "v", 0)),
    ] {
        let mut peer = Peer::new();
        peer.offer("v", 0);
        let track = peer.end.open_track().unwrap();
        assert!(peer.end.publish("a", &named("i"), "v", Info::new(), track));
        peer.ask(&first);
        peer.ask(&asking(5, "a", "v", 0));
        assert_eq!(peer.closed, None);
        peer.ask(&second);
        assert_eq!(peer.closed, Some(VIOLATION));
    }
}

#[test]
fn a_peer_may_only_say_updates() {
    // Something unknown, one that is too long, and an update that is.
    let wrong: [&[u8]; 3] = [
        &[9, 1, 0],
        &[9, 9, 0, 1, b'a', 0, 0, 0, 0, 128, 0],
        &[2, 128, 0],
    ];
    for (at, wire) in wrong.into_iter().enumerate() {
        let mut peer = Peer::new();
        peer.offer("v", 0);
        let stream = peer.end.accept(true).unwrap();
        if at == 2 {
            peer.say(stream, &asking(0, "a", "v", 0));
        }
        peer.end.recv(stream, wire);
        peer.drive();
        assert_eq!(peer.closed, Some(VIOLATION), "{at}");
    }
    // A stream that ends early ends only itself.
    let whole = asking(0, "a", "v", 0);
    for count in 1..whole.len() + 1 {
        let mut peer = Peer::new();
        peer.offer("v", 0);
        let stream = peer.end.accept(true).unwrap();
        peer.end.recv(stream, &whole[..count]);
        // Half an update.
        if count == whole.len() {
            peer.end.recv(stream, &[1]);
        }
        peer.end.fin(stream);
        peer.drive();
        assert_eq!(peer.closed, None, "{count}");
        assert!(peer.end_of(stream).is_some_and(|it| it != 0), "{count}");
        assert_eq!(peer.end.held(), 0, "{count}");
    }
}

/// It keeps only the last priority, however many come.
#[test]
fn updates_pile_up_nowhere() {
    let mut peer = Peer::new();
    let track = peer.offer("v", 0);
    peer.is_stuck = true;
    let stream = peer.ask(&asking(0, "a", "v", 0));
    let held = peer.end.held();
    let updates: Vec<u8> = (0..1000).flat_map(|it| [1, it as u8]).collect();
    let rounds = if IS_SMOKE { 1 } else { 100 };
    for _ in 0..rounds {
        let mut rest = &updates[..];
        while !rest.is_empty() {
            rest = &rest[peer.end.recv(stream, rest)..];
            peer.drive();
            assert!(peer.end.held() <= held);
        }
    }
    peer.is_stuck = false;
    peer.write(stream);
    peer.drive();
    peer.put(track, 1, b"x");
    peer.drive();
    assert_eq!(peer.datagrams[0].0, (999 % 256 - 128) as i8);
}

/// They take the same places as all other streams of the peer.
#[test]
fn a_peer_has_so_many_subscriptions() {
    let mut peer = Peer::new();
    let track = peer.offer("v", 0);
    let mut streams = Vec::new();
    while let Some(it) = peer.end.accept(true) {
        peer.say(it, &asking(streams.len() as u64, "a", "v", 0));
        streams.push(it);
        assert!(streams.len() <= 256);
    }
    assert!(streams.len() >= 32, "{}", streams.len());
    peer.put(track, 1, b"x");
    assert_eq!(peer.sent().len(), streams.len());
    for it in streams {
        peer.end.reset(it, 0);
    }
    peer.drive();
    assert_eq!((peer.end.held(), peer.closed), (0, None));
    assert!(peer.end.accept(true).is_some());
}

/// A driver that is slow gets what is new, and nothing piles up: at most 212,992 bytes, where each has 64 more than its payload.
#[test]
fn a_slow_driver_gets_the_newest() {
    let mut peer = Peer::new();
    let track = peer.offer("v", 0);
    peer.ask(&asking(0, "a", "v", 0));
    let count = if IS_SMOKE { 300 } else { 10_000 };
    for time in 0..count {
        peer.put(track, time, &[0; 1000]);
    }
    let sent = peer.sent();
    assert_eq!(sent.len(), 212_992 / 1064);
    assert_eq!(sent.last().unwrap()[..], datagram(0, count - 1, &[0; 1000]));
    // It is also gone after 20 ms.
    peer.put(track, 1, b"old");
    peer.end.advance(15);
    peer.put(track, 2, b"new");
    peer.end.advance(21);
    assert_eq!(peer.sent(), [datagram(0, 2, b"new")]);
}

// ---- What we take

#[test]
fn a_track_comes_from_a_peer() {
    let mut peer = Peer::new();
    let (stream, _, reader) = peer.subscribe();
    assert_eq!(peer.said[&stream.serial()], asking(0, "a", "v", 5));
    assert_eq!(peer.end.datagrams_info(stream), None);
    peer.end.recv_datagram(&datagram(0, 1, b"early"));
    peer.say(stream, &INFO[..2]);
    peer.end.recv_datagram(&datagram(0, 2, b"early"));
    assert_eq!(peer.infos, []);
    peer.say(stream, &INFO[2..]);
    assert_eq!(peer.infos, [stream.serial()]);
    let info = DatagramsInfo {
        priority: 0,
        timescale: Some(1000),
    };
    assert!(peer.end.datagrams_info(stream) == Some(info));
    assert_eq!(peer.read(reader), (vec![], None));
    // They come in any order, and as often as they do.
    for time in [9, 3, 3, MAX_TIME] {
        peer.end.recv_datagram(&datagram(0, time, b"one"));
        assert_eq!(peer.end.pop_woken(), None);
        peer.drive();
        assert_eq!(peer.end.pop_woken(), Some(3));
        assert_eq!(peer.read(reader), (vec![(time, b"one".to_vec())], None));
    }
    assert!(peer.end.update_datagrams(stream, -128));
    peer.drive();
    assert!(peer.said[&stream.serial()].ends_with(&[1, 0]));
    // It ends with the stream, and we end our half too.
    peer.end.recv_datagram(&datagram(0, 5, b"last"));
    peer.end.fin(stream);
    peer.end.recv_datagram(&datagram(0, 6, b"late"));
    peer.drive();
    assert_eq!(peer.done(stream), [None]);
    assert_eq!(peer.read(reader), (vec![(5, b"last".to_vec())], Some(true)));
    assert_eq!((peer.end_of(stream), peer.closed), (Some(0), None));
    assert!(!peer.end.update_datagrams(stream, 1));
    peer.end.close_datagram_reader(reader);
    assert_eq!(peer.end.held(), 0);
}

/// The times of a track without units are only names, so it has all of them.
#[test]
fn a_track_without_units_has_any_time() {
    let mut peer = Peer::new();
    let (stream, _, reader) = peer.subscribe();
    peer.say(stream, &[2, 128, 0]);
    peer.end.recv_datagram(&datagram(0, u64::MAX, b"x"));
    assert_eq!(peer.read(reader).0, [(u64::MAX, b"x".to_vec())]);
    let track = peer.end.open_datagrams().unwrap();
    assert!((peer.end).publish_datagrams("a", &named("i"), "v", 0, None, track));
    peer.ask(&asking(0, "a", "v", 0));
    peer.put(track, u64::MAX, b"x");
    assert_eq!(peer.sent(), [datagram(0, u64::MAX, b"x")]);
}

#[test]
fn what_nobody_waits_for_is_dropped() {
    let mut peer = Peer::new();
    let (stream, _, reader) = peer.subscribe();
    peer.say(stream, INFO);
    let held = peer.end.held();
    let mut before = datagram(0, 0, b"");
    for wire in [
        // It has no type, no ID, half a one, or no time.
        &[][..],
        &[0],
        &[0, 0x80],
        &[0, 0],
        &[0, 0, 0xff, 1, 2],
        // An unknown type, and unknown subscriptions.
        &[1, 0, 0, 1],
        &[0x80, 0x80, 0, 0, 1],
        &datagram(1, 0, b"x"),
        &datagram(u64::MAX, 0, b"x"),
        // Its time is none of the track's.
        &datagram(0, MAX_TIME + 1, b"x"),
    ] {
        peer.end.recv_datagram(wire);
    }
    let size = before.len();
    for limit in [LIMIT - 1, LIMIT, LIMIT + 1, 65_535] {
        before.resize(size, 0);
        before.resize(limit, 1);
        peer.end.recv_datagram(&before);
    }
    peer.drive();
    let (all, end) = peer.read(reader);
    let sizes: Vec<usize> = all.iter().map(|it| it.1.len() + size).collect();
    assert_eq!((sizes, end), (vec![LIMIT - 1, LIMIT], None));
    assert_eq!((peer.end.held(), peer.closed), (held, None));
}

#[test]
fn a_flood_leaves_the_newest() {
    let mut peer = Peer::new();
    let (stream, _, reader) = peer.subscribe();
    peer.say(stream, INFO);
    let count = if IS_SMOKE { 300 } else { 100_000 };
    for time in 0..count {
        peer.end.recv_datagram(&datagram(0, time, &[0; 1000]));
        peer.end.recv_datagram(&datagram(1, time, &[0; 1000]));
    }
    let (all, _) = peer.read(reader);
    assert_eq!(all.len(), 212_992 / 1064);
    assert_eq!(all.last().unwrap().0, count - 1);
}

#[test]
fn we_hear_why_there_is_no_track() {
    // The peer refuses, resets after its answer, or ends without one.
    for (is_answered, end, wanted) in [
        (false, Some(NOT_FOUND), Some(NOT_FOUND)),
        (true, Some(9), Some(9)),
        (false, None, Some(MALFORMED_TRACK)),
        (true, None, None),
    ] {
        let mut peer = Peer::new();
        let (stream, sink, reader) = peer.subscribe();
        if is_answered {
            peer.end.recv(stream, INFO);
        }
        match end {
            Some(code) => peer.end.reset(stream, code),
            None => peer.end.fin(stream),
        }
        peer.drive();
        // The answer is told before the end.
        assert_eq!(peer.infos.len(), usize::from(is_answered));
        assert_eq!(peer.done(stream), [wanted]);
        assert_eq!(peer.read(reader), (vec![], Some(true)));
        assert!(peer.end.write_datagram(sink, 0, b"x") == Written::Refused);
        assert!(peer.end_of(stream).is_some());
        assert_eq!((peer.end.held(), peer.closed), (0, None));
    }
}

#[test]
fn a_peer_answers_once() {
    for wire in [&[INFO, INFO].concat()[..], &[2, 128, 0, 0], &[3, 128, 0, 0]] {
        let mut peer = Peer::new();
        let (stream, _, reader) = peer.subscribe();
        peer.end.recv(stream, wire);
        peer.drive();
        if peer.closed.is_none() {
            peer.end.recv(stream, INFO);
            peer.drive();
        }
        assert_eq!(peer.closed, Some(VIOLATION), "{wire:?}");
        assert_eq!(peer.done(stream).len(), 1);
        assert_eq!(peer.read(reader).1, Some(true));
    }
}

#[test]
fn we_can_leave_a_subscription() {
    for is_answered in [false, true] {
        let mut peer = Peer::new();
        let (stream, _, reader) = peer.subscribe();
        if is_answered {
            peer.say(stream, INFO);
            peer.end.recv_datagram(&datagram(0, 1, b"x"));
        }
        peer.end.unsubscribe(stream);
        peer.end.recv_datagram(&datagram(0, 2, b"x"));
        peer.drive();
        assert_eq!(peer.done(stream), [Some(0)]);
        assert_eq!(peer.end_of(stream), Some(CANCEL));
        assert_eq!(peer.stopped, [(stream.serial(), CANCEL)]);
        let (all, end) = peer.read(reader);
        assert_eq!((all.len(), end), (usize::from(is_answered), Some(true)));
        assert_eq!((peer.end.held(), peer.closed), (0, None));
        // The next one has another ID.
        let (stream, _, _) = peer.subscribe();
        assert_eq!(peer.said[&stream.serial()], asking(1, "a", "v", 5));
    }
}

/// Over QMux, nobody should ask.
#[test]
fn we_only_ask_if_datagrams_can_come() {
    let mut end = Endpoint::new(1 << 16, 64, 256);
    let sink = end.open_datagrams().unwrap();
    assert!((end.subscribe_datagrams("a", None, "v", 0, sink)).is_none());
    end.set_datagram_max(LIMIT);
    let long = "x".repeat(70_000);
    assert!((end.subscribe_datagrams("a", None, &long, 0, sink)).is_none());
    assert!((end.subscribe_datagrams("a", None, "v", 0, sink)).is_some());
}

/// Its IDs are those of SUBSCRIBE too. A group for one of datagrams is refused, and nothing else.
#[test]
fn a_subscription_to_datagrams_has_no_groups() {
    let mut peer = Peer::new();
    let (stream, _, reader) = peer.subscribe();
    let sink = peer.end.open_track().unwrap();
    let other = (peer.end)
        .subscribe("a", None, "v", Start::Oldest, None, 0, sink)
        .unwrap();
    peer.drive();
    assert_eq!(peer.said[&other.serial()][2], 1);
    peer.say(stream, INFO);
    let group = peer.end.accept(false).unwrap();
    peer.end.recv(group, &[0, 3, 0, 0, 0, 2, b'x', 0, 1]);
    peer.drive();
    assert_eq!(peer.stopped, [(group.serial(), CANCEL)]);
    // One for the other is no track of datagrams.
    peer.end.recv_datagram(&datagram(1, 0, b"x"));
    peer.end.recv_datagram(&datagram(0, 0, b"x"));
    assert_eq!(peer.read(reader).0.len(), 1);
    assert_eq!(peer.closed, None);
}

// ---- The end of the session

#[test]
fn a_session_ends_its_tracks() {
    let mut peer = Peer::new();
    let feed = peer.offer("v", 0);
    peer.ask(&asking(0, "a", "v", 0));
    let (stream, _, reader) = peer.subscribe();
    peer.say(stream, INFO);
    peer.put(feed, 1, b"x");
    peer.drive_streams();
    assert!(matches!(peer.end.next_datagram(), Sending::Ready { .. }));
    peer.end.abort_session(9);
    assert_eq!(peer.end.datagram(), b"");
    assert!(peer.end.next_datagram() == Sending::Idle);
    // The track has ended once the application hears why.
    while !matches!(peer.end.next(), Event::Refused(it, _) if it.serial() == stream.serial()) {}
    assert_eq!(peer.read(reader).1, Some(true));
    peer.drive();
    assert_eq!(peer.closed, Some(9));
    peer.end.recv_datagram(&datagram(0, 1, b"x"));
    assert!(peer.end.write_datagram(feed, 2, b"x") == Written::Unread);
}

/// A session that ends once it owes nothing waits for a track to end.
#[test]
fn a_subscription_holds_a_session_open() {
    let mut peer = Peer::new();
    let feed = peer.offer("v", 0);
    let stream = peer.ask(&asking(0, "a", "v", 0));
    peer.end.finish_session();
    peer.put(feed, 1, b"x");
    assert_eq!(peer.sent().len(), 1);
    assert_eq!(peer.closed, None);
    peer.end.finish_datagrams(feed);
    peer.drive();
    peer.end.fin(stream);
    peer.drive();
    assert!(peer.closed.is_some());
}
