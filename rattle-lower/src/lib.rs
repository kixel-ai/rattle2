//! The whole program that a backend writes, and what crosses its edges.
//!
//! Only tests check this. Rattle's proof ends at the MIR.
//!
//! - [`mono`] is the program with nothing generic left, and what each function in it may do. Backends read this alone.
//! - [`export`] says what the public functions of that take and give, and [`binding`] which of them cross to C and from it.
//! - [`lines`] says where each statement is written.
//!
//! It must not depend on `rattle-typed`, or an edit there would build and test again every backend that uses this.

#![cfg_attr(
    not(test),
    deny(clippy::expect_used, clippy::panic, clippy::unwrap_used)
)]

pub mod binding;
pub mod export;
pub mod lines;
pub mod mono;
