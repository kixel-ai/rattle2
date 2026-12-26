//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote, and those of moq-net's own model, which
//! `just record` did.

const CASES: &str = include_str!("../../../rattle/moq_model/mir/cases.txt");

record::agree! { CASES, moq_model: hashed_cases sorted_cases delivered_cases skips_cases record_cases expiry_cases pace_cases waking_cases peer_cases; skips_long record_long }

/// The interpreter would take too long for these, so only moq-net answered them.
#[test]
#[cfg_attr(miri, ignore = "it would take hours")]
fn skips_long() {
    record::replay(CASES, "skips_long", moq_model::skips_cases);
}

#[test]
#[cfg_attr(miri, ignore = "it would take hours")]
fn record_long() {
    record::replay(CASES, "record_long", moq_model::record_cases);
}
