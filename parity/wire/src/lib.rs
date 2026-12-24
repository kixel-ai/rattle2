mod codec;
mod flate;
mod record;
pub mod scripts;
#[path = "../../words.rs"]
mod words;

use words::Work;

/// Compares a crate with moq's own on that many random inputs of each kind, or records inputs and what the real crates answer,
/// for the tests that can't download them. With `again NAME BYTES`, compares that script once more, and with `only NAME COUNT`
/// that many random ones of that kind. With `trace NAME`, gives what the real crates answer to each line of the input.
pub fn run() {
    let words: Vec<_> = std::env::args().skip(1).collect();
    if let [trace, name] = &words[..]
        && trace == "trace"
    {
        return scripts::trace(name);
    }
    // One script again, as `fuzz` wrote it, or many of one kind.
    if let [what, name, more] = &words[..]
        && (what == "again" || what == "only")
        && let Some(it) = (scripts::SCRIPTS.iter())
            .chain(&scripts::ROUTES)
            .chain(&scripts::MODEL)
            .chain(&scripts::TRACK)
            .find(|it| it.0 == name)
    {
        if what == "only" {
            return scripts::fuzz(&[*it], more.parse().expect("COUNT"), 160);
        }
        let script = record::unhex(more);
        assert_eq!((it.1)(&script), (it.2)(&script));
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
            let costs = moq_net::open::cached::costs();
            assert_eq!(costs, [1720, 72, 160, 104, 48, 12 << 15]);
            // Each script of `ahead` fills a frame of 4 MiB, so it takes a hundred times as long as the others.
            let (long, short): (Vec<_>, Vec<_>) =
                scripts::TRACK.iter().partition(|it| it.0 == "ahead");
            scripts::fuzz(&short, count, 160);
            scripts::fuzz(&long, count / 32, 160);
        }
        _ => panic!("this compares no {name}"),
    }
}
