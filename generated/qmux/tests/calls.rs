//! Replay each QMux single call against the generated safe Rust.

extern crate qmux as edge;

#[path = "../../../rattle/qmux/src/calls.rt"]
#[rustfmt::skip]
mod calls;

#[test]
fn each_call_answers_the_same() {
    record::assert_same(
        &calls::script(),
        include_str!("../../../rattle/qmux/mir/calls.txt"),
    );
}
