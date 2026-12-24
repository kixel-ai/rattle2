mod codec;
mod flate;
mod record;
#[path = "../../scripts.rs"]
pub mod run;
pub mod scripts;
#[path = "../../words.rs"]
mod words;

use words::Work;

/// Compares a crate with moq's own on that many random inputs of each kind, or records inputs and what the real crates answer,
/// for the tests that can't download them. With `again NAME BYTES`, compares that script once more.
pub fn run() {
    let words: Vec<_> = std::env::args().skip(1).collect();
    if run::again(&words, &[&scripts::SCRIPTS, &scripts::MODEL]) {
        return;
    }
    let (name, work) = words::asked();
    match (name.as_str(), work) {
        ("moq_wire", Work::Record) => record::print(),
        ("moq_model", Work::Record) => record::print_model(),
        ("moq_wire", Work::Compare(count)) => {
            run::fuzz(&scripts::SCRIPTS, count / 8, 160);
            scripts::fuzz_announces(count / 8);
            codec::fuzz(count);
        }
        ("moq_model", Work::Compare(count)) => {
            run::fuzz(&scripts::MODEL, count, 160);
            flate::fuzz(count / 4);
        }
        _ => panic!("this compares no {name}"),
    }
}
