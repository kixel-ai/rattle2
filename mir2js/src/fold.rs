//! Writes functions that do the same only once.
//!
//! The MIR has a copy of a generic function for each type, and many of those are one function once a value is its slots. Two are
//! the same if they have the same text up to the names of functions that are the same. So these names are all that can differ, and
//! it starts with all of one text in one class, and splits a class while two in there call functions of two classes.

use rattle_ir::plant;
use std::collections::HashMap;
use std::fmt::Write;
use std::ops::Range;

/// A function as it is written, if nothing else is the same.
pub struct Written {
    pub name: String,
    /// The function of the MIR that it is, for its comment.
    pub path: String,
    pub is_export: bool,
    /// All after its name.
    pub text: String,
}

/// Where a text has the name of one of these, outside of any string.
fn calls(text: &str, numbers: &HashMap<&str, usize>) -> Vec<(Range<usize>, usize)> {
    let bytes = text.as_bytes();
    let is_word = |it: u8| it.is_ascii_alphanumeric() || it == b'_' || it == b'$';
    let mut found = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        if bytes[at] == b'"' {
            at += 1;
            while at < bytes.len() && bytes[at] != b'"' {
                at += if bytes[at] == b'\\' { 2 } else { 1 };
            }
            at += 1;
        } else if is_word(bytes[at]) {
            let start = at;
            while at < bytes.len() && is_word(bytes[at]) {
                at += 1;
            }
            // A field of the runtime's isn't one of these.
            if start == 0 || bytes[start - 1] != b'.' {
                let number = numbers.get(&text[start..at]);
                found.extend(number.map(|it| (start..at, *it)));
            }
        } else {
            at += 1;
        }
    }
    found
}

/// The text of all these, and the name of each one's class. An export keeps its own function.
pub fn fold(functions: &[Written]) -> (String, HashMap<String, String>) {
    let numbers = functions.iter().enumerate();
    let numbers: HashMap<&str, usize> = numbers.map(|(at, it)| (&*it.name, at)).collect();
    let calls: Vec<_> = functions
        .iter()
        .map(|it| calls(&it.text, &numbers))
        .collect();

    // The class of each, by its text without those names.
    let mut texts = HashMap::new();
    let mut classes: Vec<usize> = Vec::new();
    for (it, calls) in functions.iter().zip(&calls) {
        let mut rest = String::with_capacity(it.text.len());
        let mut end = 0;
        for (range, _) in calls {
            rest += &it.text[end..range.start];
            rest.push('\0');
            end = range.end;
        }
        rest += &it.text[end..];
        let next = texts.len();
        classes.push(*texts.entry(rest).or_insert(next));
    }
    let mut count = texts.len();
    drop(texts);
    loop {
        let mut split = HashMap::new();
        let mut next = Vec::with_capacity(classes.len());
        for (own, calls) in classes.iter().zip(&calls) {
            let calls: Vec<usize> = calls.iter().map(|(_, it)| classes[*it]).collect();
            let number = split.len();
            next.push(*split.entry((*own, calls)).or_insert(number));
        }
        let is_done = plant!(split.len() == count, "js-fold" => true);
        if is_done {
            break;
        }
        count = split.len();
        classes = next;
    }

    // The function of each class: an export if there is one, as that is written anyway.
    let mut own: Vec<Option<usize>> = vec![None; count];
    let mut sizes = vec![0; count];
    for (at, (it, &class)) in functions.iter().zip(&classes).enumerate() {
        sizes[class] += 1;
        match own[class] {
            Some(first) if functions[first].is_export || !it.is_export => {}
            _ => own[class] = Some(at),
        }
    }
    let of = |at: usize| own[classes[at]].unwrap_or(at);
    let mut all = String::new();
    for (at, (it, calls)) in functions.iter().zip(&calls).enumerate() {
        if of(at) != at && !it.is_export {
            continue;
        }
        let more = match sizes[classes[at]] - 1 {
            0 => String::new(),
            more => format!(", and {more} more that do the same"),
        };
        let export = if it.is_export { "export " } else { "" };
        let path = it.path.replace("*/", "* /");
        let _ = write!(all, "/** `{path}`{more} */\n{export}function {}", it.name);
        let mut end = 0;
        for (range, called) in calls {
            all += &it.text[end..range.start];
            all += &functions[of(*called)].name;
            end = range.end;
        }
        all += &it.text[end..];
        all.push('\n');
    }
    let names = functions.iter().enumerate();
    let names = names.map(|(at, it)| (it.name.clone(), functions[of(at)].name.clone()));
    (all, names.collect())
}
