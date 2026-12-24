//! Two endpoints over lanes that a test can block, or one with a peer that says what the test wants. What each contract
//! leaves open, and once was wrong.

use moq_ietf_session::{Endpoint, Event, Limits, Reader, Start, Step, Stream, Track};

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
            is_group: !is_bidi && sender.serial() > 0,
            bytes: Vec::new(),
            is_full: false,
            fin: false,
            reset: None,
            is_over: false,
        }
    }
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

    fn is_complete(&self, stream: Stream) -> bool {
        self.events
            .iter()
            .any(|(at, it)| *at == 1 && is_complete(it, stream))
    }
}

fn is_complete(event: &Event, stream: Stream) -> bool {
    matches!(event, Event::Complete(it) if it.serial() == stream.serial())
}

fn endpoint(is_client: bool) -> Endpoint {
    Endpoint::new(1 << 16, 64, 256, is_client)
}

fn put(end: &mut Endpoint, track: Track, key: u64, frame: &[u8]) {
    let group = end.begin(track, key).unwrap();
    assert_eq!(end.write(group, frame, 0), Some(frame.len()));
    assert!(end.finish(group));
}

/// Two endpoints, the track of each, and the subscription.
fn subscribed(before: u64, start: Start) -> (Pair, Track, Track, Stream) {
    pair(endpoint(false), before, start)
}

fn pair(mut publisher: Endpoint, before: u64, start: Start) -> (Pair, Track, Track, Stream) {
    let mut subscriber = endpoint(true);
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

/// What happened, in words.
fn say(event: &Event) -> String {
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
        Event::Busy | Event::Idle => unreachable!("nobody is told of these"),
    }
}

fn log(pair: &Pair) -> Vec<String> {
    let events = pair.events.iter();
    events
        .map(|(at, it)| format!("{at}: {}", say(it)))
        .collect()
}

#[test]
fn a_range_ends_with_its_last_group() {
    let mut publisher = endpoint(false);
    let mut subscriber = endpoint(true);
    let source = publisher.open_track().unwrap();
    assert!(publisher.publish("a", "v", source));
    let sink = subscriber.open_track().unwrap();
    let stream = subscriber
        .subscribe("a", "v", Start::Oldest, Some(2), 0, sink)
        .unwrap();
    let mut pair = Pair::new(publisher, subscriber);
    pair.settle();
    for key in 0..3 {
        put(&mut pair.ends[0], source, key, b"some");
        pair.settle();
    }
    assert!(pair.is_complete(stream), "{:#?}", log(&pair));
    assert_eq!(pair.groups(), 2);
}

#[test]
fn a_cut_group_is_accounted_for() {
    let mut publisher = endpoint(false);
    let mut subscriber = endpoint(true);
    let source = publisher.open_track().unwrap();
    assert!(publisher.publish("a", "v", source));
    let sink = subscriber.open_track().unwrap();
    let stream = subscriber
        .subscribe("a", "v", Start::Oldest, Some(2), 0, sink)
        .unwrap();
    let mut pair = Pair::new(publisher, subscriber);
    pair.drive(1);
    let group = pair.ends[0].begin(source, 0).unwrap();
    assert_eq!(pair.ends[0].write(group, &[1; 33], 61), Some(33));
    // Its frame lacks its end.
    assert!(!pair.ends[0].finish(group));
    let group = pair.ends[0].begin(source, 1).unwrap();
    assert!(pair.ends[0].finish(group));
    pair.ends[0].finish_track(source);
    pair.settle();
    assert!(pair.is_complete(stream), "{:#?}", log(&pair));
}

#[test]
fn a_late_first_group_isnt_skipped() {
    let (mut pair, _, sink, _) = subscribed(2, Start::Oldest);
    let reader = pair.ends[1].open_reader(sink, Some(0)).unwrap();
    // Until the publisher opened both.
    while pair.groups() < 2 {
        pair.drive(0);
        pair.drive(1);
        pair.held = pair.lanes.iter().position(|it| it.is_group);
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
fn a_subscription_starts_where_it_wants() {
    for (start, first) in [(Start::Oldest, 0), (Start::Newest, 2), (Start::At(1), 1)] {
        let (mut pair, source, sink, stream) = subscribed(3, start);
        let reader = pair.ends[1].open_reader(sink, Some(0)).unwrap();
        pair.settle();
        pair.ends[0].finish_track(source);
        pair.settle();
        assert!(pair.is_complete(stream), "{:#?}", log(&pair));
        let keys: Vec<u64> = read(&mut pair.ends[1], reader)
            .iter()
            .filter_map(|it| match it {
                Read::Group(key) => Some(*key),
                _ => None,
            })
            .collect();
        assert_eq!(keys, (first..3).collect::<Vec<_>>());
        assert!(pair.ends.iter().all(Endpoint::is_quiet));
    }
}

/// One endpoint, and a peer that says what the test wants.
struct Alone {
    end: Endpoint,
    /// What the endpoint wrote to each stream, by its name.
    said: std::collections::BTreeMap<u64, Vec<u8>>,
    log: Vec<String>,
    /// The track that it publishes, or subscribes to.
    track: Track,
    now: u64,
}

/// What an endpoint calls its subscription, which it opens after its SETUP's stream.
const ASKED: u64 = 1;

/// SUBSCRIBE_OK for a track with this alias, and none of its objects.
fn accepts(alias: u8) -> [u8; 4] {
    [4, 2, alias, 0]
}

/// PUBLISH_DONE as the track ended, after so many streams.
fn done(count: u8) -> [u8; 5] {
    [0xb, 3, 2, count, 0]
}

/// A group's stream with one object of these bytes, and then its end.
fn stream(alias: u8, key: u8, object: &[u8]) -> Vec<u8> {
    let head = [0x50, alias, key, 0, 0, object.len() as u8];
    [&head[..], object, &[0, 0, 3]].concat()
}

/// SUBSCRIBE to `a` and `v` with these parameters, whose count goes first.
fn asks(request: u8, parameters: &[u8]) -> Vec<u8> {
    let body = [&[request, 1, 1, b'a', 1, b'v'][..], parameters].concat();
    [&[3, body.len() as u8][..], &body].concat()
}

/// REQUEST_UPDATE with these parameters.
fn changes(request: u8, parameters: &[u8]) -> Vec<u8> {
    let body = [&[request][..], parameters].concat();
    [&[2, body.len() as u8][..], &body].concat()
}

impl Alone {
    fn new(mut end: Endpoint) -> Alone {
        let track = end.open_track().unwrap();
        let mut it = Alone {
            end,
            said: Default::default(),
            log: Vec::new(),
            track,
            now: 0,
        };
        it.turn();
        it
    }

    /// It opened the connection, and subscribes to all of a track.
    fn subscriber() -> (Alone, Stream) {
        Alone::limited(endpoint(true))
    }

    fn limited(end: Endpoint) -> (Alone, Stream) {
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
    fn publisher(count: u64) -> Alone {
        let mut it = Alone::new(endpoint(false));
        assert!(it.end.publish("a", "v", it.track));
        for key in 0..count {
            put(&mut it.end, it.track, key, &[key as u8]);
        }
        it
    }

    /// Does what it asks for.
    fn turn(&mut self) {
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
                _ => self.log.push(say(&event)),
            }
        }
    }

    /// Opens a stream with these bytes, and says how many of them it took.
    fn open(&mut self, is_bidi: bool, bytes: &[u8]) -> (Stream, usize) {
        let stream = self.end.accept(is_bidi).expect("it has room");
        let taken = self.end.recv(stream, bytes);
        self.turn();
        (stream, taken)
    }

    /// The same for one direction, and ends it if it took all.
    fn send(&mut self, bytes: &[u8]) -> Stream {
        let (stream, taken) = self.open(false, bytes);
        if taken == bytes.len() {
            self.end.fin(stream);
            self.turn();
        }
        stream
    }

    fn tell(&mut self, stream: Stream, bytes: &[u8]) {
        assert_eq!(self.end.recv(stream, bytes), bytes.len());
        self.turn();
    }

    fn wait(&mut self, millis: u64) {
        self.now += millis;
        self.end.advance(self.now);
        self.turn();
    }

    /// The groups that a reader finds, and which of them are whole.
    fn groups(&mut self) -> Vec<(u64, bool)> {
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

    fn has(&self, event: &str) -> bool {
        self.log.iter().any(|it| it == event)
    }

    /// The code with which it closed the connection.
    fn closed(&self) -> Option<&str> {
        self.log.iter().find_map(|it| it.strip_prefix("close "))
    }
}

/// A group waits for the name of its track, with all that its flow control lets the peer send, and is read once that comes.
#[test]
fn a_group_may_come_before_its_name() {
    let (mut it, asked) = Alone::subscriber();
    let early = stream(7, 0, b"early");
    let (group, taken) = it.open(false, &early);
    // Its header is read, and nothing else.
    assert_eq!(taken, 4);
    assert!(it.end.held() == 0 && it.groups().is_empty());
    it.tell(asked, &accepts(7));
    assert!(it.has(&format!("read {}", group.serial())), "{:?}", it.log);
    it.tell(group, &early[taken..]);
    it.end.fin(group);
    it.turn();
    assert_eq!(it.groups(), [(0, true)]);
    it.tell(asked, &done(1));
    assert!(it.has("complete 1"), "{:?}", it.log);
}

/// Only so many wait: a quarter of those that the peer may have open, and 16 at most. The others are stopped, and PUBLISH_DONE
/// says that they came, so the subscription ends after a second.
#[test]
fn few_groups_wait_for_a_name() {
    for (streams, most) in [(256, 16), (64, 4), (12, 1)] {
        let limits = Limits { streams, groups: 1 };
        let (mut it, asked) = Alone::limited(Endpoint::with_limits(1 << 16, 64, 256, true, limits));
        let mut groups = Vec::new();
        for key in 0..most + 2 {
            groups.push(it.open(false, &stream(7, key, b"a")).0);
        }
        let stops = |it: &Alone| it.log.iter().filter(|it| it.starts_with("stop")).count();
        assert_eq!(stops(&it), 2, "{:?}", it.log);
        it.tell(asked, &accepts(7));
        for (key, group) in (0..most).zip(&groups) {
            it.tell(*group, &stream(7, key, b"a")[4..]);
            it.end.fin(*group);
            it.turn();
        }
        assert_eq!(it.groups().len(), usize::from(most));
        it.tell(asked, &done(most + 2));
        it.wait(999);
        assert!(!it.has("complete 1"));
        it.wait(1);
        assert!(it.has("complete 1"), "{:?}", it.log);
        assert_eq!(it.closed(), None);
    }
}

/// No longer than a second.
#[test]
fn a_group_waits_no_longer() {
    let (mut it, asked) = Alone::subscriber();
    let (group, _) = it.open(false, &stream(7, 0, b"a"));
    it.wait(999);
    assert_eq!(it.log.len(), 2, "{:?}", it.log);
    it.wait(1);
    assert!(
        it.has(&format!("stop {} 0x1", group.serial())),
        "{:?}",
        it.log
    );
    it.tell(asked, &accepts(7));
    // It is over, whatever its name was.
    assert!(!it.has(&format!("read {}", group.serial())));
}

/// Nobody asked for anything that could have that name, so nothing waits. Nor does it once all requests have their answers.
#[test]
fn a_stray_is_stopped() {
    let mut idle = Alone::new(endpoint(true));
    let (group, _) = idle.open(false, &stream(7, 0, b"a"));
    assert!(
        idle.has(&format!("stop {} 0x1", group.serial())),
        "{:?}",
        idle.log
    );
    let (mut it, asked) = Alone::subscriber();
    let (group, _) = it.open(false, &stream(9, 0, b"a"));
    it.tell(asked, &accepts(7));
    assert!(
        it.has(&format!("stop {} 0x1", group.serial())),
        "{:?}",
        it.log
    );
    assert_eq!(it.closed(), None);
}

/// PUBLISH_DONE may overtake the groups that it counts, and a second later nobody waits for them.
#[test]
fn a_done_waits_for_its_groups() {
    for comes in [true, false] {
        let (mut it, asked) = Alone::subscriber();
        it.tell(asked, &accepts(7));
        it.send(&stream(7, 0, b"a"));
        it.tell(asked, &done(2));
        it.wait(999);
        assert!(!it.has("complete 1"));
        if comes {
            it.send(&stream(7, 1, b"b"));
        } else {
            it.wait(1);
        }
        assert!(it.has("complete 1"), "{:?}", it.log);
        assert_eq!(it.groups().len(), 1 + usize::from(comes));
    }
}

/// A group that is read already gets all of its time.
#[test]
fn a_done_waits_for_a_group_that_came() {
    let (mut it, asked) = Alone::subscriber();
    it.tell(asked, &accepts(7));
    let group = stream(7, 0, b"slow");
    let (at, _) = it.open(false, &group[..7]);
    it.tell(asked, &done(1));
    it.wait(5000);
    assert!(!it.has("complete 1"));
    it.tell(at, &group[7..]);
    it.end.fin(at);
    it.turn();
    assert!(it.has("complete 1"), "{:?}", it.log);
    assert_eq!(it.groups(), [(0, true)]);
}

/// Each breaks a rule that closes the connection, or doesn't.
#[test]
fn a_subscriber_checks_its_publisher() {
    let cases: [(&[&[u8]], Option<&str>); 9] = [
        (&[&accepts(7), &accepts(7)], Some("0x3")),
        // An answer to no update.
        (&[&accepts(7), &[7, 1, 0]], Some("0x3")),
        // PUBLISH_DONE for nothing, and one after another.
        (&[&done(0)], Some("0x3")),
        (&[&accepts(7), &done(1), &done(1)], Some("0x3")),
        // A SUBSCRIBE is no answer, nor is a length without an end.
        (&[&[3, 0]], Some("0x3")),
        (&[&[4, 0xf0, 0xff, 0xff, 0xff, 0xff]], Some("0x3")),
        // Refused, once.
        (&[&[5, 3, 0x10, 0, 0]], None),
        // Properties that it has to know.
        (&[&[4, 6, 7, 0, 0xc0, 0x40, 0, 1]], None),
        (&[&accepts(7), &done(0)], None),
    ];
    for (messages, code) in cases {
        let (mut it, asked) = Alone::subscriber();
        for message in messages {
            it.end.recv(asked, message);
            it.turn();
        }
        assert_eq!(it.closed(), code, "{messages:?}: {:?}", it.log);
        assert!(
            code.is_some() || it.log.len() > 2,
            "{messages:?}: {:?}",
            it.log
        );
    }
}

/// Two tracks can't have one name. For the same track twice, only the later subscription is given up.
#[test]
fn a_name_has_one_track() {
    for (name, code) in [("w", Some("0x5")), ("v", None)] {
        let (mut it, asked) = Alone::subscriber();
        let track = it.end.open_track().unwrap();
        let again = it.end.subscribe("a", name, Start::Oldest, None, 0, track);
        it.turn();
        it.tell(asked, &accepts(7));
        it.end.recv(again.unwrap(), &accepts(7));
        it.turn();
        assert_eq!(it.closed(), code, "{:?}", it.log);
        if code.is_none() {
            assert!(it.has("refused 2 0x3"), "{:?}", it.log);
            it.send(&stream(7, 0, b"a"));
            assert_eq!(it.groups(), [(0, true)]);
        }
    }
}

/// What comes on a stream, the groups that the reader then has and whether each is whole, and how the subscription ended.
type Heard<'a> = (&'a [u8], &'a [(u64, bool)], Option<&'a str>);

/// What a group's stream may say, and what it does to the group and the subscription.
#[test]
fn a_subscriber_reads_groups() {
    let whole = [(3, true)];
    let cut = [(3, false)];
    let none: [(u64, bool); 0] = [];
    let cases: [Heard; 14] = [
        // Without the end of the group, the engine has it as cut short.
        (&[0x50, 7, 3, 0, 0, 1, 9], &cut, None),
        // Unless its header says that the end of the stream is that.
        (&[0x58, 7, 3, 0, 0, 1, 9], &whole, None),
        // The default priority.
        (&[0x70, 7, 3, 0, 1, 9, 0, 0, 3], &whole, None),
        // An empty object, and an empty group.
        (&[0x50, 7, 3, 0, 0, 0, 0, 0, 0, 3], &whole, None),
        (&[0x50, 7, 3, 0, 0, 0, 3], &whole, None),
        // An object's properties, which nobody needs.
        (&[0x51, 7, 3, 0, 0, 2, 8, 1, 1, 9, 0, 0, 0, 3], &whole, None),
        // Another subgroup, and an object without the one before.
        (&[0x54, 7, 3, 1, 0, 0, 1, 9, 0, 0, 3], &none, None),
        (&[0x50, 7, 3, 0, 1, 1, 9, 0, 0, 3], &none, None),
        // The end of the track.
        (&[0x50, 7, 3, 0, 0, 1, 9, 0, 0, 4], &whole, None),
        // An object after the end, or one that is cut short, whose group is lost.
        (
            &[0x50, 7, 3, 0, 0, 0, 3, 0, 1, 9],
            &none,
            Some("refused 1 0x12"),
        ),
        (&[0x50, 7, 3, 0, 0, 5, 9], &none, Some("refused 1 0x12")),
        // An unknown status, and one with properties.
        (&[0x50, 7, 3, 0, 0, 0, 9], &none, Some("refused 1 0x12")),
        (
            &[0x51, 7, 3, 0, 0, 2, 8, 1, 0, 3],
            &none,
            Some("refused 1 0x12"),
        ),
        // It says nothing.
        (&[0x50, 7, 3, 0], &none, None),
    ];
    for (bytes, groups, end) in cases {
        for step in [1, bytes.len()] {
            let (mut it, asked) = Alone::subscriber();
            it.tell(asked, &accepts(7));
            let group = it.end.accept(false).unwrap();
            for piece in bytes.chunks(step) {
                it.tell(group, piece);
            }
            it.end.fin(group);
            it.turn();
            assert_eq!(it.closed(), None, "{bytes:?}");
            match end {
                Some(end) => assert!(it.has(end), "{bytes:?}: {:?}", it.log),
                None => {
                    it.tell(asked, &done(1));
                    assert!(it.has("complete 1"), "{bytes:?}: {:?}", it.log);
                }
            }
            // The track is over, so no reader waits for groups 0 to 2.
            if groups.is_empty() {
                assert!(
                    it.groups().iter().all(|(_, is_whole)| !is_whole),
                    "{bytes:?}"
                );
            } else {
                assert_eq!(it.groups(), groups, "{bytes:?}");
            }
        }
    }
}

/// A group after the end of the track, or two ends.
#[test]
fn a_track_has_one_end() {
    let end = |key: u8| [0x50, 7, key, 0, 0, 0, 4];
    for last in [stream(7, 5, b"late"), end(4).to_vec(), end(2).to_vec()] {
        let (mut it, asked) = Alone::subscriber();
        it.tell(asked, &accepts(7));
        it.send(&stream(7, 2, b"a"));
        it.send(&end(3));
        it.send(&last);
        assert!(it.has("refused 1 0x12"), "{last:?}: {:?}", it.log);
        assert_eq!(it.closed(), None);
    }
}

/// A stream of one direction that has no such kind, a second SETUP, and one that ends.
#[test]
fn a_connection_has_rules() {
    let setup = [0xaf, 0, 0];
    for (streams, is_ended, code) in [
        (&[&setup[..]][..], false, None),
        (&[&setup[..], &setup[..]], false, Some("0x3")),
        (&[&setup[..]], true, Some("0x3")),
        // Only a client says a path.
        (&[&[0xaf, 0, 4, 1, 2, b'/', b'a']], false, Some("0x3")),
        // A GOAWAY, and then something else.
        (&[&[0xaf, 0, 0, 0x10, 2, 0, 0]], false, None),
        (&[&[0xaf, 0, 0, 0x03, 0]], false, Some("0x3")),
        // Padding, and a fetch that nobody asked for.
        (&[&[0xf0, 0x13, 0x2b, 0x3e, 0x28, 0, 0]], true, None),
        (&[&[5, 0]], true, None),
        (&[&[0x20]], false, Some("0x3")),
    ] {
        let mut it = Alone::new(endpoint(true));
        for bytes in streams {
            let (stream, _) = it.open(false, bytes);
            if is_ended {
                it.end.fin(stream);
                it.turn();
            }
        }
        assert_eq!(it.closed(), code, "{streams:?}: {:?}", it.log);
    }
}

/// The groups that a publisher sent, by the bytes of its streams.
fn sent(it: &Alone) -> Vec<u8> {
    let groups = it.said.values().filter(|it| matches!(it[0], 0x10 | 0x50));
    groups.map(|it| it[2]).collect()
}

/// It has groups 0 to 2, and gets 3 later. Each filter has the groups that a subscriber gets.
#[test]
fn a_publisher_goes_by_the_filter() {
    let cases: [(&[u8], &[u8]); 9] = [
        (&[0], &[0, 1, 2, 3]),
        // After the largest object, which is the last of group 2. So its end is news.
        (&[1, 0x21, 5], &[2, 3]),
        // The next group, or one or two before that.
        (&[1, 0x21, 1, 0], &[3]),
        (&[1, 0x21, 1, 1], &[2, 3]),
        (&[1, 0x21, 1, 2], &[1, 2, 3]),
        // From group 1 on, through group 2, and through its first object.
        (&[1, 0x21, 2, 1, 0], &[1, 2, 3]),
        (&[1, 0x21, 3, 1, 0, 1], &[1, 2]),
        (&[1, 0x21, 4, 1, 0, 1, 0], &[1, 2]),
        // Paused.
        (&[1, 0x11, 1], &[]),
    ];
    for (parameters, groups) in cases {
        let mut it = Alone::publisher(3);
        let (stream, _) = it.open(true, &asks(0, parameters));
        put(&mut it.end, it.track, 3, b"new");
        it.turn();
        let mut found = sent(&it);
        found.sort();
        assert_eq!(found, groups, "{parameters:?}: {:?}", it.said);
        it.end.finish_track(it.track);
        it.turn();
        // SUBSCRIBE_OK with the largest object, then PUBLISH_DONE with how many streams there were.
        let count = groups.len() as u8;
        let said = [4, 5, 0, 1, 9, 2, 0, 0xb, 3, 2, count, 0];
        assert_eq!(it.said[&stream.serial()], said, "{parameters:?}");
        it.end.fin(stream);
        it.turn();
        assert!(it.end.is_quiet(), "{parameters:?}");
    }
}

/// A fill gets a stream that is reset once it said whose it is, and PUBLISH_DONE counts it.
#[test]
fn a_fill_is_answered_with_a_reset() {
    let mut it = Alone::publisher(1);
    // The next object, and a fill of the group before the next one.
    let (asked, _) = it.open(true, &asks(6, &[2, 0x21, 5, 2, 1, 0x21, 1, 1]));
    let fill = it.said.iter().find(|(_, said)| said[..] == [5, 6]);
    let (fill, _) = fill.expect("it has a stream");
    assert!(it.has(&format!("reset {fill} 0x0")), "{:?}", it.log);
    it.end.finish_track(it.track);
    it.turn();
    let done = [0xb, 3, 2, 2, 0];
    assert!(it.said[&asked.serial()].ends_with(&done), "{:?}", it.said);
}

/// Each update has its answer, and holds for the groups that weren't sent yet.
#[test]
fn a_publisher_hears_updates() {
    let mut it = Alone::publisher(1);
    let (asked, _) = it.open(true, &asks(0, &[0]));
    assert_eq!(sent(&it), [0]);
    let said = |it: &Alone| it.said[&asked.serial()][7..].to_vec();
    // It pauses, and what comes then is lost to it.
    it.tell(asked, &changes(2, &[1, 0x11, 1]));
    assert_eq!(said(&it), [7, 1, 0]);
    put(&mut it.end, it.track, 1, b"lost");
    it.turn();
    assert_eq!(sent(&it), [0]);
    // It resumes, and hears where the track is.
    it.tell(asked, &changes(4, &[1, 0x11, 0]));
    assert_eq!(said(&it)[3..], [7, 4, 1, 9, 1, 0]);
    put(&mut it.end, it.track, 2, b"new");
    it.turn();
    // Group 1 only, and none is sent twice.
    it.tell(asked, &changes(6, &[1, 0x21, 3, 0, 0, 1]));
    put(&mut it.end, it.track, 3, b"over");
    it.turn();
    assert_eq!(sent(&it), [0, 2, 1]);
    assert_eq!(it.closed(), None);
}

/// A track may leave out any number of groups, and a subscriber may pause as often as it likes.
#[test]
fn gaps_end_no_subscription() {
    // More than a subscription tells apart, but for Miri, which only looks for undefined behavior.
    let count = if cfg!(miri) { 5 } else { 100 };
    let (mut pair, source, _, stream) = subscribed(1, Start::Oldest);
    pair.settle();
    for key in 1..count {
        put(&mut pair.ends[0], source, 2 * key, b"some");
        pair.settle();
    }
    pair.ends[0].finish_track(source);
    pair.settle();
    assert_eq!(pair.groups(), count as usize, "{:#?}", log(&pair));
    assert!(pair.is_complete(stream), "{:#?}", log(&pair));

    let mut it = Alone::publisher(1);
    let (asked, _) = it.open(true, &asks(0, &[0]));
    for round in 0..count {
        // The numbers of requests take two bytes, with a bit set to say so.
        for (at, is_paused) in [(0, true), (1, false)] {
            let number = (0x8000 + 2 + 4 * round + 2 * at) as u16;
            let [high, low] = number.to_be_bytes();
            it.tell(asked, &[2, 5, high, low, 1, 0x11, is_paused.into()]);
            put(&mut it.end, it.track, 2 * round + at + 1, b"some");
            it.turn();
        }
    }
    assert!(
        !it.has("reset 0 0x0") && it.closed().is_none(),
        "{:?}",
        it.log
    );
    let opened = it.log.iter().filter(|it| it.starts_with("open ")).count();
    // Its SETUP, the first group, and those that came after a pause.
    assert_eq!(opened, 2 + count as usize, "{:?}", it.log);
}

/// A group that came while the subscription wanted less isn't waited for once it wants more.
#[test]
fn a_group_that_was_unwanted_is_lost() {
    let (mut it, asked) = Alone::subscriber();
    it.tell(asked, &accepts(7));
    assert!(it.end.update(asked, 0, Some(2)));
    it.turn();
    it.tell(asked, &[7, 1, 0]);
    it.send(&stream(7, 2, b"unwanted"));
    assert!(it.end.update(asked, 0, Some(3)));
    it.turn();
    it.tell(asked, &[7, 1, 0]);
    it.send(&stream(7, 0, b"0"));
    assert!(!it.has("complete 1"), "{:?}", it.log);
    it.send(&stream(7, 1, b"1"));
    assert!(it.has("complete 1"), "{:?}", it.log);
}

/// A pause resets the groups that are still being sent, and an unsubscribe those and all else.
#[test]
fn a_subscriber_can_pause_and_leave() {
    for leaves in [true, false] {
        let mut it = Alone::publisher(0);
        let (asked, _) = it.open(true, &asks(0, &[0]));
        let group = it.end.begin(it.track, 0).unwrap();
        it.end.write(group, b"some", 0);
        it.turn();
        assert_eq!(sent(&it), [0]);
        if leaves {
            it.end.stopped(asked, 1);
            it.turn();
        } else {
            it.tell(asked, &changes(2, &[1, 0x11, 1]));
        }
        assert!(
            it.log
                .iter()
                .any(|it| it.starts_with("reset") && it.ends_with("0x1"))
        );
        it.end.fin(asked);
        it.turn();
        assert_eq!(it.end.is_quiet(), leaves, "{:?}", it.log);
    }
}

/// What comes on a stream, and what is said to it or why the session is closed.
type Asked<'a> = (&'a [u8], Result<Vec<u8>, &'a str>);

#[test]
fn a_publisher_checks_its_subscriber() {
    let refused = |code: u8| vec![5, 3, code, 0, 0];
    let cases: [Asked; 9] = [
        // The number of a request is one of the peer's: even, as it opened the connection.
        (&asks(1, &[0]), Err("0x4")),
        (&changes(2, &[0]), Err("0x3")),
        // An object filter, which would let through what it excludes.
        (&asks(0, &[1, 0x25, 1, 0]), Ok(refused(0x36))),
        // PUBLISH, PUBLISH_NAMESPACE, FETCH and SUBSCRIBE_NAMESPACE.
        (&[0x1d], Ok(refused(3))),
        (&[6], Ok(refused(3))),
        (&[0x16], Ok(refused(3))),
        (&[0x50], Ok(refused(3))),
        // No track has that name.
        (&[3, 7, 0, 1, 1, b'a', 1, b'x', 0], Ok(refused(0x10))),
        (&[9], Err("0x3")),
    ];
    for (bytes, answer) in cases {
        let mut it = Alone::publisher(0);
        let (stream, _) = it.open(true, bytes);
        match answer {
            Ok(said) => {
                assert_eq!(it.said[&stream.serial()], said, "{bytes:?}");
                assert_eq!(it.closed(), None);
                it.end.fin(stream);
                it.turn();
                assert!(it.end.is_quiet(), "{bytes:?}");
            }
            Err(code) => assert_eq!(it.closed(), Some(code), "{bytes:?}"),
        }
    }
}

/// A peer that reads none of the answers to its updates loses the subscription, and nothing grows.
#[test]
fn an_unread_answer_ends_a_subscription() {
    let mut it = Alone::publisher(0);
    let asked = it.end.accept(true).unwrap();
    it.end.recv(asked, &asks(0, &[0]));
    let mut most = 0;
    for request in 1..60 {
        it.end.recv(asked, &changes(2 * request, &[0]));
        // Nobody writes.
        while !matches!(it.end.next(), Event::Idle | Event::Reset(..)) {}
        most = most.max(it.end.held());
    }
    assert!(most > 0 && most <= 1024, "{most}");
    assert_eq!(it.closed(), None);
}

/// Three subscriptions, and streams for two groups, which the first one has. One of them ends, so it is the second one's turn,
/// and that pauses or leaves at any moment since. Then the third gets the stream.
#[test]
fn a_turn_passes_on() {
    for (moment, leaves) in (0..12).flat_map(|it| [(it, false), (it, true)]) {
        let limits = Limits {
            streams: 12,
            groups: 2,
        };
        let mut it = Alone::new(Endpoint::with_limits(1 << 16, 64, 256, false, limits));
        assert!(it.end.publish("a", "v", it.track));
        let groups = [0, 1].map(|key| it.end.begin(it.track, key).unwrap());
        for group in groups {
            it.end.write(group, b"some", 0);
        }
        let [_, second, _] = [0, 2, 4].map(|request| it.open(true, &asks(request, &[0])).0);
        assert_eq!(sent(&it), [0, 1]);
        it.end.finish(groups[0]);
        for _ in 0..moment {
            match it.end.next() {
                Event::Write(stream) => {
                    let count = it.end.bytes(stream).len();
                    it.end.wrote(stream, count);
                }
                event => {
                    // The peer hears of the second one's groups, if there are any, and stops them.
                    if let Event::Open { stream, .. } = event {
                        it.log.push(say(&event));
                        it.end.stopped(stream, 1);
                    }
                }
            }
        }
        if leaves {
            it.end.stopped(second, 1);
            it.end.fin(second);
        } else {
            it.end.recv(second, &changes(6, &[1, 0x11, 1]));
        }
        it.turn();
        let third = it.said.values().filter(|it| it[..2] == [0x50, 2]);
        assert!(third.count() > 0, "{moment}, {leaves}: {:?}", it.said);
    }
}
