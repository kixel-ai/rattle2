//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote, and those of moq's own `kuic`, which
//! `just record` did.

const CASES: &str = include_str!("../../../rattle/qmux/mir/cases.txt");

record::agree! { CASES, qmux: pair_cases wire_cases }
