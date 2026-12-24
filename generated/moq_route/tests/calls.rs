//! Replays the calls that Rattle's interpreter recorded, and compares each.

// Its `#[partial]` is all over the script.
#[macro_use]
extern crate record;

// The crates and modules that the script imports from. Rust has all in one.
extern crate moq_route as kixel_node;
extern crate moq_route as kixel_route;
extern crate moq_route as node;
extern crate moq_route as route;
extern crate self as moq_net;

use moq_route::{Trace, drain, hub, mesh, moved, tree};

#[path = "../../../rattle/moq_route/src/calls.rt"]
#[rustfmt::skip]
#[expect(unused_must_use, reason = "it only records them")]
mod calls;

#[test]
fn each_call_answers_the_same() {
    record::assert_same(
        &calls::script(),
        include_str!("../../../rattle/moq_route/mir/calls.txt"),
    );
}
