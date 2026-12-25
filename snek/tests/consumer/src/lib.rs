//! A crate of [Rattle](https://github.com/anthropics/rattle), as Rust.
//!
//! Rattle proved its MIR, for a 64-bit `core` and `alloc`. `mir2rs`, which made this Rust of it, and `rustc` are only tested.

#[cfg(rattle_packaged)]
include!("generated/lib.rs");
#[cfg(not(rattle_packaged))]
include!(concat!(env!("OUT_DIR"), "/generated/lib.rs"));
