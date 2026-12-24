//! Compares the translations of `rattle/kodecs_h265` and `rattle/kodecs_rtmp_wire` with the real crates.

use std::path::Path;

pub mod h265;
pub mod rtmp;
pub mod run;

use run::{Target, fuzz_all, record};

/// With a number, compares random inputs of each target for that many seconds. With `record` and a crate, prints inputs
/// and what the real one answers, for the tests that can't download it.
pub fn main() {
    let arguments: Vec<_> = std::env::args().skip(1).collect();
    if let [command, name] = &arguments[..]
        && command == "record"
    {
        let root = Path::new(".tmp/kodecs");
        return match name.as_str() {
            "kodecs_h265" => record(h265::TARGETS, h265::captures(root)),
            "kodecs_rtmp_wire" => record(rtmp::TARGETS, rtmp::captures(root)),
            _ => panic!("{name} has nothing to record"),
        };
    }
    let seconds = arguments
        .first()
        .map_or(5, |it| it.parse().expect("seconds, or `record`"));
    fuzz_all(h265::TARGETS.iter().chain(rtmp::TARGETS), seconds);
}
