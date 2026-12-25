//! Below `container/fmp4/muxer.rs`, so that it can make a `Muxer` with any scale and cadence.

use std::time::Duration;

use hang::catalog::{AudioCodec, AudioConfig, Container, H264, VideoCodec, VideoConfig};
use moq_net::Timescale;

use super::{HangWire, Kind, Muxer};

/// A catalog entry whose declared depth and possible reordering are these.
pub(crate) fn video(kind: crate::writer::Kind) -> VideoConfig {
    let codec = if kind.depth.is_some() || kind.may_reorder {
        VideoCodec::H264(H264 {
            profile: 0x64,
            constraints: 0,
            level: 0x28,
            in_band: true,
        })
    } else {
        // Its level allows none.
        VideoCodec::VP8
    };
    let mut config = VideoConfig::new(codec);
    config.coded_width = Some(640);
    config.coded_height = Some(360);
    config.reorder = kind.depth;
    config
}

pub(crate) fn audio(kind: crate::writer::Kind) -> AudioConfig {
    let codec = if kind.is_opus {
        AudioCodec::Opus
    } else {
        AudioCodec::Unknown("pcm".into())
    };
    AudioConfig::new(codec, 48_000, 2)
}

pub(crate) fn muxer(kind: crate::writer::Kind) -> Result<Muxer, u8> {
    let (container, own) = if kind.is_video {
        let config = video(kind);
        (HangWire::try_from(&config), Kind::Video(config))
    } else {
        let config = audio(kind);
        (HangWire::try_from(&config), Kind::Audio(config))
    };
    Ok(Muxer {
        kind: own,
        latest: None,
        container: container.expect("a container"),
        transform: None,
        description: None,
        timescale: Timescale::new(kind.scale).map_err(|_| 9)?,
        default_frame: Duration::from_nanos(kind.cadence),
        opus: !kind.is_video && kind.is_opus,
    })
}

/// Makes one as always, but for this scale, and doesn't open the init segment of its container to read samples.
pub(crate) fn of_video(config: &VideoConfig, timescale: Timescale) -> crate::Result<Muxer> {
    let mut plain = config.clone();
    (plain.container, plain.framerate) = (Container::Legacy, None);
    let mut muxer = Muxer::video(&plain)?;
    if let Kind::Video(own) = &mut muxer.kind {
        (own.container, own.framerate) = (config.container.clone(), config.framerate);
    }
    muxer.timescale = timescale;
    Ok(muxer)
}

pub(crate) fn of_audio(config: &AudioConfig, timescale: Timescale) -> crate::Result<Muxer> {
    let mut plain = config.clone();
    (plain.container, plain.sample_rate) = (Container::Legacy, 48_000);
    let mut muxer = Muxer::audio(&plain)?;
    muxer.kind = Kind::Audio(config.clone());
    muxer.timescale = timescale;
    Ok(muxer)
}
