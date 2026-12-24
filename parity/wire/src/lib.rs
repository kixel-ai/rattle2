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
/// for the tests that can't download them. With `again NAME BYTES`, compares that script once more, and with `only NAME COUNT`
/// that many random ones of that kind. With `trace NAME`, gives what the real crates answer to each line of the input.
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
        ("moq_track", Work::Record) => {
            run::print(&mut random, &TRACK, 160, 90);
            // What random ones rarely do: a route that fails a group for good, a group that comes back below one that is gone, one
            // that comes back while the reader is before it, and is too late then:
            // https://github.com/kixel-ai/rattle2/issues/221, and one that comes back after a subscription was given the next.
            for (wanted, script) in [
                (
                    "moves",
                    "0000040006000e00040006000e00040006000e00040006000e000000",
                ),
                ("late", "2d0000000000000000002a0000100a00ce90"),
                (
                    "late",
                    "9f00a4000000000058a7d64cca00a22a0000855ae3ee7a00000075e9c3003911c300ca007d06",
                ),
                ("wanted", "0000000000000c4c00001f0009050d000301"),
            ] {
                let script = run::unhex(script);
                for (name, real, _) in TRACK.iter().filter(|it| it.0 == wanted) {
                    let answer = run::mix(1, &real(&script));
                    println!("{name} {} {answer}", run::hex(&script));
                }
            }
        }
        ("moq_route", Work::Compare(count)) => run::fuzz(&ROUTES, count, 400),
        ("moq_track", Work::Compare(count)) => {
            // moq-net's constants are in ours, so nothing else would say that they changed.
            let costs = moq_net::open::cached::costs();
            assert_eq!(costs, [1712, 72, 160, 104, 48, 12 << 15]);
            // Each script of `ahead` fills a frame of 4 MiB, so it takes a hundred times as long as the others.
            let (long, short): (Vec<_>, Vec<_>) = TRACK.iter().partition(|it| it.0 == "ahead");
            run::fuzz(&short, count, 160);
            run::fuzz(&long, count / 32, 160);
        }
        _ => panic!("this compares no {name}"),
    }
}
