//! Random broadcasts through a real `Broadcaster`, with the port beside each of its playlists. Their catalogs change, their tracks
//! fail and other runs of the publisher start. A child of moq-hls's `export/fuzz.rs`.

use std::sync::Arc;
use std::time::Duration;

use bytes::Bytes;
use hang::catalog::{AudioCodec, AudioConfig, Clock, Container, VideoCodec, VideoConfig};
use kio::clock::{Deadlines, Instant, Manual};
use moq_net::Timestamp;
use moq_net::frame::Frame;
use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};

use super::super::rendition::{Demand, Rendition};
use super::super::{Broadcaster, Kind, LowLatency};
use super::{Cursor, INTER, Viewer, legacy};
use crate::server::Players;

/// How a track sends its groups.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Shape {
    /// One each interval, or about that.
    Steady,
    /// Many in each interval.
    Short,
    /// One in several intervals, with frames all along.
    Long,
    /// One in several intervals, and nothing in between.
    Sparse,
    /// It stops for a while, now and then, and may say so.
    Stalling,
    /// Its time goes back once, for which its groups need numbers of their own.
    Back,
}

const SHAPES: [Shape; 6] = [
    Shape::Steady,
    Shape::Short,
    Shape::Long,
    Shape::Sparse,
    Shape::Stalling,
    Shape::Back,
];

/// What a track does at a time.
enum Event {
    /// The first frame of a group.
    Group(u64),
    Frame(u64),
    /// The group ends there.
    End(u64),
    /// The content stops.
    Marker(u64),
}

/// Where the times of a track start, and how long after them its frames arrive, in microseconds.
#[derive(Clone, Copy)]
struct Base {
    origin: u64,
    delay: u64,
}

impl Base {
    fn new(interval: u64, random: &mut StdRng) -> Self {
        let origin = match random.random_range(0..4) {
            0 => 0,
            1 => random.random_range(0..10_000_000),
            _ => random.random_range(0..4) * interval,
        };
        let delay = random.random_range(0..200_000);
        Self { origin, delay }
    }
}

/// When each happens from `start` on, in microseconds.
fn plan(
    shape: Shape,
    interval: u64,
    base: Base,
    start: u64,
    length: u64,
    random: &mut StdRng,
) -> Vec<(u64, Event)> {
    let mut events = Vec::new();
    let (mut now, mut at) = (start + base.delay, base.origin + start);
    let back = random.random_range(start + (length - start) / 4..length);
    let mut is_back = false;
    let says_ends = random.random_bool(0.6);
    while now < length {
        let span = match shape {
            Shape::Steady | Shape::Back => match random.random_range(0..4) {
                0 => interval * random.random_range(70..130) / 100,
                _ => interval,
            },
            Shape::Short => interval / random.random_range(2..12),
            Shape::Long => interval * random.random_range(10..60) / 10,
            Shape::Sparse => interval * random.random_range(20..80) / 10,
            Shape::Stalling => interval,
        }
        .max(1000);
        events.push((now, Event::Group(at)));
        let has_frames = shape != Shape::Sparse;
        let frames = if has_frames {
            random.random_range(0..6)
        } else {
            random.random_range(0..2)
        };
        // Media up to where the group ends, or it is all at its start.
        let media = if has_frames { span } else { span / 10 };
        for index in 1..=frames {
            let offset = media * index / (frames + 1);
            events.push((now + offset, Event::Frame(at + offset)));
        }
        if says_ends && random.random_bool(0.9) {
            events.push((now + media, Event::End(at + media)));
        } else if shape == Shape::Stalling || shape == Shape::Sparse && random.random_bool(0.5) {
            events.push((now + media, Event::Marker(at + media)));
        }
        let mut pause = 0;
        if shape == Shape::Stalling && random.random_bool(0.3) {
            pause = interval * random.random_range(1..50) / 10;
        }
        now += span + pause;
        at += span + pause;
        if shape == Shape::Back && !is_back && now > back {
            is_back = true;
            at = base.origin + start + random.random_range(0..interval);
        }
    }
    events
}

struct Track {
    shape: Shape,
    /// The picture size that its keyframes say, for video.
    size: Option<(u16, u16)>,
    /// `None` if moq-net numbers its groups, and only its media has times.
    scale: Option<u64>,
    /// The number of the newest group.
    newest: u64,
    producer: Option<moq_net::track::Producer>,
    group: Option<moq_net::group::Producer>,
    events: std::iter::Peekable<std::vec::IntoIter<(u64, Event)>>,
}

impl Track {
    fn time(&self, micros: u64) -> Timestamp {
        let Some(scale) = self.scale else {
            return Timestamp::unscaled(self.newest);
        };
        let value = u128::from(micros) * u128::from(scale) / 1_000_000;
        Timestamp::from_scale(value.try_into().expect("a short stream"), scale)
            .expect("a short stream")
    }

    fn frame(&self, at: u64, is_first: bool) -> Frame {
        let payload = match (self.size, is_first) {
            (Some((width, height)), true) => {
                let ([a, b], [c, d]) = (width.to_le_bytes(), height.to_le_bytes());
                vec![0x10, 0, 0, 0x9d, 0x01, 0x2a, a, b, c, d]
            }
            (Some(_), false) => INTER.to_vec(),
            (None, _) => vec![0xfc, 0xff, 0xfe],
        };
        Frame::new(self.time(at), Bytes::from(legacy(at, &payload)))
    }

    fn close(&mut self) {
        if let Some(group) = self.group.take() {
            let _ = group.finish();
        }
    }

    fn finish(&mut self) {
        self.close();
        if let Some(producer) = self.producer.take() {
            let _ = producer.finish();
        }
        self.events = Vec::new().into_iter().peekable();
    }

    /// It ends without saying so, as when the publisher is gone.
    fn fail(&mut self) {
        self.group = None;
        self.producer = None;
        self.events = Vec::new().into_iter().peekable();
    }

    /// moq-net refuses what can't be, as a group that starts before one that goes on, and then nothing comes.
    fn step(&mut self, event: Event) {
        match event {
            Event::Group(at) => {
                self.close();
                self.newest += 1;
                let frame = self.frame(at, true);
                self.group = self
                    .producer
                    .as_ref()
                    .and_then(|it| it.append_group(frame).ok());
            }
            Event::Frame(at) => {
                let frame = self.frame(at, false);
                if let Some(group) = &mut self.group {
                    let _ = group.write_frame(frame);
                }
            }
            Event::End(at) => {
                if let Some(group) = self.group.take() {
                    let end = self
                        .scale
                        .map_or(self.newest + 1, |_| self.time(at).value());
                    let _ = group.finish_at(end);
                }
            }
            Event::Marker(at) => {
                self.close();
                self.newest += 1;
                let marker = Frame::new(self.time(at), Bytes::from(legacy(at, &[])));
                if let Some(Ok(group)) = self.producer.as_ref().map(|it| it.append_group(marker)) {
                    let _ = group.finish();
                }
            }
        }
    }
}

/// What happens beside the media.
#[derive(Clone, Copy, Debug)]
enum Change {
    /// A rendition gets another track.
    Track,
    /// The keyframes of its track say another picture size.
    Size(u16, u16),
    /// The catalog says another picture size of a rendition, or another number of channels.
    Config(u16, u16),
    /// The catalog no longer has a rendition.
    Leave,
    /// It has it again.
    Back,
    /// Another run of the publisher starts.
    Run,
    /// The track of a rendition fails.
    Fail,
    /// Another publisher takes over.
    TakeOver,
    /// The catalog fails.
    CatalogFail,
}

/// When which rendition changes how.
fn changes(
    renditions: usize,
    interval: u64,
    length: u64,
    random: &mut StdRng,
) -> Vec<(u64, usize, Change)> {
    let mut changes = Vec::new();
    let mut now = 0;
    for _ in 0..random.random_range(0..8) {
        now = match random.random_bool(0.4) {
            // Before there was time for much.
            true => now + random.random_range(0..interval / 2),
            false => random.random_range(0..length),
        };
        let which = random.random_range(0..renditions);
        let later = now + random.random_range(0..interval * 3);
        let (width, height) = [(320, 240), (640, 480), (1280, 720)][random.random_range(0..3)];
        match random.random_range(0..32) {
            0..7 => changes.push((now, which, Change::Track)),
            7..16 => {
                let (media, catalog) = match random.random_bool(0.5) {
                    true => (now, later),
                    false => (later, now),
                };
                changes.push((media, which, Change::Size(width, height)));
                changes.push((catalog, which, Change::Config(width, height)));
            }
            16..18 => changes.push((now, which, Change::Size(width, height))),
            18..21 => changes.push((now, which, Change::Config(width, height))),
            21..25 => {
                changes.push((now, which, Change::Leave));
                changes.push((later, which, Change::Back));
            }
            25..28 => changes.push((now, which, Change::Run)),
            28..30 => changes.push((now, which, Change::Fail)),
            30 => changes.push((now, which, Change::TakeOver)),
            _ => changes.push((now, which, Change::CatalogFail)),
        }
    }
    changes.sort_by_key(|it| it.0);
    changes
}

enum Config {
    Video(VideoConfig),
    Audio(AudioConfig),
}

/// What the catalog has of a rendition.
struct Named {
    name: String,
    config: Config,
    base: Base,
    /// Which track it has, of all.
    track: usize,
    is_listed: bool,
}

struct Stream {
    broadcast: moq_net::broadcast::Producer,
    catalog: hang::Catalog<()>,
    catalog_track: Option<moq_net::track::Producer>,
    catalog_group: Option<moq_net::group::Producer>,
    /// How many catalogs there were.
    catalogs: u64,
    interval: u64,
    length: u64,
    renditions: Vec<Named>,
    tracks: Vec<Track>,
    runs: u32,
}

impl Stream {
    /// Another catalog, which says all anew.
    fn list(&mut self) {
        self.catalogs += 1;
        self.catalog.video.renditions.clear();
        self.catalog.audio.renditions.clear();
        for it in self.renditions.iter().filter(|it| it.is_listed) {
            let name = it.name.clone();
            match &it.config {
                Config::Video(it) => {
                    self.catalog.video.renditions.insert(name, it.clone());
                }
                Config::Audio(it) => {
                    self.catalog.audio.renditions.insert(name, it.clone());
                }
            }
        }
        let json = Bytes::from(self.catalog.to_json().expect("a catalog"));
        if let Some(group) = self.catalog_group.take() {
            let _ = group.finish();
        }
        self.catalog_group = self.catalog_track.as_ref().map(|it| {
            let at = Timestamp::from_millis(self.catalogs).expect("a short stream");
            it.append_group(Frame::new(at, json)).expect("a group")
        });
    }

    /// Another track, from `start` on, for one of the renditions.
    fn track(&mut self, which: usize, start: u64, random: &mut StdRng) {
        let it = &mut self.renditions[which];
        let shape = SHAPES[random.random_range(0..SHAPES.len())];
        let mut scale =
            [None, Some(1_000_000), Some(90_000), Some(1_000)][random.random_range(0..4)];
        if shape == Shape::Back {
            scale = None;
        }
        let max_age = [1, 5, 30, 600][random.random_range(0..4)];
        let mut info = moq_net::track::Info::default().with_max_age(Duration::from_secs(max_age));
        if let Some(scale) = scale {
            info = info.with_timescale(moq_net::Timescale::new(scale).expect("not zero"));
        }
        // The first is named as the rendition is.
        let name = match self.tracks.len() == which {
            true => it.name.clone(),
            false => format!("{} {}", it.name, self.tracks.len()),
        };
        let config = match &mut it.config {
            Config::Video(config) => &mut config.track,
            Config::Audio(config) => &mut config.track,
        };
        *config = (name != it.name).then(|| name.clone());
        it.track = self.tracks.len();
        let events = plan(shape, self.interval, it.base, start, self.length, random);
        self.tracks.push(Track {
            shape,
            size: matches!(it.config, Config::Video(_)).then_some((320, 240)),
            scale,
            newest: 0,
            producer: self.broadcast.create_track(name.as_str(), info),
            group: None,
            events: events.into_iter().peekable(),
        });
    }

    fn change(
        &mut self,
        now: u64,
        which: usize,
        change: Change,
        viewer: &mut Viewer,
        random: &mut StdRng,
    ) {
        let name = format!("{change:?}");
        let name = name.split('(').next().unwrap_or_default();
        super::super::log::note("change", 1, name);
        match change {
            Change::Track => {
                let old = self.renditions[which].track;
                if random.random_bool(0.3) {
                    self.renditions[which].base = Base::new(self.interval, random);
                }
                if now < self.length {
                    self.track(which, now, random);
                }
                match random.random_range(0..4) {
                    0 => self.tracks[old].finish(),
                    1 => self.tracks[old].fail(),
                    _ => {}
                }
                self.list();
            }
            Change::Size(width, height) => {
                let size = &mut self.tracks[self.renditions[which].track].size;
                if size.is_some() {
                    *size = Some((width, height));
                }
            }
            Change::Config(width, height) => {
                match &mut self.renditions[which].config {
                    Config::Video(config) => {
                        config.coded_width = Some(width.into());
                        config.coded_height = Some(height.into());
                    }
                    Config::Audio(config) => config.channel_count = 3 - config.channel_count,
                }
                self.list();
            }
            Change::Leave | Change::Back => {
                self.renditions[which].is_listed = matches!(change, Change::Back);
                self.list();
            }
            Change::Run => {
                self.runs += 1;
                let run = format!("run-{}", self.runs);
                let done = viewer.broadcaster.set_generation(Some(&run));
                done.expect("a plain name");
            }
            Change::Fail => self.tracks[self.renditions[which].track].fail(),
            Change::TakeOver => viewer.broadcaster._guard.replaced(),
            Change::CatalogFail => {
                self.catalog_group = None;
                self.catalog_track = None;
            }
        }
        // Else a recording still reads the last one, which is what keeps it.
        if random.random_bool(0.5) {
            viewer.cursors[which] = Cursor::Unopened;
        }
    }
}

/// Loads a playlist with parts over and over, as the server does for a player.
struct Player {
    which: usize,
    /// What keeps the parts coming.
    demand: Option<(Arc<Rendition>, Demand)>,
    /// What the last request asked for, and of which timeline.
    asked: Option<(u64, Option<usize>, u64)>,
}

impl Player {
    fn load(&mut self, viewer: &Viewer, random: &mut StdRng) {
        let (kind, name) = &viewer.renditions[self.which];
        let Some(rendition) = viewer.broadcaster.rendition(*kind, name) else {
            self.demand = None;
            return;
        };
        if random.random_bool(0.01) {
            // It may come back after nobody read it for a while.
            self.demand = None;
            return;
        }
        let is_same = |it: &(Arc<Rendition>, _)| Arc::ptr_eq(&it.0, &rendition);
        if !self.demand.as_ref().is_some_and(is_same) {
            self.demand = Some((rendition.clone(), rendition.request(true)));
        }
        let (segment, part) = rendition.last_part().unwrap_or_default();
        let asked = match random.random_range(0..8) {
            0 => None,
            1..3 => self.asked,
            it => {
                let segment = segment + [0, 0, 1, 1, 2, 3][random.random_range(0..6)];
                let part = [0, part, part + 1, part + 9, part + 99][random.random_range(0..5)];
                Some((segment, (it > 3).then_some(part), rendition.resets()))
            }
        };
        self.asked = asked;
        let _ = rendition.poll_reload(&kio::Waiter::noop(), asked);
        let all = viewer.renditions.iter();
        let all = all.filter_map(|(kind, name)| viewer.broadcaster.rendition(*kind, name));
        let hold_back = all.filter_map(|it| it.known_playlist_target()).max();
        let low_latency = LowLatency {
            hold_back: hold_back.expect("its own"),
            skip: random.random_bool(0.3),
        };
        let query = random.random_bool(0.1).then_some("a=b");
        let _ = rendition.render_playlist(query, Some(low_latency));
    }
}

fn stream(seed: u64) {
    let random = &mut StdRng::seed_from_u64(seed);
    let clock = Deadlines::with_wall(Instant::ZERO, Manual::WALL_START);
    let _entered = clock.enter();
    let (origin, _origin_driver) =
        moq_net::origin::Producer::new(moq_net::origin::Config::default());
    let broadcast = moq_net::broadcast::Info::new().produce();

    let interval = [500_000, 1_000_000, 1_001_000, 2_000_000, 6_000_000][random.random_range(0..5)];
    let length = interval * random.random_range(4..24);
    let mut catalog = hang::Catalog::<()>::default();
    catalog.sync.interval = Some(Duration::from_micros(interval));
    if random.random_bool(0.5) {
        let wall = Timestamp::from_secs(random.random_range(0..1 << 30)).expect("a sane clock");
        catalog.sync.clock = Some(Clock::new(wall).expect("a sane clock"));
    }
    let info =
        hang::Catalog::default_track_info().with_compression(moq_net::track::Compression::None);
    let catalog_track = broadcast
        .create_track(hang::Catalog::DEFAULT_NAME, info)
        .expect("no catalog yet");
    let mut stream = Stream {
        broadcast: broadcast.clone(),
        catalog,
        catalog_track: Some(catalog_track),
        catalog_group: None,
        catalogs: 0,
        interval,
        length,
        renditions: Vec::new(),
        tracks: Vec::new(),
        runs: 0,
    };
    for index in 0..random.random_range(1..4) {
        let is_video = index == 0 && random.random_bool(0.8) || random.random_bool(0.5);
        let config = if is_video {
            let mut video = VideoConfig::new(VideoCodec::VP8);
            video.container = Container::Legacy;
            if random.random_bool(0.9) {
                video.coded_width = Some(320);
                video.coded_height = Some(240);
            }
            video.framerate = random.random_bool(0.5).then_some(29.97);
            Config::Video(video)
        } else {
            let mut audio = AudioConfig::new(AudioCodec::Opus, 48_000, 2);
            audio.container = Container::Legacy;
            Config::Audio(audio)
        };
        stream.renditions.push(Named {
            name: ["main", "sd <1>", "a&b/\"c\""][index].to_string(),
            config,
            base: Base::new(interval, random),
            track: index,
            is_listed: true,
        });
        stream.track(index, 0, random);
    }
    stream.list();
    let first = stream.tracks.len();

    let mut config = super::super::Config::default();
    config.window = Duration::from_secs([4, 16, 60][random.random_range(0..3)]);
    let source = moq_mux::Source::new(origin.consume(), broadcast.consume());
    let (broadcaster, driver) = Broadcaster::new(source, config.clone());
    let mut server = Players::new(origin.consume(), broadcaster.clone(), config);
    let renditions = stream
        .renditions
        .iter()
        .map(|it| {
            let kind = match it.config {
                Config::Video(_) => Kind::Video,
                Config::Audio(_) => Kind::Audio,
            };
            (kind, it.name.clone())
        })
        .collect();
    let mut viewer = Viewer::new(broadcaster, driver, renditions);
    viewer.renders = usize::MAX;
    viewer.step(false);
    let mut players: Vec<_> = (0..first)
        .filter(|_| random.random_bool(0.7))
        .map(|which| Player {
            which,
            demand: None,
            asked: None,
        })
        .collect();

    let changes = changes(first, interval, length, random);
    let mut changes = changes.into_iter().peekable();
    loop {
        let media = stream
            .tracks
            .iter_mut()
            .enumerate()
            .filter_map(|(index, it)| Some((index, it.events.peek()?.0)))
            .min_by_key(|it| it.1);
        let change = changes.next_if(|it| media.is_none_or(|media| it.0 <= media.1));
        let Some(now) = change.map(|it| it.0).or(media.map(|it| it.1)) else {
            break;
        };
        let at = Instant::ZERO
            .checked_add(Duration::from_micros(now))
            .expect("a short stream");
        while let Some(next) = clock.next().filter(|&it| it < at) {
            clock.advance(next);
            viewer.step(false);
            server.go_on();
        }
        clock.advance(at);
        if let Some((_, which, change)) = change {
            stream.change(now, which, change, &mut viewer, random);
        } else if let Some((index, _)) = media {
            let track = &mut stream.tracks[index];
            let event = track.events.next().expect("it was seen").1;
            track.step(event);
            if track.events.peek().is_none() {
                // One track ends before another.
                track.finish();
            }
        }
        for player in &mut players {
            if random.random_bool(0.3) {
                player.load(&viewer, random);
            }
        }
        viewer.step(random.random_bool(0.1));
        server.go_on();
        if random.random_bool(0.3) {
            server.ask(random);
        }
        for player in &mut players {
            if random.random_bool(0.3) {
                player.load(&viewer, random);
            }
        }
    }
    viewer.render();
    if let Some(group) = stream.catalog_group.take() {
        let _ = group.finish();
    }
    if let Some(track) = stream.catalog_track.take() {
        let _ = track.finish();
    }
    broadcast.close();
    for _ in 0..64 {
        viewer.step(false);
        server.go_on();
        server.ask(random);
        for player in &mut players {
            player.load(&viewer, random);
        }
        let Some(next) = clock.next() else { break };
        clock.advance(next);
    }
    viewer.render();
    for (track, read) in stream.tracks.iter().zip(&viewer.read) {
        super::super::log::note("track", *read as u64, &format!("{:?}", track.shape));
    }
}

#[test]
fn random_streams() {
    let number =
        |name, other| std::env::var(name).map_or(other, |it| it.parse().expect("a number"));
    let first = number("SEED", 0);
    for seed in first..first + number("STREAMS", 100) {
        println!("seed {seed}");
        stream(seed);
    }
}
