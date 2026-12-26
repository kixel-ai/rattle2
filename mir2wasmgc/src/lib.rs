//! Writes WebAssembly with garbage collection from the MIR of a crate that Rattle proved.
//!
//! Rattle's proof is of the MIR. That this crate translates it right is only tested, against Rattle's own interpreter.
//!
//! All that a program allocates is the garbage collector's: structs, and arrays of numbers or of structs. A hybrid module also has
//! a linear memory, just for the slices of numbers that a host lends for a call. MIR that would need more is refused by name.
#![cfg_attr(
    not(test),
    deny(clippy::expect_used, clippy::panic, clippy::unwrap_used)
)]

mod body;
mod config;
mod describe;
mod drops;
mod emit;
mod host;
mod ir;
mod memory;
mod module;
mod ops;
mod package;
mod shape;
mod typescript;

pub use config::{Options, Source, describe, generate, translate};
pub use package::package;
pub use typescript::generate as typescript;
