//! Replays the calls that Rattle's interpreter recorded, and compares each.

use wire_simd::{Read, mask, read_varints, scalar_mask, scalar_read_varints};

#[path = "../../../rattle/wire_simd/src/calls.rt"]
#[rustfmt::skip]
mod calls;

#[test]
fn each_call_answers_the_same() {
    record::each_set(wire_simd::allow_avx2, || {
        record::assert_same(
            &calls::script(),
            include_str!("../../../rattle/wire_simd/mir/calls.txt"),
        )
    });
}
