//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote.

#[test]
fn frames_cases() {
    let cases = include_str!("../../../rattle/moq_json/mir/cases.txt");
    let answers = include_str!("../../../rattle/moq_json/mir/frames_cases.txt");
    assert_eq!(cases.lines().count(), answers.lines().count());
    assert!(answers.lines().count() > 700);
    for (index, (case, answer)) in cases.lines().zip(answers.lines()).enumerate() {
        // Miri would take hours for all.
        if cfg!(miri) && (index % 14 != 0 || case.len() > 2 * 600) {
            continue;
        }
        // In a block of its own, so that a sanitizer sees a read past the end.
        let bytes: Box<[u8]> = (0..case.len() / 2)
            .map(|it| u8::from_str_radix(&case[2 * it..2 * it + 2], 16).expect("hexadecimal"))
            .collect();
        assert_eq!(moq_json::frames_cases(&bytes).to_string(), answer, "{case}");
    }
}
