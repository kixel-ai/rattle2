//! Replays the calls that Rattle's interpreter recorded, and compares each.

// The modules that the script imports from. Rust has all in one.
extern crate slab as arena;
extern crate slab as cache;
extern crate slab as store;

#[path = "../../../rattle/slab/src/calls.rt"]
#[rustfmt::skip]
mod calls;

#[test]
fn each_call_answers_the_same() {
    record::assert_same(
        &calls::script(),
        include_str!("../../../rattle/slab/mir/calls.txt"),
    );
}
