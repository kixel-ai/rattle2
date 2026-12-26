//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote, and those of moq's own `kuic`, which
//! `just record` did.

const CASES: &str = include_str!("../../../rattle/kuic_base/mir/cases.txt");

record::agree! { CASES, kuic_base: sets_cases varint_cases codec_cases }
