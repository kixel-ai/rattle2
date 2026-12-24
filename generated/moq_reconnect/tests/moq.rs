//! Compares the translation with the answers of moq-net, which `just record moq_reconnect` wrote. The inputs are random scripts.

const RECORDED: &str = include_str!("../../../rattle/moq_reconnect/moq.txt");

#[test]
fn the_real_crate_agrees() {
    for (index, line) in RECORDED.lines().enumerate() {
        // Miri would take hours for all.
        if cfg!(miri) && index % 24 != 0 {
            continue;
        }
        let parts: Vec<_> = line.split(' ').collect();
        let [hex, answer] = parts[..] else {
            panic!("{line} hasn't two parts");
        };
        // A block of its own, so that a sanitizer sees a read past the end.
        let bytes: Box<[u8]> = (0..hex.len() / 2)
            .map(|it| u8::from_str_radix(&hex[2 * it..2 * it + 2], 16).expect("hexadecimal"))
            .collect();
        assert_eq!(
            moq_reconnect::reconnect_cases(&bytes).to_string(),
            answer,
            "{line}"
        );
    }
}
