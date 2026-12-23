//! What moq's two files need of the module around them.
#![allow(dead_code, reason = "moq's files have more than the benchmarks use")]

macro_rules! proof_with {
    ($($t:tt)*) => {};
}
macro_rules! proof {
    ($($t:tt)*) => {};
}

#[allow(
    unexpected_cfgs,
    clippy::undocumented_unsafe_blocks,
    reason = "moq's own file"
)]
mod segment;

mod safe;

use bytes::Bytes;
use std::ops::Range;

/// A frame of at most one segment, as `frame.rs` keeps it.
pub trait Frame {
    fn new(len: usize) -> Self;
    fn append(&mut self, at: usize, chunk: &[u8], len: usize);
    /// What a reader gets of the bytes up to `written`.
    fn slice(&mut self, range: Range<usize>, written: usize) -> Bytes;
    fn seal(self, len: usize) -> Bytes;
}

/// `feature = "unsafe"`.
pub struct Unsafe(segment::Open);

/// Without it.
pub struct Safe(safe::Open);

impl Frame for Unsafe {
    fn new(len: usize) -> Self {
        Unsafe(segment::Open::new(len))
    }

    fn append(&mut self, at: usize, chunk: &[u8], len: usize) {
        self.0.append(at, chunk, len);
    }

    fn slice(&mut self, range: Range<usize>, written: usize) -> Bytes {
        segment::share(&mut self.0.shared, &self.0.segment, range, 0, written)
    }

    fn seal(self, len: usize) -> Bytes {
        self.0.seal(len)
    }
}

impl Frame for Safe {
    fn new(len: usize) -> Self {
        Safe(safe::Open::new(len))
    }

    fn append(&mut self, at: usize, chunk: &[u8], len: usize) {
        self.0.append(at, chunk, len);
    }

    fn slice(&mut self, range: Range<usize>, written: usize) -> Bytes {
        self.0.slice(range, written, 0)
    }

    fn seal(self, len: usize) -> Bytes {
        self.0.seal(len)
    }
}
