use super::*;

const CASES: &str = "f 01 1 oracle\nf_cases  0\nf_cases 0102 3\nf_cases ff\n";

fn sum(bytes: &[u8]) -> u64 {
    bytes.iter().copied().map(u64::from).sum()
}

#[test]
fn a_function_has_its_own_cases() {
    let own: Vec<_> = cases(CASES, "f").collect();
    assert_eq!(own.len(), 1);
    assert_eq!((&*own[0].input, own[0].answer), (&[1][..], "1"));
    assert_eq!(own[0].line, "f 01 1 oracle");
    replay(CASES, "f", sum);
    let two = CASES.rsplit_once("f_cases").unwrap().0;
    replay(two, "f_cases", sum);
}

#[test]
#[should_panic(expected = "yet to answer `f_cases ff`")]
fn a_case_without_an_answer_fails() {
    replay(CASES, "f_cases", sum);
}

#[test]
#[should_panic(expected = "f 01 1 oracle")]
fn another_answer_fails() {
    replay(CASES, "f", |_| 2);
}

#[test]
#[should_panic(expected = "g has no case")]
fn a_function_without_a_case_fails() {
    replay(CASES, "g", sum);
}

#[test]
#[should_panic(expected = "no test replays its cases")]
fn a_case_that_no_test_replays_fails() {
    has_only(CASES, &["f"]);
}
