//! What a caller sees: who is woken, what it reads, and that the budget holds.

use rattle_track::{Config, Event, Group, Reader, Step, Taken, Track, Tracks};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::task::{Context, Poll, Wake, Waker};

#[derive(Default)]
struct Task {
    woken: AtomicUsize,
}

impl Wake for Task {
    fn wake(self: Arc<Self>) {
        self.woken.fetch_add(1, Ordering::Relaxed);
    }
}

/// A reader, and how often it was woken since it last asked.
struct Viewer {
    reader: Reader,
    task: Arc<Task>,
}

impl Viewer {
    fn new(tracks: &mut Tracks, track: Track, start: Option<u64>, budget: u64) -> Self {
        let reader = tracks
            .open_reader(track, start, u64::MAX, budget)
            .expect("room");
        Self {
            reader,
            task: Arc::default(),
        }
    }

    fn is_woken(&self) -> bool {
        self.task.woken.load(Ordering::Relaxed) > 0
    }

    fn poll(&mut self, tracks: &mut Tracks) -> Option<Step> {
        self.task = Arc::default();
        let waker = Waker::from(self.task.clone());
        match tracks.poll(&self.reader, &mut Context::from_waker(&waker)) {
            Poll::Ready(step) => Some(step),
            Poll::Pending => None,
        }
    }

    /// All until it has to wait, or until the end.
    fn read(&mut self, tracks: &mut Tracks) -> Vec<Step> {
        let mut steps = Vec::new();
        while let Some(step) = self.poll(tracks) {
            steps.push(step);
            if step == Step::End {
                break;
            }
        }
        steps
    }
}

fn open(config: Config) -> (Tracks, Track) {
    let mut tracks = Tracks::new(config);
    let track = tracks.commands().open_track(None, 0, true).expect("room");
    (tracks, track)
}

/// A finished group with one frame.
fn publish(tracks: &mut Tracks, track: Track, key: u64, bytes: &[u8]) {
    let mut commands = tracks.commands();
    let group = commands.begin(track, key).expect("room");
    assert!(matches!(
        commands.write(group, bytes, true),
        Some(Taken::All)
    ));
    assert!(commands.finish(group));
}

#[test]
fn all_that_can_happen_wakes() {
    let (mut tracks, track) = open(Config::new(1 << 20));
    let mut viewers: Vec<_> = (0..3)
        .map(|_| Viewer::new(&mut tracks, track, None, u64::MAX))
        .collect();
    let mut check = |tracks: &mut Tracks, steps: &[Step]| {
        for viewer in &mut viewers {
            assert_eq!(viewer.is_woken(), !steps.is_empty());
            assert_eq!(viewer.read(tracks), steps);
            assert!(!viewer.is_woken());
        }
    };
    check(&mut tracks, &[]);
    let group = tracks.commands().begin(track, 0).expect("room");
    check(&mut tracks, &[Step::Group(0)]);
    // One chunk of a frame, and then the rest.
    tracks.commands().write(group, b"ab", false);
    let (len, last) = (2, false);
    check(&mut tracks, &[Step::Chunk { len, last }]);
    tracks.commands().write(group, b"c", true);
    let (len, last) = (1, true);
    check(&mut tracks, &[Step::Chunk { len, last }]);
    tracks.commands().finish(group);
    check(&mut tracks, &[Step::Finished(0)]);
    tracks.commands().finish_track(track);
    check(&mut tracks, &[Step::End]);
}

#[test]
fn whoever_parked_is_woken() {
    // What each of these does has to reach a reader that waits for it.
    type Act = fn(&mut Tracks, Track);
    let acts: [(Act, bool); 6] = [
        (
            |tracks, track| {
                tracks.commands().begin(track, 1);
            },
            false,
        ),
        (|tracks, track| tracks.commands().finish_track(track), false),
        (|tracks, track| tracks.commands().close_track(track), false),
        (|tracks, _| tracks.commands().end(), false),
        // A later group, by which the reader gives up on this one.
        (
            |tracks, track| {
                tracks.commands().begin(track, 1);
                tracks.commands().advance(8);
            },
            true,
        ),
        (|tracks, _| *tracks = Tracks::new(Config::new(1)), true),
    ];
    for (index, (act, is_in_group)) in acts.into_iter().enumerate() {
        let (mut tracks, track) = open(Config::new(1 << 20));
        let group = tracks.commands().begin(track, 0).expect("room");
        let mut viewer = Viewer::new(&mut tracks, track, None, 5);
        assert_eq!(viewer.read(&mut tracks), [Step::Group(0)]);
        if !is_in_group {
            tracks.commands().finish(group);
            assert!(viewer.is_woken());
            assert_eq!(viewer.read(&mut tracks), [Step::Finished(0)]);
        }
        assert!(!viewer.is_woken());
        act(&mut tracks, track);
        assert!(viewer.is_woken(), "{index}");
    }
}

#[test]
fn a_dropped_engine_wakes_all() {
    let (mut tracks, track) = open(Config::new(1 << 20));
    let mut viewers: Vec<_> = (0..100)
        .map(|_| Viewer::new(&mut tracks, track, None, u64::MAX))
        .collect();
    for viewer in &mut viewers {
        assert_eq!(viewer.poll(&mut tracks), None);
    }
    drop(tracks);
    assert!(viewers.iter().all(Viewer::is_woken));
}

#[test]
fn the_last_waker_counts() {
    let (mut tracks, track) = open(Config::new(1 << 20));
    let mut viewer = Viewer::new(&mut tracks, track, None, u64::MAX);
    assert_eq!(viewer.poll(&mut tracks), None);
    let before = viewer.task.clone();
    assert_eq!(viewer.poll(&mut tracks), None);
    assert_eq!(before.woken.load(Ordering::Relaxed), 0);
    tracks.commands().begin(track, 0);
    assert!(viewer.is_woken());
    assert_eq!(before.woken.load(Ordering::Relaxed), 0);
}

#[test]
fn an_evicted_group_is_asked_for_once() {
    let (mut tracks, track) = open(Config::new(1 << 20));
    for key in 0..3 {
        publish(&mut tracks, track, key, b"group");
    }
    tracks.commands().resize(0);
    tracks.commands().resize(1 << 20);
    assert_eq!(tracks.engine().group_size(track, 0), 0);
    while tracks.commands().pop_event().is_some() {}
    let mut viewers: Vec<_> = (0..3)
        .map(|_| Viewer::new(&mut tracks, track, Some(0), u64::MAX))
        .collect();
    for viewer in &mut viewers {
        assert_eq!(viewer.read(&mut tracks), [Step::Group(0)]);
    }
    let events: Vec<_> = std::iter::from_fn(|| tracks.commands().pop_event())
        .filter(|it| matches!(it, Event::Fetch { .. }))
        .collect();
    assert!(matches!(events[..], [Event::Fetch { key: 0, .. }]));
    // The answer is a group as any other.
    publish(&mut tracks, track, 0, b"again");
    for viewer in &mut viewers {
        assert!(viewer.is_woken());
        let (len, last) = (5, true);
        assert_eq!(viewer.poll(&mut tracks), Some(Step::Chunk { len, last }));
        assert_eq!(tracks.bytes(&viewer.reader), Some(&b"again"[..]));
    }
}

#[test]
fn a_late_group_is_waited_for() {
    let (mut tracks, track) = open(Config::new(1 << 20).with_grace(10));
    let mut viewer = Viewer::new(&mut tracks, track, Some(0), u64::MAX);
    publish(&mut tracks, track, 0, b"0");
    publish(&mut tracks, track, 3, b"3");
    assert_eq!(viewer.read(&mut tracks).last(), Some(&Step::Finished(0)));
    publish(&mut tracks, track, 1, b"1");
    assert!(viewer.is_woken());
    assert_eq!(viewer.read(&mut tracks).first(), Some(&Step::Group(1)));
    // The other one doesn't come.
    assert_eq!(tracks.engine().due(), 10);
    tracks.commands().advance(10);
    assert!(viewer.is_woken());
    assert_eq!(
        viewer.read(&mut tracks)[..2],
        [Step::Skipped(2), Step::Group(3)]
    );
}

#[test]
fn never_costs_more_than_its_limit() {
    let max = 4096;
    let (mut tracks, track) = open(Config::new(1 << 20).with_max(max).with_slabs(1024, 1 << 12));
    let mut short = 0;
    for key in 0..200 {
        let mut commands = tracks.commands();
        let Some(group) = commands.begin(track, key) else {
            continue;
        };
        for _ in 0..key % 40 {
            let took = commands.write(group, &[7; 300], false);
            assert!(commands.used() <= max);
            short += usize::from(!matches!(took, Some(Taken::All)));
            if took.is_none() {
                break;
            }
        }
    }
    assert!(short > 0, "nothing reached the limit");
    tracks.commands().close_track(track);
    assert_eq!(tracks.engine().used(), 0);
}

/// The end of a frame may find no room either, and the writer has to hear of it.
#[test]
fn an_empty_write_can_be_refused() {
    let max = 4096;
    let (mut tracks, track) = open(Config::new(1 << 20).with_max(max).with_slabs(1024, 1 << 12));
    let mut commands = tracks.commands();
    let group = commands.begin(track, 0).expect("room");
    // One frame that grows can't be evicted.
    while matches!(commands.write(group, &[7; 64], false), Some(Taken::All)) {}
    // An empty chunk still takes a place.
    while matches!(commands.write(group, b"", false), Some(Taken::All)) {}
    let took = commands.write(group, b"", true);
    assert!(matches!(took, Some(Taken::Part(0))));
    // There is no whole frame, so it can't be finished.
    assert!(!commands.finish(group));
}

#[test]
fn nothing_happens_after_the_end() {
    let (mut tracks, track) = open(Config::new(1 << 20));
    publish(&mut tracks, track, 0, b"0");
    let mut viewer = Viewer::new(&mut tracks, track, Some(0), u64::MAX);
    tracks.commands().end();
    assert_eq!(viewer.read(&mut tracks), [Step::End]);
    assert!(tracks.commands().begin(track, 1).is_none());
    assert!(tracks.commands().open_track(None, 0, false).is_none());
    assert_eq!(tracks.engine().allocated(), 0);
    assert_eq!(tracks.engine().used(), 0);
}

/// A task that asks twice, as in a `select!`, would never sleep if its own question woke it.
#[test]
fn asking_again_wakes_nobody() {
    let (mut tracks, track) = open(Config::new(1 << 20).with_grace(100));
    let mut tail = Viewer::new(&mut tracks, track, None, u64::MAX);
    let mut gap = Viewer::new(&mut tracks, track, Some(1), u64::MAX);
    let check = |tracks: &mut Tracks, viewer: &mut Viewer| {
        viewer.read(tracks);
        for _ in 0..3 {
            assert_eq!(viewer.poll(tracks), None);
            assert!(!viewer.is_woken());
        }
    };
    check(&mut tracks, &mut tail);
    // Also in a group that grows.
    tracks.commands().begin(track, 0).expect("room");
    check(&mut tracks, &mut tail);
    publish(&mut tracks, track, 5, b"5");
    check(&mut tracks, &mut gap);
    // Its gap is another one now, and it waits again.
    publish(&mut tracks, track, 3, b"3");
    assert!(gap.is_woken());
    check(&mut tracks, &mut gap);
    tracks.commands().begin(track, 1).expect("room");
    assert!(gap.is_woken());
    assert_eq!(gap.poll(&mut tracks), Some(Step::Group(1)));
}

#[test]
fn the_newest_group_has_no_deadline() {
    let (mut tracks, track) = open(Config::new(1 << 20));
    let group = tracks.commands().begin(track, 0).expect("room");
    let mut viewer = Viewer::new(&mut tracks, track, None, 5);
    assert_eq!(viewer.read(&mut tracks), [Step::Group(0)]);
    // No later group comes, but this one goes on.
    tracks.commands().finish_track(track);
    assert_eq!(viewer.read(&mut tracks), []);
    tracks.commands().advance(100);
    assert_eq!(viewer.read(&mut tracks), []);
    tracks.commands().write(group, b"late", true);
    tracks.commands().finish(group);
    assert!(viewer.is_woken());
    let (len, last) = (4, true);
    assert_eq!(
        viewer.read(&mut tracks),
        [Step::Chunk { len, last }, Step::Finished(0), Step::End]
    );
}

#[test]
fn a_finished_track_still_has_its_newest_group() {
    let (mut tracks, track) = open(Config::new(1 << 20));
    publish(&mut tracks, track, 0, b"0");
    publish(&mut tracks, track, 1, b"1");
    tracks.commands().finish_track(track);
    let mut viewer = Viewer::new(&mut tracks, track, None, u64::MAX);
    let (len, last) = (1, true);
    assert_eq!(
        viewer.read(&mut tracks),
        [
            Step::Group(1),
            Step::Chunk { len, last },
            Step::Finished(1),
            Step::End
        ]
    );
}

/// A group in two tracks, as the newest of both, and a reader of each that waits in it.
fn shared() -> (Tracks, [Track; 2], Group, [Viewer; 2]) {
    let (mut tracks, first) = open(Config::new(1 << 20));
    let mut commands = tracks.commands();
    let second = commands.open_track(None, 0, true).expect("room");
    let group = commands.begin(first, 0).expect("room");
    assert!(commands.share(second, 0, group));
    drop(commands);
    let viewers = [first, second].map(|track| {
        let mut viewer = Viewer::new(&mut tracks, track, None, 5);
        assert_eq!(viewer.read(&mut tracks), [Step::Group(0)]);
        viewer
    });
    (tracks, [first, second], group, viewers)
}

#[test]
fn another_track_sets_no_deadline() {
    for index in 0..2 {
        let (mut tracks, ids, _, mut viewers) = shared();
        tracks.commands().begin(ids[index], 1).expect("room");
        for viewer in &mut viewers {
            assert_eq!(viewer.read(&mut tracks), []);
        }
        tracks.commands().advance(5);
        assert!(viewers[index].is_woken());
        let steps = viewers[index].read(&mut tracks);
        assert_eq!(steps, [Step::Dropped(0), Step::Group(1)]);
        assert_eq!(viewers[1 - index].read(&mut tracks), []);
    }
}

#[test]
fn a_track_that_closes_leaves_nobody_in_a_shared_group() {
    for index in 0..2 {
        let (mut tracks, ids, group, mut viewers) = shared();
        tracks.commands().close_track(ids[index]);
        assert!(viewers[index].is_woken());
        let steps = viewers[index].read(&mut tracks);
        assert_eq!(steps, [Step::Dropped(0), Step::End]);
        // The other one still has it.
        assert_eq!(viewers[1 - index].read(&mut tracks), []);
        tracks.commands().write(group, b"0", true);
        assert!(viewers[1 - index].is_woken());
    }
}

#[test]
fn a_pin_ends_with_its_track() {
    // It isn't the one that the group is billed to.
    let (mut tracks, [first, second], group, _) = shared();
    let mut commands = tracks.commands();
    commands.write(group, b"0", true);
    commands.finish(group);
    commands.pin(second, 0, 0).expect("room");
    commands.begin(second, 1).expect("room");
    commands.finish_track(first);
    commands.resize(0);
    assert!(commands.group_size(second, 0) > 0);
    commands.finish_track(second);
    commands.resize(0);
    assert_eq!(commands.group_size(second, 0), 0);
    drop(commands);

    // The first group of the pin is gone before.
    let (mut tracks, track) = open(Config::new(1 << 20));
    let group = tracks.commands().begin(track, 0).expect("room");
    publish(&mut tracks, track, 1, b"1");
    publish(&mut tracks, track, 2, b"2");
    let mut commands = tracks.commands();
    commands.pin(track, 0, 1).expect("room");
    commands.abort(group);
    commands.resize(0);
    assert!(commands.group_size(track, 1) > 0);
    commands.finish_track(track);
    commands.resize(0);
    assert_eq!(commands.group_size(track, 1), 0);
}

#[test]
fn a_track_shows_a_group_once() {
    let (mut tracks, [_, second], group, [_, mut viewer]) = shared();
    // It isn't the one that the group is billed to.
    assert!(!tracks.commands().share(second, 1, group));
    // So nothing came after it, and it has no deadline.
    tracks.commands().advance(100);
    assert_eq!(viewer.read(&mut tracks), []);
}

#[test]
fn a_closed_track_gives_no_more_of_a_shared_group() {
    for index in 0..2 {
        let (mut tracks, ids, group, mut viewers) = shared();
        // It is there before the reader looks again.
        tracks.commands().write(group, b"0", true);
        tracks.commands().close_track(ids[index]);
        let steps = viewers[index].read(&mut tracks);
        assert_eq!(steps, [Step::Dropped(0), Step::End]);
        let (len, last) = (1, true);
        let steps = viewers[1 - index].read(&mut tracks);
        assert_eq!(steps, [Step::Chunk { len, last }]);
    }
}

/// What tracks remember of other groups is billed too, and what has no room isn't remembered.
#[test]
fn gaps_never_cost_more_than_the_limit() {
    let config = Config::new(1 << 20).with_max(512).with_grace(1000);
    let (mut tracks, track) = open(config);
    for key in 0..50 {
        let group = tracks.commands().begin(track, 2 * key).expect("room");
        tracks.commands().abort(group);
        // The group costs 256 and each gap 64, so four of them stay at most.
        assert_eq!(tracks.engine().used(), 64 * key.min(4));
    }
    // The reader of a gap that was given up goes on, and that of one that is left waits.
    let mut early = Viewer::new(&mut tracks, track, Some(1), u64::MAX);
    assert!(matches!(early.poll(&mut tracks), Some(Step::Skipped(_))));
    let mut late = Viewer::new(&mut tracks, track, Some(97), u64::MAX);
    assert_eq!(late.poll(&mut tracks), None);
}

/// Without a group that could pay, what is remembered would take all the room for good.
#[test]
fn what_is_remembered_makes_room() {
    let config = Config::new(1 << 20).with_max(4096).with_grace(1000);
    let (mut tracks, track) = open(config);
    for key in 0..100 {
        publish(&mut tracks, track, key, b"0");
        // Evicts all but the newest group, and no write pays for what that leaves on record.
        tracks.commands().resize(0);
        tracks.commands().resize(1 << 20);
    }
}

/// Groups that grow can fill the maximum with no whole group to evict, and lose their front then.
#[test]
fn a_long_group_never_stops() {
    let config = Config::new(1 << 20).with_max(1 << 16);
    let (mut tracks, track) = open(config);
    let group = tracks.commands().begin(track, 0).expect("room");
    for _ in 0..1000 {
        let took = tracks.commands().write(group, &[7; 1000], true);
        assert!(matches!(took, Some(Taken::All)));
    }
}

/// A slab has the small groups of many tracks, and not one each among the large frames that come between.
#[test]
fn small_groups_share_a_slab() {
    let config = Config::new(1 << 16).with_slabs(1 << 16, 8);
    let (mut tracks, large) = open(config);
    for key in 0..100 {
        let small = tracks.commands().open_track(None, 0, false).expect("room");
        publish(&mut tracks, small, 0, b"catalog");
        publish(&mut tracks, large, key, &[7; 60_000]);
    }
}

#[test]
fn a_session_sheds_only_what_it_pays_for() {
    let mut tracks = Tracks::new(Config::new(1 << 20));
    let mut commands = tracks.commands();
    let session = commands.open_session(Some(4000), false).expect("room");
    let first = commands.open_track(None, 0, false).expect("room");
    let [second, third] = [0, 1].map(|rank| {
        commands
            .open_track(Some(session), rank, false)
            .expect("room")
    });
    let group = commands.begin(first, 0).expect("room");
    assert!(commands.share(second, 0, group));
    commands.write(group, &[7; 1000], true);
    // Half a frame, which can only go with the whole group.
    commands.write(group, &[7; 1000], false);
    let size = commands.group_size(first, 0);
    let other = commands.begin(third, 0).expect("room");
    for _ in 0..10 {
        commands.write(other, &[7; 1000], true);
    }
    assert_eq!(commands.group_size(first, 0), size);
    assert!(commands.tab(session) <= 4000);
}
