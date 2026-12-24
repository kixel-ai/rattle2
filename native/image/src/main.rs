//! The image of `rattle/native_ffi`. Its `main` comes with the imports. This file is only an executable once Rattle's linker
//! has added the program.
#![no_main]

// So that it is linked, for the C in it.
use rattle_native as _;

/// Rattle writes a function for each import of `rattle/native_crypto`, so `rustc` checks its name and its types.
#[path = "../../../.tmp/proofs/native_ffi.foreign/native_crypto.rs"]
mod native_crypto;
