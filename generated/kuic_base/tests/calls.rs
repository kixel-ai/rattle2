//! Replays the calls that Rattle's interpreter recorded, and compares each.

// The modules that the script imports from. Rust has all in one.
extern crate kuic_base as coding;
extern crate kuic_base as plain;
extern crate kuic_base as script;
extern crate kuic_base as varint;

#[path = "../../../rattle/kuic_base/src/calls.rt"]
#[rustfmt::skip]
#[expect(unused_must_use, reason = "it only records them")]
mod calls;

#[test]
fn each_call_answers_the_same() {
    record::assert_same(
        &calls::script(),
        include_str!("../../../rattle/kuic_base/mir/calls.txt"),
    );
}
