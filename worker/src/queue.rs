//! A bounded queue from one thread to one other. Its slots stay where they are and keep their buffers, so what goes
//! through it is written once and allocates nothing once it is warm.

use std::cell::UnsafeCell;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

#[cfg(test)]
mod test;

/// Its own cache line, and the one that the processor fetches with it.
#[repr(align(128))]
struct Apart<T>(T);

struct Ring<T> {
    slots: Box<[UnsafeCell<T>]>,
    /// How many were ever taken, modulo 2^N. Only the receiver writes it.
    taken: Apart<AtomicUsize>,
    /// How many were ever put in. Only the sender writes it.
    put: Apart<AtomicUsize>,
}

// SAFETY: The slots from `taken` to `put` are the receiver's and the others the sender's, of which there is one each. Each
// gives one up by a `Release` store to its count, and the other gets it by an `Acquire` load. So a `T` moves between
// threads, and is never shared.
unsafe impl<T: Send> Sync for Ring<T> {}

/// The end that puts in.
pub struct Sender<T> {
    ring: Arc<Ring<T>>,
    put: usize,
    /// What `taken` was when it was last read.
    taken: usize,
}

/// The end that takes out.
pub struct Receiver<T> {
    ring: Arc<Ring<T>>,
    taken: usize,
    /// What `put` was when it was last read.
    put: usize,
}

const MAX_ROOM: usize = 1 << 16;

/// A queue with room for `room` items, rounded up to a power of two and capped at 2^16.
pub fn queue<T: Default + Send>(room: usize) -> (Sender<T>, Receiver<T>) {
    let room = room.clamp(1, MAX_ROOM).next_power_of_two();
    let ring = Arc::new(Ring {
        slots: (0..room).map(|_| UnsafeCell::default()).collect(),
        taken: Apart(AtomicUsize::new(0)),
        put: Apart(AtomicUsize::new(0)),
    });
    let sender = Sender {
        ring: ring.clone(),
        put: 0,
        taken: 0,
    };
    let receiver = Receiver {
        ring,
        taken: 0,
        put: 0,
    };
    (sender, receiver)
}

impl<T> Ring<T> {
    fn slot(&self, count: usize) -> Option<&UnsafeCell<T>> {
        // The length is a power of two, so this goes on in order when the count wraps.
        self.slots.get(count & self.slots.len().wrapping_sub(1))
    }
}

impl<T> Sender<T> {
    /// Whether there is room for one more.
    pub fn has_room(&mut self) -> bool {
        let room = self.ring.slots.len();
        if self.put.wrapping_sub(self.taken) < room {
            return true;
        }
        self.taken = self.ring.taken.0.load(Ordering::Acquire);
        self.put.wrapping_sub(self.taken) < room
    }

    /// Lets `write` fill the next slot, which still has an old value, and sends that if it returns true. If the queue is
    /// full it doesn't call `write`, and returns false.
    pub fn push_with(&mut self, write: impl FnOnce(&mut T) -> bool) -> bool {
        if !self.has_room() {
            return false;
        }
        let Some(slot) = self.ring.slot(self.put) else {
            return false;
        };
        // SAFETY: `put - taken` is below the length, so the receiver has given this slot up, and can't get it before the
        // store below. `&mut self` rules out a second reference from here.
        if !write(unsafe { &mut *slot.get() }) {
            return false;
        }
        self.put = self.put.wrapping_add(1);
        self.ring.put.0.store(self.put, Ordering::Release);
        true
    }
}

impl<T> Receiver<T> {
    /// How many there are to take, at least.
    pub fn len(&mut self) -> usize {
        self.put = self.ring.put.0.load(Ordering::Acquire);
        self.put.wrapping_sub(self.taken)
    }

    /// Whether there is nothing to take.
    pub fn is_empty(&mut self) -> bool {
        if self.taken != self.put {
            return false;
        }
        self.put = self.ring.put.0.load(Ordering::Acquire);
        self.taken == self.put
    }

    /// Lends the oldest item, whose slot is then free. `None` if there is none.
    pub fn pop_with<R>(&mut self, read: impl FnOnce(&mut T) -> R) -> Option<R> {
        if self.is_empty() {
            return None;
        }
        let slot = self.ring.slot(self.taken)?;
        // SAFETY: `taken` is before `put`, so the sender has given this slot up, and can't get it back before the store
        // below. `&mut self` rules out a second reference from here.
        let result = read(unsafe { &mut *slot.get() });
        self.taken = self.taken.wrapping_add(1);
        self.ring.taken.0.store(self.taken, Ordering::Release);
        Some(result)
    }
}
