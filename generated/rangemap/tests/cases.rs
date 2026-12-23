//! Compares the translation with the answers of Rattle's interpreter, which `rattle/mir.sh` wrote, and with Rust's
//! `rangemap`.

use std::fmt::Debug;
use std::ops::{Range, RangeInclusive};
use upstream::{RangeInclusiveMap, RangeInclusiveSet, RangeMap, RangeSet};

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

fn fold(hash: u64, word: u64) -> u64 {
    (hash ^ word).wrapping_mul(0x100000001b3)
}

fn key(byte: u8) -> u64 {
    let near = u64::from(byte % 32);
    if byte < 192 { near } else { u64::MAX - near }
}

/// The first and last keys of a range that isn't empty.
trait Closed: Clone + Debug {
    fn closed(&self) -> (u64, u64);
}

impl Closed for Range<u64> {
    fn closed(&self) -> (u64, u64) {
        (self.start, self.end - 1)
    }
}

impl Closed for RangeInclusive<u64> {
    fn closed(&self) -> (u64, u64) {
        (*self.start(), *self.end())
    }
}

/// Does what `rattle/rangemap/src/cases.rt` does, to Rust's `rangemap`. That one panics if a range is empty, and ours
/// takes it to have no keys.
macro_rules! act {
    ($map:ident, $set:ident, $operation:expr, $range:expr, $empty:expr, $key:expr, $hash:expr) => {{
        let (operation, range, empty, key, mut hash) = ($operation, $range, $empty, $key, $hash);
        let value = ["", "a", "bc"][usize::from(operation / 16 % 3)];
        match operation % 16 {
            0..=8 if !empty => {
                $map.insert(range.clone(), value.to_string());
                $set.insert(range.clone());
            }
            9..=12 if !empty => {
                $map.remove(range.clone());
                $set.remove(range.clone());
            }
            13 => {
                $map.clear();
                $set.clear();
            }
            14 => {
                let copy = $map.clone();
                if !empty {
                    $map.remove(range.clone());
                }
                if $map == copy {
                    $map.clear();
                }
            }
            15 => {
                let copy = $set.clone();
                if !empty {
                    $set.remove(range.clone());
                }
                if $set == copy {
                    $set.clear();
                }
            }
            _ => {}
        }

        let word = |hash: &mut u64, word: u64| *hash = fold(*hash, word);
        let ends = |hash: &mut u64, range: &_| {
            let (first, last) = Closed::closed(range);
            *hash = fold(fold(*hash, first), last);
        };
        word(&mut hash, $map.len() as u64);
        word(&mut hash, $map.is_empty().into());
        word(&mut hash, $map.contains_key(&key).into());
        word(&mut hash, (!empty && $map.overlaps(&range)).into());
        if let Some(value) = $map.get(&key) {
            word(&mut hash, value.len() as u64);
        }
        let entries = [
            $map.get_key_value(&key),
            $map.first_range_value(),
            $map.last_range_value(),
        ];
        for (range, value) in entries.into_iter().flatten().chain($map.iter()) {
            ends(&mut hash, range);
            word(&mut hash, value.len() as u64);
        }
        if !empty {
            for (range, value) in $map.overlapping(range.clone()).rev() {
                ends(&mut hash, range);
                word(&mut hash, value.len() as u64);
            }
            for gap in $map.gaps(&range) {
                ends(&mut hash, &gap);
            }
        }

        word(&mut hash, $set.len() as u64);
        word(&mut hash, $set.is_empty().into());
        word(&mut hash, $set.contains(&key).into());
        word(&mut hash, (!empty && $set.overlaps(&range)).into());
        for range in [$set.get(&key), $set.first(), $set.last()]
            .into_iter()
            .flatten()
            .chain($set.iter().rev())
        {
            ends(&mut hash, range);
        }
        if !empty {
            for range in $set.overlapping(range.clone()) {
                ends(&mut hash, range);
            }
            for gap in $set.gaps(&range) {
                ends(&mut hash, &gap);
            }
        }
        hash
    }};
}

fn from_upstream(bytes: &[u8]) -> u64 {
    let mut map: RangeMap<u64, String> = RangeMap::new();
    let mut set = RangeSet::new();
    let mut inclusive_map: RangeInclusiveMap<u64, String> = RangeInclusiveMap::new();
    let mut inclusive_set = RangeInclusiveSet::new();
    let mut hash = 0xcbf29ce484222325;
    for &[operation, start, end, at] in bytes.as_chunks::<4>().0 {
        let (start, end, at) = (key(start), key(end), key(at));
        hash = act!(map, set, operation, start..end, start >= end, at, hash);
        hash = act!(
            inclusive_map,
            inclusive_set,
            operation,
            start..=end,
            start > end,
            at,
            hash
        );
    }
    hash
}

#[test]
fn upstream_agrees() {
    agrees(
        from_upstream,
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
        assert_eq!(answer, from_upstream(&case), "round {round}: {case:?}");
        answers.insert(answer);
    }
    assert!(answers.len() > rounds * 9 / 10, "the cases hardly differ");
}

/// Calls from safe Rust, each compared with a plain set of the keys near 0 and `u64::MAX`.
#[test]
fn keys_from_safe_rust() {
    let mut keys = rangemap::Keys::new();
    let mut plain = std::collections::BTreeSet::new();
    let near = || (0..32).chain(u64::MAX - 31..=u64::MAX);
    let cases = CASES.lines().map(bytes).filter(|case| case.len() < 40);
    for case in cases.take(if cfg!(miri) { 4 } else { usize::MAX }) {
        for &[operation, first, last] in case.as_chunks::<3>().0 {
            // One that starts near 0 and ends near `u64::MAX` would hold more keys than `plain` can.
            let high = if first < 192 { 0 } else { u64::MAX - 31 };
            let (first, last) = (high + u64::from(first % 32), high + u64::from(last % 32));
            let asked = || near().filter(|key| (first..=last).contains(key));
            assert_eq!(
                keys.overlaps(first, last),
                asked().any(|key| plain.contains(&key))
            );
            assert_eq!(
                keys.missing(first, last),
                asked().find(|key| !plain.contains(key))
            );
            if operation % 3 == 0 {
                keys.remove(first, last);
                asked().for_each(|key| assert!(plain.remove(&key) || !plain.contains(&key)));
            } else {
                keys.insert(first, last);
                plain.extend(asked());
            }
            for key in near() {
                assert_eq!(keys.contains(key), plain.contains(&key));
                let end = near()
                    .filter(|end| *end >= key && (*end < 32) == (key < 32))
                    .take_while(|end| plain.contains(end))
                    .last();
                assert_eq!(keys.last_from(key), end);
            }
            let starts = plain
                .iter()
                .filter(|key| **key == 0 || !plain.contains(&(**key - 1)));
            assert_eq!(keys.len(), starts.count());
        }
    }
}
