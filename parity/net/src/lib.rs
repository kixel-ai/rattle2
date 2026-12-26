mod codec;
mod flate;
mod record;
#[path = "../../scripts.rs"]
pub mod run;
pub mod scripts;
mod track;
#[path = "../../words.rs"]
mod words;

use rand::SeedableRng;
use rand_pcg::Pcg64Mcg;

use words::Work;

/// Compares a crate with moq's own on that many random inputs of each kind, or records inputs and what the real crates answer,
/// for the tests that can't download them. With `again NAME BYTES`, compares that script once more, and with `only NAME COUNT` that
/// many random ones of that kind. With `trace NAME`, gives what the real crates answer to each line of the input.
pub fn run() {
    let words: Vec<_> = std::env::args().skip(1).collect();
    if words == ["web-wire"] {
        return record::web();
    }
    if words == ["web"] {
        return scripts::web();
    }
    if run::again(
        &words,
        &[
            &scripts::SCRIPTS,
            &scripts::MODEL,
            &scripts::ROUTES,
            &scripts::TRACK,
        ],
    ) {
        return;
    }
    let (name, work) = words::asked();
    match (name.as_str(), work) {
        ("moq_wire", Work::Record) => record::print(),
        ("moq_model", Work::Record) => record::print_model(),
        // The route layer needs longer scripts.
        ("moq_route", Work::Record) => {
            let mut random = Pcg64Mcg::seed_from_u64(10);
            run::print(&mut random, &scripts::ROUTES, 120, 200);
        }
        ("moq_route", Work::Compare(count)) => run::fuzz(&scripts::ROUTES, count, 400),
        ("moq_wire", Work::Compare(count)) => {
            run::fuzz(&scripts::SCRIPTS, count / 8, 160);
            scripts::fuzz_announces(count / 8);
            codec::fuzz(count);
        }
        ("moq_model", Work::Compare(count)) => {
            run::fuzz(&scripts::MODEL, count, 160);
            flate::fuzz(count / 4);
        }
        ("moq_track", Work::Record) => track::record(),
        ("moq_track", Work::Compare(count)) => track::compare(count),
        _ => panic!("this compares no {name}"),
    }
}
