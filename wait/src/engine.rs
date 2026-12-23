//! The generated engine with Rust's own enums, and equality for model checkers.

use std::fmt;
use std::hash::{Hash, Hasher};
use std::num::NonZeroUsize;

/// What a waiter waits for. Closing a source meets every key.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Key {
    /// The source is closed.
    Closed,
    /// More than this many values were published.
    VersionGt(u64),
    /// There are at least this many items to take.
    AtLeast(u64),
    /// At least this many more items fit.
    RoomFor(u64),
}

impl Key {
    fn raw(self) -> wait::WaitKey {
        match self {
            Key::Closed => wait::WaitKey::closed(),
            Key::VersionGt(version) => wait::WaitKey::version_gt(version),
            Key::AtLeast(items) => wait::WaitKey::at_least(items),
            Key::RoomFor(room) => wait::WaitKey::room_for(room),
        }
    }
}

/// Why a poll was pending. Register it with the same source to be woken once.
#[must_use = "nobody is woken for a wait that isn't registered"]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Wait {
    key: Key,
}

impl Wait {
    /// What has to become so.
    pub fn key(self) -> Key {
        self.key
    }
}

/// `std::task::Poll`, but pending says for what.
#[must_use = "it may be pending"]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Poll<T> {
    /// The answer.
    Ready(T),
    /// There is none yet.
    Pending(Wait),
}

/// Whether a poll has to be repeated.
#[must_use = "nobody is woken if the wait was already over"]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Registered {
    /// The key was met since the poll, so poll again. Nobody will wake this waiter.
    AlreadyMet,
    /// The waiter is woken exactly once, when the key is met.
    Waiting,
}

fn registered(is_waiting: bool) -> Registered {
    match is_waiting {
        true => Registered::Waiting,
        false => Registered::AlreadyMet,
    }
}

/// The source is closed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Closed;

impl fmt::Display for Closed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("closed")
    }
}

impl std::error::Error for Closed {}

/// What a [`Notifier`] says of itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct State {
    /// How often a value was published.
    pub version: u64,
    /// Nothing is published any more.
    pub is_closed: bool,
}

impl State {
    /// The wait for a newer version than this.
    pub fn next(self) -> Wait {
        Wait {
            key: Key::VersionGt(self.version),
        }
    }
}

/// `Clone`, `Eq` and `Hash` by the engine's own copy and snapshot, which has all that later behavior depends on.
macro_rules! value {
    ($Name:ident) => {
        impl Clone for $Name {
            /// An independent one with the same waiters, and not another handle.
            fn clone(&self) -> Self {
                $Name(self.0.copy())
            }
        }

        impl PartialEq for $Name {
            fn eq(&self, other: &Self) -> bool {
                self.0.snapshot().words() == other.0.snapshot().words()
            }
        }

        impl Eq for $Name {}

        impl Hash for $Name {
            fn hash<H: Hasher>(&self, state: &mut H) {
                self.0.snapshot().words().hash(state);
            }
        }

        impl fmt::Debug for $Name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.debug_tuple(stringify!($Name))
                    .field(&self.0.snapshot().words())
                    .finish()
            }
        }
    };
}

/// A counter that threads wait on. The value that it counts may live beside it, as in [`Channel`](crate::Channel).
pub struct Notifier(wait::Notifier);

value!(Notifier);

impl Default for Notifier {
    fn default() -> Self {
        Self::new()
    }
}

impl Notifier {
    /// At version 0.
    pub fn new() -> Self {
        Notifier(wait::Notifier::new())
    }

    /// The version now, and whether it is the last.
    pub fn state(&self) -> State {
        match self.poll(Key::AtLeast(0)) {
            Poll::Ready(state) => state,
            Poll::Pending(_) => unreachable!("there are always at least 0 items"),
        }
    }

    /// Whether the key is met. A notifier has no items and no room, so only closing it meets `AtLeast` or `RoomFor` of 1
    /// or more.
    pub fn poll(&self, key: Key) -> Poll<State> {
        match self.0.poll(key.raw()) {
            Some(state) => Poll::Ready(State {
                version: state.version(),
                is_closed: state.is_closed(),
            }),
            None => Poll::Pending(Wait { key }),
        }
    }

    /// Waits, unless the key is met by now.
    pub fn register(&self, task: u64, wait: Wait) -> Registered {
        registered(self.0.register(task, wait.key.raw()))
    }

    /// Forgets all waits of this task, as when something else woke it.
    pub fn cancel(&self, task: u64) {
        self.0.cancel(task);
    }

    /// Moves on to the next version, which it returns, and calls `wake` for each task that waited for it. No lock is
    /// held then. It fails once closed, or after 2^64 - 1 versions.
    pub fn publish(&self, mut wake: impl FnMut(u64)) -> Result<u64, Closed> {
        self.0.publish(&mut wake).ok_or(Closed)
    }

    /// Meets every key for good, and calls `wake` for everyone.
    pub fn close(&self, mut wake: impl FnMut(u64)) {
        self.0.close(&mut wake);
    }
}

/// A bounded queue of numbers. A number may stand for an item that is kept elsewhere.
pub struct Numbers(wait::Numbers);

value!(Numbers);

impl Numbers {
    /// An empty queue with room for this many.
    pub fn new(capacity: NonZeroUsize) -> Self {
        match wait::Numbers::new(capacity.get()) {
            Some(numbers) => Numbers(numbers),
            None => unreachable!("only a capacity of 0 gives none"),
        }
    }

    /// Takes the number only if it is `Ready(Ok(()))`, and then calls `wake` for each task that waited for one.
    pub fn poll_push(&self, number: u64, mut wake: impl FnMut(u64)) -> Poll<Result<(), Closed>> {
        match self.0.poll_push(number, &mut wake) {
            Some(answer) => Poll::Ready(answer.map_err(|()| Closed)),
            None => Poll::Pending(Wait {
                key: Key::RoomFor(1),
            }),
        }
    }

    /// The oldest number, or `None` once the queue is closed and empty. It calls `wake` for each task that waited for
    /// room.
    pub fn poll_pop(&self, mut wake: impl FnMut(u64)) -> Poll<Option<u64>> {
        match self.0.poll_pop(&mut wake) {
            Some(number) => Poll::Ready(number),
            None => Poll::Pending(Wait {
                key: Key::AtLeast(1),
            }),
        }
    }

    /// Waits, unless the key is met by now.
    pub fn register(&self, task: u64, wait: Wait) -> Registered {
        registered(self.0.register(task, wait.key.raw()))
    }

    /// Forgets all waits of this task, as when something else woke it.
    pub fn cancel(&self, task: u64) {
        self.0.cancel(task);
    }

    /// Refuses further pushes, and calls `wake` for everyone. What is queued can still be popped.
    pub fn close(&self, mut wake: impl FnMut(u64)) {
        self.0.close(&mut wake);
    }
}

/// Which task runs next, for threads that share it. A task that is woken while it runs is run again.
pub struct Scheduler(wait::Scheduler);

value!(Scheduler);

impl Default for Scheduler {
    fn default() -> Self {
        Self::new()
    }
}

impl Scheduler {
    /// Without tasks.
    pub fn new() -> Self {
        Scheduler(wait::Scheduler::new())
    }

    /// The id of a new task, which is ready. It is `None` if there are 2^32 tasks.
    pub fn spawn(&self) -> Option<u64> {
        self.0.spawn()
    }

    /// Makes the task run, or run again if it is running. Says if there is one more for `next`, so that a thread that
    /// sleeps can be told.
    pub fn wake(&self, task: u64) -> bool {
        self.0.wake(task)
    }

    /// The task that has been ready for longest. Poll it, then call `park` or `finish`.
    pub fn next(&self) -> Option<u64> {
        self.0.next()
    }

    /// The task's poll was pending. If it was woken in the meantime it is ready again, and this says so.
    pub fn park(&self, task: u64) -> bool {
        self.0.park(task)
    }

    /// The running task is done. Its id never names another task.
    pub fn finish(&self, task: u64) {
        self.0.finish(task);
    }
}
