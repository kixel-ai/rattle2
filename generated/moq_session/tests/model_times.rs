//! The [`model`] of two endpoints in which time matters: tracks with times, sessions and rights that end, and datagrams.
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

/// A timed track of compressed frames, with holes that nobody waits for: if only a timer got the reader past one, it would never end.
#[test]
fn a_timed_track_comes_whole() {
    let scene = Scene {
        carries: Carries::Timed,
        ..SCENE
    };
    holds(scene, &[Ended::Complete]);
}

#[test]
fn few_streams_stop_no_timed_track() {
    let scene = Scene {
        carries: Carries::Timed,
        ..FEW
    };
    holds(scene, &[Ended::Complete]);
}

#[test]
fn headers_alone_come_whole() {
    let scene = Scene {
        carries: Carries::Headers,
        ..SCENE
    };
    holds(scene, &[Ended::Complete]);
}

/// The subscriber's rights end while its groups are on their way, or before it asked. Whatever comes first, no group is sent
/// after that, and it hears why it gets no more.
#[test]
fn rights_end_at_the_worst_moment() {
    let scene = Scene {
        life: Life::Expires,
        later: 0,
        is_over: true,
        ..SCENE
    };
    holds(scene, &[Ended::Complete, Ended::Refused(UNAUTHORIZED)]);
}

/// So does the time at which a token is presented again.
#[test]
fn a_token_is_presented_again_or_withdrawn() {
    let scene = Scene {
        life: Life::Retries,
        before: 0,
        later: 0,
        is_over: true,
        ..SCENE
    };
    holds(scene, &[Ended::Complete, Ended::Refused(UNAUTHORIZED)]);
}

#[test]
fn a_publisher_drains_in_time() {
    let scene = Scene {
        life: Life::Drains(PUBLISHER),
        later: 0,
        is_over: true,
        ..SCENE
    };
    holds(scene, &[Ended::Complete]);
}

#[test]
fn a_subscriber_drains_in_time() {
    let scene = Scene {
        life: Life::Drains(SUBSCRIBER),
        later: 0,
        is_over: true,
        ..SCENE
    };
    holds(scene, &[Ended::Complete]);
}

#[test]
fn either_side_can_close_the_session() {
    for (side, outcomes) in [
        (
            PUBLISHER,
            &[Ended::Complete, Ended::Refused(GOING_AWAY)][..],
        ),
        (SUBSCRIBER, &[Ended::Complete][..]),
    ] {
        let scene = Scene {
            life: Life::Closes(side),
            later: 0,
            is_over: true,
            ..SCENE
        };
        holds(scene, outcomes);
    }
}

/// A track of two datagrams, whose subscriber is there from the start.
const FED: Scene = Scene {
    is_fed: true,
    before: 0,
    later: 2,
    ..SCENE
};

/// Each datagram that comes after DATAGRAMS_INFO is read once for each time that it comes, and no other. The stream ends for both
/// sides, however few streams or bytes there is room for.
#[test]
fn a_track_of_datagrams_comes_as_it_comes() {
    let few = Scene {
        streams: FEW.streams,
        later: 1,
        ..FED
    };
    for scene in [FED, few, Scene { room: 3, ..few }] {
        passes(
            scene,
            vec![
                Box::new(|it, is_quiet| is_quiet && it.outcome == Some(Ended::Complete)),
                Box::new(|it, _| it.owed.is_empty()),
                Box::new(|it, _| it.owed == [0]),
                Box::new(|it, _| it.owed == [0, 0]),
                // Only of two datagrams can the later one come first.
                Box::new(move |it, _| scene.later == 1 || it.owed == [1, 0]),
            ],
        );
    }
}

#[test]
fn a_track_of_datagrams_can_end_early() {
    let one = Scene { later: 1, ..FED };
    let leaves = Scene {
        leaves: true,
        ends: Some(0),
        ..one
    };
    holds(leaves, &[Ended::Complete, Ended::Unsubscribed]);
    let closes = Scene {
        closes: true,
        ..one
    };
    let refused = [UNROUTABLE, INTERNAL].map(Ended::Refused);
    holds(closes, &[Ended::Complete, refused[0], refused[1]]);
    let unknown = Scene {
        is_offered: false,
        later: 0,
        is_setup_late: true,
        ..FED
    };
    holds(unknown, &[Ended::Refused(UNROUTABLE)]);
}

/// No datagram leaves once the rights to it ended.
#[test]
fn rights_to_datagrams_end_at_the_worst_moment() {
    let scene = Scene {
        life: Life::Expires,
        later: 1,
        ..FED
    };
    holds(scene, &[Ended::Complete, Ended::Refused(UNAUTHORIZED)]);
}

#[test]
fn a_session_can_end_with_a_track_of_datagrams() {
    for side in [PUBLISHER, SUBSCRIBER] {
        let scene = Scene {
            life: Life::Closes(side),
            later: 1,
            ..FED
        };
        holds(scene, &[Ended::Complete]);
    }
}

#[test]
fn a_lost_answer_about_datagrams_is_found() {
    let scene = Scene {
        bug: Bug::LostAnswer,
        ..FED
    };
    assert!(live(scene).is_err());
}
