//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote, and those of moq's own `kuic`, which
//! `just record` did.

const CASES: &str = include_str!("../../../rattle/kuic_streams/mir/cases.txt");

record::agree! { CASES, kuic_streams: pair_cases wire_cases }
