//! Replays the calls that Rattle's interpreter recorded, and compares each.

// Its `#[partial]` is all over the script.
#[macro_use]
extern crate record;

// The modules that the script imports from. Rust has all in one.
extern crate boundary as aliases;
extern crate boundary as crossing;
extern crate boundary as direct;
extern crate boundary as owned;
extern crate boundary as parcel;
extern crate boundary as parcels;
extern crate boundary as unread;
extern crate boundary as values;

use boundary::{Column, count_if, deposit, first_digit, mask, remaining, reverse};

#[path = "../../../rattle/boundary/src/calls.rt"]
#[rustfmt::skip]
#[expect(unused_must_use, reason = "it only records them")]
#[expect(clippy::useless_conversion, clippy::vec_init_then_push, reason = "the file is Rattle too")]
#[expect(clippy::reversed_empty_ranges, reason = "it asks what an empty range answers")]
mod calls;

#[test]
fn each_call_answers_the_same() {
    record::assert_same(
        &calls::script(),
        include_str!("../../../rattle/boundary/mir/calls.txt"),
    );
}
