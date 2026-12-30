//! Runs the same boundary and byte conversions as Rattle's interpreter.

const CASES: &str = include_str!("../../../rattle/mir2rs_portability/mir/cases.txt");

record::agree! { CASES, mir2rs_portability: exercise lent_cases }
