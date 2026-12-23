//! How a worker sleeps until another has something for it. A relay's event loop would wait for its sockets too, with an
//! eventfd in place of this.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering, fence};
use std::thread::Thread;
use std::time::Duration;

#[derive(Default)]
pub(crate) struct Bell {
    is_asleep: AtomicBool,
    sleeper: OnceLock<Thread>,
}

impl Bell {
    /// Wakes the worker if it sleeps. Call it once its queue has changed.
    pub fn ring(&self) {
        // Either this sees that it sleeps, or its `is_idle` sees the change. Both have a fence between the two.
        fence(Ordering::SeqCst);
        if self.is_asleep.load(Ordering::Relaxed)
            && self.is_asleep.swap(false, Ordering::AcqRel)
            && let Some(sleeper) = self.sleeper.get()
        {
            sleeper.unpark();
        }
    }

    /// Sleeps until a ring, or for `most`, unless there is something to do by now. Only one thread may call it.
    pub fn sleep(&self, most: Duration, is_idle: impl FnOnce() -> bool) {
        self.sleeper.get_or_init(std::thread::current);
        self.is_asleep.store(true, Ordering::Release);
        fence(Ordering::SeqCst);
        if is_idle() {
            // It may return early, and then the worker looks and comes back.
            std::thread::park_timeout(most);
        }
        self.is_asleep.store(false, Ordering::Release);
    }
}
