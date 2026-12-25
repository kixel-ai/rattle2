//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote, and with those of moq's own `kuic`, which
//! `just record kuic_connection` wrote.

const CASES: &str = include_str!("../../../rattle/kuic_connection/mir/cases.txt");
const ANSWERS: &str = include_str!("../../../rattle/kuic_connection/mir/pair_cases.txt");

fn bytes(case: &str) -> Box<[u8]> {
    (0..case.len() / 2)
        .map(|it| u8::from_str_radix(&case[2 * it..2 * it + 2], 16).expect("hexadecimal"))
        .collect()
}

#[test]
fn pair_cases() {
    for (case, answer) in CASES.lines().zip(ANSWERS.lines()) {
        assert_eq!(kuic_connection::pair_cases(&bytes(case)).to_string(), answer, "{case}");
    }
}
