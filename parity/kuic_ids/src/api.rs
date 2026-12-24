//! What the scripts call, by the names that `rattle/kuic_ids/src/api.rt` has for the port.

mod tokens;

use crate::cid_generator::{
    ConnectionIdGenerator, HashedConnectionIdGenerator, RandomConnectionIdGenerator,
};
use crate::cid_queue::{CidQueue, Inserted};
use crate::frame::NewConnectionId;
use crate::{
    ConfigError, ConnectionId, Duration, LimitsError, ResetToken, VarInt, entropy, transport,
};
use std::hash::Hasher;
use std::num::NonZeroU64;
use std::ops::Range;

pub(crate) use crate::connection::{Bucket, State};
pub(crate) use tokens::{Clock, check, read, reset, sealed, token};

pub(crate) fn note_bytes(log: &mut Vec<u64>, bytes: &[u8]) {
    log.push(bytes.len() as u64);
    log.extend(bytes.iter().map(|it| u64::from(*it)));
}

pub(crate) fn note_some(log: &mut Vec<u64>, number: Option<u64>) {
    log.push(number.is_some().into());
    log.extend(number);
}

fn cid(bytes: &[u8]) -> ConnectionId {
    ConnectionId::new(&bytes[..bytes.len().min(20)])
}

/// `kuic` reads no other frame.
fn frame(sequence: u64, retire_prior_to: u64, id: &[u8]) -> NewConnectionId {
    let most = VarInt::MAX.into_inner();
    NewConnectionId {
        sequence: sequence.min(most),
        retire_prior_to: retire_prior_to.min(most),
        id: cid(id),
        reset_token: ResetToken::from([id[0]; 16]),
    }
}

fn note_retired(log: &mut Vec<u64>, retired: &Range<u64>, token: &ResetToken) {
    log.extend([retired.start, retired.end]);
    note_bytes(log, token);
}

pub(crate) struct Queue(CidQueue);

impl Queue {
    pub(crate) fn new(first: Option<u64>, id: &[u8]) -> Self {
        Self(match first {
            Some(sequence) => CidQueue::new_path(&frame(sequence, 0, id)),
            None => CidQueue::new(cid(id)),
        })
    }

    pub(crate) fn sequence(&self) -> u64 {
        self.0.active_seq()
    }

    pub(crate) fn insert(
        &mut self,
        sequence: u64,
        retire_prior_to: u64,
        id: &[u8],
        log: &mut Vec<u64>,
    ) {
        match self.0.insert(frame(sequence, retire_prior_to, id)) {
            Ok(Inserted::Queued) => log.push(1),
            Ok(Inserted::Advanced {
                retired,
                reset_token,
            }) => {
                log.push(2);
                note_retired(log, &retired, &reset_token);
            }
            Ok(Inserted::Stale) => log.push(3),
            Err(_) => log.push(4),
        }
    }

    pub(crate) fn next(&mut self, log: &mut Vec<u64>) {
        if let Some((token, retired)) = self.0.next() {
            note_retired(log, &retired, &token);
        }
    }

    pub(crate) fn next_in_order(&mut self, log: &mut Vec<u64>) {
        if let Some((token, retired)) = self.0.next_in_order() {
            note_retired(log, &retired, &token);
        }
    }

    pub(crate) fn replace(&mut self, id: &[u8], log: &mut Vec<u64>) {
        log.push((self.sequence() == 0).into());
        if self.sequence() == 0 {
            self.0.update_initial_cid(cid(id));
        }
    }

    pub(crate) fn note(&self, log: &mut Vec<u64>) {
        log.push(self.sequence());
        note_bytes(log, &self.0.active());
        note_bytes(
            log,
            self.0.active_reset_token().as_deref().unwrap_or_default(),
        );
    }
}

pub(crate) struct Random(RandomConnectionIdGenerator);

impl Random {
    pub(crate) fn new(len: usize) -> Self {
        Self(RandomConnectionIdGenerator::new(len))
    }

    pub(crate) fn set_shard(&mut self, index: u16, count: u16, generations: u16) {
        self.0.set_generations(generations).set_shard(index, count);
    }

    pub(crate) fn generate(&mut self, random: &[u8], log: &mut Vec<u64>) -> Vec<u8> {
        entropy::pick(&random[..self.0.cid_len()]);
        let id = self.0.generate_cid();
        note_bytes(log, &id);
        log.push(self.0.entropy_bits().into());
        id.to_vec()
    }

    pub(crate) fn validate(&self, id: &[u8], log: &mut Vec<u64>) {
        log.push(self.0.validate(cid(id)).is_ok().into());
    }
}

pub(crate) struct Hashed(HashedConnectionIdGenerator);

impl Hashed {
    pub(crate) fn new(key: &[u8], legacy_key: Option<u64>) -> Self {
        Self(match legacy_key {
            Some(legacy) => {
                HashedConnectionIdGenerator::from_reset_keys(key.try_into().unwrap(), legacy)
            }
            None => {
                entropy::pick(key);
                HashedConnectionIdGenerator::new()
            }
        })
    }

    pub(crate) fn generate(&mut self, nonce: &[u8], log: &mut Vec<u64>) -> Vec<u8> {
        entropy::pick(nonce);
        let id = self.0.generate_cid();
        note_bytes(log, &id);
        id.to_vec()
    }

    pub(crate) fn validate(&self, id: &[u8], log: &mut Vec<u64>) {
        log.push(self.0.validate(cid(id)).is_ok().into());
    }
}

/// `kuic` has no way left to make one, but its tests do so.
pub(crate) fn legacy(key: u64, b0: u8, b1: u8, b2: u8) -> Vec<u8> {
    let mut hasher = rustc_hash::FxHasher::default();
    hasher.write_u64(key);
    hasher.write(&[b0, b1, b2]);
    let mut id = vec![b0, b1, b2];
    id.extend_from_slice(&hasher.finish().to_le_bytes()[..5]);
    id
}

pub(crate) fn siphash(key: (u64, u64), bytes: &[u8]) -> u64 {
    let mut hasher = siphasher::sip::SipHasher24::new_with_keys(key.0, key.1);
    hasher.write(bytes);
    hasher.finish()
}

pub(crate) struct Limits {
    pub(crate) max_streams: Option<u64>,
    pub(crate) receive_window: Option<u64>,
    pub(crate) stream_receive_window: Option<u64>,
    pub(crate) send_window: Option<u64>,
    pub(crate) ping_interval: Option<u64>,
}

fn note_time(log: &mut Vec<u64>, time: Duration) {
    log.extend([time.as_secs(), time.subsec_nanos().into()]);
}

pub(crate) fn settings(
    limits: &Limits,
    idle_timeout: Option<u64>,
    delay: u64,
    mtu: u16,
    log: &mut Vec<u64>,
) {
    let mut config = transport::Config::default();
    config.limits.max_streams = limits.max_streams.and_then(NonZeroU64::new);
    config.limits.receive_window = limits.receive_window.and_then(NonZeroU64::new);
    config.limits.stream_receive_window = limits.stream_receive_window.and_then(NonZeroU64::new);
    config.limits.send_window = limits.send_window.and_then(NonZeroU64::new);
    config.limits.ping_interval = limits.ping_interval.map(Duration::from_nanos);
    let times = if delay.is_multiple_of(2) { 1 << 20 } else { 1 };
    config.idle_timeout = idle_timeout.map(|it| Duration::from_micros(it).saturating_mul(times));
    config.max_ack_delay = Duration::from_micros(delay);
    config.initial_mtu = mtu;
    log.push(config.send_window());
    log.push(config.get_initial_mtu().into());
    if config.idle_timeout.is_some_and(|it| it.as_secs() > 1 << 60) {
        log.push(7);
    } else {
        let interval = transport::ping_interval(config.limits.ping_interval, config.idle_timeout);
        note_time(log, interval);
    }
    if let Err(error) = config.validate() {
        log.push(match error {
            ConfigError::Limits(LimitsError::MaxStreams) => 11,
            ConfigError::Limits(LimitsError::ReceiveWindow) => 12,
            ConfigError::Limits(LimitsError::StreamReceiveWindow) => 13,
            ConfigError::Limits(LimitsError::PingInterval) => 14,
            ConfigError::IdleTimeout => 15,
            ConfigError::MaxAckDelay => 16,
        });
        return;
    }
    log.push(config.max_ack_delay_millis().into_inner());
    note_time(log, config.local_max_ack_delay());
    log.push(config.max_streams().into_inner());
    log.push(config.stream_receive_window().into_inner());
    log.push(config.receive_window().into_inner());
    note_some(log, config.max_idle_timeout().map(VarInt::into_inner));
}
