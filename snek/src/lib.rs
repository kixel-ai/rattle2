//! What `snek` decides: which steps prove a crate, in which order, what each may reuse, and what that makes `proven`. Also which
//! tests its Rust needs, and what passed.
//!
//! It is `no_std`, so nothing here can reach a file, a process, a clock or a thread. The binary does all of that, and
//! this can move to native Rattle.
#![no_std]
#![cfg_attr(
    not(test),
    deny(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing,
        clippy::arithmetic_side_effects
    )
)]

extern crate alloc;
#[cfg(test)]
extern crate std;

pub mod answers;
pub mod bench;
pub mod cases;
mod digest;
pub mod explain;
pub mod frame;
pub mod goals;
pub mod ledger;
pub mod manifest;
pub mod modules;
pub mod names;
pub mod plan;
pub mod session;
#[cfg(test)]
mod simulate;
pub mod testing;

pub use digest::Digest;
