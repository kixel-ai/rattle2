//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote.

fn agrees(answers: &str, run: fn(&[u8]) -> u64) {
    let cases = include_str!("../../../rattle/worker/mir/cases.txt");
    assert_eq!(cases.lines().count(), 206);
    assert_eq!(answers.lines().count(), 206);
    for (case, answer) in cases.lines().zip(answers.lines()) {
        // Miri would take hours for the long ones.
        if cfg!(miri) && case.len() > 2 * 24 {
            continue;
        }
        let bytes: Vec<u8> = (0..case.len() / 2)
            .map(|it| u8::from_str_radix(&case[2 * it..2 * it + 2], 16).expect("hexadecimal"))
            .collect();
        // It is 0 if a cell or a reader got a wrong byte, a group is out of order, or one is lost for no reason.
        assert_ne!(answer, "0", "{case}");
        assert_eq!(run(&bytes).to_string(), answer, "{case}");
    }
}

#[test]
fn worker_cases() {
    agrees(
        include_str!("../../../rattle/worker/mir/worker_cases.txt"),
        worker::worker_cases,
    );
}

#[test]
fn quiet_cases() {
    agrees(
        include_str!("../../../rattle/worker/mir/quiet_cases.txt"),
        worker::quiet_cases,
    );
}
