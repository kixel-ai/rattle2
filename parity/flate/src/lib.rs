//! moq's compressed frames, and how our codec and zlib-rs do on them.

/// `just ci` runs it too, on fewer random groups.
#[path = "../../../generated/flate/tests/zlib_rs/compare.rs"]
pub mod compare;
pub mod frames;
pub mod run;
pub mod tracks;
