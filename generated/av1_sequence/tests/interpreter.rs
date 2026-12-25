//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote, and those of moq-mux, which
//! `just record` did.

const CASES: &str = include_str!("../../../rattle/av1_sequence/mir/cases.txt");

record::agree! { CASES, av1_sequence: header_cases; header }
