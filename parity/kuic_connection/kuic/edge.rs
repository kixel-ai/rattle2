//! `kuic`'s own connection by the names that `rattle/kuic_connection/src/edge.rt` has for the port.
//!
//! It is a part of `kuic`'s `connection`. What `kuic`'s endpoint does around one it repeats, as named below.

use std::{
    collections::{BTreeMap, VecDeque},
    net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, SocketAddrV4, SocketAddrV6},
    num::{NonZeroU32, NonZeroU64},
    sync::{Arc, Mutex, OnceLock},
    task::{Poll, Waker},
    time::Duration,
};

use bytes::{Bytes, BytesMut};
use rustc_hash::FxHashMap;

use super::{
    Conn, ConnectionArgs, Error, SideArgs, datagram,
    route::{One, Route},
    streams::{recv, send},
};
use crate::{
    ConfigError, Dir, LimitsError, Rate, Side, StreamId, TokenStore, Version,
    packet::{FixedLengthConnectionIdParser, Header, InitialPacket, PartialDecode, SpaceId},
    path, server,
    shared::{
        ConnectionEvent, ConnectionEventInner, ConnectionId, DatagramConnectionEvent, EcnCodepoint,
        EndpointEventInner, IssuedCid, OtherEvent,
    },
    toy::Toy,
    transport,
    transport_parameters::{PreferredAddress, TransportParameters},
    types::{
        Address, AddressDiscovery, Arrived, Config, Congestion, Credit, End, Event, Fail, Frames,
        Id, Invalid, Ip, Lease, Limits, Lost, Mark, Path, Preferred, Progress, Report, Says, Start,
        Stats, Toys, Transmit, Udp, Wake,
    },
    varint,
};

#[path = "crypto.rs"]
mod crypto;
pub(super) use crypto::Rng;

/// What a script answered, and what differs from the port on purpose, while someone wants to know.
#[derive(Default)]
pub struct Log {
    pub words: Vec<u64>,
    /// What the words from here on are.
    pub marks: Vec<(usize, &'static str)>,
    /// How many words there were when `kuic` came to something that the port does in another way, and what that is.
    pub causes: Vec<(usize, &'static str)>,
}

thread_local! {
    pub static LOG: std::cell::RefCell<Option<Log>> = const { std::cell::RefCell::new(None) };
}

fn with_log(note: impl FnOnce(&mut Log)) {
    LOG.with_borrow_mut(|log| {
        if let Some(log) = log {
            note(log);
        }
    });
}

pub fn log(word: u64) {
    with_log(|log| log.words.push(word));
}

pub fn mark(name: &'static str) {
    with_log(|log| log.marks.push((log.words.len(), name)));
}

/// `kuic` does something that the port does in another way on purpose. From here on the two may differ.
pub(crate) fn differs(cause: &'static str) {
    with_log(|log| log.causes.push((log.words.len(), cause)));
}

/// Whether the port seals nothing more with a key but a close.
pub(super) fn is_last_seal<R: super::route::Route>(conn: &Conn<R>, space: SpaceId) -> bool {
    let of = &conn.spaces[space];
    let Some(keys) = &of.crypto else { return false };
    let few = if space == SpaceId::Data { 2 } else { 1 };
    of.sent_with_keys + few >= keys.packet.local.confidentiality_limit()
}

/// Whether the port has no seal left even for a close. `kuic` has no such limit in 1-RTT, once it may not change its keys any more.
pub(super) fn is_used_up<R: super::route::Route>(conn: &Conn<R>, space: SpaceId) -> bool {
    let of = &conn.spaces[space];
    of.crypto
        .as_ref()
        .is_some_and(|keys| of.sent_with_keys + 1 > keys.packet.local.confidentiality_limit())
}

/// The send window counts the port's slabs, without which the two write different amounts once it is full.
pub(super) fn counts_slabs() -> bool {
    true
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct VarInt(u64);

impl VarInt {
    pub fn new(number: u64) -> Option<Self> {
        (number < 1 << 62).then_some(Self(number))
    }

    pub fn from_u32(number: u32) -> Self {
        Self(number.into())
    }

    pub fn get(self) -> u64 {
        self.0
    }

    fn inner(self) -> varint::VarInt {
        varint::VarInt::from_u64(self.0).unwrap()
    }

    fn id(self) -> StreamId {
        StreamId::from(self.inner())
    }
}

fn outer(number: varint::VarInt) -> VarInt {
    VarInt(number.into_inner())
}

impl From<send::Error> for Fail {
    fn from(error: send::Error) -> Self {
        match error {
            send::Error::Stopped(code) => Self::Stopped(outer(code)),
            send::Error::Closed => Self::Closed,
            send::Error::ConnectionLost => Self::ConnectionLost,
        }
    }
}

impl From<recv::Error> for Fail {
    fn from(error: recv::Error) -> Self {
        match error {
            recv::Error::Reset(code) => Self::Reset(outer(code)),
            recv::Error::Truncated(code) => Self::Truncated(outer(code)),
            recv::Error::Evicted => Self::Evicted,
            recv::Error::TooLarge => Self::TooLarge,
            recv::Error::Closed => Self::Closed,
            recv::Error::ConnectionLost => Self::ConnectionLost,
        }
    }
}

impl From<datagram::Error> for Fail {
    fn from(error: datagram::Error) -> Self {
        match error {
            datagram::Error::TooLarge => Self::TooLarge,
            datagram::Error::Unsupported => Self::Unsupported,
            datagram::Error::ConnectionLost => Self::ConnectionLost,
        }
    }
}

impl From<LimitsError> for Invalid {
    fn from(error: LimitsError) -> Self {
        match error {
            LimitsError::MaxStreams => Self::MaxStreams,
            LimitsError::ReceiveWindow => Self::ReceiveWindow,
            LimitsError::StreamReceiveWindow => Self::StreamReceiveWindow,
            LimitsError::PingInterval => Self::PingInterval,
        }
    }
}

fn instant(now: u64) -> kio::clock::Instant {
    kio::clock::Instant::ZERO
        .checked_add(Duration::from_nanos(now))
        .unwrap()
}

fn nanos(duration: Duration) -> u64 {
    u64::try_from(duration.as_nanos()).unwrap_or(u64::MAX)
}

fn time(at: Option<kio::clock::Instant>) -> Option<u64> {
    at.map(|at| nanos(at.duration_since(kio::clock::Instant::ZERO)))
}

fn dir(uni: bool) -> Dir {
    if uni { Dir::Uni } else { Dir::Bi }
}

fn ip(from: Ip) -> IpAddr {
    match from {
        Ip::V4(ip) => Ipv4Addr::from(ip).into(),
        Ip::V6(ip) => Ipv6Addr::from(ip).into(),
    }
}

fn own_ip(from: IpAddr) -> Ip {
    match from {
        IpAddr::V4(ip) => Ip::V4(ip.octets()),
        IpAddr::V6(ip) => Ip::V6(ip.octets()),
    }
}

fn remote(from: Address) -> SocketAddr {
    match ip(from.ip) {
        IpAddr::V4(ip) => SocketAddrV4::new(ip, from.port).into(),
        IpAddr::V6(ip) => SocketAddrV6::new(ip, from.port, 0, from.scope).into(),
    }
}

fn address(from: SocketAddr) -> Address {
    Address {
        ip: own_ip(from.ip()),
        port: from.port(),
        scope: match from {
            SocketAddr::V4(_) => 0,
            SocketAddr::V6(it) => it.scope_id(),
        },
    }
}

fn cid(bytes: &[u8]) -> Result<ConnectionId, Invalid> {
    if bytes.len() > crate::MAX_CID_SIZE {
        return Err(Invalid::ConnectionId);
    }
    Ok(ConnectionId::new(bytes))
}

fn ready<T>(poll: Poll<T>) -> Option<T> {
    match poll {
        Poll::Ready(it) => Some(it),
        Poll::Pending => None,
    }
}

// ---- Settings

struct Fixed(u64);

impl kongest::Factory for Fixed {
    fn build(self: Arc<Self>, _: kongest::Init) -> Box<dyn kongest::Controller> {
        Box::new(Self(self.0))
    }
}

impl kongest::Controller for Fixed {
    fn on_sent(&mut self, _: kongest::Sent, _: &mut kongest::Packet) {}
    fn on_ack(&mut self, _: kongest::Ack<'_>, _: &mut kongest::Delivery) {}
    fn on_loss(&mut self, _: kongest::Loss<'_>, _: &kongest::Delivery) {}
    fn on_ce(&mut self, _: kongest::Ce) {}
    fn on_mtu_update(&mut self, _: u16) {}

    fn window(&self) -> u64 {
        self.0
    }

    fn pace(&mut self, _: kio::clock::Instant, _: u64) -> Option<kio::clock::Instant> {
        None
    }

    fn clone_box(&self) -> Box<dyn kongest::Controller> {
        Box::new(Self(self.0))
    }
}

fn congestion(from: Congestion) -> Arc<dyn kongest::Factory + Send + Sync> {
    match from {
        Congestion::Bbr3 => Arc::new(kongest::bbr3::Config::default()),
        Congestion::Kbr => Arc::new(kongest::bbr3::Config::kbr()),
        Congestion::Cubic => Arc::new(kongest::cubic::Config::default()),
        Congestion::Fixed(window) => Arc::new(Fixed(window)),
    }
}

fn limits(from: &Limits) -> Result<crate::Limits, Invalid> {
    let some = |it: Option<u64>, error| match it.map(NonZeroU64::new) {
        Some(None) => Err(error),
        it => Ok(it.flatten()),
    };
    let rate = |it: Option<u64>| {
        it.map(|it| NonZeroU64::new(it).map_or(Rate::Unlimited, Rate::BytesPerSecond))
    };
    Ok(crate::Limits {
        max_streams: some(from.max_streams, Invalid::MaxStreams)?,
        receive_window: some(from.receive_window, Invalid::ReceiveWindow)?,
        stream_receive_window: some(from.stream_receive_window, Invalid::StreamReceiveWindow)?,
        send_window: some(from.send_window, Invalid::SendWindow)?,
        receive_rate: rate(from.receive_rate),
        send_rate: rate(from.send_rate),
        ping_interval: from.ping_interval.map(Duration::from_nanos),
    })
}

fn settings(from: &Config) -> Result<transport::Config, Invalid> {
    let mut it = transport::Config::default();
    it.limits = limits(&from.limits)?;
    it.idle_timeout = from.idle_timeout.map(Duration::from_nanos);
    it.handshake_timeout = Duration::from_nanos(from.handshake_timeout);
    it.send_fairness = from.send_fairness;
    it.packet_threshold = from.packet_threshold;
    it.initial_rtt = Duration::from_nanos(from.initial_rtt);
    it.persistent_congestion_threshold = from.persistent_congestion_threshold;
    it.initial_mtu = from.initial_mtu;
    it.min_mtu = from.min_mtu;
    it.pad_to_mtu = from.pad_to_mtu;
    it.mtu_discovery = from.mtu_discovery;
    it.max_ack_delay = Duration::from_nanos(from.max_ack_delay);
    it.ack_frequency = from.ack_frequency.map(|from| {
        let mut it = transport::ack_frequency::Config::default();
        it.ack_eliciting_threshold = from.threshold.inner();
        it.max_ack_delay = from.max_ack_delay.map(Duration::from_nanos);
        it.reordering_threshold = from.reordering.inner();
        it
    });
    it.receive_timestamps = NonZeroU32::new(from.receive_timestamps);
    it.congestion = congestion(from.congestion);
    it.address_discovery = match from.address_discovery {
        AddressDiscovery::Auto => transport::AddressDiscovery::Auto,
        AddressDiscovery::Off => transport::AddressDiscovery::Off,
        AddressDiscovery::Send => transport::AddressDiscovery::Send,
        AddressDiscovery::Receive => transport::AddressDiscovery::Receive,
        AddressDiscovery::Both => transport::AddressDiscovery::Both,
    };
    it.datagram.receive_buffer = from.datagram_receive_buffer;
    it.datagram.send_buffer = from.datagram_send_buffer;
    it.crypto_buffer_size = from.crypto_buffer;
    it.allow_spin = from.allow_spin;
    it.segmentation_offload = from.segmentation_offload;
    it.reset_stream_at = from.reset_stream_at;
    match it.validate() {
        Ok(()) => Ok(it),
        Err(ConfigError::Limits(error)) => Err(error.into()),
        Err(ConfigError::IdleTimeout) => Err(Invalid::IdleTimeout),
        Err(ConfigError::MaxAckDelay) => Err(Invalid::MaxAckDelay),
        Err(error) => panic!("no such setting: {error}"),
    }
}

pub fn defaults() -> Config {
    let it = transport::Config::default();
    assert_eq!(it.time_threshold, 9.0 / 8.0);
    assert!(it.max_paths.is_none() && it.ack_frequency.is_none());
    Config {
        limits: Limits {
            max_streams: None,
            receive_window: None,
            stream_receive_window: None,
            send_window: None,
            receive_rate: None,
            send_rate: None,
            ping_interval: None,
        },
        idle_timeout: it.idle_timeout.map(nanos),
        handshake_timeout: nanos(it.handshake_timeout),
        send_fairness: it.send_fairness,
        packet_threshold: it.packet_threshold,
        initial_rtt: nanos(it.initial_rtt),
        persistent_congestion_threshold: it.persistent_congestion_threshold,
        initial_mtu: it.initial_mtu,
        min_mtu: it.min_mtu,
        pad_to_mtu: it.pad_to_mtu,
        mtu_discovery: it.mtu_discovery,
        max_ack_delay: nanos(it.max_ack_delay),
        ack_frequency: None,
        receive_timestamps: it.receive_timestamps.map_or(0, NonZeroU32::get),
        congestion: Congestion::Kbr,
        address_discovery: AddressDiscovery::Auto,
        datagram_receive_buffer: it.datagram.receive_buffer,
        datagram_send_buffer: it.datagram.send_buffer,
        crypto_buffer: it.crypto_buffer_size,
        allow_spin: it.allow_spin,
        segmentation_offload: it.segmentation_offload,
        reset_stream_at: it.reset_stream_at,
    }
}

/// As `TransportParameters::new`, without what it adds at random and the order that it shuffles, and as `Endpoint::start_accept` has it
/// for a server.
pub fn parameters(config: &Config, says: &Says) -> Result<Vec<u8>, Invalid> {
    let config = settings(config)?;
    let mut it = TransportParameters {
        initial_src_cid: Some(cid(&says.ours)?),
        initial_max_streams_bidi: config.max_streams(),
        initial_max_streams_uni: config.max_streams(),
        initial_max_data: config.receive_window(),
        initial_max_stream_data_bidi_local: config.stream_receive_window(),
        initial_max_stream_data_bidi_remote: config.stream_receive_window(),
        initial_max_stream_data_uni: config.stream_receive_window(),
        max_udp_payload_size: says.max_udp_payload.into(),
        max_idle_timeout: config.max_idle_timeout().unwrap_or(varint::VarInt(0)),
        max_ack_delay: config.max_ack_delay_millis(),
        disable_active_migration: says.is_server && !says.may_move,
        active_connection_id_limit: match says.ours.is_empty() {
            true => 2u32,
            false => crate::cid_queue::CidQueue::LEN as u32,
        }
        .into(),
        max_datagram_frame_size: config
            .datagram
            .receive_buffer
            .map(|most| (most.min(u16::MAX.into()) as u16).into()),
        grease_quic_bit: says.grease,
        min_ack_delay: Some((crate::TIMER_GRANULARITY.as_micros() as u32).into()),
        reset_stream_at: config.reset_stream_at,
        address_discovery: config.address_discovery.resolve(says.is_server),
        max_receive_timestamps_per_ack: config
            .receive_timestamps
            .map_or(varint::VarInt(0), |max| max.get().into()),
        ..TransportParameters::default()
    };
    if says.is_server {
        it.original_dst_cid = says.first.as_deref().map(cid).transpose()?;
        it.retry_src_cid = says.retry.as_deref().map(cid).transpose()?;
        it.stateless_reset_token = says.reset_token.map(Into::into);
        it.preferred_address = says.prefers.as_ref().map(preferred).transpose()?.flatten();
    }
    let mut out = Vec::new();
    it.write(&mut out);
    Ok(out)
}

fn preferred(from: &Preferred) -> Result<Option<PreferredAddress>, Invalid> {
    let id = cid(&from.id)?;
    let v4 = from.v4.map(|(ip, port)| SocketAddrV4::new(ip.into(), port));
    let v6 = from
        .v6
        .map(|(ip, port)| SocketAddrV6::new(ip.into(), port, 0, 0));
    let some = v4.is_some() || v6.is_some();
    Ok(some.then(|| PreferredAddress {
        address_v4: v4,
        address_v6: v6,
        connection_id: id,
        stateless_reset_token: from.reset_token.into(),
    }))
}

pub fn retry_tag(dst_cid: &[u8], packet: &[u8]) -> [u8; 16] {
    crypto::retry_tag(dst_cid, packet)
}

// ---- What the endpoint and the application keep

type Woken = Arc<Mutex<VecDeque<Wake>>>;

/// Notes who is woken.
struct Waiting {
    wake: Wake,
    woken: Woken,
}

impl std::task::Wake for Waiting {
    fn wake(self: Arc<Self>) {
        self.wake_by_ref();
    }

    fn wake_by_ref(self: &Arc<Self>) {
        self.woken.lock().unwrap().push_back(self.wake);
    }
}

/// The token that a client starts with, and those that it gets.
#[derive(Default)]
struct Store {
    first: Mutex<Option<Bytes>>,
    /// Each after how many ACKs.
    got: Mutex<VecDeque<(u64, Vec<u8>)>>,
}

impl TokenStore for Store {
    fn insert(&self, _: &str, token: Bytes) {
        self.got
            .lock()
            .unwrap()
            .push_back((ACKS.get(), token.to_vec()));
    }

    fn take(&self, _: &str) -> Option<Bytes> {
        self.first.lock().unwrap().take()
    }
}

/// Its keys take a while to make, and no connection uses them.
fn server_config() -> server::Config {
    static CONFIG: OnceLock<server::Config> = OnceLock::new();
    CONFIG
        .get_or_init(|| server::Config::from_crypto(Arc::new(crypto::Unused)))
        .clone()
}

/// By how many ACKs came, then by stream: the port tells after each ACK how the streams stand.
type Reports = Arc<Mutex<BTreeMap<(u64, u64), Report>>>;

thread_local! {
    static ACKS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// Another ACK is about to be read.
pub fn next_ack() {
    ACKS.set(ACKS.get() + 1);
}

pub struct Connection {
    conn: Conn<One>,
    is_server: bool,
    grease: bool,
    /// How long our own IDs are.
    cid_len: usize,
    /// What a server's connection starts with didn't come yet.
    is_new: bool,
    store: Arc<Store>,
    events: VecDeque<Event>,
    woken: Woken,
    waiters: FxHashMap<WakeKey, kio::Waiter>,
    /// What readers have at hand, each with its bytes in one piece if `kuic` has them in more.
    leases: FxHashMap<u64, (recv::Lease, Vec<u8>)>,
    groups: FxHashMap<u64, send::Group>,
    opened: u64,
    /// The latest of each stream.
    reports: Reports,
}

type WakeKey = (std::mem::Discriminant<Wake>, u64);

fn key(wake: Wake) -> WakeKey {
    let of = match wake {
        Wake::Read(id) | Wake::Write(id) | Wake::End(id) | Wake::Acked(id) => id,
        Wake::Accept(uni) | Wake::Open(uni) => uni.into(),
        _ => 0,
    };
    (std::mem::discriminant(&wake), of)
}

impl Connection {
    /// As `Endpoint::connect` and `Endpoint::start_accept`.
    pub fn insecure(from: Start, config: &Config, toys: Toys) -> Result<Self, Invalid> {
        let config = settings(config)?;
        let store = Arc::new(Store::default());
        let mut rng_seed = [0; 32];
        rng_seed[..8].copy_from_slice(&toys.seed.to_le_bytes());
        let side_args = if from.is_server {
            let mut server_config = server_config();
            server_config.migration = from.may_move;
            server_config.validation_token.sent = from.tokens;
            SideArgs::Server {
                server_config: Arc::new(server_config),
                pref_addr_cid: from.prefers.then(|| ConnectionId::new(&[])),
                path_validated: from.is_validated,
            }
        } else {
            *store.first.lock().unwrap() = Some(from.token.into());
            SideArgs::Client {
                token_store: store.clone(),
                server_name: String::new(),
            }
        };
        let args = ConnectionArgs {
            grease_quic_bit: from.grease,
            transport_config: Arc::new(config),
            init_cid: cid(&from.initial)?,
            loc_cid: cid(&from.ours)?,
            rem_cid: cid(&from.theirs)?,
            remote: remote(from.remote),
            local_ip: from.local.map(ip),
            local_cid_len: from.ours.len(),
            local_cid_lifetime: from.lifetime.map(Duration::from_nanos),
            now: instant(from.now),
            version: Version::from_wire(from.version).expect("version 1"),
            allow_mtud: true,
            rng_seed,
            side_args,
        };
        let session = Toy::new(!from.is_server, toys.says, toys.seals, toys.failures);
        Ok(Self {
            conn: Conn::new(Box::new(crypto::Tls(session)), args),
            is_server: from.is_server,
            grease: from.grease,
            cid_len: from.ours.len(),
            is_new: from.is_server,
            store,
            events: VecDeque::new(),
            woken: Woken::default(),
            waiters: Default::default(),
            leases: Default::default(),
            groups: Default::default(),
            opened: 0,
            reports: Reports::default(),
        })
    }

    /// The one who waits for this, whoever asks.
    fn waiter(&mut self, wake: Wake) -> kio::Waiter {
        let woken = &self.woken;
        self.waiters
            .entry(key(wake))
            .or_insert_with(|| {
                kio::Waiter::new(Waker::from(Arc::new(Waiting {
                    wake,
                    woken: woken.clone(),
                })))
            })
            .clone()
    }

    // ---- The endpoint's side

    /// As `Endpoint::handle`, which checks each datagram's first packet before a connection sees it.
    pub fn receive(&mut self, bytes: &mut [u8], arrived: Arrived) {
        let now = instant(arrived.at);
        let from = remote(arrived.remote);
        let ecn = arrived.mark.map(|mark| match mark {
            Mark::Ect0 => EcnCodepoint::Ect0,
            Mark::Ect1 => EcnCodepoint::Ect1,
            Mark::Ce => EcnCodepoint::Ce,
        });
        let parser = FixedLengthConnectionIdParser::new(self.cid_len);
        let Ok((first_decode, remaining)) =
            PartialDecode::new(BytesMut::from(&*bytes), &parser, self.grease)
        else {
            // Its endpoint drops this, of which the port's caller leaves the count to the connection.
            if self.conn.timers.is_expired(super::Timer::Idle, now) {
                self.conn.handle_timeout(now);
            } else if from == self.conn.remote_address() || self.conn.side.remote_may_migrate() {
                self.conn.stats.udp_rx.on_sent(1, bytes.len());
                self.discarded(now, from, arrived.local.map(ip), bytes.len());
            }
            return;
        };
        if std::mem::take(&mut self.is_new) {
            return self.first(now, from, ecn, first_decode, remaining, bytes.len());
        }
        let rest = remaining.as_ref().map_or(0, |rest| rest.len());
        self.conn.rng.skipped = bytes.len() - first_decode.len() - rest;
        let event = ConnectionEventInner::Datagram(DatagramConnectionEvent {
            now,
            arrival: arrived.stamp.map(instant),
            remote: from,
            local_ip: arrived.local.map(ip),
            ecn,
            first_decode,
            remaining,
        });
        let promoted = self.conn.handle_event(ConnectionEvent(event));
        assert!(promoted.is_none(), "nobody asked for multipath");
    }

    /// Bytes that no packet could be read from count towards what may be sent to their address too.
    fn discarded(
        &mut self,
        now: kio::clock::Instant,
        from: SocketAddr,
        local: Option<IpAddr>,
        size: usize,
    ) {
        let ours = <One as Route>::local(&self.conn, <One as Route>::ZERO);
        let path = &mut self.conn.paths[<One as Route>::ZERO];
        let is_ours = from == path.data.remote && super::same_local(local, ours);
        if path.data.validated || !is_ours {
            return;
        }
        let was_blocked = path.data.anti_amplification_blocked(1);
        path.data.total_recvd += size as u64;
        self.conn
            .end_datagram(now, <One as Route>::ZERO, was_blocked);
    }

    /// As `Endpoint::handle_first_packet`.
    fn first(
        &mut self,
        now: kio::clock::Instant,
        from: SocketAddr,
        ecn: Option<EcnCodepoint>,
        first: PartialDecode,
        rest: Option<BytesMut>,
        size: usize,
    ) {
        if !first.is_initial() {
            return;
        }
        let keys = self.conn.crypto.initial_keys(first.dst_cid(), Side::Server);
        let Ok(mut packet) = first.finish(Some(&*keys.header.remote)) else {
            return;
        };
        if !packet.reserved_bits_valid() {
            return;
        }
        let Header::Initial(header) = packet.header else {
            unreachable!("it is an Initial");
        };
        let number = header.number.expand(0);
        let opened = keys.packet.remote.decrypt(
            path::Id::ZERO,
            number,
            &packet.header_data,
            &mut packet.payload,
        );
        if opened.is_err() {
            return;
        }
        let packet = InitialPacket {
            header,
            header_data: packet.header_data,
            payload: packet.payload,
        };
        // Its endpoint counts what comes before there is a connection.
        self.conn.stats.udp_rx.on_sent(1, size);
        let opened = self
            .conn
            .handle_first_packet(now, from, ecn, number, packet, rest);
        if opened.is_err() {
            // Its endpoint answers instead of a connection.
            differs("a server's first packet is refused");
        }
    }

    pub fn transmit(&mut self, now: u64, datagrams: usize, out: &mut Vec<u8>) -> Option<Transmit> {
        out.clear();
        let Some((sent, _)) = self.conn.transmit(instant(now), datagrams.max(1), out) else {
            let waiter = self.waiter(Wake::Transmit);
            self.conn.streams.waits.register_transmit(&waiter);
            return None;
        };
        Some(Transmit {
            remote: address(sent.remote),
            local: sent.local_ip.map(own_ip),
            size: sent.size,
            segment: sent.segment_size.unwrap_or(sent.size),
            ecn: match sent.ecn {
                None => false,
                Some(EcnCodepoint::Ect0) => true,
                Some(other) => panic!("sent {other:?}"),
            },
            // It leaves that to the socket, for all.
            probes_mtu: false,
        })
    }

    pub fn next_timeout(&self) -> Option<u64> {
        time(self.conn.poll_timeout())
    }

    pub fn handle_timeout(&mut self, now: u64) {
        self.conn.handle_timeout(instant(now));
    }

    /// The port tells of IDs first, and of all else as it happens. `kuic` keeps tokens and reports apart from the rest.
    pub fn next_event(&mut self) -> Option<Event> {
        if self.events.is_empty() {
            let mut later = Vec::new();
            while let Some(event) = self.conn.poll_endpoint_events() {
                match event.0 {
                    EndpointEventInner::NeedIdentifiers(_, _, count) => {
                        self.events.push_back(Event::NeedIds(count as u32));
                    }
                    EndpointEventInner::RetireConnectionId(_, _, sequence, replaces) => {
                        self.events.push_back(Event::Retired(sequence));
                        if replaces {
                            self.events.push_back(Event::NeedIds(1));
                        }
                    }
                    EndpointEventInner::ResetToken(_, from, token) => {
                        let token = <[u8; 16]>::try_from(&token[..]).unwrap();
                        self.events
                            .push_back(Event::ResetToken(address(from), token));
                    }
                    EndpointEventInner::Draining => later.push(Event::Draining),
                    EndpointEventInner::Drained => later.push(Event::Drained),
                    other => unreachable!("one path never tells {other:?}"),
                }
            }
            // A token comes after what the ACKs before it told.
            let mut tokens = std::mem::take(&mut *self.store.got.lock().unwrap());
            let reports = std::mem::take(&mut *self.reports.lock().unwrap());
            for ((acks, _), report) in reports {
                while let Some((_, token)) = tokens.pop_front_if(|(before, _)| *before < acks) {
                    self.events.push_back(Event::Token(token));
                }
                self.events.push_back(Event::Report(report));
            }
            self.events
                .extend(tokens.into_iter().map(|(_, token)| Event::Token(token)));
            self.events.extend(later);
        }
        self.events.pop_front()
    }

    pub fn next_wake(&mut self) -> Option<Wake> {
        self.woken.lock().unwrap().pop_front()
    }

    pub fn add_ids(&mut self, asked: u32, ids: Vec<Id>, now: u64) -> Result<(), Invalid> {
        let mut own = Vec::new();
        for given in ids {
            own.push(IssuedCid {
                path: path::Id::ZERO,
                sequence: given.number,
                id: cid(&given.id)?,
                reset_token: given.reset_token.into(),
            });
        }
        let event = OtherEvent::NewIdentifiers(path::Id::ZERO, own, instant(now), asked.into());
        self.conn
            .handle_event(ConnectionEvent(ConnectionEventInner::Other(Box::new(
                event,
            ))));
        Ok(())
    }

    pub fn local_address_changed(&mut self) {
        self.conn.local_address_changed();
    }

    pub fn handle_unreachable(&mut self, _: u64) {
        if self.conn.state.is_handshake() {
            differs("unreachable in the handshake");
        }
        self.conn.handle_unreachable();
    }

    // ---- The connection

    pub fn close(&mut self, now: u64, code: VarInt, reason: Vec<u8>) {
        let reason = String::from_utf8(reason).expect("a reason in UTF-8");
        self.conn.close(instant(now), code.inner(), reason);
    }

    pub fn lost(&mut self) -> Option<Lost> {
        let waiter = self.waiter(Wake::Closed);
        let frame = |ty: Option<crate::frame::FrameType>| ty.map(|ty| VarInt(ty.number()));
        Some(match ready(self.conn.poll_closed(&waiter))? {
            Error::LocallyClosed { code, reason } => Lost::Closed(outer(code), reason.into_bytes()),
            Error::TransportError(error) => {
                Lost::Fault(VarInt(error.code.into()), frame(error.frame), error.reason)
            }
            Error::ApplicationClosed(close) => {
                Lost::PeerClosed(outer(close.error_code), close.reason.into_bytes())
            }
            Error::ConnectionClosed(close) => Lost::PeerFault(
                VarInt(close.error_code.into()),
                frame(close.frame_type),
                close.reason.into_bytes(),
            ),
            Error::Reset => Lost::Reset,
            Error::VersionMismatch => Lost::VersionMismatch,
            Error::HandshakeTimeout => Lost::HandshakeTimeout,
            Error::TimedOut => Lost::TimedOut,
            Error::CidsExhausted => unreachable!("only an endpoint says so"),
        })
    }

    pub fn is_connected(&mut self) -> Result<bool, Fail> {
        let waiter = self.waiter(Wake::Connected);
        match self.conn.poll_connected(&waiter) {
            Poll::Ready(Ok(())) => Ok(true),
            Poll::Ready(Err(_)) => Err(Fail::ConnectionLost),
            Poll::Pending => Ok(false),
        }
    }

    pub fn is_stale(&mut self, was: bool) -> bool {
        let waiter = self.waiter(Wake::Stale);
        ready(self.conn.poll_stale(&waiter, was)).unwrap_or(was)
    }

    pub fn is_confirmed(&self) -> bool {
        self.conn.highest_space == SpaceId::Data
            && self.conn.spaces[SpaceId::Handshake].crypto.is_none()
    }

    pub fn is_closed(&self) -> bool {
        self.conn.is_closed()
    }

    pub fn is_drained(&self) -> bool {
        self.conn.is_drained()
    }

    pub fn owes_close(&self) -> bool {
        self.conn.owes_close()
    }

    pub fn observed(&self) -> Option<Address> {
        self.conn.observed.map(|report| address(report.address))
    }

    pub fn stats(&self) -> Option<Stats> {
        let it = self.conn.stats();
        let (path, credit, sent) = (&it.path, &it.credit, &it.send_credit);
        Some(Stats {
            udp_sent: udp(&it.udp_tx),
            udp_received: udp(&it.udp_rx),
            frames_sent: frames(&it.frame_tx),
            frames_received: frames(&it.frame_rx),
            path: Path {
                remote: address(self.conn.remote_address()),
                rtt: nanos(path.rtt),
                min_rtt: nanos(path.min_rtt),
                window: path.cwnd,
                bandwidth: path.bandwidth_estimate,
                mtu: path.current_mtu,
                congestion_events: path.congestion_events,
                spurious_congestion_events: path.spurious_congestion_events,
                lost_packets: path.lost_packets,
                lost_bytes: path.lost_bytes,
                sent_packets: path.sent_packets,
                sent_mtu_probes: path.sent_plpmtud_probes,
                lost_mtu_probes: path.lost_plpmtud_probes,
                sent_bandwidth_probes: path.sent_bandwidth_probes,
                sent_bandwidth_probe_bytes: path.sent_bandwidth_probe_bytes,
                black_holes: path.black_holes_detected,
                window_blocked: nanos(path.cwnd_blocked),
                pacing_blocked: nanos(path.pacing_blocked),
            },
            credit: Credit {
                receive_window: self.conn.receive_window().get(),
                stream_receive_window: self.conn.stream_receive_window().get(),
                available: credit.available,
                peak: credit.peak_spent,
                held: credit.leased,
                evicted: credit.evicted,
                held_by_readers: nanos(credit.held.readers),
                held_by_evicted: nanos(credit.held.evicted),
                stalls: sent.stalls,
                stalled: nanos(sent.stalled),
            },
        })
    }

    pub fn ping(&mut self) {
        self.conn.ping();
        // The port wakes for it, as both do for new limits.
        self.conn.streams.waits.wake_transmit();
    }

    pub fn update_keys(&mut self) -> bool {
        self.conn.state.is_established() && self.conn.force_key_update()
    }

    pub fn set_limits(&mut self, from: Limits) -> Result<(), Invalid> {
        Ok(self.conn.set_limits(limits(&from)?)?)
    }

    pub fn set_congestion(&mut self, now: u64, from: Congestion) {
        self.conn.set_congestion(instant(now), congestion(from));
    }

    pub fn set_probe_target(&mut self, bytes_per_second: u64) {
        self.conn.set_probe_target(bytes_per_second);
    }

    pub fn probe_target(&self) -> u64 {
        self.conn.bandwidth_probe.target()
    }

    // ---- The end of a session

    /// As `Conn::quiesce_poll`, but in the order of the IDs.
    pub fn quiesce(&mut self, code: VarInt, keep: &[VarInt]) -> Result<bool, Fail> {
        if self.conn.error().is_some() {
            return Err(Fail::ConnectionLost);
        }
        let code = code.inner();
        let conn = &mut self.conn;
        conn.streams.begin_quiesce(code);
        let keep = ids(keep);
        let mut sending = conn.streams.sending(&keep);
        sending.sort();
        let mut unacked = false;
        for &id in &sending {
            unacked |= conn.streams.stop_for_writer(id, code);
        }
        let ended = self.waiter(Wake::Ended);
        if unacked {
            self.conn.streams.waits.register_ended(&ended);
            return Ok(false);
        }
        self.conn
            .reset_quiesced(sending.iter().map(|&id| (id, code)).collect());
        if !self.ask_to_stop(code, &keep) && sending.is_empty() {
            return Ok(true);
        }
        self.conn.streams.waits.register_ended(&ended);
        for uni in [true, false] {
            let accept = self.waiter(Wake::Accept(uni));
            self.conn.streams.waits.register_accept(dir(uni), &accept);
        }
        Ok(false)
    }

    /// `kuic` asks in the order of a hash map.
    fn ask_to_stop(
        &mut self,
        code: varint::VarInt,
        keep: &rustc_hash::FxHashSet<StreamId>,
    ) -> bool {
        let pending = &mut self.conn.spaces.data.pending;
        let before = pending.stop_sending.len();
        let open = self.conn.streams.quiesce(pending, code, keep);
        pending.stop_sending[before..].sort_by_key(|frame| frame.id);
        open
    }

    /// As `Conn::quiesce_abandon`, but in the order of the IDs.
    pub fn abandon_quiesce(&mut self, code: VarInt, keep: &[VarInt]) {
        let code = code.inner();
        self.conn.streams.begin_quiesce(code);
        let mut quiesced = self.conn.streams.quiesced();
        quiesced.sort_by_key(|&(id, _)| id);
        self.conn.reset_quiesced(quiesced);
        self.ask_to_stop(code, &ids(keep));
    }

    pub fn discard_unread(&mut self) {
        self.conn.discard_unread();
    }

    // ---- Streams that we send on

    pub fn open(
        &mut self,
        uni: bool,
        group: Option<u64>,
        priority: i64,
    ) -> Result<Option<VarInt>, Fail> {
        let waiter = self.waiter(Wake::Open(uni));
        let group = group.map(|group| &self.groups[&group]);
        let options = send::Options { group, priority };
        let opened = self.conn.streams().poll_open(&waiter, dir(uni), options);
        started(opened)
    }

    pub fn accept(&mut self, uni: bool) -> Result<Option<VarInt>, Fail> {
        let waiter = self.waiter(Wake::Accept(uni));
        started(self.conn.streams().poll_accept(&waiter, dir(uni)))
    }

    pub fn write(&mut self, id: VarInt, mut bytes: &[u8]) -> Result<Option<usize>, Fail> {
        let waiter = self.waiter(Wake::Write(id.0));
        let mut stream = self.conn.send_stream(id.id());
        Ok(ready(stream.poll_write(&waiter, &mut bytes)).transpose()?)
    }

    pub fn finish(&mut self, id: VarInt) -> Result<(), Fail> {
        Ok(self.conn.send_stream(id.id()).finish()?)
    }

    pub fn reset(&mut self, id: VarInt, keep: u64, code: VarInt) -> Result<(), Fail> {
        let mut stream = self.conn.send_stream(id.id());
        let offset = written(&stream, keep);
        Ok(stream.reset_at(offset, code.inner())?)
    }

    pub fn resets_at(&self) -> bool {
        self.conn.reset_stream_at()
    }

    pub fn ended(&mut self, id: VarInt) -> Result<Option<End>, Fail> {
        let waiter = self.waiter(Wake::End(id.0));
        let end = ready(self.conn.send_stream(id.id()).poll_end(&waiter)).transpose()?;
        Ok(end.map(|end| match end {
            send::End::Finished => End::Finished,
            send::End::Stopped(code) => End::Stopped(outer(code)),
            send::End::Reset(code) => End::Reset(outer(code)),
        }))
    }

    pub fn has_acked(&mut self, id: VarInt, offset: u64) -> Result<bool, Fail> {
        let waiter = self.waiter(Wake::Acked(id.0));
        let mut stream = self.conn.send_stream(id.id());
        let offset = written(&stream, offset);
        let acked = ready(stream.poll_acked(&waiter, offset)).transpose()?;
        Ok(acked.is_some())
    }

    pub fn progress(&self, id: VarInt) -> Progress {
        let (offset, acked, sent) = self.conn.streams.progress(id.id());
        Progress {
            offset,
            acked,
            sent,
        }
    }

    pub fn observe_acks(&mut self, id: VarInt, offset: u64) -> Option<Report> {
        let reports = self.reports.clone();
        let id = id.0;
        let mut stream = self.conn.send_stream(VarInt(id).id());
        let before = written(&stream, offset);
        stream.observe_acks(
            before,
            Box::new(move |unsent, unacked| {
                let report = Report {
                    id,
                    offset,
                    unsent,
                    unacked,
                };
                reports.lock().unwrap().insert((ACKS.get(), id), report);
            }),
        );
        // It tells how things stand at once.
        self.reports.lock().unwrap().remove(&(ACKS.get(), id))
    }

    pub fn release(&mut self, id: VarInt) {
        self.conn.send_stream(id.id()).release();
    }

    pub fn set_priority(&mut self, id: VarInt, priority: i64) -> Result<(), Fail> {
        Ok(self.conn.send_stream(id.id()).set_priority(priority)?)
    }

    pub fn open_group(&mut self, priority: i64) -> Option<u64> {
        self.opened += 1;
        let group = self.conn.send_groups().open(priority);
        self.groups.insert(self.opened, group);
        Some(self.opened)
    }

    pub fn close_group(&mut self, group: u64) {
        if let Some(group) = self.groups.remove(&group) {
            self.conn.send_groups().close(group);
        }
    }

    pub fn set_group_priority(&mut self, group: u64, priority: i64) {
        let group = &self.groups[&group];
        self.conn.send_groups().set_priority(group, priority);
    }

    pub fn set_group(&mut self, id: VarInt, group: Option<u64>) -> Result<(), Fail> {
        let group = group.map(|group| &self.groups[&group]);
        Ok(self.conn.send_stream(id.id()).set_group(group)?)
    }

    // ---- Streams that the peer sends on

    pub fn lease(&mut self, id: VarInt, want: u64) -> Result<Option<Lease>, Fail> {
        // `kuic` panics if the last one is still out.
        self.restore(id, 0, None);
        let waiter = self.waiter(Wake::Read(id.0));
        let want = usize::try_from(want).unwrap();
        let Some(lease) = ready(self.conn.recv_stream(id.id()).poll_lease(&waiter, want)) else {
            return Ok(None);
        };
        let lease = lease?;
        let result = Lease {
            len: lease.chunks().map(<[u8]>::len).sum(),
            fin: lease.is_fin(),
        };
        let mut bytes = Vec::new();
        if lease.chunks().nth(1).is_some() {
            lease.chunks().for_each(|it| bytes.extend_from_slice(it));
        }
        self.leases.insert(id.0, (lease, bytes));
        Ok(Some(result))
    }

    pub fn leased(&self, id: VarInt) -> &[u8] {
        match self.leases.get(&id.0) {
            Some((lease, bytes)) if bytes.is_empty() => lease.chunks().next().unwrap_or_default(),
            Some((_, bytes)) => bytes,
            None => &[],
        }
    }

    fn hand_back(&mut self, id: VarInt, read: usize, window: Option<u64>) -> Option<recv::Lease> {
        let (mut lease, _) = self.leases.remove(&id.0)?;
        bytes::Buf::advance(&mut lease, read);
        if let Some(window) = window {
            lease.set_window(window);
        }
        Some(lease)
    }

    pub fn restore(&mut self, id: VarInt, read: usize, window: Option<u64>) {
        if let Some(lease) = self.hand_back(id, read, window) {
            self.conn.recv_stream(id.id()).restore(lease);
        }
    }

    pub fn give_back(&mut self, id: VarInt, read: usize, window: Option<u64>) {
        if let Some(lease) = self.hand_back(id, read, window) {
            self.conn.recv_stream(id.id()).release(lease);
        }
    }

    pub fn stop(&mut self, id: VarInt, code: VarInt) -> Result<(), Fail> {
        self.conn.recv_stream(id.id()).stop(code.inner())?;
        // What it had at hand is gone.
        self.leases.remove(&id.0);
        Ok(())
    }

    pub fn received_reset(&mut self, id: VarInt) -> Result<Option<VarInt>, Fail> {
        let waiter = self.waiter(Wake::Read(id.0));
        let mut stream = self.conn.recv_stream(id.id());
        let code = ready(stream.poll_received_reset(&waiter)).transpose()?;
        Ok(code.map(outer))
    }

    pub fn set_stream_window(&mut self, id: VarInt, window: u64) -> u64 {
        self.conn.recv_stream(id.id()).set_window(window)
    }

    pub fn set_read_priority(&mut self, id: VarInt, priority: i64) {
        self.conn.recv_stream(id.id()).set_priority(priority);
    }

    // ---- Datagrams

    pub fn max_datagram_size(&mut self) -> Option<usize> {
        self.conn.datagrams().max_size()
    }

    pub fn send_datagram(
        &mut self,
        bytes: Vec<u8>,
        group: Option<u64>,
        priority: i64,
    ) -> Result<(), Fail> {
        let group = group.map(|group| &self.groups[&group]);
        let options = send::Options { group, priority };
        Ok(self.conn.datagrams().send(Bytes::from(bytes), options)?)
    }

    pub fn receive_datagram(&mut self) -> Result<Option<Vec<u8>>, Fail> {
        let waiter = self.waiter(Wake::Datagram);
        match self.conn.datagrams().poll_recv(&waiter) {
            Poll::Ready(Ok(bytes)) => Ok(Some(bytes.to_vec())),
            Poll::Ready(Err(_)) => Err(Fail::ConnectionLost),
            Poll::Pending => Ok(None),
        }
    }
}

/// This offset, or the end of what was written. `kuic` has no other ones.
fn written(stream: &send::Stream<'_>, offset: u64) -> send::Offset {
    let end = stream.offset();
    end.rewind(offset.min(end.into()))
}

fn ids(keep: &[VarInt]) -> rustc_hash::FxHashSet<StreamId> {
    keep.iter().map(|id| id.id()).collect()
}

fn started<E>(opened: Poll<Result<StreamId, E>>) -> Result<Option<VarInt>, Fail> {
    match opened {
        Poll::Ready(Ok(id)) => Ok(Some(outer(id.into()))),
        Poll::Ready(Err(_)) => Err(Fail::ConnectionLost),
        Poll::Pending => Ok(None),
    }
}

fn udp(from: &super::UdpStats) -> Udp {
    Udp {
        datagrams: from.datagrams,
        bytes: from.bytes,
        ios: from.ios,
    }
}

macro_rules! frames {
    ($it:ident: $($name:ident)*) => {
        Frames { $($name: $it.$name,)* }
    };
}

fn frames(it: &super::FrameStats) -> Frames {
    frames! {
        it: acks ack_frequency crypto connection_close data_blocked datagram handshake_done immediate_ack max_data max_stream_data
        max_streams_bidi max_streams_uni new_connection_id new_token observed_address path_challenge path_response ping reset_stream
        retire_connection_id stream_data_blocked streams_blocked_bidi streams_blocked_uni stop_sending stream
    }
}
