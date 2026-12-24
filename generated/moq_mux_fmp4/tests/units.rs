//! What a publisher can make `Units` keep. moq-mux has no such bound, so nothing else compares it.

use moq_mux_fmp4::{Units, declared};

const SPS: &[u8] = b"\0\0\0\x01\x67\x64\x00\x28\xac\xe5\x02\x80\xbf\xe5\x40";
const SLICE: &[u8] = b"\0\0\x01\x65\x88\x80";
/// `MAX_SETS` in `codecs.rt`.
const MOST: usize = 1 << 20;

fn pps(size: usize) -> Vec<u8> {
    [b"\0\0\x01\x68\xeb", &vec![0xff; size - 2][..]].concat()
}

// Miri takes minutes for a mebibyte, and `sets_cases` has the same code.
#[test]
#[cfg_attr(miri, ignore)]
fn sets_of_a_keyframe_take_a_mebibyte_at_most() {
    // Each has 4 bytes for its length.
    let room = MOST - 4 - (SPS.len() - 4) - 4;
    let mut units = Units::new(false, true);
    let sample = units.take(&[SPS, &pps(room), SLICE].concat(), true);
    assert_eq!(sample.unwrap().unwrap().len(), MOST + 4 + SLICE.len() - 3);
    // The next keyframe has no sets of its own, and gets them all.
    let sample = units.take(SLICE, true);
    assert_eq!(sample.unwrap().unwrap().len(), MOST + 4 + SLICE.len() - 3);

    // One byte more is refused, and the sets are gone.
    assert_eq!(
        units.take(&[SPS, &pps(room + 1), SLICE].concat(), true),
        Err(11)
    );
    assert_eq!(units.take(SLICE, true), Err(7));
    assert_eq!(
        units.take(SLICE, false).unwrap().unwrap().len(),
        4 + SLICE.len() - 3
    );
}

#[test]
fn a_record_says_the_size() {
    let mut units = Units::new(false, false);
    let sample = units.take(&[SPS, &pps(6), SLICE].concat(), true);
    assert_eq!(sample.unwrap().unwrap(), b"\0\0\0\x03\x65\x88\x80");
    let record = units.record().unwrap();
    // 360 isn't a multiple of 16, so 8 lines are cut.
    assert_eq!(declared(0, &record, &[]), Ok(Some((640, 360))));
}
