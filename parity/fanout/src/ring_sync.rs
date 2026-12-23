//! What moq's ring is built from, as its own `ring_sync.rs` has it, but that a worker is a number and not a thread. So one
//! thread can play all workers.

use std::cell::Cell;

pub(super) use kio::{Waiter, WaiterList, wake};
pub(super) use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
pub(super) use std::sync::{Arc, Mutex, OnceLock};
pub(super) use std::task::Waker;

pub(super) type ThreadId = usize;

thread_local! {
    /// The worker that the next reader is for.
    pub(super) static WORKER: Cell<usize> = const { Cell::new(0) };
}

pub(super) fn thread_id() -> ThreadId {
    WORKER.get()
}
