//! Has each half of `rattle/moq_session` talk with moq-net's own session over moq-net's in-memory transport.

#[path = "session/announce.rs"]
mod announce;
#[path = "session/control.rs"]
mod control;
#[path = "../src/driver.rs"]
mod driver;
#[path = "session/tracks.rs"]
mod tracks;

use driver::{Driver, Outcome};
use moq_net::frame::Frame;
use moq_net::session::Limits;
use moq_net::track::{Range, Subscription};
use moq_net::transport::memory;
use moq_net::{Client, Error, Server, Session, StreamError, Version, origin, track};
use moq_session::{Endpoint, Info, Reader, Start, Step, Track};
use std::future::poll_fn;
use std::task::Poll;
use std::time::Duration;

/// Long enough for any host. Nothing here waits for time to pass.
const TIMEOUT: Duration = Duration::from_secs(20);

fn run(test: impl Future<Output = ()>) {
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
fn origin() -> origin::Producer {
    let (producer, driver) = origin::Producer::new(origin::Config::default());
    tokio::spawn(moq_net::clock::run(driver));
    producer
}

/// What moq-net's end serves, and what it fills with what our end announces.
#[derive(Clone, Copy, Default)]
struct Theirs<'a> {
    publish: Option<&'a origin::Producer>,
    subscribe: Option<&'a origin::Producer>,
    /// It takes ours for another relay, and trades routes with it if both forward.
    is_relay: bool,
}

impl Theirs<'_> {
    fn subscriber(&self) -> Option<origin::Producer> {
        let link = if self.is_relay {
            origin::Link::Peer
        } else {
            origin::Link::Local
        };
        Some(self.subscribe?.clone().with_link(link))
    }
}

async fn connect(
    publish: Option<&origin::Producer>,
    is_client: bool,
    room: usize,
) -> (Session, Driver) {
    let theirs = Theirs {
        publish,
        ..Theirs::default()
    };
    link(theirs, is_client, room, Endpoint::new(1 << 22, 4096, 1024)).await
}

/// moq-net at one end, which dials or accepts, and ours at the other. A stream holds `room` bytes.
async fn link(
    theirs: Theirs<'_>,
    is_client: bool,
    room: usize,
    endpoint: Endpoint,
) -> (Session, Driver) {
    limited(theirs, is_client, room, endpoint, Limits::default()).await
}

/// The same with limits on what our end may have there.
async fn limited(
    theirs: Theirs<'_>,
    is_client: bool,
    room: usize,
    endpoint: Endpoint,
    limits: Limits,
) -> (Session, Driver) {
    let version: Version = "moq-lite-07".parse().unwrap();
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
async fn until<T>(driver: &mut Driver, mut done: impl FnMut(&mut Driver) -> Option<T>) -> T {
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
async fn during<T>(driver: &mut Driver, theirs: impl Future<Output = T>) -> T {
    let mut theirs = std::pin::pin!(theirs);
    poll_fn(|cx| {
        driver.poll(cx);
        theirs.as_mut().poll(cx)
    })
    .await
}

/// The frames of a group. One is longer than a slab, a pipe or the room of a stream, and one is empty.
fn frames(key: u64) -> Vec<Vec<u8>> {
    [3, 0, 1 + key as usize * 700, 20_000]
        .map(|len| (0..len).map(|it| (it as u64 * 7 + key) as u8).collect())
        .to_vec()
}

fn write_theirs(track: &track::Producer, key: u64) {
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

fn small(key: u64) -> Vec<Vec<u8>> {
    vec![key.to_le_bytes().to_vec()]
}

fn write_small(track: &track::Producer, key: u64) {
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
fn is_whole(key: u64) -> bool {
    key % 2 == 0
}

fn write_ours(endpoint: &mut Endpoint, track: Track, key: u64) {
    let group = endpoint.begin(track, key).unwrap();
    for frame in frames(key) {
        assert_eq!(endpoint.write(group, &frame, 0), Some(frame.len()));
    }
    assert!(endpoint.finish(group));
}

/// Reads our engine, and checks every frame.
struct Ours {
    reader: Reader,
    frames: Vec<Vec<u8>>,
    frame: Vec<u8>,
    /// The groups that ended.
    groups: Vec<u64>,
    /// The track has no more.
    is_over: bool,
    /// What each group has.
    wanted: fn(u64) -> Vec<Vec<u8>>,
}

impl Ours {
    fn new(endpoint: &mut Endpoint, track: Track) -> Ours {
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
    fn read(&mut self, endpoint: &mut Endpoint) -> &[u64] {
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

async fn read_theirs(track: &mut track::Subscriber) -> Option<u64> {
    let mut group = track.recv_group().await.unwrap()?;
    let mut read = Vec::new();
    while let Some(frame) = group.read_frame().await.unwrap() {
        read.push(frame.payload.to_vec());
    }
    assert!(read == frames(group.start), "group {}", group.start);
    assert!(group.end().is_some(), "group {} isn't whole", group.start);
    Some(group.start)
}

/// An origin of moq-net's with one track.
fn published() -> (origin::Producer, origin::Route, track::Producer) {
    let origin = origin();
    let route = origin.route("a/b", origin::RouteOptions::hidden()).unwrap();
    // By default it drops a group as soon as there is a newer one.
    let info = track::Info::default().with_max_age(None);
    let track = route.broadcast().create_track("video", info).unwrap();
    route.announce().unwrap();
    (origin, route, track)
}

#[test]
fn we_get_their_track() {
    for (is_client, room) in [(true, 1 << 20), (false, 1 << 20), (true, 100), (false, 100)] {
        run(async {
            let (origin, _route, track) = published();
            for key in 0..2 {
                write_theirs(&track, key);
            }
            let (_session, mut driver) = connect(Some(&origin), is_client, room).await;
            let sink = driver.endpoint.open_track().unwrap();
            let mut reader = Ours::new(&mut driver.endpoint, sink);
            driver
                .endpoint
                .subscribe("a/b", "video", Start::Oldest, None, 0, sink)
                .unwrap();
            until(&mut driver, |it| {
                (reader.read(&mut it.endpoint).len() == 2).then_some(())
            })
            .await;
            for key in 2..5 {
                write_theirs(&track, key);
            }
            let _finished = track.finish().unwrap();
            let outcome = until(&mut driver, |it| it.outcome).await;
            assert_eq!((outcome, driver.closed), (Outcome::Complete, None));
            assert_eq!(reader.read(&mut driver.endpoint), [0, 1, 2, 3, 4]);
            assert!(reader.is_over);
        });
    }
}

/// More groups at once than an endpoint accepts streams.
#[test]
fn we_get_their_backlog() {
    const GROUPS: u64 = 500;
    run(async {
        let (origin, _route, track) = published();
        for key in 0..GROUPS {
            write_small(&track, key);
        }
        let (_session, mut driver) = connect(Some(&origin), true, 1 << 20).await;
        let sink = driver.endpoint.open_track().unwrap();
        let mut reader = Ours::new(&mut driver.endpoint, sink);
        reader.wanted = small;
        driver
            .endpoint
            .subscribe("a/b", "video", Start::Oldest, None, 0, sink)
            .unwrap();
        let _finished = track.finish().unwrap();
        let outcome = until(&mut driver, |it| {
            reader.read(&mut it.endpoint);
            it.outcome
        })
        .await;
        assert_eq!((outcome, driver.closed), (Outcome::Complete, None));
        assert!(
            reader
                .read(&mut driver.endpoint)
                .iter()
                .copied()
                .eq(0..GROUPS)
        );
    });
}

#[test]
fn we_join_their_live_edge() {
    run(async {
        let (origin, _route, track) = published();
        for key in 0..3 {
            write_theirs(&track, key);
        }
        let (_session, mut driver) = connect(Some(&origin), true, 1 << 20).await;
        let sink = driver.endpoint.open_track().unwrap();
        let mut reader = Ours::new(&mut driver.endpoint, sink);
        driver
            .endpoint
            .subscribe("a/b", "video", Start::Newest(None), None, 0, sink)
            .unwrap();
        let first = until(&mut driver, |it| {
            reader.read(&mut it.endpoint).first().copied()
        })
        .await;
        assert_eq!(first, 2);
    });
}

#[test]
fn they_refuse_what_they_have_not() {
    run(async {
        let (origin, _route, _track) = published();
        let (_session, mut driver) = connect(Some(&origin), true, 1 << 20).await;
        // NOT_FOUND, and UNROUTABLE.
        for (broadcast, name, code) in [("a/b", "audio", 0x33), ("a/c", "video", 0x36)] {
            let sink = driver.endpoint.open_track().unwrap();
            driver
                .endpoint
                .subscribe(broadcast, name, Start::Oldest, None, 0, sink)
                .unwrap();
            let outcome = until(&mut driver, |it| it.outcome.take()).await;
            assert_eq!((outcome, driver.closed), (Outcome::Refused(code), None));
        }
    });
}

/// We ask for less than their track has, which goes on, and leave another.
#[test]
fn they_hear_an_update_and_an_unsubscribe() {
    run(async {
        let (origin, _route, track) = published();
        write_theirs(&track, 0);
        let (_session, mut driver) = connect(Some(&origin), true, 1 << 20).await;
        let sink = driver.endpoint.open_track().unwrap();
        let mut reader = Ours::new(&mut driver.endpoint, sink);
        let stream = driver
            .endpoint
            .subscribe("a/b", "video", Start::Oldest, None, 0, sink)
            .unwrap();
        until(&mut driver, |it| {
            (reader.read(&mut it.endpoint) == [0]).then_some(())
        })
        .await;
        assert!(driver.endpoint.update(stream, 3, Some(3)));
        for key in 1..5 {
            write_theirs(&track, key);
        }
        let outcome = until(&mut driver, |it| it.outcome.take()).await;
        assert_eq!((outcome, driver.closed), (Outcome::Complete, None));
        let groups = reader.read(&mut driver.endpoint);
        assert!(groups.starts_with(&[0, 1, 2]), "{groups:?}");

        let sink = driver.endpoint.open_track().unwrap();
        let mut reader = Ours::new(&mut driver.endpoint, sink);
        let stream = driver
            .endpoint
            .subscribe("a/b", "video", Start::At(4), None, 0, sink)
            .unwrap();
        until(&mut driver, |it| {
            (reader.read(&mut it.endpoint) == [4]).then_some(())
        })
        .await;
        driver.endpoint.unsubscribe(stream);
        let outcome = until(&mut driver, |it| it.outcome.take()).await;
        assert_eq!((outcome, driver.closed), (Outcome::Unsubscribed, None));
    });
}

#[test]
fn they_get_our_track() {
    for (is_client, room) in [(true, 1 << 20), (false, 1 << 20), (true, 100), (false, 100)] {
        run(async {
            let (session, mut driver) = connect(None, is_client, room).await;
            let track = driver.endpoint.open_track().unwrap();
            assert!(
                driver
                    .endpoint
                    .publish("a/b", "i", "video", Info::new(), track)
            );
            for key in 0..2 {
                write_ours(&mut driver.endpoint, track, key);
            }
            let remote = session.consume_broadcast("a/b").unwrap();
            let asked = Subscription::default().with_ranges([Range::ALL]);
            let subscribing = remote.track("video").unwrap();
            let mut theirs = during(&mut driver, subscribing.subscribe(asked))
                .await
                .unwrap();
            let mut groups = Vec::new();
            for _ in 0..2 {
                groups.extend(during(&mut driver, read_theirs(&mut theirs)).await);
            }
            for key in 2..5 {
                write_ours(&mut driver.endpoint, track, key);
            }
            driver.endpoint.finish_track(track);
            while let Some(key) = during(&mut driver, read_theirs(&mut theirs)).await {
                groups.push(key);
            }
            groups.sort();
            assert_eq!(groups, [0, 1, 2, 3, 4]);
            assert_eq!(driver.closed, None);
        });
    }
}

#[test]
fn they_join_our_live_edge_and_ask_for_less() {
    run(async {
        let (session, mut driver) = connect(None, false, 1 << 20).await;
        let track = driver.endpoint.open_track().unwrap();
        assert!(
            driver
                .endpoint
                .publish("a/b", "i", "video", Info::new(), track)
        );
        for key in 0..3 {
            write_ours(&mut driver.endpoint, track, key);
        }
        let remote = session.consume_broadcast("a/b").unwrap();
        let subscribing = remote.track("video").unwrap();
        let mut theirs = during(&mut driver, subscribing.subscribe(Subscription::default()))
            .await
            .unwrap();
        assert_eq!(during(&mut driver, read_theirs(&mut theirs)).await, Some(2));
        // Through group 4.
        let less = Subscription::default().with_ranges([Range::default().with_end(4)]);
        theirs.update(less).unwrap();
        for key in 3..5 {
            write_ours(&mut driver.endpoint, track, key);
            assert_eq!(
                during(&mut driver, read_theirs(&mut theirs)).await,
                Some(key)
            );
        }
        write_ours(&mut driver.endpoint, track, 5);
        assert_eq!(during(&mut driver, read_theirs(&mut theirs)).await, None);
        assert_eq!(driver.closed, None);
    });
}

/// A time is in the newest group that doesn't start after it, or before the oldest.
#[test]
fn they_start_at_a_time() {
    for (time, groups) in [
        (5, vec![10, 20, 30]),
        (20, vec![20, 30]),
        (29, vec![20, 30]),
    ] {
        run(async {
            let (session, mut driver) = connect(None, false, 1 << 20).await;
            let track = driver.endpoint.open_track().unwrap();
            assert!(
                driver
                    .endpoint
                    .publish("a/b", "i", "video", Info::new(), track)
            );
            for key in [10, 20, 30] {
                write_ours(&mut driver.endpoint, track, key);
            }
            // So that nobody waits for what could come between them.
            driver.endpoint.finish_track(track);
            let remote = session.consume_broadcast("a/b").unwrap();
            let asked = Subscription::default().with_ranges([track::Start::Time(time).into()]);
            let subscribing = remote.track("video").unwrap();
            let mut theirs = during(&mut driver, subscribing.subscribe(asked))
                .await
                .unwrap();
            let mut found = Vec::new();
            while let Some(key) = during(&mut driver, read_theirs(&mut theirs)).await {
                found.push(key);
            }
            found.sort();
            assert_eq!(found, groups, "{time}");
            assert_eq!(driver.closed, None);
        });
    }
}

#[test]
fn we_refuse_what_we_have_not() {
    run(async {
        let (session, mut driver) = connect(None, false, 1 << 20).await;
        let remote = session.consume_broadcast("a/b").unwrap();
        let subscribing = remote.track("video").unwrap();
        let error = during(&mut driver, subscribing.subscribe(Subscription::default()))
            .await
            .err()
            .unwrap();
        assert!(
            matches!(error, Error::Stream(StreamError::Unroutable)),
            "{error}"
        );
        assert_eq!(driver.closed, None);
    });
}
