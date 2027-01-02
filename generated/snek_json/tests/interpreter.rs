//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote.

const CASES: &str = include_str!("../../../rattle/snek_json/mir/cases.txt");

record::agree! { CASES, snek_json: replayed scan }
