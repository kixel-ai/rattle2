//! Two endpoints over lanes that a test can block, or one with a peer that says what the test wants. What each contract
//! leaves open, and once was wrong.

use moq_session::{Endpoint, Event, Reader, Start, Step, Stream, Track};

/// The code of a group that took too long.
const OLD: u32 = 0x34;

/// One direction of a stream.
struct Lane {
    from: usize,
    sender: Stream,
    receiver: Stream,
    /// What the sender opened, and not the way back.
    is_group: bool,
    bytes: Vec<u8>,
    fin: bool,
    reset: Option<u32>,
    is_over: bool,
}

#[derive(Default)]
struct Pair {
    ends: Vec<Endpoint>,
    lanes: Vec<Lane>,
    events: Vec<(usize, Event)>,
    /// Nothing is written to the lanes of groups.
    is_stuck: bool,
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
        let end = &mut self.ends[lane.from];
        loop {
            let bytes = end.bytes(lane.sender);
            let count = bytes.len();
            lane.bytes.extend(bytes);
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
        let receiver = self.ends[1 - from].accept(is_bidi).expect("there are few");
        let lane = |from, sender, receiver| Lane {
            from,
            sender,
            receiver,
            is_group: from == 0 && !is_bidi && sender.serial() > 0,
            bytes: Vec::new(),
            fin: false,
            reset: None,
            is_over: false,
        };
        self.lanes.push(lane(from, sender, receiver));
        if is_bidi {
            self.lanes.push(lane(1 - from, receiver, sender));
        }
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
                    let is_it =
                        |it: &Lane| it.from != from && it.receiver.serial() == stream.serial();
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
        let lane = &mut self.lanes[at];
        let end = &mut self.ends[1 - lane.from];
        if !lane.bytes.is_empty() {
            let taken = end.recv(lane.receiver, &lane.bytes);
            lane.bytes.drain(..taken);
            return taken > 0;
        }
        match lane.reset {
            Some(code) => end.reset(lane.receiver, code),
            None if lane.fin => end.fin(lane.receiver),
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
    assert_eq!(end.write(group, frame, true), Some(frame.len()));
    assert!(end.finish(group));
}

/// Two endpoints, the track of each, and the subscription.
fn subscribed(before: u64, start: Start) -> (Pair, Track, Track, Stream) {
    pair(endpoint(), before, start)
}

fn pair(mut publisher: Endpoint, before: u64, start: Start) -> (Pair, Track, Track, Stream) {
    let mut subscriber = endpoint();
    let source = publisher.open_track().unwrap();
    assert!(publisher.publish("a", "v", source));
    for key in 0..before {
        put(&mut publisher, source, key, &[key as u8; 100]);
    }
    let sink = subscriber.open_track().unwrap();
    let stream = subscriber
        .subscribe("a", "v", start, None, 0, sink)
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
            Step::Chunk { last, .. } => {
                frame.extend(end.chunk(reader).unwrap());
                if last {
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
fn a_frame_may_end_with_an_empty_chunk() {
    let (mut pair, source, sink, _) = subscribed(0, Start::Oldest);
    let reader = pair.ends[1].open_reader(sink, Some(0)).unwrap();
    let group = pair.ends[0].begin(source, 0).unwrap();
    pair.ends[0].write(group, b"one", false);
    pair.settle();
    pair.ends[0].write(group, b"", true);
    pair.ends[0].write(group, b"two", true);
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
        assert_eq!(pair.ends[0].write(group, &frame, true), Some(SLAB));
        pair.drive(0);
        let lane = pair.group(0);
        pair.lanes[lane].bytes.clear();
    }
    // The size of a frame in two chunks is known once a second reader saw both, which has to go there first.
    for (len, last) in [(SLAB, false), (1, true)] {
        let taken = pair.ends[0].write(group, &vec![1; len], last);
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
        assert_eq!(pair.ends[0].due(), 500);
        pair.ends[0].advance(400);
        pair.settle();
        let at = pair.group(1);
        assert_eq!(pair.lanes[at].reset, None);
        pair.ends[0].advance(500);
        pair.settle();
        // The newest has no later one.
        assert_eq!(pair.lanes[at].reset, Some(OLD));
        assert_eq!(pair.lanes[pair.group(2)].reset, None);
        assert_eq!(pair.ends[0].due(), u64::MAX);
    }
}

#[test]
fn answers_wake_no_reader_of_the_application() {
    let (mut pair, source, _, stream) = subscribed(0, Start::Oldest);
    let group = pair.ends[0].begin(source, 0).unwrap();
    pair.ends[0].write(group, b"grows", true);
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
        .subscribe("a", "v", Start::Oldest, None, 0, sink)
        .is_some()
    {
        streams += 2;
    }
    // Its SETUP has one, and one is left.
    assert_eq!(streams, 254);
    let long = "v".repeat(10_000);
    let mut other = endpoint();
    let track = other.open_track().unwrap();
    let none = other.subscribe("a", &long, Start::Oldest, None, 0, track);
    assert!(none.is_none());
    for (mut end, track, opens) in [(end, sink, 255), (other, track, 1)] {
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
        let bytes = end.bytes(stream);
        let count = bytes.len();
        all.extend(bytes);
        end.wrote(stream, count);
        if count == 0 {
            return all;
        }
    }
}

/// What a stream says that subscribes.
fn asking(broadcast: &str, name: &str) -> Vec<u8> {
    let mut end = endpoint();
    let sink = end.open_track().unwrap();
    let stream = end
        .subscribe(broadcast, name, Start::Oldest, None, 0, sink)
        .unwrap();
    all_bytes(&mut end, stream)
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
            .subscribe("a", "v", Start::Oldest, None, 0, sink)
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
        assert!(peer.end.publish("b", "w", peer.sink));
        let asks = peer.end.accept(true).unwrap();
        peer.events.clear();
        peer.send(asks, &asking("b", "w"));
        let wire = peer.group();
        assert_eq!(wire.ends_with(&[0, 2, 7, 0, 1]), ends, "{wire:?}");
        assert!(ends || wire.ends_with(&[0, 2, 7]), "{wire:?}");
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

#[test]
fn a_track_comes_to_its_end() {
    let (mut pair, source, _, stream) = subscribed(1, Start::Oldest);
    pair.settle();
    pair.ends[0].finish_track(source);
    pair.settle();
    assert!(pair.is_complete(stream));
}
