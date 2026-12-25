//! A [`Report`] that keeps what a group says, for `facade.rs` to read. `../patch.sh` makes this a module of moq-net's
//! `model/cache.rs`, and has such a report call it.

use std::cell::Cell;
use std::sync::Arc;
use std::sync::atomic::Ordering;

use super::{Footprint, Report, Window};

/// More than any group has, so it marks a probe.
const PROBE: u64 = u64::MAX;

type Said = (Option<(usize, u64, u64)>, bool);

thread_local! {
    static SAID: Cell<Said> = const { Cell::new((None, false)) };
}

impl Report {
    pub(in crate::model) fn probe() -> Self {
        let footprint = Footprint::default();
        footprint.fixed.store(PROBE, Ordering::Relaxed);
        Self {
            track: Arc::default(),
            footprint: Arc::new(footprint),
        }
    }
}

pub(super) fn is(report: &Report) -> bool {
    report.footprint.fixed.load(Ordering::Relaxed) == PROBE
}

pub(super) fn update(change: impl FnOnce(&mut Window)) {
    let mut window = Window::default();
    change(&mut window);
    let window = (window.readers, window.written, window.front);
    SAID.set((Some(window), SAID.get().1));
}

pub(super) fn took() {
    SAID.set((SAID.get().0, true));
}

/// The window that was last reported, and whether a read was, since the last call.
pub(in crate::model) fn take() -> Said {
    SAID.take()
}
