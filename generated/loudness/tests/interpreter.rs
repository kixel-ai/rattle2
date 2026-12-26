//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote. Both run the same
//! source, and here it calls only the safe functions.

mod levels {
    pub use loudness::{amplitudes, decibels};
}

#[path = "../../../rattle/loudness/src/cases.rt"]
#[rustfmt::skip]
mod cases;

const CASES: &str = include_str!("../../../rattle/loudness/mir/cases.txt");

#[test]
fn level_cases() {
    record::each_set(loudness::allow_avx2, || {
        record::replay(CASES, "level_cases", cases::level_cases);
    });
}

#[test]
fn no_other_function_has_cases() {
    record::has_only(CASES, &["level_cases"]);
}
