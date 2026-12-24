//! What a group costs from one session to another, with the translated sessions and with moq-net's own, for `just rs-bench moq_session`.
//!
//! One end publishes a track and the other subscribes. Each round writes a group and reads all of it at the other end. `moq`
//! is moq-net at both ends, over its in-memory transport and on a tokio thread. `port` are our endpoints over the same
//! transport, on the same runtime. `steps` are our endpoints with their bytes moved by hand, without a transport.
//!
//! They don't do the same work. moq-net's sessions also have announcements, bandwidth, statistics and timers, its frames share
//! their bytes, and its state can be on several threads. Ours copy each frame into a slab at both ends.

#[path = "../src/driver.rs"]
mod driver;

use bytes::Bytes;
use driver::Driver;
use moq_net::frame::Frame;
use moq_net::track::{Range, Subscription};
use moq_net::transport::memory;
use moq_net::{Client, Server, Session, Timestamp, Version, origin, track};
use moq_session::{Endpoint, Event, Info, Reader, Start, Step, Stream, Track};
use std::collections::BTreeMap;
use std::fmt;
use std::future::poll_fn;
use std::hint::black_box;
use std::task::Poll;
use swole::bench;
use tokio::runtime::Runtime;

#[derive(Clone, Copy, Debug)]
enum By {
    Moq,
    Port,
    Steps,
}

#[derive(Clone, Copy)]
struct Case {
    /// How many frames a group has, and the bytes of each.
    frames: usize,
    size: usize,
    /// Each frame is read before the next is written.
    is_live: bool,
    by: By,
}

impl fmt::Display for Case {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let live = if self.is_live { " live" } else { "" };
        let by = format!("{:?}", self.by).to_lowercase();
        write!(f, "{}x{}B{live}/{by}", self.frames, self.size)
    }
}

fn cases() -> Vec<Case> {
    let mut all = Vec::new();
    for (frames, size, is_live) in [
        (1, 64, false),
        (30, 64, false),
        (30, 1200, false),
        (30, 1200, true),
    ] {
        for by in [By::Moq, By::Port, By::Steps] {
            all.push(Case {
                frames,
                size,
                is_live,
                by,
            });
        }
    }
    all
}

fn version() -> Version {
    "moq-lite-07".parse().unwrap()
}

fn transport() -> (memory::Session, memory::Session) {
    let mut config = memory::Config::default();
    config.protocol = Some(version().alpn().to_string());
    memory::pair(config)
}

struct Moq {
    _origin: origin::Producer,
    _route: origin::Route,
    _sessions: [Session; 2],
    source: track::Producer,
    sink: track::Subscriber,
    payload: Bytes,
    next: u64,
}

impl Moq {
    async fn new(case: Case) -> Moq {
        let (origin, driver) = origin::Producer::new(origin::Config::default());
        tokio::spawn(moq_net::clock::run(driver));
        let route = origin.route("a/b", origin::RouteOptions::hidden()).unwrap();
        let info = track::Info::default().with_max_age(None);
        let source = route.broadcast().create_track("video", info).unwrap();
        route.announce().unwrap();
        let (near, far) = transport();
        let client = Client::new().with_versions(version().into());
        let server = Server::new()
            .with_versions(version().into())
            .with_publisher(origin.consume());
        let now = kio::clock::now();
        // Each waits for what the other's driver sends.
        let (client, server) = tokio::join!(
            async {
                let (session, driver) = client.connect(now, near).await.unwrap();
                tokio::spawn(moq_net::clock::run(driver));
                session
            },
            async {
                let (session, driver) = server.accept(now, far).await.unwrap();
                tokio::spawn(moq_net::clock::run(driver));
                session
            },
        );
        let sessions = [client, server];
        let remote = sessions[0].consume_broadcast("a/b").unwrap();
        let asked = Subscription::default().with_ranges([Range::ALL]);
        let sink = remote.track("video").unwrap().subscribe(asked).await;
        Moq {
            _origin: origin,
            _route: route,
            _sessions: sessions,
            source,
            sink: sink.unwrap(),
            payload: Bytes::from(vec![0; case.size]),
            next: 0,
        }
    }

    async fn group(&mut self, case: Case) -> usize {
        let time = Timestamp::unscaled(self.next);
        self.next += 1;
        let frame = || Frame::new(time, self.payload.clone());
        let mut source = self.source.append_group(frame()).unwrap();
        let mut count = 0;
        let mut sink = None;
        for index in 1..=case.frames {
            if case.is_live {
                if sink.is_none() {
                    sink = self.sink.recv_group().await.unwrap();
                }
                let frame = sink.as_mut().unwrap().read_frame().await.unwrap();
                count += usize::from(black_box(frame).is_some());
            }
            if index < case.frames {
                source.write_frame(frame()).unwrap();
            }
        }
        source.finish().unwrap();
        let mut sink = match sink {
            Some(it) => it,
            None => self.sink.recv_group().await.unwrap().unwrap(),
        };
        while let Some(frame) = sink.read_frame().await.unwrap() {
            black_box(frame);
            count += 1;
        }
        count
    }
}

/// What both ways to run our endpoints have in common: a track at one end, and a reader of it at the other.
struct Ends {
    source: Track,
    reader: Reader,
    payload: Vec<u8>,
    next: u64,
}

impl Ends {
    fn new(case: Case, publisher: &mut Endpoint, subscriber: &mut Endpoint) -> Ends {
        let source = publisher.open_track().unwrap();
        assert!(publisher.publish("a/b", "i", "video", Info::new(), source));
        let sink = subscriber.open_track().unwrap();
        let reader = subscriber.open_reader(sink, Some(0)).unwrap();
        subscriber
            .subscribe("a/b", "video", Start::Oldest, None, 0, sink)
            .unwrap();
        Ends {
            source,
            reader,
            payload: vec![0; case.size],
            next: 0,
        }
    }

    /// How many frames came, and whether the group ended.
    fn read(&self, subscriber: &mut Endpoint) -> (usize, bool) {
        let mut count = 0;
        loop {
            match subscriber.poll(self.reader, 0) {
                Step::Wait => return (count, false),
                Step::Finished(_) => return (count, true),
                Step::Chunk { left, .. } => {
                    black_box(subscriber.chunk(self.reader).unwrap());
                    count += usize::from(left == 0);
                }
                Step::Group(_) => {}
                Step::Cut(_) | Step::Lost | Step::End => unreachable!("the reader keeps up"),
            }
        }
    }
}

fn endpoint() -> Endpoint {
    Endpoint::new(4 << 20, 4096, 2048)
}

struct Port {
    ends: Ends,
    publisher: Driver,
    subscriber: Driver,
}

impl Port {
    fn new(case: Case) -> Port {
        let (near, far) = transport();
        let (mut publisher, mut subscriber) = (endpoint(), endpoint());
        let ends = Ends::new(case, &mut publisher, &mut subscriber);
        Port {
            ends,
            publisher: Driver::new(publisher, near),
            subscriber: Driver::new(subscriber, far),
        }
    }

    /// Reads so many frames, or to the end of the group.
    async fn read(&mut self, frames: Option<usize>) -> usize {
        let mut count = 0;
        poll_fn(|cx| {
            self.publisher.poll(cx);
            self.subscriber.poll(cx);
            let (more, is_over) = self.ends.read(&mut self.subscriber.endpoint);
            count += more;
            if is_over || Some(count) == frames {
                Poll::Ready(count)
            } else {
                Poll::Pending
            }
        })
        .await
    }

    async fn group(&mut self, case: Case) -> usize {
        let source = self.ends.source;
        let group = self
            .publisher
            .endpoint
            .begin(source, self.ends.next)
            .unwrap();
        self.ends.next += 1;
        let mut count = 0;
        for _ in 0..case.frames {
            let payload = &self.ends.payload;
            let wrote = self.publisher.endpoint.write(group, payload, 0);
            assert_eq!(wrote, Some(case.size));
            if case.is_live {
                count += self.read(Some(1)).await;
            }
        }
        assert!(self.publisher.endpoint.finish(group));
        count + self.read(None).await
    }
}

/// Two endpoints, and what each calls the other's streams.
struct Steps {
    ends: Ends,
    both: [Endpoint; 2],
    names: [BTreeMap<u64, (Stream, bool)>; 2],
}

impl Steps {
    fn new(case: Case) -> Steps {
        let mut both = [endpoint(), endpoint()];
        let [publisher, subscriber] = &mut both;
        let ends = Ends::new(case, publisher, subscriber);
        Steps {
            ends,
            both,
            names: [BTreeMap::new(), BTreeMap::new()],
        }
    }

    fn drive(&mut self) {
        let mut quiet = 0;
        let mut from = 0;
        while quiet < 2 {
            quiet = if self.turn(from) { 0 } else { quiet + 1 };
            from = 1 - from;
        }
    }

    /// Does what one end asks for. False if that is nothing.
    fn turn(&mut self, from: usize) -> bool {
        let to = 1 - from;
        let [left, right] = &mut self.both;
        let (here, there) = if from == 0 {
            (left, right)
        } else {
            (right, left)
        };
        let mut is_busy = false;
        loop {
            let event = here.next();
            match event {
                Event::Busy | Event::Setup(_) => continue,
                Event::Idle => return is_busy,
                Event::Open {
                    stream, is_bidi, ..
                } => {
                    let theirs = there.accept(is_bidi).unwrap();
                    self.names[from].insert(stream.serial(), (theirs, is_bidi));
                    self.names[to].insert(theirs.serial(), (stream, is_bidi));
                }
                Event::Write(stream) => {
                    let (theirs, _) = self.names[from][&stream.serial()];
                    loop {
                        let count = here.bytes(stream).len();
                        if count > 0 {
                            assert_eq!(there.recv(theirs, here.bytes(stream)), count);
                        }
                        here.wrote(stream, count);
                        if count == 0 {
                            break;
                        }
                    }
                }
                Event::Finish(stream) => {
                    let (theirs, is_bidi) = self.names[from][&stream.serial()];
                    there.fin(theirs);
                    if !is_bidi {
                        self.names[from].remove(&stream.serial());
                        self.names[to].remove(&theirs.serial());
                    }
                }
                _ => unreachable!("both ends agree"),
            }
            is_busy = true;
        }
    }

    fn group(&mut self, case: Case) -> usize {
        let group = self.both[0]
            .begin(self.ends.source, self.ends.next)
            .unwrap();
        self.ends.next += 1;
        let mut count = 0;
        for _ in 0..case.frames {
            let wrote = self.both[0].write(group, &self.ends.payload, 0);
            assert_eq!(wrote, Some(case.size));
            if case.is_live {
                self.drive();
                count += self.ends.read(&mut self.both[1]).0;
            }
        }
        assert!(self.both[0].finish(group));
        self.drive();
        count + self.ends.read(&mut self.both[1]).0
    }
}

enum Side {
    Moq(Box<Moq>),
    Port(Box<Port>),
    Steps(Box<Steps>),
}

struct Room {
    case: Case,
    /// Dropped before its runtime.
    side: Side,
    runtime: Runtime,
}

impl Room {
    fn group(&mut self) -> usize {
        match &mut self.side {
            Side::Moq(it) => self.runtime.block_on(it.group(self.case)),
            Side::Port(it) => self.runtime.block_on(it.group(self.case)),
            Side::Steps(it) => it.group(self.case),
        }
    }
}

/// Subscribed, with some groups behind it, so that ours evict already.
fn warm(case: Case) -> Room {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    let side = match case.by {
        By::Moq => Side::Moq(Box::new(runtime.block_on(Moq::new(case)))),
        By::Port => Side::Port(Box::new(Port::new(case))),
        By::Steps => Side::Steps(Box::new(Steps::new(case))),
    };
    let mut room = Room {
        case,
        side,
        runtime,
    };
    for _ in 0..200 {
        assert_eq!(room.group(), case.frames);
    }
    room
}

/// Writes a group at one end, and reads it at the other.
#[bench(args = cases(), setup = warm, items = |case| case.frames)]
fn delivery(room: &mut Room) -> usize {
    room.group()
}

fn main() {
    swole::main();
}
