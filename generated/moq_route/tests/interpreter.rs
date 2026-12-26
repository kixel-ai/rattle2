//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote, and those of kixel-net and moq-net, which
//! `just record` did.

const CASES: &str = include_str!("../../../rattle/moq_route/mir/cases.txt");

record::agree! { CASES, moq_route: mesh_cases hub_cases drain_cases tree_cases moved_cases }
