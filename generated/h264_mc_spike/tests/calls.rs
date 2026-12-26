//! Replays the calls that Rattle's interpreter recorded, and compares each.

use h264_mc_spike::{Block, Write, chroma, chroma_pair, luma, scalar_chroma, scalar_luma};

#[path = "../../../rattle/h264_mc_spike/src/calls.rt"]
#[rustfmt::skip]
mod calls;

#[test]
fn each_call_answers_the_same() {
    record::each_set(h264_mc_spike::allow_avx2, || {
        record::assert_same(
            &calls::script(),
            include_str!("../../../rattle/h264_mc_spike/mir/calls.txt"),
        )
    });
}
