//! What the cases call, by the names that `rattle/moq_msf/src/api.rt` has for the port. `../patch.sh` makes this a module of
//! moq-mux. Each answer is moq's own, from `Catalog`'s serde and `from_msf`.

use std::str::FromStr;
use std::time::Duration;

use base64::Engine;
use hang::catalog::{AudioCodec, AudioConfig, VideoCodec, VideoConfig};
use moq_msf::{Catalog, Packaging, Role};
use serde_json::{Value, json};

use super::kind;
use crate::catalog::msf::{self, Error};
use crate::container::fmp4;

pub struct Track {
    pub name: String,
    pub namespace: Option<String>,
    pub packaging: String,
    pub role: Option<String>,
    pub codec: Option<String>,
    pub channels: Option<u8>,
    pub samplerate: Option<u32>,
    pub channel_config: Option<String>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub framerate: Option<u64>,
    pub group: Option<u64>,
}

pub struct Shown {
    pub section: &'static str,
    pub name: String,
    pub container: String,
    pub broadcast: Option<String>,
    pub framerate: Option<u64>,
    pub samplerate: Option<u32>,
    pub channels: Option<u32>,
}

fn role_of(text: &str) -> Role {
    Role::from_str(text).expect("any text is one")
}

fn packaging_of(text: &str) -> Packaging {
    Packaging::from_str(text).expect("any text is one")
}

/// An init segment with VP8 and Opus, or an OpusHead.
pub fn init(packaging: &Packaging, channels: u8) -> String {
    let bytes = if *packaging == Packaging::Cmaf {
        let mut video = VideoConfig::new(VideoCodec::VP8);
        (video.coded_width, video.coded_height) = (Some(640), Some(480));
        let audio = AudioConfig::new(AudioCodec::Opus, 48_000, channels.into());
        let traks = vec![
            fmp4::synthesize_video_trak(1, 1000, &video, None).expect("a video"),
            fmp4::synthesize_audio_trak(2, 48_000, &audio).expect("an audio"),
        ];
        fmp4::encode_init(None, traks, Vec::new()).expect("an init segment")
    } else {
        let mut head = crate::codec::opus::Config::new(48_000, channels.into());
        if channels > 2 {
            head.mapping = Some(crate::codec::opus::Mapping::vorbis(channels).expect("a mapping"));
        }
        head.encode().expect("an OpusHead")
    };
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

fn whole(track: &Track) -> moq_msf::Track {
    let packaging = packaging_of(&track.packaging);
    let mut it = moq_msf::Track::new(track.name.clone(), packaging.clone());
    it.namespace = track.namespace.clone();
    it.role = track.role.as_deref().map(role_of);
    it.codec = track.codec.clone();
    it.init_data = track.channels.map(|it| init(&packaging, it).into());
    it.samplerate = track.samplerate;
    it.channel_config = track.channel_config.clone();
    it.width = track.width;
    it.height = track.height;
    it.framerate = track.framerate.map(f64::from_bits);
    it.max_group_duration = track.group.map(Duration::from_millis);
    it
}

pub fn renditions_fit(tracks: &Vec<Track>) -> bool {
    let catalog = Catalog::new(tracks.iter().map(whole).collect());
    let written = catalog.to_json();
    if let Ok(json) = &written {
        Catalog::<()>::from_str(json).expect("what it writes, it reads");
    }
    written.is_ok()
}

fn reason(error: crate::Error) -> String {
    let crate::Error::Msf(error) = error else {
        panic!("{error} is new")
    };
    match error {
        Error::UnresolvableNamespace { .. } => "namespace",
        Error::MissingCmafInit(_) => "missing init",
        Error::MissingVideoCodec(_) | Error::MissingAudioCodec(_) | Error::MissingTextCodec(_) => {
            "missing codec"
        }
        Error::MissingAudioParams(_) | Error::UnsupportedDerivationCodec(_) => "missing audio",
        Error::ParseFrame => "invalid number",
        other => panic!("{other} is new"),
    }
    .to_string()
}

pub fn list(base: &str, tracks: &Vec<Track>) -> Result<(Vec<Shown>, Option<u64>), String> {
    // A base that isn't a path has no way to moq.
    let base = moq_net::Path::new(base).map_err(|_| "namespace".to_string())?;
    let catalog =
        msf::from_msf(&Catalog::new(tracks.iter().map(whole).collect()), &base).map_err(reason)?;
    let text = |it: Value| it.as_str().expect("a name").to_string();
    let mut all = Vec::new();
    for (name, it) in &catalog.video.renditions {
        all.push(Shown {
            section: "video",
            name: name.clone(),
            container: text(kind(&it.container)),
            broadcast: it.broadcast.as_ref().map(|it| it.to_string()),
            framerate: it.framerate.map(f64::to_bits),
            samplerate: None,
            channels: None,
        });
    }
    for (name, it) in &catalog.audio.renditions {
        all.push(Shown {
            section: "audio",
            name: name.clone(),
            container: text(kind(&it.container)),
            broadcast: it.broadcast.as_ref().map(|it| it.to_string()),
            framerate: None,
            samplerate: Some(it.sample_rate),
            channels: Some(it.channel_count),
        });
    }
    for (name, it) in &catalog.text.renditions {
        all.push(Shown {
            section: "text",
            name: name.clone(),
            container: text(kind(&it.container)),
            broadcast: it.broadcast.as_ref().map(|it| it.to_string()),
            framerate: None,
            samplerate: None,
            channels: None,
        });
    }
    Ok((all, catalog.sync.interval.map(|it| it.as_millis() as u64)))
}

pub fn read_inits(
    entries: &Vec<(String, String, String)>,
    tracks: &Vec<(Option<String>, Option<String>)>,
) -> Result<Vec<Option<String>>, String> {
    let entries: Vec<_> = entries
        .iter()
        .map(|(id, kind, data)| json!({"id": id, "type": kind, "data": data}))
        .collect();
    let tracks: Vec<_> = tracks
        .iter()
        .map(|(data, reference)| json!({"name": "", "packaging": "loc", "initData": data, "initRef": reference}))
        .collect();
    let text =
        json!({"version": "draft-01", "tracks": tracks, "initDataList": entries}).to_string();
    let read = Catalog::<()>::from_str(&text).map_err(|_| "invalid".to_string())?;
    Ok(read
        .tracks
        .iter()
        .map(|it| it.init_data.as_ref().map(|it| it.to_string()))
        .collect())
}

pub fn write_inits(all: &Vec<Option<String>>) -> String {
    let tracks = all.iter().map(|it| {
        let mut track = moq_msf::Track::new("", Packaging::Loc);
        track.init_data = it.as_deref().map(Into::into);
        track
    });
    let written = Catalog::new(tracks.collect())
        .to_json()
        .expect("a short one");
    let written: Value = serde_json::from_str(&written).expect("JSON");
    let mut out = String::new();
    for it in written["initDataList"].as_array().into_iter().flatten() {
        for member in ["id", "type", "data"] {
            out.push_str(it[member].as_str().expect("a text"));
            out.push('\t');
        }
        out.push('\n');
    }
    for it in written["tracks"].as_array().expect("tracks") {
        out.push_str(it["initData"].as_str().unwrap_or("-"));
        out.push('\t');
        out.push_str(it["initRef"].as_str().unwrap_or("-"));
        out.push('\n');
    }
    out
}

pub fn packaging(text: &str) -> String {
    packaging_of(text).to_string()
}

pub fn role(text: &str) -> String {
    role_of(text).to_string()
}

pub fn is_reserved(name: &str) -> bool {
    moq_msf::reserved_root(name)
}

pub fn place(namespace: &str, base: &str) -> Result<Option<String>, String> {
    let base = moq_net::Path::new(base).map_err(|_| "namespace".to_string())?;
    let mut track = moq_msf::Track::new("", Packaging::EventTimeline);
    track.role = Some(Role::Caption);
    track.namespace = Some(namespace.to_string());
    let catalog = msf::from_msf(&Catalog::new(vec![track]), &base).map_err(reason)?;
    Ok(catalog.text.renditions[""]
        .broadcast
        .as_ref()
        .map(|it| it.to_string()))
}

/// Without the text of a float, which `serde_json` may read as its neighbor.
fn number(is_whole: bool, digits: u64) -> Value {
    if is_whole {
        json!(digits)
    } else {
        json!(f64::from_bits(digits))
    }
}

fn read(value: Value) -> Option<Catalog> {
    serde_json::from_value(value).ok()
}

pub fn reads_version(is_whole: bool, digits: u64) -> bool {
    read(json!({"version": number(is_whole, digits), "tracks": []})).is_some()
}

pub fn read_group(is_whole: bool, digits: u64) -> Option<u128> {
    let track = json!({"name": "", "packaging": "", "maxGroupDuration": number(is_whole, digits)});
    let read = read(json!({"version": 1, "tracks": [track]}))?;
    Some(
        read.tracks[0]
            .max_group_duration
            .expect("it has one")
            .as_nanos(),
    )
}

pub fn write_group(nanos: u128) -> Option<u128> {
    let mut track = moq_msf::Track::new("", Packaging::Loc);
    let seconds = u64::try_from(nanos / 1_000_000_000).expect("a duration");
    track.max_group_duration = Some(Duration::new(seconds, (nanos % 1_000_000_000) as u32));
    let written = Catalog::new(vec![track]).to_json().ok()?;
    let written: Value = serde_json::from_str(&written).expect("JSON");
    Some(
        written["tracks"][0]["maxGroupDuration"]
            .as_u64()
            .expect("a whole number")
            .into(),
    )
}
