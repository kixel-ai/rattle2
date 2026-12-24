//! moq's `kio`, but for the wall clock, which reads what a test set.

pub mod clock {
    use std::cell::Cell;

    pub use moq_kio::clock::{Instant, Wall};

    thread_local! {
        static NOW: Cell<Wall> = const { Cell::new(Wall::UNIX_EPOCH) };
    }

    pub fn wall() -> Wall {
        NOW.get()
    }

    pub fn set_wall(now: Wall) {
        NOW.set(now);
    }
}
