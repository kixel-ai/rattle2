//! The [`model`] of two endpoints that announce broadcasts and list their tracks.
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

/// What the publisher says of a listing that a newer one replaces.
const CANCEL: u32 = 0x1;

/// Only announcements.
const NEWS: Scene = Scene {
    has_track: false,
    ..FEW
};

/// Every order keeps the rules and comes to rest with the right broadcasts on both sides.
fn shows(scene: Scene) {
    passes(scene, vec![]);
}

/// A broadcast ends, and another one comes in two runs, while the other side asks for them.
const ONE_WAY: Scene = Scene {
    says: [
        &[
            Say::Announce("b", 1),
            Say::Unannounce("b"),
            Say::Announce("a", 1),
            Say::Announce("a", 2),
        ],
        &[Say::Want("")],
    ],
    shown: [&[], &[("a", 2)]],
    ..NEWS
};

#[test]
fn announcements_arrive() {
    shows(ONE_WAY);
}

/// One that forwards waits for the other's SETUP before it says anything, and that may come late.
#[test]
fn announcements_wait_for_setup() {
    shows(Scene {
        forwards: [true, false],
        is_setup_late: true,
        says: [&[Say::Announce("a", 1)], &[Say::Want("")]],
        shown: [&[], &[("a", 1)]],
        ..NEWS
    });
}

/// Both sides announce, and want what the other does.
const BOTH_WAYS: Scene = Scene {
    says: [
        &[Say::Announce("a", 1), Say::Want("b")],
        &[Say::Want("a"), Say::Announce("b", 1)],
    ],
    shown: [&[("b", 1)], &[("a", 1)]],
    ..NEWS
};

#[test]
fn announcements_go_both_ways() {
    shows(BOTH_WAYS);
}

/// A lane holds less than most messages, so that both wait for room.
#[test]
fn announcements_pass_full_lanes() {
    shows(Scene {
        room: 9,
        ..BOTH_WAYS
    });
}

#[test]
fn relays_trade_routes() {
    shows(Scene {
        forwards: [true; 2],
        says: [
            &[
                Say::Announce("a", 1),
                Say::Announce("a", 2),
                Say::Unannounce("a"),
            ],
            &[Say::Announce("b", 1), Say::Announce("c", 1)],
        ],
        shown: [&[("b", 1), ("c", 1)], &[]],
        ..NEWS
    });
}

/// Each of these edits may cross what the last one led to.
#[test]
fn wants_can_change() {
    shows(Scene {
        says: [
            &[Say::Announce("a/b", 1), Say::Announce("c", 1)],
            &[Say::Want("a"), Say::Want("c"), Say::Unwant("a")],
        ],
        shown: [&[], &[("c", 1)]],
        ..NEWS
    });
}

/// It may subscribe to these only.
const fn may(subscribe: &'static [&'static str]) -> Say {
    Say::Permit {
        subscribe,
        publish: &[""],
    }
}

/// And here, announce these only.
const fn may_announce(publish: &'static [&'static str]) -> Say {
    Say::Permit {
        subscribe: &[""],
        publish,
    }
}

/// The other end knows of its rights or doesn't, and both get to the same.
#[test]
fn rights_can_change() {
    const NARROWS: &[Say] = &[Say::Announce("a/b", 1), may(&["c"]), may(&["a/b"])];
    const LIMITS: &[Say] = &[Say::Want(""), may_announce(&["a/b"])];
    for subscriber in [&[Say::Want("a")][..], &[Say::Ask, Say::Want("a")]] {
        shows(Scene {
            says: [NARROWS, subscriber],
            shown: [&[], &[("a/b", 1)]],
            ..NEWS
        });
    }
    for publisher in [
        &[Say::Announce("a", 1), Say::Announce("c", 1)][..],
        &[Say::Ask, Say::Announce("a", 1)],
    ] {
        shows(Scene {
            says: [publisher, LIMITS],
            shown: [&[], &[("a/b", 1)]],
            ..NEWS
        });
    }
}

/// The rights of a token end, and with them all that they let through. So does all once the session is closed.
#[test]
fn announcements_end_with_what_they_need() {
    for life in [
        Life::Expires,
        Life::Drains(PUBLISHER),
        Life::Drains(SUBSCRIBER),
        Life::Closes(SUBSCRIBER),
    ] {
        let scene = Scene {
            life,
            says: [&[Say::Announce("a", 1)], &[Say::Want("")]],
            shown: [&[], &[("a", 1)]],
            ..NEWS
        };
        let shows = Box::new(|it: &World, _| !it.end(SUBSCRIBER).shown.is_empty());
        passes(scene, vec![shows]);
    }
}

/// Its stream ends, and with it all that it announced.
#[test]
fn an_end_can_leave() {
    shows(Scene {
        says: [
            &[Say::Announce("a", 1), Say::Leave],
            &[Say::Want(""), Say::Announce("b", 1)],
        ],
        ..NEWS
    });
}

/// Every order leaves the subscriber's listings in one of these ways, and some in each.
fn hears(scene: Scene) {
    let ends = |heard: &'static &[Heard]| -> Goal {
        Box::new(move |it, is_quiet| is_quiet && it.has_heard(heard))
    };
    passes(scene, scene.heard.iter().map(ends).collect());
}

/// A track goes and others come, before the subscriber asks or while it hears the answer.
const LISTS: Scene = Scene {
    first: &[Say::Offer("v"), Say::Offer("w")],
    says: [
        &[Say::Withhold("v"), Say::Offer("x"), Say::Offer("v")],
        &[Say::List],
    ],
    heard: &[&[(&["v", "w", "x"], How::Synced)]],
    ..NEWS
};

#[test]
fn a_listing_has_what_there_is() {
    hears(LISTS);
    hears(Scene {
        is_setup_late: true,
        ..LISTS
    });
}

/// A lane holds less than most messages, so changes meet while the publisher waits for room.
#[test]
fn a_listing_passes_full_lanes() {
    hears(Scene { room: 9, ..LISTS });
}

/// Another broadcast then has its place, which isn't in this listing.
#[test]
fn a_listing_ends_with_its_broadcast() {
    hears(Scene {
        first: &[Say::Offer("v")],
        says: [&[Say::Withhold("v"), Say::Offer("w")], &[Say::List]],
        heard: &[
            &[(&[], How::Ended)],
            &[(&[], How::Refused(UNROUTABLE))],
            &[(&["w"], How::Synced)],
        ],
        ..LISTS
    });
}

/// The publisher may hear of the second one first.
#[test]
fn a_newer_listing_takes_the_place_of_an_older_one() {
    const SYNCED: Heard = (&["w"], How::Synced);
    hears(Scene {
        says: [&[Say::Withhold("v")], &[Say::List, Say::List]],
        heard: &[&[(&[], How::Refused(CANCEL)), SYNCED]],
        ..LISTS
    });
    hears(Scene {
        says: [&[Say::Withhold("v")], &[Say::List, Say::Unlist, Say::List]],
        heard: &[&[(&[], How::Left), SYNCED]],
        ..LISTS
    });
}

#[test]
fn a_listing_ends_with_the_rights_to_it() {
    const NARROWS: &[Say] = &[Say::Withhold("v"), may(&["c"])];
    hears(Scene {
        says: [NARROWS, &[Say::List]],
        heard: &[&[(&[], How::Refused(UNAUTHORIZED))]],
        ..LISTS
    });
}

/// The publisher says that there may be more only once both know that the other can hear it, and until then it says nothing.
#[test]
fn a_listing_is_whole_or_says_so() {
    for is_setup_late in [false, true] {
        hears(Scene {
            is_setup_late,
            says: [
                &[Say::Complete(false), Say::Offer("x"), Say::Complete(true)],
                &[Say::List],
            ],
            ..LISTS
        });
        hears(Scene {
            is_setup_late,
            says: [&[Say::Complete(false), Say::Withhold("v")], &[Say::List]],
            heard: &[&[(&["w"], How::Open)]],
            ..LISTS
        });
    }
}

/// Neither waits for the other.
#[test]
fn announcements_pass_a_track() {
    let scene = Scene {
        later: 0,
        is_over: true,
        says: [&[Say::Announce("a", 1)], &[Say::Want("a")]],
        shown: [&[], &[("a", 1)]],
        ..FEW
    };
    holds(scene, &[Ended::Complete]);
}

/// Whichever part of its stream gets lost, one side then shows something else, or the other closes the connection.
#[test]
fn lost_news_is_found() {
    for before in 0..4 {
        let error = live(Scene {
            bug: Bug::LostNews(before),
            ..ONE_WAY
        })
        .expect_err("the bug passes");
        let rules = [Some(OTHER_SHOWN), Some(CLOSED)];
        assert!(rules.contains(&error.rule()), "{error}");
    }
}

/// Whichever part of the answer gets lost, the subscriber then has other tracks, or closes the connection.
#[test]
fn lost_tracks_are_found() {
    for before in 0..3 {
        let error = live(Scene {
            bug: Bug::LostTracks(before),
            ..LISTS
        })
        .expect_err("the bug passes");
        let rules = [Some(OTHER_HEARD), Some(CLOSED)];
        assert!(rules.contains(&error.rule()), "{error}");
    }
}
