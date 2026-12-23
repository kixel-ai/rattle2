//! What kodecs-h264 encodes with today: `kernels.rs` is its own `kodecs-h264/src/encode/kernels.rs`, unchanged but
//! without its tests, at
//! https://github.com/moq-dev/kodecs/tree/0fce471e53f72eb0ce1f019874ea9d7c5425a2c9, whose license is
//! `rattle/h264_transform/LICENSE`. It takes four blocks at once, with AVX2 or NEON where the CPU has them.

#[rustfmt::skip]
#[allow(dead_code, reason = "the benchmarks call only some of it")]
pub mod kernels;

/// What it finds beside it, from the scalar kernels that it replaced.
mod transform {
    pub use crate::scalar::QUANT;
}
