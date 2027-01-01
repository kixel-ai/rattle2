//! What a caller sees: who is woken, what it reads, and that the budget holds.

use rattle_track::{
    Commands, Config, Ended, Event, Moment, Newest, Order, Range, Reader, Start, Step, Taken,
    Track, Tracks,
};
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
            if matches!(step, Step::End(_)) {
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
    assert!(matches!(commands.write(group, bytes, 0), Some(Taken::All)));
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
    tracks.commands().write(group, b"ab", 1);
    let (len, left) = (2, 1);
    check(&mut tracks, &[Step::Chunk { len, left }]);
    tracks.commands().write(group, b"c", 0);
    let (len, left) = (1, 0);
    check(&mut tracks, &[Step::Chunk { len, left }]);
    tracks.commands().finish(group);
    check(&mut tracks, &[Step::Finished(0)]);
    tracks.commands().finish_track(track);
    check(&mut tracks, &[Step::End(Ended::Finished)]);
}

/// Its readers get all that came, whether they wait or come later.
#[test]
fn all_that_came_of_a_cut_group_is_read() {
    let (mut tracks, track) = open(Config::new(1 << 20));
    let group = tracks.commands().begin(track, 0).expect("room");
    let mut viewer = Viewer::new(&mut tracks, track, None, u64::MAX);
    tracks.commands().write(group, b"front", 0);
    let (len, left) = (5, 0);
    let came = [Step::Group(0), Step::Chunk { len, left }];
    assert_eq!(viewer.read(&mut tracks), came);
    assert!(tracks.commands().cut(group));
    assert!(viewer.is_woken());
    assert_eq!(viewer.read(&mut tracks), [Step::Cut(0)]);
    let mut late = Viewer::new(&mut tracks, track, Some(0), u64::MAX);
    let all = late.read(&mut tracks);
    assert_eq!(all, [came[0], came[1], Step::Cut(0)]);
    // One that ended is still whole.
    let group = tracks.commands().begin(track, 1).expect("room");
    tracks.commands().write(group, b"all", 0);
    assert!(tracks.commands().finish(group));
    tracks.commands().cut(group);
    assert_eq!(viewer.read(&mut tracks).last(), Some(&Step::Finished(1)));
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
fn closing_reader_does_not_wake_it() {
    let (mut tracks, track) = open(Config::new(1 << 20));
    let reader = tracks
        .open_reader(track, None, u64::MAX, u64::MAX)
        .expect("room");
    let task = Arc::new(Task::default());
    let waker = Waker::from(task.clone());
    assert!(
        tracks
            .poll(&reader, &mut Context::from_waker(&waker))
            .is_pending()
    );
    assert!(tracks.close_reader(reader).is_none());
    assert_eq!(task.woken.load(Ordering::Relaxed), 0);
}

#[test]
fn a_foreign_reader_cannot_free_a_waker_slot() {
    let (mut first, first_track) = open(Config::new(1 << 20));
    let first_reader = first
        .open_reader(first_track, None, u64::MAX, u64::MAX)
        .expect("room");
    let (mut second, second_track) = open(Config::new(1 << 20));
    let second_reader = second
        .open_reader(second_track, None, u64::MAX, u64::MAX)
        .expect("room");
    let task = Arc::new(Task::default());
    let waker = Waker::from(task.clone());
    assert!(
        second
            .poll(&second_reader, &mut Context::from_waker(&waker))
            .is_pending()
    );
    assert_eq!(
        second.poll(&first_reader, &mut Context::from_waker(Waker::noop())),
        Poll::Ready(Step::End(Ended::Closed))
    );
    assert!(!second.record(&first_reader, 1));
    second.set_end(&first_reader, 0);
    let returned = second.close_reader(first_reader).expect("foreign reader");
    assert!(first.close_reader(returned).is_none());
    let mut another = Viewer::new(&mut second, second_track, None, u64::MAX);
    assert_eq!(another.poll(&mut second), None);
    publish(&mut second, second_track, 0, b"wake");
    assert!(another.is_woken());
    assert_eq!(task.woken.load(Ordering::Relaxed), 1);
    assert_eq!(
        second.poll(&second_reader, &mut Context::from_waker(&waker)),
        Poll::Ready(Step::Group(0))
    );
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
        let (len, left) = (5, 0);
        assert_eq!(viewer.poll(&mut tracks), Some(Step::Chunk { len, left }));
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
    // A group's sixth write is the first without room. Two rounds of each length reach all the code that the 200 groups do, by
    // `rustc -Cinstrument-coverage`. One round doesn't, as short groups do more after long ones, and neither do 9 lengths.
    let (groups, lengths) = if cfg!(miri) { (24, 12) } else { (200, 40) };
    for key in 0..groups {
        let mut commands = tracks.commands();
        let Some(group) = commands.begin(track, key) else {
            continue;
        };
        let mut left = 300 * lengths;
        for _ in 0..key % lengths {
            let took = commands.write(group, &[7; 300], left);
            left -= 300;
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
    let mut left = 64 * 1000;
    while matches!(commands.write(group, &[7; 64], left - 64), Some(Taken::All)) {
        left -= 64;
    }
    // An empty chunk still takes a place.
    while matches!(commands.write(group, b"", left), Some(Taken::All)) {}
    assert_eq!(commands.write(group, b"", left), Some(Taken::Part(0)));
    // There is no whole frame, so it can't be finished.
    assert!(!commands.finish(group));
}

#[test]
fn nothing_happens_after_the_end() {
    let (mut tracks, track) = open(Config::new(1 << 20));
    publish(&mut tracks, track, 0, b"0");
    let mut viewer = Viewer::new(&mut tracks, track, Some(0), u64::MAX);
    tracks.commands().end();
    assert_eq!(viewer.read(&mut tracks), [Step::End(Ended::Closed)]);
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
    tracks.commands().write(group, b"late", 0);
    tracks.commands().finish(group);
    assert!(viewer.is_woken());
    let (len, left) = (4, 0);
    assert_eq!(
        viewer.read(&mut tracks),
        [
            Step::Chunk { len, left },
            Step::Finished(0),
            Step::End(Ended::Finished)
        ]
    );
}

#[test]
fn a_finished_track_still_has_its_newest_group() {
    let (mut tracks, track) = open(Config::new(1 << 20));
    publish(&mut tracks, track, 0, b"0");
    publish(&mut tracks, track, 1, b"1");
    tracks.commands().finish_track(track);
    let mut viewer = Viewer::new(&mut tracks, track, None, u64::MAX);
    let (len, left) = (1, 0);
    assert_eq!(
        viewer.read(&mut tracks),
        [
            Step::Group(1),
            Step::Chunk { len, left },
            Step::Finished(1),
            Step::End(Ended::Finished)
        ]
    );
}

#[test]
fn a_pin_ends_with_its_track() {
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

/// What tracks remember of other groups is billed too, and what has no room isn't remembered.
#[test]
fn gaps_never_cost_more_than_the_limit() {
    let config = Config::new(1 << 20).with_max(512).with_grace(1000);
    let (mut tracks, track) = open(config);
    for key in 0..50 {
        let group = tracks.commands().begin(track, 2 * key).expect("room");
        tracks.commands().abort(group);
        // Each gap costs 64, and so does each group that was dropped. The next group needs 256, so there is never room for
        // more than five.
        let used = tracks.engine().used();
        assert!((64..=5 * 64).contains(&used), "{used}");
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
        let took = tracks.commands().write(group, &[7; 1000], 0);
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

/// Empty frames have no bytes, but their places cost something too.
#[test]
fn a_head_of_empty_frames_ends() {
    let config = Config::new(1 << 20).with_warm(1000).with_tail(0);
    let (mut tracks, track) = open(config);
    let mut viewer = Viewer::new(&mut tracks, track, Some(0), u64::MAX);
    let group = tracks.commands().begin(track, 0).expect("room");
    for _ in 0..1000 {
        tracks.commands().write(group, b"", 0);
    }
    let steps = viewer.read(&mut tracks);
    let shed = steps.iter().position(|it| matches!(it, Step::Shed(_)));
    // The group itself, and frames of 32 each until they cost that much.
    assert_eq!(shed, Some(1 + 1000_usize.div_ceil(32)));
}

#[test]
fn a_closed_session_leaves_its_account_to_its_tracks() {
    let mut tracks = Tracks::new(Config::new(1 << 20));
    let mut commands = tracks.commands();
    let first = commands.open_session(Some(4000), false).expect("room");
    let track = commands.open_track(Some(first), 0, false).expect("room");
    commands.close_session(first);
    let second = commands.open_session(Some(4000), false).expect("room");
    let group = commands.begin(track, 0).expect("room");
    commands.write(group, &[7; 1000], 0);
    assert_eq!(commands.tab(second), 0);
}

/// A head's places can cost more than the frames that went, when the budget has no room for that.
#[test]
fn a_head_of_a_full_budget_is_paid_for() {
    let max = 4224;
    let config = Config::new(1 << 20)
        .with_max(max)
        .with_warm(1952)
        .with_tail(1920);
    let (mut tracks, track) = open(config);
    let group = tracks.commands().begin(track, 0).expect("room");
    for _ in 0..62 {
        assert!(matches!(
            tracks.commands().write(group, b"", 0),
            Some(Taken::All)
        ));
        let engine = tracks.engine();
        assert!(engine.group_size(track, 0) <= engine.used());
        assert!(engine.used() <= max);
    }
}

/// How late a group is also goes by how far the frames of later ones are.
#[test]
fn a_reader_leaves_a_group_that_the_media_is_past() {
    let (mut tracks, track) = open(Config::new(1 << 20));
    let mut viewer = Viewer::new(&mut tracks, track, Some(0), u64::MAX);
    let slow = tracks.commands().begin(track, 0).expect("room");
    let timed = |tracks: &mut Tracks, group, time| {
        assert_eq!(
            tracks.commands().write_timed(group, time, b"x", 0),
            Some(Taken::All)
        );
    };
    timed(&mut tracks, slow, 0);
    viewer.read(&mut tracks);
    assert_eq!(tracks.time(&viewer.reader), Some(0));
    let fast = tracks.commands().begin(track, 10).expect("room");
    timed(&mut tracks, fast, 10);
    tracks.commands().skip(track, 1, 10);
    let budget = |media| Moment {
        wall: u64::MAX,
        media,
    };
    tracks.set_budget(&viewer.reader, budget(5));
    assert!(viewer.is_woken());
    // The first group may still give what is before the second one starts.
    assert_eq!(viewer.poll(&mut tracks), None);
    timed(&mut tracks, fast, 14);
    assert!(!viewer.is_woken());
    timed(&mut tracks, fast, 15);
    assert!(viewer.is_woken());
    assert_eq!(
        viewer.poll(&mut tracks),
        Some(Step::Dropped {
            key: 0,
            is_late: true
        })
    );
    // The first one ends where a frame of it can't be.
    assert!(!tracks.commands().finish_at(slow, 11));
    assert!(tracks.commands().finish_at(fast, 16));
}

#[test]
fn a_publisher_hears_what_its_readers_ask_for() {
    let (mut tracks, track) = open(Config::new(1 << 20));
    let viewer = Viewer::new(&mut tracks, track, None, u64::MAX);
    let range = Range {
        start: Start::Live {
            min: None,
            max: Some(3),
        },
        end: None,
        priority: 1,
        order: Order::Ascending,
    };
    tracks.ask(&viewer.reader, Some(range));
    let mut commands = tracks.commands();
    assert!(matches!(commands.pop_event(), Some(Event::Asked { .. })));
    assert_eq!(commands.demand(track), Some(vec![range]));
    assert_eq!(commands.demand(track), None);
    drop(commands);
    assert!(tracks.close_reader(viewer.reader).is_none());
    assert_eq!(tracks.commands().demand(track), Some(vec![]));
}

/// A reader never sees that its group came from two sources.
#[test]
fn another_source_goes_on_with_a_group() {
    let (mut tracks, track) = open(Config::new(1 << 20));
    let mut viewer = Viewer::new(&mut tracks, track, Some(0), u64::MAX);
    let group = tracks.commands().begin(track, 0).expect("room");
    tracks.commands().write(group, b"one", 0);
    tracks.commands().write(group, b"tw", 1);
    let newest = tracks.commands().begin(track, 1).expect("room");
    viewer.read(&mut tracks);
    let mut commands = tracks.commands();
    commands.reroute(track);
    let events: Vec<_> = std::iter::from_fn(|| commands.pop_event()).collect();
    let asks = |wanted| {
        let asks = |it: &Event| matches!(it, Event::Fetch { key, .. } if *key == wanted);
        events.iter().any(asks)
    };
    // The newest group goes on where it is, by the new source's subscription.
    assert!(asks(0) && !asks(1));
    assert_eq!(commands.write(newest, b"1", 0), Some(Taken::All));
    let group = commands.begin(track, 0).expect("room");
    let came = commands.came(group).expect("a group");
    assert_eq!((came.frames, came.bytes), (1, 2));
    commands.write(group, b"o", 0);
    assert!(commands.finish(group));
    drop(commands);
    let (len, left) = (1, 0);
    assert_eq!(
        viewer.read(&mut tracks),
        [
            Step::Chunk { len, left },
            Step::Finished(0),
            Step::Group(1),
            Step::Chunk { len, left }
        ]
    );
}

/// The range of a reader can end earlier than where it waits, and a track can start later than its first group.
#[test]
fn a_reader_waits_for_what_is_expected() {
    let (mut tracks, track) = open(Config::new(1 << 20).with_grace(100));
    tracks.commands().expect(track, 3);
    publish(&mut tracks, track, 5, b"5");
    let mut viewer = Viewer::new(&mut tracks, track, Some(3), u64::MAX);
    assert_eq!(viewer.poll(&mut tracks), None);
    tracks.commands().skip(track, 3, 5);
    assert!(viewer.is_woken());
    assert_eq!(viewer.poll(&mut tracks), Some(Step::Skipped(4)));
    assert_eq!(viewer.poll(&mut tracks), Some(Step::Group(5)));
    viewer.read(&mut tracks);
    tracks.set_end(&viewer.reader, 6);
    assert!(viewer.is_woken());
    assert_eq!(viewer.poll(&mut tracks), Some(Step::End(Ended::Range)));
}

/// A group that came although it was skipped is the newest all the same, and takes the place of the one before it.
#[test]
fn a_skipped_group_that_came_is_the_newest() {
    let mut tracks = Tracks::new(Config::new(1 << 20).with_expiry(5));
    let mut commands = tracks.commands();
    let track = commands.open_track(None, 0, false).expect("room");
    let newest = |commands: &Commands<'_>| commands.newest(track, u64::MAX).map(|it| it.key);
    let write = |commands: &mut Commands<'_>, key| {
        let group = commands.begin(track, key).expect("room");
        commands.write(group, b"some", 0);
        assert!(commands.finish(group));
    };
    write(&mut commands, 0);
    commands.skip(track, 1, 10);
    assert_eq!(newest(&commands), Some(0));
    for key in [5, 3] {
        write(&mut commands, key);
        assert_eq!(newest(&commands), Some(5));
    }
    assert_eq!(commands.next_key(track), Some(6));
    // It stays as the newest one does, and the others go.
    for now in [10, 20] {
        commands.advance(now);
        commands.sweep();
    }
    let sizes = [0, 3, 5].map(|key| commands.group_size(track, key));
    assert_eq!(sizes[..2], [0, 0]);
    assert!(sizes[2] > 0);
    write(&mut commands, 10);
    assert_eq!(newest(&commands), Some(10));
}

/// The newest group is known by how far it came, also once nothing of it is left.
#[test]
fn a_track_knows_its_newest_group() {
    let mut tracks = Tracks::new(Config::new(1 << 20).with_expiry(5));
    let track = tracks.commands().open_track(None, 0, false).expect("room");
    let newest = |key, frames, is_finished| {
        Some(Newest {
            key,
            frames,
            is_finished,
        })
    };
    assert_eq!(tracks.engine().newest(track, u64::MAX), None);
    let mut commands = tracks.commands();
    for (key, frames) in [(10, 2), (20, 3)] {
        let group = commands.begin(track, key).expect("room");
        for frame in 0..frames {
            // The last one isn't whole yet.
            commands.write(group, b"some", u64::from(frame + 1 == frames));
        }
        assert_eq!(commands.newest(track, key), newest(key, frames - 1, false));
        commands.write(group, b"!", 0);
        assert!(commands.finish(group));
        assert_eq!(commands.newest(track, key), newest(key, frames, true));
    }
    assert_eq!(commands.newest(track, 9), None);
    assert_eq!(commands.newest(track, 19), newest(10, 2, true));
    assert_eq!(commands.newest(track, 21), newest(20, 3, true));
    commands.finish_track(track);
    for now in [10, 20] {
        commands.advance(now);
        commands.sweep();
    }
    assert_eq!(commands.group_size(track, 20), 0);
    assert_eq!(commands.newest(track, u64::MAX), newest(20, 3, true));
    // Of the others, only what is here counts.
    assert_eq!(commands.newest(track, 19), None);
    drop(commands);

    // One that is asked for again has at least as many frames as before, also before they all came.
    let (mut tracks, track) = open(Config::new(1 << 20));
    let group = tracks.commands().begin(track, 7).expect("room");
    for _ in 0..3 {
        tracks.commands().write(group, b"some", 0);
    }
    tracks.commands().abort(group);
    let mut viewer = Viewer::new(&mut tracks, track, Some(7), u64::MAX);
    viewer.read(&mut tracks);
    let again = tracks.commands().begin(track, 7).expect("it was asked for");
    tracks.commands().write(again, b"some", 0);
    assert!(tracks.engine().group_size(track, 7) > 0);
    assert_eq!(tracks.engine().newest(track, u64::MAX), newest(7, 3, false));
}

/// A reader learns whether a group is gone because it gave up on it, or because the track did.
#[test]
fn a_dropped_group_says_why() {
    let (mut tracks, track) = open(Config::new(1 << 20));
    let group = tracks.commands().begin(track, 0).expect("room");
    let mut patient = Viewer::new(&mut tracks, track, Some(0), u64::MAX);
    let mut hasty = Viewer::new(&mut tracks, track, Some(0), 5);
    assert_eq!(patient.read(&mut tracks), [Step::Group(0)]);
    assert_eq!(hasty.read(&mut tracks), [Step::Group(0)]);
    publish(&mut tracks, track, 1, b"1");
    tracks.commands().advance(10);
    let dropped = |is_late| Some(Step::Dropped { key: 0, is_late });
    assert_eq!(hasty.poll(&mut tracks), dropped(true));
    assert_eq!(patient.poll(&mut tracks), None);
    tracks.commands().abort(group);
    assert_eq!(patient.poll(&mut tracks), dropped(false));
}

/// A reader that passed a group as too late hears of it once the track's groups may be older.
#[test]
fn a_longer_age_wakes_who_passed_a_late_group() {
    let mut tracks = Tracks::new(Config::new(1 << 20));
    let track = tracks.commands().open_track(None, 0, false).expect("room");
    let age = |wall| Moment {
        wall,
        media: u64::MAX,
    };
    tracks.commands().set_age(track, age(1));
    publish(&mut tracks, track, 0, b"0");
    let pin = tracks.commands().pin(track, 0, 0).expect("room");
    publish(&mut tracks, track, 1, b"1");
    tracks.commands().advance(5);
    // What made it late is evicted, and what comes after that is dropped.
    let newest = tracks.commands().begin(track, 2).expect("room");
    tracks.commands().resize(0);
    tracks.commands().abort(newest);
    let mut viewer = Viewer::new(&mut tracks, track, Some(0), u64::MAX);
    assert_eq!(viewer.poll(&mut tracks), None);
    tracks.commands().set_age(track, age(u64::MAX));
    assert!(viewer.is_woken());
    assert_eq!(viewer.poll(&mut tracks), Some(Step::Group(0)));
    tracks.commands().unpin(pin);
}
