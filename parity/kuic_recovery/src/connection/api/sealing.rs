//! A connection that seals packets on its paths, with `kuic`'s own numbers and headers.

use super::super::spaces::{NumberSpace, PacketNumberFilter};
use super::keys::{Mask, Seal};
use super::note_bytes;
use crate::entropy::{self, pick};
use crate::packet::{Header, PacketNumber};
use crate::{ConnectionId, instant, path};

const PATHS: usize = 1000;

struct Lane {
    space: NumberSpace,
    filter: PacketNumberFilter,
}

impl Lane {
    fn new(draw: u64) -> Self {
        pick(&draw.to_le_bytes());
        Self {
            space: NumberSpace::new(instant(0)),
            filter: PacketNumberFilter::new(&mut entropy::rng()),
        }
    }
}

pub(crate) struct Sealing {
    key: Seal,
    lanes: Vec<Option<Lane>>,
    phase: bool,
}

impl Sealing {
    pub(crate) fn new(secret: u8, draw: u64) -> Self {
        Self {
            key: Seal(secret),
            lanes: vec![Some(Lane::new(draw))],
            phase: false,
        }
    }

    pub(crate) fn open(&mut self, draw: u64) {
        if self.lanes.len() < PATHS {
            self.lanes.push(Some(Lane::new(draw)));
        }
    }

    pub(crate) fn close(&mut self, path: usize) {
        if let Some(lane) = self.lanes.get_mut(path) {
            *lane = None;
        }
    }

    pub(crate) fn begin(&mut self, path: usize, draw: u64) -> Option<u64> {
        let lane = self.lanes.get_mut(path)?.as_mut()?;
        pick(&draw.to_le_bytes());
        Some(lane.filter.allocate(&mut entropy::rng(), &mut lane.space))
    }

    pub(crate) fn update(&mut self, secret: u8) {
        self.key = Seal(secret);
        self.phase = !self.phase;
    }

    pub(crate) fn seal(
        &mut self,
        path: usize,
        draw: u64,
        distance: u64,
        payload: &[u8],
        log: &mut Vec<u64>,
    ) {
        let Some(number) = self.begin(path, draw) else {
            return;
        };
        let acked = number.saturating_sub(distance);
        let Some(short) = PacketNumber::new(number, acked) else {
            return;
        };
        let header = Header::Short {
            spin: distance % 2 == 1,
            key_phase: self.phase,
            dst_cid: ConnectionId::new(&[7; 8]),
            number: short,
        };
        let mut out = Vec::new();
        let partial = header.encode(&mut out, 1200);
        out.extend_from_slice(payload);
        // Six for the header's key, and the tag.
        out.extend([0; 6 + 3]);
        let id = path::Id(path as u32);
        partial.finish(&mut out, &Mask, Some((id, number, &self.key)));
        note_bytes(log, &out);
    }

    pub(crate) fn finish(self) {}
}
