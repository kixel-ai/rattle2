//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote. Both run the same
//! source, and here it calls only the safe functions.

use h264_mc_spike::{Block, Write, chroma, luma, scalar_chroma, scalar_luma};

#[path = "../../../rattle/h264_mc_spike/src/cases.rt"]
#[rustfmt::skip]
mod cases;

#[test]
fn motion_cases() {
    let cases = include_str!("../../../rattle/h264_mc_spike/mir/cases.txt");
    let answers = include_str!("../../../rattle/h264_mc_spike/mir/motion_cases.txt");
    assert_eq!(cases.lines().count(), answers.lines().count());
    assert!(answers.lines().count() > 100);
    record::each_set(h264_mc_spike::allow_avx2, || {
        for (index, (case, expected)) in cases.lines().zip(answers.lines()).enumerate() {
            // Miri would take minutes for all.
            if cfg!(miri) && index % 8 != 0 {
                continue;
            }
            // In a block of its own, so that a sanitizer sees a read past the end.
            let bytes: Box<[u8]> = (0..case.len() / 2)
                .map(|it| u8::from_str_radix(&case[2 * it..2 * it + 2], 16).expect("hexadecimal"))
                .collect();
            assert_eq!(cases::motion_cases(&bytes).to_string(), expected, "{case}");
        }
    });
}
