//! Compares the translation with the answers of moq-relay, which `just record moq_relay` wrote. The inputs are random scripts.

const RECORDED: &str = include_str!("../../../rattle/moq_relay/moq.txt");

#[test]
fn the_real_crate_agrees() {
    for (index, line) in RECORDED.lines().enumerate() {
        // Miri would take hours for all.
        if cfg!(miri) && index % 24 != 0 {
            continue;
        }
        let parts: Vec<_> = line.split(' ').collect();
        let [target, hex, answer] = parts[..] else {
            panic!("{line} hasn't three parts");
        };
        // A block of its own, so that a sanitizer sees a read past the end.
        let bytes: Box<[u8]> = (0..hex.len() / 2)
            .map(|it| u8::from_str_radix(&hex[2 * it..2 * it + 2], 16).expect("hexadecimal"))
            .collect();
        let function = match target {
            "drain" => moq_relay::drain_cases,
            "giver" => moq_relay::giver_cases,
            "taker" => moq_relay::taker_cases,
            "link" => moq_relay::link_cases,
            "phases" => moq_relay::phases_cases,
            "dial" => moq_relay::dial_cases,
            other => panic!("{other} is new"),
        };
        assert_eq!(function(&bytes).to_string(), answer, "{line}");
    }
}
