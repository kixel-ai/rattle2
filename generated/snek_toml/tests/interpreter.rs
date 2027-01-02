//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote.

const CASES: &str = include_str!("../../../rattle/snek_toml/mir/cases.txt");

record::agree! { CASES, snek_toml: replayed }
