//! A track fanout with one engine per worker thread, which Rattle proved, and bounded queues between them.
//!
//! No worker reads another's state. A track has one worker that publishes it, and each other worker with readers of that
//! track subscribes there, and copies its groups. A worker that falls behind loses groups, which its readers count, and
//! holds nobody up.
//!
//! ```
//! use rattle_worker::{Config, mesh};
//!
//! let mut workers = mesh(2, Config::default());
//! let track = workers.iter_mut().map(|it| it.engine.track(0)).last().flatten().expect("a track");
//! let reader = workers[1].engine.open(track).expect("a reader");
//! workers[1].pump(); // subscribes
//! workers[0].pump();
//! workers[0].engine.publish(track, b"hello");
//! workers[0].pump();
//! workers[1].pump();
//! assert_eq!(workers[1].engine.poll().map(|it| workers[1].engine.bytes(it)), Some(Some(&b"hello"[..])));
//! workers[1].engine.done(reader);
//! ```
//!
//! Rattle proved the MIR of [`Engine`]. Its translation to Rust, the [`queue`] and the [`Worker`] are only tested.

#![deny(
    clippy::arithmetic_side_effects,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::unwrap_used
)]

mod bell;
mod mesh;
pub mod queue;

pub use mesh::{Config, Worker, mesh};
pub use worker::{Engine, Message, Reader};
