//! The functions of a crate, as `--only` names them, and which of them someone may have meant.

use alloc::borrow::ToOwned;
use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

#[cfg(test)]
mod test;

/// How many names a suggestion has at most.
const MOST: usize = 8;

/// The names of all functions in what Rattle's `bodies` step wrote of this crate.
///
/// That has each path, such as `slab::impl-Slab-T::get`, after its length in LEB128. Nothing rests on this but suggestions.
pub fn functions(bodies: &[u8], crate_name: &str) -> BTreeSet<String> {
    let start = format!("{crate_name}::");
    let mut found = BTreeSet::new();
    for (at, window) in bodies.windows(start.len()).enumerate() {
        if window != start.as_bytes() {
            continue;
        }
        let (before, text) = bodies.split_at(at);
        let path = lengths(before).into_iter().flatten().find_map(|length| {
            let path = str::from_utf8(text.get(..length)?).ok()?;
            let is_path = path.len() > start.len()
                && path
                    .bytes()
                    .all(|it| it.is_ascii_alphanumeric() || b"_:-".contains(&it));
            is_path.then_some(path)
        });
        let parts: Option<Vec<_>> = path.map(|it| it.split("::").skip(1).collect());
        if let Some(parts) = parts
            && parts.last().is_some_and(|it| is_function(it))
            && !parts.iter().any(|it| it.starts_with("closure-"))
        {
            found.insert(parts.join("-"));
        }
    }
    found
}

/// The length that these bytes end with, by two readings: with two bytes, and with one. The byte before a short one may look
/// like the first half of a long one, but no text of that length is a path then.
fn lengths(before: &[u8]) -> [Option<usize>; 2] {
    let (last, rest) = match before.split_last() {
        Some((last, rest)) if *last < 0x80 => (usize::from(*last), rest),
        _ => return [None, None],
    };
    let long = rest
        .last()
        .filter(|it| **it >= 0x80 && last > 0)
        .map(|it| usize::from(it & 0x7f) | (last << 7));
    [long, Some(last)]
}

/// Other items are types, constants, `impl-…` and what a function has inside, such as `string-0`.
fn is_function(name: &str) -> bool {
    name.starts_with(|it: char| it.is_ascii_lowercase() || it == '_') && !name.contains('-')
}

/// What someone may have meant by a prefix that no function has.
#[derive(Debug, PartialEq, Eq)]
pub struct Near {
    /// Prefixes that some function has, the likeliest first.
    pub prefixes: Vec<String>,
    /// How many more are as alike.
    pub more: usize,
    /// Whether they are alike, and not just all modules.
    pub is_close: bool,
}

/// The functions whose names have this inside, or else those that begin or are spelled most like it, or else all modules.
pub fn near(functions: &BTreeSet<String>, wanted: &str) -> Near {
    let plain = |it: &str| it.replace("::", "-").to_lowercase();
    let any = plain(wanted);
    // Someone who copied a path out of a goal has the crate's name before it, or the goal's behind it.
    let mut inside: Vec<&String> = functions
        .iter()
        .filter(|it| plain(it).contains(&any) || is_after(&any, &plain(it)))
        .collect();
    // `decode` is no `DecodeError` if something has just that.
    let is_exact = |it: &&String| it.contains(&wanted.replace("::", "-"));
    if inside.iter().any(is_exact) {
        inside.retain(is_exact);
    }
    let wanted = any;
    if inside.is_empty() {
        let last = wanted.rsplit('-').next().unwrap_or(&wanted);
        let distance = |it: &String| {
            let it = plain(it);
            edits(it.rsplit('-').next().unwrap_or(&it), last)
        };
        let closest = functions.iter().map(distance).min();
        // A third of its letters may be wrong.
        if let Some(closest) = closest.filter(|it| it.saturating_mul(3) <= last.chars().count()) {
            inside = functions
                .iter()
                .filter(|it| distance(it) == closest)
                .collect();
        }
    }
    let mut prefixes: Vec<String> = inside.into_iter().cloned().collect();
    prefixes.sort_by_key(String::len);
    let is_close = !prefixes.is_empty();
    // The start that so many share can be tried as one.
    if prefixes.len() > MOST
        && let Some(shared) = shared_start(&prefixes).filter(|it| plain(it).contains(&wanted))
    {
        prefixes.insert(0, shared);
    }
    if prefixes.is_empty() {
        // It could be anywhere, so the first parts of all names.
        let modules: BTreeSet<_> = functions
            .iter()
            .filter_map(|it| it.split('-').next())
            .collect();
        prefixes = modules.into_iter().map(ToOwned::to_owned).collect();
    }
    let more = prefixes.len().saturating_sub(MOST);
    prefixes.truncate(MOST);
    Near {
        prefixes,
        more,
        is_close,
    }
}

/// How all of these start.
fn shared_start(names: &[String]) -> Option<String> {
    let (first, rest) = names.split_first()?;
    let shared = first.char_indices().map(|it| it.0).rev();
    let mut shared = shared.filter_map(|it| first.get(..it));
    let shared = shared.find(|start| rest.iter().all(|it| it.starts_with(start)))?;
    Some(shared.to_owned())
}

/// Whether this is the function's name with something around it.
fn is_after(wanted: &str, function: &str) -> bool {
    // A short one, such as `new`, is inside of too much.
    let around = wanted
        .split_once(function)
        .filter(|_| function.contains('-'));
    around.is_some_and(|(before, after)| {
        (before.is_empty() || before.ends_with('-')) && (after.is_empty() || after.starts_with('-'))
    })
}

/// How many letters to add, delete or replace to make one of the other.
fn edits(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (index, x) in a.chars().enumerate() {
        let mut left = index.saturating_add(1);
        let mut next = [left].to_vec();
        for (pair, y) in row.windows(2).zip(&b) {
            if let [corner, above] = pair {
                left = corner
                    .saturating_add(usize::from(x != *y))
                    .min(above.saturating_add(1))
                    .min(left.saturating_add(1));
                next.push(left);
            }
        }
        row = next;
    }
    row.last().copied().unwrap_or_default()
}
