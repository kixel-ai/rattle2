//! Compares the translations of `rattle/kodecs_h264` and `rattle/opus_range` with the real crates.

pub mod h264;
pub mod opus;
#[path = "../../kodecs/src/run.rs"]
pub mod run;

use run::{Target, fuzz_all, record};

/// What kodecs' range encoder, which we don't port, takes from its crate.
#[derive(Clone, Copy)]
pub(crate) enum Error {
    BufferTooSmall,
    InvalidState,
}

/// With a number, compares random inputs of each target for that many seconds. With `streams`, compares those of ITU-T H.264.1.
/// With `record` and a crate, prints inputs and what the real one answers, for the tests that can't download it.
pub fn main() {
    let arguments: Vec<_> = std::env::args().skip(1).collect();
    let arguments: Vec<_> = arguments.iter().map(String::as_str).collect();
    match arguments[..] {
        ["record", "kodecs_h264"] => record(h264::TARGETS, h264::captures()),
        ["record", "opus_range"] => record(opus::TARGETS, vec![]),
        ["streams"] => h264::streams(),
        [seconds] => fuzz_all(
            h264::TARGETS.iter().chain(opus::TARGETS),
            seconds.parse().expect("seconds, `streams` or `record`"),
        ),
        _ => panic!("give seconds, `streams`, or `record` and a crate"),
    }
}
