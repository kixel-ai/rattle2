//! The runtime's lock-free code under loom, which runs each interleaving of a small program's threads within a bound. The
//! models take the sources in `src/` as they are, with loom's atomics in place of std's. They are rust2's.

#![allow(
    clippy::duplicate_mod,
    clippy::module_inception,
    reason = "each model takes the sources that it needs with atomics of its own"
)]
#![expect(
    clippy::undocumented_unsafe_blocks,
    reason = "loom checks each access of a cell, which is what the models are for"
)]

#[path = "models/borrow.rs"]
mod borrow;
#[path = "models/lend.rs"]
mod lend;
#[path = "models/reclaim.rs"]
mod reclaim;
#[path = "models/thread.rs"]
mod thread;
