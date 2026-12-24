//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote. Both run the same
//! source, and here it calls only the safe functions.

use kongest::{Bbr3, Cubic, Delivery, Losses, Metrics, Pacer, Packet, Path, Time};

#[path = "../../../rattle/kongest/facade/src/cases.rt"]
#[rustfmt::skip]
mod cases;

#[test]
fn kongest_cases() {
    let cases = include_str!("../../../rattle/kongest/facade/mir/cases.txt");
    let answers = include_str!("../../../rattle/kongest/facade/mir/kongest_cases.txt");
    let list = include_str!("miri/kongest_cases.txt");
    for [case, expected] in chosen::lines(list, &[[cases, answers]], |it| ("", it[0].len())) {
        let bytes: Vec<u8> = (0..case.len() / 2)
            .map(|it| u8::from_str_radix(&case[2 * it..2 * it + 2], 16).expect("hexadecimal"))
            .collect();
        let answer = cases::kongest_cases(&bytes);
        assert_eq!(answer.to_string(), expected, "{case}");
    }
}
