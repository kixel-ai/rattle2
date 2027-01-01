//! The C, on real sockets.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, UdpSocket};
use std::os::fd::{AsRawFd, IntoRawFd, RawFd};
use std::os::unix::net::UnixDatagram;

use rattle_native::udp::{self, Entry};

use crate::guarded::Guarded;
use crate::{Clause, check};

pub const TRIED: &[&str] = &[
    "native_udp::foreign::setup",
    "native_udp::foreign::send",
    "native_udp::foreign::receive",
];

const MAPPED: [u8; 16] = Ipv4Addr::LOCALHOST.to_ipv6_mapped().octets();
const LOOPBACK: [u8; 16] = Ipv6Addr::LOCALHOST.octets();
/// How many entries one call takes, as in C.
const BATCH: usize = 64;

#[derive(Debug)]
struct Sent {
    entries: usize,
    result: i32,
}

#[derive(Debug)]
struct Received {
    entries: Vec<Entry>,
    bytes: usize,
    result: i32,
}

/// Those that the call says it filled.
fn filled(call: &Received) -> &[Entry] {
    &call.entries[..usize::try_from(call.result).unwrap_or(0)]
}

const SEND: &[Clause<Sent>] = &[Clause {
    text: "result ≤ℤ pos (length entries.now)",
    holds: |it| i64::from(it.result) <= it.entries as i64,
}];
const FALSE_OF_SEND: &[Clause<Sent>] = &[
    Clause {
        text: "result ≡ pos (length entries.now)",
        holds: |it| i64::from(it.result) == it.entries as i64,
    },
    Clause {
        text: "pos 0 ≤ℤ result → result ≡ pos (length entries.now)",
        holds: |it| it.result < 0 || i64::from(it.result) == it.entries as i64,
    },
    Clause {
        text: "pos 0 ≤ℤ result",
        holds: |it| it.result >= 0,
    },
];
const RECEIVE: &[Clause<Received>] = &[
    Clause {
        text: "result ≤ℤ pos (length entries.new)",
        holds: |it| i64::from(it.result) <= it.entries.len() as i64,
    },
    Clause {
        text: "(i : ℕ) (it : types.foreign-Entry) → pos i <ℤ result → get_elem? entries.new i ≡ Some it → it.start + it.len ≤ length bytes.new",
        holds: |it| {
            filled(it)
                .iter()
                .all(|at| at.start as usize + at.len as usize <= it.bytes)
        },
    },
];
const FALSE_OF_RECEIVE: &[Clause<Received>] = &[
    Clause {
        // An entry that wasn't filled still has what its caller wrote.
        text: "(i : ℕ) (it : types.foreign-Entry) → get_elem? entries.new i ≡ Some it → it.start + it.len ≤ length bytes.new",
        holds: |it| {
            it.entries
                .iter()
                .all(|at| at.start as usize + at.len as usize <= it.bytes)
        },
    },
    Clause {
        text: ".. pos i <ℤ result .. → 0 < it.len",
        holds: |it| filled(it).iter().all(|at| at.len > 0),
    },
    Clause {
        text: ".. pos i <ℤ result .. → it.len ≤ 1500",
        holds: |it| filled(it).iter().all(|at| at.len <= 1500),
    },
    Clause {
        text: ".. pos i <ℤ result .. → it.segment ≢ 0",
        holds: |it| filled(it).iter().all(|at| at.segment != 0),
    },
];

/// Every call so far, for the clauses.
#[derive(Default)]
struct Calls {
    sent: Vec<Sent>,
    received: Vec<Received>,
}

impl Calls {
    fn send(&mut self, socket: RawFd, is_v6: bool, entries: &[Entry], bytes: &[u8]) -> i32 {
        let (entries, bytes) = (Guarded::new(entries), Guarded::new(bytes));
        let result = udp::send(socket, is_v6, &entries, &bytes);
        assert_ne!(result, -libc::EFAULT, "it reads past a slice");
        self.sent.push(Sent {
            entries: entries.len(),
            result,
        });
        result
    }

    /// Receives into the bytes, and returns the result with the entries, all of them.
    fn receive(
        &mut self,
        socket: RawFd,
        entries: &[Entry],
        bytes: &mut Guarded<u8>,
    ) -> (i32, Vec<Entry>) {
        let mut entries = Guarded::new(entries);
        let before = entries.to_vec();
        let result = udp::receive(socket, &mut entries, bytes);
        assert_ne!(result, -libc::EFAULT, "it writes past a slice");
        let call = Received {
            entries: entries.to_vec(),
            bytes: bytes.len(),
            result,
        };
        // What no axiom needs, but its comment says.
        let count = filled(&call).len();
        assert_eq!(call.entries[count..], before[count..]);
        for (new, old) in filled(&call).iter().zip(&before) {
            assert!(new.start == old.start && new.len <= old.len && new.ecn < 4);
        }
        self.received.push(call);
        (result, entries.to_vec())
    }
}

/// So many entries, each with as many bytes, one after another.
fn row(count: usize, len: u32, address: [u8; 16], port: u16) -> Vec<Entry> {
    (0..u32::try_from(count).expect("few"))
        .map(|at| Entry {
            address,
            start: at * len,
            len,
            port,
            ..Entry::default()
        })
        .collect()
}

fn zeros(len: usize) -> Guarded<u8> {
    Guarded::new(&vec![0; len])
}

/// Waits until there is a datagram, as the loopback interface may deliver on another core.
fn wait(socket: &UdpSocket) {
    socket.set_nonblocking(false).expect("it can block");
    socket
        .set_read_timeout(Some(std::time::Duration::from_secs(10)))
        .expect("a timeout");
    socket.peek(&mut [0]).expect("a datagram");
}

/// A sender, and a receiver that is set up.
fn pair(is_v6: bool, coalesces: bool) -> (UdpSocket, UdpSocket, u16) {
    let any = if is_v6 { "[::1]:0" } else { "127.0.0.1:0" };
    let (from, to) = (
        UdpSocket::bind(any).expect("a port"),
        UdpSocket::bind(any).expect("a port"),
    );
    assert_eq!(udp::setup(from.as_raw_fd(), is_v6, false), 0);
    assert_eq!(udp::setup(to.as_raw_fd(), is_v6, coalesces), 0);
    let port = to.local_addr().expect("it is bound").port();
    (from, to, port)
}

/// Datagrams arrive as they were sent, cut up or joined, with their ECN bits and their sender's address.
fn exchange(calls: &mut Calls, is_v6: bool, coalesces: bool) {
    let (from, to, port) = pair(is_v6, coalesces);
    let address = if is_v6 { LOOPBACK } else { MAPPED };
    let sent: Vec<u8> = (0..4 * 5000u32).map(|at| (at % 251) as u8).collect();
    let mut entries = row(4, 5000, address, port);
    for (ecn, it) in (0..).zip(&mut entries) {
        (it.ecn, it.segment) = (ecn, 1200);
    }
    assert_eq!(calls.send(from.as_raw_fd(), is_v6, &entries, &sent), 4);

    // Each entry is four datagrams of 1200 bytes and one of 200.
    let mut bytes = zeros(4 * 5 * 5000);
    let (mut got, mut lens, mut ecns) = (Vec::new(), Vec::new(), Vec::new());
    while got.len() < sent.len() {
        wait(&to);
        let (count, filled) = calls.receive(to.as_raw_fd(), &row(20, 5000, [9; 16], 9), &mut bytes);
        for it in &filled[..usize::try_from(count).expect("no error")] {
            assert_eq!(
                (it.address, it.port),
                (address, from.local_addr().expect("bound").port())
            );
            got.extend_from_slice(&bytes[it.start as usize..][..it.len as usize]);
            lens.push((it.len, it.segment));
            ecns.push(it.ecn);
        }
    }
    assert_eq!(got, sent);
    if coalesces {
        assert_eq!((lens, ecns), (vec![(5000, 1200); 4], vec![0, 1, 2, 3]));
    } else {
        let run = [(1200, 0), (1200, 0), (1200, 0), (1200, 0), (200, 0)];
        assert_eq!(lens, run.repeat(4));
        assert_eq!(ecns, [0, 1, 2, 3].map(|it| [it; 5]).concat());
    }
}

/// An IPv6 socket that also takes IPv4 sends and gets the ECN bits of both.
fn exchange_mapped(calls: &mut Calls) {
    let to = UdpSocket::bind("[::]:0").expect("a port");
    let from = UdpSocket::bind("[::]:0").expect("a port");
    assert_eq!(udp::setup(to.as_raw_fd(), true, true), 0);
    let port = to.local_addr().expect("bound").port();
    for address in [MAPPED, LOOPBACK] {
        let entry = Entry {
            address,
            port,
            len: 3,
            ecn: 2,
            ..Entry::default()
        };
        assert_eq!(calls.send(from.as_raw_fd(), true, &[entry], b"abc"), 1);
        wait(&to);
        let mut bytes = zeros(100);
        let (count, filled) = calls.receive(to.as_raw_fd(), &row(1, 100, [0; 16], 0), &mut bytes);
        assert_eq!(
            (count, filled[0].address, filled[0].ecn, filled[0].len),
            (1, address, 2, 3)
        );
    }
}

/// Lengths that don't fit are refused before any system call, and the rest is up to the kernel.
fn bad_lengths(calls: &mut Calls) {
    let (from, to, port) = pair(false, true);
    let (sender, receiver) = (from.as_raw_fd(), to.as_raw_fd());
    let good = row(1, 10, MAPPED, port)[0];
    let bad = [
        Entry { len: 11, ..good },
        Entry { start: 1, ..good },
        Entry {
            start: 11,
            len: 0,
            ..good
        },
        Entry {
            start: u32::MAX,
            ..good
        },
        Entry {
            len: u32::MAX,
            ..good
        },
        Entry {
            start: u32::MAX,
            len: u32::MAX,
            ..good
        },
    ];
    for entry in bad {
        for entries in [vec![entry], vec![good, entry]] {
            assert_eq!(calls.send(sender, false, &entries, &[0; 10]), -libc::EINVAL);
            assert_eq!(
                calls.receive(receiver, &entries, &mut zeros(10)).0,
                -libc::EINVAL
            );
        }
    }
    let wrong_ecn = Entry { ecn: 4, ..good };
    assert_eq!(
        calls.send(sender, false, &[wrong_ecn], &[0; 10]),
        -libc::EINVAL
    );
    // Nothing of those was sent.
    assert_eq!(
        calls.receive(receiver, &[good], &mut zeros(10)).0,
        -libc::EAGAIN
    );

    // No entries, or no bytes.
    assert_eq!(calls.send(sender, false, &[], &[]), 0);
    assert_eq!(calls.receive(receiver, &[], &mut zeros(0)).0, 0);
    // More than a datagram can have, and more segments than Linux cuts.
    let long = Entry { len: 65508, ..good };
    assert_eq!(
        calls.send(sender, false, &[long], &vec![0; 65508]),
        -libc::EMSGSIZE
    );
    let shreds = Entry {
        len: 1000,
        segment: 1,
        ..good
    };
    assert!(calls.send(sender, false, &[shreds], &[0; 1000]) < 0);
    // An error after the first entry shows only how many went out.
    assert_eq!(calls.send(sender, false, &[good, long], &vec![0; 65508]), 1);
    // A segment as long as the entry, or longer, is one datagram.
    for segment in [10, 11, u16::MAX] {
        assert_eq!(
            calls.send(sender, false, &[Entry { segment, ..good }], &[0; 10]),
            1
        );
    }
    for _ in 0..4 {
        wait(&to);
        assert_eq!(calls.receive(receiver, &[good], &mut zeros(10)).0, 1);
    }

    // An empty datagram, and one that is longer than its room.
    for (len, room) in [(0, 10), (10, 9), (10, 0)] {
        assert_eq!(
            calls.send(sender, false, &[Entry { len, ..good }], &[1; 10]),
            1
        );
        wait(&to);
        let (count, filled) =
            calls.receive(receiver, &[Entry { len: room, ..good }], &mut zeros(10));
        assert_eq!((count, filled[0].len), (1, 0));
    }

    // Of more than a batch, only the first are taken, and the rest isn't looked at.
    let mut many = row(BATCH + 5, 1, MAPPED, port);
    many[BATCH].len = u32::MAX;
    let batch = i32::try_from(BATCH).expect("few");
    assert_eq!(calls.send(sender, false, &many, &[0; BATCH]), batch);
    let mut got = 0;
    while got < batch {
        wait(&to);
        let (count, _) = calls.receive(receiver, &many, &mut zeros(BATCH));
        assert!(count > 0);
        got += count;
    }
}

/// A full buffer cuts a batch short, and then refuses.
fn full_buffers(calls: &mut Calls) {
    // Over loopback, UDP moves a datagram to the receiver at once, so its sender's buffer never fills. That of a Unix
    // socket does, by the same system call. A port of 0 sends to its peer.
    let (from, to) = UnixDatagram::pair().expect("a pair");
    let entries = row(BATCH, 1000, [0; 16], 0);
    let bytes = vec![5; BATCH * 1000];
    let mut sent = 0;
    let last = loop {
        let result = calls.send(from.as_raw_fd(), false, &entries, &bytes);
        if result < 0 {
            break result;
        }
        sent += result;
    };
    assert_eq!(last, -libc::EAGAIN);
    let some = i32::try_from(BATCH).expect("few");
    assert!(sent % some != 0, "it never sent a part of a batch");
    to.set_nonblocking(true).expect("no wait");
    let count = std::iter::from_fn(|| to.recv(&mut [0; 1000]).ok()).count();
    assert_eq!(count, usize::try_from(sent).expect("a count"));

    // A receiver whose own buffer is full drops the rest, which UDP's sender doesn't learn.
    let (from, to, port) = pair(false, false);
    let size: libc::c_int = 1;
    // SAFETY: it reads one `c_int`, which outlives the call.
    let status = unsafe {
        libc::setsockopt(
            to.as_raw_fd(),
            libc::SOL_SOCKET,
            libc::SO_RCVBUF,
            (&raw const size).cast(),
            libc::socklen_t::try_from(size_of_val(&size)).expect("small"),
        )
    };
    assert_eq!(status, 0);
    assert_eq!(
        calls.send(
            from.as_raw_fd(),
            false,
            &row(BATCH, 1000, MAPPED, port),
            &bytes
        ),
        some
    );
    wait(&to);
    let (count, _) = calls.receive(
        to.as_raw_fd(),
        &row(BATCH, 1000, MAPPED, port),
        &mut zeros(BATCH * 1000),
    );
    assert!(0 < count && count < some, "it got {count}");
}

/// What proved code may still pass after it closed a socket, or that never was one.
fn other_descriptors(calls: &mut Calls) {
    // Another thread's test could get the number of one that we just closed, so take one far above.
    let socket = UdpSocket::bind("127.0.0.1:0")
        .expect("a port")
        .into_raw_fd();
    // SAFETY: only this function knows both numbers.
    let closed = unsafe {
        let copy = libc::fcntl(socket, libc::F_DUPFD_CLOEXEC, 900);
        assert!(copy >= 900 && libc::close(copy) == 0 && libc::close(socket) == 0);
        copy
    };
    let file = std::fs::File::open("/dev/null").expect("Linux has it");
    for (descriptor, error) in [
        (closed, libc::EBADF),
        (-1, libc::EBADF),
        (i32::MAX, libc::EBADF),
        (i32::MIN, libc::EBADF),
        (file.as_raw_fd(), libc::ENOTSOCK),
    ] {
        for flag in [false, true] {
            assert_eq!(udp::setup(descriptor, flag, flag), -error);
            assert_eq!(
                calls.send(descriptor, flag, &row(2, 5, MAPPED, 9), &[0; 10]),
                -error
            );
            assert_eq!(
                calls
                    .receive(descriptor, &row(2, 5, MAPPED, 9), &mut zeros(10))
                    .0,
                -error
            );
        }
    }
    // An address of the wrong kind for the socket.
    let v4 = UdpSocket::bind("127.0.0.1:0").expect("a port");
    assert!(udp::setup(v4.as_raw_fd(), true, true) < 0);
    assert!(calls.send(v4.as_raw_fd(), true, &row(1, 5, LOOPBACK, 9), &[0; 5]) < 0);
}

/// Many threads on the same two sockets lose nothing that the kernel keeps, and mix nothing up.
fn threads(calls: &mut Calls) {
    const THREADS: usize = 4;
    const ROUNDS: usize = 50;
    let (from, to, port) = pair(false, false);
    let (from, to) = (&from, &to);
    let all = std::thread::scope(|scope| {
        let threads: Vec<_> = (0..THREADS)
            .map(|thread| {
                scope.spawn(move || {
                    let mut calls = Calls::default();
                    let mut bytes = zeros(8 * 100);
                    for _ in 0..ROUNDS {
                        // Each datagram has one value, so a mix of two would show.
                        let sent: Vec<u8> =
                            (0..800).map(|at| (thread * 8 + at / 100) as u8).collect();
                        assert_eq!(
                            calls.send(from.as_raw_fd(), false, &row(8, 100, MAPPED, port), &sent),
                            8
                        );
                        let (count, filled) =
                            calls.receive(to.as_raw_fd(), &row(8, 100, MAPPED, 0), &mut bytes);
                        assert!(count > 0 || count == -libc::EAGAIN, "{count}");
                        for it in &filled[..usize::try_from(count).unwrap_or(0)] {
                            let datagram = &bytes[it.start as usize..][..it.len as usize];
                            assert!(
                                datagram.len() == 100
                                    && datagram.iter().all(|&byte| byte == datagram[0])
                            );
                        }
                    }
                    calls
                })
            })
            .collect();
        threads
            .into_iter()
            .map(|it| it.join().expect("no panic"))
            .collect::<Vec<_>>()
    });
    for it in all {
        calls.sent.extend(it.sent);
        calls.received.extend(it.received);
    }
}

/// The C as it is, for pointers that no slice has.
mod c {
    use super::Entry;

    unsafe extern "C" {
        pub fn snek_udp_send(
            socket: i32,
            is_v6: bool,
            entries: *const Entry,
            count: usize,
            bytes: *const u8,
            length: usize,
        ) -> i32;
        pub fn snek_udp_receive(
            socket: i32,
            entries: *mut Entry,
            count: usize,
            bytes: *mut u8,
            length: usize,
        ) -> i32;
        /// What `receive` reads the kernel's control messages with. `rattle_native::udp` leaves it out, as only this calls it.
        pub fn snek_udp_read_control(entry: *mut Entry, message: *mut libc::msghdr);
    }
}

/// A control message's level, type and value.
type Control<'a> = (i32, i32, &'a [u8]);

/// What the C reads from control messages. All bytes that no value has are ones, so one
/// that is read past its end shows.
fn parse_control(messages: &[Control], flags: i32) -> Entry {
    let mut control = [u64::MAX; 16];
    let mut used = 0;
    for &(level, kind, value) in messages {
        let len = u32::try_from(value.len()).expect("few");
        // SAFETY: these only add up numbers.
        let (space, cmsg_len) = unsafe { (libc::CMSG_SPACE(len), libc::CMSG_LEN(len)) };
        assert!(used + space as usize <= size_of_val(&control));
        // SAFETY: the header and its value are within the array, and aligned, as each space is a multiple of 8.
        unsafe {
            let header = control.as_mut_ptr().byte_add(used).cast::<libc::cmsghdr>();
            (*header).cmsg_level = level;
            (*header).cmsg_type = kind;
            (*header).cmsg_len = cmsg_len as _;
            libc::CMSG_DATA(header).copy_from_nonoverlapping(value.as_ptr(), value.len());
        }
        used += space as usize;
    }
    // SAFETY: all of its fields may be zero.
    let mut message: libc::msghdr = unsafe { std::mem::zeroed() };
    message.msg_control = control.as_mut_ptr().cast();
    message.msg_controllen = used as _;
    message.msg_flags = flags;
    let mut entry = Entry {
        len: 2400,
        ..Entry::default()
    };
    // SAFETY: both outlive the call, and the control messages are within the array.
    unsafe { c::snek_udp_read_control(&raw mut entry, &raw mut message) };
    entry
}

fn read_control(messages: &[Control]) -> (u32, u16) {
    let entry = parse_control(messages, 0);
    (entry.ecn, entry.segment)
}

/// Each control message counts only if it has its whole value.
#[test]
fn control_messages() {
    fn tos(value: &[u8]) -> Control<'_> {
        (libc::IPPROTO_IP, libc::IP_TOS, value)
    }
    fn class(value: &[u8]) -> Control<'_> {
        (libc::IPPROTO_IPV6, libc::IPV6_TCLASS, value)
    }
    fn gro(value: &[u8]) -> Control<'_> {
        (libc::IPPROTO_UDP, libc::UDP_GRO, value)
    }
    let (two, size) = (2i32.to_ne_bytes(), 1200i32.to_ne_bytes());
    let negative = (-1i32).to_ne_bytes();
    let too_large = (u16::MAX as i32 + 1).to_ne_bytes();

    assert_eq!(read_control(&[]), (0, 0));
    assert_eq!(read_control(&[tos(&[0xfe])]), (2, 0));
    assert_eq!(read_control(&[class(&two)]), (2, 0));
    assert_eq!(read_control(&[gro(&size)]), (0, 1200));
    assert_eq!(parse_control(&[gro(&size)], 0).len, 2400);
    assert_eq!(parse_control(&[gro(&size)], libc::MSG_CTRUNC).len, 0);
    assert_eq!(parse_control(&[gro(&negative)], 0).len, 0);
    assert_eq!(parse_control(&[gro(&too_large)], 0).len, 0);
    for boundary in [0, u16::MAX] {
        let entry = parse_control(&[gro(&i32::from(boundary).to_ne_bytes())], 0);
        assert_eq!((entry.len, entry.segment), (2400, boundary));
    }
    assert_eq!(read_control(&[gro(&size), tos(&[1])]), (1, 1200));
    assert_eq!(read_control(&[class(&two), gro(&size)]), (2, 1200));

    assert_eq!(read_control(&[tos(&[])]), (0, 0));
    for len in 0..4 {
        assert_eq!(read_control(&[class(&two[..len])]), (0, 0), "{len}");
        assert_eq!(parse_control(&[gro(&size[..len])], 0).len, 0, "{len}");
        // The next one still counts.
        let both = [gro(&size[..len]), tos(&[3])];
        assert_eq!(read_control(&both), (3, 0), "{len}");
    }
    // A type means something only at its own level.
    assert_eq!(
        read_control(&[(libc::SOL_SOCKET, libc::UDP_GRO, &size)]),
        (0, 0)
    );
}

#[test]
fn connected_mapped_ipv4_uses_ipv4_ecn() {
    let to = UdpSocket::bind("[::]:0").expect("a port");
    let from = UdpSocket::bind("[::]:0").expect("a port");
    assert_eq!(udp::setup(to.as_raw_fd(), true, false), 0);
    assert_eq!(udp::setup(from.as_raw_fd(), true, false), 0);
    let port = to.local_addr().expect("bound").port();

    let entry = Entry {
        len: 1,
        port: 0,
        ecn: 3,
        ..Entry::default()
    };
    // A missing peer in the second entry still lets the first datagram through.
    let explicit = Entry {
        address: MAPPED,
        port,
        ecn: 1,
        ..entry
    };
    assert_eq!(
        udp::send(from.as_raw_fd(), true, &[explicit, entry], b"x"),
        1
    );
    wait(&to);
    assert_eq!(to.recv(&mut [0]).expect("first datagram"), 1);
    from.connect(SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), port))
        .expect("connect");
    assert_eq!(udp::send(from.as_raw_fd(), true, &[entry], b"x"), 1);
    wait(&to);
    let mut bytes = zeros(8);
    let mut entries = row(1, 8, [0; 16], 0);
    assert_eq!(udp::receive(to.as_raw_fd(), &mut entries, &mut bytes), 1);
    assert_eq!(entries[0].ecn, 3);
}

/// No bytes may be a null pointer in C, and then only an empty datagram fits.
#[test]
fn null_is_no_bytes() {
    use std::ptr::{null, null_mut};
    let (from, to, port) = pair(false, false);
    let (sender, receiver) = (from.as_raw_fd(), to.as_raw_fd());
    let mut entry = row(1, 0, MAPPED, port)[0];
    let long = Entry { len: 1, ..entry };
    // SAFETY: each call gets one entry and no bytes, or nothing at all.
    unsafe {
        assert_eq!(
            c::snek_udp_send(sender, false, &long, 1, null(), 0),
            -libc::EINVAL
        );
        assert_eq!(c::snek_udp_send(sender, false, null(), 0, null(), 0), 0);
        assert_eq!(
            c::snek_udp_receive(receiver, null_mut(), 0, null_mut(), 0),
            0
        );
        assert_eq!(c::snek_udp_send(sender, false, &entry, 1, null(), 0), 1);
        wait(&to);
        assert_eq!(
            c::snek_udp_receive(receiver, &mut entry, 1, null_mut(), 0),
            1
        );
    }
    let sent_from = from.local_addr().expect("it is bound").port();
    assert_eq!((entry.len, entry.port), (0, sent_from));
}

#[test]
fn contracts_hold() {
    let mut calls = Calls::default();
    for (is_v6, coalesces) in [(false, false), (false, true), (true, false), (true, true)] {
        exchange(&mut calls, is_v6, coalesces);
    }
    exchange_mapped(&mut calls);
    bad_lengths(&mut calls);
    full_buffers(&mut calls);
    other_descriptors(&mut calls);
    threads(&mut calls);
    check("native_udp::foreign::setup", &[], &[], &[()]);
    check(
        "native_udp::foreign::send",
        SEND,
        FALSE_OF_SEND,
        &calls.sent,
    );
    check(
        "native_udp::foreign::receive",
        RECEIVE,
        FALSE_OF_RECEIVE,
        &calls.received,
    );
}
