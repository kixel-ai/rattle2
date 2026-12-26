//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote, and with Rust's `VecDeque`
//! and `HashMap`.

mod original;

use std::collections::HashSet;

const CASES: &str = include_str!("../../../rattle/fallible_collections/mir/cases.txt");

record::agree! { CASES, fallible_collections: deque_cases map_cases number_cases }

#[test]
fn rust_agrees() {
    record::replay(CASES, "deque_cases", original::deque_cases);
    record::replay(CASES, "map_cases", original::map_cases);
    record::replay(CASES, "number_cases", original::number_cases);
}

/// 100,000 scripts of up to 64 steps in release and AddressSanitizer. Debug takes fewer, and Miri has time for a few.
fn agree_on_random_scripts(seed: u64, ours: fn(&[u8]) -> u64, rusts: fn(&[u8]) -> u64) {
    let mut state = seed;
    let mut random = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    let rounds = if cfg!(miri) {
        20
    } else if option_env!("SNEK_SMOKE").is_some() {
        1000
    } else {
        100_000
    };
    let mut answers = HashSet::new();
    for round in 0..rounds {
        let length = random() % 65;
        let script: Vec<u8> = (0..length).map(|_| (random() >> 32) as u8).collect();
        let answer = ours(&script);
        assert_eq!(answer, rusts(&script), "round {round}: {script:?}");
        answers.insert(answer);
    }
    assert!(answers.len() > rounds * 8 / 10, "the scripts hardly differ");
}

#[test]
fn deque_agrees_on_random_scripts() {
    agree_on_random_scripts(1, fallible_collections::deque_cases, original::deque_cases);
}

#[test]
fn map_agrees_on_random_scripts() {
    agree_on_random_scripts(2, fallible_collections::map_cases, original::map_cases);
}

#[test]
fn number_map_agrees_on_random_scripts() {
    agree_on_random_scripts(
        3,
        fallible_collections::number_cases,
        original::number_cases,
    );
}
