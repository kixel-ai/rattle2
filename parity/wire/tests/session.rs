//! Has each half of `rattle/moq_session` talk with moq-net's own session over moq-net's in-memory transport.

#[path = "session/announce.rs"]
mod announce;
#[path = "session/control.rs"]
mod control;
#[path = "session/datagrams.rs"]
mod datagrams;
#[path = "../src/driver.rs"]
mod driver;
#[path = "session/follow.rs"]
mod follow;
#[path = "session/frames.rs"]
mod frames;
#[path = "session/ranges.rs"]
mod ranges;
#[path = "../../../generated/moq_session/tests/session_wire/mod.rs"]
#[expect(dead_code, reason = "the tests of generated/moq_session use the rest")]
mod session_wire;
#[path = "session/tracks.rs"]
mod tracks;

mod common;

mod port {
    pub use moq_session::{Endpoint, Event, Group, Reader, Step, Stream, Track};
    pub const VERSION: &str = "moq-lite-07";
    /// moq-net shows a reader that the other end said where a group ends.
    pub const SAYS_END: bool = true;

    /// `is_client` says that ours dials.
    pub fn endpoint(_is_client: bool) -> Endpoint {
        Endpoint::new(1 << 22, 4096, 1024)
    }
}

impl driver::Feeds for port::Endpoint {
    const TAKES: bool = true;

    fn set_datagram_max(&mut self, most: usize) {
        self.set_datagram_max(most);
    }

    fn recv_datagram(&mut self, bytes: &[u8]) {
        self.recv_datagram(bytes);
    }

    fn send_datagrams(&mut self, event: &port::Event, mut send: impl FnMut(bytes::Bytes)) -> bool {
        if !matches!(event, port::Event::Datagrams) {
            return false;
        }
        loop {
            match self.next_datagram() {
                moq_session::Sending::Ready { .. } => {
                    send(bytes::Bytes::copy_from_slice(self.datagram()));
                }
                moq_session::Sending::Busy => {}
                moq_session::Sending::Idle => return true,
            }
        }
    }
}

use common::*;
use driver::{Driver, Outcome};
use moq_net::track::{Range, Subscription};
use moq_net::{Error, StreamError, track};
use moq_session::{Identity, Info, Start};

fn named(text: &str) -> Identity {
    Identity::named(text).unwrap()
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
                .subscribe("a/b", None, "video", Start::Oldest, None, 0, sink)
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
            .subscribe("a/b", None, "video", Start::Oldest, None, 0, sink)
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
            .subscribe("a/b", None, "video", Start::Newest(None), None, 0, sink)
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
                .subscribe(broadcast, None, name, Start::Oldest, None, 0, sink)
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
            .subscribe("a/b", None, "video", Start::Oldest, None, 0, sink)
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
            .subscribe("a/b", None, "video", Start::At(4), None, 0, sink)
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
                    .publish("a/b", &named("i"), "video", Info::new(), track)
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
                .publish("a/b", &named("i"), "video", Info::new(), track)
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

/// Their subscriber has several ranges at once, which overlap, and other ones later.
#[test]
fn they_get_the_groups_of_each_range_once() {
    for (is_client, room) in [(false, 1 << 20), (true, 60)] {
        run(async {
            let (session, mut driver) = connect(None, is_client, room).await;
            let track = driver.endpoint.open_track().unwrap();
            let info = Info::new();
            assert!(
                driver
                    .endpoint
                    .publish("a/b", &named("i"), "video", info, track)
            );
            for key in 0..10 {
                write_ours(&mut driver.endpoint, track, key);
            }
            let part = |from, last: u64| Range::from(track::Start::Time(from)).with_end(last);
            let live = Subscription::default().ranges[0].clone().with_priority(3);
            let asked = [part(1, 2), part(2, 3), part(6, 7), live.clone()];
            let remote = session.consume_broadcast("a/b").unwrap();
            let subscribing = remote.track("video").unwrap();
            let subscribing = subscribing.subscribe(Subscription::default().with_ranges(asked));
            let mut theirs = during(&mut driver, subscribing).await.unwrap();
            let mut groups = Vec::new();
            for _ in 0..6 {
                groups.extend(during(&mut driver, read_theirs(&mut theirs)).await);
            }
            groups.sort();
            assert_eq!(groups, [1, 2, 3, 6, 7, 9]);
            let other = [part(3, 4), live];
            let other = Subscription::default().with_ranges(other);
            theirs.update(other).unwrap();
            assert_eq!(during(&mut driver, read_theirs(&mut theirs)).await, Some(4));
            write_ours(&mut driver.endpoint, track, 10);
            driver.endpoint.finish_track(track);
            let last = during(&mut driver, read_theirs(&mut theirs)).await;
            assert_eq!(last, Some(10));
            assert_eq!(during(&mut driver, read_theirs(&mut theirs)).await, None);
            assert_eq!(driver.closed, None);
        });
    }
}

/// A time is in the group that has it, or before the next one. A group without times ends right after its start.
#[test]
fn they_start_at_a_time() {
    for (time, groups) in [
        (5, vec![10, 20, 30]),
        (20, vec![20, 30]),
        (21, vec![30]),
        (29, vec![30]),
    ] {
        run(async {
            let (session, mut driver) = connect(None, false, 1 << 20).await;
            let track = driver.endpoint.open_track().unwrap();
            assert!(
                driver
                    .endpoint
                    .publish("a/b", &named("i"), "video", Info::new(), track)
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
