//! A track that several subscriptions bring at a time: some by hand, and maybe one that follows the readers.

use super::direct::{NEWEST, Talk};
use super::publisher::Anchor;
use super::world::{At, Begin, Done, From, Input, Want};
use super::{DROP, OLD, SKIP};
use moq_session::Start;

/// It wants nothing by itself, and gets what comes.
fn watch(talk: &mut Talk) -> usize {
    talk.tell(Input::Come(Some(0), None));
    talk.follower.readers.len() - 1
}

/// What one of the subscriptions is called here, and which one it is there.
#[derive(Clone, Copy)]
struct Hand {
    name: u64,
    sub: usize,
}

impl Talk {
    /// One whose track nothing brings yet.
    fn alone() -> Talk {
        let mut talk = Talk::new();
        talk.tell(Input::Unfollow);
        talk
    }

    fn by_hand(&mut self, start: Begin, end: Option<u64>) -> Hand {
        let input = Input::Subscribe(start, end, 0);
        let name = self.world.tell(&mut self.follower, input);
        self.settle();
        Hand {
            name: name.expect("there is room"),
            sub: self.subs() - 1,
        }
    }

    /// The same, and the publisher says where it starts.
    fn started(&mut self, from: u64) -> Hand {
        let it = self.by_hand(Begin::Oldest, None);
        self.start(it.sub, 0, from);
        it
    }

    fn unsubscribe(&mut self, it: Hand) {
        self.tell(Input::Unsubscribe(it.name));
        self.settle();
    }

    fn done(&self, it: Hand) -> Option<Done> {
        self.world.done.get(&it.name).copied()
    }

    /// Whether this side stopped the publisher's stream with this number.
    fn is_stopped(&self, lane: usize) -> bool {
        self.world.publisher.sent[lane].is_over && !self.world.is_read(lane)
    }
}

// ---- One group twice

#[test]
fn a_group_that_comes_twice_counts_once() {
    for follows in [false, true] {
        let mut talk = if follows { Talk::new() } else { Talk::alone() };
        talk.has(&[0, 1, 2]);
        let one = talk.started(0);
        let other = talk.started(0);
        let reader = watch(&mut talk);
        talk.send(one.sub, &[0, 1]);
        assert_eq!(talk.read(reader), [0, 1]);
        talk.send(other.sub, &[0, 1, 2]);
        // `Follower::read` says so if one comes again.
        assert_eq!(talk.read(reader), [0, 1, 2]);
        talk.send(one.sub, &[2]);
        assert_eq!(talk.read(reader), [0, 1, 2]);
        assert!(talk.follower.readers[reader].cut.is_empty());
    }
}

/// How the first of two streams with a group ends.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Ends {
    Reset,
    Unsubscribed,
    Refused,
}

/// The first copy breaks off anywhere, and the other one completes the group in place, whether it is here already or comes later.
#[test]
fn another_copy_completes_a_group() {
    for ends in [Ends::Reset, Ends::Unsubscribed, Ends::Refused] {
        for is_timed in [false, true] {
            for is_late in [false, true] {
                // Miri takes a minute for each.
                for count in (0..20).step_by(if cfg!(miri) { 7 } else { 1 }) {
                    let mut talk = Talk::alone();
                    talk.world.publisher.is_timed = is_timed;
                    talk.world.publisher.width = 3;
                    talk.has(&[0]);
                    talk.world.publisher.groups.get_mut(&0).unwrap().size = 4;
                    let one = talk.started(0);
                    let other = talk.started(0);
                    let reader = watch(&mut talk);
                    let first = talk.world.publisher.send(one.sub, 0);
                    for _ in 0..count {
                        talk.world.deliver(&mut talk.follower, At::Group(first), 1);
                    }
                    talk.tell(Input::Read(reader));
                    if !is_late {
                        // It waits, unread.
                        let second = talk.world.publisher.send(other.sub, 0);
                        talk.world.deliver(&mut talk.follower, At::Group(second), 9);
                    }
                    match ends {
                        Ends::Reset => {
                            talk.world.publisher.cut(first, 1, true);
                            talk.settle();
                        }
                        Ends::Unsubscribed => talk.tell(Input::Unsubscribe(one.name)),
                        Ends::Refused => {
                            talk.world.publisher.refuse(one.sub, 7);
                            talk.settle();
                        }
                    }
                    talk.tell(Input::Read(reader));
                    if is_late {
                        talk.world.publisher.send(other.sub, 0);
                    }
                    talk.settle();
                    let what = (ends, is_timed, is_late, count);
                    assert_eq!(talk.read(reader), [0], "{what:?}");
                    assert!(talk.follower.readers[reader].cut.is_empty(), "{what:?}");
                }
            }
        }
    }
}

/// Three have it, of which two break off one after the other.
#[test]
fn a_third_copy_completes_a_group() {
    let mut talk = Talk::alone();
    talk.has(&[0]);
    talk.world.publisher.groups.get_mut(&0).unwrap().size = 9;
    let all = [0; 3].map(|_| talk.started(0));
    let reader = watch(&mut talk);
    let lanes = all.map(|it| talk.world.publisher.send(it.sub, 0));
    for (lane, count) in lanes.into_iter().zip([7, 7, 5]) {
        talk.world
            .deliver(&mut talk.follower, At::Group(lane), count);
    }
    talk.unsubscribe_unheard(all[0]);
    talk.world
        .deliver(&mut talk.follower, At::Group(lanes[1]), 5);
    talk.unsubscribe_unheard(all[1]);
    talk.settle();
    assert_eq!(talk.read(reader), [0]);
    assert!(talk.follower.readers[reader].cut.is_empty());
}

impl Talk {
    fn unsubscribe_unheard(&mut self, it: Hand) {
        self.tell(Input::Unsubscribe(it.name));
    }
}

/// One that is refused as it isn't needed any more counts for its own subscription, which ends once it has all.
#[test]
fn a_copy_that_isnt_needed_still_counts_for_its_subscription() {
    let mut talk = Talk::alone();
    talk.has(&[0, 1]);
    talk.world.publisher.end = Some(2);
    let one = talk.started(0);
    let other = talk.started(0);
    let reader = watch(&mut talk);
    talk.send(one.sub, &[0, 1]);
    let copy = talk.world.publisher.send(other.sub, 0);
    talk.settle();
    talk.send(other.sub, &[1]);
    assert!(talk.is_stopped(copy) || talk.world.is_read(copy));
    for it in [one, other] {
        assert_eq!(talk.done(it), None, "where the track ends isn't known");
        talk.world.publisher.say_end(it.sub);
        talk.settle();
        assert_eq!(talk.done(it), Some(Done::Complete));
    }
    assert_eq!(talk.read(reader), [0, 1]);
    assert!(talk.is_over(reader));
}

// ---- What one of them loses

/// How one of two subscriptions loses a group that the other still owes.
const LOSSES: [Loss; 5] = [
    Loss::Said(DROP),
    Loss::Said(SKIP),
    Loss::Said(OLD),
    Loss::Refused,
    Loss::Unsubscribed,
];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Loss {
    Said(u8),
    Refused,
    Unsubscribed,
}

impl Talk {
    fn loses(&mut self, it: Hand, how: Loss) {
        match how {
            Loss::Said(kind) => self.lose(it.sub, kind, 1, 2, 500),
            Loss::Refused => {
                self.world.publisher.refuse(it.sub, 7);
                self.settle();
                assert_eq!(self.done(it), Some(Done::Refused(7)));
            }
            Loss::Unsubscribed => {
                self.unsubscribe(it);
                assert_eq!(self.done(it), Some(Done::Unsubscribed));
            }
        }
    }
}

#[test]
fn what_one_loses_another_still_brings() {
    for how in LOSSES {
        let mut talk = Talk::alone();
        talk.has(&[0, 1, 2]);
        let one = talk.started(0);
        let other = talk.started(0);
        let reader = watch(&mut talk);
        talk.send(one.sub, &[0, 2]);
        talk.loses(one, how);
        assert_eq!(talk.read(reader), [0], "{how:?}");
        assert!(!talk.is_over(reader), "{how:?}");
        talk.send(other.sub, &[1]);
        assert_eq!(talk.read(reader), [0, 1, 2], "{how:?}");
    }
}

/// Once both lost it, nobody waits for it.
#[test]
fn what_all_lose_isnt_waited_for() {
    for first in LOSSES {
        for last in LOSSES {
            let mut talk = Talk::alone();
            talk.has(&[0, 1, 2]);
            let one = talk.started(0);
            let other = talk.started(0);
            let reader = watch(&mut talk);
            talk.send(one.sub, &[0, 2]);
            talk.loses(one, first);
            assert_eq!(talk.read(reader), [0], "{first:?} {last:?}");
            talk.loses(other, last);
            assert_eq!(talk.read(reader), [0, 2], "{first:?} {last:?}");
            // The last one that went on ended the track.
            let is_over = [first, last].iter().all(|it| !matches!(it, Loss::Said(_)));
            assert_eq!(talk.is_over(reader), is_over, "{first:?} {last:?}");
        }
    }
}

/// The follower waits for a group that a subscription by hand still owes, and asks again once that loses it too. The other way round
/// it is as before.
#[test]
fn a_follower_asks_again_for_what_all_lost() {
    for how in LOSSES {
        let mut talk = Talk::new();
        talk.has(&[0, 1, 2]);
        let reader = talk.come(0, Want::ALL);
        talk.start(0, 0, 0);
        let one = talk.started(0);
        talk.send(0, &[0, 2]);
        talk.lose(0, DROP, 1, 2, 0);
        assert_eq!(talk.read(reader), [0], "{how:?}");
        assert_eq!(talk.subs(), 2, "{how:?}: it may still come");
        talk.loses(one, how);
        if how == Loss::Said(SKIP) {
            assert_eq!(talk.read(reader), [0, 2]);
            assert_eq!(talk.subs(), 2, "there is none");
            continue;
        }
        assert_eq!(talk.subs(), 3, "{how:?}");
        talk.start(2, 0, 1);
        talk.send(2, &[1]);
        assert_eq!(talk.read(reader), [0, 1, 2], "{how:?}");
    }
}

/// What one says of a group that never was is true for all once no other owes it.
#[test]
fn what_one_by_hand_loses_a_follower_still_brings() {
    for how in LOSSES {
        let mut talk = Talk::new();
        talk.has(&[0, 1, 2]);
        let reader = talk.come(0, Want::ALL);
        talk.start(0, 0, 0);
        let one = talk.started(0);
        talk.send(one.sub, &[0, 2]);
        talk.loses(one, how);
        assert_eq!(talk.read(reader), [0], "{how:?}");
        talk.send(0, &[1]);
        assert_eq!(talk.read(reader), [0, 1, 2], "{how:?}");
        assert_eq!(talk.subs(), 2, "{how:?}: nothing is asked for again");
        assert_eq!(talk.world.over, None);
    }
}

// ---- One after another

/// One that ends with the track doesn't end it for who reads what another one still brings.
#[test]
fn a_track_is_over_with_its_last_subscription() {
    let mut talk = Talk::alone();
    talk.has(&[0, 1, 2]);
    let one = talk.by_hand(Begin::Oldest, Some(1));
    let other = talk.by_hand(Begin::At(1), Some(3));
    talk.start(one.sub, 0, 0);
    talk.start(other.sub, 0, 1);
    let reader = watch(&mut talk);
    talk.send(one.sub, &[0]);
    assert_eq!(talk.done(one), Some(Done::Complete));
    assert_eq!(talk.read(reader), [0]);
    assert!(!talk.is_over(reader));
    talk.send(other.sub, &[1, 2]);
    assert_eq!(talk.done(other), Some(Done::Complete));
    assert_eq!(talk.read(reader), [0, 1, 2]);
    assert!(talk.is_over(reader));
}

/// The peer ends the track for a follower, and then goes on with it for a subscription by hand. That is over for the readers
/// only once both are.
#[test]
fn a_track_that_ends_for_a_follower_goes_on_by_hand() {
    let mut talk = Talk::new();
    talk.has(&[0, 1]);
    let reader = talk.come(0, Want::ALL);
    talk.start(0, 0, 0);
    let one = talk.started(0);
    talk.send(0, &[0, 1]);
    talk.world.publisher.end = Some(2);
    talk.world.publisher.say_end(0);
    talk.settle();
    assert_eq!(talk.read(reader), [0, 1]);
    assert!(!talk.is_over(reader));
    talk.has(&[0, 1, 2]);
    talk.send(one.sub, &[0, 1, 2]);
    assert_eq!(talk.read(reader), [0, 1, 2]);
    assert!(!talk.is_over(reader));
    talk.unsubscribe(one);
    assert_eq!(talk.read(reader), [0, 1, 2]);
    assert!(talk.is_over(reader));
}

/// The last groups of one are on their way as it ends, and the next one takes its place, before or after that. No reader misses any,
/// or hears of an end.
#[test]
fn one_takes_the_place_of_another() {
    for is_first in [false, true] {
        let mut talk = Talk::alone();
        talk.has(&[0, 1, 2, 3]);
        let one = talk.started(0);
        let reader = watch(&mut talk);
        talk.send(one.sub, &[0]);
        assert_eq!(talk.read(reader), [0]);
        let lane = talk.world.publisher.send(one.sub, 1);
        talk.world.deliver(&mut talk.follower, At::Group(lane), 6);
        if is_first {
            talk.unsubscribe_unheard(one);
        }
        let next = talk.by_hand(Begin::At(1), None);
        if !is_first {
            talk.unsubscribe_unheard(one);
        }
        talk.settle();
        assert_eq!(talk.done(one), Some(Done::Unsubscribed));
        assert_eq!(talk.done(next), None);
        talk.start(next.sub, 0, 1);
        talk.send(next.sub, &[1, 2, 3]);
        let all = talk.read(reader);
        assert!(
            all == [0, 1, 2, 3] || is_first && all == [0, 2, 3],
            "{all:?}"
        );
        assert!(!talk.is_over(reader));
    }
}

/// A track that ended with its subscription goes on with the next one.
#[test]
fn a_track_goes_on_with_another_subscription() {
    let mut talk = Talk::alone();
    talk.has(&[0, 1, 2]);
    let one = talk.by_hand(Begin::Oldest, Some(1));
    talk.start(one.sub, 0, 0);
    talk.send(one.sub, &[0]);
    let early = watch(&mut talk);
    assert_eq!(talk.read(early), [0]);
    assert!(talk.is_over(early));
    let next = talk.by_hand(Begin::At(1), None);
    let reader = watch(&mut talk);
    talk.start(next.sub, 0, 1);
    talk.send(next.sub, &[1, 2]);
    assert_eq!(talk.read(reader), [0, 1, 2]);
    assert!(!talk.is_over(reader));
}

/// Two that nobody read from yet, and each wants the newest group.
#[test]
fn two_can_ask_at_the_same_time() {
    let mut talk = Talk::alone();
    talk.has(&[4, 5]);
    let input = || Input::Subscribe(Begin::Newest, None, 0);
    let names = [0; 2].map(|_| talk.world.tell(&mut talk.follower, input()));
    assert!(names.iter().all(Option::is_some));
    talk.settle();
    assert_eq!(talk.subs(), 2);
    talk.start(0, 0, 5);
    talk.start(1, 0, 5);
    talk.send(0, &[5]);
    talk.send(1, &[5]);
    let reader = watch(&mut talk);
    assert_eq!(talk.read(reader), [5]);
}

// ---- Which one is meant

#[test]
fn a_change_is_for_one_of_them() {
    let mut talk = Talk::alone();
    talk.has(&[0, 1, 2, 3]);
    let one = talk.started(0);
    let other = talk.started(0);
    let before = talk.asks(other.sub);
    talk.tell(Input::Update(one.name, 3, Some(2)));
    talk.settle();
    assert_ne!(talk.asks(one.sub), before);
    assert_eq!(talk.asks(other.sub), before);
    talk.answer();
    talk.send(one.sub, &[0, 1]);
    assert_eq!(talk.done(one), Some(Done::Complete));
    let reader = watch(&mut talk);
    talk.read(reader);
    talk.send(other.sub, &[2]);
    assert_eq!(talk.read(reader), [0, 1, 2]);
    assert_eq!(talk.done(other), None);
    talk.unsubscribe(other);
    assert_eq!(talk.done(other), Some(Done::Unsubscribed));
    talk.read(reader);
    assert!(talk.is_over(reader));
    assert!(
        !talk
            .world
            .publisher
            .subs
            .iter()
            .any(|it| !it.is_over && !it.is_final)
    );
}

/// Two streams with one group on the same subscription are the peer's mistake, and nothing waits for the second one.
#[test]
fn a_second_copy_on_the_same_subscription_is_stopped() {
    let mut talk = Talk::alone();
    talk.has(&[0]);
    talk.world.publisher.groups.get_mut(&0).unwrap().size = 5;
    let one = talk.started(0);
    talk.started(0);
    let reader = watch(&mut talk);
    let first = talk.world.publisher.send(one.sub, 0);
    talk.world.deliver(&mut talk.follower, At::Group(first), 7);
    talk.world.publisher.subs[one.sub].settled.remove(&0);
    let again = talk.world.publisher.send(one.sub, 0);
    talk.world.deliver(&mut talk.follower, At::Group(again), 9);
    assert!(talk.is_stopped(again));
    assert!(!talk.world.publisher.sent[first].is_over);
    talk.settle();
    assert_eq!(talk.read(reader), [0]);
}

/// Another track of the peer's can't be mixed with one that comes already.
#[test]
fn what_feeds_a_track_has_the_same_names() {
    let mut talk = Talk::alone();
    let track = talk.follower.track;
    talk.by_hand(Begin::Oldest, None);
    let end = &mut talk.follower.end;
    for (path, name) in [("a", "w"), ("b", "v")] {
        let other = end.subscribe(path, None, name, Start::Oldest, None, 0, track);
        assert!(other.is_none(), "{path} {name}");
        assert!(!end.follow(path, None, name, track, None));
    }
    assert!(end.follow("a", None, "v", track, None));
    assert!(!end.follow("a", None, "v", track, None), "it is followed");
}

/// What a track is never changes, so a peer that says otherwise to the second one ends that alone.
#[test]
fn a_track_is_the_same_for_all() {
    let mut talk = Talk::alone();
    talk.has(&[0]);
    let one = talk.started(0);
    talk.world.publisher.is_timed = true;
    let other = talk.by_hand(Begin::Oldest, None);
    assert!(matches!(talk.done(other), Some(Done::Refused(_))));
    assert_eq!(talk.done(one), None);
    talk.world.publisher.is_timed = false;
    talk.send(one.sub, &[0]);
    let reader = watch(&mut talk);
    assert_eq!(talk.read(reader), [0]);
}

// ---- With one that follows

/// It joins a subscription that is under way or about to end, and that one stays as the follower leaves.
#[test]
fn a_track_can_be_followed_besides() {
    let mut talk = Talk::alone();
    talk.has(&[0, 1, 2, 3]);
    let one = talk.started(0);
    talk.send(one.sub, &[0]);
    talk.tell(Input::Follow(None));
    let reader = talk.come(0, Want::ALL);
    assert_eq!(talk.read(reader), [0]);
    let main = talk.subs() - 1;
    assert_ne!(main, one.sub, "it asks by itself");
    talk.answer();
    talk.send(main, &[1]);
    assert_eq!(talk.read(reader), [0, 1]);
    talk.tell(Input::Unfollow);
    talk.settle();
    assert_eq!(talk.done(one), None);
    assert!(!talk.is_over(reader));
    talk.send(one.sub, &[1, 2]);
    assert_eq!(talk.read(reader), [0, 1, 2]);
    talk.tell(Input::Follow(None));
    talk.settle();
    talk.unsubscribe(one);
    talk.read(reader);
    assert!(!talk.is_over(reader), "it is followed");
    talk.answer();
    talk.serve();
    assert_eq!(talk.read(reader), [0, 1, 2, 3]);
}

/// A reader of the newest groups waits for what the peer says to its own subscription, whatever came by hand.
#[test]
fn a_follower_starts_where_its_own_subscription_does() {
    let mut talk = Talk::new();
    talk.has(&[0, 1, 2]);
    let one = talk.started(0);
    talk.send(one.sub, &[0]);
    let reader = talk.come(0, NEWEST);
    assert_eq!(talk.read(reader), []);
    let main = talk.subs() - 1;
    talk.start(main, 0, 2);
    talk.send(one.sub, &[1, 2]);
    assert_eq!(talk.read(reader), [2]);
}

/// Seed 43913: all that a range has came before, so the peer wasn't asked for it, and nobody would say where it starts.
#[test]
fn a_range_that_has_all_starts_too() {
    let mut talk = Talk::new();
    talk.has(&[0, 1, 2, 3]);
    let live = |max, end| Want {
        from: From::Live(Some(300), Some(max)),
        end,
        ..Want::ALL
    };
    // Another one keeps the subscription.
    talk.come(0, NEWEST);
    let first = talk.come(0, live(2000, None));
    talk.start(0, 0, 3);
    talk.start(0, 1, 0);
    talk.send(0, &[0, 1, 2, 3]);
    // An update is under way, so the next one says both that this one left and that another came.
    talk.world.is_stuck = true;
    talk.come(
        0,
        Want {
            from: From::Time(9),
            ..Want::ALL
        },
    );
    talk.leave(first);
    let reader = talk.come(0, live(500, Some(3)));
    talk.world.is_stuck = false;
    talk.world.write(&mut talk.follower);
    talk.world.drive(&mut talk.follower);
    talk.settle();
    let is_there = |it: &(Anchor, Anchor)| matches!(it.0, Anchor::Live(Some(300), _));
    assert!(!talk.asks(0).iter().any(is_there), "it has all of that");
    // The newest one was here as it came.
    assert_eq!(talk.read(reader), [3]);
    assert!(talk.is_over(reader));
}

/// The peer refuses one by hand. The follower goes on, and the other way round only the application hears of it.
#[test]
fn a_refusal_is_for_one_of_them() {
    let mut talk = Talk::new();
    talk.has(&[0, 1]);
    let reader = talk.come(0, Want::ALL);
    talk.start(0, 0, 0);
    let one = talk.started(0);
    let other = talk.started(0);
    talk.world.publisher.refuse(one.sub, 9);
    talk.settle();
    assert_eq!(talk.done(one), Some(Done::Refused(9)));
    talk.send(0, &[0]);
    assert_eq!(talk.read(reader), [0]);
    assert_eq!(talk.world.over, None);
    talk.world.publisher.refuse(0, 9);
    talk.settle();
    assert_eq!(talk.world.over, Some(9));
    assert_eq!(talk.done(other), None);
    talk.send(other.sub, &[1]);
    assert_eq!(talk.read(reader), [0, 1]);
    assert!(!talk.is_over(reader));
}
