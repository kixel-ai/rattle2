//! A value beside a [`Notifier`]: what `moq-net` would keep per track or group.

use crate::{Closed, Notifier, Registered};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::task::{self, Waker};

/// A value that any number of [`Reader`]s wait on.
///
/// The value has a lock of its own, which the engine never sees, so the engine needs no type parameter. A writer
/// publishes under that lock, and a reader looks at the version before it looks at the value. So a change that a reader
/// didn't see has a newer version than it waits for.
pub struct Channel<T> {
    shared: Arc<Shared<T>>,
}

struct Shared<T> {
    value: Mutex<T>,
    notifier: Notifier,
    slots: Mutex<Slots>,
}

/// The wakers that the engine's numbers stand for.
#[derive(Default)]
struct Slots {
    slots: Vec<Slot>,
    free: Vec<usize>,
}

#[derive(Default)]
struct Slot {
    /// How many readers had this slot before, so that a late wake can't reach the next one.
    age: u32,
    /// It is there from before the reader registers until a wake takes it. So without one, the reader isn't waiting.
    waker: Option<Waker>,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Where a reader's waker is, as the number that the engine knows it by.
#[derive(Clone, Copy)]
struct Place {
    index: usize,
    age: u32,
}

impl Place {
    fn number(self) -> u64 {
        self.index as u64 | u64::from(self.age) << 32
    }
}

impl Slots {
    fn insert(&mut self) -> Place {
        let index = self.free.pop().unwrap_or_else(|| {
            self.slots.push(Slot::default());
            self.slots.len() - 1
        });
        assert!(u32::try_from(index).is_ok(), "too many readers");
        Place {
            index,
            age: self.slots[index].age,
        }
    }

    /// The caller drops the waker once the lock is free.
    fn remove(&mut self, place: Place) -> Option<Waker> {
        let slot = &mut self.slots[place.index];
        // A slot that has no ages left is never used again.
        if let Some(age) = slot.age.checked_add(1) {
            slot.age = age;
            self.free.push(place.index);
        }
        slot.waker.take()
    }

    fn take(&mut self, number: u64) -> Option<Waker> {
        let slot = &mut self.slots[(number & u64::from(u32::MAX)) as usize];
        slot.waker.take_if(|_| u64::from(slot.age) == number >> 32)
    }
}

/// Whom the engine told to wake. Dropping it wakes them, also if the caller's code panicked. It has to outlive every
/// guard, since a waker may run anything.
struct Woken<'a> {
    slots: &'a Mutex<Slots>,
    numbers: Vec<u64>,
}

impl Woken<'_> {
    fn new(slots: &Mutex<Slots>) -> Woken<'_> {
        Woken {
            slots,
            numbers: Vec::new(),
        }
    }
}

impl Drop for Woken<'_> {
    fn drop(&mut self) {
        if self.numbers.is_empty() {
            return;
        }
        let wakers: Vec<Waker> = {
            let mut slots = lock(self.slots);
            let taken = self.numbers.iter().filter_map(|it| slots.take(*it));
            taken.collect()
        };
        for waker in wakers {
            waker.wake();
        }
    }
}

impl<T> Channel<T> {
    /// A channel that nobody has written to.
    pub fn new(value: T) -> Self {
        Channel {
            shared: Arc::new(Shared {
                value: Mutex::new(value),
                notifier: Notifier::new(),
                slots: Mutex::default(),
            }),
        }
    }

    /// Another reader, which can see the value as it is.
    pub fn reader(&self) -> Reader<T> {
        Reader::new(&self.shared)
    }

    /// Changes the value, and wakes every reader that waits. It fails once closed.
    pub fn write<R>(&self, change: impl FnOnce(&mut T) -> R) -> Result<R, Closed> {
        let mut woken = Woken::new(&self.shared.slots);
        let mut value = lock(&self.shared.value);
        // A reader that sees the new version waits for the value's lock, and then sees the change.
        self.shared.notifier.publish(|it| woken.numbers.push(it))?;
        Ok(change(&mut value))
    }

    /// Lets nobody change the value any more, and wakes every reader.
    pub fn close(&self) {
        let mut woken = Woken::new(&self.shared.slots);
        // After any write that has begun.
        let _value = lock(&self.shared.value);
        self.shared.notifier.close(|it| woken.numbers.push(it));
    }
}

impl<T> Drop for Channel<T> {
    fn drop(&mut self) {
        self.close();
    }
}

/// Waits for a [`Channel`]'s value. It doesn't keep the channel open, and a clone waits by itself.
pub struct Reader<T> {
    shared: Arc<Shared<T>>,
    place: Place,
}

impl<T> Clone for Reader<T> {
    fn clone(&self) -> Self {
        Reader::new(&self.shared)
    }
}

impl<T> Reader<T> {
    fn new(shared: &Arc<Shared<T>>) -> Self {
        Reader {
            place: lock(&shared.slots).insert(),
            shared: shared.clone(),
        }
    }

    /// Asks `look` of the value, now and after each change, until it is ready. It is `Err` if `look` is still pending
    /// once the channel is closed.
    pub fn poll<R>(
        &mut self,
        waker: &Waker,
        mut look: impl FnMut(&T) -> task::Poll<R>,
    ) -> task::Poll<Result<R, Closed>> {
        let shared = &*self.shared;
        loop {
            // Before the value: a change that comes after this has a version that ends the wait below.
            let state = shared.notifier.state();
            if let task::Poll::Ready(answer) = look(&lock(&shared.value)) {
                return task::Poll::Ready(Ok(answer));
            }
            if state.is_closed {
                return task::Poll::Ready(Err(Closed));
            }
            // The engine still has a reader with a waker, or its wake is on the way.
            if self.set_waker(Some(waker.clone())).is_some() {
                return task::Poll::Pending;
            }
            match shared.notifier.register(self.place.number(), state.next()) {
                Registered::Waiting => return task::Poll::Pending,
                Registered::AlreadyMet => drop(self.set_waker(None)),
            }
        }
    }

    /// Gives the old one, for the caller to drop once the lock is free.
    fn set_waker(&self, waker: Option<Waker>) -> Option<Waker> {
        let mut slots = lock(&self.shared.slots);
        std::mem::replace(&mut slots.slots[self.place.index].waker, waker)
    }
}

impl<T> Drop for Reader<T> {
    fn drop(&mut self) {
        self.shared.notifier.cancel(self.place.number());
        let waker = lock(&self.shared.slots).remove(self.place);
        drop(waker);
    }
}
