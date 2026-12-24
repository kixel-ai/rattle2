//! Our port's judge beside moq-net's. `patch.sh` adds this to moq-net's module `origin`, and renames what this file has by the old name.

use ::port::{Asked, Call, Extent, Sample, Verdict};

use super::super::rival::Seen;
use super::super::standby::lag_twin::{made_up, nanos, time};
use super::table_twin::{named, sight};
use super::*;

thread_local! {
    /// A judge has found its stream silent since a script last looked.
    pub static IS_SILENT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// The port's judge, by its number there, until moq judges by a table that the port doesn't have.
#[derive(Default)]
pub(super) struct Twin {
    id: Option<u64>,
    is_off: bool,
    /// What moq's judge sees in this look.
    samples: Vec<Sample>,
    /// The port has asked this route already, right after the last rival's turn.
    ahead: Option<u64>,
    /// The number of the sweep that goes on.
    sweep: Option<u64>,
}

/// Each probe that somebody reads, with what its readers put up with.
type Active<'a> = [(&'a Arc<str>, &'a Probe, Duration)];

pub(super) fn budget(probe: &Probe, waiter: &kio::Waiter) -> Option<Duration> {
    made_up(probe.id, |it| it.budget).or_else(|| probe.weak.poll_budget(waiter))
}

pub(super) fn seen(probe: &Probe, waiter: &kio::Waiter) -> Seen {
    made_up(probe.id, |it| Seen::made_up(it.reach))
        .unwrap_or_else(|| Seen::new(probe.copy.as_ref(), waiter))
}

impl Twin {
    /// A look at these begins.
    pub(super) fn begin(&mut self, active: &Active) {
        let sample = |(_, probe, budget): &(&Arc<str>, &Probe, Duration)| Sample {
            id: probe.id,
            sight: sight(probe.horizon),
            widest: nanos(*budget),
            extent: None,
            owes: probe.owes,
            swept: probe.swept,
            is_heard: false,
            is_news: false,
        };
        self.samples = active.iter().map(sample).collect();
    }

    fn sample(&mut self, id: u64) -> &mut Sample {
        self.samples
            .iter_mut()
            .find(|it| it.id == id)
            .expect("a probe")
    }

    pub(super) fn heard(&mut self, id: u64, is_heard: bool, report: &crate::model::rival::Report) {
        let sample = self.sample(id);
        sample.is_heard = is_heard;
        sample.is_news = !matches!(report, crate::model::rival::Report::Pending);
    }

    pub(super) fn saw(&mut self, id: u64, seen: &Seen) {
        self.sample(id).extent = seen
            .progress()
            .map(|(group, frames)| Extent { group, frames });
    }

    /// What the port's judge answers, if there is one.
    fn ask<T>(
        &mut self,
        table: &OriginState,
        (path, identity): (&Path, &Identity),
        ask: impl FnOnce(&mut ::port::Routes, u64) -> T,
    ) -> Option<T> {
        let port = table.routes.port();
        let Some(mut port) = port.filter(|_| !self.is_off) else {
            self.is_off = true;
            return None;
        };
        let routes = port.routes.as_mut()?;
        let id = *self.id.get_or_insert_with(|| {
            routes
                .judge(path.as_str(), named(identity))
                .expect("a path")
        });
        Some(ask(routes, id))
    }

    fn look(
        &mut self,
        table: &OriginState,
        of: (&Path, &Identity),
        now: Instant,
    ) -> Option<Verdict> {
        let samples = std::mem::take(&mut self.samples);
        let (verdict, calls) = self.ask(table, of, |routes, id| {
            routes.judge_looks(id, samples, time(now))
        })??;
        for call in calls {
            self.sweep = match call {
                Call::Sweep(number) => Some(number),
                Call::Rest => None,
            };
        }
        Some(verdict)
    }
}

fn same(ours: Option<Verdict>, theirs: Verdict, path: &Path) {
    assert_eq!(
        ours.as_ref().unwrap_or(&theirs),
        &theirs,
        "what a judge finds at {path}"
    );
}

/// There is no rival.
pub(super) fn nothing(
    twin: &mut Twin,
    table: &OriginState,
    of: (&Path, &Identity),
    active: &Active,
    now: Instant,
) {
    twin.begin(active);
    same(twin.look(table, of, now), Verdict::Nothing, of.0);
    assert_eq!(twin.sweep, None, "whether a sweep goes on");
}

/// The rival's route answered, or its source closed.
pub(super) fn answered(
    twin: &mut Twin,
    table: &OriginState,
    of: (&Path, &Identity),
    reach: &RivalReach,
) {
    let has_source = match reach {
        RivalReach::Attached(_) => true,
        RivalReach::Spent => false,
        RivalReach::Idle | RivalReach::Asking(_) => return,
    };
    twin.ask(table, of, |routes, id| {
        routes.judge_answered(id, has_source)
    });
}

impl JudgeTask {
    fn ask_port<T>(&mut self, ask: impl FnOnce(&mut ::port::Routes, u64) -> T) -> Option<T> {
        let table = self.shared.read();
        self.twin.ask(&table, (&self.path, &self.identity), ask)
    }

    pub(super) fn select(&mut self) {
        let now = time(self.timers.now());
        self.ask_port(|routes, id| routes.judge_selects(id, now));
        self.select_alone();
        self.watches_the_same();
    }

    /// Both watch the same route.
    fn watches_the_same(&mut self) {
        let Some(ours) = self.ask_port(|routes, id| routes.rival(id)) else {
            return;
        };
        let plain = |it: &::port::Other| (it.route, it.identity.clone(), it.is_minted);
        let theirs = self.rival.as_ref().map(|it| {
            (
                it.route,
                it.identity.as_str().to_string(),
                it.identity.is_minted(),
            )
        });
        assert_eq!(
            ours.as_ref().map(plain),
            theirs,
            "the rival at {}",
            self.path
        );
        if ours.is_none_or(|it| it.asked == Asked::Not) {
            self.twin.ahead = None;
        }
    }

    pub(super) fn judged_there(&mut self, judged: &Judged) {
        IS_SILENT.set(IS_SILENT.get() || matches!(judged, Judged::Silent(_)));
        let theirs = match judged {
            Judged::Ask(route) if self.twin.ahead.take() == Some(*route) => return,
            Judged::Ask(route) => Some(Verdict::Ask(*route)),
            Judged::Silent(live) => {
                Some(Verdict::Silent(live.as_str().to_string(), live.is_minted()))
            }
            Judged::Waiting => Some(Verdict::Until(self.quiet.deadline().map_or(u64::MAX, time))),
            Judged::Quiet => None,
        };
        let ours = self.twin.look(
            &self.shared.read(),
            (&self.path, &self.identity),
            self.timers.now(),
        );
        match (theirs, ours) {
            (Some(theirs), ours) => same(ours, theirs, &self.path),
            (None, Some(Verdict::Ask(route))) => self.twin.ahead = Some(route),
            (None, ours) => assert!(
                matches!(ours, None | Some(Verdict::Nothing)),
                "{ours:?} after a turn at {}",
                self.path
            ),
        }
        // The port has looked for the next rival already, and ends the sweep if there is none.
        if !self.twin.is_off && !matches!(judged, Judged::Quiet) {
            let theirs = self.sweep.0.is_some().then_some(self.sweep.1);
            assert_eq!(self.twin.sweep, theirs, "the sweep at {}", self.path);
        }
    }

    /// The next rival has its turn.
    pub(super) fn moved_there(&mut self) {
        self.watches_the_same();
    }

    pub(super) fn rival_stale(&mut self, route: u64, asked: &(Identity, u64)) -> bool {
        let theirs = self.rival_stale_alone(route, asked);
        let ours = self
            .ask_port(|routes, id| routes.is_judge_late(id, route, named(&asked.0)))
            .flatten();
        assert_eq!(
            ours.unwrap_or(theirs),
            theirs,
            "whether {route} answers a judge late"
        );
        theirs
    }
}

/// The judge has gone.
pub(super) fn ended(twin: &Twin, table: &OriginState) {
    if let (Some(id), Some(mut port)) = (twin.id, table.routes.port())
        && let Some(routes) = &mut port.routes
    {
        routes.judge_ended(id);
    }
}
