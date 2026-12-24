//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote.

/// On each case, in a block of its own so that a sanitizer sees a read past the end.
#[test]
fn stream_cases() {
    let cases = include_str!("../../../rattle/kodecs_h264/mir/cases.txt");
    let answers = include_str!("../../../rattle/kodecs_h264/mir/stream_cases.txt");
    assert_eq!(cases.lines().count(), answers.lines().count());
    assert!(answers.lines().count() > 100);
    for (index, (case, answer)) in cases.lines().zip(answers.lines()).enumerate() {
        // Miri would take hours for all.
        if cfg!(miri) && (index % 8 != 0 || case.len() > 2 * 400) {
            continue;
        }
        let bytes: Box<[u8]> = (0..case.len() / 2)
            .map(|it| u8::from_str_radix(&case[2 * it..2 * it + 2], 16).expect("hexadecimal"))
            .collect();
        assert_eq!(
            kodecs_h264::stream_cases(&bytes).to_string(),
            answer,
            "{case}"
        );
    }
}
