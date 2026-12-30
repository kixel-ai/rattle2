//! Writes the C ABI of a proven crate, a port of rust2's for what Rattle has: the C header, and the Rattle under it.
//!
//! Rattle proves those functions with the crate, and `mir2llvm` makes the library of their MIR. The headers and all that is in another
//! language are only tested.
//!
//! - [`collect`] fills an [`ir::Api`] from a crate's package, with the [effects](rattle_lower::mono::effects) of its functions.
//! - [`abi`] decides each C name and signature, which [`header`] and [`mod@rattle`] then write. [`cpp`] writes C++
//!   over that, [`go`] Go and [`swift`] Swift.
//! - [`glue`] has the crates of Rattle that any of them calls.
//! - [`python`] writes an extension that calls the crate from Rattle, with none of those C functions between.
//! - [`native`] does so for Node, Bun and Deno, with the API that [`typescript`] declares for WebAssembly too.

#![cfg_attr(
    not(test),
    deny(clippy::expect_used, clippy::panic, clippy::unwrap_used)
)]

pub mod abi;
pub mod collect;
pub mod cpp;
pub mod glue;
pub mod go;
pub mod header;
pub mod ir;
pub mod kotlin;
pub mod lock;
pub mod name;
pub mod native;
mod package;
pub mod python;
pub mod rattle;
pub mod swift;

pub use package::{
    Caller, Files, Library, crossing, files, from_source, read, read_with, refused,
    refused_for_library,
};
pub use rattle_lower::library::MANIFEST;
pub use snek_ts as typescript;
