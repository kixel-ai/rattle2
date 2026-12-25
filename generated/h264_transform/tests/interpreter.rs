//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote. Both run the same
//! source, and here it calls only the safe functions.

use h264_transform::{
    Coefficients, Levels, Qp, forward4x4, forward16x4, quant4x4, quant16x4, satd4x4, satd16x4,
    satd16x16, scalar_forward4x4, scalar_quant4x4, scalar_satd4x4,
};

#[path = "../../../rattle/h264_transform/src/cases.rt"]
#[rustfmt::skip]
mod cases;

const CASES: &str = include_str!("../../../rattle/h264_transform/mir/cases.txt");

#[test]
fn transform_cases() {
    record::each_set(h264_transform::allow_avx2, || {
        record::replay(CASES, "transform_cases", cases::transform_cases);
    });
}

#[test]
fn no_other_function_has_cases() {
    record::has_only(CASES, &["transform_cases"]);
}
