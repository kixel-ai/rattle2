//! Compares the translation of `rattle/kodecs_h264` with the real crate.

pub mod h264;
#[path = "../../run.rs"]
pub mod run;
#[path = "../../words.rs"]
mod words;

use run::{Target, fuzz_all, record};
use words::Work;

/// Compares that many random inputs of each target, or prints inputs and what the real one answers, for the tests that can't
/// download it. With `streams`, compares those of ITU-T H.264.1.
pub fn main() {
    if std::env::args().skip(1).eq(["streams"]) {
        return h264::streams();
    }
    let (name, work) = words::asked();
    match (name.as_str(), work) {
        ("kodecs_h264", Work::Record) => record(h264::TARGETS, h264::captures(), false),
        ("kodecs_h264", Work::Compare(count)) => fuzz_all(h264::TARGETS, count),
        _ => panic!("this compares no {name}"),
    }
}
