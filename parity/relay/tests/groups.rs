//! What the seam makes of a group of many frames, which a message of a log can't be before it is whole.

use moq_net::designs::Design;
use parity_relay::Relay;
use std::sync::{Mutex, MutexGuard, PoisonError};

/// The design is one for the process.
fn alone() -> MutexGuard<'static, ()> {
    static ALONE: Mutex<()> = Mutex::new(());
    ALONE.lock().unwrap_or_else(PoisonError::into_inner)
}

#[test]
fn a_group_of_many_frames_goes_around_the_log() {
    let _alone = alone();
    for design in Design::ALL {
        let mut relay = Relay::new(design, 4, 12);
        // `groups` checks that every viewer has every frame, in order, once the relay has nothing left to do.
        relay.groups(20, 3);
        let expected = match design {
            Design::MoqNet => 0.0,
            // It takes a group that has only begun.
            Design::MoqRing => 1.0,
            _ => 0.0,
        };
        assert_eq!(relay.share(20), expected, "{design:?}");
    }
}

#[test]
fn readers_come_back_to_the_log() {
    let _alone = alone();
    for design in Design::ALL {
        let mut relay = Relay::new(design, 4, 12);
        for _ in 0..5 {
            relay.groups(2, 3);
            // The first may still find them on moq-net's own path.
            relay.frames(1);
            relay.frames(4);
            let expected = if design == Design::MoqNet { 0.0 } else { 1.0 };
            assert_eq!(relay.share(4), expected, "{design:?}");
        }
    }
}
