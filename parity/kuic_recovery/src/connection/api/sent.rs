//! Packets that wait for an answer.

use super::super::sent_packets::SentPackets;
use super::super::spaces::SentPacket;
use super::{LAST, note_flag, note_some};
use crate::congestion::Packet;
use crate::{instant, nanos};

/// A packet that carries nothing.
pub(super) fn plain(generation: u64, now: u64, size: u16, asks: bool) -> SentPacket {
    SentPacket {
        path_generation: generation,
        time_sent: instant(now),
        size,
        ack_eliciting: asks,
        congestion: None,
        largest_acked: None,
        retransmits: Default::default(),
        stream_frames: Default::default(),
        bandwidth_probe: false,
        ecn: false,
    }
}

/// Notes what the congestion controller hears of a packet.
pub(super) fn note_stamp(log: &mut Vec<u64>, stamp: Option<Packet>) {
    let Some(it) = stamp else {
        return log.push(0);
    };
    log.push(it.delivered);
    log.extend([it.delivered_time, it.first_send_time].map(nanos));
    log.extend([it.lost, it.tx_in_flight.into()]);
    note_flag(log, it.is_app_limited);
    // `kuic` has clusters of probes only with a feature for experiments.
    log.push(0);
}

fn note_packet(log: &mut Vec<u64>, packet: Option<&SentPacket>) {
    match packet {
        Some(it) => {
            log.extend([nanos(it.time_sent), it.size.into()]);
            note_flag(log, it.ack_eliciting);
            note_stamp(log, it.congestion);
        }
        None => log.push(7),
    }
}

pub(crate) struct Sent(SentPackets);

impl Sent {
    pub(crate) fn new() -> Self {
        Self(SentPackets::default())
    }

    pub(crate) fn insert(
        &mut self,
        number: u64,
        now: u64,
        size: u16,
        asks: bool,
        log: &mut Vec<u64>,
    ) {
        if number > LAST || self.0.last().is_some_and(|last| number <= last) {
            return;
        }
        let forgotten = self.0.insert(number, plain(0, now, size, asks));
        note_packet(log, forgotten.as_ref());
    }

    pub(crate) fn remove(&mut self, number: u64, log: &mut Vec<u64>) {
        note_packet(log, self.0.remove(number).as_ref());
    }

    pub(crate) fn take(&mut self, low: u64, high: u64, log: &mut Vec<u64>) {
        let taken = if low < high {
            self.0.take_range(low..high)
        } else {
            Vec::new()
        };
        for (number, packet) in &taken {
            log.push(*number);
            note_packet(log, Some(packet));
        }
        log.push(taken.len() as u64);
    }

    pub(crate) fn note(&self, number: u64, log: &mut Vec<u64>) {
        note_packet(log, self.0.get(number));
        note_some(log, self.0.range(number..).next().map(|it| it.0));
        note_some(log, self.0.last());
        note_flag(log, self.0.has_in_flight());
    }
}
