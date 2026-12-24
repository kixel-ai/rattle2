//! Compares the translation with the answers of moq-net's own cache and track to random scripts, which `just record moq_track` wrote.

#[test]
fn moq_net_agrees() {
    let recorded = include_str!("../../../rattle/moq_track/moq.txt");
    assert!(recorded.lines().count() > 100);
    for (index, line) in recorded.lines().enumerate() {
        // Miri would take hours for all.
        if cfg!(miri) && index % 24 != 0 {
            continue;
        }
        let [name, hex, answer] = line.split(' ').collect::<Vec<_>>()[..] else {
            panic!("{line} hasn't three parts");
        };
        // A block of its own, so that a sanitizer sees a read past the end.
        let bytes: Box<[u8]> = (0..hex.len() / 2)
            .map(|it| u8::from_str_radix(&hex[2 * it..2 * it + 2], 16).expect("hexadecimal"))
            .collect();
        let function = match name {
            "cache" => moq_track::cache_cases,
            "late" => moq_track::late_cases,
            "ahead" => moq_track::ahead_cases,
            "moves" => moq_track::moves_cases,
            "heads" => moq_track::heads_cases,
            "asked" => moq_track::asked_cases,
            "wanted" => moq_track::wanted_cases,
            "datagrams" => moq_track::datagram_cases,
            other => panic!("{other} is new"),
        };
        assert_eq!(function(&bytes).to_string(), answer, "{line}");
    }
}
