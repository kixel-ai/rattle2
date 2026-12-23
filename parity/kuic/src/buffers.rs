//! What the script of `kuic_buffer` calls, by the names that `rattle/kuic_buffer/src/buffers.rs` has for the port. It is
//! where `kuic` has its `connection`, so that it can see both.

#[allow(dead_code, reason = "kuic uses all of it")]
#[path = "../../../.tmp/kuic/connection/assembler.rs"]
mod assembler;
#[allow(dead_code, reason = "the same")]
#[path = "../../../.tmp/kuic/connection/send_buffer.rs"]
mod send_buffer;

use std::ops::Range;

use assembler::Assembler;
use bytes::Bytes;

/// `kuic`'s methods are only for this module, so the script has these.
pub(crate) struct Assembling(Assembler);

impl Assembling {
    pub(crate) fn bytes_read(&self) -> u64 {
        self.0.bytes_read()
    }

    pub(crate) fn unread_before(&self, end: u64) -> u64 {
        self.0.unread_before(end)
    }

    pub(crate) fn is_contiguous_to(&self, end: u64) -> bool {
        self.0.is_contiguous_to(end)
    }

    pub(crate) fn truncate(&mut self, end: u64) {
        self.0.truncate(end);
    }

    pub(crate) fn clear(&mut self) {
        self.0.clear();
    }
}

pub(crate) fn assembler() -> Assembling {
    Assembling(Assembler::new())
}

pub(crate) fn insert(it: &mut Assembling, offset: u64, bytes: &[u8]) {
    // As if it came in a datagram of its own.
    it.0.insert(offset, Bytes::copy_from_slice(bytes), bytes.len() + 40);
}

pub(crate) fn read(it: &mut Assembling, max: usize) -> Option<Bytes> {
    it.0.read(max)
}

pub(crate) struct SendBuffer(send_buffer::SendBuffer);

impl SendBuffer {
    pub(crate) fn offset(&self) -> u64 {
        self.0.offset()
    }

    pub(crate) fn sent(&self) -> u64 {
        self.0.sent()
    }

    pub(crate) fn acked(&self) -> u64 {
        self.0.acked()
    }

    pub(crate) fn is_fully_acked(&self) -> bool {
        self.0.is_fully_acked()
    }

    pub(crate) fn has_unsent_data(&self) -> bool {
        self.0.has_unsent_data()
    }

    pub(crate) fn unacked(&self, range: Range<u64>) -> bool {
        self.0.unacked(range)
    }

    pub(crate) fn truncate(&mut self, end: u64) {
        self.0.truncate(end);
    }
}

pub(crate) fn send_buffer() -> SendBuffer {
    SendBuffer(send_buffer::SendBuffer::new())
}

pub(crate) fn write(it: &mut SendBuffer, bytes: &[u8]) {
    it.0.write(Bytes::copy_from_slice(bytes));
}

pub(crate) fn ack(it: &mut SendBuffer, start: u64, end: u64) {
    it.0.ack(start..end);
}

pub(crate) fn retransmit(it: &mut SendBuffer, start: u64, end: u64) {
    it.0.retransmit(start..end);
}

pub(crate) fn poll_transmit(it: &mut SendBuffer, max: usize) -> (Range<u64>, bool) {
    it.0.poll_transmit(max)
}

pub(crate) fn duplicate(
    it: &SendBuffer,
    start: u64,
    end: u64,
    max: usize,
) -> Option<(Range<u64>, bool)> {
    it.0.duplicate(start..end, max)
}

pub(crate) fn get(it: &SendBuffer, start: u64, end: u64) -> Vec<u8> {
    it.0.get(start..end).flatten().copied().collect()
}

pub(crate) fn acks(it: &SendBuffer) -> Vec<Range<u64>> {
    it.0.acks.overlapping(0..u64::MAX).collect()
}
