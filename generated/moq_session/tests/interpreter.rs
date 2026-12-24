//! Compares the translation with the answers of Rattle's interpreter, which `rattle/mir.sh` wrote.

/// On each case, in a block of its own so that a sanitizer sees a read past the end.
#[track_caller]
fn agrees(answers: &str, function: fn(&[u8]) -> u64) {
    let cases = include_str!("../../../rattle/moq_session/mir/cases.txt");
    assert_eq!(cases.lines().count(), answers.lines().count());
    assert!(answers.lines().count() > 100);
    for (index, (case, answer)) in cases.lines().zip(answers.lines()).enumerate() {
        // Miri would take hours for all.
        if cfg!(miri) && (index % 24 != 0 || case.len() > 2 * 60) {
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
            let answers = include_str!(concat!("../../../rattle/moq_session/mir/", stringify!($name), ".txt"));
            agrees(answers, moq_session::$name);
        }
    )*};
}

agree! {
    pair_cases peer_cases life_cases
}

/// Random bytes, whose count is below `most`.
fn scripts(seed: u64, most: u64, mut each: impl FnMut(&[u8])) {
    let mut state = seed;
    let mut next = || {
        // SplitMix64
        state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut it = state;
        it = (it ^ (it >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        it = (it ^ (it >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        it ^ (it >> 31)
    };
    let count = std::env::var("SCRIPTS").map_or(5000, |it| it.parse().expect("a number"));
    for _ in 0..count {
        let len = next() % most;
        let script: Vec<u8> = (0..len).map(|_| next() as u8).collect();
        each(&script);
    }
}

/// Random scripts, which end with 0 if an endpoint is stuck, breaks a rule or gives a wrong byte. Most have so few streams that
/// groups wait for each other.
#[test]
#[cfg_attr(miri, ignore = "the recorded cases are enough")]
fn any_script_comes_to_rest() {
    scripts(11, 300, |script| {
        assert_ne!(moq_session::pair_cases(script), 0, "{script:?}");
    });
}

/// The same with time that passes, tokens, rights that end, estimates and a GOAWAY. A failure also means that a byte of the track went
/// to a peer that may not have it, that something is due in the past, or that the session ended too early or too late.
#[test]
#[cfg_attr(miri, ignore = "the recorded cases are enough")]
fn any_life_comes_to_rest() {
    scripts(12, 300, |script| {
        let hash = moq_session::life_cases(script);
        // Less says which `return` of `life.rt` it was.
        assert!(hash >= 100, "{hash} from {script:?}");
    });
}
