//! What the script of `kuic_buffer` calls, by the names that `rattle/kuic_buffer/src/buffers.rs` has for the port. It is
//! where `kuic` has its `connection`, so that it can see both.

#[allow(dead_code, reason = "kuic uses all of it")]
#[path = "../../../.tmp/kuic/moq/rs/kuic/src/connection/assembler.rs"]
mod assembler;
#[allow(dead_code, reason = "the same")]
#[path = "../../../.tmp/kuic/moq/rs/kuic/src/connection/send_buffer.rs"]
mod send_buffer;

use std::ops::Range;

use assembler::Assembler;
use bytes::Bytes;

/// `kuic`'s methods are only for this module, so the script has these.
pub struct Assembling(Assembler);

impl Assembling {
    /// Without a copy, and with the size of the datagram that the bytes are in.
    pub fn insert(&mut self, offset: u64, bytes: Bytes, allocation_size: usize) {
        self.0.insert(offset, bytes, allocation_size);
    }

    pub fn read(&mut self, max: usize) -> Option<Bytes> {
        self.0.read(max)
    }

    pub fn bytes_read(&self) -> u64 {
        self.0.bytes_read()
    }

    pub fn unread_before(&self, end: u64) -> u64 {
        self.0.unread_before(end)
    }

    pub fn is_contiguous_to(&self, end: u64) -> bool {
        self.0.is_contiguous_to(end)
    }

    pub fn truncate(&mut self, end: u64) {
        self.0.truncate(end);
    }

    pub fn clear(&mut self) {
        self.0.clear();
    }
}

pub fn assembler() -> Assembling {
    Assembling(Assembler::new())
}

pub fn insert(it: &mut Assembling, offset: u64, bytes: &[u8]) {
    // As if it came in a datagram of its own.
    it.insert(offset, Bytes::copy_from_slice(bytes), bytes.len() + 40);
}

pub fn read(it: &mut Assembling, max: usize) -> Option<Bytes> {
    it.read(max)
}

/// As `kuic`'s streams fill a reader's buffer.
pub fn read_into(it: &mut Assembling, out: &mut [u8]) -> usize {
    let mut done = 0;
    while done < out.len() {
        let Some(chunk) = it.read(out.len() - done) else {
            break;
        };
        out[done..done + chunk.len()].copy_from_slice(&chunk);
        done += chunk.len();
    }
    done
}

pub struct SendBuffer(send_buffer::SendBuffer);

impl SendBuffer {
    /// Without a copy.
    pub fn write(&mut self, bytes: Bytes) {
        self.0.write(bytes);
    }

    pub fn ack(&mut self, range: Range<u64>) {
        self.0.ack(range);
    }

    pub fn retransmit(&mut self, range: Range<u64>) {
        self.0.retransmit(range);
    }

    pub fn poll_transmit(&mut self, max: usize) -> (Range<u64>, bool) {
        self.0.poll_transmit(max)
    }

    /// The bytes of a range, in the writes that they came in.
    pub fn get(&self, range: Range<u64>) -> impl Iterator<Item = &[u8]> {
        self.0.get(range)
    }

    pub fn offset(&self) -> u64 {
        self.0.offset()
    }

    pub fn sent(&self) -> u64 {
        self.0.sent()
    }

    pub fn acked(&self) -> u64 {
        self.0.acked()
    }

    pub fn is_fully_acked(&self) -> bool {
        self.0.is_fully_acked()
    }

    pub fn has_unsent_data(&self) -> bool {
        self.0.has_unsent_data()
    }

    pub fn unacked(&self, range: Range<u64>) -> bool {
        self.0.unacked(range)
    }

    pub fn truncate(&mut self, end: u64) {
        self.0.truncate(end);
    }
}

pub fn send_buffer() -> SendBuffer {
    SendBuffer(send_buffer::SendBuffer::new())
}

pub fn write(it: &mut SendBuffer, bytes: &[u8]) {
    it.write(Bytes::copy_from_slice(bytes));
}

pub fn ack(it: &mut SendBuffer, start: u64, end: u64) {
    it.ack(start..end);
}

pub fn retransmit(it: &mut SendBuffer, start: u64, end: u64) {
    it.retransmit(start..end);
}

pub fn poll_transmit(it: &mut SendBuffer, max: usize) -> (Range<u64>, bool) {
    it.poll_transmit(max)
}

pub fn duplicate(it: &SendBuffer, start: u64, end: u64, max: usize) -> Option<(Range<u64>, bool)> {
    it.0.duplicate(start..end, max)
}

pub fn get(it: &SendBuffer, start: u64, end: u64) -> Vec<u8> {
    it.get(start..end).flatten().copied().collect()
}

pub fn acks(it: &SendBuffer) -> Vec<Range<u64>> {
    it.0.acks.overlapping(0..u64::MAX).collect()
}
