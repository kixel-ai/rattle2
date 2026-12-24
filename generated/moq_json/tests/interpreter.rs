//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote.

/// Runs each script, and gives how many there were.
fn compare(answers: &str, run: impl Fn(&[u8]) -> u64) -> usize {
    let cases = include_str!("../../../rattle/moq_json/mir/cases.txt");
    assert_eq!(cases.lines().count(), answers.lines().count());
    for (index, (case, answer)) in cases.lines().zip(answers.lines()).enumerate() {
        // Miri would take hours for all.
        if cfg!(miri) && (index % 14 != 0 || case.len() > 2 * 600) {
            continue;
        }
        // In a block of its own, so that a sanitizer sees a read past the end.
        let bytes: Box<[u8]> = (0..case.len() / 2)
            .map(|it| u8::from_str_radix(&case[2 * it..2 * it + 2], 16).expect("hexadecimal"))
            .collect();
        assert_eq!(run(&bytes).to_string(), answer, "{case}");
    }
    answers.lines().filter(|it| *it != "0").count()
}

#[test]
fn frames_cases() {
    let answers = include_str!("../../../rattle/moq_json/mir/frames_cases.txt");
    assert!(compare(answers, moq_json::frames_cases) > 700);
}

#[test]
fn window_cases() {
    let answers = include_str!("../../../rattle/moq_json/mir/window_cases.txt");
    assert!(compare(answers, moq_json::window_cases) > 400);
}
