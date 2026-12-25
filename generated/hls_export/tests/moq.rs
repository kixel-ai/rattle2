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
            "request" => hls_export::request_cases,
            other => panic!("{other} is new"),
        };
        assert_eq!(function(&bytes(hex)).to_string(), answer, "{line}");
    }
}

/// Compares a script that Miri runs too, as the others of its kind are long.
#[track_caller]
fn agrees(kind: &str, hex: &str, function: fn(&[u8]) -> u64) {
    let answer = function(&bytes(hex)).to_string();
    let mut lines = RECORDED.lines().map(|it| it.split(' ').collect::<Vec<_>>());
    let recorded = lines.find(|it| it[..2] == [kind, hex]);
    assert_eq!(recorded, Some(vec![kind, hex, &answer]));
}

#[test]
fn moq_hls_agrees_about_parts() {
    let hex = "efc511ef0779d61101004e000031169800000202ee004e00000016601300000301004e000000a1000f22fb004e0000008800112258004e00000016900000030816d5f90000010b8d517fc5";
    if !cfg!(miri) {
        let output = hls_export::low_latency(&bytes(hex));
        let text = String::from_utf8_lossy(&output);
        for tag in ["#EXT-X-PART:", "#EXT-X-PRELOAD-HINT:", "#EXT-X-SKIP:"] {
            assert!(text.contains(tag), "no playlist has {tag}");
        }
    }
    agrees("low_latency", hex, hls_export::low_latency_cases);
}

/// It reads 23 segments of two tracks, and then hears that there are no more.
#[test]
fn moq_hls_agrees_about_a_recording() {
    let hex = "efff30ff309eb09e1c080000f600000000f600001100f600000000f6000000160c0000000500f600004100f600007100f600000000f6000000f032ea28";
    agrees("replace", hex, hls_export::replace_cases);
}
