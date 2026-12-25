//! Random tracks in both directions: with and without times, compressed or not, with payloads or with headers alone.

use super::common::*;
use super::driver::{Driver, Outcome};
use super::named;
use super::port::{Endpoint, Group, Reader, Step, Stream, Track};
use moq_net::frame::Frame;
use moq_net::track::{Compression, Range, Refresh, Subscription};
use moq_net::{Timescale, Timestamp, frame, group, track};
use moq_session::{Head, Headers, HeadersReader, Inflated, Inflater, Info, Start};
use rand::{Rng, RngExt, SeedableRng};
use rand_pcg::Pcg64Mcg;
use std::time::Duration;

/// Time only passes here once both ends wait for it, and neither should.
fn at_once(test: impl Future<Output = ()>) {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .start_paused(true)
        .build()
        .unwrap()
        .block_on(async {
            let start = tokio::time::Instant::now();
            test.await;
            assert_eq!(start.elapsed(), Duration::ZERO, "somebody waited");
        });
}

/// What one track has. A frame's time is its group's key if the track has none.
#[derive(Debug)]
struct Script {
    timescale: Option<u64>,
    is_compressed: bool,
    is_meta: bool,
    is_client: bool,
    room: usize,
    slab: u32,
    groups: Vec<Wanted>,
    /// Writes and reads are in pieces of at most this.
    piece: usize,
    /// Which groups the reader has to have before the next one is written.
    waits: Vec<bool>,
    /// Which groups end only after the next one's frames.
    lasts: Vec<bool>,
}

#[derive(Clone, PartialEq, Eq)]
struct Wanted {
    key: u64,
    frames: Vec<(u64, Vec<u8>)>,
    /// Where it ends, if its publisher says so.
    end: Option<u64>,
}

impl std::fmt::Debug for Wanted {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let frames: Vec<_> = self.frames.iter().map(|it| (it.0, it.1.len())).collect();
        write!(f, "{} {frames:?} {:?}", self.key, self.end)
    }
}

impl Script {
    fn random(seed: u64) -> Script {
        let mut random = Pcg64Mcg::seed_from_u64(seed);
        let is_timed = random.random_bool(0.6);
        let timescale = is_timed.then(|| *pick(&mut random, &[1, 1000, 90_000, 1_000_000_000]));
        let mut key = if is_timed {
            let most = *pick(&mut random, &[1, 100, 1 << 40]);
            random.random_range(0..most)
        } else {
            0
        };
        let room = *pick(&mut random, &[1 << 20, 100, 7]);
        // Each wakes both ends, so a small room takes long for large frames.
        let sizes: &[usize] = match room {
            7 => &[1, 40],
            100 => &[1, 40, 3000],
            _ => &[1, 40, 3000, 30_000],
        };
        let mut groups = Vec::new();
        for _ in 0..random.random_range(1..8) {
            let next = match is_timed {
                true => {
                    let most = *pick(&mut random, &[1, 50, 70_000]);
                    key + random.random_range(1..=most)
                }
                false => key + 1,
            };
            groups.push(Wanted::random(&mut random, key, next, is_timed, sizes));
            key = if is_timed && random.random_bool(0.2) {
                next + 5
            } else {
                next
            };
        }
        Script {
            timescale,
            is_compressed: random.random(),
            is_meta: random.random_bool(0.3),
            is_client: random.random(),
            room,
            slab: *pick(&mut random, &[4096, 64]),
            waits: groups.iter().map(|_| random.random()).collect(),
            lasts: groups.iter().map(|_| random.random_bool(0.3)).collect(),
            groups,
            piece: *pick(&mut random, &[1, 13, 1 << 20]),
        }
    }

    fn time(&self, value: u64) -> Timestamp {
        match self.timescale {
            Some(scale) => Timestamp::new(value, Timescale::new(scale).unwrap()).unwrap(),
            None => Timestamp::unscaled(value),
        }
    }

    fn endpoint(&self) -> Endpoint {
        Endpoint::new(1 << 22, self.slab, (1 << 22) / self.slab)
    }

    /// What a reader has to get of a group: of headers, only the sizes.
    fn check(&self, got: &Wanted, sizes: &[(u64, u64)]) {
        let wanted = self.groups.iter().find(|it| it.key == got.key).unwrap();
        if self.is_meta {
            let of = |it: &(u64, Vec<u8>)| (it.0, it.1.len() as u64);
            assert_eq!(sizes, wanted.frames.iter().map(of).collect::<Vec<_>>());
            assert_eq!(got.end, wanted.end);
        } else {
            assert!(got == wanted, "{got:?} isn't {wanted:?}");
        }
    }
}

fn pick<'a, T>(random: &mut impl Rng, of: &'a [T]) -> &'a T {
    &of[random.random_range(0..of.len())]
}

impl Wanted {
    fn random(
        random: &mut impl Rng,
        key: u64,
        next: u64,
        is_timed: bool,
        sizes: &[usize],
    ) -> Wanted {
        let mut time = key;
        let mut frames = Vec::new();
        for at in 0..random.random_range(1..6) {
            if is_timed && at > 0 {
                time = random.random_range(time..next);
            }
            let most = *pick(random, sizes);
            let len = random.random_range(0..most);
            let mut bytes = vec![0; len];
            match random.random_range(0..3) {
                0 => random.fill_bytes(&mut bytes),
                1 => bytes.fill(7),
                _ => (0..)
                    .zip(&mut bytes)
                    .for_each(|(at, it)| *it = b"moq-lite "[at % 9]),
            }
            frames.push((time, bytes));
        }
        let end = match is_timed {
            true => random.random_range(time.max(key)..=next),
            false => key + 1,
        };
        Wanted {
            key,
            frames,
            end: random.random_bool(0.6).then_some(end),
        }
    }
}

/// A reader of our engine that takes all there is.
enum Ours {
    Payloads(Track, Reader, Option<Inflater>),
    Headers(Headers, HeadersReader),
}

struct Reading {
    ours: Ours,
    now: Wanted,
    frame: Vec<u8>,
    sizes: Vec<(u64, u64)>,
    count: usize,
    is_over: bool,
}

impl Reading {
    fn new(driver: &mut Driver, script: &Script) -> (Reading, Stream) {
        let end = &mut driver.endpoint;
        let (ours, stream) = if script.is_meta {
            let track = end.open_headers().unwrap();
            let reader = end.open_headers_reader(track, Some(0)).unwrap();
            let stream = end.subscribe_headers("a/b", None, "video", Start::Oldest, None, 0, track);
            (Ours::Headers(track, reader), stream)
        } else {
            let track = end.open_track().unwrap();
            let reader = end.open_reader(track, Some(0)).unwrap();
            let inflater = script.is_compressed.then(|| Inflater::new(1 << 20));
            let stream = end.subscribe("a/b", None, "video", Start::Oldest, None, 0, track);
            (Ours::Payloads(track, reader, inflater), stream)
        };
        let now = Wanted {
            key: 0,
            frames: Vec::new(),
            end: None,
        };
        let it = Reading {
            ours,
            now,
            frame: Vec::new(),
            sizes: Vec::new(),
            count: 0,
            is_over: false,
        };
        (it, stream.unwrap())
    }

    fn group(&mut self, key: u64) {
        assert!(self.frame.is_empty());
        self.now.key = key;
        self.now.frames.clear();
        self.sizes.clear();
    }

    fn ended(&mut self, script: &Script, key: u64, is_whole: bool, end: Option<u64>) {
        // The end of a group without times is no news.
        let end = match script.timescale {
            Some(_) => end,
            None => is_whole.then_some(key + 1),
        };
        assert_eq!((key, is_whole), (self.now.key, end.is_some()));
        self.now.end = end;
        script.check(&self.now, &self.sizes);
        self.count += 1;
    }

    fn read(&mut self, end: &mut Endpoint, script: &Script) {
        loop {
            let key = self.now.key;
            match &mut self.ours {
                Ours::Headers(track, reader) => {
                    let track = *track;
                    match end.poll_headers(reader, 0) {
                        Head::Wait => return,
                        Head::Group(key) => self.group(key),
                        Head::Frame { time, size } => {
                            assert_eq!(time.is_some(), script.timescale.is_some());
                            self.sizes.push((time.unwrap_or(key), size));
                        }
                        Head::Finished(key) => {
                            self.ended(script, key, true, end.headers_end_at(track, key));
                        }
                        Head::Cut(key) => self.ended(script, key, false, None),
                        Head::Lost => {}
                        Head::End => {
                            self.is_over = true;
                            return;
                        }
                    }
                }
                Ours::Payloads(track, reader, inflater) => {
                    let (track, reader) = (*track, *reader);
                    match end.poll(reader, 0) {
                        Step::Wait => return,
                        Step::Group(key) => self.group(key),
                        Step::Chunk { left, .. } => {
                            let time = end.time(reader);
                            assert_eq!(time.is_some(), script.timescale.is_some());
                            let time = time.unwrap_or(key);
                            if let Some(inflater) = inflater {
                                match end.inflate(reader, left, inflater) {
                                    Inflated::More => assert!(left > 0),
                                    Inflated::Frame(size) => {
                                        let mut frame = Vec::new();
                                        while let Some(part) = inflater.next_part() {
                                            frame.extend(part);
                                        }
                                        assert_eq!((left, frame.len() as u64), (0, size));
                                        self.now.frames.push((time, frame));
                                    }
                                    Inflated::Refused(code) => panic!("refused with {code}"),
                                    Inflated::Lost => panic!("lost"),
                                }
                            } else {
                                self.frame.extend_from_slice(end.chunk(reader).unwrap());
                                if left == 0 {
                                    self.now
                                        .frames
                                        .push((time, std::mem::take(&mut self.frame)));
                                }
                            }
                        }
                        Step::Finished(key) => {
                            self.ended(script, key, true, end.ends_at(track, key));
                        }
                        Step::Cut(key) => self.ended(script, key, false, None),
                        Step::Lost => {}
                        Step::End => {
                            self.is_over = true;
                            return;
                        }
                    }
                }
            }
        }
    }
}

/// Writes all frames of the next group, but not its end.
fn write_theirs(track: &track::Producer, script: &Script, wanted: &Wanted) -> group::Producer {
    let mut frames = wanted.frames.iter();
    let (time, first) = frames.next().unwrap();
    let mut group = track
        .append_group(Frame::new(script.time(*time), first.clone()))
        .unwrap();
    for (time, bytes) in frames {
        let timestamp = script.time(*time);
        if bytes.len() % 2 == 0 {
            group
                .write_frame(Frame::new(timestamp, bytes.clone()))
                .unwrap();
            continue;
        }
        let size = bytes.len() as u64;
        let mut frame = group.create_frame(frame::Info { size, timestamp }).unwrap();
        for piece in bytes.chunks(script.piece.max(100)) {
            frame.write(piece.to_vec()).unwrap();
        }
        group = frame.finish().unwrap();
    }
    group
}

fn end_theirs(group: group::Producer, wanted: &Wanted) {
    match wanted.end {
        Some(end) => drop(group.finish_at(end).unwrap()),
        None => drop(group.finish().unwrap()),
    }
}

fn we_read(seed: u64) {
    let script = Script::random(seed);
    let result = std::panic::catch_unwind(|| {
        at_once(async {
            let origin = origin();
            let route = origin
                .route("a/b", moq_net::origin::RouteOptions::hidden())
                .unwrap();
            let mut info = track::Info::default().with_max_age(None);
            if let Some(scale) = script.timescale {
                info = info.with_timescale(Timescale::new(scale).unwrap());
            }
            if script.is_compressed {
                info = info.with_compression(Compression::Deflate);
            }
            info = info
                .with_priority(-3)
                .with_refresh(Refresh::default().with_ratio(4));
            let track = route.broadcast().create_track("video", info).unwrap();
            route.announce().unwrap();
            let theirs = Theirs {
                publish: Some(&origin),
                ..Theirs::default()
            };
            let (_session, mut driver) =
                link(theirs, script.is_client, script.room, script.endpoint()).await;
            let (mut reading, stream) = Reading::new(&mut driver, &script);
            let mut open = None;
            for (at, (wanted, waits)) in script.groups.iter().zip(&script.waits).enumerate() {
                let group = write_theirs(&track, &script, wanted);
                if let Some((group, wanted)) = open.take() {
                    end_theirs(group, wanted);
                }
                if script.lasts[at] {
                    open = Some((group, wanted));
                    continue;
                }
                end_theirs(group, wanted);
                if *waits {
                    until(&mut driver, |it| {
                        reading.read(&mut it.endpoint, &script);
                        (reading.count == at + 1).then_some(())
                    })
                    .await;
                    let info = driver.endpoint.info(stream).unwrap();
                    assert_eq!(info.timescale, script.timescale);
                    assert_eq!(info.is_compressed, script.is_compressed);
                    assert_eq!((info.priority, info.max_age), (-3, None));
                    assert_eq!((info.refresh_ratio, info.refresh_interval), (Some(4), None));
                }
            }
            if let Some((group, wanted)) = open {
                end_theirs(group, wanted);
            }
            let _finished = track.finish().unwrap();
            let outcome = until(&mut driver, |it| {
                reading.read(&mut it.endpoint, &script);
                it.outcome
            })
            .await;
            assert_eq!((outcome, driver.closed), (Outcome::Complete, None));
            reading.read(&mut driver.endpoint, &script);
            assert_eq!(
                (reading.count, reading.is_over),
                (script.groups.len(), true)
            );
        });
    });
    result.unwrap_or_else(|_| panic!("we read seed {seed}: {script:?}"));
}

fn write_piece(
    end: &mut Endpoint,
    script: &Script,
    group: Group,
    time: u64,
    bytes: &[u8],
    left: u64,
) -> Option<usize> {
    match script.timescale {
        Some(_) => end.write_at(group, time, bytes, left),
        None => end.write(group, bytes, left),
    }
}

fn write_ours(end: &mut Endpoint, track: Track, script: &Script, wanted: &Wanted) -> Group {
    let group = end.append(track, wanted.key).unwrap();
    for (time, bytes) in &wanted.frames {
        let packed = script
            .is_compressed
            .then(|| end.deflate(group, bytes).unwrap());
        let bytes = packed.as_deref().unwrap_or(bytes);
        let mut at = 0;
        loop {
            let to = bytes.len().min(at + script.piece.max(100));
            let left = (bytes.len() - to) as u64;
            let taken = write_piece(end, script, group, *time, &bytes[at..to], left);
            assert_eq!(taken, Some(to - at));
            at = to;
            if left == 0 {
                break;
            }
        }
    }
    group
}

fn end_ours(end: &mut Endpoint, group: Group, script: &Script, wanted: &Wanted) {
    match wanted.end {
        Some(it) if script.timescale.is_some() => assert!(end.finish_at(group, it)),
        _ => assert!(end.finish(group)),
    }
}

fn they_read(seed: u64) {
    let mut script = Script::random(seed);
    if script.timescale.is_none() {
        // Ours always says where a group without times ends.
        for it in &mut script.groups {
            it.end = Some(it.key + 1);
        }
    }
    let result = std::panic::catch_unwind(|| {
        at_once(async {
            let nothing = Theirs::default();
            let (session, mut driver) =
                link(nothing, script.is_client, script.room, script.endpoint()).await;
            let track = driver.endpoint.open_track().unwrap();
            let info = Info {
                timescale: script.timescale,
                is_compressed: script.is_compressed,
                priority: 5,
                refresh_interval: Some(1000),
                ..Info::new()
            };
            let end = &mut driver.endpoint;
            assert!(end.publish("a/b", &named("i"), "video", info, track));
            let remote = session.consume_broadcast("a/b").unwrap();
            let asked = Subscription::default().with_ranges([Range::ALL]);
            let mut theirs = if script.is_meta {
                let asked = remote.meta("video").unwrap().subscribe(asked);
                Remote::Headers(during(&mut driver, asked).await.unwrap())
            } else {
                let asked = remote.track("video").unwrap().subscribe(asked);
                Remote::Payloads(during(&mut driver, asked).await.unwrap())
            };
            let info = theirs.info();
            assert_eq!(info.timescale.map(|it| it.as_u64()), script.timescale);
            let is_compressed = info.compression == Compression::Deflate;
            assert_eq!((is_compressed, info.priority), (script.is_compressed, 5));
            assert_eq!(
                info.refresh,
                Refresh::default().with_interval(Duration::from_secs(1))
            );
            let (mut read, mut open) = (0, None);
            for (at, (wanted, waits)) in script.groups.iter().zip(&script.waits).enumerate() {
                let end = &mut driver.endpoint;
                let group = write_ours(end, track, &script, wanted);
                if let Some((group, wanted)) = open.take() {
                    end_ours(end, group, &script, wanted);
                }
                if script.lasts[at] {
                    open = Some((group, wanted));
                    // The peer hears of it before that ends.
                    during(&mut driver, tokio::task::yield_now()).await;
                    continue;
                }
                end_ours(end, group, &script, wanted);
                while *waits && read <= at {
                    assert!(during(&mut driver, theirs.read(&script)).await);
                    read += 1;
                }
            }
            if let Some((group, wanted)) = open {
                end_ours(&mut driver.endpoint, group, &script, wanted);
            }
            driver.endpoint.finish_track(track);
            while during(&mut driver, theirs.read(&script)).await {
                read += 1;
            }
            assert_eq!((read, driver.closed), (script.groups.len(), None));
        });
    });
    result.unwrap_or_else(|_| panic!("they read seed {seed}: {script:?}"));
}

/// A subscriber of moq-net's.
enum Remote {
    Payloads(track::Subscriber),
    Headers(moq_net::meta::Subscriber),
}

impl Remote {
    fn info(&self) -> track::Info {
        match self {
            Remote::Payloads(it) => it.info().clone(),
            Remote::Headers(it) => it.info().clone(),
        }
    }

    /// Checks the next group. False if there is none.
    async fn read(&mut self, script: &Script) -> bool {
        let (mut frames, mut sizes) = (Vec::new(), Vec::new());
        let (key, end) = match self {
            Remote::Payloads(it) => {
                let Some(mut group) = it.recv_group().await.unwrap() else {
                    return false;
                };
                while let Some(it) = group.read_frame().await.unwrap() {
                    frames.push((it.timestamp.value(), it.payload.to_vec()));
                }
                (group.start, group.end())
            }
            Remote::Headers(it) => {
                let Some(mut group) = it.recv_group().await.unwrap() else {
                    return false;
                };
                while let Some(it) = group.next_header().await.unwrap() {
                    sizes.push((it.timestamp.value(), it.size));
                }
                (group.start, group.end())
            }
        };
        script.check(&Wanted { key, frames, end }, &sizes);
        true
    }
}

/// As many as take a debug build a second, or as many as `FRAMES_SEEDS` says.
fn seeds() -> std::ops::Range<u64> {
    let count = std::env::var("FRAMES_SEEDS").map_or(150, |it| it.parse().unwrap());
    let first = std::env::var("FRAMES_FIRST").map_or(0, |it| it.parse().unwrap());
    first..first + count
}

#[test]
fn we_read_any_track_of_theirs() {
    seeds().for_each(we_read);
}

#[test]
fn they_read_any_track_of_ours() {
    seeds().for_each(they_read);
}
