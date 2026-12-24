//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote. Both run the same
//! source, and here it calls only the safe functions.

use h264_transform::{
    Coefficients, Levels, Qp, forward4x4, forward16x4, quant4x4, quant16x4, satd4x4, satd16x4,
    satd16x16, scalar_forward4x4, scalar_quant4x4, scalar_satd4x4,
};

#[path = "../../../rattle/h264_transform/src/cases.rt"]
#[rustfmt::skip]
mod cases;

#[test]
fn transform_cases() {
    let cases = include_str!("../../../rattle/h264_transform/mir/cases.txt");
    let answers = include_str!("../../../rattle/h264_transform/mir/transform_cases.txt");
    assert_eq!(cases.lines().count(), 192);
    assert_eq!(answers.lines().count(), 192);
    record::each_set(h264_transform::allow_avx2, || {
        for (case, expected) in cases.lines().zip(answers.lines()) {
            // In a block of its own, so that a sanitizer sees a read past the end.
            let bytes: Box<[u8]> = (0..case.len() / 2)
                .map(|it| u8::from_str_radix(&case[2 * it..2 * it + 2], 16).expect("hexadecimal"))
                .collect();
            let answer = cases::transform_cases(&bytes);
            assert_eq!(answer.to_string(), expected, "{case}");
        }
    });
}
