//! Compares the translation with the answers of Rattle's interpreter, which `rattle/mir.sh` wrote.

#[test]
fn worker_cases() {
    let cases = include_str!("../../../rattle/worker/mir/cases.txt");
    let answers = include_str!("../../../rattle/worker/mir/worker_cases.txt");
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
        // It is 0 if a reader got a wrong byte, a group out of order, or not the last one.
        assert_ne!(answer, "0", "{case}");
        assert_eq!(worker::worker_cases(&bytes).to_string(), answer, "{case}");
    }
}
