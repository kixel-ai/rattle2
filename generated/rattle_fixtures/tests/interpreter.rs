//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote.

const CASES: &str = include_str!("../../../rattle/rattle_fixtures/mir/cases.txt");

record::agree! { CASES, rattle_fixtures: replayed hosted }
