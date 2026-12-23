//! Compares the translation with the answers of Rattle's interpreter, which `rattle/mir.sh` wrote.

/// On each case, in a block of its own so that a sanitizer sees a read past the end.
#[track_caller]
fn agrees(answers: &str, function: fn(&[u8]) -> u64) {
    let cases = include_str!("../../../rattle/kodecs_rtmp_wire/mir/cases.txt");
    assert_eq!(cases.lines().count(), answers.lines().count());
    assert!(answers.lines().count() > 250);
    for (index, (case, answer)) in cases.lines().zip(answers.lines()).enumerate() {
        // Miri would take hours for all.
        if cfg!(miri) && (index % 12 != 0 || case.len() > 2 * 400) {
            continue;
        }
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
            let answers = include_str!(concat!("../../../rattle/kodecs_rtmp_wire/mir/", stringify!($name), ".txt"));
            agrees(answers, kodecs_rtmp_wire::$name);
        }
    )*};
}

agree! { amf0_cases handshake_cases chunks_cases serializer_cases }
