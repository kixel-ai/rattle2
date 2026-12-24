//! Writers that find no room: when they are woken, in what order, and when their groups go.

use moq_track::{Config, Engine, Group, Reader, Step, Taken, Track};

const SLAB: usize = 256;

/// Room for so many slabs, of which nothing is free that a writer or a reader still needs.
fn engine(slabs: u32) -> Engine {
    let config = Config::new(1 << 20)
        .with_slabs(SLAB as u32, slabs)
        .with_costs(0, 0, 0, 0, 0)
        .with_grace(10);
    Engine::new(config)
}

/// A track whose only group is one frame that isn't over, so none of it can go.
fn hog(engine: &mut Engine, bytes: usize) -> (Track, Group) {
    let track = engine.open_track(None, 0, false).unwrap();
    let group = engine.begin(track, 0).unwrap();
    assert_eq!(
        engine.write(group, &vec![7; bytes], 1 << 20),
        Some(Taken::All)
    );
    (track, group)
}

/// A group whose writer found no room, and waits.
fn stuck(engine: &mut Engine, waker: u64) -> (Track, Group) {
    let track = engine.open_track(None, 0, false).unwrap();
    let group = engine.begin(track, 0).unwrap();
    assert_eq!(engine.write(group, &[1; SLAB], 0), Some(Taken::Part(0)));
    assert!(engine.hold(group, 0, u64::MAX, waker));
    (track, group)
}

fn woken(engine: &mut Engine) -> Vec<u64> {
    std::iter::from_fn(|| engine.pop_woken()).collect()
}

#[test]
fn a_writer_goes_on_where_it_stopped() {
    let mut engine = engine(4);
    let (full, _) = hog(&mut engine, 2 * SLAB);
    let track = engine.open_track(None, 0, false).unwrap();
    let group = engine.begin(track, 0).unwrap();
    let frame: Vec<u8> = (0..4 * SLAB).map(|it| (it / 7) as u8).collect();
    assert_eq!(engine.write(group, &frame, 0), Some(Taken::Part(2 * SLAB)));
    assert!(engine.hold(group, 0, u64::MAX, 5));
    // To ask again wakes nobody, and another task takes its place.
    assert!(engine.hold(group, 0, u64::MAX, 5));
    assert_eq!(woken(&mut engine), []);
    assert!(engine.hold(group, 0, u64::MAX, 6));
    assert_eq!(woken(&mut engine), [5]);
    engine.close_track(full);
    assert_eq!(woken(&mut engine), [6]);
    assert!(!engine.hold(group, 0, u64::MAX, 6));
    assert_eq!(engine.write(group, &frame[2 * SLAB..], 0), Some(Taken::All));
    assert!(engine.finish(group));
    // And its reader gets each byte once.
    let reader = engine
        .open_reader(track, Some(0), u64::MAX, u64::MAX)
        .unwrap();
    assert_eq!(read(&mut engine, reader), frame);
    engine.end();
}

fn read(engine: &mut Engine, reader: Reader) -> Vec<u8> {
    let mut all = Vec::new();
    loop {
        match engine.poll(reader, 9) {
            Step::Group(_) => {}
            Step::Chunk { .. } => all.extend(engine.bytes(reader).unwrap()),
            Step::Finished(_) => return all,
            _ => panic!("it is all there"),
        }
    }
}

#[test]
fn a_frame_too_long_to_count_is_refused() {
    let mut engine = engine(2);
    let track = engine.open_track(None, 0, false).unwrap();
    let group = engine.begin(track, 0).unwrap();
    assert_eq!(engine.write(group, &[1; 2], u64::MAX - 1), None);
    assert_eq!(engine.write(group, &[1; 2], u64::MAX - 2), Some(Taken::All));
    engine.end();
}

#[test]
fn what_can_go_now_is_tried_each_tick() {
    let mut engine = engine(2);
    // The newest group of a track stays.
    let track = engine.open_track(None, 0, false).unwrap();
    let group = engine.begin(track, 0).unwrap();
    assert_eq!(engine.write(group, &[7; 2 * SLAB], 0), Some(Taken::All));
    assert!(engine.finish(group));
    let (_, waits) = stuck(&mut engine, 1);
    engine.finish_track(track);
    assert_eq!(woken(&mut engine), []);
    assert_eq!(engine.due(), 1);
    engine.advance(1);
    assert_eq!(woken(&mut engine), [1]);
    assert_eq!(engine.write(waits, &[1; SLAB], 0), Some(Taken::All));
    engine.end();
}

/// A writer goes on in the slab where it is, also once no other slab is left.
#[test]
fn room_in_its_own_slab_counts() {
    const ENTRY: u64 = 50;
    let config = Config::new(1 << 20)
        .with_slabs(SLAB as u32, 2)
        .with_max(3 * ENTRY + SLAB as u64 + 120)
        .with_costs(ENTRY, 0, 0, 0, 0)
        .with_grace(10);
    let mut engine = Engine::new(config);
    hog(&mut engine, SLAB);
    let (_, group) = hog(&mut engine, 100);
    let other = engine.open_track(None, 0, false).unwrap();
    engine.begin(other, 0).unwrap();
    let left = (1 << 20) - 40;
    assert_eq!(engine.write(group, &[7; 40], left), Some(Taken::Part(0)));
    assert!(engine.hold(group, 0, u64::MAX, 1));
    assert_eq!(woken(&mut engine), []);
    // That frees no slab.
    engine.close_track(other);
    assert_eq!(woken(&mut engine), [1]);
    assert!(!engine.hold(group, 0, u64::MAX, 1));
    assert_eq!(engine.write(group, &[7; 40], left), Some(Taken::All));
    engine.end();
}

#[test]
fn writers_wait_in_line() {
    let mut engine = engine(2);
    let (first, _) = hog(&mut engine, SLAB);
    let (second, _) = hog(&mut engine, SLAB);
    let (_, a) = stuck(&mut engine, 1);
    let (_, b) = stuck(&mut engine, 2);
    assert_eq!(woken(&mut engine), []);
    engine.close_track(first);
    // Whoever came first is told first.
    assert_eq!(engine.pop_woken(), Some(1));
    assert_eq!(engine.write(a, &[1; SLAB], 0), Some(Taken::All));
    assert_eq!(woken(&mut engine), []);
    engine.close_track(second);
    assert_eq!(woken(&mut engine), [2]);
    assert_eq!(engine.write(b, &[1; SLAB], 0), Some(Taken::All));
    engine.end();
}

#[test]
fn one_that_gets_nowhere_is_dropped() {
    let mut engine = engine(2);
    let (_, full) = hog(&mut engine, 2 * SLAB);
    engine.advance(3);
    let (track, group) = stuck(&mut engine, 1);
    let reader = engine
        .open_reader(track, Some(0), u64::MAX, u64::MAX)
        .unwrap();
    assert!(matches!(engine.poll(reader, 9), Step::Group(0)));
    assert!(matches!(engine.poll(reader, 9), Step::Wait));
    // To try again gives it no more time.
    engine.advance(8);
    assert_eq!(engine.write(group, &[1; SLAB], 0), Some(Taken::Part(0)));
    assert!(engine.hold(group, 0, u64::MAX, 1));
    engine.advance(12);
    assert_eq!(woken(&mut engine), [1]);
    assert_eq!(engine.write(group, &[1; SLAB], 0), Some(Taken::Part(0)));
    assert!(engine.hold(group, 0, u64::MAX, 1));
    engine.advance(13);
    let mut all = woken(&mut engine);
    all.sort();
    assert_eq!(all, [1, 9]);
    assert_eq!(engine.write(group, &[1; SLAB], 0), None);
    assert!(!engine.hold(group, 0, u64::MAX, 1));
    let step = engine.poll(reader, 9);
    assert!(matches!(
        step,
        Step::Dropped {
            key: 0,
            is_late: false
        }
    ));
    // Nobody waited for the one that is in the way.
    assert!(engine.came(full).is_some());
    assert_eq!(engine.due(), u64::MAX);
    engine.end();
}

#[test]
fn no_more_are_dropped_than_have_to_be() {
    let mut engine = engine(3);
    hog(&mut engine, SLAB);
    // Two that came at once, and each holds what the other needs.
    let mut half = || {
        let track = engine.open_track(None, 0, false).unwrap();
        let group = engine.begin(track, 0).unwrap();
        let taken = engine.write(group, &[1; SLAB], SLAB as u64);
        assert_eq!(taken, Some(Taken::All));
        group
    };
    let (a, b) = (half(), half());
    for (group, waker) in [(a, 1), (b, 2)] {
        assert_eq!(engine.write(group, &[2; SLAB], 0), Some(Taken::Part(0)));
        assert!(engine.hold(group, 0, u64::MAX, waker));
    }
    engine.advance(10);
    assert_eq!(woken(&mut engine), [1, 2]);
    assert_eq!(engine.write(a, &[2; SLAB], 0), None);
    assert_eq!(engine.write(b, &[2; SLAB], 0), Some(Taken::All));
    engine.end();
}

#[test]
fn each_way_out_of_the_line_wakes() {
    for way in 0..4 {
        let mut engine = engine(2);
        hog(&mut engine, 2 * SLAB);
        // It leaves from behind another one, which stays.
        stuck(&mut engine, 2);
        let (track, group) = stuck(&mut engine, 1);
        match way {
            0 => engine.abort(group),
            1 => engine.close_track(track),
            2 => assert!(engine.finish(group)),
            _ => engine.end(),
        }
        let mut all = woken(&mut engine);
        all.sort();
        assert_eq!(all, if way < 3 { vec![1] } else { vec![1, 2] }, "{way}");
        engine.end();
    }
}
