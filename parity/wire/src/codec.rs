//! Compares the translated codecs with moq-net's own on the inputs of its fuzz targets.

use rand::{Rng, RngExt, SeedableRng};
use rand_pcg::Pcg64Mcg;
use std::collections::BTreeMap;

/// How many bytes a message had, and what it was written as again.
type Answer = Option<(usize, Option<String>)>;

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|it| format!("{it:02x}")).collect()
}

/// What moq-net answers.
pub fn real(target: &str, data: &[u8]) -> Answer {
    let record = serde_json::to_value(moq_net::fuzz::record(target, data)).expect("JSON");
    let result = &record["result"];
    let consumed = result["consumed"].as_u64()? as usize;
    Some((consumed, result["reencoded"].as_str().map(str::to_string)))
}

/// What the translation of the port answers.
pub fn port(target: &str, data: &[u8]) -> Answer {
    // A block of its own, so that a sanitizer sees a read past the end.
    let data: Box<[u8]> = data.into();
    let [version, kind, rest @ ..] = &*data else {
        return None;
    };
    let decoded = match target {
        "lite" => moq_wire::lite(version % 7 + 1, kind % 33, rest),
        _ => {
            let draft = if *version == 23 {
                23
            } else {
                18 + version % 3 * 2
            };
            moq_wire::ietf(draft, kind % 27, rest)
        }
    }?;
    Some((decoded.consumed(), decoded.written().map(hex)))
}

/// Where the size is, if it is one byte, which nearly all are.
fn size_at(data: &[u8]) -> Option<usize> {
    (2..data.len().min(5)).find(|&at| data[at] as usize == data.len() - at - 1)
}

/// Changes a message, and mostly keeps its size right, so that the fields behind it are read.
pub fn mutate_message(random: &mut Pcg64Mcg, data: &mut Vec<u8>) {
    if random.random_range(0..4) == 0 {
        data[0] = match random.random_range(0..8) {
            7 => 23,
            other => other,
        };
    }
    match size_at(data) {
        Some(at) if random.random_range(0..5) > 0 => {
            let mut body = data.split_off(at + 1);
            mutate(random, &mut body);
            body.truncate(63);
            data[at] = body.len() as u8;
            data.extend(body);
        }
        _ => {
            let mut body = data.split_off(2);
            mutate(random, &mut body);
            data.extend(body);
        }
    }
}

pub fn mutate(random: &mut Pcg64Mcg, data: &mut Vec<u8>) {
    for _ in 0..random.random_range(1..4) {
        let at = random.random_range(0..=data.len());
        match random.random_range(0..7) {
            0 if at < data.len() => data[at] = random.random(),
            1 if at < data.len() => data[at] ^= 1 << random.random_range(0..8),
            2 if at < data.len() => data[at] = data[at].wrapping_add(1),
            3 => data.insert(at, random.random_range(0..4)),
            4 if at < data.len() => drop(data.remove(at)),
            5 => {
                let mut more = vec![0; random.random_range(1..12)];
                random.fill_bytes(&mut more);
                data.splice(at..at, more);
            }
            _ => {
                let from = random.random_range(0..=data.len());
                let part = data[from.min(at)..from.max(at)].to_vec();
                data.splice(at..at, part);
            }
        }
    }
    data.truncate(400);
}

/// A lite-07 SUBSCRIBE of a few ranges, which changes to others rarely give: a range has up to nine values that depend on each
/// other.
pub fn subscribe(random: &mut Pcg64Mcg) -> Vec<u8> {
    let mut below = |end: u8| random.random_range(0..end);
    // An id, the path `a/b`, no identity, no node, and the track `video`.
    let mut body = b"\x07\x03a/b\0\0\0\x05video".to_vec();
    let count = 1 + below(4);
    body.push(count);
    for _ in 0..count {
        body.extend([96 + below(64), below(2)]);
        // Nothing, a time, a position, a live join, and a placed one, of which only the first three are ends.
        for (kinds, values) in [(5, [0, 1, 2, 2, 3]), (3, [0, 1, 2, 0, 0])] {
            let kind = below(kinds);
            body.push(kind);
            for _ in 0..values[usize::from(kind)] {
                body.push(below(64));
            }
        }
    }
    body.push(below(2));
    let mut data = vec![6, 6, body.len() as u8];
    data.extend(body);
    data
}

/// Messages by target and kind.
pub type Pool = BTreeMap<(&'static str, u8), Vec<Vec<u8>>>;

/// How many messages the real one read, by target and kind.
type Counts = BTreeMap<(&'static str, u8), u64>;

/// The number of inputs, after each target's own seeds.
pub fn fuzz(count: u64) {
    let threads = 8;
    let parts: Vec<(Pool, Counts, u64)> = std::thread::scope(|scope| {
        let running: Vec<_> = (0..threads)
            .map(|seed| scope.spawn(move || explore(count / threads, seed)))
            .collect();
        running
            .into_iter()
            .map(|it| it.join().expect("a different answer"))
            .collect()
    });
    let mut all = Counts::new();
    for (_, counts, _) in &parts {
        for (kind, count) in counts {
            *all.entry(*kind).or_default() += count;
        }
    }
    let least = all.iter().min_by_key(|it| it.1).expect("some were read");
    assert_eq!(
        all.len(),
        33 + 27,
        "no input of some message is read: {all:?}"
    );
    println!(
        "codecs: the same answers to {} inputs, of which {} are messages, and at least {} of each kind {:?}",
        parts.iter().map(|it| it.2).sum::<u64>(),
        all.values().sum::<u64>(),
        least.1,
        least.0,
    );
}

/// Compares changed messages, and changes those again that are still messages.
pub fn explore(count: u64, seed: u64) -> (Pool, Counts, u64) {
    let mut random = Pcg64Mcg::seed_from_u64(seed);
    let mut pool = Pool::new();
    let mut counts = Counts::new();
    let mut total = 0;
    let mut check = |target: &'static str, data: &[u8]| {
        let expected = real(target, data);
        let found = port(target, data);
        assert_eq!(
            expected,
            found,
            "the real one, and the port, on {target} {}",
            hex(data)
        );
        total += 1;
        expected.is_some()
    };
    for seed in moq_net::fuzz::seeds() {
        if matches!(seed.target, "lite" | "ietf") && seed.data.len() >= 2 {
            let kind = (seed.target, seed.kind);
            if check(seed.target, &seed.data) {
                *counts.entry(kind).or_default() += 1;
                pool.entry(kind).or_default().push(seed.data);
            }
        }
    }
    for _ in 0..count / 100 {
        let data = subscribe(&mut random);
        assert!(check("lite", &data), "a valid message: {}", hex(&data));
        *counts.entry(("lite", 6)).or_default() += 1;
    }
    let kinds: Vec<_> = pool.keys().copied().collect();
    for _ in 0..count {
        let kind = kinds[random.random_range(0..kinds.len())];
        let known = &pool[&kind];
        let mut data = known[random.random_range(0..known.len())].clone();
        mutate_message(&mut random, &mut data);
        if check(kind.0, &data) {
            *counts.entry(kind).or_default() += 1;
            let known = pool.entry(kind).or_default();
            if known.len() < 20_000 {
                known.push(data);
            } else {
                let at = random.random_range(0..known.len());
                known[at] = data;
            }
        }
    }
    (pool, counts, total)
}
