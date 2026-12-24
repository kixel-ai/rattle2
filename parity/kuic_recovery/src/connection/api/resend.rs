//! What waits to be sent again.

use super::super::spaces::{NumberSpace, PacketSpace, PathFrames, Retransmits, ThinRetransmits};
use super::super::streams::StreamsState;
use super::{note_bytes, note_flag, note_some, var};
use crate::frame::{Crypto, StopSending};
use crate::shared::IssuedCid;
use crate::{ConnectionId, ResetToken, SocketAddr, StreamId, instant, path};
use std::net::{IpAddr, Ipv4Addr};

/// One of the peer's addresses.
pub(super) fn address(host: u8, port: u16) -> SocketAddr {
    SocketAddr::new(IpAddr::V4(Ipv4Addr::new(10, 0, 0, host)), port)
}

pub(super) fn stream(id: u64) -> StreamId {
    var(id).into()
}

/// Adds a frame to those that a packet carries.
pub(super) fn carry(sent: &mut Retransmits, kind: u8, a: u64, b: u64) {
    let is_odd = usize::from(a % 2 != 0);
    let path = path::Id((a % 4) as u32);
    match kind % 16 {
        0 => sent.max_data = true,
        1 => sent.data_blocked = true,
        2 => sent.max_stream_id[is_odd] = true,
        3 => sent.streams_blocked[is_odd] = true,
        4 | 5 => {
            sent.reset_stream.insert(stream(a % 32), b);
        }
        6 | 7 => sent.stop_sending.push(StopSending {
            id: stream(a % 32),
            error_code: var(b),
        }),
        8 => {
            sent.max_stream_data.insert(stream(a % 32));
        }
        9 => {
            sent.stream_data_blocked.insert(stream(a % 32));
        }
        10 | 11 => {
            let data = vec![b as u8].into();
            super::super::spaces::queue_crypto(&mut sent.crypto, [Crypto { offset: a, data }]);
        }
        12 => sent.new_cids.push(IssuedCid {
            path,
            sequence: b,
            id: ConnectionId::new(&[b as u8; 4]),
            reset_token: ResetToken::from([1; 16]),
        }),
        13 => {
            let first = b % 16;
            let _ = sent.retire_cids(path, first..first + 1, 100);
        }
        14 => match is_odd {
            0 => sent.ack_frequency = true,
            _ => sent.handshake_done = true,
        },
        _ => sent.new_tokens.push(address((a % 4) as u8, 443)),
    }
}

pub(super) fn note_queue(log: &mut Vec<u64>, it: &Retransmits) {
    for flag in [
        it.max_data,
        it.data_blocked,
        it.max_stream_id[0],
        it.max_stream_id[1],
        it.streams_blocked[0],
        it.streams_blocked[1],
    ] {
        note_flag(log, flag);
    }
    for (&id, &size) in &it.reset_stream {
        log.extend([u64::from(id), size]);
    }
    for frame in &it.stop_sending {
        log.extend([u64::from(frame.id), frame.error_code.into_inner()]);
    }
    for streams in [&it.max_stream_data, &it.stream_data_blocked] {
        log.extend(streams.iter().map(|&id| u64::from(id)));
        log.push(77);
    }
    for frame in &it.crypto {
        log.push(frame.offset);
        note_bytes(log, &frame.data);
    }
    for cid in &it.new_cids {
        log.extend([cid.path.0.into(), cid.sequence]);
        note_bytes(log, &cid.id);
    }
    log.push(it.retire_cids.len() as u64);
    note_flag(log, it.ack_frequency);
    note_flag(log, it.handshake_done);
    for remote in &it.new_tokens {
        if let IpAddr::V4(ip) = remote.ip() {
            note_bytes(log, &ip.octets());
        }
    }
}

pub(crate) struct Queue {
    space: PacketSpace,
    numbers: NumberSpace,
    streams: StreamsState,
    sent: ThinRetransmits,
    frames: PathFrames,
}

impl Queue {
    pub(crate) fn new(streams: u64) -> Self {
        Self {
            space: PacketSpace::new(),
            numbers: NumberSpace::new(instant(0)),
            streams: StreamsState::new(streams),
            sent: ThinRetransmits::default(),
            frames: PathFrames::default(),
        }
    }

    pub(crate) fn carry(&mut self, kind: u8, a: u64, b: u64) {
        carry(self.sent.get_or_create(), kind, a, b);
    }

    pub(crate) fn requeue(&mut self, log: &mut Vec<u64>) {
        let sent = std::mem::take(&mut self.sent);
        note_flag(log, sent.get().is_some());
        note_flag(log, self.space.pending.requeue(sent, &self.streams));
    }

    pub(crate) fn retire(
        &mut self,
        path: u32,
        first: u64,
        count: u64,
        paths: u64,
        log: &mut Vec<u64>,
    ) {
        let cids = first..first + count;
        let retired = self.space.pending.retire_cids(path::Id(path), cids, paths);
        note_flag(log, retired.is_ok());
        log.push(self.space.pending.retire_room(paths));
    }

    pub(crate) fn pop(&mut self, log: &mut Vec<u64>) {
        match self.space.pending.retire_cids.pop() {
            Some((path, sequence)) => log.extend([path.0.into(), sequence]),
            None => log.push(99),
        }
        match self.space.pending.crypto.pop_front() {
            Some(frame) => {
                log.push(frame.offset);
                note_bytes(log, &frame.data);
            }
            None => log.push(99),
        }
    }

    pub(crate) fn forget(&mut self, kind: u8, id: u64) {
        let pending = &mut self.space.pending;
        match kind % 4 {
            0 => pending.drop_reset(stream(id)),
            1 => pending.drop_max_stream_data(stream(id)),
            2 => pending.drop_stream_data_blocked(stream(id)),
            _ => pending.forget_path(path::Id((id % 4) as u32)),
        }
    }

    pub(crate) fn path(&mut self, kind: u8, id: u32, value: u64) {
        let (path, frames) = (path::Id(id), &mut self.frames);
        match kind % 8 {
            0 => frames.abandon(path, var(value)),
            1 => frames.cids_blocked(path),
            2 => frames.cids_unblocked(path),
            3 | 4 => frames.status(path, value),
            5 => frames.forget_path(path),
            6 => frames.max_path_id = !frames.max_path_id,
            _ => frames.paths_blocked = !frames.paths_blocked,
        }
    }

    pub(crate) fn note(&mut self, ping: bool, log: &mut Vec<u64>) {
        self.numbers.ping_pending = ping;
        note_flag(log, self.space.pending.is_empty(&self.streams));
        note_queue(log, &self.space.pending);
        let frames = self.space.can_send(&self.numbers, &self.streams);
        note_flag(log, frames.acks);
        note_flag(log, frames.other);
        note_flag(log, frames.is_empty());
        note_flag(log, self.space.pending.data_blocked);
        note_some(log, Some(self.space.overhead_1rtt(8, 2) as u64));
        let frames = &self.frames;
        note_flag(log, frames.is_empty());
        note_flag(log, frames.max_path_id);
        note_flag(log, frames.paths_blocked);
        for (path, code) in &frames.abandon {
            log.extend([path.0.into(), code.into_inner()]);
        }
        log.push(77);
        log.extend(frames.cids_blocked.iter().map(|it| u64::from(it.0)));
        log.push(77);
        for (path, sequence) in &frames.status {
            log.extend([path.0.into(), *sequence]);
        }
    }
}
