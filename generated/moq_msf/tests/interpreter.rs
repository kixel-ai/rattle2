//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote, and those of moq-msf and moq-mux, which
//! `just record` did.

const CASES: &str = include_str!("../../../rattle/moq_msf/mir/cases.txt");

record::agree! { CASES, moq_msf: inits_cases tracks_cases values_cases }
