//! Tracks of datagrams, in both directions. Time is tokio's, as in `control`, so none gets too old by accident.

use super::announce::{WAYS, both, endpoint, producer, route};
use super::control::run;
use super::driver::Outcome;
use super::tracks::{feed, found, serves};
use super::{Driver, connect, during, link, named, until};
use moq_net::datagram::{Consumer, Datagram, Info, Producer};
use moq_net::{Error, StreamError, Timescale, Timestamp};
use moq_session::{DatagramReader, DatagramsInfo, Event, Found, Stream, Written};

/// The type and an ID below 128, which are before the time and the payload.
const BEFORE: usize = 2;
const LIMIT: usize = 1200;

fn millis(time: u64) -> Timestamp {
    Timestamp::from_scale(time, 1000).unwrap()
}

/// Subscribes, and waits for the answer.
async fn subscribed(driver: &mut Driver, name: &str, priority: i8) -> (Stream, DatagramReader) {
    let end = &mut driver.endpoint;
    let sink = end.open_datagrams().unwrap();
    let reader = end.read_datagrams(sink).unwrap();
    let stream = end
        .subscribe_datagrams("a/b", None, name, priority, sink)
        .unwrap();
    until(driver, |it| {
        it.events
            .iter()
            .any(|it| matches!(it, Event::DatagramsInfo(it) if it.serial() == stream.serial()))
            .then_some(())
    })
    .await;
    (stream, reader)
}

/// The next datagram that we get, or `None` at the end.
async fn ours(driver: &mut Driver, reader: DatagramReader) -> Option<(u64, Vec<u8>)> {
    until(driver, |it| match it.endpoint.poll_datagram(reader, 0) {
        Found::Wait => None,
        Found::End => Some(None),
        Found::Failed => panic!("the track failed"),
        Found::Datagram { time, .. } => {
            let bytes = it.endpoint.datagram_bytes(reader).unwrap().to_vec();
            Some(Some((time, bytes)))
        }
    })
    .await
}

async fn theirs(driver: &mut Driver, consumer: &mut Consumer) -> Option<(Timestamp, Vec<u8>)> {
    let next = during(driver, consumer.recv()).await.unwrap();
    next.map(|it| (it.timestamp, it.payload.to_vec()))
}

fn write(producer: &mut Producer, time: u64, payload: Vec<u8>) {
    let datagram = Datagram::new(millis(time), payload);
    producer.write(datagram).unwrap();
}

/// Lets both ends come to rest.
async fn rest(driver: &mut Driver) {
    let wait = tokio::time::sleep(std::time::Duration::from_millis(1));
    during(driver, wait).await;
}

#[test]
fn we_get_their_datagrams() {
    for (is_client, room, forwards) in WAYS {
        run(async {
            let origin = producer(forwards);
            let route = route(&origin, "a/b", "one", 1);
            let info = Info::default()
                .with_timescale(Timescale::MILLI)
                .with_priority(-2);
            let mut feed = route.broadcast().create_datagrams("v", info).unwrap();
            write(&mut feed, 1, b"early".to_vec());
            let theirs = serves(&origin, forwards);
            let (_session, mut driver) = link(theirs, is_client, room, endpoint(7, forwards)).await;
            let (stream, reader) = subscribed(&mut driver, "v", 3).await;
            let said = DatagramsInfo {
                priority: -2,
                timescale: Some(1000),
            };
            assert!(driver.endpoint.datagrams_info(stream) == Some(said));
            assert_eq!(feed.priority(), Some(3));
            // Those around the limit, with a time of 8 bytes.
            let time = 1 << 50;
            let before = BEFORE + 8;
            for size in [LIMIT - 1, LIMIT, LIMIT + 1, 5000] {
                write(
                    &mut feed,
                    time + size as u64,
                    vec![size as u8; size - before],
                );
            }
            write(&mut feed, 3, Vec::new());
            for size in [LIMIT - 1, LIMIT] {
                let wanted = (time + size as u64, vec![size as u8; size - before]);
                assert_eq!(ours(&mut driver, reader).await, Some(wanted));
            }
            assert_eq!(ours(&mut driver, reader).await, Some((3, vec![])));
            for priority in [-128, 127, 5] {
                assert!(driver.endpoint.update_datagrams(stream, priority));
                rest(&mut driver).await;
                assert_eq!(feed.priority(), Some(priority));
            }
            write(&mut feed, 9, b"last".to_vec());
            feed.finish();
            assert_eq!(ours(&mut driver, reader).await, Some((9, b"last".to_vec())));
            assert_eq!(ours(&mut driver, reader).await, None);
            let outcome = until(&mut driver, |it| it.outcome).await;
            assert_eq!((outcome, driver.closed), (Outcome::Complete, None));
            rest(&mut driver).await;
            assert_eq!(driver.closed, None);
        });
    }
}

#[test]
fn they_get_our_datagrams() {
    for (is_client, room, forwards) in WAYS {
        run(async {
            let origin = producer(forwards);
            let mut endpoint = endpoint(7, forwards);
            let one = named("one");
            let track = feed(&mut endpoint, "a/b", &one, "v", -2, Some(1000));
            assert!(endpoint.announce("a/b", &one, 1));
            let serving = serves(&origin, forwards);
            let (_session, mut driver) = link(serving, is_client, room, endpoint).await;
            let remote = found(&mut driver, &origin, "a/b").await;
            let mut consumer = remote.datagrams("v").unwrap();
            let info = during(&mut driver, consumer.info()).await.unwrap();
            assert_eq!(
                (info.priority, info.timescale),
                (-2, Some(Timescale::MILLI))
            );
            let time = 1 << 50;
            let before = BEFORE + 8;
            for size in [LIMIT - 1, LIMIT, LIMIT + 1, 5000] {
                let payload = vec![size as u8; size - before];
                let end = &mut driver.endpoint;
                assert!(end.write_datagram(track, time + size as u64, &payload) == Written::Held);
            }
            assert!(driver.endpoint.write_datagram(track, 3, b"") == Written::Held);
            for size in [LIMIT - 1, LIMIT] {
                let wanted = (millis(time + size as u64), vec![size as u8; size - before]);
                assert_eq!(theirs(&mut driver, &mut consumer).await, Some(wanted));
            }
            assert_eq!(
                theirs(&mut driver, &mut consumer).await,
                Some((millis(3), vec![]))
            );
            // It says that it cares more, and nothing breaks.
            for priority in [-128, 127, 5] {
                consumer.set_priority(priority);
                rest(&mut driver).await;
            }
            assert!(driver.endpoint.write_datagram(track, 9, b"last") == Written::Held);
            driver.endpoint.finish_datagrams(track);
            let last = theirs(&mut driver, &mut consumer).await;
            assert_eq!(last, Some((millis(9), b"last".to_vec())));
            assert_eq!(theirs(&mut driver, &mut consumer).await, None);
            rest(&mut driver).await;
            assert_eq!(driver.closed, None);
        });
    }
}

/// Either side leaves, or its track fails.
#[test]
fn both_can_end_early() {
    run(async {
        let origin = producer(false);
        let route = route(&origin, "a/b", "one", 1);
        let feed = route.broadcast().create_datagrams("v", Info::default());
        let mut feed = feed.unwrap();
        let (_session, mut driver) = connect(Some(&origin), true, 1 << 20).await;
        let (stream, reader) = subscribed(&mut driver, "v", 3).await;
        driver.endpoint.unsubscribe(stream);
        rest(&mut driver).await;
        assert_eq!(driver.outcome, Some(Outcome::Unsubscribed));
        assert_eq!(ours(&mut driver, reader).await, None);
        assert_eq!(feed.priority(), None);
        // Again, and now theirs fails.
        driver.outcome = None;
        let (_, reader) = subscribed(&mut driver, "v", 4).await;
        let key = Datagram::new(Timestamp::unscaled(u64::MAX >> 2), b"x".to_vec());
        feed.write(key).unwrap();
        let wanted = Some((u64::MAX >> 2, b"x".to_vec()));
        assert_eq!(ours(&mut driver, reader).await, wanted);
        drop(feed);
        let outcome = until(&mut driver, |it| it.outcome).await;
        assert!(matches!(outcome, Outcome::Refused(_)), "{outcome:?}");
        assert_eq!(ours(&mut driver, reader).await, None);
        assert_eq!(driver.closed, None);
    });
    run(async {
        let origin = producer(false);
        let mut endpoint = endpoint(7, false);
        let one = named("one");
        let track = feed(&mut endpoint, "a/b", &one, "v", 0, Some(1000));
        assert!(endpoint.announce("a/b", &one, 1));
        let (_session, mut driver) = link(serves(&origin, false), true, 1 << 20, endpoint).await;
        let remote = found(&mut driver, &origin, "a/b").await;
        let consumer = remote.datagrams("v").unwrap();
        during(&mut driver, consumer.info()).await.unwrap();
        assert!(driver.endpoint.write_datagram(track, 1, b"x") == Written::Held);
        drop(consumer);
        // It may linger before it leaves.
        let wait = tokio::time::sleep(std::time::Duration::from_secs(60));
        during(&mut driver, wait).await;
        assert!(driver.endpoint.write_datagram(track, 2, b"x") == Written::Unread);
        let mut consumer = remote.datagrams("v").unwrap();
        during(&mut driver, consumer.info()).await.unwrap();
        driver.endpoint.abort_datagrams(track);
        assert!(during(&mut driver, consumer.recv()).await.is_err());
        assert_eq!(driver.closed, None);
    });
}

#[test]
fn both_refuse_a_track_that_is_not_there() {
    run(async {
        let origin = producer(false);
        let mut endpoint = endpoint(7, false);
        assert!(endpoint.announce("a/b", &named("one"), 1));
        let (_session, mut driver) = link(serves(&origin, false), true, 1 << 20, endpoint).await;
        let remote = found(&mut driver, &origin, "a/b").await;
        let consumer = remote.datagrams("v").unwrap();
        let error = during(&mut driver, consumer.info()).await.unwrap_err();
        assert!(
            matches!(error, Error::Stream(StreamError::NotFound)),
            "{error}"
        );
        let sink = driver.endpoint.open_datagrams().unwrap();
        for path in ["a/b", "a/c"] {
            driver.outcome = None;
            let asked = (driver.endpoint).subscribe_datagrams(path, None, "v", 0, sink);
            assert!(asked.is_some());
            let outcome = until(&mut driver, |it| it.outcome).await;
            assert!(
                matches!(outcome, Outcome::Refused(_)),
                "{path}: {outcome:?}"
            );
        }
        assert_eq!(driver.closed, None);
    });
}

/// Their relay passes on our datagrams to another one of ours. Its own subscriptions have whatever IDs it likes.
#[test]
fn their_relay_carries_our_datagrams_to_us() {
    for forwards in [false, true] {
        run(async {
            let relay = producer(true);
            let theirs = || serves(&relay, forwards);
            let (_first, mut publisher) =
                link(theirs(), false, 1 << 20, endpoint(7, forwards)).await;
            let (_second, mut reader) = link(theirs(), false, 1 << 20, endpoint(8, forwards)).await;
            let one = named("one");
            assert!(reader.endpoint.want("a"));
            assert!(publisher.endpoint.announce("a/b", &one, 1));
            let track = feed(&mut publisher.endpoint, "a/b", &one, "v", 0, Some(1000));
            both(&mut publisher, &mut reader, |it| {
                it.endpoint.announced().is_some()
            })
            .await;
            let sink = reader.endpoint.open_datagrams().unwrap();
            let input = reader.endpoint.read_datagrams(sink).unwrap();
            let asked = (reader.endpoint).subscribe_datagrams("a/b", None, "v", 0, sink);
            let stream = asked.unwrap();
            both(&mut publisher, &mut reader, |it| {
                it.endpoint.datagrams_info(stream).is_some()
            })
            .await;
            for time in 0..100 {
                let payload = vec![time as u8; 10 * time as usize];
                assert!(publisher.endpoint.write_datagram(track, time, &payload) == Written::Held);
                let mut got = Vec::new();
                both(&mut publisher, &mut reader, |it| {
                    match it.endpoint.poll_datagram(input, 0) {
                        Found::Datagram { time, .. } => {
                            got.push((time, it.endpoint.datagram_bytes(input).unwrap().to_vec()));
                            true
                        }
                        _ => false,
                    }
                })
                .await;
                assert_eq!(got, [(time, payload)]);
            }
            assert_eq!((publisher.closed, reader.closed), (None, None));
        });
    }
}
