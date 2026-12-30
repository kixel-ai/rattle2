//! The lock of a library: what it exported when someone last wrote its `api.json`, and what a change of it would break.
//!
//! It keeps the whole [`Api`] of C but for the docs. C, and C++, Go and Swift with it, is compared by its
//! declarations. The types are compared too, as some differ and are the same in C: a null handle may be the
//! `None` of an `Option` or a mistake, and a `&mut T` leaves a handle to its caller where a `T` takes it.
//!
//! Beside it is what each other language gets, which has its own refusals and its own rules: Python and Kotlin by the items of their
//! own [`Api`], of which the file has only what isn't as C's, and JavaScript by its declarations and which crates never panic. A caller there may say a parameter's
//! name, and a call that starts to wait or to run foreign code holds up others, so both count.

use crate::abi::Abi;
use crate::header::outline;
use crate::ir::{Api, Field, Form, Function, Type, Variant};
use crate::package::{Caller, Library};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// The number of the rules that make a C ABI of an [`Api`]. Count it up when the same `Api` gets another ABI.
pub const RULES: u32 = 4;

/// The name of the file, next to the crate's `snek.toml`.
pub const FILE: &str = "api.json";

/// Those that a lock tells apart, each with an interface of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    /// C, and C++, Go and Swift over its functions.
    C,
    Python,
    Kotlin,
    Node,
    /// The package that `snek js` makes.
    Web,
}

impl Language {
    pub const ALL: [Self; 5] = [Self::C, Self::Python, Self::Kotlin, Self::Node, Self::Web];

    fn name(self) -> &'static str {
        match self {
            Self::C => "c",
            Self::Python => "python",
            Self::Kotlin => "kotlin",
            Self::Node => "node",
            Self::Web => "web",
        }
    }
}

/// What a language gets, as the file has it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
enum Surface {
    /// Nothing, and why.
    Refused(String),
    /// The items of C, but for these.
    AsC {
        lacks: BTreeSet<String>,
        has: BTreeMap<String, Value>,
    },
    /// These declarations, by their names.
    Declares(BTreeMap<String, String>),
}

/// It is part of the hash that a binding and its glue compare, which only has C's part: see [`Lock::new`].
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lock {
    /// What every C name starts with.
    library: String,
    rules: u32,
    api: Api,
    /// What the others get. C is only here if it gets nothing.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    callers: BTreeMap<Language, Surface>,
}

/// The lock differences used by release gating.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Changes {
    pub breaks: Vec<String>,
    pub additions: Vec<String>,
}

impl Lock {
    /// That of C alone.
    pub fn new(api: &Api, library: &str) -> Self {
        Self {
            library: library.to_string(),
            rules: RULES,
            api: api.without_docs(),
            callers: BTreeMap::new(),
        }
    }

    /// What these languages get now of the library in this folder. A language that no binding can be made for is one that gets nothing,
    /// but C has to be readable if it is wanted alone.
    pub fn of(folder: &Path, languages: &[Language]) -> Result<Self, String> {
        let c = crate::read(folder, Caller::C).and_then(|it| {
            Abi::new(&it.api, &it.name)?;
            Ok(it)
        });
        let mut lock = match c {
            Ok(it) => Self::new(&it.api, &it.name),
            Err(error) if languages.iter().all(|it| *it == Language::C) => return Err(error),
            Err(error) => {
                let source = rattle_lower::library::Library::read(folder)?;
                let mut lock = Self::new(&Api::default(), source.name());
                lock.callers.insert(Language::C, refused(&error, folder));
                lock
            }
        };
        let base = items(&lock.api, None)?;
        for language in languages.iter().filter(|it| **it != Language::C) {
            let surface = match language {
                Language::Web => web(folder).and_then(|mut all| {
                    all.extend(never_panics(folder)?);
                    Ok(Surface::Declares(all))
                }),
                _ => native(folder, *language, &base),
            };
            let surface = surface.unwrap_or_else(|error| refused(&error, folder));
            lock.callers.insert(*language, surface);
        }
        Ok(lock)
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
        let callers: Result<Vec<String>, String> = self
            .callers
            .iter()
            .map(|(language, it)| Ok(format!("\"{}\":{}", language.name(), it.text()?)))
            .collect();
        let callers = match &callers?[..] {
            [] => String::new(),
            all => format!(",\"callers\":{{\n{}\n}}", all.join(",\n")),
        };
        Ok(format!(
            "{{\"library\":{:?},\"rules\":{},\"api\":{{\n{}\n}}{callers}}}\n",
            self.library,
            self.rules,
            lists.join(",\n")
        ))
    }

    /// Each thing that a caller in one of these languages loses if this library becomes `now`.
    pub fn breaks(&self, now: &Lock, languages: &[Language]) -> Result<Vec<String>, String> {
        Ok(self.changes(now, languages)?.breaks)
    }

    /// Compare what these languages get of the old lock and of the current one, reporting both incompatible changes and
    /// compatible declarations added by the current library.
    pub fn changes(&self, now: &Lock, languages: &[Language]) -> Result<Changes, String> {
        let mut all = Changes {
            breaks: Vec::new(),
            additions: Vec::new(),
        };
        for language in languages.iter().collect::<BTreeSet<_>>() {
            let one = |it: String| Changes {
                breaks: vec![it],
                additions: Vec::new(),
            };
            let changes = match (self.refusal(*language), now.refusal(*language)) {
                _ if *language != Language::C && !self.callers.contains_key(language) => one(
                    format!("{FILE} didn't say what it had, so any of that may be gone"),
                ),
                // No one could call it.
                (Some(_), Some(_)) => continue,
                (Some(_), None) => Changes {
                    breaks: Vec::new(),
                    additions: vec!["it has a binding".into()],
                },
                (None, Some(why)) => one(format!("nothing has a binding anymore: {why}")),
                (None, None) if *language == Language::C => self.changes_of_c(now)?,
                (None, None) => {
                    let items = |it: &Self| {
                        it.items(*language)?
                            .ok_or_else(|| "a lock lacks a language".to_owned())
                    };
                    compare(&items(self)?, &items(now)?)
                }
            };
            let named = |it: String| match language {
                Language::C => it,
                _ => format!("{}: {it}", language.name()),
            };
            all.breaks.extend(changes.breaks.into_iter().map(named));
            all.additions
                .extend(changes.additions.into_iter().map(named));
        }
        Ok(all)
    }

    fn refusal(&self, language: Language) -> Option<&str> {
        match self.callers.get(&language)? {
            Surface::Refused(why) => Some(why),
            _ => None,
        }
    }

    /// All that a language gets, if this says so.
    fn items(&self, language: Language) -> Result<Option<BTreeMap<String, Value>>, String> {
        Ok(match self.callers.get(&language) {
            None | Some(Surface::Refused(_)) => None,
            Some(Surface::Declares(all)) => {
                let all = all
                    .iter()
                    .map(|(name, it)| (name.clone(), it.clone().into()));
                Some(all.collect())
            }
            Some(Surface::AsC { lacks, has }) => {
                let mut all = items(&self.api, None)?;
                all.retain(|name, _| !lacks.contains(name));
                all.extend(has.clone());
                Some(all)
            }
        })
    }

    fn changes_of_c(&self, now: &Lock) -> Result<Changes, String> {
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

impl Surface {
    /// Its JSON, with a line for each item.
    fn text(&self) -> Result<String, String> {
        fn entries<T: Serialize>(all: &BTreeMap<String, T>) -> Result<String, String> {
            let all: Result<Vec<String>, String> = all
                .iter()
                .map(|(name, it)| {
                    let it = serde_json::to_string(it).map_err(|error| error.to_string())?;
                    Ok(format!("\n  {name:?}:{it}"))
                })
                .collect();
            Ok(all?.join(","))
        }
        Ok(match self {
            Self::Refused(why) => format!("{{\"refused\":{}}}", json(why)?),
            Self::AsC { lacks, has } => format!(
                "{{\"as_c\":{{\"lacks\":[{}],\"has\":{{{}}}}}}}",
                lines(&lacks.iter().collect::<Vec<_>>())?,
                entries(has)?
            ),
            Self::Declares(all) => format!("{{\"declares\":{{{}}}}}", entries(all)?),
        })
    }
}

/// Why a language gets nothing, without where this checkout is: the file has to be the same in each.
fn refused(error: &str, folder: &Path) -> Surface {
    let own = format!("{}: ", folder.display());
    let error = error.strip_prefix(&own).unwrap_or(error);
    let root = folder.ancestors().find(|it| it.join(".git").exists());
    Surface::Refused(match root {
        Some(root) => error.replace(&format!("{}/", root.display()), ""),
        None => error.to_owned(),
    })
}

/// What this language gets of a library in this folder, by an extension of its own.
fn native(
    folder: &Path,
    language: Language,
    base: &BTreeMap<String, Value>,
) -> Result<Surface, String> {
    let caller = match language {
        Language::Python => Caller::Python,
        Language::Kotlin => Caller::Kotlin,
        _ => Caller::JavaScript,
    };
    let library = crate::read(folder, caller)?;
    // The generator may refuse what can be read.
    match language {
        Language::Python => drop(crate::python::files(&library)?),
        Language::Kotlin => drop(crate::kotlin::files(&library)?),
        _ => {
            crate::native::node(&library)?;
            let native = crate::native::Native::new(&library.api, &library.sources)?;
            let mut all = native.typescript()?.1.declared();
            all.extend(never_panics(folder)?);
            return Ok(Surface::Declares(all));
        }
    }
    let own = items(&library.api.without_docs(), poll(&library, language))?;
    Ok(as_c(base, &own))
}

/// These items, as the file has them beside those of C.
fn as_c(base: &BTreeMap<String, Value>, own: &BTreeMap<String, Value>) -> Surface {
    let lacks = base.keys().filter(|it| !own.contains_key(*it));
    let has = own.iter().filter(|(name, it)| base.get(*name) != Some(it));
    Surface::AsC {
        lacks: lacks.cloned().collect(),
        has: has.map(|(name, it)| (name.clone(), it.clone())).collect(),
    }
}

/// The functions by which Kotlin waits for a reader.
fn poll(library: &Library, language: Language) -> Option<&[String; 2]> {
    let poll = library.sources.poll.as_ref();
    poll.filter(|_| language == Language::Kotlin)
}

/// What JavaScript is told beside its declarations: which crates never panic, of which a caller misses one that may.
fn never_panics(folder: &Path) -> Result<BTreeMap<String, String>, String> {
    let mut all = BTreeMap::new();
    let mut add = |name: &str, folder: &Path| -> Result<(), String> {
        if !crate::package::manifest(folder)?.may_panic {
            all.insert(format!("that {name} never panics"), String::new());
        }
        Ok(())
    };
    if !folder.join(rattle_lower::library::MANIFEST).is_file() {
        add("it", folder)?;
        return Ok(all);
    }
    let library = rattle_lower::library::Library::read_ffi(folder)?;
    for module in library.modules().iter() {
        let own = library.crate_folders().get(&module.of);
        add(
            &module.of,
            own.ok_or_else(|| format!("{} has no folder", module.of))?,
        )?;
    }
    Ok(all)
}

/// What JavaScript gets of the WebAssembly package of this folder.
fn web(folder: &Path) -> Result<BTreeMap<String, String>, String> {
    use mir2llvm::web::{Source, declared};

    let model_only = rattle_lower::library::config::model_only(folder)?;
    if folder.join(rattle_lower::library::MANIFEST).is_file() {
        let library = rattle_lower::library::Library::read(folder)?;
        let modules = library.modules().iter();
        let exports = modules.flat_map(|it| it.exports.iter().cloned()).collect();
        let aliases = library.aliases().clone();
        let source = Source::new(library.into_package(), exports, model_only, aliases)?;
        return declared(&source);
    }
    let path = folder.join("snek.toml");
    let failed = |error: &dyn std::fmt::Display| format!("{}: {error}", path.display());
    let text = std::fs::read_to_string(&path).map_err(|error| failed(&error))?;
    let entry: snek_manifest::Entry = toml::from_str(&text).map_err(|error| failed(&error))?;
    let exports = entry.web_exports(false).filter(|it| !it.is_empty());
    let exports = exports.ok_or("it has no exports but for tests")?;
    declared(&Source::new(
        rattle_ir::proof::package(folder)?,
        exports,
        model_only,
        rattle_lower::library::config::aliases(folder)?,
    )?)
}

/// The facts of a function that a caller can lose, each with what is so without it. A binding keeps a lock of its runtime while it
/// calls one with the first two.
const FACTS: [(&str, &str); 3] = [
    ("no_block", "may now wait"),
    ("no_foreign_callback", "may now call foreign code"),
    ("no_panic", "may now panic"),
];

/// Each item of an API, by its path, with all that a binding which has the names of Rust shows of it.
fn items(api: &Api, poll: Option<&[String; 2]>) -> Result<BTreeMap<String, Value>, String> {
    let mut all = BTreeMap::new();
    let mut add = |name: String, it: Value| all.insert(name, named(it, api));
    let function = |it: &Function| {
        let params: Vec<_> = it.params.iter().map(|it| (&it.name, &it.ty)).collect();
        json!({
            "receiver": it.receiver,
            "params": params,
            "ok": it.ok,
            "err": it.err,
            "holds": it.holds,
            "loans": it.loans,
            "no_block": it.no_block,
            "no_foreign_callback": it.no_foreign_callback,
            "no_panic": !api.may_panic.contains(&it.path),
        })
    };
    let fields =
        |all: &[Field]| -> Vec<Value> { all.iter().map(|it| json!([it.name, it.ty])).collect() };
    let variants = |all: &[Variant]| -> Vec<Value> {
        all.iter()
            .map(|it| json!([it.name, it.discriminant.to_string(), fields(&it.fields)]))
            .collect()
    };
    for (_, it) in api.all() {
        add(format!("{}()", it.path.join("::")), function(it));
    }
    for it in &api.async_functions {
        let mut own = function(&it.function);
        own["callback"] = json(&it.callback)?;
        add(format!("async {}()", it.function.path.join("::")), own);
    }
    for it in &api.records {
        // Nobody sees how large one is that hides its fields.
        let own = match it.opaque {
            Some(_) => json!("hidden"),
            None => json!({"fields": fields(&it.fields), "is_tuple": it.tuple}),
        };
        add(it.path.join("::"), own);
    }
    for it in &api.enums {
        add(
            it.path.join("::"),
            json!({"variants": variants(&it.variants)}),
        );
    }
    for it in &api.objects {
        let form = match &it.form {
            Form::Struct(all) => json!({"fields": fields(all)}),
            Form::Enum(all) => json!({"variants": variants(all)}),
            form => json(form)?,
        };
        let own = json!({"form": form, "is_sync": it.sync, "lifetimes": it.lifetimes});
        add(it.path.join("::"), own);
    }
    if let Some(poll) = poll {
        add("the poll of its readers".into(), json(poll)?);
    }
    Ok(all)
}

/// What is gone or has changed among the items of a language, and what is new.
fn compare(old: &BTreeMap<String, Value>, new: &BTreeMap<String, Value>) -> Changes {
    let mut breaks = Vec::new();
    for (name, was) in old {
        let Some(is) = new.get(name) else {
            breaks.push(format!("`{name}` is gone"));
            continue;
        };
        let mut was = was.clone();
        // A caller only misses these.
        let facts = FACTS.iter().map(|(fact, why)| (*fact, *why));
        for (fact, why) in facts.chain([("is_sync", "isn't `Sync` anymore")]) {
            let Some(it) = was.get_mut(fact) else {
                continue;
            };
            let is = is.get(fact).cloned().unwrap_or_default();
            if *it == Value::Bool(true) && is != *it {
                breaks.push(format!("`{name}` {why}"));
            }
            *it = is;
        }
        if was != *is {
            let shown = |it: &Value| match it {
                Value::String(it) => it.clone(),
                it => it.to_string(),
            };
            breaks.push(format!(
                "`{name}` was\n{}\nand is\n{}",
                shown(&was),
                shown(is)
            ));
        }
    }
    let added = new.keys().filter(|name| !old.contains_key(*name));
    Changes {
        breaks,
        additions: added.map(|name| format!("`{name}` was added")).collect(),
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
