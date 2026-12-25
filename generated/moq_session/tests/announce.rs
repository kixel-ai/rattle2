//! One endpoint, and a peer on its Announce Stream that is slow, says too much, has fewer rights than it had, or breaks the
//! protocol.

use moq_session::{
    Announced, Config, Endpoint, Event, Identity, Limits, Origin, Probing, RangeLimits, Rights,
    Stream, Token,
};

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

struct Counting;

thread_local! {
    /// The bytes that this thread holds.
    static HELD: Cell<usize> = const { Cell::new(0) };
}

// SAFETY: `System` does it all.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        HELD.set(HELD.get().wrapping_add(layout.size()));
        // SAFETY: As the caller promises.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, at: *mut u8, layout: Layout) {
        HELD.set(HELD.get().wrapping_sub(layout.size()));
        // SAFETY: As the caller promises.
        unsafe { System.dealloc(at, layout) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

/// Why the endpoint closes the connection.
const VIOLATION: u32 = 0x3;
const TOO_MANY: u32 = 0x7;
const TIMEOUT: u32 = 0x11;
const UNAUTHORIZED: u32 = 0x2;

/// The start of a stream with announcements, and a SETUP that says nothing.
const ANNOUNCE: &[u8] = &[3];
const SETUP: &[u8] = &[1, 1, 0];
const OK: &[u8] = &[6, 0];
/// The peer asks for all.
const ALL: &[u8] = &[5, 5, 0, 0, 1, 0, 1];

struct Peer {
    end: Endpoint,
    /// Our stream, and what the peer has read of it.
    ours: Stream,
    said: Vec<u8>,
    theirs: Stream,
    closed: Option<u32>,
    /// Our side finished its stream.
    has_finished: bool,
}

fn origin() -> Origin {
    Origin::new(7)
}

fn relay(id: u64) -> Origin {
    Origin {
        forwards: true,
        ..Origin::new(id)
    }
}

/// What a relay says in its SETUP.
fn setup_of_relay() -> Vec<u8> {
    let mut other = endpoint(relay(8), Rights::all());
    loop {
        if let Event::Write(stream) = other.next() {
            let bytes = other.bytes(stream);
            if bytes[0] == SETUP[0] {
                return bytes.to_vec();
            }
        }
    }
}

fn endpoint(origin: Origin, rights: Rights) -> Endpoint {
    let config = Config {
        limits: Limits {
            streams: 256,
            groups: 32,
        },
        ranges: RangeLimits::new(),
        is_client: true,
        takes_tokens: false,
        probing: Probing::None,
        origin,
    };
    Endpoint::with_config(1 << 16, 256, 16, config, rights, None, None)
}

fn named(text: &str) -> Identity {
    Identity::named(text).unwrap()
}

/// A claim that takes the next ID, whose path starts with so many segments of the one before it.
fn start(keep: u8, path: &str, identity: &str) -> Vec<u8> {
    let mut body = vec![u8::from(keep > 0), keep, path.len() as u8];
    body.extend(path.as_bytes());
    body.push(identity.len() as u8);
    body.extend(identity.as_bytes());
    // It wasn't minted, and this is its first run. It costs nothing, and its priority is the default.
    body.extend([0, 1, 0, 0, 0, 128, 0]);
    let mut msg = vec![0, body.len() as u8];
    msg.extend(body);
    msg
}

impl Peer {
    /// The peer said its SETUP and opened its Announce Stream.
    fn new(origin: Origin) -> Peer {
        Peer::with_setup(endpoint(origin, Rights::all()), SETUP)
    }

    fn with_setup(mut end: Endpoint, said: &[u8]) -> Peer {
        let mut opened = Vec::new();
        loop {
            match end.next() {
                Event::Open { stream, .. } => opened.push(stream),
                Event::Idle => break,
                _ => {}
            }
        }
        let setup = end.accept(false).unwrap();
        assert_eq!(end.recv(setup, said), said.len());
        end.fin(setup);
        let theirs = end.accept(false).unwrap();
        let mut peer = Peer {
            end,
            ours: opened[1],
            said: Vec::new(),
            theirs,
            closed: None,
            has_finished: false,
        };
        peer.say(ANNOUNCE);
        // A relay asks for all at once, if it may.
        let said = peer.read();
        assert!(
            said == ANNOUNCE || said == [ANNOUNCE, ALL].concat(),
            "{said:?}"
        );
        peer
    }

    fn drive(&mut self) {
        loop {
            match self.end.next() {
                Event::Idle => return,
                Event::Close(code) => assert_eq!(self.closed.replace(code), None),
                Event::Finish(stream) if stream.serial() == self.ours.serial() => {
                    assert!(!std::mem::replace(&mut self.has_finished, true));
                }
                _ => {}
            }
        }
    }

    fn say(&mut self, bytes: &[u8]) {
        assert_eq!(self.end.recv(self.theirs, bytes), bytes.len());
        self.drive();
    }

    /// Reads all that our side says, and gives it.
    fn read(&mut self) -> Vec<u8> {
        self.drive();
        let before = self.said.len();
        loop {
            let bytes = self.end.bytes(self.ours);
            let count = bytes.len();
            self.said.extend(bytes);
            self.end.wrote(self.ours, count);
            self.drive();
            if count == 0 {
                return self.said[before..].to_vec();
            }
        }
    }

    /// Our side asks what it may do, on a stream of its own.
    fn present(&mut self) -> (Token, Stream) {
        let token = self.end.present(b"").unwrap();
        loop {
            match self.end.next() {
                Event::Open {
                    stream,
                    is_bidi: true,
                    ..
                } => return (token, stream),
                Event::Idle => panic!("it asks nothing"),
                _ => {}
            }
        }
    }

    /// The endpoint wants all and asked for it, and the peer allowed that.
    fn wants_all(&mut self) {
        assert!(self.end.want(""));
        assert_eq!(self.read(), ALL);
        self.say(OK);
    }
}

/// These messages, each with its type and its body.
fn messages(mut said: &[u8]) -> Vec<(u8, &[u8])> {
    let mut messages = Vec::new();
    while let [kind, first, rest @ ..] = said {
        // Lengths of one byte, or of two.
        let (len, rest) = match (first, rest) {
            (0..128, rest) => (usize::from(*first), rest),
            (128..192, [second, rest @ ..]) => {
                (usize::from(first - 128) << 8 | usize::from(*second), rest)
            }
            _ => panic!("a length that starts with {first}"),
        };
        messages.push((*kind, &rest[..len]));
        said = &rest[len..];
    }
    messages
}

/// The types of these messages.
fn types(said: &[u8]) -> Vec<u8> {
    messages(said).iter().map(|it| it.0).collect()
}

#[test]
fn a_peer_that_reads_nothing_is_cut_off() {
    let mut peer = Peer::new(origin());
    assert!(peer.end.announce("a", &named("one"), 1));
    peer.say(ALL);
    assert_eq!(peer.end.due(), 10_000);
    peer.end.advance(5000);
    // What comes later doesn't make it longer.
    assert!(peer.end.announce("b", &named("one"), 1));
    peer.end.advance(9_999);
    peer.drive();
    assert_eq!((peer.end.due(), peer.closed), (10_000, None));
    peer.end.advance(10_000);
    peer.drive();
    assert_eq!(peer.closed, Some(TIMEOUT));
}

/// It gets a byte every nine seconds.
#[test]
fn a_peer_that_reads_slowly_is_not() {
    let mut peer = Peer::new(origin());
    assert!(peer.end.announce("a", &named("one"), 1));
    peer.say(ALL);
    let mut now = 0;
    while !peer.end.bytes(peer.ours).is_empty() {
        peer.end.advance(now);
        peer.drive();
        peer.said.push(peer.end.bytes(peer.ours)[0]);
        peer.end.wrote(peer.ours, 1);
        peer.drive();
        now += 9000;
    }
    assert_eq!(peer.closed, None, "{now}");
    // OK, the claim, and that this was all.
    assert_eq!(types(&peer.said[ANNOUNCE.len()..]), [6, 0, 4]);
    assert_eq!(peer.end.due(), u64::MAX);
    assert!(now > 150_000, "{now}");
}

/// What waits for the peer grows with what there is, and not with how often it changed.
#[test]
fn changes_that_a_peer_never_read_are_gone() {
    let mut peer = Peer::new(origin());
    peer.say(ALL);
    let ended = "y".repeat(100);
    let kept = "x".repeat(100);
    let count = if cfg!(miri) { 10 } else { 2000 };
    for epoch in 1..count {
        assert!(peer.end.announce(&kept, &named("one"), epoch));
        assert!(peer.end.announce(&ended, &named("two"), epoch));
        assert!(peer.end.unannounce(&ended, &named("two")));
        peer.drive();
    }
    let held = peer.end.held();
    assert!(held < 1 << 14, "{held}");
    let said = peer.read();
    assert!(said.len() < 1 << 15, "{}", said.len());
    // Whoever reads it all knows what there is now.
    let mut reader = Peer::new(origin());
    assert!(reader.end.want(""));
    assert_eq!(reader.read(), ALL);
    reader.say(&said);
    let mut shown = Vec::new();
    while let Some(Announced::Live { epoch, .. }) = reader.end.announced() {
        shown.push((reader.end.path().to_owned(), epoch));
    }
    assert_eq!((shown, reader.closed), (vec![(kept, count - 1)], None));
}

#[test]
fn a_peer_may_announce_only_so_much() {
    let few = Origin {
        claims: 3,
        ..origin()
    };
    let short = Origin {
        bytes: 30,
        ..origin()
    };
    for origin in [few, short] {
        let mut peer = Peer::new(origin);
        peer.wants_all();
        // A few bytes name a path of ten.
        for path in ["01234567/a", "b", "c"] {
            peer.say(&start(u8::from(path.len() == 1), path, "one"));
            assert_eq!(peer.closed, None, "{path}");
        }
        let mut shown = Vec::new();
        while let Some(Announced::Live { epoch: 1, .. }) = peer.end.announced() {
            shown.push(peer.end.path().to_owned());
        }
        assert_eq!(peer.closed, None);
        assert_eq!(shown.len(), 3, "{shown:?}");
        // One that ends makes room for another.
        peer.say(&[1, 2, 0, 0]);
        peer.say(&start(1, "d", "one"));
        assert_eq!(peer.closed, None);
        peer.say(&start(1, "e", "one"));
        assert_eq!(peer.closed, Some(TOO_MANY));
        // Nothing leads to them any more.
        while let Some(news) = peer.end.announced() {
            assert!(matches!(news, Announced::Lost | Announced::Ended));
        }
    }
}

/// What a peer asks for has to fit in one ANNOUNCE_REQUEST, both what one edit adds and all that is in effect.
#[test]
#[cfg_attr(
    miri,
    ignore = "it takes eight minutes for so many bytes, and shorter requests run the same code"
)]
fn a_peer_may_ask_only_for_so_much() {
    // 100 prefixes of 200 bytes each, whose IDs count up. A number of three bytes starts with two ones.
    let ask = |more: bool, removes: std::ops::Range<u8>, first: u32| {
        let mut body = vec![u8::from(more), removes.len() as u8];
        body.extend(removes);
        body.push(100);
        for number in first..first + 100 {
            body.extend([0x80, 200]);
            body.extend(format!("{number:0200}").as_bytes());
            body.push(0);
        }
        let len = (body.len() as u32 | 0xc0_0000).to_be_bytes();
        [&[5], &len[1..], &body[..]].concat()
    };
    let mut peer = Peer::new(origin());
    for first in [0, 100, 200] {
        peer.say(&ask(false, 0..0, first));
        assert_eq!(types(&peer.read())[0], OK[0]);
        assert_eq!(peer.closed, None);
    }
    // As many go as come.
    peer.say(&ask(false, 0..100, 300));
    assert_eq!(types(&peer.read())[0], OK[0]);
    assert_eq!(peer.closed, None);
    peer.say(&ask(false, 0..0, 400));
    assert_eq!(peer.closed, Some(VIOLATION));

    // An edit in parts is cut off before it ends.
    let mut peer = Peer::new(origin());
    for first in [0, 100, 200] {
        peer.say(&ask(true, 0..0, first));
        assert_eq!(peer.closed, None);
    }
    peer.say(&ask(true, 0..0, 300));
    assert_eq!(peer.closed, Some(VIOLATION));
}

fn only(path: &str) -> Rights {
    let mut rights = Rights::none();
    assert!(rights.subscribe(path) && rights.publish(path));
    rights
}

/// The numbers that ends of claims are for.
fn ended(said: &[u8]) -> Vec<u8> {
    let messages = messages(said).into_iter();
    messages
        .map(|(kind, body)| {
            assert_eq!(kind, 1, "{said:?}");
            body[0]
        })
        .collect()
}

/// It hears at once that it may not have a broadcast any more, and again of those that it may have again.
#[test]
fn a_peer_hears_only_of_what_it_may_have() {
    let mut peer = Peer::new(origin());
    for path in ["a/b", "c"] {
        assert!(peer.end.announce(path, &named("one"), 1));
    }
    peer.say(ALL);
    assert_eq!(types(&peer.read()), [6, 0, 0, 4]);
    peer.end.permit(only("a"), Some(1000));
    assert_eq!(ended(&peer.read()), [1]);
    peer.end.advance(999);
    assert_eq!(peer.read(), []);
    assert_eq!(peer.end.due(), 1000);
    peer.end.advance(1000);
    assert_eq!(ended(&peer.read()), [0]);
    assert!(peer.end.announce("d", &named("one"), 1));
    assert_eq!(peer.read(), []);
    peer.end.permit(only("a/b"), None);
    assert_eq!(types(&peer.read()), [0]);
    peer.end.permit(Rights::all(), None);
    assert_eq!(types(&peer.read()), [0, 0]);
    assert_eq!(peer.closed, None);
}

/// Nor is anything taken from it that it may not publish, and it is there once it may.
#[test]
fn a_peer_may_announce_only_what_it_may_publish() {
    let mut peer = Peer::new(origin());
    peer.wants_all();
    peer.end.permit(only("a"), None);
    peer.say(&start(0, "a/b", "one"));
    peer.say(&start(0, "c", "one"));
    let heard = |peer: &mut Peer| {
        peer.drive();
        let news = peer.end.announced()?;
        Some((
            peer.end.path().to_owned(),
            matches!(news, Announced::Live { .. }),
        ))
    };
    assert_eq!(heard(&mut peer), Some(("a/b".into(), true)));
    assert_eq!(heard(&mut peer), None);
    peer.end.permit(only("c"), None);
    let mut both = [heard(&mut peer), heard(&mut peer)];
    both.sort();
    assert_eq!(
        both,
        [Some(("a/b".into(), false)), Some(("c".into(), true))]
    );
    peer.end.permit(Rights::none(), None);
    assert_eq!(heard(&mut peer), Some(("c".into(), false)));
    assert_eq!((heard(&mut peer), peer.closed), (None, None));
}

/// Our side neither asks for what the peer doesn't let it subscribe to, nor announces what it may not publish.
#[test]
fn we_go_by_what_the_peer_allows() {
    // The same rights both ways, for all or for a path. They last.
    let grants_all: &[u8] = &[0, 5, 1, 0, 1, 0, 0];
    let grants_a: &[u8] = &[0, 7, 1, 1, b'a', 1, 1, b'a', 0];
    let grants_nothing: &[u8] = &[1, 2, 2, 0];
    let mut peer = Peer::new(origin());
    for path in ["a", "c"] {
        assert!(peer.end.announce(path, &named("one"), 1));
        assert!(peer.end.want(path));
    }
    let asked = peer.read();
    assert_eq!(asked, [5, 9, 0, 0, 2, 1, b'a', 1, 1, b'c', 1]);
    peer.say(OK);
    peer.say(ALL);
    assert_eq!(types(&peer.read()), [6, 0, 0, 4]);
    let (token, stream) = peer.present();
    // Until it knows, it asks for all that it wants.
    assert_eq!(peer.read(), []);
    let says = |peer: &mut Peer, bytes: &[u8]| {
        assert_eq!(peer.end.recv(stream, bytes), bytes.len());
        let said = peer.read();
        // It answers the edit, if there was one.
        if types(&said).contains(&5) {
            peer.say(OK);
        }
        said
    };
    assert_eq!(says(&mut peer, grants_all), []);
    let mut said = types(&says(&mut peer, grants_a));
    said.sort_unstable();
    assert_eq!(said, [1, 5]);
    let mut said = types(&says(&mut peer, grants_all));
    said.sort_unstable();
    assert_eq!(said, [0, 5]);
    let mut said = types(&says(&mut peer, grants_nothing));
    said.sort_unstable();
    assert_eq!(said, [1, 1, 5]);
    // It asks no more, so it doesn't know, and leaves it to the peer again.
    peer.end.withdraw(token);
    let mut said = types(&peer.read());
    said.sort_unstable();
    assert_eq!(said, [0, 0, 5]);
    assert_eq!(peer.closed, None);
}

/// Two relays tell each other all. So one that has yet to say what the other may do waits with that, and so does one that has
/// yet to hear. If it may do some, the session ends.
#[test]
fn a_relay_waits_for_its_rights() {
    let grants_nothing: &[u8] = &[0, 3, 0, 0, 0];
    let grants_all: &[u8] = &[0, 5, 1, 0, 1, 0, 0];
    let grants_a: &[u8] = &[0, 7, 1, 1, b'a', 1, 1, b'a', 0];
    let new = |rights| {
        let end = endpoint(relay(7), rights);
        let mut peer = Peer::with_setup(end, &setup_of_relay());
        assert!(peer.end.announce("a", &named("one"), 1));
        peer.say(ALL);
        peer
    };
    // An OK, the route to itself with the claim and its floor, and that this was all.
    let told = [6, 7, 0, 3, 4];
    let mut peer = new(Rights::none());
    peer.end.permit(only("a"), None);
    assert_eq!(peer.read(), []);
    peer.end.permit(Rights::all(), None);
    let said = peer.read();
    assert!(said.starts_with(ALL));
    assert_eq!(types(&said[ALL.len()..]), told);
    // What it may do can't become less after that.
    peer.end.permit(only("a"), None);
    peer.drive();
    assert_eq!(peer.closed, Some(UNAUTHORIZED));

    for (grant, closed) in [(grants_all, None), (grants_a, Some(UNAUTHORIZED))] {
        let mut peer = new(Rights::none());
        let (_, stream) = peer.present();
        peer.end.permit(Rights::all(), None);
        assert_eq!(peer.read(), []);
        for grant in [grants_nothing, grant] {
            assert_eq!((peer.said.as_slice(), peer.closed), (ANNOUNCE, None));
            assert_eq!(peer.end.recv(stream, grant), grant.len());
            peer.read();
        }
        assert_eq!(peer.closed, closed);
        assert_eq!(peer.said.len() > ANNOUNCE.len(), closed.is_none());
    }
}

/// A relay that asks for all anew has forgotten what it was told, and hears it again.
#[test]
fn a_relay_can_ask_anew() {
    let end = endpoint(relay(7), Rights::all());
    let mut peer = Peer::with_setup(end, &setup_of_relay());
    assert!(peer.end.announce("a", &named("one"), 1));
    peer.say(ALL);
    let told = [6, 7, 0, 3, 4];
    assert_eq!(types(&peer.read()), told);
    for last in 0..3 {
        peer.say(&[5, 6, 0, 1, last, 1, 0, 1]);
        assert_eq!(types(&peer.read()), told);
    }
    // It hears of changes too.
    peer.end.unannounce("a", &named("one"));
    let said = types(&peer.read());
    assert!(said.contains(&1), "{said:?}");
    assert_eq!(peer.closed, None);
}

/// A number in the bytes that its size needs, up to 2^14.
fn number(it: u16) -> Vec<u8> {
    match it {
        0..128 => vec![it as u8],
        _ => (it | 0x8000).to_be_bytes().to_vec(),
    }
}

/// What a peer said and took back leaves nothing behind, even if nobody ever asks for the news.
#[test]
fn what_came_and_went_is_forgotten() {
    let (few, many) = if cfg!(miri) { (20, 60) } else { (100, 5000) };
    let grows = |peer: &mut Peer, act: &dyn Fn(&mut Peer, u16)| {
        (0..few).for_each(|it| act(peer, it));
        let before = HELD.get();
        (few..many).for_each(|it| act(peer, it));
        let after = HELD.get();
        assert_eq!(peer.closed, None);
        after.saturating_sub(before)
    };
    let path = |it: u16| format!("{it:0100}");

    let mut peer = Peer::new(origin());
    peer.wants_all();
    let claims = grows(&mut peer, &|peer, it| {
        let id = number(it);
        peer.say(&start(0, &path(it), "one"));
        peer.say(&[&[1, id.len() as u8 + 1], &id[..], &[0]].concat());
    });
    assert!(claims < 2000, "{claims}");
    assert_eq!(peer.end.announced(), None);

    // Its rights to ask, while an edit of ours has no answer.
    let mut peer = Peer::new(origin());
    let (_, stream) = peer.present();
    assert!(peer.end.want(""));
    assert_eq!(peer.read(), ALL);
    let grants = grows(&mut peer, &|peer, it| {
        let mut grant = vec![0, 0x80, 104, 0, 1, 100];
        grant.extend(path(it).as_bytes());
        grant.push(0);
        assert_eq!(peer.end.recv(stream, &grant), grant.len());
        peer.drive();
    });
    assert!(grants < 2000, "{grants}");
}

/// A claim above many prefixes that the peer asks for is held once for each, whether or not the peer reads.
#[test]
fn a_peer_may_ask_for_only_so_much_below_a_claim() {
    // Removes the prefixes with these IDs, and asks for these below "a".
    let edit = |remove: &[u8], add: std::ops::Range<u8>| {
        let mut body = vec![0, remove.len() as u8];
        body.extend(remove);
        body.push(add.len() as u8);
        for name in add {
            body.extend([3, b'a', b'/', b'0' + name, 0]);
        }
        [&[5, body.len() as u8][..], &body[..]].concat()
    };
    let origin = Origin {
        claims: 8,
        ..origin()
    };
    for reads in [true, false] {
        let mut peer = Peer::new(origin);
        // These lie in a prefix, so each is held once anyway.
        for name in 0..20 {
            assert!(peer.end.announce(&format!("a/1/{name}"), &named("one"), 1));
        }
        peer.say(&edit(&[], 0..4));
        assert!(peer.end.announce("a", &named("one"), 1));
        assert!(peer.end.unannounce("a", &named("one")));
        assert!(peer.end.announce("a", &named("one"), 2));
        peer.read();
        peer.say(&edit(&[], 4..8));
        peer.read();
        peer.say(&edit(&[0, 1], 8..9));
        assert_eq!(peer.closed, None);
        peer.read();
        // That makes 7, and then 9.
        peer.say(&edit(&[], b'a' - b'0'..b'c' - b'0'));
        if reads {
            peer.read();
        }
        assert_eq!(peer.closed, Some(TOO_MANY), "{reads}");
    }
    // So it is if the claim comes last. One of its identity that is closer to a prefix stands there instead.
    let mut peer = Peer::new(origin);
    peer.say(&edit(&[], 0..9));
    peer.read();
    assert!(peer.end.announce("a/1", &named("one"), 1));
    assert!(peer.end.announce("a", &named("one"), 1));
    peer.drive();
    assert_eq!(peer.closed, None);
    assert!(peer.end.unannounce("a/1", &named("one")));
    peer.drive();
    assert_eq!(peer.closed, Some(TOO_MANY));
}

/// What no peer sends that follows the protocol.
#[test]
fn a_peer_that_breaks_the_protocol_is_cut_off() {
    let claim = start(0, "a", "one");
    let ended: &[u8] = &[1, 2, 0, 0];
    let cases: [(&str, &[&[u8]]); 14] = [
        ("a type that there isn't", &[&[11, 0]]),
        ("an OK that answers nothing", &[OK]),
        ("a claim before any OK", &[&claim]),
        ("the end of a claim that there isn't", &[ended]),
        ("a claim that ends twice", &[&claim, ended, ended]),
        (
            "a change of a claim that ended",
            &[&claim, ended, &[2, 7, 0, 2, 0, 0, 0, 128, 0]],
        ),
        ("SYNCED for what wasn't asked", &[&[4, 1, 1]]),
        ("SYNCED twice", &[&[4, 1, 0], &[4, 1, 0]]),
        (
            "a route without a node",
            &[&[7, 8, 1, 9, 0, 1, 0, 128, 1, 0]],
        ),
        ("a floor without a route", &[&[3, 2, 0, 1]]),
        ("two edits at once", &[ALL, ALL]),
        ("a prefix in another", &[ALL, &[5, 6, 0, 0, 1, 1, b'a', 1]]),
        ("no such prefix to remove", &[&[5, 4, 0, 1, 5, 0]]),
        (
            "something between the parts of an edit",
            &[&[5, 5, 1, 0, 1, 0, 1], &claim],
        ),
    ];
    for (name, says) in cases {
        let mut peer = Peer::new(origin());
        // Two of them need no OK of the peer's.
        if !name.contains("any OK") && !name.contains("answers nothing") {
            peer.wants_all();
        }
        let (last, first) = says.split_last().unwrap();
        for msg in first {
            peer.say(msg);
            // An edit is over once our side answered it.
            if !name.contains("at once") {
                peer.read();
            }
            assert_eq!(peer.closed, None, "{name}");
        }
        let _ = peer.end.recv(peer.theirs, last);
        peer.drive();
        assert_eq!(peer.closed, Some(VIOLATION), "{name}");
    }
}

/// Neither side's stream can end but by its FIN, and there is one of each.
#[test]
fn only_a_whole_stream_can_end() {
    type Act = fn(&mut Peer);
    let acts: [(&str, Act); 5] = [
        ("a second stream", |peer| {
            let second = peer.end.accept(false).unwrap();
            peer.end.recv(second, ANNOUNCE);
        }),
        ("its reset", |peer| peer.end.reset(peer.theirs, 1)),
        ("a stop of ours", |peer| peer.end.stopped(peer.ours, 1)),
        ("an end in a message", |peer| {
            peer.say(&start(0, "b", "one")[..5]);
            peer.end.fin(peer.theirs);
        }),
        ("an end in an edit", |peer| {
            peer.say(&[5, 5, 1, 0, 1, 0, 1]);
            peer.end.fin(peer.theirs);
        }),
    ];
    for (name, act) in acts {
        let mut peer = Peer::new(origin());
        peer.wants_all();
        act(&mut peer);
        peer.drive();
        assert_eq!(peer.closed, Some(VIOLATION), "{name}");
    }
}

/// The peer leaves: what it announced is lost at once, and the connection goes on.
#[test]
fn a_peer_can_leave() {
    let mut peer = Peer::new(origin());
    peer.wants_all();
    peer.say(&start(0, "a", "one"));
    assert!(matches!(peer.end.announced(), Some(Announced::Live { .. })));
    assert!(!peer.end.is_synced("a"));
    peer.end.fin(peer.theirs);
    peer.drive();
    assert_eq!(peer.end.announced(), Some(Announced::Lost));
    let identity = peer.end.identity().unwrap();
    assert_eq!((peer.end.path(), identity.as_str()), ("a", "one"));
    assert!(!identity.is_minted());
    assert_eq!(peer.end.announced(), None);
    assert!(peer.end.is_synced("a"));
    // Whatever this side does from now on goes nowhere.
    assert!(peer.end.announce("b", &named("two"), 1));
    assert!(peer.end.want("c"));
    peer.end.leave();
    peer.drive();
    assert_eq!(peer.closed, None);
}

/// Two broadcasts of one path have the same text for an identity, but a session minted one. Whoever lists, offers or announces
/// what `announced` gave means just that one.
#[test]
fn a_minted_identity_stays_so() {
    let mut peer = Peer::new(origin());
    peer.wants_all();
    peer.say(ALL);
    peer.read();
    for is_minted in [0, 1] {
        let mut said = start(0, "a", "one");
        // The flag, and then the epoch, the cost, the priority and the rest.
        let at = said.len() - 7;
        said[at] = is_minted;
        peer.say(&said);
    }
    let mut identities = Vec::new();
    while let Some(it) = peer.end.announced() {
        assert!(matches!(it, Announced::Live { .. }));
        identities.push(peer.end.identity().unwrap());
    }
    assert_eq!(identities.len(), 2);
    assert_ne!(identities[0].is_minted(), identities[1].is_minted());

    let pinned = |identity: &Identity| {
        assert_eq!(identity.as_str(), "one");
        [&[3][..], b"one", &[u8::from(identity.is_minted())]].concat()
    };
    for (identity, name) in identities.iter().zip(["v", "w"]) {
        // A copy is the same.
        let identity = &identity.copy();
        let wanted = pinned(identity);
        let stream = peer.end.list("a", Some(identity)).unwrap();
        peer.drive();
        assert_eq!(
            peer.end.bytes(stream),
            [&[8, 8, 1, b'a'], &wanted[..], &[0]].concat()
        );
        assert!(peer.end.announce("b", identity, 1));
        let said = peer.read();
        assert!(said.windows(5).any(|it| it == wanted), "{said:?}");
        assert!(
            peer.end
                .publish_datagrams("b", identity, name, 0, Some(1000))
        );
        assert!(peer.end.set_complete("b", identity, false));
    }
    // The peer asks for each of ours.
    for (identity, name) in identities.iter().zip(["v", "w"]) {
        let ask = [&[8, 8, 1, b'b'], &pinned(identity)[..], &[0]].concat();
        let stream = peer.end.accept(true).unwrap();
        assert_eq!(peer.end.recv(stream, &ask), ask.len());
        peer.drive();
        // TRACKS_ADDED, a track of datagrams, and its name.
        let said = peer.end.bytes(stream);
        assert_eq!((said[0], &said[2..5]), (0, &[1, 1, name.as_bytes()[0]][..]));
    }
    // Neither takes away what the other has.
    assert!(
        !peer
            .end
            .unpublish_datagrams("b", &identities[0], "w", false)
    );
    for (identity, name) in identities.iter().zip(["v", "w"]) {
        assert!(peer.end.unpublish_datagrams("b", identity, name, false));
        assert!(peer.end.unannounce("b", identity));
        assert!(!peer.end.set_complete("b", identity, true), "it is over");
    }
    assert_eq!(peer.closed, None);
}

/// Our side leaves in the midst of an edit of the peer's. Nobody answers the rest of it.
#[test]
fn we_can_leave_in_an_edit() {
    let mut peer = Peer::new(origin());
    assert!(peer.end.want(""));
    assert_eq!(peer.read(), ALL);
    peer.say(&[5, 6, 1, 0, 1, 1, b'a', 1]);
    peer.end.leave();
    assert_eq!(peer.read(), []);
    assert!(peer.has_finished);
    peer.say(&[5, 6, 0, 0, 1, 1, b'b', 1]);
    peer.say(OK);
    assert_eq!(peer.closed, None);
}

/// The peer finishes its stream and hasn't read all of our edit. It gets the rest, and then our side can leave.
#[test]
fn a_peer_can_leave_in_our_edit() {
    let mut peer = Peer::new(origin());
    let wants: Vec<String> = (0..9).map(|it| it.to_string().repeat(1000)).collect();
    for want in &wants {
        assert!(peer.end.want(want));
    }
    peer.drive();
    peer.end.fin(peer.theirs);
    peer.drive();
    peer.end.leave();
    let said = peer.read();
    let messages = messages(&said);
    // Each says whether there is more.
    let more: Vec<_> = messages.iter().map(|it| (it.0, it.1[0])).collect();
    assert_eq!(more, [(5, 1), (5, 1), (5, 0)]);
    assert_eq!((peer.closed, peer.has_finished), (None, true));
}

/// So it is with claims that go through a relay: their floor follows.
#[test]
fn a_peer_can_leave_in_a_batch() {
    let end = endpoint(relay(7), Rights::all());
    let mut peer = Peer::with_setup(end, &setup_of_relay());
    let count = 9;
    for path in 0..count {
        assert!(
            peer.end
                .announce(&path.to_string().repeat(1000), &named("one"), 1)
        );
    }
    peer.say(ALL);
    peer.end.fin(peer.theirs);
    peer.drive();
    peer.end.leave();
    let said = types(&peer.read());
    let claims = said.iter().filter(|it| **it == 0).count();
    assert_eq!((claims, said.last()), (count, Some(&3)), "{said:?}");
    assert_eq!((peer.closed, peer.has_finished), (None, true));
}

/// Its messages may come in any pieces, and before its SETUP.
#[test]
fn a_peer_can_say_it_in_any_pieces() {
    let mut said = ANNOUNCE.to_vec();
    said.extend(OK);
    said.extend(start(0, "a", "one"));
    said.extend(start(1, "b", "two"));
    said.extend([4, 1, 0]);
    let sizes = 1..said.len();
    for size in sizes.step_by(if cfg!(miri) { 9 } else { 1 }) {
        let mut end = endpoint(origin(), Rights::all());
        assert!(end.want(""));
        while !matches!(end.next(), Event::Idle) {}
        let theirs = end.accept(false).unwrap();
        for piece in said.chunks(size) {
            assert_eq!(end.recv(theirs, piece), piece.len());
            while !matches!(end.next(), Event::Idle) {}
        }
        assert_eq!(end.announced(), None);
        let setup = end.accept(false).unwrap();
        assert_eq!(end.recv(setup, SETUP), SETUP.len());
        while !matches!(end.next(), Event::Idle) {}
        for path in ["a", "a/b"] {
            assert!(matches!(end.announced(), Some(Announced::Live { .. })));
            assert_eq!(end.path(), path);
        }
        assert!(end.is_synced(""));
    }
}
