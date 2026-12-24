//! Writes the C ABI of a proven crate, a port of rust2's for what Rattle has: the C header, and the Rust under it.
//!
//! Rattle proved the crate's MIR. The Rust that `mir2rs` makes of it, and all that this writes, is only tested.
//!
//! - [`collect`] fills an [`ir::Api`] from a crate's `interface.txt` and MIR, with the [`leaf`] facts of its functions.
//! - [`abi`] decides each C name and signature, which [`header`] and [`glue`] then write. [`cpp`] writes C++ over that,
//!   and [`go`] Go.

#![cfg_attr(
    not(test),
    deny(clippy::expect_used, clippy::panic, clippy::unwrap_used)
)]

pub mod abi;
pub mod call;
pub mod collect;
pub mod cpp {
    pub fn files(_: &crate::Library) -> Result<crate::Files, String> {
        Err("not yet".into())
    }
}
pub mod glue;
pub mod go {
    pub fn files(_: &crate::Library) -> Result<crate::Files, String> {
        Err("not yet".into())
    }
}
pub mod header;
pub mod ir;
pub mod leaf;
pub mod lock;
pub mod name;
mod package;
pub mod python {
    pub struct Paths {
        pub runtime: String,
        pub crates: String,
    }
    pub fn files(_: &crate::Library, _: &Paths) -> Result<crate::Files, String> {
        Err("not yet".into())
    }
}

pub use package::{Files, Library, files, read, read_without};
