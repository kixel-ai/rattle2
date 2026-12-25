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
    pair_cases / 24 peer_cases / 24 announce_cases / 120 life_cases / 24 list_cases / 48 frame_cases / 48 serve_cases / 48 time_cases / 48 feed_cases / 24 follow_cases / 24
}

/// Fewer with debug checks, where all of them come close to the CPU time that `snek test` lets a test binary have.
const COUNT: u32 = if cfg!(debug_assertions) { 1000 } else { 5000 };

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

/// Random scripts, which end with 0 if an endpoint is stuck, breaks a rule or gives a wrong byte. Most have so few streams that
/// groups wait for each other.
#[test]
#[cfg_attr(miri, ignore = "the recorded cases are enough")]
fn any_script_comes_to_rest() {
    scripts(11, COUNT, 300, |script| {
        assert_ne!(moq_session::pair_cases(script), 0, "{script:?}");
    });
}

/// The same of announcements, while the rights of both ends change. In debug, each takes 30 times as long. A failure also means
/// that an end shows a wrong broadcast, or one that its rights don't cover.
#[test]
#[cfg_attr(miri, ignore = "the recorded cases are enough")]
fn any_announcement_comes_to_rest() {
    let count = if cfg!(debug_assertions) { 300 } else { COUNT };
    scripts(13, count, 300, |script| {
        assert_ne!(moq_session::announce_cases(script), 0, "{script:?}");
    });
}

/// The same with time that passes, tokens, rights that end, estimates and a GOAWAY. A failure also means that a byte of the track went
/// to a peer that may not have it, that something is due in the past, or that the session ended too early or too late.
#[test]
#[cfg_attr(miri, ignore = "the recorded cases are enough")]
fn any_life_comes_to_rest() {
    scripts(12, COUNT, 300, |script| {
        let hash = moq_session::life_cases(script);
        // Less says which `return` of `life.rt` it was.
        assert!(hash >= 100, "{hash} from {script:?}");
    });
}

/// Random tracks that come, finish and go, of broadcasts that do too. A failure also means that a listing isn't what its broadcast
/// has in the end, says a track twice or one that isn't there, or ended for no reason.
#[test]
#[cfg_attr(miri, ignore = "the recorded cases are enough")]
fn any_listing_comes_to_rest() {
    scripts(14, COUNT, 500, |script| {
        assert_ne!(moq_session::list_cases(script), 0, "{script:?}");
    });
}

/// The same of one track of any kind: with times or not, compressed or not, with payloads or headers alone. A failure also means that a
/// frame came that was never written, or with another time, size or byte, or that one is missing that wasn't too old.
#[test]
#[cfg_attr(miri, ignore = "the recorded cases are enough")]
fn any_frames_arrive_as_they_were_written() {
    scripts(14, COUNT, 400, |script| {
        let hash = moq_session::frame_cases(script);
        assert!(hash >= 100, "{hash} from {script:?}");
    });
}

/// A long group on a timed track, whose stream ends after those of up to 120 later ones, while the messages that no group is
/// between them are still on their way.
#[test]
#[cfg_attr(miri, ignore = "takes too long")]
fn a_slow_group_outlives_many_that_follow() {
    for steps in 80..130 {
        let mut script = vec![2, 0, 0, 0, 0, 2, 200, 2, 200, 2, 200];
        script.resize(2 * steps, 0);
        let hash = moq_session::frame_cases(&script);
        assert!(hash >= 100, "{hash} after {steps} steps");
    }
}

/// Random datagrams that get lost, repeated and swapped, while the rights to them come and go, and so do their subscriptions. A failure
/// also means that one came that wasn't sent so or not yet due, that one left without a right, or that a subscription doesn't end
/// with its track.
#[test]
#[cfg_attr(miri, ignore = "the recorded cases are enough")]
fn any_feed_comes_to_rest() {
    scripts(15, COUNT, 400, |script| {
        let hash = moq_session::feed_cases(script);
        // Less says which `return` of `feeding.rt` it was.
        assert!(hash >= 100, "{hash} from {script:?}");
    });
}

/// A peer that does anything with a track that this side follows, for readers that come, change and leave. A failure also means that
/// something of it is kept once all of them left.
#[test]
#[cfg_attr(miri, ignore = "the recorded cases are enough")]
fn anything_can_be_followed() {
    let count = if cfg!(debug_assertions) { 1000 } else { COUNT };
    scripts(16, count, 400, |script| {
        let hash = moq_session::follow_cases(script);
        // Less says which `return` of `following.rt` it was.
        assert!(hash >= 100, "{hash} from {script:?}");
    });
}
