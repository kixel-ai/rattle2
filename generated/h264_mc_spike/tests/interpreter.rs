//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote, and with the real kodecs-h264,
//! which `just record h264_mc_spike` wrote.

use h264_mc_spike::{Block, Write, chroma, chroma_pair, luma, scalar_chroma, scalar_luma};

/// Rattle's own source, which here calls only the safe functions.
#[path = "../../../rattle/h264_mc_spike/src/cases.rt"]
#[rustfmt::skip]
mod cases;
mod script;

const CASES: &str = include_str!("../../../rattle/h264_mc_spike/mir/cases.txt");

#[test]
fn motion_cases() {
    record::each_set(h264_mc_spike::allow_avx2, || {
        record::replay(CASES, "motion_cases", cases::motion_cases);
    });
}

/// FNV-1a.
fn hash(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, it| {
        (hash ^ u64::from(*it)).wrapping_mul(0x100_0000_01b3)
    })
}

/// The same blocks from safe Rust are what kodecs gave.
#[test]
fn motion() {
    record::each_set(h264_mc_spike::allow_avx2, || {
        record::replay(CASES, "motion", |input| {
            hash(&script::Case::new(input).ours())
        });
    });
}

#[test]
fn no_other_function_has_cases() {
    record::has_only(CASES, &["motion", "motion_cases"]);
}
