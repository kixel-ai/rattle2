//! The runtime by itself, where a test needs what only its own tests see. They are rust2's. `snek-ffi/test.sh` tests it through
//! C, below the glue.

#![allow(
    clippy::duplicate_mod,
    reason = "each test takes the runtime with statics of its own"
)]

#[path = "runtime/exit.rs"]
mod exit;
#[expect(
    clippy::undocumented_unsafe_blocks,
    reason = "each test alone has the buffers that it makes, and frees each once"
)]
#[path = "runtime/owner.rs"]
mod owner;
#[expect(
    clippy::undocumented_unsafe_blocks,
    reason = "each test keeps what its borrows are of, and the runtime checks the rest, which is what it tests"
)]
#[path = "runtime/refs.rs"]
mod refs;
