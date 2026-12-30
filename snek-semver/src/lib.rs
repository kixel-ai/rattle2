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
    /// Another language, by `snek ffi`. It can't see `RefUnwindSafe`.
    Foreign,
}

const UNCHECKED: [&str; 7] = [
    "public constants",
    "traits",
    "type aliases",
    "re-exports",
    "non-From/TryFrom trait impls",
    "AnTT contract expression bodies",
    "bounds of generic From/TryFrom impls",
];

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

/// Compare two snapshots for Rust callers, optionally restricting gates to reachable export roots.
pub fn compare(old: &Package, new: &Package, filter: Option<&ExportFilter>) -> Report {
    compare_for(Callers::Rust, old, new, filter)
}

fn compare_for(
    callers: Callers,
    old: &Package,
    new: &Package,
    filter: Option<&ExportFilter>,
) -> Report {
    let mut c = Comparator {
        callers,
        old,
        new,
        filter,
        report: Report::default(),
    };
    c.run();
    c.report.finish()
}
/// Alias useful to callers that have a list from `[rs].exports` directly.
pub fn diff_with_exports(old: &Package, new: &Package, exports: Option<&[String]>) -> Report {
    let filter = exports.map(|it| ExportFilter::new(it.iter().cloned()));
    compare(old, new, filter.as_ref())
}

struct Comparator<'a> {
    callers: Callers,
    old: &'a Package,
    new: &'a Package,
    filter: Option<&'a ExportFilter>,
    report: Report,
}
impl<'a> Comparator<'a> {
    fn run(&mut self) {
        self.functions();
        self.types();
        self.impls();
        self.imports();
        self.targets();
    }
    fn selected(&self, path: &str, old: bool) -> bool {
        let Some(filter) = self.filter else {
            return true;
        };
        if filter
            .exports
            .iter()
            .any(|root| root == path || path.starts_with(&(root.to_owned() + "::")))
        {
            return true;
        }
        let pkg = if old { self.old } else { self.new };
        let mut seen = BTreeSet::new();
        let mut queue: VecDeque<String> = filter.exports.iter().cloned().collect();
        while let Some(root) = queue.pop_front() {
            if !seen.insert(root.clone()) {
                continue;
            }
            if root == path {
                return true;
            }
            if let Some(sig) = pkg.interface.functions.get(&root) {
                for ty in signature_types(sig) {
                    if ty == path || ty.starts_with(&(path.to_owned() + "::")) {
                        return true;
                    }
                    if pkg.interface.types.contains_key(&ty) {
                        queue.push_back(ty);
                    }
                }
            }
            if let Some(shape) = pkg.interface.types.get(&root) {
                for field in shape.fields.iter().filter(|field| field.is_public) {
                    for ty in type_paths(&field.ty) {
                        if ty == path {
                            return true;
                        }
                        if pkg.interface.types.contains_key(&ty) {
                            queue.push_back(ty);
                        }
                    }
                }
                for variant in shape.variants.iter().flatten() {
                    for field in &variant.fields {
                        for ty in type_paths(&field.ty) {
                            if ty == path {
                                return true;
                            }
                            if pkg.interface.types.contains_key(&ty) {
                                queue.push_back(ty);
                            }
                        }
                    }
                }
            }
        }
        false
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
        for tr in ["Copy", "Drop"] {
            let a = old.derives.iter().any(|x| x == tr) || (tr == "Drop" && old.drop.is_some());
            let b = new.derives.iter().any(|x| x == tr) || (tr == "Drop" && new.drop.is_some());
            if a && !b {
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
                if all_public {
                    self.gate(
                        path,
                        false,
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
            self.gate(
                path,
                false,
                Finding::new(&p, format!("enum variant {name} added")),
                true,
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
                || new_values
                    .iter()
                    .any(|(name, value)| old_values.get(name) != Some(value))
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
            // A v1 baseline has none.
            if let Some(new_item) = new.get(key)
                && let (Some(was), Some(is)) = (&old_item.error, &new_item.error)
                && was != is
            {
                self.impl_finding(key, new_item, true, "TryFrom error type changed");
            }
        }
    }
    fn impl_finding(&mut self, key: &str, item: &Impl, old: bool, reason: &str) {
        let selected = self.filter.is_none()
            || std::iter::once(&item.ty)
                .chain(item.arguments.iter())
                .flat_map(type_paths)
                .any(|path| self.selected(&path, old));
        let finding = Finding::new(format!("impl {key}"), reason);
        if selected {
            if reason.ends_with("added") {
                self.report.additions.push(finding);
            } else {
                self.report.breaks.push(finding);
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

/// What a crate's `snek.toml` says of the surface that its MIR package doesn't have.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Lists {
    /// `[rs] exports`.
    pub exports: Vec<String>,
    /// `[ffi] refused`.
    pub refused: Vec<String>,
    /// `[rs] zeroed`, whose types have a `zeroed_box` and a `zeroed_vec` in Rust.
    pub zeroed: Vec<String>,
}

/// Compare snapshots while also comparing the old and new manifest lists.
pub fn diff_with_lists(
    callers: Callers,
    old: &Package,
    new: &Package,
    old_lists: &Lists,
    new_lists: &Lists,
) -> Report {
    let (old_exports, new_exports) = (&old_lists.exports, &new_lists.exports);
    let (old_refused, new_refused) = (&old_lists.refused, &new_lists.refused);
    let filter = ExportFilter::new(old_exports.iter().cloned());
    let mut report = compare_for(callers, old, new, Some(&filter));
    let old_set: BTreeSet<_> = old_exports.iter().collect();
    let new_set: BTreeSet<_> = new_exports.iter().collect();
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
    for path in new_refused.iter().filter(|path| {
        !old_refused.contains(path) && old_set.contains(path) && new_set.contains(path)
    }) {
        report.breaks.push(Finding::new(
            format!("ffi export {path}"),
            "export was refused",
        ));
    }
    let [was_zeroed, is_zeroed] =
        [old_lists, new_lists].map(|it| it.zeroed.iter().collect::<BTreeSet<_>>());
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
mod tests {
    use super::*;
    use rattle_ir::interface::{self, Field, Form, Impl, Shape, Signature, Variant};
    use rattle_ir::syntax::{Definition, Program, Repr};

    fn package() -> Package {
        Package {
            program: Program::default(),
            interface: interface::Interface {
                name: "demo".into(),
                ..Default::default()
            },
        }
    }
    fn function(total: bool) -> Signature {
        Signature {
            clauses: vec![],
            docs: vec!["docs".into()],
            generics: vec![],
            is_total: total,
            is_unsafe: false,
            lifetimes: vec![],
            owner: None,
            parameters: vec![],
            receiver: None,
            result: Type::Unit,
            source: vec![],
        }
    }
    fn shape() -> Shape {
        Shape {
            derives: vec![],
            docs: vec![],
            drop: None,
            is_derived_drop: false,
            c_order: vec![],
            exposed: vec![],
            fields: vec![],
            generics: vec![],
            ghosts: vec![],
            has_owns: false,
            implements: vec![],
            is_send: true,
            is_sync: true,
            lifetimes: vec![],
            reprs: vec![],
            variances: vec![],
            variants: None,
        }
    }
    #[test]
    fn committed_package_self_diff_smoke() {
        let mut root = std::env::current_dir().expect("current directory");
        while !root.join("rattle/boundary/mir/rpkg.sha256").is_file() {
            let Some(parent) = root.parent() else { return };
            root = parent.to_owned();
        }
        let package =
            rattle_ir::proof::package(&root.join("rattle/boundary")).expect("committed package");
        let report = diff(&package, &package);
        assert_eq!(report.level, Level::None);
        assert!(report.breaks.is_empty() && report.additions.is_empty());
        let exports: Vec<_> = package
            .interface
            .functions
            .keys()
            .take(2)
            .cloned()
            .collect();
        let lists = Lists {
            exports,
            ..Lists::default()
        };
        let scoped = diff_with_lists(Callers::Rust, &package, &package, &lists, &lists);
        assert_eq!(scoped.level, Level::None);
        assert!(scoped.breaks.is_empty() && scoped.additions.is_empty());
    }

    #[test]
    fn v1_baseline_adapter_compares_with_v2() {
        let mut root = std::env::current_dir().expect("current directory");
        while !root.join("rattle/boundary/mir/rpkg.sha256").is_file() {
            let Some(parent) = root.parent() else { return };
            root = parent.to_owned();
        }
        let bytes = rattle_ir::proof::json(&root.join("rattle/boundary")).expect("package");
        let current = Package::read(&bytes).expect("v2 package");
        let mut old: Value = serde_json::from_slice(&bytes).expect("package JSON");
        old["schema_version"] = Value::from(1);
        let interface = old["interface"].as_object_mut().expect("interface");
        interface.remove("declared");
        interface.remove("drop_trait");
        interface.remove("fn_trait");
        interface.remove("fn_mut_trait");
        interface.remove("needs_64bit");
        for shape in interface["types"]
            .as_object_mut()
            .expect("types")
            .values_mut()
            .filter_map(Value::as_object_mut)
        {
            shape.remove("is_derived_drop");
            shape.remove("c_order");
            shape.remove("variances");
        }
        for item in interface["impls"].as_array_mut().expect("impls") {
            let item = item.as_object_mut().expect("impl");
            item.remove("method_path");
            item.remove("error");
        }
        for item in old["program"].as_array_mut().expect("program") {
            let Some(definition) = item.get_mut("type").and_then(Value::as_object_mut) else {
                continue;
            };
            let Some(discriminants) = definition.get("discriminants").and_then(Value::as_array)
            else {
                continue;
            };
            let implicit: Vec<_> = (0..discriminants.len()).map(Value::from).collect();
            if *discriminants == implicit {
                definition.insert("discriminants".into(), Value::Array(Vec::new()));
            }
        }
        let old = read_v1(&serde_json::to_vec(&old).expect("v1 JSON")).expect("v1 baseline");
        let same = diff(&old, &current);
        assert!(same.breaks.is_empty(), "{same:?}");
        // What v1 took for invariant.
        let mut additions = same.additions.iter();
        assert!(additions.any(|it| it.path == "type boundary::owned::Reader"));
        assert!(additions.all(|it| it.reason.contains("was invariant and is ")));

        let mut changed = current.clone();
        let removed = changed
            .interface
            .functions
            .keys()
            .next()
            .cloned()
            .expect("a function");
        changed.interface.functions.remove(&removed);
        let report = diff(&old, &changed);
        assert!(
            report
                .breaks
                .iter()
                .any(|finding| finding.path == format!("function {removed}")),
            "{report:?}"
        );
    }

    #[test]
    fn v1_baseline_keeps_explicit_discriminants_and_deep_bodies() {
        let depth = 500;
        let body = format!(
            r#"{}{{"return":0}}{}"#,
            r#"{"block":["#.repeat(depth),
            "]}".repeat(depth)
        );
        let json = format!(
            r#"{{"schema_version":1,"targets":{{}},"interface":{{"functions":{{}},"impls":[],"imports":{{}},"name":"demo","types":{{"demo::S":{{"derives":["Drop"],"docs":[],"drop":"demo::S::impl-Drop::drop","exposed":[],"fields":[],"generics":[],"ghosts":[],"has_owns":false,"implements":[],"is_send":true,"is_sync":true,"lifetimes":[],"reprs":[],"variants":null}}}}}},
            "program":[{{"function":{{"body":[{body}],"entry":null,"generics":{{"parameters":0,"terms":[]}},"hint":[],"name":"demo::f","parameters":["u32"],"result":"u32","variables":[]}}}},
            {{"type":{{"align":1,"discriminants":[4,9],"generics":{{"parameters":0,"terms":[]}},"hides_niche":false,"name":"demo::E","orders":[],"tag":null,"valid":null,"variants":[[],[]]}}}},
            {{"type":{{"align":1,"discriminants":[],"generics":{{"parameters":0,"terms":[]}},"hides_niche":false,"name":"demo::I","orders":[],"tag":null,"valid":null,"variants":[[],[]]}}}}]}}"#
        );
        let old = read_v1(json.as_bytes()).expect("v1 baseline");
        let numbers = |name: &str| &old.program.definitions[name].repr.discriminants;
        assert_eq!(numbers("demo::E"), &[4, 9]);
        assert_eq!(numbers("demo::I"), &[0, 1]);
        assert!(old.program.functions["demo::f"].body.is_ok());
        assert!(old.interface.types["demo::S"].is_derived_drop);
        read_v1(
            json.replace(r#""schema_version":1"#, r#""schema_version":2"#)
                .as_bytes(),
        )
        .expect_err("only v1");
    }

    #[test]
    fn v2_type_metadata_has_breaking_changes() {
        let report = |old: Shape, new: Shape| {
            let (mut a, mut b) = (package(), package());
            a.interface.types.insert("T".into(), old);
            b.interface.types.insert("T".into(), new);
            diff(&a, &b)
        };
        let breaks = |report: &Report, reason: &str| {
            report.breaks.iter().any(|it| it.reason.contains(reason))
        };

        let derived = Shape {
            derives: vec!["PartialEq".into()],
            implements: vec!["PartialEq".into()],
            ..shape()
        };
        let manual = Shape {
            derives: vec![],
            ..derived.clone()
        };
        assert!(breaks(
            &report(derived.clone(), manual.clone()),
            "derived PartialEq became manual"
        ));
        assert!(report(manual, derived).breaks.is_empty());

        let derived = Shape {
            drop: Some("T::impl-Drop::drop".into()),
            is_derived_drop: true,
            ..shape()
        };
        // The path of a written impl can be the same.
        let custom = Shape {
            is_derived_drop: false,
            ..derived.clone()
        };
        assert!(breaks(
            &report(derived.clone(), custom.clone()),
            "derived Drop became custom"
        ));
        assert!(report(custom, derived).breaks.is_empty());

        let private = |name: &str, ty: Type| Field {
            docs: vec![],
            is_public: false,
            name: name.into(),
            ty,
        };
        let c = |fields: Vec<Field>, order: [&str; 2]| Shape {
            reprs: vec!["C".into()],
            c_order: order.map(String::from).to_vec(),
            fields,
            ..shape()
        };
        let number = || Type::Scalar("u32".into());
        let old = c(
            vec![private("a", number()), private("b", number())],
            ["a", "b"],
        );
        let layout = "repr(C) field layout changed";
        let moved = c(
            vec![private("b", number()), private("a", number())],
            ["b", "a"],
        );
        assert!(breaks(&report(old.clone(), moved), layout));
        let retyped = c(
            vec![private("a", number()), private("b", Type::Unit)],
            ["a", "b"],
        );
        assert!(breaks(&report(old.clone(), retyped), layout));
        // MIR has the public fields first, so only the source order shows that one moved past a private one.
        let mut mixed = old.clone();
        mixed.fields[0].is_public = true;
        let past = Shape {
            c_order: vec!["b".into(), "a".into()],
            ..mixed.clone()
        };
        assert!(breaks(&report(mixed.clone(), past.clone()), layout));
        // A v1 baseline has no source order.
        let v1 = Shape {
            c_order: vec![],
            ..mixed
        };
        assert!(report(v1, past).breaks.is_empty());
    }

    #[test]
    fn a_lifetime_that_varies_less_is_breaking() {
        use Variance::{Contravariant, Covariant, Invariant};
        let level = |old, new| {
            let (mut a, mut b) = (package(), package());
            for (package, variance) in [(&mut a, old), (&mut b, new)] {
                let shape = Shape {
                    lifetimes: vec!["'a".into(), "'b".into()],
                    variances: vec![Covariant, variance],
                    ..shape()
                };
                package.interface.types.insert("T".into(), shape);
            }
            let report = diff(&a, &b);
            let all: Vec<_> = report.breaks.iter().chain(&report.additions).collect();
            assert!(all.iter().all(|it| it.reason.contains("lifetime 'b was")));
            (report.breaks.len(), report.additions.len())
        };
        for it in [Covariant, Contravariant] {
            assert_eq!(level(Invariant, it), (0, 1));
            assert_eq!(level(it, Invariant), (1, 0));
            assert_eq!(level(it, it), (0, 0));
        }
        assert_eq!(level(Covariant, Contravariant), (1, 0));
        assert_eq!(level(Contravariant, Covariant), (1, 0));
    }

    /// The package that `mirtext` wrote for `boundary`, with other private fields in its MIR.
    #[test]
    fn what_a_borrow_can_change_is_breaking() {
        let mut root = std::env::current_dir().expect("current directory");
        while !root.join("rattle/boundary/mir/rpkg.sha256").is_file() {
            let Some(parent) = root.parent() else { return };
            root = parent.to_owned();
        }
        let journal = "boundary::owned::Journal";
        let package = rattle_ir::proof::package(&root.join("rattle/boundary")).expect("a package");
        let with = |of: &str| {
            let mut package = package.clone();
            let own = package.program.definitions[&format!("boundary::owned::{of}")].clone();
            package.program.definitions.insert(journal.into(), own);
            package
        };
        // A `Shelf` has a `Journal`.
        let both = |reason: &str| {
            [journal, "boundary::values::Shelf"]
                .map(|it| Finding::new(format!("type {it}"), reason))
        };
        // A `Cell`, a `Mutex`, an `Rc` and a raw pointer.
        for of in ["Counter", "Vault", "Shared", "Address"] {
            let changed = with(of);
            let report = diff(&package, &changed);
            assert_eq!(report.level, Level::Breaking, "{of}");
            assert_eq!(report.breaks, both("lost RefUnwindSafe"), "{of}");
            let report = diff(&changed, &package);
            assert_eq!(report.level, Level::Additive, "{of}");
            assert_eq!(report.additions, both("gained RefUnwindSafe"), "{of}");
            assert_eq!(diff(&changed, &changed).level, Level::None, "{of}");
        }
        // A `&[u8]`, and a number beside the bytes.
        for of in ["Reader", "Loan"] {
            assert_eq!(diff(&package, &with(of)).level, Level::None, "{of}");
        }
        // Outside the exports, it is only a note.
        let exports = ["boundary::owned::impl-Counter::new".to_owned()];
        let report = diff_with_exports(&package, &with("Counter"), Some(&exports));
        assert_eq!(report.level, Level::None);
        assert!(!report.notes.is_empty());
    }

    #[test]
    fn self_diff_is_none() {
        let p = package();
        let r = diff(&p, &p);
        assert_eq!(r.level, Level::None);
        assert!(r.breaks.is_empty());
        assert_eq!(r.unchecked.len(), 7);
    }
    #[test]
    fn function_rules() {
        let mut a = package();
        let mut b = package();
        a.interface
            .functions
            .insert("demo::f".into(), function(true));
        b.interface
            .functions
            .insert("demo::f".into(), function(false));
        let r = diff(&a, &b);
        assert_eq!(r.level, Level::Breaking);
        assert!(r.breaks.iter().any(|x| x.reason.contains("totality")));
    }
    #[test]
    fn clauses_are_directional_and_star_is_breaking() {
        let mut a = package();
        let mut b = package();
        let mut x = function(true);
        let mut y = function(true);
        x.clauses = vec!["requires".into(), "ensures".into()];
        y.clauses = vec!["requires*".into(), "ensures".into(), "where".into()];
        a.interface.functions.insert("f".into(), x);
        b.interface.functions.insert("f".into(), y);
        let r = diff(&a, &b);
        assert!(r.breaks.iter().any(|x| x.reason.contains("starred")));
        assert!(r.breaks.iter().any(|x| x.reason.contains("where")));
    }
    #[test]
    fn type_fields_and_traits() {
        let mut a = package();
        let mut b = package();
        let mut old = shape();
        let mut new = shape();
        old.fields = vec![Field {
            docs: vec![],
            is_public: true,
            name: "x".into(),
            ty: Type::Unit,
        }];
        new.fields = vec![];
        old.implements = vec!["Clone".into()];
        a.interface.types.insert("T".into(), old);
        b.interface.types.insert("T".into(), new);
        let r = diff(&a, &b);
        assert!(r.breaks.iter().any(|x| x.reason.contains("field")));
        assert!(r.breaks.iter().any(|x| x.reason.contains("Clone")));
    }
    #[test]
    fn enum_discriminants_are_from_program() {
        let mut a = package();
        let mut b = package();
        a.interface.types.insert(
            "E".into(),
            Shape {
                variants: Some(vec![]),
                ..shape()
            },
        );
        b.interface.types.insert(
            "E".into(),
            Shape {
                variants: Some(vec![]),
                ..shape()
            },
        );
        let d = Definition {
            generics: Default::default(),
            variants: vec![],
            repr: Repr {
                discriminants: vec![1],
                ..Default::default()
            },
        };
        a.program.definitions.insert("E".into(), d.clone());
        let mut d2 = d;
        d2.repr.discriminants = vec![2];
        b.program.definitions.insert("E".into(), d2);
        let r = diff(&a, &b);
        assert!(r.breaks.iter().any(|x| x.reason.contains("discriminant")));
    }
    #[test]
    fn scope_puts_internal_changes_in_notes() {
        let mut a = package();
        let mut b = package();
        a.interface
            .functions
            .insert("internal".into(), function(true));
        b.interface
            .functions
            .insert("internal".into(), function(false));
        let filter = ExportFilter::new(["public"]);
        let r = compare(&a, &b, Some(&filter));
        assert!(r.breaks.is_empty());
        assert!(!r.notes.is_empty());
    }
    #[test]
    fn export_list_changes_are_reported() {
        let p = package();
        let old = Lists {
            exports: vec!["old".into(), "refused".into()],
            ..Lists::default()
        };
        let new = Lists {
            exports: vec!["new".into(), "refused".into()],
            refused: vec!["refused".into()],
            ..Lists::default()
        };
        let r = diff_with_lists(Callers::Rust, &p, &p, &old, &new);
        assert!(r.breaks.iter().any(|x| x.reason.contains("removed")));
        assert!(r.breaks.iter().any(|x| x.reason.contains("refused")));
        assert!(r.additions.iter().any(|x| x.reason.contains("added")));
    }

    #[test]
    fn zeroed_constructors_are_public_api() {
        let p = package();
        let lists = |all: &[&str]| Lists {
            zeroed: all.iter().map(|it| it.to_string()).collect(),
            ..Lists::default()
        };
        let level = |old: &[&str], new: &[&str]| {
            let report = diff_with_lists(Callers::Rust, &p, &p, &lists(old), &lists(new));
            let all = report.breaks.into_iter().chain(report.additions);
            (
                report.level,
                all.map(|it| it.to_string()).collect::<Vec<_>>(),
            )
        };
        assert_eq!(level(&["c::T"], &["c::T"]), (Level::None, vec![]));
        let (added, what) = level(&[], &["c::T"]);
        assert_eq!(added, Level::Additive);
        assert!(
            what[0].contains("c::T") && what[0].contains("zeroed_box"),
            "{what:?}"
        );
        let (removed, what) = level(&["c::T", "c::U"], &["c::T"]);
        assert_eq!((removed, what.len()), (Level::Breaking, 1));
        assert!(what[0].contains("c::U"), "{what:?}");
    }

    #[test]
    fn focused_interface_rules_have_expected_levels() {
        let level = |old: Package, new: Package| diff(&old, &new).level;

        let mut old = package();
        let mut new = old.clone();
        let mut old_shape = shape();
        old_shape.fields = vec![Field {
            docs: vec!["old docs".into()],
            is_public: false,
            name: "private".into(),
            ty: Type::Unit,
        }];
        let mut new_shape = old_shape.clone();
        new_shape.docs = vec!["new docs".into()];
        new_shape.fields.push(Field {
            docs: vec![],
            is_public: false,
            name: "also_private".into(),
            ty: Type::Unit,
        });
        old.interface.types.insert("T".into(), old_shape);
        new.interface.types.insert("T".into(), new_shape);
        assert_eq!(level(old, new), Level::None);

        let mut old = package();
        let mut new = old.clone();
        let mut old_shape = shape();
        old_shape.fields = vec![Field {
            docs: vec![],
            is_public: true,
            name: "x".into(),
            ty: Type::Unit,
        }];
        let mut new_shape = old_shape.clone();
        new_shape.fields.push(Field {
            docs: vec![],
            is_public: false,
            name: "private".into(),
            ty: Type::Unit,
        });
        old.interface.types.insert("T".into(), old_shape);
        new.interface.types.insert("T".into(), new_shape);
        assert_eq!(level(old, new), Level::Breaking);

        let mut old = package();
        let mut new = old.clone();
        let mut old_shape = shape();
        old_shape.fields = vec![Field {
            docs: vec![],
            is_public: false,
            name: "x".into(),
            ty: Type::Unit,
        }];
        let mut new_shape = old_shape.clone();
        new_shape.fields[0].is_public = true;
        old.interface.types.insert("T".into(), old_shape);
        new.interface.types.insert("T".into(), new_shape);
        assert_eq!(level(old, new), Level::Additive);

        let mut old = package();
        let mut new = old.clone();
        old.interface
            .targets
            .insert("linux".into(), vec!["x86".into()]);
        new.interface.targets.insert("linux".into(), vec![]);
        assert_eq!(level(old, new), Level::Additive);
        let mut old = package();
        let mut new = old.clone();
        old.interface.targets.insert("linux".into(), vec![]);
        new.interface
            .targets
            .insert("linux".into(), vec!["x86".into()]);
        assert_eq!(level(old, new), Level::Breaking);

        let mut old = package();
        let mut new = old.clone();
        let variant_a = |name: &str| Variant {
            docs: vec![],
            fields: vec![],
            form: Form::Unit,
            ghosts: vec![],
            name: name.into(),
        };
        old.interface.types.insert(
            "E".into(),
            Shape {
                variants: Some(vec![variant_a("A"), variant_a("B")]),
                ..shape()
            },
        );
        new.interface.types.insert(
            "E".into(),
            Shape {
                variants: Some(vec![variant_a("B"), variant_a("A")]),
                ..shape()
            },
        );
        let definition = Definition {
            generics: Default::default(),
            variants: vec![],
            repr: Repr {
                discriminants: vec![1, 2],
                ..Default::default()
            },
        };
        old.program
            .definitions
            .insert("E".into(), definition.clone());
        new.program.definitions.insert("E".into(), definition);
        assert_eq!(level(old, new), Level::Breaking);

        let mut old = package();
        let mut new = old.clone();
        old.interface.types.insert("T".into(), shape());
        new.interface.types.insert(
            "T".into(),
            Shape {
                is_send: false,
                is_sync: false,
                has_owns: true,
                ..shape()
            },
        );
        assert_eq!(level(old, new), Level::Breaking);
        let mut old = package();
        let mut new = old.clone();
        old.interface.types.insert(
            "T".into(),
            Shape {
                is_send: false,
                is_sync: false,
                has_owns: true,
                ..shape()
            },
        );
        new.interface.types.insert("T".into(), shape());
        assert_eq!(level(old, new), Level::Additive);

        let mut old = package();
        let mut new = old.clone();
        old.interface.imports.insert("ffi".into(), function(true));
        assert_eq!(level(old, new.clone()), Level::Additive);
        new.interface.imports.insert("ffi".into(), function(false));
        assert_eq!(level(package(), new), Level::Breaking);

        let mut old = package();
        let new = old.clone();
        old.interface.impls.push(Impl {
            method_path: "from".into(),
            error: None,
            arguments: vec![Type::Unit],
            is_bounded: false,
            module: "m".into(),
            trait_name: "From".into(),
            ty: Type::Unit,
        });
        assert_eq!(level(old, new), Level::Breaking);
        let old = package();
        let mut new = package();
        new.interface.impls.push(Impl {
            method_path: "try_from".into(),
            error: Some(Type::Unit),
            arguments: vec![Type::Unit],
            is_bounded: false,
            module: "m".into(),
            trait_name: "TryFrom".into(),
            ty: Type::Unit,
        });
        assert_eq!(level(old, new), Level::Additive);

        let mut old = package();
        let mut new = old.clone();
        let c_field = |name: &str| Field {
            docs: vec![],
            is_public: true,
            name: name.into(),
            ty: Type::Unit,
        };
        old.interface.types.insert(
            "C".into(),
            Shape {
                fields: vec![c_field("a"), c_field("b")],
                reprs: vec!["C".into()],
                ..shape()
            },
        );
        new.interface.types.insert(
            "C".into(),
            Shape {
                fields: vec![c_field("b"), c_field("a")],
                reprs: vec!["C".into()],
                ..shape()
            },
        );
        assert_eq!(level(old, new), Level::Breaking);

        let mut old = package();
        let mut new = old.clone();
        let mut old_function = function(true);
        old_function.clauses = vec!["ensures".into(), "ensures".into()];
        let mut new_function = function(true);
        new_function.clauses = vec!["ensures".into()];
        old.interface.functions.insert("f".into(), old_function);
        new.interface.functions.insert("f".into(), new_function);
        assert_eq!(level(old, new), Level::Breaking);

        let mut old = package();
        let mut new = old.clone();
        let mut old_function = function(true);
        old_function.clauses = vec![];
        let mut new_function = function(true);
        new_function.clauses = vec!["ensures".into()];
        old.interface.functions.insert("f".into(), old_function);
        new.interface.functions.insert("f".into(), new_function);
        assert_eq!(level(old, new), Level::Additive);
    }

    #[test]
    fn each_change_of_a_stand_in_is_breaking() {
        let map = |all: &[(&str, &str)]| {
            all.iter()
                .map(|it| (it.0.to_owned(), it.1.to_owned()))
                .collect::<BTreeMap<_, _>>()
        };
        let old = map(&[("clock", "ours::clock"), ("tls", "ours::tls")]);
        assert_eq!(diff_stand_ins(&old, &old).level, Level::None);
        for (new, why) in [
            (map(&[("clock", "ours::clock")]), "no longer stands in"),
            (
                map(&[("clock", "ours::clock"), ("tls", "other::tls")]),
                "instead of `ours::tls`",
            ),
            (
                map(&[
                    ("clock", "ours::clock"),
                    ("tls", "ours::tls"),
                    ("aead", "ours::aead"),
                ]),
                "only conditional",
            ),
        ] {
            let report = diff_stand_ins(&old, &new);
            assert_eq!(report.level, Level::Breaking);
            assert_eq!(report.breaks.len(), 1);
            assert!(report.breaks[0].reason.contains(why), "{report:?}");
        }
    }

    #[test]
    fn scope_reaches_public_field_types_and_leaves_private_changes_unchecked() {
        let mut old = package();
        let mut new = old.clone();
        let mut old_t = shape();
        old_t.fields = vec![Field {
            docs: vec![],
            is_public: true,
            name: "value".into(),
            ty: Type::Unit,
        }];
        let mut new_t = old_t.clone();
        new_t.fields[0].ty = Type::Never;
        old.interface.types.insert("T".into(), old_t);
        new.interface.types.insert("T".into(), new_t);
        old.interface.functions.insert(
            "f".into(),
            Signature {
                result: Type::Named {
                    arguments: vec![],
                    lifetimes: vec![],
                    path: "T".into(),
                },
                ..function(true)
            },
        );
        new.interface.functions = old.interface.functions.clone();
        let report = compare(&old, &new, Some(&ExportFilter::new(["f"])));
        assert!(report.breaks.iter().any(|f| f.path == "type T"));
    }

    #[test]
    fn function_signature_and_clause_keywords_are_directional() {
        let with_function = |sig: Signature| {
            let mut package = package();
            package.interface.functions.insert("f".into(), sig);
            package
        };
        let mut old = package();
        let mut new = package();
        let mut old_sig = function(true);
        old_sig.parameters.push(rattle_ir::interface::Parameter {
            name: "x".into(),
            ty: Type::Unit,
        });
        old.interface.functions.insert("f".into(), old_sig.clone());
        let mut docs_only = old_sig.clone();
        docs_only.docs.push("new docs".into());
        docs_only.parameters[0].name = "renamed".into();
        new.interface.functions.insert("f".into(), docs_only);
        let report = diff(&old, &new);
        assert_eq!(report.level, Level::None);

        for (keyword, addition, removal) in [
            ("ensures", Level::Additive, Level::Breaking),
            ("total_if", Level::Additive, Level::Breaking),
            ("panics_only_if", Level::Additive, Level::Breaking),
            ("requires", Level::Breaking, Level::Additive),
            ("where", Level::Breaking, Level::Additive),
            ("unknown", Level::Breaking, Level::Additive),
        ] {
            let mut a = package();
            let mut b = package();
            let mut added = function(true);
            added.clauses = vec![keyword.into()];
            a.interface.functions.insert("f".into(), function(true));
            b.interface.functions.insert("f".into(), added);
            assert_eq!(diff(&a, &b).level, addition, "adding {keyword}");
            assert_eq!(diff(&b, &a).level, removal, "removing {keyword}");

            let mut starred = function(true);
            starred.clauses = vec![format!("{keyword}*")];
            let mut plain = function(true);
            plain.clauses = vec![keyword.into()];
            let a = with_function(plain);
            let b = with_function(starred);
            assert_eq!(diff(&a, &b).level, Level::Breaking, "starred {keyword}");
            assert_eq!(diff(&b, &a).level, Level::Breaking, "unstarred {keyword}");
        }

        let a = with_function(old_sig);
        let mut b = package();
        b.interface.functions.insert("f".into(), function(true));
        assert_eq!(diff(&a, &b).level, Level::Breaking);
        let mut total = function(false);
        let mut not_unsafe = function(true);
        total.is_total = true;
        not_unsafe.is_unsafe = true;
        assert_eq!(
            diff(&with_function(function(false)), &with_function(total)).level,
            Level::Additive
        );
        assert_eq!(
            diff(&with_function(not_unsafe), &with_function(function(true))).level,
            Level::Additive
        );
    }

    #[test]
    fn another_error_of_a_conversion_is_breaking() {
        let of = |error: Option<Type>| {
            let mut package = package();
            package.interface.impls.push(Impl {
                method_path: "try_from".into(),
                error,
                arguments: vec![Type::Unit],
                is_bounded: false,
                module: "m".into(),
                trait_name: "TryFrom".into(),
                ty: Type::Unit,
            });
            package
        };
        let (unit, never) = (of(Some(Type::Unit)), of(Some(Type::Never)));
        let report = diff(&unit, &never);
        assert_eq!(report.breaks.len(), 1);
        assert!(report.breaks[0].reason.contains("error type changed"));
        assert!(diff(&unit, &unit).breaks.is_empty());
        // A v1 baseline has none.
        assert!(diff(&of(None), &unit).breaks.is_empty());
    }

    #[test]
    fn conversion_bounds_are_breaking_when_tightened() {
        let conversion = |bounded| Impl {
            method_path: "from".into(),
            error: None,
            arguments: vec![Type::Unit],
            is_bounded: bounded,
            module: "m".into(),
            trait_name: "From".into(),
            ty: Type::Unit,
        };
        let mut old = package();
        let mut new = package();
        old.interface.impls.push(conversion(false));
        new.interface.impls.push(conversion(true));
        let report = diff(&old, &new);
        assert_eq!(report.level, Level::Breaking);
        assert!(report.breaks.iter().any(|f| f.reason.contains("tightened")));
    }
}
