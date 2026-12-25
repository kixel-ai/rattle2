//! Moves a real rendition as its watcher does, but from a script. A child of moq-hls's `export/rendition.rs`, whose watcher is
//! private.

use std::collections::VecDeque;
use std::sync::{Arc, Weak};
use std::time::Duration;

use hang::catalog::{Clock, Container, H264, VideoCodec, VideoConfig};
use moq_net::Timestamp;

use super::super::driver::Spawner;
use super::super::playlist::LowLatency;
use super::super::renditions;
use super::super::renditions::open::{register, set_baseline};
use super::super::segments::Id;
use super::super::segments::open::Reader;
use super::parts::open::Cuts;
use super::{At, Follow, Init, Plan, Rendition, grid, part_target, segments};
use crate::export::api::Part;
use crate::open::{put, put_all, put_option};

pub(crate) struct Export {
    rendition: Arc<Rendition>,
    weak: Weak<Rendition>,
    follow: Follow,
    cursor: Option<Reader>,
    /// Closing any of them would end the rendition.
    _open: (
        moq_net::origin::Producer,
        moq_net::broadcast::Producer,
        super::super::Driver,
    ),
}

impl Export {
    pub(crate) fn new(
        interval: u64,
        depth: u64,
        max_age: Option<u64>,
        clock: Option<(u64, u32)>,
    ) -> Self {
        let (origin, _) = moq_net::origin::Producer::new(moq_net::origin::Config::default());
        let broadcast = moq_net::broadcast::Info::new().produce();
        let source = moq_mux::Source::new(origin.consume(), broadcast.consume());
        let (spawner, driver) = Spawner::new();
        let producer = renditions::Producer::new(Duration::from_nanos(depth), spawner, false);
        let clock = clock.map(|(wall, scale)| {
            let wall =
                Timestamp::from_scale(wall, scale.into()).expect("the script gives one that fits");
            Clock::new(wall).expect("the script gives one that JSON keeps")
        });
        let mut config = VideoConfig::new(VideoCodec::VP8);
        config.container = Container::Legacy;
        let interval = Duration::from_nanos(interval);
        let mut rendition = Rendition::video(
            "video".into(),
            &config,
            &source,
            interval,
            clock,
            producer.fanout(),
        )
        .expect("a plain config");
        // The names that `api.rt` gives the port too.
        rendition.tag = "r8-01234567".into();
        rendition.run_mut().init = Some(Arc::new(Init {
            bytes: Default::default(),
            hash: "0123abcd".into(),
        }));
        *rendition.max_age.lock().expect("one thread") = max_age.map(Duration::from_nanos);
        let rendition = Arc::new(rendition);
        Self {
            weak: Arc::downgrade(&rendition),
            follow: Follow::new(&rendition),
            rendition,
            cursor: None,
            _open: (origin, broadcast, driver),
        }
    }

    fn list(&mut self, slots: Vec<grid::Slot>, read: Option<super::Read>) {
        let done = self.follow.list(&self.weak, slots, read, None, false);
        assert!(done.is_none(), "only a retired rendition stops here");
    }

    /// As `Follow::first` does it.
    pub(crate) fn group(&mut self, start: u64, pts: Timestamp, media: Timestamp, reach: Timestamp) {
        let mut slots = self.follow.grid.group(start, pts, media);
        slots.extend(self.follow.grid.reach(reach));
        self.list(slots, Some((start, Some(At { place: pts, media }))));
    }

    pub(crate) fn reach(&mut self, at: Timestamp) {
        let slots = self.follow.grid.reach(at);
        self.list(slots, None);
    }

    pub(crate) fn end(&mut self, at: Timestamp) {
        let slots = self.follow.grid.end(at);
        self.list(slots, None);
    }

    pub(crate) fn stop(&mut self, at: Timestamp) {
        let slots = self.follow.grid.stop(at);
        self.list(slots, None);
    }

    pub(crate) fn break_continuity(&mut self) {
        let done = self.follow.break_continuity(&self.weak);
        assert!(done.is_none(), "only a retired rendition stops here");
    }

    pub(crate) fn finish(&mut self, reach: Option<Timestamp>, end: Option<Timestamp>) {
        assert!(self.follow.finish(&self.weak, reach, end).is_ready());
        self.rendition.live.end();
    }

    pub(crate) fn playlist(&self, query: Option<&[u8]>, out: &mut Vec<u8>) {
        let query = query.map(|it| std::str::from_utf8(it).expect("the script gives UTF-8"));
        if let Some(text) = self
            .rendition
            .media_playlist(query)
            .expect("it didn't fail")
        {
            put_all(text.as_bytes(), out);
        }
        out.push(0);
    }

    pub(crate) fn timeline(&self, out: &mut Vec<u8>) {
        let it = self
            .rendition
            .representation()
            .expect("it didn't fail")
            .expect("it has an init segment");
        for (start, duration) in it.segments {
            put(start.into(), out);
            put(duration.into(), out);
        }
        put(it.depth.as_nanos(), out);
        out.push(it.ended.into());
    }

    pub(crate) fn segment(&self, segment: u64, out: &mut Vec<u8>) {
        if let Some(row) = self.rendition.live.row(&self.rendition.tag, segment) {
            row.groups
                .prefix(usize::MAX)
                .iter()
                .for_each(|&it| put(it.into(), out));
            put_option(row.content.map(|it| it.as_nanos()), out);
        }
        out.push(0);
    }

    pub(crate) fn segment_at(&self, millis: u64, out: &mut Vec<u8>) {
        put_option(
            self.rendition
                .live
                .segment_number_at(&self.rendition.tag, millis)
                .map(Into::into),
            out,
        );
    }

    pub(crate) fn open(&mut self) {
        self.cursor = Some(Reader::open(&self.rendition.live));
    }

    pub(crate) fn read(&mut self, is_served: bool, out: &mut Vec<u8>) {
        if let Some(cursor) = &mut self.cursor {
            cursor.read(&self.rendition.live, is_served, out);
        }
    }
}

/// What a script gives of a track, apart from its names.
#[derive(Clone, Copy)]
pub(crate) struct Config {
    pub interval: u64,
    pub tag: u8,
    pub track: u8,
    pub size: Option<(u32, u32)>,
    pub max_age: Option<u64>,
}

impl Config {
    /// Its init segment needs media, so the script says when there is one.
    fn video(self) -> VideoConfig {
        let mut config = VideoConfig::new(H264 {
            in_band: true,
            profile: 0x4d,
            constraints: 0,
            level: 0x1f,
        });
        config.container = Container::Legacy;
        config.track = Some(format!("track-{}", self.track));
        config.coded_width = self.size.map(|it| it.0);
        config.coded_height = self.size.map(|it| it.1);
        config
    }
}

/// The tags that a script has.
fn tag(it: u8) -> &'static str {
    match it {
        0 => "r8-00000000",
        1 => "r8-11111111",
        2 => "r8-22222222",
        _ => "r8-33333333",
    }
}

/// Which parts of a segment a URL has, as the port says it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Served {
    Whole = 1,
    SoFar,
    ButLast,
}

/// Whose groups the URL of a part needs, as `Rendition::share` finds them, and which.
pub(super) fn part_groups<T>(
    newest: &Rendition,
    tag: &str,
    segment: u64,
    who: impl Fn(&Rendition) -> T,
) -> Option<(T, Vec<u64>, Served)> {
    let id = Id {
        generation: newest.generation().map(|it| it.to_string()),
        tag: tag.into(),
        at: segments::At::Sequence(segment),
    };
    let older = newest.lineage();
    let owner = older.iter().find(|it| it.live.serves(tag, id.at));
    let owner = owner.map_or(newest, |it| it);
    let plan = owner.fetch_own(&id, false).ok().flatten()?.plan;
    let served = match plan {
        Plan::Row(_) => Served::Whole,
        Plan::Open { .. } => Served::SoFar,
        Plan::Cut(_) => Served::ButLast,
    };
    Some((
        who(owner),
        plan.groups().prefix(usize::MAX).to_vec(),
        served,
    ))
}

/// A rendition whose watcher runs.
struct Watched {
    rendition: Arc<Rendition>,
    weak: Weak<Rendition>,
    follow: Follow,
    /// What `Step::Previous` waits for.
    previous: Option<Arc<Rendition>>,
    is_started: bool,
}

/// A rendition whose track is replaced, with what `WatchMedia` and `sync` do of it.
pub(crate) struct Replaced {
    producer: renditions::Producer,
    source: moq_mux::Source,
    /// The one that the catalog has, or had last.
    newest: Arc<Rendition>,
    watched: VecDeque<Watched>,
    /// Ones that left the catalog, which a recording still reads.
    held: Vec<Arc<Rendition>>,
    /// All that the catalog had, as long as anything holds them.
    all: Vec<Weak<Rendition>>,
    runs: u8,
    /// The parts of the newest one.
    parts: Cuts,
    /// What a request that waits had.
    resets: u64,
    /// Closing any of them would end the rendition, and without somebody to ask for a track, a fetch fails at once.
    _open: (
        moq_net::origin::Producer,
        moq_net::broadcast::Producer,
        moq_net::broadcast::Requests,
        super::super::Driver,
    ),
}

impl Replaced {
    pub(crate) fn new(config: Config, depth: u64, least: u64) -> Self {
        let (origin, _) = moq_net::origin::Producer::new(moq_net::origin::Config::default());
        let broadcast = moq_net::broadcast::Info::new().produce();
        let requests = broadcast.requests();
        let source = moq_mux::Source::new(origin.consume(), broadcast.consume());
        let (spawner, driver) = Spawner::new();
        let producer = renditions::Producer::new(Duration::from_nanos(depth), spawner, false);
        set_baseline(&producer, least);
        let newest = register(
            &producer,
            Self::rendition(&producer, &source, "video", config),
        );
        let mut it = Self {
            parts: Cuts::new(&newest),
            resets: 0,
            producer,
            source,
            newest,
            watched: VecDeque::new(),
            held: Vec::new(),
            all: Vec::new(),
            runs: 0,
            _open: (origin, broadcast, requests, driver),
        };
        it.watch();
        it
    }

    fn rendition(
        producer: &renditions::Producer,
        source: &moq_mux::Source,
        name: &str,
        config: Config,
    ) -> Rendition {
        let interval = Duration::from_nanos(config.interval);
        let video = config.video();
        let mut rendition = Rendition::video(
            name.into(),
            &video,
            source,
            interval,
            None,
            producer.fanout(),
        )
        .expect("a plain config");
        rendition.tag = tag(config.tag).into();
        *rendition.max_age.lock().expect("one thread") = config.max_age.map(Duration::from_nanos);
        rendition
    }

    /// As `Step::Start` does it.
    fn watch(&mut self) {
        let rendition = self.newest.clone();
        self.all.push(Arc::downgrade(&rendition));
        let mut follow = Follow::new(&rendition);
        follow.broken = rendition.claim().broken;
        self.watched.push_back(Watched {
            weak: Arc::downgrade(&rendition),
            follow,
            previous: rendition.lineage().pop(),
            rendition,
            is_started: false,
        });
        self.go_on();
    }

    /// What the watchers do before they wait for media.
    fn go_on(&mut self) {
        self.watched.retain(|it| {
            // As `poll_retired` says.
            let claim = it.rendition.claim();
            let is_over = claim.retired && !claim.pending;
            drop(claim);
            if is_over {
                it.rendition.end();
                it.rendition.close();
            }
            !is_over
        });
        // As `Step::Previous` does it.
        for it in self.watched.iter_mut().filter(|it| !it.is_started) {
            let Some(previous) = it.previous.take() else {
                it.is_started = true;
                continue;
            };
            if !previous.live.window().closed {
                it.previous = Some(previous);
                continue;
            }
            it.is_started = true;
            let (next, boundary, covered) = {
                let claim = previous.claim();
                (claim.next, claim.boundary, claim.covered)
            };
            let mut claim = it.rendition.claim();
            claim.start = claim.start.max(next);
            claim.next = claim.next.max(next);
            claim.covered = covered;
            if it.rendition.continues(&previous) {
                it.follow.after = boundary;
            }
        }
        // Once another starts, no playlist lists what the one before it still reads. That is so after another run began.
        if let Some(newest) = self.watched.iter().rposition(|it| it.is_started) {
            self.watched.drain(..newest);
        }
        // A playlist does it too. The port lets go of a track at once.
        self.newest.inherited(&self.newest.live.window().segments);
    }

    pub(crate) fn replace(&mut self, config: Config) {
        let handoff = self.newest.retire(Some(&config.video()));
        let next =
            Self::rendition(&self.producer, &self.source, "video", config).after(Some(&handoff));
        drop(handoff);
        self.newest = register(&self.producer, next);
        self.watch();
        self.parts = Cuts::new(&self.newest);
        self.hold();
    }

    pub(crate) fn retire(&mut self) {
        drop(self.newest.retire(None));
        self.go_on();
    }

    /// What `sync` does of a name that the catalog has once more.
    pub(crate) fn back(&mut self, config: Config, is_held: bool, is_between: bool) {
        self.watched.clear();
        // Its readers hold it too.
        self.parts.clear();
        if is_held {
            self.held.push(self.newest.clone());
        }
        let next = Self::rendition(&self.producer, &self.source, "video", config);
        if is_between {
            let other = Self::rendition(&self.producer, &self.source, "other", config);
            // Until then the last one is still alive.
            self.newest = Arc::new(next);
            let other = register(&self.producer, other);
            let next = std::mem::replace(&mut self.newest, other);
            let next = Arc::into_inner(next).expect("no other has it");
            self.newest = register(&self.producer, next);
        } else {
            self.newest = register(&self.producer, next);
        }
        self.watch();
        self.parts = Cuts::new(&self.newest);
        self.hold();
    }

    pub(crate) fn is_waiting(&self) -> bool {
        let first = self.watched.front();
        first.is_some_and(|it| !Arc::ptr_eq(&it.rendition, &self.newest))
    }

    pub(crate) fn set_init(&mut self, back: u8, init: u8) {
        let Some(at) = self.all.len().checked_sub(1 + usize::from(back)) else {
            return;
        };
        let Some(rendition) = self.all[at].upgrade() else {
            return;
        };
        rendition.run_mut().init = (init > 0).then(|| {
            Arc::new(Init {
                bytes: Default::default(),
                hash: format!("0000000{}", init % 8),
            })
        });
    }

    /// Lists what the first watched one placed, and says whether that one goes on.
    fn step(&mut self, step: impl FnOnce(&mut Watched) -> Option<crate::Result<()>>) {
        if let Some(it) = self.watched.front_mut()
            && let Some(done) = step(it)
        {
            done.expect("it lists");
            let it = self.watched.pop_front().expect("the first");
            it.rendition.end();
            it.rendition.close();
        }
        self.go_on();
    }

    /// As `Follow::first` does it.
    pub(crate) fn group(
        &mut self,
        start: u64,
        pts: Timestamp,
        media: Timestamp,
        reach: Timestamp,
        size: Option<(u32, u32)>,
    ) {
        self.step(|it| {
            let mut slots = it.follow.grid.group(start, pts, media);
            slots.extend(it.follow.grid.reach(reach));
            if let Some(size) = size
                && it.follow.size != Some(size)
            {
                it.follow.size = Some(size);
                it.follow.resized = Some(start);
            }
            let read = Some((start, Some(At { place: pts, media })));
            it.follow.list(&it.weak, slots, read, size, false)
        });
    }

    pub(crate) fn reach(&mut self, at: Timestamp) {
        self.step(|it| {
            let slots = it.follow.grid.reach(at);
            it.follow.list(&it.weak, slots, None, None, false)
        });
    }

    /// As `Follow::poll_end` does it.
    pub(crate) fn end(&mut self, at: Timestamp) {
        self.step(|it| {
            let first = it.follow.grid.unplaced();
            let resizing = it.follow.resized.zip(first);
            if resizing.is_some_and(|(resized, first)| resized >= first) {
                it.follow.grid.declare(at);
                return None;
            }
            let slots = it.follow.grid.end(at);
            it.follow.list(&it.weak, slots, None, None, false)
        });
    }

    pub(crate) fn stop(&mut self, start: Option<u64>, at: Timestamp) {
        self.step(|it| {
            let slots = it.follow.grid.stop(at);
            let read = start.map(|start| (start, None));
            it.follow.list(&it.weak, slots, read, None, false)
        });
    }

    pub(crate) fn break_continuity(&mut self) {
        self.step(|it| it.follow.break_continuity(&it.weak));
    }

    pub(crate) fn finish(&mut self, reach: Option<Timestamp>, end: Option<Timestamp>) {
        self.step(|it| match it.follow.finish(&it.weak, reach, end) {
            std::task::Poll::Ready(done) => Some(done),
            std::task::Poll::Pending => unreachable!("it waits for nothing"),
        });
    }

    pub(crate) fn fail(&mut self) {
        if let Some(it) = self.watched.pop_front() {
            it.rendition.fail(crate::Error::NoVariants);
            it.rendition.close();
        }
        self.go_on();
    }

    pub(crate) fn fail_all(&mut self) {
        super::super::renditions::open::fail(&self.producer);
        // Their windows are closed, so nothing that they read is listed.
        self.watched.clear();
    }

    pub(crate) fn cut(&mut self) {
        self.producer.cut();
        self.watched.clear();
    }

    pub(crate) fn restart(&mut self) {
        self.runs = self.runs.wrapping_add(1);
        let name = format!("run{}", self.runs % 8);
        self.producer.fanout().set_generation(Some(name.into()));
        // Only those that still go on are named anew, and the cuts of others then end. The port is told of each cut that ends, so
        // give both the same.
        for previous in self.newest.lineage() {
            previous.run_mut().generation = self.newest.generation();
        }
        self.go_on();
    }

    pub(crate) fn playlist(&self, out: &mut Vec<u8>) {
        if let Ok(Some(text)) = self.newest.media_playlist(None) {
            put_all(text.as_bytes(), out);
        }
        out.push(0);
    }

    pub(crate) fn segment(&self, it: u8, segment: u64, out: &mut Vec<u8>) {
        self.fetch(tag(it).as_bytes(), segment, out);
    }

    pub(crate) fn fetch(&self, tag: &[u8], segment: u64, out: &mut Vec<u8>) {
        let tag = std::str::from_utf8(tag).expect("a tag is text");
        // As `Rendition::fetch_numbered` finds it.
        let mut all = vec![self.newest.clone()];
        all.extend(self.newest.lineage());
        let found = all
            .iter()
            .find_map(|one| Some((one, one.live.row(tag, segment)?)));
        if let Some((one, row)) = found {
            let one = Arc::downgrade(one);
            let id = self.all.iter().position(|it| it.ptr_eq(&one));
            put(id.expect("the catalog had it") as u128, out);
            let groups = row.groups.prefix(usize::MAX);
            groups.iter().for_each(|&it| put(it.into(), out));
            put_option(row.content.map(|it| it.as_nanos()), out);
        }
        out.push(0);
    }

    pub(crate) fn timeline(&self, out: &mut Vec<u8>) {
        // The port gives its rows before there is an init segment too.
        let init = self.newest.run_mut().init.take();
        self.newest.run_mut().init = Some(Arc::new(Init {
            bytes: Default::default(),
            hash: String::new(),
        }));
        let representation = self.newest.representation();
        self.newest.run_mut().init = init;
        if let Ok(it) = representation {
            for (start, duration) in it.expect("it has an init segment").segments {
                put(start.into(), out);
                put(duration.into(), out);
            }
        }
        out.push((!self.newest.live.lists()).into());
    }
}

impl Replaced {
    pub(crate) fn declare_rate(&mut self, rate: u64) {
        let target = part_target(self.newest.segment, Some(f64::from_bits(rate)));
        if let Some(&target) = target.get() {
            let _ = self.newest.part_target.set(target);
        }
    }

    pub(crate) fn hold(&mut self) {
        self.resets = self.newest.resets();
    }

    pub(crate) fn follow_parts(&mut self, is_caught_up: bool) {
        let resets = is_caught_up.then(|| self.newest.resets());
        *self.newest.caught_up.lock().expect("one thread") = resets;
        self.parts.follow();
    }

    pub(crate) fn clear_parts(&mut self) {
        self.parts.clear();
    }

    /// As `Follow::record_unproven` and `Follow::try_prove_pending` do it.
    pub(crate) fn doubt(&mut self, is_doubtful: bool) {
        if let Some(it) = self.watched.front_mut() {
            it.follow.pending_gap = is_doubtful.then_some(0..1);
            let claim = it.rendition.claim();
            let open = it.follow.open(&it.rendition, &claim);
            it.rendition.live.set_open(open);
        }
    }

    pub(crate) fn add_parts(&mut self, which: usize, parts: Vec<Part>, is_over: bool) {
        self.parts.add(which, parts, is_over.then_some(true));
    }

    pub(crate) fn lose_parts(&mut self, which: usize) {
        self.parts.add(which, Vec::new(), Some(false));
    }

    pub(crate) fn low_latency(&self, hold_back: u64, is_delta: bool, out: &mut Vec<u8>) {
        let low_latency = LowLatency {
            hold_back: Duration::from_nanos(hold_back),
            skip: is_delta,
        };
        if let Ok(Some((text, _))) = self.newest.render_playlist(None, Some(low_latency)) {
            put_all(text.as_bytes(), out);
        }
        out.push(0);
    }

    pub(crate) fn part_groups(&self, it: u8, segment: u64, out: &mut Vec<u8>) {
        let who = |one: &Rendition| {
            self.all
                .iter()
                .position(|it| std::ptr::eq(it.as_ptr(), one))
        };
        if let Some((id, groups, served)) = part_groups(&self.newest, tag(it), segment, who) {
            put(id.expect("the catalog had it") as u128, out);
            groups.iter().for_each(|&it| put(it.into(), out));
            out.push(served as u8);
        }
        out.push(0);
    }

    pub(crate) fn last_part(&self, out: &mut Vec<u8>) -> (u64, u64) {
        let target = self.newest.known_playlist_target();
        put(target.expect("at least an estimate").as_nanos(), out);
        out.push(self.parts.finished().into());
        let mut all = vec![self.newest.clone()];
        all.extend(self.newest.lineage());
        for (_, tag, segment, first) in self.parts.cutting() {
            put(segment.into(), out);
            let row = all.iter().find_map(|one| one.live.row(&tag, segment));
            let open = self.newest.live.open(&tag, segment);
            let is_whole = row.is_some();
            let Some(groups) = row.map(|it| it.groups).or(open.map(|it| it.groups)) else {
                continue;
            };
            let groups = groups.prefix(usize::MAX);
            // Another one may have its URL now, or it became a gap.
            if groups.first().copied() != first {
                continue;
            }
            groups.iter().for_each(|&it| put(it.into(), out));
            out.push(is_whole.into());
        }
        let last = self.newest.last_part();
        out.push(last.is_some().into());
        let (segment, part) = last.unwrap_or_default();
        put(segment.into(), out);
        put(part as u128, out);
        (segment, part as u64)
    }

    pub(crate) fn reload(&self, asked: Option<(u64, Option<u64>)>, is_held: bool) -> u8 {
        let resets = if is_held {
            self.resets
        } else {
            self.newest.resets()
        };
        let asked = asked.map(|(segment, part)| (segment, part.map(|it| it as usize), resets));
        match self.newest.poll_reload(&kio::Waiter::noop(), asked) {
            std::task::Poll::Pending => 0,
            std::task::Poll::Ready(true) => 1,
            std::task::Poll::Ready(false) => 2,
        }
    }
}
