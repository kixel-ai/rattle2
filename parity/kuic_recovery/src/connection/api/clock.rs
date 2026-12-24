//! What a connection waits for, and where it is in its life.

use super::super::keep_alive::{Jitter, Liveness, stale_after};
use super::super::paths::RttEstimator;
use super::super::state::{Handshake, Phase, State};
use super::super::timer::{PathTimer, PathTimerTable, Timer, TimerTable};
use super::{note_flag, note_time};
use crate::entropy::pick;
use crate::frame::{Close, ConnectionClose};
use crate::{Duration, Side, TransportErrorCode, duration_nanos, instant, nanos};

fn timer(kind: u8) -> Timer {
    Timer::VALUES[usize::from(kind % 7)]
}

pub(super) fn path_timer(kind: u8) -> PathTimer {
    PathTimer::VALUES[usize::from(kind % 4)]
}

pub(crate) struct Clock {
    timers: TimerTable,
    path: PathTimerTable,
    rtt: RttEstimator,
    liveness: Liveness,
    jitter: Jitter,
}

impl Clock {
    pub(crate) fn new(rtt: u64, now: u64, cid: &[u8], is_server: bool) -> Self {
        let side = if is_server {
            Side::Server
        } else {
            Side::Client
        };
        Self {
            timers: TimerTable::default(),
            path: PathTimerTable::default(),
            rtt: RttEstimator::new(Duration::from_nanos(rtt)),
            liveness: Liveness::new(instant(now)),
            jitter: Jitter::new(cid, side),
        }
    }

    pub(crate) fn set(&mut self, kind: u8, at: u64) {
        self.timers.set(timer(kind), instant(at));
        self.path.set(path_timer(kind), instant(at));
    }

    pub(crate) fn stop(&mut self, kind: u8) {
        self.timers.stop(timer(kind));
        self.path.stop(path_timer(kind));
    }

    pub(crate) fn draw(&mut self, random: u64) {
        // `rand` multiplies a word by how many shares there are, and takes the high half.
        let shares = (1 << 13) + 1;
        let word = (u128::from(random % shares) << 64).div_ceil(shares.into()) as u64;
        pick(&word.to_le_bytes());
        self.jitter = Jitter::random();
    }

    pub(crate) fn round_trip(&mut self, delay: u64, rtt: u64) {
        self.rtt
            .update(Duration::from_nanos(delay), Duration::from_nanos(rtt));
    }

    pub(crate) fn sent(&mut self, now: u64) {
        self.liveness.on_sent(instant(now));
    }

    pub(crate) fn timeout(&mut self, now: u64, interval: u64) {
        self.liveness
            .on_timeout(instant(now), Duration::from_nanos(interval));
    }

    pub(crate) fn heard(&mut self, now: u64, interval: u64, log: &mut Vec<u64>) {
        let interval = Duration::from_nanos(interval);
        note_flag(log, self.liveness.on_heard(instant(now), interval));
    }

    pub(crate) fn progress(
        &mut self,
        now: u64,
        heard_us: u64,
        data_path: bool,
        remaining: bool,
        log: &mut Vec<u64>,
    ) {
        let (now, heard_us) = (instant(now), instant(heard_us));
        let was_stale = self
            .liveness
            .on_ack_progress(now, heard_us, data_path, remaining);
        note_flag(log, was_stale);
    }

    pub(crate) fn note(&self, kind: u8, now: u64, interval: u64, log: &mut Vec<u64>) {
        let (now, interval) = (instant(now), Duration::from_nanos(interval));
        note_time(log, self.timers.get(timer(kind)));
        note_time(log, self.timers.next_timeout());
        note_flag(log, self.timers.is_expired(timer(kind), now));
        note_time(log, self.path.get(path_timer(kind)));
        note_time(log, self.path.next_timeout());
        note_flag(log, self.path.is_expired(path_timer(kind), now));
        let rtt = &self.rtt;
        let times = [
            rtt.get(),
            rtt.conservative(),
            rtt.min(),
            rtt.pto_base(),
            rtt.validation_pto_base(),
        ];
        log.extend(times.map(duration_nanos));
        note_flag(log, self.liveness.is_stale());
        note_time(log, self.liveness.stale_deadline(interval));
        note_time(log, self.liveness.outbound_due(interval));
        note_flag(log, self.liveness.wants_proof(now, interval));
        log.push(nanos(self.liveness.heard));
        log.push(duration_nanos(stale_after(interval)));
        log.push(duration_nanos(self.jitter.probe_after(interval)));
    }
}

pub(crate) struct Life(State);

impl Life {
    pub(crate) fn new() -> Self {
        Self(State::new(Handshake {
            rem_cid_set: false,
            expected_token: Default::default(),
            client_hello: None,
            ack_heard: false,
        }))
    }

    pub(crate) fn step(&mut self, kind: u8, flag: bool, reason: u64, log: &mut Vec<u64>) {
        match kind % 8 {
            0 => self.0.establish(),
            1 => {
                let reason = ConnectionClose {
                    error_code: TransportErrorCode::crypto(reason as u8),
                    frame_type: None,
                    reason: Default::default(),
                };
                self.0.close(Close::Connection(reason), flag);
            }
            2 => self.0.start_draining(flag),
            3 => note_flag(log, self.0.drain()),
            4 => self.0.answer(flag),
            5 => self.0.close_sent(),
            _ => {
                if let Some(it) = self.0.handshake_mut() {
                    it.ack_heard = !it.ack_heard;
                }
            }
        }
        log.push(match self.0.phase() {
            Phase::Handshake(it) => 10 + u64::from(it.ack_heard),
            Phase::Established => 20,
            Phase::Closed {
                reason: Close::Connection(it),
                send_close,
            } => (u64::from(it.error_code) - 0x100) * 2 + 30 + u64::from(*send_close),
            Phase::Closed { .. } => unreachable!(),
            Phase::Draining { send_close } => 22 + u64::from(*send_close),
            Phase::Drained => 24,
        });
        note_flag(log, self.0.is_handshake());
        note_flag(log, self.0.is_established());
        note_flag(log, self.0.is_closed());
        note_flag(log, self.0.is_draining());
        note_flag(log, self.0.is_drained());
        note_flag(log, self.0.owes_close());
    }
}
