//! The whole program that a backend writes, and what crosses its edges.
//!
//! Only tests check this. Rattle's proof ends at the MIR.
//!
//! - [`mono`] is the program with nothing generic left, and what each function in it may do. Backends read this alone.
//! - [`export`] says what the public functions of that take and give, and [`binding`] which of them cross to C and from it.
//! - [`stand_ins`] says which crates Rust stands in for, and what it has to keep.
//! - [`lines`] says where each statement is written.

#![cfg_attr(
    not(test),
    deny(clippy::expect_used, clippy::panic, clippy::unwrap_used)
)]

pub mod binding;
pub mod export;
pub mod library;
pub mod lines;
pub mod mono;
pub mod safe;
pub mod stand_ins;
