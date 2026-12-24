//! What moq tests of `kuic::connection::mux` itself, in `mux/tests.rs`, asked of the translation. Left out are tests of its
//! internals, and of buffers that it shares.

use qmux::{Cause, Config, End, Endpoint, Fail, Limits, VarInt, Version, Wake};

const MS: u64 = 1_000_000;
const SECOND: u64 = 1000 * MS;
const ALL: [Version; 3] = [Version::QMux00, Version::QMux01, Version::QMux02];

const PROTOCOL_VIOLATION: u64 = 0xa;
const FRAME_ENCODING_ERROR: u64 = 0x7;
const TRANSPORT_PARAMETER_ERROR: u64 = 0x8;

/// Two connections joined by an in-memory transport, on a clock the test advances
struct Pair {
    client: Endpoint,
    server: Endpoint,
    now: u64,
}

impl Pair {
    fn new(config: Config) -> Pair {
        Pair::with(config, config)
    }

    fn with(client: Config, server: Config) -> Pair {
        Pair::between((client, None), (server, None))
    }

    fn between(
        client: (Config, Option<Vec<String>>),
        server: (Config, Option<Vec<String>>),
    ) -> Pair {
        let mut pair = Pair {
            client: endpoint(client.0, false, client.1),
            server: endpoint(server.0, true, server.1),
            now: 0,
        };
        pair.drive();
        pair
    }

    /// Exchange records until neither side has anything to write
    fn drive(&mut self) {
        loop {
            let mut idle = true;
            while let Some(record) = take(&mut self.client, self.now) {
                self.server.handle_record(&record, self.now);
                idle = false;
            }
            while let Some(record) = take(&mut self.server, self.now) {
                self.client.handle_record(&record, self.now);
                idle = false;
            }
            if idle {
                return;
            }
        }
    }

    fn advance(&mut self, by: u64) {
        self.now += by;
        self.client.handle_timeout(self.now);
        self.server.handle_timeout(self.now);
    }
}

fn config(version: Version) -> Config {
    Config {
        version,
        is_server: false,
        max_streams: number(100),
        receive_window: number(1 << 20),
        stream_receive_window: number(256 << 10),
        send_window: 8 << 20,
        ping_interval: None,
        send_fairness: true,
        idle_timeout: Some(30 * SECOND),
        max_record_size: number(16382),
        max_datagram_frame_size: Some(number(16382)),
        datagram_receive_buffer: 1 << 20,
        datagram_send_buffer: 1 << 20,
        handshake_timeout: Some(10 * SECOND),
        rtt_interval: Some(SECOND),
        jitter: 0,
    }
}

fn endpoint(config: Config, is_server: bool, protocols: Option<Vec<String>>) -> Endpoint {
    Endpoint::new(
        Config {
            is_server,
            ..config
        },
        protocols,
        0,
    )
    .expect("its limits are valid")
}

fn number(number: u64) -> VarInt {
    VarInt::new(number).expect("below 2^62")
}

/// The next record, which the transport takes at once
fn take(it: &mut Endpoint, now: u64) -> Option<Vec<u8>> {
    let record = it.transmit(now)?;
    it.transmitted();
    Some(record)
}

/// Lets all that it sends vanish
fn lose(it: &mut Endpoint, now: u64) {
    while take(it, now).is_some() {}
}

fn wakes(it: &mut Endpoint) -> Vec<Wake> {
    std::iter::from_fn(|| it.next_wake()).collect()
}

fn open(it: &mut Endpoint, uni: bool) -> VarInt {
    match it.open(uni, None, 0) {
        Ok(Some(id)) => id,
        _ => panic!("no stream"),
    }
}

fn accept(it: &mut Endpoint, uni: bool) -> Option<VarInt> {
    it.accept(uni)
        .unwrap_or_else(|_| panic!("the connection ended"))
}

fn write(it: &mut Endpoint, id: VarInt, bytes: &[u8]) -> usize {
    match it.write(id, bytes) {
        Ok(Some(count)) => count,
        _ => panic!("nothing was written"),
    }
}

/// Read every byte currently available on `id`
fn read_all(it: &mut Endpoint, id: VarInt) -> (Vec<u8>, bool) {
    match it.lease(id, 1) {
        Ok(None) => (Vec::new(), false),
        Ok(Some(lease)) => {
            let bytes = it.leased(id).to_vec();
            assert_eq!(bytes.len(), lease.len);
            it.give_back(id, lease.len, None);
            (bytes, lease.fin)
        }
        Err(_) => panic!("the stream is lost"),
    }
}

/// The code of the error that ended it, and the type of the frame that did it
fn error(it: &Endpoint) -> (u64, Option<u64>) {
    match it.cause() {
        Some(Cause::Transport { code, frame, .. }) => (code.get(), frame.map(VarInt::get)),
        _ => panic!("expected a transport error"),
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|it| format!("{it:02x}")).collect()
}

fn var(out: &mut Vec<u8>, number: u64) {
    match number {
        0..0x40 => out.push(number as u8),
        0x40..0x4000 => out.extend((number as u16 | 0x4000).to_be_bytes()),
        0x4000..0x4000_0000 => out.extend((number as u32 | 0x8000_0000).to_be_bytes()),
        _ => out.extend((number | 0xc000_0000_0000_0000).to_be_bytes()),
    }
}

fn read_var(bytes: &mut &[u8]) -> u64 {
    let len = 1 << (bytes[0] >> 6);
    let (number, rest) = bytes.split_at(len);
    *bytes = rest;
    let first = u64::from(number[0] & 0x3f);
    number[1..]
        .iter()
        .fold(first, |all, it| all << 8 | u64::from(*it))
}

/// A frame that the client sends after its parameters
#[derive(Debug, PartialEq)]
enum Frame {
    Stream {
        id: u64,
        len: usize,
    },
    /// With its Reliable Size, if it has one
    Reset {
        end: u64,
        reliable: Option<u64>,
    },
    Ping,
    Other,
}

/// The frames of a record that has no parameters
fn frames(mut bytes: &[u8]) -> Vec<Frame> {
    let bytes = &mut bytes;
    let mut found = Vec::new();
    while !bytes.is_empty() {
        found.push(match read_var(bytes) {
            ty @ 0x08..=0x0f => {
                let id = read_var(bytes);
                if ty & 4 != 0 {
                    // The offset.
                    read_var(bytes);
                }
                let len = if ty & 2 != 0 {
                    read_var(bytes) as usize
                } else {
                    bytes.len()
                };
                *bytes = &bytes[len..];
                Frame::Stream { id, len }
            }
            ty @ (0x04 | 0x24) => {
                let [_, _, end] = [(); 3].map(|()| read_var(bytes));
                let reliable = (ty == 0x24).then(|| read_var(bytes));
                Frame::Reset { end, reliable }
            }
            PING => {
                read_var(bytes);
                Frame::Ping
            }
            // MAX_DATA, MAX_STREAMS, and an answer to a ping
            0x10 | 0x12 | 0x13 | PONG => {
                read_var(bytes);
                Frame::Other
            }
            // MAX_STREAM_DATA and STOP_SENDING
            0x11 | 0x05 => {
                read_var(bytes);
                read_var(bytes);
                Frame::Other
            }
            ty => panic!("a frame of type {ty:#x}"),
        });
    }
    found
}

const PING: u64 = 0x348c67529ef8c7bd;
const PONG: u64 = 0x348c67529ef8c7be;

/// How many pings it sends now, to a peer that gets them if there is one
fn pings(from: &mut Endpoint, mut to: Option<&mut Endpoint>, now: u64) -> usize {
    let mut count = 0;
    while let Some(record) = take(from, now) {
        count += frames(&record)
            .iter()
            .filter(|it| **it == Frame::Ping)
            .count();
        if let Some(to) = &mut to {
            to.handle_record(&record, now);
        }
    }
    count
}

/// Moves on, and counts the pings of the server
fn tick(pair: &mut Pair, by: u64) -> usize {
    pair.advance(by);
    let count = pings(&mut pair.server, Some(&mut pair.client), pair.now);
    pair.drive();
    count
}

fn probe_every(it: &mut Endpoint, interval: u64) {
    assert!(it.set_limits(Limits {
        max_streams: None,
        receive_window: None,
        stream_receive_window: None,
        send_window: None,
        ping_interval: Some(interval),
    }));
}

/// A record carrying the peer's parameters, then `frame`
fn after_params(version: Version, frame: &[u8]) -> Vec<u8> {
    let mut record = endpoint(config(version), false, None)
        .transmit(0)
        .expect("its parameters");
    record.extend(frame);
    record
}

/// A server that got this record first
fn server_after(version: Version, record: &[u8]) -> Endpoint {
    let mut server = endpoint(config(version), true, None);
    server.handle_record(record, 0);
    server
}

#[test]
fn handshake() {
    for version in ALL {
        let mut pair = Pair::new(config(version));
        for it in [&mut pair.client, &mut pair.server] {
            assert!(it.is_established(), "{version:?}");
            assert!(matches!(it.connected(), Ok(true)));
            assert!(it.cause().is_none());
        }
    }
}

#[test]
fn streams_carry_data_and_fin() {
    for version in ALL {
        let mut pair = Pair::new(config(version));
        let id = open(&mut pair.client, false);
        let payload = vec![7; 100_000];
        let mut sent = 0;
        while sent < payload.len() {
            sent += write(&mut pair.client, id, &payload[sent..]);
            pair.drive();
        }
        assert!(pair.client.finish(id).is_ok());
        assert!(matches!(pair.client.ended(id), Ok(None)));
        wakes(&mut pair.client);
        pair.drive();
        assert_eq!(
            accept(&mut pair.server, false).map(VarInt::get),
            Some(id.get())
        );
        let mut received = Vec::new();
        loop {
            let (bytes, fin) = read_all(&mut pair.server, id);
            received.extend(bytes);
            pair.drive();
            if fin {
                break;
            }
        }
        assert_eq!(received, payload, "{version:?}");
        // Serializing the FIN acknowledged it
        assert!(wakes(&mut pair.client).contains(&Wake::End(id.get())));
        assert!(matches!(pair.client.ended(id), Ok(Some(End::Finished))));
    }
}

/// Every byte received returns its connection credit, whether read, dropped unread, or arriving after STOP_SENDING, so a
/// long-lived session never stalls on MAX_DATA
#[test]
fn credit_returns_for_unread_and_stopped_streams() {
    let mut pair = Pair::new(Config {
        receive_window: number(64 << 10),
        stream_receive_window: number(32 << 10),
        ..config(Version::QMux02)
    });
    let chunk = vec![1; 16 << 10];
    // Far more than the connection window, a stream at a time
    for round in 0..64 {
        let id = open(&mut pair.client, true);
        assert_eq!(
            write(&mut pair.client, id, &chunk),
            chunk.len(),
            "round {round}"
        );
        pair.drive();
        let accepted = accept(&mut pair.server, true).expect("it arrived");
        if round % 2 == 0 {
            // Stopped before the rest arrives, which then arrives anyway
            assert!(pair.server.stop(accepted, number(1)).is_ok());
            let _ = pair.client.write(id, &chunk);
        } else {
            assert!(pair.client.finish(id).is_ok());
            pair.drive();
            let (bytes, fin) = read_all(&mut pair.server, accepted);
            assert_eq!((bytes.len(), fin), (chunk.len(), true));
        }
        pair.drive();
    }
    assert!(pair.client.is_established() && !pair.client.is_closed());
    assert!(pair.server.is_established() && !pair.server.is_closed());
}

#[test]
fn close_delivers_application_close() {
    let mut pair = Pair::new(config(Version::QMux02));
    pair.client.close(number(42), b"bye");
    // The first close wins
    pair.client.close(number(7), b"");
    assert!(!pair.client.is_drained());
    pair.drive();
    assert!(pair.client.is_drained());
    assert!(matches!(
        pair.server.cause(),
        Some(Cause::ApplicationClosed { code, reason }) if code.get() == 42 && reason == b"bye"
    ));
    assert!(matches!(
        pair.client.cause(),
        Some(Cause::LocallyClosed { code, reason }) if code.get() == 42 && reason == b"bye"
    ));
}

#[test]
fn rejects_prohibited_frames() {
    // PING, ACK, CRYPTO, HANDSHAKE_DONE
    let prohibited: [&[u8]; 4] = [&[1], &[2, 0, 0, 0, 0], &[6, 0, 0], &[0x1e]];
    for frame in prohibited {
        let mut server = server_after(Version::QMux02, &after_params(Version::QMux02, frame));
        assert_eq!(
            error(&server),
            (FRAME_ENCODING_ERROR, Some(frame[0].into()))
        );
        // The error goes out as a CONNECTION_CLOSE after our parameters
        let record = take(&mut server, 0).expect("a record");
        let parameters = endpoint(config(Version::QMux02), true, None)
            .transmit(0)
            .expect("a record");
        let close = record
            .strip_prefix(&parameters[..])
            .expect("the parameters come first");
        assert_eq!(close[..3], [0x1c, FRAME_ENCODING_ERROR as u8, frame[0]]);
        assert!(server.is_drained());
    }
}

#[test]
fn draft02_requires_params_first() {
    // MAX_DATA before the parameters
    assert_eq!(
        error(&server_after(Version::QMux02, &[0x10, 1])).0,
        PROTOCOL_VIOLATION
    );
    // Draft-01 tolerates it
    assert!(!server_after(Version::QMux01, &[0x10, 1]).is_closed());
    // A second QX_TRANSPORT_PARAMETERS is a violation on every version
    for version in ALL {
        let mut pair = Pair::new(config(version));
        pair.server
            .handle_record(&after_params(version, &[]), pair.now);
        assert_eq!(error(&pair.server).0, PROTOCOL_VIOLATION);
    }
}

#[test]
fn rejects_empty_records() {
    let mut pair = Pair::new(config(Version::QMux02));
    pair.server.handle_record(&[], pair.now);
    assert_eq!(error(&pair.server).0, FRAME_ENCODING_ERROR);
}

#[test]
fn draft00_counts_each_padding_byte_as_a_frame() {
    let mut pair = Pair::new(config(Version::QMux00));
    pair.server.handle_record(&[0], pair.now);
    assert!(!pair.server.is_closed());
    pair.server.handle_record(&[0, 0], pair.now);
    assert_eq!(error(&pair.server).0, FRAME_ENCODING_ERROR);
}

#[test]
fn draft00_rejects_qx_ping() {
    for ty in [PING, PONG] {
        let mut pair = Pair::new(config(Version::QMux00));
        let mut ping = Vec::new();
        var(&mut ping, ty);
        var(&mut ping, 0);
        pair.server.handle_record(&ping, pair.now);
        assert_eq!(error(&pair.server).0, FRAME_ENCODING_ERROR);
    }
}

#[test]
fn rejects_oversized_records() {
    for (version, size) in [
        (Version::QMux02, 16382),
        (Version::QMux01, 16382),
        (Version::QMux00, 16384),
    ] {
        assert_eq!(
            error(&server_after(version, &vec![0; size + 1])).0,
            FRAME_ENCODING_ERROR
        );
    }
}

#[test]
fn draft00_sends_one_length_prefixed_frame_per_message() {
    let mut client = endpoint(config(Version::QMux00), false, None);
    let mut server = endpoint(config(Version::QMux00), true, None);
    while let Some(frame) = take(&mut server, 0) {
        client.handle_record(&frame, 0);
    }
    let id = open(&mut client, true);
    write(&mut client, id, &[3; 40_000]);
    assert!(client.finish(id).is_ok());
    let parameters = take(&mut client, 0).expect("its parameters");
    server.handle_record(&parameters, 0);
    let mut messages = 0;
    while let Some(message) = take(&mut client, 0) {
        assert!(message.len() <= 16384);
        assert_ne!(message[0] & 2, 0, "STREAM frame without a Length field");
        assert_eq!(
            frames(&message).len(),
            1,
            "more than one frame in a message"
        );
        server.handle_record(&message, 0);
        messages += 1;
    }
    assert!(messages > 2);
    assert!(!server.is_closed());
    let id = accept(&mut server, true).expect("it arrived");
    let (bytes, fin) = read_all(&mut server, id);
    assert_eq!((bytes.len(), fin), (40_000, true));
}

/// A record's stream data is acknowledged only once the transport takes it, so a session that fails with records still unsent
/// never reports them delivered
#[test]
fn stream_data_is_acknowledged_once_the_transport_takes_it() {
    for version in ALL {
        let mut pair = Pair::new(config(version));
        let [a, b] = [(); 2].map(|()| open(&mut pair.client, true));
        write(&mut pair.client, a, b"first");
        write(&mut pair.client, b, b"second");
        let acked = |it: &Endpoint| (it.progress(a).acked, it.progress(b).acked);
        let records = std::iter::from_fn(|| pair.client.transmit(pair.now)).count();
        assert_eq!(
            acked(&pair.client),
            (0, 0),
            "{version:?}: handed out, none taken"
        );
        assert!(pair.client.reset(b, 0, number(1)).is_ok());
        pair.client.transmitted();
        let first = acked(&pair.client);
        assert!(first.0 + first.1 > 0, "{version:?}: the first record taken");
        if let Version::QMux00 = version {
            assert_eq!(records, 2, "one frame per stream");
            assert!(
                first.0 == 0 || first.1 == 0,
                "the second frame is not taken yet"
            );
        }
        for _ in 1..records {
            pair.client.transmitted();
        }
        assert_eq!(
            acked(&pair.client),
            (5, 6),
            "{version:?}: every record taken"
        );
    }
}

#[test]
fn stream_offsets_follow_the_transport_order() {
    // A STREAM frame on stream 2 (client uni) at offset 5, before any data
    let gap = [0x0e, 2, 5, 1, 0];
    let first = [0x0a, 2, 3, b'a', b'b', b'c'];
    let mut server = server_after(Version::QMux01, &after_params(Version::QMux01, &first));
    server.handle_record(&gap, 0);
    assert_eq!(error(&server).0, PROTOCOL_VIOLATION);
    // Including as the stream's first frame
    let server = server_after(Version::QMux01, &after_params(Version::QMux01, &gap));
    assert_eq!(error(&server).0, PROTOCOL_VIOLATION);
    // Released senders omit the offset on every frame, which continues the stream
    let mut server = server_after(Version::QMux01, &after_params(Version::QMux01, &first));
    server.handle_record(&first, 0);
    assert!(!server.is_closed());
    let id = accept(&mut server, true).expect("it arrived");
    assert_eq!(read_all(&mut server, id).0, b"abcabc");
}

#[test]
fn reset_stream_at_delivers_the_prefix() {
    let mut pair = Pair::new(config(Version::QMux02));
    let id = open(&mut pair.client, true);
    write(&mut pair.client, id, b"header");
    write(&mut pair.client, id, b"payload");
    assert!(pair.client.reset(id, 6, number(9)).is_ok());
    pair.drive();
    let id = accept(&mut pair.server, true).expect("it arrived");
    assert!(read_all(&mut pair.server, id).0.starts_with(b"header"));
    assert!(matches!(pair.server.received_reset(id), Ok(Some(code)) if code.get() == 9));
    assert!(matches!(pair.server.lease(id, 1), Err(Fail::Reset(code)) if code.get() == 9));
    assert!(matches!(pair.server.received_reset(id), Err(Fail::Closed)));
}

#[test]
fn plain_reset_at_skips_the_queued_prefix() {
    let mut pair = Pair::new(config(Version::QMux01));
    let id = open(&mut pair.client, true);
    write(&mut pair.client, id, b"header");
    assert!(pair.client.reset(id, 6, number(9)).is_ok());
    let record = take(&mut pair.client, pair.now).expect("a record");
    assert_eq!(
        frames(&record),
        [Frame::Reset {
            end: 6,
            reliable: None
        }]
    );
}

/// On an ordered transport a RESET_STREAM_AT follows the data below its Reliable Size, or the peer would read a Reliable Size
/// ahead of the bytes it promises, which some peers reject
#[test]
fn reset_stream_at_follows_its_prefix() {
    let mut pair = Pair::new(config(Version::QMux02));
    let id = open(&mut pair.client, true);
    write(&mut pair.client, id, &[7; 10_000]);
    assert!(pair.client.reset(id, 9000, number(9)).is_ok());
    let mut sent = 0;
    let mut reset = None;
    while let Some(record) = take(&mut pair.client, pair.now) {
        for frame in frames(&record) {
            match frame {
                Frame::Stream { len, .. } => {
                    assert_eq!(reset, None, "data after the reset");
                    sent += len as u64;
                }
                Frame::Reset { reliable, .. } => {
                    assert!(
                        Some(sent) >= reliable,
                        "reset at {reliable:?} ahead of {sent} bytes"
                    );
                    reset = reliable;
                }
                _ => {}
            }
        }
        pair.server.handle_record(&record, pair.now);
    }
    assert_eq!(reset, Some(9000));
}

/// A one-way sender whose peer only answers still probes it, so the idle timeout never reclaims a healthy session, even
/// without RTT probes
#[test]
fn a_one_way_sender_draws_answers_before_its_idle_timeout() {
    let mut pair = Pair::new(Config {
        rtt_interval: None,
        ..config(Version::QMux02)
    });
    let id = open(&mut pair.client, true);
    for _ in 0..120 {
        pair.now += SECOND;
        // Only the sender runs its timers: the receiver never speaks unprompted.
        pair.client.handle_timeout(pair.now);
        write(&mut pair.client, id, b"x");
        pair.drive();
        assert!(!pair.client.is_closed());
    }
    let id = accept(&mut pair.server, true).expect("it arrived");
    assert_eq!(read_all(&mut pair.server, id).0.len(), 120);
}

/// A due ping wakes whoever waits to transmit
#[test]
fn a_due_ping_wakes_the_transmitter() {
    let mut pair = Pair::new(config(Version::QMux02));
    assert!(pair.client.transmit(pair.now).is_none());
    wakes(&mut pair.client);
    pair.advance(SECOND);
    assert!(wakes(&mut pair.client).contains(&Wake::Transmit));
    assert!(pair.client.transmit(pair.now).is_some());
}

#[test]
fn reset_stream_at_needs_draft02() {
    let record = after_params(Version::QMux01, &[0x24, 2, 0, 4, 2]);
    assert_eq!(
        error(&server_after(Version::QMux01, &record)).0,
        FRAME_ENCODING_ERROR
    );
}

#[test]
fn datagrams() {
    let mut pair = Pair::new(config(Version::QMux02));
    assert!(pair.client.max_datagram_size().expect("both take them") > 16_000);
    assert!(matches!(pair.server.receive_datagram(), Ok(None)));
    wakes(&mut pair.server);
    assert!(pair.client.send_datagram(b"hello", None, 0).is_ok());
    pair.drive();
    assert!(wakes(&mut pair.server).contains(&Wake::Datagram));
    assert!(matches!(pair.server.receive_datagram(), Ok(Some(it)) if it == b"hello"));
    // Nothing follows a close, even one still to be written
    pair.client.close(number(0), b"");
    assert!(matches!(
        pair.client.send_datagram(b"late", None, 0),
        Err(Fail::ConnectionLost)
    ));
    // Draft-00 has none
    let mut pair = Pair::new(config(Version::QMux00));
    assert!(matches!(
        pair.client.send_datagram(b"hello", None, 0),
        Err(Fail::Unsupported)
    ));
}

#[test]
fn datagram_limits_count_the_encoded_frame() {
    let limited = |size| Config {
        max_datagram_frame_size: Some(number(size)),
        ..config(Version::QMux02)
    };
    let sized = |size| {
        let mut frame = vec![7; size];
        frame[0] = 0x30;
        frame
    };
    // A frame without its Length field may fill the limit exactly
    let mut pair = Pair::with(config(Version::QMux02), limited(1200));
    pair.server.handle_record(&sized(1200), pair.now);
    assert!(matches!(pair.server.receive_datagram(), Ok(Some(it)) if it.len() == 1199));
    pair.server.handle_record(&sized(1201), pair.now);
    assert_eq!(error(&pair.server).0, PROTOCOL_VIOLATION);
    // Sending sizes the Length field exactly: 1200 bytes carry 1197
    let mut pair = Pair::with(config(Version::QMux02), limited(1200));
    assert_eq!(pair.client.max_datagram_size(), Some(1197));
    assert!(pair.client.send_datagram(&[7; 1197], None, 0).is_ok());
    pair.drive();
    assert!(matches!(pair.server.receive_datagram(), Ok(Some(it)) if it.len() == 1197));
    // A limit too small for an empty frame takes none
    let mut pair = Pair::with(config(Version::QMux02), limited(1));
    assert_eq!(pair.client.max_datagram_size(), None);
    assert!(pair.client.send_datagram(&[], None, 0).is_err());
}

#[test]
fn negotiates_the_servers_preference() {
    let names = |names: &[&str]| {
        (
            config(Version::QMux01),
            Some(names.iter().map(|it| it.to_string()).collect()),
        )
    };
    let pair = Pair::between(names(&["a", "b", "c"]), names(&["c", "b"]));
    assert_eq!(pair.client.protocol().as_deref(), Some("c"));
    assert_eq!(pair.server.protocol().as_deref(), Some("c"));
    // An offer the other side did not ask for is an error, and so is agreeing on nothing
    for server in [(config(Version::QMux01), None), names(&["d"])] {
        let pair = Pair::between(names(&["a", "b", "c"]), server);
        assert_eq!(error(&pair.server).0, TRANSPORT_PARAMETER_ERROR);
    }
}

#[test]
fn keepalive_holds_an_idle_session_open() {
    let mut pair = Pair::new(config(Version::QMux02));
    for _ in 0..30 {
        pair.advance(5 * SECOND);
        pair.drive();
    }
    assert!(pair.client.is_established() && !pair.client.is_closed());
    assert!(pair.client.rtt().is_some());
}

#[test]
fn idle_timeout_reclaims_a_silent_peer() {
    let mut pair = Pair::new(config(Version::QMux02));
    // The server never hears back: its keep-alives go out, nothing answers
    for _ in 0..10 {
        pair.advance(5 * SECOND);
        lose(&mut pair.server, pair.now);
        lose(&mut pair.client, pair.now);
    }
    assert!(matches!(pair.server.cause(), Some(Cause::TimedOut)));
}

#[test]
fn backpressure_defers_the_idle_timeout_once() {
    let mut pair = Pair::new(config(Version::QMux02));
    pair.server.set_backpressured(true);
    pair.advance(31 * SECOND);
    assert!(!pair.server.is_closed());
    pair.advance(31 * SECOND);
    assert!(matches!(pair.server.cause(), Some(Cause::TimedOut)));
}

/// A silent peer turns stale after two probe intervals and live again on its next record, and only the idle timeout closes the
/// session
#[test]
fn a_silent_peer_turns_stale_then_live_and_only_idles_out() {
    // Without RTT probes, every QX_PING is the keep-alive's.
    let mut pair = Pair::new(Config {
        rtt_interval: None,
        ..config(Version::QMux02)
    });
    probe_every(&mut pair.server, SECOND);
    // An idle, answering peer stays live, drawing one QX_PING per interval.
    let mut count = 0;
    for _ in 0..40 {
        count += tick(&mut pair, 250 * MS);
        assert!(!pair.server.is_stale());
    }
    assert!((9..=11).contains(&count), "{count} pings in 10 s");
    // The client stops answering: the server's records go nowhere.
    assert!(!pair.server.stale_changed(false));
    wakes(&mut pair.server);
    let silent = pair.now;
    let mut stale_at = None;
    while pair.now < silent + 4 * SECOND {
        pair.advance(50 * MS);
        lose(&mut pair.server, pair.now);
        if stale_at.is_none() && pair.server.is_stale() {
            stale_at = Some(pair.now);
            assert!(wakes(&mut pair.server).contains(&Wake::Stale));
        }
    }
    assert_eq!(stale_at, Some(silent + 2 * SECOND));
    // It heals: the server's next QX_PING draws a response, turning it live again.
    let healed = pair.now;
    while pair.server.is_stale() {
        pair.advance(50 * MS);
        pair.drive();
        assert!(pair.now - healed <= SECOND, "still stale after healing");
    }
    // Then it goes silent for good: only the 30 s idle timeout closes the session, which the first send after the last record
    // restarted, at most one interval later.
    let silent = pair.now;
    while !pair.server.is_closed() {
        pair.advance(50 * MS);
        lose(&mut pair.server, pair.now);
        assert!(
            pair.now - silent <= 31_050 * MS,
            "still open past the idle timeout"
        );
    }
    assert!(pair.now - silent >= 30 * SECOND);
    assert!(matches!(pair.server.cause(), Some(Cause::TimedOut)));
}

/// A probe answered late, as a retransmitted TCP segment is, but within the next interval leaves the peer live
#[test]
fn a_late_probe_answer_leaves_the_peer_live() {
    let mut pair = Pair::new(Config {
        rtt_interval: None,
        ..config(Version::QMux02)
    });
    probe_every(&mut pair.server, SECOND);
    pair.drive();
    // The first probe goes out after an interval unheard, and its answer is held back.
    pair.advance(SECOND);
    let held: Vec<_> = std::iter::from_fn(|| take(&mut pair.server, pair.now)).collect();
    assert!(held.iter().any(|it| frames(it).contains(&Frame::Ping)));
    // It arrives most of an interval later, with the answer straight back.
    pair.advance(900 * MS);
    assert!(!pair.server.is_stale());
    for record in held {
        pair.client.handle_record(&record, pair.now);
    }
    pair.drive();
    for _ in 0..40 {
        pair.advance(100 * MS);
        pair.drive();
        assert!(!pair.server.is_stale());
    }
}

/// Connections that share a stall don't probe together after it. kuic draws the random number, and we are given it
#[test]
fn probes_spread_after_a_shared_stall() {
    for rtt_interval in [Some(SECOND), None] {
        let mut gaps = Vec::new();
        for it in 0..16 {
            let mut pair = Pair::new(Config {
                rtt_interval,
                jitter: it * 8192 / 15,
                ..config(Version::QMux02)
            });
            if rtt_interval.is_none() {
                probe_every(&mut pair.client, SECOND);
            }
            pair.advance(5 * SECOND);
            pair.drive();
            let gap = pair.client.timeout().expect("it probes") - pair.now;
            assert!((SECOND * 7 / 8..=SECOND).contains(&gap), "{gap}");
            pair.advance(gap - 1);
            assert!(take(&mut pair.client, pair.now).is_none());
            pair.advance(1);
            let probe = take(&mut pair.client, pair.now).expect("a probe is due");
            assert_eq!(frames(&probe), [Frame::Ping]);
            gaps.push(gap);
        }
        assert!(gaps.is_sorted_by(|a, b| a > b), "{gaps:?}");
    }
}

/// A peer advertising a 1 ms idle timeout can't drive our probe rate
#[test]
fn a_tiny_peer_idle_timeout_cant_raise_the_probe_rate() {
    let quiet = Config {
        rtt_interval: None,
        ..config(Version::QMux02)
    };
    let mut pair = Pair::with(
        Config {
            idle_timeout: Some(MS),
            ..quiet
        },
        quiet,
    );
    let mut count = 0;
    for _ in 0..1000 {
        count += tick(&mut pair, 10 * MS);
        assert!(!pair.server.is_closed() && !pair.server.is_stale());
    }
    // The 300 ms interval derived from the 1 s floor can fire up to an eighth early.
    assert!(
        count as u64 <= 10 * SECOND / (300 * MS * 7 / 8),
        "{count} pings in 10 s"
    );
}

/// A peer advertising a shorter idle timeout is probed sooner but doesn't turn stale sooner: that follows our own idle timeout
/// or PING interval
#[test]
fn a_short_peer_idle_timeout_doesnt_decide_staleness() {
    for (idle_timeout, ping_interval, stale_after) in [
        (Some(30 * SECOND), None, None),
        (None, None, None),
        (Some(30 * SECOND), Some(10 * SECOND), None),
        (Some(30 * SECOND), Some(SECOND), Some(2 * SECOND)),
    ] {
        let ours = Config {
            idle_timeout,
            rtt_interval: None,
            ping_interval,
            ..config(Version::QMux02)
        };
        let mut pair = Pair::with(
            Config {
                idle_timeout: Some(5 * SECOND),
                ..ours
            },
            ours,
        );
        // The client goes silent, so only the 5 s it advertised closes the session.
        let silent = pair.now;
        let mut stale = None;
        let mut count = 0;
        while !pair.server.is_closed() {
            pair.advance(50 * MS);
            // The last has the reason of the close.
            if !pair.server.is_closed() {
                count += pings(&mut pair.server, None, pair.now);
            }
            if pair.server.is_stale() {
                stale.get_or_insert(pair.now - silent);
            }
            assert!(
                pair.now - silent <= 7 * SECOND,
                "still open past the idle timeout"
            );
        }
        assert_eq!(
            stale, stale_after,
            "idle {idle_timeout:?}, ping {ping_interval:?}"
        );
        assert!(count > 0, "never probed");
    }
}

/// Without an idle timeout of our own, a peer advertising a long one can't put our probes off past the stale deadline, so an
/// idle peer that answers stays live
#[test]
fn a_long_peer_idle_timeout_doesnt_put_off_probes() {
    let ours = Config {
        idle_timeout: None,
        rtt_interval: None,
        ..config(Version::QMux02)
    };
    let mut pair = Pair::with(
        Config {
            idle_timeout: Some(600 * SECOND),
            ..ours
        },
        ours,
    );
    for _ in 0..200 {
        pair.advance(SECOND);
        pair.drive();
        assert!(!pair.server.is_stale() && !pair.client.is_stale());
    }
}

/// With neither side's idle timeout, and no configured interval or RTT probe, a quiet session sends nothing; configuring an
/// interval starts probing again
#[test]
fn no_idle_timeout_sends_nothing() {
    let mut pair = Pair::new(Config {
        idle_timeout: None,
        rtt_interval: None,
        ..config(Version::QMux02)
    });
    for _ in 0..100 {
        pair.advance(10 * SECOND);
        assert!(pair.server.transmit(pair.now).is_none());
        assert!(pair.client.transmit(pair.now).is_none());
    }
    assert!(!pair.server.is_stale());
    probe_every(&mut pair.server, SECOND);
    assert_eq!(tick(&mut pair, SECOND), 1);
}

/// Draft-00 has no QX_PING, so it never probes or reports a peer stale
#[test]
fn draft00_never_probes() {
    let mut pair = Pair::new(config(Version::QMux00));
    probe_every(&mut pair.client, 100 * MS);
    for _ in 0..100 {
        pair.advance(SECOND);
        assert_eq!(pings(&mut pair.client, None, pair.now), 0);
    }
    assert!(!pair.client.is_stale());
    assert!(!pair.client.is_closed());
}

#[test]
fn handshake_timeout() {
    let mut server = endpoint(config(Version::QMux02), true, None);
    let deadline = server.timeout().expect("a deadline");
    server.handle_timeout(deadline);
    assert!(matches!(server.cause(), Some(Cause::HandshakeTimeout)));
}

#[test]
fn transport_end_without_close() {
    let mut pair = Pair::new(config(Version::QMux02));
    pair.server.transport_closed();
    assert!(matches!(pair.server.cause(), Some(Cause::Reset)));
    assert!(pair.server.is_drained());
}

/// The first record of a default client, byte for byte, in the order qmux 0.6 encodes, so a codec change shows up as a wire
/// change
#[test]
fn golden_transport_parameters() {
    let expected = [
        (
            Version::QMux02,
            concat!(
                "ff5153300d0a0d0a370104800075300404801000000504800400000604800400",
                "00070480040000080240640902406420027ffec571c59429cd0845027ffe1d00",
            ),
        ),
        (
            Version::QMux01,
            concat!(
                "ff5153300d0a0d0a350104800075300404801000000504800400000604800400",
                "00070480040000080240640902406420027ffec571c59429cd0845027ffe",
            ),
        ),
        (
            Version::QMux00,
            concat!(
                "ff5153300d0a0d0a2b0404801000000504800400000604800400000704800400",
                "000802406409024064c571c59429cd0845027ffe",
            ),
        ),
    ];
    for (version, expected) in expected {
        let record = endpoint(config(version), false, None)
            .transmit(0)
            .expect("its parameters");
        assert_eq!(hex(&record), expected, "{version:?}");
    }
}

/// An established client's records for a finished stream, a reset, and a close, byte for byte, so a framing change shows up as
/// a wire change
#[test]
fn golden_records() {
    for version in ALL {
        let mut pair = Pair::new(config(version));
        let record = |it: &mut Endpoint| {
            let record = take(it, 0).expect("a record");
            assert!(it.transmit(0).is_none());
            hex(&record)
        };
        let id = open(&mut pair.client, true);
        write(&mut pair.client, id, b"hi");
        assert!(pair.client.finish(id).is_ok());
        let stream = record(&mut pair.client);
        let id = open(&mut pair.client, true);
        write(&mut pair.client, id, b"x");
        assert!(pair.client.reset(id, 0, number(5)).is_ok());
        let reset = record(&mut pair.client);
        pair.client.close(number(42), b"bye");
        let close = record(&mut pair.client);
        // STREAM(OFF=0, LEN, FIN) id 2 "hi"; RESET_STREAM id 6 code 5 final size 1; CONNECTION_CLOSE(application) code 42 "bye"
        assert_eq!(
            [stream, reset, close],
            ["0b02026869", "04060501", "1d2a03627965"],
            "{version:?}"
        );
    }
}

/// The client's STREAM bytes in the order its records carry them, as `(stream, bytes)` runs
fn stream_order(pair: &mut Pair) -> Vec<(u64, usize)> {
    let mut order: Vec<(u64, usize)> = Vec::new();
    while let Some(record) = take(&mut pair.client, pair.now) {
        for frame in frames(&record) {
            let Frame::Stream { id, len } = frame else {
                continue;
            };
            match order.last_mut() {
                Some((last, all)) if *last == id => *all += len,
                _ => order.push((id, len)),
            }
        }
        pair.server.handle_record(&record, pair.now);
    }
    order
}

/// Open a client uni stream and queue `len` bytes and a FIN on it
fn queue(pair: &mut Pair, group: Option<u64>, priority: i64, len: usize) -> u64 {
    let Ok(Some(id)) = pair.client.open(true, group, priority) else {
        panic!("no stream")
    };
    assert_eq!(write(&mut pair.client, id, &vec![0; len]), len);
    assert!(pair.client.finish(id).is_ok());
    id.get()
}

/// The record writer is QUIC's scheduler: a higher priority preempts a lower one.
#[test]
fn records_follow_strict_priority() {
    let mut pair = Pair::new(config(Version::QMux02));
    let low = queue(&mut pair, None, 0, 30_000);
    let high = queue(&mut pair, None, 1, 30_000);
    assert_eq!(stream_order(&mut pair), [(high, 30_000), (low, 30_000)]);
}

/// Streams of equal priority share the records instead of one draining first.
#[test]
fn records_share_equal_priority() {
    let mut pair = Pair::new(config(Version::QMux02));
    let streams = [(); 2].map(|()| queue(&mut pair, None, 0, 30_000));
    let order = stream_order(&mut pair);
    assert!(order.len() >= 4, "{order:?}");
    for stream in streams {
        let sent = order.iter().filter(|it| it.0 == stream);
        assert_eq!(sent.map(|it| it.1).sum::<usize>(), 30_000);
    }
}

/// Ungrouped streams go before every send group, and groups order by their own priority.
#[test]
fn records_order_send_groups() {
    let mut pair = Pair::new(config(Version::QMux02));
    let [low, high] = [0, 1].map(|it| pair.client.open_group(it));
    let in_low = queue(&mut pair, Some(low), 0, 20_000);
    let in_high = queue(&mut pair, Some(high), 0, 20_000);
    let ungrouped = queue(&mut pair, None, 0, 20_000);
    assert_eq!(
        stream_order(&mut pair),
        [(ungrouped, 20_000), (in_high, 20_000), (in_low, 20_000)]
    );
    // Raising a group's priority reorders what it has left to send.
    let first = queue(&mut pair, Some(high), 0, 20_000);
    let second = queue(&mut pair, Some(low), 0, 20_000);
    pair.client.set_group_priority(low, 2);
    assert_eq!(stream_order(&mut pair), [(second, 20_000), (first, 20_000)]);
}

/// Arrivals wake the waits, and a close wakes them to drain what arrived and then fail
#[test]
fn waits_drain_then_fail() {
    let mut pair = Pair::new(config(Version::QMux02));
    assert!(matches!(pair.server.accept(true), Ok(None)));
    assert!(!pair.server.closed());
    wakes(&mut pair.server);
    let id = open(&mut pair.client, true);
    write(&mut pair.client, id, b"a");
    pair.drive();
    let woken = wakes(&mut pair.server);
    assert!(woken.contains(&Wake::Accept(true)) && !woken.contains(&Wake::Closed));
    pair.client.close(number(42), b"bye");
    pair.drive();
    assert!(wakes(&mut pair.server).contains(&Wake::Closed));
    assert!(pair.server.closed());
    assert!(matches!(pair.server.accept(true), Ok(Some(it)) if it.get() == id.get()));
    assert!(matches!(
        pair.server.accept(true),
        Err(Fail::ConnectionLost)
    ));
    assert_eq!(read_all(&mut pair.server, id).0, b"a");
    assert!(matches!(
        pair.server.lease(id, 1),
        Err(Fail::ConnectionLost)
    ));
}

/// After MAX_DATA arrives there need be no more traffic to reclaim a dead writer's grant.
#[test]
fn late_writer_reclaims_idle_grant() {
    let mut pair = Pair::new(Config {
        receive_window: number(1024),
        ..config(Version::QMux02)
    });
    let [first, late] = [(); 2].map(|()| open(&mut pair.client, true));
    let bytes = [1; 1024];
    write(&mut pair.client, first, &bytes);
    assert!(matches!(pair.client.write(first, &bytes), Ok(None)));
    pair.drive();
    accept(&mut pair.server, true);
    read_all(&mut pair.server, first);
    pair.drive();
    assert!(wakes(&mut pair.client).contains(&Wake::Write(first.get())));
    let idle = pair.client.timeout();
    assert!(pair.client.transmit(pair.now).is_none());
    assert!(matches!(pair.client.write(late, &bytes), Ok(None)));
    assert!(wakes(&mut pair.client).contains(&Wake::Transmit));
    let expiry = pair.client.timeout().expect("a deadline");
    assert!(idle.is_none_or(|at| expiry < at));
    pair.client.handle_timeout(expiry);
    assert!(wakes(&mut pair.client).contains(&Wake::Write(late.get())));
    assert_eq!(write(&mut pair.client, late, &bytes), bytes.len());
}

/// Opens wait on this end's own `max_streams` while the transport has not taken the end of the streams before them, however
/// many the peer allows
#[test]
fn unflushed_ends_hold_slots() {
    for version in ALL {
        let client = Config {
            max_streams: number(8),
            ..config(version)
        };
        let mut pair = Pair::with(
            client,
            Config {
                max_streams: number(1 << 20),
                ..config(version)
            },
        );
        let mut opened = 0;
        while let Ok(Some(id)) = pair.client.open(false, None, 0) {
            assert!(pair.client.reset(id, 0, number(1)).is_ok());
            pair.client.release(id);
            assert!(pair.client.stop(id, number(1)).is_ok());
            opened += 1;
            assert!(opened <= 8, "{version:?}");
        }
        assert_eq!(opened, 8, "{version:?}");
        // Handed out, but not taken yet
        let records: Vec<_> = std::iter::from_fn(|| pair.client.transmit(pair.now)).collect();
        for record in &records {
            pair.server.handle_record(record, pair.now);
        }
        for _ in 0..8 {
            let id = accept(&mut pair.server, false).expect("it arrived");
            assert!(pair.server.reset(id, 0, number(1)).is_ok());
            pair.server.release(id);
        }
        while let Some(record) = take(&mut pair.server, pair.now) {
            pair.client.handle_record(&record, pair.now);
        }
        assert!(
            !wakes(&mut pair.client).contains(&Wake::Open(false)),
            "{version:?}: not taken yet"
        );
        assert!(matches!(pair.client.open(false, None, 0), Ok(None)));
        for _ in records {
            pair.client.transmitted();
        }
        assert!(
            wakes(&mut pair.client).contains(&Wake::Open(false)),
            "{version:?}: taken"
        );
        open(&mut pair.client, false);
        assert!(!pair.client.is_closed(), "{version:?}");
    }
}

// ---- Where it differs from kuic, whose own tests can't ask this

/// kuic's driver polls for a record after each that arrives. Ours only goes by what it is woken for.
#[test]
fn a_record_that_asks_for_something_wakes_the_transmitter() {
    let mut pair = Pair::new(Config {
        rtt_interval: None,
        ..config(Version::QMux02)
    });
    probe_every(&mut pair.server, SECOND);
    pair.drive();
    pair.advance(SECOND);
    let probe = take(&mut pair.server, pair.now).expect("a probe is due");
    assert_eq!(frames(&probe), [Frame::Ping]);
    assert!(pair.client.transmit(pair.now).is_none());
    wakes(&mut pair.client);
    pair.client.handle_record(&probe, pair.now);
    let woken = wakes(&mut pair.client);
    assert!(woken.iter().any(|it| matches!(it, Wake::Transmit)));
    assert!(take(&mut pair.client, pair.now).is_some());
}

/// kuic's groups are handles, which closing one takes. Ours are numbers, which a caller can still have.
#[test]
fn a_closed_group_is_refused_and_loses_nothing() {
    let mut pair = Pair::new(config(Version::QMux02));
    let group = pair.client.open_group(0);
    pair.client.close_group(group);
    for group in [Some(group), Some(group + 1)] {
        let client = &mut pair.client;
        assert!(matches!(client.open(true, group, 0), Err(Fail::NoGroup)));
        assert!(matches!(
            client.send_datagram(b"lost", group, 0),
            Err(Fail::NoGroup)
        ));
        let id = open(client, true);
        assert_eq!(write(client, id, b"data"), 4);
        assert!(matches!(client.set_group(id, group), Err(Fail::NoGroup)));
        assert!(client.finish(id).is_ok());
        pair.drive();
        let id = accept(&mut pair.server, true).expect("it arrived");
        assert_eq!(read_all(&mut pair.server, id), (b"data".to_vec(), true));
    }
}

/// kuic's types and `Limits::validate` refuse these.
#[test]
fn limits_that_no_connection_can_have_are_refused() {
    let good = config(Version::QMux02);
    let none = Limits {
        max_streams: None,
        receive_window: None,
        stream_receive_window: None,
        send_window: None,
        ping_interval: None,
    };
    let zero = number(0);
    let many = number((1 << 60) + 1);
    let pairs = [
        (
            Config {
                max_streams: zero,
                ..good
            },
            Limits {
                max_streams: Some(zero),
                ..none
            },
        ),
        (
            Config {
                max_streams: many,
                ..good
            },
            Limits {
                max_streams: Some(many),
                ..none
            },
        ),
        (
            Config {
                receive_window: zero,
                ..good
            },
            Limits {
                receive_window: Some(zero),
                ..none
            },
        ),
        (
            Config {
                stream_receive_window: zero,
                ..good
            },
            Limits {
                stream_receive_window: Some(zero),
                ..none
            },
        ),
        (
            Config {
                send_window: 0,
                ..good
            },
            Limits {
                send_window: Some(0),
                ..none
            },
        ),
        (
            Config {
                ping_interval: Some(0),
                ..good
            },
            Limits {
                ping_interval: Some(0),
                ..none
            },
        ),
    ];
    let mut endpoint = endpoint(good, false, None);
    for (config, limits) in pairs {
        assert!(Endpoint::new(config, None, 0).is_none());
        assert!(!endpoint.set_limits(limits));
    }
    assert!(endpoint.set_limits(Limits {
        max_streams: Some(number(1 << 60)),
        ..none
    }));
    for config in [
        Config {
            rtt_interval: Some(0),
            ..good
        },
        Config {
            max_record_size: number(16381),
            ..good
        },
    ] {
        assert!(Endpoint::new(config, None, 0).is_none());
    }
}
