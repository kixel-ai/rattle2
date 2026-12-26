//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote, and those of moq-auth, which
//! `just record` did.

const CASES: &str = include_str!("../../../rattle/moq_auth/mir/cases.txt");

record::agree! { CASES, moq_auth: claims_cases text_cases grant_cases wire_cases lease_cases }
