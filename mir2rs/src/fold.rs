//! Writes the types and functions that are the same but for names only once.
//!
//! A generic function has an instance for each of its arguments, and most of them differ only in what their types and
//! callees are called. Two items are one if their text is the same, and if each name in the one is of the same item as
//! the name in its place in the other. LLVM merges some of these functions itself, but late, and none whose types only
//! have other names.

use crate::types::Result;
use std::collections::HashMap;

/// Around each name that may change, in what the emitter writes. No text of a program has it, since a string's bytes are
/// escaped.
const MARK: char = '\u{1}';

/// A name that [`Folded::text`] replaces.
pub fn name(plain: &str) -> String {
    format!("{MARK}{plain}{MARK}")
}

/// A type or a function.
pub struct Item {
    /// What [`name`] made of its name, or `None` if it has to keep its own.
    pub name: Option<String>,
    /// Which of the program's it is.
    pub doc: String,
    pub text: String,
}

/// The items that are left.
pub struct Folded {
    /// The new name for each.
    names: HashMap<String, String>,
    pub items: String,
}

/// The text between the names, and the names.
fn split(text: &str) -> (Vec<&str>, Vec<&str>) {
    let mut parts = (Vec::new(), Vec::new());
    for (index, part) in text.split(MARK).enumerate() {
        match index % 2 {
            0 => parts.0.push(part),
            _ => parts.1.push(part),
        }
    }
    parts
}

pub fn fold(items: &[Item]) -> Result<Folded> {
    let mut found = HashMap::new();
    for (index, item) in items.iter().enumerate() {
        if let Some(name) = &item.name {
            found.insert(name.trim_matches(MARK), index);
        }
    }
    // What each is without its names, and which items these are.
    let mut texts = HashMap::new();
    let mut shapes = Vec::new();
    for (index, item) in items.iter().enumerate() {
        let (text, names) = split(&item.text);
        // One that keeps its name is only ever itself.
        let own = item.name.is_none().then_some(index);
        let next = texts.len();
        let text = *texts.entry((text, own)).or_insert(next);
        let names: Result<Vec<usize>> = names
            .iter()
            .map(|it| {
                found
                    .get(it)
                    .copied()
                    .ok_or(format!("nothing is called {it}"))
            })
            .collect();
        shapes.push((text, names?));
    }

    // All start as one class. Each round splits those that have another text, or names of what a round before split, so
    // what no round splits does the same.
    let mut classes = vec![0; items.len()];
    let mut count = 1;
    loop {
        let mut numbers = HashMap::new();
        let mut next = Vec::new();
        for (text, names) in &shapes {
            let names: Vec<usize> = names
                .iter()
                .map(|&it| {
                    plant!(
                        classes[it],
                        "fold-names" => 0,
                        "fold-callees" => match items[it].text.starts_with("pub unsafe fn") {
                            true => 0,
                            false => classes[it],
                        },
                    )
                })
                .collect();
            let number = numbers.len();
            next.push(*numbers.entry((*text, names)).or_insert(number));
        }
        classes = next;
        if numbers.len() == count {
            break;
        }
        count = numbers.len();
    }

    // A class has the name of its first, and says what all of them are.
    let mut members: Vec<Vec<&Item>> = vec![Vec::new(); count];
    for (item, &class) in items.iter().zip(&classes) {
        members[class].push(item);
    }
    let mut folded = Folded {
        names: HashMap::new(),
        items: String::new(),
    };
    for class in &members {
        for item in class {
            if let (Some(own), Some(first)) = (&item.name, &class[0].name) {
                let [own, first] = [own, first].map(|it| it.trim_matches(MARK).to_string());
                folded.names.insert(own, first);
            }
        }
    }
    for class in &members {
        let docs: String = class.iter().map(|it| it.doc.as_str()).collect();
        let text = folded.text(&class[0].text)?;
        folded.items += &format!("{docs}{text}\n");
    }
    Ok(folded)
}

impl Folded {
    /// The text with the names that are left.
    pub fn text(&self, text: &str) -> Result<String> {
        let mut out = String::new();
        for (index, part) in text.split(MARK).enumerate() {
            out += match index % 2 {
                0 => part,
                _ => self
                    .names
                    .get(part)
                    .ok_or(format!("nothing is called {part}"))?,
            };
        }
        Ok(out)
    }
}
