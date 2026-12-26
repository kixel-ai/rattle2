//! What two of moq-hls's answers have, which `interpreter.rs` compares with ours.

const CASES: &str = include_str!("../../../rattle/hls_export/mir/cases.txt");

/// The case with this input, which `rattle/hls_export/cases.py` keeps, and which moq-hls answered.
#[track_caller]
fn case(function: &str, hex: &str) -> record::Case<'static> {
    let start = format!("{function} {hex} ");
    let mut cases = record::every(CASES, function);
    let case = cases.find(|it| it.line.starts_with(&start));
    let case = case.expect("a recorded script");
    assert!(case.line.ends_with(" oracle"));
    case
}

#[test]
fn a_playlist_has_parts() {
    let hex = "efc511ef0779d61101004e000031169800000202ee004e00000016601300000301004e000000a1000f22fb004e0000008800112258004e00000016900000030816d5f90000010b8d517fc5";
    let case = case("low_latency_cases", hex);
    let output = hls_export::low_latency(&case.input);
    let text = String::from_utf8_lossy(&output);
    for tag in ["#EXT-X-PART:", "#EXT-X-PRELOAD-HINT:", "#EXT-X-SKIP:"] {
        assert!(text.contains(tag), "no playlist has {tag}");
    }
}

/// It reads 23 segments of two tracks, and then hears that there are no more.
#[test]
fn a_whole_recording_is_replaced() {
    let hex = "efff30ff309eb09e1c080000f600000000f600001100f600000000f6000000160c0000000500f600004100f600007100f600000000f6000000f032ea28";
    case("replace_cases", hex);
}
