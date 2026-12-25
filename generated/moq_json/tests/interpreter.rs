//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote.

const CASES: &str = include_str!("../../../rattle/moq_json/mir/cases.txt");

record::agree! { CASES, moq_json: frames_cases window_cases }

/// A script that ends early answers 0.
#[test]
fn most_scripts_are_whole() {
    for function in ["frames_cases", "window_cases"] {
        let (cut, whole): (Vec<_>, Vec<_>) =
            record::cases(CASES, function).partition(|it| it.answer == "0");
        assert!(whole.len() > cut.len(), "{function}");
    }
}
