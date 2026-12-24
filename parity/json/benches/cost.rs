//! What a value costs to send and to read, in `rattle-json` and in moq-json, for `just json-sim`.
//!
//! The documents are those of moq-json's own benchmarks. Both sides send the same frames.

use std::fmt;

use moq_json::snapshot;
use moq_net::stats::Traffic;
use serde::{Serialize, Serializer};
use serde_json::{Map, Value, json};
use swole::bench;

/// A document, and how many percent of its members change with each update.
#[derive(Clone, Copy)]
enum Document {
    /// This many integers.
    Fields(usize, usize),
    /// This many objects of counters, by name. moq-json compares the text of each and parses those that changed.
    Table(usize, usize),
    /// A vehicle's state, where half of it changes.
    Telemetry,
    /// Eighty routes that stay, and four counters.
    Routes,
}

impl fmt::Display for Document {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Fields(count, percent) => write!(f, "{count} integers, {percent}% new"),
            Self::Table(rows, percent) => write!(f, "{rows} objects, {percent}% new"),
            Self::Telemetry => write!(f, "telemetry"),
            Self::Routes => write!(f, "80 routes, 4 counters new"),
        }
    }
}

const DOCUMENTS: [Document; 11] = [
    Document::Fields(16, 0),
    Document::Fields(16, 10),
    Document::Fields(1024, 0),
    Document::Fields(1024, 1),
    Document::Fields(1024, 100),
    Document::Fields(8192, 1),
    Document::Table(100, 1),
    Document::Table(1000, 1),
    Document::Table(1000, 100),
    Document::Telemetry,
    Document::Routes,
];

/// The two values that a track alternates between.
#[derive(Serialize)]
#[serde(untagged)]
enum Values {
    Value(Value),
    Rows(#[serde(serialize_with = "as_object")] Vec<(String, Traffic)>),
}

fn as_object<S: Serializer>(rows: &[(String, Traffic)], to: S) -> Result<S::Ok, S::Error> {
    to.collect_map(rows.iter().map(|(name, row)| (name, row)))
}

impl Document {
    fn values(self) -> [Values; 2] {
        [false, true].map(|is_new| match self {
            Self::Fields(count, percent) => {
                let changed = if is_new { count * percent / 100 } else { 0 };
                let field = |it: usize| {
                    let value = it + usize::from(it < changed);
                    (format!("field_{it:05}"), Value::from(value))
                };
                Values::Value(Value::Object((0..count).map(field).collect::<Map<_, _>>()))
            }
            Self::Table(count, percent) => {
                let mut rows: Vec<_> = (0..count as u64).map(row).collect();
                rows.sort_unstable_by(|one, other| one.0.cmp(&other.0));
                if is_new {
                    for (_, traffic) in rows.iter_mut().step_by(100 / percent) {
                        traffic.bytes += 62_500;
                        traffic.frames += 80;
                        traffic.groups += 2;
                    }
                }
                Values::Rows(rows)
            }
            Self::Telemetry => Values::Value(telemetry(100 + u64::from(is_new))),
            Self::Routes => Values::Value(routes(1 + u64::from(is_new))),
        })
    }
}

fn row(at: u64) -> (String, Traffic) {
    let mut traffic = Traffic::default();
    traffic.announces_started = 1;
    traffic.announced_bytes = 24;
    traffic.broadcasts_started = 3 + at % 7;
    traffic.broadcasts_ended = at % 3;
    traffic.subscriptions_started = 9 + at % 21;
    traffic.subscriptions_ended = 3 * (at % 3);
    traffic.bytes = 62_500 * (1_000 + at * 37);
    traffic.frames = 80 * (1_000 + at * 37);
    traffic.groups = 2 * (1_000 + at * 37);
    let name = format!("anon/live-stream-{:05}-{at}", at * 7919 % 100_000);
    (name, traffic)
}

fn telemetry(tick: u64) -> Value {
    let t = tick as f64;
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
            "lat": 37.7749 + t * 0.0001, "lon": -122.4194 + t * 0.0001, "alt_m": 12 + tick % 5,
            "heading": tick * 7 % 360, "speed_kph": 40 + tick % 25, "fix": "3d", "sats": 9 + tick % 3,
        },
        "sensors": {
            "temp_c": 4.0 + t * 0.05, "humidity": 60 + tick % 10, "shock_g": t * 0.3, "door_open": tick % 30 == 0,
        },
        "power": {
            "battery_pct": 100 - (tick / 6) % 100, "charging": false, "voltage_mv": 12_400 - tick % 50,
            "current_ma": 850 + tick % 120,
        },
        "network": {
            "rssi_dbm": -70 - (tick % 15) as i64, "type": "lte", "bytes_up": 1024 * tick, "bytes_down": 256 * tick,
            "latency_ms": 35 + tick % 40,
        },
        "counters": { "events": tick, "errors": tick / 50, "reconnects": tick / 120 },
    })
}

fn routes(tick: u64) -> Value {
    let route = |it: u64| {
        json!({
            "id": format!("route-{it:04}"), "cidr": format!("10.{}.{}.0/24", it / 16, it % 16),
            "gateway": format!("10.0.{it}.1"), "metric": 100 + it, "enabled": true,
            "tags": ["prod", "egress", "monitored"],
        })
    };
    json!({
        "meta": { "version": "9.2.1", "node": "edge-router-77", "region": "us-east-1" },
        "routes": (0..80).map(route).collect::<Vec<_>>(),
        "counters": {
            "packets_in": 1_000_000 + tick * 137, "packets_out": 990_000 + tick * 131, "errors": tick / 7,
            "uptime_s": tick,
        },
    })
}

#[derive(Clone, Copy, PartialEq)]
enum By {
    Moq,
    /// With a limit for its reader, which then measures the whole value after each frame. The port always has one.
    MoqWithLimit,
    Port,
}

#[derive(Clone, Copy)]
struct Case {
    document: Document,
    by: By,
}

impl fmt::Display for Case {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let by = match self.by {
            By::Moq => "moq",
            By::MoqWithLimit => "moq with a limit",
            By::Port => "port",
        };
        write!(f, "{}: {by}", self.document)
    }
}

fn all() -> Vec<Case> {
    let both = |document| [By::Moq, By::Port].map(|by| Case { document, by });
    DOCUMENTS.into_iter().flat_map(both).collect()
}

/// Without those that send nothing.
fn changing() -> Vec<Case> {
    let is_changing = |it: &Case| !matches!(it.document, Document::Fields(_, 0));
    all().into_iter().filter(is_changing).collect()
}

fn with_limit() -> Vec<Case> {
    let limited = |it: &Case| Case {
        by: By::MoqWithLimit,
        ..*it
    };
    let moq = changing().into_iter().filter(|it| it.by == By::Moq);
    let limited: Vec<_> = moq.map(|it| limited(&it)).collect();
    [changing(), limited].concat()
}

enum Encoder {
    Moq(Box<snapshot::Encoder<Values>>),
    Port(Box<rattle_json::Encoder>),
}

struct Writing {
    encoder: Encoder,
    values: [Values; 2],
    next: usize,
}

impl Writing {
    fn step(&mut self) -> Option<Vec<u8>> {
        let value = &self.values[self.next];
        self.next ^= 1;
        match &mut self.encoder {
            Encoder::Moq(it) => {
                let frame = it.update(value).expect("a value that it takes")?;
                let text = frame.payload.to_vec();
                frame.commit();
                Some(text)
            }
            Encoder::Port(it) => {
                let frame = it.update(value).expect("a value that it takes")?;
                let text = frame.text().to_vec();
                frame.commit();
                Some(text)
            }
        }
    }
}

fn writing(case: Case) -> Writing {
    let encoder = if case.by == By::Port {
        Encoder::Port(Box::new(rattle_json::Encoder::new(Default::default())))
    } else {
        Encoder::Moq(Box::new(snapshot::Encoder::new(Default::default())))
    };
    let mut it = Writing {
        encoder,
        values: case.document.values(),
        next: 0,
    };
    // The snapshot, and two deltas so that all buffers have their size.
    for _ in 0..3 {
        it.step();
    }
    it
}

/// The next value, and its frame.
#[bench(args = all(), setup = writing)]
fn send(it: &mut Writing) -> Option<Vec<u8>> {
    it.step()
}

enum Decoder {
    Moq(Box<snapshot::Decoder<Value>>),
    Port(Box<rattle_json::Decoder>),
}

impl Decoder {
    fn new(by: By) -> Self {
        const LIMIT: usize = 1 << 28;
        let mut config = snapshot::consumer::Config::default();
        match by {
            By::Port => return Self::Port(Box::new(rattle_json::Decoder::new(LIMIT))),
            By::Moq => {}
            By::MoqWithLimit => config.max_size = Some(LIMIT),
        }
        Self::Moq(Box::new(snapshot::Decoder::new(config)))
    }

    fn snapshot(&mut self, text: &[u8]) {
        match self {
            Self::Moq(it) => it.snapshot(text).expect("a snapshot"),
            Self::Port(it) => it.snapshot(text).expect("a snapshot"),
        }
    }

    fn delta(&mut self, text: &[u8]) {
        match self {
            Self::Moq(it) => it.delta(text).expect("a delta"),
            Self::Port(it) => it.delta(text).expect("a delta"),
        }
    }
}

struct Reading {
    decoder: Decoder,
    deltas: [Vec<u8>; 2],
    next: usize,
}

fn reading(case: Case) -> Reading {
    let mut writer = writing(case);
    let deltas = [(); 2].map(|()| writer.step().expect("a delta"));
    let first = &writer.values[0];
    let mut decoder = Decoder::new(case.by);
    decoder.snapshot(&serde_json::to_vec(first).expect("JSON"));
    let mut it = Reading {
        decoder,
        deltas,
        next: 0,
    };
    for _ in 0..2 {
        read(&mut it);
    }
    it
}

/// A delta, by a reader who has the value before it.
#[bench(args = with_limit(), setup = reading)]
fn read(it: &mut Reading) {
    it.decoder.delta(&it.deltas[it.next]);
    it.next ^= 1;
}

struct Joining {
    text: Vec<u8>,
    by: By,
}

fn joining(case: Case) -> Joining {
    let [value, _] = case.document.values();
    let text = serde_json::to_vec(&value).expect("JSON");
    Joining { text, by: case.by }
}

/// A new reader's snapshot.
#[bench(args = changing(), setup = joining)]
fn join(it: &Joining) {
    Decoder::new(it.by).snapshot(&it.text);
}

fn main() {
    swole::main();
}
