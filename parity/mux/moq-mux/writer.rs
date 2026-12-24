//! What `cases.rt` of the writer calls, by the names that `rattle/moq_mux_fmp4/src/writer.rt` has for the port.

use std::time::Duration;

use bytes::Bytes;
use moq_net::{Timescale, Timestamp};

use crate::container::fmp4::{self, FragmentInfo, sample::Defaults};
use crate::container::{Frame, ReorderError, isobmff};

pub(crate) use crate::container::fmp4::export::open::Export;

#[derive(Clone, Copy)]
pub(crate) struct Kind {
    pub scale: u64,
    pub is_video: bool,
    pub is_opus: bool,
    pub cadence: u64,
    pub depth: Option<u8>,
    pub may_reorder: bool,
}

pub(crate) struct Given {
    pub at: (u64, u64),
    pub duration: Option<(u64, u64)>,
    pub is_keyframe: bool,
    pub bytes: Vec<u8>,
}

pub(crate) struct Read {
    pub bytes: Vec<u8>,
    pub at: u64,
    pub duration: Option<u64>,
    pub is_keyframe: bool,
}

pub(crate) struct Piece {
    pub bytes: Vec<u8>,
    pub duration: u128,
    pub is_independent: bool,
}

pub(crate) fn number(error: crate::Error) -> u8 {
    use crate::Error;

    match error {
        Error::Cmaf(it) => cmaf(it),
        Error::TimestampOverflow(_) => 2,
        Error::Reorder(ReorderError::Reordered(_)) => 6,
        Error::Reorder(ReorderError::Presentation) => 7,
        Error::Reorder(ReorderError::Tie) => 8,
        Error::Reorder(ReorderError::Undrained) => 10,
        other => panic!("{other:?} is new"),
    }
}

fn cmaf(error: isobmff::Error) -> u8 {
    use isobmff::Error;

    match error {
        Error::PtsOverflow => 1,
        Error::TimestampOverflow(_) => 2,
        Error::SampleDurationTooSmall(_) => 3,
        Error::SampleDurationInexact(_) => 4,
        Error::SampleDurationTooLarge(_) => 5,
        Error::TrackRewound { .. } => 13,
        Error::TrackUndescribed(_) => 60,
        Error::Mp4(_) => 21,
        Error::MetadataTooLarge { .. } => 22,
        Error::TooManySamples(_) => 23,
        Error::NoMoof => 24,
        Error::NoMdat => 25,
        Error::NoTraf => 26,
        Error::NoTfdt => 27,
        Error::MissingTrun => 28,
        Error::UnsupportedBaseDataOffset => 30,
        Error::InvalidDataOffset => 31,
        Error::EmptySample => 32,
        Error::SampleRangeOutOfBounds { .. } => 33,
        Error::MissingSampleDuration => 34,
        other => panic!("{other:?} is new"),
    }
}

pub(crate) fn time((value, scale): (u64, u64)) -> Result<Timestamp, u8> {
    Timestamp::from_scale(value, scale).map_err(|_| 9)
}

fn some_time(at: Option<(u64, u64)>) -> Result<Option<Timestamp>, u8> {
    at.map(time).transpose()
}

pub(crate) fn frame(it: &Given) -> Result<Frame, u8> {
    let mut frame = Frame::new(time(it.at)?, Bytes::copy_from_slice(&it.bytes));
    frame.keyframe = it.is_keyframe;
    frame.duration = some_time(it.duration)?;
    Ok(frame)
}

fn frames(all: &[Given]) -> Result<Vec<Frame>, u8> {
    all.iter().map(frame).collect()
}

fn medium(kind: Kind) -> fmp4::Kind {
    if kind.is_video {
        fmp4::Kind::Video
    } else {
        fmp4::Kind::Audio
    }
}

pub(crate) fn write(
    kind: Kind,
    track_id: u32,
    sequence_number: u32,
    base: u64,
    all: &[Given],
) -> Result<(Vec<u8>, u64), u8> {
    let info = FragmentInfo {
        track_id,
        timescale: Timescale::new(kind.scale).map_err(|_| 9)?,
        sequence_number,
        kind: medium(kind),
    };
    let (bytes, end) = fmp4::encode_at(info, base, &frames(all)?).map_err(cmaf)?;
    Ok((bytes.to_vec(), end))
}

pub(crate) fn read(bytes: &[u8], kind: Kind) -> Result<Vec<Read>, u8> {
    let track = fmp4::Track {
        timescale: Timescale::new(kind.scale).map_err(|_| 9)?,
        kind: medium(kind),
        defaults: Defaults::new(Some(&mp4_atom::Trex::default())),
    };
    let all =
        fmp4::decode(Bytes::copy_from_slice(bytes), None, track).map_err(|error| match error {
            isobmff::Error::PtsOverflow | isobmff::Error::TimestampOverflow(_) => 35,
            other => cmaf(other),
        })?;
    let one = |it: Frame| Read {
        bytes: it.payload.to_vec(),
        at: it.timestamp.value(),
        duration: it.duration.map(|it| it.value()),
        is_keyframe: it.keyframe,
    };
    Ok(all.into_iter().map(one).collect())
}

pub(crate) fn fragment(
    kind: Kind,
    sequence: u32,
    all: &[Given],
    end: Option<(u64, u64)>,
) -> Result<Vec<u8>, u8> {
    let muxer = fmp4::muxer::open::muxer(kind)?;
    let end = some_time(end)?;
    let bytes = muxer.fragment(sequence, &frames(all)?, end);
    bytes.map(|it| it.to_vec()).map_err(number)
}

pub(crate) struct Parts(fmp4::Parts);

fn pieces(all: Vec<fmp4::Part>) -> Vec<Piece> {
    let one = |it: fmp4::Part| Piece {
        bytes: it.bytes.to_vec(),
        duration: it.duration.as_nanos(),
        is_independent: it.independent,
    };
    all.into_iter().map(one).collect()
}

impl Parts {
    pub(crate) fn new(kind: Kind, segment: u64, step: u64) -> Result<Parts, u8> {
        let muxer = fmp4::muxer::open::muxer(kind)?;
        let parts = muxer.parts(segment, Duration::from_nanos(step));
        parts.map(Parts).map_err(number)
    }

    pub(crate) fn push(&mut self, it: &Given) -> Result<Vec<Piece>, u8> {
        self.0.push(frame(it)?).map(pieces).map_err(number)
    }

    // The port only looks here, and moq-mux gives the frame to change.
    pub(crate) fn newest(&mut self) -> Option<u64> {
        self.0.newest().map(|it| it.timestamp.value())
    }

    pub(crate) fn time_newest(&mut self, duration: (u64, u64)) -> Result<(), u8> {
        let duration = time(duration)?;
        if let Some(it) = self.0.newest() {
            it.duration.get_or_insert(duration);
        }
        Ok(())
    }

    pub(crate) fn finish(self, end: Option<(u64, u64)>) -> Result<Vec<Piece>, u8> {
        self.0.finish(some_time(end)?).map(pieces).map_err(number)
    }
}
