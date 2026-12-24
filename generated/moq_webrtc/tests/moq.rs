//! Compares the translation with the answers of moq-webrtc, which `just record moq_webrtc` wrote.

const RECORDED: &str = include_str!("../../../rattle/moq_webrtc/moq.txt");

#[test]
fn moq_webrtc_agrees() {
    // Miri would take hours for all.
    let lines = RECORDED.lines().enumerate();
    for (_, line) in lines.filter(|(index, it)| !cfg!(miri) || index % 24 == 5 && it.len() < 300) {
        let mut parts = line.split(' ');
        let mut part = || parts.next().expect("three parts");
        let (target, hex, answer) = (part(), part(), part());
        let function = match target {
            "mux" => moq_webrtc::mux_cases,
            "paths" => moq_webrtc::paths_cases,
            "driver" => moq_webrtc::driver_cases,
            "answer" => moq_webrtc::answer_cases,
            "history" => moq_webrtc::history_cases,
            "egress" => moq_webrtc::egress_cases,
            "payload" => moq_webrtc::payload_cases,
            "sdp" => moq_webrtc::sdp_cases,
            "codec" => moq_webrtc::codec_cases,
            other => panic!("{other} is new"),
        };
        // A block of its own, so that a sanitizer sees a read past the end.
        let bytes: Box<[u8]> = (0..hex.len() / 2)
            .map(|it| u8::from_str_radix(&hex[2 * it..2 * it + 2], 16).expect("hexadecimal"))
            .collect();
        assert_eq!(function(&bytes).to_string(), answer, "{line}");
    }
}
