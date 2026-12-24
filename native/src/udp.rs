//! `udp.c` for Rust, which only the tests and the benchmarks use.
//!
//! These are safe, like their declarations in Rattle: the C checks each length against the slices that it gets.

use std::os::fd::RawFd;

/// One entry of a batch, as `struct entry` in C.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(C)]
pub struct Entry {
    /// An IPv4 one is mapped, as `::ffff:a.b.c.d`.
    pub address: [u8; 16],
    /// Its place in the bytes.
    pub start: u32,
    pub len: u32,
    /// How long each datagram is that it is cut into, or 0 if it is one.
    pub segment: u16,
    /// 0 for the peer that the socket is connected to.
    pub port: u16,
    pub ecn: u32,
}

mod c {
    use super::Entry;

    unsafe extern "C" {
        pub safe fn rattle2_udp_setup(socket: i32, is_v6: bool, coalesces: bool) -> i32;
        pub fn rattle2_udp_send(
            socket: i32,
            is_v6: bool,
            entries: *const Entry,
            count: usize,
            bytes: *const u8,
            length: usize,
        ) -> i32;
        pub fn rattle2_udp_receive(
            socket: i32,
            entries: *mut Entry,
            count: usize,
            bytes: *mut u8,
            length: usize,
        ) -> i32;
    }
}

/// Asks for the ECN bits of what comes, and for runs of datagrams in one piece if `coalesces`.
pub fn setup(socket: RawFd, is_v6: bool, coalesces: bool) -> i32 {
    c::rattle2_udp_setup(socket, is_v6, coalesces)
}

/// Sends the first entries, and returns how many, or a negative `errno`.
pub fn send(socket: RawFd, is_v6: bool, entries: &[Entry], bytes: &[u8]) -> i32 {
    // SAFETY: both are slices with their lengths, which the C only reads, and stays within.
    unsafe {
        c::rattle2_udp_send(
            socket,
            is_v6,
            entries.as_ptr(),
            entries.len(),
            bytes.as_ptr(),
            bytes.len(),
        )
    }
}

/// Fills the first entries with what has come, and returns how many, or a negative `errno`.
pub fn receive(socket: RawFd, entries: &mut [Entry], bytes: &mut [u8]) -> i32 {
    // SAFETY: both are slices with their lengths, which the C stays within. Any bits are a valid `Entry`.
    unsafe {
        c::rattle2_udp_receive(
            socket,
            entries.as_mut_ptr(),
            entries.len(),
            bytes.as_mut_ptr(),
            bytes.len(),
        )
    }
}
