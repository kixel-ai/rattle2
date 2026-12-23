//! Compares what `just prove` recorded of our stand-ins with the real crates.

const RECORDED: &str = include_str!("../stand_ins.txt");

#[test]
fn stand_ins_match() {
    let recorded: Vec<(&str, &str)> = RECORDED
        .lines()
        .map(|line| line.split_once(" = ").expect("a line without an answer"))
        .collect();
    let calls: Vec<&str> = recorded.iter().map(|&(call, _)| call).collect();
    assert_eq!(
        calls,
        parity::calls(),
        "the calls changed since `just prove` ran"
    );
    for (call, answer) in recorded {
        assert_eq!(answer, parity::answer(call), "for `{call}`");
    }
}
