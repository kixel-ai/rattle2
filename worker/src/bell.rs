//! How a worker sleeps until another has something for it. A relay's event loop would wait for its sockets too, with an
//! eventfd in place of this.

use std::sync::atomic::{AtomicBool, Ordering, fence};
use std::sync::{Mutex, PoisonError};
use std::thread::Thread;
use std::time::Duration;

#[derive(Default)]
pub(crate) struct Bell {
    is_asleep: AtomicBool,
    sleeper: Mutex<Option<Thread>>,
}

impl Bell {
    /// Wakes the worker if it sleeps. Call it once its queue has changed.
    pub fn ring(&self) {
        // Either this sees that it sleeps, or its `is_idle` sees the change. Both have a fence between the two.
        fence(Ordering::SeqCst);
        if self.is_asleep.load(Ordering::Relaxed)
            && self.is_asleep.swap(false, Ordering::AcqRel)
            && let Some(sleeper) = self
                .sleeper
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .as_ref()
        {
            sleeper.unpark();
        }
    }

    /// Sleeps until a ring, or for `most`, unless there is something to do by now. Only one thread may call it at a time.
    pub fn sleep(&self, most: Duration, is_idle: impl FnOnce() -> bool) {
        // A Worker can move between waits. Publish the new thread before advertising sleep.
        *self.sleeper.lock().unwrap_or_else(PoisonError::into_inner) = Some(std::thread::current());
        self.is_asleep.store(true, Ordering::Release);
        fence(Ordering::SeqCst);
        if is_idle() {
            // It may return early, and then the worker looks and comes back.
            std::thread::park_timeout(most);
        }
        self.is_asleep.store(false, Ordering::Release);
    }
}

#[cfg(test)]
mod test;
