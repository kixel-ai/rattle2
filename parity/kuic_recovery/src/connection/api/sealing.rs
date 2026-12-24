//! A connection's keys, with `kuic`'s own functions that change them and open packets.
//!
//! `patch.sh` cuts those out of `connection/mod.rs`, for a connection that has only what they use. What `kuic` does around them,
//! in the middle of longer functions, is told again here: it counts what a key seals, and what doesn't open.

#[path = "../../../../../.tmp/kuic_recovery/moq/rs/kuic/src/connection/cut_keys.rs"]
mod cut;

use super::super::packet_crypto::{self, PrevCrypto, unprotect_header};
use super::super::route::{Many, Route};
use super::super::spaces::{PacketNumberFilter, PacketSpace, PacketSpaces, Spaces};
use super::super::timer::{Timer, TimerTable};
use super::keys::{Mask, keys, pair};
use super::{note_bytes, note_flag, note_time};
use crate::crypto::{KeyPair, PacketKey};
use crate::entropy::{self, pick};
use crate::instant;
use crate::packet::{
    FixedLengthConnectionIdParser, Header, InitialHeader, LongType, Packet, PacketNumber,
    PartialDecode, SpaceId,
};
use crate::path::Id;
use crate::{ConnectionId, Duration, Instant, ResetToken, TransportError, TransportErrorCode};
use bytes::{Bytes, BytesMut};
use std::mem;
use std::ops::{Index, IndexMut};
use tracing::{debug, trace};

const PATHS: usize = 1000;

/// What `kuic`'s route tells of the key phases.
trait Keyed: Route {
    type Lanes: Index<Self::Path, Output = Lane> + IndexMut<Self::Path>;
    fn phase_start(conn: &Conn<Self>, path: Self::Path) -> Option<u64>;
    fn many(conn: &mut Conn<Self>) -> Option<&mut Conn<Many>>;
}

impl Keyed for Many {
    type Lanes = Lanes;

    fn phase_start(conn: &Conn<Self>, path: Id) -> Option<u64> {
        conn.paths[path].route.phase_start
    }

    fn many(conn: &mut Conn<Self>) -> Option<&mut Conn<Many>> {
        Some(conn)
    }
}

struct Conn<R: Keyed> {
    state: State,
    spaces: PacketSpaces,
    paths: R::Lanes,
    crypto: Secrets,
    key_phase: bool,
    key_phase_size: u64,
    next_crypto: Option<KeyPair<Box<dyn PacketKey>>>,
    prev_crypto: Option<PrevCrypto<R::Path>>,
    timers: TimerTable,
}

impl<R: Keyed> Conn<R> {
    fn max_pto(&self, _: SpaceId) -> Duration {
        Duration::from_millis(100)
    }
}

struct State {
    is_confirmed: bool,
}

impl State {
    fn is_established(&self) -> bool {
        self.is_confirmed
    }
}

/// The TLS session: each key phase has the secret after that of the one before.
struct Secrets {
    next: u8,
    seals: u64,
}

impl Secrets {
    fn next_1rtt_keys(&mut self) -> Option<KeyPair<Box<dyn PacketKey>>> {
        let keys = pair(self.next, self.seals);
        self.next = self.next.wrapping_add(1);
        Some(keys)
    }
}

struct Lane {
    spaces: Spaces,
    filter: PacketNumberFilter,
    route: OfMany,
}

struct OfMany {
    phase_start: Option<u64>,
}

impl Lane {
    fn new(spaces: Spaces, draw: u64) -> Self {
        pick(&draw.to_le_bytes());
        Self {
            spaces,
            filter: PacketNumberFilter::new(&mut entropy::rng()),
            route: OfMany { phase_start: None },
        }
    }
}

struct Lanes(Vec<Option<Lane>>);

impl Lanes {
    fn get_mut(&mut self, path: usize) -> Option<&mut Lane> {
        self.0.get_mut(path)?.as_mut()
    }

    fn for_each_mut(&mut self, f: impl FnMut(&mut Lane)) {
        self.0.iter_mut().flatten().for_each(f);
    }
}

impl Index<Id> for Lanes {
    type Output = Lane;
    fn index(&self, path: Id) -> &Lane {
        self.0[path.0 as usize].as_ref().unwrap()
    }
}

impl IndexMut<Id> for Lanes {
    fn index_mut(&mut self, path: Id) -> &mut Lane {
        self.get_mut(path.0 as usize).unwrap()
    }
}

fn space(number: u8) -> SpaceId {
    match number % 3 {
        0 => SpaceId::Initial,
        1 => SpaceId::Handshake,
        _ => SpaceId::Data,
    }
}

pub(crate) struct Sealing {
    conn: Conn<Many>,
    failures: u64,
    most_failures: u64,
    /// The first number that each path sealed in this key phase, and whether the peer acknowledged one at or after it.
    ///
    /// RFC 9001, section 6.1, asks for that before a key update, which `kuic`'s caller has to see to. So this is told from the RFC.
    firsts: Vec<(usize, u64)>,
    is_answered: bool,
}

impl Sealing {
    pub(crate) fn new(first: u64, seals: u64, failures: u64, draw: u64) -> Self {
        let lane = Lane::new(Spaces::with_handshake(instant(0)), draw);
        Self {
            conn: Conn {
                state: State {
                    is_confirmed: false,
                },
                spaces: PacketSpaces::new(PacketSpace::new()),
                paths: Lanes(vec![Some(lane)]),
                crypto: Secrets { next: 0, seals },
                key_phase: false,
                key_phase_size: first,
                next_crypto: None,
                prev_crypto: None,
                timers: TimerTable::default(),
            },
            failures: 0,
            most_failures: failures,
            firsts: Vec::new(),
            is_answered: false,
        }
    }

    pub(crate) fn install(&mut self, at: u8, secret: u8) {
        let space = space(at);
        let has = self.conn.spaces[space].crypto.is_some();
        if self.conn.state.is_confirmed || space != SpaceId::Initial && has {
            return;
        }
        if space == SpaceId::Data {
            self.conn.crypto.next = secret.wrapping_add(1);
            self.conn.next_crypto = self.conn.crypto.next_1rtt_keys();
        }
        let packets = self.conn.spaces.get_mut(space).unwrap();
        packets.crypto = Some(keys(secret, self.conn.crypto.seals));
        packets.sent_with_keys = 0;
    }

    pub(crate) fn discard_initial(&mut self) {
        if let Some(it) = self.conn.spaces.get_mut(SpaceId::Initial) {
            it.discard();
        }
    }

    pub(crate) fn confirm(&mut self) {
        self.conn.state.is_confirmed = true;
        self.conn.spaces.end_handshake();
    }

    pub(crate) fn open(&mut self, draw: u64) {
        let lanes = &mut self.conn.paths.0;
        if lanes.len() < PATHS {
            lanes.push(Some(Lane::new(Spaces::new(instant(0)), draw)));
        }
    }

    pub(crate) fn close(&mut self, path: usize) {
        let is_free = path != 0 || self.conn.state.is_confirmed;
        if let Some(lane) = self.conn.paths.0.get_mut(path)
            && is_free
        {
            *lane = None;
            self.firsts.retain(|it| it.0 != path);
        }
    }

    pub(crate) fn phase(&self) -> (bool, u8) {
        (self.conn.key_phase, self.conn.crypto.next.wrapping_sub(2))
    }

    pub(crate) fn note(&self, log: &mut Vec<u64>) {
        let (bit, secret) = self.phase();
        note_flag(log, bit);
        log.push(secret.into());
        note_flag(log, self.conn.state.is_confirmed);
        note_time(log, self.conn.timers.get(Timer::KeyDiscard));
    }

    fn try_update(&mut self) -> bool {
        let is_new = self.is_answered && self.conn.force_key_update();
        if is_new {
            self.restart();
        }
        is_new
    }

    fn restart(&mut self) {
        self.firsts.clear();
        self.is_answered = false;
    }

    pub(crate) fn update(&mut self, log: &mut Vec<u64>) {
        let is_new = self.try_update();
        note_flag(log, is_new);
    }

    fn begin(&mut self, space: SpaceId, path: usize, draw: u64) -> Option<(u64, u64)> {
        let lane = self.conn.paths.get_mut(path)?;
        if !lane.spaces.has(space) {
            return None;
        }
        let numbers = &mut lane.spaces[space];
        let before = numbers.next_packet_number;
        pick(&draw.to_le_bytes());
        let number = match space {
            SpaceId::Data => lane.filter.allocate(&mut entropy::rng(), numbers),
            _ => numbers.get_tx_number(),
        };
        Some((number, numbers.next_packet_number - before))
    }

    pub(crate) fn skip(&mut self, at: u8, path: usize, draw: u64) {
        let _ = self.begin(space(at), path, draw);
    }

    pub(crate) fn seal(
        &mut self,
        at: u8,
        path: usize,
        draw: u64,
        distance: u64,
        payload: &[u8],
        log: &mut Vec<u64>,
    ) {
        let (space, limit) = (space(at), self.conn.crypto.seals);
        let sent = self.conn.spaces[space].sent_with_keys;
        if space == SpaceId::Data && sent >= self.conn.key_phase_size.min(limit) {
            self.try_update();
        }
        let packets = &self.conn.spaces[space];
        let few = if space == SpaceId::Data { 2 } else { 1 };
        let room = match limit.saturating_sub(packets.sent_with_keys) {
            _ if packets.crypto.is_none() => 2,
            0 => 2,
            left if left <= few => 1,
            _ => 0,
        };
        log.push(room);
        if room == 2 {
            return;
        }
        let Some((number, taken)) = self.begin(space, path, draw) else {
            return;
        };
        let packets = self.conn.spaces.get_mut(space).unwrap();
        packets.sent_with_keys += taken;
        if space == SpaceId::Data && !self.is_answered && self.firsts.iter().all(|it| it.0 != path)
        {
            self.firsts.push((path, number));
        }
        let acked = number.saturating_sub(distance % 0x4000_0000);
        let short = PacketNumber::new(number, acked).unwrap();
        let cid = ConnectionId::new(&[7; 8]);
        let header = match space {
            SpaceId::Data => Header::Short {
                spin: distance % 2 == 1,
                key_phase: self.conn.key_phase,
                dst_cid: cid,
                number: short,
            },
            SpaceId::Handshake => Header::Long {
                ty: LongType::Handshake,
                dst_cid: cid,
                src_cid: cid,
                number: short,
                version: 1,
            },
            SpaceId::Initial => Header::Initial(InitialHeader {
                dst_cid: cid,
                src_cid: cid,
                token: Bytes::new(),
                number: short,
                version: 1,
            }),
        };
        let mut out = Vec::new();
        let partial = header.encode(&mut out, 1200);
        out.extend_from_slice(payload);
        // Four and two for the header's key, and the tag.
        out.extend([0; 4 + 2 + 3]);
        let key = &*packets.crypto.as_ref().unwrap().packet.local;
        partial.finish(&mut out, &Mask, Some((Id(path as u32), number, key)));
        note_bytes(log, &out);
        if space == SpaceId::Data
            && let Some(prev) = &mut self.conn.prev_crypto
        {
            prev.update_unacked = false;
        }
    }

    pub(crate) fn acked(&mut self, path: usize, distance: u64) {
        let Some(lane) = self.conn.paths.get_mut(path) else {
            return;
        };
        let next = lane.spaces.data.next_packet_number;
        let Some(number) = next.checked_sub(1).and_then(|it| it.checked_sub(distance)) else {
            return;
        };
        self.is_answered |= self
            .firsts
            .iter()
            .any(|&(at, first)| at == path && first <= number);
    }

    pub(crate) fn advance(&mut self, now: u64) {
        let timers = &mut self.conn.timers;
        if timers.is_expired(Timer::KeyDiscard, instant(now)) {
            timers.stop(Timer::KeyDiscard);
            self.conn.prev_crypto = None;
        }
    }

    pub(crate) fn receive(
        &mut self,
        datagram: &[u8],
        path: usize,
        token: Option<u8>,
        now: u64,
        log: &mut Vec<u64>,
    ) {
        if self.conn.paths.get_mut(path).is_none() {
            return;
        }
        let parser = FixedLengthConnectionIdParser::new(8);
        let Ok((partial, _)) = PartialDecode::new(BytesMut::from(datagram), &parser, false) else {
            return log.push(50);
        };
        let token = token.map(|it| ResetToken::from([it; 16]));
        let Some(shown) = unprotect_header(partial, &self.conn.spaces, token) else {
            return log.push(51);
        };
        note_flag(log, shown.stateless_reset);
        let Some(mut packet) = shown.packet else {
            return log.push(52);
        };
        let space = packet.header.space();
        if space != SpaceId::Data && path != 0 {
            return log.push(53);
        }
        if packet.header.number().is_none() {
            return log.push(61);
        }
        if self.failures > self.most_failures {
            return log.push(64);
        }
        let id = Id(path as u32);
        let before = self.conn.key_phase;
        match self.conn.decrypt_packet(instant(now), id, &mut packet) {
            Ok(Some(number)) => {
                log.push(number);
                note_bytes(log, &packet.payload);
                let numbers = &mut self.conn.paths[id].spaces[space];
                numbers.dedup.insert(number);
                numbers.rx_packet = numbers.rx_packet.max(number);
            }
            Ok(None) => log.push(61),
            Err(None) => {
                self.failures += 1;
                log.push(if self.failures > self.most_failures {
                    64
                } else {
                    60
                });
            }
            Err(Some(error)) => log.push(match error.code {
                TransportErrorCode::PROTOCOL_VIOLATION => 62,
                TransportErrorCode::KEY_UPDATE_ERROR => 63,
                _ => 65,
            }),
        }
        if self.conn.key_phase != before {
            self.restart();
        }
    }

    pub(crate) fn finish(self) {}
}
