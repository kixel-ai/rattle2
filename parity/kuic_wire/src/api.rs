//! What the scripts call, by the names that `rattle/kuic_wire/src/api.rt` has for the port.

mod frames;
mod headers;
mod parameters;
mod writes;

use crate::coding::BufMutExt;
use crate::{TransportError, VarInt};
use std::fmt::Display;

pub(crate) use frames::frames;
pub(crate) use headers::{packet, packet_number, write_packet};
pub(crate) use parameters::parameters;
pub(crate) use writes::{ack, ack_times, name, write};

/// A number, or the last that there is if it has no varint.
fn var(value: u64) -> VarInt {
    VarInt::from_u64(value).unwrap_or(VarInt::MAX)
}

pub(crate) fn put_var(out: &mut Vec<u8>, value: u64) {
    out.write(var(value));
}

fn note_bytes(log: &mut Vec<u64>, bytes: &[u8]) {
    log.push(bytes.len() as u64);
    log.extend(bytes.iter().map(|it| u64::from(*it)));
}

fn note_some(log: &mut Vec<u64>, number: Option<u64>) {
    log.push(number.is_some().into());
    log.extend(number);
}

fn note_var(log: &mut Vec<u64>, number: Option<VarInt>) {
    note_some(log, number.map(VarInt::into_inner));
}

/// Notes that it could be shown, and how.
fn note_shown(log: &mut Vec<u64>, it: &impl Display) {
    log.push(1);
    note_bytes(log, it.to_string().as_bytes());
}

/// The number that a type of frame has.
fn type_number(ty: crate::frame::FrameType) -> u64 {
    let mut out = Vec::new();
    out.write(ty);
    crate::coding::BufExt::get_var(&mut &out[..]).unwrap()
}

fn note_error(log: &mut Vec<u64>, error: &TransportError) {
    log.push(error.code.into());
    note_some(log, error.frame.map(type_number));
    note_shown(log, error);
}
