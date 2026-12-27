//! Namespaces and offered tracks, between two endpoints and with a peer that says what the test wants.

mod common;

use common::*;
use moq_ietf_session::{Endpoint, Event, Limits, Start, Stream};

/// How a session says that the peer said something where it may not.
const UNEXPECTED: &str = "0x303";

const NOT_SUPPORTED: u8 = 0x3;
const EXCESSIVE_LOAD: u8 = 0x9;
const DOES_NOT_EXIST: u8 = 0x10;
const UNINTERESTED: u8 = 0x20;
const UNSUPPORTED_EXTENSION: u8 = 0x33;
const INVALID_FILTER: u8 = 0x36;

/// REQUEST_OK, and what a subscriber answers to a PUBLISH.
const AGREED: [u8; 3] = [7, 1, 0];

/// REQUEST_ERROR. The peer may try again after a second if there was no room, and else never.
fn refused(code: u8) -> Vec<u8> {
    match code {
        EXCESSIVE_LOAD => vec![5, 4, code, 0x83, 0xe8, 0],
        _ => vec![5, 3, code, 0, 0],
    }
}

fn message(kind: u8, body: &[u8]) -> Vec<u8> {
    [&[kind, u8::try_from(body.len()).unwrap()][..], body].concat()
}

/// A namespace of these fields.
fn fields(namespace: &[&str]) -> Vec<u8> {
    let mut all = vec![namespace.len() as u8];
    for it in namespace {
        all.push(it.len() as u8);
        all.extend(it.as_bytes());
    }
    all
}

fn publish_namespace(request: u8, namespace: &[&str]) -> Vec<u8> {
    message(6, &[&[request][..], &fields(namespace), &[0]].concat())
}

fn subscribe_namespace(request: u8, prefix: &[&str]) -> Vec<u8> {
    message(0x50, &[&[request][..], &fields(prefix), &[0]].concat())
}

/// Paused, unless the parameters say otherwise.
fn subscribe_tracks(request: u8, prefix: &[&str], parameters: &[u8]) -> Vec<u8> {
    message(
        0x51,
        &[&[request][..], &fields(prefix), parameters].concat(),
    )
}

/// NAMESPACE or its end.
fn namespace(is_active: bool, suffix: &[&str]) -> Vec<u8> {
    match is_active {
        true => message(8, &[&fields(suffix)[..], &[0]].concat()),
        false => message(0xe, &fields(suffix)),
    }
}

fn skips(suffix: &[&str], name: &str) -> Vec<u8> {
    let name = [&[name.len() as u8][..], name.as_bytes()].concat();
    message(0xf, &[fields(suffix), name].concat())
}

const PAUSED: &[u8] = &[1, 0x11, 1];

/// PUBLISH of a track with this alias, these parameters and these properties.
fn publish(request: u8, namespace: &[&str], name: &str, alias: u8, rest: &[u8]) -> Vec<u8> {
    let name = [&[name.len() as u8][..], name.as_bytes()].concat();
    message(
        0x1d,
        &[&[request][..], &fields(namespace), &name, &[alias], rest].concat(),
    )
}

fn heard(end: &mut Endpoint) -> Vec<(String, bool)> {
    std::iter::from_fn(|| end.announced()).collect()
}

fn news(all: &[(&str, bool)]) -> Vec<(String, bool)> {
    all.iter().map(|(it, on)| (it.to_string(), *on)).collect()
}

/// The streams that an end was offered, and hasn't taken.
fn offers(pair: &Pair, side: usize) -> Vec<Stream> {
    let events = pair.events.iter().filter(|(at, _)| *at == side);
    events
        .filter_map(|(_, it)| match it {
            Event::Offered(it) if pair.ends[side].offered(*it).is_some() => Some(*it),
            _ => None,
        })
        .collect()
}

fn count(pair: &Pair, side: usize, word: &str) -> usize {
    let word = format!("{side}: {word}");
    log(pair).iter().filter(|it| it.starts_with(&word)).count()
}

/// Nothing is left but both SETUPs.
fn assert_over(pair: &Pair) {
    let open = pair.lanes.iter().filter(|it| !it.is_over).count();
    assert_eq!(open, 2, "{:#?}", log(pair));
    assert_eq!(count(pair, 0, "close") + count(pair, 1, "close"), 0);
}

#[test]
fn namespaces_come_and_go() {
    let mut pair = Pair::new(endpoint(false), endpoint(true));
    for it in ["a/b", "a/c", "ab", "d"] {
        assert!(pair.ends[0].announce(it));
    }
    assert!(!pair.ends[0].announce("a/b"), "it is there");
    assert!(!pair.ends[0].announce(".session/x"), "it is reserved");
    assert!(!pair.ends[0].unannounce("a"), "it isn't there");
    let asked = pair.ends[1].subscribe_namespaces("a").unwrap();
    pair.settle();
    assert_eq!(count(&pair, 1, "accepted 1"), 1, "{:#?}", log(&pair));
    assert_eq!(count(&pair, 1, "announced"), 1);
    assert_eq!(
        heard(&mut pair.ends[1]),
        news(&[("a/b", true), ("a/c", true)])
    );

    assert!(pair.ends[0].unannounce("a/b"));
    assert!(pair.ends[0].announce("a"));
    pair.settle();
    assert_eq!(count(&pair, 1, "announced"), 2);
    assert_eq!(
        heard(&mut pair.ends[1]),
        news(&[("a/b", false), ("a", true)])
    );

    // What comes back before the peer looked wasn't gone.
    assert!(pair.ends[0].unannounce("a/c"));
    pair.settle();
    assert!(pair.ends[0].announce("a/c"));
    pair.settle();
    assert_eq!(heard(&mut pair.ends[1]), []);

    pair.ends[1].unsubscribe(asked);
    pair.settle();
    assert_eq!(count(&pair, 1, "unsubscribed 1"), 1);
    assert_eq!(
        heard(&mut pair.ends[1]),
        news(&[("a", false), ("a/c", false)])
    );
    assert_over(&pair);
}

/// A namespace that two requests publish stays until both are over, and is told of once.
#[test]
fn a_namespace_is_active_once() {
    let mut pair = Pair::new(endpoint(false), endpoint(true));
    assert!(pair.ends[0].announce("a/b"));
    pair.ends[1].subscribe_namespaces("").unwrap();
    let first = pair.ends[0].publish_namespace("a/b").unwrap();
    let second = pair.ends[0].publish_namespace("a/b").unwrap();
    pair.settle();
    assert_eq!(count(&pair, 0, "accepted"), 2, "{:#?}", log(&pair));
    assert_eq!(heard(&mut pair.ends[1]), news(&[("a/b", true)]));
    for it in [first, second] {
        pair.ends[0].unsubscribe(it);
        pair.settle();
        assert_eq!(heard(&mut pair.ends[1]), []);
    }
    assert!(pair.ends[0].unannounce("a/b"));
    pair.settle();
    assert_eq!(heard(&mut pair.ends[1]), news(&[("a/b", false)]));
}

/// Either side can end a PUBLISH_NAMESPACE.
#[test]
fn a_published_namespace_ends_with_its_stream() {
    let mut it = Alone::new(endpoint(false));
    let (stream, _) = it.open(true, &publish_namespace(0, &["a", "b"]));
    assert_eq!(it.said[&stream.serial()], AGREED);
    assert_eq!(heard(&mut it.end), news(&[("a/b", true)]));
    // The end of a half cancels nothing.
    it.end.fin(stream);
    it.turn();
    assert_eq!(heard(&mut it.end), []);
    it.end.stopped(stream, 1);
    it.turn();
    assert_eq!(heard(&mut it.end), news(&[("a/b", false)]));

    let mut pair = Pair::new(endpoint(false), endpoint(true));
    let stream = pair.ends[1].publish_namespace("a").unwrap();
    pair.settle();
    assert_eq!(heard(&mut pair.ends[0]), news(&[("a", true)]));
    pair.ends[1].unsubscribe(stream);
    pair.settle();
    assert_eq!(heard(&mut pair.ends[0]), news(&[("a", false)]));
    assert_over(&pair);
}

/// A peer that reads slowly gets what is so now, and never what was in between. Nothing piles up for it.
#[test]
fn a_slow_listener_gets_the_last_state() {
    let mut it = Alone::new(endpoint(false));
    let long = "x".repeat(60);
    let name = |at: usize| format!("a/{long}{long}{long}{at:03}");
    for at in 0..256 {
        assert!(it.end.announce(&name(at)));
    }
    assert!(!it.end.announce("b"), "there are too many");
    it.open(false, &SETUP);
    let stream = it.end.accept(true).unwrap();
    let ask = subscribe_namespace(0, &["a"]);
    assert_eq!(it.end.recv(stream, &ask), ask.len());
    while !matches!(it.end.next(), Event::Idle) {}
    assert!(it.end.held() < 8192, "{}", it.end.held());
    let first = it.end.bytes(stream).len();
    for at in 0..256 {
        assert!(it.end.unannounce(&name(at)));
        assert!(it.end.announce(&format!("a/{at}")));
        while !matches!(it.end.next(), Event::Idle) {}
        assert_eq!(it.end.bytes(stream).len(), first);
    }
    // Now it reads all.
    let mut said = Vec::new();
    loop {
        let bytes = it.end.bytes(stream).to_vec();
        it.end.wrote(stream, bytes.len());
        said.extend(&bytes);
        while !matches!(it.end.next(), Event::Idle) {}
        if bytes.is_empty() && it.end.bytes(stream).is_empty() {
            break;
        }
    }
    let mut reader = Alone::new(endpoint(true));
    let asked = reader.end.subscribe_namespaces("a").unwrap();
    reader.turn();
    reader.tell(asked, &said);
    let mut all: Vec<_> = (0..256).map(|at| (format!("a/{at}"), true)).collect();
    all.sort();
    assert_eq!(heard(&mut reader.end), all);
    // It heard of some of the first, but never of all.
    let long = long.repeat(3);
    let long = said
        .windows(180)
        .filter(|it| *it == long.as_bytes())
        .count();
    assert!(long > 0 && long < 256, "{long}");
}

#[test]
fn a_peer_has_few_namespaces() {
    let mut it = Alone::new(endpoint(true));
    let asked = it.end.subscribe_namespaces("").unwrap();
    it.turn();
    it.tell(asked, &AGREED);
    for at in 0..256 {
        it.tell(asked, &namespace(true, &[&at.to_string()]));
        assert_eq!(it.closed(), None, "{at}");
    }
    // One that it has already is no other.
    it.tell(asked, &namespace(true, &["7"]));
    assert_eq!(it.closed(), None);
    it.tell(asked, &namespace(true, &["256"]));
    // Capacity refuses this listing, while the session remains usable.
    assert_eq!(it.closed(), None);
}

/// The bound is on those that are there, whatever the application read of them.
#[test]
fn all_namespaces_can_be_replaced() {
    let mut pair = Pair::new(endpoint(false), endpoint(true));
    let name = |round: u32, at: u32| format!("a/{round}/{at}");
    pair.ends[1].subscribe_namespaces("a").unwrap();
    for at in 0..256 {
        assert!(pair.ends[0].announce(&name(0, at)));
    }
    pair.settle();
    assert_eq!(heard(&mut pair.ends[1]).len(), 256);
    for round in 1..4 {
        for at in 0..256 {
            assert!(pair.ends[0].unannounce(&name(round - 1, at)));
            assert!(pair.ends[0].announce(&name(round, at)));
        }
        pair.settle();
    }
    let all = heard(&mut pair.ends[1]);
    assert!(
        all[..256]
            .iter()
            .all(|(it, on)| it.starts_with("a/0/") && !on)
    );
    assert!(
        all[256..]
            .iter()
            .all(|(it, on)| it.starts_with("a/3/") && *on)
    );
    assert_eq!(all.len(), 512);
    assert_eq!(count(&pair, 0, "close") + count(&pair, 1, "close"), 0);
}

/// Requests that stay leave half of the streams to others.
#[test]
fn a_peer_has_few_requests_that_stay() {
    let limits = Limits {
        streams: 32,
        groups: 1,
    };
    let mut it = Alone::new(Endpoint::with_limits(1 << 16, 64, 64, false, limits));
    let mut streams = Vec::new();
    for at in 0..4 {
        let (stream, _) = it.open(true, &publish_namespace(at * 2, &["a"]));
        assert_eq!(it.said[&stream.serial()], AGREED);
        streams.push(stream);
    }
    let (stream, _) = it.open(true, &publish_namespace(8, &["b"]));
    assert_eq!(it.said[&stream.serial()], refused(EXCESSIVE_LOAD));
    it.end.reset(streams[0], 1);
    it.turn();
    let (stream, _) = it.open(true, &publish_namespace(10, &["b"]));
    assert_eq!(it.said[&stream.serial()], AGREED);
    assert_eq!(heard(&mut it.end), news(&[("a", true), ("b", true)]));
}

/// The peer's bytes, and the answer or why the session is closed.
type Asked<'a> = (Vec<u8>, Result<Vec<u8>, &'a str>);

#[test]
fn requests_about_namespaces_have_answers() {
    let update = |request: u8, rest: &[u8]| message(2, &[&[request][..], rest].concat());
    let cases: Vec<Asked> = vec![
        (publish_namespace(0, &["a"]), Ok(AGREED.to_vec())),
        (
            publish_namespace(0, &[".session"]),
            Ok(refused(DOES_NOT_EXIST)),
        ),
        (
            subscribe_namespace(0, &[".session"]),
            Ok(refused(DOES_NOT_EXIST)),
        ),
        (
            subscribe_tracks(0, &["."], &[0]),
            Ok(refused(DOES_NOT_EXIST)),
        ),
        (publish_namespace(1, &["a"]), Err("0x4")),
        (subscribe_namespace(1, &["a"]), Err("0x4")),
        // We apply no filter, so only a list without one gets what it asked for.
        (
            subscribe_tracks(0, &["a"], &[1, 0x21, 0]),
            Ok(AGREED.to_vec()),
        ),
        (
            subscribe_tracks(0, &["a"], &[1, 0x21, 2, 10, 0]),
            Ok(refused(INVALID_FILTER)),
        ),
        (
            subscribe_tracks(0, &["a"], &[1, 0x25, 1, 0]),
            Ok(refused(INVALID_FILTER)),
        ),
        (subscribe_tracks(1, &["a"], &[0]), Err("0x4")),
        // An update of a namespace changes nothing here, and one of a listing ends it.
        (
            [publish_namespace(0, &["a"]), update(2, &[0])].concat(),
            Ok([AGREED, AGREED].concat()),
        ),
        (
            [subscribe_namespace(0, &["a"]), update(2, &[0])].concat(),
            Ok([&AGREED[..], &refused(NOT_SUPPORTED)].concat()),
        ),
        (
            [subscribe_tracks(0, &["a"], &[0]), update(2, &[0])].concat(),
            Ok([&AGREED[..], &refused(NOT_SUPPORTED)].concat()),
        ),
        // Its number has to grow, and only an update may follow.
        (
            [publish_namespace(2, &["a"]), update(0, &[0])].concat(),
            Err("0x4"),
        ),
        (
            [subscribe_namespace(0, &["a"]), AGREED.to_vec()].concat(),
            Err(UNEXPECTED),
        ),
    ];
    for (bytes, answer) in cases {
        let mut it = Alone::new(endpoint(false));
        let (stream, _) = it.open(true, &bytes);
        match answer {
            Ok(said) => {
                let all = it.said.get(&stream.serial()).cloned().unwrap_or_default();
                assert_eq!(all, said, "{bytes:?}");
                assert_eq!(it.closed(), None, "{bytes:?}");
            }
            Err(code) => assert_eq!(it.closed(), Some(code), "{bytes:?}"),
        }
    }
}

/// What a peer may answer to a request of ours, and what the application hears then.
#[test]
fn answers_to_requests_are_checked() {
    type Ask = fn(&mut Endpoint) -> Option<Stream>;
    let names: Ask = |it| it.subscribe_namespaces("a");
    let publishes: Ask = |it| it.publish_namespace("a");
    let tracks: Ask = |it| it.list_tracks("a");
    let agreed = AGREED.to_vec();
    let cases: Vec<(Vec<Ask>, Vec<u8>, &str)> = vec![
        (vec![names, publishes, tracks], agreed.clone(), "accepted 1"),
        (
            vec![names, publishes, tracks],
            refused(0x20),
            "refused 1 0x20",
        ),
        (
            vec![names, publishes, tracks],
            [AGREED, AGREED].concat(),
            "close 0x303",
        ),
        (
            vec![names, publishes, tracks],
            namespace(true, &["b"]),
            "close 0x303",
        ),
        (
            vec![names],
            [agreed.clone(), namespace(false, &["b"])].concat(),
            "close 0x303",
        ),
        (
            vec![publishes, tracks],
            [agreed.clone(), namespace(true, &["b"])].concat(),
            "close 0x303",
        ),
        (
            vec![names, publishes],
            [agreed.clone(), skips(&["b"], "v")].concat(),
            "close 0x303",
        ),
        // A request has its own GOAWAY, which we skip.
        (
            vec![names, publishes, tracks],
            [agreed, message(0x10, &[0, 0])].concat(),
            "accepted 1",
        ),
    ];
    for (asks, bytes, event) in cases {
        for ask in asks {
            let mut it = Alone::new(endpoint(true));
            let stream = ask(&mut it.end).unwrap();
            it.turn();
            it.end.recv(stream, &bytes);
            it.turn();
            let last = it
                .log
                .iter()
                .rfind(|it| !it.starts_with("stop") && !it.starts_with("finish"));
            assert_eq!(last.map(String::as_str), Some(event), "{bytes:?}");
        }
    }
}

/// The peer ends a request of ours, in each way.
#[test]
fn a_peer_can_end_our_requests() {
    type End = fn(&mut Endpoint, Stream);
    let ends: [(End, &str); 3] = [
        (|it, stream| it.fin(stream), "complete 1"),
        (|it, stream| it.reset(stream, 7), "refused 1 0x7"),
        (|it, stream| it.stopped(stream, 7), "refused 1 0x7"),
    ];
    for (end, event) in ends {
        let mut it = Alone::new(endpoint(true));
        let stream = it.end.subscribe_namespaces("a").unwrap();
        it.turn();
        it.tell(stream, &[&AGREED[..], &namespace(true, &["b"])].concat());
        assert_eq!(heard(&mut it.end), news(&[("a/b", true)]));
        end(&mut it.end, stream);
        it.turn();
        assert!(it.has(event), "{:?}", it.log);
        assert_eq!(heard(&mut it.end), news(&[("a/b", false)]));
    }
    // One that ends before its answer said nothing.
    let mut it = Alone::new(endpoint(true));
    let stream = it.end.publish_namespace("a").unwrap();
    it.turn();
    it.end.fin(stream);
    it.turn();
    assert!(it.log.iter().any(|it| it.starts_with("refused 1")));
}

/// The peer offers what we asked for, and we take one, refuse one and hear of another later.
#[test]
fn tracks_are_offered() {
    let mut pair = Pair::new(endpoint(false), endpoint(true));
    let sources: Vec<_> = (0..3).map(|_| pair.ends[0].open_track().unwrap()).collect();
    assert!(pair.ends[0].publish("a/x", "v", sources[0]));
    assert!(!pair.ends[0].publish("a/x", "v", sources[1]), "it is taken");
    assert!(pair.ends[0].publish("a/y", "v", sources[1]));
    assert!(pair.ends[0].publish("b", "v", sources[2]));
    put(&mut pair.ends[0], sources[0], 0, b"before");
    let listing = pair.ends[1].list_tracks("a").unwrap();
    pair.settle();
    let offered = offers(&pair, 1);
    let names: Vec<_> = offered.iter().map(|it| pair.ends[1].offered(*it)).collect();
    assert_eq!(names, [Some(("a/x", "v")), Some(("a/y", "v"))]);
    // Nothing comes before we take it.
    put(&mut pair.ends[0], sources[0], 1, b"early");
    pair.settle();
    assert_eq!(pair.groups(), 0);

    let sink = pair.ends[1].open_track().unwrap();
    let reader = pair.ends[1].open_reader(sink, Some(0)).unwrap();
    assert!(pair.ends[1].take(offered[0], Some(4), 3, sink));
    assert!(!pair.ends[1].take(offered[0], None, 0, sink), "it is ours");
    pair.ends[1].unsubscribe(offered[1]);
    pair.settle();
    for key in 2..5 {
        put(&mut pair.ends[0], sources[0], key, &[key as u8]);
        pair.settle();
    }
    assert!(pair.is_complete(offered[0]), "{:#?}", log(&pair));
    let keys: Vec<_> = read(&mut pair.ends[1], reader)
        .into_iter()
        .filter_map(|it| match it {
            Read::Group(key) => Some(key),
            _ => None,
        })
        .collect();
    assert_eq!(keys, [2, 3]);

    assert!(pair.ends[0].publish("a/z", "w", sources[2]));
    pair.settle();
    let late = offers(&pair, 1);
    assert_eq!(late.len(), 1);
    assert_eq!(pair.ends[1].offered(late[0]), Some(("a/z", "w")));
    // An offer outlives the request for it.
    pair.ends[1].unsubscribe(listing);
    pair.settle();
    let sink = pair.ends[1].open_track().unwrap();
    assert!(pair.ends[1].take(late[0], None, 0, sink));
    pair.settle();
    pair.ends[0].finish_track(sources[2]);
    pair.settle();
    assert!(pair.is_complete(late[0]), "{:#?}", log(&pair));
    assert!(pair.ends[0].publish("a/late", "v", sources[1]));
    pair.settle();
    assert!(offers(&pair, 1).is_empty());
    assert_over(&pair);
}

/// A publisher without streams says which tracks it doesn't offer, and the subscriber asks for them itself.
#[test]
fn tracks_are_skipped() {
    let limits = Limits {
        streams: 16,
        groups: 1,
    };
    let publisher = Endpoint::with_limits(1 << 16, 64, 64, false, limits);
    let mut pair = Pair::new(publisher, endpoint(true));
    for name in ["1", "2", "3", "4", "5"] {
        let source = pair.ends[0].open_track().unwrap();
        assert!(pair.ends[0].publish("a/b", name, source));
        put(&mut pair.ends[0], source, 0, name.as_bytes());
        pair.ends[0].finish_track(source);
    }
    let listing = pair.ends[1].list_tracks("a").unwrap();
    pair.settle();
    // Two streams are for its own requests.
    assert_eq!(offers(&pair, 1).len(), 2, "{:#?}", log(&pair));
    let mut skipped = Vec::new();
    while let Some(it) = pair.ends[1].skipped(listing) {
        pair.settle();
        skipped.push(it);
    }
    let all = ["3", "4", "5"].map(|name| ("a/b".to_string(), name.to_string()));
    assert_eq!(skipped, all);
    assert_eq!(count(&pair, 1, "skipped"), 3);
    let sink = pair.ends[1].open_track().unwrap();
    let stream = pair.ends[1]
        .subscribe("a/b", "4", Start::Oldest, None, 0, sink)
        .unwrap();
    pair.settle();
    assert!(pair.is_complete(stream), "{:#?}", log(&pair));
}

/// The application has to take a skipped track before the next is read, and hears of all before the end.
#[test]
fn skipped_tracks_wait() {
    let mut it = Alone::new(endpoint(true));
    let stream = it.end.list_tracks("a").unwrap();
    it.turn();
    let all: Vec<u8> = [
        AGREED.to_vec(),
        skips(&["b"], "1"),
        skips(&[], "2"),
        skips(&["c", "d"], "3"),
    ]
    .concat();
    it.tell(stream, &all);
    it.end.fin(stream);
    it.turn();
    let mut names = Vec::new();
    while let Some((broadcast, name)) = it.end.skipped(stream) {
        assert!(!it.has("complete 1"));
        assert_eq!(
            it.log.iter().filter(|it| *it == "skipped 1").count(),
            names.len() + 1
        );
        names.push(broadcast + " " + &name);
        it.turn();
    }
    assert_eq!(names, ["a/b 1", "a 2", "a/c/d 3"]);
    assert!(it.has("accepted 1") && it.has("complete 1"), "{:?}", it.log);

    // Many more are held back by the stream, and none is lost.
    let mut it = Alone::new(endpoint(true));
    let stream = it.end.list_tracks("a").unwrap();
    it.turn();
    it.tell(stream, &AGREED);
    let long = "x".repeat(100);
    let all: Vec<u8> = (0..1000)
        .flat_map(|at| skips(&[&long], &at.to_string()))
        .collect();
    let mut rest = &all[..];
    let mut next = 0;
    loop {
        let taken = it.end.recv(stream, rest);
        rest = &rest[taken..];
        it.turn();
        assert!(it.end.held() < 70_000);
        let Some((_, name)) = it.end.skipped(stream) else {
            break;
        };
        assert_eq!(name, next.to_string());
        next += 1;
        it.turn();
    }
    assert_eq!((next, rest.len()), (1000, 0));
}

/// A listing for the tracks of `a`, and then a PUBLISH.
#[test]
fn an_offer_is_checked() {
    let offer = |rest: &[u8]| publish(1, &["a", "b"], "v", 7, rest);
    let cases: Vec<Asked> = vec![
        (offer(PAUSED), Ok(vec![])),
        // Nobody asked for that one.
        (
            publish(1, &["b"], "v", 7, PAUSED),
            Ok(refused(UNINTERESTED)),
        ),
        (
            publish(1, &[".session"], "v", 7, PAUSED),
            Ok(refused(DOES_NOT_EXIST)),
        ),
        // It would send at once, or only some.
        (offer(&[0]), Ok(refused(NOT_SUPPORTED))),
        (
            offer(&[2, 0x11, 1, 0x10, 2, 0, 0]),
            Ok(refused(NOT_SUPPORTED)),
        ),
        // A property that a subscriber has to know.
        (
            offer(&[1, 0x11, 1, 0xc0, 0x40, 0, 1]),
            Ok(refused(UNSUPPORTED_EXTENSION)),
        ),
        // Another of a track that it asked for is the application's to decide.
        (publish(1, &["a"], "mine", 7, PAUSED), Ok(vec![])),
        (publish(2, &["a"], "v", 7, PAUSED), Err("0x4")),
    ];
    for (bytes, answer) in cases {
        let mut it = Alone::new(endpoint(true));
        it.end.list_tracks("a").unwrap();
        it.end
            .subscribe("a", "mine", Start::Oldest, None, 0, it.track)
            .unwrap();
        it.turn();
        let (stream, _) = it.open(true, &bytes);
        match answer {
            Ok(said) => {
                let all = it.said.get(&stream.serial()).cloned().unwrap_or_default();
                assert_eq!(all, said, "{bytes:?}");
                assert_eq!(it.closed(), None, "{bytes:?}");
                let is_offered = it.has(&format!("offered {}", stream.serial()));
                assert_eq!(is_offered, said.is_empty(), "{bytes:?}");
                // The list lacks a track that nothing else tells of.
                let lost = [NOT_SUPPORTED, UNSUPPORTED_EXTENSION];
                let lost = lost.into_iter().find(|it| refused(*it) == said);
                let ends = it.log.iter().find(|it| it.starts_with("refused 1 "));
                assert_eq!(
                    ends.cloned(),
                    lost.map(|it| format!("refused 1 {it:#x}")),
                    "{bytes:?}"
                );
            }
            Err(code) => assert_eq!(it.closed(), Some(code), "{bytes:?}"),
        }
    }
}

/// Of two lists that a track is in, the one that it answers ends, and not before the application heard what came before.
#[test]
fn an_offer_ends_the_list_that_it_answers() {
    // It would send at once, and the second says which request it answers.
    let cases: [(&[u8], usize); 4] = [
        (&[0], 0),
        (&[1, 0x36, 0], 0),
        (&[1, 0x36, 2], 1),
        // That is no list of ours, so it is any.
        (&[1, 0x36, 8], 0),
    ];
    for (rest, ends) in cases {
        let mut it = Alone::new(endpoint(true));
        let lists = ["a", "a/b"].map(|prefix| it.end.list_tracks(prefix).unwrap());
        it.turn();
        for list in lists {
            it.tell(
                list,
                &[&AGREED[..], &skips(&["c"], "1"), &skips(&["c"], "2")].concat(),
            );
        }
        let (stream, _) = it.open(true, &publish(1, &["a", "b"], "v", 7, rest));
        assert_eq!(it.said[&stream.serial()], refused(NOT_SUPPORTED));
        let over = lists.map(|list| format!("refused {} {NOT_SUPPORTED:#x}", list.serial()));
        assert!(!over.iter().any(|over| it.has(over)), "{:?}", it.log);
        for list in lists {
            assert_eq!(it.end.skipped(list).unwrap().1, "1");
            it.turn();
        }
        for at in 0..2 {
            assert_eq!(it.has(&over[at]), at == ends, "{rest:?} {:?}", it.log);
            // The other goes on.
            let next = it.end.skipped(lists[at]).map(|(_, name)| name);
            assert_eq!(next.as_deref(), (at != ends).then_some("2"));
        }
        assert_eq!(it.closed(), None);
    }
}

/// The peer offers a track, whose stream this gives.
fn offered() -> (Alone, Stream) {
    let mut it = Alone::new(endpoint(true));
    it.end.list_tracks("a").unwrap();
    it.turn();
    let (stream, _) = it.open(true, &publish(1, &["a"], "v", 7, PAUSED));
    assert!(it.has(&format!("offered {}", stream.serial())));
    (it, stream)
}

#[test]
fn a_taken_track_is_resumed() {
    let (mut it, stream) = offered();
    let name = stream.serial();
    assert!(it.end.take(stream, Some(6), 2, it.track));
    it.turn();
    // REQUEST_OK, and a REQUEST_UPDATE of ours that isn't paused, with our second number.
    let resumed = [&AGREED[..], &[2, 6, 2, 2, 0x11, 0, 0xf, 125]].concat();
    assert_eq!(it.said[&name], resumed);
    // A group may overtake the answer to that.
    let early = common::stream(7, 4, b"early");
    let (group, taken) = it.open(false, &early);
    assert_eq!(it.groups(), []);
    // Its largest object was in group 3, so 4 and 5 are owed. The end follows by an update.
    it.tell(stream, &message(7, &[1, 9, 3, 0]));
    assert_eq!(it.said[&name][resumed.len()..][..2], [2, 9]);
    it.tell(stream, &AGREED);
    it.tell(group, &early[taken..]);
    it.end.fin(group);
    it.turn();
    it.send(&common::stream(7, 5, b"last"));
    assert_eq!(it.groups(), [(4, true), (5, true)]);
    assert!(it.has(&format!("complete {name}")), "{:?}", it.log);
}

/// The peer has one name for one track, from its offer on. A group that came before the answer to our update would go to another.
#[test]
fn an_alias_is_of_one_track() {
    // Before it is taken, and after.
    for is_taken in [false, true] {
        let (mut it, stream) = offered();
        if is_taken {
            assert!(it.end.take(stream, None, 0, it.track));
            it.turn();
        }
        // The same track by another request.
        let (again, _) = it.open(true, &publish(3, &["a"], "v", 7, PAUSED));
        assert_eq!(it.said[&again.serial()], refused(UNINTERESTED));
        assert_eq!(it.closed(), None);
        it.open(true, &publish(5, &["a"], "w", 7, PAUSED));
        assert_eq!(it.closed(), Some("0x5"));

        let (mut it, stream) = offered();
        if is_taken {
            assert!(it.end.take(stream, None, 0, it.track));
        }
        let sink = it.end.open_track().unwrap();
        let asked = it
            .end
            .subscribe("a", "w", Start::Oldest, None, 0, sink)
            .unwrap();
        it.turn();
        it.tell(asked, &accepts(7));
        assert_eq!(it.closed(), Some("0x5"));
    }
    // Nor does an offer get the name of a subscription.
    let (mut it, asked) = Alone::subscriber();
    it.tell(asked, &accepts(7));
    it.end.list_tracks("a").unwrap();
    it.turn();
    it.open(true, &publish(1, &["a"], "w", 7, PAUSED));
    assert_eq!(it.closed(), Some("0x5"));
}

/// A publisher that starts again under the same name is offered again, whatever became of the first.
#[test]
fn a_replaced_track_is_offered() {
    for is_taken in [false, true] {
        let mut pair = Pair::new(endpoint(false), endpoint(true));
        let old = pair.ends[0].open_track().unwrap();
        let new = pair.ends[0].open_track().unwrap();
        assert!(pair.ends[0].publish("a", "v", old));
        put(&mut pair.ends[0], old, 0, b"old");
        pair.ends[1].list_tracks("a").unwrap();
        pair.settle();
        let first = offers(&pair, 1);
        if is_taken {
            let sink = pair.ends[1].open_track().unwrap();
            assert!(pair.ends[1].take(first[0], None, 0, sink));
        }
        pair.ends[0].finish_track(old);
        pair.ends[0].unpublish(old);
        assert!(pair.ends[0].publish("a", "v", new));
        pair.settle();
        let all = offers(&pair, 1);
        let last = *all.last().unwrap();
        assert!(last != first[0]);
        let sink = pair.ends[1].open_track().unwrap();
        assert!(pair.ends[1].take(last, None, 0, sink));
        pair.settle();
        put(&mut pair.ends[0], new, 0, b"new");
        pair.ends[0].finish_track(new);
        pair.settle();
        assert!(pair.is_complete(last), "{:#?}", log(&pair));
    }
}

/// An endpoint with as few streams as it works with is offered as many tracks as the peer has streams for.
#[test]
fn few_streams_lose_no_offer() {
    let limits = Limits {
        streams: 12,
        groups: 1,
    };
    let few = |is_client| Endpoint::with_limits(1 << 16, 64, 64, is_client, limits);
    let mut pair = Pair::new(few(false), few(true));
    for name in ["1", "2", "3"] {
        let source = pair.ends[0].open_track().unwrap();
        assert!(pair.ends[0].publish("a", name, source));
    }
    let listing = pair.ends[1].list_tracks("a").unwrap();
    pair.settle();
    let mut names = Vec::new();
    for it in offers(&pair, 1) {
        names.push(pair.ends[1].offered(it).unwrap().1.to_string());
    }
    while let Some((_, it)) = pair.ends[1].skipped(listing) {
        names.push(it);
        pair.settle();
    }
    assert_eq!(names, ["1", "2", "3"], "{:#?}", log(&pair));
}

/// Whatever comes instead of the groups, the application hears of it once.
#[test]
fn an_offer_can_end_at_any_time() {
    /// So far it is offered, taken, or served.
    const STEPS: std::ops::Range<usize> = 0..3;
    type End = fn(&mut Alone, Stream);
    let ends: [(End, &str); 5] = [
        (|it, stream| it.tell(stream, &done(0)), "complete"),
        (
            |it, stream| it.tell(stream, &message(0xb, &[4, 0, 0])),
            "refused",
        ),
        (|it, stream| it.end.fin(stream), "refused"),
        (|it, stream| it.end.reset(stream, 7), "refused"),
        // An update of the publisher's, which we can't agree to.
        (|it, stream| it.tell(stream, &changes(3, &[0])), "refused"),
    ];
    for step in STEPS {
        for (at, (end, event)) in ends.iter().enumerate() {
            let (mut it, stream) = offered();
            if step > 0 {
                assert!(it.end.take(stream, None, 0, it.track));
                it.turn();
            }
            if step > 1 {
                it.tell(stream, &AGREED);
            }
            end(&mut it, stream);
            it.turn();
            it.wait(1000);
            let name = format!(" {}", stream.serial());
            let is_end = |it: &&String| {
                let words = ["complete", "refused", "unsubscribed"];
                it.contains(&name) && words.iter().any(|word| it.starts_with(word))
            };
            let ends: Vec<_> = it.log.iter().filter(is_end).collect();
            assert_eq!(ends.len(), 1, "{step} {at}: {:?}", it.log);
            assert!(ends[0].starts_with(event), "{step} {at}: {ends:?}");
            assert_eq!(it.closed(), None, "{step} {at}");
            assert!(!it.end.take(stream, None, 0, it.track));
        }
    }
    // It never hears of one that ended before.
    let mut it = Alone::new(endpoint(true));
    it.end.list_tracks("a").unwrap();
    it.turn();
    let both = [&publish(1, &["a"], "v", 7, PAUSED)[..], &done(0)].concat();
    let (stream, _) = it.open(true, &both);
    let name = format!("offered {}", stream.serial());
    assert!(!it.has(&name) && it.log.iter().all(|it| !it.starts_with("complete")));
    assert_eq!(it.closed(), None);
}

/// A peer that asks for our tracks gets a PUBLISH for each, and no group before it agrees.
#[test]
fn a_proposal_waits_for_its_answer() {
    for (parameters, is_paused) in [(PAUSED, true), (&[0][..], false)] {
        let mut it = Alone::publisher(1);
        let (_, _) = it.open(true, &subscribe_tracks(0, &["a"], parameters));
        let opened: Vec<_> = it.said.iter().filter(|(_, it)| it[0] == 0x1d).collect();
        let [(name, said)] = opened[..] else {
            panic!("{:?}", it.said)
        };
        let name = *name;
        // Our first number, the track, and its alias. Then its largest object, whether it is paused, and for which request.
        let mut wanted = vec![1, 1, 1, b'a', 1, b'v', 0];
        wanted.extend([3, 9, 0, 0, 8, u8::from(is_paused), 0x25, 0]);
        assert_eq!(*said, message(0x1d, &wanted));
        let stream = it.opened(name);
        put(&mut it.end, it.track, 1, &[1]);
        it.turn();
        let groups = |it: &Alone| {
            it.said
                .values()
                .filter(|it| it[0] & 0xf0 == 0x70 || it[0] & 0xf0 == 0x50)
                .count()
        };
        assert_eq!(groups(&it), 0);
        it.tell(stream, &AGREED);
        assert_eq!(groups(&it), usize::from(!is_paused), "{:?}", it.said);
        if is_paused {
            // The number is the peer's.
            it.tell(stream, &changes(2, &[1, 0x11, 0]));
            put(&mut it.end, it.track, 2, &[2]);
            it.turn();
            assert_eq!(groups(&it), 1);
        }
        it.end.finish_track(it.track);
        it.turn();
        assert_eq!(it.closed(), None);
    }
}

#[test]
fn a_peer_can_refuse_a_proposal() {
    let ends: [fn(&mut Alone, Stream); 4] = [
        |it, stream| it.tell(stream, &refused(UNINTERESTED)),
        |it, stream| it.end.fin(stream),
        |it, stream| it.end.reset(stream, 1),
        |it, stream| it.end.stopped(stream, 1),
    ];
    for end in ends {
        let mut it = Alone::publisher(1);
        it.open(true, &subscribe_tracks(0, &["a"], PAUSED));
        let name = *it.said.iter().find(|(_, it)| it[0] == 0x1d).unwrap().0;
        let stream = it.opened(name);
        assert!(!it.end.is_quiet());
        end(&mut it, stream);
        it.turn();
        it.end.fin(stream);
        it.turn();
        assert_eq!(it.closed(), None);
        assert!(it.end.is_quiet(), "{:?}", it.log);
    }
}

/// After the peer's GOAWAY nothing is asked for or offered.
#[test]
fn a_goaway_stops_requests() {
    let mut it = Alone::publisher(0);
    let (setup, _) = it.open(false, &[0xaf, 0, 0]);
    it.tell(setup, &message(0x10, &[0, 0]));
    assert!(it.has("goaway"));
    assert!(it.end.publish_namespace("a").is_none());
    assert!(it.end.subscribe_namespaces("a").is_none());
    assert!(it.end.list_tracks("a").is_none());
    let (stream, _) = it.open(true, &subscribe_tracks(0, &[], &[0]));
    let said = [&AGREED[..], &skips(&["a"], "v")].concat();
    assert_eq!(it.said[&stream.serial()], said);
}
