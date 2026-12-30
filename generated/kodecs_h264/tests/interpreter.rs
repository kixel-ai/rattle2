//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote, and those of the real `kodecs-h264`, which
//! `just record` did.

const CASES: &str = include_str!("../../../rattle/kodecs_h264/mir/cases.txt");

#[test]
fn stream_cases() {
    record::each_set!(kodecs_h264, || {
        record::replay(CASES, "stream_cases", kodecs_h264::stream_cases);
    });
}

#[test]
#[cfg_attr(miri, ignore = "it runs nothing of the crate")]
fn no_other_function_has_cases() {
    record::has_only(CASES, &["stream_cases", "stream"]);
}
