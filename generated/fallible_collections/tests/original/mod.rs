//! What the cases in `rattle/fallible_collections/src/cases.rt` do, with Rust's own collections.

use std::collections::{HashMap, VecDeque};

const START: u64 = 0xcbf2_9ce4_8422_2325;
const ABSENT: u64 = 1 << 32;

fn fold(hash: u64, word: u64) -> u64 {
    (hash ^ word).wrapping_mul(0x100_0000_01b3)
}

fn fold_all(hash: u64, found: Option<&[u8]>) -> u64 {
    let Some(bytes) = found else {
        return fold(hash, ABSENT);
    };
    let hash = fold(hash, bytes.len() as u64);
    bytes.iter().fold(hash, |hash, it| fold(hash, (*it).into()))
}

fn front(bytes: &[u8], len: u8) -> Vec<u8> {
    bytes[..usize::from(len).min(bytes.len())].to_vec()
}

fn name(number: u8) -> Vec<u8> {
    vec![number; usize::from(number % 4)]
}

pub fn deque_cases(bytes: &[u8]) -> u64 {
    let mut deque: VecDeque<Vec<u8>> = VecDeque::new();
    let mut hash = START;
    for (at, it) in bytes.iter().enumerate() {
        let (rest, number) = (&bytes[at + 1..], it / 8);
        hash = match it % 8 {
            0 | 1 => {
                deque.push_back(front(rest, number));
                fold(hash, 1)
            }
            2 | 3 => {
                deque.push_front(front(rest, number));
                fold(hash, 1)
            }
            4 => fold_all(hash, deque.pop_front().as_deref()),
            5 => fold_all(hash, deque.pop_back().as_deref()),
            6 => fold_all(hash, deque.front().map(Vec::as_slice)),
            _ => fold(hash, 1),
        };
        hash = fold(fold(hash, deque.len() as u64), deque.is_empty().into());
    }
    bytes
        .iter()
        .fold(hash, |hash, _| fold_all(hash, deque.pop_front().as_deref()))
}

pub fn map_cases(bytes: &[u8]) -> u64 {
    let mut map: HashMap<Vec<u8>, Vec<u8>> = HashMap::new();
    let mut hash = START;
    for (at, it) in bytes.iter().enumerate() {
        let (rest, number) = (&bytes[at + 1..], it / 8);
        let key = name(number);
        hash = match it % 8 {
            0..=2 => fold_all(hash, map.insert(key, front(rest, number)).as_deref()),
            3 | 4 => fold_all(hash, map.remove(&key).as_deref()),
            5 => {
                if let Some(value) = map.get_mut(&key) {
                    value.iter_mut().for_each(|byte| *byte ^= number);
                }
                hash
            }
            6 => fold_all(hash, map.get(&key).map(Vec::as_slice)),
            _ => fold(hash, 1),
        };
        hash = fold(fold(hash, map.len() as u64), map.is_empty().into());
    }
    (0..32).fold(hash, |hash, number| {
        fold_all(hash, map.get(&name(number)).map(Vec::as_slice))
    })
}

pub fn number_cases(bytes: &[u8]) -> u64 {
    let mut map: HashMap<u64, u64> = HashMap::new();
    let mut hash = START;
    for it in bytes {
        let number = u64::from(it / 4);
        let answer = match it % 4 {
            0 | 1 => map.insert(number, hash % 1000),
            2 => map.remove(&number),
            _ => map.get(&number).copied(),
        };
        hash = fold(fold(hash, answer.unwrap_or(ABSENT)), map.len() as u64);
    }
    hash
}
