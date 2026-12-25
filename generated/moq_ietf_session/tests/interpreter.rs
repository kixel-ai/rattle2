//! Compares the translation with the answers of Rattle's interpreter, which `rattle/mir.sh` wrote.

/// On each case, in a block of its own so that a sanitizer sees a read past the end. Miri would take hours for all, so it
/// has only every `every`th.
#[track_caller]
fn agrees(answers: &str, function: fn(&[u8]) -> u64, every: usize) {
    let cases = include_str!("../../../rattle/moq_ietf_session/mir/cases.txt");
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
            let answers = include_str!(concat!("../../../rattle/moq_ietf_session/mir/", stringify!($name), ".txt"));
            agrees(answers, moq_ietf_session::$name, $every);
        }
    )*};
}

agree! {
    pair_cases / 40 peer_cases / 24
}

/// Few in a build without optimizations, for which `snek test` sets the variable.
const COUNT: u32 = if option_env!("SNEK_SMOKE").is_some() {
    25
} else {
    5000
};

/// So many random scripts, whose length is below `most`.
fn scripts(seed: u64, count: u32, most: u64, mut each: impl FnMut(&[u8])) {
    let mut state = seed;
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
        let len = next() % most;
        let script: Vec<u8> = (0..len).map(|_| next() as u8).collect();
        each(&script);
    }
}

/// Random scripts, where less than 100 says what is wrong: an endpoint is stuck, breaks a rule or gives a wrong byte. Most have
/// so few streams that groups wait for each other.
#[test]
#[cfg_attr(miri, ignore = "the recorded cases are enough")]
fn any_script_comes_to_rest() {
    scripts(11, COUNT, 300, |script| {
        let hash = moq_ietf_session::pair_cases(script);
        assert!(hash >= 100, "{hash} from {script:?}");
    });
}

/// Whatever a peer sends, the endpoint comes to rest.
#[test]
#[cfg_attr(miri, ignore = "the recorded cases are enough")]
fn any_peer_is_survived() {
    scripts(12, COUNT, 300, |script| {
        let hash = moq_ietf_session::peer_cases(script);
        assert!(hash >= 100, "{hash} from {script:?}");
    });
}
