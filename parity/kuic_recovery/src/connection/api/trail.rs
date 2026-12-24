//! A path that sends while its address changes, with the steps that `kuic`'s connection takes around it.

use super::super::CongestionLimit;
use super::super::lost_packets::LostPacket;
use super::super::paths::{Challenge, Path, PathData, Report, same_local};
use super::super::route::Many;
use super::super::spaces::{PacketNumberFilter, Retransmits, SentPacket, Spaces, ThinRetransmits};
use super::super::streams::StreamsState;
use super::super::timer::PathTimer;
use super::clock::path_timer;
use super::control::{self, Control};
use super::lost::frame;
use super::resend::{carry, note_queue, stream};
use super::sent::note_stamp;
use super::{note_flag, note_some, note_time};
use crate::congestion;
use crate::entropy::{self, pick};
use crate::frame::{StreamMeta, StreamMetaVec};
use crate::packet::SpaceId;
use crate::script::Ack;
use crate::{ConnectionId, Duration, Instant, SocketAddr, VarInt};
use crate::{duration_nanos, instant, nanos, transport};
use std::net::{IpAddr, Ipv4Addr};
use std::ops::RangeBounds;

pub(super) fn space(kind: u8) -> SpaceId {
    match kind % 8 {
        0 => SpaceId::Initial,
        1 => SpaceId::Handshake,
        _ => SpaceId::Data,
    }
}

pub(super) fn ip(kind: u8) -> IpAddr {
    let it = Ipv4Addr::new(10, 0, 0, kind / 2 % 4);
    match kind % 2 {
        0 => it.into(),
        _ => it.to_ipv6_mapped().into(),
    }
}

pub(super) fn local(kind: u8) -> Option<IpAddr> {
    (kind % 4 != 0).then(|| ip(kind % 4))
}

pub(super) fn remote(kind: u8) -> SocketAddr {
    SocketAddr::new(ip(kind), 443 + u16::from(kind / 8 % 2))
}

fn config(window: u64) -> transport::Config {
    let mut config = control::config(Control::new(window));
    config.initial_mtu = 1300;
    config.min_mtu = 1200;
    config.initial_rtt = Duration::from_millis(100);
    config.packet_threshold = 3;
    config
}

pub(crate) struct Trail {
    path: Path<Many>,
    streams: StreamsState,
    pending: Retransmits,
    local: Option<IpAddr>,
    generation: u64,
    sent: ThinRetransmits,
    frames: StreamMetaVec,
}

impl Trail {
    pub(crate) fn new(streams: u64, window: u64, handshake: bool, now: u64) -> Self {
        let now = instant(now);
        let spaces = if handshake {
            Spaces::with_handshake(now)
        } else {
            Spaces::new(now)
        };
        let data = PathData::new(remote(0), false, None, 0, now, 0, &config(window));
        pick(&[0; 8]);
        let filter = PacketNumberFilter::new(&mut entropy::rng());
        Self {
            path: Path::new(data, spaces, filter, ()),
            streams: StreamsState::new(streams),
            pending: Retransmits::default(),
            local: None,
            generation: 0,
            sent: ThinRetransmits::default(),
            frames: Default::default(),
        }
    }

    pub(crate) fn next(&self, kind: u8) -> u64 {
        let numbers = self.path.spaces.get(space(kind));
        numbers.map_or(0, |it| it.next_packet_number)
    }

    pub(crate) fn carry(&mut self, kind: u8, a: u64, b: u64) {
        carry(self.sent.get_or_create(), kind, a, b);
    }

    pub(crate) fn stream(&mut self, id: u64, offset: u64, len: u64) {
        self.frames.push(StreamMeta {
            id: stream(id),
            offsets: offset..offset + len,
            fin: false,
        });
    }

    pub(crate) fn send(&mut self, kind: u8, now: u64, size: u16, how: u8, log: &mut Vec<u64>) {
        let (now, space) = (instant(now), space(kind));
        if !self.path.spaces.has(space) {
            return;
        }
        let number = self.path.spaces[space].get_tx_number();
        let asks = how % 2 == 1;
        let size = if asks || how / 2 % 2 == 1 { size } else { 0 };
        let data = &mut self.path.data;
        let congestion = (size != 0).then(|| {
            let in_flight = data.in_flight.bytes + u64::from(size);
            data.delivery
                .on_sent(congestion::Sent::new(now, size, in_flight))
        });
        note_stamp(log, congestion);
        let packet = SentPacket {
            path_generation: data.generation(),
            time_sent: now,
            size,
            ack_eliciting: asks,
            congestion,
            largest_acked: None,
            retransmits: std::mem::take(&mut self.sent),
            stream_frames: std::mem::take(&mut self.frames),
            bandwidth_probe: how / 4 % 2 == 1,
            ecn: data.sending_ecn && how / 8 % 2 == 0,
        };
        self.path.sent(space, number, packet);
        note_flag(log, true);
        if size != 0 && asks {
            self.path.spaces[space].time_of_last_ack_eliciting_packet = Some(now);
            if space == SpaceId::Data {
                self.path.heard_since_sent = false;
            }
        }
    }

    pub(crate) fn acked(
        &mut self,
        kind: u8,
        number: u64,
        received: Option<u64>,
        log: &mut Vec<u64>,
    ) {
        let space = space(kind);
        let packet = if self.path.spaces.has(space) {
            self.path.spaces[space].sent_packets.remove(number)
        } else {
            None
        };
        let Some(packet) = packet else {
            return log.push(7);
        };
        let received = received.map(Duration::from_nanos);
        let acked = self.path.on_acked(&packet, received);
        log.extend([nanos(packet.time_sent), packet.size.into()]);
        let Some(acked) = acked else {
            return log.push(8);
        };
        log.extend([nanos(acked.sent), acked.bytes.into()]);
        note_stamp(log, Some(acked.packet));
        log.push(acked.received.map_or(9, duration_nanos));
    }

    pub(crate) fn lose(&mut self, kind: u8, now: u64, log: &mut Vec<u64>) {
        let space = space(kind);
        let first = self
            .path
            .spaces
            .get(space)
            .and_then(|it| it.sent_packets.range(..).next());
        let Some((number, _)) = first else {
            return log.push(7);
        };
        let Some(packet) = self.path.spaces[space].sent_packets.remove(number) else {
            unreachable!();
        };
        self.path.remove_in_flight(&packet);
        let data = &self.path.data;
        let (window, in_flight) = self.path.prev.as_deref().map_or((0, 0), |(_, prev, _)| {
            (prev.congestion.window(), prev.in_flight.bytes)
        });
        let window = data.congestion.window().saturating_add(window);
        let in_flight = data.in_flight.bytes.saturating_add(in_flight);
        let is_here = packet.path_generation == data.generation();
        let answered = packet.congestion.is_some() && is_here && data.challenge.is_none();
        self.requeue(
            packet.retransmits,
            packet.bandwidth_probe,
            &packet.stream_frames,
        );
        let lost = &mut self.path.spaces[space].lost_packets;
        let mut forgotten = 0;
        lost.make_room(instant(now), window, in_flight, |_| forgotten += 1);
        log.push(forgotten);
        if packet.size != 0 {
            lost.insert(LostPacket {
                number,
                time_sent: packet.time_sent,
                path_generation: packet.path_generation,
                size: packet.size,
                ecn: packet.ecn,
                answered,
            });
        }
    }

    fn requeue(&mut self, retransmits: ThinRetransmits, is_probe: bool, frames: &[StreamMeta]) {
        if !is_probe {
            for frame in frames {
                self.streams.retransmit(frame.clone());
            }
        }
        self.pending.requeue(retransmits, &self.streams);
    }

    pub(crate) fn late(&mut self, kind: u8, ack: &Ack, before: Option<u64>, log: &mut Vec<u64>) {
        let space = space(kind);
        if let Some(ack) = frame(ack) {
            let is_spurious =
                self.path.spaces.has(space) && self.path.spurious_loss(&ack, space, before);
            note_flag(log, is_spurious);
        }
    }

    /// `migrate` of `kuic`'s connection.
    pub(crate) fn migrate(&mut self, now: u64, to: u8, local_to: u8, window: u64, token: u64) {
        let (to, local) = (remote(to), local(local_to));
        let at = instant(now);
        if let Some(prev) = self
            .path
            .prev
            .take_if(|prev| prev.1.remote == to && same_local(local, prev.2))
        {
            return self.fall_back(at, prev.1, prev.2);
        }
        self.generation += 1;
        let here = &self.path.data;
        let mut new = if to.ip().to_canonical() == here.remote.ip().to_canonical() {
            PathData::from_previous(to, here, self.generation)
        } else {
            let config = config(window);
            PathData::new(to, false, Some(1252), self.generation, at, 0, &config)
        };
        new.challenge = Some(Challenge::new(token));
        new.first_packet = self.path.spaces.data.next_packet_number;
        let mut prev = self.replace(at, new);
        let local_before = std::mem::replace(&mut self.local, local);
        if prev.challenge.is_none() {
            let first = prev.first_packet;
            prev.challenge = Some(Challenge::new(token ^ 1));
            self.path.prev = Some(Box::new((ConnectionId::new(&[1; 4]), prev, local_before)));
            self.give_up(..first);
        } else {
            let kept = self.path.prev.is_some();
            self.give_up(if kept { prev.first_packet } else { 0 }..);
        }
        let until = at.saturating_add(Duration::from_secs(1));
        self.path.timers.set(PathTimer::PathValidation, until);
    }

    fn fall_back(&mut self, now: Instant, prev: PathData, local: Option<IpAddr>) {
        let left = self.replace(now, prev);
        self.local = local;
        self.path.data.challenge = None;
        self.path.timers.stop(PathTimer::PathValidation);
        self.give_up(left.first_packet..);
    }

    /// `replace_path` of `kuic`'s connection.
    fn replace(&mut self, now: Instant, data: PathData) -> PathData {
        self.path.observe_congestion(now, true);
        let left = std::mem::replace(&mut self.path.data, data);
        if !left.validated || left.challenge.is_some() {
            self.path.responses.forget(left.remote, self.local);
        }
        left
    }

    /// `requeue_sent` of `kuic`'s connection.
    fn give_up(&mut self, range: impl RangeBounds<u64>) {
        for (_, packet) in self.path.spaces.data.sent_packets.take_range(range) {
            self.path.spaces.data.ecn_prior_forgotten += u64::from(packet.ecn);
            self.requeue(
                packet.retransmits,
                packet.bandwidth_probe,
                &packet.stream_frames,
            );
        }
    }

    pub(crate) fn validated(&mut self, now: u64, is_good: bool) {
        if !is_good {
            match self.path.prev.take() {
                Some(prev) => self.fall_back(instant(now), prev.1, prev.2),
                None => self.path.data.challenge = None,
            }
            return;
        }
        self.path.data.validated = true;
        self.path.timers.stop(PathTimer::PathValidation);
        self.path.data.challenge = None;
        self.path.prev = None;
    }

    pub(crate) fn rebuild(&mut self, now: u64, window: u64, log: &mut Vec<u64>) {
        control::heard();
        self.path
            .rebuild_congestion(instant(now), || 7, &config(window));
        log.extend(control::heard());
    }

    pub(crate) fn heard(&mut self, now: u64, silent: bool) {
        self.path.on_heard(instant(now), silent);
    }

    pub(crate) fn wait(&mut self, now: u64, until: Option<u64>) {
        let limit = match until {
            Some(until) => CongestionLimit::Pacing {
                until: instant(until),
            },
            None => CongestionLimit::Window,
        };
        self.path.congestion_wait = Some((instant(now), limit));
    }

    pub(crate) fn observe(&mut self, now: u64, end: bool) {
        self.path.observe_congestion(instant(now), end);
    }

    pub(crate) fn probe(&mut self, kind: u8, count: u32, how: u8) {
        let space = space(kind);
        self.path.pto_count = count;
        self.path.probe_when_heard = how / 8 % 2 == 1;
        if !self.path.spaces.has(space) {
            return;
        }
        let numbers = &mut self.path.spaces[space];
        numbers.loss_probes = count;
        numbers.maybe_queue_probe(
            &mut self.pending,
            how % 2 == 1,
            how / 2 % 2 == 1,
            how / 4 % 2 == 1,
            &mut self.streams,
        );
    }

    pub(crate) fn flush(&mut self) {
        self.pending = Retransmits::default();
        self.path.spaces.data.ping_pending = false;
        self.path.spaces.data.immediate_ack_pending = false;
    }

    pub(crate) fn resend(&mut self, kind: u8, from: u64) {
        let space = space(kind);
        if self.path.spaces.has(space) {
            self.path.spaces[space].resend_in_flight(from, &mut self.pending, &mut self.streams);
        }
    }

    /// The start of `send_keep_alive_probe` of `kuic`'s connection.
    pub(crate) fn ping(&mut self, number: u64) {
        let path = &mut self.path;
        if path.keep_alive_probes_sent.len() >= super::super::MAX_TRACKED_PROBES
            && let Some(old) = path.keep_alive_probes_sent.pop_front()
            && let Some(packet) = path.spaces.data.sent_packets.remove(old)
        {
            path.remove_in_flight(&packet);
        }
        path.keep_alive_probes_sent.push_back(number);
    }

    pub(crate) fn discard(&mut self, kind: u8) {
        let space = space(kind);
        if space != SpaceId::Data && self.path.spaces.has(space) {
            for packet in self.path.spaces[space].discard().into_values() {
                self.path.remove_in_flight(&packet);
            }
        }
    }

    pub(crate) fn end_handshake(&mut self) {
        self.discard(0);
        self.discard(1);
        self.path.spaces.end_handshake();
    }

    pub(crate) fn count(&mut self, sent: u64, received: u64) {
        let data = &mut self.path.data;
        data.total_sent = data.total_sent.saturating_add(sent);
        data.total_recvd = data.total_recvd.saturating_add(received);
    }

    pub(crate) fn challenged(
        &mut self,
        packet: u64,
        token: u64,
        from: u8,
        local_to: u8,
        heard: u64,
    ) {
        self.path.responses.push(
            packet,
            token,
            remote(from),
            local(local_to),
            self.path.data.remote,
            self.local,
            heard,
        );
    }

    pub(crate) fn answer(&mut self, is_here: bool, log: &mut Vec<u64>) {
        let at = self.path.data.remote;
        let responses = &mut self.path.responses;
        if is_here {
            return note_some(log, responses.pop_on_path(at, self.local));
        }
        let before = self.path.prev.as_deref().map(|it| (it.1.remote, it.2));
        match responses.pop_off_path(at, self.local, before) {
            Some((token, remote, local, pad)) => {
                log.push(token);
                note_address(log, remote.ip(), remote.port());
                if let Some(ip) = local {
                    note_address(log, ip, 0);
                }
                log.push(pad.into());
            }
            None => log.push(9),
        }
    }

    pub(crate) fn report(&mut self, sequence: u32, packet: Option<u64>) {
        let sequence = VarInt::from_u32(sequence);
        self.path.data.report = match packet {
            Some(packet) => Report::Sent { sequence, packet },
            None => Report::Pending(sequence),
        };
    }

    pub(crate) fn sent_challenge(&mut self) {
        if let Some(challenge) = &mut self.path.data.challenge {
            challenge.pending = false;
        }
    }

    pub(crate) fn set(&mut self, kind: u8, at: u64) {
        self.path.timers.set(path_timer(kind), instant(at));
    }

    pub(crate) fn stop(&mut self) {
        self.path.stop_timers();
    }

    pub(crate) fn note(&mut self, number: u64, log: &mut Vec<u64>) {
        let path = &self.path;
        note_data(log, &path.data);
        note_flag(log, path.data.window_full());
        log.extend([path.data.in_flight.bytes, path.data.in_flight.ack_eliciting]);
        match path.prev.as_deref() {
            Some((_, prev, _)) => {
                note_data(log, prev);
                log.extend([prev.in_flight.bytes, prev.in_flight.ack_eliciting]);
            }
            None => log.push(70),
        }
        note_flag(log, path.owes_own_frames());
        note_flag(log, path.probes_due());
        note_flag(log, path.forgot_probe(number));
        note_flag(log, path.heard_since_sent);
        note_flag(log, path.probe_when_heard);
        note_time(log, path.next_timeout());
        log.push(duration_nanos(path.stats.cwnd_blocked));
        log.push(duration_nanos(path.stats.pacing_blocked));
        match path.congestion_wait {
            Some((since, CongestionLimit::Window)) => log.push(nanos(since)),
            Some((since, CongestionLimit::Pacing { until })) => {
                log.extend([since, until].map(nanos));
            }
            None => log.push(71),
        }
        for space in SpaceId::iter() {
            note_space(log, path, space);
        }
        note_queue(log, &self.pending);
        log.push(self.streams.resent);
    }
}

fn note_address(log: &mut Vec<u64>, ip: IpAddr, port: u16) {
    log.push(port.into());
    log.push(match ip {
        IpAddr::V4(it) => it.octets()[3].into(),
        IpAddr::V6(it) => 256 + u64::from(it.octets()[15]),
    });
}

fn note_data(log: &mut Vec<u64>, it: &PathData) {
    note_address(log, it.remote.ip(), it.remote.port());
    match it.challenge {
        Some(challenge) => {
            log.push(challenge.token);
            note_flag(log, challenge.pending);
        }
        None => log.push(72),
    }
    note_flag(log, it.validated);
    note_some(log, it.anti_amplification_budget());
    note_flag(log, it.anti_amplification_blocked(1200));
    log.extend([it.reordering.into(), it.first_packet]);
    log.push(it.current_mtu().into());
    log.push(duration_nanos(it.rtt.get()));
    log.push(it.congestion.window());
}

fn note_space(log: &mut Vec<u64>, path: &Path<Many>, space: SpaceId) {
    note_flag(log, path.spaces.has(space));
    let Some(numbers) = path.spaces.get(space) else {
        return;
    };
    log.extend([numbers.next_packet_number, numbers.loss_probes.into()]);
    note_flag(log, numbers.ping_pending);
    note_flag(log, numbers.immediate_ack_pending);
    note_time(log, numbers.time_of_last_ack_eliciting_packet);
    log.push(numbers.controller_since);
    log.extend([numbers.ecn_prior_ce, numbers.ecn_prior_forgotten]);
    note_some(log, numbers.lost_packets.first());
    let generation = path.data.generation();
    note_flag(log, numbers.lost_packets.all_spurious(generation));
    let packets = &numbers.sent_packets;
    note_some(log, packets.range(..).next().map(|it| it.0));
    note_some(log, packets.last());
    note_flag(log, packets.has_in_flight());
}
