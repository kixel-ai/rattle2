//! What `rattle/moq_archive/src/cases.rt` does with keys and objects, with moq's own code. `fetch.sh` adds it to moq-archive.

use std::fmt::Write as _;

use bytes::Bytes;

use crate::layout::{self, Entry, Frame, Name, Object, SkipRecord};

pub(crate) const SEED: u64 = 0xcbf29ce484222325;

pub(crate) fn fold(hash: u64, word: u64) -> u64 {
    (hash ^ word).wrapping_mul(0x100000001b3)
}

pub(crate) fn fold_option(hash: u64, it: Option<u64>) -> u64 {
    match it {
        Some(it) => fold(fold(hash, 1), it),
        None => fold(hash, 0),
    }
}

fn fold_bytes(hash: u64, bytes: &[u8]) -> u64 {
    let hash = bytes.iter().fold(hash, |hash, &it| fold(hash, it.into()));
    fold(hash, bytes.len() as u64)
}

/// SplitMix64.
pub(crate) struct Random(pub u64);

impl Random {
    pub(crate) fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut it = self.0;
        it = (it ^ (it >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        it = (it ^ (it >> 27)).wrapping_mul(0x94d049bb133111eb);
        it ^ (it >> 31)
    }

    pub(crate) fn below(&mut self, end: u64) -> u64 {
        self.next() % end
    }

    pub(crate) fn bytes(&mut self, len: u64) -> Vec<u8> {
        (0..len).map(|_| self.next() as u8).collect()
    }
}

/// Leaves out bytes for as long as it still fails.
fn shrink(mut bytes: Vec<u8>, fails: impl Fn(&[u8]) -> bool) -> Vec<u8> {
    let mut at = 0;
    while at < bytes.len() {
        let mut fewer = bytes.clone();
        fewer.remove(at);
        if fails(&fewer) {
            bytes = fewer;
            at = 0;
        } else {
            at += 1;
        }
    }
    bytes
}

/// Compares moq's answers with the translation's, on as many inputs as `ARCHIVE_COUNT` says. Then it adds the first `keep` to
/// the folder `ARCHIVE_RECORD`, if there is one.
pub(crate) fn check(
    target: &str,
    mut keep: usize,
    fixed: Vec<Vec<u8>>,
    mut input: impl FnMut(&mut Random) -> Vec<u8>,
    moq: fn(&[u8]) -> u64,
    ours: fn(&[u8]) -> u64,
) {
    let count = std::env::var("ARCHIVE_COUNT").map_or(100_000, |it| it.parse().expect("a count"));
    let record = std::env::var_os("ARCHIVE_RECORD");
    if let Ok(it) = std::env::var("ARCHIVE_KEEP") { keep = it.parse().unwrap(); }
    let mut random = Random(target.len() as u64 * 977 + 3);
    let mut lines = String::new();
    let mut accepted = 0;
    let mut fixed = fixed.into_iter();
    for at in 0..count {
        let bytes = fixed.next().unwrap_or_else(|| input(&mut random));
        let answer = moq(&bytes);
        // A smaller one says why it was refused.
        accepted += u64::from(answer > 16);
        if at < keep {
            write!(lines, "{target} ").expect("a string");
            bytes
                .iter()
                .for_each(|it| write!(lines, "{it:02x}").expect("a string"));
            writeln!(lines, " {answer}").expect("a string");
        }
        if record.is_none() && answer != ours(&bytes) {
            panic!("{target} {:?}", shrink(bytes, |it| moq(it) != ours(it)));
        }
    }
    println!("{target}: {count} inputs, of which moq took {accepted}");
    assert!(accepted > count as u64 / 8, "too few inputs mean something");
    if let Some(folder) = record {
        std::fs::write(std::path::Path::new(&folder).join(target), lines).expect("a file");
    }
}

/// A key below the prefix of a broadcast, as the consumer reads its parts.
fn keys(bytes: &[u8]) -> u64 {
    let Some((mode, text)) = bytes.split_first() else {
        return 0;
    };
    let Ok(text) = std::str::from_utf8(text) else {
        return 1;
    };
    if mode % 2 == 1 {
        let Ok(segment) = crate::path::encode_track(text) else {
            return 1;
        };
        assert_eq!(layout::parse_track(&segment).expect("its own"), text);
        return fold_bytes(SEED, segment.as_bytes());
    }
    let parts: Vec<_> = text.split('/').collect();
    let (hash, again) = match parts[..] {
        [layout::BROADCAST_END] => (fold(SEED, 2), text.to_string()),
        [layout::SKIPS_DIR, track, sequence] => {
            let (Ok(track), Ok(sequence)) =
                (layout::parse_track(track), layout::parse_skip(sequence))
            else {
                return 1;
            };
            let root = object_store::path::Path::default();
            let folder = layout::track_skips_dir(&root, &track).expect("a folder");
            let name = layout::skip_name(sequence).expect("a name");
            (
                fold(fold_bytes(fold(SEED, 6), track.as_bytes()), sequence),
                format!("{folder}/{name}"),
            )
        }
        [track, name] => {
            let (Ok(track), Ok(name)) = (layout::parse_track(track), Name::parse(name)) else {
                return 1;
            };
            let root = object_store::path::Path::default();
            let folder = layout::track_dir(&root, &track).expect("a folder");
            let hash = fold_bytes(fold(SEED, 3), track.as_bytes());
            let (hash, name) = match name {
                Name::Info => (fold(hash, 4), layout::TRACK_INFO.to_string()),
                Name::End => (fold(hash, 5), layout::TRACK_END.to_string()),
                Name::Object(start) => (
                    fold(fold(hash, start.group), start.frame),
                    start.name().expect("a name"),
                ),
            };
            (hash, format!("{folder}/{name}"))
        }
        _ => return 1,
    };
    fold_bytes(hash, again.as_bytes())
}

fn fold_runs(hash: u64, runs: &[std::ops::Range<u64>]) -> u64 {
    let hash = runs
        .iter()
        .fold(hash, |hash, it| fold(fold(hash, it.start), it.end));
    fold(hash, runs.len() as u64)
}

fn tables(bytes: &[u8]) -> u64 {
    let Some((mode, bytes)) = bytes.split_first() else {
        return 0;
    };
    if *mode >= 192 {
        return SkipRecord::decode(bytes).map_or(1, |it| fold_runs(SEED, &it.skips));
    }
    let Ok(object) = Object::decode(bytes, mode % 2 == 1) else {
        return 1;
    };
    let mut hash = fold(SEED, object.frame_start);
    for entry in &object.entries {
        hash = fold_option(fold(hash, entry.sequence), entry.end);
        hash = fold(hash, entry.frames.len() as u64);
    }
    for frame in object.entries.iter().flat_map(|it| &it.frames) {
        hash = fold_bytes(fold_option(hash, frame.timestamp), &frame.payload);
    }
    match &object.skips {
        Some(runs) => fold_runs(fold(hash, 1), runs),
        None => fold(hash, 0),
    }
}

/// Small, near the largest or any.
fn number(random: &mut Random) -> u64 {
    match random.below(8) {
        0..5 => random.below(12),
        5 => crate::ID_MAX - 1 + random.below(3),
        6 => random.next() >> random.below(64),
        _ => random.next() >> 11,
    }
}

fn mutate(random: &mut Random, bytes: &mut Vec<u8>) {
    for _ in 0..1 + random.below(2) {
        let at = random.below(bytes.len() as u64 + 1) as usize;
        match random.below(4) {
            0 => bytes.insert(at, random.next() as u8),
            1 => bytes.truncate(at),
            _ if at == bytes.len() => {}
            2 => bytes[at] = random.next() as u8,
            _ => bytes[at] ^= 1 << random.below(8),
        }
    }
}

fn name(random: &mut Random) -> String {
    let some = [
        "a",
        "B",
        "9",
        "-",
        "_",
        ".",
        "/",
        "%",
        "%2F",
        " ",
        "é",
        "\u{0}",
        "~",
        "end",
        ".info",
        "\u{1f600}",
        "ab",
    ];
    (0..1 + random.below(4))
        .map(|_| some[random.below(some.len() as u64) as usize])
        .collect()
}

fn key(random: &mut Random) -> Vec<u8> {
    let name = name(random);
    if random.below(4) == 0 {
        return [&[1], name.as_bytes()].concat();
    }
    let segment = crate::path::encode_track(&name).expect("a name");
    let (one, two) = (number(random), number(random));
    let mut text = match random.below(8) {
        0 => ".end".to_string(),
        1 => format!("{segment}/.info"),
        2 => format!("{segment}/end"),
        3 | 4 => format!(".skips/{segment}/{one:019}"),
        5 => format!("{name}/{one:019}-{two:019}"),
        _ => format!("{segment}/{one:019}-{two:019}"),
    }
    .into_bytes();
    if random.below(3) == 0 {
        mutate(random, &mut text);
    }
    text.insert(0, 0);
    text
}

fn runs(random: &mut Random, last: u64) -> Vec<std::ops::Range<u64>> {
    let mut runs = Vec::new();
    let mut start = random.below(3);
    for _ in 0..random.below(4) {
        let end = start + 1 + random.below(3);
        if end > last {
            break;
        }
        runs.push(start..end);
        start = end + random.below(3) + u64::from(random.below(8) != 0);
    }
    runs
}

/// Like `Object::encode`, which checks what it writes.
fn table(random: &mut Random) -> Vec<u8> {
    let varint = |out: &mut Vec<u8>, it: u64| {
        moq_net::varint::encode_quic(it.min((1 << 62) - 1), out).expect("it fits")
    };
    let mut out = Vec::new();
    let mode = random.below(192) as u8;
    let last = random.below(12);
    let skips = runs(random, last + 1);
    let write_runs = |out: &mut Vec<u8>, runs: &[std::ops::Range<u64>]| {
        varint(out, runs.len() as u64);
        let mut from = 0;
        for run in runs {
            varint(out, run.start.saturating_sub(from));
            varint(out, run.end - run.start - 1);
            from = run.end + 1;
        }
    };
    if random.below(6) == 0 {
        let runs = runs(random, u64::MAX);
        varint(&mut out, 3);
        write_runs(&mut out, &runs);
        if random.below(3) == 0 {
            mutate(random, &mut out);
        }
        out.insert(0, 192 + mode % 64);
        return out;
    }
    let version = 2 + random.below(2);
    varint(&mut out, version);
    let only = random.below(8) == 0;
    varint(
        &mut out,
        match random.below(3) {
            0 => number(random),
            1 => 1,
            _ => u64::from(only),
        },
    );
    let timed = mode % 2 == 1;
    let mut groups: Vec<u64> = (0..=last)
        .filter(|&it| it == last || random.below(3) == 0)
        .filter(|&it| it == last || !skips.iter().any(|run| run.contains(&it)))
        .collect();
    if only {
        groups = vec![last];
    }
    varint(&mut out, groups.len() as u64);
    let mut payload = 0;
    let mut from = 0;
    for group in groups {
        varint(&mut out, group - from);
        from = group + 1;
        let end = only || random.below(3) == 0;
        varint(&mut out, end.into());
        let end_time = 10 + number(random);
        if end {
            out.extend(end_time.to_be_bytes());
        }
        let frames = if only { 0 } else { 1 + random.below(3) };
        varint(&mut out, frames);
        for _ in 0..frames {
            if timed {
                let time = random.below(12);
                varint(&mut out, time);
            }
            let len = random.below(5);
            varint(&mut out, len);
            payload += len;
        }
    }
    if version == 3 {
        write_runs(&mut out, &skips);
    }
    out.extend(random.bytes(payload));
    if random.below(3) == 0 {
        mutate(random, &mut out);
    }
    out.insert(0, mode);
    out
}

/// moq's fuzz seeds, which are encoded by moq.
fn seeds(kinds: [u8; 3], modes: [u8; 3]) -> Vec<Vec<u8>> {
    let refused = std::fs::read_dir("fuzz/refused/archive").expect("a folder");
    let mut refused: Vec<_> = refused
        .map(|it| std::fs::read(it.expect("a file").path()).expect("a file"))
        .collect();
    refused.sort();
    let mut seeds: Vec<Vec<u8>> = crate::fuzz::seeds().into_iter().map(|it| it.data).collect();
    seeds.extend(refused);
    seeds.retain_mut(|data| {
        let Some(at) = kinds.iter().position(|kind| data[0] % 5 == *kind) else {
            return false;
        };
        data[0] = modes[at];
        true
    });
    seeds
}

#[test]
fn keys_agree() {
    let mut fixed = seeds([3, 3, 3], [0, 0, 0]);
    let texts = [
        "",
        "/",
        ".end",
        ".end/",
        "a/end",
        "/end",
        "a/.info",
        ".info/.info",
        "%2E/.info",
        "./end",
        "a%2/end",
        "a%2g/end",
        "%61/end",
        "%2f/end",
        "%2F/end",
        "%C3%A9/end",
        "%C3/end",
        "a//end",
        ".skips/a/0000000000000000007",
        ".skips/a/7",
        ".skips//0000000000000000007",
        ".skips/end",
        "%2Eskips/.info",
        ".end/.info",
        "a/0000000000000000001-0000000000000000002",
        "a/0009007199254740991-0000000000000000000",
        "a/0009007199254740992-0000000000000000000",
        "a/9999999999999999999-0000000000000000000",
        "a/0000000000000000001",
    ];
    fixed.extend(texts.iter().map(|it| [&[0], it.as_bytes()].concat()));
    check("keys", 400, fixed, key, keys, translated::keys_cases);
}

#[test]
fn tables_agree() {
    let mut fixed = seeds([0, 1, 4], [0, 1, 192]);
    // Larger than any key, where each end is.
    for frame in [0, crate::ID_MAX] {
        let object = Object {
            frame_start: frame,
            entries: vec![Entry {
                sequence: crate::ID_MAX,
                end: Some(u64::MAX),
                frames: vec![Frame {
                    timestamp: Some(crate::ID_MAX),
                    payload: Bytes::from_static(b"abc"),
                }],
            }],
            skips: Some(Vec::new()),
        };
        let bytes = object.encode(3, true).expect("it is valid");
        fixed.push([&[1], &bytes[..]].concat());
    }
    check(
        "tables",
        500,
        fixed,
        table,
        tables,
        translated::tables_cases,
    );
}
