//! What the scripts say of streams, in place of `kuic`'s own, which are another crate's to port.

use crate::frame::StreamMeta;
use crate::{StreamId, VarInt};

/// The streams with each of these, by the last three bits of their ID.
#[derive(Copy, Clone, Default)]
pub(crate) struct StreamsState {
    pub(crate) data_blocked: bool,
    pub(crate) resets: u8,
    pub(crate) stops: u8,
    pub(crate) flow: u8,
    pub(crate) blocked: u8,
    pub(crate) open: u8,
    /// What it was asked to send again.
    pub(crate) resent: u64,
}

fn has(bits: u8, id: StreamId) -> bool {
    bits >> (u64::from(id) & 7) & 1 == 1
}

impl StreamsState {
    pub(super) fn new(seed: u64) -> Self {
        let [data_blocked, resets, stops, flow, blocked, open, _, _] = seed.to_be_bytes();
        Self {
            data_blocked: data_blocked % 2 == 1,
            resets,
            stops,
            flow,
            blocked,
            open,
            resent: 0,
        }
    }

    pub(super) fn can_send_data_blocked(&self) -> bool {
        self.data_blocked
    }

    pub(super) fn can_send_reset(&self, id: StreamId) -> bool {
        has(self.resets, id)
    }

    pub(super) fn owes_stop_sending(&self, id: StreamId) -> bool {
        has(self.stops, id)
    }

    pub(super) fn can_send_flow_control(&self, id: StreamId) -> bool {
        has(self.flow, id)
    }

    pub(super) fn stream_data_blocked_limit(&self, id: StreamId) -> Option<VarInt> {
        has(self.blocked, id).then_some(VarInt::from_u32(0))
    }

    pub(super) fn retransmit(&mut self, frame: StreamMeta) -> bool {
        let is_open = has(self.open, frame.id);
        if is_open {
            let it = u64::from(frame.id) ^ frame.offsets.start ^ (frame.offsets.end << 20);
            self.resent = self.resent.wrapping_mul(31).wrapping_add(it);
        }
        is_open
    }

    pub(super) fn can_duplicate(&self, frame: &StreamMeta) -> bool {
        has(self.open, frame.id)
    }

    /// `kuic` writes the data of each. This writes a byte for each byte of data.
    pub(super) fn write_duplicates(
        &self,
        buf: &mut Vec<u8>,
        max_size: usize,
        frames: &[StreamMeta],
        written: &mut crate::frame::StreamMetaVec,
    ) {
        for frame in frames.iter().filter(|it| self.can_duplicate(it)) {
            let len = frame.offsets.end.saturating_sub(frame.offsets.start);
            let room = max_size.saturating_sub(buf.len());
            let Some(len) = usize::try_from(len).ok().filter(|it| *it <= room) else {
                continue;
            };
            buf.resize(buf.len() + len, u64::from(frame.id) as u8);
            written.push(frame.clone());
        }
    }
}
