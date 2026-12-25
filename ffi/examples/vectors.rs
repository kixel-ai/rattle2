//! Prints what the Rust answers, a JSON value on each line, for the other languages to compare: `vectors CASES`.
//!
//! Every number is text, as JavaScript's own JSON can't read 64 bits. The calls of `auth` and `mux` are in the form that
//! `replay::calls` describes.

#[expect(dead_code, reason = "`parity/auth` uses the rest")]
#[path = "../../parity/auth/src/inputs.rs"]
mod auth_inputs;
#[expect(
    clippy::field_reassign_with_default,
    clippy::redundant_closure,
    reason = "the file is Rattle too"
)]
#[path = "../../rattle/moq_auth/src/cases.rt"]
mod cases;
#[path = "../../rattle/moq_auth/src/leases.rt"]
mod leases;
#[path = "../../parity/mux/src/inputs.rs"]
mod mux_inputs;
#[path = "../replay/mod.rs"]
mod replay;

use rand::SeedableRng;
use rand_pcg::Pcg64Mcg;
use replay::api;

use rattle2_moq::{
    AuthError, Cache, Datagram, Group, GroupId, Kind, Message, Probe, ReadError, TrackId, Version,
    read, write,
};
use serde_json::{Value, json};
use std::collections::{BTreeSet, HashSet};

const VERSIONS: [Version; 8] = [
    Version::Lite01,
    Version::Lite02,
    Version::Lite03,
    Version::Lite04,
    Version::Lite05,
    Version::Lite06,
    Version::Lite07,
    Version::Kixel,
];

/// Those that the tests of each language send.
const KINDS: [Kind; 4] = [Kind::Group, Kind::Probe, Kind::Datagram, Kind::AuthError];

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|it| format!("{it:02x}")).collect()
}

fn unhex(text: &str) -> Vec<u8> {
    let pairs = text.as_bytes().chunks(2);
    pairs
        .map(|it| std::str::from_utf8(it).expect("ASCII"))
        .map(|it| u8::from_str_radix(it, 16).expect("hexadecimal"))
        .collect()
}

fn option(value: Option<u64>) -> Value {
    value.map_or(Value::Null, |it| it.to_string().into())
}

fn message(it: &Message) -> Value {
    match it {
        Message::Group(it) => json!({ "kind": "Group", "subscribe": it.subscribe.to_string(),
            "key": it.key.to_string(), "frame_start": it.frame_start.to_string() }),
        Message::Probe(it) => {
            json!({ "kind": "Probe", "bitrate": option(it.bitrate), "rtt": option(it.rtt) })
        }
        Message::Datagram(it) => json!({ "kind": "Datagram", "subscribe": it.subscribe.to_string(),
            "sequence": option(it.sequence), "timestamp": it.timestamp.to_string(), "payload": hex(&it.payload) }),
        Message::AuthError(it) => {
            json!({ "kind": "AuthError", "code": it.code.to_string(), "reason": it.reason })
        }
        it => unreachable!("{it:?} is of none of `KINDS`"),
    }
}

/// An error with its numbers in a list after its name.
fn error(it: &ReadError) -> Value {
    match it {
        ReadError::TooLarge { max } => json!(["TooLarge", max.to_string()]),
        it => json!([format!("{it:?}")]),
    }
}

fn written(version: Version, it: &Message) -> Value {
    match write(version, it.clone()) {
        Ok(bytes) => json!({ "bytes": hex(&bytes) }),
        Err(it) => json!({ "error": [format!("{it:?}")] }),
    }
}

/// Reads bytes as each message of each version, and writes what that gave.
fn reads(bytes: &[u8]) {
    for version in VERSIONS {
        for kind in KINDS {
            let answer = match read(version, kind, bytes) {
                Ok(it) => {
                    json!({ "consumed": it.consumed.to_string(), "message": message(&it.message),
                    "written": written(version, &it.message) })
                }
                Err(it) => json!({ "error": error(&it) }),
            };
            println!(
                "{}",
                json!({ "op": "read", "version": format!("{version:?}"), "kind": format!("{kind:?}"),
                    "bytes": hex(bytes), "answer": answer })
            );
        }
    }
}

/// Numbers at each end of each length of a varint, and those that JavaScript's own numbers can't hold.
const NUMBERS: [u64; 13] = [
    0,
    1,
    63,
    64,
    16_383,
    16_384,
    (1 << 30) - 1,
    1 << 30,
    (1 << 53) - 1,
    (1 << 53) + 1,
    (1 << 62) - 1,
    1 << 62,
    u64::MAX,
];

fn messages() -> Vec<Message> {
    let mut all = Vec::new();
    for (index, first) in NUMBERS.into_iter().enumerate() {
        let second = NUMBERS[(index * 5 + 3) % NUMBERS.len()];
        let some = (index % 3 != 0).then_some(second);
        all.push(Message::Group(Group {
            subscribe: first,
            key: second,
            frame_start: 0,
        }));
        all.push(Message::Group(Group {
            subscribe: second,
            key: 7,
            frame_start: first,
        }));
        all.push(Message::Probe(Probe {
            bitrate: Some(first),
            rtt: some,
        }));
        all.push(Message::Probe(Probe {
            bitrate: None,
            rtt: Some(first),
        }));
        // Longer and shorter than what TypeScript lends of Rust's memory, which is above 64 bytes.
        let payload = (0..index * index * 11).map(|it| it as u8).collect();
        all.push(Message::Datagram(Datagram {
            subscribe: first,
            sequence: some,
            timestamp: second,
            payload,
        }));
        let reason = ["", "expired", "\0", "\u{feff}héllo", "日本語 🎉"][index % 5].repeat(index);
        all.push(Message::AuthError(AuthError {
            code: first,
            reason,
        }));
    }
    // One byte within the limit of a reason, and one over it.
    for length in [8192, 8193] {
        all.push(Message::AuthError(AuthError {
            code: 1,
            reason: "x".repeat(length),
        }));
    }
    all
}

/// Calls to a cache that is full most of the time, and what each answered. A track and a group are the number of the call
/// that gave it.
fn cache() {
    let mut seed = 1_u64;
    let mut random = |below: u64| {
        // The constants of Knuth's MMIX generator, whose high bits are the good ones.
        seed = seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (seed >> 33) % below
    };
    let mut cache = Cache::new(4096, 8, 16 * 1024);
    println!(
        "{}",
        json!({ "op": "cache", "slab_size": 4096, "slabs": 8, "capacity": "16384" })
    );
    let mut tracks: Vec<(usize, TrackId)> = Vec::new();
    let mut groups: Vec<(usize, GroupId)> = Vec::new();
    for index in 0..4000 {
        let step = |call: &str, on: Option<usize>, given: Value, answer: Value| {
            println!(
                "{}",
                json!({ "op": "step", "call": call, "on": on, "given": given, "answer": answer })
            );
        };
        let call = if tracks.len() < 3 {
            0
        } else if groups.is_empty() {
            1
        } else {
            random(40)
        };
        match call {
            0 => {
                let track = cache.open();
                step("open", None, Value::Null, track.is_some().into());
                tracks.extend(track.map(|it| (index, it)));
                continue;
            }
            1..=4 => {
                let (on, track) = tracks[random(tracks.len() as u64) as usize];
                let group = cache.begin(track);
                step("begin", Some(on), Value::Null, group.is_some().into());
                groups.extend(group.map(|it| (index, it)));
                continue;
            }
            5 if tracks.len() > 6 => {
                let (on, track) = tracks.swap_remove(random(tracks.len() as u64) as usize);
                cache.close(track);
                step("close", Some(on), Value::Null, Value::Null);
                continue;
            }
            6 => {
                let tick = index as u64;
                cache.advance(tick);
                step("advance", None, tick.to_string().into(), Value::Null);
                continue;
            }
            7 => {
                let since = (index as u64).saturating_sub(500);
                let gone = cache.expire(since, 8);
                step("expire", None, since.to_string().into(), gone.into());
                continue;
            }
            8 => {
                cache.trim();
                step("trim", None, Value::Null, Value::Null);
                continue;
            }
            9 | 10 => {
                let sizes = [cache.used(), cache.kept(), cache.allocated()];
                step(
                    "sizes",
                    None,
                    Value::Null,
                    json!(sizes.map(|it| it.to_string())),
                );
                continue;
            }
            _ => {}
        }
        // Mostly the newest ones, as the others are evicted.
        let back = random(groups.len().min(12) as u64) as usize;
        let (on, group) = groups[groups.len() - 1 - back];
        let on = Some(on);
        let at = random(6) as u32;
        let bytes: Vec<u8> = (0..random(if call == 11 { 6000 } else { 600 }))
            .map(|it| (it * 7) as u8 ^ index as u8)
            .collect();
        match call {
            11..=18 => {
                let taken = cache.push(group, &bytes);
                step("push", on, hex(&bytes).into(), taken.into());
            }
            19..=22 => {
                let taken = cache.append(group, &bytes);
                step("append", on, hex(&bytes).into(), taken.into());
            }
            23 | 24 => {
                let ended = cache.finish(group);
                step("finish", on, Value::Null, ended.into());
            }
            25 => step("contains", on, Value::Null, cache.contains(group).into()),
            26 => {
                cache.touch(group);
                step("touch", on, Value::Null, Value::Null);
            }
            27 => {
                let pinned = cache.pin(group);
                step("pin", on, Value::Null, pinned.into());
            }
            28 => {
                cache.unpin(group);
                step("unpin", on, Value::Null, Value::Null);
            }
            29..=33 => {
                let frame = cache.frame(group, at);
                let frame = frame.map(|it| json!([it.first(), it.end(), it.is_finished()]));
                step("frame", on, at.into(), frame.into());
            }
            _ => {
                let chunk = cache.chunk(group, at).map(hex);
                step("chunk", on, at.into(), chunk.into());
            }
        }
    }
}

/// Prints the calls that the recorded inputs and random ones make, each once unless it has or gives a value of Rust's.
fn calls() {
    replay::recorded();
    replay::spelled();
    let mut random = Pcg64Mcg::seed_from_u64(54);
    for _ in 0..200 {
        for script in ["claims", "text", "grant", "wire", "lease"] {
            let input = auth_inputs::random(script, &mut random);
            replay::answer(script, input.as_bytes());
        }
        replay::answer("annexb", &mux_inputs::annexb(&mut random));
        replay::answer("av1", &mux_inputs::av1(&mut random));
        replay::answer("fmp4", &mux_inputs::fmp4(&mut random));
        replay::answer("times", &mux_inputs::times(&mut random));
    }
    let mut seen = HashSet::new();
    for call in replay::calls::take() {
        let line = call.to_string();
        if line.contains(r#"{"on":"#) || call.get("gives").is_some() || seen.insert(line.clone()) {
            println!("{line}");
        }
    }
}

fn main() {
    let recorded = std::env::args().nth(1).expect("the path of cases.txt");
    let recorded = std::fs::read_to_string(recorded).expect("cases.txt");
    let mut all = BTreeSet::new();
    for line in recorded.lines() {
        let parts: Vec<&str> = line.split(' ').collect();
        // After the version and the kind.
        if let (["lite_cases" | "ietf_cases", hex, ..], Some(rest)) =
            (&parts[..], parts[1].get(4..))
        {
            debug_assert_eq!(hex.len(), rest.len() + 4);
            all.insert(unhex(rest));
        }
    }
    for it in messages() {
        for version in VERSIONS {
            let answer = written(version, &it);
            println!(
                "{}",
                json!({ "op": "write", "version": format!("{version:?}"), "message": message(&it), "answer": answer })
            );
            if let Ok(mut bytes) = write(version, it.clone())
                && bytes.len() < 1000
            {
                all.insert(bytes[..bytes.len() - bytes.len().min(1)].to_vec());
                all.insert(bytes.clone());
                bytes.push(0);
                all.insert(bytes);
            }
        }
    }
    for bytes in all {
        reads(&bytes);
    }
    cache();
    calls();
}
