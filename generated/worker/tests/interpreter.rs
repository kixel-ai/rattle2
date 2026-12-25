//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote.

const CASES: &str = include_str!("../../../rattle/worker/mir/cases.txt");

record::agree! { CASES, worker: worker_cases quiet_cases }

/// It is 0 if a cell or a reader got a wrong byte, a group is out of order, or one is lost for no reason.
#[test]
fn nothing_is_lost() {
    for function in ["worker_cases", "quiet_cases"] {
        let lost = record::cases(CASES, function).find(|it| it.answer == "0");
        assert_eq!(lost, None);
    }
}
