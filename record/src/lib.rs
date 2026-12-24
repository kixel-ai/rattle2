//! Replays the calls in a crate's `mir/calls.txt`, by the same script that Rattle's interpreter ran.

#[path = "../../rattle/record/src/calls.rt"]
#[rustfmt::skip]
mod calls;

pub use calls::{Log, Show};
pub use marks::partial;

/// Panics on the first call that isn't as it was recorded.
#[track_caller]
pub fn assert_same(calls: &str, recorded: &str) {
    for (call, expected) in calls.lines().zip(recorded.lines()) {
        assert_eq!(call, expected);
    }
    assert_eq!(calls.lines().count(), recorded.lines().count());
}
