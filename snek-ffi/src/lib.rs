//! Writes the C ABI of a proven crate, a port of rust2's for what Rattle has: the C header, and the Rattle under it.
//!
//! Rattle proves those functions with the crate, and `mir2llvm` makes the library of their MIR. The headers, all other languages and
//! the Rust of Python's extension are only tested.
//!
//! - [`collect`] fills an [`ir::Api`] from a crate's package, with the [effects](rattle_lower::mono::effects) of its functions.
//! - [`abi`] decides each C name and signature, which [`header`] and [`mod@rattle`] then write. [`cpp`] writes C++
//!   over that, [`go`] Go and [`swift`] Swift.
//! - [`python`] writes an extension that calls the crate's Rust as [`call`] says, with no C between.

#![cfg_attr(
    not(test),
    deny(clippy::expect_used, clippy::panic, clippy::unwrap_used)
)]

pub mod abi;
pub mod call;
pub mod collect;
pub mod cpp;
pub mod go;
pub mod header;
pub mod ir;
pub mod lock;
pub mod name;
mod package;
pub mod python;
pub mod rattle;
pub mod typescript;
pub mod swift;

pub use mir2rs::{Goal, MANIFEST};
pub use package::{Caller, Files, Library, crossing, files, plain, read, read_with, refused};
