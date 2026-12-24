//! Compares what this crate makes of the types of `serde` with what `serde_json` does.

use std::collections::{BTreeMap, HashMap};
use std::fmt::Debug;

use rattle_json::{Decoder, Encoder, Error};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

fn sent<T: Serialize + ?Sized>(value: &T) -> Result<Vec<u8>, Error> {
    let mut encoder = Encoder::new(Default::default());
    let frame = encoder.update(value)?.expect("the first value");
    assert!(frame.is_snapshot());
    Ok(frame.text().to_vec())
}

/// The value reads back as itself, by the same JSON as `serde_json` has.
#[track_caller]
fn agrees<T: Serialize + DeserializeOwned + PartialEq + Debug>(value: T) {
    let text = sent(&value).expect("a value");
    let theirs = serde_json::to_vec(&value).expect("a value");
    let parse = |text: &[u8]| {
        serde_json::from_slice::<Value>(text)
            .expect("JSON")
            .to_string()
    };
    assert_eq!(parse(&text), parse(&theirs));
    assert_eq!(text.len(), theirs.len());
    for text in [&text, &theirs] {
        let mut decoder = Decoder::new(1 << 20);
        decoder.snapshot(text).expect("a snapshot");
        let read: T = decoder
            .value()
            .expect("a value")
            .decode()
            .expect("the same type");
        assert_eq!(read, value);
    }
}

/// Whether both refuse the text as a `T`, or both read the same.
#[track_caller]
fn reads_alike<T: DeserializeOwned + PartialEq + Debug>(text: &str) {
    let mut decoder = Decoder::new(1 << 20);
    decoder.snapshot(text.as_bytes()).expect("a snapshot");
    let ours: Result<T, _> = decoder.value().expect("a value").decode();
    // From a `Value`, as in moq-json, since text has the exact position of a mistake.
    let theirs = serde_json::from_value::<T>(serde_json::from_str(text).expect("JSON"));
    assert_eq!(ours.ok(), theirs.ok(), "{text}");
}

#[derive(Serialize, Deserialize, PartialEq, Debug)]
struct Unit;

#[derive(Serialize, Deserialize, PartialEq, Debug)]
struct Meters(f64);

#[derive(Serialize, Deserialize, PartialEq, Debug)]
struct Pair(u8, String);

#[derive(Serialize, Deserialize, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
enum Codec {
    Opus,
    Raw(u32),
    Size(u16, u16),
    Named { b: String, a: Option<i64> },
}

/// Its fields are in no order.
#[derive(Serialize, Deserialize, PartialEq, Debug)]
struct Track {
    name: String,
    codec: Codec,
    #[serde(skip_serializing_if = "Option::is_none")]
    bitrate: Option<u64>,
    aliases: Vec<String>,
    #[serde(flatten)]
    more: BTreeMap<String, Value>,
    exact: (i8, u128, i128, f32, char, bool),
}

#[test]
fn json_types() {
    agrees(());
    agrees(Unit);
    agrees(Meters(-1.5e-7));
    agrees(Pair(255, "é\u{1f600}\"\\\n".to_owned()));
    agrees(Some(Some(3_i32)));
    agrees([
        Codec::Opus,
        Codec::Raw(7),
        Codec::Size(1920, 1080),
        Codec::Named {
            b: String::new(),
            a: None,
        },
    ]);
    agrees([i64::MIN, -1, 0, 1, i64::MAX]);
    agrees([0, u64::MAX]);
    agrees([0.0, -0.0, 5e-324, f64::MAX, f64::MIN, 0.1, 1e21, 1.0]);
    agrees([
        0.0,
        -0.0,
        1e-45,
        f32::MAX,
        f32::MIN_POSITIVE,
        0.1,
        16_777_217.0,
    ]);
    agrees(HashMap::from([
        (-1_i32, "a".to_owned()),
        (3, "b".to_owned()),
    ]));
    agrees(BTreeMap::from([(u64::MAX, 1), (0, 2)]));
    agrees(BTreeMap::from([(false, 1), (true, 2)]));
    agrees(BTreeMap::from([('é', 1), ('"', 2)]));
    agrees(BTreeMap::from([(Codec::Opus, 1)]));
    agrees(Track {
        name: "video".to_owned(),
        codec: Codec::Named {
            b: "x".to_owned(),
            a: Some(-3),
        },
        bitrate: Some(1 << 40),
        aliases: vec![String::new(), "hd".to_owned()],
        more: BTreeMap::from([
            ("zoom".to_owned(), json!([{"b": 1, "a": null}])),
            ("angle".to_owned(), json!({})),
        ]),
        exact: (-128, 5, -5, 0.3, 'x', true),
    });
}

/// Integers past 64 bits are the nearest `f64`, whichever side has them.
#[test]
fn json_large_integers() {
    for it in [u128::MAX, 1 << 64, (1 << 64) + 4097] {
        let ours: Value = serde_json::from_slice(&sent(&it).expect("a value")).expect("JSON");
        assert_eq!(
            ours,
            serde_json::from_str::<Value>(&it.to_string()).expect("JSON")
        );
        let it = i128::try_from(it >> 1)
            .expect("it fits")
            .wrapping_neg()
            .wrapping_sub(1 << 64);
        let ours: Value = serde_json::from_slice(&sent(&it).expect("a value")).expect("JSON");
        assert_eq!(
            ours,
            serde_json::from_str::<Value>(&it.to_string()).expect("JSON")
        );
    }
}

#[test]
fn json_no_number() {
    for it in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(sent(&it), Ok(b"null".to_vec()));
        assert_eq!(sent(&(it as f32)), Ok(b"null".to_vec()));
    }
}

#[test]
fn json_other_types() {
    let texts = [
        "null",
        "true",
        "1",
        "-1",
        "256",
        "1.0",
        "1.5",
        "\"a\"",
        "\"Opus\"",
        "\"Raw\"",
        "[]",
        "[1]",
        "[1,\"a\"]",
        "[1,\"a\",2]",
        "[1920,1080]",
        "{}",
        "{\"Raw\":1}",
        "{\"Raw\":-1}",
        "{\"Raw\":1,\"Opus\":1}",
        "{\"Opus\":null}",
        "{\"Opus\":1}",
        "{\"Size\":[1,2]}",
        "{\"Size\":[1,2,3]}",
        "{\"Size\":1}",
        "{\"Named\":{\"b\":\"\"}}",
        "{\"Named\":[\"\",null]}",
        "{\"1\":1}",
        "{\" 1\":1}",
        "{\"1 \":1}",
        "{\"1.0\":1}",
        "{\"-1\":1}",
        "{\"01\":1}",
        "{\"\":1}",
        "{\"true\":1}",
    ];
    for text in texts {
        reads_alike::<()>(text);
        reads_alike::<Unit>(text);
        reads_alike::<bool>(text);
        reads_alike::<u8>(text);
        reads_alike::<i64>(text);
        reads_alike::<f64>(text);
        reads_alike::<String>(text);
        reads_alike::<Option<u8>>(text);
        reads_alike::<Pair>(text);
        reads_alike::<(u8, String)>(text);
        reads_alike::<Vec<u16>>(text);
        reads_alike::<Codec>(text);
        reads_alike::<Meters>(text);
        reads_alike::<BTreeMap<String, u8>>(text);
        reads_alike::<BTreeMap<i32, u8>>(text);
        reads_alike::<BTreeMap<u8, Value>>(text);
        reads_alike::<BTreeMap<bool, u8>>(text);
        reads_alike::<BTreeMap<Codec, u8>>(text);
        reads_alike::<serde::de::IgnoredAny>(text);
        reads_alike::<Value>(text);
    }
}

#[test]
fn json_borrows() {
    let mut decoder = Decoder::new(100);
    decoder
        .snapshot(br#"{"b":"\u00e9","a":1}"#)
        .expect("a snapshot");
    let it: HashMap<&str, Value> = decoder.value().expect("a value").decode().expect("a map");
    assert_eq!(it["b"], "é");
}

/// A type that writes a key twice, which no reader takes.
struct Twice;

impl Serialize for Twice {
    fn serialize<S: serde::Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        to.collect_map([("a", 1), ("b", 2), ("a", 3)])
    }
}

#[test]
fn json_refused_values() {
    let mut encoder = Encoder::new(Default::default());
    encoder
        .update(&1)
        .expect("a value")
        .expect("a frame")
        .commit();
    assert_eq!(encoder.update(&Twice).err(), Some(Error::DuplicateKey));
    assert!(matches!(
        encoder.update(&BTreeMap::from([((), 1)])).err(),
        Some(Error::Json(_))
    ));
    assert!(matches!(
        encoder.update(&BTreeMap::from([([1, 2], 1)])).err(),
        Some(Error::Json(_))
    ));
    let nested = |depth: usize| (0..depth).fold(json!(0), |it, _| Value::Array(vec![it]));
    assert_eq!(encoder.update(&nested(128)).err(), Some(Error::TooDeep));
    // Nothing changed.
    assert!(encoder.update(&1).expect("a value").is_none());
    assert!(encoder.update(&nested(127)).expect("a value").is_some());
}

#[test]
fn json_refused_texts() {
    let mut decoder = Decoder::new(100);
    let texts = [
        &b""[..],
        b"{",
        b"1 2",
        b"nul",
        b"\"\xff\"",
        b"{\"\xff\":1}",
        b"\"\\ud800\"",
        b"1e400",
        b"[1,]",
        b"{a:1}",
        b"\xef\xbb\xbf1",
        b"01",
        b"NaN",
    ];
    for text in texts {
        decoder.snapshot(b"{}").expect("a snapshot");
        assert!(
            matches!(decoder.delta(text), Err(Error::Json(_))),
            "{text:?}"
        );
        assert!(decoder.value().is_none());
        assert_eq!(decoder.delta(b"{}"), Err(Error::MissingSnapshot));
        assert!(
            matches!(decoder.snapshot(text), Err(Error::Json(_))),
            "{text:?}"
        );
        assert!(decoder.value().is_none());
    }
    for text in ["{\"a\":1,\"a\":1}", "[{\"b\":0,\"\\u0061\":1,\"a\":1}]"] {
        assert_eq!(decoder.snapshot(text.as_bytes()), Err(Error::DuplicateKey));
    }
}

/// A block has 8 bytes for each value, 8 more for a number, and its keys and strings.
#[test]
fn json_sizes() {
    let mut decoder = Decoder::new(41);
    decoder
        .snapshot(br#"{"a":1,"b":"xyz"}"#)
        .expect("8 + 17 + 12 bytes");
    decoder.delta(br#"{"a":null,"c":2}"#).expect("as many");
    assert_eq!(
        decoder.delta(br#"{"dd":null,"dddd":2}"#),
        Err(Error::TooLarge)
    );
    assert!(decoder.value().is_none());
    decoder
        .snapshot(br#"{"a":1,"b":"xyzabcd"}"#)
        .expect("8 + 17 + 16 bytes");
    assert_eq!(
        decoder.snapshot(br#"{"a":1,"b":"xyzabcde"}"#),
        Err(Error::TooLarge)
    );
    assert!(decoder.value().is_none());
    assert_eq!(decoder.snapshot(b"[0,0,0,0]"), Err(Error::TooLarge));
}

/// Objects inside each other, all of them in another order.
#[test]
fn json_nested_disorder() {
    let mut text = String::new();
    for _ in 0..127 {
        text.push_str("{\"b\":");
    }
    text.push('0');
    for _ in 0..127 {
        text.push_str(",\"a\":0}");
    }
    let mut decoder = Decoder::new(1 << 16);
    decoder.snapshot(text.as_bytes()).expect("a snapshot");
    let value: Value = decoder.value().expect("a value").decode().expect("a value");
    assert_eq!(value, serde_json::from_str::<Value>(&text).expect("JSON"));
}
