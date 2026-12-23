//! What the scripts call, by the names that `rattle/kuic_base/src/api.rt` has for the port.

use std::net::{Ipv4Addr, Ipv6Addr};

use crate::coding::{BufExt, BufMutExt, Codec};

pub(crate) use crate::range_set::{ArrayRangeSet, RangeSet};
pub(crate) use crate::varint::VarInt;

pub(crate) fn tree_len(set: &RangeSet) -> usize {
    set.overlapping(0..u64::MAX).count()
}

pub(crate) fn array_min(set: &ArrayRangeSet) -> Option<u64> {
    set.iter().next().map(|it| it.start)
}

pub(crate) fn read_varint(rest: &mut &[u8]) -> Option<VarInt> {
    rest.get().ok()
}

pub(crate) fn read_var(rest: &mut &[u8]) -> Option<u64> {
    rest.get_var().ok()
}

pub(crate) fn size(value: VarInt) -> usize {
    value.size()
}

pub(crate) fn write_varint(value: VarInt, out: &mut Vec<u8>) {
    value.encode(out);
}

pub(crate) fn write_var(out: &mut Vec<u8>, value: u64) {
    out.write_var(value);
}

pub(crate) fn again(kind: u8, rest: &mut &[u8], out: &mut Vec<u8>) -> bool {
    match kind % 6 {
        0 => copy::<u8>(rest, out),
        1 => copy::<u16>(rest, out),
        2 => copy::<u32>(rest, out),
        3 => copy::<u64>(rest, out),
        4 => copy::<Ipv4Addr>(rest, out),
        _ => copy::<Ipv6Addr>(rest, out),
    }
}

fn copy<T: Codec>(rest: &mut &[u8], out: &mut Vec<u8>) -> bool {
    rest.get::<T>().is_ok_and(|value| {
        out.write(value);
        true
    })
}
