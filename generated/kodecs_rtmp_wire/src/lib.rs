//! `kodecs_rtmp_wire`, which `mir2rs` translated from MIR that Rattle proved. Only tests check the translation.

#[rustfmt::skip]
mod api;
#[rustfmt::skip]
mod mir;
#[allow(dead_code, improper_ctypes_definitions, unused_imports, unused_macros, reason = "no crate needs all of it")]
#[rustfmt::skip]
mod rt;

pub use api::*;
