//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote.

#[test]
fn replayed() {
    let cases = include_str!("../../../rattle/snek_standing/mir/cases.txt");
    let answers = include_str!("../../../rattle/snek_standing/mir/replayed.txt");
    assert_eq!(cases.lines().count(), answers.lines().count());
    for (index, (case, answer)) in cases.lines().zip(answers.lines()).enumerate() {
        // Miri takes seconds for each.
        if cfg!(miri) && index % 30 != 0 {
            continue;
        }
        let bytes: Vec<u8> = (0..case.len() / 2)
            .map(|it| u8::from_str_radix(&case[2 * it..2 * it + 2], 16).expect("hexadecimal"))
            .collect();
        assert_eq!(
            snek_standing::replayed(&bytes).to_string(),
            answer,
            "{case}"
        );
    }
}
