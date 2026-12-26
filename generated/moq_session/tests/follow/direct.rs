//! What the random runs found once, and each thing that a publisher may say, one at a time.

use super::publisher::{Anchor, Group};
use super::world::{At, Follower, From, Input, Want, World};
use super::{DROP, LARGE, OLD, SKIP};
use moq_session::{Endpoint, Event, Limits, Since, Step, Stream, Track, Wish};

pub const LIMITS: Limits = Limits {
    streams: 256,
    groups: 32,
};

pub const NEWEST: Want = Want {
    from: From::Live(Some(0), None),
    ..Want::ALL
};

/// All, but as a live range.
const LIVE: Want = Want {
    from: From::Live(None, None),
    ..Want::ALL
};

/// What a range starts and ends with.
type Asked = (Anchor, Anchor);

fn from(at: u64) -> Anchor {
    Anchor::Position(at, 0)
}

pub struct Talk {
    pub world: World,
    pub follower: Follower,
}

impl Talk {
    pub fn new() -> Talk {
        Talk::with(LARGE, LIMITS)
    }

    pub fn with(capacity: u64, limits: Limits) -> Talk {
        let mut follower = Follower::new(capacity, limits);
        let mut world = World::default();
        world.drive(&mut follower);
        Talk { world, follower }
    }

    /// The publisher has these groups, which are whole and end before the next one starts.
    pub fn has(&mut self, keys: &[u64]) {
        for (at, key) in keys.iter().enumerate() {
            let end = keys.get(at + 1).copied().unwrap_or(key + 1);
            let group = Group {
                size: 1,
                is_whole: true,
                end,
            };
            self.world.publisher.groups.insert(*key, group);
        }
    }

    pub fn tell(&mut self, input: Input) {
        self.world.tell(&mut self.follower, input);
    }

    pub fn come(&mut self, start: u64, want: Want) -> usize {
        self.tell(Input::Come(Some(start), Some(want)));
        self.settle();
        self.follower.readers.len() - 1
    }

    /// What this changes for the peer is only on its way.
    pub fn come_unheard(&mut self, start: u64, want: Want) -> usize {
        self.tell(Input::Come(Some(start), Some(want)));
        self.follower.readers.len() - 1
    }

    pub fn change(&mut self, reader: usize, want: Option<Want>) {
        self.tell(Input::Change(reader, want));
        self.settle();
    }

    pub fn leave(&mut self, reader: usize) {
        self.tell(Input::Leave(reader));
        self.settle();
    }

    /// All that was said on both sides arrives.
    pub fn settle(&mut self) {
        self.world.settle(&mut self.follower);
    }

    /// What a subscription asks for now, in the order in which they came.
    pub fn asks(&self, sub: usize) -> Vec<Asked> {
        let ranges = self.world.publisher.subs[sub].ranges.iter();
        ranges.map(|it| (it.range.start, it.range.end)).collect()
    }

    pub fn subs(&self) -> usize {
        self.world.publisher.subs.len()
    }

    /// The publisher says where a range starts.
    pub fn start(&mut self, sub: usize, range: usize, from: u64) {
        self.world.publisher.start(sub, range, Some(from));
        self.settle();
    }

    pub fn send(&mut self, sub: usize, keys: &[u64]) {
        for key in keys {
            self.world.publisher.send(sub, *key);
        }
        self.settle();
    }

    pub fn lose(&mut self, sub: usize, kind: u8, from: u64, to: u64, max: u64) {
        self.world.publisher.lose(sub, kind, from, to, max);
        self.settle();
    }

    /// The groups that a reader got so far.
    pub fn read(&mut self, reader: usize) -> Vec<u64> {
        self.tell(Input::Read(reader));
        self.settle();
        self.follower.readers[reader].whole.clone()
    }

    /// Whether a group is in the cache. If not, it isn't asked for any more.
    pub fn is_here(&mut self, key: u64) -> bool {
        self.follower.finds(key..key + 1).contains("Group")
    }

    pub fn is_over(&self, reader: usize) -> bool {
        self.follower.readers[reader].is_over
    }
}

// ---- What the random runs found

/// Seed 2314: a reader that got a later group first doesn't say where another one starts that wants the same.
#[test]
fn a_second_reader_starts_at_the_oldest_group() {
    let mut talk = Talk::new();
    talk.has(&[0, 4, 6]);
    let later = Want {
        from: From::Time(4),
        is_ascending: true,
        ..Want::ALL
    };
    let first = talk.come(4, later);
    talk.start(0, 0, 4);
    talk.come(1, LIVE);
    // It takes the place of the others, but the peer hears that only after it sent this.
    let wider = talk.come_unheard(0, Want::ALL);
    talk.send(0, &[4]);
    talk.leave(first);
    let second = talk.come(0, LIVE);
    talk.leave(wider);
    talk.answer();
    talk.serve();
    assert_eq!(talk.read(second), [0, 4, 6], "{:?}", talk.asks(0));
    assert_eq!(talk.subs(), 1);
}

/// Seeds 10811 and 24948: a wider range leaves before all came by it, and a later group did.
#[test]
fn a_reader_gets_what_a_wider_range_still_owed() {
    for end in [None, Some(11)] {
        let mut talk = Talk::new();
        talk.has(&[0, 4, 8]);
        let first = talk.come(0, Want { end, ..LIVE });
        talk.answer();
        // It takes the place of the other, but the peer hears that only after it sent this.
        let wider = talk.come_unheard(0, Want::ALL);
        talk.send(0, &[8]);
        talk.come(0, NEWEST);
        talk.leave(wider);
        talk.answer();
        talk.serve();
        assert_eq!(talk.read(first), [0, 4, 8], "{end:?} {:?}", talk.asks(0));
    }
}

/// Against our own publisher, which says nothing of the keys before its first group: nobody waits for them, or asks again.
#[test]
fn nobody_wants_what_was_before_the_oldest_group() {
    let mut talk = Talk::new();
    talk.has(&[1, 3]);
    talk.come(0, Want::ALL);
    talk.start(0, 0, 1);
    talk.send(0, &[1, 3]);
    let hasty = Want {
        from: From::Live(None, Some(2000)),
        ..Want::ALL
    };
    let second = talk.come(0, hasty);
    talk.answer();
    assert_eq!(talk.read(second), [1, 3]);
    assert_eq!(talk.subs(), 1);
}

/// A group was too old for the one reader there was. For another one it is asked for with that one's patience, and not the first's.
#[test]
fn a_patient_reader_isnt_asked_for_as_a_hasty_one() {
    let mut talk = Talk::new();
    talk.has(&[0, 1, 2]);
    let hasty = Want {
        from: From::Live(None, Some(0)),
        ..Want::ALL
    };
    let first = talk.come(0, hasty);
    talk.start(0, 0, 0);
    talk.lose(0, OLD, 0, 2, 0);
    talk.send(0, &[2]);
    assert_eq!(talk.read(first), [2]);
    assert_eq!(talk.subs(), 1);
    let patient = Want {
        end: Some(1),
        ..Want::ALL
    };
    let second = talk.come(0, patient);
    assert_eq!(talk.subs(), 2);
    assert_eq!(talk.asks(1), [(from(0), from(2))]);
    talk.answer();
    talk.serve();
    assert_eq!(talk.read(second), [0, 1]);
}

/// Seed 152149: a group that is too old for one reader is asked for again for another, whose own range has nothing left.
#[test]
fn a_group_that_is_too_old_for_others_is_asked_for_again() {
    let mut talk = Talk::new();
    talk.has(&[0, 1, 2]);
    let hasty = Want {
        from: From::Live(None, Some(500)),
        ..Want::ALL
    };
    let until = |end| Want {
        end: Some(end),
        ..Want::ALL
    };
    talk.come(0, hasty);
    let patient = talk.come(0, until(0));
    talk.answer();
    talk.send(0, &[0, 2]);
    // It wants more, but an update is under way, so ours isn't said yet as the peer says this.
    talk.world.is_stuck = true;
    let other = Want {
        from: From::Time(50),
        ..Want::ALL
    };
    talk.come(50, other);
    talk.change(patient, Some(until(1)));
    talk.lose(0, OLD, 1, 2, 500);
    talk.world.is_stuck = false;
    talk.world.write(&mut talk.follower);
    talk.world.drive(&mut talk.follower);
    talk.settle();
    assert_eq!(talk.subs(), 2, "it asks once more");
    assert_eq!(talk.asks(1), [(from(1), from(2))]);
    talk.start(1, 0, 1);
    talk.send(1, &[1]);
    assert_eq!(talk.read(patient), [0, 1]);
}

/// Seed 182501: a reader that comes for the same newest groups as another one starts where the peer said, also on the next
/// subscription.
#[test]
fn who_joins_a_live_range_starts_where_that_does() {
    let mut talk = Talk::new();
    talk.has(&[30]);
    let first = talk.come(33, NEWEST);
    talk.start(0, 0, 30);
    let second = talk.come(0, NEWEST);
    talk.tell(Input::Unfollow);
    talk.tell(Input::Follow(None));
    talk.settle();
    let ranges = talk.asks(1);
    assert_eq!(ranges[0], (Anchor::Joined(30, 0, None), Anchor::None));
    talk.start(1, 0, 30);
    talk.send(1, &[30]);
    assert_eq!(talk.read(second), [30]);
    assert_eq!(talk.read(first), []);
}

/// Seed 245948: a wider range takes the place of a reader's own before the peer says where that starts. What it says of the wider one is
/// true of both, so the reader keeps its place on the next subscription, however far the track went on.
#[test]
fn a_live_reader_starts_where_a_wider_range_does() {
    let mut talk = Talk::new();
    talk.has(&[4]);
    let ends = Want {
        end: Some(7),
        ..NEWEST
    };
    let reader = talk.come(0, ends);
    talk.come(0, NEWEST);
    let wider = talk.asks(0).iter().position(|it| it.1 == Anchor::None);
    talk.start(0, wider.expect("it asks for all to come"), 4);
    talk.has(&[5, 10]);
    talk.tell(Input::Unfollow);
    talk.tell(Input::Follow(None));
    talk.settle();
    let asked = talk.asks(1);
    let is_placed = |it: &Asked| matches!(it.0, Anchor::Joined(4, ..) | Anchor::Position(4, _));
    assert!(asked.iter().all(is_placed), "{asked:?}");
    talk.answer();
    talk.serve();
    assert_eq!(talk.read(reader), [4, 5]);
}

/// What `klaw` found with both of our sides: the track ended, and nobody wanted its last group until a reader of the newest one came,
/// while none was here. Only the peer knows which one that is, so none is given up before it says so.
#[test]
fn who_wants_the_newest_group_gets_one_that_nobody_wanted() {
    let mut talk = Talk::new();
    talk.has(&[0, 1]);
    talk.world.publisher.end = Some(2);
    let first = Want {
        end: Some(0),
        ..Want::ALL
    };
    let first = talk.come(0, first);
    talk.start(0, 0, 0);
    talk.world.publisher.say_end(0);
    talk.settle();
    let newest = talk.come(0, NEWEST);
    talk.start(0, 1, 1);
    talk.send(0, &[0, 1]);
    assert_eq!(talk.read(first), [0]);
    assert_eq!(talk.read(newest), [1]);
    assert!(talk.is_over(newest));
}

/// Seed 431767 against our own publisher: the start of one live range is that of a hasty reader too, whose own range starts later. The
/// groups before that were too late for the first one, and are for the hasty one. The first one is then no reason to ask for them again,
/// or that would go on for ever.
#[test]
fn what_is_too_old_for_all_isnt_asked_for_again() {
    let mut talk = Talk::new();
    talk.has(&[0, 1, 2]);
    let live = |max, end| Want {
        from: From::Live(Some(300), Some(max)),
        end,
        ..Want::ALL
    };
    let first = talk.come(0, live(500, None));
    let hasty = talk.come(0, live(0, Some(7)));
    talk.start(0, 0, 0);
    talk.start(0, 1, 2);
    talk.lose(0, OLD, 0, 2, 500);
    talk.send(0, &[2]);
    let asks = [(Anchor::Joined(0, 0, Some(0)), from(2))];
    assert_eq!((talk.subs(), talk.asks(1)), (2, asks.to_vec()));
    talk.start(1, 0, 0);
    talk.lose(1, OLD, 0, 2, 0);
    assert_eq!(talk.subs(), 2);
    assert_eq!(talk.read(first), [2]);
    assert_eq!(talk.read(hasty), [2]);
}

/// Seed 782728: a reader of the newest group starts within that one, which is here. It has the starts up to its end, so nobody waits for
/// them.
#[test]
fn a_reader_can_start_within_a_group() {
    let mut talk = Talk::new();
    talk.world.publisher.is_timed = true;
    talk.has(&[0, 10, 20]);
    talk.world.publisher.groups.remove(&20);
    talk.come(0, Want::ALL);
    talk.answer();
    talk.serve();
    let newest = talk.come(15, NEWEST);
    talk.answer();
    talk.world.publisher.end = Some(20);
    talk.world.publisher.say_end(0);
    talk.settle();
    assert_eq!(talk.read(newest), []);
    assert!(talk.is_over(newest));
    assert_eq!(talk.subs(), 1);
}

/// Seed 121214: none waits for the starts within a group that was dropped here before its end came.
#[test]
fn nobody_waits_within_a_group_that_was_dropped() {
    let mut talk = Talk::with(1 << 11, LIMITS);
    talk.has(&[0, 3]);
    let reader = talk.come(0, Want::ALL);
    talk.start(0, 0, 0);
    talk.world.publisher.groups.get_mut(&0).unwrap().size = 700;
    talk.send(0, &[0, 3]);
    talk.read(reader);
    talk.settle();
    // It may ask once more, and gets no more then.
    for sub in 1..talk.subs() {
        talk.start(sub, 0, 0);
        talk.lose(sub, DROP, 0, 1, 0);
    }
    assert_eq!(talk.read(reader).last(), Some(&3));
}

// ---- What a publisher says

/// Three groups, of which the one in the middle didn't come, and a reader for which that matters.
fn missing() -> (Talk, usize) {
    let mut talk = Talk::new();
    talk.has(&[0, 1, 2]);
    let reader = talk.come(0, Want::ALL);
    talk.start(0, 0, 0);
    talk.send(0, &[0, 2]);
    assert_eq!(talk.read(reader), [0], "the next one is late");
    (talk, reader)
}

#[test]
fn a_dropped_group_is_asked_for_once_more() {
    let (mut talk, reader) = missing();
    talk.lose(0, DROP, 1, 2, 0);
    assert_eq!(talk.asks(1), [(from(1), from(2))]);
    assert!(talk.world.publisher.subs[1].is_final, "it asks for no more");
    talk.start(1, 0, 1);
    talk.send(1, &[1]);
    assert_eq!(talk.read(reader), [0, 1, 2]);
    // Nothing is owed by it any more, whether the peer ends it now or later.
    talk.world.publisher.finish(1);
    talk.settle();
    assert_eq!(talk.subs(), 2);
}

#[test]
fn a_group_that_is_dropped_twice_isnt_waited_for() {
    let (mut talk, reader) = missing();
    talk.lose(0, DROP, 1, 2, 0);
    talk.start(1, 0, 1);
    talk.lose(1, DROP, 1, 2, 0);
    assert_eq!(talk.read(reader), [0, 2]);
    assert_eq!(talk.subs(), 2, "nor asked for a third time");
    // But that isn't kept: whoever comes later may ask.
    let late = talk.come(0, Want::ALL);
    assert_eq!(talk.subs(), 3);
    assert_eq!(talk.asks(2), [(from(1), from(2))]);
    talk.start(2, 0, 1);
    talk.send(2, &[1]);
    assert_eq!(talk.read(late), [0, 1, 2]);
}

#[test]
fn a_skipped_group_is_never_asked_for() {
    let (mut talk, reader) = missing();
    talk.lose(0, SKIP, 1, 2, 0);
    assert_eq!(talk.read(reader), [0, 2]);
    let late = talk.come(0, Want::ALL);
    assert_eq!(talk.read(late), [0, 2]);
    talk.tell(Input::Unfollow);
    talk.settle();
    assert_eq!(talk.subs(), 1);
}

/// An OLD speaks for those that wait for no longer than it says. The others ask again.
#[test]
fn an_old_group_is_lost_for_hasty_readers_only() {
    for (max, is_settled) in [
        (Some(500), true),
        (Some(400), true),
        (Some(900), false),
        (None, false),
    ] {
        let mut talk = Talk::new();
        talk.has(&[0, 1, 2]);
        let want = Want {
            from: From::Live(None, max),
            ..Want::ALL
        };
        let reader = talk.come(0, want);
        talk.start(0, 0, 0);
        talk.send(0, &[0, 2]);
        talk.lose(0, OLD, 1, 2, 500);
        let has = talk.read(reader);
        if is_settled {
            assert_eq!((has, talk.subs()), (vec![0, 2], 1), "{max:?}");
        } else {
            assert_eq!((has, talk.subs()), (vec![0], 2), "{max:?}");
        }
    }
}

#[test]
fn a_track_ends_for_who_waits_past_its_end() {
    let (mut talk, reader) = missing();
    let beyond = talk.come(7, Want::ALL);
    talk.read(beyond);
    talk.world.publisher.end = Some(3);
    talk.world.publisher.say_end(0);
    talk.settle();
    talk.read(beyond);
    assert!(talk.is_over(beyond));
    // What is missing before that may still come.
    assert_eq!(talk.read(reader), [0]);
    assert!(!talk.is_over(reader));
    talk.send(0, &[1]);
    assert_eq!(talk.read(reader), [0, 1, 2]);
    assert!(talk.is_over(reader));
}

/// The peer ends a subscription that asked again, and says nothing of what it lacks.
#[test]
fn nobody_waits_long_after_a_fin() {
    let (mut talk, reader) = missing();
    talk.lose(0, DROP, 1, 2, 0);
    talk.start(1, 0, 1);
    talk.world.publisher.finish(1);
    talk.settle();
    // Its stream may still be on its way.
    assert_eq!(talk.read(reader), [0]);
    talk.tell(Input::Advance(999));
    assert_eq!(talk.read(reader), [0]);
    talk.tell(Input::Advance(1100));
    assert_eq!(talk.read(reader), [0, 2]);
}

/// The peer ends a subscription that asked again as it has sent all, and a group's stream takes much longer than that. It is late only
/// if nothing came of it.
#[test]
fn a_slow_group_outlives_its_subscription() {
    for has_begun in [true, false] {
        let mut talk = Talk::new();
        talk.has(&[0, 1, 2, 3]);
        let reader = talk.come(0, Want::ALL);
        talk.start(0, 0, 0);
        talk.send(0, &[0, 3]);
        talk.lose(0, DROP, 1, 3, 0);
        assert_eq!(talk.asks(1), [(from(1), from(3))]);
        talk.start(1, 0, 1);
        let slow = At::Group(talk.world.publisher.send(1, 1));
        let other = At::Group(talk.world.publisher.send(1, 2));
        // Its header, and nothing of what follows.
        if has_begun {
            talk.world.deliver(&mut talk.follower, slow, 5);
        }
        talk.world.deliver(&mut talk.follower, other, usize::MAX);
        talk.world.deliver(&mut talk.follower, other, usize::MAX);
        talk.world.publisher.finish(1);
        let answers = talk.world.full();
        for at in answers {
            if matches!(at, At::Answer(_)) {
                talk.world.deliver(&mut talk.follower, at, usize::MAX);
                talk.world.deliver(&mut talk.follower, at, usize::MAX);
            }
        }
        talk.tell(Input::Advance(1000));
        talk.tell(Input::Advance(5000));
        talk.settle();
        let all: &[u64] = if has_begun { &[0, 1, 2, 3] } else { &[0, 2, 3] };
        assert_eq!(talk.read(reader), all);
        assert_eq!(talk.subs(), 2);
    }
}

/// More ranges than a message has room for become fewer, and each reader still gets its own.
#[test]
#[cfg_attr(miri, ignore = "a hundred readers take too long")]
fn too_many_ranges_are_joined() {
    let mut talk = Talk::new();
    let keys: Vec<u64> = (0..200).collect();
    talk.has(&keys);
    let readers: Vec<usize> = (0..100)
        .map(|at| {
            let want = Want {
                from: From::Time(2 * at),
                end: Some(2 * at),
                ..Want::ALL
            };
            talk.come(2 * at, want)
        })
        .collect();
    assert!(talk.asks(0).len() <= 64);
    talk.answer();
    for key in keys {
        if talk.world.publisher.subs[0].is_owed(key) {
            talk.send(0, &[key]);
        }
    }
    for (at, reader) in readers.into_iter().enumerate() {
        assert_eq!(talk.read(reader), [2 * at as u64]);
    }
    assert_eq!(talk.subs(), 1);
}

/// A lost group waits for room, and is asked for once there is some.
/// What was lost needs one stream, and only a new subscription may need two. So one is always left for that.
#[test]
fn asking_again_waits_for_room() {
    // Three streams of ours at once, of which the track has one.
    let limits = Limits {
        streams: 12,
        groups: 32,
    };
    let mut talk = Talk::with(LARGE, limits);
    talk.has(&[0, 1, 2, 3, 4, 5, 6]);
    let reader = talk.come(0, Want::ALL);
    talk.start(0, 0, 0);
    talk.send(0, &[0, 2, 4, 6]);
    for (lost, subs) in [(1, 2), (3, 3), (5, 3)] {
        talk.lose(0, DROP, lost, lost + 1, 0);
        assert_eq!(talk.subs(), subs);
    }
    for sub in 1..4 {
        let lost = 2 * sub as u64 - 1;
        assert_eq!(talk.asks(sub), [(from(lost), from(lost + 1))]);
        talk.start(sub, 0, lost);
        talk.send(sub, &[lost]);
        talk.world.publisher.finish(sub);
        talk.settle();
    }
    assert_eq!(talk.read(reader), [0, 1, 2, 3, 4, 5, 6]);
}

/// All that an endpoint does, without a peer that takes it. Every stream it opens gets here.
fn events(end: &mut Endpoint) -> Vec<Event> {
    let mut events = Vec::new();
    loop {
        match end.next() {
            Event::Busy => {}
            Event::Idle => return events,
            Event::Write(stream) => {
                let count = end.bytes(stream).len();
                end.wrote(stream, count);
            }
            event => events.push(event),
        }
    }
}

/// The streams of ours for this, the first with TRACK and the second with SUBSCRIBE.
fn opened(events: &[Event]) -> Vec<Stream> {
    let is_ours = |it: &Event| match it {
        Event::Open {
            stream,
            is_bidi: true,
            ..
        } => Some(*stream),
        _ => None,
    };
    events.iter().filter_map(is_ours).collect()
}

fn follow(end: &mut Endpoint, name: &str) -> Track {
    let track = end.open_track().expect("room");
    assert!(end.follow("a", None, name, track, None));
    let reader = end.open_reader(track, Some(0)).expect("room");
    let wish = Wish {
        start: Since::Oldest,
        end: None,
        priority: 0,
        is_ascending: true,
    };
    end.ask(reader, Some(wish));
    track
}

/// An endpoint that said all that it says without a track.
fn quiet(streams: u32) -> Endpoint {
    let limits = Limits {
        streams,
        groups: 32,
    };
    let mut end = Endpoint::with_limits(LARGE, 64, 4096, limits);
    events(&mut end);
    end
}

/// The next track gets the room, even if others that waited for it before aren't followed any more.
#[test]
fn a_track_that_left_takes_no_room() {
    // Three streams of ours at once, and each track needs two at first.
    let mut end = quiet(12);
    let first = follow(&mut end, "v");
    assert_eq!(opened(&events(&mut end)).len(), 2);
    let others = ["w", "x", "y"].map(|name| follow(&mut end, name));
    follow(&mut end, "z");
    assert!(opened(&events(&mut end)).is_empty());
    for track in others {
        end.unfollow(track);
    }
    end.unfollow(first);
    assert_eq!(opened(&events(&mut end)).len(), 2);
}

/// Whether the application heard that a track is over, and that the connection is.
fn ends(events: &[Event]) -> (usize, usize) {
    let count = |is: fn(&Event) -> bool| events.iter().filter(|it| is(it)).count();
    (
        count(|it| matches!(it, Event::Over(_, 0x36))),
        count(|it| matches!(it, Event::Close(_))),
    )
}

/// The peer refuses a track, and breaks the protocol before the application heard of it.
#[test]
fn a_refusal_is_told_before_the_connection_ends() {
    let mut end = quiet(256);
    follow(&mut end, "v");
    let refused = opened(&events(&mut end))[0];
    follow(&mut end, "w");
    let broken = opened(&events(&mut end))[0];
    end.reset(refused, 0x36);
    end.recv(broken, &[0xff; 9]);
    assert_eq!(ends(&events(&mut end)), (1, 1));
}

/// A refusal says nothing of what is asked for after it, whether or not the application heard of it.
#[test]
fn a_refused_track_can_be_followed_again() {
    for leaves in [false, true] {
        let mut end = quiet(256);
        let track = follow(&mut end, "v");
        let streams = opened(&events(&mut end));
        end.reset(streams[0], 0x36);
        if leaves {
            end.unfollow(track);
        }
        assert!(end.follow("a", None, "v", track, None));
        let events = events(&mut end);
        assert_eq!(ends(&events), (0, 0), "{leaves}");
        assert_eq!(opened(&events).len(), 2, "{leaves}");
    }
}

/// Another priority isn't another start.
#[test]
fn a_live_reader_keeps_its_place_if_it_wants_no_other() {
    let mut talk = Talk::new();
    talk.has(&[0, 1, 2, 3, 4]);
    let reader = talk.come(0, NEWEST);
    talk.start(0, 0, 0);
    talk.send(0, &[0, 1, 2, 3, 4]);
    let urgent = Want {
        priority: 9,
        ..NEWEST
    };
    talk.change(reader, Some(urgent));
    assert_eq!(talk.read(reader), [0, 1, 2, 3, 4]);
}

/// Nor are the groups wanted again that it had already and that are gone here.
#[test]
fn another_priority_brings_nothing_back() {
    // One takes Miri long enough.
    let count = if cfg!(miri) { 1 } else { 4 };
    let all = [
        From::Live(Some(0), None),
        From::Live(Some(300), None),
        From::Oldest,
        From::Time(0),
    ];
    for from in all.into_iter().take(count) {
        let keys: Vec<u64> = (0..if cfg!(miri) { 12 } else { 40 }).collect();
        // Not all of these fit.
        let mut talk = Talk::with(1 << 12, LIMITS);
        for key in &keys {
            let group = Group {
                size: 1000,
                is_whole: true,
                end: key + 1,
            };
            talk.world.publisher.groups.insert(*key, group);
        }
        let want = Want {
            from,
            is_ascending: true,
            ..Want::ALL
        };
        let reader = talk.come(0, want);
        talk.start(0, 0, 0);
        for key in &keys {
            talk.send(0, &[*key]);
            talk.read(reader);
        }
        assert_eq!(talk.follower.readers[reader].whole, keys);
        talk.change(
            reader,
            Some(Want {
                priority: 9,
                ..want
            }),
        );
        assert_eq!(talk.subs(), 1, "{from:?} {:?}", talk.asks(talk.subs() - 1));
        assert!(!talk.is_here(0), "{from:?}");
    }
}

/// Parity's seed 267: the groups before a time aren't here as nobody wants them, which doesn't say that there are none. So the range
/// starts at the time, and not after the last group that is here.
#[test]
fn what_nobody_wanted_may_still_have_a_time() {
    let mut talk = Talk::new();
    talk.has(&[0, 1, 2, 3, 4, 5]);
    let from = |time| Want {
        from: From::Time(time),
        ..Want::ALL
    };
    let reader = talk.come(0, Want::ALL);
    talk.come(0, from(5));
    talk.start(0, 0, 0);
    talk.send(0, &[0]);
    talk.read(reader);
    talk.change(reader, Some(from(8)));
    talk.answer();
    talk.change(reader, Some(from(4)));
    assert_eq!(talk.asks(0), [(Anchor::Time(4), Anchor::None)]);
}

/// Only the peer knows which group is the newest. The one that is here may be much older.
#[test]
fn a_live_reader_waits_until_the_peer_says_where_it_starts() {
    for back in [0, 300] {
        let mut talk = Talk::new();
        talk.has(&[0]);
        let ends = Want {
            end: Some(0),
            ..Want::ALL
        };
        talk.come(0, ends);
        talk.answer();
        talk.serve();
        talk.has(&[99]);
        let live = Want {
            from: From::Live(Some(back), None),
            ..Want::ALL
        };
        let reader = talk.come(0, live);
        assert_eq!(talk.read(reader), [], "{back}");
        let range = talk.asks(0).len() - 1;
        talk.start(0, range, 99);
        talk.send(0, &[99]);
        assert_eq!(talk.read(reader), [99], "{back}");
    }
}

/// Nobody says it any more once the track isn't followed, so it takes what is here.
#[test]
fn a_live_reader_waits_for_no_answer_that_never_comes() {
    let mut talk = Talk::new();
    talk.has(&[0]);
    talk.come(0, Want::ALL);
    talk.start(0, 0, 0);
    talk.send(0, &[0]);
    let reader = talk.come(0, NEWEST);
    assert_eq!(talk.read(reader), []);
    let end = &mut talk.follower.end;
    while end.pop_woken().is_some() {}
    end.unfollow(talk.follower.track);
    events(end);
    assert!(end.pop_woken().is_some());
    assert_eq!(talk.read(reader), [0]);
}

/// The first subscription for a track needs a stream more, for what the track is. That is also so if it only brings back a group for
/// a reader that wants nothing else.
#[test]
fn a_first_fill_waits_for_room_too() {
    // Three streams of ours at once.
    let limits = Limits {
        streams: 12,
        groups: 32,
    };
    let mut talk = Talk::with(LARGE, limits);
    talk.has(&[0, 1]);
    talk.world.publisher.groups.get_mut(&0).unwrap().is_whole = false;
    talk.come(0, Want::ALL);
    talk.start(0, 0, 0);
    // The first breaks off, and nobody wants it any more before it comes again.
    talk.send(0, &[0, 1]);
    talk.world.publisher.cut(0, 0x35, false);
    talk.settle();
    talk.leave(0);
    talk.tell(Input::Unfollow);
    talk.settle();
    let (end, track) = (&mut talk.follower.end, talk.follower.track);
    let other = follow(end, "w");
    assert_eq!(opened(&events(end)).len(), 2);
    assert!(end.follow("a", None, "v", track, None));
    let reader = end.open_reader(track, Some(0)).expect("room");
    assert_eq!(end.poll(reader, 0), Step::Group(0));
    assert_eq!(end.poll(reader, 0), Step::Wait);
    let waits = events(end);
    assert_eq!((opened(&waits).len(), ends(&waits)), (0, (0, 0)));
    end.unfollow(other);
    assert_eq!(opened(&events(end)).len(), 2);
}

/// What came isn't asked for again, so the range that is left starts after it. That isn't where the newest groups start.
#[test]
fn who_joins_a_live_range_gets_the_newest_group_that_came() {
    for back in [0, 300] {
        let mut talk = Talk::new();
        talk.has(&[5]);
        let live = Want {
            from: From::Live(Some(back), None),
            ..Want::ALL
        };
        let first = talk.come(5, live);
        talk.start(0, 0, 5);
        talk.send(0, &[5]);
        assert_eq!(talk.read(first), [5]);
        let end = Some(12);
        // Another end takes another range.
        talk.change(first, Some(Want { end, ..live }));
        assert_eq!(talk.asks(0)[0].0, Anchor::Joined(6, 0, None), "{back}");
        let second = talk.come(0, Want { end, ..live });
        assert_eq!(talk.read(second), [5], "{back}");
    }
}

#[test]
fn a_followed_track_says_what_it_is() {
    let mut talk = Talk::new();
    talk.has(&[0]);
    let track = talk.follower.track;
    assert!(talk.follower.end.track_info(track).is_none());
    talk.come(0, Want::ALL);
    talk.start(0, 0, 0);
    assert!(talk.follower.end.track_info(track).is_some());
}

/// Groups that come before TRACK_INFO and before the START wait in their streams.
#[test]
fn groups_wait_for_the_answers() {
    let mut talk = Talk::new();
    talk.has(&[0, 1]);
    talk.tell(Input::Come(Some(0), Some(Want::ALL)));
    let unread = talk.world.publisher.unread();
    for stream in unread {
        talk.world.publisher.read(stream).unwrap();
    }
    // The answers are there, but the groups arrive first, and the one to TRACK last.
    talk.world.publisher.start(0, 0, Some(0));
    talk.world.publisher.send(0, 1);
    talk.world.publisher.send(0, 0);
    let mut full = talk.world.full();
    full.sort_by_key(|it| std::cmp::Reverse(*it));
    for at in full {
        // Not `Talk::read`, which has all arrive.
        talk.tell(Input::Read(0));
        assert_eq!(talk.follower.readers[0].whole, []);
        talk.world.deliver(&mut talk.follower, at, usize::MAX);
    }
    talk.settle();
    assert_eq!(talk.read(0), [0, 1]);
}

/// A group's stream is reset before its header came, and the subscription says which group it was.
#[test]
fn a_reset_stream_without_a_name_is_lost_by_its_answer() {
    let (mut talk, reader) = missing();
    let lane = talk.world.publisher.send(0, 1);
    talk.world.publisher.cut(lane, 0x35, true);
    talk.settle();
    assert_eq!(talk.asks(1), [(from(1), from(2))]);
    talk.start(1, 0, 1);
    talk.send(1, &[1]);
    assert_eq!(talk.read(reader), [0, 1, 2]);
}

/// The same after its header came, and then it is asked for once a reader gets there.
#[test]
fn a_group_that_breaks_off_comes_again() {
    let (mut talk, reader) = missing();
    talk.world.publisher.groups.get_mut(&1).unwrap().is_whole = false;
    let lane = talk.world.publisher.send(0, 1);
    talk.settle();
    talk.world.publisher.groups.get_mut(&1).unwrap().is_whole = true;
    talk.world.publisher.cut(lane, 0x35, false);
    talk.settle();
    talk.read(reader);
    assert_eq!(talk.subs(), 2);
    assert_eq!(talk.asks(1), [(from(1), from(2))]);
    talk.start(1, 0, 1);
    talk.send(1, &[1]);
    assert_eq!(talk.read(reader), [0, 1, 2]);
}

/// A group's stream has its header, and is reset before TRACK_INFO comes. No answer names it, so only that header does.
#[test]
fn a_group_that_breaks_off_before_the_answers_comes_again() {
    let mut talk = Talk::new();
    talk.has(&[0, 1, 2]);
    talk.tell(Input::Come(Some(0), Some(Want::ALL)));
    let unread = talk.world.publisher.unread();
    for stream in unread {
        talk.world.publisher.read(stream).unwrap();
    }
    talk.world.publisher.start(0, 0, Some(0));
    let lane = talk.world.publisher.send(0, 1);
    let at = At::Group(lane);
    talk.world.deliver(&mut talk.follower, at, usize::MAX);
    talk.world.publisher.cut(lane, 0x35, false);
    talk.world.deliver(&mut talk.follower, at, usize::MAX);
    talk.settle();
    talk.send(0, &[0, 2]);
    talk.read(0);
    assert_eq!(talk.subs(), 2);
    assert_eq!(talk.asks(1), [(from(1), from(2))]);
    talk.start(1, 0, 1);
    talk.send(1, &[1]);
    assert_eq!(talk.read(0), [0, 1, 2]);
}

/// The peer says the same twice: that a group was dropped, and then the group itself.
#[test]
fn what_is_said_twice_counts_once() {
    let (mut talk, reader) = missing();
    talk.lose(0, DROP, 1, 2, 0);
    talk.lose(0, DROP, 1, 2, 0);
    assert_eq!(talk.subs(), 2);
    talk.start(1, 0, 1);
    talk.send(1, &[1]);
    for sub in [0, 1] {
        talk.world.publisher.subs[sub].settled.remove(&1);
        talk.send(sub, &[1]);
    }
    assert_eq!(talk.read(reader), [0, 1, 2]);
    assert_eq!(talk.subs(), 2);
    assert!(!talk.is_over(reader));
}

/// The peer names none of the starts between its groups. Those are more than we keep, so the lowest ones count as lost, and whoever
/// waits still goes on.
#[test]
fn gaps_that_nobody_names_dont_pile_up() {
    let mut talk = Talk::new();
    let keys: Vec<u64> = (0..100).map(|it| 2 * it).collect();
    talk.has(&keys);
    for group in talk.world.publisher.groups.iter_mut() {
        group.1.end = group.0 + 1;
    }
    let reader = talk.come(0, Want::ALL);
    talk.start(0, 0, 0);
    talk.send(0, &keys);
    // It asks for them by a few subscriptions at a time, and this peer has none.
    let mut sub = 1;
    while sub < talk.subs() {
        assert!(talk.subs() - sub <= 4);
        for (range, asked) in talk.asks(sub).into_iter().enumerate() {
            let (Anchor::Position(low, 0), Anchor::Position(high, 0)) = asked else {
                panic!("it asks for a gap");
            };
            talk.world.publisher.start(sub, range, Some(low));
            talk.lose(sub, DROP, low, high, 0);
        }
        sub += 1;
    }
    // A cover has 64 runs, so 36 of the 100 groups have no gap before the next one any more.
    assert_eq!(talk.read(reader), keys[..=36]);
    talk.lose(0, SKIP, 0, 199, 0);
    assert_eq!(talk.read(reader), keys);
}

#[test]
fn a_refused_track_ends_for_its_readers() {
    for is_answered in [false, true] {
        let mut talk = Talk::new();
        talk.has(&[0]);
        let reader = talk.come(0, Want::ALL);
        if is_answered {
            talk.start(0, 0, 0);
            talk.send(0, &[0]);
        }
        talk.world.publisher.refuse(0, 0x36);
        talk.settle();
        assert_eq!(talk.world.over, Some(0x36));
        let has = talk.read(reader);
        assert_eq!(has.len(), usize::from(is_answered));
        assert!(talk.is_over(reader));
        assert!(talk.follower.end.is_quiet());
    }
}

/// The peer answers for a range that it doesn't have any more, as it didn't hear so yet.
#[test]
fn an_answer_for_a_range_that_left_says_what_there_is() {
    let mut talk = Talk::new();
    talk.has(&[0, 1, 2, 3]);
    let reader = talk.come(
        0,
        Want {
            from: From::Time(3),
            ..Want::ALL
        },
    );
    let other = talk.come(0, NEWEST);
    talk.tell(Input::Leave(other));
    // Its update is on its way.
    let live = talk
        .asks(0)
        .iter()
        .position(|it| matches!(it.0, Anchor::Live(..)));
    talk.start(0, live.unwrap(), 3);
    assert_eq!(talk.world.closed, None);
    talk.start(0, 0, 3);
    talk.send(0, &[3]);
    assert_eq!(talk.read(reader), [3]);
    assert_eq!(talk.subs(), 1);
}

// ---- What was suspected of moq-net too

/// What a publisher does with a group that is on its way as its range leaves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Cut {
    /// It resets the stream, which loses the header, and so it names the group too.
    Named,
    /// It resets the stream after its header.
    Late,
    /// It resets the stream and never sent the group, so it sends it if the range comes back.
    Unsent,
}

/// A range leaves while one of its groups is on its way, and comes back.
#[test]
fn nobody_waits_for_a_group_whose_range_left_and_came_back() {
    for how in [Cut::Named, Cut::Late, Cut::Unsent] {
        let mut talk = Talk::new();
        talk.has(&[0, 1, 2]);
        talk.come(2, NEWEST);
        let first = talk.come(0, Want::ALL);
        talk.answer();
        talk.send(0, &[0]);
        talk.world.publisher.groups.get_mut(&1).unwrap().is_whole = false;
        let lane = talk.world.publisher.send(0, 1);
        if how == Cut::Late {
            talk.settle();
        }
        talk.tell(Input::Leave(first));
        for stream in talk.world.publisher.unread() {
            talk.world.publisher.read(stream).expect("it is right");
        }
        talk.world.publisher.groups.get_mut(&1).unwrap().is_whole = true;
        talk.world.publisher.cut(lane, 1, how == Cut::Named);
        if how == Cut::Unsent {
            talk.world.publisher.subs[0].settled.remove(&1);
        }
        talk.settle();
        let back = talk.come(0, Want::ALL);
        for _ in 0..4 {
            talk.answer();
            talk.serve();
            talk.read(back);
        }
        assert_eq!(talk.read(back), [0, 1, 2], "{how:?}");
    }
}

/// Ranges change while groups come, and each reader gets each group once.
#[test]
fn no_group_is_given_twice_as_ranges_change() {
    let mut talk = Talk::new();
    talk.has(&[0, 1, 2, 3]);
    let reader = talk.come(0, Want::ALL);
    talk.start(0, 0, 0);
    talk.send(0, &[0, 1]);
    talk.read(reader);
    for want in [
        LIVE,
        Want {
            from: From::Time(0),
            ..Want::ALL
        },
        Want {
            end: Some(3),
            ..Want::ALL
        },
        Want::ALL,
    ] {
        talk.change(reader, Some(want));
        talk.answer();
        // `Follower::read` says so if one comes again.
        talk.read(reader);
    }
    talk.serve();
    assert_eq!(talk.read(reader), [0, 1, 2, 3]);
    let sent = talk.world.publisher.sent.len();
    assert_eq!((talk.subs(), sent), (1, 4), "each went once");
}

impl Talk {
    /// The publisher answers all ranges that it can.
    pub fn answer(&mut self) {
        for sub in 0..self.subs() {
            for range in 0..self.asks(sub).len() {
                let it = &self.world.publisher.subs[sub].ranges[range];
                if it.from.is_some() || self.world.publisher.subs[sub].is_over {
                    continue;
                }
                if let Some(at) = self.world.publisher.place(&it.range, 0) {
                    self.world.publisher.start(sub, range, at);
                    self.settle();
                }
            }
        }
    }

    /// Sends all that is asked for.
    pub fn serve(&mut self) {
        for sub in 0..self.subs() {
            for key in 0..200 {
                if self.world.publisher.groups.contains_key(&key)
                    && self.world.publisher.subs[sub].is_owed(key)
                {
                    self.send(sub, &[key]);
                }
            }
        }
    }
}

/// It had all before, so the range of its next subscription has none, and yet it hears where the track ended.
#[test]
fn who_comes_back_to_a_track_that_ended_hears_so() {
    let mut talk = Talk::new();
    talk.has(&[0]);
    let reader = talk.come(0, Want::ALL);
    talk.start(0, 0, 0);
    talk.send(0, &[0]);
    assert_eq!(talk.read(reader), [0]);
    talk.change(reader, None);
    talk.world.publisher.end = Some(1);
    talk.change(reader, Some(Want::ALL));
    assert_eq!(talk.subs(), 2);
    talk.world.publisher.start(1, 0, None);
    talk.settle();
    talk.world.publisher.say_end(1);
    talk.settle();
    talk.read(reader);
    assert!(talk.is_over(reader));
}

/// Seed 17935: a range that ends after the track got none, so the track went on after that range here.
#[test]
fn a_track_can_end_before_a_range_that_got_none() {
    let mut talk = Talk::new();
    talk.has(&[0]);
    talk.world.publisher.groups.get_mut(&0).unwrap().end = 2;
    let from = |at, end| Want {
        from: From::Time(at),
        end,
        ..Want::ALL
    };
    let first = talk.come(0, Want::ALL);
    talk.start(0, 0, 0);
    talk.send(0, &[0]);
    assert_eq!(talk.read(first), [0]);
    talk.change(first, Some(from(4, Some(7))));
    let sub = talk.subs() - 1;
    let range = talk.asks(sub).len() - 1;
    talk.world.publisher.start(sub, range, None);
    talk.settle();
    // The track is at 8 now, and what is between may still come for these.
    talk.come(0, from(2, None));
    let last = talk.come_unheard(0, Want::ALL);
    let sub = talk.subs() - 1;
    talk.world.publisher.end = Some(2);
    talk.world.publisher.start(sub, 0, None);
    talk.settle();
    let wider = talk.asks(sub).len() - 1;
    talk.world.publisher.start(sub, wider, Some(0));
    talk.world.publisher.say_end(sub);
    talk.settle();
    assert_eq!(talk.read(last), [0], "{:?}", talk.asks(sub));
    assert!(talk.is_over(last));
}

// ---- What the comparison with `moq-net` found

/// A reader of old groups goes to the newest one. What is between isn't fetched, wherever it was.
#[test]
fn who_goes_to_the_newest_group_leaves_the_rest() {
    let mut talk = Talk::new();
    talk.has(&(0..100).collect::<Vec<u64>>());
    let reader = talk.come(0, Want::ALL);
    talk.start(0, 0, 0);
    talk.send(0, &[0, 1]);
    assert_eq!(talk.read(reader), [0, 1]);
    talk.change(reader, Some(NEWEST));
    talk.start(0, 0, 99);
    assert_eq!(
        (talk.subs(), talk.asks(0).len()),
        (1, 1),
        "{:?}",
        talk.asks(0)
    );
    talk.send(0, &[99]);
    assert_eq!(talk.read(reader), [0, 1, 99]);
}

/// Another reader has all that this one wants, but only the peer knows where that starts.
#[test]
fn who_wants_the_newest_group_waits_for_no_old_one() {
    let mut talk = Talk::new();
    talk.has(&(0..100).collect::<Vec<u64>>());
    talk.come(0, Want::ALL);
    talk.start(0, 0, 0);
    let live = talk.come(0, NEWEST);
    assert_eq!(talk.asks(0).len(), 2);
    talk.start(0, 1, 99);
    talk.send(0, &[99]);
    assert_eq!(talk.read(live), [99]);
}

/// All that readers want is here, and then they want more. Nothing comes twice, as it goes on by the same subscription.
#[test]
fn a_subscription_stays_for_its_readers() {
    let mut talk = Talk::new();
    talk.has(&[0, 1, 2, 3]);
    let want = |end| Want {
        end: Some(end),
        ..Want::ALL
    };
    let reader = talk.come(0, want(1));
    talk.start(0, 0, 0);
    talk.send(0, &[0, 1]);
    assert_eq!(talk.read(reader), [0, 1]);
    talk.change(reader, Some(want(3)));
    talk.answer();
    talk.serve();
    assert_eq!(talk.read(reader), [0, 1, 2, 3]);
    let sent = talk.world.publisher.sent.len();
    assert_eq!((talk.subs(), sent), (1, 4));
}

// ---- Timed groups that are lost before they say where they end

/// A track with times, from a publisher that never hears that we stopped a group. The one at 20 covers ten units, and this side lost
/// it and doesn't get it by asking again either. Gives a reader that has all before it.
fn torn(skipped: Option<(u64, u64)>) -> (Talk, usize) {
    let mut talk = Talk::new();
    talk.world.publisher.is_timed = true;
    talk.world.publisher.is_deaf = true;
    talk.has(&[0, 10, 20, 30]);
    let reader = talk.come(0, Want::ALL);
    talk.answer();
    talk.send(0, &[0, 10]);
    assert_eq!(talk.read(reader), [0, 10]);
    if let Some((from, to)) = skipped {
        talk.lose(0, SKIP, from, to, 0);
    }
    talk.send(0, &[30]);
    let lane = talk.world.publisher.send(0, 20);
    let bytes = &mut talk.world.publisher.sent[lane].bytes;
    let len = usize::from(bytes[1]);
    // It starts at its second frame, which nobody asked for.
    bytes[1 + len] = 1;
    talk.settle();
    assert!(talk.world.publisher.has_unheard, "it was stopped");
    assert_eq!(talk.read(reader), [0, 10]);
    assert_eq!(talk.subs(), 2, "it is asked for again");
    talk.answer();
    talk.lose(1, DROP, 20, 21, 0);
    (talk, reader)
}

/// Nobody names the starts behind it, so they don't wait for that for good. Seeds 16400 and 59692: also if the publisher named some of them,
/// right behind the group's start or further on.
#[test]
fn nobody_waits_for_what_a_lost_group_covered() {
    for skipped in [None, Some((21, 23)), Some((25, 26)), Some((29, 30))] {
        let (mut talk, reader) = torn(skipped);
        talk.tell(Input::Advance(999));
        assert_eq!(talk.read(reader), [0, 10], "it may still come");
        talk.tell(Input::Advance(1000));
        // They count as dropped now, so they are asked for once more, and there are none.
        assert_eq!(talk.read(reader), [0, 10]);
        assert_eq!(talk.subs(), 3);
        let missing: Vec<Asked> = match skipped {
            None => vec![(from(21), from(30))],
            Some((21, to)) => vec![(from(to), from(30))],
            Some((at, 30)) => vec![(from(21), from(at))],
            Some((at, to)) => vec![(from(21), from(at)), (from(to), from(30))],
        };
        assert_eq!(talk.asks(2), missing);
        talk.answer();
        assert_eq!(talk.read(reader), [0, 10, 30], "{skipped:?}");
    }
}

/// Seed 882: the last reader left before the time was up, so nothing is left to do then.
#[test]
fn a_lost_group_is_forgotten_with_its_subscription() {
    let (mut talk, reader) = torn(None);
    talk.leave(reader);
    // `World::drive` says so if the endpoint is busy for good.
    talk.tell(Input::Advance(1000));
    let subs = &talk.world.publisher.subs;
    assert!(subs.iter().all(|it| it.is_over || it.is_final), "{subs:?}");
}

/// Seed 7850 against our own publisher: nobody wanted what the lost group covers when its time was up, and then somebody does. The
/// publisher only says that this range starts within that group.
#[test]
fn a_lost_group_is_remembered_for_who_comes_later() {
    let (mut talk, reader) = torn(None);
    talk.come(30, NEWEST);
    let live = talk.asks(0).len() - 1;
    talk.start(0, live, 30);
    talk.change(reader, None);
    talk.tell(Input::Advance(1000));
    assert_eq!(talk.subs(), 2);
    talk.change(reader, Some(Want::ALL));
    let range = talk.asks(0).len() - 1;
    talk.start(0, range, 20);
    talk.answer();
    // Both the lost one and what may have been behind it.
    let missing = [(from(20), from(21)), (from(21), from(30))];
    assert_eq!(talk.asks(2), missing);
    talk.lose(2, DROP, 20, 21, 0);
    talk.tell(Input::Advance(2000));
    talk.answer();
    assert_eq!(talk.read(reader), [0, 10, 30]);
}

/// Seed 43250: a group came whole by another subscription, so nothing behind it is open, and what is on its way still comes.
#[test]
fn a_group_that_came_elsewhere_isnt_a_lost_one() {
    let mut talk = Talk::new();
    talk.world.publisher.is_timed = true;
    talk.world.publisher.is_deaf = true;
    talk.has(&[0, 10, 20]);
    talk.world.publisher.groups.get_mut(&20).unwrap().end = 30;
    let reader = talk.come(0, Want::ALL);
    talk.start(0, 0, 0);
    talk.send(0, &[0]);
    talk.read(reader);
    let slow = talk.world.publisher.send(0, 10);
    let later = talk.world.publisher.send(0, 20);
    for lane in [slow, later] {
        let head = talk.world.publisher.sent[lane].bytes.len() - 2;
        talk.world
            .deliver(&mut talk.follower, At::Group(lane), head);
    }
    // The first copy breaks off, and the next one is whole.
    talk.world.publisher.cut(slow, 1, false);
    talk.world
        .deliver(&mut talk.follower, At::Group(slow), usize::MAX);
    for now in [0, 500, 1000, 2000] {
        talk.tell(Input::Advance(now));
        talk.answer();
        for sub in 1..talk.subs() {
            if talk.world.publisher.subs[sub].is_owed(10) {
                talk.send(sub, &[10]);
            }
        }
        talk.read(reader);
        assert!(!talk.world.publisher.subs[0].is_over, "at {now}");
    }
    talk.settle();
    assert_eq!(talk.read(reader), [0, 10, 20]);
}
