//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote, and those of moq-mux, which
//! `just record` did.

const CASES: &str = include_str!("../../../rattle/moq_mux_core/mir/cases.txt");

record::agree! { CASES, moq_mux_core: annexb_cases av1_cases fmp4_cases times_cases }
