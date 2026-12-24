//! The files of `kuic` that only its connection can name, with what the scripts call.

use crate::shared::IssuedCid;
use crate::{ConnectionId, Duration, ResetToken, instant, nanos};
use std::num::NonZeroU64;

#[allow(dead_code, reason = "kuic uses all of it")]
#[path = "../../../.tmp/kuic_ids/moq/rs/kuic/src/connection/cid_state.rs"]
mod cid_state;
#[path = "../../../.tmp/kuic_ids/moq/rs/kuic/src/connection/rate.rs"]
mod rate;

pub(crate) mod qlog {
    pub(crate) struct QlogSink;

    impl From<Option<crate::transport::qlog::Stream>> for QlogSink {
        fn from(_: Option<crate::transport::qlog::Stream>) -> Self {
            Self
        }
    }
}

/// Our own IDs. The port keeps the peer's limit itself, and notes what it asks for.
pub(crate) struct State {
    state: cid_state::CidState,
    limit: u64,
    /// `kuic` keeps this to itself.
    requested: u64,
}

impl State {
    pub(crate) fn new(len: usize, lifetime: Option<u64>, now: u64, issued: u8) -> Self {
        let lifetime = lifetime.map(Duration::from_nanos);
        let now = instant(now);
        Self {
            state: cid_state::CidState::new(len, lifetime, now, issued.into()),
            limit: 2,
            requested: 0,
        }
    }

    fn request(&mut self, count: u64) {
        self.state.request(count);
        self.requested += count;
    }

    pub(crate) fn allow(&mut self, limit: u8) {
        self.limit = self.limit.max(limit.into());
    }

    pub(crate) fn ask(&mut self, most: u8, log: &mut Vec<u64>) {
        let count = self.state.room(self.limit).min(most.into());
        self.request(count);
        log.push(count);
    }

    pub(crate) fn issue(&mut self, asked: u8, count: u8, now: u64, log: &mut Vec<u64>) {
        let asked = u64::from(asked).min(self.requested);
        let count = u64::from(count).min(asked);
        log.push(count);
        let first = self.state.issued();
        let ids: Vec<_> = (first..first + count)
            .map(|sequence| IssuedCid {
                path: Default::default(),
                sequence,
                id: ConnectionId::new(&[]),
                reset_token: ResetToken::from([0; 16]),
            })
            .collect();
        self.state.new_cids(asked, &ids, instant(now));
        self.requested -= asked;
    }

    pub(crate) fn issued(&self) -> u64 {
        self.state.issued()
    }

    pub(crate) fn retire(&mut self, sequence: u64, log: &mut Vec<u64>) {
        log.push(match self.state.on_cid_retirement(sequence, self.limit) {
            Ok(cid_state::Retirement::Repeat) => 1,
            Ok(cid_state::Retirement::Retired { replace: true }) => {
                self.request(1);
                2
            }
            Ok(cid_state::Retirement::Retired { replace: false }) => 3,
            Err(_) => 4,
        });
    }

    pub(crate) fn due(&mut self, now: u64) -> bool {
        self.state
            .next_timeout()
            .is_some_and(|at| at <= instant(now))
    }

    pub(crate) fn expire(&mut self, log: &mut Vec<u64>) {
        let asks = self.state.on_cid_timeout();
        if asks {
            self.request(1);
        }
        log.push(asks.into());
    }

    pub(crate) fn note(&mut self, log: &mut Vec<u64>) {
        // `kuic` only counts them for its tests.
        log.push(1000 - self.state.room(1000) - self.requested);
        log.push(self.state.retire_prior_to());
        log.push(self.state.room(self.limit));
        let timeout = self.state.next_timeout().map(nanos);
        crate::api::note_some(log, timeout);
        for back in 0..12 {
            let sequence = self.state.issued().saturating_sub(back);
            log.push(self.state.is_active(sequence).into());
        }
    }
}

pub(crate) struct Bucket(rate::Bucket);

impl Bucket {
    pub(crate) fn new(rate: u64) -> Self {
        Self(rate::Bucket::new(NonZeroU64::new(rate).unwrap()))
    }

    pub(crate) fn set_rate(&mut self, rate: u64) {
        self.0.set_rate(NonZeroU64::new(rate).unwrap());
    }

    pub(crate) fn burst(&self) -> u64 {
        self.0.burst()
    }

    pub(crate) fn refill(&mut self, now: u64) {
        self.0.refill(instant(now));
    }

    pub(crate) fn charge(&mut self, bytes: u64) {
        self.0.charge(bytes);
    }

    pub(crate) fn send(&mut self, now: u64, bytes: u64, log: &mut Vec<u64>) {
        let at = self.0.delay(instant(now), bytes);
        log.push(at.map_or(0, nanos));
        if at.is_none() {
            self.0.charge(bytes);
        }
    }

    pub(crate) fn note(&self, want: u64, log: &mut Vec<u64>) {
        log.push(self.0.available());
        log.push((want <= self.burst()).into());
        let at = self.0.ready_at(want.min(self.burst()));
        crate::api::note_some(log, at.map(nanos));
    }
}
