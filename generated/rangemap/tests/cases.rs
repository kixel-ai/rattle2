//! Compares the translation with the answers of Rattle's interpreter, which `rattle/mir.sh` wrote, and with Rust's
//! `rangemap`.

#[path = "upstream/mod.rs"]
mod original;

const CASES: &str = include_str!("../../../rattle/rangemap/mir/cases.txt");

fn bytes(case: &str) -> Vec<u8> {
    (0..case.len() / 2)
        .map(|it| u8::from_str_radix(&case[2 * it..2 * it + 2], 16).expect("hexadecimal"))
        .collect()
}

fn agrees(function: fn(&[u8]) -> u64, answers: &str) {
    assert_eq!(CASES.lines().count(), 203);
    assert_eq!(answers.lines().count(), 203);
    for (case, answer) in CASES.lines().zip(answers.lines()) {
        // Miri would take hours for the long ones.
        if cfg!(miri) && case.len() > 2 * 24 {
            continue;
        }
        assert_eq!(function(&bytes(case)).to_string(), answer, "{case}");
    }
}

#[test]
fn rangemap_cases() {
    agrees(
        rangemap::rangemap_cases,
        include_str!("../../../rattle/rangemap/mir/rangemap_cases.txt"),
    );
}

#[test]
fn before_mut_cases() {
    agrees(
        rangemap::before_mut_cases,
        include_str!("../../../rattle/rangemap/mir/before_mut_cases.txt"),
    );
}

#[test]
fn upstream_agrees() {
    agrees(
        original::cases,
        include_str!("../../../rattle/rangemap/mir/rangemap_cases.txt"),
    );
}

/// More, and longer, than the interpreter has time for.
#[test]
fn upstream_agrees_on_random_cases() {
    let mut state: u64 = 1;
    let mut random = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state >> 32) as u8
    };
    let rounds = match () {
        () if cfg!(miri) => 2,
        () if cfg!(debug_assertions) => 200,
        () => 3000,
    };
    let mut answers = std::collections::HashSet::new();
    for round in 0..rounds {
        let length = if cfg!(miri) {
            40
        } else {
            4 * (round % 200 + 1)
        };
        let case: Vec<u8> = (0..length).map(|_| random()).collect();
        let answer = rangemap::rangemap_cases(&case);
        assert_eq!(answer, original::cases(&case), "round {round}: {case:?}");
        answers.insert(answer);
    }
    assert!(answers.len() > rounds * 9 / 10, "the cases hardly differ");
}
