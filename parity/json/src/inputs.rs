//! Random scripts, as `json/tests/steps/mod.rs` describes them.

use rand::RngExt;
use rand::seq::{IndexedRandom, SliceRandom};
use rand_pcg::Pcg64Mcg;
use serde_json::{Map, Value, json};

type Random = Pcg64Mcg;

const KEYS: [&str; 12] = [
    "",
    "a",
    "ab",
    "b",
    "A",
    "z",
    "é",
    "\u{1f600}",
    "\"\\",
    "\n",
    "__proto__",
    "1",
];

const STRINGS: [&str; 8] = [
    "",
    "a",
    "opus",
    "é\u{1f600}",
    "\"\\/",
    "\u{0}\u{1f}\u{7f}",
    "\u{ffff}",
    "null",
];

/// Numbers that Rust and JavaScript write alike and read as the same value.
const PLAIN: [&str; 9] = [
    "0",
    "1",
    "-1",
    "1.5",
    "-0.25",
    "4294967296",
    "9007199254740991",
    "-9007199254740991",
    "0.1",
];

/// It has no 0.0, which `zeros` in `main.rs` compares with -0.0.
const NUMBERS: [&str; 17] = [
    "0",
    "1",
    "1.0",
    "-1",
    "-0.0",
    "18446744073709551615",
    "18446744073709551616",
    "9223372036854775807",
    "9223372036854775808",
    "-9223372036854775808",
    "-9223372036854775809",
    "9007199254740993",
    "1e300",
    "5e-324",
    "1.7976931348623157e308",
    "0.1",
    "123456789012345678901234567890",
];

/// Which values to make.
#[derive(Clone, Copy)]
pub struct Kind {
    /// Only those that JavaScript has too.
    pub plain: bool,
    /// How likely a null is.
    pub nulls: f64,
}

fn number(kind: Kind, random: &mut Random) -> Value {
    if random.random_bool(0.3) {
        return json!(random.random_range(-1000..1000));
    }
    let text = if kind.plain {
        PLAIN.choose(random)
    } else {
        NUMBERS.choose(random)
    };
    serde_json::from_str(text.expect("a number")).expect("a number")
}

pub fn value(depth: u32, kind: Kind, random: &mut Random) -> Value {
    if random.random_bool(kind.nulls) {
        return Value::Null;
    }
    match random.random_range(0..if depth == 0 { 5 } else { 10 }) {
        0 | 1 => number(kind, random),
        2 => json!(random.random::<bool>()),
        3 | 4 => json!(STRINGS.choose(random)),
        5 => (0..random.random_range(0..4))
            .map(|_| value(depth - 1, kind, random))
            .collect(),
        _ => object(depth - 1, kind, random),
    }
}

fn object(depth: u32, kind: Kind, random: &mut Random) -> Value {
    let count = random.random_range(0..6);
    let keys = KEYS.sample(random, count).copied().collect::<Vec<_>>();
    let members = keys
        .into_iter()
        .map(|key| (key.to_owned(), value(depth, kind, random)));
    Value::Object(members.collect::<Map<_, _>>())
}

/// The value with some members changed.
fn edited(it: &Value, depth: u32, kind: Kind, random: &mut Random) -> Value {
    let Value::Object(members) = it else {
        return value(depth, kind, random);
    };
    if random.random_bool(0.03) {
        return value(depth, kind, random);
    }
    let mut members = members.clone();
    for _ in 0..random.random_range(0..3) {
        let key = *KEYS.choose(random).expect("a key");
        match members.get(key) {
            Some(_) if random.random_bool(0.3) => _ = members.remove(key),
            old => {
                let new = edited(
                    old.unwrap_or(&Value::Null),
                    depth.saturating_sub(1),
                    kind,
                    random,
                );
                members.insert(key.to_owned(), new);
            }
        }
    }
    Value::Object(members)
}

fn space(out: &mut String, random: &mut Random) {
    if random.random_bool(0.1) {
        out.push(*[' ', '\n', '\t', '\r'].choose(random).expect("a space"));
    }
}

fn write_string(it: &str, out: &mut String, random: &mut Random) {
    out.push('"');
    for it in it.chars() {
        if it < ' ' || it == '"' || it == '\\' || random.random_bool(0.1) {
            for unit in it.encode_utf16(&mut [0; 2]) {
                out.push_str(&format!("\\u{unit:04X}"));
            }
        } else {
            out.push(it);
        }
    }
    out.push('"');
}

/// A text of the value that no encoder would write: keys in any order, spaces and escapes. A key may be there twice.
fn write(it: &Value, out: &mut String, random: &mut Random) {
    space(out, random);
    match it {
        Value::String(it) => write_string(it, out, random),
        Value::Array(it) => {
            out.push('[');
            for (index, it) in it.iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                write(it, out, random);
            }
            out.push(']');
        }
        Value::Object(it) => {
            let mut members: Vec<_> = it.iter().collect();
            members.shuffle(random);
            if random.random_bool(0.01) {
                members.extend(members.choose(random).copied());
            }
            out.push('{');
            for (index, (key, it)) in members.into_iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                space(out, random);
                write_string(key, out, random);
                space(out, random);
                out.push(':');
                write(it, out, random);
            }
            out.push('}');
        }
        it => out.push_str(&it.to_string()),
    }
    space(out, random);
}

/// What a stranger may send, which at times isn't JSON.
fn text(it: &Value, random: &mut Random) -> String {
    let mut out = String::new();
    write(it, &mut out, random);
    if random.random_bool(0.03) {
        let at: Vec<_> = out.char_indices().map(|(at, _)| at).collect();
        let at = *at.choose(random).expect("some text");
        match random.random_range(0..4) {
            0 => _ = out.remove(at),
            1 => out.truncate(at),
            2 => out.insert_str(
                at,
                [
                    "{", "}", "[", "]", ",", ":", "\"", "1", "-", "1e999", "null",
                ]
                .choose(random)
                .expect("one"),
            ),
            _ => out.push_str(&out.clone()),
        }
    }
    out
}

pub fn script(plain: bool, random: &mut Random) -> Value {
    let kind = Kind {
        plain,
        nulls: *[0.0, 0.0, 0.0, 0.02, 0.2].choose(random).expect("one"),
    };
    let most = *[60, 200, 1000, u64::from(u32::MAX)]
        .choose(random)
        .expect("a size");
    let mut it = if random.random_bool(0.9) {
        object(3, kind, random)
    } else {
        value(3, kind, random)
    };
    let mut steps = Vec::new();
    for _ in 0..random.random_range(1..12) {
        steps.push(match random.random_range(0..20) {
            0 => json!(["restate"]),
            1 => json!(["reset"]),
            2 => json!(["lose", it]),
            3..6 => json!(["snapshot", text(&value(4, kind, random), random)]),
            6..10 => {
                let patch = value(3, Kind { nulls: 0.3, ..kind }, random);
                json!(["delta", text(&patch, random)])
            }
            _ => json!(["write", it]),
        });
        if random.random_bool(0.8) {
            it = edited(&it, 3, kind, random);
        }
    }
    json!([most, random.random_bool(0.9), steps])
}

/// Integers that an index can't be, or that only some take for one.
const NO_INDEX: [&str; 12] = [
    "-0",
    "-0.0",
    "1.0",
    "1e0",
    "1E2",
    "-1",
    "0.5",
    "9007199254740992",
    "18446744073709551615",
    "18446744073709551616",
    "\"1\"",
    "null",
];

/// The same, for those that both of moq's languages refuse.
const PLAIN_NO_INDEX: [&str; 6] = [
    "-1",
    "0.5",
    "9007199254740992",
    "18446744073709551616",
    "\"1\"",
    "true",
];

fn no_index(plain: bool, random: &mut Random) -> Value {
    let text = if plain {
        PLAIN_NO_INDEX.choose(random)
    } else {
        NO_INDEX.choose(random)
    };
    serde_json::from_str(text.expect("one")).expect("JSON")
}

/// A group of texts that a stranger may send to a reader whose window is `front..end`, and mostly one that it takes.
fn group(front: &mut u64, end: &mut u64, kind: Kind, random: &mut Random) -> Value {
    const LAST: u64 = (1 << 53) - 1;
    let entry = |random: &mut Random| value(2, kind, random);
    let offset = match random.random_range(0..20) {
        0 => front.saturating_sub(1),
        1 => LAST - random.random_range(0..3),
        _ => (*front + random.random_range(0..4)).min(LAST),
    };
    let start = match random.random_range(0..12) {
        0 => offset.saturating_sub(1),
        1 => LAST - random.random_range(0..3),
        2..5 => (offset + random.random_range(0..4)).min(LAST),
        _ => offset,
    };
    let least = end.saturating_sub(start).min(5);
    let count = if random.random_bool(0.9) {
        least + random.random_range(0..3)
    } else {
        random.random_range(0..4)
    };
    let records: Value = (0..count).map(|_| entry(random)).collect();
    let mut header = json!({ "offset": offset, "records": records });
    if start != offset || random.random_bool(0.1) {
        header["start"] = json!(start);
    }
    (*front, *end) = (offset, offset.max(start + count));
    match random.random_range(0..40) {
        0 => header["offset"] = no_index(kind.plain, random),
        1 => header["start"] = no_index(kind.plain, random),
        2 => header["records"] = entry(random),
        3 => header["Offset"] = entry(random),
        4 => {
            let members = header.as_object_mut().expect("an object");
            members.remove(*["offset", "records"].choose(random).expect("one"));
        }
        5 if !kind.plain => header["start"] = Value::Null,
        6 if !kind.plain => {
            header = json!([offset, header.get("start"), header["records"]]);
            let elements = header.as_array_mut().expect("an array");
            match random.random_range(0..6) {
                0 => elements.push(Value::Null),
                1 => _ = elements.pop(),
                2 => _ = elements.remove(1),
                _ => {}
            }
        }
        7 => header = entry(random),
        _ => {}
    }
    let mut texts = vec![json!(text(&header, random))];
    for _ in 0..random.random_range(0..6) {
        let op = match random.random_range(0..40) {
            0 => json!({ "pop": no_index(kind.plain, random) }),
            1 => json!({ "push": entry(random), "pop": 1 }),
            2 => json!({ "Push": entry(random) }),
            3 => json!(["push", entry(random)]),
            4 => json!({ "pop": *end - *front + 1 }),
            5 => json!("push"),
            6 => entry(random),
            7..20 => {
                let count = random.random_range(0..3).min(*end - *front);
                *front += count;
                json!({ "pop": count })
            }
            _ => {
                *end += 1;
                json!({ "push": entry(random) })
            }
        };
        texts.push(json!(text(&op, random)));
    }
    json!(texts)
}

/// A script of a window or of a stream, as `json/tests/steps/window.rs` describes them.
pub fn window(plain: bool, random: &mut Random) -> Value {
    let kind = Kind { plain, nulls: 0.05 };
    if random.random_bool(0.1) {
        let mut count = |most| random.random_range(0..most);
        let (entries, texts) = (count(5), count(5));
        let entries: Value = (0..entries).map(|_| value(3, kind, random)).collect();
        let texts: Value = (0..texts)
            .map(|_| json!(text(&value(3, kind, random), random)))
            .collect();
        return json!(["stream", entries, texts]);
    }
    let most = [None, None, Some(1), Some(2), Some(5)];
    let most = most.choose(random).expect("one");
    let mut steps = Vec::new();
    for _ in 0..random.random_range(1..20) {
        steps.push(match random.random_range(0..24) {
            0 => json!(["restate"]),
            1 => json!(["reset"]),
            2 => json!(["lose push", value(2, kind, random)]),
            3 => json!(["lose pop", random.random_range(0..3)]),
            4 => json!(["pop", 9_007_199_254_740_991_u64]),
            5..11 => json!(["pop", random.random_range(0..4)]),
            _ => json!(["push", value(2, kind, random)]),
        });
    }
    let kept: Value = (0..random.random_range(1..6))
        .map(|_| *[0, 0, 1, 2, 5, 100].choose(random).expect("one"))
        .collect();
    let mut strangers = Vec::new();
    for _ in 0..random.random_range(0..3) {
        let (mut front, mut end) = (0, 0);
        let groups =
            (0..random.random_range(1..4)).map(|_| group(&mut front, &mut end, kind, random));
        strangers.push(groups.collect::<Value>());
    }
    json!([
        "window",
        random.random_bool(0.9),
        most,
        steps,
        kept,
        strangers
    ])
}
