//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote, and those of moq-webrtc, which
//! `just record` did.

const CASES: &str = include_str!("../../../rattle/moq_webrtc/mir/cases.txt");

record::agree! { CASES, moq_webrtc: mux_cases paths_cases driver_cases answer_cases history_cases egress_cases payload_cases sdp_cases codec_cases }
