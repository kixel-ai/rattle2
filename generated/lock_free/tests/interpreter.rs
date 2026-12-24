//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote.

use lock_free::{Secret, audio, pads};

fn agrees(function: fn(&[u8]) -> u64, answers: &str) {
    let cases = include_str!("../../../rattle/lock_free/mir/cases.txt");
    assert_eq!(cases.lines().count(), 203);
    assert_eq!(answers.lines().count(), 203);
    for (case, answer) in cases.lines().zip(answers.lines()) {
        // Miri would take minutes for the long ones.
        if cfg!(miri) && case.len() > 2 * 8 {
            continue;
        }
        let bytes: Vec<u8> = (0..case.len() / 2)
            .map(|it| u8::from_str_radix(&case[2 * it..2 * it + 2], 16).expect("hexadecimal"))
            .collect();
        assert_eq!(function(&bytes).to_string(), answer, "{case}");
    }
}

const RING: &str = include_str!("../../../rattle/lock_free/mir/ring_cases.txt");
const SECRET: &str = include_str!("../../../rattle/lock_free/mir/secret_cases.txt");

#[test]
fn ring_cases() {
    agrees(lock_free::ring_cases, RING);
}

#[test]
fn secret_cases() {
    agrees(lock_free::secret_cases, SECRET);
}

fn fold(hash: u64, word: u64) -> u64 {
    (hash ^ word).wrapping_mul(0x100000001b3)
}

/// What `ring_cases` does in Rattle, but each call crosses from safe Rust.
fn ring_from_safe_rust(bytes: &[u8]) -> u64 {
    let (mut writer, mut reader) = audio([1, 2, 3, 7][bytes.len() % 4]).expect("not 0");
    let mut hash = 0xcbf29ce484222325;
    let mut next = 0_u32;
    for &it in bytes {
        let count = usize::from(it / 2) * 3;
        if it % 2 == 0 {
            let samples: Vec<u32> = (next..).take(count).collect();
            let written = writer.push(&samples);
            next += written as u32;
            hash = fold(hash, written as u64);
        } else {
            let mut out = vec![u32::MAX; count];
            hash = fold(hash, reader.read(&mut out) as u64);
            hash = out.iter().copied().map(u64::from).fold(hash, fold);
        }
    }
    hash
}

#[test]
fn ring_cases_from_safe_rust() {
    agrees(ring_from_safe_rust, RING);
}

/// Works the blocks out anew, by RFC 2104.
fn secret_from_safe_rust(bytes: &[u8]) -> u64 {
    let Some(secret) = Secret::new(bytes.to_vec()) else {
        assert!(bytes.len() > 64);
        return 1;
    };
    let mut padded = bytes.to_vec();
    padded.resize(64, 0);
    let mut hash = 0xcbf29ce484222325;
    for _ in 0..2 {
        let both = pads(&secret);
        assert!(padded.iter().map(|it| it ^ 0x36).eq(both.inner));
        assert!(padded.iter().map(|it| it ^ 0x5c).eq(both.outer));
        let all = both.inner.into_iter().chain(both.outer);
        hash = all.map(u64::from).fold(hash, fold);
    }
    hash
}

#[test]
fn secret_cases_from_safe_rust() {
    agrees(secret_from_safe_rust, SECRET);
}
