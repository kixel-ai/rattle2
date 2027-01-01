use bit_loops::{prefixes, residuals};

#[path = "../../../rattle/bit_loops/src/calls.rt"]
#[rustfmt::skip]
mod calls;

#[test]
fn interpreter() {
    record::assert_same(
        &calls::script(),
        include_str!("../../../rattle/bit_loops/mir/calls.txt"),
    );
    let cases = include_str!("../../../rattle/bit_loops/mir/cases.txt");
    record::has_only(cases, &["prefixes", "residuals"]);
    record::replay(cases, "prefixes", prefixes);
    record::replay(cases, "residuals", residuals);
}
