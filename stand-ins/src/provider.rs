//! `rattle/kuic_provider`: the TLS sessions, keys and random numbers that a proven QUIC connection names by number.
//!
//! [`add_session`], [`add_random`] and [`add_tokens`] give the numbers that the connection starts with. It ends each entry once it needs it no
//! more, so nobody else may use one. A number is never given twice. A key that isn't there opens nothing, and leaves zeros of what it seals. A
//! source of random numbers that isn't there panics, as nothing can replace it.
//!
//! Each call takes one of 64 locks for as long as it takes to copy an `Arc`, and a session is locked for the length of a call.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, LazyLock, Mutex, PoisonError, RwLock};

/// The connection's end of a TLS session, as RFC 9001 uses it.
pub trait Session: Send {
    /// The keys of Initial packets, by the ID that the client's first one went to.
    fn initial_keys(&mut self, dst_cid: &[u8], is_server: bool) -> Level;
    /// The keys of the next key phase of 1-RTT. The first call gives those after the ones that `write` gave.
    fn next_keys(&mut self) -> Packets;
    /// Takes what came of the peer's TLS at a level: 0 for Initial, 1 for Handshake and 2 for 1-RTT. Says whether it's known since this call
    /// what was negotiated, or the code of a transport error, and why.
    fn read(&mut self, level: u8, bytes: &[u8]) -> Result<bool, (u64, String)>;
    /// Adds what the peer is to get, up to where the keys change. Gives those that come next.
    fn write(&mut self, out: &mut Vec<u8>) -> Option<Level>;
    fn is_handshaking(&self) -> bool;
    /// The peer's transport parameters, as they came.
    fn params(&self) -> Option<Vec<u8>>;
    /// Whether the last 16 bytes of a Retry are its tag.
    fn is_retry(&self, dst_cid: &[u8], packet: &[u8]) -> bool;
    /// Whether the keys of each suite that it may negotiate take the path into the nonce, as RFC 10069, section 2.4, says. Packets of two
    /// paths have the same numbers, so one whose keys ignore the path would use nonces twice, and is refused several paths.
    fn multipath(&self) -> bool {
        false
    }
    /// Both sides know that the handshake is complete.
    fn confirmed(&mut self) {}
}

/// Hides or shows headers. Hiding is its own inverse but for the first byte, which says how long the number is.
pub trait HeaderKey: Send + Sync {
    /// How many bytes it looks at, from the fourth after the start of the number.
    fn sample_len(&self) -> u8;
    fn mask(&self, number_at: usize, packet: &mut [u8], hides: bool);
}

/// Seals or opens packets. The path is 0 unless [`Session::multipath`] says that the keys take it into the nonce.
pub trait PacketKey: Send + Sync {
    fn tag_len(&self) -> u8;
    /// Encrypts what is between the header and the tag, and writes the tag at the end.
    fn seal(&self, path: u32, number: u64, packet: &mut [u8], header_len: usize);
    /// Decrypts what is after the header, and says how many bytes that are without the tag.
    fn open(&self, path: u32, number: u64, packet: &mut [u8], header_len: usize) -> Option<usize>;
}

/// The keys of one key phase.
pub struct Packets {
    pub seal: Box<dyn PacketKey>,
    pub open: Box<dyn PacketKey>,
    /// How many packets the cipher may seal, and fail to open (RFC 9001, section 6.6).
    pub seals: u64,
    pub failures: u64,
}

/// The keys of one encryption level.
pub struct Level {
    pub hide: Box<dyn HeaderKey>,
    pub show: Box<dyn HeaderKey>,
    pub packets: Packets,
}

type Random = Box<dyn FnMut(u64) -> u64 + Send>;
type Tokens = Box<dyn FnMut(&[u8], u16) -> Option<Vec<u8>> + Send>;

#[derive(Clone)]
enum Entry {
    Session(Arc<Mutex<Box<dyn Session>>>),
    Header(Arc<dyn HeaderKey>),
    Packet(Arc<dyn PacketKey>),
    Random(Arc<Mutex<Random>>),
    Tokens(Arc<Mutex<Tokens>>),
}

const SHARDS: usize = 64;

static TABLE: LazyLock<[RwLock<HashMap<u64, Entry>>; SHARDS]> =
    LazyLock::new(|| std::array::from_fn(|_| RwLock::default()));
static NEXT: AtomicU64 = AtomicU64::new(1);

fn shard(id: u64) -> &'static RwLock<HashMap<u64, Entry>> {
    &TABLE[id as usize % SHARDS]
}

fn add(entry: Entry) -> u64 {
    let id = NEXT.fetch_add(1, Ordering::Relaxed);
    shard(id)
        .write()
        .unwrap_or_else(PoisonError::into_inner)
        .insert(id, entry);
    id
}

fn get(id: u64) -> Option<Entry> {
    shard(id)
        .read()
        .unwrap_or_else(PoisonError::into_inner)
        .get(&id)
        .cloned()
}

/// A session that panicked may be in any state, so it's as if it weren't there.
fn session<T>(id: u64, run: impl FnOnce(&mut dyn Session) -> T) -> Option<T> {
    let Some(Entry::Session(it)) = get(id) else {
        return None;
    };
    let mut it = it.lock().ok()?;
    Some(run(&mut **it))
}

pub fn add_session(it: Box<dyn Session>) -> u64 {
    add(Entry::Session(Arc::new(Mutex::new(it))))
}

/// Gives a number up to the one it gets, each as likely, that nobody can foresee.
pub fn add_random(it: impl FnMut(u64) -> u64 + Send + 'static) -> u64 {
    add(Entry::Random(Arc::new(Mutex::new(Box::new(it)))))
}

/// Gives a token that validates a client's address, of 4 or 16 bytes, and its port in a later connection.
pub fn add_tokens(it: impl FnMut(&[u8], u16) -> Option<Vec<u8>> + Send + 'static) -> u64 {
    add(Entry::Tokens(Arc::new(Mutex::new(Box::new(it)))))
}

/// How many entries there are, for a test that all end.
pub fn entries() -> usize {
    TABLE
        .iter()
        .map(|it| it.read().unwrap_or_else(PoisonError::into_inner).len())
        .sum()
}

fn add_packets(it: Packets) -> [u64; 4] {
    let seal = add(Entry::Packet(it.seal.into()));
    [
        seal,
        add(Entry::Packet(it.open.into())),
        it.seals,
        it.failures,
    ]
}

fn add_level(it: Level) -> [u64; 6] {
    let [seal, open, seals, failures] = add_packets(it.packets);
    let hide = add(Entry::Header(it.hide.into()));
    [
        hide,
        add(Entry::Header(it.show.into())),
        seal,
        open,
        seals,
        failures,
    ]
}

// ---- What the connection calls

pub fn end(id: u64) {
    let entry = shard(id)
        .write()
        .unwrap_or_else(PoisonError::into_inner)
        .remove(&id);
    // Its destructor may be anyone's, so no lock is held.
    drop(entry);
}

pub fn initial_keys(tls: u64, dst_cid: &[u8], is_server: bool) -> [u64; 6] {
    session(tls, |it| it.initial_keys(dst_cid, is_server)).map_or([0; 6], add_level)
}

pub fn next_keys(tls: u64) -> [u64; 4] {
    session(tls, |it| it.next_keys()).map_or([0; 4], add_packets)
}

pub fn read(tls: u64, level: u8, bytes: &[u8]) -> Result<bool, (u64, String)> {
    session(tls, |it| it.read(level, bytes)).unwrap_or_else(|| {
        // INTERNAL_ERROR
        Err((1, "the TLS session is gone".to_owned()))
    })
}

pub fn write(tls: u64) -> (Vec<u8>, Option<[u64; 6]>) {
    let mut out = Vec::new();
    let level = session(tls, |it| it.write(&mut out)).flatten();
    (out, level.map(add_level))
}

pub fn is_handshaking(tls: u64) -> bool {
    session(tls, |it| it.is_handshaking()).unwrap_or(true)
}

pub fn params(tls: u64) -> Option<Vec<u8>> {
    session(tls, |it| it.params()).flatten()
}

pub fn is_retry(tls: u64, dst_cid: &[u8], packet: &[u8]) -> bool {
    session(tls, |it| it.is_retry(dst_cid, packet)).unwrap_or(false)
}

pub fn multipath(tls: u64) -> bool {
    session(tls, |it| it.multipath()).unwrap_or(false)
}

pub fn confirmed(tls: u64) {
    session(tls, |it| it.confirmed());
}

pub fn sample_len(key: u64) -> u8 {
    match get(key) {
        Some(Entry::Header(it)) => it.sample_len(),
        _ => 0,
    }
}

pub fn tag_len(key: u64) -> u8 {
    match get(key) {
        Some(Entry::Packet(it)) => it.tag_len(),
        _ => 0,
    }
}

pub fn mask(key: u64, number_at: usize, packet: &mut [u8], hides: bool) {
    if let Some(Entry::Header(it)) = get(key) {
        it.mask(number_at, packet, hides);
    }
}

pub fn seal(key: u64, path: u32, number: u64, packet: &mut [u8], header_len: usize) {
    match get(key) {
        Some(Entry::Packet(it)) => it.seal(path, number, packet, header_len),
        // Nothing may leave that no key protects.
        _ => packet.fill(0),
    }
}

pub fn open(
    key: u64,
    path: u32,
    number: u64,
    packet: &mut [u8],
    header_len: usize,
) -> Option<usize> {
    let Some(Entry::Packet(it)) = get(key) else {
        return None;
    };
    let len = it.open(path, number, packet, header_len)?;
    // What the proof was told of it, whoever wrote the key.
    (header_len.checked_add(len)? <= packet.len()).then_some(len)
}

pub fn is_same(a: [u8; 16], b: [u8; 16]) -> bool {
    let differ = a.iter().zip(b).fold(0, |sum, (a, b)| sum | (a ^ b));
    std::hint::black_box(differ) == 0
}

pub fn random(source: u64, high: u64) -> u64 {
    match get(source) {
        Some(Entry::Random(it)) => {
            it.lock().unwrap_or_else(PoisonError::into_inner)(high).min(high)
        }
        _ => panic!("the source of random numbers {source} is gone"),
    }
}

pub fn token(source: u64, ip: &[u8], port: u16) -> Option<Vec<u8>> {
    match get(source) {
        Some(Entry::Tokens(it)) => it.lock().unwrap_or_else(PoisonError::into_inner)(ip, port),
        _ => None,
    }
}
