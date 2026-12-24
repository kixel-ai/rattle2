//! Compares the translation with the answers of Rattle's interpreter, which `rattle/mir.sh` wrote.

/// On each case, in a block of its own so that a sanitizer sees a read past the end. Miri would take hours for all, so it
/// has only every `every`th.
#[track_caller]
fn agrees(answers: &str, function: fn(&[u8]) -> u64, every: usize) {
    let cases = include_str!("../../../rattle/moq_session/mir/cases.txt");
    assert_eq!(cases.lines().count(), answers.lines().count());
    assert!(answers.lines().count() > 100);
    for (index, (case, answer)) in cases.lines().zip(answers.lines()).enumerate() {
        if cfg!(miri) && (index % every != 0 || case.len() > 2 * 60) {
            continue;
        }
        let bytes: Box<[u8]> = (0..case.len() / 2)
            .map(|it| u8::from_str_radix(&case[2 * it..2 * it + 2], 16).expect("hexadecimal"))
            .collect();
        assert_eq!(function(&bytes).to_string(), answer, "{case}");
    }
}

macro_rules! agree {
    ($($name:ident / $every:literal)*) => {$(
        #[test]
        fn $name() {
            let answers = include_str!(concat!("../../../rattle/moq_session/mir/", stringify!($name), ".txt"));
            agrees(answers, moq_session::$name, $every);
        }
    )*};
}

agree! {
    pair_cases / 24 peer_cases / 24 announce_cases / 120
}

/// Random scripts, which end with 0 if an endpoint is stuck, breaks a rule, gives a wrong byte or shows a wrong broadcast.
fn comes_to_rest(function: fn(&[u8]) -> u64, count: u32) {
    let mut state = 11u64;
    let mut next = || {
        // SplitMix64
        state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut it = state;
        it = (it ^ (it >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        it = (it ^ (it >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        it ^ (it >> 31)
    };
    let count = std::env::var("SCRIPTS").map_or(count, |it| it.parse().expect("a number"));
    for _ in 0..count {
        let len = next() % 300;
        let script: Vec<u8> = (0..len).map(|_| next() as u8).collect();
        assert_ne!(function(&script), 0, "{script:?}");
    }
}

/// Most have so few streams that groups wait for each other.
#[test]
#[cfg_attr(miri, ignore = "the recorded cases are enough")]
fn any_track_comes_to_rest() {
    comes_to_rest(moq_session::pair_cases, 5000);
}

/// In debug, each takes 30 times as long.
#[test]
#[cfg_attr(miri, ignore = "the recorded cases are enough")]
fn any_announcement_comes_to_rest() {
    let count = if cfg!(debug_assertions) { 300 } else { 5000 };
    comes_to_rest(moq_session::announce_cases, count);
}
