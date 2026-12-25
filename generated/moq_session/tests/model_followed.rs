//! The [`model`] of two endpoints, one of which follows a track for its readers.
//!
//! Only in release builds, as it takes 7 times as long in debug.
#![cfg(all(not(debug_assertions), not(miri), target_pointer_width = "64"))]
#![expect(
    clippy::result_large_err,
    reason = "an error has the trace that a failure prints"
)]

#[expect(dead_code, reason = "the other programs use the rest")]
mod model;

use model::*;

/// One reader of all.
const FOLLOWED: Scene = Scene {
    is_followed: true,
    says: [&[], &[Say::Come(Wants::All)]],
    ..SCENE
};

/// All groups are there from the start, and the track is over.
const STILL: Scene = Scene {
    before: 2,
    later: 0,
    is_over: true,
    ..FOLLOWED
};

fn says(says: &'static [Say], scene: Scene) -> Scene {
    Scene {
        says: [&[], says],
        ..scene
    }
}

fn all_get_theirs(scene: Scene) {
    holds(scene, &[]);
}

fn is_found(scene: Scene, rule: &str) {
    let error = live(scene).expect_err("it has a bug").to_string();
    assert!(error.contains(rule), "{error}");
}

#[test]
fn a_reader_gets_all() {
    all_get_theirs(FOLLOWED);
}

#[test]
fn a_second_reader_gets_all() {
    let these = &[Say::Come(Wants::Newest), Say::Come(Wants::All)];
    all_get_theirs(says(these, STILL));
}

#[test]
fn a_reader_can_want_more() {
    let these = &[Say::Come(Wants::First), Say::Change(0, Some(Wants::All))];
    all_get_theirs(says(these, STILL));
}

/// While it changes its mind, what it wants may be on its way already.
#[test]
fn a_reader_can_come_and_go() {
    let these = &[
        Say::Come(Wants::All),
        Say::Change(0, None),
        Say::Change(0, Some(Wants::All)),
    ];
    let scene = Scene { before: 1, ..STILL };
    all_get_theirs(says(these, scene));
}

#[test]
fn a_reader_can_leave_another() {
    let these = &[
        Say::Come(Wants::First),
        Say::Come(Wants::Newest),
        Say::Rid(0),
    ];
    all_get_theirs(says(these, STILL));
}

/// Each group may come twice, in any order, and whichever subscription ends first takes nothing from the other.
#[test]
#[ignore = "takes 500 CPU-seconds for 2.7 million states, more than `snek test` lets a program have"]
fn a_subscription_by_hand_can_feed_it_too() {
    for these in [
        &[Say::Also, Say::Come(Wants::All)],
        &[Say::Come(Wants::All), Say::Also],
    ] {
        all_get_theirs(says(these, Scene { before: 1, ..STILL }));
    }
}

#[test]
fn few_streams_stop_no_reader() {
    let scene = Scene {
        streams: FEW.streams,
        at_once: FEW.at_once,
        before: 3,
        ..STILL
    };
    let these = &[Say::Come(Wants::First), Say::Come(Wants::All)];
    all_get_theirs(says(these, scene));
}

#[test]
fn a_lost_answer_is_found() {
    is_found(
        Scene {
            bug: Bug::LostAnswer,
            ..FOLLOWED
        },
        WAITS,
    );
}
