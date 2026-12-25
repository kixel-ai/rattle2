//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote, and those of moq's own `kuic`, which
//! `just record` did.

const CASES: &str = include_str!("../../../rattle/kuic_buffer/mir/cases.txt");

record::agree! { CASES, kuic_buffer: assembler_cases send_buffer_cases }
