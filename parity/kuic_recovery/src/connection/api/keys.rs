//! Which keys open a packet, with the keys that `rattle/kuic_recovery/src/keys.rt` has too.

use super::super::packet_crypto::{PrevCrypto, decrypt_packet_body, unprotect_header};
use super::super::route::Many;
use super::super::spaces::{PacketSpace, PacketSpaces, Spaces};
use super::{LAST, note_bytes, note_flag};
use crate::crypto::{CryptoError, HeaderKey, KeyPair, Keys, PacketKey};
use crate::packet::{FixedLengthConnectionIdParser, PartialDecode, SpaceId};
use crate::{ResetToken, TransportErrorCode, instant, path};
use bytes::BytesMut;

pub(super) struct Mask;

impl Mask {
    fn apply(packet: &mut [u8], number_at: usize, hides: bool) {
        let mask = packet[number_at + 4] ^ packet[number_at + 5].rotate_left(3);
        let first = packet[0];
        packet[0] ^= mask & if first < 0x80 { 0x1f } else { 0x0f };
        let len = if hides { first } else { packet[0] } % 4 + 1;
        for at in 0..len {
            packet[number_at + usize::from(at)] ^= mask.rotate_left(u32::from(at) + 1);
        }
    }
}

impl HeaderKey for Mask {
    fn decrypt(&self, number_at: usize, packet: &mut [u8]) {
        Self::apply(packet, number_at, false);
    }

    fn encrypt(&self, number_at: usize, packet: &mut [u8]) {
        Self::apply(packet, number_at, true);
    }

    fn sample_size(&self) -> usize {
        2
    }
}

pub(super) struct Seal(pub(super) u8);

impl Seal {
    fn key(&self, path: path::Id, number: u64) -> u8 {
        number as u8 ^ path.0 as u8 ^ self.0
    }
}

fn sum(key: u8, bytes: impl Iterator<Item = u8>) -> u8 {
    bytes.fold(key, |sum, it| sum.rotate_left(1) ^ it)
}

impl PacketKey for Seal {
    fn encrypt(&self, path: path::Id, number: u64, packet: &mut [u8], header_len: usize) {
        let end = packet.len() - 3;
        let key = self.key(path, number);
        packet[header_len..end].iter_mut().for_each(|it| *it ^= key);
        let sum = sum(key, packet[..end].iter().copied());
        packet[end..].copy_from_slice(&[sum, key, !sum]);
    }

    fn decrypt(
        &self,
        path: path::Id,
        number: u64,
        header: &[u8],
        payload: &mut BytesMut,
    ) -> Result<(), CryptoError> {
        let end = payload.len().checked_sub(3).ok_or(CryptoError)?;
        let key = self.key(path, number);
        let sum = sum(key, header.iter().chain(&payload[..end]).copied());
        let is_good = payload[end..] == [sum, key, !sum];
        payload.truncate(end);
        payload.iter_mut().for_each(|it| *it ^= key);
        is_good.then_some(()).ok_or(CryptoError)
    }

    fn tag_len(&self) -> usize {
        3
    }
}

pub(crate) fn protect(
    packet: &mut Vec<u8>,
    number_at: usize,
    header_len: usize,
    secret: u8,
    path: u32,
    number: u64,
) {
    packet.extend([0; 3]);
    let len = packet.len();
    if header_len <= len - 3 && len >= number_at + 6 && number <= LAST {
        Seal(secret).encrypt(path::Id(path), number, packet, header_len);
        Mask.encrypt(number_at, packet);
    }
}

fn pair(secret: u8) -> KeyPair<Box<dyn PacketKey>> {
    KeyPair {
        local: Box::new(Seal(secret)),
        remote: Box::new(Seal(secret)),
    }
}

pub(super) fn keys(secret: u8) -> Keys {
    Keys {
        header: KeyPair {
            local: Box::new(Mask),
            remote: Box::new(Mask),
        },
        packet: pair(secret),
    }
}

fn space(number: u8) -> SpaceId {
    match number % 3 {
        0 => SpaceId::Initial,
        1 => SpaceId::Handshake,
        _ => SpaceId::Data,
    }
}

pub(crate) struct Keyring {
    spaces: PacketSpaces,
    numbers: Spaces,
    phase: bool,
    prev: Option<PrevCrypto<path::Id>>,
    next: KeyPair<Box<dyn PacketKey>>,
}

impl Keyring {
    pub(crate) fn new() -> Self {
        Self {
            spaces: PacketSpaces::new(PacketSpace::new()),
            numbers: Spaces::with_handshake(instant(0)),
            phase: false,
            prev: None,
            next: pair(0),
        }
    }

    pub(crate) fn install(&mut self, at: u8, secret: u8) {
        if let Some(it) = self.spaces.get_mut(space(at)) {
            it.crypto = Some(keys(secret));
        }
    }

    pub(crate) fn discard(&mut self, at: u8) {
        if let Some(it) = self.spaces.get_mut(space(at)) {
            it.discard();
        }
    }

    pub(crate) fn end_handshake(&mut self) {
        self.spaces.end_handshake();
        self.numbers.end_handshake();
    }

    pub(crate) fn receive(&mut self, at: u8, number: u64) {
        let at = space(at);
        if self.numbers.has(at) {
            let it = &mut self.numbers[at];
            it.dedup.insert(number.min(LAST));
            it.rx_packet = it.rx_packet.max(number);
        }
    }

    pub(crate) fn update(
        &mut self,
        before: u8,
        next: u8,
        end: Option<(u32, u64)>,
        update_unacked: bool,
    ) {
        self.prev = Some(PrevCrypto {
            crypto: pair(before),
            end_packet: end.map(|(path, number)| (path::Id(path), number, instant(0))),
            update_unacked,
        });
        self.next = pair(next);
        self.phase = !self.phase;
    }

    pub(crate) fn forget(&mut self) {
        self.prev = None;
    }

    pub(crate) fn open(
        &self,
        datagram: &[u8],
        path: u32,
        token: Option<u8>,
        phase_start: Option<u64>,
        log: &mut Vec<u64>,
    ) {
        let parser = FixedLengthConnectionIdParser::new(8);
        let Ok((partial, _)) = PartialDecode::new(BytesMut::from(datagram), &parser, false) else {
            return log.push(50);
        };
        let token = token.map(|it| ResetToken::from([it; 16]));
        let Some(shown) = unprotect_header(partial, &self.spaces, token) else {
            return log.push(51);
        };
        note_flag(log, shown.stateless_reset);
        let Some(mut packet) = shown.packet else {
            return log.push(52);
        };
        let opened = decrypt_packet_body::<Many>(
            &mut packet,
            path::Id(path),
            &self.spaces,
            &self.numbers,
            self.phase,
            self.prev.as_ref(),
            Some(&self.next),
            phase_start,
        );
        match opened {
            Ok(Some(it)) => {
                log.push(it.number);
                note_bytes(log, &packet.payload);
                note_flag(log, it.current);
                note_flag(log, it.outgoing_key_update_acked);
                note_flag(log, it.incoming_key_update);
            }
            Err(None) => log.push(60),
            Ok(None) => log.push(61),
            Err(Some(error)) => log.push(match error.code {
                TransportErrorCode::PROTOCOL_VIOLATION => 62,
                TransportErrorCode::KEY_UPDATE_ERROR => 63,
                _ => 64,
            }),
        }
    }
}
