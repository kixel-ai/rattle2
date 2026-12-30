//! The lock of a library: what it exported when someone last wrote its `api.json`, and what a change of it would break.
//!
//! It keeps the whole [`Api`] but for the docs, so that any language's names can be made of it again. C is compared by its
//! declarations. The types are compared too, as some differ and are the same in C: a null handle may be the
//! `None` of an `Option` or a mistake, and a `&mut T` leaves a handle to its caller where a `T` takes it.

use crate::abi::Abi;
use crate::header::outline;
use crate::ir::{Api, Field, Type};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

/// The number of the rules that make a C ABI of an [`Api`]. Count it up when the same `Api` gets another ABI.
pub const RULES: u32 = 4;

/// The name of the file, next to the crate's `snek.toml`.
pub const FILE: &str = "api.json";

#[derive(Serialize, Deserialize)]
pub struct Lock {
    /// What every C name starts with.
    library: String,
    rules: u32,
    api: Api,
}

/// The lock differences used by release gating.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Changes {
    pub breaks: Vec<String>,
    pub additions: Vec<String>,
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
        let mut lists = vec![
            (
                "may_panic",
                lines(&api.may_panic.iter().collect::<Vec<_>>())?,
            ),
            ("crates", lines(&api.crates)?),
            ("records", lines(&api.records)?),
            ("enums", lines(&api.enums)?),
            ("objects", lines(&api.objects)?),
            ("functions", lines(&api.functions)?),
        ];
        if !api.async_functions.is_empty() {
            lists.push(("async_functions", lines(&api.async_functions)?));
        }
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
        Ok(self.changes(now)?.breaks)
    }

    /// Compare the old lock with the current one, reporting both incompatible changes and
    /// compatible declarations added by the current library.
    pub fn changes(&self, now: &Lock) -> Result<Changes, String> {
        if self.rules != now.rules {
            return Ok(Changes {
                breaks: vec![format!(
                    "the C ABI of everything: its rules were {} and are {}",
                    self.rules, now.rules
                )],
                additions: Vec::new(),
            });
        }
        let (old, new) = (self.declared()?, now.declared()?);
        let breaks: Vec<String> = old
            .iter()
            .filter_map(|(name, declared)| match new.get(name) {
                None => Some(format!("`{name}` is gone")),
                Some(it) if it != declared => {
                    Some(format!("`{name}` was\n{declared}\nand is\n{it}"))
                }
                Some(_) => None,
            })
            .collect();
        let additions: Vec<String> = new
            .keys()
            .filter(|name| !old.contains_key(*name))
            .map(|name| format!("`{name}` was added"))
            .collect();
        let (old, new) = (shapes(&self.api)?, shapes(&now.api)?);
        let mut breaks = breaks;
        for (name, was) in &old {
            if let Some(is) = new.get(name).filter(|it| *it != was) {
                breaks.push(format!("`{name}` had the types\n{was}\nand has\n{is}"));
            }
        }
        for path in now.api.may_panic.difference(&self.api.may_panic) {
            if self.api.all().any(|(_, f)| f.path == *path) {
                breaks.push(format!("`{}` may now panic", path.join("::")));
            }
        }
        // And whether two calls can use a handle at once.
        for old in self.api.objects.iter().filter(|it| it.sync) {
            let new = now.api.objects.iter().find(|it| it.path == old.path);
            if new.is_some_and(|it| !it.sync) {
                breaks.push(format!("`{}` isn't `Sync` anymore", old.path.join("::")));
            }
        }
        Ok(Changes { breaks, additions })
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

/// The types of each item, by its path: of what a function gets and gives, with what that borrows, and of a value's fields. A
/// binding made anew reads the facts of a function anew, and C has no names of parameters.
fn shapes(api: &Api) -> Result<BTreeMap<String, Value>, String> {
    let mut all = BTreeMap::new();
    let mut add = |path: &[String], shape: Value| all.insert(path.join("::"), named(shape, api));
    for (_, it) in api.all() {
        let params: Vec<&Type> = it.params.iter().map(|it| &it.ty).collect();
        let shape = json(&(it.receiver, params, &it.ok, &it.err, it.holds, &it.loans))?;
        add(&it.path, shape);
    }
    for it in &api.async_functions {
        let function = &it.function;
        let params: Vec<&Type> = function.params.iter().map(|param| &param.ty).collect();
        let shape = json(&(
            function.receiver,
            params,
            &function.ok,
            &function.err,
            function.holds,
            &function.loans,
            &it.callback,
        ))?;
        let mut path = function.path.clone();
        path.push("async".into());
        add(&path, shape);
    }
    let types = |fields: &[Field]| fields.iter().map(|it| json(&it.ty)).collect();
    for it in &api.records {
        add(&it.path, types(&it.fields)?);
    }
    for it in &api.enums {
        let variants: Result<Vec<Value>, _> =
            it.variants.iter().map(|it| types(&it.fields)).collect();
        add(&it.path, Value::Array(variants?));
    }
    Ok(all)
}

/// The same with the path of each type in place of its number, which another type may have in another version.
fn named(shape: Value, api: &Api) -> Value {
    let path = |kind: &str, at: usize| match kind {
        "Object" | "Slice" => api.objects.get(at).map(|it| it.path.join("::")),
        "Record" => api.records.get(at).map(|it| it.path.join("::")),
        "Enum" => api.enums.get(at).map(|it| it.path.join("::")),
        _ => None,
    };
    match shape {
        Value::Array(items) => items.into_iter().map(|it| named(it, api)).collect(),
        Value::Object(items) => (items.into_iter())
            .map(|(kind, it)| {
                let at = it.as_u64().and_then(|it| usize::try_from(it).ok());
                let path = at.and_then(|at| path(&kind, at));
                let it = path.map_or_else(|| named(it, api), Value::String);
                (kind, it)
            })
            .collect(),
        it => it,
    }
}

fn json<T: Serialize>(it: &T) -> Result<Value, String> {
    serde_json::to_value(it).map_err(|error| error.to_string())
}

fn lines<T: Serialize>(items: &[T]) -> Result<String, String> {
    let items: Result<Vec<String>, _> = (items.iter())
        .map(|it| serde_json::to_string(it).map(|it| format!("\n  {it}")))
        .collect();
    Ok(items.map_err(|error| error.to_string())?.join(","))
}

/// The name that a C declaration declares: a function's is before its parameters, and a type's comes last.
fn declares(declaration: &str) -> &str {
    if declaration.starts_with("typedef void (*")
        && let Some((name, _)) = declaration[15..].split_once(')')
    {
        return name;
    }
    // An enum's constants follow its typedef in the same declaration group.
    let declaration = declaration
        .split_once(";\nenum {")
        .map_or(declaration, |it| it.0);
    let word = |it: char| !it.is_ascii_alphanumeric() && it != '_';
    let head = match declaration.starts_with("typedef") {
        true => declaration.trim_end().trim_end_matches(';'),
        false => declaration.split('(').next().unwrap_or(declaration),
    };
    head.rsplit(word).next().unwrap_or(head)
}

#[cfg(test)]
mod test;
