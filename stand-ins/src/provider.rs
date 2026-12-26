//! `rattle/kuic_provider`: the TLS sessions, keys and random numbers that a proven QUIC connection names by number.
//!
//! [`add_session`], [`add_random`] and [`add_tokens`] give the numbers that the connection starts with, and [`add_keeper`] that of an
//! endpoint. Each ends its entries once it needs them no more, so nobody else may use one. A number is never given twice. A key that isn't
//! there opens nothing, and leaves zeros of what it seals. A source of random numbers or a keeper that isn't there panics where nothing can
//! replace it.
//!
//! Each call takes one of 64 locks for as long as it takes to copy an `Arc`, and a session is locked for the length of a call.

use std::collections::HashMap;
use std::hint::black_box;
use std::sync::atomic::{AtomicU64, Ordering, compiler_fence};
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

/// What an endpoint keeps from others. Many threads may call it at once.
pub trait Keeper: Send + Sync {
    /// A server's keys of Initial packets, by the ID that the client's first one went to. None, if the provider has no cipher for them or for
    /// tokens, and then nobody can connect.
    fn initial_keys(&self, dst_cid: &[u8]) -> Option<Level>;
    /// The tag of a Retry, of the ID that the client's first Initial went to and all before the tag (RFC 9001, section 5.8).
    fn retry_tag(&self, dst_cid: &[u8], packet: &[u8]) -> [u8; 16];
    /// Seals a token in place, and adds its tag, with a key that is made of the nonce, which has 16 bytes.
    fn seal_token(&self, nonce: &[u8], data: &mut Vec<u8>);
    /// Undoes that. False, if this key didn't seal it.
    fn open_token(&self, nonce: &[u8], data: &mut Vec<u8>) -> bool;
    /// HMAC-SHA-256 with the key of stateless resets.
    fn sign(&self, data: &[u8]) -> [u8; 32];
    /// Notes that a token of a NEW_TOKEN frame is used now. False, if it may have been used before. `issued` is a time since 1970, in
    /// nanoseconds, as `lifetime` is, after which nobody asks for the token again.
    fn is_fresh(&self, nonce: u128, issued: u64, lifetime: u64) -> bool;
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
    Keeper(Arc<dyn Keeper>),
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

pub fn add_keeper(it: Box<dyn Keeper>) -> u64 {
    add(Entry::Keeper(it.into()))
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

// ---- What the connection and the endpoint call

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

/// Overwrites the bytes with zeros, also where the compiler sees that nobody reads them again, which lets it leave out a `fill`.
fn wipe(bytes: &mut [u8]) {
    for byte in bytes {
        // SAFETY: a reference may be written through.
        unsafe { std::ptr::write_volatile(byte, 0) };
    }
    compiler_fence(Ordering::SeqCst);
}

pub fn seal(key: u64, path: u32, number: u64, packet: &mut [u8], header_len: usize) {
    match get(key) {
        Some(Entry::Packet(it)) => it.seal(path, number, packet, header_len),
        // Nothing may leave that no key protects.
        _ => wipe(packet),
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

/// Looks at all bytes, whichever differ. `black_box` hides each step from the compiler, which could stop early if it saw that the sum
/// is never 0 again. Rust promises none of that, so look at the machine code after a change here.
#[inline(never)]
pub fn is_same(a: [u8; 16], b: [u8; 16]) -> bool {
    let differ = a
        .iter()
        .zip(b)
        .fold(0, |sum, (a, b)| black_box(sum | (a ^ b)));
    differ == 0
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

fn keeper(id: u64) -> Option<Arc<dyn Keeper>> {
    match get(id) {
        Some(Entry::Keeper(it)) => Some(it),
        _ => None,
    }
}

pub fn server_keys(id: u64, dst_cid: &[u8]) -> Option<[u64; 6]> {
    keeper(id)?.initial_keys(dst_cid).map(add_level)
}

pub fn retry_tag(id: u64, dst_cid: &[u8], packet: &[u8]) -> [u8; 16] {
    // Everyone knows this key, so zeros only make a Retry that clients drop.
    keeper(id).map_or([0; 16], |it| it.retry_tag(dst_cid, packet))
}

pub fn seal_token(id: u64, nonce: &[u8], mut data: Vec<u8>) -> Vec<u8> {
    match keeper(id) {
        Some(it) => {
            it.seal_token(nonce, &mut data);
            data
        }
        None => panic!("the keeper {id} of an endpoint's tokens is gone"),
    }
}

pub fn open_token(id: u64, nonce: &[u8], mut data: Vec<u8>) -> Option<Vec<u8>> {
    keeper(id)?.open_token(nonce, &mut data).then_some(data)
}

pub fn sign(id: u64, data: &[u8]) -> [u8; 32] {
    match keeper(id) {
        Some(it) => it.sign(data),
        // Anyone could foresee what stands in for it, and end others' connections.
        None => panic!("the keeper {id} of an endpoint's reset key is gone"),
    }
}

pub fn is_fresh(id: u64, nonce: u128, issued: u64, lifetime: u64) -> bool {
    keeper(id).is_some_and(|it| it.is_fresh(nonce, issued, lifetime))
}
