//! Compares the translation with the answers of moq-net's own model to random scripts, which `just record moq_model` wrote.

#[test]
fn moq_net_agrees() {
    let recorded = include_str!("../../../rattle/moq_model/moq.txt");
    assert!(recorded.lines().count() > 400);
    for (index, line) in recorded.lines().enumerate() {
        // Miri would take hours for all.
        if cfg!(miri) && (index % 24 != 0 || line.len() > 150) {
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
            "hashed" => moq_model::hashed_cases,
            "sorted" => moq_model::sorted_cases,
            "delivered" => moq_model::delivered_cases,
            "skips" => moq_model::skips_cases,
            "record" => moq_model::record_cases,
            "expiry" => moq_model::expiry_cases,
            "pace" => moq_model::pace_cases,
            "waking" => moq_model::waking_cases,
            other => panic!("{other} is new"),
        };
        assert_eq!(function(&bytes).to_string(), answer, "{line}");
    }
}
