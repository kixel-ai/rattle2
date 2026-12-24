//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote. Both run the same
//! source, and here it calls only the safe functions.

mod levels {
    pub use loudness::{amplitudes, decibels};
}

#[path = "../../../rattle/loudness/src/cases.rt"]
#[rustfmt::skip]
mod cases;

fn compare(run: fn(&[u8]) -> u64, answers: &str) {
    let cases = include_str!("../../../rattle/loudness/mir/cases.txt");
    assert_eq!(cases.lines().count(), answers.lines().count());
    record::each_set(loudness::allow_avx2, || {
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
fn levels_of_sound() {
    compare(
        cases::level_cases,
        include_str!("../../../rattle/loudness/mir/level_cases.txt"),
    );
}
