//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote, and those of moq's own `kuic`, which
//! `just record` did.

const CASES: &str = include_str!("../../../rattle/kuic_ids/mir/cases.txt");

record::agree! { CASES, kuic_ids: queue_cases state_cases generator_cases token_cases setting_cases rate_cases siphash_cases }
