//! Compares this crate with the answers of moq-json, which `just record moq_json moq_json_window` wrote.

mod steps;

use serde_json::Value;

/// Runs each recorded script.
fn compare(recorded: &str, run: impl Fn(&Value) -> Vec<Value>) {
    let mut count = 0;
    for (index, line) in recorded.lines().enumerate() {
        // Miri would take hours for all.
        if cfg!(miri) && (index % 40 != 0 || line.len() > 300) {
            continue;
        }
        let (hash, script) = line.split_once(' ').expect("a hash and a script");
        let answers = run(&serde_json::from_str(script).expect("a script"));
        assert_eq!(
            steps::hash(&answers).to_string(),
            hash,
            "{script}: {answers:?}"
        );
        count += 1;
    }
    assert!(count >= if cfg!(miri) { 1 } else { 500 }, "{count}");
}

#[test]
fn json_moq() {
    compare(
        include_str!("../../rattle/moq_json/moq.txt"),
        steps::run::<steps::Port>,
    );
}

#[test]
fn json_moq_window() {
    compare(
        include_str!("../../rattle/moq_json_window/moq.txt"),
        steps::window::run::<steps::Port>,
    );
}
