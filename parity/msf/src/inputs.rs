//! Inputs for `rattle/moq_msf/src/cases.rt`, which says what their lines are.

use rand::seq::IndexedRandom;
use rand::{Rng, RngExt};

use crate::catalogs::{pick, rarely};

const PATHS: [&str; 24] = [
    "a/b", "a/b", "a/c", "a/b/c", "root/a/b", "xa/b", "b", "a", "", "/a", "a/", "a//b", "a/..",
    "..", ".", "a/./b", r"a\/b", r"a\/b/b", r"a\\/b", r"a\b", r"a\", "live/a/b", "c/d/e",
    "x/c/d/e",
];
const BASES: [&str; 8] = ["a/b", "a/b", "a/b", "", "b", "a", "a/b/c", r"a\/b/b"];
const NAMES: [&str; 6] = ["a", "a", "b", "c", "", "é"];
const PACKAGINGS: [&str; 14] = [
    "loc",
    "loc",
    "loc",
    "cmaf",
    "cmaf",
    "legacy",
    "raw",
    "cts",
    "mediatimeline",
    "eventtimeline",
    "mpeg2ts",
    "new",
    "LOC",
    "",
];
const ROLES: [&str; 14] = [
    "video",
    "video",
    "video",
    "audio",
    "audio",
    "audio",
    "audiodescription",
    "caption",
    "subtitle",
    "signlanguage",
    "new",
    "new",
    "Video",
    "",
];
const VIDEO: [&str; 2] = ["vp8", "vp8"];
const CODECS: [&str; 10] = [
    "vp8",
    "opus",
    "opus",
    "vtt",
    "ttml",
    "utf8",
    "transcript",
    "cea608",
    "new",
    "",
];
const RATES: [&str; 6] = ["48000", "44100", "0", "1", "4294967295", "96000"];
const CHANNELS: [&str; 14] = [
    "2",
    "2",
    "1",
    "+2",
    "0",
    "-1",
    "02",
    "5.1",
    "stereo",
    " 2",
    "+",
    "",
    "4294967295",
    "4294967296",
];
const SIZES: [&str; 5] = ["640", "480", "1", "0", "4294967295"];
const FRAMERATES: [f64; 9] = [
    30.0,
    29.97,
    0.0,
    -0.0,
    -1.0,
    f64::NAN,
    f64::INFINITY,
    f64::MIN_POSITIVE,
    1e300,
];
const GROUPS: [&str; 7] = ["2000", "2000", "1000", "1", "20", "0", "9007199254740991"];
const DATA: [&str; 6] = ["AAAA", "AAAB", "", "AA==", "é", "AAAAAAAA"];
const IDS: [&str; 6] = ["i0", "i0", "i1", "i2", "", "init0"];

/// `=` and a text, or nothing.
fn option(random: &mut impl Rng, one_in: u32, from: &[&str]) -> String {
    match rarely(random, one_in) {
        true => String::new(),
        false => format!("={}", pick(random, from)),
    }
}

fn number(random: &mut impl Rng, one_in: u32, from: &[&str]) -> String {
    match rarely(random, one_in) {
        true => pick(random, from).to_string(),
        false => String::new(),
    }
}

fn path(random: &mut impl Rng) -> String {
    match rarely(random, 6) {
        true => (0..random.random_range(0..9))
            .map(|_| pick(random, &["a", "b", "/", "/", ".", "\\"]))
            .collect(),
        false => pick(random, &PATHS).to_string(),
    }
}

fn track(random: &mut impl Rng) -> String {
    let packaging = pick(random, &PACKAGINGS);
    let role = option(random, 10, &ROLES);
    // Whether an init segment has a video's codec is for Rust to say, so a CMAF video has the one that ours has.
    let codecs = match role == "=video" {
        true if packaging == "cmaf" => VIDEO.as_slice(),
        _ => &CODECS,
    };
    let codec = option(random, 12, codecs);
    let has_init = !rarely(random, if packaging == "cmaf" { 12 } else { 3 });
    let channels = match has_init {
        true => random.random_range(1..=8).to_string(),
        false => String::new(),
    };
    let namespace = match rarely(random, 4) {
        true => format!("={}", path(random)),
        false => String::new(),
    };
    let channel_config = match rarely(random, 2) {
        true => option(random, 5, &CHANNELS),
        false => String::new(),
    };
    let framerate = match rarely(random, 3) {
        true => FRAMERATES
            .choose(random)
            .expect("one")
            .to_bits()
            .to_string(),
        false => String::new(),
    };
    [
        pick(random, &NAMES).to_string(),
        namespace,
        packaging.to_string(),
        role,
        codec,
        channels,
        number(random, 2, &RATES),
        channel_config,
        number(random, 6, &SIZES),
        number(random, 6, &SIZES),
        framerate,
        match rarely(random, 5) {
            true => String::new(),
            false => pick(random, &GROUPS).to_string(),
        },
    ]
    .join("\t")
}

/// Around the most renditions that a catalog may have.
fn many(random: &mut impl Rng) -> String {
    let more = random.random_range(0..8);
    let tracks: Vec<_> = (0..256 + more)
        .map(|it| {
            let packaging = pick(random, &["loc", "loc", "loc", "mpeg2ts"]);
            let packaging = if it < 240 { "loc" } else { packaging };
            let role = if rarely(random, 200) { "" } else { "=video" };
            format!("v{it}\t\t{packaging}\t{role}\t=vp8")
        })
        .collect();
    format!("\n{}", tracks.join("\n"))
}

fn tracks(random: &mut impl Rng) -> String {
    if rarely(random, 500) {
        return many(random);
    }
    let count = random.random_range(1..5);
    let all: Vec<_> = (0..count).map(|_| track(random)).collect();
    format!("{}\n{}", pick(random, &BASES), all.join("\n"))
}

fn inits(random: &mut impl Rng) -> String {
    let count = random.random_range(0..4);
    let mut lines: Vec<_> = (0..count)
        .map(|it| {
            let id = match rarely(random, 8) {
                true => pick(random, &IDS).to_string(),
                false => format!("i{it}"),
            };
            let kind = if rarely(random, 10) { "url" } else { "inline" };
            format!("e\t{id}\t{kind}\t{}", pick(random, &DATA))
        })
        .collect();
    for _ in 0..random.random_range(1..5) {
        // Mostly one of the two, as both only agree by chance.
        let (data, reference) = match random.random_range(0..5) {
            0 => (String::new(), String::new()),
            1 | 2 => (option(random, 10, &DATA), String::new()),
            3 => (String::new(), option(random, 10, &IDS)),
            _ => (option(random, 4, &DATA), option(random, 4, &IDS)),
        };
        lines.push(format!("t\t{data}\t{reference}"));
    }
    lines.join("\n")
}

const WHOLE: [u64; 12] = [
    0,
    1,
    2,
    15,
    2000,
    999_999,
    1_000_000,
    (1 << 53) - 1,
    1 << 53,
    (1 << 53) + 1,
    9_007_172_233_255_964,
    u64::MAX,
];
const FLOATS: [f64; 16] = [
    0.0,
    -0.0,
    1.0,
    2.0,
    0.5,
    0.000_001,
    0.000_000_1,
    1.000_000_1,
    15.5,
    2000.25,
    9_007_199_254_740_991.0,
    9_007_199_254_740_992.0,
    4_503_599_627_370_495.5,
    1e300,
    -0.5,
    f64::MIN_POSITIVE,
];

fn values(random: &mut impl Rng) -> String {
    let text = match random.random_range(0..4) {
        0 => pick(random, &PACKAGINGS).to_string(),
        1 => pick(random, &ROLES).to_string(),
        2 => pick(
            random,
            &[
                "version",
                "generatedAt",
                "isComplete",
                "tracks",
                "initDataList",
                "Version",
                "scte35",
            ],
        )
        .to_string(),
        _ => path(random),
    };
    let number = match random.random_range(0..4) {
        0 => format!("w{}", WHOLE.choose(random).expect("one")),
        1 => format!("w{}", random.random::<u64>() >> random.random_range(0..64)),
        2 => format!("f{}", FLOATS.choose(random).expect("one").to_bits()),
        _ => format!(
            "f{}",
            (random.random::<f64>() * 10_f64.powi(random.random_range(-7..18))).to_bits()
        ),
    };
    format!("{text}\n{}\n{number}", path(random))
}

pub fn random(name: &str, random: &mut impl Rng) -> String {
    match name {
        "tracks" => tracks(random),
        "inits" => inits(random),
        "values" => values(random),
        other => panic!("{other} is new"),
    }
}
