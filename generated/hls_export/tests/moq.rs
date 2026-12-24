//! Compares the translation with the answers of moq-hls, which `just record hls_export` wrote.

const RECORDED: &str = include_str!("../../../rattle/hls_export/moq.txt");

#[test]
fn moq_hls_agrees() {
    // Miri would take hours for all.
    let lines = RECORDED.lines().enumerate();
    for (_, line) in lines.filter(|(index, it)| !cfg!(miri) || index % 40 == 5 && it.len() < 200) {
        let mut parts = line.split(' ');
        let mut part = || parts.next().expect("three parts");
        let (target, hex, answer) = (part(), part(), part());
        let function = match target {
            "export" => hls_export::export_cases,
            "grid" => hls_export::grid_cases,
            "master" => hls_export::master_cases,
            "media" => hls_export::media_cases,
            "mpd" => hls_export::mpd_cases,
            "replace" => hls_export::replace_cases,
            other => panic!("{other} is new"),
        };
        // A block of its own, so that a sanitizer sees a read past the end.
        let bytes: Box<[u8]> = (0..hex.len() / 2)
            .map(|it| u8::from_str_radix(&hex[2 * it..2 * it + 2], 16).expect("hexadecimal"))
            .collect();
        assert_eq!(function(&bytes).to_string(), answer, "{line}");
    }
}
