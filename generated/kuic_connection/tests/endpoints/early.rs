//! One early-data flight, against both rustls and a deterministic ticket
//! provider. The latter can run under Miri, where rind is unavailable.

use kuic_connection::{Connection, Fail, Lost, Wake};
use stand_ins::provider::{self, HeaderKey, Level, PacketKey, Packets, RetryCheck, Session};

use crate::net::{
    CLIENT, CLIENT_AT, Datagram, End, LATENCY, SERVER, SERVER_AT, START, Setup, place, start,
};
use crate::toy;

pub fn setup() -> Setup {
    let mut setup = Setup::new();
    setup.config.limits.max_streams = Some(1);
    setup.config.limits.stream_receive_window = Some(12);
    setup.config.datagram_receive_buffer = Some(64);
    setup
}

pub fn flight(pair: &mut [End; 2], reject: bool) -> u64 {
    let mut now = START;
    // Separate the Initial from early application packets to reorder them.
    // A large ClientHello may be split across paced Initials. Drain
    // those through the pacing deadline before queuing the STREAM.
    let hello = pair[0].alone(&mut now, START + 2 * LATENCY);
    assert!(!hello.is_empty());
    assert!(matches!(pair[0].conn.is_connected(), Ok(false)));
    let Ok(Some(id)) = pair[0].conn.open(true, None, 0) else {
        panic!("missing remembered grant")
    };
    assert!(matches!(
        pair[0].conn.write(id, b"early stream"),
        Ok(Some(12))
    ));
    assert!(matches!(pair[0].conn.write(id, b"overflow"), Ok(None)));
    assert!(matches!(pair[0].conn.open(true, None, 0), Ok(None)));
    assert!(pair[0].conn.finish(id).is_ok());
    let most = pair[0]
        .conn
        .max_datagram_size()
        .expect("saved DATAGRAM limit");
    assert_eq!(most, 62);
    assert!(matches!(
        pair[0].conn.send_datagram(vec![1; most + 1], None, 0),
        Err(Fail::TooLarge)
    ));
    // The receive queue charges another 32 bytes for each entry.
    let payload = vec![2; 32];
    assert!(pair[0].conn.send_datagram(payload.clone(), None, 0).is_ok());
    let early = pair[0].send(now);
    assert_eq!(early.len(), 1);
    let packet = &early[0];
    assert_eq!(packet.bytes[0] & 0xb0, 0x90);
    let mut corrupt = packet.clone();
    *corrupt.bytes.last_mut().unwrap() ^= 1;
    now += LATENCY;
    pair[1].receive(now, &corrupt);
    pair[1].receive(now, packet);
    assert!(pair[1].reads.is_empty());
    for datagram in &hello {
        pair[1].receive(now, datagram);
    }
    assert!(matches!(pair[1].conn.is_connected(), Ok(false)));
    assert_eq!(pair[1].reads.len(), usize::from(!reject));
    let datagram = pair[1].conn.receive_datagram().expect("connection alive");
    assert_eq!(datagram, (!reject).then_some(payload));
    pair[1].receive(now, packet);
    assert_eq!(pair[1].reads.len(), usize::from(!reject));
    assert!(matches!(pair[1].conn.receive_datagram(), Ok(None)));
    // A rejection must retransmit with the first 1-RTT flight,
    // without waiting for the lost-packet timer.
    for side in [1, 0] {
        let until = now + 2 * LATENCY;
        let flight = pair[side].alone(&mut now, until);
        assert!(!flight.is_empty());
        now += LATENCY;
        for datagram in &flight {
            pair[1 - side].receive(now, datagram);
        }
    }
    assert_eq!(pair[1].reads.len(), 1);
    assert_eq!(pair[1].reads[0].1, b"early stream");
    assert!(pair[1].reads[0].2);
    assert!(matches!(pair[1].conn.receive_datagram(), Ok(None)));
    now
}

// Test keys leave the header readable. Distinct tags catch use of the
// wrong encryption level or packet number, and damage to the final byte.
struct TestKey(u8);

impl HeaderKey for TestKey {
    fn sample_len(&self) -> u8 {
        16
    }
    fn mask(&self, _: usize, _: &mut [u8], _: bool) {}
}

impl PacketKey for TestKey {
    fn tag_len(&self) -> u8 {
        16
    }

    fn seal(&self, _: u32, number: u64, packet: &mut [u8], _: usize) {
        let (_, tag) = packet.split_last_chunk_mut::<16>().unwrap();
        tag.fill(self.0 ^ number as u8);
    }

    fn open(&self, _: u32, number: u64, packet: &mut [u8], header_len: usize) -> Option<usize> {
        let (body, tag) = packet.get(header_len..)?.split_last_chunk::<16>()?;
        (*tag == [self.0 ^ number as u8; 16]).then_some(body.len())
    }
}

fn level(id: u8) -> Level {
    Level {
        hide: Box::new(TestKey(id)),
        show: Box::new(TestKey(id)),
        packets: Packets {
            seals: u64::MAX,
            failures: u64::MAX,
            seal: Box::new(TestKey(id)),
            open: Box::new(TestKey(id)),
        },
    }
}

/// Each flight is a single byte. The transport parameters come from
/// the test endpoint. No TLS or ticket cryptography runs here.
struct Ticket {
    server: bool,
    reject: bool,
    peer: Vec<u8>,
    saved: Vec<u8>,
    read: u8,
    sent: u8,
    taken: bool,
}

impl Session for Ticket {
    fn initial_keys(&mut self, _: &[u8], _: bool) -> Level {
        level(1)
    }

    fn zero_rtt_keys(&mut self) -> Option<Level> {
        assert!(!self.taken);
        assert!(!self.server || self.early_data_accepted() == Some(true));
        self.taken = true;
        Some(level(2))
    }

    fn early_data_accepted(&self) -> Option<bool> {
        (self.read >= if self.server { 1 } else { 2 }).then_some(!self.reject)
    }

    fn next_keys(&mut self) -> Packets {
        level(5).packets
    }

    fn read(&mut self, space: u8, bytes: &[u8]) -> Result<bool, (u64, String)> {
        assert_eq!(space, self.read);
        assert_eq!(bytes, &[space]);
        self.read += 1;
        Ok(self.read == 1)
    }

    fn write(&mut self, out: &mut Vec<u8>) -> Option<Level> {
        let keys = match (self.server, self.sent, self.read) {
            (false, 0, 0) => {
                out.push(0);
                None
            }
            (false, 1, 1) => Some(level(3)),
            (false, 2, 2) => {
                out.push(1);
                Some(level(4))
            }
            (true, 0, 1) => {
                out.push(0);
                Some(level(3))
            }
            (true, 1, 1) => {
                out.push(1);
                Some(level(4))
            }
            _ => return None,
        };
        self.sent += 1;
        keys
    }

    fn is_handshaking(&self) -> bool {
        self.read < 2
    }

    fn params(&self) -> Option<Vec<u8>> {
        Some(if self.read == 0 {
            self.saved.clone()
        } else {
            self.peer.clone()
        })
    }

    fn retry_check(&self) -> RetryCheck {
        |_, _| false
    }

    // No key here ever encrypts, so no nonce comes twice.
    fn multipath(&self) -> bool {
        true
    }
}

fn ends(reject: bool, fresh: &Setup) -> [End; 2] {
    ends_of(reject, &setup(), fresh)
}

/// The client has a ticket of a server that was set up like it is.
fn ends_of(reject: bool, old: &Setup, fresh: &Setup) -> [End; 2] {
    let (_, saved) = start(START, true, old);
    [false, true].map(|server| {
        let (from, _) = start(START, server, if server { fresh } else { old });
        let (_, peer) = start(START, !server, if server { old } else { fresh });
        let session = provider::add_session(Box::new(Ticket {
            server,
            reject,
            peer,
            saved: saved.clone(),
            read: 0,
            sent: 0,
            taken: false,
        }));
        let random = provider::add_random(|high| high / 2);
        let tokens = provider::add_tokens(|_, _| None);
        let it = Connection::new(
            from,
            if server { &fresh.config } else { &old.config },
            session,
            random,
            tokens,
        );
        End::new(it.unwrap_or_else(|_| panic!("valid settings")), server)
    })
}

// Four unopened packets fill Kept. An extra packet only gets through
// when sent again after keys are installed. A bad tag consumes no number.
fn full_queue() {
    let [mut client, mut server] = ends(false, &setup());
    let mut now = START;
    let hello = client.alone(&mut now, START + 2 * LATENCY);
    client.say(b"saved".to_vec());
    let packets = client.send(now);
    let mut bad = packets[0].clone();
    *bad.bytes.last_mut().unwrap() ^= 1;
    for _ in 0..4 {
        server.receive(now, &bad);
    }
    server.receive(now, &packets[0]);
    for packet in hello {
        server.receive(now, &packet);
    }
    assert!(server.reads.is_empty());
    server.receive(now, &packets[0]);
    assert_eq!(server.reads[0].1, b"saved");
}

// Deliver one flight per direction. The second exchange carries the
// client's Finished and the server's HANDSHAKE_DONE.
fn exchange([from, to]: &mut [End; 2], now: &mut u64) {
    exchange_with(from, to, now);
}

fn exchange_with(from: &mut End, to: &mut End, now: &mut u64) {
    let until = *now + 2 * LATENCY;
    for packet in from.alone(now, until) {
        to.receive(*now, &packet);
    }
    let until = *now + 2 * LATENCY;
    for packet in to.alone(now, until) {
        from.receive(*now, &packet);
    }
}

fn reduced_limits() {
    for datagram in [true, false] {
        let mut fresh = setup();
        if datagram {
            fresh.config.datagram_receive_buffer = None;
        } else {
            fresh.config.limits.stream_receive_window = Some(11);
        }
        // Accepting a ticket cannot reduce even an unused grant.
        let mut pair = ends(false, &fresh);
        let mut now = START;
        exchange(&mut pair, &mut now);
        assert!(matches!(pair[0].lost(), Some(Lost::Fault(code, _, _)) if code.get() == 0x0a));

        // After rejection the fresh grants apply, including to a stream
        // that already exists. The first byte still has to arrive.
        let mut pair = ends(true, &fresh);
        let Ok(Some(id)) = pair[0].conn.open(true, None, 0) else {
            panic!("ticket stream")
        };
        assert!(matches!(pair[0].conn.write(id, b"a"), Ok(Some(1))));
        let mut now = START;
        exchange(&mut pair, &mut now);
        assert_eq!(pair[0].conn.max_datagram_size(), (!datagram).then_some(62));
        let available = if datagram { 11 } else { 10 };
        assert!(matches!(pair[0].conn.write(id, &[1; 12]), Ok(Some(n)) if n == available));
        exchange(&mut pair, &mut now);
        assert!(pair.iter().all(|end| end.conn.is_confirmed()));
        assert_eq!(
            pair[1].reads[0].1,
            [vec![b'a'], vec![1; available]].concat()
        );
    }

    let mut fresh = setup();
    fresh.config.limits.stream_receive_window = Some(11);
    let mut pair = ends(true, &fresh);
    pair[0].say(vec![1; 12]);
    let mut now = START;
    exchange(&mut pair, &mut now);
    assert!(matches!(pair[0].lost(), Some(Lost::Fault(code, _, _)) if code.get() == 1));
    assert!(pair[1].reads.is_empty());

    let mut fresh = setup();
    fresh.max_udp_payload = 1200;
    let mut pair = ends(false, &fresh);
    let mut now = START;
    exchange(&mut pair, &mut now);
    exchange(&mut pair, &mut now);
    assert!(pair.iter().all(|end| end.conn.is_confirmed()));
    assert!(pair[0].lost().is_none());
}

/// The packets with a long header that a datagram starts with.
fn handshake_of(bytes: &[u8]) -> &[u8] {
    let mut rest = bytes;
    while rest.first().is_some_and(|first| first & 0x80 != 0) {
        let is_initial = rest[0] >> 4 & 3 == 0;
        rest = &rest[5..];
        for _ in 0..2 {
            rest = &rest[1 + usize::from(rest[0])..];
        }
        if is_initial {
            let token = toy::take(&mut rest) as usize;
            rest = &rest[token..];
        }
        let len = toy::take(&mut rest) as usize;
        rest = &rest[len..];
    }
    &bytes[..bytes.len() - rest.len()]
}

/// A server whose handshake is over, so that it negotiated all that it will, but that got no 1-RTT packet, and still reads 0-RTT.
fn server_after(setup: &Setup) -> (End, u64) {
    let [mut client, mut server] = ends_of(false, setup, setup);
    let mut now = START;
    exchange_with(&mut client, &mut server, &mut now);
    let until = now + 2 * LATENCY;
    for mut packet in client.alone(&mut now, until) {
        let len = handshake_of(&packet.bytes).len();
        packet.bytes.truncate(len);
        if len != 0 {
            server.receive(now, &packet);
        }
    }
    assert!(server.conn.is_confirmed());
    (server, now)
}

/// A client's packet with these frames, in 0-RTT or in 1-RTT.
fn application(
    is_early: bool,
    number: u8,
    payload: &[u8],
    from: kuic_connection::Address,
) -> Datagram {
    // Enough for the header's key to look at.
    let mut payload = payload.to_vec();
    payload.resize(payload.len().max(4), 0);
    let mut bytes = vec![if is_early { 0xd1 } else { 0x41 }];
    if is_early {
        bytes.extend([0, 0, 0, 1]);
        for id in [SERVER, CLIENT] {
            bytes.push(id.len() as u8);
            bytes.extend(id);
        }
        bytes.extend(toy::varint(2 + payload.len() as u64 + 16));
    } else {
        bytes.extend(SERVER);
    }
    bytes.extend([0, number]);
    bytes.extend(payload);
    bytes.extend([if is_early { 2 } else { 4 } ^ number; 16]);
    Datagram {
        from,
        to: SERVER_AT,
        mark: None,
        bytes,
    }
}

const NOT_EARLY: [(&str, &[u8]); 17] = [
    ("ACK", &[0x02, 0, 0, 0, 0]),
    ("CRYPTO", &[0x06, 0, 1, 0]),
    ("NEW_TOKEN", &[0x07, 1, 9]),
    ("PATH_RESPONSE", &[0x1b, 1, 2, 3, 4, 5, 6, 7, 8]),
    ("HANDSHAKE_DONE", &[0x1e]),
    ("IMMEDIATE_ACK", &[0x1f]),
    ("ACK_FREQUENCY", &[0x40, 0xaf, 0, 1, 25, 1]),
    (
        "OBSERVED_ADDRESS",
        &[0x80, 0x9f, 0x81, 0xa6, 0, 10, 0, 0, 2, 15, 160],
    ),
    // Those of RFC 10069, which the server could read by now.
    ("PATH_ACK", &[0x3e, 0, 0, 0, 0, 0]),
    ("PATH_ABANDON", &[0x7e, 0x75, 1, 0]),
    ("PATH_STATUS_BACKUP", &[0x7e, 0x76, 0, 1]),
    ("PATH_STATUS_AVAILABLE", &[0x7e, 0x77, 0, 1]),
    (
        "PATH_NEW_CONNECTION_ID",
        &[
            0x7e, 0x78, 1, 0, 0, 4, 1, 2, 3, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        ],
    ),
    ("PATH_RETIRE_CONNECTION_ID", &[0x7e, 0x79, 1, 0]),
    ("MAX_PATH_ID", &[0x7e, 0x7a, 3]),
    ("PATHS_BLOCKED", &[0x7e, 0x7b, 1]),
    ("PATH_CIDS_BLOCKED", &[0x7e, 0x7c, 1, 0]),
];

/// 0-RTT that comes late has the frames of RFC 9000's table 3 and no others, also once more were negotiated.
fn late_frames() {
    let mut setup = setup();
    setup.config.max_paths = Some(2);
    for (name, frame) in NOT_EARLY {
        let (mut server, now) = server_after(&setup);
        server.receive(now, &application(true, 100, frame, CLIENT_AT));
        let Some(Lost::Fault(code, _, reason)) = server.lost() else {
            panic!("{name} was read");
        };
        assert_eq!(
            (code.get(), &reason[..]),
            (0x0a, "illegal frame in 0-RTT"),
            "{name}"
        );
    }
    let allowed: [&[u8]; 4] = [
        &[0x01],
        &[0x10, 1],
        &[
            0x18, 1, 0, 4, 1, 2, 3, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1,
        ],
        &[0x1a, 1, 2, 3, 4, 5, 6, 7, 8],
    ];
    for frame in allowed {
        let (mut server, now) = server_after(&setup);
        server.receive(now, &application(true, 100, frame, CLIENT_AT));
        assert!(server.lost().is_none(), "{frame:x?}");
    }
    // The closes of the application and of the connection.
    let (mut server, now) = server_after(&setup);
    server.receive(now, &application(true, 100, &[0x1d, 7, 0], CLIENT_AT));
    assert!(matches!(server.lost(), Some(Lost::PeerClosed(code, _)) if code.get() == 7));
    let (mut server, now) = server_after(&setup);
    server.receive(now, &application(true, 100, &[0x1c, 7, 0, 0], CLIENT_AT));
    assert!(matches!(server.lost(), Some(Lost::PeerFault(code, ..)) if code.get() == 7));
}

/// 0-RTT may be delayed or replayed, so the newest packet moves the path only if it's 1-RTT.
fn late_moves() {
    let elsewhere = place(9);
    for is_early in [true, false] {
        let (mut server, mut now) = server_after(&setup());
        server.receive(now, &application(is_early, 100, &[0x01], elsewhere));
        assert!(server.lost().is_none());
        let until = now + 4 * LATENCY;
        let sent = server.alone(&mut now, until);
        assert!(sent.iter().any(|it| it.to == CLIENT_AT));
        assert_eq!(sent.iter().any(|it| it.to == elsewhere), !is_early);
    }
}

// New grants must wake a blocked writer without waiting for MAX_STREAM_DATA.
fn raised_limits(reject: bool) {
    let mut fresh = setup();
    fresh.config.limits.stream_receive_window = Some(128);
    let mut pair = ends(reject, &fresh);
    let Ok(Some(id)) = pair[0].conn.open(true, None, 0) else {
        panic!("ticket stream")
    };
    assert!(matches!(pair[0].conn.write(id, &[1; 12]), Ok(Some(12))));
    assert!(matches!(pair[0].conn.write(id, b"x"), Ok(None)));
    let mut now = START;
    exchange(&mut pair, &mut now);
    assert!(
        pair[0]
            .wakes
            .iter()
            .any(|w| matches!(w, Wake::Write(key) if *key == id.get()))
    );
    assert!(matches!(pair[0].conn.write(id, &[1; 128]), Ok(Some(116))));
}

// The non-Miri TLS test calls this too, so the provider table is checked
// for leaks only when no other test has an entry.
#[cfg_attr(any(miri, not(target_pointer_width = "64")), test)]
pub fn tickets() {
    full_queue();
    reduced_limits();
    late_frames();
    late_moves();
    for reject in [false, true] {
        raised_limits(reject);
        flight(&mut ends(reject, &setup()), reject);
    }
    assert_eq!(provider::entries(), 0);
}
