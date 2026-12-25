//! What `cases.rt` calls, by the names that `rattle/hls_export/src/api.rt` has for the port. A module of moq-hls's `export`.

use std::time::Duration;

use kio::clock::Wall;

use super::grid::{self, ContentEnd, Slot};
use super::master::{self, AudioVariant, LiveAudio, VideoVariant};
use super::playlist::{self, OpenSegment};
use super::{Kind, mpd, nanos, segments};
use crate::open::{put, put_option};

pub(crate) use super::rendition::open::{Config, Export, Replaced};
pub(crate) use crate::server::asked::{put_query, put_range, put_route};
pub(crate) use moq_net::Timestamp;

/// The tags that a script has.
pub(crate) fn tag(it: u8) -> &'static [u8] {
    super::rendition::open::tag(it).as_bytes()
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).expect("the script gives UTF-8")
}

pub(super) fn wall(nanos: u64) -> Wall {
    Wall::UNIX_EPOCH.saturating_add(Duration::from_nanos(nanos))
}

fn duration(nanos: u128) -> Duration {
    Duration::from_nanos(u64::try_from(nanos).expect("the script gives 64 bits"))
}

pub(crate) fn token(bytes: &[u8]) -> String {
    text(bytes)
}

pub(crate) fn time(value: u64, scale: u64) -> Option<Timestamp> {
    Timestamp::from_scale(value, scale).ok()
}

fn put_slots(slots: Vec<Slot>, out: &mut Vec<u8>) {
    for slot in slots {
        match slot {
            Slot::Media {
                segment,
                groups,
                pts,
                media,
                start,
                end,
                content,
                whole,
            } => {
                out.push(1);
                put(segment.into(), out);
                put(groups.len() as u128, out);
                groups
                    .prefix(usize::MAX)
                    .iter()
                    .for_each(|&it| put(it.into(), out));
                let (at, is_declared) = match content {
                    ContentEnd::Declared(at) => (at, 1),
                    ContentEnd::Inferred(at) => (at, 0),
                };
                for it in [pts, media, start, end, at] {
                    put(nanos(it), out);
                }
                out.push(is_declared + 2 * u8::from(whole));
            }
            Slot::Gap { segment, pts, end } => {
                out.push(2);
                put(segment.into(), out);
                put(nanos(pts), out);
                put(nanos(end), out);
            }
            Slot::Reset => out.push(3),
        }
    }
    out.push(0);
}

pub(crate) struct Grid {
    length: Duration,
    grid: grid::Grid,
}

impl Grid {
    pub(crate) fn new(interval: u64) -> Self {
        let length = grid::segment_length(Duration::from_nanos(interval));
        Self {
            length,
            grid: grid::Grid::new(length, segments::MAX_SEGMENTS),
        }
    }

    pub(crate) fn length(&self) -> u64 {
        u64::try_from(self.length.as_nanos()).expect("the script gives 64 bits")
    }

    pub(crate) fn part(&self) -> u64 {
        u64::try_from(grid::part_step(self.length).as_nanos()).expect("half a second")
    }

    pub(crate) fn group(
        &mut self,
        start: u64,
        pts: Timestamp,
        media: Timestamp,
        out: &mut Vec<u8>,
    ) {
        put_slots(self.grid.group(start, pts, media), out);
    }

    pub(crate) fn reach(&mut self, at: Timestamp, out: &mut Vec<u8>) {
        put_slots(self.grid.reach(at), out);
    }

    pub(crate) fn end(&mut self, at: Timestamp, out: &mut Vec<u8>) {
        put_slots(self.grid.end(at), out);
    }

    pub(crate) fn declare(&mut self, at: Timestamp) {
        self.grid.declare(at);
    }

    pub(crate) fn stop(&mut self, at: Timestamp, out: &mut Vec<u8>) {
        put_slots(self.grid.stop(at), out);
    }

    pub(crate) fn break_continuity(&mut self, out: &mut Vec<u8>) {
        put_slots(self.grid.break_continuity(), out);
    }

    pub(crate) fn finish(
        &mut self,
        reach: Option<Timestamp>,
        end: Option<Timestamp>,
        out: &mut Vec<u8>,
    ) {
        put_slots(self.grid.finish(reach, end), out);
    }

    pub(crate) fn state(&self, out: &mut Vec<u8>) {
        match self.grid.opened() {
            Some((segment, groups, whole)) => {
                out.push(1 + u8::from(whole));
                put(segment.into(), out);
                put(groups.len() as u128, out);
            }
            None => out.push(0),
        }
        put_option(self.grid.open_start().map(nanos), out);
        out.push(self.grid.pending().into());
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Part {
    pub duration: u128,
    pub length: u64,
    pub is_independent: bool,
}

pub(crate) struct Segment {
    pub segment: u64,
    pub tag: String,
    pub map: Option<String>,
    pub duration: u128,
    pub is_gap: bool,
    pub is_discontinuity: bool,
    pub date: Option<u64>,
    pub parts: Vec<Part>,
}

pub(crate) struct Open {
    pub segment: u64,
    pub tag: String,
    pub map: Option<String>,
    pub is_discontinuity: bool,
    pub parts: Vec<Part>,
}

pub(crate) struct Snapshot {
    pub target_duration: u64,
    pub media_sequence: u64,
    pub discontinuity_sequence: u64,
    pub segments: Vec<Segment>,
    pub is_finished: bool,
    pub generation: Option<String>,
    pub part_target: Option<u128>,
    pub hold_back: Option<u128>,
    pub open: Option<Open>,
    pub is_delta: bool,
}

fn parts(parts: Vec<Part>) -> Vec<playlist::Part> {
    let part = |it: Part| playlist::Part {
        duration: duration(it.duration),
        length: it.length,
        independent: it.is_independent,
    };
    parts.into_iter().map(part).collect()
}

pub(crate) fn render_media(snapshot: Snapshot, init: &[u8], query: Option<&[u8]>) -> Vec<u8> {
    let segment = |it: Segment| playlist::Segment {
        segment: it.segment,
        tag: it.tag,
        map: it.map,
        duration: duration(it.duration),
        gap: it.is_gap,
        discontinuity: it.is_discontinuity,
        program_date_time: it.date.map(wall),
        parts: parts(it.parts),
    };
    let snapshot = playlist::Snapshot {
        target_duration: snapshot.target_duration,
        media_sequence: snapshot.media_sequence,
        discontinuity_sequence: snapshot.discontinuity_sequence,
        segments: snapshot.segments.into_iter().map(segment).collect(),
        finished: snapshot.is_finished,
        generation: snapshot.generation.map(Into::into),
        part_target: snapshot.part_target.map(duration),
        hold_back: snapshot.hold_back.map(duration),
        open: snapshot.open.map(|it| OpenSegment {
            segment: it.segment,
            tag: it.tag,
            map: it.map,
            discontinuity: it.is_discontinuity,
            parts: parts(it.parts),
        }),
        skip: snapshot.is_delta,
    };
    playlist::render_media(&snapshot, &text(init), query.map(text).as_deref()).into_bytes()
}

pub(crate) struct Video {
    pub uri: Vec<u8>,
    pub bandwidth: u64,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub codec: Vec<u8>,
}

pub(crate) struct Audio {
    pub name: Vec<u8>,
    pub uri: Vec<u8>,
    pub bandwidth: u64,
    pub codec: Vec<u8>,
    pub lang: Option<Vec<u8>>,
}

pub(crate) fn rendition_uri(
    identity: &[u8],
    is_video: bool,
    name: &[u8],
    query: Option<&[u8]>,
) -> Vec<u8> {
    let kind = if is_video { Kind::Video } else { Kind::Audio };
    master::rendition_uri(
        &text(identity),
        kind,
        &text(name),
        query.map(text).as_deref(),
    )
    .into_bytes()
}

pub(crate) fn render_master(video: Vec<Video>, audio: Vec<Audio>) -> Vec<u8> {
    let video = video.into_iter().map(|it| VideoVariant {
        uri: text(&it.uri),
        bandwidth: it.bandwidth,
        width: it.width,
        height: it.height,
        codec: text(&it.codec),
    });
    let audio = audio.into_iter().map(|it| LiveAudio {
        variant: AudioVariant {
            name: text(&it.name),
            uri: text(&it.uri),
            bandwidth: it.bandwidth,
            codec: text(&it.codec),
        },
        lang: it.lang.as_deref().map(text),
    });
    master::render_live(&video.collect::<Vec<_>>(), &audio.collect::<Vec<_>>()).into_bytes()
}

pub(crate) struct Rung {
    pub name: Vec<u8>,
    pub codec: Vec<u8>,
    pub bandwidth: u64,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub framerate: Option<u64>,
    pub sample_rate: Option<u32>,
    pub channel_count: Option<u32>,
    pub segments: Vec<(u64, u64)>,
    pub has_generation: bool,
}

pub(crate) fn render_mpd(
    identity: Vec<u8>,
    dates: (Option<u64>, u64),
    window: u64,
    is_finished: bool,
    video: Vec<Rung>,
    audio: Vec<Rung>,
    query: Option<&[u8]>,
) -> Vec<u8> {
    let representations = |rungs: Vec<Rung>, kind| {
        let representation = |it: Rung| mpd::Representation {
            name: text(&it.name),
            kind,
            bandwidth: it.bandwidth,
            codec: text(&it.codec),
            width: it.width,
            height: it.height,
            framerate: it.framerate.map(f64::from_bits),
            sample_rate: it.sample_rate,
            channel_count: it.channel_count,
            timescale: 1000,
            segments: it.segments,
            ended: is_finished,
            depth: Duration::ZERO,
            init: "0123abcd".into(),
            tag: "r8-01234567".into(),
            generation: it.has_generation.then(|| "run-7".into()),
        };
        rungs.into_iter().map(representation).collect()
    };
    let manifest = mpd::Manifest {
        identity: text(&identity).into(),
        availability_start: dates.0.map(wall),
        publish: wall(dates.1),
        window: Duration::from_nanos(window),
        finished: is_finished,
        video: representations(video, Kind::Video),
        audio: representations(audio, Kind::Audio),
    };
    mpd::render_manifest(&manifest, query.map(text).as_deref()).into_bytes()
}
