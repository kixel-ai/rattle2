//! Compares the translations of `rattle/h264_mc_spike` and `rattle/h264_cabac_spike` with the decoder of kodecs-h264.

pub mod cabac;
pub mod motion;
#[path = "../../kodecs/src/run.rs"]
pub mod run;
#[path = "../../words.rs"]
mod words;

use run::{fuzz_all, record};
use words::Work;

/// Compares that many random inputs of a crate, or prints inputs and what kodecs answers, for the tests that can't download
/// it.
pub fn main() {
    let (name, work) = words::asked();
    let targets = match name.as_str() {
        "h264_mc_spike" => motion::TARGETS,
        "h264_cabac_spike" => cabac::TARGETS,
        _ => panic!("this compares no {name}"),
    };
    match work {
        Work::Record => record(targets, vec![], false),
        Work::Compare(count) => fuzz_all(targets, count),
    }
}
