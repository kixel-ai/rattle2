//! What a text says, beside what the `toml` crate reads.

use crate::answer::Answer;
use crate::simulate::Random;
use crate::{Seen, check, manifests, root};
use std::collections::BTreeSet;
use toml::{Table, Value};

/// Why `rattle/snek_toml` refuses a text, by the numbers in its `replay.rt`.
const WHY: [&str; 16] = [
    "literal",
    "multiline",
    "escape",
    "inline",
    "dotted",
    "value",
    "item",
    "control",
    "stray",
    "encoding",
    "unclosed",
    "start",
    "equals",
    "name",
    "comma",
    "much",
];

/// The first of those are what TOML has and a `snek.toml` may not.
const ONLY_OURS: usize = 8;

enum What {
    Table(Vec<String>),
    Item(Vec<String>),
    Set(String, Value),
}

fn value(answer: &mut Answer) -> Value {
    match answer.byte() {
        0 => Value::String(answer.text()),
        1 => Value::Integer(answer.number().try_into().expect("under 2 ^ 63")),
        2 => Value::Boolean(answer.byte() == 1),
        3 => answer.list(Answer::text).into(),
        _ => answer.list(|it| it.list(Answer::text)).into(),
    }
}

/// The lines, or the line of what is refused and why.
fn read(text: &[u8]) -> Result<Vec<What>, (u64, usize)> {
    let mut answer = Answer(snek_toml::replay(text).into_iter());
    if answer.byte() == 0 {
        let (line, why) = (answer.number(), answer.byte().into());
        answer.byte();
        assert_eq!(answer.0.next(), None);
        return Err((line, why));
    }
    let mut lines = Vec::new();
    let mut before = 0;
    while answer.0.len() > 0 {
        let number = answer.number();
        assert!(number > before, "one thing for each line");
        before = number;
        lines.push(match answer.byte() {
            0 => What::Table(answer.list(Answer::text)),
            1 => What::Item(answer.list(Answer::text)),
            _ => What::Set(answer.text(), value(&mut answer)),
        });
    }
    Ok(lines)
}

/// The table that these lines come to, if none says again what another did.
fn table(lines: Vec<What>) -> Option<Table> {
    /// The table there, in the last of each list of tables, and its place, with the numbers in those.
    fn at<'a>(
        mut table: &'a mut Table,
        names: &[String],
        place: &mut Vec<String>,
    ) -> Option<&'a mut Table> {
        for name in names {
            place.push(name.clone());
            let next = table
                .entry(name.clone())
                .or_insert_with(|| Value::Table(Table::new()));
            table = match next {
                Value::Table(it) => it,
                Value::Array(it) => {
                    place.push(it.len().to_string());
                    it.last_mut()?.as_table_mut()?
                }
                _ => return None,
            };
        }
        Some(table)
    }
    let mut whole = Table::new();
    let (mut seen, mut lists) = (BTreeSet::new(), BTreeSet::new());
    let mut now = Vec::new();
    for line in lines {
        match line {
            What::Table(names) => {
                let mut place = Vec::new();
                let (last, before) = names.split_last()?;
                at(&mut whole, before, &mut place)?;
                place.push(last.clone());
                let is_list = lists.contains(&place);
                at(&mut whole, &names, &mut Vec::new())?;
                if is_list || !seen.insert(place) {
                    return None;
                }
                now = names;
            }
            What::Item(names) => {
                let mut place = Vec::new();
                let (last, before) = names.split_last()?;
                let table = at(&mut whole, before, &mut place)?;
                place.push(last.clone());
                if let Some(it) = table.get_mut(last) {
                    if !lists.contains(&place) {
                        return None;
                    }
                    it.as_array_mut()?.push(Table::new().into());
                } else {
                    table.insert(last.clone(), Value::Array([Table::new().into()].into()));
                    lists.insert(place);
                }
                now = names;
            }
            What::Set(key, value) => {
                let table = at(&mut whole, &now, &mut Vec::new())?;
                if table.insert(key, value).is_some() {
                    return None;
                }
            }
        }
    }
    Some(whole)
}

/// What Rust's reader says, or the line of what it refuses.
fn rust(text: &[u8]) -> Result<Table, Option<u64>> {
    let text = str::from_utf8(text).map_err(|_| None)?;
    toml::from_str(text).map_err(|it| {
        let end = it.span().map_or(0, |it| it.start);
        Some(
            text.as_bytes()[..end]
                .iter()
                .filter(|it| **it == b'\n')
                .count() as u64
                + 1,
        )
    })
}

/// It is that line which is refused: the text can stop before it, or in a list, and is refused for the same if it stops after it.
fn is_first(text: &[u8], line: u64, why: usize) {
    let shown = String::from_utf8_lossy(text);
    let mut starts = text.split_inclusive(|it| *it == b'\n').scan(0, |at, part| {
        let start = *at;
        *at += part.len();
        Some((start, *at))
    });
    let (start, end) = starts
        .nth(usize::try_from(line).expect("a line") - 1)
        .unwrap_or((text.len(), text.len()));
    assert_eq!(read(&text[..end]).err(), Some((line, why)), "{shown}");
    if let Err((_, before)) = read(&text[..start]) {
        assert_eq!(WHY[before], "unclosed", "{shown}");
    }
}

fn compare(text: &[u8], seen: &mut Seen) {
    let shown = String::from_utf8_lossy(text);
    let theirs = rust(text);
    let name = match read(text) {
        Ok(lines) => match table(lines) {
            Some(ours) => {
                assert_eq!(theirs, Ok(ours), "{shown}");
                "read"
            }
            None => {
                assert!(theirs.is_err(), "{shown}");
                "twice"
            }
        },
        Err((line, why)) => {
            if str::from_utf8(text).is_ok() {
                is_first(text, line, why);
            }
            // The other points at where it gave up, which may be the line before or after.
            if theirs == Err(Some(line)) {
                *seen.entry("same line").or_default() += 1;
            }
            if theirs.is_ok() {
                assert!(why < ONLY_OURS, "{}: {shown}", WHY[why]);
                *seen.entry("only theirs").or_default() += 1;
            }
            WHY[why]
        }
    };
    *seen.entry(name).or_default() += 1;
}

#[test]
fn both_read_our_manifests_the_same() {
    let mut seen = Seen::new();
    compare(
        &std::fs::read(root().join("snek.toml")).expect("the root's"),
        &mut seen,
    );
    for (_, text) in manifests() {
        compare(text.as_bytes(), &mut seen);
    }
    assert_eq!(seen.len(), 1, "{seen:?}");
    check(&seen, &[("read", 180)]);
}

/// TOML that a `snek.toml` may not have is refused for what it is, and not as if it were none.
#[test]
fn what_only_rust_takes_is_named() {
    for (value, why) in [
        ("'b'", "literal"),
        ("\"\"\"b\"\"\"", "multiline"),
        ("\"\\n\"", "escape"),
        ("{ b = 1 }", "inline"),
        ("1.5", "value"),
        ("+1", "value"),
        ("0x1", "value"),
        ("1_0", "value"),
        ("2026-01-01", "value"),
        ("[1]", "item"),
        ("[[\"b\"], \"c\"]", "item"),
        ("[\"b\", [\"c\"]]", "item"),
        ("[[[]]]", "item"),
    ] {
        let mut seen = Seen::new();
        compare(format!("a = {value}\n").as_bytes(), &mut seen);
        check(&seen, &[(why, 1), ("only theirs", 1)]);
    }
    let mut seen = Seen::new();
    compare(b"a.b = 1\n", &mut seen);
    compare(b"a = 1\r\n", &mut seen);
    check(&seen, &[("dotted", 1), ("control", 1), ("only theirs", 2)]);
}

/// Bytes that mean something, and some that don't.
const PARTS: [&str; 48] = [
    "a", "b", "rs", "_", "-", "7", "0", "1", "true", "false", "\"a\"", "\"\"", "\"", "\"a.b\"",
    "\"é\"", "'", "\\", "[", "]", "[[", "]]", "[", "]", ",", ",", "=", "=", "=", ".", "{", "}",
    " ", " ", "\t", "\n", "\n", "\n", "\r", "\r\n", "#", "# a\n", "+", "e", "é", "\u{1}", "\u{7f}",
    "[a]\n", "a = 1\n",
];

#[test]
fn both_read_random_texts_the_same() {
    let mut random = Random(1);
    let mut seen = Seen::new();
    for _ in 0..300_000 {
        let length = 1 + random.below(12);
        let mut text: Vec<u8> = Vec::new();
        for _ in 0..length {
            text.extend(PARTS[random.below(PARTS.len())].bytes());
        }
        if random.below(50) == 0 {
            let at = random.below(text.len());
            text[at] = random.below(256) as u8;
        }
        compare(&text, &mut seen);
    }
    check(
        &seen,
        &[
            ("comma", 10),
            ("control", 20_000),
            ("dotted", 1_000),
            ("encoding", 8),
            ("equals", 30_000),
            ("escape", 250),
            ("inline", 10_000),
            ("item", 150),
            ("literal", 5_000),
            ("much", 400),
            ("multiline", 400),
            ("name", 7_000),
            ("only theirs", 500),
            ("read", 4_000),
            ("same line", 100_000),
            ("start", 30_000),
            ("stray", 10_000),
            ("twice", 20),
            ("unclosed", 3_000),
            ("value", 7_000),
        ],
    );
}

/// A `snek.toml`, or a line that may be in one.
fn line(random: &mut Random) -> String {
    let names = ["a", "b", "rs", "\"a\"", "\"moq.net\"", "c-d"];
    let values = [
        "\"\"",
        "\"a\"",
        "1",
        "0",
        "true",
        "[]",
        "[\"a\"]",
        "[ \"a\", \"b\", ]",
        "[[\"a\", \"b\"], []]",
        "[\n\"a\"\n,# ]\n]",
        "[[\"a\"\n,]\n,]",
        "{}",
        "'a'",
        "1.0",
    ];
    let mut name = || names[random.below(names.len())];
    let (one, two) = (name(), name());
    let value = values[random.below(values.len())];
    match random.below(8) {
        0 => format!("[{one}]"),
        1 => format!("[{one}.{two}]"),
        2 => format!("[[{one}]]"),
        3 => format!("[[ {one} . {two} ]] # {value}"),
        4 => String::new(),
        _ => format!("{one} = {value}"),
    }
}

#[test]
fn both_read_random_manifests_the_same() {
    let mut random = Random(2);
    let mut seen = Seen::new();
    for _ in 0..200_000 {
        let lines: Vec<_> = (0..random.below(7)).map(|_| line(&mut random)).collect();
        compare(lines.join("\n").as_bytes(), &mut seen);
    }
    check(
        &seen,
        &[
            ("equals", 2_000),
            ("inline", 6_000),
            ("literal", 6_000),
            ("only theirs", 10_000),
            ("read", 60_000),
            ("same line", 5_000),
            ("start", 2_000),
            ("twice", 14_000),
            ("value", 6_000),
        ],
    );
}

#[test]
fn both_read_damaged_manifests_the_same() {
    let mut random = Random(3);
    let mut seen = Seen::new();
    let mut texts: Vec<_> = manifests()
        .into_iter()
        .map(|it| it.1.into_bytes())
        .collect();
    texts.push(std::fs::read(root().join("snek.toml")).expect("the root's"));
    for text in &texts {
        for _ in 0..40 {
            let mut text = text.clone();
            for _ in 0..1 + random.below(2) {
                if text.is_empty() {
                    continue;
                }
                let (at, end) = (random.below(text.len()), random.below(text.len()));
                match random.below(5) {
                    0 => text.truncate(at + 1),
                    1 => drop(text.remove(at)),
                    2 => text[at] = random.below(256) as u8,
                    3 => {
                        let part = PARTS[random.below(PARTS.len())].bytes();
                        text.splice(at..at, part);
                    }
                    // Lines that are there twice.
                    _ => {
                        let part = text[at.min(end)..at.max(end)].to_vec();
                        text.splice(at..at, part);
                    }
                }
            }
            compare(&text, &mut seen);
        }
    }
    check(
        &seen,
        &[
            ("comma", 30),
            ("control", 200),
            ("dotted", 8),
            ("encoding", 200),
            ("equals", 300),
            ("escape", 10),
            ("inline", 10),
            ("item", 250),
            ("literal", 10),
            ("much", 150),
            ("name", 60),
            ("only theirs", 5),
            ("read", 1_200),
            ("same line", 1_700),
            ("start", 10),
            ("stray", 180),
            ("twice", 60),
            ("unclosed", 800),
            ("value", 100),
        ],
    );
}
