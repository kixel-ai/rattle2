//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote.

#[test]
fn queue_cases() {
    let cases = include_str!("../../../rattle/moq_priority/mir/cases.txt");
    let answers = include_str!("../../../rattle/moq_priority/mir/queue_cases.txt");
    assert_eq!(cases.lines().count(), answers.lines().count());
    for (case, answer) in cases.lines().zip(answers.lines()) {
        let bytes: Vec<u8> = (0..case.len() / 2)
            .map(|it| u8::from_str_radix(&case[2 * it..2 * it + 2], 16).expect("hexadecimal"))
            .collect();
        assert_eq!(
            moq_priority::queue_cases(&bytes).to_string(),
            answer,
            "{case}"
        );
    }
}
