//! Compares the translation with the answers of Rattle's interpreter, which `rattle/mir.sh` wrote. Both run the same
//! source, and here it calls only the safe functions.

use kongest::{Bbr3, Cubic, Delivery, Losses, Metrics, Pacer, Packet, Path, Time};

#[path = "../../../rattle/kongest/facade/src/cases.rt"]
#[rustfmt::skip]
mod cases;

#[test]
fn kongest_cases() {
    let cases = include_str!("../../../rattle/kongest/facade/mir/cases.txt");
    let answers = include_str!("../../../rattle/kongest/facade/mir/kongest_cases.txt");
    assert_eq!(cases.lines().count(), 180);
    assert_eq!(answers.lines().count(), 180);
    // Miri takes minutes for a long one.
    let longest = if cfg!(miri) { 18 } else { usize::MAX };
    let mut count = 0;
    for (case, expected) in cases.lines().zip(answers.lines()) {
        if case.len() / 2 > longest {
            continue;
        }
        count += 1;
        let bytes: Vec<u8> = (0..case.len() / 2)
            .map(|it| u8::from_str_radix(&case[2 * it..2 * it + 2], 16).expect("hexadecimal"))
            .collect();
        let answer = cases::kongest_cases(&bytes);
        assert_eq!(answer.to_string(), expected, "{case}");
    }
    assert_eq!(count, if cfg!(miri) { 57 } else { 180 });
}
