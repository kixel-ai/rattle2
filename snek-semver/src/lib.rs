//! Fast semver-style comparison of the public surface recorded by `mirtext`.
//!
//! Rattle proves the MIR that produced these snapshots. This crate is a tested
//! input-side check of the snapshot interface and makes no proof claim.

use rattle_ir::interface::{Impl, Shape, Signature, Type, Variance};
use rattle_ir::pkg::Package;
use rattle_ir::types::{Type as MirType, Types};
use rattle_ir::unwind::RefUnwindSafety;
use serde::Deserialize;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fmt;

/// The severity of a comparison.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    #[default]
    None,
    Additive,
    Breaking,
}
impl Level {
    fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Additive => "additive",
            Self::Breaking => "breaking",
        }
    }
}

/// One stable, human-readable change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    pub path: String,
    pub reason: String,
}
impl Finding {
    fn new(path: impl Into<String>, reason: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            reason: reason.into(),
        }
    }
}
impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.path, self.reason)
    }
}

/// All changes and the limitations of the recorded surface.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report {
    pub level: Level,
    pub breaks: Vec<Finding>,
    pub additions: Vec<Finding>,
    pub notes: Vec<String>,
    pub unchecked: Vec<&'static str>,
}
impl Default for Report {
    fn default() -> Self {
        Self {
            level: Level::None,
            breaks: Vec::new(),
            additions: Vec::new(),
            notes: Vec::new(),
            unchecked: UNCHECKED.to_vec(),
        }
    }
}
impl Report {
    fn finish(mut self) -> Self {
        self.level = if !self.breaks.is_empty() {
            Level::Breaking
        } else if !self.additions.is_empty() {
            Level::Additive
        } else {
            Level::None
        };
        self
    }
    /// A dependency-free JSON representation for release tooling.
    pub fn json(&self) -> String {
        fn q(s: &str) -> String {
            format!(
                "\"{}\"",
                s.replace('\\', "\\\\")
                    .replace('"', "\\\"")
                    .replace('\n', "\\n")
            )
        }
        let finding =
            |f: &Finding| format!("{{\"path\":{},\"reason\":{}}}", q(&f.path), q(&f.reason));
        let fs = |all: &[Finding]| all.iter().map(finding).collect::<Vec<_>>().join(",");
        let ss = |all: &[String]| all.iter().map(|s| q(s)).collect::<Vec<_>>().join(",");
        let us = self
            .unchecked
            .iter()
            .map(|s| q(s))
            .collect::<Vec<_>>()
            .join(",");
        format!(
            "{{\"level\":\"{}\",\"breaks\":[{}],\"additions\":[{}],\"notes\":[{}],\"unchecked\":[{}]}}",
            self.level.as_str(),
            fs(&self.breaks),
            fs(&self.additions),
            ss(&self.notes),
            us
        )
    }
}

/// Export roots used to scope the published surface.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ExportFilter {
    pub exports: Vec<String>,
}
impl ExportFilter {
    pub fn new(exports: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            exports: exports.into_iter().map(Into::into).collect(),
        }
    }
}

/// Who calls the exports, which says what they can see of a change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Callers {
    /// Rust, of what `mir2rs` writes.
    Rust,
    /// Another language but JavaScript, by `snek ffi`, whose binding has a method for each conversion. It can't see `RefUnwindSafe`.
    Foreign(Arguments),
    /// JavaScript, whose bindings have no conversions, and which names no arguments.
    JavaScript,
}

const UNCHECKED: [&str; 7] = [
    "public constants",
    "traits",
    "type aliases",
    "re-exports",
    "non-From/TryFrom trait impls",
    "AnTT contract expression bodies",
    "which traits bound a generic From/TryFrom impl whose method has the same MIR",
];

/// How callers name the arguments of a call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arguments {
    /// By their places only, as Rust does.
    Positional,
    /// Also by the names of the parameters, as Python does, so that another name is a break.
    Named,
}

/// What callers get of one release.
#[derive(Clone, Copy)]
pub struct Exported<'a> {
    pub package: &'a Package,
    /// The functions that they can call.
    pub exports: &'a [String],
    /// Those of them that no binding has.
    pub refused: &'a [String],
    /// The types with a `zeroed_box` and a `zeroed_vec`, which only Rust has.
    pub zeroed: &'a [String],
}

/// Compare two snapshots without an export filter.
pub fn diff(old: &Package, new: &Package) -> Report {
    compare(old, new, None)
}

/// Reads the v1 package shape for release-baseline comparison only. Translators never call this
/// adapter. Fields introduced in v2 are marked unavailable with their neutral values, while the
/// v1 program and all common interface fields still go through the strict v2 decoder.
pub fn read_v1(json: &[u8]) -> Result<Package, String> {
    let damaged = |error: serde_json::Error| format!("this isn't a v1 mirtext package: {error}");
    let mut from = serde_json::Deserializer::from_slice(json);
    // Statements are nested as deeply as their source.
    from.disable_recursion_limit();
    let mut value = Value::deserialize(&mut from).map_err(damaged)?;
    from.end().map_err(damaged)?;
    if value.get("schema_version").and_then(Value::as_u64) != Some(1) {
        return Err("this isn't a schema v1 mirtext package".into());
    }
    let object = value
        .as_object_mut()
        .ok_or("this isn't a schema v1 mirtext package")?;
    object.insert(
        "schema_version".into(),
        Value::from(rattle_ir::pkg::SCHEMA_VERSION),
    );
    let interface = object
        .get_mut("interface")
        .and_then(Value::as_object_mut)
        .ok_or("schema v1 package has no interface")?;
    interface.insert("declared".into(), Value::Object(Default::default()));
    interface.insert("drop_trait".into(), Value::String(String::new()));
    interface.insert("fn_trait".into(), Value::String(String::new()));
    interface.insert("fn_mut_trait".into(), Value::String(String::new()));
    interface.insert("needs_64bit".into(), Value::Array(Vec::new()));
    if let Some(types) = interface.get_mut("types").and_then(Value::as_object_mut) {
        for shape in types.values_mut().filter_map(Value::as_object_mut) {
            let derives = shape.get("derives").and_then(Value::as_array);
            let is_derived = derives.is_some_and(|all| all.iter().any(|it| it == "Drop"));
            shape.insert("is_derived_drop".into(), Value::Bool(is_derived));
            shape.insert("is_non_exhaustive".into(), Value::Bool(false));
            // As `mir2rs` had them for each v1 package.
            let lifetimes = shape.get("lifetimes").and_then(Value::as_array);
            let variances = vec![Value::from("invariant"); lifetimes.map_or(0, Vec::len)];
            shape.insert("variances".into(), Value::Array(variances));
            // v1 did not record private fields, so its C layout is unavailable.
            shape.insert("c_order".into(), Value::Array(Vec::new()));
        }
    }
    if let Some(impls) = interface.get_mut("impls").and_then(Value::as_array_mut) {
        for item in impls.iter_mut().filter_map(Value::as_object_mut) {
            item.insert("method_path".into(), Value::String(String::new()));
            item.insert("error".into(), Value::Null);
        }
    }
    if let Some(program) = object.get_mut("program").and_then(Value::as_array_mut) {
        for item in program.iter_mut() {
            if let Some(definition) = item.get_mut("type").and_then(Value::as_object_mut)
                && let Some(variants) = definition.get("variants").and_then(Value::as_array)
                // v1 left out only the implicit numbering.
                && definition.get("discriminants") == Some(&Value::Array(Vec::new()))
            {
                let discriminants = (0..variants.len()).map(Value::from).collect();
                definition.insert("discriminants".into(), Value::Array(discriminants));
            }
        }
    }
    Package::read(&serde_json::to_vec(&value).map_err(|error| error.to_string())?)
}

/// Reads a schema-2 package for release-baseline comparison only. Schema 2 did not record
/// non-exhaustiveness.
pub fn read_v2(json: &[u8]) -> Result<Package, String> {
    let damaged =
        |error: serde_json::Error| format!("this isn't a schema v2 mirtext package: {error}");
    let mut from = serde_json::Deserializer::from_slice(json);
    // Statements are nested as deeply as their source.
    from.disable_recursion_limit();
    let mut value = Value::deserialize(&mut from).map_err(damaged)?;
    from.end().map_err(damaged)?;
    if value.get("schema_version").and_then(Value::as_u64) != Some(2) {
        return Err("this isn't a schema v2 mirtext package".into());
    }
    let object = value
        .as_object_mut()
        .ok_or("this isn't a schema v2 mirtext package")?;
    object.insert(
        "schema_version".into(),
        Value::from(rattle_ir::pkg::SCHEMA_VERSION),
    );
    let types = object
        .get_mut("interface")
        .and_then(Value::as_object_mut)
        .and_then(|interface| interface.get_mut("types"))
        .and_then(Value::as_object_mut)
        .ok_or("schema v2 package has no interface types")?;
    for shape in types.values_mut().filter_map(Value::as_object_mut) {
        shape.insert("is_non_exhaustive".into(), Value::Bool(false));
    }
    Package::read(&serde_json::to_vec(&value).map_err(|error| error.to_string())?)
}

/// Compare two snapshots for Rust callers, optionally restricting gates to reachable export roots.
pub fn compare(old: &Package, new: &Package, filter: Option<&ExportFilter>) -> Report {
    compare_for(Callers::Rust, old, new, filter, None)
}

fn compare_for(
    callers: Callers,
    old: &Package,
    new: &Package,
    filter: Option<&ExportFilter>,
    baseline_schema: Option<u32>,
) -> Report {
    let mut c = Comparator {
        callers,
        old,
        new,
        filter,
        reached: filter.map(|it| [old, new].map(|package| reached(callers, package, &it.exports))),
        report: Report::default(),
        baseline_schema,
    };
    c.run();
    c.report.finish()
}

/// The exports, and all types that callers get to by them: from their signatures and the types that their methods are of, by public
/// fields, and by the conversions of each, which all but JavaScript get with it.
fn reached(callers: Callers, package: &Package, exports: &[String]) -> BTreeSet<String> {
    let interface = &package.interface;
    let mut seen = BTreeSet::new();
    let mut queue: VecDeque<String> = exports.iter().cloned().collect();
    let conversions: Vec<(Vec<String>, Vec<String>)> = interface
        .impls
        .iter()
        .filter(|it| callers != Callers::JavaScript && is_conversion(it))
        .map(|it| {
            let sides = it.arguments.iter().chain([&it.ty]);
            let sides: Vec<_> = sides.flat_map(type_paths).collect();
            let error = it.error.iter().flat_map(type_paths);
            (sides.clone(), sides.into_iter().chain(error).collect())
        })
        .collect();
    while let Some(path) = queue.pop_front() {
        if !seen.insert(path.clone()) {
            continue;
        }
        if let Some(sig) = interface.functions.get(&path) {
            queue.extend(signature_types(sig));
        }
        if let Some(shape) = interface.types.get(&path) {
            let public = if shape
                .reprs
                .iter()
                .any(|repr| repr == "C" || repr == "transparent")
            {
                shape.fields.iter().collect::<Vec<_>>()
            } else {
                shape
                    .fields
                    .iter()
                    .filter(|field| field.is_public)
                    .collect::<Vec<_>>()
            };
            let of_variants = shape.variants.iter().flatten().flat_map(|it| &it.fields);
            for field in public.into_iter().chain(of_variants) {
                queue.extend(type_paths(&field.ty));
            }
            for (_, all) in conversions.iter().filter(|(on, _)| on.contains(&path)) {
                queue.extend(all.iter().cloned());
            }
        }
    }
    seen
}

struct Comparator<'a> {
    callers: Callers,
    old: &'a Package,
    new: &'a Package,
    filter: Option<&'a ExportFilter>,
    /// What callers get to in the old package and in the new one, with a filter.
    reached: Option<[BTreeSet<String>; 2]>,
    report: Report,
    baseline_schema: Option<u32>,
}
impl<'a> Comparator<'a> {
    fn run(&mut self) {
        self.functions();
        self.types();
        if self.callers != Callers::JavaScript {
            self.impls();
        }
        self.imports();
        self.targets();
    }
    fn selected(&self, path: &str, old: bool) -> bool {
        let (Some(filter), Some([was, is])) = (self.filter, &self.reached) else {
            return true;
        };
        let below = |root: &String| {
            path.strip_prefix(root.as_str())
                .is_some_and(|it| it.is_empty() || it.starts_with("::"))
        };
        filter.exports.iter().any(below) || if old { was } else { is }.contains(path)
    }
    fn gate(&mut self, path: &str, old: bool, f: Finding, breaking: bool) {
        if self.filter.is_none() || self.selected(path, old) {
            if breaking {
                self.report.breaks.push(f)
            } else {
                self.report.additions.push(f)
            }
        } else if !self
            .report
            .notes
            .iter()
            .any(|n| n == &format!("{path}: change is outside the selected exports"))
        {
            self.report
                .notes
                .push(format!("{path}: change is outside the selected exports"));
        }
    }
    fn functions(&mut self) {
        for path in self.old.interface.functions.keys() {
            if !self.new.interface.functions.contains_key(path) {
                self.gate(
                    path,
                    true,
                    Finding::new(format!("function {path}"), "removed"),
                    true,
                );
            }
        }
        for (path, new) in &self.new.interface.functions {
            if !self.old.interface.functions.contains_key(path) {
                self.gate(
                    path,
                    false,
                    Finding::new(format!("function {path}"), "added"),
                    false,
                );
            } else if let Some(old) = self.old.interface.functions.get(path) {
                self.compare_signature(path, old, new);
            }
        }
    }
    fn compare_signature(&mut self, path: &str, old: &Signature, new: &Signature) {
        let p = format!("function {path}");
        if old.owner != new.owner {
            self.gate(path, true, Finding::new(&p, "owner changed"), true);
        }
        if old.receiver != new.receiver {
            self.gate(path, true, Finding::new(&p, "receiver changed"), true);
        }
        let old_types: Vec<_> = old.parameters.iter().map(|x| &x.ty).collect();
        let new_types: Vec<_> = new.parameters.iter().map(|x| &x.ty).collect();
        if old_types != new_types {
            self.gate(
                path,
                true,
                Finding::new(&p, "parameter types or count changed"),
                true,
            );
        } else if self.callers == Callers::Foreign(Arguments::Named) {
            for (was, is) in old.parameters.iter().zip(&new.parameters) {
                if was.name != is.name {
                    let reason = format!("parameter {} renamed to {}", was.name, is.name);
                    self.gate(path, true, Finding::new(&p, reason), true);
                }
            }
        }
        if old.result != new.result {
            self.gate(path, true, Finding::new(&p, "return type changed"), true);
        }
        if old.generics != new.generics {
            self.gate(path, true, Finding::new(&p, "generics changed"), true);
        }
        if old.lifetimes != new.lifetimes {
            self.gate(path, true, Finding::new(&p, "lifetimes changed"), true);
        }
        if old.is_unsafe != new.is_unsafe {
            self.gate(
                path,
                true,
                Finding::new(
                    &p,
                    if new.is_unsafe {
                        "became unsafe"
                    } else {
                        "dropped unsafe"
                    },
                ),
                new.is_unsafe,
            );
        }
        if old.is_total != new.is_total {
            self.gate(
                path,
                true,
                Finding::new(
                    &p,
                    if new.is_total {
                        "became total"
                    } else {
                        "lost totality"
                    },
                ),
                !new.is_total,
            );
        }
        let mut clause_changes = Vec::new();
        clauses(&p, &old.clauses, &new.clauses, |f, b| {
            clause_changes.push((f, b))
        });
        for (f, b) in clause_changes {
            self.gate(path, true, f, b);
        }
    }
    fn types(&mut self) {
        for path in self.old.interface.types.keys() {
            if !self.new.interface.types.contains_key(path) {
                self.gate(
                    path,
                    true,
                    Finding::new(format!("type {path}"), "removed"),
                    true,
                );
            }
        }
        for (path, new) in &self.new.interface.types {
            match self.old.interface.types.get(path) {
                None => self.gate(
                    path,
                    false,
                    Finding::new(format!("type {path}"), "added"),
                    false,
                ),
                Some(old) => self.shape(path, old, new),
            }
        }
    }
    fn shape(&mut self, path: &str, old: &Shape, new: &Shape) {
        let p = format!("type {path}");
        if old.variants.is_some() != new.variants.is_some() {
            self.gate(
                path,
                true,
                Finding::new(&p, "struct/enum kind changed"),
                true,
            );
        }
        for (name, why) in [
            ("generics", old.generics != new.generics),
            ("lifetimes", old.lifetimes != new.lifetimes),
            ("reprs", old.reprs != new.reprs),
        ] {
            if why {
                self.gate(
                    path,
                    true,
                    Finding::new(&p, format!("{name} changed")),
                    true,
                );
            }
        }
        if old.lifetimes == new.lifetimes {
            let pairs = old.variances.iter().zip(&new.variances);
            for (name, (was, is)) in new.lifetimes.iter().zip(pairs) {
                if was != is {
                    // Whoever has an invariant lifetime may use it for no other.
                    let is_break = *was != Variance::Invariant;
                    let reason = format!("lifetime {name} was {was} and is {is}");
                    self.gate(path, is_break, Finding::new(&p, reason), is_break);
                }
            }
        }
        for tr in ["Clone", "Debug", "PartialEq", "Eq", "Hash"] {
            // `mir2rs` gives every opaque Rust handle a type-name-only `Debug`, independent of
            // Rattle's private implementation. Keep that Rust surface stable when both versions
            // remain opaque. Foreign callers still use Rattle's `Debug` surface below.
            if tr == "Debug"
                && self.callers == Callers::Rust
                && is_mir2rs_opaque(old)
                && is_mir2rs_opaque(new)
            {
                continue;
            }
            let a = old.implements.iter().any(|x| x == tr);
            let b = new.implements.iter().any(|x| x == tr);
            if a && !old.has_own(tr) && new.has_own(tr) {
                self.gate(
                    path,
                    true,
                    Finding::new(&p, format!("derived {tr} became manual")),
                    true,
                );
            }
            if a && !b {
                self.gate(path, true, Finding::new(&p, format!("lost {tr}")), true);
            } else if !a && b {
                self.gate(
                    path,
                    false,
                    Finding::new(&p, format!("implemented {tr}")),
                    false,
                );
            }
        }
        let old_drop = old.derives.iter().any(|x| x == "Drop") || old.drop.is_some();
        let new_copy = new.derives.iter().any(|x| x == "Copy");
        for tr in ["Copy", "Drop"] {
            let a = old.derives.iter().any(|x| x == tr) || (tr == "Drop" && old.drop.is_some());
            let b = new.derives.iter().any(|x| x == tr) || (tr == "Drop" && new.drop.is_some());
            if a && !b && !(tr == "Drop" && old_drop && new_copy) {
                self.gate(path, true, Finding::new(&p, format!("lost {tr}")), true);
            } else if !a && b {
                self.gate(path, false, Finding::new(&p, format!("gained {tr}")), false);
            }
        }
        if old.is_derived_drop && new.drop.is_some() && !new.is_derived_drop {
            self.gate(
                path,
                true,
                Finding::new(&p, "derived Drop became custom"),
                true,
            );
        }
        if old.is_non_exhaustive != new.is_non_exhaustive
            && !matches!(self.baseline_schema, Some(1 | 2))
        {
            let gained = !old.is_non_exhaustive && new.is_non_exhaustive;
            if gained && !is_opaque(old) {
                self.gate(
                    path,
                    true,
                    Finding::new(&p, "gained #[non_exhaustive]"),
                    true,
                );
            } else {
                self.gate(
                    path,
                    false,
                    Finding::new(
                        &p,
                        if gained {
                            "gained #[non_exhaustive]"
                        } else {
                            "lost #[non_exhaustive]"
                        },
                    ),
                    false,
                );
            }
        }
        if old.is_send != new.is_send {
            self.gate(
                path,
                true,
                Finding::new(
                    &p,
                    if new.is_send {
                        "gained Send"
                    } else {
                        "lost Send"
                    },
                ),
                !new.is_send,
            );
        }
        if old.is_sync != new.is_sync {
            self.gate(
                path,
                true,
                Finding::new(
                    &p,
                    if new.is_sync {
                        "gained Sync"
                    } else {
                        "lost Sync"
                    },
                ),
                !new.is_sync,
            );
        }
        if self.callers == Callers::Rust
            && let Some(was) = is_ref_unwind_safe(self.old, path, old)
            && let Some(is) = is_ref_unwind_safe(self.new, path, new)
            && was != is
        {
            let reason = if is {
                "gained RefUnwindSafe"
            } else {
                "lost RefUnwindSafe"
            };
            self.gate(path, true, Finding::new(&p, reason), !is);
        }
        if old.has_owns != new.has_owns {
            self.gate(
                path,
                true,
                Finding::new(
                    &p,
                    if new.has_owns {
                        "gained owns invariant"
                    } else {
                        "relaxed owns invariant"
                    },
                ),
                new.has_owns,
            );
        }
        for x in new
            .ghosts
            .iter()
            .filter(|x| !old.ghosts.contains(x))
            .chain(new.exposed.iter().filter(|x| !old.exposed.contains(x)))
        {
            self.gate(
                path,
                true,
                Finding::new(&p, format!("added construction constraint {x}")),
                true,
            );
        }
        for x in old
            .ghosts
            .iter()
            .filter(|x| !new.ghosts.contains(x))
            .chain(old.exposed.iter().filter(|x| !new.exposed.contains(x)))
        {
            self.gate(
                path,
                false,
                Finding::new(&p, format!("relaxed construction constraint {x}")),
                false,
            );
        }
        self.fields(path, old, new);
        self.variants(path, old, new);
        self.definition(path);
    }
    fn fields(&mut self, path: &str, old: &Shape, new: &Shape) {
        let p = format!("type {path}");
        let old_map: BTreeMap<_, _> = old.fields.iter().map(|f| (&f.name, f)).collect();
        let new_map: BTreeMap<_, _> = new.fields.iter().map(|f| (&f.name, f)).collect();
        for (name, f) in &old_map {
            match new_map.get(name) {
                None if f.is_public => self.gate(
                    path,
                    true,
                    Finding::new(&p, format!("public field {name} removed")),
                    true,
                ),
                None => {}
                Some(n) if f.is_public && !n.is_public => self.gate(
                    path,
                    true,
                    Finding::new(&p, format!("public field {name} became private")),
                    true,
                ),
                Some(n) if f.is_public && f.ty != n.ty => self.gate(
                    path,
                    true,
                    Finding::new(&p, format!("public field {name} type changed")),
                    true,
                ),
                _ => {}
            }
        }
        let all_public = old.fields.iter().all(|f| f.is_public);
        for (name, f) in &new_map {
            if !old_map.contains_key(name) {
                if all_public
                    && (self.callers != Callers::Rust
                        || !old.is_non_exhaustive
                        || !f.is_public
                        || !safe_added_field(f, old))
                {
                    self.gate(
                        path,
                        true,
                        Finding::new(&p, format!("field {name} added")),
                        true,
                    );
                } else if f.is_public {
                    self.gate(
                        path,
                        false,
                        Finding::new(&p, format!("public field {name} added")),
                        false,
                    );
                }
            } else if !old_map[name].is_public && f.is_public {
                self.gate(
                    path,
                    false,
                    Finding::new(&p, format!("public field {name} added")),
                    false,
                );
            }
        }
        if old.reprs.iter().any(|repr| repr == "transparent")
            && new.reprs.iter().any(|repr| repr == "transparent")
            && self.baseline_schema != Some(1)
        {
            let old_fields: Vec<_> = old
                .fields
                .iter()
                .filter(|field| !is_zst(&field.ty))
                .collect();
            let new_fields: Vec<_> = new
                .fields
                .iter()
                .filter(|field| !is_zst(&field.ty))
                .collect();
            for (old_field, new_field) in old_fields.iter().zip(new_fields.iter()) {
                if old_field.ty != new_field.ty {
                    self.gate(
                        path,
                        true,
                        Finding::new(&p, "repr(transparent) non-ZST field type changed"),
                        true,
                    );
                }
            }
        }
        if old.reprs.iter().any(|x| x == "C") && new.reprs.iter().any(|x| x == "C") {
            let layout = |shape: &Shape| {
                shape
                    .fields
                    .iter()
                    .map(|f| (f.name.clone(), f.ty.clone()))
                    .collect::<Vec<_>>()
            };
            let c_layout_changed =
                !old.c_order.is_empty() && !new.c_order.is_empty() && old.c_order != new.c_order;
            if layout(old) != layout(new) || c_layout_changed {
                self.gate(
                    path,
                    true,
                    Finding::new(&p, "repr(C) field layout changed"),
                    true,
                );
            }
            let a: Vec<_> = old
                .fields
                .iter()
                .filter(|f| f.is_public)
                .map(|f| &f.name)
                .collect();
            let b: Vec<_> = new
                .fields
                .iter()
                .filter(|f| f.is_public)
                .map(|f| &f.name)
                .collect();
            if a != b && a.iter().all(|x| b.contains(x)) && b.iter().all(|x| a.contains(x)) {
                self.gate(
                    path,
                    true,
                    Finding::new(&p, "repr(C) public field order changed"),
                    true,
                );
            }
        }
    }
    fn variants(&mut self, path: &str, old: &Shape, new: &Shape) {
        let (Some(a), Some(b)) = (&old.variants, &new.variants) else {
            return;
        };
        let p = format!("type {path}");
        let am: BTreeMap<_, _> = a.iter().map(|v| (&v.name, v)).collect();
        let bm: BTreeMap<_, _> = b.iter().map(|v| (&v.name, v)).collect();
        for (name, v) in &am {
            match bm.get(name) {
                None => self.gate(
                    path,
                    true,
                    Finding::new(&p, format!("enum variant {name} removed")),
                    true,
                ),
                Some(n)
                    if v.form != n.form
                        || !fields_equal(&v.fields, &n.fields)
                        || v.ghosts != n.ghosts =>
                {
                    self.gate(
                        path,
                        true,
                        Finding::new(&p, format!("enum variant {name} changed")),
                        true,
                    )
                }
                _ => {}
            }
        }
        for name in bm.keys().filter(|x| !am.contains_key(*x)) {
            let added = &bm[name];
            let gained_data = !added.fields.is_empty();
            let old_all_unit = a.iter().all(|it| it.fields.is_empty());
            let breaking = self.callers != Callers::Rust
                || !old.is_non_exhaustive
                || added
                    .fields
                    .iter()
                    .any(|field| !safe_added_field(field, old))
                || old_all_unit && gained_data;
            self.gate(
                path,
                true,
                Finding::new(&p, format!("enum variant {name} added")),
                breaking,
            );
        }
    }
    fn definition(&mut self, path: &str) {
        let (Some(a), Some(b)) = (
            self.old.program.definitions.get(path),
            self.new.program.definitions.get(path),
        ) else {
            return;
        };
        let old_names = self
            .old
            .interface
            .types
            .get(path)
            .and_then(|shape| shape.variants.as_ref());
        let new_names = self
            .new
            .interface
            .types
            .get(path)
            .and_then(|shape| shape.variants.as_ref());
        let changed = if let (Some(old_names), Some(new_names)) = (
            old_names.filter(|x| !x.is_empty()),
            new_names.filter(|x| !x.is_empty()),
        ) {
            let values = |definition: &rattle_ir::syntax::Definition,
                          names: &[rattle_ir::interface::Variant]| {
                names
                    .iter()
                    .enumerate()
                    .map(|(index, variant)| {
                        (
                            variant.name.clone(),
                            definition
                                .repr
                                .discriminants
                                .get(index)
                                .copied()
                                .unwrap_or(index as i64),
                        )
                    })
                    .collect::<BTreeMap<_, _>>()
            };
            let old_values = values(a, old_names);
            let new_values = values(b, new_names);
            old_values
                .iter()
                .any(|(name, value)| new_values.get(name) != Some(value))
        } else {
            a.repr.discriminants != b.repr.discriminants
        };
        if changed {
            self.gate(
                path,
                true,
                Finding::new(format!("type {path}"), "enum discriminant changed"),
                true,
            );
        }
    }
    fn impls(&mut self) {
        let old: BTreeMap<_, _> = self
            .old
            .interface
            .impls
            .iter()
            .filter(|x| is_conversion(x))
            .map(|x| (key_impl(x), x))
            .collect();
        let new: BTreeMap<_, _> = self
            .new
            .interface
            .impls
            .iter()
            .filter(|x| is_conversion(x))
            .map(|x| (key_impl(x), x))
            .collect();
        for (key, item) in old.iter().filter(|(key, _)| !new.contains_key(*key)) {
            self.impl_finding(
                key,
                item,
                true,
                "From/TryFrom implementation removed or tightened",
            );
        }
        for (key, item) in new.iter().filter(|(key, _)| !old.contains_key(*key)) {
            self.impl_finding(key, item, false, "From/TryFrom implementation added");
        }
        for (key, old_item) in &old {
            if let Some(new_item) = new.get(key)
                && !old_item.is_bounded
                && new_item.is_bounded
            {
                self.impl_finding(
                    key,
                    new_item,
                    true,
                    "From/TryFrom implementation removed or tightened",
                );
            }
            if let Some(new_item) = new.get(key)
                && old_item.is_bounded
                && !new_item.is_bounded
            {
                self.impl_addition(
                    key,
                    new_item,
                    false,
                    "From/TryFrom implementation bounds relaxed",
                );
            }
            if let Some(new_item) = new.get(key)
                && old_item.is_bounded
                && new_item.is_bounded
                && self.baseline_schema != Some(1)
            {
                self.bounds(key, old_item, new_item);
            }
            // A v1 baseline has none.
            if let Some(new_item) = new.get(key)
                && let (Some(was), Some(is)) = (&old_item.error, &new_item.error)
                && was != is
            {
                self.impl_finding(key, new_item, true, "TryFrom error type changed");
            }
        }
    }
    /// Compare a conversion that had bounds and has some. Its method has a parameter for each type and each bound, and the package
    /// says no more of them, so what changed in another way may have other bounds, also if it has fewer.
    fn bounds(&mut self, key: &str, old: &Impl, new: &Impl) {
        let old = self.old.program.functions.get(&old.method_path);
        let is = self.new.program.functions.get(&new.method_path);
        let count = |it: &rattle_ir::syntax::Function| it.generics.parameters;
        match (old, is) {
            (Some(was), Some(is)) if count(was) < count(is) => {
                self.impl_finding(
                    key,
                    new,
                    true,
                    "From/TryFrom implementation has more bounds",
                );
            }
            (Some(was), Some(is)) if was == is => {}
            _ => {
                let reason =
                    "From/TryFrom implementation changed, and nothing says whether its bounds did";
                self.impl_finding(key, new, true, reason);
            }
        }
    }
    fn impl_finding(&mut self, key: &str, item: &Impl, old: bool, reason: &str) {
        self.impl_finding_level(key, item, old, reason, !reason.ends_with("added"));
    }
    fn impl_addition(&mut self, key: &str, item: &Impl, old: bool, reason: &str) {
        self.impl_finding_level(key, item, old, reason, false);
    }
    fn impl_finding_level(
        &mut self,
        key: &str,
        item: &Impl,
        old: bool,
        reason: &str,
        breaking: bool,
    ) {
        let selected = self.filter.is_none()
            || std::iter::once(&item.ty)
                .chain(item.arguments.iter())
                .flat_map(type_paths)
                .any(|path| self.selected(&path, old));
        let finding = Finding::new(format!("impl {key}"), reason);
        if selected {
            if breaking {
                self.report.breaks.push(finding);
            } else {
                self.report.additions.push(finding);
            }
        } else if !self
            .report
            .notes
            .iter()
            .any(|note| note == &format!("impl {key}: change is outside the selected exports"))
        {
            self.report.notes.push(format!(
                "impl {key}: change is outside the selected exports"
            ));
        }
    }
    fn imports(&mut self) {
        for (path, old) in &self.old.interface.imports {
            match self.new.interface.imports.get(path) {
                None => self.report.additions.push(Finding::new(
                    format!("import {path}"),
                    "foreign import removed",
                )),
                Some(new) if old != new => self.report.breaks.push(Finding::new(
                    format!("import {path}"),
                    "foreign import signature changed",
                )),
                _ => {}
            }
        }
        for path in self
            .new
            .interface
            .imports
            .keys()
            .filter(|p| !self.old.interface.imports.contains_key(*p))
        {
            self.report.breaks.push(Finding::new(
                format!("import {path}"),
                "unsafe foreign import added",
            ));
        }
    }
    fn targets(&mut self) {
        let names: BTreeSet<_> = self
            .old
            .interface
            .targets
            .keys()
            .chain(self.new.interface.targets.keys())
            .collect();
        for name in names {
            let old = self
                .old
                .interface
                .targets
                .get(name)
                .filter(|x| !x.is_empty());
            let new = self
                .new
                .interface
                .targets
                .get(name)
                .filter(|x| !x.is_empty());
            match (old, new) {
                (Some(old), Some(new)) => {
                    for target in old.iter().filter(|x| !new.contains(x)) {
                        self.report.breaks.push(Finding::new(
                            format!("target {name}/{target}"),
                            "target removed",
                        ));
                    }
                    for target in new.iter().filter(|x| !old.contains(x)) {
                        self.report.additions.push(Finding::new(
                            format!("target {name}/{target}"),
                            "target added",
                        ));
                    }
                }
                (Some(_), None) => self.report.additions.push(Finding::new(
                    format!("target {name}"),
                    "target restriction lifted",
                )),
                (None, Some(_)) => self.report.breaks.push(Finding::new(
                    format!("target {name}"),
                    "target restriction added",
                )),
                (None, None) => {}
            }
        }
    }
}

/// Whether `mir2rs` has to use an opaque wrapper for a shape, from the metadata available to
/// release comparison. This deliberately mirrors the fail-closed reasons that do not require
/// inspecting MIR layouts. Unknown layout failures continue through the normal Debug comparison.
fn is_mir2rs_opaque(shape: &Shape) -> bool {
    if shape.has_owns || !shape.exposed.is_empty() {
        return true;
    }
    if shape.variants.is_none()
        && (shape.fields.is_empty() || shape.has_private() || !shape.ghosts.is_empty())
    {
        return true;
    }
    if !shape.generics.is_empty() || (shape.drop.is_some() && !shape.is_derived_drop) {
        return true;
    }
    fn unsupported(ty: &Type) -> bool {
        match ty {
            Type::Reference { .. } | Type::Pointer { .. } | Type::Dyn(_) | Type::Parameter(_) => {
                true
            }
            Type::Array(element, _) | Type::MaybeUninit(element) => unsupported(element),
            Type::Tuple(parts) => parts.iter().any(unsupported),
            Type::Named { arguments, .. } => arguments.iter().any(unsupported),
            Type::Unit | Type::Never | Type::Float(_) | Type::MaybeNan(_) | Type::Number(_) => {
                false
            }
            Type::Scalar(name) => name == "char",
            Type::Other(_) => true,
        }
    }
    shape.fields.iter().any(|field| unsupported(&field.ty))
        || shape
            .variants
            .iter()
            .flatten()
            .any(|variant| !variant.ghosts.is_empty())
        || shape
            .variants
            .iter()
            .flatten()
            .flat_map(|variant| &variant.fields)
            .any(|field| unsupported(&field.ty))
}

fn is_zst(ty: &Type) -> bool {
    match ty {
        Type::Unit => true,
        Type::Tuple(parts) => parts.iter().all(is_zst),
        Type::Array(element, length) => {
            matches!(length.as_ref(), Type::Number(0)) || is_zst(element)
        }
        Type::Named { path, .. } => matches!(
            path.as_str(),
            "core::marker::PhantomData" | "std::marker::PhantomData"
        ),
        _ => false,
    }
}

/// Compare the Rust modules that take the place of the crates a proof used, by crate, as `[rs.stand-ins]` has them.
///
/// No signature shows such a change, and no proof covers what the new Rust does, so someone has to review each. All count as breaking.
pub fn diff_stand_ins(old: &BTreeMap<String, String>, new: &BTreeMap<String, String>) -> Report {
    let mut report = Report::default();
    let names: BTreeSet<_> = old.keys().chain(new.keys()).collect();
    for name in names {
        let reason = match (old.get(name), new.get(name)) {
            (Some(old), Some(new)) if old == new => continue,
            (Some(old), Some(new)) => {
                format!("`{new}` stands in for it instead of `{old}`, which needs a review")
            }
            (None, Some(new)) => format!(
                "`{new}` stands in for it now, so its Rust is only conditional, which needs a review"
            ),
            (Some(old), None) => {
                format!("`{old}` no longer stands in for it, which needs a review")
            }
            (None, None) => continue,
        };
        let path = format!("stand-in {name}");
        report.breaks.push(Finding::new(path, reason));
    }
    report.finish()
}

/// Compare what callers get of two releases, also by the exports that their manifests have.
pub fn diff_releases(callers: Callers, old: Exported<'_>, new: Exported<'_>) -> Report {
    diff_releases_baseline(callers, old, new, None)
}

/// Compare releases while adapting a historical baseline schema.
#[allow(clippy::too_many_arguments)]
pub fn diff_releases_baseline(
    callers: Callers,
    old: Exported<'_>,
    new: Exported<'_>,
    baseline_schema: Option<u32>,
) -> Report {
    let filter = ExportFilter::new(old.exports.iter().cloned());
    let mut report = compare_for(
        callers,
        old.package,
        new.package,
        Some(&filter),
        baseline_schema,
    );
    let old_set: BTreeSet<_> = old.exports.iter().collect();
    let new_set: BTreeSet<_> = new.exports.iter().collect();
    for path in old_set.difference(&new_set) {
        report
            .breaks
            .push(Finding::new(format!("export {path}"), "export removed"));
    }
    for path in new_set.difference(&old_set) {
        report
            .additions
            .push(Finding::new(format!("export {path}"), "export added"));
    }
    // Each language by itself, as an export that a binding lacked can be gone for the others.
    for export in old_set.intersection(&new_set) {
        let path = format!("ffi export {export}");
        if new.refused.contains(*export) && !old.refused.contains(*export) {
            report.breaks.push(Finding::new(path, "export was refused"));
        } else if old.refused.contains(*export) && !new.refused.contains(*export) {
            report
                .additions
                .push(Finding::new(path, "export refusal was lifted"));
        }
    }
    let [was_zeroed, is_zeroed] = [old, new].map(|it| it.zeroed.iter().collect::<BTreeSet<_>>());
    let constructors = |path: &str, change| {
        Finding::new(
            format!("type {path}"),
            format!("zeroed_box and zeroed_vec {change}"),
        )
    };
    for path in was_zeroed.difference(&is_zeroed) {
        report.breaks.push(constructors(path, "removed"));
    }
    for path in is_zeroed.difference(&was_zeroed) {
        report.additions.push(constructors(path, "added"));
    }
    report.finish()
}

/// Whether the safe boundary hides this type behind an opaque wrapper for Rust callers.
/// This mirrors the shape-level part of `rattle-lower`'s `Kind` selection. Unsupported field
/// surfaces are already refused before a release can be published, so the remaining metadata
/// decides whether changing an attribute can affect Rust pattern matching.
fn is_opaque(shape: &Shape) -> bool {
    if shape.variants.is_none() && (shape.fields.is_empty() || shape.has_private()) {
        return true;
    }
    if shape.has_owns || !shape.exposed.is_empty() || !shape.ghosts.is_empty() {
        return true;
    }
    let copy = shape.derives.iter().any(|it| it == "Copy");
    // `rattle-lower::safe::Builder::value` rejects this as linear, so Rust gets an opaque wrapper.
    if shape.drop.is_none() && !copy {
        return true;
    }
    shape.drop.is_some() && !shape.is_derived_drop && !copy
}

fn safe_added_field(field: &rattle_ir::interface::Field, old: &Shape) -> bool {
    let added = &field.ty;
    let old_has_float = old.fields.iter().any(|it| contains_float(&it.ty))
        || old
            .variants
            .iter()
            .flatten()
            .flat_map(|it| &it.fields)
            .any(|it| contains_float(&it.ty));
    !contains_custom_named(added)
        && (!contains_float(added) || old_has_float)
        && rattle_ir::surface::Surface::read_for_rust(added, None).is_ok()
}

fn contains_float(ty: &Type) -> bool {
    matches!(ty, Type::Float(_) | Type::MaybeNan(_))
        || ty.parts().iter().any(|it| contains_float(it))
}

fn contains_custom_named(ty: &Type) -> bool {
    if let Type::Named { path, .. } = ty {
        let of = path.split("::").next().unwrap_or_default();
        if !rattle_ir::stdlib::names().contains(&of) {
            return true;
        }
    }
    ty.parts().iter().any(|it| contains_custom_named(it))
}

/// Whether `mir2rs` gives a struct `RefUnwindSafe`, or nothing if safe Rust can't have it, as it is generic or linear. An enum has no
/// private part, so its own fields show what it is.
fn is_ref_unwind_safe(package: &Package, path: &str, shape: &Shape) -> Option<bool> {
    if shape.variants.is_some() || !shape.generics.is_empty() || shape.is_linear() {
        return None;
    }
    // Its wrapper has no cell.
    if shape.derives.iter().any(|it| it == "Copy") {
        return Some(true);
    }
    let mut types = Types::new(&package.program);
    let id = types.intern(MirType::Named(path.to_owned(), Vec::new()));
    Some(RefUnwindSafety::new(&package.interface).holds(&mut types, id))
}

fn type_paths(ty: &Type) -> Vec<String> {
    let mut out = Vec::new();
    if let Some(path) = ty.path() {
        out.push(path.to_owned());
    }
    for part in ty.parts() {
        out.extend(type_paths(part));
    }
    out
}
fn fields_equal(a: &[rattle_ir::interface::Field], b: &[rattle_ir::interface::Field]) -> bool {
    a.len() == b.len()
        && a.iter()
            .zip(b)
            .all(|(x, y)| x.is_public == y.is_public && x.name == y.name && x.ty == y.ty)
}

fn signature_types(sig: &Signature) -> Vec<String> {
    let mut out = Vec::new();
    let mut add = |t: &Type| out.extend(type_paths(t));
    if let Some(owner) = &sig.owner {
        add(&owner.ty)
    }
    if let Some(t) = &sig.receiver {
        add(t)
    }
    for p in &sig.parameters {
        add(&p.ty)
    }
    add(&sig.result);
    out
}
fn is_conversion(it: &Impl) -> bool {
    it.trait_name.ends_with("::From")
        || it.trait_name.ends_with("::TryFrom")
        || it.trait_name == "From"
        || it.trait_name == "TryFrom"
}
fn key_impl(it: &Impl) -> String {
    format!("{} for {:?}<{:?}>", it.trait_name, it.ty, it.arguments)
}
fn clauses(path: &str, old: &[String], new: &[String], mut emit: impl FnMut(Finding, bool)) {
    let count = |items: &[String]| {
        let mut out: BTreeMap<(String, bool), usize> = BTreeMap::new();
        for item in items {
            let star = item.ends_with('*');
            *out.entry((item.trim_end_matches('*').to_owned(), star))
                .or_default() += 1;
        }
        out
    };
    let a = count(old);
    let b = count(new);
    let keys: BTreeSet<_> = a.keys().chain(b.keys()).cloned().collect();
    for (keyword, star) in keys {
        let ac = a.get(&(keyword.clone(), star)).copied().unwrap_or(0);
        let bc = b.get(&(keyword.clone(), star)).copied().unwrap_or(0);
        if ac > bc {
            let promise = matches!(keyword.as_str(), "ensures" | "total_if" | "panics_only_if");
            for _ in 0..ac - bc {
                emit(
                    Finding::new(path, format!("clause {keyword} removed")),
                    promise,
                );
            }
        } else if bc > ac {
            let promise = matches!(keyword.as_str(), "ensures" | "total_if" | "panics_only_if");
            for _ in 0..bc - ac {
                emit(
                    Finding::new(path, format!("clause {keyword} added")),
                    !promise,
                );
            }
        }
    }
    let names: BTreeSet<_> = old
        .iter()
        .map(|x| x.trim_end_matches('*'))
        .chain(new.iter().map(|x| x.trim_end_matches('*')))
        .collect();
    for keyword in names {
        let a_star = old
            .iter()
            .filter(|x| x.trim_end_matches('*') == keyword && x.ends_with('*'))
            .count();
        let a_plain = old
            .iter()
            .filter(|x| x.trim_end_matches('*') == keyword && !x.ends_with('*'))
            .count();
        let b_star = new
            .iter()
            .filter(|x| x.trim_end_matches('*') == keyword && x.ends_with('*'))
            .count();
        let b_plain = new
            .iter()
            .filter(|x| x.trim_end_matches('*') == keyword && !x.ends_with('*'))
            .count();
        if (a_star > b_star && b_plain > a_plain) || (a_plain > b_plain && b_star > a_star) {
            emit(
                Finding::new(path, format!("clause {keyword} changed starred form")),
                true,
            );
        }
    }
}

#[cfg(test)]
mod test;
