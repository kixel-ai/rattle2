//! The runtime by itself, where a test needs what only its own tests see. They are rust2's.
//! `snek-ffi/python/test.sh` tests it through Python.

#![allow(
    clippy::duplicate_mod,
    reason = "each test takes the runtime with statics of its own"
)]

#[path = "runtime/exit.rs"]
mod exit;
#[path = "runtime/refs.rs"]
mod refs;
