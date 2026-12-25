//! Random broadcasts that others include: publishers come, leave and take over, and their catalogs change, while requests ask for the
//! multivariant playlist and for renditions of includes. They have no media, but for one track of the first broadcast.

use std::collections::BTreeMap;
use std::task::Poll;
use std::time::Duration;

use hang::catalog::{AudioCodec, AudioConfig, Include, VideoCodec, VideoConfig};
use moq_mux::catalog::hang::Catalog;
use moq_net::frame::Frame;
use moq_net::path::Relative;
use moq_net::{Identity, StreamError, Timestamp, origin, track};
use rand::rngs::StdRng;
use rand::seq::IndexedRandom;
use rand::{RngExt, SeedableRng};

use super::super::super::{Broadcaster, Config, Include as At, Kind, driver, token};
use super::super::Sources;

/// What includes are called, some of which no URL can have.
const NAMES: [&str; 6] = ["a", "b/c", "d e", ".", "..", ""];
/// What they refer to. Nothing serves `gone`, `live` includes itself, and the last names no broadcast.
const REFERENCES: [&str; 7] = [
    "./one",
    "./two",
    "./slow",
    "./gone",
    "./live",
    "./far",
    "../../over",
];
/// What a broadcast may be served at.
const PATHS: [&str; 4] = ["room/one", "room/two", "room/far", "room/source"];
/// What gets no answer at first when something asks for it, even if a broadcast is served there too.
const CLAIMS: [&str; 3] = ["room/slow", "room/one", "room/source"];
/// A catalog that has one name for both kinds is refused.
const RENDITIONS: [(Kind, &str); 4] = [
    (Kind::Video, "v"),
    (Kind::Video, "w"),
    (Kind::Audio, "s"),
    (Kind::Audio, "t"),
];

struct Publisher {
    /// Its route ends with it.
    _route: origin::Route,
    catalog: Option<moq_json::snapshot::Producer<Catalog>>,
    value: Catalog,
    catalogs: u64,
    media: track::Producer,
}

impl Publisher {
    fn new(origin: &origin::Producer, path: &str, identity: Identity) -> Self {
        let options = origin::RouteOptions::hidden()
            .with_identity(identity, 0)
            .with_cost(1_u64);
        let route = origin.route(path, options).expect("a path");
        let broadcast = route.broadcast();
        let info = hang::Catalog::default_track_info();
        let catalog = broadcast.create_track(hang::Catalog::DEFAULT_NAME, info);
        let catalog = catalog.expect("no catalog yet");
        let deltas = moq_json::snapshot::Config::default().with_deltas(false);
        let media = broadcast.create_track("v", hang::container::track_info(1));
        route.announce().expect("a route");
        Self {
            catalog: Some(moq_json::snapshot::Producer::new(catalog, deltas)),
            value: Catalog::default(),
            catalogs: 0,
            media: media.expect("no media yet"),
            _route: route,
        }
    }

    fn list(&mut self) {
        self.catalogs += 1;
        let at = Timestamp::from_millis(self.catalogs).expect("a short test");
        if let Some(catalog) = &mut self.catalog {
            catalog.update(&self.value, at).expect("a catalog");
        }
    }

    /// Puts a rendition in the catalog, changes one or takes it out.
    fn change(&mut self, random: &mut StdRng) {
        let (kind, name) = *RENDITIONS.choose(random).expect("some");
        let name = name.to_string();
        let is_there = random.random_bool(0.7);
        let is_enabled = random.random_bool(0.8);
        let reference = match random.random_range(0..8) {
            0 => Some("./source"),
            1 => Some("./gone"),
            2 => Some("./slow"),
            3 => Some("./far"),
            _ => None,
        };
        let reference = reference.map(|it| Relative::new(it).expect("a reference"));
        if kind == Kind::Video {
            let mut video = VideoConfig::new(VideoCodec::VP8);
            (video.coded_width, video.coded_height) = (Some(320), Some(240));
            video.enabled = is_enabled;
            video.broadcast = reference;
            video.track = Some("v".into());
            self.value.video.renditions.remove(&name);
            if is_there {
                self.value.video.renditions.insert(name, video);
            }
        } else {
            let mut audio = AudioConfig::new(AudioCodec::Opus, 48_000, 2);
            audio.enabled = is_enabled;
            audio.broadcast = reference;
            self.value.audio.renditions.remove(&name);
            if is_there {
                self.value.audio.renditions.insert(name, audio);
            }
        }
    }
}

fn identity(random: &mut StdRng) -> Identity {
    match random.random_bool(0.2) {
        true => moq_net::fuzz::minted_identity(),
        false => Identity::random(),
    }
}

fn publisher<'a>(
    origin: &origin::Producer,
    path: &'a str,
    tokens: &mut Vec<(&'a str, String)>,
    random: &mut StdRng,
) -> Publisher {
    let identity = identity(random);
    tokens.push((path, token(&identity).to_string()));
    let mut publisher = Publisher::new(origin, path, identity);
    if random.random_bool(0.7) {
        (0..random.random_range(0..4)).for_each(|_| publisher.change(random));
        publisher.list();
    }
    publisher
}

/// It comes before a broadcast at the same path, or after it.
fn claim(origin: &origin::Producer, path: &str, random: &mut StdRng) -> origin::Claim {
    let cost = [0_u64, 2][random.random_range(0..2)];
    let options = origin::RouteOptions::default().with_cost(cost);
    origin.claim(path, options).expect("a path")
}

fn include(value: &mut Catalog, random: &mut StdRng) {
    let name = NAMES[..].choose_weighted(random, |it| {
        if it.contains('.') || it.is_empty() {
            1
        } else {
            4
        }
    });
    let name = name.expect("some").to_string();
    value.include.remove(&name);
    if random.random_bool(0.8) {
        let reference = REFERENCES.choose(random).expect("some");
        let reference = Relative::new(*reference).expect("a reference");
        value.include.insert(name, Include::new(reference));
    }
}

/// Three segments.
fn frames(track: &track::Producer) {
    for segment in 0..3 {
        let timestamp = Timestamp::from_secs(segment * 2).expect("a short test");
        let mut out = bytes::BytesMut::new();
        let payload = [0x10, 0, 0, 0x9d, 0x01, 0x2a, 0x40, 0x01, 0xf0, 0];
        let payload = bytes::Bytes::copy_from_slice(&payload);
        let frame = hang::container::Frame { timestamp, payload };
        frame.encode(&mut out).expect("a frame");
        let group = track.append_group(Frame::new(timestamp, out.freeze()));
        group.expect("a group").finish().expect("an open group");
    }
}

async fn includes(seed: u64) {
    let random = &mut StdRng::seed_from_u64(seed);
    let origin = moq_tokio::origin::spawn();
    // The publishers so far by the path that they were at, each with what URLs name it by.
    let mut tokens: Vec<(&str, String)> = Vec::new();
    let mut root = {
        let identity = Identity::random();
        tokens.push(("room/live", token(&identity).to_string()));
        Publisher::new(&origin, "room/live", identity)
    };
    let mut others: BTreeMap<&str, Publisher> = BTreeMap::new();
    let mut claims: BTreeMap<&str, origin::Claim> = BTreeMap::new();
    if random.random_bool(0.7) {
        claims.insert(CLAIMS[0], claim(&origin, CLAIMS[0], random));
    }
    let mut served = Vec::new();

    let references = match random.random_bool(0.3) {
        true => {
            let prefixes = ["room/live", "room/one", "room/slow", "room/gone"];
            let prefixes = prefixes.iter().map(|it| it.parse().expect("a prefix"));
            let prefixes: Vec<moq_net::Prefix> = prefixes.collect();
            let prefixes: moq_net::Prefixes = prefixes.into_iter().collect();
            origin.consume().scope("", &prefixes).expect("a scope")
        }
        false => origin.consume(),
    };
    let source = crate::resolved(&origin, "room/live").await;
    let (spawner, driver) = driver::Spawner::new();
    tokio::spawn(driver.run());
    let sources = Sources {
        origin: references,
        named: random.random_bool(0.3),
    };
    let broadcaster = Broadcaster::start(source, Config::default(), Some(sources), None, &spawner);
    if random.random_bool(0.5) {
        root.value.sync.interval = Some(Duration::from_secs(2));
    }
    if random.random_bool(0.4) {
        frames(&root.media);
    }

    if random.random_bool(0.8) {
        (0..random.random_range(1..5)).for_each(|_| include(&mut root.value, random));
        root.list();
    }
    for path in PATHS {
        if random.random_bool(0.4) {
            others.insert(path, publisher(&origin, path, &mut tokens, random));
        }
    }

    for _ in 0..random.random_range(10..40) {
        match random.random_range(0..36) {
            0..8 => {
                include(&mut root.value, random);
                root.list();
            }
            8..10 => {
                root.value.sync.interval = Some(Duration::from_secs(2));
                root.list();
            }
            10..12 => {
                root.change(random);
                root.list();
            }
            12..17 => {
                let path = *PATHS.choose(random).expect("some");
                // The one before leaves after this one came, if there was any.
                others.insert(path, publisher(&origin, path, &mut tokens, random));
            }
            17..19 => {
                let path = PATHS.choose(random).expect("some");
                others.remove(path);
            }
            19..27 => {
                let all: Vec<_> = others.keys().copied().collect();
                if let Some(path) = all.choose(random) {
                    let publisher = others.get_mut(path).expect("it is there");
                    publisher.change(random);
                    publisher.list();
                }
            }
            27 => {
                if let Some(mut it) = others.values_mut().next().and_then(|it| it.catalog.take()) {
                    // Else the catalog fails.
                    if random.random_bool(0.5) {
                        let _ = it.finish();
                    }
                }
            }
            28..31 => {
                let path = CLAIMS.choose(random).expect("some");
                if claims.remove(path).is_none() {
                    claims.insert(path, claim(&origin, path, random));
                }
            }
            31..35 => {
                let all: Vec<_> = claims.values().collect();
                let claim = all.choose(random);
                let request = claim.map(|it| it.poll_requested(&kio::Waiter::noop()));
                if let Some(Poll::Ready(Some(request))) = request {
                    match random.random_range(0..4) {
                        0 => request.reject(moq_net::Error::Stream(StreamError::Unauthorized)),
                        1 | 2 => request.reject(moq_net::Error::Stream(StreamError::Unroutable)),
                        _ => {
                            let broadcast = moq_net::broadcast::Info::new().produce();
                            request.serve(broadcast.clone());
                            served.push(broadcast);
                        }
                    }
                }
            }
            _ if random.random_bool(0.2) => {
                if let Some(mut it) = root.catalog.take()
                    && random.random_bool(0.5)
                {
                    let _ = it.finish();
                }
            }
            _ => {}
        }
        // All that this wakes, or only some of it.
        let time = [0, 0, 1, 5, 2000][random.random_range(0..5)];
        kio::clock::sleep(Duration::from_millis(time)).await;

        let noop = &kio::Waiter::noop();
        let _ = broadcaster.poll_advertised(noop);
        for _ in 0..random.random_range(0..4) {
            let all: Vec<_> = root.value.include.iter().collect();
            let at = match all.choose(random) {
                // The publisher that it has or had, if it had any.
                Some((id, include)) if random.random_bool(0.8) => {
                    let path = include.broadcast.as_str().trim_start_matches("./");
                    let mut its = tokens.iter().rev();
                    let nth = random.random_range(0..4) / 3;
                    let its = its.by_ref().filter(|it| it.0.ends_with(path)).nth(nth);
                    let token = its.map(|it| it.1.clone()).unwrap_or_default();
                    (id.to_string(), token)
                }
                _ => {
                    let token = tokens.choose(random).map(|it| it.1.clone());
                    let id = NAMES.choose(random).expect("some");
                    (id.to_string(), token.unwrap_or_default())
                }
            };
            let at = At {
                id: at.0,
                token: at.1,
            };
            let (kind, name) = RENDITIONS.choose(random).expect("some");
            let _ = broadcaster.poll_include(noop, &at, *kind, name);
        }
        let _ = broadcaster.master_playlist(None);
    }
}

#[test]
fn random_includes() {
    let number = |name: &str| {
        std::env::var(name)
            .ok()
            .map(|it| it.parse::<u64>().expect("a number"))
    };
    let first = number("SEED").unwrap_or(0);
    for seed in first..first + number("STREAMS").unwrap_or(100) {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .start_paused(true)
            .build();
        println!("SEED={seed}");
        runtime.expect("a runtime").block_on(includes(seed));
    }
}
