//! What `script.rt` calls, by the names that `rattle/kuic_recovery/src/api.rt` has too, with `kuic`'s own code behind it.

mod asks;
mod clock;
mod control;
mod duplicates;
mod keys;
mod lost;
mod mtu;
mod numbers;
mod resend;
mod sealing;
mod sent;
mod trail;

pub(crate) use asks::{Frequency, count, sum};
pub(crate) use clock::{Clock, Life};
pub(crate) use duplicates::{Numbers, Probing};
pub(crate) use keys::{Keyring, protect};
pub(crate) use lost::Lost;
pub(crate) use mtu::Mtu;
pub(crate) use numbers::{Received, Sending};
pub(crate) use resend::Queue;
pub(crate) use sealing::Sealing;
pub(crate) use sent::Sent;
pub(crate) use trail::Trail;

use crate::range_set::ArrayRangeSet;
use crate::{Instant, VarInt, nanos};

const LAST: u64 = VarInt::MAX.into_inner();

fn note_bytes(log: &mut Vec<u64>, bytes: &[u8]) {
    log.push(bytes.len() as u64);
    log.extend(bytes.iter().map(|&it| u64::from(it)));
}

fn note_flag(log: &mut Vec<u64>, flag: bool) {
    log.push(flag.into());
}

fn note_some(log: &mut Vec<u64>, number: Option<u64>) {
    log.push(number.is_some().into());
    log.extend(number);
}

fn note_time(log: &mut Vec<u64>, at: Option<Instant>) {
    note_some(log, at.map(nanos));
}

fn note_ranges(log: &mut Vec<u64>, ranges: &ArrayRangeSet) {
    log.push(ranges.len() as u64);
    for range in ranges.iter() {
        log.extend([range.start, range.end]);
    }
}

fn var(value: u64) -> VarInt {
    VarInt::from_u64(value).unwrap_or(VarInt::MAX)
}
