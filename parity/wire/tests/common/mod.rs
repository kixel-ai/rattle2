//! What the tests of both sessions have in common: moq-net's session at one end of its in-memory transport, and ours at the
//! other. Each names the endpoint that it tests, and its protocol, in `port`.

use super::driver::Driver;
use super::port::{Endpoint, Reader, SAYS_END, Step, Track, VERSION, endpoint};
use moq_net::frame::Frame;
use moq_net::session::Limits;
use moq_net::transport::memory;
use moq_net::{Client, Server, Session, Version, origin, track};
use std::future::poll_fn;
use std::task::Poll;
use std::time::Duration;

/// Long enough for any host. Nothing here waits for time to pass.
pub const TIMEOUT: Duration = Duration::from_secs(20);

pub fn run(test: impl Future<Output = ()>) {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    runtime.block_on(async {
        tokio::time::timeout(TIMEOUT, test)
            .await
            .expect("somebody waits for nothing")
    });
}

/// A producer that a session serves, or fills.
pub fn origin() -> origin::Producer {
    let (producer, driver) = origin::Producer::new(origin::Config::default());
    tokio::spawn(moq_net::clock::run(driver));
    producer
}

/// What moq-net's end serves, and what it fills with what our end announces.
#[derive(Clone, Copy, Default)]
pub struct Theirs<'a> {
    pub publish: Option<&'a origin::Producer>,
    pub subscribe: Option<&'a origin::Producer>,
    /// It takes ours for another relay, and trades routes with it if both forward.
    pub is_relay: bool,
}

impl Theirs<'_> {
    pub fn subscriber(&self) -> Option<origin::Producer> {
        let link = if self.is_relay {
            origin::Link::Peer
        } else {
            origin::Link::Local
        };
        Some(self.subscribe?.clone().with_link(link))
    }
}

pub async fn connect(
    publish: Option<&origin::Producer>,
    is_client: bool,
    room: usize,
) -> (Session, Driver) {
    let theirs = Theirs {
        publish,
        ..Theirs::default()
    };
    link(theirs, is_client, room, endpoint(!is_client)).await
}

/// moq-net at one end, which dials or accepts, and ours at the other. A stream holds `room` bytes.
pub async fn link(
    theirs: Theirs<'_>,
    is_client: bool,
    room: usize,
    endpoint: Endpoint,
) -> (Session, Driver) {
    limited(theirs, is_client, room, endpoint, Limits::default()).await
}

/// The same with limits on what our end may have there.
pub async fn limited(
    theirs: Theirs<'_>,
    is_client: bool,
    room: usize,
    endpoint: Endpoint,
    limits: Limits,
) -> (Session, Driver) {
    let version: Version = VERSION.parse().unwrap();
    let mut config = memory::Config::default();
    config.protocol = Some(version.alpn().to_string());
    config.stream_buffer = room;
    let (transport, ours) = memory::pair(config);
    let mut driver = Driver::new(endpoint, ours);
    let now = kio::clock::now();
    let connecting = async {
        if is_client {
            let mut client = Client::new()
                .with_versions(version.into())
                .with_limits(limits);
            if let Some(it) = theirs.publish {
                client = client.with_publisher(it.consume());
            }
            if let Some(it) = theirs.subscriber() {
                client = client.with_subscriber(it);
            }
            client.connect(now, transport).await.unwrap()
        } else {
            let mut server = Server::new()
                .with_versions(version.into())
                .with_limits(limits);
            if let Some(it) = theirs.publish {
                server = server.with_publisher(it.consume());
            }
            if let Some(it) = theirs.subscriber() {
                server = server.with_subscriber(it);
            }
            server.accept(now, transport).await.unwrap()
        }
    };
    let mut connecting = std::pin::pin!(connecting);
    let (session, theirs) = poll_fn(|cx| {
        driver.poll(cx);
        connecting.as_mut().poll(cx)
    })
    .await;
    tokio::spawn(moq_net::clock::run(theirs));
    (session, driver)
}

/// Drives our end until `done` gives something.
pub async fn until<T>(driver: &mut Driver, mut done: impl FnMut(&mut Driver) -> Option<T>) -> T {
    poll_fn(|cx| {
        driver.poll(cx);
        match done(driver) {
            Some(it) => Poll::Ready(it),
            None => {
                // It may have asked for more.
                driver.poll(cx);
                Poll::Pending
            }
        }
    })
    .await
}

/// The same while moq-net's end does something.
pub async fn during<T>(driver: &mut Driver, theirs: impl Future<Output = T>) -> T {
    let mut theirs = std::pin::pin!(theirs);
    poll_fn(|cx| {
        driver.poll(cx);
        theirs.as_mut().poll(cx)
    })
    .await
}

/// The frames of a group. One is longer than a slab, a pipe or the room of a stream, and one is empty.
pub fn frames(key: u64) -> Vec<Vec<u8>> {
    [3, 0, 1 + key as usize * 700, 20_000]
        .map(|len| (0..len).map(|it| (it as u64 * 7 + key) as u8).collect())
        .to_vec()
}

pub fn write_theirs(track: &track::Producer, key: u64) {
    let time = moq_net::Timestamp::unscaled(key);
    let mut frames = frames(key).into_iter();
    let first = Frame::new(time, frames.next().unwrap());
    let mut group = track.append_group(first).unwrap();
    for frame in frames {
        group.write_frame(Frame::new(time, frame)).unwrap();
    }
    if is_whole(key) {
        group.finish_at(key + 1).unwrap();
    } else {
        group.finish().unwrap();
    }
}

pub fn small(key: u64) -> Vec<Vec<u8>> {
    vec![key.to_le_bytes().to_vec()]
}

pub fn write_small(track: &track::Producer, key: u64) {
    let time = moq_net::Timestamp::unscaled(key);
    let frame = Frame::new(time, small(key).remove(0));
    let group = track.append_group(frame).unwrap();
    if is_whole(key) {
        group.finish_at(key + 1).unwrap();
    } else {
        group.finish().unwrap();
    }
}

/// Whether moq-net says where the group ends. Most of its publishers don't.
pub fn is_whole(key: u64) -> bool {
    key % 2 == 0
}

pub fn write_ours(endpoint: &mut Endpoint, track: Track, key: u64) {
    let group = endpoint.begin(track, key).unwrap();
    for frame in frames(key) {
        assert_eq!(endpoint.write(group, &frame, 0), Some(frame.len()));
    }
    assert!(endpoint.finish(group));
}

/// Reads our engine, and checks every frame.
pub struct Ours {
    reader: Reader,
    frames: Vec<Vec<u8>>,
    frame: Vec<u8>,
    /// The groups that ended.
    groups: Vec<u64>,
    /// The track has no more.
    pub is_over: bool,
    /// What each group has.
    pub wanted: fn(u64) -> Vec<Vec<u8>>,
}

impl Ours {
    pub fn new(endpoint: &mut Endpoint, track: Track) -> Ours {
        Ours {
            reader: endpoint.open_reader(track, Some(0)).unwrap(),
            frames: Vec::new(),
            frame: Vec::new(),
            groups: Vec::new(),
            is_over: false,
            wanted: frames,
        }
    }

    /// Reads all that is there.
    pub fn read(&mut self, endpoint: &mut Endpoint) -> &[u64] {
        loop {
            let step = endpoint.poll(self.reader, 0);
            match step {
                Step::Wait => break,
                Step::End => {
                    self.is_over = true;
                    break;
                }
                Step::Group(_) => self.frames.clear(),
                Step::Chunk { left, .. } => {
                    self.frame
                        .extend_from_slice(endpoint.chunk(self.reader).unwrap());
                    if left == 0 {
                        self.frames.push(std::mem::take(&mut self.frame));
                    }
                }
                Step::Finished(key) | Step::Cut(key) => {
                    assert!(self.frames == (self.wanted)(key), "group {key}");
                    assert_eq!(step == Step::Finished(key), is_whole(key), "group {key}");
                    self.groups.push(key);
                }
                // The groups before its first.
                Step::Lost => {}
            }
        }
        &self.groups
    }
}

pub async fn read_theirs(track: &mut track::Subscriber) -> Option<u64> {
    let mut group = track.recv_group().await.unwrap()?;
    let mut read = Vec::new();
    while let Some(frame) = group.read_frame().await.unwrap() {
        read.push(frame.payload.to_vec());
    }
    assert!(read == frames(group.start), "group {}", group.start);
    if SAYS_END {
        assert!(group.end().is_some(), "group {} isn't whole", group.start);
    }
    Some(group.start)
}

/// An origin of moq-net's with one track.
pub fn published() -> (origin::Producer, origin::Route, track::Producer) {
    let origin = origin();
    let route = origin.route("a/b", origin::RouteOptions::hidden()).unwrap();
    // By default it drops a group as soon as there is a newer one.
    let info = track::Info::default().with_max_age(None);
    let track = route.broadcast().create_track("video", info).unwrap();
    route.announce().unwrap();
    (origin, route, track)
}
