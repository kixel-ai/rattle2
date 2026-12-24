//! Random broadcasts through a real `Broadcaster`, with the port beside each of its renditions. A child of moq-hls's
//! `export/fuzz.rs`.

use std::time::Duration;

use bytes::Bytes;
use hang::catalog::{AudioCodec, AudioConfig, Clock, Container, VideoCodec, VideoConfig};
use kio::clock::{Deadlines, Instant, Manual};
use moq_net::Timestamp;
use moq_net::frame::Frame;
use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};

use super::super::{Broadcaster, Config, Kind};
use super::{INTER, KEYFRAME, Viewer, legacy};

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

struct Plan {
    /// When each happens, in microseconds.
    events: Vec<(u64, Event)>,
}

fn plan(shape: Shape, interval: u64, length: u64, random: &mut StdRng) -> Plan {
    let mut events = Vec::new();
    let origin = match random.random_range(0..4) {
        0 => 0,
        1 => random.random_range(0..10_000_000),
        _ => random.random_range(0..4) * interval,
    };
    // Its frames arrive later than they are for.
    let delay = random.random_range(0..200_000);
    let (mut now, mut at) = (delay, origin);
    let back = random.random_range(length / 4..length);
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
            at = origin + random.random_range(0..interval);
        }
    }
    Plan { events }
}

struct Track {
    shape: Shape,
    is_video: bool,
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
        let payload = match (self.is_video, is_first) {
            (true, true) => KEYFRAME,
            (true, false) => INTER,
            (false, _) => &[0xfc, 0xff, 0xfe],
        };
        Frame::new(self.time(at), Bytes::from(legacy(at, payload)))
    }

    fn close(&mut self) {
        if let Some(group) = self.group.take() {
            let _ = group.finish();
        }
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
    let mut renditions = Vec::new();
    for index in 0..random.random_range(1..4) {
        let is_video = index == 0 && random.random_bool(0.8) || random.random_bool(0.5);
        let name = ["main", "sd <1>", "a&b/\"c\""][index].to_string();
        if is_video {
            let mut video = VideoConfig::new(VideoCodec::VP8);
            video.container = Container::Legacy;
            video.coded_width = Some(320);
            video.coded_height = Some(240);
            video.framerate = random.random_bool(0.5).then_some(29.97);
            catalog.video.renditions.insert(name.clone(), video);
        } else {
            let mut audio = AudioConfig::new(AudioCodec::Opus, 48_000, 2);
            audio.container = Container::Legacy;
            catalog.audio.renditions.insert(name.clone(), audio);
        }
        renditions.push((if is_video { Kind::Video } else { Kind::Audio }, name));
    }
    let json = Bytes::from(catalog.to_json().expect("a catalog"));
    let info =
        hang::Catalog::default_track_info().with_compression(moq_net::track::Compression::None);
    let catalog_track = broadcast
        .create_track(hang::Catalog::DEFAULT_NAME, info)
        .expect("no catalog yet");
    let catalog_group = catalog_track
        .append_group(Frame::new(Timestamp::ZERO, json))
        .expect("a group");

    let mut tracks: Vec<Track> = renditions
        .iter()
        .map(|(kind, name)| {
            let shape = SHAPES[random.random_range(0..SHAPES.len())];
            let mut scale =
                [None, Some(1_000_000), Some(90_000), Some(1_000)][random.random_range(0..4)];
            if shape == Shape::Back {
                scale = None;
            }
            let max_age = [1, 5, 30, 600][random.random_range(0..4)];
            let mut info =
                moq_net::track::Info::default().with_max_age(Duration::from_secs(max_age));
            if let Some(scale) = scale {
                info = info.with_timescale(moq_net::Timescale::new(scale).expect("not zero"));
            }
            Track {
                shape,
                is_video: *kind == Kind::Video,
                scale,
                newest: 0,
                producer: broadcast.create_track(name.as_str(), info),
                group: None,
                events: plan(shape, interval, length, random)
                    .events
                    .into_iter()
                    .peekable(),
            }
        })
        .collect();

    let mut config = Config::default();
    config.window = Duration::from_secs([4, 16, 60][random.random_range(0..3)]);
    let source = moq_mux::Source::new(origin.consume(), broadcast.consume());
    let (broadcaster, driver) = Broadcaster::new(source, config);
    let mut viewer = Viewer::new(broadcaster, driver, renditions);
    viewer.renders = usize::MAX;
    viewer.step(false);

    while let Some((index, now)) = tracks
        .iter_mut()
        .enumerate()
        .filter_map(|(index, it)| Some((index, it.events.peek()?.0)))
        .min_by_key(|it| it.1)
    {
        let now = Instant::ZERO
            .checked_add(Duration::from_micros(now))
            .expect("a short stream");
        while let Some(next) = clock.next().filter(|&it| it < now) {
            clock.advance(next);
            viewer.step(false);
        }
        clock.advance(now);
        let track = &mut tracks[index];
        let event = track.events.next().expect("it was seen").1;
        track.step(event);
        if track.events.peek().is_none() {
            // One track ends before another.
            track.close();
            if let Some(producer) = track.producer.take() {
                let _ = producer.finish();
            }
        }
        viewer.step(random.random_bool(0.1));
    }
    viewer.render();
    let _ = catalog_group.finish();
    let _ = catalog_track.finish();
    broadcast.close();
    for _ in 0..64 {
        viewer.step(false);
        let Some(next) = clock.next() else { break };
        clock.advance(next);
    }
    viewer.render();
    for (track, read) in tracks.iter().zip(&viewer.read) {
        super::super::log::note("track", *read as u64, &format!("{:?}", track.shape));
    }
}

#[test]
fn random_streams() {
    let count = std::env::var("STREAMS").map_or(100, |it| it.parse().expect("a number"));
    for seed in 0..count {
        stream(seed);
    }
}
