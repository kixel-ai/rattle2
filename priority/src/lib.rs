//! moq-net's priority queue for a session's group streams, with the same API, on a queue that Rattle proved. Only
//! [`Priority`] has less: no `Ord`, `PartialEq` or `Debug`.
//!
//! ```
//! use rattle_priority::{Priority, PriorityQueue};
//! use std::task::{Poll, Waker};
//!
//! let queue = PriorityQueue::default();
//! let mut old = queue.insert(Priority::new(0, 0, 1));
//! assert_eq!(old.current(), 0);
//!
//! // This wakes whoever waits on `old`, since the newest group goes first.
//! let waiter = kio::Waiter::new(Waker::noop().clone());
//! assert_eq!(old.poll_next(&waiter), Poll::Pending);
//! let new = queue.insert(Priority::new(0, 0, 2));
//! assert_eq!(old.poll_next(&waiter), Poll::Ready(1));
//!
//! drop(new);
//! assert_eq!(old.poll_next(&waiter), Poll::Ready(0));
//! ```
//!
//! In the queue, whoever has to look again is owed a wake by a value that Rattle lets nobody lose. Here that value is the
//! number of an entry, and this crate has the lock, the handles that end when they are dropped, and each entry's [`Waker`].
//! Rattle proved the queue's MIR. This crate, and the translation of that MIR to Rust, are only tested.

#![forbid(unsafe_code)]
#![deny(
    clippy::arithmetic_side_effects,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::unwrap_used
)]

pub use moq_priority::{Order, Priority, group, in_group, recv_group};

use moq_priority::Queue;
use std::task::{Poll, Waker};

/// The receive priority of a control stream, above all others.
pub const RECV_CONTROL: i64 = i64::MAX;

/// The receive priority of a stream not yet identified, above every group stream.
pub const RECV_UNIDENTIFIED: i64 = 0;

/// The receive priority of a group stream that nobody can read yet, below all others.
pub const RECV_PARKED: i64 = i64::MIN;

/// A session's group streams. Its clones share them.
#[derive(Clone)]
pub struct PriorityQueue {
    shared: kio::Lock<Shared>,
}

struct Shared {
    queue: Queue,
    /// Whom to wake for each entry, by its number.
    wakers: Vec<Option<Waker>>,
    /// Empty whenever the lock is open. It is here to keep its room.
    ready: Vec<Waker>,
}

impl Default for PriorityQueue {
    fn default() -> Self {
        Self {
            shared: kio::Lock::new(Shared {
                queue: Queue::new(),
                wakers: Vec::new(),
                ready: Vec::new(),
            }),
        }
    }
}

impl PriorityQueue {
    /// Adds a stream, which leaves once the handle is dropped.
    pub fn insert(&self, priority: Priority) -> PriorityHandle {
        let mut shared = self.shared.lock();
        let id = shared.queue.insert(priority);
        // A new number is one more than the last, or one that is used again.
        if id >= shared.wakers.len() {
            shared.wakers.resize_with(id.saturating_add(1), || None);
        }
        // Before the wakes: if one panics, this drops, and the stream leaves.
        let handle = PriorityHandle {
            id,
            seen: u8::MAX,
            queue: self.clone(),
        };
        self.wake(shared);
        handle
    }

    /// Wakes those whose rank changed, with the lock open: a waker may poll its task inline, which takes the lock again.
    fn wake(&self, mut shared: kio::LockGuard<'_, Shared>) {
        let mut ready = std::mem::take(&mut shared.ready);
        while let Some(id) = shared.queue.pop_woken() {
            let slot = usize::try_from(id)
                .ok()
                .and_then(|id| shared.wakers.get_mut(id));
            if let Some(waker) = slot.and_then(Option::take) {
                ready.push(waker);
            }
        }
        if ready.is_empty() {
            shared.ready = ready;
            return;
        }
        drop(shared);

        // The queue gave the last one first.
        while let Some(waker) = ready.pop() {
            waker.wake();
        }
        self.shared.lock().ready = ready;
    }
}

/// A stream's place in the queue, until it is dropped. Each rank that it gives has 0 go first.
pub struct PriorityHandle {
    id: usize,
    /// The rank that this handle gave last.
    seen: u8,
    queue: PriorityQueue,
}

impl Drop for PriorityHandle {
    fn drop(&mut self) {
        let mut shared = self.queue.shared.lock();
        shared.queue.remove(self.id);
        let waker = shared.wakers.get_mut(self.id).and_then(Option::take);
        self.queue.wake(shared);
        // This may run its executor's code, so it goes with the lock open.
        drop(waker);
    }
}

impl PriorityHandle {
    /// The rank, where 0 goes first.
    #[inline]
    pub fn current(&mut self) -> u8 {
        let rank = self.queue.shared.lock().queue.rank(self.id);
        self.saw(rank)
    }

    /// A rank as a transport's send order, where HIGHER goes first.
    #[inline]
    pub fn send_order_of(rank: u8) -> u8 {
        u8::MAX.saturating_sub(rank)
    }

    /// The current rank as a send order.
    #[inline]
    pub fn send_order(&mut self) -> u8 {
        Self::send_order_of(self.current())
    }

    /// The rank. The waiter is woken once it changes, in place of the last one.
    #[inline]
    pub fn watch(&mut self, waiter: &kio::Waiter) -> u8 {
        let mut shared = self.queue.shared.lock();
        let Shared { queue, wakers, .. } = &mut *shared;
        let mut replaced = None;
        if let Some(parked) = wakers.get_mut(self.id) {
            let waker = waiter.waker();
            if !parked.as_ref().is_some_and(|it| it.will_wake(waker)) {
                replaced = parked.replace(waker.clone());
            }
        }
        // After the clone, which may panic: then nobody is parked without a waker.
        let rank = queue.watch(self.id, self.id as u64);
        drop(shared);
        drop(replaced);
        self.saw(rank)
    }

    /// Ready with the rank if it isn't the one that this handle gave last.
    #[inline]
    pub fn poll_next(&mut self, waiter: &kio::Waiter) -> Poll<u8> {
        let last = self.seen;
        match self.watch(waiter) {
            rank if rank != last => Poll::Ready(rank),
            _ => Poll::Pending,
        }
    }

    /// Changes the stream's track priority and order, and gives the new rank. It does nothing if neither changed.
    pub fn steer(&mut self, track: i8, order: Order) -> u8 {
        let mut shared = self.queue.shared.lock();
        let rank = shared.queue.steer(self.id, track, order);
        self.queue.wake(shared);
        self.saw(rank)
    }

    /// The queue has an entry for as long as there is this handle, so there is always a rank.
    #[inline]
    fn saw(&mut self, rank: Option<u8>) -> u8 {
        debug_assert!(rank.is_some());
        self.seen = rank.unwrap_or(u8::MAX);
        self.seen
    }
}
