mod codec;
mod flate;
mod record;
mod scripts;

/// With a number, compares that many random inputs. With `record`, writes inputs and what the real crates
/// answer, for the tests that can't download them: `rattle/moq_wire/moq.txt`, or with `record route`
/// `rattle/moq_route/moq.txt`, with `record model` `rattle/moq_model/moq.txt`, and with `record track`
/// `rattle/moq_track/moq.txt`. With a script's name and bytes, compares that one. With `trace` and a script's name, gives
/// what the real crates answer to each line of the input.
fn main() {
    let argument = std::env::args().nth(1);
    if argument.as_deref() == Some("record") {
        return match std::env::args().nth(2).as_deref() {
            Some("route") => record::print_routes(),
            Some("model") => record::print_model(),
            Some("track") => record::print_track(),
            _ => record::print(),
        };
    }
    if argument.as_deref() == Some("trace") {
        return scripts::trace(&std::env::args().nth(2).expect("a script's name"));
    }
    // One script again, as `fuzz` wrote it.
    if let (Some(name), Some(script)) = (&argument, std::env::args().nth(2))
        && let Some((_, real, port)) = (scripts::SCRIPTS.iter())
            .chain(&scripts::ROUTES)
            .chain(&scripts::MODEL)
            .chain(&scripts::TRACK)
            .find(|it| it.0 == name)
    {
        let script = record::unhex(&script);
        assert_eq!(real(&script), port(&script));
        return;
    }
    let count: u64 = argument.map_or(100_000, |it| it.parse().expect("a count, or `record`"));
    // Only one of the groups, so that they can run beside each other.
    let only = std::env::args().nth(2);
    let runs = |group: &str| only.as_deref().is_none_or(|it| it == group);
    if runs("route") {
        scripts::fuzz(&scripts::ROUTES, count, 400);
    }
    if runs("model") {
        scripts::fuzz(&scripts::MODEL, count, 160);
        flate::fuzz(count / 32);
    }
    if runs("track") {
        // moq-net's constants are in ours, so nothing else would say that they changed.
        assert_eq!(
            moq_net::open::cached::costs(),
            [1720, 72, 160, 104, 48, 12 << 15]
        );
        // Or only one of them.
        let name = std::env::args().nth(3);
        let some: Vec<_> = (scripts::TRACK.iter().copied())
            .filter(|it| name.as_deref().is_none_or(|name| name == it.0))
            .collect();
        // Each script of `ahead` fills a frame of 4 MiB, so it takes a hundred times as long as the others.
        for it in some {
            let count = if it.0 == "ahead" { count / 32 } else { count };
            scripts::fuzz(&[it], count, 160);
        }
    }
    if runs("wire") {
        scripts::fuzz(&scripts::SCRIPTS, count, 160);
        scripts::fuzz_announces(count / 8);
        codec::fuzz(count);
    }
}
