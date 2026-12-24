//! The scripts that `moved` of `rattle/moq_route` and `rattle/moq_track` run on their ports, here on moq-net's own code.
//! `../patch.sh` makes this a module of it.

pub use crate::track::cached;

#[path = "../../../.tmp/wire/scripts/moved.rs"]
pub mod moved;
