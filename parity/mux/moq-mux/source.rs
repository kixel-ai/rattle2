//! Below `container/source.rs`, so that a source can have what moq-mux learns from a track, without one.

use std::task::Poll;
use std::time::Duration;

use kio::clock::Instant;

use super::{Event, ExportSource, Resume, SourceState};
use crate::container::Frame;

/// Leaves the frames as they are.
pub(crate) fn plain(source: &mut ExportSource) {
    source.transform = None;
}

/// As a keyframe says how large the pictures are.
pub(crate) fn resolve(source: &mut ExportSource) {
    source.video_dimensions = Some((640, 360));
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

/// Passes on a frame of a group as `poll_track` does, or takes it for its parameter sets.
pub(crate) fn pass(
    source: &mut ExportSource,
    frame: Frame,
    group: u64,
) -> crate::Result<Option<Event>> {
    source.read = true;
    // The script goes on where the last subscription was.
    if let Some(reading) = &mut source.reading {
        reading.replay = 0;
    }
    let fresh = source.fresh(group);
    match source.passed(frame, Instant::now(), fresh) {
        Poll::Ready(event) => {
            let event = event?;
            if let Some(Event::Frame { frame, .. }) = &event {
                let at = Duration::try_from(frame.timestamp)?;
                source.latest = Some(source.latest.map_or(at, |latest| latest.max(at)));
            }
            Ok(event)
        }
        Poll::Pending => Ok(None),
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
