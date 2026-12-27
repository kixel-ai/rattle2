//! Two endpoints over lanes that a test can block, or one with a peer that says what the test wants. What each contract
//! leaves open, and once was wrong.

mod common;

use common::*;
use moq_ietf_session::{Endpoint, Event, Limits, Start, Stream, Track};

/// Whether to take few inputs, as Miri does and a build without optimizations. `snek test` sets the variable.
const IS_SMOKE: bool = cfg!(miri) || option_env!("SNEK_SMOKE").is_some();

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
        // Only a client says a path or an authority.
        (&[&[0xaf, 0, 4, 1, 2, b'/', b'a']], false, Some("0x8")),
        (&[&[0xaf, 0, 3, 5, 1, b'a']], false, Some("0x19")),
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

#[test]
fn a_goaway_is_visible_and_stops_new_requests() {
    let (mut it, asked) = Alone::subscriber();
    let uri = b"https://b/x";
    let mut goaway = vec![0xaf, 0, 0, 0x10, (uri.len() + 3) as u8, uri.len() as u8];
    goaway.extend_from_slice(uri);
    goaway.extend_from_slice(&[0x81, 0xf4]);
    let setup = it.open(false, &goaway).0;
    it.tell(setup, &[0x10, 2, 0, 0]);
    assert_eq!(it.end.goaway(), Some(("https://b/x", 500)));
    assert_eq!(it.log.iter().filter(|it| *it == "goaway").count(), 1);
    let sink = it.end.open_track().unwrap();
    assert!(
        it.end
            .subscribe("a", "v", Start::Oldest, None, 0, sink)
            .is_none()
    );
    // An answer on another stream can follow GOAWAY.
    it.tell(asked, &accepts(7));
    it.tell(asked, &done(0));
    assert!(it.has("complete 1"), "{:?}", it.log);
    assert_eq!(it.closed(), None);

    let mut server = Alone::new(endpoint(false));
    server.open(false, &goaway);
    assert_eq!(
        server.closed(),
        Some("0x3"),
        "clients cannot redirect: {:?}",
        server.log
    );
}

#[test]
fn a_request_goaway_does_not_drain_the_session() {
    let goaway = [0x10, 2, 0, 0];
    let (mut subscriber, asked) = Alone::subscriber();
    subscriber.tell(asked, &accepts(7));
    subscriber.tell(asked, &goaway);
    subscriber.tell(asked, &done(0));
    assert!(subscriber.has("complete 1"));

    let mut publisher = Alone::publisher(1);
    let stream = publisher.open(true, &asks(0, &[0])).0;
    publisher.tell(stream, &goaway);
    publisher.tell(stream, &changes(2, &[1, 0x11, 1]));
    assert!(publisher.said[&stream.serial()].ends_with(&[7, 1, 0]));
    for it in [&subscriber, &publisher] {
        assert_eq!(it.end.goaway(), None);
        assert!(!it.has("goaway"));
        assert_eq!(it.closed(), None);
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

/// Peer request IDs belong to streams, so a reordered pair is valid while a live duplicate is not.
#[test]
fn peer_request_ids_are_stream_owned() {
    let mut it = Alone::publisher(0);
    let first = it.open(true, &asks(4, &[0])).0;
    let second = it.open(true, &asks(0, &[0])).0;
    it.tell(second, &changes(2, &[0]));
    assert_eq!(it.closed(), None, "out-of-order IDs are admitted");
    assert!(it.said.contains_key(&first.serial()));
    assert!(it.said[&second.serial()].ends_with(&[7, 1, 0]));
    it.tell(second, &changes(4, &[0]));
    assert_eq!(it.closed(), Some("0x4"), "another stream owns 4");

    let mut duplicate = Alone::publisher(0);
    duplicate.open(true, &asks(0, &[0]));
    duplicate.open(true, &asks(0, &[0]));
    assert_eq!(
        duplicate.closed(),
        Some("0x4"),
        "a live ID cannot be rebound"
    );
}

/// REQUEST_UPDATE must use a fresh, higher ID with the peer's parity.
#[test]
fn peer_request_updates_require_fresh_ids() {
    for invalid in [2, 4, 5] {
        let mut it = Alone::publisher(1);
        let stream = it.open(true, &asks(0, &[0])).0;
        it.tell(stream, &changes(4, &[1, 0x11, 1]));
        assert_eq!(it.closed(), None);
        it.tell(stream, &changes(invalid, &[1, 0x11, 0]));
        assert_eq!(it.closed(), Some("0x4"), "request {invalid}");
    }
}

#[test]
fn retiring_a_peer_stream_releases_its_request_slot() {
    let limits = Limits {
        streams: 12,
        groups: 1,
    };
    let mut it = Alone::new(Endpoint::with_limits(1 << 16, 64, 256, false, limits));
    assert!(it.end.publish("a", "v", it.track));
    // Three of the twelve streams are for peer requests. Retire one while the other two keep their IDs.
    let [first, _, _] = [0, 2, 4].map(|request| it.open(true, &asks(request, &[0])).0);
    assert!(it.end.accept(true).is_none());
    // FIN ends updates only. The publisher can keep serving until its half is stopped as well.
    it.end.fin(first);
    it.turn();
    assert!(it.end.accept(true).is_none());
    it.end.stopped(first, 1);
    it.turn();
    let next = it.open(true, &asks(6, &[0])).0;
    assert_eq!(it.closed(), None);
    assert_eq!(it.said[&next.serial()][0], 4, "SUBSCRIBE_OK");
    assert!(it.end.accept(true).is_none());
}

/// A track may leave out any number of groups, and a subscriber may pause as often as it likes.
#[test]
fn gaps_end_no_subscription() {
    // More than a subscription tells apart, but for a smoke test.
    let count = if IS_SMOKE { 5 } else { 100 };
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
    let cases: [Asked; 8] = [
        // The number of a request is one of the peer's: even, as it opened the connection.
        (&asks(1, &[0]), Err("0x4")),
        // A nine-byte varint can carry 2^62, which has the right parity but is just out of range.
        (
            &[
                3, 15, 0xff, 0x40, 0, 0, 0, 0, 0, 0, 0, 1, 1, b'a', 1, b'v', 0,
            ],
            Err("0x4"),
        ),
        (&changes(2, &[0]), Err("0x3")),
        // An object filter, which would let through what it excludes.
        (&asks(0, &[1, 0x25, 1, 0]), Ok(refused(0x36))),
        // FETCH and TRACK_STATUS.
        (&[0x16], Ok(refused(3))),
        (&[0xd], Ok(refused(3))),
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

/// Gives this many updates to a stream whose answers nobody writes. How many it took before it reset the stream.
fn unread(it: &mut Alone, asked: Stream, first: u8, count: u8) -> u8 {
    for at in 0..count {
        it.end.recv(asked, &changes(first + 2 * at, &[0]));
        loop {
            match it.end.next() {
                Event::Idle => break,
                Event::Reset(stream, _) if stream.serial() == asked.serial() => return at,
                event => assert!(!matches!(event, Event::Close(_)), "{at}"),
            }
        }
    }
    count
}

/// We say that a peer may have 16 updates under way on a stream. One more ends that request, as the peer reads none of the
/// answers or doesn't wait for them, and nothing grows. All else goes on.
#[test]
fn an_unread_answer_ends_a_subscription() {
    let mut it = Alone::publisher(0);
    let (other, _) = it.open(true, &asks(100, &[0]));
    let (asked, _) = it.open(true, &asks(0, &[0]));
    assert_eq!(unread(&mut it, asked, 2, 20), 16);
    assert!(it.end.held() <= 1024, "{}", it.end.held());
    it.turn();
    assert_eq!(it.closed(), None);
    it.tell(other, &changes(102, &[0]));
    assert!(it.said[&other.serial()].ends_with(&[7, 1, 0]));
}

/// An update is under way until all of its answer went out, so each answer makes room for one more, and a part of one doesn't.
#[test]
fn a_read_answer_makes_room_for_an_update() {
    for (written, room) in [(0, 0), (2, 0), (3, 1), (5, 1), (9, 3), (48, 16)] {
        let mut it = Alone::publisher(0);
        let (asked, _) = it.open(true, &asks(0, &[0]));
        assert_eq!(unread(&mut it, asked, 2, 16), 16);
        assert_eq!(it.end.bytes(asked).len(), 48);
        it.end.wrote(asked, written);
        assert_eq!(unread(&mut it, asked, 34, 20), room, "{written}");
    }
}

/// Our own updates wait for each other, so any limit of the peer's holds, and none too.
#[test]
fn one_update_is_under_way() {
    let setups: [&[u8]; 3] = [&[0xaf, 0, 2, 8, 1], &[0xaf, 0, 2, 8, 0], &SETUP];
    for setup in setups {
        let (mut it, asked) = Alone::subscriber();
        it.open(false, setup);
        it.tell(asked, &accepts(7));
        let subscribed = it.said[&ASKED].len();
        let updates = |it: &Alone| it.said[&ASKED][subscribed..].to_vec();
        for priority in 1..5 {
            assert!(it.end.update(asked, priority, None));
            it.turn();
        }
        let first = updates(&it);
        assert_eq!(first.len(), 2 + usize::from(first[1]), "{first:?}");
        it.tell(asked, &[7, 1, 0]);
        // Only the last wish is left.
        let both = updates(&it);
        assert_eq!(both.len(), 2 * first.len(), "{both:?}");
        it.tell(asked, &[7, 1, 0]);
        assert_eq!(updates(&it), both);
        assert_eq!(it.closed(), None);
    }
}

/// SETUP and requests are on different streams, and any may overtake the others. So a request waits for SETUP, and is answered
/// then, also if it came in parts or its stream ended before.
#[test]
fn a_request_may_overtake_setup() {
    let ask = asks(0, &[0]);
    for (before, is_ended, ends_late) in (0..=ask.len())
        .flat_map(|it| [(it, false, false), (it, false, true)])
        .chain([(ask.len(), true, false)])
    {
        let mut it = Alone::publisher(1);
        let (first, taken) = it.open_early(true, &ask[..before]);
        let (second, _) = it.open_early(true, &asks(2, &[0]));
        if is_ended {
            it.end.fin(first);
            it.turn();
        }
        assert_eq!(taken, before);
        assert!(it.said.len() == 1 && it.log.len() == 1, "{:?}", it.log);
        assert!(it.end.held() > 0 && !it.end.is_quiet());
        let setup = it.end.accept(false).unwrap();
        assert_eq!(it.end.recv(setup, &SETUP), SETUP.len());
        if ends_late {
            // Nothing was done since SETUP.
            it.end.recv(first, &ask[before..]);
            it.end.fin(first);
        }
        it.turn();
        if !is_ended && !ends_late {
            it.tell(first, &ask[before..]);
        }
        for stream in [first, second] {
            let said = it.said.get(&stream.serial());
            assert!(said.is_some_and(|it| it[0] == 4), "{before}: {:?}", it.log);
        }
        assert_eq!(sent(&it), [0, 0]);
        assert_eq!(it.closed(), None);
    }
}

/// What doesn't fit waits with the transport, and isn't offered again before SETUP came.
#[test]
fn a_request_that_waits_holds_little() {
    let mut it = Alone::publisher(0);
    // Requests may be followed by any number of GOAWAYs, which are skipped.
    let bytes = [
        &asks(0, &[0])[..],
        &[0x10, 2, 0, 0].repeat(20_000),
        &changes(2, &[0]),
    ]
    .concat();
    let (asked, taken) = it.open_early(true, &bytes);
    assert!(taken < bytes.len() && it.end.held() <= taken);
    assert_eq!(it.end.recv(asked, &bytes[taken..]), 0);
    it.turn();
    let read = format!("read {}", asked.serial());
    assert!(!it.has(&read), "{:?}", it.log);
    it.open(false, &SETUP);
    assert!(it.has(&read), "{:?}", it.log);
    it.tell(asked, &bytes[taken..]);
    assert!(it.said[&asked.serial()].ends_with(&[7, 1, 0]));
    assert_eq!(it.closed(), None);
}

/// A request that waits is checked once SETUP came, and one that ended before it was whole is given up.
#[test]
fn a_request_that_waits_is_checked() {
    for (bytes, is_ended, code) in [
        (&asks(1, &[0])[..], false, Some("0x4")),
        (&[9][..], false, Some("0x3")),
        (&asks(0, &[0])[..5], true, None),
        (&[][..], true, None),
    ] {
        let mut it = Alone::publisher(0);
        let (stream, _) = it.open_early(true, bytes);
        if is_ended {
            it.end.fin(stream);
            it.turn();
        }
        assert_eq!(it.closed(), None);
        it.open(false, &SETUP);
        assert_eq!(it.closed(), code, "{bytes:?}");
        if is_ended {
            let reset = format!("reset {} ", stream.serial());
            assert!(
                it.log.iter().any(|it| it.starts_with(&reset)),
                "{:?}",
                it.log
            );
            assert!(it.end.is_quiet());
        }
    }
}

/// Only requests that go on have a number. The stream of one that was refused may stay open, as the peer ends its half.
#[test]
fn a_refused_request_frees_its_number() {
    // An unknown track, and a filter that we can't apply.
    let unknown = vec![3, 7, 0, 1, 1, b'a', 1, b'x', 0];
    for refused in [unknown, asks(0, &[1, 0x25, 1, 0])] {
        let mut it = Alone::publisher(0);
        let (first, _) = it.open(true, &refused);
        assert_eq!(it.said[&first.serial()][0], 5, "REQUEST_ERROR");
        let (again, _) = it.open(true, &asks(0, &[0]));
        assert_eq!(it.closed(), None, "{:?}", it.log);
        assert_eq!(it.said[&again.serial()][0], 4, "SUBSCRIBE_OK");
    }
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
