//! A hash of what a unit says, to compare with what `parity/av1` has `moq-mux` say.

use std::fmt::Debug;

#[path = "../../../sorted.rs"]
mod sorted;

/// Of its text, with the fields of each struct sorted by name.
pub fn hash(it: &impl Debug) -> u64 {
    sorted::hash(sorted::sorted(&format!("{it:?}")).as_bytes())
}
