//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote.

const CASES: &str = include_str!("../../../rattle/moq_priority/mir/cases.txt");

record::agree! { CASES, moq_priority: queue_cases }
