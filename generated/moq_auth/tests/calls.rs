//! Replays the calls that Rattle's interpreter recorded, and compares each.

// The modules that the script imports from. Rust has all in one.
extern crate moq_auth as decide;
extern crate moq_auth as grant;
extern crate moq_auth as lease;
extern crate moq_auth as refusal;

use moq_auth::{Answer, claims, grant, lease, text, wire};

#[path = "../../../rattle/moq_auth/src/calls.rt"]
#[rustfmt::skip]
#[expect(unused_must_use, reason = "it only records them")]
mod calls;

#[test]
fn each_call_answers_the_same() {
    record::assert_same(
        &calls::script(),
        include_str!("../../../rattle/moq_auth/mir/calls.txt"),
    );
}
