//! Replays the calls that Rattle's interpreter recorded, and compares each.

#![expect(
    clippy::deprecated_cfg_attr,
    reason = "after `rustfmt::skip` alone, rustc refuses to import a file's macros by path"
)]

// The script imports from a crate of this name.
extern crate self as record;
pub use helper::{Log, Show};

use spike::{Summable, sum_of, tally};

#[cfg_attr(rustfmt, rustfmt::skip)]
#[path = "../../../rattle/spike/src/calls.rt"]
mod calls;
#[cfg_attr(rustfmt, rustfmt::skip)]
#[path = "../../../rattle/record/src/lib.rt"]
mod helper;

#[test]
fn each_call_answers_the_same() {
    let recorded = include_str!("../../../rattle/spike/mir/calls.txt");
    let text = calls::text();
    for (now, then) in text.lines().zip(recorded.lines()) {
        assert_eq!(now, then);
    }
    assert_eq!(text.lines().count(), recorded.lines().count());
}
