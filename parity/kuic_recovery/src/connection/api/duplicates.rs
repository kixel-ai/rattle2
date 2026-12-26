//! Data that is sent twice to find more bandwidth.

use super::super::bandwidth_probe::{BandwidthProbe, Ready};
use super::super::paths::{Challenge, Path, PathMap};
use super::super::route::Many;
use super::super::spaces::{PacketNumberFilter, PacketSpace, PacketSpaces, Spaces};
use super::super::streams::StreamsState;
use super::super::{Conn, Established};
use super::control::{self, Control};
use super::keys::keys;
use super::resend::stream;
use super::sent::plain;
use super::{note_bytes, note_flag, note_time};
use crate::entropy::{self, pick};
use crate::frame::{StreamMeta, StreamMetaVec};
use crate::instant;
use crate::path::Id;

const HERE: Id = Id(0);

pub(crate) struct Probing(Conn<Many>);

impl Probing {
    pub(crate) fn new(streams: u64, now: u64) -> Self {
        let mut config = control::config(Control::new(0));
        config.initial_mtu = 1300;
        pick(&[0; 8]);
        let filter = PacketNumberFilter::new(&mut entropy::rng());
        let path = Path::new(
            control::data(&config, now),
            Spaces::new(instant(now)),
            filter,
            (),
        );
        let mut spaces = PacketSpaces::new(PacketSpace::new());
        spaces.data.crypto = Some(keys(0, 0));
        Self(Conn {
            bandwidth_probe: BandwidthProbe::new(&config, instant(now)),
            state: Established,
            spaces,
            paths: PathMap::new(HERE, path),
            streams: StreamsState::new(streams),
        })
    }

    pub(crate) fn set_target(&mut self, rate: u64) {
        self.0.bandwidth_probe.set_target(rate);
    }

    pub(crate) fn steer(&mut self, estimate: Option<u64>, inflight: Option<u64>) {
        let mut control = Control::new(0);
        control.estimate = estimate;
        control.probe = inflight;
        self.0.paths[HERE].data.congestion = Box::new(control);
    }

    pub(crate) fn validate(&mut self, is_valid: bool) {
        let challenge = (!is_valid).then(|| Challenge::new(0));
        self.0.paths[HERE].data.challenge = challenge;
    }

    pub(crate) fn send(&mut self, now: u64, size: u16, frames: &[(u64, u64, u64)]) {
        let frames = frames.iter().map(|&(id, offset, len)| StreamMeta {
            id: stream(id),
            offsets: offset..offset + len,
            fin: false,
        });
        self.track(now, size, frames.collect(), false);
    }

    fn track(&mut self, now: u64, size: u16, frames: StreamMetaVec, is_probe: bool) {
        let path = &mut self.0.paths[HERE];
        let number = path.spaces.data.get_tx_number();
        let mut packet = plain(0, now, size, true);
        packet.stream_frames = frames;
        packet.bandwidth_probe = is_probe;
        path.sent(crate::packet::SpaceId::Data, number, packet);
        self.0.bandwidth_probe.on_transmit(size);
    }

    pub(crate) fn fill(&mut self, now: u64, most: u32, untracked: u64, log: &mut Vec<u64>) {
        for _ in 0..most {
            let conn = &mut self.0;
            match conn.bandwidth_probe_ready(instant(now), HERE, untracked, 1300) {
                Ready::Idle => return log.push(1),
                Ready::Blocked(until) => {
                    log.push(2);
                    return note_time(log, until);
                }
                Ready::Send => {}
            }
            let mut packet = vec![0x40];
            let packets = &conn.paths[HERE].spaces.data.sent_packets;
            let written = conn
                .bandwidth_probe
                .write(packets, &conn.streams, &mut packet, 400);
            note_bytes(log, &packet);
            for frame in &written {
                let len = frame.offsets.end - frame.offsets.start;
                log.extend([u64::from(frame.id), frame.offsets.start, len]);
            }
            self.track(now, packet.len().min(2000) as u16, written, true);
        }
    }

    pub(crate) fn acked(&mut self, number: u64) {
        let path = &mut self.0.paths[HERE];
        if let Some(packet) = path.spaces.data.sent_packets.remove(number) {
            path.remove_in_flight(&packet);
            let largest = &mut path.spaces.data.largest_acked_packet;
            *largest = (*largest).max(Some(number));
        }
    }

    pub(crate) fn close(&mut self, bits: u8) {
        self.0.streams.open &= !bits;
    }

    pub(crate) fn timeout(&mut self, now: u64) {
        self.0.bandwidth_probe.handle_timeout(instant(now));
    }

    pub(crate) fn restart(&mut self, moves: bool) {
        if moves {
            self.0.bandwidth_probe.move_path();
        } else {
            self.0.bandwidth_probe.restart();
        }
    }

    pub(crate) fn note(&self, log: &mut Vec<u64>) {
        let (probe, path) = (&self.0.bandwidth_probe, &self.0.paths[HERE]);
        let numbers = &path.spaces.data;
        log.push(probe.target());
        note_flag(log, probe.sampling(numbers.largest_acked_packet));
        note_time(log, probe.poll_timeout());
        log.extend([numbers.next_packet_number, path.data.in_flight.bytes]);
    }
}
