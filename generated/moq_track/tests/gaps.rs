//! What a track remembers of groups that a peer left out. `moq-net`'s scripts don't leave out that many.

use moq_track::{Config, Engine};

/// What a cache has in use once each second group came of so many that did.
fn used(count: u64) -> u64 {
    let mut engine = Engine::new(Config::new(64 << 20));
    let track = engine.open_track(None, 0, false).unwrap();
    for index in 0..count {
        let group = engine.begin(track, index * 2).unwrap();
        assert!(engine.finish(group));
    }
    let used = engine.used();
    engine.end();
    used
}

/// What one more group takes that leaves a gap.
fn one_more(count: u64) -> u64 {
    used(count + 1) - used(count)
}

#[test]
#[cfg_attr(miri, ignore = "it takes thousands of groups")]
fn it_keeps_no_more_than_4096_gaps() {
    let gap = 64;
    // The first group leaves none.
    assert_eq!(one_more(4096), one_more(100));
    assert_eq!(one_more(4097), one_more(100) - gap);
    assert_eq!(one_more(5000), one_more(100) - gap);
}
