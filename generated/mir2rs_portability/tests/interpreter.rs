//! Runs the same boundary and byte conversions as Rattle's interpreter.

// `layout.rs` makes the calls of `bulk_cases`.
const CASES: &str = include_str!("../../../rattle/mir2rs_portability/mir/cases.txt");

record::agree! { CASES, mir2rs_portability: arenas exercise lent_cases; bulk_cases }
