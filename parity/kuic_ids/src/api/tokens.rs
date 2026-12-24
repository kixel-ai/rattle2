//! Tokens, with the same toys for the key and the log as `rattle/kuic_ids/src/tokens.rt`.

use super::{cid, note_bytes};
use crate::crypto::{AeadKey, CryptoError, HandshakeTokenKey, HmacKey};
use crate::packet::InitialHeader;
use crate::token::{IncomingToken, Token, TokenLog, TokenPayload, TokenReuseError};
use crate::{Duration, ResetToken, UNIX_EPOCH, Wall, entropy, server, wall, wall_nanos};
use std::net::{IpAddr, SocketAddr, SocketAddrV6};
use std::sync::Arc;

struct Key;

struct Sealer(Vec<u8>);

impl HandshakeTokenKey for Key {
    fn aead_from_hkdf(&self, random_bytes: &[u8]) -> Box<dyn AeadKey> {
        Box::new(Sealer(random_bytes.to_vec()))
    }
}

impl AeadKey for Sealer {
    fn seal(&self, data: &mut Vec<u8>, _: &[u8]) -> Result<(), CryptoError> {
        data.extend_from_slice(&self.0);
        Ok(())
    }

    fn open<'a>(&self, data: &'a mut [u8], _: &[u8]) -> Result<&'a mut [u8], CryptoError> {
        let len = data.len().checked_sub(16).ok_or(CryptoError)?;
        let (text, tag) = data.split_at_mut(len);
        if *tag == self.0[..] {
            Ok(text)
        } else {
            Err(CryptoError)
        }
    }
}

struct Hmac(usize);

impl HmacKey for Hmac {
    fn signature_len(&self) -> usize {
        self.0
    }

    fn sign(&self, data: &[u8], out: &mut [u8]) {
        out.fill(7);
        let len = data.len().min(out.len());
        out[..len].copy_from_slice(&data[..len]);
    }
}

struct Log;

impl TokenLog for Log {
    fn check_and_insert(
        &self,
        nonce: u128,
        issued: Wall,
        lifetime: Duration,
    ) -> Result<(), TokenReuseError> {
        let new = !nonce.is_multiple_of(3) && wall_nanos(issued) % 7 != lifetime.as_secs() % 7;
        new.then_some(()).ok_or(TokenReuseError)
    }
}

pub(crate) struct Clock {
    pub(crate) now: u64,
    pub(crate) lifetimes: [u64; 2],
}

fn nonce_of(words: [u64; 2]) -> u128 {
    u128::from(words[0]) << 64 | u128::from(words[1])
}

pub(crate) fn sealed(text: &[u8], nonce: [u64; 2]) -> Vec<u8> {
    let nonce = nonce_of(nonce).to_le_bytes();
    [text, &nonce, &nonce].concat()
}

fn address(bytes: &[u8]) -> IpAddr {
    match <[u8; 16]>::try_from(bytes) {
        Ok(bytes) => IpAddr::from(bytes),
        Err(_) => IpAddr::from(<[u8; 4]>::try_from(bytes).unwrap()),
    }
}

pub(crate) fn token(
    ip: &[u8],
    port: u16,
    id: Option<Vec<u8>>,
    secs: u64,
    nonce: [u64; 2],
) -> Vec<u8> {
    let secs = secs.min(u64::MAX / 1_000_000_000);
    let issued = UNIX_EPOCH.checked_add(Duration::from_secs(secs)).unwrap();
    let payload = match id {
        Some(id) => TokenPayload::Retry {
            address: SocketAddr::new(address(ip), port),
            orig_dst_cid: cid(&id),
            issued,
        },
        None => TokenPayload::Validation {
            ip: address(ip),
            issued,
        },
    };
    entropy::pick(&nonce_of(nonce).to_le_bytes());
    Token::new(payload, &mut entropy::rng()).encode(&Key)
}

fn note_ip(log: &mut Vec<u64>, ip: IpAddr) {
    match ip {
        IpAddr::V4(it) => note_bytes(log, &it.octets()),
        IpAddr::V6(it) => note_bytes(log, &it.octets()),
    }
}

pub(crate) fn read(token: &[u8], log: &mut Vec<u64>) {
    let Some(read) = Token::decode(&Key, token) else {
        return log.push(0);
    };
    // `kuic` keeps its nonce to itself.
    let nonce = u128::from_le_bytes(*token.last_chunk().unwrap());
    log.extend([(nonce >> 64) as u64, nonce as u64]);
    match read.payload {
        TokenPayload::Retry {
            address,
            orig_dst_cid,
            issued,
        } => {
            note_ip(log, address.ip());
            log.push(address.port().into());
            note_bytes(log, &orig_dst_cid);
            log.push(wall_nanos(issued));
        }
        TokenPayload::Validation { ip, issued } => {
            note_ip(log, ip);
            log.push(wall_nanos(issued));
        }
    }
}

pub(crate) fn check(
    token: &[u8],
    dst_cid: &[u8],
    ip: &[u8],
    port: u16,
    scope: u8,
    clock: &Clock,
    log: &mut Vec<u64>,
) {
    let config = server::Config {
        token_key: Some(Arc::new(Key)),
        retry_token_lifetime: Duration::from_nanos(clock.lifetimes[0]),
        validation_token: server::ValidationToken {
            lifetime: Duration::from_nanos(clock.lifetimes[1]),
            log: Arc::new(Log),
        },
    };
    let remote = match address(ip) {
        IpAddr::V6(ip) if scope == 1 => SocketAddr::V6(SocketAddrV6::new(ip, port, 0, 1)),
        ip => SocketAddr::new(ip, port),
    };
    let header = InitialHeader {
        dst_cid: cid(dst_cid),
        token: token.to_vec().into(),
    };
    kio::clock::set_wall(wall(clock.now));
    match IncomingToken::from_header(&header, &config, remote) {
        Ok(it) => {
            log.push(it.validated.into());
            note_bytes(log, it.retry_src_cid.as_deref().unwrap_or_default());
            note_bytes(log, &it.orig_dst_cid);
        }
        Err(_) => log.push(9),
    }
}

pub(crate) fn reset(id: &[u8], len: usize, log: &mut Vec<u64>) {
    note_bytes(log, &ResetToken::new(&Hmac(len.clamp(16, 64)), cid(id)));
}
