//! What a call between native Rattle and foreign code costs, a QUIC packet sealed or opened, and datagrams in batches, each
//! beside the same work in Rust alone. `rattle/native_bench.sh` runs it, in the sandbox.
//!
//! `RATTLE2_NATIVE_BENCH` is the shared object that has `rattle/native_bench`.

use std::fmt;
use std::io::IoSliceMut;
use std::net::{Ipv4Addr, SocketAddr, UdpSocket};
use std::os::fd::AsRawFd;
use std::path::Path;
use std::sync::LazyLock;

use native_bench::{Bench, Table, load};
use rattle_native::tls::{HeaderKey, Identity, PacketKey, Session};
use rattle_native::udp::{self, Entry};
use swole::bench;

static RATTLE: LazyLock<&'static Table> = LazyLock::new(|| {
    let path = std::env::var_os("RATTLE2_NATIVE_BENCH").expect("the shared object's path");
    load(Path::new(&path))
});

fn rattle() -> &'static Table {
    *RATTLE
}

// ---- Calls that do nothing

const CALLS: u64 = 1000;

fn call(it: extern "C" fn(u64) -> u64) -> u64 {
    (0..CALLS).fold(0, |value, at| it(value ^ at))
}

#[bench(setup = rattle, items = CALLS)]
fn call_rust_to_c(it: &&'static Table) -> u64 {
    call(it.nothing_in_c)
}

#[bench(setup = rattle, items = CALLS)]
fn call_rust_to_rattle(it: &&'static Table) -> u64 {
    call(it.nothing)
}

#[bench(setup = rattle, items = CALLS)]
fn call_rattle_to_c(it: &&'static Table) -> u64 {
    (it.call_c)(CALLS)
}

#[bench(setup = rattle, items = CALLS)]
fn call_rattle_to_rust(it: &&'static Table) -> u64 {
    (it.call_rust)(CALLS)
}

#[bench(setup = rattle, items = CALLS)]
fn call_rattle_to_rattle(it: &&'static Table) -> u64 {
    (it.call_rattle)(CALLS)
}

/// A [`Bench`] of Rattle's.
struct Ours(&'static mut Bench);

impl Ours {
    fn new() -> Ours {
        // SAFETY: it is a new one, which nothing else has or frees.
        Ours(unsafe { &mut *(rattle().new)(true) })
    }
}

// ---- Packets of 1200 bytes, sealed or opened in place

const PACKETS: usize = 64;
const PACKET: usize = 1200;
const NUMBER_AT: usize = 9;
const HEADER: usize = 10;

struct Alone {
    seal: PacketKey,
    hide: HeaderKey,
    open: PacketKey,
    show: HeaderKey,
    packets: Vec<u8>,
}

fn pass(from: &mut Session, keys: &mut u8, to: &mut Session) {
    for _ in 0..4 {
        let change = from.write();
        assert!(from.flight().is_empty() || to.read(*keys, from.flight()));
        if change == 0 {
            return;
        }
        *keys = change;
    }
}

fn alone() -> Alone {
    let identity = Identity::new();
    let mut client = Session::client(&identity, b"client");
    let mut server = Session::server(&identity, b"server");
    let mut keys = [0; 2];
    for _ in 0..3 {
        pass(&mut client, &mut keys[0], &mut server);
        pass(&mut server, &mut keys[1], &mut client);
    }
    assert!(client.is_done() && server.is_done());
    let (mut client, mut server) = (client.take_keys(), server.take_keys());
    Alone {
        seal: client.seal_key(),
        hide: client.hide_key(),
        open: server.open_key(),
        show: server.show_key(),
        packets: vec![7; PACKETS * PACKET],
    }
}

fn seal_alone(it: &mut Alone) {
    for (number, packet) in it.packets.chunks_exact_mut(PACKET).enumerate() {
        packet[0] = 0x40;
        packet[NUMBER_AT] = number as u8;
        assert!(it.seal.seal(0, number as u64, packet, HEADER));
        assert!(it.hide.hide(NUMBER_AT, packet));
    }
}

#[bench(setup = alone, items = PACKETS)]
fn seal_rust(it: &mut Alone) {
    seal_alone(it);
}

#[bench(setup = alone, before = seal_alone, items = PACKETS)]
fn open_rust(it: &mut Alone) {
    for (number, packet) in it.packets.chunks_exact_mut(PACKET).enumerate() {
        assert!(it.show.show(NUMBER_AT, packet));
        let (header, payload) = packet.split_at_mut(HEADER);
        let mut len = 0;
        assert!(it.open.open(0, number as u64, header, payload, &mut len));
    }
}

fn seal_ours(it: &mut Ours) {
    (rattle().seal)(it.0);
}

#[bench(setup = Ours::new, items = PACKETS)]
fn seal_rattle(it: &mut Ours) {
    seal_ours(it);
}

#[bench(setup = Ours::new, before = seal_ours, items = PACKETS)]
fn open_rattle(it: &mut Ours) {
    assert_eq!((rattle().open)(it.0), PACKETS);
}

fn write_ours(it: &mut Ours) {
    assert!((rattle().write)(it.0));
}

/// With `kuic_packet`'s header, and a copy of the payload.
#[bench(setup = Ours::new, items = PACKETS)]
fn write_rattle(it: &mut Ours) {
    write_ours(it);
}

#[bench(setup = Ours::new, before = write_ours, items = PACKETS)]
fn read_rattle(it: &mut Ours) {
    assert_eq!((rattle().read)(it.0), PACKETS);
}

// ---- Datagrams of 1200 bytes over the loopback interface

/// So many runs of so many datagrams.
#[derive(Clone, Copy)]
struct Batch {
    runs: usize,
    run: usize,
}

impl fmt::Display for Batch {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(to, "{}x{}", self.runs, self.run)
    }
}

impl Batch {
    fn datagrams(self) -> usize {
        self.runs * self.run
    }

    fn bytes(self) -> usize {
        self.datagrams() * PACKET
    }

    /// The runs, to this port of 127.0.0.1.
    fn entries(self, port: u16) -> Vec<Entry> {
        let len = u32::try_from(self.run * PACKET).expect("a run");
        let segment = if self.run == 1 { 0 } else { PACKET as u16 };
        (0..self.runs as u32)
            .map(|at| Entry {
                address: Ipv4Addr::LOCALHOST.to_ipv6_mapped().octets(),
                start: at * len,
                len,
                segment,
                port,
                ecn: 2,
            })
            .collect()
    }
}

const fn batch(runs: usize, run: usize) -> Batch {
    Batch { runs, run }
}

/// One call for each of the first three. A run has at most 64 KiB, so 64 datagrams take two.
const BATCHES: [Batch; 5] = [
    batch(1, 1),
    batch(8, 1),
    batch(64, 1),
    batch(1, 8),
    batch(2, 32),
];
const SINGLE: [Batch; 3] = [batch(1, 1), batch(8, 1), batch(64, 1)];
/// How much one entry has room for.
const ROOM: usize = 65535;

fn bind() -> UdpSocket {
    let socket = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).expect("a socket");
    assert_eq!(udp::setup(socket.as_raw_fd(), false, true), 0);
    socket.set_nonblocking(true).expect("a socket");
    socket
}

fn port(of: &UdpSocket) -> u16 {
    of.local_addr().expect("an address").port()
}

fn send(from: &UdpSocket, entries: &[Entry], bytes: &[u8]) {
    let sent = udp::send(from.as_raw_fd(), false, entries, bytes);
    assert_eq!(usize::try_from(sent), Ok(entries.len()));
}

/// Two sockets, of which one does what is measured.
struct Rust {
    batch: Batch,
    socket: UdpSocket,
    peer: UdpSocket,
    quinn: quinn_udp::UdpSocketState,
    /// What to send.
    entries: Vec<Entry>,
    bytes: Vec<u8>,
    /// Where to receive.
    places: Vec<Entry>,
    room: Vec<u8>,
}

impl Rust {
    fn new(batch: Batch, from_peer: bool) -> Rust {
        let (socket, peer) = (bind(), bind());
        Rust {
            batch,
            quinn: quinn_udp::UdpSocketState::new((&socket).into()).expect("a socket"),
            entries: batch.entries(port(if from_peer { &socket } else { &peer })),
            bytes: vec![7; batch.bytes()],
            places: vec![Entry::default(); batch.runs],
            room: vec![0; batch.runs * ROOM],
            socket,
            peer,
        }
    }

    fn sender(batch: Batch) -> Rust {
        Rust::new(batch, false)
    }

    fn receiver(batch: Batch) -> Rust {
        Rust::new(batch, true)
    }

    /// Takes what the last call sent.
    fn drain(&mut self) {
        while self.peer.recv(&mut self.room).is_ok() {}
    }

    fn fill(&mut self) {
        send(&self.peer, &self.entries, &self.bytes);
    }
}

#[bench(args = BATCHES, setup = Rust::sender, before = Rust::drain, items = Batch::datagrams)]
fn send_rust_with_c(it: &mut Rust) {
    send(&it.socket, &it.entries, &it.bytes);
}

// ring.c, which can stand in for udp.c.
unsafe extern "C" {
    fn rattle2_ring_send(
        socket: i32,
        is_v6: bool,
        entries: *const Entry,
        count: usize,
        bytes: *const u8,
        length: usize,
    ) -> i32;
    fn rattle2_ring_receive(
        socket: i32,
        entries: *mut Entry,
        count: usize,
        bytes: *mut u8,
        length: usize,
    ) -> i32;
}

#[bench(args = BATCHES, setup = Rust::sender, before = Rust::drain, items = Batch::datagrams)]
fn send_rust_with_ring(it: &mut Rust) {
    let (entries, bytes) = (&it.entries, &it.bytes);
    // SAFETY: both are slices with their lengths, which the C only reads, stays within, and forgets once it returns.
    let sent = unsafe {
        rattle2_ring_send(
            it.socket.as_raw_fd(),
            false,
            entries.as_ptr(),
            entries.len(),
            bytes.as_ptr(),
            bytes.len(),
        )
    };
    assert_eq!(usize::try_from(sent), Ok(entries.len()));
}

/// `quinn-udp` sends each run with a call of its own.
#[bench(args = BATCHES, setup = Rust::sender, before = Rust::drain, items = Batch::datagrams)]
fn send_rust_quinn(it: &mut Rust) {
    let destination = SocketAddr::from((Ipv4Addr::LOCALHOST, it.entries[0].port));
    for contents in it.bytes.chunks_exact(it.batch.run * PACKET) {
        let run = quinn_udp::Transmit {
            destination,
            ecn: Some(quinn_udp::EcnCodepoint::Ect0),
            contents,
            segment_size: (it.batch.run > 1).then_some(PACKET),
            src_ip: None,
        };
        it.quinn
            .try_send((&it.socket).into(), &run)
            .expect("it is sent");
    }
}

#[bench(args = SINGLE, setup = Rust::sender, before = Rust::drain, items = Batch::datagrams)]
fn send_rust_std(it: &mut Rust) {
    for datagram in it.bytes.chunks_exact(PACKET) {
        let sent = it
            .socket
            .send_to(datagram, (Ipv4Addr::LOCALHOST, it.entries[0].port));
        assert_eq!(sent.expect("it is sent"), PACKET);
    }
}

#[bench(args = BATCHES, setup = Rust::receiver, before = Rust::fill, items = Batch::datagrams)]
fn receive_rust_with_c(it: &mut Rust) {
    receive(it, |socket, places, room| {
        udp::receive(socket, places, room)
    });
}

#[bench(args = BATCHES, setup = Rust::receiver, before = Rust::fill, items = Batch::datagrams)]
fn receive_rust_with_ring(it: &mut Rust) {
    receive(it, |socket, places, room| {
        // SAFETY: both are slices with their lengths, which the C stays within, and forgets once it returns.
        unsafe {
            rattle2_ring_receive(
                socket,
                places.as_mut_ptr(),
                places.len(),
                room.as_mut_ptr(),
                room.len(),
            )
        }
    });
}

fn receive(it: &mut Rust, with: impl FnOnce(i32, &mut [Entry], &mut [u8]) -> i32) {
    for (at, place) in it.places.iter_mut().enumerate() {
        *place = Entry {
            start: (at * ROOM) as u32,
            len: ROOM as u32,
            ..Entry::default()
        };
    }
    let count = with(it.socket.as_raw_fd(), &mut it.places, &mut it.room);
    let count = usize::try_from(count).expect("it is received");
    let total: usize = it.places[..count].iter().map(|it| it.len as usize).sum();
    assert_eq!(total, it.batch.bytes());
}

#[bench(args = BATCHES, setup = Rust::receiver, before = Rust::fill, items = Batch::datagrams)]
fn receive_rust_quinn(it: &mut Rust) {
    let mut total = 0;
    while total < it.batch.bytes() {
        let mut rooms = it.room.chunks_exact_mut(ROOM);
        let mut places = [const { None }; quinn_udp::BATCH_SIZE];
        let mut used = 0;
        for (place, room) in places.iter_mut().zip(&mut rooms) {
            *place = Some(IoSliceMut::new(room));
            used += 1;
        }
        let mut places = places.map(|it| it.unwrap_or_else(|| IoSliceMut::new(&mut [])));
        let mut metas = [quinn_udp::RecvMeta::default(); quinn_udp::BATCH_SIZE];
        let count = it
            .quinn
            .recv((&it.socket).into(), &mut places[..used], &mut metas[..used]);
        total += metas[..count.expect("it is received")]
            .iter()
            .map(|it| it.len)
            .sum::<usize>();
    }
    assert_eq!(total, it.batch.bytes());
}

#[bench(args = SINGLE, setup = Rust::receiver, before = Rust::fill, items = Batch::datagrams)]
fn receive_rust_std(it: &mut Rust) {
    for room in it.room.chunks_exact_mut(ROOM) {
        let (len, _) = it.socket.recv_from(room).expect("it is received");
        assert_eq!(len, PACKET);
    }
}

/// Rattle's socket, and one of Rust's for the other half.
struct Rattle {
    ours: Ours,
    batch: Batch,
    peer: UdpSocket,
    entries: Vec<Entry>,
    bytes: Vec<u8>,
    room: Vec<u8>,
}

impl Rattle {
    fn new(batch: Batch) -> Rattle {
        let ours = Ours::new();
        Rattle {
            batch,
            peer: bind(),
            entries: batch.entries((rattle().port)(ours.0)),
            bytes: vec![7; batch.bytes()],
            room: vec![0; ROOM],
            ours,
        }
    }

    fn sender(batch: Batch) -> Rattle {
        let it = Rattle::new(batch);
        (rattle().aim)(
            it.ours.0,
            port(&it.peer),
            batch.runs as u32,
            batch.run as u32,
        );
        it
    }

    fn receiver(batch: Batch) -> Rattle {
        let it = Rattle::new(batch);
        (rattle().make_room)(it.ours.0, batch.runs as u32, ROOM as u32);
        it
    }

    fn drain(&mut self) {
        while self.peer.recv(&mut self.room).is_ok() {}
    }

    fn fill(&mut self) {
        send(&self.peer, &self.entries, &self.bytes);
    }
}

#[bench(args = BATCHES, setup = Rattle::sender, before = Rattle::drain, items = Batch::datagrams)]
fn send_rattle(it: &mut Rattle) {
    assert_eq!((rattle().send)(it.ours.0), it.batch.runs);
}

#[bench(args = BATCHES, setup = Rattle::receiver, before = Rattle::fill, items = Batch::datagrams)]
fn receive_rattle(it: &mut Rattle) {
    let total = (rattle().receive)(it.ours.0, ROOM as u32);
    assert_eq!(total, it.batch.bytes());
}

fn main() {
    swole::main();
}
