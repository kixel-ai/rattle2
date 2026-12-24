//! Replays the calls that Rattle's interpreter recorded, and compares each.

use comb::{Comb, Fade, Filter, Tapset, Window, comb, fade, filter, filter_in_place, filter_into};

type Sample = f32;

#[path = "../../../rattle/comb/src/calls.rt"]
#[rustfmt::skip]
#[expect(unused_must_use, reason = "it only records them")]
mod calls;

#[test]
fn each_call_answers_the_same() {
    record::assert_same(
        &calls::script(),
        include_str!("../../../rattle/comb/mir/calls.txt"),
    );
}
