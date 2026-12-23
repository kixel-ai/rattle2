//! What Rust keeps of moq-net's model: the DEFLATE codec, whose every step [`moq_model`] checks, and the random numbers that
//! keep a peer from choosing keys that collide.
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
//! Rattle proved the MIR that decides where the codec may write, how long a frame gets and when it is whole. The codec,
//! this crate and the translation of that MIR to Rust are only tested.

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

pub use error::Error;
pub use flate::{Decoder, Encoder};
pub use moq_model::bound;
pub use peer::PeerMap;
