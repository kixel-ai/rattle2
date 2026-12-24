//! Groups of frames as moq's own encoders make them for its compressed tracks.

use moq_json::{snapshot, stream};
use moq_stats::{Bucket, Totals};
use rand::{RngExt, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde_json::{Value, json};

/// The frames of a group.
pub type Group = Vec<Vec<u8>>;

/// The groups that a track gets for these values, at one frame each.
fn snapshots(deltas: bool, values: impl Iterator<Item = Value>) -> Vec<Group> {
    let mut encoder = snapshot::Encoder::new(snapshot::Config::default().with_deltas(deltas));
    let mut groups: Vec<Group> = Vec::new();
    for value in values {
        if let Some(frame) = encoder.update(&value).expect("it encodes") {
            if frame.keyframe {
                groups.push(Vec::new());
            }
            let group = groups.last_mut().expect("the first is a keyframe");
            group.push(frame.payload.to_vec());
            frame.commit();
        }
    }
    groups
}

/// The device of moq-json's own example and benchmark.
fn telemetry(tick: u64) -> Value {
    let t = tick as f64;
    let lat = 37.7749 + (t * 0.0001).sin() * 0.01;
    let lon = -122.4194 + (t * 0.0001).cos() * 0.01;
    json!({
        "device": {
            "id": "veh-4417-a2", "model": "Sentinel X2", "firmware": "4.18.2-rc1", "serial": "SNX2-0000-4417-A2C9",
            "region": "us-west-2", "fleet": "logistics-prod", "tags": ["cold-chain", "long-haul", "priority"],
        },
        "config": {
            "sample_hz": 1, "upload_hz": 1, "geofence": "bay-area",
            "thresholds": { "temp_c": 8.0, "humidity": 85, "shock_g": 3.5, "battery_pct": 15 },
            "contacts": ["ops@example.com", "fleet@example.com"],
        },
        "ts": 1_700_000_000 + tick,
        "uptime_s": tick,
        "location": {
            "lat": (lat * 1e6).round() / 1e6, "lon": (lon * 1e6).round() / 1e6, "alt_m": 12 + (tick % 5),
            "heading": (tick * 7) % 360, "speed_kph": 40 + (tick % 25), "fix": "3d", "sats": 9 + (tick % 3),
        },
        "sensors": {
            "temp_c": ((4.0 + (t * 0.05).sin() * 1.5) * 100.0).round() / 100.0, "humidity": 60 + (tick % 10),
            "shock_g": (((t * 0.3).sin().abs()) * 100.0).round() / 100.0, "door_open": tick.is_multiple_of(30),
        },
        "power": {
            "battery_pct": 100 - (tick / 6) % 100, "charging": false,
            "voltage_mv": 12_400 - (tick % 50) as i64, "current_ma": 850 + (tick % 120) as i64,
        },
        "network": {
            "rssi_dbm": -70 - (tick % 15) as i64, "type": "lte", "bytes_up": 1_024 * tick,
            "bytes_down": 256 * tick, "latency_ms": 35 + (tick % 40),
        },
        "counters": { "events": tick, "errors": tick / 50, "reconnects": tick / 120 },
    })
}

/// The large document of that benchmark, of which little changes.
fn routes(tick: u64) -> Value {
    let routes: Vec<Value> = (0..80)
        .map(|i| {
            json!({
                "id": format!("route-{i:04}"), "cidr": format!("10.{}.{}.0/24", i / 16, i % 16),
                "gateway": format!("10.0.{i}.1"), "metric": 100 + i, "enabled": true,
                "tags": ["prod", "egress", "monitored"],
            })
        })
        .collect();
    json!({
        "meta": { "version": "9.2.1", "node": "edge-router-77", "region": "us-east-1" },
        "routes": routes,
        "counters": {
            "packets_in": 1_000_000 + tick * 137, "packets_out": 990_000 + tick * 131, "errors": tick / 7, "uptime_s": tick,
        },
    })
}

/// What moq-stats publishes each second for a bucket with some rooms, by its own types.
fn stats(seconds: u64, rooms: usize) -> impl Iterator<Item = Value> {
    let mut random = Pcg64Mcg::seed_from_u64(1);
    let mut bucket = Bucket::default();
    for room in 0..rooms {
        let id: u64 = random.random();
        let usage = bucket
            .paths
            .entry(format!("acme/room-{room:02}-{id:016x}/camera"))
            .or_default();
        for side in [&mut usage.publisher, &mut usage.subscriber] {
            (side.announces_started, side.broadcasts_started) = (1, 1);
            (side.announced_bytes, side.subscriptions_started) = (40, random.random_range(1..9));
        }
    }
    (0..seconds).map(move |_| {
        let mut all = Totals::default();
        for usage in bucket.paths.values_mut() {
            // Not every room is busy in each second.
            if random.random_ratio(2, 3) {
                for (side, viewers) in [(&mut usage.publisher, 5), (&mut usage.subscriber, 1)] {
                    let frames = random.random_range(24..80) * viewers;
                    side.frames += frames;
                    side.groups += viewers;
                    side.bytes += frames * random.random_range(800..9000);
                }
            }
            all.publisher.add(usage.publisher);
            all.subscriber.add(usage.subscriber);
        }
        (bucket.publisher, bucket.subscriber) = (all.publisher, all.subscriber);
        json!({ "epoch": "01900000-0000-7000-8000-000000000001", "tiers": { "": bucket } })
    })
}

/// A catalog as a player gets it, of which each change is a group of its own.
fn catalog(version: u64) -> Value {
    let video = |height: u64, bitrate: u64| {
        json!({
            "track": format!("video/{height}p"), "codec": "avc1.64001f", "container": { "kind": "loc" },
            "codedWidth": height * 16 / 9, "codedHeight": height, "bitrate": bitrate + version * 1371 % 50_000,
            "framerate": 30, "description": "0164001fffe1001a6764001facd9405005bb011000000300100000030",
        })
    };
    let audio = |name: &str, bitrate: u64| {
        json!({
            "track": format!("audio/{name}"), "codec": "opus", "container": { "kind": "loc" },
            "sampleRate": 48_000, "numberOfChannels": 2, "bitrate": bitrate, "jitter": 20 + version % 7,
        })
    };
    json!({
        "video": {
            "renditions": {
                "1080p": video(1080, 4_500_000), "720p": video(720, 2_500_000),
                "480p": video(480, 1_200_000), "240p": video(240, 400_000),
            },
            "display": { "width": 1920, "height": 1080 }, "rotation": 0, "flip": false,
        },
        "audio": { "renditions": { "opus-128": audio("opus-128", 128_000), "opus-32": audio("opus-32", 32_000) } },
        "chat": { "message": { "track": "chat/message" }, "typing": { "track": "chat/typing" } },
        "user": { "id": "7d1f0a5e", "name": "Ada", "avatar": "https://example.com/avatars/7d1f0a5e.png" },
    })
}

/// A log in which each frame is a record.
fn log(records: u64) -> Group {
    let mut encoder = stream::Encoder::<Value>::new(stream::Config::default());
    let mut random = Pcg64Mcg::seed_from_u64(2);
    let targets = [
        "relay::session",
        "relay::cluster",
        "quic::path",
        "origin::route",
    ];
    let words = [
        "subscribe",
        "announce",
        "cancel",
        "stalled",
        "resumed",
        "rerouted",
        "dropped",
        "refused",
    ];
    let group = (0..records).map(|index| {
        let id: u32 = random.random();
        let level = ["INFO", "INFO", "INFO", "WARN", "DEBUG"][random.random_range(0..5)];
        let target = targets[random.random_range(0..targets.len())];
        let value = json!({
            "ts": 1_700_000_000_000_u64 + index * 37 + random.random_range(0..30),
            "level": level,
            "target": target,
            "session": format!("{id:08x}"),
            "message": format!("{} {}", words[random.random_range(0..8)], words[random.random_range(0..8)]),
            "rtt_us": random.random_range(900..90_000), "bytes": random.random_range(0..5_000_000),
        });
        encoder.encode(&value).expect("it encodes").to_vec()
    });
    group.collect()
}

/// Each track's name and groups.
pub fn tracks() -> Vec<(&'static str, Vec<Group>)> {
    let word = |index: u64| format!("{{\"frame\":{index},\"status\":\"{}\"}}", "ok".repeat(100));
    vec![
        ("telemetry", snapshots(true, (0..256).map(telemetry))),
        ("routes", snapshots(true, (0..256).map(routes))),
        ("stats", snapshots(true, stats(256, 16))),
        ("log", vec![log(256)]),
        ("catalog", snapshots(false, (0..64).map(catalog))),
        // Those of moq-net's own `group_inflate` and `group_compressed_updates` benchmarks.
        (
            "inflate",
            vec![(0..32).map(|it| word(it).into_bytes()).collect()],
        ),
        (
            "updates",
            vec![vec![format!("{{\"status\":\"{}\"}}", "ready".repeat(100)).into_bytes()]; 32],
        ),
    ]
}

/// Groups of tiny frames, and frames that are far larger than a window: text, and bytes that don't compress.
pub fn extremes() -> Vec<(&'static str, Vec<Group>)> {
    let tiny = |groups: u64, frames: u64| {
        let frame = |group, it| format!("{{\"seq\":{it},\"group\":{group}}}").into_bytes();
        (0..groups)
            .map(|group| (0..frames).map(|it| frame(group, it)).collect())
            .collect()
    };
    let mut random = Pcg64Mcg::seed_from_u64(3);
    let text = log(24_000).concat();
    let noise = (0..3 << 20).map(|_| random.random()).collect();
    vec![
        ("tiny1", tiny(256, 1)),
        ("tiny4", tiny(64, 4)),
        ("tiny32", tiny(8, 32)),
        ("text", vec![vec![text]]),
        ("noise", vec![vec![noise]]),
    ]
}
