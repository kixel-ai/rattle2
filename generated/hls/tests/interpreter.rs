//! Compares the translation with the answers of Rattle's interpreter, which `rattle/mir.sh` wrote.

use hls::{Cursor, Exporter, Snapshot};

fn agrees(function: fn(&[u8]) -> u64) {
    let cases = include_str!("../../../rattle/hls/mir/cases.txt");
    let answers = include_str!("../../../rattle/hls/mir/hls_cases.txt");
    assert_eq!(cases.lines().count(), 203);
    assert_eq!(answers.lines().count(), 203);
    for (case, answer) in cases.lines().zip(answers.lines()) {
        // Miri would take hours for the long ones.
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
fn hls_cases() {
    agrees(hls::hls_cases);
}

fn fold(hash: u64, word: u64) -> u64 {
    (hash ^ word).wrapping_mul(0x100000001b3)
}

fn fold_all(hash: u64, snapshot: &Snapshot) -> u64 {
    snapshot.words().iter().copied().fold(hash, fold)
}

/// What `hls_cases` does in Rattle, but each call crosses from safe Rust, which also drops each cursor.
fn from_safe_rust(bytes: &[u8]) -> u64 {
    let exporter = Exporter::new(bytes.len() % 4 + 1);
    let mut cursors: Vec<Cursor> = Vec::new();
    let mut hash: u64 = 0xcbf29ce484222325;
    for byte in bytes {
        let number = u64::from(byte / 16);
        let key = number % 3;
        let answer = match byte % 16 {
            0 | 1 => {
                exporter.configure(key, number, hash % 5);
                0
            }
            2 => exporter.refresh(key, number, 7).into(),
            3 => exporter.remove(key).into(),
            4 | 5 => match exporter.cursor(key) {
                Some(cursor) => {
                    cursors.push(cursor);
                    if cursors.len() > 4 {
                        cursors.swap_remove((number % 4) as usize);
                    }
                    1
                }
                None => 0,
            },
            6 => {
                exporter.set_generation(if number == 15 { u64::MAX } else { number % 4 });
                0
            }
            7 if number > 13 => {
                exporter.cut();
                0
            }
            7 if number > 11 => {
                exporter.fail(number);
                0
            }
            it => match cursors.pop() {
                Some(cursor) => {
                    let answer = match it {
                        7..=10 => cursor.list(number, number % 4 == 1).into(),
                        11 => cursor.demand().into(),
                        12 => {
                            cursor.release();
                            0
                        }
                        13 => cursor.expire().into(),
                        14 => cursor.bandwidth(),
                        _ => fold_all(hash, &cursor.snapshot()),
                    };
                    if number < 14 {
                        cursors.push(cursor);
                    }
                    answer
                }
                None => 1000,
            },
        };
        hash = fold_all(fold(hash, answer), &exporter.snapshot());
    }
    hash
}

#[test]
fn hls_cases_from_safe_rust() {
    agrees(from_safe_rust);
}
