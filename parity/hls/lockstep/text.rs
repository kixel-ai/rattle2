//! Has the port write each multivariant playlist, each manifest and what a server adds to a playlist too. A module of moq-hls's
//! `export`.

use std::time::Duration;

use kio::clock::Wall;
use port::Token;

use super::log::{count, note, same, same_text};
use super::master::{self, LiveAudio, VideoVariant};
use super::mpd::{self, Manifest, Representation};
use super::{Kind, Rendition};

pub(super) fn port_kind(kind: Kind) -> port::Kind {
    match kind {
        Kind::Video => port::Kind::Video,
        Kind::Audio => port::Kind::Audio,
    }
}

pub(super) fn token(text: &str) -> Token {
    port::token(text.as_bytes()).expect("moq-hls makes tags of letters, digits, - and _")
}

pub(crate) fn render_live(video: &[VideoVariant], audio: &[LiveAudio]) -> String {
    let real = master::render_live_alone(video, audio);
    let of_video = |it: &VideoVariant| port::Video {
        uri: it.uri.clone().into(),
        bandwidth: it.bandwidth,
        width: it.width,
        height: it.height,
        codec: it.codec.clone().into(),
    };
    let of_audio = |it: &LiveAudio| port::Audio {
        name: it.variant.name.clone().into(),
        uri: it.variant.uri.clone().into(),
        bandwidth: it.variant.bandwidth,
        codec: it.variant.codec.clone().into(),
        lang: it.lang.clone().map(Into::into),
    };
    let port = port::multivariant(
        video.iter().map(of_video).collect(),
        audio.iter().map(of_audio).collect(),
    );
    same_text("master", &real, &port);
    note("master", 1, "the same");
    real
}

pub(crate) fn rendition_uri(identity: &str, kind: Kind, name: &str, query: Option<&str>) -> String {
    let real = master::rendition_uri_alone(identity, kind, name, query);
    let port = port::rendition_uri(
        identity.as_bytes(),
        port_kind(kind),
        name.as_bytes(),
        query.map(str::as_bytes),
    );
    same_text("uri", &real, &port);
    note("uri", 1, "the same");
    real
}

pub(crate) fn include_uri(
    parent: &str,
    id: &str,
    identity: &str,
    rendition: &Rendition,
    query: Option<&str>,
) -> String {
    let real = master::include_uri_alone(parent, id, identity, rendition, query);
    let port = port::include_uri(
        parent.as_bytes(),
        id.as_bytes(),
        identity.as_bytes(),
        port_kind(rendition.kind),
        rendition.name.as_bytes(),
        query.map(str::as_bytes),
    );
    same_text("uri of an include", &real, &port);
    count("uri of an include", "the same");
    real
}

/// What the multivariant playlist calls an audio rendition.
pub(super) fn same_audio_name(label: Option<&str>, include: Option<&str>, name: &str, real: &str) {
    let port = port::audio_name(
        label.map(str::as_bytes),
        include.map(str::as_bytes),
        name.as_bytes(),
    );
    same_text("an audio name", real, &port);
    let what = match (label, include) {
        (Some(_), _) => "its label",
        (None, Some(_)) => "of an include",
        (None, None) => "its own",
    };
    count("an audio name", what);
}

/// How long a playlist with parts holds back, of the part targets of all renditions that a player may switch to.
pub(crate) fn same_hold_back(targets: impl Iterator<Item = Duration>, real: Option<Duration>) {
    let targets: Vec<_> = targets.map(|it| it.as_nanos()).collect();
    let real = real.map_or(0, |it| it.as_nanos());
    same("a hold-back", &real, &port::hold_back(&targets));
    count("a hold-back", "the same");
}

/// The line that a playlist has of another rendition.
pub(crate) fn same_report(is_included: bool, uri: &str, last: (u64, usize), real: &str) {
    // moq-hls has the way up from the playlist with it.
    let up = "../".repeat(if is_included { 6 } else { 3 });
    let uri = uri
        .strip_prefix(&up)
        .expect("it is under the multivariant playlist");
    let mut port = Vec::new();
    port::report(
        is_included,
        uri.as_bytes(),
        last.0,
        last.1 as u64,
        &mut port,
    );
    same_text("a report", real, &port);
    let end = if is_included {
        "in an included playlist"
    } else {
        "the same"
    };
    count("a report", end);
}

/// Whether the tag of a segment's URL has our rules.
pub(crate) fn same_rules(tag: &str, real: bool) {
    same("our rules", &real, &port::has_our_rules(tag.as_bytes()));
    count("our rules", if real { "yes" } else { "no" });
}

pub(super) fn nanos(at: Wall) -> u64 {
    let since = at
        .checked_duration_since(Wall::UNIX_EPOCH)
        .expect("after 1970");
    u64::try_from(since.as_nanos()).expect("a wall clock has 64 bits")
}

pub(super) fn port_representation(it: &Representation) -> port::Representation {
    port::Representation {
        name: it.name.clone().into(),
        bandwidth: it.bandwidth,
        codec: it.codec.clone().into(),
        width: it.width,
        height: it.height,
        framerate: it.framerate.map(f64::to_bits),
        sample_rate: it.sample_rate,
        channel_count: it.channel_count,
        segments: it
            .segments
            .iter()
            .map(|&(start, duration)| port::Span { start, duration })
            .collect(),
        init: token(&it.init),
        tag: token(&it.tag),
        generation: it.generation.as_deref().map(token),
    }
}

pub(crate) fn render_manifest(manifest: &Manifest, query: Option<&str>) -> String {
    let real = mpd::render_manifest_alone(manifest, query);
    let mut all = manifest.video.iter().chain(&manifest.audio);
    if all.any(|it| it.timescale != 1000) {
        note("mpd", 0, "a timescale that only a test has");
        return real;
    }
    let port = port::Manifest {
        identity: manifest.identity.as_bytes().to_vec(),
        availability_start: manifest.availability_start.map(nanos),
        publish: nanos(manifest.publish),
        window: manifest.window.as_nanos(),
        is_finished: manifest.finished,
        video: manifest.video.iter().map(port_representation).collect(),
        audio: manifest.audio.iter().map(port_representation).collect(),
    };
    same_text(
        "mpd",
        &real,
        &port::manifest(port, query.map(str::as_bytes)),
    );
    note("mpd", 1, "the same");
    real
}
