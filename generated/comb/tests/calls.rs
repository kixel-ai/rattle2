//! Replays the calls that Rattle's interpreter recorded, and compares each.

use comb::{Comb, Fade, Filter, Tapset, Window, comb, fade, filter, filter_in_place, filter_into};

type Sample = f32;

#[path = "../../../rattle/comb/src/calls.rt"]
#[rustfmt::skip]
#[expect(unused_must_use, reason = "it only records them")]
#[expect(clippy::useless_conversion, reason = "a `Sample` has a type of its own in Rattle")]
mod calls;

#[test]
fn each_call_answers_the_same() {
    record::assert_same(
        &calls::script(),
        include_str!("../../../rattle/comb/mir/calls.txt"),
    );
}
