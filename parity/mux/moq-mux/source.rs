//! Below `container/source.rs`, so that a source can have what moq-mux learns from a track, without one.

use std::time::Duration;

use bytes::Bytes;

use super::{ExportSource, Reading, Resume, SourceState};

/// Leaves the frames as they are.
pub(crate) fn plain(source: &mut ExportSource) {
    source.transform = None;
}

/// As a keyframe says how large the pictures are.
pub(crate) fn resolve(source: &mut ExportSource) {
    source.video_dimensions = Some((640, 360));
}

/// What a frame says that its catalog left out, or that changed.
#[derive(Clone)]
pub(crate) struct Learnt {
    pub record: Option<Vec<u8>>,
    pub size: Option<(u32, u32)>,
}

/// Where a source is in its track.
#[derive(Clone, Copy)]
pub(crate) enum Cursor {
    Start,
    Within(u64, u64),
    After(u64),
}

/// The name of the track that it reads.
pub(crate) fn track(source: &ExportSource) -> String {
    source.target.track.clone()
}

/// As reading something that isn't a frame does.
pub(crate) fn read(source: &mut ExportSource) {
    source.read = true;
}

/// As reading a frame does.
pub(crate) fn follow(
    source: &mut ExportSource,
    at: Duration,
    group: u64,
    learnt: Option<Learnt>,
) {
    source.read = true;
    source.latest = Some(source.latest.map_or(at, |latest| latest.max(at)));
    let taken = match source.reading {
        Some(reading) if reading.group == group => reading.taken,
        _ => 0,
    };
    source.reading = Some(Reading {
        group,
        taken: taken + 1,
        replay: 0,
    });
    source.delivered = Some(group);
    if let Some(learnt) = learnt {
        source.description = learnt.record.map(Bytes::from);
        source.video_dimensions = learnt.size;
    }
}

/// As the end of a group does.
pub(crate) fn close(source: &mut ExportSource) {
    source.reading = None;
}

/// As the failure of its track does.
pub(crate) fn fail(source: &mut ExportSource) {
    source.stop();
    source.state = SourceState::Lost;
}

pub(crate) fn copy(it: &Resume) -> Resume {
    Resume {
        target: it.target.clone(),
        cursor: it.cursor,
        latest: it.latest,
        reached: it.reached,
    }
}

pub(crate) fn latest(it: &Resume) -> Option<u64> {
    let latest = it.latest?;
    Some(u64::try_from(latest.as_nanos()).expect("a small time"))
}

pub(crate) fn cursor(it: &Resume) -> Cursor {
    match it.cursor {
        None => Cursor::Start,
        Some(super::Cursor::Within { group, taken }) => Cursor::Within(group, taken),
        Some(super::Cursor::After(group)) => Cursor::After(group),
    }
}
