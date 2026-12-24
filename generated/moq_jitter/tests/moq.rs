//! Compares the translation with the answers of moq-mux, which `just record moq_jitter` wrote.

const RECORDED: &str = include_str!("../../../rattle/moq_jitter/moq.txt");

#[test]
fn moq_mux_agrees() {
    let list = include_str!("miri/moq_mux_agrees.txt");
    for [line] in chosen::lines(list, &[[RECORDED]], chosen::of_script) {
        let mut parts = line.split(' ');
        let mut part = || parts.next().expect("three parts");
        let (target, hex, answer) = (part(), part(), part());
        let function = match target {
            "jitter" | "jitter-long" => moq_jitter::jitter_cases,
            other => panic!("{other} is new"),
        };
        // A block of its own, so that a sanitizer sees a read past the end.
        let bytes: Box<[u8]> = (0..hex.len() / 2)
            .map(|it| u8::from_str_radix(&hex[2 * it..2 * it + 2], 16).expect("hexadecimal"))
            .collect();
        assert_eq!(function(&bytes).to_string(), answer, "{line}");
    }
}
