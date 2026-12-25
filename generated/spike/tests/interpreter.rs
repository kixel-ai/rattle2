//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote.

use spike::{Summable, sum_of};

const CASES: &str = include_str!("../../../rattle/spike/mir/cases.txt");

record::agree! { CASES, spike: tally; sum }

/// `sum_of` only calls `sum`, whose `requires` keeps it from safe Rust.
#[test]
fn sum() {
    record::replay(CASES, "sum", |bytes| {
        sum_of(Summable::try_from(bytes).expect("a short slice"))
    });
}
