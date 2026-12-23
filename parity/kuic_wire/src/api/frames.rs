//! Reading frames.

use super::{note_bytes, note_error, note_some, note_var, type_number};
use crate::frame::{Ack, Close, EcnCounts, Frame, Iter, PathAck};
use crate::{Dir, VarInt, path};
use bytes::Bytes;
use std::net::IpAddr;

pub(crate) fn frames(payload: &[u8], multipath: bool, log: &mut Vec<u64>) {
    let mut frames = match Iter::new(Bytes::copy_from_slice(payload), multipath) {
        Ok(frames) => frames,
        Err(error) => return note_error(log, &error),
    };
    let mut left = payload.len();
    while let Some((frame, size)) = frames.next_with_size() {
        match frame {
            Ok(frame) => {
                log.push(frame.is_ack_eliciting().into());
                note_frame(log, &frame);
            }
            Err(error) => note_error(log, &error.into()),
        }
        left -= size;
        log.push(left as u64);
    }
}

fn note(log: &mut Vec<u64>, numbers: &[VarInt]) {
    log.extend(numbers.iter().map(|it| it.into_inner()));
}

fn note_ecn(log: &mut Vec<u64>, ecn: Option<EcnCounts>) {
    match ecn {
        Some(EcnCounts { ect0, ect1, ce }) => log.extend([ect0, ect1, ce]),
        None => log.push(0),
    }
}

fn note_ack(log: &mut Vec<u64>, it: &Ack) {
    log.extend([it.largest, it.delay_micros(3), it.delay]);
    log.extend(it.iter().flat_map(|it| [*it.start(), *it.end()]));
    note_ecn(log, it.ecn);
    log.extend(
        it.receive_timestamps()
            .into_iter()
            .flatten()
            .flat_map(|(packet, time)| [packet, time]),
    );
}

fn note_path_ack(log: &mut Vec<u64>, it: PathAck) {
    log.extend([it.largest, it.path.into_inner(), it.delay]);
    let (ecn, timestamps) = (it.ecn, it.timestamps);
    log.extend(Ack::from(it).iter().flat_map(|it| [*it.start(), *it.end()]));
    note_ecn(log, ecn);
    note_some(log, timestamps.map(u64::from));
}

/// A reason whose bytes had some that aren't text could have been any other such.
fn note_text(log: &mut Vec<u64>, text: &str) {
    if text.contains('\u{fffd}') {
        log.push(u64::MAX);
    } else {
        note_bytes(log, text.as_bytes());
    }
}

fn note_close(log: &mut Vec<u64>, close: &Close) {
    log.push(close.is_transport_layer().into());
    match close {
        Close::Connection(it) => {
            log.push(it.error_code.into());
            note_some(log, it.frame_type.map(type_number));
            note_text(log, &it.reason);
        }
        Close::Application(it) => {
            note(log, &[it.error_code]);
            note_text(log, &it.reason);
        }
    }
}

fn note_frame(log: &mut Vec<u64>, frame: &Frame) {
    let uni = |dir: &Dir| u64::from(*dir == Dir::Uni);
    match frame {
        Frame::Padding => log.push(0),
        Frame::Ping => log.push(1),
        Frame::Ack(it) => {
            log.push(2);
            note_ack(log, it);
        }
        Frame::ResetStream(it) => {
            log.extend([3, it.id.0]);
            note(log, &[it.error_code, it.final_offset]);
            note_var(log, it.reliable_size);
        }
        Frame::StopSending(it) => log.extend([4, it.id.0, it.error_code.into_inner()]),
        Frame::Crypto(it) => {
            log.extend([5, it.offset]);
            note_bytes(log, &it.data);
        }
        Frame::NewToken(it) => {
            log.push(6);
            note_bytes(log, &it.token);
        }
        Frame::Stream(it) => {
            log.extend([7, it.id.0, it.offset, it.fin.into()]);
            note_bytes(log, &it.data);
        }
        Frame::MaxData(max) => log.extend([8, max.into_inner()]),
        Frame::MaxStreamData { id, offset } => log.extend([9, id.0, *offset]),
        Frame::MaxStreams { dir, count } => log.extend([10, uni(dir), *count]),
        Frame::DataBlocked { offset } => log.extend([11, *offset]),
        Frame::StreamDataBlocked { id, offset } => log.extend([12, id.0, *offset]),
        Frame::StreamsBlocked { dir, limit } => log.extend([13, uni(dir), *limit]),
        Frame::Close(close) => {
            log.push(14);
            note_close(log, close);
        }
        Frame::Datagram(it) => {
            log.push(15);
            note_bytes(log, &it.data);
        }
        Frame::NewConnectionId(it) => {
            log.push(16);
            note_var(log, it.path);
            log.extend([it.sequence, it.retire_prior_to]);
            note_bytes(log, &it.id);
            note_bytes(log, &it.reset_token);
            log.push(it.size_bound() as u64);
        }
        Frame::RetireConnectionId(it) => {
            log.push(17);
            note_var(log, it.path);
            log.extend([it.sequence, it.size_bound() as u64]);
        }
        Frame::PathChallenge(token) => log.extend([18, *token]),
        Frame::PathResponse(token) => log.extend([19, *token]),
        Frame::AckFrequency(it) => {
            log.push(20);
            note(
                log,
                &[
                    it.sequence,
                    it.ack_eliciting_threshold,
                    it.request_max_ack_delay,
                    it.reordering_threshold,
                ],
            );
        }
        Frame::ObservedAddress(it) => {
            log.extend([21, it.sequence.into_inner()]);
            match it.address.ip() {
                IpAddr::V4(ip) => note_bytes(log, &ip.octets()),
                IpAddr::V6(ip) => note_bytes(log, &ip.octets()),
            }
            log.push(it.address.port().into());
        }
        Frame::ImmediateAck => log.push(22),
        Frame::HandshakeDone => log.push(23),
        Frame::PathAck(it) => {
            log.push(24);
            let PathAck {
                path,
                largest,
                delay,
                ref additional,
                ecn,
                timestamps,
            } = *it;
            note_path_ack(
                log,
                PathAck {
                    path,
                    largest,
                    delay,
                    additional: additional.clone(),
                    ecn,
                    timestamps,
                },
            );
        }
        Frame::PathAbandon(it) => {
            log.extend([25, it.path.into_inner(), it.error_code.into_inner()])
        }
        Frame::PathStatus(it) => {
            log.extend([26, it.path.into_inner(), it.sequence.into_inner()]);
            log.push((it.status == path::Status::Available).into());
        }
        Frame::MaxPathId(max) => log.extend([27, max.into_inner()]),
        Frame::PathsBlocked(max) => log.extend([28, max.into_inner()]),
        Frame::PathCidsBlocked { path, next } => {
            log.extend([29, path.into_inner(), next.into_inner()])
        }
    }
}
