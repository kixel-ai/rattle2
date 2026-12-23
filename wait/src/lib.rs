//! Waiting without lost or spurious wakeups, on an engine that Rattle proved.
//!
//! A poll that can't finish returns a [`Wait`], which is a plain value. Registering it is a separate step, and says if
//! the wait is over by now. Whoever waits is a number, such as a task of a [`Scheduler`].
//!
//! ```
//! use rattle_wait::{Key, Notifier, Poll, Registered};
//!
//! let notifier = Notifier::new();
//! let Poll::Pending(wait) = notifier.poll(Key::VersionGt(0)) else { unreachable!() };
//! assert_eq!(notifier.register(7, wait), Registered::Waiting);
//!
//! let mut woken = Vec::new();
//! assert_eq!(notifier.publish(|task| woken.push(task)), Ok(1));
//! assert_eq!(woken, [7]);
//! ```
//!
//! [`Notifier`], [`Numbers`] and [`Scheduler`] are values too: `clone` makes an independent copy with the same waiters,
//! and two are equal if they do the same from now on. So a state of a model checker can hold them.
//!
//! Rattle proved the engine's MIR. This crate, and the translation of that MIR to Rust, are only tested. A callback that
//! panics aborts the process.

mod channel;
mod engine;

pub use channel::{Channel, Reader};
pub use engine::{Closed, Key, Notifier, Numbers, Poll, Registered, Scheduler, State, Wait};
