//! The parsers of moq-mux that need no IO, on a core that Rattle proved: Annex B and AV1 streams, fragmented MP4, and
//! timestamps. They borrow what they read, and keep no clock.
//!
//! ```
//! let stream = [0, 0, 1, 0x67, 1, 0, 0, 0, 1, 0x65, 2];
//! let units: Vec<_> = rattle_mux::annexb::units(&stream).map(Result::ok).collect();
//! assert_eq!(units, [Some(&[0x67, 1][..]), Some(&[0x65, 2])]);
//! ```
//!
//! Rattle proved the MIR of the core: whatever the bytes are, it ends, and never panics, overflows or reads outside them. This
//! crate, and the translation of that MIR to Rust, are only tested.

#![forbid(unsafe_code)]
#![deny(
    clippy::arithmetic_side_effects,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::unwrap_used
)]

pub mod annexb;
pub mod av1;
pub mod fmp4;
pub mod time;

use moq_mux_core::Span;

/// A span's bytes, and those behind it.
#[expect(
    clippy::indexing_slicing,
    reason = "Rattle proved that each span is in the bytes that it was found in, so only a wrong translation panics"
)]
fn split(data: &[u8], span: Span) -> (&[u8], &[u8]) {
    (&data[span.start()..span.end()], &data[span.end()..])
}
