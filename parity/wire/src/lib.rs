mod codec;
mod flate;
mod record;
pub mod scripts;
#[path = "../../words.rs"]
mod words;

use words::Work;

/// Compares a crate with moq's own on that many random inputs of each kind, or records inputs and what the real crates answer,
/// for the tests that can't download them. With `again NAME BYTES`, compares that script once more.
pub fn run() {
    let words: Vec<_> = std::env::args().skip(1).collect();
    // One script again, as `fuzz` wrote it.
    if let [again, name, script] = &words[..]
        && again == "again"
        && let Some((_, real, port)) = (scripts::SCRIPTS.iter())
            .chain(&scripts::ROUTES)
            .chain(&scripts::MODEL)
            .chain(&scripts::TRACK)
            .find(|it| it.0 == name)
    {
        let script = record::unhex(script);
        assert_eq!(real(&script), port(&script));
        return;
    }
    let (name, work) = words::asked();
    match (name.as_str(), work) {
        ("moq_wire", Work::Record) => record::print(),
        ("moq_route", Work::Record) => record::print_routes(),
        ("moq_model", Work::Record) => record::print_model(),
        ("moq_track", Work::Record) => record::print_track(),
        ("moq_wire", Work::Compare(count)) => {
            scripts::fuzz(&scripts::SCRIPTS, count / 8, 160);
            scripts::fuzz_announces(count / 8);
            codec::fuzz(count);
        }
        ("moq_route", Work::Compare(count)) => scripts::fuzz(&scripts::ROUTES, count, 400),
        ("moq_model", Work::Compare(count)) => {
            scripts::fuzz(&scripts::MODEL, count, 160);
            flate::fuzz(count / 4);
        }
        ("moq_track", Work::Compare(count)) => {
            // moq-net's constants are in ours, so nothing else would say that they changed.
            assert_eq!(moq_net::open::cached::costs(), [1720, 72, 104, 48]);
            scripts::fuzz(&scripts::TRACK, count, 160);
        }
        _ => panic!("this compares no {name}"),
    }
}
