//! Writing frames, and reading them again.

use super::{frames, note_bytes, note_error, note_shown, note_some, put_var, var};
use crate::coding::{BufMutExt, Codec};
use crate::frame::*;
use crate::range_set::ArrayRangeSet;
use crate::{ConnectionId, Dir, Side, StreamId, TransportError, TransportErrorCode as Code, path};
use bytes::{BufMut, Bytes};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};

fn path(number: u64) -> path::Id {
    path::Id(number as u32)
}

fn text(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|it| {
            if *it < 192 {
                (it % 95 + 32) as char
            } else {
                '€'
            }
        })
        .collect()
}

fn sixteen(bytes: &[u8]) -> [u8; 16] {
    std::array::from_fn(|at| bytes.get(at).copied().unwrap_or(0))
}

/// A type of frame, which only the wire makes from a number.
fn frame_type(number: u64) -> FrameType {
    let mut out = Vec::new();
    put_var(&mut out, number);
    FrameType::decode(&mut &out[..]).unwrap()
}

pub(crate) fn write(kind: u8, numbers: [u64; 4], body: &[u8], log: &mut Vec<u64>) {
    let [a, b, c, d] = numbers.map(var);
    let id = StreamId(a.into_inner());
    let data = Bytes::copy_from_slice(body);
    let mut out = Vec::new();
    match kind {
        0 | 1 => {
            let reliable_size = (kind == 1).then_some(d);
            ResetStream {
                id,
                error_code: b,
                final_offset: c,
                reliable_size,
            }
            .encode(&mut out);
        }
        2 => StopSending { id, error_code: b }.encode(&mut out),
        // The port can't make one that every reader refuses.
        3 | 4 if body.is_empty() => return,
        3 | 4 => NewConnectionId {
            path: (kind == 4).then_some(c),
            sequence: a.max(b).into_inner(),
            retire_prior_to: a.min(b).into_inner(),
            id: ConnectionId::new(&body[..body.len().min(20)]),
            reset_token: sixteen(body).into(),
        }
        .encode(&mut out),
        5 | 6 => RetireConnectionId {
            path: (kind == 6).then_some(b),
            sequence: a.into_inner(),
        }
        .encode(&mut out),
        7 => AckFrequency {
            sequence: a,
            ack_eliciting_threshold: b,
            request_max_ack_delay: c,
            reordering_threshold: d,
        }
        .encode(&mut out),
        8 | 9 => {
            let all = sixteen(body);
            let ip = match kind {
                8 => IpAddr::V4(Ipv4Addr::new(all[0], all[1], all[2], all[3])),
                _ => IpAddr::V6(Ipv6Addr::from(all)),
            };
            ObservedAddress {
                sequence: a,
                address: SocketAddr::new(ip, numbers[1] as u16),
            }
            .encode(&mut out);
        }
        10 => PathAbandon {
            path: a,
            error_code: b,
        }
        .encode(&mut out),
        11 => PathStatus {
            path: a,
            sequence: b,
            status: path::Status::Available,
        }
        .encode(&mut out),
        12 => PathStatus {
            path: a,
            sequence: b,
            status: path::Status::Backup,
        }
        .encode(&mut out),
        13 => {
            encode_max_path_id(path(numbers[0]), &mut out);
            encode_paths_blocked(path(numbers[1]), &mut out);
            encode_path_cids_blocked(path(numbers[2]), d, &mut out);
            // kuic's connection writes these two itself.
            out.write(FrameType::MAX_DATA);
            out.write(a);
            out.write(FrameType::MAX_STREAM_DATA);
            out.write(StreamId(b.into_inner()));
            out.write(c);
        }
        14 => ConnectionClose {
            error_code: Code::from_varint(a),
            frame_type: (numbers[1] != 0).then(|| frame_type(numbers[1])),
            reason: text(body),
        }
        .encode(&mut out, (numbers[2] % 128) as usize),
        15 => ApplicationClose {
            error_code: a,
            reason: text(body),
        }
        .encode(&mut out, (numbers[1] % 128) as usize),
        16 | 17 => {
            let start = b.into_inner();
            let meta = StreamMeta {
                id,
                offsets: start..start + body.len() as u64,
                fin: numbers[2] % 2 == 0,
            };
            meta.encode(kind == 16, &mut out);
            out.put_slice(body);
        }
        18 => Crypto {
            offset: a.into_inner(),
            data,
        }
        .encode(&mut out),
        19 => {
            let token = NewToken { token: data };
            token.encode(&mut out);
            log.push(token.size() as u64);
        }
        _ => {
            OutgoingDatagram::new(data).encode(&mut out);
            note_some(log, Datagram::max_payload(numbers[0] % 0x10000));
        }
    }
    note_bytes(log, &out);
    frames(&out, true, log);
}

pub(crate) fn name(number: u64, kind: u8, log: &mut Vec<u64>) {
    let small = number % 0x200;
    let code = Code::from_varint(var(if kind < 128 { small } else { number }));
    let ty = frame_type(if kind.is_multiple_of(2) {
        small
    } else {
        number
    });
    note_shown(log, &code);
    note_shown(log, &ty);
    log.push(1);
    note_bytes(log, format!("{code:?} {ty:?}").as_bytes());
    let reason = if kind.is_multiple_of(3) { "" } else { "why" };
    let mut error = TransportError::new(Code::crypto(kind), reason.into());
    error.frame = kind.is_multiple_of(5).then_some(ty);
    note_error(log, &error);
    let id = StreamId(var(number).into_inner());
    log.push(id.index());
    log.push((StreamId::new(id.initiator(), id.dir(), id.index()) == id).into());
    log.push((id.initiator() == Side::Client).into());
    log.push((id.dir() == Dir::Bi).into());
}

fn counts(marks: Option<[u64; 3]>) -> Option<EcnCounts> {
    marks
        .map(|it| it.map(|it| var(it).into_inner()))
        .map(|[ect0, ect1, ce]| EcnCounts { ect0, ect1, ce })
}

/// The packets of these ranges, unless there are none, or one that has no varint.
fn packets(ranges: &[(u64, u64)]) -> Option<ArrayRangeSet> {
    let mut set = ArrayRangeSet::new();
    for (start, end) in ranges {
        set.insert(*start..*end);
    }
    (set.max()? < 1 << 62).then_some(set)
}

pub(crate) fn ack(
    on: Option<u32>,
    delay: u64,
    ranges: &[(u64, u64)],
    marks: Option<[u64; 3]>,
    log: &mut Vec<u64>,
) {
    let Some(set) = packets(ranges) else { return };
    let ecn = counts(marks);
    let on = on.map(path::Id);
    let mut out = Vec::new();
    match on {
        Some(path) => PathAck::encode(path, var(delay).into_inner(), &set, ecn.as_ref(), &mut out),
        None => Ack::encode(var(delay).into_inner(), &set, ecn.as_ref(), false, &mut out),
    }
    note_bytes(log, &out);
    let newest = set.iter().next_back().unwrap();
    log.push(Ack::newest_size(on, delay, newest, ecn.as_ref()) as u64);
    frames(&out, true, log);
}

pub(crate) fn ack_times(
    delay: u64,
    ranges: &[(u64, u64)],
    marks: Option<[u64; 3]>,
    received: &[(u64, u64)],
    space: usize,
    log: &mut Vec<u64>,
) {
    let Some(set) = packets(ranges) else { return };
    let largest = set.max().unwrap();
    // The script counts down from a number that has a varint, and from the last packet.
    let mut last = (1 << 62) - 1;
    for (packet, time) in received {
        if *packet > largest || *time > last {
            return;
        }
        last = *time;
    }
    let mut out = Vec::new();
    Ack::encode(
        var(delay).into_inner(),
        &set,
        counts(marks).as_ref(),
        true,
        &mut out,
    );
    log.push(ReceiveTimestamps::encode(largest, received.iter().copied(), space, &mut out) as u64);
    note_bytes(log, &out);
    frames(&out, true, log);
    let mut on = Vec::new();
    put_var(
        &mut on,
        if marks.is_some() {
            0x0317830a
        } else {
            0x03178309
        },
    );
    put_var(&mut on, delay);
    on.extend_from_slice(&out[4..]);
    frames(&on, true, log);
}
