//! Replays the calls that Rattle's interpreter recorded, and compares each.

// The modules that the script imports from. Rust has all in one.
extern crate moq_track as ahead;
extern crate moq_track as below;
extern crate moq_track as config;
extern crate moq_track as drift;
extern crate moq_track as edge;
extern crate moq_track as given;
extern crate moq_track as heads;
extern crate moq_track as moves;
extern crate moq_track as script;
extern crate moq_track as wanted;

#[path = "../../../rattle/moq_track/src/calls.rt"]
#[rustfmt::skip]
mod calls;

#[test]
fn each_call_answers_the_same() {
    record::assert_same(
        &calls::script(),
        include_str!("../../../rattle/moq_track/mir/calls.txt"),
    );
}
