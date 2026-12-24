//! Two endpoints over lanes that a test can block, or one with a peer that says what the test wants. What each contract
//! leaves open, and once was wrong.

#[path = "endpoints/frames.rs"]
mod frames;

use moq_session::{
    Config, Endpoint, Event, Identity, Info, Limits, Origin, Probing, Reader, Rights, Start, Step,
    Stream, Track,
};

/// The code of a group that took too long.
const OLD: u32 = 0x34;
/// The code of a group that the engine kept no longer, although it was still wanted.
const EVICTED: u32 = 0x35;

/// One direction of a stream.
struct Lane {
    from: usize,
    sender: Stream,
    /// `None` while the receiver has no room for the stream.
    receiver: Option<Stream>,
    is_bidi: bool,
    /// What the sender opened, and not the way back.
    is_group: bool,
    bytes: Vec<u8>,
    /// The sender has more than there is room for.
    is_full: bool,
    fin: bool,
    reset: Option<u32>,
    is_over: bool,
}

impl Lane {
    fn new(from: usize, sender: Stream, is_bidi: bool) -> Lane {
        Lane {
            from,
            sender,
            receiver: None,
            is_bidi,
            is_group: !is_bidi && sender.serial() > 1,
            bytes: Vec::new(),
            is_full: false,
            fin: false,
            reset: None,
            is_over: false,
        }
    }
}

fn named(text: &str) -> Identity {
    Identity::named(text).unwrap()
}

#[derive(Default)]
struct Pair {
    ends: Vec<Endpoint>,
    lanes: Vec<Lane>,
    events: Vec<(usize, Event)>,
    /// Nothing is written to the lanes of groups.
    is_stuck: bool,
    /// How many bytes each of those holds, if that is bounded.
    room: Option<usize>,
    /// Nothing arrives from this lane.
    held: Option<usize>,
}

impl Pair {
    fn new(publisher: Endpoint, subscriber: Endpoint) -> Pair {
        Pair {
            ends: vec![publisher, subscriber],
            ..Pair::default()
        }
    }

    fn write(&mut self, at: usize) {
        let lane = &mut self.lanes[at];
        if self.is_stuck && lane.is_group {
            return;
        }
        let room = self.room.filter(|_| lane.is_group).unwrap_or(usize::MAX);
        let end = &mut self.ends[lane.from];
        loop {
            let bytes = end.bytes(lane.sender);
            let count = bytes.len().min(room - lane.bytes.len());
            lane.is_full = count < bytes.len();
            if lane.is_full && count == 0 {
                return;
            }
            lane.bytes.extend(&bytes[..count]);
            end.wrote(lane.sender, count);
            if count == 0 {
                return;
            }
        }
    }

    fn find(&self, from: usize, stream: Stream) -> usize {
        let is_it = |it: &Lane| it.from == from && it.sender.serial() == stream.serial();
        self.lanes.iter().position(is_it).expect("it was opened")
    }

    fn open(&mut self, from: usize, sender: Stream, is_bidi: bool) {
        self.lanes.push(Lane::new(from, sender, is_bidi));
        self.accept(self.lanes.len() - 1);
    }

    /// What the receiver calls a lane, if it has room for it and for those of its kind before it.
    fn accept(&mut self, at: usize) -> Option<Stream> {
        let (from, is_bidi) = (self.lanes[at].from, self.lanes[at].is_bidi);
        for before in 0..=at {
            let lane = &mut self.lanes[before];
            if (lane.from, lane.is_bidi) != (from, is_bidi) || lane.receiver.is_some() {
                continue;
            }
            let receiver = self.ends[1 - from].accept(is_bidi)?;
            lane.receiver = Some(receiver);
            if is_bidi {
                let mut back = Lane::new(1 - from, receiver, true);
                back.receiver = Some(lane.sender);
                self.lanes.push(back);
            }
        }
        self.lanes[at].receiver
    }

    /// Does what an endpoint asks for. Whether it asked for anything.
    fn drive(&mut self, from: usize) -> bool {
        let mut moved = false;
        loop {
            let event = self.ends[from].next();
            match event {
                Event::Busy => continue,
                Event::Idle => return moved,
                Event::Open {
                    stream, is_bidi, ..
                } => self.open(from, stream, is_bidi),
                Event::Write(stream) => self.write(self.find(from, stream)),
                Event::Finish(stream) => {
                    let at = self.find(from, stream);
                    self.lanes[at].fin = true;
                }
                Event::Reset(stream, code) => {
                    let at = self.find(from, stream);
                    self.lanes[at].bytes.clear();
                    self.lanes[at].reset = Some(code);
                }
                Event::Stop(stream, code) => {
                    let is_it = |it: &Lane| {
                        it.from != from && it.receiver.map(Stream::serial) == Some(stream.serial())
                    };
                    let at = self.lanes.iter().position(is_it).expect("it was opened");
                    self.lanes[at].is_over = true;
                    self.ends[1 - from].stopped(self.lanes[at].sender, code);
                }
                _ => {}
            }
            self.events.push((from, event));
            moved = true;
        }
    }

    fn deliver(&mut self, at: usize) -> bool {
        if self.held == Some(at) || self.lanes[at].is_over {
            return false;
        }
        let Some(receiver) = self.accept(at) else {
            return false;
        };
        let lane = &mut self.lanes[at];
        let end = &mut self.ends[1 - lane.from];
        if !lane.bytes.is_empty() {
            let taken = end.recv(receiver, &lane.bytes);
            lane.bytes.drain(..taken);
            if lane.is_full && taken > 0 {
                self.write(at);
            }
            return taken > 0;
        }
        match lane.reset {
            Some(code) => end.reset(receiver, code),
            None if lane.fin => end.fin(receiver),
            None => return false,
        }
        lane.is_over = true;
        true
    }

    fn settle(&mut self) {
        loop {
            let mut moved = self.drive(0) | self.drive(1);
            for at in 0..self.lanes.len() {
                moved |= self.deliver(at);
            }
            if !moved {
                return;
            }
        }
    }

    /// The lane of the group that was sent `at` first.
    fn group(&self, at: usize) -> usize {
        let groups = self.lanes.iter().enumerate().filter(|(_, it)| it.is_group);
        groups.map(|(at, _)| at).nth(at).expect("it was sent")
    }

    fn groups(&self) -> usize {
        self.lanes.iter().filter(|it| it.is_group).count()
    }

    /// The way back of a stream that the subscriber opened.
    fn answers(&self, stream: Stream) -> usize {
        let is_it = |it: &Lane| {
            it.from == 0 && it.is_bidi && it.receiver.map(Stream::serial) == Some(stream.serial())
        };
        self.lanes.iter().position(is_it).expect("it was accepted")
    }

    fn is_complete(&self, stream: Stream) -> bool {
        self.events
            .iter()
            .any(|(at, it)| *at == 1 && is_complete(it, stream))
    }
}

fn is_complete(event: &Event, stream: Stream) -> bool {
    matches!(event, Event::Complete(it) if it.serial() == stream.serial())
}

fn endpoint() -> Endpoint {
    Endpoint::new(1 << 16, 64, 256)
}

fn put(end: &mut Endpoint, track: Track, key: u64, frame: &[u8]) {
    let group = end.begin(track, key).unwrap();
    assert_eq!(end.write(group, frame, 0), Some(frame.len()));
    assert!(end.finish(group));
}

/// Two endpoints, the track of each, and the subscription.
fn subscribed(before: u64, start: Start) -> (Pair, Track, Track, Stream) {
    pair(endpoint(), before, start)
}

fn pair(mut publisher: Endpoint, before: u64, start: Start) -> (Pair, Track, Track, Stream) {
    let mut subscriber = endpoint();
    let source = publisher.open_track().unwrap();
    assert!(publisher.publish("a", &named("i"), "v", Info::new(), source));
    for key in 0..before {
        put(&mut publisher, source, key, &[key as u8; 100]);
    }
    let sink = subscriber.open_track().unwrap();
    let stream = subscriber
        .subscribe("a", None, "v", start, None, 0, sink)
        .unwrap();
    (Pair::new(publisher, subscriber), source, sink, stream)
}

#[derive(Debug, PartialEq)]
enum Read {
    Group(u64),
    Frame(Vec<u8>),
    Finished,
    Cut,
    Lost,
}

/// What a reader finds until it has to wait.
fn read(end: &mut Endpoint, reader: Reader) -> Vec<Read> {
    let (mut all, mut frame) = (Vec::new(), Vec::new());
    loop {
        match end.poll(reader, 9) {
            Step::Wait | Step::End => return all,
            Step::Group(key) => all.push(Read::Group(key)),
            Step::Chunk { left, .. } => {
                frame.extend(end.chunk(reader).unwrap());
                if left == 0 {
                    all.push(Read::Frame(std::mem::take(&mut frame)));
                }
            }
            Step::Finished(_) => all.push(Read::Finished),
            Step::Cut(_) => all.push(Read::Cut),
            Step::Lost => all.push(Read::Lost),
        }
    }
}

#[test]
fn a_late_first_group_isnt_skipped() {
    let (mut pair, _, sink, _) = subscribed(2, Start::Oldest);
    let reader = pair.ends[1].open_reader(sink, Some(0)).unwrap();
    // Until the publisher opened both.
    while pair.lanes.iter().filter(|it| it.is_group).count() < 2 {
        pair.drive(0);
        pair.drive(1);
        let at = pair.lanes.iter().position(|it| it.is_group);
        pair.held = at;
        for at in 0..pair.lanes.len() {
            pair.deliver(at);
        }
    }
    pair.held = Some(pair.group(0));
    pair.settle();
    assert_eq!(read(&mut pair.ends[1], reader), []);
    pair.held = None;
    pair.settle();
    let group = |key: u64| {
        [
            Read::Group(key),
            Read::Frame(vec![key as u8; 100]),
            Read::Finished,
        ]
    };
    let all: Vec<Read> = group(0).into_iter().chain(group(1)).collect();
    assert_eq!(read(&mut pair.ends[1], reader), all);
}

#[test]
fn a_frame_may_have_an_empty_chunk() {
    let (mut pair, source, sink, _) = subscribed(0, Start::Oldest);
    let reader = pair.ends[1].open_reader(sink, Some(0)).unwrap();
    let group = pair.ends[0].begin(source, 0).unwrap();
    pair.ends[0].write(group, b"on", 1);
    pair.settle();
    pair.ends[0].write(group, b"", 1);
    pair.settle();
    pair.ends[0].write(group, b"e", 0);
    pair.ends[0].write(group, b"two", 0);
    assert!(pair.ends[0].finish(group));
    pair.settle();
    let frames = [b"one", b"two"].map(|it| Read::Frame(it.to_vec()));
    let mut all = vec![Read::Group(0)];
    all.extend(frames);
    all.push(Read::Finished);
    assert_eq!(read(&mut pair.ends[1], reader), all);
}

#[test]
fn a_group_can_lose_a_front_that_was_sent() {
    const SLAB: usize = 1 << 16;
    let (mut pair, source, _, _) =
        pair(Endpoint::new(1 << 25, SLAB as u32, 1024), 0, Start::Oldest);
    pair.settle();
    let group = pair.ends[0].begin(source, 0).unwrap();
    // The engine keeps 32 MiB of a group.
    for at in 0..600 {
        let frame = vec![at as u8; SLAB];
        assert_eq!(pair.ends[0].write(group, &frame, 0), Some(SLAB));
        pair.drive(0);
        let lane = pair.group(0);
        pair.lanes[lane].bytes.clear();
    }
    for (len, left) in [(SLAB, 1), (1, 0)] {
        let taken = pair.ends[0].write(group, &vec![1; len], left);
        assert_eq!(taken, Some(len));
    }
    assert!(pair.ends[0].finish(group));
    pair.drive(0);
    let lane = &pair.lanes[pair.group(0)];
    assert_eq!((lane.reset, lane.fin), (None, true));
}

#[test]
fn a_stuck_group_ends_when_its_time_is_up() {
    for is_updated in [false, true] {
        let (mut pair, source, _, stream) = subscribed(1, Start::Newest(Some(500)));
        pair.settle();
        if is_updated {
            assert!(pair.ends[1].update(stream, 3, Some(9)));
            pair.settle();
        }
        pair.is_stuck = true;
        put(&mut pair.ends[0], source, 1, &[1; 5000]);
        pair.settle();
        put(&mut pair.ends[0], source, 2, &[2; 5000]);
        pair.settle();
        // An age counts in steps of 100 ms, and is never cut short.
        assert_eq!(pair.ends[0].due(), 600);
        pair.ends[0].advance(500);
        pair.settle();
        let at = pair.group(1);
        assert_eq!(pair.lanes[at].reset, None);
        pair.ends[0].advance(600);
        pair.settle();
        // The newest has no later one.
        assert_eq!(pair.lanes[at].reset, Some(OLD));
        assert_eq!(pair.lanes[pair.group(2)].reset, None);
        assert_eq!(pair.ends[0].due(), u64::MAX);
    }
}

#[test]
fn a_group_gets_all_of_its_time() {
    let (mut pair, source, _, _) = subscribed(1, Start::Newest(Some(100)));
    pair.settle();
    pair.is_stuck = true;
    put(&mut pair.ends[0], source, 1, &[1; 5000]);
    pair.settle();
    let at = pair.group(1);
    pair.ends[0].advance(199);
    put(&mut pair.ends[0], source, 2, &[2; 5000]);
    pair.settle();
    pair.ends[0].advance(298);
    pair.settle();
    assert_eq!(pair.lanes[at].reset, None);
    pair.ends[0].advance(300);
    pair.settle();
    assert_eq!(pair.lanes[at].reset, Some(OLD));
}

/// An update of the max age, which holds for a group that can't be written, and for one that waits for more frames.
#[test]
fn another_max_age_holds_for_what_is_under_way() {
    // In milliseconds plus one, or none. The group would have had until 600 ms.
    for (max_age, until) in [(&[0x93, 0x89][..], 5100), (&[101], 200), (&[0], u64::MAX)] {
        for is_stuck in [true, false] {
            let (mut pair, source, _, stream) = subscribed(1, Start::Newest(Some(500)));
            pair.settle();
            pair.is_stuck = is_stuck;
            let group = pair.ends[0].begin(source, 1).unwrap();
            assert!(pair.ends[0].write(group, &[1; 100], 0).is_some());
            pair.settle();
            put(&mut pair.ends[0], source, 2, &[2; 100]);
            pair.settle();
            let at = pair.group(1);
            // It removes and adds no range, and changes the first one.
            let body = [&[0, 0, 1, 0, 128, 0], max_age, &[0]].concat();
            let update = [&[body.len() as u8][..], &body].concat();
            let asks = pair.lanes[pair.find(1, stream)].receiver.unwrap();
            assert_eq!(pair.ends[0].recv(asks, &update), update.len());
            pair.settle();
            for (now, is_over) in [(100, false), (until - 1, false), (until, true)] {
                if until == u64::MAX && is_over {
                    continue;
                }
                pair.ends[0].advance(now.min(100_000));
                pair.settle();
                let reset = pair.lanes[at].reset;
                assert_eq!(reset, is_over.then_some(OLD), "{until} {is_stuck} {now}");
            }
        }
    }
}

#[test]
fn answers_wake_no_reader_of_the_application() {
    let (mut pair, source, _, stream) = subscribed(0, Start::Oldest);
    let group = pair.ends[0].begin(source, 0).unwrap();
    pair.ends[0].write(group, b"grows", 0);
    pair.settle();
    for end in 5..9 {
        assert!(pair.ends[1].update(stream, 0, Some(end)));
        pair.settle();
    }
    assert_eq!(pair.ends[0].pop_woken(), None);
}

#[test]
fn a_track_survives_a_subscription_that_never_was() {
    let mut end = endpoint();
    let sink = end.open_track().unwrap();
    let mut streams = 0;
    while end
        .subscribe("a", None, "v", Start::Oldest, None, 0, sink)
        .is_some()
    {
        streams += 2;
    }
    // A quarter of all.
    assert_eq!(streams, 64);
    let long = "v".repeat(10_000);
    let mut other = endpoint();
    let track = other.open_track().unwrap();
    let none = other.subscribe("a", None, &long, Start::Oldest, None, 0, track);
    assert!(none.is_none());
    // Two are for the SETUP and announcements.
    for (mut end, track, opens) in [(end, sink, 66), (other, track, 2)] {
        let mut opened = 0;
        loop {
            match end.next() {
                Event::Open { .. } => opened += 1,
                Event::Stop(..) | Event::Reset(..) => panic!("the driver never heard of it"),
                Event::Idle => break,
                _ => {}
            }
        }
        assert_eq!(opened, opens);
        assert!(end.begin(track, 0).is_some());
    }
}

fn all_bytes(end: &mut Endpoint, stream: Stream) -> Vec<u8> {
    let mut all = Vec::new();
    loop {
        while !matches!(end.next(), Event::Idle) {}
        let bytes = written(end, stream);
        if bytes.is_empty() {
            return all;
        }
        all.extend(bytes);
    }
}

/// What a stream says that subscribes.
fn asking(broadcast: &str, name: &str) -> Vec<u8> {
    let mut end = endpoint();
    let sink = end.open_track().unwrap();
    let stream = end
        .subscribe(broadcast, None, name, Start::Oldest, None, 0, sink)
        .unwrap();
    all_bytes(&mut end, stream)
}

/// The same with another range, whose start and end have a type and what that needs.
fn asking_for(start: &[u8], end: &[u8]) -> Vec<u8> {
    let mut wire = asking("a", "v");
    // Neither has a type, and no extensions follow the range.
    assert!(wire.ends_with(&[0, 0, 0]), "{wire:?}");
    let place = wire.len() - 3;
    wire.splice(place..place + 2, [start, end].concat());
    wire[1] += (start.len() + end.len() - 2) as u8;
    wire
}

/// One of the publisher's streams for a group: all that it said, and the code if it was reset then.
type Sent = (Vec<u8>, Option<u32>);

/// Writes all that a stream has.
fn written(end: &mut Endpoint, stream: Stream) -> Vec<u8> {
    let mut all = Vec::new();
    loop {
        let bytes = end.bytes(stream);
        let count = bytes.len();
        all.extend(bytes);
        end.wrote(stream, count);
        if count == 0 {
            return all;
        }
    }
}

/// Has the publisher answer a SUBSCRIBE. Gives the subscription's stream, and what each group's said.
fn serve(end: &mut Endpoint, wire: &[u8]) -> (Stream, Vec<Sent>) {
    let asks = end.accept(true).unwrap();
    assert_eq!(end.recv(asks, wire), wire.len());
    (asks, sent(end))
}

fn sent(end: &mut Endpoint) -> Vec<Sent> {
    let mut streams: Vec<(Stream, Sent)> = Vec::new();
    loop {
        match end.next() {
            Event::Idle => break,
            Event::Open {
                stream,
                is_bidi: false,
                ..
            } => streams.push((stream, Sent::default())),
            Event::Write(stream) => {
                let bytes = written(end, stream);
                let it = streams
                    .iter_mut()
                    .find(|it| it.0.serial() == stream.serial());
                if let Some((_, sent)) = it {
                    sent.0.extend(bytes);
                }
            }
            Event::Reset(stream, code) => {
                let it = streams
                    .iter_mut()
                    .find(|it| it.0.serial() == stream.serial());
                if let Some((_, sent)) = it {
                    sent.1 = Some(code);
                }
            }
            _ => {}
        }
    }
    let is_group = |it: &Sent| it.0.first() == Some(&0);
    streams
        .into_iter()
        .map(|it| it.1)
        .filter(is_group)
        .collect()
}

/// What a group's stream says of frames of one byte each: which group, from which frame on, and GROUP_END if that is so.
fn slice(key: u8, first: u8, frames: &[u8], is_whole: bool) -> Sent {
    let mut wire = vec![0, 3, 0, key, first];
    wire.extend(frames.iter().flat_map(|it| [2, *it]));
    if is_whole {
        wire.extend([0, 1]);
    }
    (wire, None)
}

/// One of our endpoints that subscribed, and what the peer sends to it.
struct Peer {
    end: Endpoint,
    sink: Track,
    reader: Reader,
    asked: Stream,
    info: Stream,
    events: Vec<Event>,
}

impl Peer {
    fn new() -> Peer {
        let mut end = endpoint();
        let sink = end.open_track().unwrap();
        let reader = end.open_reader(sink, Some(0)).unwrap();
        let asked = end
            .subscribe("a", None, "v", Start::Oldest, None, 0, sink)
            .unwrap();
        let mut events = Vec::new();
        let mut bidis = Vec::new();
        loop {
            match end.next() {
                Event::Open {
                    stream, is_bidi, ..
                } if is_bidi => bidis.push(stream),
                Event::Idle => break,
                event => events.push(event),
            }
        }
        let info = *bidis
            .iter()
            .find(|it| it.serial() != asked.serial())
            .unwrap();
        Peer {
            end,
            sink,
            reader,
            asked,
            info,
            events,
        }
    }

    fn drive(&mut self) {
        loop {
            match self.end.next() {
                Event::Idle => return,
                event => self.events.push(event),
            }
        }
    }

    fn send(&mut self, stream: Stream, bytes: &[u8]) {
        assert_eq!(self.end.recv(stream, bytes), bytes.len());
        self.drive();
    }

    /// What it wrote to the group's stream that it opened.
    fn group(&mut self) -> Vec<u8> {
        let opened = self.events.iter().find_map(|it| match it {
            Event::Open {
                stream,
                is_bidi: false,
                ..
            } => Some(*stream),
            _ => None,
        });
        all_bytes(&mut self.end, opened.expect("it opened one"))
    }

    /// Says the properties, a START at group 0, and an END before `end`.
    fn answer(&mut self, end: u8) {
        self.send(self.info, &[6, 128, 0, 0, 0, 0, 0]);
        self.send(self.asked, &[4, 3, 0, 1, 1]);
        self.send(self.asked, &[1, 1, end]);
    }
}

/// A group's key is the time that it starts at, and an end at a time includes the group that contains it.
#[test]
fn an_end_at_a_time_includes_its_group() {
    for (time, count) in [(9, 1), (10, 2), (15, 2), (20, 3)] {
        let mut end = endpoint();
        let source = end.open_track().unwrap();
        assert!(end.publish("a", &named("i"), "v", Info::new(), source));
        for key in [0, 10, 20] {
            put(&mut end, source, key, b"frame");
        }
        let wire = asking_for(&[0], &[1, time]);
        let stream = end.accept(true).unwrap();
        assert_eq!(end.recv(stream, &wire), wire.len());
        let mut groups = 0;
        // It waits for what may still come between them.
        for now in [0, 5000, 10_000] {
            end.advance(now);
            loop {
                match end.next() {
                    Event::Idle => break,
                    Event::Open { is_bidi: false, .. } => groups += 1,
                    _ => {}
                }
            }
        }
        // One stream has its SETUP, and one its announcements.
        assert_eq!(groups, count + 2, "{time}");
    }
}

/// A publisher with groups 0, 1 and 2, each of three frames.
fn three_groups() -> Endpoint {
    let mut end = endpoint();
    let source = end.open_track().unwrap();
    assert!(end.publish("a", &named("i"), "v", Info::new(), source));
    for key in 0..3 {
        let group = end.begin(source, key).unwrap();
        for frame in 0..3 {
            let byte = [10 * key as u8 + frame];
            assert_eq!(end.write(group, &byte, 0), Some(1));
        }
        assert!(end.finish(group));
    }
    end
}

/// A position is a group and a frame in it. A group that ends early doesn't say GROUP_END, as nobody knows what follows.
#[test]
fn a_range_starts_and_ends_within_groups() {
    let whole = |key: u8| slice(key, 0, &[10 * key, 10 * key + 1, 10 * key + 2], true);
    let cases: [(&[u8], &[u8], Vec<Sent>); 9] = [
        (&[2, 0, 0], &[2, 2, 0], vec![whole(0), whole(1)]),
        (
            &[2, 1, 1],
            &[0],
            vec![slice(1, 1, &[11, 12], true), whole(2)],
        ),
        (
            &[2, 0, 0],
            &[2, 1, 2],
            vec![whole(0), slice(1, 0, &[10, 11], false)],
        ),
        (&[2, 1, 1], &[2, 1, 2], vec![slice(1, 1, &[11], false)]),
        (
            &[2, 1, 2],
            &[2, 2, 1],
            vec![slice(1, 2, &[12], true), slice(2, 0, &[20], false)],
        ),
        // A live join that somebody placed already.
        (&[4, 2, 1, 0], &[0], vec![slice(2, 1, &[21, 22], true)]),
        // All of its frames are before that.
        (&[2, 2, 3], &[0], vec![slice(2, 3, &[], true)]),
        // Nothing is in it.
        (&[2, 1, 2], &[2, 1, 2], vec![]),
        (&[2, 1, 2], &[2, 1, 1], vec![]),
    ];
    for (start, stop, wanted) in cases {
        let (_, found) = serve(&mut three_groups(), &asking_for(start, stop));
        assert_eq!(found, wanted, "{start:?} {stop:?}");
    }
}

/// A start at a time is the group that contains it, which is the newest that doesn't start after it.
#[test]
fn a_start_at_a_time_finds_its_group() {
    let keys = [10, 20, 30];
    for (time, first) in [(9, 0), (10, 0), (19, 0), (20, 1), (29, 1), (30, 2), (99, 2)] {
        for is_early in [false, true] {
            let mut end = endpoint();
            let source = end.open_track().unwrap();
            assert!(end.publish("a", &named("i"), "v", Info::new(), source));
            let fill = |end: &mut Endpoint| {
                for key in keys {
                    put(end, source, key, &[key as u8]);
                }
            };
            let wire = asking_for(&[1, time], &[0]);
            let mut found = if is_early {
                // As long as there is none, nobody knows which one it is.
                let (_, found) = serve(&mut end, &wire);
                assert_eq!(found, []);
                fill(&mut end);
                sent(&mut end)
            } else {
                fill(&mut end);
                serve(&mut end, &wire).1
            };
            // It waits for what may still come between them.
            for now in [5000, 10_000] {
                end.advance(now);
                found.extend(sent(&mut end));
            }
            let wanted: Vec<Sent> = keys[first..]
                .iter()
                .map(|key| slice(*key as u8, 0, &[*key as u8], true))
                .collect();
            assert_eq!(found, wanted, "{time} {is_early}");
        }
    }
}

/// Frames that come later are counted on from those that came.
#[test]
fn a_range_within_a_group_that_grows() {
    let mut end = endpoint();
    let source = end.open_track().unwrap();
    assert!(end.publish("a", &named("i"), "v", Info::new(), source));
    let group = end.begin(source, 0).unwrap();
    end.write(group, &[0], 0);
    let (_, found) = serve(&mut end, &asking_for(&[2, 0, 2], &[2, 0, 4]));
    assert_eq!(found, [slice(0, 2, &[], false)]);
    for (frame, sent) in [(1, false), (2, true), (3, true), (4, false)] {
        end.write(group, &[frame], 0);
        let mut said: Vec<u8> = Vec::new();
        loop {
            match end.next() {
                Event::Idle => break,
                Event::Write(stream) => said.extend(written(&mut end, stream)),
                _ => {}
            }
        }
        assert_eq!(said, if sent { vec![2, frame] } else { vec![] });
    }
}

/// The front of a group that the cache dropped is only missed by those who want some of it.
#[test]
fn a_range_after_what_was_dropped() {
    const SLAB: usize = 1 << 16;
    // The engine keeps 32 MiB of a group, which is 512 frames less than their bookkeeping. Frame 300 is `[0x81, 0x2c]`.
    for (first, is_there) in [([0x81, 0x2c], true), ([0x80, 0x0a], false)] {
        let mut end = Endpoint::new(1 << 25, SLAB as u32, 1024);
        let source = end.open_track().unwrap();
        assert!(end.publish("a", &named("i"), "v", Info::new(), source));
        let group = end.begin(source, 0).unwrap();
        for at in 0..600 {
            assert_eq!(end.write(group, &vec![at as u8; SLAB], 0), Some(SLAB));
        }
        assert!(end.finish(group));
        let start = [&[2, 0][..], &first].concat();
        let (_, found) = serve(&mut end, &asking_for(&start, &[0]));
        let [(wire, reset)] = &found[..] else {
            panic!("one group")
        };
        if is_there {
            // The header and the frame's length, and then the frame.
            assert_eq!(wire[..6], [0, 4, 0, 0, first[0], first[1]]);
            assert_eq!(wire[20], 300_u16 as u8);
            assert_eq!(*reset, None);
        } else {
            assert_eq!(*reset, Some(EVICTED));
        }
    }
}

/// Once a group went out in part, nobody knows which of its frames another range still has to get.
#[test]
fn a_range_within_a_group_stays() {
    for (stop, is_sliced) in [(&[2, 1, 1][..], true), (&[2, 1, 0], false)] {
        let mut end = three_groups();
        let (asks, found) = serve(&mut end, &asking_for(&[0], stop));
        assert_eq!(found.len(), 1 + usize::from(is_sliced));
        // It removes the range, and adds one without an end.
        let update = [9, 1, 0, 1, 128, 0, 0, 0, 0, 0];
        assert_eq!(end.recv(asks, &update), update.len());
        let mut reset = None;
        loop {
            match end.next() {
                Event::Idle => break,
                Event::Reset(stream, code) if stream.serial() == asks.serial() => {
                    reset = Some(code)
                }
                _ => {}
            }
        }
        assert_eq!(reset.is_some(), is_sliced);
    }
}

#[test]
fn a_group_without_its_end_isnt_whole() {
    // GROUP 0, and a frame of a byte. Then GROUP_END, or none.
    for (ends, found) in [(true, Read::Finished), (false, Read::Cut)] {
        let mut peer = Peer::new();
        peer.answer(1);
        let group = peer.end.accept(false).unwrap();
        peer.send(group, &[0, 3, 0, 0, 0, 2, 7]);
        if ends {
            peer.send(group, &[0, 1]);
        }
        peer.end.fin(group);
        peer.drive();
        assert!(peer.events.iter().any(|it| is_complete(it, peer.asked)));
        let all = read(&mut peer.end, peer.reader);
        assert_eq!(all, [Read::Group(0), Read::Frame(vec![7]), found]);

        // It asks for the track in turn, and hears the same of the group.
        assert!(
            peer.end
                .publish("b", &named("i"), "w", Info::new(), peer.sink)
        );
        let asks = peer.end.accept(true).unwrap();
        peer.events.clear();
        peer.send(asks, &asking("b", "w"));
        let wire = peer.group();
        assert_eq!(wire.ends_with(&[0, 2, 7, 0, 1]), ends, "{wire:?}");
        assert!(ends || wire.ends_with(&[0, 2, 7]), "{wire:?}");
        // START names frame 0 of group 0 as the largest, and the group as over only if there can't be more of it.
        let said = all_bytes(&mut peer.end, asks);
        assert!(
            said.starts_with(&[4, 6, 0, 1, 2, 0, 0, u8::from(ends)]),
            "{said:?}"
        );
    }
}

#[test]
fn a_whole_group_says_so() {
    let (mut pair, _, _, _) = subscribed(1, Start::Oldest);
    pair.held = Some(usize::MAX);
    let mut wire = Vec::new();
    // It takes nothing of the group, so that all of it stays on the lane.
    for _ in 0..20 {
        pair.drive(0);
        pair.drive(1);
        for at in 0..pair.lanes.len() {
            if pair.lanes[at].is_group {
                wire = pair.lanes[at].bytes.clone();
            } else {
                pair.deliver(at);
            }
        }
    }
    assert_eq!(wire.len(), 5 + 1 + 100 + 2);
    assert!(wire.ends_with(&[0, 0, 1]));
}

#[test]
fn a_track_stream_ends_after_its_subscription() {
    let mut peer = Peer::new();
    peer.send(peer.asked, &[1, 1, 0]);
    assert!(peer.events.iter().any(|it| is_complete(it, peer.asked)));
    peer.end.reset(peer.info, 0x33);
    peer.drive();
    let is_ended =
        |it: &Event| matches!(it, Event::Reset(stream, _) if stream.serial() == peer.info.serial());
    assert!(peer.events.iter().any(is_ended));
}

/// The properties came, so nothing is missing.
#[test]
fn a_track_stream_can_be_reset_after_its_answer() {
    let mut peer = Peer::new();
    peer.answer(1);
    peer.end.reset(peer.info, 0);
    peer.drive();
    let is_refused = |it: &Event| matches!(it, Event::Refused(..));
    assert!(!peer.events.iter().any(is_refused));
    let group = peer.end.accept(false).unwrap();
    peer.send(group, &[0, 3, 0, 0, 0, 2, 7, 0, 1]);
    peer.end.fin(group);
    peer.drive();
    assert!(peer.events.iter().any(|it| is_complete(it, peer.asked)));
    let all = read(&mut peer.end, peer.reader);
    assert_eq!(all, [Read::Group(0), Read::Frame(vec![7]), Read::Finished]);
}

/// Our tracks have no identity and no node, so they aren't what such a request wants.
#[test]
fn a_request_for_a_certain_broadcast_finds_none() {
    const UNROUTABLE: u32 = 0x36;
    let subscribe = asking("a", "v");
    let track = vec![6, 7, 1, b'a', 0, 0, 0, 1, b'v'];
    // Where the identity starts, with its flag and then the node.
    for (wire, at) in [(subscribe, 5), (track, 4)] {
        assert_eq!(wire[at - 1..at + 3], [b'a', 0, 0, 0]);
        let mut identity = wire.clone();
        identity.splice(at..=at, [1, b'x']);
        let mut node = wire.clone();
        node.splice(at + 2..=at + 2, [1, 0]);
        for (mut wire, is_pinned) in [(wire, false), (identity, true), (node, true)] {
            wire[1] += u8::from(is_pinned);
            let mut end = endpoint();
            let source = end.open_track().unwrap();
            assert!(end.publish("a", &named("i"), "v", Info::new(), source));
            put(&mut end, source, 0, b"frame");
            let stream = end.accept(true).unwrap();
            assert_eq!(end.recv(stream, &wire), wire.len());
            let (mut resets, mut groups) = (Vec::new(), 0);
            loop {
                match end.next() {
                    Event::Idle => break,
                    Event::Reset(it, code) if it.serial() == stream.serial() => resets.push(code),
                    Event::Open { is_bidi: false, .. } => groups += 1,
                    _ => {}
                }
            }
            assert_eq!(resets, vec![UNROUTABLE; usize::from(is_pinned)], "{wire:?}");
            // One has its SETUP, and one its announcements.
            assert_eq!(groups, if is_pinned || at == 4 { 2 } else { 3 }, "{wire:?}");
        }
    }
}

#[test]
fn a_track_comes_to_its_end() {
    let (mut pair, source, _, stream) = subscribed(1, Start::Oldest);
    pair.settle();
    pair.ends[0].finish_track(source);
    pair.settle();
    assert!(pair.is_complete(stream));
}

/// The keys that a reader gets whole.
fn whole(end: &mut Endpoint, sink: Track) -> Vec<u64> {
    let reader = end.open_reader(sink, Some(0)).unwrap();
    let mut key = None;
    let mut all = Vec::new();
    for it in read(end, reader) {
        match it {
            Read::Group(it) => key = Some(it),
            Read::Finished => all.extend(key.take()),
            _ => {}
        }
    }
    all
}

/// The publisher has all the streams open that one subscription gets, and none of them can go on before its answer.
#[test]
fn an_update_before_the_answer_stops_nobody() {
    for end in [Some(39), None, Some(20)] {
        if cfg!(miri) && end != Some(39) {
            continue;
        }
        let (mut pair, source, sink, stream) = subscribed(40, Start::Oldest);
        pair.room = Some(50);
        pair.ends[0].finish_track(source);
        pair.drive(1);
        // START and TRACK_INFO are late.
        pair.held = Some(pair.answers(stream));
        pair.settle();
        assert_eq!(pair.groups(), 32);
        if end.is_some() {
            assert!(pair.ends[1].update(stream, 0, end));
            pair.settle();
        }
        pair.held = None;
        pair.settle();
        assert!(pair.is_complete(stream), "{end:?}");
        let all: Vec<u64> = (0..end.unwrap_or(40)).collect();
        assert_eq!(whole(&mut pair.ends[1], sink), all, "{end:?}");
    }
}

/// The groups went out for the range before the update, and the publisher has none for the new one.
#[test]
fn an_update_is_answered_without_a_group() {
    let (mut pair, source, sink, stream) = subscribed(0, Start::Oldest);
    pair.drive(1);
    pair.held = Some(pair.answers(stream));
    pair.settle();
    let groups: Vec<_> = (0..5)
        .map(|key| {
            let group = pair.ends[0].begin(source, key).unwrap();
            pair.ends[0].write(group, b"frame", 0);
            assert!(pair.ends[0].finish(group));
            pair.settle();
            group
        })
        .collect();
    for group in groups {
        pair.ends[0].abort(group);
    }
    assert!(pair.ends[1].update(stream, 0, Some(39)));
    pair.settle();
    pair.held = None;
    pair.settle();
    assert_eq!(whole(&mut pair.ends[1], sink), [0, 1, 2, 3, 4]);
}

/// How many groups a track has. Ten are already more than Miri's sessions have streams for.
const GROUPS: u64 = if cfg!(miri) { 10 } else { 40 };

/// So many tracks of `GROUPS` groups each, which `pair.ends[from]` publishes and the other one gets.
fn tracks(pair: &mut Pair, from: usize, count: usize) -> Vec<(Stream, Track)> {
    (0..count)
        .map(|at| {
            let (source, stream, sink) = track(pair, from, at);
            pair.ends[from].finish_track(source);
            (stream, sink)
        })
        .collect()
}

/// One that doesn't end.
fn track(pair: &mut Pair, from: usize, at: usize) -> (Track, Stream, Track) {
    let name = format!("{from}{at}");
    let publisher = &mut pair.ends[from];
    let source = publisher.open_track().unwrap();
    assert!(publisher.publish("a", &named("i"), &name, Info::new(), source));
    for key in 0..GROUPS {
        put(publisher, source, key, &[key as u8; 100]);
    }
    let subscriber = &mut pair.ends[1 - from];
    let sink = subscriber.open_track().unwrap();
    let stream = subscriber.subscribe("a", None, &name, Start::Oldest, None, 0, sink);
    (source, stream.expect("there is room"), sink)
}

fn all_came(pair: &mut Pair, from: usize, tracks: &[(Stream, Track)]) {
    for (stream, sink) in tracks {
        let is_its = |(at, it): &(usize, Event)| *at != from && is_complete(it, *stream);
        assert!(pair.events.iter().any(is_its));
        let all: Vec<u64> = (0..GROUPS).collect();
        assert_eq!(whole(&mut pair.ends[1 - from], *sink), all);
    }
}

fn large(streams: u32) -> Endpoint {
    let limits = Limits {
        streams,
        groups: 32,
    };
    Endpoint::with_limits(1 << 21, 64, 1 << 12, limits)
}

/// Nine tracks of 40 groups want more streams than a session has. In Miri, one does in the smallest session.
#[test]
fn a_full_table_loses_no_group() {
    let (streams, count) = if cfg!(miri) { (12, 1) } else { (256, 9) };
    let mut pair = Pair::new(large(streams), large(256));
    let all = tracks(&mut pair, 0, count);
    pair.is_stuck = true;
    pair.settle();
    // As many as there are streams for groups, but for the one with announcements.
    assert_eq!(pair.groups(), streams as usize / 4 - 1);
    pair.is_stuck = false;
    for at in 0..pair.lanes.len() {
        pair.write(at);
    }
    pair.settle();
    all_came(&mut pair, 0, &all);
}

/// Groups that wait for the peer to take them don't keep out the peer's.
#[test]
fn both_sides_can_be_full() {
    for (streams, count) in [(12, 1), (256, 9)] {
        if cfg!(miri) && count > 1 {
            continue;
        }
        let mut pair = Pair::new(large(streams), large(256));
        let all = [0, 1].map(|from| tracks(&mut pair, from, count));
        pair.settle();
        for from in [0, 1] {
            all_came(&mut pair, from, &all[from]);
        }
    }
}

/// The publisher takes two streams at once, and neither of two subscriptions ends. Their groups can't be read before it also
/// took each one's Track Stream.
#[test]
fn a_track_stream_comes_first() {
    let mut pair = Pair::new(large(8), large(256));
    let all = [0, 1].map(|at| track(&mut pair, 0, at));
    pair.settle();
    for (source, _, sink) in all {
        let there: Vec<u64> = (0..GROUPS).collect();
        assert_eq!(whole(&mut pair.ends[1], sink), there);
        pair.ends[0].finish_track(source);
    }
    pair.settle();
    all_came(&mut pair, 0, &all.map(|(_, stream, sink)| (stream, sink)));
}

/// Its stream takes nothing, and the engine needs the room before the group's time is up.
#[test]
fn a_stuck_group_ends_also_once_it_was_evicted() {
    // All of the first waits in the session, and some of the second is only in the engine.
    for len in [100, 5000] {
        if cfg!(miri) && len > 100 {
            continue;
        }
        let publisher = Endpoint::new(1 << 16, 64, 256);
        let (mut pair, source, _, _) = pair(publisher, 1, Start::Newest(Some(500)));
        pair.settle();
        pair.is_stuck = true;
        put(&mut pair.ends[0], source, 1, &vec![1; len]);
        pair.settle();
        let at = pair.group(1);
        for key in 2..20 {
            put(&mut pair.ends[0], source, key, &[2; 5000]);
            pair.settle();
        }
        let is_there = {
            let reader = pair.ends[0].open_reader(source, Some(1)).unwrap();
            read(&mut pair.ends[0], reader).contains(&Read::Group(1))
        };
        assert!(!is_there, "it wasn't evicted");
        assert!(pair.ends[0].due() <= 600 || pair.lanes[at].reset.is_some());
        pair.ends[0].advance(600);
        pair.settle();
        assert!(pair.lanes[at].reset.is_some(), "{len}");
    }
}

/// The front of the newest group goes, for its time can't be up without a later one.
#[test]
fn a_current_group_that_lost_its_front_isnt_old() {
    // All of the lost front was only in the engine, or some of it was being written.
    for first in [100, 5000] {
        let publisher = Endpoint::new(1 << 16, 64, 256);
        let (mut pair, source, _, _) = pair(publisher, 1, Start::Newest(Some(500)));
        pair.settle();
        pair.is_stuck = true;
        let group = pair.ends[0].begin(source, 1).unwrap();
        for len in [first, 5000, 5000, 5000, 5000, 5000] {
            assert_eq!(pair.ends[0].write(group, &vec![1; len], 0), Some(len));
            pair.settle();
        }
        let at = pair.group(1);
        pair.is_stuck = false;
        pair.write(at);
        pair.settle();
        assert_eq!(pair.lanes[at].reset, Some(EVICTED), "{first}");
    }
}

/// It closes over a second SETUP, while a reader of the application waits.
#[test]
fn a_session_that_closes_itself_leaves_no_reader_waiting() {
    let mut peer = Peer::new();
    peer.answer(9);
    assert!(matches!(peer.end.poll(peer.reader, 7), Step::Wait));
    for _ in 0..2 {
        assert_eq!(peer.end.pop_woken(), None);
        let setup = peer.end.accept(false).unwrap();
        peer.send(setup, &[1, 1, 0]);
    }
    let over: Vec<&Event> = peer
        .events
        .iter()
        .filter(|it| matches!(it, Event::Refused(..) | Event::Close(_)))
        .collect();
    let [Event::Refused(stream, 3), Event::Close(3)] = over[..] else {
        panic!("{} events", over.len())
    };
    assert_eq!(stream.serial(), peer.asked.serial());
    assert_eq!(peer.end.pop_woken(), Some(7));
    assert!(matches!(peer.end.poll(peer.reader, 7), Step::End));
}

/// GROUP `key` with one frame, and a GROUP_END that covers so many keys.
fn group(key: u8, span: u8) -> [u8; 9] {
    [0, 3, 0, key, 0, 2, key, 0, span]
}

#[test]
fn nobody_waits_for_a_group_that_is_known_to_be_lost() {
    // A DROP, a SKIP and an OLD of group 1, which may come before group 2 or after it.
    let named: [&[u8]; 3] = [&[2, 2, 1, 2], &[3, 2, 1, 2], &[5, 3, 1, 2, 0]];
    for says in named.map(Some).into_iter().chain([None]) {
        for is_first in [true, false] {
            let mut peer = Peer::new();
            peer.send(peer.info, &[6, 128, 0, 0, 0, 0, 0]);
            peer.send(peer.asked, &[4, 3, 0, 1, 1]);
            let span = if says.is_none() { 2 } else { 1 };
            let send = |peer: &mut Peer, key, span| {
                let stream = peer.end.accept(false).unwrap();
                peer.send(stream, &group(key, span));
                peer.end.fin(stream);
                peer.drive();
            };
            if is_first {
                send(&mut peer, 0, span);
            }
            if let Some(says) = says.filter(|_| is_first) {
                peer.send(peer.asked, says);
            }
            send(&mut peer, 2, 1);
            if let Some(says) = says.filter(|_| !is_first) {
                peer.send(peer.asked, says);
            }
            if !is_first {
                send(&mut peer, 0, span);
            }
            let found = read(&mut peer.end, peer.reader);
            let one = |key: u64| {
                [
                    Read::Group(key),
                    Read::Frame(vec![key as u8]),
                    Read::Finished,
                ]
            };
            let all: Vec<Read> = one(0)
                .into_iter()
                .chain([Read::Lost])
                .chain(one(2))
                .collect();
            assert_eq!(found, all, "{says:?} {is_first}");
        }
    }
}

/// It may end before the subscriber knows whether it can be read.
#[test]
fn a_group_without_frames_can_come_early() {
    for is_early in [false, true] {
        let mut peer = Peer::new();
        let group = peer.end.accept(false).unwrap();
        if !is_early {
            peer.answer(1);
        }
        peer.send(group, &[0, 3, 0, 0, 0]);
        peer.end.fin(group);
        peer.drive();
        if is_early {
            peer.answer(1);
        }
        assert!(peer.events.iter().any(|it| is_complete(it, peer.asked)));
        let all = read(&mut peer.end, peer.reader);
        assert_eq!(all, [Read::Group(0), Read::Cut], "{is_early}");
    }
}

/// Nor does it keep out the group before it, which comes later.
#[test]
fn an_early_group_waits_for_the_one_before() {
    let mut peer = Peer::new();
    // It takes the first that is there.
    let newest = peer.end.open_reader(peer.sink, None).unwrap();
    for key in [1, 0] {
        let group = peer.end.accept(false).unwrap();
        peer.send(group, &[0, 3, 0, key, 0]);
        peer.end.fin(group);
        peer.drive();
        assert_eq!(read(&mut peer.end, newest), []);
    }
    peer.answer(2);
    let all = read(&mut peer.end, peer.reader);
    assert_eq!(all, [Read::Group(0), Read::Cut, Read::Group(1), Read::Cut]);
}

/// A side without rights for its peer. A client's SETUP has the path.
fn side(is_client: bool, streams: u32, path: Option<&str>) -> Endpoint {
    let config = Config {
        limits: Limits { streams, groups: 1 },
        is_client,
        takes_tokens: !is_client,
        probing: Probing::None,
        origin: Origin::new(7),
    };
    Endpoint::with_config(1 << 16, 64, 256, config, Rights::none(), path, None)
}

/// Rights that are too long for one message can't be made, so the peer hears of all that it has.
#[test]
#[cfg_attr(
    miri,
    ignore = "it copies many bytes, and the recorded cases are enough"
)]
fn a_peer_hears_of_all_its_rights() {
    let mut pair = Pair::new(side(false, 64, None), side(true, 64, None));
    let ours = pair.ends[1].present(b"").unwrap();
    let token = pair.ends[1].present(b"token").unwrap();
    pair.settle();
    let presented = pair.events.iter().find_map(|(_, it)| match it {
        Event::Token(stream) => Some(*stream),
        _ => None,
    });
    let presented = presented.expect("the token came");

    let name = |index: usize| format!("{index:0>500}");
    let full = || {
        let mut rights = Rights::none();
        let count = (0..100).take_while(|it| rights.subscribe(&name(*it)));
        assert_eq!(count.count(), 16, "of 502 bytes each, in 8192");
        assert!(!rights.publish(&name(16)), "both are in one message");
        rights
    };
    pair.ends[0].permit(full(), None);
    assert!(pair.ends[0].grant(presented, full(), Some(60_000)));
    pair.settle();
    for it in [ours, token] {
        let is_it =
            |event: &Event| matches!(event, Event::Granted(at) if at.serial() == it.serial());
        assert!(pair.events.iter().any(|(_, event)| is_it(event)));
    }
    assert!((0..16).all(|it| pair.ends[1].may_subscribe(&name(it))));
    assert!(!pair.ends[1].may_subscribe(&name(16)));
    assert!(
        !pair
            .events
            .iter()
            .any(|(_, it)| matches!(it, Event::Close(_)))
    );
}

/// AUTH, as the peer answers it: it grants all, or it can't decide.
const GRANT_ALL: [u8; 7] = [0, 5, 1, 0, 1, 0, 0];
const UNDECIDED: [u8; 4] = [1, 2, 1, 0];

/// What the application hears of its only token, once these came.
fn verdicts(all: &[&[&[u8]]]) -> Vec<Option<u32>> {
    let mut end = side(true, 64, None);
    end.present(b"token").unwrap();
    let mut heard = Vec::new();
    let mut asked = None;
    let mut run = |end: &mut Endpoint, asked: &mut Option<Stream>| {
        loop {
            match end.next() {
                Event::Idle => return,
                Event::Open {
                    stream,
                    is_bidi: true,
                    ..
                } => *asked = Some(stream),
                Event::Granted(_) => heard.push(None),
                Event::Denied(_, code) => heard.push(Some(code)),
                Event::Close(code) => panic!("closed with {code}"),
                _ => {}
            }
        }
    };
    run(&mut end, &mut asked);
    for together in all {
        let bytes = together.concat();
        assert_eq!(end.recv(asked.unwrap(), &bytes), bytes.len());
        run(&mut end, &mut asked);
    }
    heard
}

/// Also if the peer will be asked again.
#[test]
fn an_application_hears_that_a_grant_is_over() {
    assert_eq!(verdicts(&[&[&GRANT_ALL], &[&UNDECIDED]]), [None, Some(1)]);
    assert_eq!(verdicts(&[&[&GRANT_ALL, &UNDECIDED]]), [Some(1)]);
    // It had nothing to lose.
    assert_eq!(verdicts(&[&[&UNDECIDED]]), []);
}

/// It waits until one ends.
#[test]
fn a_goaway_needs_no_free_stream() {
    let mut pair = Pair::new(side(false, 12, None), side(true, 12, None));
    // Three tokens have the only streams of their kind.
    let tokens = [b"a", b"b", b"c"].map(|it| pair.ends[1].present(it).unwrap());
    assert!(pair.ends[1].present(b"d").is_none());
    pair.settle();
    assert!(pair.ends[1].goaway("", None));
    pair.settle();
    let came = |pair: &Pair| {
        let mut events = pair.events.iter();
        events.any(|(at, it)| *at == 0 && matches!(it, Event::Goaway(_)))
    };
    assert!(!came(&pair));
    pair.ends[1].withdraw(tokens[0]);
    pair.settle();
    assert!(came(&pair));
}

#[test]
fn a_path_is_quoted() {
    let client = side(true, 64, Some("/caf\u{e9} 1?a=%20"));
    let mut pair = Pair::new(side(false, 64, None), client);
    pair.settle();
    assert_eq!(pair.ends[0].peer_path(), Some("/caf%C3%A9%201?a=%20"));
}

/// A pair whose subscriber's slabs are full with a frame that isn't over, once the publisher sent a group of these frames.
fn starved(frames: &[&[u8]]) -> (Pair, Track, moq_session::Group) {
    let mut subscriber = Endpoint::new(1 << 16, 64, 4);
    let mut publisher = endpoint();
    let source = publisher.open_track().unwrap();
    assert!(publisher.publish("a", &named("i"), "v", Info::new(), source));
    let sink = subscriber.open_track().unwrap();
    let other = subscriber.open_track().unwrap();
    let hog = subscriber.begin(other, 0).unwrap();
    assert_eq!(subscriber.write(hog, &[9; 256], 1000), Some(256));
    assert!(
        subscriber
            .subscribe("a", None, "v", Start::Oldest, None, 0, sink)
            .is_some()
    );
    let group = publisher.begin(source, 0).unwrap();
    for frame in frames {
        assert_eq!(publisher.write(group, frame, 0), Some(frame.len()));
    }
    assert!(publisher.finish(group));
    let mut pair = Pair::new(publisher, subscriber);
    pair.settle();
    (pair, sink, hog)
}

/// A subscriber without room leaves the bytes to the stream, whose flow control holds the publisher back, and loses none.
#[test]
fn a_group_waits_for_room() {
    let frames: [&[u8]; 4] = [&[1; 100], &[], &[2; 90], &[3; 1]];
    let (mut pair, sink, hog) = starved(&frames);
    let at = pair.group(0);
    let left = pair.lanes[at].bytes.len();
    assert!(left > 190, "{left}");
    // It has bytes of a frame that there is no room for, and an end that comes after those.
    assert!(pair.lanes[at].fin && !pair.lanes[at].is_over);
    let reader = pair.ends[1].open_reader(sink, Some(0)).unwrap();
    assert_eq!(read(&mut pair.ends[1], reader), [Read::Group(0)]);
    assert_eq!(pair.ends[1].due(), 100);
    pair.ends[1].abort(hog);
    // The driver is told to offer the bytes again.
    let stream = pair.lanes[at].receiver.unwrap().serial();
    let events: Vec<Event> = std::iter::from_fn(|| match pair.ends[1].next() {
        Event::Idle => None,
        event => Some(event),
    })
    .collect();
    let is_read = |it: &Event| matches!(it, Event::Read(it) if it.serial() == stream);
    assert!(events.iter().any(is_read));
    pair.settle();
    let mut all: Vec<Read> = frames.iter().map(|it| Read::Frame(it.to_vec())).collect();
    all.push(Read::Finished);
    assert_eq!(read(&mut pair.ends[1], reader), all);
    assert!(pair.lanes[at].is_over);
    assert_eq!(pair.lanes[at].reset, None);
}

/// It doesn't wait for good, for what it holds may be what others wait for.
#[test]
fn a_group_waits_for_room_only_so_long() {
    let (mut pair, sink, _) = starved(&[&[1; 100]]);
    let at = pair.group(0);
    let reader = pair.ends[1].open_reader(sink, Some(0)).unwrap();
    assert_eq!(read(&mut pair.ends[1], reader), [Read::Group(0)]);
    for now in 1..10 {
        pair.ends[1].advance(now * 100);
        pair.settle();
        assert!(!pair.lanes[at].is_over);
    }
    pair.ends[1].advance(1000);
    pair.settle();
    assert!(pair.lanes[at].is_over);
    let stopped = |it: &(usize, Event)| matches!(it, (1, Event::Stop(_, code)) if *code == EVICTED);
    assert!(pair.events.iter().any(stopped));
    assert_eq!(read(&mut pair.ends[1], reader), [Read::Lost]);
}

/// A subscriber whose engine has no room for a frame without bytes, and the groups that take it all.
fn crowded() -> (Peer, Stream, Vec<moq_session::Group>) {
    let mut peer = Peer::new();
    peer.answer(1);
    let group = peer.end.accept(false).unwrap();
    peer.send(group, &[0, 3, 0, 0, 0, 2, 7]);
    let first = [Read::Group(0), Read::Frame(vec![7])];
    assert_eq!(read(&mut peer.end, peer.reader), first);
    // Tracks whose newest groups stay take all that the engine may use.
    let mut hogs = Vec::new();
    while let Some(track) = peer.end.open_track() {
        let Some(group) = peer.end.begin(track, 0) else {
            break;
        };
        hogs.push(group);
    }
    assert_eq!(peer.end.recv(group, &[1]), 1);
    (peer, group, hogs)
}

/// A frame without bytes needs room too, and no byte is left to offer again for it. The stream's end may follow at once.
#[test]
fn an_empty_frame_waits_for_room() {
    if cfg!(miri) {
        return;
    }
    let (mut peer, group, hogs) = crowded();
    peer.end.fin(group);
    peer.drive();
    assert_eq!(read(&mut peer.end, peer.reader), []);
    for group in hogs {
        peer.end.abort(group);
    }
    peer.drive();
    assert_eq!(
        read(&mut peer.end, peer.reader),
        [Read::Frame(Vec::new()), Read::Cut]
    );
    assert!(peer.events.iter().any(|it| is_complete(it, peer.asked)));
}

/// Nor does it wait for good. Its group is lost once, and the session has nothing left to do for it.
#[test]
fn an_empty_frame_waits_for_room_only_so_long() {
    if cfg!(miri) {
        return;
    }
    for ends in [false, true] {
        let (mut peer, group, _) = crowded();
        if ends {
            peer.end.fin(group);
        }
        let mut stops = 0;
        for now in [0, 1000, 2000] {
            peer.end.advance(now);
            let events = std::iter::from_fn(|| match peer.end.next() {
                Event::Idle => None,
                event => Some(event),
            });
            let events: Vec<Event> = events.take(1000).collect();
            assert!(events.len() < 1000, "it is busy for good");
            let is_stop = |it: &&Event| matches!(it, Event::Stop(_, EVICTED));
            stops += events.iter().filter(is_stop).count();
        }
        // Nothing is left to stop once the peer has ended the stream.
        assert_eq!(stops, usize::from(!ends));
        assert_eq!(read(&mut peer.end, peer.reader), [Read::Lost]);
    }
}
