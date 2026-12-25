//! Our port of what follows a path beside moq-net's own, and what a script makes up around that. `patch.sh` adds this to moq-net's module
//! `follow`, and renames what this file has by the old name.

use std::cell::RefCell;
use std::collections::VecDeque;

use ::port::{Follower, Phase, Step};

use super::super::origin_impl::table_twin::{IS_ON, named};
use super::*;

/// What a script says in place of the listing and of the origin.
#[derive(Default)]
pub struct MadeUp {
    pub events: VecDeque<RouteEvent>,
    pub is_moved: bool,
    pub is_told: bool,
    /// What came of the last question.
    pub answer: Option<Result<broadcast::Consumer, Error>>,
}

thread_local! {
    pub static MADE_UP: RefCell<Option<MadeUp>> = const { RefCell::new(None) };
}

fn made_up<T>(ask: impl FnOnce(&mut MadeUp) -> T) -> Option<T> {
    MADE_UP.with_borrow_mut(|it| it.as_mut().map(ask))
}

fn poll<T>(it: Option<T>) -> Poll<T> {
    it.map_or(Poll::Pending, Poll::Ready)
}

pub(super) fn next(routes: &mut Routes, waiter: &kio::Waiter) -> Poll<Option<RouteEvent>> {
    made_up(|it| poll(it.events.pop_front().map(Some))).unwrap_or_else(|| routes.poll_next(waiter))
}

pub(super) fn is_moved(moved: &mut Moved, waiter: &kio::Waiter) -> bool {
    made_up(|it| it.is_moved).unwrap_or_else(|| moved.poll(waiter).is_ready())
}

pub(super) fn told(follow: &Follow, waiter: &kio::Waiter) -> Poll<()> {
    made_up(|it| poll(it.is_told.then_some(())))
        .unwrap_or_else(|| follow.poll_sources_synced(waiter))
}

pub(super) fn resolved(
    asked: &mut Requesting,
    waiter: &kio::Waiter,
) -> Poll<Result<broadcast::Consumer, Error>> {
    made_up(|it| poll(it.answer.take())).unwrap_or_else(|| kio::Task::poll(asked, waiter))
}

/// The port beside a [`Follow`] and the [`Following`] that has it, and the events that the second has yet to hear.
pub(super) struct Twin {
    port: Option<Follower>,
    heard: Vec<(Phase, String, Identity)>,
}

fn phase(kind: RouteKind) -> Phase {
    match kind {
        RouteKind::Start => Phase::Start,
        RouteKind::Update => Phase::Update,
        RouteKind::Restart => Phase::Restart,
        RouteKind::End => Phase::End,
        RouteKind::Offline => Phase::Offline,
    }
}

impl Twin {
    pub(super) fn new() -> Self {
        Self {
            port: IS_ON.get().then(|| Follower::new(None).expect("no name")),
            heard: Vec::new(),
        }
    }

    pub(super) fn pin(&mut self, identity: Option<&Identity>) {
        if self.port.is_some() {
            self.port = Some(Follower::new(identity.map(named)).expect("a name"));
        }
    }
}

/// What the port does next is what moq does.
pub(super) fn same(ours: Option<Step>, theirs: Step) {
    assert_eq!(ours.unwrap_or(theirs), theirs, "what a follower does next");
}

impl Follow {
    pub(super) fn fold(&mut self, event: RouteEvent) -> Option<RouteEvent> {
        let raw = (
            phase(event.kind),
            event.announce.prefix.as_str().to_string(),
            event.announce.route.identity().clone(),
        );
        let theirs = self.fold_alone(event);
        if let Some(port) = &mut self.twin.port {
            let ours = port.hear(raw.0, &raw.1, named(&raw.2)).expect("a path");
            assert_eq!(
                ours,
                theirs.as_ref().map(|it| phase(it.kind)),
                "what serves the path"
            );
            self.twin.heard.push(raw);
        }
        theirs
    }
}

impl Following {
    pub(super) fn settle(&mut self, waiter: &kio::Waiter) -> Result<bool, Error> {
        let changed = self.settle_alone(waiter)?;
        if let Some(port) = &mut self.follow.twin.port {
            for (kind, name, identity) in self.follow.twin.heard.drain(..) {
                assert!(port.hears(kind, &name, named(&identity)));
            }
        }
        Ok(changed)
    }

    /// What the port does next.
    pub(super) fn step_there(&mut self) -> Option<Step> {
        let waiter = kio::Waiter::noop();
        let last = self.last.as_ref().map(|it| &it.broadcast);
        let info = last.and_then(|it| match it.poll_closed(&waiter) {
            Poll::Ready(info) => Some(info.identity.clone()),
            Poll::Pending => None,
        });
        let moved = |identity: Identity| {
            self.consumer
                .moved(self.path.clone(), identity, self.identity.is_some())
        };
        let is_moved = info
            .clone()
            .flatten()
            .is_some_and(|it| is_moved(&mut moved(it), &waiter));
        let is_told = told(&self.follow, &waiter).is_ready();
        Some(
            self.follow
                .twin
                .port
                .as_mut()?
                .step(info.is_some(), is_moved, is_told),
        )
    }

    pub(super) fn settles_the_same(&self) {
        let theirs = self.handed == Handed::Initial && self.unseen;
        let is_answering = self
            .resolving
            .as_ref()
            .is_some_and(Requesting::awaiting_answer);
        if let Some(port) = &self.follow.twin.port {
            assert_eq!(
                port.is_settling(is_answering),
                theirs || is_answering,
                "whether an answer is on its way"
            );
        }
    }

    /// Whether it waits for an answer, and whether the first one is on its way.
    pub fn shown(&self) -> (bool, bool) {
        let is_asking = self.resolving.is_some();
        let is_answering = self
            .resolving
            .as_ref()
            .is_some_and(Requesting::awaiting_answer);
        (
            is_asking,
            is_answering || self.handed == Handed::Initial && self.unseen,
        )
    }

    /// The port hears the answer too.
    pub(super) fn answered(&mut self, answer: Option<&broadcast::Consumer>, is_same: bool) {
        if let Some(port) = &mut self.follow.twin.port {
            let is_told = match answer.map(|it| it.info().identity.as_ref()) {
                None => port.refused(),
                Some(identity) => port.found(identity.map(named), is_same).expect("a name"),
            };
            assert_eq!(is_told, !is_same, "whether the reader gets an answer");
        }
    }
}

/// What a listing that says no more than whether a path is there makes of an event.
pub fn is_present(kind: RouteKind, theirs: Option<bool>) {
    let ours = IS_ON.get().then(|| ::port::is_present(phase(kind)));
    assert_eq!(ours.unwrap_or(theirs), theirs, "whether a path is there");
}
