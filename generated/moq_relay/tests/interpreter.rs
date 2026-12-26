//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote, and those of moq-relay, which
//! `just record` did.

const CASES: &str = include_str!("../../../rattle/moq_relay/mir/cases.txt");

record::agree! { CASES, moq_relay: drain_cases giver_cases taker_cases link_cases phases_cases dial_cases }
