//! What a subscription forgets that has more groups on record than it tells apart, or that has to free some of it. No script that
//! `moq-net` runs too gets that far.

use moq_track::folded_groups;

/// How many groups it was given, and whether it still gets one that comes to the lowest gap, and to the highest.
#[track_caller]
fn folds(count: u64, freed: u64, lowest: bool, highest: bool) {
    let it = folded_groups(count, freed);
    assert_eq!((it.given, it.lowest, it.highest), (count, lowest, highest));
}

#[test]
fn few_groups_are_all_told_apart() {
    folds(50, 0, true, true);
}

#[test]
fn it_frees_what_it_is_asked_to_from_the_oldest_on() {
    // A run is 112 bytes.
    folds(50, 112, false, true);
    folds(50, 20 * 112, false, true);
    folds(50, u64::MAX, false, false);
}

#[test]
#[cfg_attr(miri, ignore = "it takes thousands of groups")]
fn it_tells_no_more_than_4096_runs_apart() {
    folds(4096, 0, true, true);
    folds(4200, 0, false, true);
}
