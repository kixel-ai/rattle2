//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote.

const CASES: &str = include_str!("../../../rattle/views/mir/cases.txt");

record::agree! { CASES, views: views_cases }
