//! The numbers of packets that come and go.

use super::super::receive_timestamps::Log;
use super::super::spaces::{NumberSpace, PacketNumberFilter};
use super::lost::frame;
use super::sent::plain;
use super::trail::space;
use super::{LAST, note_bytes, note_flag, note_ranges, note_some, note_time, var};
use crate::entropy::{self, pick};
use crate::packet::SpaceId;
use crate::range_set::ArrayRangeSet;
use crate::script::Ack;
use crate::{Duration, duration_nanos, frame::AckFrequency, instant};

/// What came in a space.
pub(crate) struct Received {
    /// `kuic` makes a `PendingAcks` only with a space.
    space: NumberSpace,
    times: Log,
}

impl Received {
    pub(crate) fn new(most: u64, exponent: u8) -> Self {
        Self {
            space: NumberSpace::new(instant(0)),
            times: Log::new(most, u64::from(exponent % 20)),
        }
    }

    pub(crate) fn take(&mut self, packet: u64, now: u64, asks: bool, log: &mut Vec<u64>) {
        let (packet, now) = (packet.min(LAST), instant(now));
        let is_known = self.space.dedup.insert(packet);
        note_flag(log, is_known);
        if !is_known {
            let acks = &mut self.space.pending_acks;
            acks.insert_one(packet, now);
            self.times.received(packet, now, 8);
            note_flag(
                log,
                acks.packet_received(now, packet, asks, &self.space.dedup),
            );
        }
    }

    pub(crate) fn missing(&self, low: u64, high: u64, log: &mut Vec<u64>) {
        note_some(log, self.space.dedup.missing(low, high));
    }

    pub(crate) fn send(&mut self, room: usize, log: &mut Vec<u64>) {
        let acks = &mut self.space.pending_acks;
        if acks.can_send_with_other_frames() {
            if self.times.any(acks.ranges()) {
                let mut out = Vec::new();
                self.times.encode(acks.ranges(), room.max(1), &mut out);
                note_bytes(log, &out);
            }
            acks.acks_sent();
        }
    }

    pub(crate) fn forget(&mut self, upto: u64) {
        self.space.pending_acks.subtract_below(upto.min(LAST));
    }

    pub(crate) fn ask(&mut self, eliciting: u64, reordering: u64) {
        let frame = AckFrequency {
            sequence: var(0),
            ack_eliciting_threshold: var(eliciting),
            request_max_ack_delay: var(0),
            reordering_threshold: var(reordering),
        };
        self.space.pending_acks.set_ack_frequency_params(&frame);
        let mut other = NumberSpace::new(instant(0)).pending_acks;
        other.follow(&self.space.pending_acks);
        self.space.pending_acks.follow(&other);
    }

    pub(crate) fn set_due(&mut self) {
        self.space.pending_acks.set_immediate_ack_required();
    }

    pub(crate) fn on_timeout(&mut self) {
        self.space.pending_acks.on_max_ack_delay_timeout();
    }

    pub(crate) fn clear(&mut self) {
        self.times.clear();
    }

    pub(crate) fn note(&self, now: u64, log: &mut Vec<u64>) {
        let acks = &self.space.pending_acks;
        let (now, delay) = (instant(now), Duration::from_nanos(5));
        note_ranges(log, acks.ranges());
        log.push(duration_nanos(acks.ack_delay(now)));
        note_time(log, acks.max_ack_delay_timeout(delay));
        note_flag(log, acks.held_since(now, delay));
        note_flag(log, acks.can_send());
        note_flag(log, acks.can_send_with_other_frames());
        note_flag(log, acks.heard_since_sent());
        note_flag(log, acks.maybe_ack_non_eliciting());
        note_flag(log, self.space.dedup.any());
        let (eliciting, reordering) = acks.asked();
        log.push(eliciting);
        log.push(reordering);
    }
}

/// The numbers that are sent, and those that are skipped.
pub(crate) struct Sending {
    space: NumberSpace,
    filter: PacketNumberFilter,
}

impl Sending {
    pub(crate) fn new(draw: u64) -> Self {
        pick(&draw.to_le_bytes());
        Self {
            space: NumberSpace::new(instant(0)),
            filter: PacketNumberFilter::new(&mut entropy::rng()),
        }
    }

    pub(crate) fn send(&mut self, draw: u64, log: &mut Vec<u64>) {
        pick(&draw.to_le_bytes());
        log.push(self.filter.peek(&self.space));
        let number = self.filter.allocate(&mut entropy::rng(), &mut self.space);
        note_some(log, Some(number));
        self.space
            .sent_packets
            .insert(number, plain(0, 0, 1200, true));
        log.push(self.next());
    }

    pub(crate) fn next(&self) -> u64 {
        self.space.next_packet_number
    }

    pub(crate) fn remove(&mut self, number: u64) {
        self.space.sent_packets.remove(number);
    }

    pub(crate) fn newly_acked(&self, kind: u8, ack: &Ack, log: &mut Vec<u64>) {
        let Some(ack) = frame(ack) else { return };
        let mut newly = ArrayRangeSet::new();
        let answer = self
            .space
            .newly_acked(&self.filter, space(kind), &ack, &mut newly);
        note_flag(log, answer.is_ok());
        note_ranges(log, &newly);
    }

    pub(crate) fn acked(&self, first: u64, last: u64, log: &mut Vec<u64>) {
        let answer = self.filter.check_ack(SpaceId::Data, first..=last);
        note_flag(log, answer.is_err());
    }
}
