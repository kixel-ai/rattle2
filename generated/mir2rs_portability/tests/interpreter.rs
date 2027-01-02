//! Runs the same boundary and byte conversions as Rattle's interpreter.

// `layout.rs` and `equality.rs` replay the cases that call methods on the Rust types.
const CASES: &str = include_str!("../../../rattle/mir2rs_portability/mir/cases.txt");

record::agree! { CASES, mir2rs_portability: arenas exercise lent_cases; bulk_cases equality_cases }
