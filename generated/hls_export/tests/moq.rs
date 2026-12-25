//! Compares the translation with the answers of moq-hls, which `just record hls_export` wrote.

const RECORDED: &str = include_str!("../../../rattle/hls_export/moq.txt");

/// In a block of its own, so that a sanitizer sees a read past the end.
fn bytes(hex: &str) -> Box<[u8]> {
    (0..hex.len() / 2)
        .map(|it| u8::from_str_radix(&hex[2 * it..2 * it + 2], 16).expect("hexadecimal"))
        .collect()
}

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
            "low_latency" => hls_export::low_latency_cases,
            "master" => hls_export::master_cases,
            "media" => hls_export::media_cases,
            "mpd" => hls_export::mpd_cases,
            "replace" => hls_export::replace_cases,
            other => panic!("{other} is new"),
        };
        assert_eq!(function(&bytes(hex)).to_string(), answer, "{line}");
    }
}

/// A short script whose playlists have parts, so that Miri runs it too: the others with parts are long.
#[test]
fn moq_hls_agrees_about_parts() {
    let hex = "2dbc2d5568cd7ba00500d8000000c5010d398700d8000000b80001223aa002057c6ee4000f22a400d8000000e0000fd15a8300007c0da9c70f7cc700d8000000a70111226b00d800ff6a0099f93399";
    let script = bytes(hex);
    if !cfg!(miri) {
        let output = hls_export::low_latency(&script);
        let text = String::from_utf8_lossy(&output);
        for tag in ["#EXT-X-PART:", "#EXT-X-PRELOAD-HINT:", "#EXT-X-SKIP:"] {
            assert!(text.contains(tag), "no playlist has {tag}");
        }
    }
    let answer = hls_export::low_latency_cases(&script).to_string();
    let mut lines = RECORDED
        .lines()
        .filter_map(|it| it.strip_prefix("low_latency "));
    let recorded = lines.find_map(|it| it.strip_prefix(hex)?.strip_prefix(' '));
    assert_eq!(Some(answer.as_str()), recorded);
}
