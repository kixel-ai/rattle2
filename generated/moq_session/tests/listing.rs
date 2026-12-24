//! One endpoint, and a peer that lists its tracks or asks for ours. The peer is slow, says too much, has no rights or breaks the
//! protocol.

use moq_session::{
    Config, Endpoint, Event, Identity, Info, Kind, Limits, Listed, Origin, Probing, Rights, Stream,
};

/// Why the endpoint closes the connection.
const VIOLATION: u32 = 0x3;

/// Why it refuses a stream, or gives it up.
const CANCEL: u32 = 0x1;
const GOING_AWAY: u32 = 0x4;
const NOT_FOUND: u32 = 0x33;
const UNROUTABLE: u32 = 0x36;
const UNAUTHORIZED: u32 = 0x3b;

/// A SETUP that says nothing, and one that allows a TRACKS_INCOMPLETE.
const SETUP: &[u8] = &[1, 1, 0];
const RESYNC: &[u8] = &[1, 3, 1, 8, 0];

const SYNCED: &[u8] = &[4, 0];
const INCOMPLETE: &[u8] = &[5, 0];

/// TRACK_INFO without anything, and DATAGRAMS_INFO with 1,000 units per second.
const INFO: &[u8] = &[6, 128, 0, 0, 0, 0, 0];
const DATAGRAMS: &[u8] = &[3, 128, 0x83, 0xe8];

fn varint(len: usize) -> Vec<u8> {
    match u8::try_from(len) {
        Ok(it @ 0..128) => vec![it],
        _ => (u16::try_from(len).unwrap() | 0x8000)
            .to_be_bytes()
            .to_vec(),
    }
}

/// A message about a track, by its type, its kind and its name.
fn about(kind: u8, sort: u8, name: &str, info: &[u8]) -> Vec<u8> {
    let body = [&[sort], &varint(name.len())[..], name.as_bytes(), info].concat();
    [&[kind], &varint(body.len())[..], &body].concat()
}

fn add(name: &str) -> Vec<u8> {
    about(0, 0, name, INFO)
}

fn remove(name: &str) -> Vec<u8> {
    about(1, 0, name, &[])
}

fn finish(name: &str) -> Vec<u8> {
    about(2, 0, name, &[])
}

fn named(text: &str) -> Identity {
    Identity::named(text).unwrap()
}

/// A TRACKS, with the identity and the node that it names.
fn tracks(path: &str, identity: &str, node: &[u8]) -> Vec<u8> {
    request(8, path, identity, node, &[])
}

/// Any request for something of a broadcast.
fn request(kind: u8, path: &str, identity: &str, node: &[u8], rest: &[u8]) -> Vec<u8> {
    let mut body = [&varint(path.len())[..], path.as_bytes()].concat();
    body.extend(varint(identity.len()));
    body.extend(identity.as_bytes());
    body.push(0);
    body.extend(node);
    body.extend(rest);
    [&[kind], &varint(body.len())[..], &body].concat()
}

struct Peer {
    end: Endpoint,
    setup: Stream,
    opened: Vec<Stream>,
    closed: Option<u32>,
    /// How our halves of the streams ended, where 0 stands for a FIN.
    ended: Vec<(u64, u32)>,
    listed: usize,
    /// The streams whose bytes are to be offered again.
    reads: Vec<u64>,
}

fn endpoint(origin: Origin, rights: Rights) -> Endpoint {
    let config = Config {
        limits: Limits {
            streams: 256,
            groups: 32,
        },
        is_client: true,
        takes_tokens: false,
        probing: Probing::None,
        origin,
    };
    Endpoint::with_config(1 << 16, 256, 16, config, rights, None, None)
}

impl Peer {
    fn new(setup: &[u8]) -> Peer {
        Peer::with(endpoint(Origin::new(7), Rights::all()), setup)
    }

    fn with(mut end: Endpoint, said: &[u8]) -> Peer {
        let setup = end.accept(false).unwrap();
        let mut peer = Peer {
            end,
            setup,
            opened: Vec::new(),
            closed: None,
            ended: Vec::new(),
            listed: 0,
            reads: Vec::new(),
        };
        peer.drive();
        // It reads our SETUP, and says its own.
        let ours = peer.opened[0];
        peer.read(ours, usize::MAX);
        peer.say(setup, said);
        peer
    }

    fn drive(&mut self) {
        loop {
            match self.end.next() {
                Event::Idle => return,
                Event::Open { stream, .. } => self.opened.push(stream),
                Event::Close(code) => assert_eq!(self.closed.replace(code), None),
                Event::Finish(stream) => self.ended.push((stream.serial(), 0)),
                Event::Reset(stream, code) => self.ended.push((stream.serial(), code)),
                Event::Listed(_) => self.listed += 1,
                Event::Read(stream) => self.reads.push(stream.serial()),
                _ => {}
            }
        }
    }

    fn say(&mut self, stream: Stream, bytes: &[u8]) {
        assert_eq!(self.end.recv(stream, bytes), bytes.len());
        self.drive();
    }

    /// Reads so many bytes that our side says on a stream, or all.
    fn read(&mut self, stream: Stream, most: usize) -> Vec<u8> {
        let mut said = Vec::new();
        loop {
            self.drive();
            let bytes = self.end.bytes(stream);
            let count = bytes.len().min(most - said.len());
            said.extend(&bytes[..count]);
            self.end.wrote(stream, count);
            if count == 0 {
                self.drive();
                return said;
            }
        }
    }

    /// Our side lists a broadcast. Gives the stream, of which the peer read the TRACKS.
    fn list(&mut self, identity: Option<&str>) -> Stream {
        let pinned = identity.map(named);
        let stream = self.end.list("a", pinned.as_ref()).unwrap();
        let said = self.read(stream, usize::MAX);
        assert_eq!(said, tracks("a", identity.unwrap_or(""), &[0]));
        stream
    }

    /// The peer asks for our tracks.
    fn ask(&mut self, request: &[u8]) -> Stream {
        let stream = self.end.accept(true).unwrap();
        self.say(stream, request);
        stream
    }

    fn news(&mut self, stream: Stream) -> Vec<(Listed, String)> {
        let mut news = Vec::new();
        while let Some(it) = self.end.listed(stream) {
            news.push((it, self.end.listed_name(stream).to_string()));
        }
        self.drive();
        news
    }

    fn end_of(&self, stream: Stream) -> Option<u32> {
        let mut ends = self.ended.iter().filter(|it| it.0 == stream.serial());
        let end = ends.next();
        assert!(ends.next().is_none(), "one stream ended twice");
        end.map(|it| it.1)
    }
}

fn plain() -> Info {
    Info::new()
}

#[test]
fn a_peer_tells_what_it_has() {
    let mut peer = Peer::new(SETUP);
    let stream = peer.list(Some("one"));
    // A message may come in pieces, and more than one at once.
    let said = [add("v"), about(0, 1, "v", DATAGRAMS), SYNCED.into()].concat();
    peer.say(stream, &said[..5]);
    assert_eq!((peer.listed, peer.news(stream)), (0, vec![]));
    peer.say(stream, &said[5..]);
    assert_eq!(peer.listed, 1);
    let datagrams = Listed::Datagrams {
        priority: 0,
        timescale: Some(1000),
    };
    let mut news = peer.news(stream);
    assert_eq!(news.pop().map(|it| it.0), Some(Listed::Synced));
    let both = [(Listed::Track(plain()), "v"), (datagrams, "v")];
    assert_eq!(news, both.map(|(it, name)| (it, name.to_string())));
    peer.say(stream, &[remove("v"), about(2, 1, "v", &[])].concat());
    // The same name may come again.
    peer.say(stream, &add("v"));
    assert_eq!(peer.listed, 2);
    let kinds: Vec<Listed> = peer.news(stream).into_iter().map(|it| it.0).collect();
    assert_eq!(
        kinds,
        [
            Listed::Removed(Kind::Track),
            Listed::Finished(Kind::Datagrams),
            Listed::Track(plain())
        ]
    );
    peer.end.fin(stream);
    peer.drive();
    assert_eq!(peer.news(stream).last().unwrap().0, Listed::Ended);
    // Nothing is left of it.
    assert_eq!(
        (peer.end_of(stream), peer.end.listed(stream)),
        (Some(0), None)
    );
    peer.end.fin(peer.setup);
    peer.drive();
    assert_eq!((peer.end.is_quiet(), peer.closed), (true, None));
}

/// What a track says of itself. `parity/wire` has moq-net say more than this publisher can.
#[test]
fn a_peer_tells_what_its_tracks_say_of_themselves() {
    let mut peer = Peer::new(SETUP);
    let stream = peer.list(None);
    let mut other = endpoint(Origin::new(8), Rights::all());
    let track = other.open_track().unwrap();
    let info = Info {
        priority: -2,
        ..plain()
    };
    assert!(other.publish("a", &named("one"), "v", info, track));
    let mut other = Peer::with(other, SETUP);
    let answer = other.ask(&tracks("a", "", &[0]));
    let said = other.read(answer, usize::MAX);
    assert!(said.ends_with(SYNCED));
    peer.say(stream, &said);
    let news: Vec<Listed> = peer.news(stream).into_iter().map(|it| it.0).collect();
    assert_eq!(news, [Listed::Track(info), Listed::Synced]);
}

#[test]
fn a_peer_that_lists_nonsense_is_cut_off() {
    let long = "x".repeat(100);
    let wrong: [(&[u8], Vec<Vec<u8>>); 13] = [
        (SETUP, vec![add("v"), add("v")]),
        (SETUP, vec![add("v"), remove("v"), remove("v")]),
        (SETUP, vec![remove("v")]),
        (SETUP, vec![finish("v")]),
        (SETUP, vec![finish(&long)]),
        // Another kind of track of that name.
        (SETUP, vec![add("v"), about(1, 1, "v", &[])]),
        (SETUP, vec![SYNCED.into(), SYNCED.into()]),
        (RESYNC, vec![SYNCED.into(), SYNCED.into()]),
        // It never said that it does this, or it had nothing to lose.
        (SETUP, vec![SYNCED.into(), INCOMPLETE.into()]),
        (RESYNC, vec![INCOMPLETE.into()]),
        (
            RESYNC,
            vec![SYNCED.into(), INCOMPLETE.into(), INCOMPLETE.into()],
        ),
        // There is no such message, or kind of track.
        (SETUP, vec![vec![3, 0]]),
        (SETUP, vec![about(0, 2, "v", INFO)]),
    ];
    for (setup, said) in wrong {
        let mut peer = Peer::new(setup);
        let stream = peer.list(None);
        let (last, first) = said.split_last().unwrap();
        peer.say(stream, &first.concat());
        assert_eq!(peer.news(stream).len(), first.len(), "{said:?}");
        assert_eq!(peer.closed, None, "{said:?}");
        peer.end.recv(stream, last);
        peer.drive();
        assert_eq!(peer.closed, Some(VIOLATION), "{said:?}");
        assert!(peer.news(stream).is_empty(), "{said:?}");
    }
}

/// A listing that ends within a message.
#[test]
fn a_peer_that_ends_too_early_is_cut_off() {
    let mut peer = Peer::new(SETUP);
    let stream = peer.list(None);
    let said = [add("v"), add("w")].concat();
    peer.say(stream, &said[..said.len() - 1]);
    peer.end.fin(stream);
    peer.drive();
    // What came before that is still told.
    assert_eq!(peer.closed, None);
    peer.end.listed(stream).unwrap();
    peer.drive();
    assert_eq!(peer.closed, Some(VIOLATION));
}

#[test]
fn a_peer_can_lose_count_and_find_it_again() {
    let mut peer = Peer::new(RESYNC);
    let stream = peer.list(None);
    let said = [add("v"), SYNCED.into(), INCOMPLETE.into(), remove("v")];
    peer.say(stream, &said.concat());
    peer.say(
        stream,
        &[add("w"), SYNCED.into(), INCOMPLETE.into()].concat(),
    );
    let news: Vec<Listed> = peer.news(stream).into_iter().map(|it| it.0).collect();
    let track = Listed::Track(plain());
    let wanted = [
        track,
        Listed::Synced,
        Listed::Incomplete,
        Listed::Removed(Kind::Track),
        track,
        Listed::Synced,
        Listed::Incomplete,
    ];
    assert_eq!((news, peer.closed), (wanted.into(), None));
}

/// Whether the peer may say TRACKS_INCOMPLETE is in its SETUP, so what follows has to wait for that.
#[test]
fn a_listing_may_come_before_the_setup() {
    for (setup, is_right) in [(RESYNC, true), (SETUP, false)] {
        let mut peer = Peer::new(&[]);
        let stream = peer.list(None);
        peer.say(
            stream,
            &[add("v"), SYNCED.into(), INCOMPLETE.into(), add("w")].concat(),
        );
        assert_eq!((peer.news(stream).len(), peer.closed), (2, None));
        let setup_stream = peer.setup;
        peer.say(setup_stream, setup);
        if is_right {
            assert_eq!(peer.news(stream).len(), 2);
        } else {
            assert_eq!(peer.closed, Some(VIOLATION));
        }
    }
}

/// A listing past its limits is given up, and the session goes on.
#[test]
fn a_peer_can_list_only_so_much() {
    // The code of a stream that was given up for a reason of the session's.
    let origin = |tracks, names| Origin {
        tracks,
        names,
        ..Origin::new(7)
    };
    for origin in [origin(2, 1000), origin(1000, 20)] {
        let mut peer = Peer::with(endpoint(origin, Rights::all()), SETUP);
        let stream = peer.list(None);
        let other = peer.list(Some("one"));
        let (first, second) = ("x".repeat(10), "y".repeat(10));
        peer.say(stream, &[add(&first), add(&second)].concat());
        // What was removed counts no more.
        peer.say(
            stream,
            &[remove(&first), about(0, 1, &second, DATAGRAMS)].concat(),
        );
        assert_eq!(peer.news(stream).len(), 4);
        peer.end.recv(stream, &add("z"));
        peer.drive();
        let news: Vec<Listed> = peer.news(stream).into_iter().map(|it| it.0).collect();
        let [Listed::Refused(code)] = news[..] else {
            panic!("{news:?}")
        };
        assert_eq!((peer.end_of(stream), peer.closed), (Some(code), None));
        // Another one has its own.
        peer.say(other, &add("z"));
        assert_eq!(peer.news(other).len(), 1);
    }
}

/// An application that reads nothing holds back the peer, and then gets all.
#[test]
fn an_unread_listing_holds_back_the_peer() {
    // More than an inbox holds. Miri has fewer names, which are longer.
    let (count, len) = if cfg!(miri) { (200, 500) } else { (20_000, 0) };
    let name = |it: usize| format!("track{it:0>len$}");
    // By default it takes 1,000 tracks, which need no second read.
    let origin = Origin {
        tracks: 20_000,
        names: 1 << 20,
        ..Origin::new(7)
    };
    let mut peer = Peer::with(endpoint(origin, Rights::all()), SETUP);
    let stream = peer.list(None);
    let said: Vec<u8> = (0..count).flat_map(|it| add(&name(it))).collect();
    let mut sent = peer.end.recv(stream, &said);
    peer.drive();
    sent += peer.end.recv(stream, &said[sent..]);
    peer.drive();
    peer.reads.clear();
    assert!(sent < 140_000 && peer.end.held() < 100_000, "{sent}");
    // It isn't asked again and again for what it can't take.
    assert_eq!(peer.end.recv(stream, &said[sent..]), 0);
    peer.drive();
    assert!(peer.reads.is_empty());
    let mut names = Vec::new();
    while names.len() < count {
        let news = peer.news(stream);
        assert!(!news.is_empty(), "{} came", names.len());
        names.extend(news.into_iter().map(|it| it.1));
        if sent < said.len() {
            assert!(!std::mem::take(&mut peer.reads).is_empty(), "{sent}");
            sent += peer.end.recv(stream, &said[sent..]);
            peer.drive();
        }
    }
    let wanted = (0..count).map(name);
    assert!(names.into_iter().eq(wanted));
}

#[test]
fn a_peer_can_refuse_or_reset() {
    let mut peer = Peer::new(SETUP);
    let stream = peer.list(None);
    peer.end.reset(stream, NOT_FOUND);
    peer.drive();
    assert_eq!(peer.listed, 1);
    assert_eq!(peer.news(stream)[0].0, Listed::Refused(NOT_FOUND));
    // What was read before a reset is told, and what follows is lost.
    let stream = peer.list(None);
    peer.say(stream, &[add("v"), add("w")].concat());
    peer.end.reset(stream, 9);
    peer.drive();
    let news: Vec<Listed> = peer.news(stream).into_iter().map(|it| it.0).collect();
    assert_eq!(news, [Listed::Track(plain()), Listed::Refused(9)]);
    assert_eq!(peer.closed, None);
}

#[test]
fn an_application_can_stop_listing() {
    for is_read in [false, true] {
        let mut peer = Peer::new(SETUP);
        let stream = peer.list(None);
        peer.say(stream, &[add("v"), add("w")].concat());
        if is_read {
            peer.news(stream);
        }
        let heard = peer.listed;
        peer.end.unlist(stream);
        peer.drive();
        assert_eq!((peer.end_of(stream), peer.listed), (Some(CANCEL), heard));
        assert_eq!(peer.end.listed(stream), None);
        // The peer may not know yet.
        peer.end.recv(stream, &add("x"));
        peer.end.reset(stream, CANCEL);
        peer.end.fin(peer.setup);
        peer.drive();
        assert_eq!((peer.end.is_quiet(), peer.closed), (true, None));
    }
}

/// The messages that our side says as tracks come and go.
#[test]
fn we_tell_what_we_have() {
    for setup in [SETUP, RESYNC] {
        let mut peer = Peer::new(setup);
        let (first, second) = (
            peer.end.open_track().unwrap(),
            peer.end.open_track().unwrap(),
        );
        assert!(peer.end.publish("a", &named("one"), "v", plain(), first));
        assert!(
            peer.end
                .publish_datagrams("a", &named("one"), "v", 0, Some(1000))
        );
        let stream = peer.ask(&tracks("a", "one", &[0]));
        let all = [add("v"), about(0, 1, "v", DATAGRAMS), SYNCED.into()];
        assert_eq!(peer.read(stream, usize::MAX), all.concat());
        assert!(peer.end.publish("a", &named("one"), "w", plain(), second));
        peer.end.finish_track(first);
        // It is there for as long as it is offered.
        assert_eq!(peer.read(stream, usize::MAX), add("w"));
        peer.end.unpublish(first);
        peer.end.close_track(second);
        assert!(peer.end.unpublish_datagrams("a", &named("one"), "v", true));
        assert!(!peer.end.unpublish_datagrams("a", &named("one"), "v", true));
        assert_eq!(
            peer.read(stream, usize::MAX),
            [finish("v"), remove("w"), about(2, 1, "v", &[])].concat()
        );
        // That was its last track, and it isn't announced.
        assert_eq!((peer.end_of(stream), peer.closed), (Some(0), None));
    }
}

/// A broadcast is there while it is announced, even without tracks. One that comes back is another one.
#[test]
fn we_tell_that_a_broadcast_ended() {
    let mut peer = Peer::new(SETUP);
    assert!(peer.end.announce("a", &named("one"), 1));
    let stream = peer.ask(&tracks("a", "one", &[0]));
    assert_eq!(peer.read(stream, usize::MAX), SYNCED);
    assert!(peer.end.announce("a", &named("one"), 2));
    peer.drive();
    assert_eq!(peer.end_of(stream), None);
    assert!(peer.end.unannounce("a", &named("one")));
    assert!(peer.end.announce("a", &named("one"), 3));
    peer.drive();
    assert_eq!(peer.end_of(stream), Some(0));
}

#[test]
fn we_tell_that_we_lost_count() {
    for setup in [SETUP, RESYNC] {
        let mut peer = Peer::new(setup);
        let is_known = setup == RESYNC;
        let marker = |it: &'static [u8]| if is_known { it } else { &[] };
        assert!(!peer.end.set_complete("a", &named("one"), false));
        assert!(peer.end.announce("a", &named("one"), 1));
        assert!(peer.end.set_complete("a", &named("one"), false));
        let stream = peer.ask(&tracks("a", "", &[0]));
        // Nobody may think that there are no tracks.
        assert_eq!(peer.read(stream, usize::MAX), []);
        assert!(
            peer.end
                .publish_datagrams("a", &named("one"), "v", 0, Some(1000))
        );
        assert!(peer.end.set_complete("a", &named("one"), true));
        let all = [&about(0, 1, "v", DATAGRAMS)[..], SYNCED].concat();
        assert_eq!(peer.read(stream, usize::MAX), all);
        assert!(peer.end.set_complete("a", &named("one"), false));
        assert_eq!(peer.read(stream, usize::MAX), marker(INCOMPLETE));
        assert!(peer.end.unpublish_datagrams("a", &named("one"), "v", false));
        assert_eq!(peer.read(stream, usize::MAX), about(1, 1, "v", &[]));
        assert!(peer.end.set_complete("a", &named("one"), true));
        assert_eq!(peer.read(stream, usize::MAX), marker(SYNCED));
        // What came and went before the peer read any is no news.
        assert!(peer.end.set_complete("a", &named("one"), false));
        assert!(peer.end.set_complete("a", &named("one"), true));
        assert_eq!(peer.read(stream, usize::MAX), []);
    }
}

/// A peer that doesn't read has nothing pile up: what came and went meanwhile is never told, and SYNCED isn't put off by it.
#[test]
fn what_a_peer_never_read_is_forgotten() {
    let mut peer = Peer::new(SETUP);
    let (few, many) = if cfg!(miri) { (50, 60) } else { (100, 10_000) };
    let name = |it: usize| format!("{it:0>200}");
    for it in 0..few {
        assert!(
            peer.end
                .publish_datagrams("a", &named("one"), &name(it), 0, Some(1000))
        );
    }
    let stream = peer.ask(&tracks("a", "one", &[0]));
    // The stream holds the first of them.
    let held = peer.end.held();
    for it in few..many {
        assert!(
            peer.end
                .publish_datagrams("a", &named("one"), &name(it), 0, Some(1000))
        );
        peer.drive();
        assert!(
            peer.end
                .unpublish_datagrams("a", &named("one"), &name(it), it % 2 == 0)
        );
        peer.drive();
    }
    assert!(
        peer.end
            .publish_datagrams("a", &named("one"), "last", 0, Some(1000))
    );
    assert_eq!(peer.end.held(), held);
    let mut wanted: Vec<u8> = (0..few)
        .flat_map(|it| about(0, 1, &name(it), DATAGRAMS))
        .collect();
    wanted.extend(SYNCED);
    wanted.extend(about(0, 1, "last", DATAGRAMS));
    assert_eq!(peer.read(stream, usize::MAX), wanted);
}

/// A name that goes and comes again while the peer doesn't read is told as both. SYNCED waits only for what there was at first.
#[test]
fn a_name_that_comes_again_was_gone() {
    let mut peer = Peer::new(SETUP);
    let long = "x".repeat(4096);
    assert!(
        peer.end
            .publish_datagrams("a", &named("one"), &long, 0, Some(1000))
    );
    assert!(peer.end.announce("a", &named("one"), 1));
    let stream = peer.ask(&tracks("a", "one", &[0]));
    for _ in 0..3 {
        assert!(
            peer.end
                .unpublish_datagrams("a", &named("one"), &long, false)
        );
        assert!(
            peer.end
                .publish_datagrams("a", &named("one"), &long, 0, Some(1000))
        );
        peer.drive();
    }
    let said = peer.read(stream, usize::MAX);
    let first = about(0, 1, &long, DATAGRAMS);
    assert_eq!(
        said,
        [first.clone(), about(1, 1, &long, &[]), SYNCED.into(), first].concat()
    );
}

/// What a peer gets that asks for a listing.
#[test]
fn we_refuse_what_we_have_not() {
    let node = |id: u8| [id, 0];
    let relay = Origin {
        forwards: true,
        ..Origin::new(7)
    };
    for (origin, me) in [(Origin::new(7), None), (relay, Some(7))] {
        let requests = [
            (tracks("a", "", &[0]), None),
            (tracks("a", "one", &[0]), None),
            (tracks("a", "two", &[0]), Some(UNROUTABLE)),
            (tracks("b", "", &[0]), Some(UNROUTABLE)),
            // Only one that forwards has a name to be asked by.
            (
                tracks("a", "", &node(7)),
                me.map_or(Some(UNROUTABLE), |_| None),
            ),
            (tracks("a", "", &node(8)), Some(UNROUTABLE)),
            (tracks("a", "", &[7, 1]), Some(UNROUTABLE)),
        ];
        for (request, code) in requests {
            let mut peer = Peer::with(endpoint(origin, Rights::all()), SETUP);
            assert!(peer.end.announce("a", &named("one"), 1));
            let stream = peer.ask(&request);
            assert_eq!(peer.end_of(stream), code, "{request:?} to {me:?}");
            assert_eq!(peer.closed, None);
        }
    }
    // Whoever may not know hears the same of any.
    for path in ["a", "b"] {
        let mut peer = Peer::with(endpoint(Origin::new(7), Rights::none()), SETUP);
        assert!(peer.end.announce("a", &named("one"), 1));
        let stream = peer.ask(&tracks(path, "", &[0]));
        assert_eq!(peer.end_of(stream), Some(UNAUTHORIZED));
    }
}

/// A track is asked for by its broadcast too, and its info is what it was offered with.
#[test]
fn a_track_is_found_by_its_broadcast() {
    let mut peer = Peer::new(SETUP);
    let (old, new) = (
        peer.end.open_track().unwrap(),
        peer.end.open_track().unwrap(),
    );
    let info = |priority| Info {
        priority,
        ..plain()
    };
    assert!(peer.end.publish("a", &named("one"), "v", info(1), old));
    assert!(peer.end.publish("a", &named("two"), "v", info(2), new));
    assert!(peer.end.publish("a", &named("two"), "w", info(3), new));
    // Without an identity it is the newest that has the path.
    for (identity, name, priority) in [("", "v", 130), ("one", "v", 129), ("two", "w", 131)] {
        let stream = peer.ask(&request(
            6,
            "a",
            identity,
            &[0],
            &[&[1], name.as_bytes()].concat(),
        ));
        assert_eq!(peer.read(stream, usize::MAX), [6, priority, 0, 0, 0, 0, 0]);
    }
    let missing = [("one", NOT_FOUND), ("x", UNROUTABLE)];
    for (identity, code) in missing {
        let stream = peer.ask(&request(6, "a", identity, &[0], b"\x01w"));
        assert_eq!(peer.end_of(stream), Some(code));
    }
}

/// Without an identity, the newest of those that are announced has a path. If there is none, the newest has it.
#[test]
fn a_request_without_an_identity_gets_the_newest_announced() {
    let mut peer = Peer::new(SETUP);
    fn found(peer: &mut Peer) -> Option<u8> {
        let stream = peer.ask(&request(6, "a", "", &[0], b"\x01v"));
        match peer.end_of(stream) {
            Some(code) => {
                assert_eq!(code, NOT_FOUND);
                None
            }
            // The priority starts at 128.
            None => Some(peer.read(stream, usize::MAX)[1] - 128),
        }
    }
    let track = peer.end.open_track().unwrap();
    let info = |priority| Info {
        priority,
        ..plain()
    };
    let [one, two, three] = ["one", "two", "three"].map(named);
    assert!(peer.end.publish("a", &one, "v", info(1), track));
    assert_eq!(found(&mut peer), Some(1));
    assert!(peer.end.publish("a", &two, "v", info(2), track));
    assert_eq!(found(&mut peer), Some(2), "none is announced");
    assert!(peer.end.announce("a", &one, 1));
    assert_eq!(found(&mut peer), Some(1), "the other is still filled");
    assert!(peer.end.announce("a", &two, 1));
    assert_eq!(found(&mut peer), Some(2));
    assert!(peer.end.unannounce("a", &one));
    assert!(peer.end.announce("a", &one, 2));
    assert_eq!(found(&mut peer), Some(2), "it keeps its place");
    assert!(peer.end.announce("a", &three, 1));
    assert_eq!(found(&mut peer), None, "it has no track yet");
    for (gone, left) in [(&three, 2), (&two, 1), (&one, 2)] {
        assert!(peer.end.unannounce("a", gone));
        assert_eq!(found(&mut peer), Some(left));
    }
}

#[test]
fn a_newer_listing_takes_the_place_of_an_older_one() {
    let mut peer = Peer::new(SETUP);
    assert!(peer.end.announce("a", &named("one"), 1));
    assert!(peer.end.announce("b", &named("one"), 1));
    let first = peer.ask(&tracks("a", "", &[0]));
    let other = peer.ask(&tracks("b", "", &[0]));
    let second = peer.ask(&tracks("a", "one", &[0]));
    assert_eq!(peer.end_of(first), Some(CANCEL));
    // The peer opened this one before the next, which arrives first.
    let (late, early) = (
        peer.end.accept(true).unwrap(),
        peer.end.accept(true).unwrap(),
    );
    peer.say(early, &tracks("a", "", &[0]));
    assert_eq!(peer.end_of(second), Some(CANCEL));
    peer.say(late, &tracks("a", "", &[0]));
    assert_eq!(peer.end_of(late), Some(CANCEL));
    assert_eq!((peer.end_of(early), peer.end_of(other)), (None, None));
    assert_eq!(peer.read(early, usize::MAX), SYNCED);
}

/// Nothing follows a TRACKS, and a peer that ends its half wants no more.
#[test]
fn a_peer_asks_once() {
    let ask = |peer: &mut Peer| {
        assert!(peer.end.announce("a", &named("one"), 1));
        peer.ask(&tracks("a", "", &[0]))
    };
    let mut peer = Peer::new(SETUP);
    let stream = ask(&mut peer);
    peer.end.recv(stream, &[0]);
    peer.drive();
    assert_eq!(peer.closed, Some(VIOLATION));
    let ends: [fn(&mut Endpoint, Stream); 3] = [
        |end, stream| end.fin(stream),
        |end, stream| end.reset(stream, 9),
        |end, stream| end.stopped(stream, 9),
    ];
    for end in ends {
        let mut peer = Peer::new(SETUP);
        let stream = ask(&mut peer);
        end(&mut peer.end, stream);
        peer.drive();
        assert_eq!((peer.end_of(stream), peer.closed), (Some(CANCEL), None));
    }
}

/// Once the peer's rights end, it gets nothing more, not even what waited to be written.
#[test]
fn a_listing_ends_with_the_rights_to_it() {
    let mut peer = Peer::new(SETUP);
    assert!(peer.end.announce("a", &named("one"), 1));
    let stream = peer.ask(&tracks("a", "", &[0]));
    assert_eq!(peer.end.bytes(stream), SYNCED);
    let mut rights = Rights::none();
    assert!(rights.subscribe("a"));
    peer.end.permit(rights, None);
    peer.drive();
    assert_eq!(peer.end.bytes(stream), SYNCED, "it still may");
    peer.end.permit(Rights::none(), None);
    assert!(peer.end.bytes(stream).is_empty());
    peer.drive();
    assert_eq!(peer.end_of(stream), Some(UNAUTHORIZED));
}

/// It counts too if a track finished before it was offered, or while it wasn't.
#[test]
fn a_track_can_finish_before_it_is_offered() {
    let mut peer = Peer::new(SETUP);
    assert!(peer.end.announce("a", &named("one"), 1));
    let stream = peer.ask(&tracks("a", "", &[0]));
    let track = peer.end.open_track().unwrap();
    peer.end.finish_track(track);
    for name in ["v", "w"] {
        assert!(peer.end.publish("a", &named("one"), name, plain(), track));
        peer.end.unpublish(track);
        // Nobody read of it.
        assert_eq!(
            peer.read(stream, usize::MAX),
            SYNCED[..if name == "v" { 2 } else { 0 }]
        );
        assert!(peer.end.publish("a", &named("one"), name, plain(), track));
        assert_eq!(peer.read(stream, usize::MAX), add(name));
        peer.end.unpublish(track);
        assert_eq!(peer.read(stream, usize::MAX), finish(name));
    }
    assert!(peer.end.publish("a", &named("one"), "v", plain(), track));
    assert_eq!(peer.read(stream, usize::MAX), add("v"));
    peer.end.close_track(track);
    assert_eq!(peer.read(stream, usize::MAX), finish("v"));
}

/// A listing doesn't keep open a session that closes itself, and there is no new one.
#[test]
fn a_listing_holds_no_session_open() {
    let mut peer = Peer::new(SETUP);
    assert!(peer.end.announce("a", &named("one"), 1));
    let stream = peer.ask(&tracks("a", "", &[0]));
    let late = peer.end.accept(true).unwrap();
    // It has to know what the rest of a request is for.
    let track = peer.end.open_track().unwrap();
    assert!(peer.end.publish("a", &named("one"), "v", plain(), track));
    let info = peer.end.accept(true).unwrap();
    let request = request(6, "a", "", &[0], b"\x01v");
    peer.say(info, &request[..3]);
    peer.end.finish_session();
    peer.drive();
    assert_eq!(peer.closed, None, "a TRACK is under way");
    peer.say(late, &tracks("a", "", &[0]));
    assert_eq!(peer.end_of(late), Some(GOING_AWAY));
    assert_eq!(peer.end_of(stream), None);
    peer.end.reset(info, 9);
    peer.drive();
    assert_eq!(peer.closed, Some(0));
}

#[test]
fn some_tracks_cannot_be_offered() {
    let mut end = endpoint(Origin::new(7), Rights::all());
    let track = end.open_track().unwrap();
    let wrong = [
        Info {
            max_age: Some(3000),
            ..plain()
        },
        Info {
            timescale: Some(1),
            ..plain()
        },
        Info {
            is_compressed: true,
            ..plain()
        },
        Info {
            refresh_ratio: Some(1),
            ..plain()
        },
        Info {
            refresh_interval: Some(1),
            ..plain()
        },
    ];
    for info in wrong {
        assert!(
            !end.publish("a", &named("one"), "v", info, track),
            "{:?}",
            info.max_age
        );
    }
    assert!(!end.publish("a", &named("one"), &"x".repeat(4097), plain(), track));
    for (length, is_one) in [(0, false), (1, true), (256, true), (257, false)] {
        assert_eq!(Identity::named(&"x".repeat(length)).is_some(), is_one);
    }
    assert!(!end.publish_datagrams("a", &named("one"), "v", 0, Some(0)));
    assert!(!end.publish_datagrams("a", &named("one"), "v", 0, Some(u64::MAX)));
    for it in 0..128 {
        let name = format!("{it}");
        assert!(end.publish("a", &named("one"), &name, plain(), track));
        assert!(!end.publish("a", &named("one"), &name, plain(), track));
        assert!(end.publish_datagrams("a", &named("one"), &name, 0, None));
    }
    // That is as many as one broadcast has.
    assert!(!end.publish("a", &named("one"), "v", plain(), track));
    assert!(end.publish("a", &named("two"), "v", plain(), track));
    end.unpublish(track);
    assert!(end.publish("a", &named("one"), "v", plain(), track));
}
