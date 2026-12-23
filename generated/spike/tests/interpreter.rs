//! Compares the translation with the answers of Rattle's interpreter, which `rattle/mir.sh` wrote.

use spike::{Summable, sum_of, tally};

const CASES: &str = include_str!("../../../rattle/spike/mir/cases.txt");
const SUM: &str = include_str!("../../../rattle/spike/mir/sum.txt");
const TALLY: &str = include_str!("../../../rattle/spike/mir/tally.txt");

/// On each case, in a block of its own so that a sanitizer sees a read past the end.
#[track_caller]
fn agrees(answers: &str, function: impl Fn(&[u8]) -> u64) {
    assert_eq!(CASES.lines().count(), 203);
    assert_eq!(answers.lines().count(), 203);
    for (case, answer) in CASES.lines().zip(answers.lines()) {
        let bytes: Box<[u8]> = (0..case.len() / 2)
            .map(|it| u8::from_str_radix(&case[2 * it..2 * it + 2], 16).expect("hexadecimal"))
            .collect();
        assert_eq!(function(&bytes).to_string(), answer, "{case}");
    }
}

/// `sum_of` only calls `sum`, whose `requires` keeps it from safe Rust.
#[test]
fn sum() {
    agrees(SUM, |bytes| {
        sum_of(Summable::try_from(bytes).expect("a short slice"))
    });
}

#[test]
fn tallies() {
    agrees(TALLY, tally);
}
