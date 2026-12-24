//! Compares the translation with the answers of moq-mux, which `just record moq_mux_core` wrote.

const RECORDED: &str = include_str!("../../../rattle/moq_mux_core/moq.txt");

#[test]
fn moq_mux_agrees() {
    // Miri would take hours for all.
    let lines = RECORDED.lines().enumerate();
    for (_, line) in lines.filter(|(index, it)| !cfg!(miri) || index % 24 == 5 && it.len() < 300) {
        let mut parts = line.split(' ');
        let mut part = || parts.next().expect("three parts");
        let (target, hex, answer) = (part(), part(), part());
        let function = match target {
            "annexb" => moq_mux_core::annexb_cases,
            "av1" => moq_mux_core::av1_cases,
            "fmp4" => moq_mux_core::fmp4_cases,
            "times" => moq_mux_core::times_cases,
            other => panic!("{other} is new"),
        };
        // A block of its own, so that a sanitizer sees a read past the end.
        let bytes: Box<[u8]> = (0..hex.len() / 2)
            .map(|it| u8::from_str_radix(&hex[2 * it..2 * it + 2], 16).expect("hexadecimal"))
            .collect();
        assert_eq!(function(&bytes).to_string(), answer, "{line}");
    }
}
