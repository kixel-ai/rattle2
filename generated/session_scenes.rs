//! The scenes of [`session_model`](session_model.rs) that come to the same end in both sessions. One test program of each has them, so
//! that they run once.

use super::{Ended, FEW, SCENE, Scene, World, holds};

#[test]
fn a_track_comes_whole() {
    holds(SCENE, &[Ended::Complete]);
}

#[test]
fn an_empty_track_ends() {
    let scene = Scene {
        before: 0,
        later: 0,
        is_setup_late: true,
        ..SCENE
    };
    holds(scene, &[Ended::Complete]);
}

/// A lane holds less than a message, so that every sender has to wait for room.
#[test]
fn a_full_lane_stops_nobody() {
    let scene = Scene {
        later: 0,
        room: 9,
        ..SCENE
    };
    holds(scene, &[Ended::Complete]);
}

/// Every group waits for the stream of the one before it.
#[test]
fn few_streams_stop_nobody() {
    holds(FEW, &[Ended::Complete]);
}

/// Two groups, of which the subscriber then wants those before `end`. Each is longer than its lane, so the one that has the
/// subscription's stream ends only once the subscriber reads it, and it does so after an answer.
fn updated(end: u64) -> Scene {
    Scene {
        before: 2,
        later: 0,
        is_over: true,
        ends: Some(end),
        size: 70,
        ..FEW
    }
}

/// Nor do they once the subscriber asks for another end, in whatever order both hear of it.
#[test]
fn few_streams_stop_no_update() {
    holds(updated(2), &[Ended::Complete]);
}

#[test]
fn few_streams_stop_no_update_to_less() {
    holds(updated(1), &[Ended::Complete]);
}

/// Here the session has no stream left before the subscription has all that it may.
#[test]
fn a_full_table_stops_no_update() {
    let scene = Scene {
        before: 3,
        later: 0,
        is_over: true,
        ends: Some(3),
        at_once: 32,
        ..FEW
    };
    holds(scene, &[Ended::Complete]);
}

#[test]
fn a_subscriber_can_leave() {
    let scene = Scene {
        leaves: true,
        later: 0,
        ..SCENE
    };
    holds(scene, &[Ended::Complete, Ended::Unsubscribed]);
}

#[test]
fn a_subscriber_can_ask_for_less() {
    let scene = Scene {
        ends: Some(1),
        later: 0,
        ..SCENE
    };
    holds(scene, &[Ended::Complete]);
}

/// The model keeps `klaw`'s own rules, and no two states share a fingerprint.
#[test]
fn the_model_is_sound() {
    let scene = Scene { later: 0, ..SCENE };
    klaw::checker(World::new(scene))
        .audit()
        .exact()
        .check()
        .unwrap_or_else(|error| panic!("{error}"));
}
