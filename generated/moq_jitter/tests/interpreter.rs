//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote, and those of moq-mux, which
//! `just record` did.

const CASES: &str = include_str!("../../../rattle/moq_jitter/mir/cases.txt");

record::agree! { CASES, moq_jitter: jitter_cases; jitter_long }

/// The interpreter would take too long for these, so only moq-mux answered them.
#[test]
#[cfg_attr(miri, ignore = "it would take hours")]
fn jitter_long() {
    record::replay(CASES, "jitter_long", moq_jitter::jitter_cases);
}
