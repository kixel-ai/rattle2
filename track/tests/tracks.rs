//! What a caller sees: who is woken, what it reads, and that the budget holds.

use rattle_track::{Config, Event, Reader, Step, Track, Tracks};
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
    assert_eq!(commands.write(group, bytes, true), Some(bytes.len()));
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
    before.woken.store(0, Ordering::Relaxed);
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
            short += usize::from(took != Some(300));
            if took.is_none() {
                break;
            }
        }
    }
    assert!(short > 0, "nothing reached the limit");
    tracks.commands().close_track(track);
    assert_eq!(tracks.engine().used(), 0);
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
