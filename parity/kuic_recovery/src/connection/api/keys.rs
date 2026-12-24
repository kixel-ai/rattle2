//! The keys that `rattle/kuic_recovery/src/keys.rt` has too, behind `kuic`'s traits.

use super::LAST;
use crate::crypto::{CryptoError, HeaderKey, KeyPair, Keys, PacketKey};
use crate::path;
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

/// What a key's secret is, and how many packets it may seal.
struct Seal(u8, u64);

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

    fn confidentiality_limit(&self) -> u64 {
        self.1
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
        Seal(secret, 1).encrypt(path::Id(path), number, packet, header_len);
        Mask.encrypt(number_at, packet);
    }
}

pub(super) fn pair(secret: u8, seals: u64) -> KeyPair<Box<dyn PacketKey>> {
    KeyPair {
        local: Box::new(Seal(secret, seals)),
        remote: Box::new(Seal(secret, seals)),
    }
}

pub(super) fn keys(secret: u8, seals: u64) -> Keys {
    Keys {
        header: KeyPair {
            local: Box::new(Mask),
            remote: Box::new(Mask),
        },
        packet: pair(secret, seals),
    }
}
