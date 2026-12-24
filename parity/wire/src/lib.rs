#[path = "../../scripts.rs"]
pub mod run;
pub mod scripts;
#[path = "../../words.rs"]
mod words;

use rand::SeedableRng;
use rand_pcg::Pcg64Mcg;

use scripts::{ROUTES, TRACK};
use words::Work;

/// Compares a crate with moq's own on that many random inputs of each kind, or records inputs and what the real crates answer,
/// for the tests that can't download them. With `again NAME BYTES`, compares that script once more.
pub fn run() {
    let words: Vec<_> = std::env::args().skip(1).collect();
    if run::again(&words, &[&ROUTES, &TRACK]) {
        return;
    }
    let (name, work) = words::asked();
    let mut random = Pcg64Mcg::seed_from_u64(10);
    match (name.as_str(), work) {
        // The route layer needs longer scripts.
        ("moq_route", Work::Record) => run::print(&mut random, &ROUTES, 120, 200),
        ("moq_track", Work::Record) => run::print(&mut random, &TRACK, 240, 90),
        ("moq_route", Work::Compare(count)) => run::fuzz(&ROUTES, count, 400),
        ("moq_track", Work::Compare(count)) => {
            // moq-net's constants are in ours, so nothing else would say that they changed.
            assert_eq!(moq_net::open::cached::costs(), [1720, 72, 104, 48]);
            run::fuzz(&TRACK, count, 160);
        }
        _ => panic!("this compares no {name}"),
    }
}
