//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote.

use doorbell::{Doorbell, News};

const CASES: &str = include_str!("../../../rattle/doorbell/mir/cases.txt");

record::agree! { CASES, doorbell: doorbell_cases }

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
    record::replay(CASES, "doorbell_cases", from_safe_rust);
}
