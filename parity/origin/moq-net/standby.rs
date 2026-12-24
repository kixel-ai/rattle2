//! Our port's `Lag` beside moq-net's standby, and copies that a script makes up. `patch.sh` adds this to moq-net's module `standby`.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;

use ::port::Look;

use super::super::origin_impl::table_twin::IS_ON;
use super::*;
use crate::model::track::{Debt, DebtOf};

/// What a script says in place of a copy and of another route's feed.
#[derive(Clone)]
pub struct MadeUp {
    /// The frames that the other route reports next.
    pub reports: Vec<(u64, u64)>,
    pub is_accepted: bool,
    pub is_over: bool,
    /// Of each group, the first frame that the copy lacks, and whether it got some.
    pub debts: [(Option<u64>, bool); 4],
    pub reach: Option<(u64, usize)>,
    pub budget: Duration,
}

thread_local! {
    /// By probe, but for the one of the script's own standby.
    pub static MADE_UP: RefCell<HashMap<u64, MadeUp>> = RefCell::default();

    /// Whose feed opens next.
    pub static OPENS: Cell<Option<u64>> = const { Cell::new(None) };

    /// The script's own standby is having a look.
    pub static IS_LOOKING: Cell<bool> = const { Cell::new(false) };
}

/// What `MADE_UP` has for the script's own standby.
pub const STANDBY: u64 = u64::MAX;

/// Something of what a script made up, if it did.
pub fn made_up<T>(of: u64, ask: impl FnOnce(&mut MadeUp) -> T) -> Option<T> {
    MADE_UP.with_borrow_mut(|all| all.get_mut(&of).map(ask))
}

/// Has the next feed be the one that a script made up for this probe, if it did.
pub fn opens(of: u64) {
    OPENS.set(
        MADE_UP
            .with_borrow(|all| all.contains_key(&of))
            .then_some(of),
    );
}

/// Whether the feed is over.
pub(super) fn read(of: u64, is_reading: &mut bool, report: &mut dyn FnMut(u64, u64)) -> bool {
    let (reports, is_over) = made_up(of, |it| {
        *is_reading |= it.is_accepted;
        (
            if *is_reading {
                std::mem::take(&mut it.reports)
            } else {
                Vec::new()
            },
            it.is_over,
        )
    })
    .unwrap_or_default();
    for (group, frame) in reports {
        report(group, frame);
    }
    is_over
}

pub(super) fn debts(copy: &track::Consumer, waiter: &kio::Waiter, f: &mut dyn FnMut(DebtOf<'_>)) {
    if !IS_LOOKING.get() {
        return copy.debts(waiter, f);
    }
    let debts = made_up(STANDBY, |it| it.debts).expect("the script's own");
    f(&|group, frames| {
        let (lacking, delivered) = debts[group as usize % 4];
        Debt {
            lacking: lacking.map(|it| it.max(*frames.start())),
            delivered,
        }
    });
}

pub(super) fn progress(copy: &track::Consumer, waiter: &kio::Waiter) -> Option<(u64, usize)> {
    if !IS_LOOKING.get() {
        return copy.progress(waiter);
    }
    made_up(STANDBY, |it| it.reach).expect("the script's own")
}

pub fn nanos(span: Duration) -> u64 {
    span.as_nanos().try_into().unwrap_or(u64::MAX)
}

pub fn time(at: Instant) -> u64 {
    nanos(at.saturating_duration_since(Instant::ZERO))
}

pub(super) struct Twin(Option<::port::Lag>);

impl std::fmt::Debug for Twin {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Twin")
    }
}

/// What the port made of the same look.
pub(super) fn same(ours: Option<Look>, theirs: Look) {
    assert_eq!(ours.unwrap_or(theirs), theirs, "what a standby sees");
}

impl Twin {
    pub(super) fn new(budget: Duration, doublings: u32, now: Instant) -> Self {
        Self(
            IS_ON
                .get()
                .then(|| ::port::Lag::new(nanos(budget), doublings, time(now))),
        )
    }

    pub(super) fn accept(&mut self, now: Instant) {
        if let Some(port) = &mut self.0 {
            port.accept(time(now));
        }
    }

    pub(super) fn look(
        &mut self,
        budget: Duration,
        reach: Option<(u64, usize)>,
        is_over: bool,
        settle: Option<Instant>,
        now: Instant,
    ) -> Option<Look> {
        let port = self.0.as_mut()?;
        port.ask(nanos(budget));
        let extent = reach.map(|(group, frames)| ::port::Extent { group, frames });
        Some(port.look(extent, is_over, settle.map(time), time(now)))
    }
}

fn plain(debt: Debt) -> ::port::Debt {
    ::port::Debt {
        lacking: debt.lacking,
        is_delivered: debt.delivered,
    }
}

impl Evidence {
    pub(super) fn report(
        &mut self,
        copy: Option<&track::Consumer>,
        group: u64,
        frame: u64,
        now: Instant,
    ) {
        if let Some(port) = &mut self.twin.0 {
            let mut debt = None;
            if let Some(copy) = copy {
                debts(copy, &kio::Waiter::noop(), &mut |debt_of| {
                    debt = Some(plain(debt_of(group, frame..=frame)))
                });
            }
            port.ask(nanos(self.budget));
            port.report(group, frame, debt, time(now));
        }
        self.report_alone(copy, group, frame, now);
        self.owes_the_same();
    }

    pub(super) fn settle(&mut self, copy: &track::Consumer, waiter: &kio::Waiter) {
        if let Some(port) = &mut self.twin.0
            && port.owes()
        {
            let mut found = Vec::new();
            let owed = ::port::owed(port);
            debts(copy, &kio::Waiter::noop(), &mut |debt_of| {
                found.extend(
                    owed.iter()
                        .map(|it| plain(debt_of(it.group, it.first..=it.last))),
                );
            });
            ::port::settle(port, found);
        }
        self.settle_alone(copy, waiter);
        self.owes_the_same();
    }

    fn owes_the_same(&self) {
        let Some(port) = &self.twin.0 else { return };
        let theirs = self
            .owed
            .iter()
            .map(|it| (it.group, it.first, it.last, time(it.at), time(it.latest)));
        let ours = ::port::owed(port);
        let ours = ours
            .iter()
            .map(|it| (it.group, it.first, it.last, it.at, it.latest));
        assert!(
            ours.clone().eq(theirs.clone()),
            "owed: {:?}, {:?}",
            ours.collect::<Vec<_>>(),
            theirs.collect::<Vec<_>>()
        );
    }
}

/// What a script sees of its standby.
impl Standby {
    pub fn shown(&self) -> (Option<Instant>, Vec<[u64; 5]>, bool) {
        let owed = self.evidence.owed.iter();
        let owed = owed
            .map(|it| [it.group, it.first, it.last, time(it.at), time(it.latest)])
            .collect();
        (self.deadline.deadline(), owed, self.fired)
    }
}
