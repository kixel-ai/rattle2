//! A peer that asks for several ranges of our track, and changes them. `serve_cases` has any script of that, beside a model of what
//! it may expect. These are the limits, which no script gets to, and what an application sees.

use moq_session::{
    Config, Endpoint, Event, Group, Identity, Info, Limits, Origin, Probing, RangeLimits, Rights,
    Stream, Track, serve_cases, time_cases,
};

#[expect(dead_code, reason = "the comparison with moq-net uses the rest")]
mod session_wire;

use session_wire::{
    Anchor, Answer, Asked, Edge, Edit, Slice, Why, answers, slice, subscribe, update,
};

/// Whether to take few inputs, as Miri does and a build without optimizations. `snek test` sets the variable.
const IS_SMOKE: bool = cfg!(miri) || option_env!("SNEK_SMOKE").is_some();

const INTERNAL: u32 = 0x0;
const TOO_FAR_BEHIND: u32 = 0x5;
const NOT_SUPPORTED: u32 = 0x30;
const UNROUTABLE: u32 = 0x36;

/// How a stream ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Over {
    Fin,
    Reset(u32),
}

/// A stream that the publisher opened.
struct Given {
    stream: Stream,
    bytes: Vec<u8>,
    rank: (i8, i64),
    over: Option<Over>,
}

/// One subscription of the peer's.
struct Talk {
    stream: Stream,
    bytes: Vec<u8>,
    over: Option<Over>,
}

struct Peer {
    end: Endpoint,
    talks: Vec<Talk>,
    given: Vec<Given>,
    others: Vec<Event>,
    /// It doesn't read the groups' streams.
    is_stuck: bool,
    /// Nor what it is told of its subscriptions.
    is_deaf: bool,
}

fn config(limits: Limits, ranges: RangeLimits) -> Config {
    Config {
        limits,
        ranges,
        is_client: false,
        takes_tokens: false,
        probing: Probing::None,
        origin: Origin::new(7),
    }
}

const MANY: Limits = Limits {
    streams: 256,
    groups: 32,
};

impl Peer {
    fn new(config: Config) -> Peer {
        let mut end = Endpoint::with_config(1 << 24, 64, 10_000, config, Rights::all(), None, None);
        // Its SETUP, which says nothing.
        let setup = end.accept(false).unwrap();
        assert_eq!(end.recv(setup, &[1, 1, 0]), 3);
        let mut peer = Peer {
            end,
            talks: Vec::new(),
            given: Vec::new(),
            others: Vec::new(),
            is_stuck: false,
            is_deaf: false,
        };
        peer.drive();
        peer
    }

    /// A track of the broadcast `a`, with a frame in each of these groups.
    fn track(&mut self, name: &str, info: Info, keys: impl Iterator<Item = u64>) -> Track {
        let track = self.end.open_track().unwrap();
        let identity = Identity::named("i").unwrap();
        assert!(self.end.publish("a", &identity, name, info, track));
        for key in keys {
            self.put(track, key);
        }
        track
    }

    fn put(&mut self, track: Track, key: u64) {
        let group = self.end.begin(track, key).unwrap();
        assert_eq!(self.end.write(group, &key.to_be_bytes(), 0), Some(8));
        assert!(self.end.finish(group));
    }

    fn ask(&mut self, track: &str, ranges: &[Asked]) -> usize {
        let stream = self.end.accept(true).unwrap();
        self.talks.push(Talk {
            stream,
            bytes: Vec::new(),
            over: None,
        });
        let at = self.talks.len() - 1;
        self.say(at, &subscribe(at as u64, "a", track, ranges));
        at
    }

    fn change(&mut self, at: usize, edit: &Edit) {
        self.say(at, &update(edit));
    }

    fn say(&mut self, at: usize, bytes: &[u8]) {
        assert_eq!(self.end.recv(self.talks[at].stream, bytes), bytes.len());
        self.drive();
    }

    fn fin(&mut self, at: usize) {
        self.end.fin(self.talks[at].stream);
        self.drive();
    }

    fn take(end: &mut Endpoint, stream: Stream, into: &mut Vec<u8>) {
        loop {
            let bytes = end.bytes(stream);
            let count = bytes.len();
            into.extend(bytes);
            end.wrote(stream, count);
            if count == 0 {
                return;
            }
        }
    }

    fn drive(&mut self) {
        loop {
            match self.end.next() {
                Event::Idle => return,
                Event::Busy => {}
                Event::Open {
                    stream,
                    is_bidi: false,
                    priority,
                    order,
                } => self.given.push(Given {
                    stream,
                    bytes: Vec::new(),
                    rank: (priority, order),
                    over: None,
                }),
                Event::Priority {
                    stream,
                    priority,
                    order,
                } => {
                    let rank = &mut self.given(stream).unwrap().rank;
                    assert_ne!(*rank, (priority, order), "it says no news");
                    *rank = (priority, order);
                }
                Event::Write(stream) => {
                    let serial = stream.serial();
                    let talk = self
                        .talks
                        .iter_mut()
                        .find(|it| it.stream.serial() == serial);
                    if let Some(it) = talk {
                        if self.is_deaf {
                            continue;
                        }
                        Peer::take(&mut self.end, stream, &mut it.bytes);
                        continue;
                    }
                    let given = self
                        .given
                        .iter_mut()
                        .find(|it| it.stream.serial() == serial);
                    if let Some(it) = given.filter(|_| !self.is_stuck) {
                        Peer::take(&mut self.end, stream, &mut it.bytes);
                    }
                }
                Event::Finish(stream) => self.over(stream, Over::Fin),
                Event::Reset(stream, code) => self.over(stream, Over::Reset(code)),
                event => self.others.push(event),
            }
        }
    }

    fn given(&mut self, stream: Stream) -> Option<&mut Given> {
        self.given
            .iter_mut()
            .find(|it| it.stream.serial() == stream.serial())
    }

    fn over(&mut self, stream: Stream, how: Over) {
        if let Some(it) = self.given(stream) {
            it.over = Some(how);
        }
        let serial = stream.serial();
        for it in &mut self.talks {
            if it.stream.serial() == serial {
                it.over = Some(how);
            }
        }
    }

    /// The groups that a subscription got, in the order of their streams.
    fn slices(&self, at: usize) -> Vec<Slice> {
        self.given
            .iter()
            .filter(|it| it.bytes.first() == Some(&0))
            .filter_map(|it| slice(&it.bytes))
            .filter(|it| it.subscription == at as u64)
            .collect()
    }

    fn keys(&self, at: usize) -> Vec<u64> {
        self.slices(at).iter().map(|it| it.key).collect()
    }

    fn answers(&self, at: usize) -> Vec<Answer> {
        answers(&self.talks[at].bytes)
    }

    fn over_of(&self, at: usize) -> Option<Over> {
        self.talks[at].over
    }
}

/// Random scripts.
fn scripts(run: fn(&[u8]) -> u64) {
    // How many, and what their length is below.
    let (count, most) = if cfg!(miri) {
        (6, 40)
    } else if IS_SMOKE {
        (300, 120)
    } else {
        (5000, 120)
    };
    let mut state = 7u64;
    let mut next = || {
        // SplitMix64
        state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut it = state;
        it = (it ^ (it >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        it = (it ^ (it >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        it ^ (it >> 31)
    };
    let count = std::env::var("SCRIPTS").map_or(count, |it| it.parse().expect("a number"));
    for _ in 0..count {
        let script: Vec<u8> = (0..next() % most).map(|_| next() as u8).collect();
        assert_ne!(run(&script), 0, "{script:?}");
    }
}

/// Whatever is asked, changed, published and lost, each group gets one stream or one word, at the right time.
#[test]
fn any_script_is_served() {
    scripts(serve_cases);
}

/// The same on a track with times.
#[test]
fn any_script_with_times_is_served() {
    scripts(time_cases);
}

/// Every script of a few steps, of those that matter most, after these first bytes.
fn short_scripts(first: &[u8]) {
    // A new group, a gap before one, a late one, an end, an abort, a declared gap, more time, updates, and a slow reader.
    let steps: [&[u8]; 11] = [
        &[0, 1],
        &[0, 8],
        &[5, 1],
        &[4, 1],
        &[4, 0],
        &[6, 0x2c],
        &[7, 5],
        &[8, 1, 0, 33],
        &[8, 0x21, 9, 5, 0x14, 3, 0x22],
        &[10, 0],
        &[12, 8],
    ];
    let depth = if IS_SMOKE { 3 } else { 4 };
    for number in 0..steps.len().pow(depth) {
        let mut script = first.to_vec();
        let mut number = number;
        for _ in 0..depth {
            script.extend(steps[number % steps.len()]);
            number /= steps.len();
        }
        assert_ne!(serve_cases(&script), 0, "{script:?}");
    }
}

/// A history range and a live join that overlap, with few streams.
#[test]
#[cfg_attr(miri, ignore = "random scripts are enough")]
fn every_short_script_with_few_streams() {
    short_scripts(&[3, 0x23, 1, 6, 0, 4, 0x11, 0]);
}

/// The same with few groups at once.
#[test]
#[cfg_attr(miri, ignore = "random scripts are enough")]
fn every_short_script_with_few_groups() {
    short_scripts(&[2, 0x23, 1, 6, 0, 4, 0x11, 0]);
}

/// More ranges, and enough room for all.
#[test]
#[cfg_attr(miri, ignore = "random scripts are enough")]
fn every_short_script_with_room() {
    short_scripts(&[0, 0x43, 4, 0x12, 0, 9, 3, 3, 14, 0x35, 2]);
}

/// The peer asks for three ranges in its first bytes and for nothing more, so one round trip is enough for all.
#[test]
fn a_request_with_a_fin_gets_each_group_once() {
    let mut peer = Peer::new(config(MANY, RangeLimits::new()));
    let track = peer.track("v", Info::new(), 0..10);
    let ranges = [
        Asked::groups(0, 3),
        Asked::groups(2, 5),
        Asked::groups(8, 20),
    ];
    let at = peer.ask("v", &ranges);
    peer.fin(at);
    let edge = Edge::Largest(9, 0, true);
    let starts = [(0, 0), (1, 2), (2, 8)].map(|(id, key)| Answer::Start(id, Some(key), edge));
    assert_eq!(peer.answers(at), starts);
    assert_eq!(peer.keys(at), [0, 1, 2, 3, 4, 8, 9]);
    // The last one still wants what comes.
    assert_eq!(peer.over_of(at), None);
    peer.put(track, 10);
    peer.end.finish_track(track);
    peer.drive();
    assert_eq!(peer.keys(at), [0, 1, 2, 3, 4, 8, 9, 10]);
    assert_eq!(peer.answers(at)[3..], [Answer::End(11)]);
    assert_eq!(peer.over_of(at), Some(Over::Fin));
}

/// An update changes what is still to come, and says no START again.
#[test]
fn an_update_answers_what_it_adds() {
    let mut peer = Peer::new(config(MANY, RangeLimits::new()));
    let track = peer.track("v", Info::new(), 0..10);
    let at = peer.ask("v", &[Asked::groups(0, 2), Asked::groups(7, 9)]);
    assert_eq!(peer.keys(at), [0, 1, 7, 8]);
    let edit = Edit {
        remove: vec![0],
        add: vec![Asked::groups(1, 5)],
        retune: vec![(1, 5, false, None)],
        wanted: None,
    };
    peer.change(at, &edit);
    assert_eq!(peer.keys(at), [0, 1, 7, 8, 2, 3, 4]);
    let ids: Vec<u64> = peer
        .answers(at)
        .iter()
        .map(|it| match it {
            Answer::Start(id, _, _) => *id,
            it => panic!("{it:?}"),
        })
        .collect();
    assert_eq!(ids, [0, 1, 2]);
    // A group that got a stream gets no other one, also if its range comes again.
    let edit = Edit {
        remove: vec![1, 2],
        add: vec![Asked::ALL],
        ..Edit::default()
    };
    peer.change(at, &edit);
    peer.end.finish_track(track);
    peer.fin(at);
    let mut keys = peer.keys(at);
    keys.sort_unstable();
    assert_eq!(keys, Vec::from_iter(0..10));
    assert_eq!(peer.over_of(at), Some(Over::Fin));
}

fn live(max: Option<u64>) -> Asked {
    Asked {
        start: Anchor::Live(Some(0), max),
        ..Asked::ALL
    }
}

/// However a subscription ends, its ranges count no more.
#[test]
fn a_peer_has_so_many_ranges_at_once() {
    let ranges = |count: usize| vec![live(None); count];
    let ends = if cfg!(miri) { 1 } else { 20 };
    for limits in [
        RangeLimits {
            ranges: 4,
            bytes: 10_000,
        },
        // A live join takes 6 bytes.
        RangeLimits {
            ranges: 1000,
            bytes: 35,
        },
    ] {
        let mut peer = Peer::new(config(MANY, limits));
        peer.track("v", Info::new(), 0..1);
        // One range is always fine.
        for _ in 0..10 {
            let one = peer.ask("v", &ranges(1));
            assert_eq!(peer.answers(one).len(), 1);
        }
        for how in 0..ends * 4 {
            let gone = peer.track("gone", Info::new(), 0..1);
            let at = peer.ask("gone", &ranges(5));
            assert_eq!((peer.over_of(at), peer.answers(at).len()), (None, 5));
            let other = peer.ask("v", &ranges(3));
            assert_eq!(peer.over_of(other), Some(Over::Reset(NOT_SUPPORTED)));
            assert_eq!(peer.answers(other), []);
            match how % 4 {
                0 => peer.end.reset(peer.talks[at].stream, 1),
                1 => {
                    peer.end.finish_track(gone);
                    peer.fin(at);
                    assert_eq!(peer.over_of(at), Some(Over::Fin));
                }
                2 => {
                    // One more is too many.
                    let edit = Edit {
                        add: vec![live(None)],
                        ..Edit::default()
                    };
                    peer.change(at, &edit);
                    assert_eq!(peer.over_of(at), Some(Over::Reset(NOT_SUPPORTED)));
                }
                _ => {}
            }
            peer.end.close_track(gone);
            peer.drive();
            assert!(peer.over_of(at).is_some() || how % 4 == 0);
            peer.end.unpublish(gone);
        }
        // Fewer make room as well.
        let at = peer.ask("v", &ranges(5));
        let edit = Edit {
            remove: vec![0, 1, 2],
            ..Edit::default()
        };
        peer.change(at, &edit);
        let other = peer.ask("v", &ranges(3));
        assert_eq!((peer.over_of(at), peer.over_of(other)), (None, None));
    }
}

/// Where groups are far apart, and nobody says that none is between them, a subscription tells 4,096 runs of what it said apart. One
/// more ends it, and the peer may ask again.
#[test]
#[cfg_attr(miri, ignore = "it takes many groups")]
fn a_subscription_forgets_no_gap() {
    let mut peer = Peer::new(config(MANY, RangeLimits::new()));
    let track = peer.track("v", Info::new(), (0..4096).map(|it| 3 * it));
    let at = peer.ask("v", &[Asked::ALL]);
    assert_eq!(peer.keys(at).len(), 4096);
    // What joins a run is fine, also a group that comes late.
    peer.put(track, 1);
    peer.end.declare_gap(track, 2, 3);
    peer.put(track, 3 * 4095 + 1);
    peer.drive();
    assert_eq!(peer.keys(at)[4096..], [1, 3 * 4095 + 1]);
    assert_eq!(peer.answers(at)[1..], [Answer::Lost(Why::Skip, 2, 3)]);
    // That made room for one more, and the next one is too many.
    peer.put(track, 20_000);
    peer.drive();
    assert_eq!(peer.over_of(at), None);
    peer.put(track, 30_000);
    peer.drive();
    assert_eq!(peer.over_of(at), Some(Over::Reset(TOO_FAR_BEHIND)));
    // Nothing was called lost that wasn't.
    assert_eq!(peer.answers(at).len(), 2);
    let at = peer.ask("v", &[Asked::groups(20_000, 30_001)]);
    let mut keys = peer.keys(at);
    keys.sort_unstable();
    assert_eq!(keys, [20_000, 30_000]);
}

/// A group gets too old for its live join while the peer doesn't read, just as what was said before took the last room. The peer
/// hears of it once there is room again.
#[test]
#[cfg_attr(miri, ignore = "it fills a stream many times")]
fn a_late_group_is_named_once_there_is_room() {
    let limits = Limits { groups: 1, ..MANY };
    // One of these takes the last room for a word of 64 bytes, and nothing after it does.
    for more in 0..12 {
        let mut peer = Peer::new(config(limits, RangeLimits::new()));
        // The first group has the only stream, and never gets too old.
        let track = peer.track("v", Info::new(), 0..1);
        peer.is_stuck = true;
        let first = Asked::groups(0, 1);
        let at = peer.ask("v", &[live(Some(1000)), first]);
        peer.put(track, 1);
        peer.put(track, 2);
        peer.is_deaf = true;
        // An answer to each update fills the stream. It holds 8,192 bytes, and nothing starts without room for two words.
        let stream = peer.talks[at].stream;
        let mut newest = 1;
        while peer.end.bytes(stream).len() < 8192 - 128 - 13 {
            let edit = Edit {
                remove: vec![newest],
                add: vec![first],
                ..Edit::default()
            };
            peer.change(at, &edit);
            newest += 1;
        }
        // Large keys make long words, so that a few fill what is left.
        for key in 0..more {
            let key = (1 << 40) + 2 * key;
            peer.end.declare_gap(track, key, key + 1);
        }
        peer.end.advance(1500);
        peer.drive();
        peer.is_deaf = false;
        Peer::take(&mut peer.end, stream, &mut peer.talks[at].bytes);
        peer.drive();
        let is_named = |it: &Answer| matches!(it, Answer::Lost(Why::Old(_), 1, 2));
        assert!(peer.answers(at).iter().any(is_named), "{more}");
    }
}

/// The peer reads no group's stream, and the open ones are all that there may be. A range that an update adds gets its answer all the
/// same, or else both sides may wait for each other.
#[test]
fn no_answer_waits_for_a_stream() {
    let full = Limits { groups: 1, ..MANY };
    let crowded = Limits { streams: 8, ..MANY };
    for limits in [full, crowded] {
        let mut peer = Peer::new(config(limits, RangeLimits::new()));
        let track = peer.track("v", Info::new(), 0..20);
        peer.is_stuck = true;
        let at = peer.ask("v", &[Asked::groups(0, 10)]);
        let count = peer.given.len();
        let edit = Edit {
            add: vec![Asked::groups(12, 15), Asked::groups(25, 30)],
            ..Edit::default()
        };
        peer.change(at, &edit);
        let starts = |peer: &Peer| -> Vec<(u64, Option<u64>)> {
            let start = |it: &Answer| match it {
                Answer::Start(id, start, _) => (*id, *start),
                it => panic!("{it:?}"),
            };
            peer.answers(at).iter().map(start).collect()
        };
        assert_eq!(starts(&peer), [(0, Some(0)), (1, Some(12))]);
        // The last one is ahead of the track until its first group comes, for which there is no stream either.
        peer.put(track, 25);
        peer.drive();
        assert_eq!(starts(&peer)[2..], [(2, Some(25))]);
        assert_eq!(peer.given.len(), count);
        // Once the peer reads, it gets all of them.
        peer.is_stuck = false;
        for it in &mut peer.given {
            Peer::take(&mut peer.end, it.stream, &mut it.bytes);
        }
        peer.drive();
        let mut keys = peer.keys(at);
        keys.sort_unstable();
        assert_eq!(keys, Vec::from_iter((0..10).chain(12..15).chain([25])));
    }
}

/// A group that waits for a stream and one that has it are ranked by one rule, so none of them ever wants the place of another
/// that went first. moq-net had two, by which two groups could trade places for good: https://github.com/moq-dev/moq/pull/13488
#[test]
fn one_rule_ranks_all_groups() {
    let asked = |priority, is_ascending, from, end| Asked {
        priority,
        is_ascending,
        ..Asked::groups(from, end)
    };
    let cases = [
        vec![asked(0, true, 0, 12), asked(0, false, 4, 20)],
        vec![asked(1, false, 0, 12), asked(0, true, 4, 20)],
        vec![
            asked(-3, true, 8, 20),
            asked(-3, true, 0, 10),
            asked(-4, false, 0, 20),
        ],
        vec![
            asked(0, false, 0, 6),
            asked(0, false, 3, 20),
            asked(5, true, 7, 9),
        ],
    ];
    for ranges in cases {
        for groups in [1, 2, 5] {
            let mut peer = Peer::new(config(Limits { groups, ..MANY }, RangeLimits::new()));
            peer.track("v", Info::new(), 0..20);
            peer.drive();
            peer.is_stuck = true;
            // What isn't a group's.
            let others = peer.given.len();
            let at = peer.ask("v", &ranges);
            let mut last = None;
            for done in 0.. {
                let next = others + done;
                if next == peer.given.len() {
                    assert_eq!(done, 20, "{ranges:?} {groups}");
                    break;
                }
                assert!(peer.given.len() <= next + groups as usize);
                let rank = peer.given[next].rank;
                assert!(last.is_none_or(|it| rank < it), "{ranges:?} {groups}");
                last = Some(rank);
                let it = &mut peer.given[next];
                Peer::take(&mut peer.end, it.stream, &mut it.bytes);
                peer.drive();
            }
            let mut keys = peer.keys(at);
            keys.sort_unstable();
            assert_eq!(keys, Vec::from_iter(0..20));
        }
    }
}

/// An update may leave a stream nothing to send, as it starts behind the new end. It is over then, and doesn't wait for the group.
#[test]
fn an_update_ends_a_stream_that_starts_behind_its_new_end() {
    let mut peer = Peer::new(config(MANY, RangeLimits::new()));
    let track = peer.track("v", Info::new(), 0..0);
    let group = peer.end.begin(track, 0).unwrap();
    let from = |start| Asked {
        start: Anchor::At(0, start),
        ..Asked::ALL
    };
    let at = peer.ask("v", &[from(3)]);
    assert_eq!(peer.keys(at), [0]);
    assert_eq!(peer.given.last().unwrap().over, None);
    let edit = Edit {
        remove: vec![0],
        add: vec![Asked {
            end: Anchor::At(0, 2),
            ..from(0)
        }],
        ..Edit::default()
    };
    peer.change(at, &edit);
    assert_eq!(peer.given.last().unwrap().over, Some(Over::Fin));
    let slices = peer.slices(at);
    assert_eq!((slices[0].frames.len(), slices[0].end), (0, None));
    assert!(peer.end.finish(group));
}

/// A peer that breaks a rule while a group's time runs leaves nothing to wait for, or a driver that ends the session would never
/// sleep.
#[test]
fn nothing_is_due_in_a_closed_session() {
    let mut peer = Peer::new(config(MANY, RangeLimits::new()));
    let track = peer.track("v", Info::new(), 0..1);
    let at = peer.ask("v", &[live(Some(1000))]);
    let group = peer.end.begin(track, 1).unwrap();
    assert_eq!(peer.end.write(group, &[1], 1), Some(1));
    peer.drive();
    peer.put(track, 2);
    peer.drive();
    assert_ne!(peer.end.due(), u64::MAX);
    // It has no such range.
    let edit = Edit {
        remove: vec![7],
        ..Edit::default()
    };
    peer.change(at, &edit);
    assert!(matches!(peer.others.last(), Some(Event::Close(_))));
    peer.end.advance(5000);
    peer.drive();
    assert!(peer.end.due() > 5000);
}

/// The application hears that a subscriber wants a new group, unless its track never makes one for that.
#[test]
fn a_subscriber_asks_for_a_new_group() {
    for makes_one in [true, false] {
        let mut peer = Peer::new(config(MANY, RangeLimits::new()));
        let info = Info {
            refresh_ratio: makes_one.then_some(1),
            ..Info::new()
        };
        let track = peer.track("v", info, 0..3);
        let wanted = |peer: &mut Peer| -> Vec<u64> {
            let mut all = Vec::new();
            for it in std::mem::take(&mut peer.others) {
                if let Event::Wanted { track: it, group } = it {
                    assert_eq!(it.serial(), track.serial());
                    all.push(group);
                }
            }
            all
        };
        // Whoever has the history needs none.
        let at = peer.ask("v", &[Asked::ALL]);
        assert_eq!(wanted(&mut peer), [0; 0]);
        for (group, is_new) in [(1, false), (2, false), (3, true), (9, true)] {
            let edit = Edit {
                wanted: Some(group),
                ..Edit::default()
            };
            peer.change(at, &edit);
            let expected = vec![group; usize::from(is_new && makes_one)];
            assert_eq!(wanted(&mut peer), expected, "{group}");
        }
        // Whoever joins now, does.
        peer.ask("v", &[live(Some(0))]);
        assert_eq!(wanted(&mut peer), vec![3; usize::from(makes_one)]);
    }
}

/// A subscription of a track that the application drops ends with a code that says if the broadcast went with it.
#[test]
fn a_dropped_track_says_if_its_broadcast_is_there() {
    for (has_other, code) in [(true, INTERNAL), (false, UNROUTABLE)] {
        let mut peer = Peer::new(config(MANY, RangeLimits::new()));
        let track = peer.track("v", Info::new(), 0..3);
        if has_other {
            peer.track("w", Info::new(), 0..1);
        }
        let at = peer.ask("v", &[Asked::groups(1, 2), live(None)]);
        assert_eq!(peer.over_of(at), None);
        peer.end.close_track(track);
        peer.drive();
        assert_eq!(peer.over_of(at), Some(Over::Reset(code)));
        let again = peer.ask("v", &[Asked::ALL]);
        assert!(matches!(peer.over_of(again), Some(Over::Reset(_))));
    }
}

/// A track with times, whose publisher keeps groups for so many milliseconds.
fn timed(max_age: Option<u64>) -> Info {
    Info {
        timescale: Some(1000),
        max_age,
        ..Info::new()
    }
}

/// A group with one frame that goes until `end`, if that is known yet.
fn put_until(peer: &mut Peer, track: Track, key: u64, end: Option<u64>) -> Group {
    let group = peer.end.append(track, key).unwrap();
    assert_eq!(peer.end.write_at(group, key, &[7], 0), Some(1));
    if let Some(end) = end {
        assert!(peer.end.finish_at(group, end));
    }
    group
}

/// The keys of the groups that have a stream. Their frames have times, which `slices` doesn't read.
fn heads(peer: &Peer) -> Vec<u64> {
    let head = |it: &Given| {
        slice(&it.bytes[..2 + usize::from(it.bytes[1])])
            .unwrap()
            .key
    };
    peer.given
        .iter()
        .filter(|it| it.bytes.first() == Some(&0))
        .map(head)
        .collect()
}

/// A group may say with its end that no other one starts in its time. If it is lost before it has a stream, nobody says so any more,
/// and the subscription ends only once those keys have a name.
#[test]
fn the_time_of_a_lost_group_is_named() {
    let limits = Limits { groups: 1, ..MANY };
    let mut peer = Peer::new(config(limits, RangeLimits::new()));
    let track = peer.track("v", timed(None), 0..0);
    let first = put_until(&mut peer, track, 0, None);
    let at = peer.ask("v", &[Asked::groups(0, 60)]);
    assert_eq!(heads(&peer), [0]);
    // It waits for the first one's stream.
    let lost = put_until(&mut peer, track, 20, None);
    put_until(&mut peer, track, 60, Some(90));
    peer.drive();
    peer.fin(at);
    let gaps = |it: &Answer| matches!(it, Answer::Lost(..));
    let named = |peer: &Peer| Vec::from_iter(peer.answers(at).into_iter().filter(gaps));
    assert_eq!(named(&peer), []);
    peer.end.abort(lost);
    assert!(peer.end.finish_at(first, 20));
    peer.drive();
    // `append` had said that no group is behind the lost one.
    let lost = [
        Answer::Lost(Why::Drop, 20, 21),
        Answer::Lost(Why::Skip, 21, 60),
    ];
    assert_eq!(named(&peer), lost);
    assert_eq!(heads(&peer), [0]);
    assert_eq!(peer.over_of(at), Some(Over::Fin));
}

/// The words on lost groups that a subscription heard.
fn named(peer: &Peer, at: usize) -> Vec<Answer> {
    let is_lost = |it: &Answer| matches!(it, Answer::Lost(..));
    peer.answers(at).into_iter().filter(is_lost).collect()
}

/// A range started in the time of a group that it doesn't have, which was still open. Once that ends, the peer hears that no group
/// starts there, and doesn't wait for one until the track ends.
#[test]
fn the_time_of_an_open_group_is_named_once_it_ends() {
    let mut peer = Peer::new(config(MANY, RangeLimits::new()));
    let track = peer.track("v", timed(None), 0..0);
    let open = put_until(&mut peer, track, 14, None);
    // `append` would say already that no group is between the two.
    let next = peer.end.begin(track, 16).unwrap();
    assert_eq!(peer.end.write_at(next, 16, &[7], 0), Some(1));
    let at = peer.ask("v", &[Asked::groups(15, 16)]);
    peer.fin(at);
    let start = Answer::Start(0, Some(15), Edge::Largest(16, 0, false));
    assert_eq!(peer.answers(at), [start]);
    assert!(peer.end.finish_at(open, 16));
    peer.drive();
    assert_eq!(named(&peer, at), [Answer::Lost(Why::Skip, 15, 16)]);
    assert_eq!(peer.over_of(at), Some(Over::Fin));
}

/// The same for ranges that still wait for their START, as the open group is the newest.
#[test]
fn a_range_in_the_time_of_an_open_group_starts_once_it_ends() {
    let mut peer = Peer::new(config(MANY, RangeLimits::new()));
    let track = peer.track("v", timed(None), 0..0);
    let open = put_until(&mut peer, track, 140, None);
    let ranges = [Asked::groups(150, 155), Asked::groups(152, 1000)];
    let at = peer.ask("v", &ranges);
    assert_eq!(peer.answers(at), []);
    assert!(peer.end.finish_at(open, 160));
    peer.drive();
    let edge = Edge::Largest(140, 0, true);
    let expected = [
        Answer::Start(0, None, edge),
        Answer::Start(1, Some(160), edge),
        Answer::Lost(Why::Skip, 150, 155),
        Answer::Lost(Why::Skip, 155, 160),
    ];
    assert_eq!(peer.answers(at), expected);
    // An update has the group itself sent, whose end covers what was named.
    let edit = Edit {
        add: vec![Asked::groups(140, 158)],
        ..Edit::default()
    };
    peer.change(at, &edit);
    assert_eq!(heads(&peer), [140]);
    assert_eq!(named(&peer, at).len(), 2);
    put_until(&mut peer, track, 200, Some(300));
    peer.end.finish_track(track);
    peer.fin(at);
    let named = named(&peer, at);
    assert_eq!(named[2..], [Answer::Lost(Why::Skip, 160, 200)]);
    assert_eq!(heads(&peer), [140, 200]);
    assert_eq!(peer.over_of(at), Some(Over::Fin));
}

/// A range takes only some frames of a group, so its stream ends before the group does and doesn't say where that is. Another range
/// has the keys behind it.
#[test]
fn the_time_of_a_group_that_a_range_cut_is_named() {
    let mut peer = Peer::new(config(MANY, RangeLimits::new()));
    let track = peer.track("v", timed(None), 0..0);
    let open = put_until(&mut peer, track, 140, None);
    // So that the other range has its answer before the group ends.
    let next = peer.end.begin(track, 200).unwrap();
    assert_eq!(peer.end.write_at(next, 200, &[7], 0), Some(1));
    let first = Asked {
        end: Anchor::At(140, 1),
        ..Asked::groups(140, 0)
    };
    let at = peer.ask("v", &[first, Asked::groups(141, 1000)]);
    assert_eq!(peer.answers(at).len(), 2);
    let mut keys = heads(&peer);
    keys.sort_unstable();
    assert_eq!(keys, [140, 200]);
    let overs = peer.given.iter().filter(|it| it.over == Some(Over::Fin));
    assert_eq!(overs.filter(|it| it.bytes.first() == Some(&0)).count(), 1);
    assert_eq!(named(&peer, at), []);
    assert!(peer.end.finish_at(open, 160));
    peer.drive();
    assert_eq!(named(&peer, at), [Answer::Lost(Why::Skip, 141, 160)]);
}

/// The same if both ranges are asked for after that. The second one starts behind the group, and hears of the keys before that once
/// the stream of the first one's frames is over, as that says nothing of them.
#[test]
fn the_time_of_a_group_that_ended_is_named_once_its_stream_is_cut() {
    let mut peer = Peer::new(config(MANY, RangeLimits::new()));
    let track = peer.track("v", timed(None), 0..0);
    let group = put_until(&mut peer, track, 140, None);
    assert_eq!(peer.end.write_at(group, 141, &[7], 0), Some(1));
    assert!(peer.end.finish_at(group, 160));
    let first = Asked {
        end: Anchor::At(140, 1),
        ..Asked::groups(140, 0)
    };
    let at = peer.ask("v", &[first, Asked::groups(150, 1000)]);
    assert_eq!(heads(&peer), [140]);
    let edge = Edge::Largest(140, 1, true);
    let expected = [
        Answer::Start(0, Some(140), edge),
        Answer::Start(1, Some(160), edge),
        Answer::Lost(Why::Skip, 150, 160),
    ];
    assert_eq!(peer.answers(at), expected);
}

/// Another range has some of the keys before the end of the group, so what is left is in two parts.
#[test]
fn a_range_hears_of_all_before_the_end_of_a_group() {
    let mut peer = Peer::new(config(MANY, RangeLimits::new()));
    let track = peer.track("v", timed(None), 0..0);
    put_until(&mut peer, track, 140, Some(160));
    let at = peer.ask("v", &[Asked::groups(152, 155)]);
    let edit = Edit {
        add: vec![Asked::groups(150, 1000)],
        ..Edit::default()
    };
    peer.change(at, &edit);
    let lost = [(152, 155), (150, 152), (155, 160)];
    let lost = lost.map(|(from, end)| Answer::Lost(Why::Skip, from, end));
    assert_eq!(named(&peer, at), lost);
}

/// So many groups end while the peer doesn't read that the track forgets some of these changes. The peer hears of all once it does.
#[test]
fn no_end_of_a_group_is_forgotten() {
    let mut peer = Peer::new(config(MANY, RangeLimits::new()));
    let track = peer.track("v", timed(None), 0..0);
    let groups: Vec<Group> = (0..40)
        .map(|it| {
            let group = peer.end.begin(track, 10 * it).unwrap();
            assert_eq!(peer.end.write_at(group, 10 * it, &[7], 0), Some(1));
            group
        })
        .collect();
    // Behind each group, but none of them.
    let ranges: Vec<Asked> = (0..39)
        .map(|it| Asked::groups(10 * it + 5, 10 * it + 8))
        .collect();
    let at = peer.ask("v", &ranges);
    peer.fin(at);
    assert_eq!(peer.answers(at).len(), 39);
    // Nothing is driven in between.
    for (it, group) in (1..).zip(groups) {
        assert!(peer.end.finish_at(group, 10 * it));
    }
    peer.drive();
    let expected: Vec<Answer> = (0..39)
        .map(|it| Answer::Lost(Why::Skip, 10 * it + 5, 10 * it + 8))
        .collect();
    let mut all = named(&peer, at);
    all.sort_by_key(|it| match it {
        Answer::Lost(_, from, _) => *from,
        _ => 0,
    });
    assert_eq!(all, expected);
    assert_eq!(peer.over_of(at), Some(Over::Fin));
}

/// A subscriber tells only so many runs of keys apart, so it hears of a gap no sooner than of the group before that.
#[test]
fn a_gap_is_named_after_the_group_before_it() {
    for info in [Info::new(), timed(None)] {
        let limits = Limits { groups: 4, ..MANY };
        let mut peer = Peer::new(config(limits, RangeLimits::new()));
        let is_timed = info.timescale.is_some();
        let track = peer.track("v", info, 0..0);
        for key in (0..100).map(|it| 3 * it) {
            if is_timed {
                let group = put_until(&mut peer, track, key, None);
                assert!(peer.end.finish(group));
            } else {
                peer.put(track, key);
                peer.end.declare_gap(track, key + 1, key + 3);
            }
        }
        peer.is_stuck = true;
        let at = peer.ask("v", &[Asked::ALL]);
        let named = |peer: &Peer| peer.answers(at).len() - 1;
        assert!(named(&peer) <= 4, "{}", named(&peer));
        peer.is_stuck = false;
        for it in &mut peer.given {
            Peer::take(&mut peer.end, it.stream, &mut it.bytes);
        }
        peer.drive();
        assert_eq!(heads(&peer).len(), 100);
        assert!(named(&peer) >= 99, "{}", named(&peer));
    }
}

/// A track may have more gaps from before a subscription than one step looks at. Those that come after its start are named all the
/// same.
#[test]
fn old_gaps_hide_no_new_one() {
    for info in [Info::new(), timed(None)] {
        for is_live in [true, false] {
            let mut peer = Peer::new(config(MANY, RangeLimits::new()));
            let is_timed = info.timescale.is_some();
            let track = peer.track("v", info, 0..0);
            let put = |peer: &mut Peer, key: u64| {
                let group = peer.end.append(track, key).unwrap();
                if is_timed {
                    assert_eq!(peer.end.write_at(group, key, &[7], 0), Some(1));
                    assert!(peer.end.finish_at(group, key + 1));
                } else {
                    assert_eq!(peer.end.write(group, &[7], 0), Some(1));
                    assert!(peer.end.finish(group));
                }
            };
            for key in 0..200 {
                put(&mut peer, 3 * key);
            }
            let range = if is_live {
                live(None)
            } else {
                Asked::groups(597, 700)
            };
            let at = peer.ask("v", &[range]);
            peer.fin(at);
            let mut named = Vec::new();
            for key in 200..240 {
                put(&mut peer, 3 * key);
                peer.drive();
                let end = if is_live { u64::MAX } else { 700 };
                let from = 3 * key - 2;
                if from < end {
                    named.push(Answer::Lost(Why::Skip, from, (3 * key).min(end)));
                }
                let lost: Vec<Answer> = peer.answers(at).split_off(1);
                assert_eq!(lost, named, "{is_timed} {is_live}");
            }
            let over = (!is_live).then_some(Over::Fin);
            assert_eq!(peer.over_of(at), over, "{is_timed}");
        }
    }
}

/// `append` says that no group is between the newest one and the new one, which isn't a loss.
#[test]
fn an_appended_group_declares_the_gap() {
    let mut peer = Peer::new(config(MANY, RangeLimits::new()));
    let track = peer.track("v", timed(None), 0..0);
    put_until(&mut peer, track, 0, Some(10));
    let at = peer.ask("v", &[Asked::ALL]);
    put_until(&mut peer, track, 30, Some(40));
    peer.drive();
    assert_eq!(heads(&peer), [0, 30]);
    assert_eq!(peer.answers(at)[1..], [Answer::Lost(Why::Skip, 10, 30)]);
}

/// A live join goes back by the media, and not by when that came.
#[test]
fn a_live_join_goes_back_by_the_media() {
    for (min, start) in [(0, 200), (10, 200), (50, 100), (150, 0), (1000, 0)] {
        let mut peer = Peer::new(config(MANY, RangeLimits::new()));
        let track = peer.track("v", timed(None), 0..0);
        // All come at once. The newest frame is at 215.
        for key in [0, 100] {
            put_until(&mut peer, track, key, Some(key + 100));
        }
        let last = put_until(&mut peer, track, 200, None);
        assert_eq!(peer.end.write_at(last, 215, &[7], 0), Some(1));
        let join = Asked {
            start: Anchor::Live(Some(min), None),
            ..Asked::ALL
        };
        let at = peer.ask("v", &[join]);
        let Answer::Start(0, Some(first), _) = peer.answers(at)[0] else {
            panic!("{:?}", peer.answers(at));
        };
        assert_eq!(first, start, "{min}");
    }
}

/// A group whose publisher keeps nothing behind the newest is evicted, and its stream goes on as urgently as the rest.
#[test]
fn an_evicted_group_gets_too_old_as_well() {
    let script = [
        223, 56, 0, 0, 0, 0, 0, 234, 0, 78, 0, 85, 105, 0, 200, 0, 0, 0, 0, 0, 66, 0, 144, 0, 67,
        168, 69, 245, 0, 0, 27, 0, 0, 148, 0, 0, 0, 57, 0, 178, 0, 0, 0, 223, 95, 0, 0, 0,
    ];
    assert_ne!(time_cases(&script), 0);
}

/// One range heard of a key in the time of a group before another one got that group, which was too old by then. The keys on both
/// sides of that one have to have a name as well.
#[test]
fn a_late_group_is_named_around_what_has_a_name() {
    for script in [
        &[0, 28, 22, 31, 231, 0, 8, 0, 17][..],
        &[18, 22, 46, 255, 212, 0, 174],
    ] {
        assert_ne!(time_cases(script), 0, "{script:?}");
    }
}

/// After group 6 aborts, the last frame of 4 puts the live join at the exclusive end.
#[test]
fn shrunk_time_rule_7_is_valid() {
    assert_ne!(
        time_cases(&[
            0, 16, 186, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 136, 116, 0, 245,
            193, 120, 0, 57, 148, 6
        ]),
        0
    );
}

/// Once 6 and 3 abort, group 2 has no successor to expire it.
#[test]
fn shrunk_time_rule_35_is_valid() {
    assert_ne!(
        time_cases(&[
            59, 26, 88, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 137, 0, 97, 0, 152, 5, 31, 100, 129,
            87, 9
        ]),
        0
    );
}

/// The age of group 0 names its whole span, even where another range starts.
#[test]
fn shrunk_time_rule_37_is_valid() {
    assert_ne!(
        time_cases(&[
            49, 0, 104, 0, 0, 0, 0, 0, 0, 105, 139, 0, 39, 16, 0, 0, 152, 245
        ]),
        0
    );
}

/// OLD for 2..4 precedes the arrival of group 1, which ends at 4.
#[test]
fn shrunk_time_rule_63_is_valid() {
    assert_ne!(
        time_cases(&[0, 0, 49, 24, 58, 0, 84, 13, 0, 0, 200, 181, 247]),
        0
    );
}

/// The skip after group 2 still needs a verdict when that group expires.
#[test]
fn shrunk_time_rule_86_is_valid() {
    assert_ne!(
        time_cases(&[0, 122, 67, 0, 107, 249, 134, 0, 0, 4, 0, 0, 183, 27, 222]),
        0
    );
}

/// A new group below Position(10, 0) could still contain Time(10).
#[test]
fn shrunk_serve_rule_9_is_valid() {
    assert_ne!(
        serve_cases(&[
            0, 123, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 152, 0, 0, 116, 169, 120, 0, 106, 0, 0,
            0, 51, 139
        ]),
        0
    );
}

/// Aborting 5 and 4 leaves 3 as the latest group.
#[test]
fn shrunk_serve_rule_37_is_valid() {
    assert_ne!(
        serve_cases(&[
            42, 92, 193, 74, 0, 36, 29, 0, 4, 0, 0, 0, 0, 37, 4, 244, 1, 119, 27
        ]),
        0
    );
}

/// A draining slice regains latest-only priority when its successor aborts.
#[test]
fn shrunk_serve_rule_70_is_valid() {
    assert_ne!(
        serve_cases(&[
            16, 17, 16, 0, 0, 0, 8, 0, 0, 104, 60, 1, 0, 147, 81, 0, 0, 0, 212, 113, 88, 0, 33, 68
        ]),
        0
    );
}

/// A stale run that reaches a declared gap must stop before the SKIP.
#[test]
fn shrunk_time_skip_interrupts_a_stale_run() {
    assert_ne!(
        time_cases(&[
            12, 242, 69, 86, 144, 104, 133, 212, 156, 95, 180, 63, 62, 194, 5, 18, 90, 192, 69, 60,
            101, 200, 55, 159, 33, 24, 135, 91, 244, 17
        ]),
        0
    );
}

/// The old groups were evicted and all remaining starts were explicitly skipped.
#[test]
fn shrunk_serve_empty_cache_before_a_declared_skip() {
    assert_ne!(
        serve_cases(&[
            0, 21, 0, 0, 0, 0, 244, 0, 45, 255, 81, 0, 25, 0, 0, 222, 0, 22, 90, 0, 0, 0, 0, 84,
            225, 0, 0, 0, 0, 0, 0, 56, 0, 5, 222, 11
        ]),
        0
    );
}

/// A wider update asks for an existing group after OLD named part of its eventual span.
#[test]
fn shrunk_time_widening_after_old() {
    assert_ne!(
        time_cases(&[
            134, 0, 40, 18, 0, 0, 143, 175, 0, 165, 0, 0, 136, 172, 0, 100, 130, 0, 104, 0, 0, 0,
            0, 0, 89, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 216, 0, 22, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 51, 140
        ]),
        0
    );
}
