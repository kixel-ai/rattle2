//! What `rattle/moq_archive/src/cases.rt` does with the model of an archive, with moq's own. `fetch.sh` adds it to moq-archive.

use super::*;
use crate::parity::{Random, SEED, check, fold, fold_option};

fn writes(bytes: &[u8]) -> u64 {
    let mut archive = Archive {
        durable: Prefix::Empty,
        listed: Prefix::Empty,
        running: true,
        reader: Reader::Closed,
        healthy: false,
        assumption: Assumption::Normal,
        media: false,
        end: None,
        original: None,
    };
    let mut hash = SEED;
    for &byte in bytes {
        let step = match byte % 8 {
            0 => Some(Step::Write),
            1 | 2 => Some(Step::Publish),
            3 => Some(Step::Crash),
            4 => Some(Step::Restart(false)),
            5 => Some(Step::Restart(true)),
            6 => Some(Step::Open),
            _ => {
                // These change nothing for a reader that doesn't follow.
                let step = if byte >= 128 {
                    Step::ReadError
                } else {
                    Step::Refresh
                };
                let _ = archive.step(step, &mut Vec::new());
                None
            }
        };
        let took = step.is_none_or(|step| archive.step(step, &mut Vec::new()).is_ok());
        archive.invariant().expect("moq's invariant");
        hash = fold(hash, took.into());
        hash = fold(hash, archive.durable as u64);
        hash = fold(hash, archive.listed as u64);
        hash = fold(hash, archive.running.into());
        hash = fold_option(hash, archive.end);
        hash = match archive.reader {
            Reader::Closed => fold(hash, 0),
            Reader::Following => fold(hash, 1),
            Reader::Ended(end) => fold(fold(hash, 2), end),
        };
    }
    hash
}

#[test]
fn writes_agree() {
    // Each run of up to four steps, and then random ones.
    let fixed = (0..4096)
        .map(|it: u32| (0..4).map(|at| (it >> (3 * at) & 7) as u8).collect())
        .collect();
    let input = |random: &mut Random| {
        let len = 1 + random.below(40);
        random.bytes(len)
    };
    check("writes", 0, fixed, input, writes, translated::writes_cases);
    // Few of the runs of four are worth recording.
    if std::env::var_os("ARCHIVE_RECORD").is_some() {
        check(
            "writes",
            300,
            Vec::new(),
            input,
            writes,
            translated::writes_cases,
        );
    }
}
