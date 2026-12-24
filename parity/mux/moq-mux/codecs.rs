//! Below `container/fmp4/muxer.rs`: what frames say of a video. `codec_cases.rt` of the writer calls this, by the names that
//! `rattle/moq_mux_fmp4/src/codecs.rt` has for the port.

use bytes::Bytes;
use hang::catalog::Container;
use moq_net::Timestamp;

use super::Decoded;
use crate::codec::annexb::{self, InBand, InBandCodec};
use crate::codec::{av1, h264, h265, vp8, vp9};
use crate::container::Frame;
use crate::container::source::{self, VideoTransform};
use crate::heads::{self, Rendition};

fn unit(error: annexb::Error) -> u8 {
    match error {
        annexb::Error::MissingStartCode => 1,
        annexb::Error::InvalidStartCode => 2,
        annexb::Error::InvalidLengthSize(_) => 3,
        annexb::Error::Truncated => 4,
        annexb::Error::NalTooLarge => 5,
        annexb::Error::ParameterSetId(_) => 6,
        annexb::Error::MissingParameterSet(_) => 7,
    }
}

pub(crate) fn number(error: crate::Error) -> u8 {
    use crate::Error;

    match error {
        Error::Annexb(it)
        | Error::H264(h264::Error::Annexb(it))
        | Error::H265(h265::Error::Annexb(it)) => unit(it),
        Error::H264(h264::Error::MissingSps) => 8,
        Error::H265(h265::Error::MissingSps | h265::Error::NoBaseLayerSps) => 8,
        Error::H264(h264::Error::SpsParse | h264::Error::SpsTooShort) => 9,
        Error::H265(h265::Error::SpsParse) => 9,
        Error::H264(
            h264::Error::SpsTooLarge(_)
            | h264::Error::PpsTooLarge(_)
            | h264::Error::TooManySps(_)
            | h264::Error::TooManyPps(_),
        ) => 10,
        Error::H265(h265::Error::NalTooLargeForHvcc(..) | h265::Error::TooManyNals(..)) => 10,
        Error::Vp8(vp8::Error::FrameTooShort | vp8::Error::KeyframeHeaderTooShort) => 12,
        Error::Vp9(vp9::Error::Truncated) => 12,
        Error::Vp9(vp9::Error::InvalidFrameMarker) => 13,
        Error::Vp8(vp8::Error::StartCodeMismatch) => 14,
        Error::Vp9(vp9::Error::InvalidSyncCode) => 14,
        // Only the reader of AV1 has these.
        Error::Io(_) | Error::Av1(av1::Error::ObuHeaderParse(_)) => 15,
        Error::H264(
            h264::Error::AvccTooShort | h264::Error::AvccTruncated | h264::Error::AvccVersion(_),
        ) => 16,
        Error::H265(h265::Error::HvccTooShort | h265::Error::HvccTruncated) => 16,
        Error::Cmaf(it) => heads::number(it),
        Error::Mp4(_) => 21,
        other => panic!("{other:?} is new"),
    }
}

pub(crate) struct Units(VideoTransform);

impl Units {
    pub(crate) fn new(is_h265: bool, is_kept: bool) -> Units {
        Units(match (is_h265, is_kept) {
            (false, false) => VideoTransform::Avc1(h264::Avc1::new()),
            (true, false) => VideoTransform::Hvc1(h265::Hvc1::new()),
            (false, true) => VideoTransform::InBand(InBand::new(InBandCodec::H264)),
            (true, true) => VideoTransform::InBand(InBand::new(InBandCodec::H265)),
        })
    }

    pub(crate) fn take(&mut self, frame: &[u8], is_keyframe: bool) -> Result<Option<Vec<u8>>, u8> {
        let sample = self.0.transform(Bytes::copy_from_slice(frame), is_keyframe);
        sample.map(|it| it.map(|it| it.to_vec())).map_err(number)
    }

    pub(crate) fn record(&self) -> Option<Vec<u8>> {
        self.0.codec_private().map(|it| it.to_vec())
    }
}

/// `codec_dimensions` of a codec by its number.
pub(crate) fn declared(codec: u8, record: &[u8], frame: &[u8]) -> Result<Option<(u32, u32)>, u8> {
    let codec = heads::codec(codec, [0; 12], false);
    let record = Some(record).filter(|it| !it.is_empty());
    source::codec_dimensions(&codec, record, frame).map_err(number)
}

pub(crate) struct Muxer(super::Muxer);

impl Muxer {
    pub(crate) fn new(it: Rendition) -> Result<Muxer, u8> {
        let mut config = it.video();
        config.description = it.record.map(Bytes::from);
        // So that a frame is just its bytes.
        config.container = Container::Raw;
        super::Muxer::video(&config).map(Muxer).map_err(number)
    }

    pub(crate) fn take(&mut self, frame: &[u8]) -> Result<Option<Vec<u8>>, u8> {
        let payload = Bytes::copy_from_slice(frame);
        let wire = moq_net::frame::Frame::new(Timestamp::ZERO, payload);
        let mut all = self.0.decode(wire).map_err(number)?;
        assert!(all.len() < 2);
        Ok(all.pop().map(|it| match it {
            Decoded::Frame(it) => it.payload.to_vec(),
            Decoded::Marker { .. } => panic!("an empty frame"),
        }))
    }

    pub(crate) fn picture_size(&mut self, keyframe: &[u8]) -> Result<Option<(u32, u32)>, u8> {
        let frame = Frame {
            timestamp: Timestamp::ZERO,
            decode: None,
            payload: Bytes::copy_from_slice(keyframe),
            keyframe: true,
            duration: None,
        };
        self.0.picture_size(&frame).map_err(number)
    }

    pub(crate) fn init(&self) -> Result<Option<Vec<u8>>, u8> {
        let init = self.0.init().map_err(number)?;
        Ok(init.map(|it| it.to_vec()))
    }
}
