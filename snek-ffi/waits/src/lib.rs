//! A small library written by hand, for what no proven crate does yet: calls and drops that wait for another thread, a value that
//! isn't `Sync`, one that needs more alignment than an allocator may give, and an enum without data that has functions. A binding
//! that keeps a lock of its language's across a wait waits forever, if the other thread needs that lock. `api.json` is its `Api`, as
//! the collector would have it.

use std::cell::Cell;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};

/// How many guests there are.
static LIVE: AtomicU64 = AtomicU64::new(0);

#[derive(Default)]
struct State {
    is_open: bool,
    waiting: u64,
}

#[derive(Default)]
struct Shared {
    state: Mutex<State>,
    opened: Condvar,
}

impl Shared {
    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn pass(&self) {
        let mut state = self.state();
        state.waiting += 1;
        let passed = self.opened.wait_while(state, |it| !it.is_open);
        passed.unwrap_or_else(PoisonError::into_inner).waiting -= 1;
    }
}

/// It opens once, and stays open.
#[derive(Default)]
pub struct Gate(Arc<Shared>);

/// It leaves only through an open gate: its drop waits for that.
pub struct Guest {
    gate: Arc<Shared>,
    visits: u64,
}

impl Gate {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn open(&self) {
        self.0.state().is_open = true;
        self.0.opened.notify_all();
    }

    /// Waits until the gate is open.
    pub fn pass(&self) {
        self.0.pass();
    }

    /// How many threads wait for the gate now, in a call or a drop.
    pub fn waiting(&self) -> u64 {
        self.0.state().waiting
    }

    pub fn guest(&self) -> Guest {
        LIVE.fetch_add(1, Ordering::Relaxed);
        Guest {
            gate: self.0.clone(),
            visits: 0,
        }
    }
}

impl Guest {
    /// Counts one more, and returns how many there were.
    pub fn visit(&mut self) -> u64 {
        let visits = self.visits;
        // Two calls at once would lose one.
        std::hint::black_box(&mut self.visits);
        self.visits = visits + 1;
        visits
    }

    pub fn visits(&self) -> u64 {
        self.visits
    }

    /// Takes the guest, and returns how often it came.
    pub fn leave(self) -> u64 {
        self.visits
    }
}

impl Drop for Guest {
    fn drop(&mut self) {
        self.gate.pass();
        LIVE.fetch_sub(1, Ordering::Relaxed);
    }
}

/// Where a gate is.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Closed,
    Open,
}

impl Phase {
    pub fn of(gate: &Gate) -> Self {
        match gate.0.state().is_open {
            true => Self::Open,
            false => Self::Closed,
        }
    }

    pub fn is_open(self) -> bool {
        self == Self::Open
    }

    pub fn or(self, other: Self) -> Self {
        if self.is_open() { self } else { other }
    }
}

/// A count that one call at a time may use, as it isn't `Sync`.
#[derive(Default)]
pub struct Count(Cell<u64>);

impl Count {
    pub fn new() -> Self {
        Self::default()
    }

    /// Counts one more once the gate is open, and returns how many there were.
    pub fn after(&self, gate: &Gate) -> u64 {
        gate.pass();
        self.0.replace(self.0.get() + 1)
    }
}

/// How many guests haven't left. Each leaves once.
pub fn live() -> u64 {
    LIVE.load(Ordering::Relaxed)
}

/// A number that only Rust reads, of 128 bits.
#[derive(Clone, Copy)]
pub struct Ticket(u128);

/// The ticket of this number.
pub fn ticket(number: u64) -> Ticket {
    Ticket(u128::from(number) << 64)
}

impl Ticket {
    pub fn number(self) -> u64 {
        (self.0 >> 64) as u64
    }
}
