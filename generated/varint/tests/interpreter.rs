//! Compares the translation with the answers of Rattle's interpreter, which `rattle/mir.sh` wrote.

const CASES: &str = include_str!("../../../rattle/varint/mir/cases.txt");

/// On each case, in a block of its own so that a sanitizer sees a read past the end.
#[track_caller]
fn agrees(answers: &str, function: impl Fn(&[u8]) -> u64) {
    assert_eq!(CASES.lines().count(), 531);
    assert_eq!(answers.lines().count(), 531);
    for (case, answer) in CASES.lines().zip(answers.lines()) {
        let bytes: Box<[u8]> = (0..case.len() / 2)
            .map(|it| u8::from_str_radix(&case[2 * it..2 * it + 2], 16).expect("hexadecimal"))
            .collect();
        assert_eq!(function(&bytes).to_string(), answer, "{case}");
    }
}

#[test]
fn reads() {
    agrees(
        include_str!("../../../rattle/varint/mir/value.txt"),
        varint::value,
    );
    agrees(
        include_str!("../../../rattle/varint/mir/rest.txt"),
        varint::rest,
    );
}

#[test]
fn writes() {
    agrees(
        include_str!("../../../rattle/varint/mir/size.txt"),
        varint::size,
    );
    agrees(
        include_str!("../../../rattle/varint/mir/written.txt"),
        varint::written,
    );
}
