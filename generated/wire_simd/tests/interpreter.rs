//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote. Both run the same
//! source, and here it calls only the safe functions.

use wire_simd::{Read, blend, mask, read_varints, scalar_mask, scalar_read_varints};

#[path = "../../../rattle/wire_simd/src/cases.rt"]
#[rustfmt::skip]
mod cases;

const CASES: &str = include_str!("../../../rattle/wire_simd/mir/cases.txt");

#[test]
fn varints_cases() {
    record::each_set!(wire_simd, || {
        record::replay(CASES, "varints_cases", cases::varints_cases);
    });
}

#[test]
fn mask_cases() {
    record::each_set!(wire_simd, || {
        record::replay(CASES, "mask_cases", cases::mask_cases);
    });
}

#[test]
fn blend_cases() {
    record::each_set!(wire_simd, || {
        record::replay(CASES, "blend_cases", cases::blend_cases);
    });
}

#[test]
fn no_other_function_has_cases() {
    record::has_only(CASES, &["varints_cases", "mask_cases", "blend_cases"]);
}
