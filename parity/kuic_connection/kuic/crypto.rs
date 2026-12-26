//! The toy keys of `rattle/kuic_crypto/src/keys.rt`, the session of its `toy.rt`, and its randomness, as `kuic`'s traits want
//! them. The sums are written apart from the port's, whose own they check.

use std::sync::Arc;

use bytes::{Bytes, BytesMut};

use crate::{
    Side, TransportError, TransportErrorCode,
    crypto::{self, KeyPair, Keys, Session},
    packet::SpaceId,
    path,
    shared::ConnectionId,
    toy::{self, Draw, Toy},
    transport_parameters::TransportParameters,
};

const SAMPLE: usize = 16;
const TAG: usize = 16;

fn step(sum: u64, word: u64) -> u64 {
    (sum ^ word).wrapping_mul(0x100_0000_01b3)
}

fn tag(start: u64, parts: &[&[u8]]) -> [u8; TAG] {
    let bytes = parts.iter().copied().flatten();
    let sum = bytes.fold(start, |sum, &byte| step(sum, byte.into()));
    u128::from(sum).to_le_bytes()
}

pub(super) fn retry_tag(dst_cid: &[u8], packet: &[u8]) -> [u8; TAG] {
    tag(0, &[dst_cid, packet])
}

struct Header;

impl Header {
    fn mask(number_at: usize, packet: &[u8]) -> u8 {
        packet[number_at + 4] ^ packet[number_at + 4 + SAMPLE - 1].rotate_left(3)
    }

    fn cover_number(number_at: usize, packet: &mut [u8], first: u8, mask: u8) {
        for (at, byte) in packet[number_at..][..usize::from(first & 3) + 1]
            .iter_mut()
            .enumerate()
        {
            *byte ^= mask.rotate_left(at as u32 + 1);
        }
    }

    fn hidden(first: u8) -> u8 {
        if first & 0x80 == 0 { 0x1f } else { 0x0f }
    }
}

impl crypto::HeaderKey for Header {
    fn decrypt(&self, number_at: usize, packet: &mut [u8]) {
        let mask = Self::mask(number_at, packet);
        packet[0] ^= mask & Self::hidden(packet[0]);
        Self::cover_number(number_at, packet, packet[0], mask);
    }

    fn encrypt(&self, number_at: usize, packet: &mut [u8]) {
        let mask = Self::mask(number_at, packet);
        Self::cover_number(number_at, packet, packet[0], mask);
        packet[0] ^= mask & Self::hidden(packet[0]);
    }

    fn sample_size(&self) -> usize {
        SAMPLE
    }
}

struct Key {
    secret: u64,
    seals: u64,
    failures: u64,
}

impl Key {
    fn tag(&self, path: path::Id, number: u64, parts: &[&[u8]]) -> [u8; TAG] {
        let words = [self.secret, path.0.into(), number];
        tag(words.into_iter().fold(0xcbf2_9ce4_8422_2325, step), parts)
    }
}

impl crypto::PacketKey for Key {
    fn encrypt(&self, path: path::Id, number: u64, packet: &mut [u8], _: usize) {
        let (bytes, end) = packet
            .split_last_chunk_mut::<TAG>()
            .expect("room for a tag");
        *end = self.tag(path, number, &[bytes]);
    }

    fn decrypt(
        &self,
        path: path::Id,
        number: u64,
        header: &[u8],
        payload: &mut BytesMut,
    ) -> Result<(), crypto::CryptoError> {
        let (bytes, end) = payload
            .split_last_chunk::<TAG>()
            .ok_or(crypto::CryptoError)?;
        if self.tag(path, number, &[header, bytes]) != *end {
            return Err(crypto::CryptoError);
        }
        payload.truncate(payload.len() - TAG);
        Ok(())
    }

    fn tag_len(&self) -> usize {
        TAG
    }

    fn confidentiality_limit(&self) -> u64 {
        self.seals
    }

    fn integrity_limit(&self) -> u64 {
        self.failures
    }
}

pub(super) struct Tls(pub(super) Toy);

impl Tls {
    fn packet(&self, (local, remote): (u64, u64)) -> KeyPair<Box<dyn crypto::PacketKey>> {
        let key = |secret| -> Box<dyn crypto::PacketKey> {
            Box::new(Key {
                secret,
                seals: self.0.seals,
                failures: self.0.failures,
            })
        };
        KeyPair {
            local: key(local),
            remote: key(remote),
        }
    }

    fn keys(&self, both: (u64, u64)) -> Keys {
        Keys {
            header: KeyPair {
                local: Box::new(Header),
                remote: Box::new(Header),
            },
            packet: self.packet(both),
        }
    }
}

impl Session for Tls {
    fn initial_keys(&self, dst_cid: ConnectionId, _: Side) -> Keys {
        self.keys(self.0.initial(&dst_cid))
    }

    fn handshake_data(&self) -> Option<crypto::HandshakeData> {
        None
    }

    fn peer_identity(&self) -> Option<Vec<rustls::pki_types::CertificateDer<'static>>> {
        None
    }

    fn is_handshaking(&self) -> bool {
        self.0.is_handshaking()
    }

    fn read_handshake(&mut self, space: SpaceId, bytes: &[u8]) -> Result<bool, TransportError> {
        let refused =
            || TransportError::new(TransportErrorCode::crypto(10), "unexpected message".into());
        self.0.read(space as u8, bytes).ok_or_else(refused)
    }

    fn transport_parameters(&self) -> Result<Option<TransportParameters>, TransportError> {
        let side = match self.0.is_client() {
            true => Side::Client,
            false => Side::Server,
        };
        let Some(bytes) = self.0.params() else {
            return Ok(None);
        };
        Ok(Some(TransportParameters::read(side, &mut &bytes[..])?))
    }

    fn write_handshake(&mut self, out: &mut Vec<u8>) -> Option<Keys> {
        let (bytes, keys) = self.0.write();
        out.extend_from_slice(&bytes);
        Some(self.keys(keys?))
    }

    fn confirmed(&mut self) {}

    fn next_1rtt_keys(&mut self) -> Option<KeyPair<Box<dyn crypto::PacketKey>>> {
        let both = self.0.next();
        Some(self.packet(both))
    }

    fn is_valid_retry(&self, dst_cid: ConnectionId, header: &[u8], payload: &[u8]) -> bool {
        let Some((bytes, end)) = payload.split_last_chunk::<TAG>() else {
            return false;
        };
        tag(0, &[&dst_cid, header, bytes]) == *end
    }
}

/// What a server's configuration asks for, of which a connection uses nothing.
pub(super) struct Unused;

impl crypto::ServerConfig for Unused {
    fn initial_keys(&self, _: crate::Version, _: ConnectionId) -> Option<Keys> {
        None
    }

    fn retry_tag(&self, _: crate::Version, _: ConnectionId, _: &[u8]) -> [u8; 16] {
        unreachable!("the scripts write their own Retry")
    }

    fn start_session(
        self: Arc<Self>,
        _: crate::Version,
        _: &TransportParameters,
    ) -> Result<Box<dyn Session>, TransportError> {
        unreachable!("the scripts bring their own session")
    }

    fn multipath(&self) -> bool {
        false
    }
}

/// Stands in for `StdRng`, and draws as `rattle/kuic_crypto/src/chance.rt` does.
pub(crate) struct Rng {
    draw: Draw,
    tickets: u8,
    /// How many packets came to the connection since it closed, which only has its random numbers to itself.
    late: u64,
    /// The next number of each path when the key phase of now started, for which others start with 0.
    starts: Vec<(u32, u64)>,
    /// The peer acknowledged a packet of this phase.
    pub(in crate::connection) is_phase_heard: bool,
    /// The path that the last datagrams left on.
    pub(in crate::connection) sent_on: u32,
    /// How many bytes of the datagram that comes next belong to packets that were skipped.
    pub(in crate::connection) skipped: usize,
}

impl Rng {
    pub(in crate::connection) fn from_seed(seed: [u8; 32]) -> Self {
        let first = *seed.first_chunk().expect("32 bytes");
        Self {
            draw: Draw(u64::from_le_bytes(first)),
            tickets: u8::MAX,
            late: 0,
            starts: Vec::new(),
            is_phase_heard: false,
            sent_on: 0,
            skipped: 0,
        }
    }

    pub(in crate::connection) fn start_phase(&mut self, starts: Vec<(u32, u64)>) {
        self.starts = starts;
        self.is_phase_heard = false;
    }

    /// The peer acknowledged this 1-RTT packet of a path.
    pub(in crate::connection) fn on_acked(&mut self, path: u32, number: u64) {
        let start = self.starts.iter().find(|it| it.0 == path);
        self.is_phase_heard |= start.is_none_or(|it| it.1 <= number);
    }

    /// Whether the closed connection answers this packet, as `rattle/kuic_life/src/answers.rt` has it.
    pub(in crate::connection) fn is_answered(&mut self) -> bool {
        self.late += 1;
        self.late.is_power_of_two()
    }

    fn to(&mut self, high: u64) -> u64 {
        let word = self.draw.next();
        high.checked_add(1).map_or(word, |end| word % end)
    }

    pub(in crate::connection) fn random<T: Drawn>(&mut self) -> T {
        T::draw(self)
    }

    pub(in crate::connection) fn random_range(&mut self, range: std::ops::Range<u64>) -> u64 {
        range.start + self.to(range.end - range.start - 1)
    }

    /// True in `count` of `of` cases, of which it's only asked for all but one.
    pub(in crate::connection) fn random_ratio(&mut self, count: u32, of: u32) -> bool {
        assert_eq!(count + 1, of);
        self.to(count.into()) != 0
    }

    /// Instead of a sealed one with the time in it.
    pub(in crate::connection) fn ticket(&mut self, port: u16) -> Option<Bytes> {
        self.tickets = self.tickets.checked_sub(1)?;
        Some(toy::token(self.tickets, port).into())
    }
}

pub(in crate::connection) trait Drawn {
    fn draw(from: &mut Rng) -> Self;
}

impl Drawn for u64 {
    fn draw(from: &mut Rng) -> Self {
        from.to(u64::MAX)
    }
}

impl Drawn for bool {
    fn draw(from: &mut Rng) -> Self {
        from.to(1) == 1
    }
}
