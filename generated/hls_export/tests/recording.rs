//! A recording from Rust, over the tracks of one rendition.

use hls_export::{Found, Recording, Rendition, Source, Timestamp};

const SECOND: u64 = 1_000_000_000;

fn at(millis: u64) -> Timestamp {
    hls_export::timestamp(millis, 1000).expect("a short time")
}

fn source(id: u64, track: &[u8], tag: &[u8]) -> Source {
    let tag = hls_export::token(tag).expect("letters and digits");
    hls_export::source(id, track.to_vec(), tag, SECOND, None)
}

/// Group `start` begins at that many seconds, and fills a segment of its own.
fn group(it: &mut Rendition, start: u64) {
    let millis = start * 1000;
    it.group(start, at(millis), at(millis), at(millis + 900), None);
}

/// Takes all segments that there are now: the source, the segment and its groups. Then says what comes after them.
fn take(it: &Rendition, recording: &mut Recording) -> (Vec<(u64, u64, Vec<u64>)>, Found) {
    let mut all = Vec::new();
    loop {
        let found = it.next(recording);
        if !matches!(found, Found::Ready) {
            return (all, found);
        }
        let one = hls_export::recorded(it, recording, None).expect("it was found");
        all.push((one.source, one.segment, one.groups.to_vec()));
        hls_export::emit(recording);
    }
}

#[test]
fn it_goes_on_across_tracks_and_ends() {
    let mut it = Rendition::new(source(0, b"video", b"a"), u128::from(30 * SECOND), 0);
    let mut recording = it.record();
    (0..4).for_each(|start| group(&mut it, start));
    let (first, more) = take(&it, &mut recording);
    assert!(matches!(more, Found::Pending));

    // The old track still lists its last segment. The recording then goes on with the next.
    it.replace(source(1, b"other", b"b"));
    assert!(it.is_waiting());
    assert_eq!(it.sources(), [0, 1]);
    it.finish(None, Some(at(4000)));
    (4..7).for_each(|start| group(&mut it, start));
    it.finish(None, Some(at(7000)));
    let (second, end) = take(&it, &mut recording);
    assert!(matches!(end, Found::Done));

    // The catalog names one more only after the last ended, so that wasn't all.
    it.replace(source(2, b"other", b"c"));
    assert!(matches!(it.next(&mut recording), Found::Pending));
    (7..9).for_each(|start| group(&mut it, start));
    it.retire();
    it.finish(None, Some(at(9000)));
    let (third, end) = take(&it, &mut recording);
    assert!(matches!(end, Found::Done));

    let all = [first, second, third].concat();
    assert!(all.windows(2).all(|it| it[0].1 < it[1].1), "{all:?}");
    let groups: Vec<u64> = all.iter().flat_map(|it| it.2.clone()).collect();
    assert_eq!(groups, [0, 1, 2, 3, 4, 5, 6, 7, 8]);
    let sources: Vec<u64> = all.iter().map(|it| it.0).collect();
    assert_eq!(sources, [0, 0, 0, 0, 1, 1, 1, 2, 2]);
}

#[test]
fn a_slow_one_hears_that_it_lost_some() {
    let mut it = Rendition::new(source(0, b"video", b"a"), u128::from(4 * SECOND), 0);
    let mut recording = it.record();
    (0..60).for_each(|start| group(&mut it, start));
    assert!(matches!(it.next(&mut recording), Found::Lost));
}
