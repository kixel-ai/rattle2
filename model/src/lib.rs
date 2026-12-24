//! What safe Rust gets of moq-net's model: the DEFLATE codec of [`flate`](::flate), and the random numbers that keep a peer
//! from choosing keys that collide.
//!
//! ```
//! use rattle_model::{Decoder, Encoder};
//!
//! let (mut encoder, mut decoder) = (Encoder::new(), Decoder::new());
//! for frame in [&b"a frame"[..], b"a frame like the last"] {
//!     let sent = encoder.frame(frame)?;
//!     assert_eq!(decoder.frame(&sent, frame.len())?.concat(), frame);
//! }
//! # Ok::<(), rattle_model::Error>(())
//! ```
//!
//! Rattle proved of the codec's MIR that a frame comes back as it was, what an answer or an error says of its bytes, and how
//! far its window and segments may grow. All else that a frame allocates, this crate, and the translation of that MIR to
//! Rust are only tested.

#![forbid(unsafe_code)]
#![deny(
    clippy::arithmetic_side_effects,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::unwrap_used
)]

mod error;
mod flate;
mod peer;

pub use self::flate::{Decoder, Encoder};
pub use error::Error;
pub use moq_model::bound;
pub use peer::PeerMap;
