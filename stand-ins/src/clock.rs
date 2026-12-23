//! `kio::clock` for `rattle/clock`, where an `Instant` is its nanoseconds since the clock's origin.

use kio::clock::Instant;
use std::time::Duration;

/// `Instant::saturating_add`.
pub fn after(at: u64, nanoseconds: u64) -> u64 {
    number(instant(at).saturating_add(Duration::from_nanos(nanoseconds)))
}

/// `Instant::saturating_duration_since`.
pub fn since(at: u64, earlier: u64) -> u64 {
    nanoseconds(instant(at).saturating_duration_since(instant(earlier)))
}

fn instant(number: u64) -> Instant {
    Instant::ZERO.saturating_add(Duration::from_nanos(number))
}

fn number(at: Instant) -> u64 {
    nanoseconds(at.saturating_duration_since(Instant::ZERO))
}

/// `kio` counts nanoseconds in a `u64`, so the time between two instants fits.
fn nanoseconds(it: Duration) -> u64 {
    u64::try_from(it.as_nanos()).expect("the time between two instants fits in 64 bits")
}
