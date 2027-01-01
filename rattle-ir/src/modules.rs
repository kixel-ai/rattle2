//! What the sources of a crate say of it: which of them only its program has, when it is a library too, and whether they declare
//! functions that the crate has no proof of.
//!
//! Both go by bytes, as Rattle's names and spaces are ASCII.

use std::collections::{BTreeMap, BTreeSet};

#[cfg(test)]
mod test;

/// Whether Rattle reads this file of a crate only for `--tests`, by its path in the crate's folder.
///
/// As in Rattle's `prover::is_for_tests`, a part of the path is `ForTests`, without an `.antt` that ends the last one. Rattle asks
/// that only of proofs, so a module in `src/` can have that name.
pub fn is_for_tests(path: &str) -> bool {
    let path = path.strip_suffix(".antt").unwrap_or(path);
    !path.starts_with("src/") && path.split('/').any(|it| it == "ForTests")
}

/// Those of these files that nothing in the library names, by their paths in the crate's folder, which start with `src/`.
///
/// It takes too few, as it goes by names alone. If it ever took one too many, the library wouldn't compile without it.
pub fn of_program(files: &BTreeMap<String, Vec<u8>>) -> BTreeSet<String> {
    let mut left: BTreeMap<_, _> = files.iter().filter(|it| it.0.ends_with(".rt")).collect();
    let root = "src/lib.rt".to_owned();
    let (Some(library), true) = (left.remove(&root), files.contains_key("src/main.rt")) else {
        return BTreeSet::new();
    };
    let mut reached = Vec::from([library]);
    while let Some(text) = reached.pop() {
        let text = &code(text);
        let modules: BTreeSet<_> = words(text)
            .zip(words(text).skip(1))
            .filter(|it| it.0 == b"mod")
            .map(|it| it.1)
            .collect();
        left.retain(|path, own| {
            let mut parts = path.strip_suffix(".rt").unwrap_or(path).rsplit('/');
            let name = match parts.next() {
                Some("mod") => parts.next(),
                it => it,
            };
            // `#[path]` and `include!` have the name of the file.
            let file = path.rsplit('/').next().unwrap_or(path);
            let is_named =
                name.is_some_and(|it| modules.contains(it.as_bytes())) || has(text, file);
            if is_named {
                reached.push(*own);
            }
            !is_named
        });
    }
    left.into_keys().cloned().collect()
}

/// Where a text is after a byte.
#[derive(Clone, Copy)]
enum Place {
    /// In none of the others.
    Plain,
    /// After a `//`, up to the end of the line.
    Line,
    /// Between the two bytes of a `/*` or a `*/`, after which so many comments are open.
    Second(usize),
    /// In so many comments, one in the other.
    Block(usize),
    /// In a string or a character, which this byte ends.
    Quoted(u8),
    /// The same, after a `\`.
    Escaped(u8),
    /// Before the first quote of a raw string with so many `#`.
    Opening(usize),
    /// In that string.
    Raw(usize),
}

impl Place {
    /// Where the text is after this byte, which the rest comes after. These are the rules of Rattle's own lexer. A clause counts as
    /// code too, though that is AnTT, so a quote in an AnTT comment can hide where a string starts.
    fn next(self, first: u8, rest: &[u8]) -> Self {
        let second = rest.first();
        match (self, first) {
            (Place::Plain, b'/') if second == Some(&b'/') => Place::Line,
            (Place::Plain, b'/') if second == Some(&b'*') => Place::Second(1),
            (Place::Plain, b'"') => Place::Quoted(first),
            (Place::Plain, b'\'') if is_character(rest) => Place::Quoted(first),
            (Place::Plain, b'r') if rest.get(hashes(rest)) == Some(&b'"') => {
                Place::Opening(hashes(rest))
            }
            (Place::Line, b'\n') | (Place::Second(0), _) => Place::Plain,
            (Place::Second(depth), _) => Place::Block(depth),
            (Place::Block(depth), b'/') if second == Some(&b'*') => {
                Place::Second(depth.saturating_add(1))
            }
            (Place::Block(depth), b'*') if second == Some(&b'/') => {
                Place::Second(depth.saturating_sub(1))
            }
            (Place::Quoted(quote), b'\\') => Place::Escaped(quote),
            (Place::Quoted(quote), _) if first == quote => Place::Plain,
            (Place::Escaped(quote), _) => Place::Quoted(quote),
            (Place::Opening(count), b'"') => Place::Raw(count),
            (Place::Raw(count), b'"') if hashes(rest) >= count => Place::Plain,
            (it, _) => it,
        }
    }

    fn is_comment(self) -> bool {
        matches!(self, Place::Line | Place::Second(_) | Place::Block(_))
    }
}

/// A text without its Rust comments, matching Rattle's module scanner. Line endings remain, and other bytes outside comments are copied unchanged.
fn code(text: &[u8]) -> Vec<u8> {
    let (mut out, mut place, mut rest) = (Vec::new(), Place::Plain, text);
    while let Some((first, after)) = rest.split_first() {
        place = place.next(*first, after);
        if !place.is_comment() {
            out.push(*first);
        }
        rest = after;
    }
    out
}

/// A text without Rust and AnTT comments for scanning foreign declarations. AnTT comments are recognized only after a clause keyword. Line ends and a separating space stay so adjacent words do not join.
fn code_with_clauses(text: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(text.len());
    let mut place = Place::Plain;
    let mut at = 0;
    let mut clause_depth = 0usize;
    let mut antt_line = false;
    let mut antt_block = 0usize;
    let mut word = Vec::new();
    let mut clause_candidate = 0u8;
    while at < text.len() {
        let first = text[at];
        let after = &text[at + 1..];
        if antt_line {
            if first == b'\n' {
                out.push(first);
                antt_line = false;
            }
            at += 1;
            continue;
        }
        if antt_block != 0 {
            if text[at..].starts_with(b"{-") {
                antt_block += 1;
                at += 2;
            } else if text[at..].starts_with(b"-}") {
                antt_block -= 1;
                at += 2;
            } else {
                if first == b'\n' {
                    out.push(first);
                }
                at += 1;
            }
            continue;
        }
        let plain = matches!(place, Place::Plain);
        if plain && clause_depth != 0 {
            if text[at..].starts_with(b"--") {
                antt_line = true;
                at += 2;
                continue;
            }
            if text[at..].starts_with(b"{-") {
                antt_block = 1;
                at += 2;
                continue;
            }
        }
        if plain {
            if first.is_ascii_alphanumeric() || first == b'_' {
                word.push(first);
            } else {
                if !word.is_empty() {
                    let is_clause = matches!(
                        word.as_slice(),
                        b"requires" | b"ensures" | b"invariant" | b"decreases"
                    );
                    clause_candidate = match clause_candidate {
                        1 | 2 => 3,
                        _ if is_clause => 1,
                        _ => 0,
                    };
                    word.clear();
                }
                let rust_comment = first == b'/' && matches!(after.first(), Some(b'/' | b'*'));
                if first == b'{' && clause_candidate != 0 {
                    clause_depth = 1;
                    clause_candidate = 0;
                } else if clause_depth != 0 && first == b'{' {
                    clause_depth += 1;
                } else if clause_depth != 0 && first == b'}' {
                    clause_depth -= 1;
                } else if first == b'*' && clause_candidate == 1 {
                    clause_candidate = 2;
                } else if !first.is_ascii_whitespace() && !rust_comment {
                    clause_candidate = 0;
                }
            }
        }
        let previous = place;
        place = place.next(first, after);
        if !place.is_comment() {
            out.push(if matches!(previous, Place::Second(0)) {
                b' '
            } else {
                first
            });
        }
        at += 1;
    }
    out
}

/// Whether what comes after a `'` makes that a character and no lifetime.
fn is_character(rest: &[u8]) -> bool {
    let len = match rest.first() {
        Some(b'\\') => return true,
        Some(0xf0..) => 4,
        Some(0xe0..) => 3,
        Some(0x80..) => 2,
        _ => 1,
    };
    rest.get(len) == Some(&b'\'')
}

/// How many `#` a text starts with.
fn hashes(text: &[u8]) -> usize {
    text.iter().take_while(|it| **it == b'#').count()
}

fn words(text: &[u8]) -> impl Iterator<Item = &[u8]> {
    text.split(|it| !is_letter(*it)).filter(|it| !it.is_empty())
}

fn has(text: &[u8], name: &str) -> bool {
    text.windows(name.len()).any(|it| it == name.as_bytes())
}

fn is_letter(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}

/// Whether the source declares a foreign function, including one implemented by another Rattle crate.
pub fn declares_foreign(source: &[u8]) -> bool {
    externs(source).next().is_some()
}

/// Library standing agrees with the runner's conservative scan, even in comments and literals.
pub fn may_declare_foreign(source: &[u8]) -> bool {
    words(source).any(|word| word == b"extern")
}

/// Only the Rattle ABI can be satisfied by the program's own bodies.
pub fn needs_image(source: &[u8]) -> bool {
    externs(source).any(|rest| !rest.starts_with(b"\"Rattle\""))
}

/// The first token after each keyword. Keep the ABI literal intact, including when comments precede it.
fn externs(source: &[u8]) -> impl Iterator<Item = Vec<u8>> {
    let source = code_with_clauses(source);
    let mut found = Vec::new();
    let mut place = Place::Plain;
    for (i, &byte) in source.iter().enumerate() {
        let Some(after) = source.get(i.saturating_add(1)..) else {
            continue;
        };
        let plain = matches!(place, Place::Plain);
        place = place.next(byte, after);
        if !plain
            || byte != b'e'
            || i.checked_sub(1)
                .and_then(|i| source.get(i))
                .is_some_and(|b| is_letter(*b))
        {
            continue;
        }
        let Some(mut rest) = after.strip_prefix(b"xtern") else {
            continue;
        };
        if rest.first().is_some_and(|b| is_letter(*b)) {
            continue;
        }
        let mut at = Place::Plain;
        while let Some((&first, tail)) = rest.split_first() {
            let next = at.next(first, tail);
            if matches!(at, Place::Plain) && !next.is_comment() && !first.is_ascii_whitespace() {
                break;
            }
            at = next;
            rest = tail;
        }
        found.push(rest.to_vec());
    }
    found.into_iter()
}
