//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote. Both run the same
//! source, and here it calls only the safe functions.

use simd_tiles::{turn_all, turned};

#[path = "../../../rattle/simd_tiles/src/cases.rt"]
#[rustfmt::skip]
mod cases;

const CASES: &str = include_str!("../../../rattle/simd_tiles/mir/cases.txt");

#[test]
fn turn_cases() {
    record::each_set!(simd_tiles, || {
        record::replay(CASES, "turn_cases", cases::turn_cases);
    });
}

#[test]
fn no_other_function_has_cases() {
    record::has_only(CASES, &["turn_cases"]);
}
