//! Our port's `Tour` beside moq-net's `Examined`, and what `judges.rs` sees of the rest. `patch.sh` adds this to moq-net's module `rival`.

use ::port::Next;

use super::super::origin_impl::table_twin::IS_ON;
use super::super::standby::lag_twin::{nanos, time};
use super::*;

pub(super) struct Twin(Option<::port::Tour>);

impl Twin {
    pub(super) fn new(number: u64) -> Self {
        Self(IS_ON.get().then(|| ::port::Tour::new(number)))
    }
}

impl Examined {
    pub(in super::super) fn step(
        &mut self,
        routes: &[u64],
        watching: Option<Watched>,
        owes: bool,
        budget: Duration,
        now: Instant,
    ) -> Examine {
        let watched = watching.map(|it| ::port::Watched {
            route: it.route,
            sent: time(it.sent),
            accepted: it.accepted.map(time),
        });
        let ours = (self.twin.0.as_mut()).map(|it| {
            (
                it.step(routes, watched, owes, nanos(budget), time(now)),
                it.is_done(),
            )
        });
        let theirs = self.step_alone(routes, watching, owes, budget, now);
        let plain = match &theirs {
            Examine::Done => Next::Done,
            Examine::Move => Next::Move,
            Examine::Until(at) => Next::Until(time(*at)),
            Examine::Wait => Next::Wait,
        };
        assert_eq!(
            ours.unwrap_or((plain, self.is_done())),
            (plain, self.is_done()),
            "what a sweep does next"
        );
        theirs
    }
}

impl Watch {
    /// Whether the rival reports to it.
    pub(in super::super) fn is_heard(&self) -> bool {
        self.feed.is_reading()
    }
}

impl Seen {
    pub(in super::super) fn made_up(progress: Option<(u64, usize)>) -> Self {
        Self { progress }
    }

    pub(in super::super) fn progress(&self) -> Option<(u64, usize)> {
        self.progress
    }
}
