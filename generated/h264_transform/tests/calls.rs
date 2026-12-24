//! Replays the calls that Rattle's interpreter recorded, and compares each.

use h264_transform::{
    Coefficients, Levels, Qp, forward4x4, forward16x4, quant4x4, quant16x4, satd4x4, satd16x4,
    satd16x16, scalar_forward4x4, scalar_quant4x4, scalar_satd4x4,
};

#[path = "../../../rattle/h264_transform/src/calls.rt"]
#[rustfmt::skip]
mod calls;

#[test]
fn each_call_answers_the_same() {
    record::each_set(h264_transform::allow_avx2, || {
        record::assert_same(
            &calls::script(),
            include_str!("../../../rattle/h264_transform/mir/calls.txt"),
        )
    });
}
