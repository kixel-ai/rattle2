//! Has each half of `rattle/moq_ietf_session` talk with moq-net's own session over moq-net's in-memory transport, in the newest
//! draft of moq-transport that it knows.

mod common;
#[path = "../src/driver.rs"]
mod driver;

mod port {
    pub use moq_ietf_session::{Endpoint, Event, Limits, Reader, Step, Stream, Track};
    pub const VERSION: &str = "moq-transport-23";
    /// It shows that only for tracks with timestamps, which ours lack.
    pub const SAYS_END: bool = false;

    /// `is_client` says that ours dials.
    pub fn endpoint(is_client: bool) -> Endpoint {
        Endpoint::new(1 << 22, 4096, 1024, is_client)
    }
}

use common::*;
use driver::Outcome;
use moq_ietf_session::Start;
use moq_net::track::{Range, Subscription};
use moq_net::{Error, StreamError};
use port::{Endpoint, Event, Limits};

impl driver::Feeds for port::Endpoint {}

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
            .subscribe("a/b", "video", Start::Newest, None, 0, sink)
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
        // Both are DOES_NOT_EXIST.
        for (broadcast, name) in [("a/b", "audio"), ("a/c", "video")] {
            let sink = driver.endpoint.open_track().unwrap();
            driver
                .endpoint
                .subscribe(broadcast, name, Start::Oldest, None, 0, sink)
                .unwrap();
            let outcome = until(&mut driver, |it| it.outcome.take()).await;
            assert_eq!((outcome, driver.closed), (Outcome::Refused(0x10), None));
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
fn goaway_is_visible_over_the_wire() {
    run(async {
        let (session, mut driver) = connect(None, false, 256).await;
        session
            .goaway(
                moq_net::goaway::Goaway::redirect("https://next.example/x")
                    .with_timeout(Some(std::time::Duration::from_millis(500))),
            )
            .unwrap();
        let event = until(&mut driver, |it| it.events.pop_front()).await;
        assert!(matches!(event, Event::GoAway));
        assert_eq!(
            driver.endpoint.goaway(),
            Some(("https://next.example/x", 500))
        );
        let track = driver.endpoint.open_track().unwrap();
        assert!(
            driver
                .endpoint
                .subscribe("a/b", "video", Start::Oldest, None, 0, track)
                .is_none()
        );
    });
}

#[test]
fn bounded_stream_and_request_ids_interoperate_both_ways() {
    for is_client in [true, false] {
        run(async {
            let (origin, _route, track) = published();
            write_small(&track, 0);
            let endpoint = Endpoint::with_limits(
                1 << 16,
                256,
                16,
                is_client,
                Limits {
                    streams: 12,
                    groups: 1,
                },
            );
            let theirs = common::Theirs {
                publish: Some(&origin),
                ..common::Theirs::default()
            };
            let (_session, mut driver) = link(theirs, is_client, 256, endpoint).await;
            let sink = driver.endpoint.open_track().unwrap();
            let stream = driver
                .endpoint
                .subscribe("a/b", "video", Start::Oldest, None, 0, sink)
                .unwrap();
            assert!(driver.endpoint.update(stream, 1, Some(1)));
            assert!(driver.endpoint.update(stream, 2, Some(2)));
            assert!(driver.endpoint.update(stream, 3, Some(3)));
            driver.run();
            assert_eq!(driver.closed, None);
        });
    }
}

#[test]
fn they_get_our_track() {
    for (is_client, room) in [(true, 1 << 20), (false, 1 << 20), (true, 100), (false, 100)] {
        run(async {
            let (session, mut driver) = connect(None, is_client, room).await;
            let track = driver.endpoint.open_track().unwrap();
            assert!(driver.endpoint.publish("a/b", "video", track));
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

/// moq-net asks for the newest group with a fill, which we don't serve, so it gets the next one. And it doesn't wait for the
/// other.
#[test]
fn they_join_our_live_edge_and_ask_for_less() {
    run(async {
        let (session, mut driver) = connect(None, false, 1 << 20).await;
        let track = driver.endpoint.open_track().unwrap();
        assert!(driver.endpoint.publish("a/b", "video", track));
        for key in 0..3 {
            write_ours(&mut driver.endpoint, track, key);
        }
        let remote = session.consume_broadcast("a/b").unwrap();
        let subscribing = remote.track("video").unwrap();
        let mut theirs = during(&mut driver, subscribing.subscribe(Subscription::default()))
            .await
            .unwrap();
        // Through group 5.
        let less = Subscription::default().with_ranges([Range::default().with_end(5)]);
        theirs.update(less).unwrap();
        for key in 3..6 {
            write_ours(&mut driver.endpoint, track, key);
            assert_eq!(
                during(&mut driver, read_theirs(&mut theirs)).await,
                Some(key)
            );
        }
        write_ours(&mut driver.endpoint, track, 6);
        assert_eq!(during(&mut driver, read_theirs(&mut theirs)).await, None);
        assert_eq!(driver.closed, None);
    });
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
            matches!(error, Error::Stream(StreamError::NotFound)),
            "{error}"
        );
        assert_eq!(driver.closed, None);
    });
}

/// Whoever leaves, both ends forget the streams of the subscription, and of what moq-net asks by itself.
#[test]
fn they_leave() {
    run(async {
        let (session, mut driver) = connect(None, false, 1 << 20).await;
        let track = driver.endpoint.open_track().unwrap();
        assert!(driver.endpoint.publish("a/b", "video", track));
        write_ours(&mut driver.endpoint, track, 0);
        let remote = session.consume_broadcast("a/b").unwrap();
        let asked = Subscription::default().with_ranges([Range::ALL]);
        let subscribing = remote.track("video").unwrap();
        let mut theirs = during(&mut driver, subscribing.subscribe(asked))
            .await
            .unwrap();
        assert_eq!(during(&mut driver, read_theirs(&mut theirs)).await, Some(0));
        assert!(!driver.endpoint.is_quiet());
        drop((theirs, remote));
        until(&mut driver, |it| it.endpoint.is_quiet().then_some(())).await;
        assert_eq!(driver.closed, None);
    });
}

/// Their track fails, which ends our subscription with a reason.
#[test]
fn they_give_up_their_track() {
    run(async {
        let (origin, _route, track) = published();
        write_theirs(&track, 0);
        let (_session, mut driver) = connect(Some(&origin), true, 1 << 20).await;
        let sink = driver.endpoint.open_track().unwrap();
        let mut reader = Ours::new(&mut driver.endpoint, sink);
        driver
            .endpoint
            .subscribe("a/b", "video", Start::Oldest, None, 0, sink)
            .unwrap();
        until(&mut driver, |it| {
            (reader.read(&mut it.endpoint) == [0]).then_some(())
        })
        .await;
        drop(track);
        let outcome = until(&mut driver, |it| it.outcome).await;
        assert!(matches!(outcome, Outcome::Refused(_)), "{outcome:?}");
        assert_eq!(driver.closed, None);
        until(&mut driver, |it| it.endpoint.is_quiet().then_some(())).await;
    });
}
