//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote, and those of moq's own `kuic`, which
//! `just record` did.

const CASES: &str = include_str!("../../../rattle/kuic_connection/mir/cases.txt");

record::agree! { CASES, kuic_connection: pair_cases }
