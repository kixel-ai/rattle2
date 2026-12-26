//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote, and with Rust's
//! `rangemap`.

#[path = "upstream/mod.rs"]
mod original;

const CASES: &str = include_str!("../../../rattle/rangemap/mir/cases.txt");

record::agree! { CASES, rangemap: rangemap_cases before_mut_cases }

#[test]
fn upstream_agrees() {
    record::replay(CASES, "rangemap_cases", original::cases);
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
