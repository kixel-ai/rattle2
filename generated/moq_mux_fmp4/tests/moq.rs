//! Compares the translation with the answers of moq-mux, which `just record moq_mux_fmp4` wrote.

const RECORDED: &str = include_str!("../../../rattle/moq_mux_fmp4/moq.txt");

#[test]
fn moq_mux_agrees() {
    // Miri would take hours for all.
    let lines = RECORDED.lines().enumerate();
    for (_, line) in lines.filter(|(index, it)| !cfg!(miri) || index % 24 == 5 && it.len() < 300) {
        let mut parts = line.split(' ');
        let mut part = || parts.next().expect("three parts");
        let (target, hex, answer) = (part(), part(), part());
        let function = match target {
            "write" => moq_mux_fmp4::write_cases,
            "segment" => moq_mux_fmp4::segment_cases,
            "remux" => moq_mux_fmp4::remux_cases,
            "scale" => moq_mux_fmp4::scale_cases,
            "init" => moq_mux_fmp4::init_cases,
            "pass" => moq_mux_fmp4::pass_cases,
            "stream" => moq_mux_fmp4::stream_cases,
            "catalog" => moq_mux_fmp4::catalog_cases,
            "sets" => moq_mux_fmp4::sets_cases,
            "sizes" => moq_mux_fmp4::sizes_cases,
            "muxer" => moq_mux_fmp4::muxer_cases,
            other => panic!("{other} is new"),
        };
        // A block of its own, so that a sanitizer sees a read past the end.
        let bytes: Box<[u8]> = (0..hex.len() / 2)
            .map(|it| u8::from_str_radix(&hex[2 * it..2 * it + 2], 16).expect("hexadecimal"))
            .collect();
        assert_eq!(function(&bytes).to_string(), answer, "{line}");
    }
}
