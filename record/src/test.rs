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

#[test]
fn profile_counters_can_be_absent_or_updated() {
    use std::sync::atomic::{AtomicU64, Ordering};
    let counters = [AtomicU64::new(3), AtomicU64::new(7)];
    let bounds = counters.as_ptr_range();
    let start = bounds.start.cast();
    // SAFETY: the empty ranges use no memory. The other range is the live atomic array above.
    let all = unsafe {
        assert!(cases::counters::range(std::ptr::null(), std::ptr::null()).is_empty());
        assert!(cases::counters::range(start, start).is_empty());
        cases::counters::range(start, bounds.end.cast())
    };
    assert_eq!(all.len(), 2);
    std::thread::scope(|scope| {
        scope.spawn(|| counters[1].fetch_add(1, Ordering::Relaxed));
        assert!(matches!(all[1].load(Ordering::Relaxed), 7 | 8));
    });
    assert_eq!(all[0].load(Ordering::Relaxed), 3);
    assert_eq!(all[1].load(Ordering::Relaxed), 8);
}
