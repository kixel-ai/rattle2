//! The [`model`] of two endpoints with one track, and what else its broadcast may have.
//!
//! Only in release builds, as it takes 7 times as long in debug.
#![cfg(all(not(debug_assertions), not(miri), target_pointer_width = "64"))]
#![expect(
    clippy::result_large_err,
    reason = "an error has the trace that a failure prints"
)]

#[expect(dead_code, reason = "the other programs use the rest")]
mod model;
#[path = "../../session_scenes.rs"]
mod session_scenes;

use model::*;

#[test]
fn an_unknown_track_is_refused() {
    let scene = Scene {
        is_offered: false,
        later: 0,
        is_setup_late: true,
        ..SCENE
    };
    holds(scene, &[Ended::Refused(UNROUTABLE)]);
}

/// Another broadcast of the path is newer, and has a track of that name or of another. A subscriber that names the older one
/// gets just that.
const NAMED: Scene = Scene {
    names: Some("a"),
    rival: Some("v"),
    later: 0,
    ..SCENE
};

/// Without that track, a TRACK that names nobody is refused.
const LACKS: Scene = Scene {
    rival: Some("w"),
    ..NAMED
};

#[test]
fn a_subscriber_gets_the_broadcast_that_it_names() {
    for scene in [NAMED, LACKS] {
        holds(scene, &[Ended::Complete]);
    }
}

#[test]
fn no_other_broadcast_stands_in_for_an_unknown_one() {
    let scene = Scene {
        is_offered: false,
        ..NAMED
    };
    holds(scene, &[Ended::Refused(UNROUTABLE)]);
}

/// The subscription ends with it or fails, and never goes over to the other one.
#[test]
fn no_other_broadcast_takes_over_from_one_that_ends() {
    let scene = Scene {
        closes: true,
        ..NAMED
    };
    holds(scene, &[Ended::Complete, Ended::Refused(UNROUTABLE)]);
}

#[test]
fn a_lost_answer_is_found() {
    let error = live(Scene {
        bug: Bug::LostAnswer,
        ..SCENE
    })
    .expect_err("the bug passes");
    assert_eq!(error.rule(), Some(NOTHING_SAID), "{error}");
}

/// Without the identity, the publisher chooses the newer broadcast, or one that hasn't the track.
#[test]
fn a_lost_identity_is_found() {
    for (scene, rule) in [
        (NAMED, OTHER_GIVEN),
        (LACKS, "it was refused for no reason"),
    ] {
        let error = live(Scene {
            bug: Bug::Unnamed,
            ..scene
        })
        .expect_err("the bug passes");
        assert_eq!(error.rule(), Some(rule), "{error}");
    }
}

/// A reset may overtake the GROUP, and then the subscriber can't tell what it lost.
#[test]
fn an_early_reset_is_found() {
    let error = live(Scene {
        bug: Bug::EarlyReset,
        ..SCENE
    })
    .expect_err("the bug passes");
    assert_eq!(error.rule(), Some(NOTHING_SAID), "{error}");
}
