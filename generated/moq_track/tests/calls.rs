//! Replays the calls that Rattle's interpreter recorded, and compares each.

// The modules that the script imports from. Rust has all in one.
extern crate moq_track as config;
extern crate moq_track as edge;
extern crate moq_track as engine;
extern crate moq_track as script;

#[path = "../../../rattle/moq_track/src/calls.rt"]
#[rustfmt::skip]
#[expect(unused_must_use, reason = "it only records them")]
mod calls;

#[test]
fn each_call_answers_the_same() {
    record::assert_same(
        &calls::script(),
        include_str!("../../../rattle/moq_track/mir/calls.txt"),
    );
}
