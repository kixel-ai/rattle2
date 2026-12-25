//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote, and those of moq-net, which
//! `just record` did.

const CASES: &str = include_str!("../../../rattle/moq_origin/mir/cases.txt");

record::agree! { CASES, moq_origin: script_cases }
