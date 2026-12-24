//! Below `container/fmp4/export.rs`, so that it can declare tracks as an `Export` does, without a subscription. `cases.rt` of the
//! writer calls this, by the names that `rattle/moq_mux_fmp4/src/heads.rt` has for the port.

use std::collections::VecDeque;

use bytes::Bytes;
use hang::catalog::{
    AAC, AV1, AudioCodec, AudioConfig, AudioLayout, Color, ColorRange, Container, H264, H265, Tier,
    VP9, VideoCodec, VideoConfig,
};

use super::{
    Buffer, Clock, Declaration, Fmp4Track, Phase, Rendition as Config, catalog_timescale_audio,
    catalog_timescale_video,
};
use mp4_atom::Decode;

use crate::codec::{flac, opus};
use crate::codecs;
use crate::container::fmp4::{self, Error, muxer};
use crate::container::rotation::Rotation;

#[derive(Clone)]
pub(crate) struct Rendition {
    pub codec: u8,
    pub details: [u8; 12],
    pub is_in_band: bool,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub framerate: Option<f64>,
    pub reorder: Option<u8>,
    pub colour: Option<(Option<u8>, Option<u8>, Option<u8>, Option<bool>)>,
    pub turns: u8,
    pub aspect: (Option<u32>, Option<u32>),
    pub sample_rate: u32,
    pub channels: u32,
    pub has_layout: bool,
    pub bitrate: Option<u64>,
    pub language: Option<Vec<u8>>,
    pub record: Option<Vec<u8>>,
    pub is_catalogs: bool,
    pub init: Option<Vec<u8>>,
}

pub(crate) fn number(error: Error) -> u8 {
    match error {
        Error::UnsupportedSynthesis(_) => 40,
        Error::MissingVideoDimensions(_) => 41,
        Error::MissingVideoDescription(_) | Error::MissingAudioDescription(_) => 42,
        Error::Mp4(_) => 21,
        Error::InvalidAudioConfig { .. } => 43,
        Error::TimescaleTooLarge(_) => 44,
        Error::Flac(flac::Error::Short) => 45,
        Error::Flac(flac::Error::InvalidMarker) => 46,
        Error::Flac(flac::Error::MissingStreamInfo) => 47,
        Error::Opus(error) => match error {
            opus::Error::HeadTooShort => 50,
            opus::Error::InvalidSignature => 51,
            opus::Error::UnsupportedVersion(_) => 52,
            opus::Error::UnsupportedChannelCount(_) => 53,
            opus::Error::UnsupportedMappingFamily(_) => 54,
            opus::Error::MappingTableTooShort => 55,
            opus::Error::InvalidMappingTable => 56,
        },
        Error::OpusChannelCount { .. } => 57,
        Error::NoTracks => 71,
        Error::MultipleTracks => 72,
        other => panic!("{other:?} is new"),
    }
}

/// A video's codec by its number.
pub(crate) fn codec(number: u8, details: [u8; 12], is_in_band: bool) -> VideoCodec {
    let [a, b, c, d, e, f, g, h, ..] = details;
    match number {
        0 => VideoCodec::H264(H264 {
            profile: a,
            constraints: b,
            level: c,
            in_band: is_in_band,
        }),
        1 => VideoCodec::H265(H265 {
            in_band: is_in_band,
            profile_space: a >> 6,
            profile_idc: a & 31,
            profile_compatibility_flags: [b, c, d, e],
            tier: if a & 32 == 0 { Tier::Main } else { Tier::High },
            level_idc: details[11],
            constraint_flags: details[5..11].try_into().expect("6 bytes"),
        }),
        2 => VideoCodec::AV1(AV1 {
            profile: a,
            level: b,
            tier: if c % 2 == 1 { Tier::High } else { Tier::Main },
            bit_depth: d,
            mono_chrome: e % 2 == 1,
            chroma_subsampling_x: f % 2 == 1,
            chroma_subsampling_y: g % 2 == 1,
            chroma_sample_position: h,
            ..AV1::default()
        }),
        3 => VideoCodec::VP8,
        4 => VideoCodec::VP9(VP9 {
            profile: a,
            level: b,
            bit_depth: c,
            chroma_subsampling: d,
            color_primaries: e,
            transfer_characteristics: f,
            matrix_coefficients: g,
            full_range: h % 2 == 1,
        }),
        _ => VideoCodec::Unknown("other".into()),
    }
}

impl Rendition {
    pub(crate) fn is_video(&self) -> bool {
        self.codec < 5 || self.codec == 8
    }

    fn container(&self) -> Container {
        match &self.init {
            Some(init) => Container::Cmaf {
                init: Bytes::copy_from_slice(init),
            },
            None => Container::Legacy,
        }
    }

    pub(crate) fn video(&self) -> VideoConfig {
        let mut config = VideoConfig::new(codec(self.codec, self.details, self.is_in_band));
        config.coded_width = self.width;
        config.coded_height = self.height;
        config.framerate = self.framerate;
        config.reorder = self.reorder;
        (config.display_aspect_width, config.display_aspect_height) = self.aspect;
        config.color = self.colour.map(|(primaries, transfer, matrix, is_full)| {
            let mut color = Color::default();
            (color.primaries, color.transfer, color.matrix) = (primaries, transfer, matrix);
            color.range = is_full.map(|it| {
                if it {
                    ColorRange::Full
                } else {
                    ColorRange::Limited
                }
            });
            color
        });
        if self.is_catalogs {
            config.description = self.record.clone().map(Bytes::from);
        }
        config.container = self.container();
        config
    }

    pub(crate) fn audio(&self) -> AudioConfig {
        let codec = match self.codec {
            5 => AudioCodec::Opus,
            6 => AudioCodec::AAC(AAC {
                profile: self.details[0],
            }),
            7 => AudioCodec::Flac,
            _ => AudioCodec::Unknown("other".into()),
        };
        let mut config = AudioConfig::new(codec, self.sample_rate, self.channels);
        config.layout = self.has_layout.then_some(AudioLayout::Ambisonic);
        config.bitrate = self.bitrate;
        config.lang = self
            .language
            .clone()
            .map(|it| String::from_utf8(it).expect("ASCII"));
        config.description = self.record.clone().map(Bytes::from);
        config.container = self.container();
        config
    }

    fn config(&self) -> Config {
        if self.is_video() {
            let rotation = [
                None,
                Some(Rotation::Quarter),
                Some(Rotation::Half),
                Some(Rotation::ThreeQuarter),
                Some(Rotation::None),
            ];
            Config::Video(self.video(), rotation[usize::from(self.turns)])
        } else {
            Config::Audio(self.audio())
        }
    }

    /// `Fmp4Track::declaration` where the source has what the catalog leaves out.
    fn declaration(&self, id: u32) -> Result<Declaration, u8> {
        let (scale, _) = scale(self);
        let config = self.config();
        if self.init.is_some() {
            return carried(id, scale, config).map_err(cmaf);
        }
        let mut trak = match &config {
            Config::Video(video, _) => {
                fmp4::synthesize_video_trak(id, scale, video, self.record.as_deref())
            }
            Config::Audio(audio) => fmp4::synthesize_audio_trak(id, scale, audio),
        }
        .map_err(number)?;
        config.rotate(&mut trak);
        Ok(Declaration::synthesized(trak))
    }
}

fn cmaf(error: crate::Error) -> u8 {
    match error {
        crate::Error::Cmaf(it) => number(it),
        crate::Error::Mp4(_) => 21,
        other => panic!("{other:?} is new"),
    }
}

/// `Fmp4Track::declaration` itself, which needs no subscription here.
fn carried(track_id: u32, timescale: u64, config: Config) -> crate::Result<Declaration> {
    let track = Fmp4Track {
        phase: Phase::Stopped,
        is_video: config.is_video(),
        config,
        declaration: None,
        pending: VecDeque::new(),
        closing: false,
        clock: Clock::default(),
        declared_group: None,
        buffer: Buffer::Empty,
        opus: false,
        default_frame: None,
        recent: [None; 2],
        latest: None,
        decode_end: None,
        held: 0,
        track_id,
        timescale,
    };
    Ok(track.declaration()?.expect("it needs no source"))
}

/// Only the port refuses more.
pub(crate) fn takes(_: &Rendition) -> bool {
    true
}

/// A `Muxer` keeps a segment without `mvex` like that, although fragments follow. The port adds what an `Export` adds.
fn extended(init: Bytes) -> crate::Result<Bytes> {
    let mut rest = &init[..];
    let ftyp = mp4_atom::Ftyp::decode(&mut rest).expect("its own box");
    let moov = mp4_atom::Moov::decode(&mut rest).expect("its own box");
    if moov.mvex.is_some() {
        return Ok(init);
    }
    let trex = Declaration::synthesized(moov.trak[0].clone()).trex;
    Ok(fmp4::encode_init(Some(ftyp), moov.trak, vec![trex])?)
}

/// `Muxer::init`, before any group was read.
pub(crate) fn single(it: &Rendition) -> Result<Option<Vec<u8>>, u8> {
    let timescale = moq_net::Timescale::new(scale(it).0).map_err(|_| 44)?;
    let muxer = if it.is_video() {
        let mut config = it.video();
        config.description = it.record.clone().map(Bytes::from);
        muxer::open::of_video(&config, timescale)
    } else {
        muxer::open::of_audio(&it.audio(), timescale)
    }
    .map_err(codecs::number)?;
    let init = muxer.init().and_then(|it| it.map(extended).transpose());
    init.map(|it| it.map(|it| it.to_vec()))
        .map_err(codecs::number)
}

pub(crate) fn scale(it: &Rendition) -> (u64, Option<u128>) {
    let config = it.config();
    let scale = match &config {
        Config::Video(video, _) => catalog_timescale_video(video),
        Config::Audio(audio) => catalog_timescale_audio(audio),
    };
    let frame = config.default_frame().map(|it| it.as_nanos());
    (scale.expect("a known container"), frame)
}

/// `Export::build_init`, of tracks that are declared in the order of their numbers.
pub(crate) fn init(all: &[Rendition]) -> Result<Vec<u8>, u8> {
    let whose = |error| if all.len() == 1 { error } else { 255 };
    let mut tracks = Vec::new();
    for (index, it) in all.iter().enumerate() {
        let id = index as u32 + 1;
        let declared = it.declaration(id).map_err(whose)?;
        tracks.push((!it.is_video(), id, declared));
    }
    tracks.sort_by_key(|it| (it.0, it.1));
    let ftyp = tracks.iter().find_map(|(_, _, it)| it.ftyp.clone());
    let (traks, trexs) = tracks
        .into_iter()
        .map(|(_, _, it)| (it.trak, it.trex))
        .unzip();
    let bytes = fmp4::encode_init(ftyp, traks, trexs).map_err(|it| whose(number(it)))?;
    Ok(bytes.to_vec())
}
