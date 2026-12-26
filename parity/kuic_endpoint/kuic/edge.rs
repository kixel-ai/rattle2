//! `kuic`'s own endpoint and token cache, by the names that `rattle/kuic_endpoint` has for the port.
//!
//! It is a part of `kuic`'s `endpoint`, and calls that as a driver would. The connections that it makes are never driven.

use std::{
    cell::{Cell, RefCell},
    collections::BTreeMap,
    convert::Infallible,
    net::{Ipv4Addr, Ipv6Addr, SocketAddrV4, SocketAddrV6},
    num::NonZeroU8,
    sync::{Mutex, OnceLock},
    time::Duration,
};

use siphasher::sip::SipHasher24;

use rand::Rng as _;

use super::*;
use crate::{
    HashedConnectionIdGenerator, InvalidCid, RandomConnectionIdGenerator, TokenLog,
    TokenMemoryCache, TokenReuseError, TokenStore, TransportErrorCode, UNIX_EPOCH, Wall,
    connection_types::{Address, Arrived, Id, Ip, Preferred, Says, Start},
    crypto::{CryptoError, Session},
    toy::{Draw, Toy},
    toys::{Tls, retry_tag},
    types::{
        Attempt, Begun, Datagram, Fault, Ids, NoAccept, NoDial, OVERHEAD, Refused,
        Server as ServerSettings, Settings, Sizes, Taken,
    },
    varint,
};

// ---- What `kuic` calls instead of the clock and what is random

thread_local! {
    static DRAW: RefCell<Draw> = const { RefCell::new(Draw(0)) };
    static WALL: Cell<u64> = const { Cell::new(0) };
}

/// Every random number of the endpoint and its connection IDs, as `rattle/kuic_endpoint/src/ids.rt` draws them.
#[derive(Debug)]
pub(crate) struct Rng;

impl rand::TryRng for Rng {
    type Error = Infallible;

    fn try_next_u32(&mut self) -> Result<u32, Infallible> {
        Ok(self.try_next_u64()? as u32)
    }

    fn try_next_u64(&mut self) -> Result<u64, Infallible> {
        Ok(DRAW.with_borrow_mut(Draw::next))
    }

    fn try_fill_bytes(&mut self, out: &mut [u8]) -> Result<(), Infallible> {
        for part in out.chunks_mut(8) {
            part.copy_from_slice(&self.try_next_u64()?.to_le_bytes()[..part.len()]);
        }
        Ok(())
    }
}

pub(super) fn range(start: usize, end: usize) -> usize {
    start + (Rng.next_u64() % (end - start) as u64) as usize
}

/// The port draws 20 bytes for an ID of any length.
pub(crate) fn fill_id(out: &mut [u8]) {
    let mut bytes = [0; 20];
    Rng.fill_bytes(&mut bytes);
    out.copy_from_slice(&bytes[..out.len()]);
}

/// The port scales 32 bits.
pub(crate) fn stride(end: u32) -> u32 {
    ((u64::from(Rng.next_u64() as u32) * u64::from(end)) >> 32) as u32
}

pub(crate) fn wall() -> Wall {
    UNIX_EPOCH
        .checked_add(Duration::from_nanos(WALL.get()))
        .unwrap()
}

/// Which slot an address has, by the key that the port draws, and the bytes that it hashes.
pub(super) fn slot(key: (u64, u64), source: IpAddr) -> usize {
    let mut bytes = vec![if source.is_ipv4() { 4 } else { 6 }];
    match source {
        IpAddr::V4(ip) => bytes.extend(ip.octets()),
        IpAddr::V6(ip) => bytes.extend(ip.octets()),
    }
    (SipHasher24::new_with_keys(key.0, key.1).hash(&bytes) % 256) as usize
}

pub(super) fn buffered_size(datagram_len: usize) -> u64 {
    datagram_len as u64 + OVERHEAD
}

// ---- Keys that hide nothing

struct ToyServer;

impl crypto::ServerConfig for ToyServer {
    fn initial_keys(&self, _: Version, dst_cid: ConnectionId) -> Option<Keys> {
        Some(Tls(Toy::new(false, vec![], u64::MAX, u64::MAX)).initial_keys(dst_cid, Side::Server))
    }

    fn retry_tag(&self, _: Version, dst_cid: ConnectionId, packet: &[u8]) -> [u8; 16] {
        retry_tag(&dst_cid, packet)
    }

    fn start_session(
        self: Arc<Self>,
        _: Version,
        _: &TransportParameters,
    ) -> Result<Box<dyn Session>, TransportError> {
        Ok(Box::new(Tls(Toy::new(false, vec![], 1, 1))))
    }

    fn multipath(&self) -> bool {
        true
    }
}

struct ToyClient;

impl crypto::ClientConfig for ToyClient {
    fn start_session(
        self: Arc<Self>,
        _: Version,
        _: &str,
        _: &TransportParameters,
    ) -> Result<Box<dyn Session>, ConnectError> {
        Ok(Box::new(Tls(Toy::new(true, vec![], 1, 1))))
    }

    fn multipath(&self) -> bool {
        true
    }
}

/// A token ends with its nonce, which `Token::encode` adds once more.
struct TokenKey;
struct Seal([u8; 16]);

impl crypto::HandshakeTokenKey for TokenKey {
    fn aead_from_hkdf(&self, nonce: &[u8]) -> Box<dyn crypto::AeadKey> {
        Box::new(Seal(nonce.try_into().unwrap()))
    }
}

impl crypto::AeadKey for Seal {
    fn seal(&self, data: &mut Vec<u8>, _: &[u8]) -> Result<(), CryptoError> {
        data.extend(self.0);
        Ok(())
    }

    fn open<'a>(&self, data: &'a mut [u8], _: &[u8]) -> Result<&'a mut [u8], CryptoError> {
        let (data, tag) = data.split_last_chunk_mut::<16>().ok_or(CryptoError)?;
        if *tag == self.0 {
            Ok(data)
        } else {
            Err(CryptoError)
        }
    }
}

/// Signs a text with its start.
struct Sign;

impl crypto::HmacKey for Sign {
    fn sign(&self, data: &[u8], out: &mut [u8]) {
        out.fill(7);
        let len = data.len().min(out.len());
        out[..len].copy_from_slice(&data[..len]);
    }

    fn signature_len(&self) -> usize {
        32
    }
}

/// Which tokens were used, without the mistakes of a Bloom filter.
#[derive(Default)]
struct Log(Mutex<Vec<u128>>);

impl TokenLog for Log {
    fn check_and_insert(&self, nonce: u128, _: Wall, _: Duration) -> Result<(), TokenReuseError> {
        let mut used = self.0.lock().unwrap();
        if used.contains(&nonce) {
            return Err(TokenReuseError);
        }
        used.push(nonce);
        Ok(())
    }
}

/// `kuic`'s generator, with the lifetime that only its own tests can set.
struct Generator<T> {
    it: T,
    lifetime: Option<Duration>,
}

impl<T: ConnectionIdGenerator> ConnectionIdGenerator for Generator<T> {
    fn generate_cid(&mut self) -> ConnectionId {
        self.it.generate_cid()
    }

    fn validate(&self, cid: ConnectionId) -> Result<(), InvalidCid> {
        self.it.validate(cid)
    }

    fn cid_len(&self) -> usize {
        self.it.cid_len()
    }

    fn entropy_bits(&self) -> u32 {
        self.it.entropy_bits()
    }

    fn cid_lifetime(&self) -> Option<Duration> {
        self.lifetime
    }
}

// ---- Numbers and addresses

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct VarInt(u64);

impl VarInt {
    pub fn new(number: u64) -> Option<Self> {
        (number < 1 << 62).then_some(Self(number))
    }

    pub fn from_u32(number: u32) -> Self {
        Self(number.into())
    }

    fn inner(self) -> varint::VarInt {
        varint::VarInt::from_u64(self.0).unwrap()
    }
}

fn instant(now: u64) -> Instant {
    Instant::ZERO
        .checked_add(Duration::from_nanos(now))
        .unwrap()
}

fn nanos(duration: Duration) -> u64 {
    u64::try_from(duration.as_nanos()).unwrap()
}

fn time(at: Instant) -> u64 {
    nanos(at.duration_since(Instant::ZERO))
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

fn socket(from: Address) -> SocketAddr {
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

// ---- Settings

pub fn settings(ids: Ids) -> Settings {
    let it = Config::default();
    assert!(it.reset_secret.is_none() && it.min_reset_interval.is_none());
    let (resolved, _) = it.resolve().unwrap();
    Settings {
        ids,
        max_paths: None,
        id_lifetime: None,
        max_udp_payload: it.max_udp_payload_size,
        grease: it.grease_quic_bit,
        reset_interval: nanos(resolved.min_reset_interval),
        server: None,
    }
}

/// Its keys take a while to make, and nothing here uses them.
fn server_config() -> server::Config {
    static CONFIG: OnceLock<server::Config> = OnceLock::new();
    CONFIG
        .get_or_init(|| server::Config::from_crypto(Arc::new(ToyServer)))
        .clone()
}

pub fn server_settings() -> ServerSettings {
    let it = server_config();
    ServerSettings {
        may_move: it.migration,
        prefers_v4: it
            .preferred_address_v4
            .map(|at| (at.ip().octets(), at.port())),
        prefers_v6: it
            .preferred_address_v6
            .map(|at| (at.ip().octets(), at.port())),
        retry_lifetime: nanos(it.retry_token_lifetime),
        token_lifetime: nanos(it.validation_token.lifetime),
        tokens: it.validation_token.sent,
        handshake_timeout: nanos(it.transport.handshake_timeout),
        max_attempts: it.max_incoming,
        attempt_buffer: it.incoming_buffer_size,
        total_buffer: it.incoming_buffer_size_total,
    }
}

fn server(from: &ServerSettings, max_paths: Option<u8>) -> server::Config {
    let mut it = server_config();
    it.transport.max_paths = max_paths.and_then(NonZeroU8::new);
    it.token_key = Some(Arc::new(TokenKey));
    it.migration = from.may_move;
    it.preferred_address_v4 = from
        .prefers_v4
        .map(|(ip, port)| SocketAddrV4::new(ip.into(), port));
    it.preferred_address_v6 = from
        .prefers_v6
        .map(|(ip, port)| SocketAddrV6::new(ip.into(), port, 0, 0));
    it.retry_token_lifetime = Duration::from_nanos(from.retry_lifetime);
    it.validation_token.lifetime = Duration::from_nanos(from.token_lifetime);
    it.validation_token.sent = from.tokens;
    it.validation_token.log = Arc::new(Log::default());
    it.transport.handshake_timeout = Duration::from_nanos(from.handshake_timeout);
    it.max_incoming = from.max_attempts;
    it.incoming_buffer_size = from.attempt_buffer;
    it.incoming_buffer_size_total = from.total_buffer;
    it
}

fn generator(from: Ids, lifetime: Option<Duration>) -> Box<dyn ConnectionIdGenerator> {
    match from {
        Ids::Random { len, shard } => {
            let mut it = RandomConnectionIdGenerator::new(len);
            if let Some(shard) = shard {
                it.set_shard(shard.index, shard.count);
                it.set_generations(shard.generations);
            }
            Box::new(Generator { it, lifetime })
        }
        Ids::Keyed { key, legacy } => Box::new(Generator {
            it: HashedConnectionIdGenerator::from_sip_key(key, legacy),
            lifetime,
        }),
    }
}

pub fn issue_insecure(at: Ip, wall: u64, nonce: u128) -> Vec<u8> {
    let payload = TokenPayload::Validation {
        ip: ip(at),
        issued: UNIX_EPOCH.checked_add(Duration::from_nanos(wall)).unwrap(),
    };
    Token::with_nonce(payload, nonce).encode(&TokenKey)
}

// ---- The endpoint

/// What the caller of `kuic` holds of an attempt.
enum State {
    New(Incoming),
    Accepted(Accepting),
    /// Only while it changes.
    Gone,
}

struct Trying {
    state: State,
    /// Where `kuic` keeps its datagrams.
    slot: usize,
    first: Datagram,
    /// Those that `kuic` kept since.
    later: Vec<Datagram>,
}

pub struct Endpoint {
    it: super::Endpoint,
    max_paths: Option<u8>,
    /// `kuic` uses its numbers again, and the port doesn't.
    next: u64,
    tries: BTreeMap<u64, Trying>,
    live: BTreeMap<u64, ConnectionHandle>,
}

fn sent(out: &[u8], transmit: &Transmit, remote: SocketAddr, local_ip: Option<IpAddr>) {
    assert_eq!(transmit.size, out.len());
    assert_eq!(transmit.remote, remote);
    assert_eq!(transmit.local_ip, local_ip);
    assert!(transmit.ecn.is_none() && transmit.segment_size.is_none());
}

impl Endpoint {
    pub fn insecure(from: &Settings, seed: u64) -> Result<Self, Refused> {
        let (ids, lifetime) = (from.ids, from.id_lifetime.map(Duration::from_nanos));
        let config = Config {
            server: from.server.as_ref().map(|it| server(it, from.max_paths)),
            cid_generator: Some(Arc::new(move || generator(ids, lifetime))),
            max_udp_payload_size: from.max_udp_payload,
            grease_quic_bit: from.grease,
            min_reset_interval: Some(Duration::from_nanos(from.reset_interval)),
            ..Config::default()
        };
        DRAW.set(Draw(seed));
        // The port seeds its table of names first.
        Rng.next_u64();
        Rng.next_u64();
        let mut it = match super::Endpoint::new(config, true) {
            Ok(it) => it,
            Err(ConfigError::MaxUdpPayloadSize) => return Err(Refused::MaxUdpPayload),
            Err(ConfigError::Multipath) => return Err(Refused::MaxPaths),
            Err(error) => panic!("no such setting: {error}"),
        };
        it.config.reset_key = Arc::new(Sign);
        // `kuic` refuses none at all by its type. Paths without IDs it refuses here for a server, and for a client once it dials.
        let has_ids = it.local_cid_generator.cid_len() > 0;
        if from.max_paths == Some(0) || from.max_paths.is_some() && !has_ids {
            return Err(Refused::MaxPaths);
        }
        Ok(Self {
            it,
            max_paths: from.max_paths,
            next: 0,
            tries: BTreeMap::new(),
            live: BTreeMap::new(),
        })
    }

    fn begin(&mut self) -> u64 {
        self.next += 1;
        self.next - 1
    }

    pub fn sizes(&self) -> Sizes {
        let (connections, attempts) = (self.it.connections.len(), self.it.incoming_buffers.len());
        assert_eq!((connections, attempts), (self.live.len(), self.tries.len()));
        let paths = self.it.other_paths.values().map(|it| it.len()).sum();
        Sizes {
            connections,
            attempts,
            paths,
            owners: connections + attempts + paths,
            names: 0,
            buffered: self.it.all_incoming_buffers_total_bytes,
        }
    }

    pub fn handle(
        &mut self,
        datagram: &[u8],
        arrived: &Arrived,
        wall: u64,
        out: &mut Vec<u8>,
    ) -> Taken {
        WALL.set(wall);
        let (remote, local_ip) = (socket(arrived.remote), arrived.local.map(ip));
        let received = Received {
            remote,
            local_ip,
            ecn: None,
            data: BytesMut::from(datagram),
            arrival: None,
        };
        let copy = || Datagram {
            bytes: datagram.to_vec(),
            arrived: *arrived,
        };
        match self.it.handle(instant(arrived.at), received, out) {
            None => {
                for trying in self.tries.values_mut() {
                    let kept = self.it.incoming_buffers[trying.slot].datagrams.len();
                    if kept > trying.later.len() {
                        trying.later.push(copy());
                    }
                    assert_eq!(kept, trying.later.len());
                }
                Taken::Nothing
            }
            Some(DatagramEvent::ConnectionEvent(ch, event)) => {
                let live = self.live.iter().find(|it| *it.1 == ch);
                let path = match event.0 {
                    ConnectionEventInner::Datagram(_) => PathId::ZERO,
                    ConnectionEventInner::Other(it) => match *it {
                        OtherEvent::PathDatagram(it) => it.path,
                        _ => unreachable!(),
                    },
                };
                Taken::Connection(*live.expect("a connection that is there").0, path.0)
            }
            Some(DatagramEvent::NewConnection(incoming)) => {
                let id = self.begin();
                let trying = Trying {
                    slot: incoming.incoming_idx,
                    state: State::New(incoming),
                    first: copy(),
                    later: Vec::new(),
                };
                self.tries.insert(id, trying);
                Taken::Attempt(id)
            }
            Some(DatagramEvent::Response(transmit)) => {
                sent(out, &transmit, remote, local_ip);
                Taken::Answer
            }
        }
    }

    pub fn is_reset(&self, remote: Address, datagram: &[u8]) -> bool {
        self.it.is_stateless_reset(socket(remote), datagram)
    }

    pub fn attempt(&self, id: u64) -> Option<Attempt> {
        let trying = self.tries.get(&id)?;
        Some(match &trying.state {
            State::New(it) => Attempt {
                remote: address(it.remote_address()),
                local: it.local_ip().map(own_ip),
                since: time(it.received_at),
                is_validated: it.remote_address_validated(),
                may_retry: it.may_retry(),
            },
            State::Accepted(it) => Attempt {
                remote: address(it.args.remote),
                local: it.args.local_ip.map(own_ip),
                since: time(it.args.now),
                is_validated: it.args.side_args.path_validated(),
                may_retry: false,
            },
            State::Gone => unreachable!(),
        })
    }

    /// Takes one that wasn't accepted.
    fn take_new(&mut self, id: u64) -> Option<Incoming> {
        match self.tries.get(&id)?.state {
            State::New(_) => {}
            _ => return None,
        }
        match self.tries.remove(&id)?.state {
            State::New(it) => Some(it),
            _ => unreachable!(),
        }
    }

    pub fn accept(
        &mut self,
        id: u64,
        now: u64,
        out: &mut Vec<u8>,
    ) -> Result<(Begun, Datagram), NoAccept> {
        let trying = self.tries.get_mut(&id).ok_or(NoAccept::Unknown)?;
        let incoming = match std::mem::replace(&mut trying.state, State::Gone) {
            State::New(it) => it,
            other => {
                trying.state = other;
                return Err(NoAccept::Unknown);
            }
        };
        let token = incoming.packet.header.token.to_vec();
        let addresses = incoming.addresses;
        let accepting = match self.it.start_accept(incoming, instant(now), out) {
            Ok(it) => it,
            Err(error) => {
                self.tries.remove(&id);
                return Err(match error.cause {
                    ConnectionError::TimedOut => {
                        assert!(error.response.is_none());
                        NoAccept::TimedOut
                    }
                    ConnectionError::CidsExhausted => {
                        let response = error.response.unwrap();
                        sent(out, &response, addresses.remote, addresses.local_ip);
                        NoAccept::NoIds
                    }
                    cause => panic!("{cause}"),
                });
            }
        };
        let (args, params) = (&accepting.args, &accepting.params);
        let SideArgs::Server {
            server_config,
            pref_addr_cid,
            path_validated,
        } = &args.side_args
        else {
            unreachable!()
        };
        let start = Start {
            now: time(args.now),
            is_server: true,
            version: args.version.wire(),
            initial: args.init_cid.to_vec(),
            ours: args.loc_cid.to_vec(),
            prefers: pref_addr_cid.is_some(),
            lifetime: args.local_cid_lifetime.map(nanos),
            theirs: args.rem_cid.to_vec(),
            remote: address(args.remote),
            local: args.local_ip.map(own_ip),
            token,
            is_validated: *path_validated,
            may_move: server_config.migration,
            grease: args.grease_quic_bit,
            tokens: server_config.validation_token.sent,
        };
        let says = Says {
            is_server: true,
            ours: params.initial_src_cid.unwrap().to_vec(),
            max_udp_payload: params.max_udp_payload_size.into_inner() as u16,
            grease: params.grease_quic_bit,
            may_move: !params.disable_active_migration,
            first: params.original_dst_cid.map(|it| it.to_vec()),
            retry: params.retry_src_cid.map(|it| it.to_vec()),
            reset_token: params
                .stateless_reset_token
                .map(|it| it[..].try_into().unwrap()),
            prefers: params.preferred_address.map(|it| Preferred {
                v4: it.address_v4.map(|at| (at.ip().octets(), at.port())),
                v6: it.address_v6.map(|at| (at.ip().octets(), at.port())),
                id: it.connection_id.to_vec(),
                reset_token: it.stateless_reset_token[..].try_into().unwrap(),
            }),
        };
        let max_paths = params.initial_max_path_id.map(|it| it.0 as u8 + 1);
        let trying = self.tries.get_mut(&id).unwrap();
        trying.state = State::Accepted(accepting);
        Ok((
            Begun {
                id,
                max_paths,
                start,
                says,
            },
            trying.first.clone(),
        ))
    }

    /// As [`Accepting::accept`], but for the first datagram, which the script doesn't give to anyone.
    fn finish(
        &mut self,
        id: u64,
        failed: Option<ConnectionError>,
        out: &mut Vec<u8>,
    ) -> Result<Vec<Datagram>, Box<AcceptError>> {
        let trying = self.tries.remove(&id).unwrap();
        let State::Accepted(accepting) = trying.state else {
            unreachable!()
        };
        let Accepting {
            incoming_idx,
            crypto,
            server_crypto,
            params,
            args,
            guard,
            ..
        } = accepting;
        let accepted = Accepted {
            incoming_idx,
            init_cid: args.init_cid,
            loc_cid: args.loc_cid,
            pref_addr_cid: args.side_args.pref_addr_cid(),
            addresses: FourTuple {
                remote: args.remote,
                local_ip: args.local_ip,
            },
            version: args.version,
            src_cid: args.rem_cid,
            crypto,
            result: match failed {
                Some(error) => Err(error),
                None => {
                    let tls = server_crypto.start_session(args.version, &params).unwrap();
                    Ok(Box::new(Connection::new(tls, args)))
                }
            },
            guard,
        };
        // No connection is to read what the script made up.
        self.it.incoming_buffers[incoming_idx].datagrams.clear();
        let (ch, _) = self.it.finish_accept(accepted, out)?;
        self.live.insert(id, ch);
        Ok(trying.later)
    }

    pub fn confirm(&mut self, id: u64) -> Option<Vec<Datagram>> {
        match self.tries.get(&id)?.state {
            State::Accepted(_) => Some(self.finish(id, None, &mut Vec::new()).unwrap()),
            _ => None,
        }
    }

    fn end_with(&mut self, id: u64, error: TransportError, out: &mut Vec<u8>) -> bool {
        let Some(trying) = self.tries.get(&id) else {
            return false;
        };
        let addresses = match &trying.state {
            State::New(it) => it.addresses,
            State::Accepted(it) => FourTuple {
                remote: it.args.remote,
                local_ip: it.args.local_ip,
            },
            State::Gone => unreachable!(),
        };
        let transmit = match self.take_new(id) {
            Some(it) if error == TransportError::CONNECTION_REFUSED("") => self.it.refuse(it, out),
            Some(it) => {
                let (version, theirs) = (it.version, it.packet.header.src_cid);
                let transmit = self
                    .it
                    .initial_close(version, addresses, &it.crypto, theirs, error, out);
                self.it.ignore(it);
                transmit
            }
            None => {
                let Err(error) = self.finish(id, Some(error.into()), out) else {
                    unreachable!()
                };
                error.response.unwrap()
            }
        };
        sent(out, &transmit, addresses.remote, addresses.local_ip);
        true
    }

    pub fn fail(&mut self, id: u64, fault: &Fault, out: &mut Vec<u8>) -> bool {
        let code = TransportErrorCode::from_varint(fault.code.inner());
        let mut error = TransportError::new(code, fault.reason.clone());
        error.frame = fault.frame.map(|it| frame::FrameType::from_number(it.0));
        self.end_with(id, error, out)
    }

    pub fn refuse(&mut self, id: u64, out: &mut Vec<u8>) -> bool {
        self.end_with(id, TransportError::CONNECTION_REFUSED(""), out)
    }

    pub fn retry(&mut self, id: u64, wall: u64, out: &mut Vec<u8>) -> bool {
        WALL.set(wall);
        if !self.attempt(id).is_some_and(|it| it.may_retry) {
            // `kuic` says so too, and gives the attempt back.
            if let Some(trying) = self.tries.get_mut(&id) {
                trying.state = match std::mem::replace(&mut trying.state, State::Gone) {
                    State::New(it) => {
                        State::New(self.it.retry(it, out).unwrap_err().into_incoming())
                    }
                    other => other,
                };
            }
            return false;
        }
        let it = self.take_new(id).unwrap();
        let addresses = it.addresses;
        let transmit = self.it.retry(it, out).unwrap();
        sent(out, &transmit, addresses.remote, addresses.local_ip);
        true
    }

    pub fn ignore(&mut self, id: u64) -> bool {
        if !self.tries.contains_key(&id) {
            return false;
        }
        match self.take_new(id) {
            Some(it) => self.it.ignore(it),
            None => {
                let ended = self.finish(id, Some(ConnectionError::TimedOut), &mut Vec::new());
                assert!(ended.err().unwrap().response.is_none());
            }
        }
        true
    }

    pub fn dial(&mut self, remote: Address, now: u64) -> Result<Begun, NoDial> {
        let was_scarce = self.it.cids_exhausted();
        let initial = Arc::new(Mutex::new(ConnectionId::new(&[])));
        let mut config = client::Config::from_crypto(Arc::new(ToyClient));
        config.transport.max_paths = self.max_paths.and_then(NonZeroU8::new);
        let max_paths = config.transport.max_paths.map(NonZeroU8::get);
        let chosen = initial.clone();
        config.initial_dst_cid_provider = Arc::new(move || {
            let mut bytes = [0; 20];
            Rng.fill_bytes(&mut bytes);
            let id = ConnectionId::new(&bytes);
            *chosen.lock().unwrap() = id;
            id
        });
        let dial = Dial {
            config: &config,
            remote: socket(remote),
            server_name: "server",
        };
        let ch = match self.it.connect(instant(now), dial) {
            Ok((ch, _)) => ch,
            Err(ConnectError::CidsExhausted) => {
                // The port numbered it by then.
                if !was_scarce {
                    self.begin();
                }
                return Err(NoDial::NoIds);
            }
            Err(ConnectError::InvalidRemoteAddress(_)) => return Err(NoDial::Address),
            Err(error) => panic!("{error}"),
        };
        let id = self.begin();
        self.live.insert(id, ch);
        let ours = self.it.connections[ch].zero.loc_cids[&0].to_vec();
        let initial = initial.lock().unwrap().to_vec();
        let (max_udp_payload, grease) = (
            self.it.config.max_udp_payload_size.into_inner() as u16,
            self.it.config.grease_quic_bit,
        );
        let start = Start {
            now,
            is_server: false,
            version: config.version.wire(),
            initial: initial.clone(),
            ours: ours.clone(),
            prefers: false,
            lifetime: self.it.local_cid_generator.cid_lifetime().map(nanos),
            theirs: initial,
            remote,
            local: None,
            token: Vec::new(),
            is_validated: false,
            may_move: true,
            grease,
            tokens: 0,
        };
        let says = Says {
            is_server: false,
            ours,
            max_udp_payload,
            grease,
            may_move: true,
            first: None,
            retry: None,
            reset_token: None,
            prefers: None,
        };
        Ok(Begun {
            id,
            max_paths,
            start,
            says,
        })
    }

    /// Has `kuic` do its part of an event. The port numbers each path beside path 0 as it does connections, once it keeps something of it.
    fn tell(&mut self, ch: ConnectionHandle, event: EndpointEventInner) -> Option<ConnectionEvent> {
        let count = |it: &super::Endpoint| it.other_paths.get(&ch).map_or(0, |it| it.len());
        let before = count(&self.it);
        let answer = self.it.handle_event(ch, EndpointEvent(event));
        if count(&self.it) > before {
            self.begin();
        }
        answer
    }

    pub fn new_ids(&mut self, id: u64, path: u32, count: u32) -> Vec<Id> {
        let Some(&ch) = self.live.get(&id) else {
            return Vec::new();
        };
        // A connection asks for none then.
        if self.it.local_cid_generator.cid_len() == 0 {
            return Vec::new();
        }
        let event = EndpointEventInner::NeedIdentifiers(PathId(path), instant(0), count.into());
        let event = self.tell(ch, event).unwrap();
        let ConnectionEventInner::Other(other) = event.0 else {
            unreachable!()
        };
        let OtherEvent::NewIdentifiers(of, ids, _, _) = *other else {
            unreachable!()
        };
        assert_eq!(of, PathId(path));
        let id = |it: IssuedCid| {
            assert_eq!(it.path, PathId(path));
            Id {
                number: it.sequence,
                id: it.id.to_vec(),
                reset_token: it.reset_token[..].try_into().unwrap(),
            }
        };
        ids.into_iter().map(id).collect()
    }

    pub fn retire(&mut self, id: u64, path: u32, number: u64) -> bool {
        let Some(&ch) = self.live.get(&id) else {
            return false;
        };
        let path = PathId(path);
        let held = self.it.held_path_meta(ch, path);
        let held = held.and_then(|it| it.loc_cids.get(&number));
        let is_there = held.is_some_and(|it| !it.is_empty());
        let event = EndpointEventInner::RetireConnectionId(path, instant(0), number, false);
        assert!(self.tell(ch, event).is_none());
        is_there
    }

    pub fn set_reset_token(&mut self, id: u64, path: u32, remote: Address, token: [u8; 16]) {
        if let Some(&ch) = self.live.get(&id) {
            let event = EndpointEventInner::ResetToken(PathId(path), socket(remote), token.into());
            assert!(self.tell(ch, event).is_none());
        }
    }

    pub fn forget_reset_token(&mut self, id: u64, path: u32) {
        if let Some(&ch) = self.live.get(&id) {
            let event = EndpointEventInner::ForgetResetToken(PathId(path));
            assert!(self.tell(ch, event).is_none());
        }
    }

    pub fn end_path(&mut self, id: u64, path: u32) {
        if let Some(&ch) = self.live.get(&id) {
            let event = EndpointEventInner::RetirePath(PathId(path));
            assert!(self.tell(ch, event).is_none());
        }
    }

    pub fn end(&mut self, id: u64) -> bool {
        let Some(ch) = self.live.remove(&id) else {
            return false;
        };
        assert!(self.it.handle_event(ch, EndpointEvent::drained()).is_none());
        true
    }
}

// ---- The tokens of a client

/// `kuic`'s maps seed themselves.
pub struct Seeds {
    pub key0: u64,
    pub key1: u64,
}

pub struct TokenCache(TokenMemoryCache);

impl TokenCache {
    pub fn new(_: Seeds, most_servers: usize, most_tokens: usize) -> Self {
        Self(TokenMemoryCache::new(most_servers as u32, most_tokens))
    }

    pub fn store(&mut self, name: &[u8], token: Vec<u8>) {
        self.0.insert(str::from_utf8(name).unwrap(), token.into());
    }

    pub fn take(&mut self, name: &[u8]) -> Option<Vec<u8>> {
        let token = self.0.take(str::from_utf8(name).unwrap())?;
        Some(token.to_vec())
    }
}
