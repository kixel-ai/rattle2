//! What `written_cases` in `rattle/moq_archive_objects/src/cases.rt` does, with moq's own code. `fetch.sh` adds it to
//! moq-archive.

use std::ops::Range;

use bytes::Bytes;

use crate::layout::{Entry, Frame, Object, SkipRecord};
use crate::parity::{Random, SEED, check, fold};
use crate::{Error, ID_MAX};

fn next(bytes: &mut &[u8]) -> u8 {
    let Some((first, rest)) = bytes.split_first() else {
        return 0;
    };
    *bytes = rest;
    *first
}

fn number(byte: u8) -> u64 {
    match byte {
        0..232 => u64::from(byte % 12),
        232..248 => ID_MAX - 1 + u64::from(byte % 4),
        _ => 0x3ffffffffffffffe + u64::from(byte % 4),
    }
}

fn read_runs(bytes: &mut &[u8]) -> Vec<Range<u64>> {
    let mut runs = Vec::new();
    let mut last = 0u64;
    while bytes.len() > 1 {
        let gap = next(bytes);
        let start = last.wrapping_add(number(gap / 4 * 4) / 4 + u64::from(gap % 4));
        let end = start.wrapping_add(u64::from(next(bytes) % 8));
        runs.push(start..end);
        last = end;
    }
    runs
}

fn code(why: Error) -> u64 {
    match why {
        Error::Empty => 2,
        Error::Id(_) => 3,
        Error::Sequence => 4,
        Error::Table => 5,
        Error::Timing => 6,
        Error::Overflow => 7,
        other => panic!("{other:?} is new"),
    }
}

fn fold_all(hash: u64, bytes: &[u8]) -> u64 {
    let hash = bytes.iter().fold(hash, |hash, &it| fold(hash, it.into()));
    fold(hash, bytes.len() as u64)
}

fn written(mut bytes: &[u8]) -> u64 {
    let bytes = &mut bytes;
    let mode = next(bytes);
    if mode >= 192 {
        let record = SkipRecord {
            skips: read_runs(bytes),
        };
        return match record.encode(3) {
            Ok(out) => {
                assert_eq!(SkipRecord::decode(out.clone()).expect("its own"), record);
                fold_all(SEED, &out)
            }
            Err(why) => code(why),
        };
    }
    let (timed, recorded) = (mode % 2 == 1, mode / 2 % 2 == 1);
    let frame_start = number(next(bytes));
    let mut payload = 0u8;
    let mut last = 0u64;
    let entries = (0..next(bytes) % 5)
        .map(|_| {
            let gap = next(bytes);
            let far = if gap >= 248 { ID_MAX - 1 } else { 0 };
            let sequence = last.wrapping_add(far).wrapping_add(u64::from(gap % 6));
            last = sequence;
            let end = next(bytes);
            let end = match end % 4 {
                0 | 1 => None,
                2 => Some(sequence.wrapping_add(u64::from(end / 4))),
                _ => Some(u64::from(end / 4)),
            };
            let frames = (0..next(bytes) % 4)
                .map(|_| {
                    let byte = next(bytes);
                    let some = timed != (byte % 64 == 63);
                    let timestamp = some.then(|| number(byte / 8 * 8 + 5) + u64::from(byte % 8));
                    let bytes = (0..byte / 32).map(|_| {
                        payload = payload.wrapping_add(1);
                        payload.wrapping_sub(1)
                    });
                    Frame {
                        timestamp,
                        payload: bytes.collect(),
                    }
                })
                .collect();
            Entry {
                sequence,
                frames,
                end,
            }
        })
        .collect();
    let object = Object {
        frame_start,
        entries,
        skips: recorded.then(|| read_runs(bytes)),
    };
    match object.encode(if recorded { 3 } else { 2 }, timed) {
        Ok(out) => {
            let again = Object::decode(Bytes::clone(&out), timed).expect("its own");
            assert_eq!(again, object);
            fold_all(SEED, &out)
        }
        Err(why) => code(why),
    }
}

#[test]
fn written_agree() {
    let input = |random: &mut Random| {
        let mut bytes = random.bytes(1);
        let kind = random.below(4);
        if kind == 0 {
            bytes[0] |= 192;
        } else {
            bytes[0] &= 63;
            bytes.extend(random.bytes(1));
            let groups = 1 + random.below(4) as u8;
            bytes.push(if random.below(16) == 0 { 0 } else { groups });
            for at in 0..groups {
                // Mostly groups that rise by a few, and frames of small times.
                let gap = random.below(5) as u8 + u8::from(at > 0);
                bytes.push(if random.below(12) == 0 {
                    random.next() as u8
                } else {
                    gap
                });
                let end = 4 * (8 + random.below(40) as u8) + random.below(4) as u8;
                bytes.push(end);
                let frames = 1 + random.below(3) as u8;
                bytes.push(if random.below(12) == 0 { 0 } else { frames });
                for _ in 0..frames {
                    bytes.push(if random.below(16) == 0 {
                        random.next() as u8
                    } else {
                        random.below(231) as u8 & !32
                    });
                }
            }
        }
        for _ in 0..random.below(4) {
            let gap = random.below(3) as u8 + u8::from(random.below(8) != 0);
            bytes.push(if random.below(12) == 0 {
                random.next() as u8
            } else {
                gap
            });
            bytes.push(random.below(3) as u8 + u8::from(random.below(8) != 0));
        }
        bytes
    };
    check(
        "written",
        500,
        Vec::new(),
        input,
        written,
        translated_objects::written_cases,
    );
}
