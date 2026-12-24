//! The lock of a library: what it exported when someone last wrote its `api.json`, and what a change of it would break.
//!
//! It keeps the whole [`Api`] but for the docs, so that any language's names can be made of it again. C is compared by its
//! declarations, as a change of one item can change another's: when a function first returns a borrow of an object, that
//! object's own `_ref` functions go.

use crate::abi::Abi;
use crate::header::outline;
use crate::ir::Api;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The number of the rules that make a C ABI of an [`Api`]. Count it up when the same `Api` gets another ABI.
pub const RULES: u32 = 1;

/// The name of the file, next to the crate's `snek.toml`.
pub const FILE: &str = "api.json";

#[derive(Serialize, Deserialize)]
pub struct Lock {
    /// What every C name starts with.
    library: String,
    rules: u32,
    api: Api,
}

impl Lock {
    pub fn new(api: &Api, library: &str) -> Self {
        Self {
            library: library.to_string(),
            rules: RULES,
            api: api.without_docs(),
        }
    }

    pub fn read(text: &str) -> Result<Self, String> {
        serde_json::from_str(text).map_err(|error| format!("{FILE}: {error}"))
    }

    /// The file's text, with a line for each item, so that a review can read a change.
    pub fn text(&self) -> Result<String, String> {
        let api = &self.api;
        let lists = [
            ("crates", lines(&api.crates)?),
            ("records", lines(&api.records)?),
            ("enums", lines(&api.enums)?),
            ("objects", lines(&api.objects)?),
            ("functions", lines(&api.functions)?),
        ];
        let lists: Vec<String> = (lists.iter())
            .map(|(name, items)| format!("\"{name}\":[{items}]"))
            .collect();
        Ok(format!(
            "{{\"library\":{:?},\"rules\":{},\"api\":{{\n{}\n}}}}\n",
            self.library,
            self.rules,
            lists.join(",\n")
        ))
    }

    /// Each thing that a caller of this library loses if it becomes `now`.
    pub fn breaks(&self, now: &Lock) -> Result<Vec<String>, String> {
        if self.rules != now.rules {
            let (old, new) = (self.rules, now.rules);
            return Ok(vec![format!(
                "the C ABI of everything: its rules were {old} and are {new}"
            )]);
        }
        let (old, new) = (self.declared()?, now.declared()?);
        let mut breaks: Vec<String> = (old.iter())
            .filter_map(|(name, declared)| match new.get(name) {
                None => Some(format!("`{name}` is gone")),
                Some(it) if it != declared => {
                    Some(format!("`{name}` was\n{declared}\nand is\n{it}"))
                }
                Some(_) => None,
            })
            .collect();
        // What C's declarations don't show: from which threads a handle can be used.
        for old in &self.api.objects {
            let Some(new) = now.api.objects.iter().find(|it| it.path == old.path) else {
                continue;
            };
            let name = old.path.join("::");
            for (was, is, what) in [(old.send, new.send, "Send"), (old.sync, new.sync, "Sync")] {
                if was && !is {
                    breaks.push(format!("`{name}` isn't `{what}` anymore"));
                }
            }
        }
        Ok(breaks)
    }

    /// Each declaration of C, by the name that it declares.
    fn declared(&self) -> Result<BTreeMap<String, String>, String> {
        let outline = outline(&Abi::new(&self.api, &self.library)?);
        let mut all = BTreeMap::new();
        for it in outline.split("\n\n") {
            all.insert(declares(it).to_string(), it.trim_end().to_string());
        }
        Ok(all)
    }
}

fn lines<T: Serialize>(items: &[T]) -> Result<String, String> {
    let items: Result<Vec<String>, _> = (items.iter())
        .map(|it| serde_json::to_string(it).map(|it| format!("\n  {it}")))
        .collect();
    Ok(items.map_err(|error| error.to_string())?.join(","))
}

/// The name that a C declaration declares: a function's is before its parameters, and a type's comes last.
fn declares(declaration: &str) -> &str {
    let word = |it: char| !it.is_ascii_alphanumeric() && it != '_';
    let head = match declaration.starts_with("typedef") {
        true => declaration.trim_end().trim_end_matches(';'),
        false => declaration.split('(').next().unwrap_or(declaration),
    };
    head.rsplit(word).next().unwrap_or(head)
}

#[cfg(test)]
mod test;
