//! Compare the translation to the same calls under Rattle's MIR interpreter.
const CASES: &str = include_str!("../../../rattle/snek_zstd/mir/cases.txt");

record::agree! { CASES, snek_zstd: replay }
