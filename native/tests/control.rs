//! What the C hands to `sendmmsg`. This is a program of its own, since it takes the place of libc's for all of it.
#![cfg(target_os = "linux")]

use std::cell::RefCell;
use std::hint::black_box;

use rattle_native::udp::{self, Entry};

thread_local! {
    /// The control bytes of each message of the last call.
    static CONTROLS: RefCell<Vec<Vec<u8>>> = const { RefCell::new(Vec::new()) };
}

/// SAFETY: no other function of this program has the name, and it takes what libc's does.
#[unsafe(no_mangle)]
unsafe extern "C" fn sendmmsg(
    _socket: libc::c_int,
    messages: *mut libc::mmsghdr,
    count: libc::c_uint,
    _flags: libc::c_int,
) -> libc::c_int {
    // SAFETY: the C passes so many messages.
    let messages = unsafe { std::slice::from_raw_parts(messages, count as usize) };
    let controls = messages.iter().map(|it| {
        let (start, len) = (it.msg_hdr.msg_control, it.msg_hdr.msg_controllen);
        // SAFETY: each message has a buffer of so many bytes, all of which the C has to have set.
        unsafe { std::slice::from_raw_parts(start.cast::<u8>(), len) }.to_vec()
    });
    CONTROLS.set(controls.collect());
    count as libc::c_int
}

/// Leaves the stack below its caller full of ones, so that what the C doesn't set shows.
#[inline(never)]
fn soil() {
    black_box(&mut [0xffu8; 64 * 1024]);
}

/// The kernel gets no bytes that were on the stack before, in the padding after a value or elsewhere.
#[test]
fn control_bytes_are_all_set() {
    let entry = Entry {
        address: [1; 16],
        len: 2000,
        segment: 1200,
        port: 9,
        ecn: 2,
        ..Entry::default()
    };
    for (is_v6, level, kind) in [
        (false, libc::IPPROTO_IP, libc::IP_TOS),
        (true, libc::IPPROTO_IPV6, libc::IPV6_TCLASS),
    ] {
        // A header is a `size_t` and two `int`s. The value is padded to 8 bytes.
        let message = |len: usize, level: i32, kind: i32, value: [u8; 8]| {
            let numbers = [level.to_ne_bytes(), kind.to_ne_bytes()].concat();
            [&len.to_ne_bytes()[..], &numbers, &value].concat()
        };
        let mut ecn = [0; 8];
        ecn[..4].copy_from_slice(&2i32.to_ne_bytes());
        let mut segment = [0; 8];
        segment[..2].copy_from_slice(&1200u16.to_ne_bytes());
        let expected = [
            message(20, level, kind, ecn),
            message(18, libc::SOL_UDP, libc::UDP_SEGMENT, segment),
        ]
        .concat();
        soil();
        assert_eq!(udp::send(-1, is_v6, &[entry; 64], &[0; 2000]), 64);
        assert_eq!(CONTROLS.take(), vec![expected; 64]);
    }
}
