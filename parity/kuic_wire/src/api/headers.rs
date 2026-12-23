//! Reading and writing packets' headers, with the keys that `rattle/kuic_wire/src/headers.rt` has too.

use super::{note_bytes, note_shown, note_some};
use crate::crypto::{HeaderKey, PacketKey};
use crate::packet::*;
use crate::{ConnectionId, path};
use bytes::{Bytes, BytesMut};

struct Mask;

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

struct Seal;

impl PacketKey for Seal {
    fn encrypt(&self, path: path::Id, number: u64, packet: &mut [u8], header_len: usize) {
        let end = packet.len() - 3;
        let key = number as u8 ^ path.0 as u8;
        packet[header_len..end].iter_mut().for_each(|it| *it ^= key);
        let sum = packet[..end]
            .iter()
            .fold(key, |sum, it| sum.rotate_left(1) ^ it);
        packet[end..].copy_from_slice(&[sum, key, !sum]);
    }
}

fn note_ids(log: &mut Vec<u64>, dst_cid: &ConnectionId, src_cid: &ConnectionId, version: u32) {
    note_bytes(log, dst_cid);
    note_bytes(log, src_cid);
    log.push(version.into());
}

fn note_drop(log: &mut Vec<u64>, error: &PacketDecodeError) {
    note_shown(log, error);
    if let PacketDecodeError::UnsupportedVersion {
        src_cid,
        dst_cid,
        version,
    } = error
    {
        note_ids(log, dst_cid, src_cid, *version);
    }
}

fn space_number(space: SpaceId) -> u64 {
    match space {
        SpaceId::Initial => 0,
        SpaceId::Handshake => 1,
        SpaceId::Data => 2,
    }
}

/// Notes a header by what a reader that has no key sees, which `PartialDecode` keeps to itself.
fn note_protected(
    log: &mut Vec<u64>,
    it: &PartialDecode,
    parser: &FixedLengthConnectionIdParser,
    grease: bool,
) {
    let mut packet = std::io::Cursor::new(it.data());
    match ProtectedHeader::decode(&mut packet, parser, grease)
        .unwrap()
        .unwrap()
    {
        ProtectedHeader::Initial(it) => {
            log.push(0);
            note_ids(log, &it.dst_cid, &it.src_cid, it.version);
            log.extend([it.token_pos.start as u64, it.token_pos.len() as u64, it.len]);
        }
        ProtectedHeader::Long {
            ty: LongType::Handshake,
            dst_cid,
            src_cid,
            len,
            version,
        } => {
            log.push(1);
            note_ids(log, &dst_cid, &src_cid, version);
            log.push(len);
        }
        ProtectedHeader::Retry {
            dst_cid,
            src_cid,
            version,
        } => {
            log.push(2);
            note_ids(log, &dst_cid, &src_cid, version);
        }
        ProtectedHeader::Short { spin, dst_cid } => {
            log.extend([3, spin.into()]);
            note_bytes(log, &dst_cid);
        }
        ProtectedHeader::VersionNegotiate {
            random,
            dst_cid,
            src_cid,
        } => {
            log.push(4);
            note_ids(log, &dst_cid, &src_cid, random.into());
        }
    }
    note_bytes(log, &it.dst_cid());
    log.push(it.has_long_header().into());
    note_some(log, it.space().map(space_number));
}

fn note_header(log: &mut Vec<u64>, header: &Header) {
    match header {
        Header::Initial(it) => {
            log.push(0);
            note_ids(log, &it.dst_cid, &it.src_cid, it.version);
        }
        Header::Long {
            ty: LongType::Handshake,
            dst_cid,
            src_cid,
            version,
            ..
        } => {
            log.push(1);
            note_ids(log, dst_cid, src_cid, *version);
        }
        Header::Retry {
            dst_cid,
            src_cid,
            version,
        } => {
            log.push(2);
            note_ids(log, dst_cid, src_cid, *version);
        }
        Header::Short { spin, dst_cid, .. } => {
            log.extend([3, (*spin).into()]);
            note_bytes(log, dst_cid);
        }
        Header::VersionNegotiate {
            random,
            dst_cid,
            src_cid,
        } => {
            log.push(4);
            note_ids(log, dst_cid, src_cid, (*random).into());
        }
    }
    if let Some(number) = header.number() {
        log.extend([number.len() as u64, number.expand(0)]);
    }
    log.extend([header.is_protected(), header.key_phase(), header.is_short()].map(u64::from));
    log.push(space_number(header.space()));
    note_bytes(log, &header.dst_cid());
}

pub(crate) fn packet(datagram: &[u8], cid_len: usize, grease: bool, log: &mut Vec<u64>) {
    let parser = FixedLengthConnectionIdParser::new(cid_len.min(20));
    let mut left = BytesMut::from(datagram);
    for _ in 0..8 {
        let (it, rest) = match PartialDecode::new(left, &parser, grease) {
            Ok(it) => it,
            Err(error) => return note_drop(log, &error),
        };
        log.push(it.len() as u64);
        log.push(rest.as_ref().map_or(0, |it| it.len()) as u64);
        note_protected(log, &it, &parser, grease);
        match it.finish(Some(&Mask)) {
            Ok(it) => note_packet(log, &it),
            Err(error) => note_drop(log, &error),
        }
        match rest {
            Some(rest) => left = rest,
            None => return,
        }
    }
}

fn note_packet(log: &mut Vec<u64>, it: &Packet) {
    note_header(log, &it.header);
    note_bytes(log, &it.header_data);
    note_bytes(log, &it.payload);
    note_bytes(
        log,
        if let Header::Initial(it) = &it.header {
            &it.token
        } else {
            &[]
        },
    );
    log.push(it.reserved_bits_valid().into());
}

pub(crate) fn packet_number(n: u64, acked: u64, expected: u64, log: &mut Vec<u64>) {
    match PacketNumber::new(n, acked) {
        Some(short) => log.extend([
            short.len() as u64,
            short.expand(expected),
            short.expand(acked + 1),
        ]),
        None => log.push(0),
    }
}

pub(crate) fn write_packet(
    kind: u8,
    numbers: [u64; 4],
    cids: [&[u8]; 2],
    token: &[u8],
    log: &mut Vec<u64>,
) {
    let [n, distance, most, path] = numbers;
    let Some(number) = PacketNumber::new(n, n.saturating_sub(distance % 0x100000000)) else {
        return log.push(0);
    };
    let [dst_cid, src_cid] = cids.map(ConnectionId::new);
    let version = 1;
    let header = match kind % 8 {
        0 | 1 => {
            let token = Bytes::copy_from_slice(token);
            Header::Initial(InitialHeader {
                dst_cid,
                src_cid,
                token,
                number,
                version,
            })
        }
        2 | 3 => Header::Long {
            ty: LongType::Handshake,
            dst_cid,
            src_cid,
            number,
            version,
        },
        4 => Header::Retry {
            dst_cid,
            src_cid,
            version,
        },
        5 => Header::VersionNegotiate {
            random: kind,
            dst_cid,
            src_cid,
        },
        _ => Header::Short {
            spin: kind.is_multiple_of(3),
            key_phase: most.is_multiple_of(2),
            dst_cid,
            number,
        },
    };
    let mut out = vec![9];
    let partial = header.encode(&mut out, if most % 4 < 2 { 1200 } else { 1 << 14 });
    log.extend([partial.start as u64, partial.header_len as u64]);
    out.extend_from_slice(token);
    out.extend_from_slice(&[kind; 8]);
    let key = (kind % 3 != 1).then_some((path::Id(path as u32), n, &Seal as &dyn PacketKey));
    let start = partial.start;
    partial.finish(&mut out[start..], &Mask, key);
    note_bytes(log, &out);
    packet(&out[1..], dst_cid.len(), false, log);
}
