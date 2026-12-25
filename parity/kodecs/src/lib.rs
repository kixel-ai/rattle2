//! Compares the translations of `rattle/kodecs_h265` and `rattle/kodecs_rtmp_wire` with the real crates.

use std::path::Path;

pub mod h265;
pub mod rtmp;
pub mod run;
#[path = "../../words.rs"]
mod words;

use run::{Target, fuzz_all, record};
use words::Work;

/// Compares that many random inputs of each target, or prints inputs and what the real one answers, for the tests that can't
/// download it.
pub fn main() {
    let root = Path::new(".tmp/kodecs/kodecs");
    let (name, work) = words::asked();
    match (name.as_str(), work) {
        ("kodecs_h265", Work::Record) => {
            // Until kodecs has the port itself, these are the only record of what each kind of stream gives.
            record(h265::TARGETS, h265::captures(root), true)
        }
        ("kodecs_rtmp_wire", Work::Record) => record(rtmp::TARGETS, rtmp::captures(root), false),
        ("kodecs_h265", Work::Compare(count)) => fuzz_all(h265::TARGETS, count),
        ("kodecs_rtmp_wire", Work::Compare(count)) => fuzz_all(rtmp::TARGETS, count),
        _ => panic!("this compares no {name}"),
    }
}
