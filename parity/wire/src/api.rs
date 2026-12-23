//! The real crates, by the names that the scripts call them.

use std::cmp::Ordering;
use std::time::Duration;

use kio::clock::{Deadline, Deadlines};

pub use kio::clock::{Instant, Wall};
pub use kixel_net::auth::Grant;
pub use kixel_net::path::Relative;
pub use kixel_net::{Identity, NodeId, Path, Prefix, Prefixes, Rate};
pub use moq_net::{TimeOverflow, Timescale, Timestamp};

pub(crate) use crate::ledger::{Asked as Ledger, Keys};

pub fn instant(nanos: u64) -> Instant {
    Instant::ZERO.saturating_add(Duration::from_nanos(nanos))
}

pub fn nanos(at: Instant) -> u64 {
    at.saturating_duration_since(Instant::ZERO).as_nanos() as u64
}

pub fn wall(nanos: u64) -> Wall {
    Wall::UNIX_EPOCH.saturating_add(Duration::from_nanos(nanos))
}

pub fn unix_nanos(at: Wall) -> u64 {
    at.saturating_duration_since(Wall::UNIX_EPOCH).as_nanos() as u64
}

pub struct Timers {
    queue: Deadlines,
    all: [Deadline; 3],
}

impl Timers {
    pub fn new(now: Instant) -> Self {
        let queue = Deadlines::new(now);
        let all = std::array::from_fn(|_| Deadline::new(&queue));
        Self { queue, all }
    }

    pub fn now(&self) -> Instant {
        self.queue.now()
    }

    pub fn advance(&mut self, now: Instant) {
        self.queue.advance(now);
    }

    pub fn next(&self) -> Option<Instant> {
        self.queue.next()
    }

    pub fn set(&mut self, index: u8, at: Option<Instant>) {
        self.all[index as usize % 3].set(at);
    }

    pub fn after(&mut self, index: u8, duration: Duration) {
        self.all[index as usize % 3] = Deadline::after(&self.queue, duration);
    }

    pub fn deadline(&self, index: u8) -> Option<Instant> {
        self.all[index as usize].deadline()
    }

    pub fn poll(&mut self, index: u8) -> bool {
        self.all[index as usize]
            .poll(&kio::Waiter::noop())
            .is_ready()
    }

    pub fn finish(self) {}
}

pub fn texts(prefixes: &Prefixes) -> Vec<String> {
    prefixes.iter().map(|it| it.as_str().to_string()).collect()
}

pub fn escaped(text: &str) -> String {
    kixel_net::path::escape(text).into_owned()
}

pub fn unescaped(text: &str) -> String {
    kixel_net::path::unescape(text).into_owned()
}

pub fn decoded(text: &str, minted: bool) -> Result<Identity, kixel_net::InvalidIdentity> {
    kixel_net::identity::wire::decoded(text, minted)
}

pub fn compare(left: Timestamp, right: Timestamp) -> Option<Ordering> {
    left.partial_cmp(&right)
}

pub fn duration_of(time: Timestamp) -> Result<Duration, TimeOverflow> {
    time.try_into()
}

pub fn of_duration(duration: Duration) -> Result<Timestamp, TimeOverflow> {
    duration.try_into()
}

pub fn grace(max_delay: Duration) -> Duration {
    crate::ledger::grace(max_delay)
}
