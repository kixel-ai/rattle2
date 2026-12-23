//! Runs moq's own `Pacer` and the translation side by side, and panics at the first answer that differs.

#[path = "original.rs"]
mod original;

use crate::{Instant, translated};
use std::time::Duration;

#[cfg(test)]
const BYTE: u128 = 8_000_000_000;

/// Both.
#[derive(Debug, Clone)]
pub struct Pacer {
    original: original::Pacer,
    translated: translated::Pacer,
}

macro_rules! both {
    ($self:ident.$method:ident($($argument:ident),*)) => {{
        let original = $self.original.$method($($argument),*);
        assert_eq!(original, $self.translated.$method($($argument),*), "lockstep: {}", stringify!($method));
        assert_eq!($self.original.capacity(), $self.translated.capacity(), "lockstep: capacity");
        original
    }};
}

#[expect(missing_docs, reason = "only tests build this")]
impl Pacer {
    pub fn new(bits_per_second: u64, burst: Duration, now: Instant) -> Self {
        Self {
            original: original::Pacer::new(bits_per_second, burst, now),
            translated: translated::Pacer::new(bits_per_second, burst, now),
        }
    }

    pub fn set(&mut self, bits_per_second: u64, burst: Duration, now: Instant) {
        both!(self.set(bits_per_second, burst, now))
    }

    pub fn available(&mut self, now: Instant) -> u64 {
        both!(self.available(now))
    }

    pub fn capacity(&self) -> u64 {
        both!(self.capacity())
    }

    pub fn preempt(&mut self, now: Instant) {
        both!(self.preempt(now))
    }

    pub fn cancel_wait(&mut self) {
        both!(self.cancel_wait())
    }

    pub fn take(&mut self, bytes: u64, now: Instant) -> bool {
        both!(self.take(bytes, now))
    }

    pub fn ready_at(&mut self, bytes: u64, now: Instant) -> Option<Instant> {
        both!(self.ready_at(bytes, now))
    }
}

#[cfg(test)]
#[path = "payload/test.rs"]
mod test;
