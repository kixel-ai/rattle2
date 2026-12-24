//! Replays the calls that Rattle's interpreter recorded, and compares each.

// The crates and modules that the script imports from. Rust has all in one.
extern crate moq_wire as coding;
extern crate moq_wire as drafts;
extern crate moq_wire as messages;
extern crate moq_wire as moq_ietf;
extern crate moq_wire as moq_lite;
extern crate moq_wire as object;
extern crate moq_wire as path;
extern crate self as kixel_net;
extern crate self as moq_coding;

use moq_wire::{
    Decoded, Order, Trace, adverts, announces, clock, codes, ietf, ledger, ledger_flow, lite,
    objects, options, paths, ranges, requests, sessions, times,
};

#[path = "../../../rattle/moq_wire/src/calls.rt"]
#[rustfmt::skip]
#[expect(unused_must_use, reason = "it only records them")]
mod calls;

#[test]
fn each_call_answers_the_same() {
    record::assert_same(
        &calls::script(),
        include_str!("../../../rattle/moq_wire/mir/calls.txt"),
    );
}
