//! Random MSF catalogs as JSON: mostly good, with each member sometimes at an edge or of another type.

use rand::seq::IndexedRandom;
use rand::{Rng, RngExt};

pub fn pick<'a>(random: &mut impl Rng, from: &[&'a str]) -> &'a str {
    from.choose(random).expect("something to pick")
}

/// Whether to do what is rare.
pub fn rarely(random: &mut impl Rng, one_in: u32) -> bool {
    random.random_range(0..one_in) == 0
}

const ODD: [&str; 14] = [
    "null",
    "true",
    "\"\"",
    "\"1\"",
    "0",
    "-0",
    "-1",
    "1.0",
    "1.5",
    "1e2",
    "1e999",
    "[]",
    "{}",
    "4294967296",
];
/// Stands for an init segment that is good.
const SEGMENT: &str = "\"SEGMENT\"";
/// An OpusHead of 2 channels, an AudioSpecificConfig of 48 kHz stereo, an init segment that has no moov, and what isn't base64.
const DATA: [&str; 9] = [
    SEGMENT,
    "\"T3B1c0hlYWQBAgAAgLsAAAAAAA==\"",
    "\"EZA=\"",
    "\"AAAAGGZ0eXA=\"",
    "\"AAAA\"",
    "\"\"",
    "\"a b\"",
    "\"AAA\"",
    "\"!\"",
];
const MILLIS: [&str; 12] = [
    "0",
    "1",
    "15.5",
    "2000",
    "0.4",
    "1e3",
    "9007199254740991",
    "9007199254740992",
    "9007199254740991.5",
    "-0.5",
    "-0.0",
    "0.000001",
];
const COUNT: [&str; 11] = [
    "0",
    "1",
    "640",
    "48000",
    "44100",
    "1.0",
    "29.97",
    "4294967295",
    "4294967296",
    "9007199254740993",
    "65536",
];

/// The members that a track may have, and what each may be.
const MEMBERS: [(&str, &[&str]); 24] = [
    (
        "role",
        &[
            "\"video\"",
            "\"video\"",
            "\"audio\"",
            "\"audio\"",
            "\"caption\"",
            "\"subtitle\"",
            "\"signlanguage\"",
            "\"audiodescription\"",
            "\"\"",
            "\"Video\"",
            "\"commentary\"",
        ],
    ),
    (
        "codec",
        &[
            "\"vp8\"",
            "\"opus\"",
            "\"opus\"",
            "\"avc1.640028\"",
            "\"avc1.zz\"",
            "\"mp4a.40.2\"",
            "\"vtt\"",
            "\"cea608\"",
            "\"\"",
            "\"new\"",
        ],
    ),
    (
        "namespace",
        &[
            "\"a/b\"",
            "\"a/c\"",
            "\"root/a/b\"",
            "\"b\"",
            "\"\"",
            "\"/a\"",
            "\"a//b\"",
            "\"a/..\"",
            "\".\"",
            "\"a\\\\/b\"",
            "\"a\\\\b\"",
            "\"a\"",
            "\"xa/b\"",
        ],
    ),
    ("initData", &DATA),
    (
        "initRef",
        &[
            "\"i0\"",
            "\"i0\"",
            "\"i1\"",
            "\"i2\"",
            "\"\"",
            "\"__proto__\"",
        ],
    ),
    ("isLive", &["true", "false"]),
    ("samplerate", &COUNT),
    ("samplerate", &["48000"]),
    (
        "channelConfig",
        &[
            "\"2\"",
            "\"2\"",
            "\"+2\"",
            "\"0\"",
            "\"-1\"",
            "\"stereo\"",
            "\"5.1\"",
            "\" 2\"",
            "\"4294967296\"",
            "\"02\"",
            "\"+\"",
        ],
    ),
    ("width", &COUNT),
    ("height", &COUNT),
    ("framerate", &COUNT),
    ("bitrate", &COUNT),
    ("jitter", &MILLIS),
    ("delay", &MILLIS),
    ("maxGroupDuration", &MILLIS),
    ("renderGroup", &COUNT),
    ("altGroup", &COUNT),
    ("maxGrpSapStartingType", &["1", "2", "255", "256"]),
    (
        "mpeg2tsPcrPid",
        &["0", "1", "256", "8190", "8191", "65535", "65536"],
    ),
    ("mpeg2tsPacketSize", &["188", "0", "65536"]),
    ("mpeg2tsMuxRate", &["6000000", "9007199254740993"]),
    ("label", &["\"a\"", "\"\\ud83d\"", "\"\\u00e9\""]),
    ("lang", &["\"en\""]),
];

fn track(random: &mut impl Rng) -> String {
    let mut members = Vec::new();
    if !rarely(random, 60) {
        members.push((
            "name",
            pick(
                random,
                &["\"a\"", "\"b\"", "\"c\"", "\"d\"", "\"\"", "\"__proto__\""],
            ),
        ));
    }
    if !rarely(random, 60) {
        members.push((
            "packaging",
            pick(
                random,
                &[
                    "\"loc\"",
                    "\"loc\"",
                    "\"legacy\"",
                    "\"raw\"",
                    "\"cts\"",
                    "\"cmaf\"",
                    "\"mediatimeline\"",
                    "\"eventtimeline\"",
                    "\"mpeg2ts\"",
                    "\"new\"",
                ],
            ),
        ));
    }
    let some = random.random_range(1..5);
    for (at, (name, values)) in MEMBERS.iter().enumerate() {
        // Most have a role and a codec, and few have the others.
        if at < 2 && !rarely(random, 12) || rarely(random, 4 * some) {
            members.push((name, pick(random, values)));
        }
    }
    let odd = members.len();
    if rarely(random, 40) {
        members[random.random_range(0..odd)].1 = pick(random, &ODD);
    }
    let members: Vec<_> = members
        .iter()
        .map(|(name, value)| format!("\"{name}\":{value}"))
        .collect();
    format!("{{{}}}", members.join(","))
}

/// A catalog, and mostly one that is read. `segment` is a good init segment, as base64.
pub fn catalog(random: &mut impl Rng, segment: &str) -> String {
    let mut members = Vec::new();
    if !rarely(random, 40) {
        let good = !rarely(random, 20);
        let version = if good {
            ["1", "\"draft-01\""].as_slice()
        } else {
            &["1.0", "2", "0", "1e0", "\"\"", "\"2\"", "null", "-1"]
        };
        members.push(format!("\"version\":{}", pick(random, version)));
    }
    if !rarely(random, 40) {
        // One track alone shows what is only of it.
        let count = if rarely(random, 2) {
            1
        } else {
            random.random_range(0..5)
        };
        let tracks: Vec<_> = (0..count).map(|_| track(random)).collect();
        members.push(format!("\"tracks\":[{}]", tracks.join(",")));
    }
    if rarely(random, 2) {
        let count = random.random_range(0..4);
        let entries: Vec<_> = (0..count)
            .map(|it| {
                let id = if rarely(random, 15) { 0 } else { it };
                let kind = if rarely(random, 10) { "url" } else { "inline" };
                format!(
                    "{{\"id\":\"i{id}\",\"type\":\"{kind}\",\"data\":{}}}",
                    pick(random, &DATA)
                )
            })
            .collect();
        members.push(format!("\"initDataList\":[{}]", entries.join(",")));
    }
    for (name, values) in [
        (
            "generatedAt",
            ["0", "1700000000000", "-1", "9007199254740993"].as_slice(),
        ),
        ("isComplete", &["true", "false", "null", "1"]),
        ("__proto__", &["{\"member\":1}"]),
        ("extension", &["1", "null"]),
        ("version", &["1"]),
    ] {
        if rarely(random, 25) {
            members.push(format!("\"{name}\":{}", pick(random, values)));
        }
    }
    let text = format!("{{{}}}", members.join(","));
    text.replace(SEGMENT, &format!("\"{segment}\""))
}
