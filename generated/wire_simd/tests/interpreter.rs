//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote. Both run the same
//! source, and here it calls only the safe functions.

use wire_simd::{Read, mask, read_varints, scalar_mask, scalar_read_varints};

#[path = "../../../rattle/wire_simd/src/cases.rt"]
#[rustfmt::skip]
mod cases;

fn compare(run: fn(&[u8]) -> u64, answers: &str) {
    let cases = include_str!("../../../rattle/wire_simd/mir/cases.txt");
    assert_eq!(cases.lines().count(), 254);
    assert_eq!(answers.lines().count(), 254);
    record::each_set(wire_simd::allow_avx2, || {
        for (case, expected) in cases.lines().zip(answers.lines()) {
            // In a block of its own, so that a sanitizer sees a read past the end.
            let bytes: Box<[u8]> = (0..case.len() / 2)
                .map(|it| u8::from_str_radix(&case[2 * it..2 * it + 2], 16).expect("hexadecimal"))
                .collect();
            assert_eq!(run(&bytes).to_string(), expected, "{case}");
        }
    });
}

#[test]
fn varint_run_cases() {
    compare(
        cases::varints_cases,
        include_str!("../../../rattle/wire_simd/mir/varints_cases.txt"),
    );
}

#[test]
fn xor_cases() {
    compare(
        cases::mask_cases,
        include_str!("../../../rattle/wire_simd/mir/mask_cases.txt"),
    );
}
