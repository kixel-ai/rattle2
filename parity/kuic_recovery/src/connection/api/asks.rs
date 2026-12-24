//! How often the peer acknowledges, and what each frame counts for.

use super::super::ack_frequency::AckFrequencyState;
use super::super::paths::RttEstimator;
use super::super::stats::{FrameStats, PathStats, UdpStats};
use super::control::{self, Control};
use super::{note_bytes, note_flag, var};
use crate::frame::{AckFrequency, Iter};
use crate::transport::ack_frequency;
use crate::transport_parameters::TransportParameters;
use crate::{Duration, duration_nanos, path};

pub(crate) type Seen = (u64, u32, u64, u16, bool);

pub(crate) struct Frequency {
    state: AckFrequencyState,
    peer: TransportParameters,
    config: Option<ack_frequency::Config>,
}

impl Frequency {
    pub(crate) fn new(
        peer: u64,
        own: u64,
        least: u64,
        config: Option<(u64, Option<u64>, u64)>,
    ) -> Self {
        let config = config.map(|(eliciting, delay, reordering)| ack_frequency::Config {
            ack_eliciting_threshold: var(eliciting),
            max_ack_delay: delay.map(Duration::from_millis),
            reordering_threshold: var(reordering),
        });
        let mut parameters = TransportParameters::default();
        parameters.max_ack_delay = var(peer);
        parameters.min_ack_delay = Some(var(least * 1000));
        Self {
            state: AckFrequencyState::new(Duration::from_millis(peer), Duration::from_millis(own)),
            peer: parameters,
            config,
        }
    }

    pub(crate) fn send(
        &mut self,
        seen: Seen,
        pending: bool,
        path: u32,
        packet: u64,
        log: &mut Vec<u64>,
    ) {
        let (rtt, reordering, window, mtu, dense) = seen;
        let mut control = Control::new(window);
        control.dense = dense;
        let mut config = control::config(control);
        config.initial_mtu = mtu.max(1200);
        let mut data = control::data(&config, 0);
        data.rtt = RttEstimator::new(Duration::from_nanos(rtt));
        data.reordering = reordering;
        let config = self.config.as_ref();
        let should = self
            .state
            .should_send_ack_frequency(pending, &data, config, &self.peer);
        note_flag(log, should);
        let Some(request) = self.state.request(&data, config, &self.peer) else {
            return log.push(9);
        };
        log.push(request.ack_eliciting_threshold);
        log.push(duration_nanos(request.max_ack_delay));
        log.push(request.reordering_threshold);
        if should {
            let path = path::Id(path);
            let sequence = self.state.ack_frequency_sent(path, packet, request);
            log.push(sequence.into_inner());
        }
    }

    pub(crate) fn acked(&mut self, path: u32, packet: u64) {
        self.state.on_acked(path::Id(path), packet);
    }

    pub(crate) fn lost(&mut self, path: u32, packet: u64) {
        self.state.on_lost(path::Id(path), packet);
    }

    pub(crate) fn forget(&mut self, path: u32) {
        self.state.forget_path(path::Id(path));
    }

    pub(crate) fn said(&mut self, delay: u64) {
        self.state.peer_max_ack_delay = Duration::from_millis(delay);
    }

    pub(crate) fn received(&mut self, sequence: u64, delay: u64, log: &mut Vec<u64>) {
        let frame = AckFrequency {
            sequence: var(sequence),
            ack_eliciting_threshold: var(0),
            request_max_ack_delay: var(delay),
            reordering_threshold: var(0),
        };
        match self.state.ack_frequency_received(&frame) {
            Ok(new) => log.push(new.into()),
            Err(error) => note_bytes(log, error.reason.as_bytes()),
        }
    }

    pub(crate) fn note(&self, log: &mut Vec<u64>) {
        log.push(duration_nanos(self.state.max_ack_delay));
        log.push(duration_nanos(self.state.max_ack_delay_for_pto()));
        // Only a controller hears of the last request.
        let mut path = control::data(&control::config(Control::new(0)), 0);
        control::heard();
        self.state.sync_controller(&mut path);
        log.extend(control::heard());
        log.push(7);
    }
}

pub(crate) fn count(payload: &[u8], log: &mut Vec<u64>) {
    let mut udp = UdpStats::default();
    udp.on_sent(2, payload.len());
    log.extend([udp.datagrams, udp.bytes, udp.ios]);
    let mut it = FrameStats::default();
    if let Ok(frames) = Iter::new(payload.to_vec().into(), true) {
        for frame in frames.map_while(Result::ok) {
            it.record(&frame);
            it.record(&frame);
        }
    }
    log.extend([
        it.acks,
        it.ack_frequency,
        it.crypto,
        it.connection_close,
        it.data_blocked,
        it.datagram,
        it.immediate_ack,
        it.max_data,
        it.max_stream_data,
        it.max_streams_bidi,
        it.max_streams_uni,
        it.new_connection_id,
        it.new_token,
        it.observed_address,
        it.path_challenge,
        it.path_response,
        it.ping,
        it.reset_stream,
        it.retire_connection_id,
        it.stream_data_blocked,
        it.streams_blocked_bidi,
        it.streams_blocked_uni,
        it.stop_sending,
        it.stream,
        it.handshake_done.into(),
    ]);
}

pub(crate) fn sum(a: u64, b: u64, log: &mut Vec<u64>) {
    let mut it = counters(a);
    it.add_counters(&counters(b));
    log.extend([
        it.congestion_events,
        it.spurious_congestion_events,
        it.lost_packets,
        it.lost_bytes,
        it.sent_packets,
        it.sent_plpmtud_probes,
        it.lost_plpmtud_probes,
        it.sent_bandwidth_probes,
        it.sent_bandwidth_probe_bytes,
        it.black_holes_detected,
        duration_nanos(it.cwnd_blocked),
        duration_nanos(it.pacing_blocked),
    ]);
}

fn counters(it: u64) -> PathStats {
    let it = it % 0x100_0000;
    PathStats {
        congestion_events: it,
        spurious_congestion_events: it + 1,
        lost_packets: it + 2,
        lost_bytes: it + 3,
        sent_packets: it + 4,
        sent_plpmtud_probes: it + 5,
        lost_plpmtud_probes: it + 6,
        sent_bandwidth_probes: it + 7,
        sent_bandwidth_probe_bytes: it + 8,
        black_holes_detected: it + 9,
        cwnd_blocked: Duration::from_nanos(it + 10),
        pacing_blocked: Duration::from_nanos(it + 11),
        ..Default::default()
    }
}
