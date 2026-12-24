//! Runs the port beside each rendition of moq-hls. The port does all that the rendition's watcher has its grid do, and has to
//! list the same: after each step, and whenever something reads a playlist or a manifest. A child of moq-hls's
//! `export/rendition.rs`.

use std::collections::BTreeSet;
use std::ops::Deref;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, Weak};
use std::time::Duration;

use moq_net::Timestamp;

use super::super::grid::{Grid, Slot};
use super::super::log::{note, same, same_text};
use super::super::text::token;
use super::{Follow, Rendition, Run};

enum Call {
    Group(u64, Timestamp, Timestamp),
    Reach(Timestamp),
    End(Timestamp),
    Stop(Timestamp),
    Break,
    Finish(Option<Timestamp>, Option<Timestamp>),
    Declare,
}

/// The grid of a watcher, which remembers what it was told.
pub(super) struct Numbers {
    /// Which watcher has it.
    id: u64,
    grid: Grid,
    calls: Vec<Call>,
}

impl Deref for Numbers {
    type Target = Grid;

    fn deref(&self) -> &Grid {
        &self.grid
    }
}

impl Numbers {
    pub(super) fn new(length: Duration, skips: usize) -> Self {
        static IDS: AtomicU64 = AtomicU64::new(1);
        Self {
            id: IDS.fetch_add(1, Ordering::Relaxed),
            grid: Grid::new(length, skips),
            calls: Vec::new(),
        }
    }

    pub(super) fn group(&mut self, start: u64, pts: Timestamp, media: Timestamp) -> Vec<Slot> {
        self.calls.push(Call::Group(start, pts, media));
        self.grid.group(start, pts, media)
    }

    pub(super) fn reach(&mut self, at: Timestamp) -> Vec<Slot> {
        self.calls.push(Call::Reach(at));
        self.grid.reach(at)
    }

    pub(super) fn end(&mut self, at: Timestamp) -> Vec<Slot> {
        self.calls.push(Call::End(at));
        self.grid.end(at)
    }

    pub(super) fn declare(&mut self, at: Timestamp) {
        self.calls.push(Call::Declare);
        self.grid.declare(at);
    }

    pub(super) fn stop(&mut self, at: Timestamp) -> Vec<Slot> {
        self.calls.push(Call::Stop(at));
        self.grid.stop(at)
    }

    pub(super) fn break_continuity(&mut self) -> Vec<Slot> {
        self.calls.push(Call::Break);
        self.grid.break_continuity()
    }

    pub(super) fn finish(&mut self, reach: Option<Timestamp>, end: Option<Timestamp>) -> Vec<Slot> {
        self.calls.push(Call::Finish(reach, end));
        self.grid.finish(reach, end)
    }
}

#[derive(Default)]
enum State {
    /// Nothing was listed yet.
    #[default]
    New,
    Beside {
        port: port::Rendition,
        watcher: u64,
        /// The end of the track, until the rendition ends too.
        end: Option<(Option<Timestamp>, Option<Timestamp>)>,
    },
    /// The rendition did what the port hasn't got yet.
    Apart(&'static str),
}

/// What a playlist may have, so that we see that the streams reach each.
const MARKS: [&str; 5] = [
    "EXTINF",
    "GAP",
    "DISCONTINUITY-SEQUENCE",
    "ENDLIST",
    "DATE-TIME",
];

#[derive(Default)]
pub(super) struct Twin {
    state: Mutex<State>,
    agreed: AtomicU64,
    marks: Mutex<BTreeSet<&'static str>>,
}

impl Drop for Twin {
    fn drop(&mut self) {
        let end = match self.state.get_mut() {
            Ok(State::New) | Err(_) => return,
            Ok(State::Beside { .. }) => "to the end",
            Ok(State::Apart(why)) => *why,
        };
        note("rendition", self.agreed.load(Ordering::Relaxed), end);
        for mark in self.marks.get_mut().expect("marks lock poisoned").iter() {
            note("a rendition with", 1, mark);
        }
    }
}

fn time(it: Timestamp) -> port::Timestamp {
    let scale = it
        .scale()
        .expect("the export places only scaled timestamps")
        .as_u64();
    port::timestamp(it.value(), scale).expect("moq has it")
}

fn step(port: &mut port::Rendition, calls: Vec<Call>) {
    let mut calls = calls.into_iter().peekable();
    while let Some(call) = calls.next() {
        match call {
            Call::Group(start, pts, media) => {
                // As `Follow::first` does it.
                let Some(Call::Reach(reach)) = calls.next() else {
                    panic!("a group comes with what it reached");
                };
                port.group(start, time(pts), time(media), time(reach));
            }
            Call::Reach(at) => port.reach(time(at)),
            Call::End(at) => port.end(time(at)),
            Call::Stop(at) => port.stop(time(at)),
            Call::Break => port.break_continuity(),
            Call::Declare | Call::Finish(..) => unreachable!("taken out before"),
        }
    }
}

impl Follow {
    /// The port lists what this just did.
    pub(super) fn beside(&mut self, rendition: &Weak<Rendition>) {
        let mut calls = std::mem::take(&mut self.grid.calls);
        let Some(rendition) = rendition.upgrade() else {
            return;
        };
        let claim = {
            let claim = rendition.claim();
            (claim.start, claim.retired)
        };
        let max_age = *rendition.max_age.lock().expect("max age lock poisoned");
        let mut guard = rendition.twin.state.lock().expect("twin lock poisoned");
        if let State::New = *guard {
            *guard = State::Beside {
                port: port::Rendition::new(
                    u64::try_from(rendition.interval.as_nanos()).unwrap_or(u64::MAX),
                    rendition.fanout.window.as_nanos(),
                ),
                watcher: self.grid.id,
                end: None,
            };
        }
        let State::Beside { port, watcher, end } = &mut *guard else {
            return;
        };
        let why = if self.after.is_some() || claim.0 != 0 || !rendition.lineage().is_empty() {
            Some("it goes on after another")
        } else if claim.1 {
            Some("another goes on after it")
        } else if *watcher != self.grid.id {
            Some("another watcher")
        } else if calls.iter().any(|it| matches!(it, Call::Declare)) {
            Some("another picture size")
        } else if rendition.target_duration != port.target_duration() {
            Some("the target duration of the one before it")
        } else {
            None
        };
        if let Some(why) = why {
            *guard = State::Apart(why);
            return;
        }
        if let Some(&Call::Finish(reach, at)) = calls.last() {
            *end = Some((reach, at));
            calls.pop();
        }
        port.set_max_age(max_age.map(|it| it.as_nanos()));
        step(port, calls);
        let is_ended = end.is_some();
        drop(guard);
        if !is_ended {
            rendition.port_same();
        }
    }
}

impl Rendition {
    pub(super) fn apart(&self, why: &'static str) {
        let mut guard = self.twin.state.lock().expect("twin lock poisoned");
        if let State::Beside { .. } = *guard {
            *guard = State::Apart(why);
        }
    }

    /// The watcher is done.
    pub(super) fn port_ended(&self) {
        let mut guard = self.twin.state.lock().expect("twin lock poisoned");
        let State::Beside { port, end, .. } = &mut *guard else {
            return;
        };
        match end.take() {
            Some((reach, end)) => port.finish(reach.map(time), end.map(time)),
            None if port.is_finished() => {}
            None => {
                *guard = State::Apart("it left the catalog");
                return;
            }
        }
        drop(guard);
        self.port_same();
    }

    pub(super) fn port_failed(&self) {
        if let State::Beside { port, .. } =
            &mut *self.twin.state.lock().expect("twin lock poisoned")
        {
            port.fail();
        }
        self.port_same();
    }

    fn names(&self, tag: Option<&str>, run: &Run, init: &str) -> port::Names {
        port::Names::new(
            token(tag.unwrap_or(&self.tag)),
            run.generation.as_deref().map(token),
            token(init),
        )
    }

    fn port_clock(&self) -> Option<port::Clock> {
        let wall = self.clock.as_ref()?.wall();
        let scale = wall.scale().expect("a clock has a scale").as_u64();
        Some(
            port::Clock::new(
                wall.value(),
                u32::try_from(scale).expect("a clock has 32 bits"),
            )
            .expect("a clock"),
        )
    }

    /// Both list the same now.
    pub(super) fn port_same(&self) {
        let run = self.run();
        // Its init segment comes later, from media.
        let init = run
            .init
            .as_ref()
            .map_or("0123abcd", |it| &it.hash)
            .to_string();
        let window = self.live.window();
        let real = self
            .snapshot_as(run.generation.clone(), false)
            .map(|(mut it, _)| {
                it.part_target = None;
                it.open = None;
                it.skip = false;
                let is_none = it.segments.is_empty() && !it.finished;
                (!is_none).then(|| super::super::render_media(&it, &init, None))
            });
        let mut guard = self.twin.state.lock().expect("twin lock poisoned");
        let State::Beside { port, .. } = &mut *guard else {
            return;
        };
        if self.media.sibling && window.ended != port.is_finished() {
            *guard = State::Apart("the broadcast of its track ended");
            return;
        }
        if self.media.refusal().is_some() {
            *guard = State::Apart("it may not be read");
            return;
        }
        let tag = window.segments.first().map(|it| &*it.tag);
        let names = self.names(tag, &run, &init);
        let playlist = port.media_playlist(&names, self.port_clock(), None);
        match real {
            Ok(None) => same("a playlist", &None, &playlist),
            Ok(Some(real)) => {
                same_text("a playlist", &real, &playlist.unwrap_or_default());
                let mut marks = self.twin.marks.lock().expect("marks lock poisoned");
                marks.extend(MARKS.iter().filter(|it| real.contains(*it)));
                if self.live.shortened() {
                    marks.insert("less than its window");
                }
            }
            Err(_) => same("a failure", &(None, true), &(playlist, port.is_finished())),
        }
        for row in &window.segments {
            assert_eq!(Some(&*row.tag), tag, "a watcher has one tag");
            let groups = row.groups.prefix(usize::MAX);
            same("a segment", &Some(groups), &port::groups(port, row.segment));
            let millis = super::super::span(row.media).as_millis();
            let millis = u64::try_from(millis).expect("a test has a sane clock");
            let real = self.live.segment_number_at(&row.tag, millis);
            let real = real.and_then(|it| self.live.row(&row.tag, it));
            let real = real.as_ref().map(|it| it.groups.prefix(usize::MAX));
            same(
                "a segment by its time",
                &real,
                &port::groups_at(port, millis),
            );
        }
        let ends = window.segments.first().zip(window.segments.last());
        for beyond in [
            ends.and_then(|it| it.0.segment.checked_sub(1)),
            ends.map(|it| it.1.segment + 1),
        ] {
            same(
                "no segment",
                &None,
                &beyond.and_then(|it| port::groups(port, it)),
            );
        }
        self.twin.agreed.fetch_add(1, Ordering::Relaxed);
        drop(guard);
        if run.init.is_some() {
            // It calls `same_timeline`.
            let _ = self.representation();
        }
    }

    /// Something reads this playlist.
    pub(super) fn same_playlist(&self, query: Option<&str>, run: &Run, init: &str, real: &str) {
        let tag = self.live.window().segments.first().map(|it| it.tag.clone());
        let guard = self.twin.state.lock().expect("twin lock poisoned");
        let State::Beside { port, .. } = &*guard else {
            return;
        };
        let names = self.names(tag.as_deref(), run, init);
        let port = port.media_playlist(&names, self.port_clock(), query.map(str::as_bytes));
        same_text("a playlist that is read", real, &port.unwrap_or_default());
        self.twin.agreed.fetch_add(1, Ordering::Relaxed);
    }

    /// Something reads this timeline.
    pub(super) fn same_timeline(&self, segments: &[(u64, u64)], depth: Duration) {
        let guard = self.twin.state.lock().expect("twin lock poisoned");
        let State::Beside { port, .. } = &*guard else {
            return;
        };
        let timeline: Vec<_> = port
            .timeline()
            .iter()
            .map(|it| (it.start, it.duration))
            .collect();
        same("a timeline", &segments, &&*timeline);
        same("a depth", &depth.as_nanos(), &port.depth());
        self.twin.agreed.fetch_add(1, Ordering::Relaxed);
    }
}
