//! The runtime and SIMD helpers used by Rust translated from Rattle MIR.

#![allow(dead_code, improper_ctypes_definitions, unused_imports, unused_macros)]

#[path = "rt.rs"]
mod rt;
#[path = "simd.rs"]
mod simd;

#[cfg(test)]
mod test;
