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
