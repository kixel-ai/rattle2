//! What `cases.rt` calls, by the names that `rattle/moq_mux_core/src/api.rt` has for the core.

use rattle_mux::annexb::{self, Codec, NalError};
use rattle_mux::av1::{self, Lead, ObuError};
use rattle_mux::fmp4::{self, BoxHeader, Defaults, Edit, EditEntry, EditProblem, FragmentError};
use rattle_mux::time::{DurationError, Offset, ShiftError, Timescale, Timestamp};

pub use rattle_mux::annexb::{is_config_record, rbsp, rbsp_prefix};
pub use rattle_mux::av1::is_av1c;

pub struct Units {
    pub all: Vec<Vec<u8>>,
    pub error: u8,
}

fn nal(error: NalError) -> u8 {
    match error {
        NalError::MissingStartCode => 1,
        NalError::InvalidStartCode => 2,
        NalError::InvalidLengthSize => 3,
        NalError::Truncated => 4,
        NalError::TooLarge => 5,
    }
}

pub fn codecs(header: u8) -> [u8; 7] {
    let set = Codec::of_parameter_set(header).map_or(0, |it| match it {
        Codec::H264 => 1,
        Codec::H265 => 2,
    });
    let [one, two] = [Codec::H264, Codec::H265].map(|it| {
        let kind = it.unit_type(header);
        [kind, it.is_slice(kind).into(), it.delimiter()]
    });
    [set, one[0], one[1], one[2], two[0], two[1], two[2]]
}

pub fn after_start_code(data: &[u8]) -> Result<Option<usize>, u8> {
    annexb::after_start_code(data).map_err(nal)
}

pub fn find_start_code(data: &[u8]) -> Option<(usize, usize)> {
    annexb::find_start_code(data).map(|it| (it.at(), it.len()))
}

fn collect<'a>(units: impl Iterator<Item = Result<&'a [u8], NalError>>) -> Units {
    let (mut all, mut error) = (Vec::new(), 0);
    for it in units {
        match it {
            Ok(it) => all.push(it.to_vec()),
            Err(it) => error = nal(it),
        }
    }
    Units { all, error }
}

pub fn units(data: &[u8], is_whole: bool) -> Units {
    if is_whole {
        collect(annexb::units(data))
    } else {
        collect(annexb::complete_units(data))
    }
}

pub fn prefixed_units(data: &[u8], size: usize) -> Units {
    collect(annexb::length_prefixed(data, size))
}

pub fn from_length_prefixed(
    data: &[u8],
    size: usize,
    prefix: Option<&[u8]>,
) -> Result<Vec<u8>, u8> {
    annexb::from_length_prefixed(data, size, prefix).map_err(nal)
}

pub fn to_length_prefixed(data: &[u8]) -> Result<Vec<u8>, u8> {
    annexb::to_length_prefixed(data).map_err(nal)
}

pub fn sei_messages(rbsp: &[u8]) -> Vec<(u32, Vec<u8>)> {
    let all = annexb::sei_messages(rbsp);
    all.map(|(kind, payload)| (kind, payload.to_vec()))
        .collect()
}

pub fn find_sequence_header(data: &[u8]) -> Option<Vec<u8>> {
    av1::sequence_header(data).map(<[u8]>::to_vec)
}

pub fn lead(prefix: &[u8], len: usize) -> (u8, usize, usize) {
    match av1::lead(prefix, len) {
        Lead::Short(need) => (0, need, 0),
        Lead::Carries(span) => (1, span.start(), span.end()),
        Lead::Lacks(at) => (2, at, 0),
        Lead::Unreadable => (3, 0, 0),
    }
}

pub struct Whole {
    pub bytes: Vec<u8>,
    pub at: u64,
    pub is_keyframe: bool,
}

pub struct Splitter(av1::Splitter);

fn time(value: u64, scale: u64) -> Option<Timestamp> {
    Timestamp::new(value, Timescale::new(scale)?)
}

impl Splitter {
    pub fn new() -> Splitter {
        Splitter(av1::Splitter::new())
    }

    fn ready(&mut self) -> Vec<Whole> {
        std::iter::from_fn(|| self.0.next())
            .map(|it| Whole {
                bytes: it.bytes().to_vec(),
                at: it.at().value(),
                is_keyframe: it.is_keyframe(),
            })
            .collect()
    }

    pub fn push(&mut self, data: &[u8], at: u64) -> Result<Vec<Whole>, u8> {
        match self.0.push(data, time(at, 1).expect("small")) {
            Ok(()) => Ok(self.ready()),
            Err(ObuError::SizeTooLarge) => Err(1),
            Err(ObuError::Header) => Err(2),
        }
    }

    pub fn flush(&mut self, at: u64) -> Vec<Whole> {
        self.0.flush(time(at, 1).expect("small"));
        self.ready()
    }

    pub fn reset(&mut self) {
        self.0.reset();
    }
}

pub fn box_header(data: &[u8]) -> Result<Option<(u32, usize, Option<u64>)>, u8> {
    let header = BoxHeader::read(data).map_err(|_| 1)?;
    Ok(header.map(|it| (it.kind(), it.len(), it.size())))
}

pub struct Track {
    pub scale: u64,
    pub is_video: bool,
    pub size: u32,
    pub duration: u32,
    pub flags: u32,
}

pub struct Sample {
    pub bytes: Vec<u8>,
    pub at: u64,
    pub duration: Option<u64>,
    pub is_keyframe: bool,
}

pub fn fragment(data: &[u8], shown: Option<(u64, u64)>, track: Track) -> Result<Vec<Sample>, u8> {
    let scale = Timescale::new(track.scale).ok_or(9)?;
    let shown = shown.map(|(value, scale)| time(value, scale).ok_or(9));
    let defaults = Defaults::new(track.size, track.duration, track.flags);
    let track = fmp4::Track::new(scale, track.is_video, defaults);
    let frames = fmp4::frames(data, shown.transpose()?, track).map_err(|error| match error {
        FragmentError::Malformed => 1,
        FragmentError::BoxTooLarge => 2,
        FragmentError::TooManySamples => 3,
        FragmentError::NoMoof => 4,
        FragmentError::NoMdat => 5,
        FragmentError::NoTraf => 6,
        FragmentError::NoTfdt => 7,
        FragmentError::NoSamples => 8,
        FragmentError::BaseDataOffset => 10,
        FragmentError::DataOffset => 11,
        FragmentError::EmptySample => 12,
        FragmentError::SampleOutOfBounds => 13,
        FragmentError::NoDuration => 14,
        FragmentError::TimeOverflow => 15,
    })?;
    Ok(frames
        .map(|it| Sample {
            bytes: it.payload.to_vec(),
            at: it.at.value(),
            duration: it.duration.map(|it| it.value()),
            is_keyframe: it.is_keyframe,
        })
        .collect())
}

pub fn ticks(value: u64, scale: u64, to: u64) -> Option<u64> {
    time(value, scale)?.ticks(Timescale::new(to)?)
}

pub fn exact_ticks(value: u64, scale: u64, to: u64) -> Result<u32, u8> {
    let at = time(value, scale).ok_or(9)?;
    at.exact_ticks(Timescale::new(to).ok_or(9)?)
        .map_err(|error| match error {
            DurationError::TooSmall => 1,
            DurationError::Inexact => 2,
            DurationError::TooLarge => 3,
        })
}

pub fn shift(micros: i64, value: u64, scale: u64) -> Result<u64, u8> {
    let at = time(value, scale).ok_or(9)?;
    match Offset::new(micros).shift(at) {
        Ok(it) => {
            assert_eq!(it.scale().units(), scale);
            Ok(it.value())
        }
        Err(ShiftError::Unmappable) => Err(1),
        Err(ShiftError::Overflow) => Err(2),
    }
}

pub fn edit(
    entries: &[(u64, Option<u64>, bool)],
    movie: u32,
    media: u32,
    pre_skip: Option<u16>,
) -> Result<(Edit, u8), u8> {
    let entry = |&(duration, start, is_normal)| EditEntry::new(duration, start, is_normal);
    let entries: Vec<_> = entries.iter().map(entry).collect();
    let edit = Edit::new(&entries, movie, media, pre_skip).map_err(|_| 9)?;
    let problem = edit.problem().map_or(0, |it| match it {
        EditProblem::NoMedia => 1,
        EditProblem::Splice => 2,
        EditProblem::Rate => 3,
        EditProblem::MovieTimescale => 4,
    });
    Ok((edit, problem))
}
