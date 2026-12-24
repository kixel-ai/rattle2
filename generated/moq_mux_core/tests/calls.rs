//! Replays the calls that Rattle's interpreter recorded, and compares each.

// The modules that the script imports from. Rust has all in one.
extern crate moq_mux_core as annexb;
extern crate moq_mux_core as av1;
extern crate moq_mux_core as cases;
extern crate moq_mux_core as edit;
extern crate moq_mux_core as fmp4;
extern crate moq_mux_core as time;
extern crate moq_mux_core as whole;

#[path = "../../../rattle/moq_mux_core/src/calls.rt"]
#[rustfmt::skip]
#[expect(unused_must_use, reason = "it only records them")]
mod calls;

#[test]
fn each_call_answers_the_same() {
    record::each_set(moq_mux_core::allow_avx2, || {
        record::assert_same(
            &calls::script(),
            include_str!("../../../rattle/moq_mux_core/mir/calls.txt"),
        )
    });
}
