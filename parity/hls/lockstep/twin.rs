//! Runs the port beside the renditions of moq-hls. The port does all that a rendition's watcher has its grid do, and has to list
//! the same: after each step, and whenever something reads a playlist or a manifest. A child of moq-hls's
//! `export/rendition.rs`.
//!
//! moq-hls has one `Rendition` for each track that a playlist goes through. The port has one for all of them.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Deref;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, Weak};
use std::time::Duration;

use hang::catalog::Reference;
use moq_net::Timestamp;

use super::super::grid::{Grid, Slot};
use super::super::log::{note, same, same_text};
use super::super::text::token;
use super::beside::Parts;
use super::segments::At;
use super::{Config, Follow, Read, Rendition};

/// The init segment of a rendition that has none yet, so that we see its rows too.
const INIT: &str = "0123abcd";

/// Then moq-hls gives the segments that there still are the name of that run. In the port they keep the one that they had, and either
/// way no playlist has them.
const LATE_RUN: &str = "another run started after the catalog failed";

enum Call {
    Group(u64, Timestamp, Timestamp),
    Reach(Timestamp),
    /// The newest group ended, whether or not moq-hls leaves its segment to another config.
    End(Timestamp),
    Stop(Timestamp),
    Break,
    Finish(End),
}

/// Where a track ended: its last frame and its content.
type End = (Option<Timestamp>, Option<Timestamp>);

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
        self.calls.push(Call::End(at));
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
        self.calls.push(Call::Finish((reach, end)));
        self.grid.finish(reach, end)
    }
}

/// What a playlist may have, so that we see that the streams reach each.
const MARKS: [&str; 5] = [
    "EXTINF",
    "GAP",
    "DISCONTINUITY-SEQUENCE",
    "ENDLIST",
    "DATE-TIME",
];

/// What the playlists of a broadcast share.
pub(crate) struct Names {
    counts: port::Counts,
    /// The playlists of each name that something still reads, or did until another joined.
    all: BTreeMap<Vec<u8>, BTreeMap<u64, Named>>,
}

/// moq-hls counts the discontinuities of a name for all of its playlists together, and the port for each.
#[derive(Default)]
struct Named {
    /// Whether another had one since.
    is_changed: bool,
    /// Whether the port no longer counts its own.
    is_apart: bool,
    is_gone: bool,
}

impl Names {
    pub(crate) fn new() -> Self {
        Self {
            counts: port::Counts::new(),
            all: BTreeMap::new(),
        }
    }

    pub(crate) fn restart(&mut self) {
        self.counts.restart();
    }

    pub(crate) fn forget(&mut self) {
        self.counts.forget();
        self.all.retain(|_, all| {
            all.retain(|_, it| !it.is_gone);
            !all.is_empty()
        });
    }

    fn named(&mut self, name: &[u8], id: u64) -> &mut Named {
        let all = self.all.get_mut(name);
        all.and_then(|it| it.get_mut(&id)).expect("it joined")
    }

    /// Playlist `id` had a discontinuity, or nobody counts them anymore.
    fn change(&mut self, name: &[u8], id: u64) {
        let others = self.all.get_mut(name).into_iter().flatten();
        others
            .filter(|it| *it.0 != id)
            .for_each(|it| it.1.is_changed = true);
    }
}

/// The port of one playlist, whatever tracks it goes through.
pub(super) struct Chain {
    id: u64,
    pub(super) port: port::Rendition,
    /// How many discontinuities it had.
    count: u64,
    /// Which of its renditions is read, and which is the newest. Each has the number of its source.
    pub(super) reading: u64,
    pub(super) newest: u64,
    /// The newest.
    rendition: Weak<Rendition>,
    /// The tag that the port has for the newest.
    tag: Arc<str>,
    /// The newest left the catalog, and the port hasn't heard of it, as another may replace it at once.
    is_retired: bool,
    /// The catalog failed, so no playlist lists what moq-hls still reads.
    pub(super) is_over: bool,
    /// Why the port no longer goes along.
    pub(super) apart: Option<&'static str>,
    name: Vec<u8>,
    names: Arc<Mutex<Names>>,
    pub(super) beside: Parts,
    pub(super) agreed: u64,
    pub(super) marks: BTreeSet<&'static str>,
}

impl Chain {
    /// The port no longer goes along.
    pub(super) fn leave_behind(&mut self, why: &'static str) {
        if self.apart.is_none() {
            self.apart = Some(why);
            let mut names = lock(&self.names);
            names.change(&self.name, self.id);
            names.named(&self.name, self.id).is_apart = true;
        }
    }

    /// After the port did something.
    fn go_on(&mut self) {
        if !self.port.is_waiting() {
            self.reading = self.newest;
        }
        let count = self.port.discontinuity();
        let mut names = lock(&self.names);
        names.counts.reach(&self.name, count);
        if count > self.count {
            names.change(&self.name, self.id);
        }
        let is_changed = names.named(&self.name, self.id).is_changed;
        drop(names);
        if is_changed {
            self.leave_behind("another of its name had a discontinuity");
        }
        self.count = count;
    }

    fn restart(&mut self, generation: Option<port::Token>) {
        self.port.restart(generation);
        // That one is in all.
        self.count = self.port.discontinuity();
        self.go_on();
    }

    /// The newest left the catalog, and none replaced it.
    pub(super) fn retire(&mut self) {
        if std::mem::take(&mut self.is_retired) {
            self.port.retire();
            self.go_on();
        }
    }

    fn replace(&mut self, rendition: &Rendition, tag: Arc<str>) {
        self.newest += 1;
        self.port.replace(rendition.port_source(self.newest, &tag));
        self.tag = tag;
        self.go_on();
    }
}

impl Drop for Chain {
    fn drop(&mut self) {
        if let Ok(mut names) = self.names.lock() {
            names.counts.leave(&self.name);
            names.named(&self.name, self.id).is_gone = true;
        }
        note("playlist", self.agreed, self.apart.unwrap_or("to the end"));
        for mark in &self.marks {
            note("a playlist with", 1, mark);
        }
    }
}

pub(super) struct Place {
    pub(super) chain: Arc<Mutex<Chain>>,
    /// Its number in the chain.
    turn: AtomicU64,
}

/// What a rendition has of its playlist's port.
#[derive(Default)]
pub(super) struct Twin {
    pub(super) place: OnceLock<Place>,
    /// The grid of its watcher.
    watcher: OnceLock<u64>,
    /// The end of its track, until the rendition ends too.
    end: Mutex<Option<End>>,
    /// How often its window lost all rows, as the port knows of.
    resets: AtomicU64,
}

pub(super) fn lock<T>(it: &Mutex<T>) -> MutexGuard<'_, T> {
    it.lock().expect("twin lock poisoned")
}

fn time(it: Timestamp) -> port::Timestamp {
    let scale = it
        .scale()
        .expect("the export places only scaled timestamps")
        .as_u64();
    port::timestamp(it.value(), scale).expect("moq has it")
}

fn step(
    port: &mut port::Rendition,
    calls: Vec<Call>,
    read: Option<Read>,
    size: Option<(u32, u32)>,
) {
    let mut calls = calls.into_iter().peekable();
    while let Some(call) = calls.next() {
        match call {
            Call::Group(start, pts, media) => {
                // As `Follow::first` does it.
                let Some(Call::Reach(reach)) = calls.next() else {
                    panic!("a group comes with what it reached");
                };
                let size = size.map(|(width, height)| port::size(width, height));
                port.group(start, time(pts), time(media), time(reach), size);
            }
            Call::Reach(at) => port.reach(time(at)),
            Call::End(at) => port.end(time(at)),
            Call::Stop(at) => port.stop(read.map(|it| it.0), time(at)),
            Call::Break => port.break_continuity(),
            Call::Finish(..) => unreachable!("taken out before"),
        }
    }
}

impl Follow {
    /// The port lists what this just did, after which the watcher may be done.
    pub(super) fn beside(
        &mut self,
        rendition: &Weak<Rendition>,
        read: Option<Read>,
        size: Option<(u32, u32)>,
        is_done: bool,
    ) {
        let mut calls = std::mem::take(&mut self.grid.calls);
        let Some(rendition) = rendition.upgrade() else {
            return;
        };
        let watcher = *rendition.twin.watcher.get_or_init(|| self.grid.id);
        let max_age = *rendition.max_age.lock().expect("max age lock poisoned");
        let is_listing = rendition.live.lists();
        let place = rendition.place();
        let mut guard = lock(&place.chain);
        let it = &mut *guard;
        if watcher != self.grid.id {
            it.leave_behind("another watcher");
        } else if rendition.media.sibling && !is_listing {
            it.leave_behind("the broadcast of its track ended");
        }
        if it.apart.is_some() {
            return;
        }
        if place.turn() == it.newest {
            it.retire();
            if self.tag != it.tag {
                // Now it knows which broadcast has its track. Nothing was read, so the port forgets the other tag.
                it.replace(&rendition, self.tag.clone());
                place.turn.store(it.newest, Ordering::Relaxed);
            }
            it.port.set_max_age(max_age.map(|it| it.as_nanos()));
            it.rendition = Arc::downgrade(&rendition);
        }
        if let Some(Call::Finish(end)) = calls.pop_if(|it| matches!(it, Call::Finish(_))) {
            *lock(&rendition.twin.end) = Some(end);
        }
        let turn = place.turn();
        // moq-hls also reads on what no playlist lists after a restart.
        if !it.is_over && turn >= it.reading {
            same("the track that is read", &turn, &it.reading);
            step(&mut it.port, calls, read, size);
            it.go_on();
            if turn == it.reading {
                it.port.doubt(self.pending_gap.is_some());
            }
        }
        drop(guard);
        rendition.port_reset();
        // As `poll_retired` says. Then it ends, before anything else happens.
        let claim = rendition.claim();
        let is_done = is_done || claim.retired && !claim.pending;
        drop(claim);
        if !is_done {
            rendition.port_same();
        }
    }
}

impl Place {
    pub(super) fn turn(&self) -> u64 {
        self.turn.load(Ordering::Relaxed)
    }
}

impl Rendition {
    /// Its place beside the port, which it gets here if nothing had it join.
    fn place(self: &Arc<Self>) -> &Place {
        self.twin.place.get_or_init(|| {
            static IDS: AtomicU64 = AtomicU64::new(1);
            let id = IDS.fetch_add(1, Ordering::Relaxed);
            let names = self.fanout.names.clone();
            let name = format!("{}/{}", self.kind.as_str(), self.name).into_bytes();
            let mut all = lock(&names);
            let count = all.counts.join(name.clone());
            let others = all.all.entry(name.clone()).or_default();
            let is_behind = others.values().any(|it| it.is_apart);
            others.insert(id, Named::default());
            drop(all);
            let source = self.port_source(0, &self.tag);
            let mut port = port::Rendition::new(source, self.fanout.window.as_nanos(), count);
            port.raise_target_duration(self.target_duration);
            port.label(self.generation().as_deref().map(token));
            let mut beside = Parts::default();
            if let Some(rate) = self.port_rate() {
                port.declare_rate(rate.to_bits());
                beside.has_target = self.part_target.get().is_some();
            }
            let mut chain = Chain {
                id,
                port,
                count,
                reading: 0,
                newest: 0,
                rendition: Arc::downgrade(self),
                tag: self.tag.clone(),
                is_retired: false,
                is_over: false,
                apart: None,
                name,
                names,
                beside,
                agreed: 0,
                marks: BTreeSet::new(),
            };
            if is_behind {
                chain.leave_behind("another of its name left the port behind");
            }
            Place {
                chain: Arc::new(Mutex::new(chain)),
                turn: AtomicU64::new(0),
            }
        })
    }

    fn port_source(&self, id: u64, tag: &str) -> port::Source {
        // As `continues` has it.
        let broadcast = match &self.config {
            Config::Video(config) => config.broadcast().cloned(),
            Config::Audio(config) => config.broadcast().cloned(),
        };
        port::source(
            id,
            format!("{broadcast:?} {}", self.track()).into_bytes(),
            token(tag),
            u64::try_from(self.interval.as_nanos()).expect("a test has a sane interval"),
            match &self.config {
                Config::Video(config) => config
                    .coded_width
                    .zip(config.coded_height)
                    .map(|(width, height)| port::size(width, height)),
                Config::Audio(_) => None,
            },
        )
    }

    /// Its port, unless that is another's by now or no longer goes along.
    pub(super) fn port_as_newest(&self) -> Option<MutexGuard<'_, Chain>> {
        let place = self.twin.place.get()?;
        let chain = lock(&place.chain);
        (chain.apart.is_none() && chain.newest == place.turn()).then_some(chain)
    }

    pub(super) fn apart(&self, why: &'static str) {
        if let Some(place) = self.twin.place.get() {
            lock(&place.chain).leave_behind(why);
        }
    }

    /// It goes on after `retired`, which had the same playlist.
    pub(super) fn port_after(&self, retired: &Rendition) {
        let Some(place) = retired.twin.place.get() else {
            return;
        };
        let mut chain = lock(&place.chain);
        chain.is_retired = false;
        chain.replace(self, self.tag.clone());
        let turn = AtomicU64::new(chain.newest);
        drop(chain);
        let chain = place.chain.clone();
        let is_new = self.twin.place.set(Place { chain, turn }).is_ok();
        assert!(is_new, "it is after one other");
    }

    /// It is in the catalog.
    pub(in super::super) fn port_joined(self: &Arc<Self>) {
        lock(&self.place().chain).rendition = Arc::downgrade(self);
        self.port_same();
    }

    /// The catalog has another in its place, or none.
    pub(super) fn port_retired(&self) {
        if self.is_cleared() {
            self.apart("a test took its rows");
        }
        if let Some(mut chain) = self.port_as_newest() {
            chain.is_retired = true;
        }
    }

    pub(super) fn port_label(&self) {
        let generation = self.generation();
        if let Some(mut chain) = self.port_as_newest() {
            if chain.is_over {
                return chain.leave_behind(LATE_RUN);
            }
            chain.port.label(generation.as_deref().map(token));
        }
    }

    /// Whether the window lost all rows without the port.
    pub(super) fn is_cleared(&self) -> bool {
        self.live.resets() != self.twin.resets.load(Ordering::Relaxed)
    }

    /// The port knows that the window lost all rows.
    fn port_reset(&self) {
        let resets = self.live.resets();
        self.twin.resets.store(resets, Ordering::Relaxed);
    }

    pub(super) fn port_restart(&self) {
        self.port_reset();
        let generation = self.generation();
        if let Some(mut chain) = self.port_as_newest() {
            if chain.is_over {
                return chain.leave_behind(LATE_RUN);
            }
            chain.retire();
            chain.restart(generation.as_deref().map(token));
        }
    }

    pub(super) fn port_cut(&self) {
        if let Some(mut chain) = self.port_as_newest() {
            chain.retire();
            chain.port.cut();
            chain.go_on();
        }
    }

    /// moq-hls ends a playlist as soon as it looks whether the broadcast of its track closed, and the port when it is told.
    pub(super) fn port_sibling(&self) {
        if !self.media.sibling || !self.live.window().ended {
            return;
        }
        let has_ended = self
            .port_as_newest()
            .is_none_or(|it| it.port.is_finished());
        if has_ended {
            return;
        }
        let is_seen = self.claim().seen.is_some();
        if is_seen {
            return self.apart("the broadcast of its track ended");
        }
        self.port_done(|port| port.finish(None, None));
    }

    /// The watcher is done.
    pub(super) fn port_ended(&self, was_listing: bool) {
        if self.media.sibling && !was_listing {
            return self.apart("the broadcast of its track ended");
        }
        let (is_retired, seen) = {
            let claim = self.claim();
            (claim.retired, claim.seen)
        };
        let end = lock(&self.twin.end).take();
        if end.is_none() && !is_retired && seen.is_some() {
            return self.apart("a test ended it");
        }
        self.port_done(|port| match end {
            Some((reach, end)) => port.finish(reach.map(time), end.map(time)),
            None if port.is_finished() => {}
            // It never got a track.
            None if !is_retired => port.finish(None, None),
            None => same("whether a track that was replaced is read", &false, &true),
        });
    }

    pub(super) fn port_failed(&self, err: &crate::Error) {
        if self.media.sibling && self.live.window().failed.is_some() {
            // See `port_sibling`. Until its watcher knows too, moq-hls still lets it fail.
            let has_ended = self
                .port_as_newest()
                .is_some_and(|it| it.port.standing().phase == port::Phase::Ended);
            if has_ended {
                return self.apart("the broadcast of its track ended");
            }
        }
        if let crate::Error::CatalogFailed { .. } = err {
            // All renditions fail, in any order, and then they are compared.
            if let Some(place) = self.twin.place.get() {
                let mut chain = lock(&place.chain);
                chain.port.fail_all();
                chain.is_over = true;
            }
        } else {
            self.port_done(port::Rendition::fail);
        }
    }

    /// It lists no more.
    fn port_done(&self, done: impl FnOnce(&mut port::Rendition)) {
        let Some(place) = self.twin.place.get() else {
            return;
        };
        let mut chain = lock(&place.chain);
        if chain.apart.is_some() {
            return;
        }
        if place.turn() == chain.newest {
            chain.retire();
        }
        if place.turn() == chain.reading {
            done(&mut chain.port);
            chain.go_on();
        }
        let newest = chain.rendition.upgrade();
        drop(chain);
        if let Some(newest) = newest {
            newest.port_same();
        }
    }

    /// It lists no more, though it may not have said how it ended.
    pub(super) fn port_closed(&self) {
        let Some(place) = self.twin.place.get() else {
            return;
        };
        let mut chain = lock(&place.chain);
        if place.turn() == chain.reading && !chain.is_over && !chain.port.is_finished() {
            chain.leave_behind("it closed without an end");
        }
        // Once it is closed without a row, the playlist lets go of it, as `port_same` says.
        let newest = chain.rendition.upgrade();
        drop(chain);
        if let Some(newest) = newest
            && !std::ptr::eq(&*newest, self)
        {
            newest.inherited(&newest.live.window().segments);
        }
    }

    pub(crate) fn port_clock(&self) -> Option<port::Clock> {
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

    /// Gives the port each init segment that there is, or `other` for one that isn't built.
    pub(super) fn port_with_inits(&self, other: Option<&str>) -> Option<MutexGuard<'_, Chain>> {
        let mut inits: Vec<_> = self
            .lineage()
            .iter()
            .filter_map(|it| Some((it.twin.place.get()?.turn(), it.built_init(&it.run()))))
            .collect();
        inits.push((self.twin.place.get()?.turn(), self.run().init));
        let mut chain = self.port_as_newest()?;
        for (id, init) in inits {
            let init = init.as_ref().map(|it| &*it.hash).or(other);
            chain.port.set_init(id, init.map(token));
        }
        Some(chain)
    }

    /// Both list the same now. It holds no lock of moq-hls while it holds the port, nor the other way around.
    pub(in super::super) fn port_same(&self) {
        // After an event of an older one, the playlist is still the newest's.
        let Some(place) = self.twin.place.get() else {
            return;
        };
        let newest = lock(&place.chain).rendition.upgrade();
        if let Some(newest) = newest
            && !std::ptr::eq(&*newest, self)
        {
            return newest.port_same();
        }
        if self.port_as_newest().is_none() {
            return;
        }
        if self.media.refusal().is_some() || self.media.is_minted() {
            return self.apart("it may not be read");
        }
        if self.is_cleared() {
            return self.apart("a test took its rows");
        }
        // The port lets go at once of an older track that has no row left, and moq-hls as it writes a playlist, which it doesn't for
        // a track that failed.
        self.inherited(&self.live.window().segments);
        let run = self.run();
        let init = run.init.as_ref().map_or(INIT, |it| &it.hash);
        let real = self
            .snapshot_as(run.generation.clone(), false)
            .map(|(mut it, _)| {
                it.part_target = None;
                it.open = None;
                it.skip = false;
                for map in it.segments.iter_mut().filter_map(|it| it.map.as_mut()) {
                    if map.is_empty() {
                        *map = INIT.into();
                    }
                }
                let is_none = it.segments.is_empty() && !it.finished;
                (!is_none).then(|| super::super::render_media(&it, init, None))
            });
        let window = self.live.window();
        if self.media.sibling && window.ended && !lock(&place.chain).port.is_finished() {
            return self.port_sibling();
        }
        let lineage = self.lineage();
        let Some(mut chain) = self.port_with_inits(Some(INIT)) else {
            return;
        };
        let it = &mut *chain;
        let playlist = it.port.media_playlist(self.port_clock(), None, None);
        match real {
            Ok(None) => same("a playlist", &None, &playlist),
            Ok(Some(real)) => {
                same_text("a playlist", &real, &playlist.unwrap_or_default());
                it.marks
                    .extend(MARKS.iter().filter(|it| real.contains(*it)));
                if real.matches("#EXT-X-MAP").count() > 1 {
                    it.marks.insert("two init segments");
                }
            }
            Err(_) => same(
                "a failure",
                &(None, true),
                &(playlist, it.port.is_finished()),
            ),
        }
        let mut rows = Vec::new();
        for older in &lineage {
            let turn = older.twin.place.get().map(Place::turn);
            let older = older.live.window().segments;
            rows.extend(older.iter().map(|it| (turn, it.clone())));
        }
        if !rows.is_empty() {
            it.marks.insert("rows of an older track");
        }
        let own = Some(place.turn());
        rows.extend(window.segments.iter().map(|it| (own, it.clone())));
        for (turn, row) in &rows {
            let groups = turn.map(|it| (it, row.groups.prefix(usize::MAX)));
            let port = port::groups(&it.port, row.tag.as_bytes(), row.segment);
            same("a segment", &groups, &port);
            if row.original.is_some() {
                it.marks.insert("a segment cut short for the next track");
            }
        }
        for (_, row) in &rows {
            let millis = super::super::span(row.media).as_millis();
            let millis = u64::try_from(millis).expect("a test has a sane clock");
            // As `Rendition::share` finds it.
            let mut older = lineage.iter().map(|it| &**it);
            let owner = older.find(|it| it.live.holds(&row.tag, At::Pts(millis)));
            let owner = owner.unwrap_or(self);
            let real = owner.live.segment_number_at(&row.tag, millis);
            let real = real.and_then(|it| owner.live.row(&row.tag, it));
            let turn = owner.twin.place.get().map(Place::turn);
            let real = turn.zip(real.as_ref().map(|it| it.groups.prefix(usize::MAX)));
            let port = port::groups_at(&it.port, row.tag.as_bytes(), millis);
            same("a segment by its time", &real, &port);
        }
        let before = rows
            .first()
            .and_then(|(_, it)| Some((it, it.segment.checked_sub(1)?)));
        let after = rows.last().map(|(_, it)| (it, it.segment + 1));
        for (row, beyond) in before.into_iter().chain(after) {
            let port = port::groups(&it.port, row.tag.as_bytes(), beyond);
            same("no segment", &None, &port);
        }
        if self.live.shortened() {
            it.marks.insert("less than its window");
        }
        if run.epoch > 0 && !rows.is_empty() {
            it.marks.insert("rows after a restart");
        }
        it.agreed += 1;
        drop(chain);
        // It calls `same_playlist`.
        if !matches!(self.media_playlist(None), Ok(Some(_)))
            && let Some(chain) = self.port_with_inits(None)
        {
            let port = chain.port.media_playlist(self.port_clock(), None, None);
            same("no playlist", &None, &port);
        }
        if run.init.is_some() {
            // It calls `same_timeline`.
            let _ = self.representation();
        }
    }

    /// Something reads this playlist.
    pub(super) fn same_playlist(&self, query: Option<&str>, real: &str) {
        let Some(mut chain) = self.port_with_inits(None) else {
            return;
        };
        let port = &chain.port;
        let port = port.media_playlist(self.port_clock(), query.map(str::as_bytes), None);
        same_text("a playlist that is read", real, &port.unwrap_or_default());
        chain.agreed += 1;
    }

    /// Something reads this timeline.
    pub(super) fn same_timeline(&self, segments: &[(u64, u64)], depth: Duration) {
        let Some(mut chain) = self.port_as_newest() else {
            return;
        };
        let port = &chain.port;
        let timeline: Vec<_> = port
            .timeline()
            .iter()
            .map(|it| (it.start, it.duration))
            .collect();
        same("a timeline", &segments, &&*timeline);
        same("a depth", &depth.as_nanos(), &port.depth());
        chain.agreed += 1;
    }
}
