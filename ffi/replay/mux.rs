//! moq-mux's scripts on the generated crates. What isn't exported by the
//! library comes from the core.

use moq_mux_core as mux;
use moq_mux_core::{
    self, Codec, Defaults, DurationError, FragmentError, NalError, ObuError, Offset, Range,
    ShiftError, TemporalUnit, Timescale, Timestamp,
};
use moq_mux_core::{BoxHeader, Edit, EditEntry, EditProblem, Lead};
use serde_json::{Value, json};

use super::calls::{Given, call, give, hex, int, maybe, result, variant};

pub use moq_mux_core::rbsp_prefix;

/// Units, and then the error that ended them, or 0.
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

fn name<T: std::fmt::Debug>(it: &T) -> Value {
    json!(format!("{it:?}"))
}

pub fn is_config_record(data: &[u8]) -> bool {
    let answer = mux::is_config_record(data);
    call("mux.is_config_record", [("data", hex(data))], answer.into());
    answer
}

pub fn is_av1c(data: &[u8]) -> bool {
    let answer = mux::is_av1c(data);
    call("mux.is_av1c", [("data", hex(data))], answer.into());
    answer
}

pub fn rbsp(unit: &[u8], header: usize) -> Option<Vec<u8>> {
    let answer = mux::rbsp(unit, header);
    let json = answer.as_deref().map_or(Value::Null, hex);
    call(
        "mux.rbsp",
        [("unit", hex(unit)), ("header", int(header))],
        json,
    );
    answer
}

pub fn codecs(header: u8) -> [u8; 7] {
    let set = Codec::of_parameter_set(header);
    let json = set.as_ref().map_or(Value::Null, name);
    call(
        "mux.Codec.of_parameter_set",
        [("header", int(header))],
        json,
    );
    let set = set.map_or(0, |it| match it {
        Codec::H264 => 1,
        Codec::H265 => 2,
    });
    let [one, two] = [Codec::H264, Codec::H265].map(|it| {
        let this = || ("self", variant("mux.Codec", it));
        let kind = it.unit_type(header);
        call(
            "mux.Codec.unit_type",
            [this(), ("header", int(header))],
            int(kind),
        );
        let is_slice = it.is_slice(kind);
        call(
            "mux.Codec.is_slice",
            [this(), ("unit_type", int(kind))],
            is_slice.into(),
        );
        call("mux.Codec.delimiter", [this()], int(it.delimiter()));
        [kind, is_slice.into(), it.delimiter()]
    });
    [set, one[0], one[1], one[2], two[0], two[1], two[2]]
}

pub fn after_start_code(data: &[u8]) -> Result<Option<usize>, u8> {
    moq_mux_core::after_start_code(data).map_err(nal)
}

pub fn find_start_code(data: &[u8]) -> Option<(usize, usize)> {
    moq_mux_core::find_start_code(data).map(|it| (it.at(), it.len()))
}

fn range(it: &Range) -> Value {
    json!({ "start": int(it.start), "end": int(it.end) })
}

/// Copies what the ranges say, which are in order.
fn copied(data: &[u8], it: &mux::Units) -> Units {
    assert!(it.all.is_sorted_by(|one, two| one.end <= two.start));
    Units {
        all: it
            .all
            .iter()
            .map(|it| data[it.start..it.end].to_vec())
            .collect(),
        error: it.error.map_or(0, nal),
    }
}

fn units_json(it: &mux::Units) -> Value {
    let all: Vec<_> = it.all.iter().map(range).collect();
    json!({ "all": all, "error": it.error.as_ref().map_or(Value::Null, name) })
}

pub fn units(data: &[u8], is_whole: bool) -> Units {
    let answer = mux::annexb_units(data, is_whole);
    let args = [("data", hex(data)), ("is_whole", is_whole.into())];
    call("mux.annexb_units", args, units_json(&answer));
    copied(data, &answer)
}

pub fn prefixed_units(data: &[u8], size: usize) -> Units {
    let answer = mux::prefixed_units(data, size);
    let args = [("data", hex(data)), ("size", int(size))];
    call("mux.prefixed_units", args, units_json(&answer));
    copied(data, &answer)
}

pub fn from_length_prefixed(
    data: &[u8],
    size: usize,
    prefix: Option<&[u8]>,
) -> Result<Vec<u8>, u8> {
    let answer = mux::from_length_prefixed(data, size, prefix);
    let args = [
        ("data", hex(data)),
        ("size", int(size)),
        ("prefix", prefix.map_or(Value::Null, hex)),
    ];
    call(
        "mux.from_length_prefixed",
        args,
        result(&answer, |it: &Vec<u8>| hex(it), name),
    );
    answer.map_err(nal)
}

pub fn to_length_prefixed(data: &[u8]) -> Result<Vec<u8>, u8> {
    let answer = mux::to_length_prefixed(data);
    let json = result(&answer, |it: &Vec<u8>| hex(it), name);
    call("mux.to_length_prefixed", [("data", hex(data))], json);
    answer.map_err(nal)
}

pub fn sei_messages(rbsp: &[u8]) -> Vec<(u32, Vec<u8>)> {
    let answer = mux::sei_messages(rbsp);
    let json = |it: &mux::Sei| json!({ "kind": int(it.kind), "payload": range(&it.payload) });
    let all: Vec<_> = answer.iter().map(json).collect();
    call("mux.sei_messages", [("rbsp", hex(rbsp))], all.into());
    let copied = |it: mux::Sei| (it.kind, rbsp[it.payload.start..it.payload.end].to_vec());
    answer.into_iter().map(copied).collect()
}

pub fn find_sequence_header(data: &[u8]) -> Option<Vec<u8>> {
    let answer = mux::sequence_header(data);
    let json = answer.as_ref().map_or(Value::Null, range);
    call("mux.sequence_header", [("data", hex(data))], json);
    answer.map(|it| data[it.start..it.end].to_vec())
}

pub fn lead(prefix: &[u8], len: usize) -> (u8, usize, usize) {
    match moq_mux_core::lead(prefix, len) {
        Lead::Short(need) => (0, need, 0),
        Lead::Carries(span) => (1, span.start(), span.end()),
        Lead::Lacks(at) => (2, at, 0),
        Lead::Unreadable => (3, 0, 0),
    }
}

fn timescale(units: u64) -> Option<Given<Timescale>> {
    give(
        "mux.Timescale.new",
        [("units", int(units))],
        Timescale::new(units),
    )
}

fn time(value: u64, scale: u64) -> Option<Given<Timestamp>> {
    let scale = timescale(scale)?;
    let args = [("value", int(value)), ("scale", scale.on())];
    give("mux.Timestamp.new", args, Timestamp::new(value, scale.it))
}

/// Reads a timestamp that Rust gave.
fn value(at: &Given<Timestamp>) -> u64 {
    let answer = at.it.value();
    call("mux.Timestamp.value", [("self", at.on())], int(answer));
    answer
}

pub struct Whole {
    pub bytes: Vec<u8>,
    pub at: u64,
    pub is_keyframe: bool,
}

pub struct Splitter(Given<mux::Splitter>);

impl Splitter {
    pub fn new() -> Splitter {
        let it = give("mux.Splitter.new", [], Some(mux::Splitter::new()));
        Splitter(it.expect("a splitter"))
    }

    fn ready(&mut self) -> Vec<Whole> {
        let mut all = Vec::new();
        loop {
            let it = self.0.it.next();
            let Some(it) = give("mux.Splitter.next", [("self", self.0.on())], it) else {
                return all;
            };
            all.push(whole(&it));
        }
    }

    pub fn push(&mut self, data: &[u8], at: u64) -> Result<Vec<Whole>, u8> {
        let at = time(at, 1).expect("small");
        let answer = self.0.it.push(data, at.it);
        let args = [("self", self.0.on()), ("data", hex(data)), ("at", at.on())];
        call(
            "mux.Splitter.push",
            args,
            result(&answer, |()| Value::Null, name),
        );
        match answer {
            Ok(()) => Ok(self.ready()),
            Err(ObuError::SizeTooLarge) => Err(1),
            Err(ObuError::Header) => Err(2),
        }
    }

    pub fn flush(&mut self, at: u64) -> Vec<Whole> {
        let at = time(at, 1).expect("small");
        self.0.it.flush(at.it);
        let args = [("self", self.0.on()), ("at", at.on())];
        call("mux.Splitter.flush", args, Value::Null);
        self.ready()
    }

    pub fn reset(&mut self) {
        self.0.it.reset();
        call("mux.Splitter.reset", [("self", self.0.on())], Value::Null);
    }
}

fn whole(unit: &Given<TemporalUnit>) -> Whole {
    let this = || ("self", unit.on());
    let bytes = unit.it.bytes().to_vec();
    call("mux.TemporalUnit.bytes", [this()], hex(&bytes));
    let is_keyframe = unit.it.is_keyframe();
    call("mux.TemporalUnit.is_keyframe", [this()], is_keyframe.into());
    let at = give("mux.TemporalUnit.at", [this()], Some(unit.it.at())).expect("a time");
    Whole {
        bytes,
        at: value(&at),
        is_keyframe,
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
    let scale = timescale(track.scale).ok_or(9)?;
    let shown = shown.map(|(value, scale)| time(value, scale).ok_or(9));
    let shown = shown.transpose()?;
    let args = [
        ("size", int(track.size)),
        ("duration", int(track.duration)),
        ("flags", int(track.flags)),
    ];
    let defaults = Defaults::new(track.size, track.duration, track.flags);
    let defaults = give("mux.Defaults.new", args, Some(defaults)).expect("defaults");
    let args = [
        ("timescale", scale.on()),
        ("is_video", track.is_video.into()),
        ("defaults", defaults.on()),
    ];
    let track = mux::Track::new(scale.it, track.is_video, defaults.it);
    let track = give("mux.Track.new", args, Some(track)).expect("a track");
    let args = [
        ("data", hex(data)),
        ("shown", shown.as_ref().map_or(Value::Null, Given::on)),
        ("track", track.on()),
    ];
    let answer = mux::fragment_frames(data, shown.map(|it| it.it), track.it);
    let frames = |all: &Vec<mux::Frame>| {
        let json = |it: &mux::Frame| {
            json!({ "payload": range(&it.payload), "at": int(it.at), "duration": maybe(it.duration),
                "is_keyframe": it.is_keyframe })
        };
        all.iter().map(json).collect()
    };
    call("mux.fragment_frames", args, result(&answer, frames, name));
    let frames = answer.map_err(|error| match error {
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
    let sample = |it: mux::Frame| Sample {
        bytes: data[it.payload.start..it.payload.end].to_vec(),
        at: it.at,
        duration: it.duration,
        is_keyframe: it.is_keyframe,
    };
    Ok(frames.into_iter().map(sample).collect())
}

pub fn ticks(value: u64, scale: u64, to: u64) -> Option<u64> {
    let (at, to) = (time(value, scale)?, timescale(to)?);
    let answer = at.it.ticks(to.it);
    call(
        "mux.Timestamp.ticks",
        [("self", at.on()), ("to", to.on())],
        maybe(answer),
    );
    answer
}

pub fn exact_ticks(value: u64, scale: u64, to: u64) -> Result<u32, u8> {
    let (at, to) = (time(value, scale).ok_or(9)?, timescale(to).ok_or(9)?);
    let answer = at.it.exact_ticks(to.it);
    let args = [("self", at.on()), ("to", to.on())];
    call(
        "mux.Timestamp.exact_ticks",
        args,
        result(&answer, |it| int(it), name),
    );
    answer.map_err(|error| match error {
        DurationError::TooSmall => 1,
        DurationError::Inexact => 2,
        DurationError::TooLarge => 3,
    })
}

pub fn shift(micros: i64, value: u64, scale: u64) -> Result<u64, u8> {
    let at = time(value, scale).ok_or(9)?;
    let offset = give(
        "mux.Offset.new",
        [("micros", int(micros))],
        Some(Offset::new(micros)),
    );
    let offset = offset.expect("an offset");
    let args = [("self", offset.on()), ("at", at.on())];
    match offset.it.shift(at.it) {
        Ok(it) => {
            let it = give("mux.Offset.shift", args, Some(it)).expect("a time");
            let units = give(
                "mux.Timestamp.scale",
                [("self", it.on())],
                Some(it.it.scale()),
            );
            let units = units.expect("a scale");
            call(
                "mux.Timescale.units",
                [("self", units.on())],
                int(units.it.units()),
            );
            assert_eq!(units.it.units(), scale);
            Ok(self::value(&it))
        }
        Err(error) => {
            call("mux.Offset.shift", args, json!({ "error": name(&error) }));
            Err(match error {
                ShiftError::Unmappable => 1,
                ShiftError::Overflow => 2,
            })
        }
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
