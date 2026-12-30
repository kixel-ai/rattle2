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

/// A text without its comments, which can name any file. A line's end stays, and so does the last byte of a `*/`, as no word goes on
/// after a comment.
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
fn externs(source: &[u8]) -> impl Iterator<Item = &[u8]> {
    let mut place = Place::Plain;
    source.iter().enumerate().filter_map(move |(i, &byte)| {
        let after = source.get(i.saturating_add(1)..)?;
        let plain = matches!(place, Place::Plain);
        place = place.next(byte, after);
        if !plain
            || byte != b'e'
            || i.checked_sub(1)
                .and_then(|i| source.get(i))
                .is_some_and(|b| is_letter(*b))
        {
            return None;
        }
        let mut rest = after.strip_prefix(b"xtern")?;
        if rest.first().is_some_and(|b| is_letter(*b)) {
            return None;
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
        Some(rest)
    })
}
