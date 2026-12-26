//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote, and those of moq's own `kuic` and
//! `kuic-sock`, which `just record` did.

const CASES: &str = include_str!("../../../rattle/kuic_endpoint/mir/cases.txt");

record::agree! { CASES, kuic_endpoint: admission_cases cache_cases demux_cases endpoint_cases }
