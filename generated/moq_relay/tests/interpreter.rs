//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote.

/// On each case, in a block of its own so that a sanitizer sees a read past the end.
#[track_caller]
fn agrees(answers: &'static str, list: &str, function: fn(&[u8]) -> u64) {
    let cases = include_str!("../../../rattle/moq_relay/mir/cases.txt");
    for [case, answer] in chosen::lines(list, &[[cases, answers]], |it| ("", it[0].len())) {
        let bytes: Box<[u8]> = (0..case.len() / 2)
            .map(|it| u8::from_str_radix(&case[2 * it..2 * it + 2], 16).expect("hexadecimal"))
            .collect();
        assert_eq!(function(&bytes).to_string(), answer, "{case}");
    }
}

macro_rules! agree {
    ($($name:ident)*) => {$(
        #[test]
        fn $name() {
            let answers = include_str!(concat!("../../../rattle/moq_relay/mir/", stringify!($name), ".txt"));
            let list = include_str!(concat!("miri/", stringify!($name), ".txt"));
            agrees(answers, list, moq_relay::$name);
        }
    )*};
}

agree! {
    drain_cases giver_cases taker_cases link_cases phases_cases dial_cases
}
