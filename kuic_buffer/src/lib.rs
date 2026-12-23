//! `kuic`'s reassembly and send buffers, on ones that Rattle proved, with the types that `kuic` calls them with. They keep
//! a stream's bytes in slabs of their own, so `Bytes` are only here.
//!
//! ```
//! use rattle_kuic_buffer::{Assembler, SendBuffer};
//!
//! let mut sender = SendBuffer::new();
//! sender.write(b"hello world");
//! let (range, _) = sender.poll_transmit(1200);
//!
//! let mut receiver = Assembler::new(64 * 1024);
//! let mut offset = range.start;
//! for bytes in sender.get(range.clone()) {
//!     assert!(receiver.insert(offset, bytes));
//!     offset += bytes.len() as u64;
//! }
//! assert_eq!(receiver.read(usize::MAX).as_deref(), Some(&b"hello world"[..]));
//! sender.ack(range);
//! assert!(sender.is_fully_acked());
//! ```
//!
//! Rattle proved the MIR of both. This crate, and the translation of that MIR to Rust, are only tested.

#![forbid(unsafe_code)]
#![deny(
    clippy::arithmetic_side_effects,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::unwrap_used
)]

use std::ops::Range;

use bytes::Bytes;

/// Puts the frames of a stream back in order.
pub struct Assembler(kuic_buffer::Assembler);

impl Assembler {
    /// `window` is how many bytes after the ones that were read the peer may send, so it is the most that this buffers.
    pub fn new(window: u64) -> Self {
        Self(kuic_buffer::Assembler::new(window))
    }

    /// Keeps the bytes that it doesn't have yet. `false`, and nothing changes, if they end after the window.
    #[must_use = "a peer that sends past the window breaks QUIC"]
    pub fn insert(&mut self, offset: u64, bytes: &[u8]) -> bool {
        self.0.insert(offset, bytes)
    }

    /// Takes the next bytes, at most `max`, and fewer if they are in two pieces. `None` if the next one didn't come yet.
    pub fn read(&mut self, max: usize) -> Option<Bytes> {
        self.0.read(max).map(Bytes::from)
    }

    /// Takes the next bytes to the front of `out`, and returns how many: fewer than it has only if the next one didn't come
    /// yet. Unlike `read` it doesn't allocate for each piece, except while a peer's many gaps have the bytes in one window.
    #[must_use = "says how many bytes of `out` are the stream's"]
    pub fn read_into(&mut self, out: &mut [u8]) -> usize {
        self.0.read_into(out)
    }

    /// Where the next read begins.
    pub fn bytes_read(&self) -> u64 {
        self.0.bytes_read()
    }

    /// How many bytes came and weren't read.
    pub fn buffered(&self) -> u64 {
        self.0.buffered()
    }

    /// How much memory the bytes take.
    pub fn allocated(&self) -> u64 {
        self.0.allocated()
    }

    /// How many bytes before `end` weren't read, whether they came or not.
    pub fn unread_before(&self, end: u64) -> u64 {
        self.0.unread_before(end)
    }

    /// Whether every byte before `end` came.
    pub fn is_contiguous_to(&self, end: u64) -> bool {
        self.0.is_contiguous_to(end)
    }

    /// Forgets the bytes at `end` or later.
    pub fn truncate(&mut self, end: u64) {
        self.0.truncate(end);
    }

    /// Forgets all bytes that weren't read, and frees their memory.
    pub fn clear(&mut self) {
        self.0.clear();
    }
}

/// Keeps what was written to a stream until the peer has it, and says what to send next.
pub struct SendBuffer(kuic_buffer::SendBuffer);

impl Default for SendBuffer {
    fn default() -> Self {
        Self::new()
    }
}

impl SendBuffer {
    /// An empty stream.
    pub fn new() -> Self {
        Self(kuic_buffer::SendBuffer::new())
    }

    /// Adds bytes at the end, and returns how many. It stops early only if the stream would reach 2^62.
    pub fn write(&mut self, bytes: &[u8]) -> usize {
        self.0.write(bytes)
    }

    /// The peer has these.
    pub fn ack(&mut self, range: Range<u64>) {
        kuic_buffer::ack(&mut self.0, range.start, range.end);
    }

    /// These were lost.
    pub fn retransmit(&mut self, range: Range<u64>) {
        kuic_buffer::retransmit(&mut self.0, range.start, range.end);
    }

    /// What to send next in `space` bytes, 16 at least, and whether the frame has to say how long it is.
    /// The frame's type and stream ID aren't part of `space`.
    pub fn poll_transmit(&mut self, space: usize) -> (Range<u64>, bool) {
        carried(&self.0.poll_transmit(space))
    }

    /// The same for the front of this range, without that it counts as sent or lost.
    pub fn duplicate(&self, range: Range<u64>, space: usize) -> Option<(Range<u64>, bool)> {
        kuic_buffer::duplicate(&self.0, range.start, range.end, space).map(|it| carried(&it))
    }

    /// The bytes of a range, in the pieces that they are in.
    pub fn get(&self, range: Range<u64>) -> impl Iterator<Item = &[u8]> {
        let mut at = range.start;
        std::iter::from_fn(move || {
            let bytes = self.0.get(at, range.end);
            at = at.saturating_add(bytes.len() as u64);
            (!bytes.is_empty()).then_some(bytes)
        })
    }

    /// Whether the front that the peer has lacks some of these.
    pub fn unacked(&self, range: Range<u64>) -> bool {
        kuic_buffer::unacked(&self.0, range.start, range.end)
    }

    /// Forgets the bytes at `end` or later. The stream then ends there.
    pub fn truncate(&mut self, end: u64) {
        self.0.truncate(end);
    }

    /// Where the next write begins.
    pub fn offset(&self) -> u64 {
        self.0.offset()
    }

    /// All before this was sent once at least.
    pub fn sent(&self) -> u64 {
        self.0.sent()
    }

    /// The peer has everything before this.
    pub fn acked(&self) -> u64 {
        self.0.acked()
    }

    /// Whether the peer has everything that was written.
    pub fn is_fully_acked(&self) -> bool {
        self.0.is_fully_acked()
    }

    /// Whether anything is new or lost.
    pub fn has_unsent_data(&self) -> bool {
        self.0.has_unsent_data()
    }

    /// How many bytes it keeps: all after `acked`, even those that the peer has beyond a gap.
    pub fn buffered(&self) -> u64 {
        self.0.buffered()
    }

    /// How much memory the bytes take.
    pub fn allocated(&self) -> u64 {
        self.0.allocated()
    }
}

fn carried(frame: &kuic_buffer::Frame) -> (Range<u64>, bool) {
    (frame.start()..frame.end(), frame.encode_length())
}
