//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote.

const CASES: &str = include_str!("../../../rattle/snek_manifest/mir/cases.txt");

record::agree! { CASES, snek_manifest: replayed }
