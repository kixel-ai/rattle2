//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote.

use doorbell::{Doorbell, News};

fn agrees(function: fn(&[u8]) -> u64) {
    let cases = include_str!("../../../rattle/doorbell/mir/cases.txt");
    let answers = include_str!("../../../rattle/doorbell/mir/doorbell_cases.txt");
    assert_eq!(cases.lines().count(), 203);
    assert_eq!(answers.lines().count(), 203);
    for (case, answer) in cases.lines().zip(answers.lines()) {
        // Miri would take long for the others.
        if cfg!(miri) && case.len() > 2 * 24 {
            continue;
        }
        let bytes: Vec<u8> = (0..case.len() / 2)
            .map(|it| u8::from_str_radix(&case[2 * it..2 * it + 2], 16).expect("hexadecimal"))
            .collect();
        assert_eq!(function(&bytes).to_string(), answer, "{case}");
    }
}

#[test]
fn doorbell_cases() {
    agrees(doorbell::doorbell_cases);
}

/// What `doorbell_cases` does in Rattle, but each call crosses from safe Rust, which also drops each doorbell.
fn from_safe_rust(bytes: &[u8]) -> u64 {
    let mut bell = Doorbell::new();
    let mut hash: u64 = 0xcbf29ce484222325;
    for byte in bytes {
        let answer = match byte % 8 {
            0..=2 => {
                bell.raise();
                3
            }
            3..=5 => match bell.try_next() {
                News::Nothing => 0,
                News::Rung => 1,
                News::Closed => 2,
            },
            6 => {
                bell.raise();
                bell.next().into()
            }
            _ if *byte >= 128 => {
                bell.close();
                4
            }
            _ => {
                bell = Doorbell::new();
                5
            }
        };
        hash = (hash ^ answer).wrapping_mul(0x100000001b3);
    }
    hash
}

#[test]
fn doorbell_cases_from_safe_rust() {
    agrees(from_safe_rust);
}
