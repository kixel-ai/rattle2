//! What a JSON track of moq-json sends, on a core that Rattle proved: a snapshot of a value, and then merge patches (RFC 7396)
//! that bring its readers to each next value. A [`stream`] is a log of values instead, and a [`window`] the last few of one.
//!
//! ```
//! use rattle_json::{Decoder, Encoder};
//! use serde_json::{Value, json};
//!
//! let (mut writer, mut reader) = (Encoder::new(Default::default()), Decoder::new(1 << 20));
//! for value in [json!({"name": "bunny", "live": true}), json!({"name": "bunny", "viewers": 3})] {
//!     let frame = writer.update(&value)?.expect("the value changed");
//!     if frame.is_snapshot() {
//!         reader.snapshot(frame.text())?;
//!     } else {
//!         assert_eq!(frame.text(), br#"{"live":null,"viewers":3}"#);
//!         reader.delta(frame.text())?;
//!     }
//!     frame.commit();
//!     assert_eq!(reader.value().map(|it| it.decode::<Value>()), Some(Ok(value)));
//! }
//! # Ok::<_, rattle_json::Error>(())
//! ```
//!
//! Rattle proved the MIR of the core. It takes a value as a block of bytes, and proved is that a reader who starts at any
//! snapshot has the writer's value after each frame, whatever it had before. This crate turns text and the types of `serde` into
//! blocks and back. It is only tested, as is the translation of that MIR to Rust.
//!
//! # Values
//!
//! - **Integers** from `i64::MIN` to `u64::MAX` are exact. Others become the nearest `f64`, as in moq-json.
//! - **Floats** are exact too. `1` and `1.0` differ, as do `0.0` and `-0.0`. An `f32` is what its shortest text says, and NaN
//!   and the infinities are null.
//! - **Null** in an object can't be in a patch, where it removes the member. Such a value is sent as a snapshot.
//! - **A key** that is repeated in an object is refused, by the writer too.
//! - **Depth** has a limit of 127 arrays and objects, which both sides refuse to pass.

#![forbid(unsafe_code)]
#![deny(
    clippy::arithmetic_side_effects,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::unwrap_used
)]

mod block;
mod decoder;
mod encoder;
mod error;
pub mod stream;
mod text;
mod value;
pub mod window;
mod write;

pub use decoder::Decoder;
pub use encoder::{Config, Encoder, Frame};
pub use error::Error;
pub use value::Value;
