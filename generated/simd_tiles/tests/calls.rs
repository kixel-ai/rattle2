//! Replays the calls that Rattle's interpreter recorded, and compares each.

use simd_tiles::{turn_all, turned};

#[path = "../../../rattle/simd_tiles/src/calls.rt"]
#[rustfmt::skip]
mod calls;

#[test]
fn each_call_answers_the_same() {
    record::each_set!(simd_tiles, || {
        record::assert_same(
            &calls::script(),
            include_str!("../../../rattle/simd_tiles/mir/calls.txt"),
        )
    });
}
