//! Compares this crate with the answers of moq-json, which `just json-record` wrote.

#[path = "../../parity/json/src/steps.rs"]
mod steps;

#[test]
fn json_moq() {
    let recorded = include_str!("../../rattle/moq_json/moq.txt");
    let mut count = 0;
    for (index, line) in recorded.lines().enumerate() {
        // Miri would take hours for all.
        if cfg!(miri) && (index % 40 != 0 || line.len() > 300) {
            continue;
        }
        let (hash, script) = line.split_once(' ').expect("a hash and a script");
        let answers = steps::run::<steps::Port>(&serde_json::from_str(script).expect("a script"));
        assert_eq!(
            steps::hash(&answers).to_string(),
            hash,
            "{script}: {answers:?}"
        );
        count += 1;
    }
    assert!(count >= if cfg!(miri) { 1 } else { 500 }, "{count}");
}
