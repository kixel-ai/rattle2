//! Replays the calls that Rattle's interpreter recorded, and compares each.

use spike::{Summable, sum_of, tally};

#[path = "../../../rattle/spike/src/calls.rt"]
#[rustfmt::skip]
mod calls;

#[test]
fn each_call_answers_the_same() {
    record::assert_same(
        &calls::script(),
        include_str!("../../../rattle/spike/mir/calls.txt"),
    );
}
