//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote.

/// On each case, in a block of its own so that a sanitizer sees a read past the end.
#[track_caller]
fn agrees(answers: &'static str, list: &str, function: fn(&[u8]) -> u64) {
    let cases = include_str!("../../../rattle/moq_mux_fmp4/mir/cases.txt");
    for [case, answer] in chosen::lines(list, &[[cases, answers]], |it| ("", it[0])) {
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
            let answers = include_str!(concat!("../../../rattle/moq_mux_fmp4/mir/", stringify!($name), ".txt"));
            let list = include_str!(concat!("miri/", stringify!($name), ".txt"));
            agrees(answers, list, moq_mux_fmp4::$name);
        }
    )*};
}

agree! {
    write_cases segment_cases remux_cases scale_cases init_cases pass_cases stream_cases catalog_cases
    sets_cases sizes_cases muxer_cases
}
