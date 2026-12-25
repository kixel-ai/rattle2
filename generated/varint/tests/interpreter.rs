//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote.

const CASES: &str = include_str!("../../../rattle/varint/mir/cases.txt");

record::agree! { CASES, varint: value rest size written }
