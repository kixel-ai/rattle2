//! QUIC v1 endpoint primitives. There are no process-global keys or numeric handles.
//! The owner lends its keeper to issue tokens and mutably borrows it to redeem them.

use std::collections::BTreeSet;

use rind::{aead, constant_time, hkdf, hmac, rand};

/// RFC 9001 section 5.8 fixes both for v1. The tag authenticates only the pseudo-packet.
pub fn retry_tag(dst: &[u8], packet: &[u8], out: &mut [u8]) -> bool {
    const KEY: [u8; 16] = 0xbe0c_690b_9f66_575a_1d76_6b54_e368_c84e_u128.to_be_bytes();
    const IV: [u8; 12] = [
        0x46, 0x15, 0x99, 0xd3, 0x5d, 0x63, 0x2b, 0xf2, 0x23, 0x98, 0x25, 0xbb,
    ];
    if dst.len() > 20 || out.len() != 16 || packet.len() > u16::MAX as usize {
        return false;
    }
    let Ok(key) = aead::Key::new(&aead::AES_128_GCM, &KEY) else {
        return false;
    };
    let aad = [&[dst.len() as u8], dst, packet].concat();
    let iv = aead::Nonce::assume_unique_for_key(IV);
    let Ok(tag) = key.seal_in_place_separate_tag(iv, &aad, &mut []) else {
        return false;
    };
    out.copy_from_slice(tag.as_ref());
    true
}

pub fn is_retry(dst: &[u8], packet: &[u8]) -> bool {
    let Some((text, tag)) = packet.split_last_chunk::<16>() else {
        return false;
    };
    let mut expected = [0; 16];
    retry_tag(dst, text, &mut expected) && is_same(&expected, tag)
}

pub fn is_same(a: &[u8], b: &[u8]) -> bool {
    a.len() == 16 && constant_time::verify(a, b).is_ok()
}

/// Draw once. A remainder of 2^64 modulo the range has no matching peers, so
/// reject it. The caller must propagate failure or draw again, never clamp.
pub fn random(high: u64, out: &mut u64) -> bool {
    let Ok(Some(n)) = draw(high) else {
        return false;
    };
    *out = n;
    true
}

/// Rust callers can resample a rejected value without masking an entropy failure.
pub fn draw(high: u64) -> Result<Option<u64>, rind::Error> {
    let mut bytes = [0; 8];
    rand::fill(&mut bytes)?;
    let value = u64::from_le_bytes(bytes);
    Ok(match high.checked_add(1) {
        None => Some(value),
        Some(n) if value >= n.wrapping_neg() % n => Some(value % n),
        _ => None,
    })
}

pub struct Keeper {
    keys: Option<(hkdf::Prk, hmac::Key)>,
    // Never evict an unexpired nonce. Saturation denies validation, so the
    // endpoint can require Retry. Never accept a rollback past an eviction.
    used: BTreeSet<u128>,
    expiry: BTreeSet<(u64, u128)>,
    latest: u64,
    capacity: usize,
}

impl Keeper {
    /// Separate secrets for tokens and resets. The caller sets the replay
    /// budget to the number of validations the endpoint can remember.
    pub fn new(master: &[u8], reset: &[u8], capacity: usize) -> Self {
        let keys = (master.len() == 64 && reset.len() == 32)
            .then(|| {
                let tokens = hkdf::Salt::new(&hkdf::HKDF_SHA256, &[])
                    .extract(master)
                    .ok()?;
                let mut key = [0; 32];
                hkdf::Salt::new(&hkdf::HKDF_SHA256, &[])
                    .extract(reset)
                    .ok()?
                    .fill(&[b"moq-quic reset key"], &mut key)
                    .ok()?;
                Some((tokens, hmac::Key::new(&hmac::HMAC_SHA256, &key)))
            })
            .flatten();
        Self {
            keys,
            used: BTreeSet::new(),
            expiry: BTreeSet::new(),
            latest: 0,
            capacity,
        }
    }

    pub fn ready(&self) -> bool {
        self.keys.is_some()
    }

    pub fn sign(&self, data: &[u8], out: &mut [u8]) -> bool {
        let Some((_, key)) = &self.keys else {
            return false;
        };
        if out.len() != 32 {
            return false;
        }
        out.copy_from_slice(hmac::sign(key, data).as_ref());
        true
    }

    fn token_key(&self, nonce: &[u8]) -> Option<aead::Key> {
        if nonce.len() != 16 {
            return None;
        }
        let (tokens, _) = self.keys.as_ref()?;
        Some(aead::Key::from(
            tokens.expand(&[nonce], &aead::AES_256_GCM).ok()?,
        ))
    }

    /// kuic derives a separate AES-256-GCM key for each random 16-byte nonce.
    /// Reserve the final 16 bytes of the slice for the tag.
    pub fn seal_token(&self, nonce: &[u8], bytes: &mut [u8]) -> bool {
        let Some(key) = self.token_key(nonce) else {
            return false;
        };
        let Some((plain, out)) = bytes.split_last_chunk_mut::<16>() else {
            return false;
        };
        let iv = aead::Nonce::assume_unique_for_key([0; 12]);
        let Ok(tag) = key.seal_in_place_separate_tag(iv, &[], plain) else {
            return false;
        };
        out.copy_from_slice(tag.as_ref());
        true
    }

    pub fn open_token(&self, nonce: &[u8], bytes: &mut [u8]) -> bool {
        let Some(key) = self.token_key(nonce) else {
            return false;
        };
        let iv = aead::Nonce::assume_unique_for_key([0; 12]);
        let len = bytes.len();
        key.open_in_place(iv, &[], bytes)
            .is_ok_and(|plain| plain.len() + 16 == len)
    }

    /// All times are nanoseconds since the Unix epoch. Like kuic_tokens::Issued,
    /// include the final instant and refuse overflowing expiration times.
    pub fn is_fresh(&mut self, nonce: u128, issued: u64, lifetime: u64, now: u64) -> bool {
        let Some(expires) = issued.checked_add(lifetime) else {
            return false;
        };
        if !self.ready() || now < self.latest || !(issued..=expires).contains(&now) {
            return false;
        }
        self.latest = now;
        while let Some(&(end, old)) = self.expiry.first() {
            if end >= now {
                break;
            }
            self.expiry.pop_first();
            self.used.remove(&old);
        }
        if self.used.len() == self.capacity || !self.used.insert(nonce) {
            return false;
        }
        self.expiry.insert((expires, nonce));
        true
    }
}
