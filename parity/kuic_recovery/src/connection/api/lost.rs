//! Packets that are lost, and what an ACK says of them and of congestion marks.

use super::super::lost_packets::LostPacket;
use super::super::spaces::NumberSpace;
use super::{note_flag, note_some, var};
use crate::frame::{self, EcnCounts};
use crate::script::Ack;
use crate::{Duration, instant};

/// An ACK as the peer sent it. None if it acknowledges a packet below 0, which no script makes.
pub(super) fn frame(ack: &Ack) -> Option<frame::Ack> {
    Some(frame::Ack {
        largest: ack.0,
        delay: 0,
        additional: ack.2.clone().into(),
        ecn: ack.3.map(counts),
        timestamps: None,
    })
}

fn counts((ect0, ect1, ce): (u64, u64, u64)) -> EcnCounts {
    let [ect0, ect1, ce] = [ect0, ect1, ce].map(|it| var(it).into_inner());
    EcnCounts { ect0, ect1, ce }
}

fn note_lost(log: &mut Vec<u64>, packet: &LostPacket) {
    log.extend([packet.number, packet.size.into()]);
    note_flag(log, packet.ecn);
    note_flag(log, packet.answered);
}

pub(crate) struct Lost(NumberSpace);

impl Lost {
    pub(crate) fn new() -> Self {
        Self(NumberSpace::new(instant(0)))
    }

    pub(crate) fn insert(
        &mut self,
        number: u64,
        now: u64,
        path_generation: u64,
        size: u16,
        ecn: bool,
        answered: bool,
    ) {
        self.0.lost_packets.insert(LostPacket {
            number,
            time_sent: instant(now),
            path_generation,
            size,
            ecn,
            answered,
        });
    }

    pub(crate) fn acked(&mut self, ack: &Ack, log: &mut Vec<u64>) {
        let Some(ack) = frame(ack) else { return };
        // The port has the last first. The order means nothing to a caller.
        let mut late = Vec::new();
        self.0.lost_packets.take_acked(&ack, |packet| {
            let mut notes = Vec::new();
            note_lost(&mut notes, packet);
            late.push(notes);
        });
        late.sort_by_key(|it| std::cmp::Reverse(it[0]));
        log.extend(late.iter().flatten());
        log.push(late.len() as u64);
    }

    pub(crate) fn expire(&mut self, now: u64, age: u64) {
        let age = Duration::from_nanos(age);
        self.0.lost_packets.expire(instant(now), age);
    }

    pub(crate) fn make_room(&mut self, now: u64, window: u64, in_flight: u64, log: &mut Vec<u64>) {
        let mut count = 0;
        let lost = &mut self.0.lost_packets;
        lost.make_room(instant(now), window, in_flight, |packet| {
            note_lost(log, packet);
            count += 1;
        });
        log.push(count);
    }

    pub(crate) fn forget_answers(&mut self) {
        self.0.lost_packets.forget_answers();
    }

    pub(crate) fn detect(&mut self, newly: u64, ect0: u64, ect1: u64, ce: u64, log: &mut Vec<u64>) {
        log.push(match self.0.detect_ecn(newly, counts((ect0, ect1, ce))) {
            Ok(congested) => congested.into(),
            Err("peer ECT(0) count regression") => 2,
            Err("peer ECT(1) count regression") => 3,
            Err("peer CE count regression") => 4,
            Err("ECN bleaching") => 5,
            Err("ECN corruption") => 6,
            Err(_) => unreachable!(),
        });
    }

    pub(crate) fn count(&mut self, acked: u64, forgotten: u64, marks: Option<(u64, u64, u64)>) {
        self.0.ecn_accounted += acked;
        self.0.ecn_prior_forgotten += forgotten;
        let marks = marks.map(counts);
        if forgotten == 0 {
            self.0.on_prior_path_acked(marks);
        } else {
            self.0.on_forgotten_marks(marks);
        }
    }

    pub(crate) fn note(&self, generation: u64, log: &mut Vec<u64>) {
        note_flag(log, self.0.lost_packets.all_spurious(generation));
        note_some(log, self.0.lost_packets.first());
        note_flag(log, self.0.lost_packets.is_empty());
        let marks = self.0.ecn_feedback;
        log.extend([marks.ect0, marks.ect1, marks.ce]);
        log.extend([self.0.ecn_prior_ce, self.0.ecn_prior_forgotten]);
    }
}
