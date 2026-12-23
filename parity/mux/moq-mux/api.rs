//! What `cases.rt` calls, by the names that `rattle/moq_mux_core/src/api.rt` has for the port.

use bytes::{Bytes, BytesMut};
use moq_net::{Timescale, Timestamp};

use crate::catalog::timebase::Offset;
use crate::codec::annexb::{self, InBandCodec, NalIterator};
use crate::codec::av1::{self, Split, import::Lead};
use crate::container::Frame;
use crate::container::fmp4::{self, Kind, edit, sample::Defaults};
use crate::container::isobmff;

pub(crate) use crate::codec::annexb::{find_start_code, is_config_record, rbsp_prefix};
pub(crate) use crate::codec::av1::is_av1c;

pub(crate) struct Units {
    pub all: Vec<Vec<u8>>,
    pub error: u8,
}

fn nal(error: annexb::Error) -> u8 {
    match error {
        annexb::Error::MissingStartCode => 1,
        annexb::Error::InvalidStartCode => 2,
        annexb::Error::InvalidLengthSize(_) => 3,
        annexb::Error::Truncated => 4,
        annexb::Error::NalTooLarge => 5,
        other => panic!("{other} is new"),
    }
}

pub(crate) fn codecs(header: u8) -> [u8; 7] {
    let (one, two) = (InBandCodec::H264, InBandCodec::H265);
    let nal = [header];
    [
        InBandCodec::of_parameter_set(header).map_or(0, |it| match it {
            InBandCodec::H264 => 1,
            InBandCodec::H265 => 2,
        }),
        one.nal_type(&nal),
        one.is_vcl(&nal).into(),
        one.delimiter(),
        two.nal_type(&nal),
        two.is_vcl(&nal).into(),
        two.delimiter(),
    ]
}

pub(crate) fn after_start_code(data: &[u8]) -> Result<Option<usize>, u8> {
    annexb::after_start_code(data).map_err(nal)
}

pub(crate) fn units(data: &[u8], is_whole: bool) -> Units {
    let mut buffer = Bytes::copy_from_slice(data);
    let mut iterator = NalIterator::new(&mut buffer);
    let mut all = Vec::new();
    let mut error = 0;
    for it in iterator.by_ref() {
        match it {
            Ok(it) => all.push(it.to_vec()),
            Err(it) => {
                error = nal(it);
                break;
            }
        }
    }
    if is_whole && error == 0 {
        match iterator.flush() {
            Ok(last) => all.extend(last.map(|it| it.to_vec())),
            Err(it) => error = nal(it),
        }
    }
    Units { all, error }
}

pub(crate) fn prefixed_units(data: &[u8], size: usize) -> Units {
    let mut all = Vec::new();
    let iterator = match annexb::length_prefixed_nals(data, size) {
        Ok(it) => it,
        Err(it) => {
            return Units {
                all,
                error: nal(it),
            };
        }
    };
    for it in iterator {
        match it {
            Ok(it) => all.push(it.to_vec()),
            Err(it) => {
                return Units {
                    all,
                    error: nal(it),
                };
            }
        }
    }
    Units { all, error: 0 }
}

pub(crate) fn from_length_prefixed(
    data: &[u8],
    size: usize,
    prefix: Option<&[u8]>,
) -> Result<Vec<u8>, u8> {
    let all = annexb::from_length_prefixed(data, size, prefix);
    all.map(|it| it.to_vec()).map_err(nal)
}

pub(crate) fn to_length_prefixed(data: &[u8]) -> Result<Vec<u8>, u8> {
    let mut out = BytesMut::new();
    for it in annexb::complete_nals(data).map_err(nal)? {
        if !it.is_empty() {
            annexb::length_prefix(&mut out, &it).map_err(nal)?;
        }
    }
    Ok(out.to_vec())
}

pub(crate) fn rbsp(unit: &[u8], header: usize) -> Option<Vec<u8>> {
    annexb::rbsp_bytes(unit, header)
}

pub(crate) fn sei_messages(rbsp: &[u8]) -> Vec<(u32, Vec<u8>)> {
    let all = annexb::sei_messages(rbsp);
    all.map(|(kind, payload)| (kind, payload.to_vec()))
        .collect()
}

pub(crate) fn find_sequence_header(data: &[u8]) -> Option<Vec<u8>> {
    av1::import::find_sequence_header(data).map(|it| it.to_vec())
}

pub(crate) fn lead(prefix: &[u8], len: usize) -> (u8, usize, usize) {
    match av1::import::lead(prefix, len) {
        Lead::Short(need) => (0, need, 0),
        Lead::Carries(range) => (1, range.start, range.end),
        Lead::Lacks(at) => (2, at, 0),
        Lead::Unreadable => (3, 0, 0),
    }
}

pub(crate) struct Whole {
    pub bytes: Vec<u8>,
    pub at: u64,
    pub is_keyframe: bool,
}

impl From<Frame> for Whole {
    fn from(it: Frame) -> Whole {
        Whole {
            bytes: it.payload.to_vec(),
            at: it.timestamp.value(),
            is_keyframe: it.keyframe,
        }
    }
}

pub(crate) struct Splitter(Split);

fn seconds(at: u64) -> Timestamp {
    Timestamp::from_scale(at, 1).expect("small")
}

impl Splitter {
    pub(crate) fn new() -> Splitter {
        Splitter(Split::new())
    }

    pub(crate) fn push(&mut self, data: &[u8], at: u64) -> Result<Vec<Whole>, u8> {
        match self.0.decode(data, seconds(at)) {
            Ok(all) => Ok(all.into_iter().map(Whole::from).collect()),
            Err(crate::Error::Av1(av1::Error::ObuSizeTooLarge)) => Err(1),
            Err(crate::Error::Io(_) | crate::Error::Av1(av1::Error::ObuTooShort)) => Err(2),
            Err(other) => panic!("{other} is new"),
        }
    }

    pub(crate) fn flush(&mut self, at: u64) -> Vec<Whole> {
        let all = self.0.flush(seconds(at)).expect("a time");
        all.into_iter().map(Whole::from).collect()
    }

    pub(crate) fn reset(&mut self) {
        self.0.reset();
    }
}

#[allow(clippy::type_complexity, reason = "the port has the same type")]
pub(crate) fn box_header(data: &[u8]) -> Result<Option<(u32, usize, Option<u64>)>, u8> {
    use mp4_atom::DecodeMaybe;

    let mut cursor = std::io::Cursor::new(data);
    match mp4_atom::Header::decode_maybe(&mut cursor) {
        Ok(Some(it)) => {
            let kind = u32::from_be_bytes(it.kind.into());
            Ok(Some((
                kind,
                cursor.position() as usize,
                it.size.map(|it| it as u64),
            )))
        }
        Ok(None) => Ok(None),
        Err(_) => Err(1),
    }
}

pub(crate) struct Track {
    pub scale: u64,
    pub is_video: bool,
    pub size: u32,
    pub duration: u32,
    pub flags: u32,
}

pub(crate) struct Sample {
    pub bytes: Vec<u8>,
    pub at: u64,
    pub duration: Option<u64>,
    pub is_keyframe: bool,
}

pub(crate) fn fragment(
    data: &[u8],
    shown: Option<(u64, u64)>,
    track: Track,
) -> Result<Vec<Sample>, u8> {
    use isobmff::Error;

    let timescale = Timescale::new(track.scale).map_err(|_| 9)?;
    let shown = shown.map(|(value, scale)| Timestamp::from_scale(value, scale).map_err(|_| 9));
    let trex = mp4_atom::Trex {
        track_id: 1,
        default_sample_description_index: 1,
        default_sample_duration: track.duration,
        default_sample_size: track.size,
        default_sample_flags: track.flags,
    };
    let track = fmp4::Track {
        timescale,
        kind: if track.is_video {
            Kind::Video
        } else {
            Kind::Audio
        },
        defaults: Defaults::new(Some(&trex)),
    };
    let frames =
        fmp4::decode(Bytes::copy_from_slice(data), shown.transpose()?, track).map_err(|error| {
            match error {
                Error::Mp4(_) => 1,
                Error::MetadataTooLarge { .. } => 2,
                Error::TooManySamples(_) => 3,
                Error::NoMoof => 4,
                Error::NoMdat => 5,
                Error::NoTraf => 6,
                Error::NoTfdt => 7,
                Error::MissingTrun => 8,
                Error::UnsupportedBaseDataOffset => 10,
                Error::InvalidDataOffset => 11,
                Error::EmptySample => 12,
                Error::SampleRangeOutOfBounds { .. } => 13,
                Error::MissingSampleDuration => 14,
                Error::PtsOverflow | Error::TimestampOverflow(_) => 15,
                other => panic!("{other} is new"),
            }
        })?;
    let sample = |it: Frame| Sample {
        bytes: it.payload.to_vec(),
        at: it.timestamp.value(),
        duration: it.duration.map(|it| it.value()),
        is_keyframe: it.keyframe,
    };
    Ok(frames.into_iter().map(sample).collect())
}

pub(crate) fn ticks(value: u64, scale: u64, to: u64) -> Option<u64> {
    let at = Timestamp::from_scale(value, scale).ok()?;
    fmp4::timestamp_ticks(at, Timescale::new(to).ok()?).ok()
}

pub(crate) fn exact_ticks(value: u64, scale: u64, to: u64) -> Result<u32, u8> {
    let at = Timestamp::from_scale(value, scale).map_err(|_| 9)?;
    let to = Timescale::new(to).map_err(|_| 9)?;
    fmp4::trun_duration(at, to).map_err(|error| match error {
        isobmff::Error::SampleDurationTooSmall(_) => 1,
        isobmff::Error::SampleDurationInexact(_) => 2,
        isobmff::Error::SampleDurationTooLarge(_) => 3,
        other => panic!("{other} is new"),
    })
}

pub(crate) fn shift(micros: i64, value: u64, scale: u64) -> Result<u64, u8> {
    let at = Timestamp::from_scale(value, scale).map_err(|_| 9)?;
    let offset = Offset::from_micros(micros.into()).expect("64 bits");
    match offset.apply(at) {
        Ok(it) => Ok(it.value()),
        Err(crate::Error::UnmappableTimestamp(_)) => Err(1),
        Err(crate::Error::TimestampOverflow(_)) => Err(2),
        Err(other) => panic!("{other} is new"),
    }
}

pub(crate) struct Edit(edit::Edit);

impl Edit {
    pub(crate) fn delay(&self) -> u64 {
        self.0.presentation_start()
    }

    pub(crate) fn end(&self) -> Option<u64> {
        self.0.end()
    }

    pub(crate) fn present(&self, at: u64) -> Result<Option<u64>, isobmff::Error> {
        self.0.present(at)
    }

    pub(crate) fn decode(&self, at: i64) -> Result<i64, isobmff::Error> {
        self.0.decode(at)
    }
}

pub(crate) fn edit(
    entries: &[(u64, Option<u64>, bool)],
    movie: u32,
    media: u32,
    pre_skip: Option<u16>,
) -> Result<(Edit, u8), u8> {
    let mut trak = mp4_atom::Trak::default();
    trak.mdia.mdhd.timescale = media;
    if let Some(pre_skip) = pre_skip {
        let opus = mp4_atom::Opus {
            audio: mp4_atom::Audio {
                data_reference_index: 1,
                channel_count: 2,
                sample_size: 16,
                sample_rate: 48000.into(),
            },
            dops: mp4_atom::Dops {
                output_channel_count: 2,
                pre_skip,
                input_sample_rate: 48_000,
                output_gain: 0,
                channel_mapping: None,
            },
            btrt: None,
        };
        trak.mdia
            .minf
            .stbl
            .stsd
            .codecs
            .push(mp4_atom::Codec::Opus(opus));
    }
    let entry = |&(segment_duration, media_time, is_normal_rate): &(u64, Option<u64>, bool)| {
        mp4_atom::ElstEntry {
            segment_duration,
            media_time,
            media_rate: i16::from(is_normal_rate).into(),
        }
    };
    let elst = mp4_atom::Elst {
        entries: entries.iter().map(entry).collect(),
    };
    trak.edts = Some(mp4_atom::Edts { elst: Some(elst) });
    let (edit, problem) = edit::Edit::parse(&trak, movie).map_err(|_| 9)?;
    let problem = match problem {
        None => 0,
        Some("no edit presents media") => 1,
        Some("an edit follows the media edit") => 2,
        Some("media rate is not 1") => 3,
        Some("movie timescale is zero") => 4,
        Some(other) => panic!("{other} is new"),
    };
    Ok((Edit(edit), problem))
}
