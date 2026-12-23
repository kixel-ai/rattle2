//! Compares the translation with the answers of moq-net's own cache to random scripts, which `just track-record` wrote.

#[test]
fn moq_net_agrees() {
    let recorded = include_str!("../../../rattle/moq_track/moq.txt");
    assert!(recorded.lines().count() > 100);
    for (index, line) in recorded.lines().enumerate() {
        // Miri would take hours for all.
        if cfg!(miri) && (index % 24 != 0 || line.len() > 100) {
            continue;
        }
        let ["cache", hex, answer] = line.split(' ').collect::<Vec<_>>()[..] else {
            panic!("{line} isn't a script of the cache");
        };
        // A block of its own, so that a sanitizer sees a read past the end.
        let bytes: Box<[u8]> = (0..hex.len() / 2)
            .map(|it| u8::from_str_radix(&hex[2 * it..2 * it + 2], 16).expect("hexadecimal"))
            .collect();
        assert_eq!(moq_track::cache_cases(&bytes).to_string(), answer, "{line}");
    }
}
