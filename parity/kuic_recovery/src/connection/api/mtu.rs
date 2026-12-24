//! How large the packets of a path may be.

use super::super::mtud::MtuDiscovery;
use super::{note_flag, note_some};
use crate::packet::SpaceId;
use crate::transport::mtu;
use crate::{Duration, instant};

pub(crate) struct Mtu(MtuDiscovery);

impl Mtu {
    pub(crate) fn new(initial: u16, min: u16, settings: Option<(u16, u16, u64, u64)>) -> Self {
        let Some((upper_bound, minimum_change, interval, cooldown)) = settings else {
            return Self(MtuDiscovery::disabled(initial, min));
        };
        let config = mtu::Config {
            interval: Duration::from_nanos(interval),
            upper_bound,
            minimum_change,
            black_hole_cooldown: Duration::from_nanos(cooldown),
        };
        Self(MtuDiscovery::new(initial, min, config))
    }

    pub(crate) fn limit(&mut self, most: u16) {
        self.0.on_peer_max_udp_payload_size_received(most);
    }

    pub(crate) fn send(&mut self, now: u64, number: u64, log: &mut Vec<u64>) -> bool {
        let Some(size) = self.0.poll_transmit(instant(now)) else {
            return false;
        };
        log.push(size.into());
        self.0.on_probe_sent(number, size);
        true
    }

    pub(crate) fn acked(&mut self, number: u64, size: u16, log: &mut Vec<u64>) {
        note_flag(log, self.0.on_acked(SpaceId::Data, number, size));
        note_flag(log, self.0.on_acked(SpaceId::Initial, number, size));
    }

    pub(crate) fn lost(&mut self, number: u64, size: u16) {
        self.0.on_non_probe_lost(SpaceId::Data, number, size);
        self.0.on_non_probe_lost(SpaceId::Handshake, number, size);
    }

    pub(crate) fn probe_lost(&mut self) {
        if self.probe().is_some() {
            self.0.on_probe_lost();
        }
    }

    pub(crate) fn detect(&mut self, now: u64, log: &mut Vec<u64>) {
        note_flag(log, self.0.black_hole_detected(instant(now)));
    }

    pub(crate) fn fork(&mut self) {
        self.0 = self.0.fork();
    }

    pub(crate) fn probe(&self) -> Option<u64> {
        self.0.in_flight_mtu_probe(SpaceId::Data)
    }

    pub(crate) fn size(&self) -> u16 {
        self.0.current_mtu()
    }

    pub(crate) fn note(&self, log: &mut Vec<u64>) {
        log.push(self.size().into());
        note_some(log, self.probe());
        note_some(log, self.0.in_flight_mtu_probe(SpaceId::Initial));
    }
}
