//! What `cases.rt` calls to turn frames into Annex B.

use super::*;

fn put(out: &mut Vec<u8>, units: &[Vec<u8>]) {
    for unit in units {
        out.extend_from_slice(&(unit.len() as u16).to_be_bytes());
        out.extend_from_slice(unit);
    }
}

/// Writes the configuration record that lists these.
pub(crate) fn convert(
    is_h265: bool,
    in_band: bool,
    size: usize,
    vps: Vec<Vec<u8>>,
    sps: Vec<Vec<u8>>,
    pps: Vec<Vec<u8>>,
) -> Option<(usize, Vec<u8>)> {
    let size = size as u8 - 1;
    let mut record;
    let codec: hang::catalog::VideoCodec;
    if is_h265 {
        record = vec![1; 21];
        record.push(0xfc | size);
        record.push(3);
        for (kind, units) in [(32, &vps), (33, &sps), (34, &pps)] {
            record.push(kind);
            record.extend_from_slice(&(units.len() as u16).to_be_bytes());
            put(&mut record, units);
        }
        codec = hang::catalog::H265 {
            in_band,
            profile_space: 0,
            profile_idc: 1,
            profile_compatibility_flags: [0; 4],
            tier: hang::catalog::Tier::Main,
            level_idc: 0x5d,
            constraint_flags: [0; 6],
        }
        .into();
    } else {
        record = vec![1, 0x42, 0, 0x1f, 0xfc | size, 0xe0 | sps.len() as u8];
        put(&mut record, &sps);
        record.push(pps.len() as u8);
        put(&mut record, &pps);
        codec = hang::catalog::H264 {
            in_band,
            profile: 0x42,
            constraints: 0,
            level: 0x1f,
        }
        .into();
    }
    let mut config = VideoConfig::new(codec);
    config.description = Some(record.into());
    let found = if is_h265 {
        h265_convert(&config, in_band)
    } else {
        h264_convert(&config, in_band)
    };
    match found {
        Ok(TrackConvert::LengthPrefixed {
            length_size,
            keyframe_prefix,
        }) => Some((length_size, keyframe_prefix.to_vec())),
        Ok(TrackConvert::Passthrough) => panic!("a track with a record"),
        Err(err)
            if err.to_string().contains("parameter")
                || format!("{err:?}").contains("MissingParamSets") =>
        {
            None
        }
        Err(err) => panic!("our record is bad: {err}"),
    }
}
