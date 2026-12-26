//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote.

const CASES: &str = include_str!("../../../rattle/moq_ietf_session/mir/cases.txt");

record::agree! { CASES, moq_ietf_session: pair_cases peer_cases request_cases }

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

#[test]
fn request_limits_are_preserved() {
    assert_eq!(moq_ietf_session::request_cases(&[0]), 100);
    assert_eq!(moq_ietf_session::request_cases(&[1]), 100);
}
