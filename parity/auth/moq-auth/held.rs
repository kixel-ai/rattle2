//! A lease of moq-auth, driven by a clock of ours. `../patch.sh` makes this a module of `lease`, whose fields it reads.

use std::cell::Cell;
use std::task::Poll;
use std::time::Duration;

use kio::Waiter;
use kio::clock::{Deadlines, Instant, Wall};

use super::{Consumer, Due, DueTimers, Producer, Reason};
use crate::refusal::{self, Detail, Refusal};
use crate::{Bytes, Grant};

thread_local! {
    static JITTER: Cell<f64> = const { Cell::new(1.0) };
}

/// What `failed` multiplies its delay with, in place of a random number.
pub(crate) fn jitter() -> f64 {
    JITTER.get()
}

pub struct Held {
    queue: Deadlines,
    producer: Producer,
    consumer: Consumer,
    timers: DueTimers,
}

fn grant(expires: Option<u64>, revalidate: Option<u64>) -> Grant {
    Grant {
        expires: expires.map(crate::api::wall),
        revalidate: revalidate.map(Duration::from_nanos),
        ..Default::default()
    }
}

fn nanos(at: Option<Instant>) -> Option<u64> {
    at.map(|it| it.saturating_duration_since(Instant::ZERO).as_nanos() as u64)
}

impl Held {
    pub fn new(expires: Option<u64>, revalidate: Option<u64>, now: u64, wall: u64) -> Self {
        let now = Instant::ZERO.saturating_add(Duration::from_nanos(now));
        let wall: Wall = crate::api::wall(wall);
        let queue = Deadlines::with_wall(now, wall);
        let entered = queue.enter();
        let (producer, consumer) = Producer::new(grant(expires, revalidate));
        drop(entered);
        Self {
            queue,
            producer,
            consumer,
            timers: DueTimers::default(),
        }
    }

    /// The queue's own wall time moves with it.
    pub fn advance(&mut self, now: u64, wall: u64) {
        let now = Instant::ZERO.saturating_add(Duration::from_nanos(now));
        self.queue.advance(now);
        let entered = self.queue.enter();
        assert_eq!(kio::clock::wall(), crate::api::wall(wall));
        drop(entered);
    }

    pub fn due(&mut self) -> &'static str {
        let _entered = self.queue.enter();
        match self.producer.poll_due(&Waiter::noop(), &mut self.timers) {
            Poll::Ready(Due::Expired) => "expired",
            Poll::Ready(Due::Revalidate) => "revalidate",
            Poll::Pending => "nothing",
        }
    }

    pub fn failed(&mut self, jitter: u32) -> u64 {
        let _entered = self.queue.enter();
        JITTER.set(f64::from(750 + jitter % 501) / 1000.0);
        self.producer.failed().as_nanos() as u64
    }

    pub fn ask(&mut self) {
        self.consumer.revalidate();
    }

    pub fn immediate(&mut self) {
        self.producer.immediate();
    }

    pub fn renew(&mut self, expires: Option<u64>, revalidate: Option<u64>) {
        let _entered = self.queue.enter();
        self.producer.update(grant(expires, revalidate));
    }

    pub fn close(&mut self, reason: &str, sent: u64) -> String {
        let bytes = Bytes { sent, received: 0 };
        self.consumer.clone().close(reason, bytes).to_string()
    }

    pub fn forbid(&mut self, detail: &str) -> String {
        let consumer = self.consumer.clone();
        consumer
            .forbid(Detail::new(detail).ok(), Bytes::default())
            .to_string()
    }

    pub fn refuse(&mut self, reason: &str, detail: &str) -> String {
        let reason = match reason {
            "forbidden" => refusal::Reason::Forbidden,
            "expired" => refusal::Reason::Expired,
            "malformed" => refusal::Reason::Malformed,
            "limit" => refusal::Reason::Limit,
            _ => refusal::Reason::Refused,
        };
        let (reason, bytes) = self.producer.finish_refused(Refusal {
            reason,
            detail: Detail::new(detail).ok(),
            ..Default::default()
        });
        format!("{reason} {}", bytes.sent)
    }

    pub fn next(&self) -> Option<u64> {
        nanos(self.producer.clock.lock().next)
    }

    pub fn expires(&self) -> Option<u64> {
        nanos(self.producer.clock.lock().expires)
    }

    pub fn epoch(&self) -> u64 {
        self.producer.state.lock().epoch
    }

    pub fn closed(&self) -> String {
        let state = self.producer.state.lock();
        let Some(closed) = &state.closed else {
            return "no".to_string();
        };
        let reason: &Reason = &closed.reason;
        match &closed.detail {
            Some(detail) => format!("{reason} {} {detail}", closed.bytes.sent),
            None => format!("{reason} {}", closed.bytes.sent),
        }
    }
}
