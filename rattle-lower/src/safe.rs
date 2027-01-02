//! Opt-in safe library exports. Resolve the source types, conversions and drops before monomorphization.
//! The Rust and foreign bindings use the same decisions about ownership, layout and derived traits.

use crate::export::{ExportSchema, ExportedFunction};
use crate::library::{LibraryModules, crate_of, name_of};
use crate::mono::{CallTarget, ConstantTarget, DispatchArm, DispatchId, ValidatedUnit};
use rattle_ir::arms::Instance;
use rattle_ir::interface::{self, Form, Impl, Interface, NON_ZERO, RANGE, Shape, Variant};
use rattle_ir::layout::{Abi, Layout};
use rattle_ir::surface::{LINEAR, STRING, Surface, VEC, ValueShape};
use rattle_ir::types::{Id, Result, Type, Types};
use rattle_ir::unwind::RefUnwindSafety;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::rc::Rc;

/// The allocator of a `Vec` that crosses. Rust frees its block, so this has to be the one that `rt` has.
const GLOBAL: &str = "alloc::alloc::Global";
const GLOBAL_ALLOCATOR: &str = "alloc::alloc::impl-Allocator-for-Global";

/// What a public type of the crate is in Rust.
#[derive(Debug, Clone)]
pub enum Kind {
    /// Rust can only pass its values on. If all its fields are public, this is why it isn't a [`Value`].
    Opaque(Option<String>),
    Value(Value),
}

/// A struct or an enum with nothing to hide. Rust has one of its own, with the same variants and fields.
#[derive(Debug, Clone)]
pub struct Value {
    /// The one variant of a struct has no name.
    pub variants: Vec<(String, Form, Vec<Part>)>,
    /// How Rust lays it out just as MIR does, if it can.
    pub memory: Option<Memory>,
    pub traits: Traits,
}

/// A layout that the Rust reference fixes, by `#[repr(C)]` for a struct and by an integer for an enum.
#[derive(Debug, Clone)]
pub struct Memory {
    /// The integer that is an enum's tag. Each variant is then a `#[repr(C)]` struct of the tag and its fields.
    pub tag: Option<&'static str>,
    /// The order of each variant's fields.
    pub orders: Vec<Vec<usize>>,
}

#[derive(Debug, Clone)]
pub struct Part {
    pub name: String,
    pub docs: Vec<String>,
    pub surface: Surface,
    pub id: Id,
}

/// What a type can derive.
#[derive(Debug, Clone, Copy)]
pub struct Traits {
    pub clone: bool,
    pub debug: bool,
    /// Whether Rust can derive `Debug` for translated values. Rattle/FFI `Debug` remains separate
    /// because its implementation may expose private fields.
    pub rust_debug: bool,
    pub partial_eq: bool,
    pub eq: bool,
    pub hash: bool,
}

impl Traits {
    pub const ALL: Traits = Traits {
        clone: true,
        debug: true,
        rust_debug: true,
        partial_eq: true,
        eq: true,
        hash: true,
    };

    pub fn and(self, other: Traits) -> Traits {
        Traits {
            clone: self.clone && other.clone,
            debug: self.debug && other.debug,
            rust_debug: self.rust_debug && other.rust_debug,
            partial_eq: self.partial_eq && other.partial_eq,
            eq: self.eq && other.eq,
            hash: self.hash && other.hash,
        }
    }
}

/// A type of the library that the safe boundary exposes.
#[derive(Debug, Clone)]
pub struct Named<'p> {
    pub ty: Id,
    pub path: String,
    pub module: Option<String>,
    /// What each language calls it: the end of its path, or what `[rs.types]` says. No other type of the module has it.
    pub name: String,
    pub shape: &'p Shape,
    pub kind: Rc<Kind>,
    pub numbers: &'p [i64],
    pub is_copy: bool,
    pub is_eq: bool,
    pub is_hash: bool,
    /// Its crate opted in, and [`Builder::check_zeros`] found that zeros are a value of it.
    pub is_zeroed: bool,
    /// Whether nothing that it owns can change through a `&`, as [`RefUnwindSafety`] finds.
    pub is_ref_unwind_safe: bool,
    /// Field projections to compare when an opaque type is made up only of numbers.
    pub compared: Vec<Vec<usize>>,
}

#[derive(Debug, Clone)]
pub struct Conversion<'p> {
    pub owner: Id,
    pub source: &'p Impl,
    pub path: &'p str,
    pub from: Surface,
    pub to: Surface,
    pub error: Option<Surface>,
}

/// Whether a Rust value can lend its storage directly to MIR. The same rule governs lists in foreign bindings.
pub fn exact(surface: &Surface, named: &mut impl FnMut(&str) -> Result<bool>) -> Result<bool> {
    Ok(match surface {
        Surface::Unit | Surface::Float(_) | Surface::MaybeNan(_) => true,
        Surface::Scalar(name) | Surface::NonZero(name) => !name.ends_with("128"),
        // Rust gives `None` the zero that the number can't be. `Inspect::is_same` checks that MIR does too.
        Surface::Option(inner) => matches!(&**inner, Surface::NonZero(_)) && exact(inner, named)?,
        Surface::Array { element, .. } => exact(element, named)?,
        Surface::Named { path, .. } => named(path)?,
        _ => false,
    })
}

impl Kind {
    pub fn exact(&self) -> bool {
        match self {
            Kind::Opaque(_) => true,
            Kind::Value(it) => it.memory.is_some(),
        }
    }
}

/// How Rust can lend a value that MIR lays out differently for one call.
#[derive(Debug)]
pub enum Lending {
    /// A shared borrow suffices. Any buffers stay in place.
    Shared,
    /// Only an exclusive borrow can move this value out and put it back.
    Exclusive,
    /// The indicated vector would need element conversion, even for an exclusive borrow.
    Deep(String),
}

impl ExportSchema<'_> {
    pub fn named_type(&self, id: Id) -> Result<&Named<'_>> {
        self.named
            .iter()
            .find(|it| it.ty == id)
            .ok_or_else(|| format!("no public type for {id:?}"))
    }

    fn named_by_path(&self, path: &str) -> Result<&Named<'_>> {
        self.named
            .iter()
            .find(|it| it.path == path)
            .ok_or_else(|| format!("no public type for {path}"))
    }

    pub fn is_exact(&self, surface: &Surface) -> Result<bool> {
        exact(surface, &mut |path| {
            Ok(self.named_by_path(path)?.kind.exact())
        })
    }

    /// Inline fields can be rebuilt on the stack. A vector must lend its entire
    /// allocation unchanged, so stop at its element and require one layout.
    pub fn lending(&self, surface: &Surface) -> Result<Lending> {
        use Lending::{Deep, Exclusive, Shared};
        let mut how = Shared;
        match surface {
            Surface::Vec(element) => {
                if !self.is_exact(element)? {
                    // Two source types may share a short name and be renamed by [rs.types].
                    let vector = surface.rust_with(&|_, path| path.to_owned());
                    return Ok(Deep(format!("`{vector}`")));
                }
            }
            Surface::Slice { is_mut: true, .. }
            | Surface::Reference { is_mut: true, .. }
            | Surface::Callback(_) => return Ok(Exclusive),
            Surface::Named { path, .. } => {
                let named = self.named_by_path(path)?;
                let Kind::Value(value) = &*named.kind else {
                    // An opaque value may change through a shared reference.
                    return Ok(if named.is_copy { Shared } else { Exclusive });
                };
                for (variant, _, parts) in &value.variants {
                    for part in parts {
                        match self.lending(&part.surface)? {
                            Shared => {}
                            Exclusive => how = Exclusive,
                            Deep(why) => {
                                let mut owner = named.name.clone();
                                if !variant.is_empty() {
                                    owner += &format!("::{variant}");
                                }
                                return Ok(Deep(format!("{why} in field `{owner}.{}`", part.name)));
                            }
                        }
                    }
                }
            }
            Surface::Tuple(_)
            | Surface::Array { .. }
            | Surface::Option(_)
            | Surface::Result(..) => {
                for part in surface.parts() {
                    match self.lending(part)? {
                        Shared => {}
                        Exclusive => how = Exclusive,
                        deep @ Deep(_) => return Ok(deep),
                    }
                }
            }
            Surface::Unit
            | Surface::Scalar(_)
            | Surface::Float(_)
            | Surface::MaybeNan(_)
            | Surface::NonZero(_)
            | Surface::Range(_)
            | Surface::Slice { is_mut: false, .. }
            | Surface::Reference { is_mut: false, .. }
            | Surface::Str { .. }
            | Surface::String => {}
        }
        Ok(how)
    }
}

impl ValidatedUnit<'_> {
    /// Where an external table can be used. Follow calls and method pointers from
    /// exports borrowing a callback. Indirect calls can reach any addressed body.
    pub fn callback_dispatches(&self) -> Result<BTreeSet<DispatchId>> {
        let mut pending = Vec::new();
        for (_, export) in self.exports.functions() {
            if export
                .parameters
                .iter()
                .any(|it| it.crossing == crate::export::Crossing::Callback)
                || export.result.crossing == crate::export::Crossing::Callback
            {
                pending.push(export.function.ok_or("a callback export was not lowered")?);
            }
        }
        let mut seen = BTreeSet::new();
        let mut indirect = false;
        let mut found = BTreeSet::new();
        while let Some(id) = pending.pop() {
            if !seen.insert(id) {
                continue;
            }
            let function = &self.program[id];
            let scope = &function.scope;
            if !scope.opened.is_empty() {
                return Err(format!(
                    "no translation for WithWitness reachable by an external callback in {}",
                    function.path
                ));
            }
            for target in scope.constants.values().flatten() {
                if let ConstantTarget::Dispatch(_) = target {
                    return Err(format!(
                        "no translation for external callback constant dispatch in {}",
                        function.path
                    ));
                }
            }
            for call in scope.calls.values().flatten() {
                match *call {
                    CallTarget::Direct(next) => pending.push(next),
                    CallTarget::Indirect if !indirect => {
                        indirect = true;
                        pending.extend(self.program.functions().map(|(id, _)| id));
                    }
                    CallTarget::Indirect => {}
                    CallTarget::Dispatch(id) if found.insert(id) => {
                        for (_, arm) in self.program[id].arms.as_ref().map_err(Clone::clone)? {
                            if let DispatchArm::Function(next) = arm {
                                pending.push(*next);
                            }
                        }
                    }
                    CallTarget::Dispatch(_) => {}
                }
            }
        }
        Ok(found)
    }
}

struct Builder<'a, 'p> {
    source: Boundary<'p>,
    interface: &'p Interface,
    types: &'a mut Types<'p>,
    /// Whether the boundary is checked as safe Rust. The web backend uses the same
    /// kind selection with its own boundary checks after lowering.
    for_rust: bool,
    kinds: HashMap<Id, Option<Result<Rc<Kind>>>>,
    unwind: RefUnwindSafety<'p>,
    pending: Vec<(Id, String, usize)>,
    entries: Vec<Instance>,
    converted: BTreeSet<usize>,
}

/// Rust and the foreign bindings both need a usable name for each parameter.
fn check_name(index: usize, name: &str) -> Result<()> {
    let is_plain = name.starts_with(|it: char| it.is_ascii_alphabetic() || it == '_')
        && name
            .chars()
            .all(|it| it.is_ascii_alphanumeric() || it == '_')
        && name.contains(|it| it != '_');
    if is_plain {
        return Ok(());
    }
    let number = index + 1;
    Err(match name {
        "_" => format!("its parameter {number} has no name, which a caller would need"),
        _ => format!("its parameter {number} is called `{name}`, which isn't a plain name"),
    })
}

/// What a library or a web package exports, and all that says which types can cross.
#[derive(Clone, Copy, Debug)]
pub struct Boundary<'p> {
    pub interface: &'p Interface,
    pub modules: &'p LibraryModules,
    /// The Rust module that takes the place of a Rattle crate.
    pub stand_ins: &'p BTreeMap<String, String>,
    /// What `[rs.types]` calls a type, by its path. The web names each by the path itself.
    pub names: &'p BTreeMap<String, String>,
}

pub(crate) fn prepare<'p>(
    source: Boundary<'p>,
    types: &mut Types<'p>,
    exports: &mut ExportSchema<'p>,
) -> Result<Vec<Instance>> {
    prepare_with(source, types, exports, true)
}

fn prepare_with<'p>(
    source: Boundary<'p>,
    types: &mut Types<'p>,
    exports: &mut ExportSchema<'p>,
    for_rust: bool,
) -> Result<Vec<Instance>> {
    exports.for_rust = for_rust;
    let mut builder = Builder {
        source,
        interface: source.interface,
        types,
        for_rust,
        kinds: HashMap::new(),
        unwind: RefUnwindSafety::new(source.interface),
        pending: Vec::new(),
        entries: Vec::new(),
        converted: BTreeSet::new(),
    };
    for (at, module) in source.modules.iter().enumerate() {
        for path in &module.exports {
            let failed = |error| format!("can't export {path}: {error}");
            let signature = exports
                .signature(path)
                .ok_or_else(|| failed("it isn't a public function of the crate".into()))?;
            rattle_ir::written::check(signature, false).map_err(failed)?;
            signature.check_elided().map_err(failed)?;
            if for_rust {
                for (index, parameter) in signature.parameters.iter().enumerate() {
                    check_name(index, &parameter.name).map_err(failed)?;
                }
            }
            let id = exports
                .add_in(builder.types, path, &[], Some(at))
                .map_err(failed)?;
            builder.function(exports.function(id), at).map_err(failed)?;
        }
    }
    if !for_rust {
        let named: Vec<_> = exports
            .types()
            .filter_map(|(_, it)| {
                let Surface::Named { path, .. } = &it.written else {
                    return None;
                };
                source.interface.types.contains_key(path).then(|| {
                    let at = source
                        .modules
                        .iter()
                        .position(|module| module.of == crate_of(path))
                        .unwrap_or_default();
                    (it.written.clone(), at)
                })
            })
            .collect();
        for (surface, at) in named {
            builder.include(&surface, at)?;
        }
    }
    let mut done = 0;
    while let Some((id, name, at)) = builder.pending.get(done).cloned() {
        done += 1;
        let named = builder
            .named(id, at, exports)
            .map_err(|error| format!("can't export the type {name}: {error}"))?;
        exports.named.push(named);
    }
    if for_rust {
        builder.zeroed(exports)?;
        check_types(source.names, &exports.named)?;
        for (id, it) in exports.functions() {
            exports
                .check_boundary(id, true)
                .map_err(|error| format!("can't export {}: {error}", it.path))?;
        }
    } else {
        for (_, it) in exports.types() {
            if let Some(drop) = it.shape.and_then(|shape| shape.drop.as_ref()) {
                builder.entries.push((drop.clone(), Vec::new()));
            }
        }
    }
    check_aliases(exports)?;
    Ok(builder.entries)
}

/// Checks the names of the types, of which each module has one namespace.
fn check_types(aliases: &BTreeMap<String, String>, named: &[Named]) -> Result<()> {
    let of = |it: &Named| match &it.module {
        Some(name) => format!(" of the module `{name}`"),
        None => String::new(),
    };
    let mut names: HashMap<(&Option<String>, &str), &Named> = HashMap::new();
    for it in named {
        if let Some(other) = names.insert((&it.module, &it.name), it) {
            return Err(format!(
                "can't export {} and {}, which have one name in Rust{}. `[rs.types]` can give each its own",
                other.path,
                it.path,
                of(it)
            ));
        }
    }
    // Rust and the foreign bindings call a borrow of `T` a `TRef`. Only they know whether they write one of this type.
    for it in named {
        let lender = it.name.strip_suffix("Ref");
        if let Some(lender) = lender.and_then(|name| names.get(&(&it.module, name)))
            && [&it.path, &lender.path]
                .iter()
                .any(|it| aliases.contains_key(*it))
        {
            return Err(format!(
                "can't export {} as `{}`{}, which is what a borrow of {} is called",
                it.path,
                it.name,
                of(it),
                lender.path
            ));
        }
    }
    Ok(())
}

/// An alias must not give two functions or two types one name.
fn check_aliases(exports: &ExportSchema) -> Result<()> {
    let functions = exports.functions().map(|(_, it)| it.path.as_str());
    let types = exports.named.iter().map(|it| it.path.as_str());
    let mut known = HashMap::new();
    for path in functions.chain(types) {
        let name = exports.aliases.apply(path);
        if let Some(other) = known.insert(name.clone(), path)
            && other != path
        {
            return Err(format!("the aliases call both {other} and {path} `{name}`"));
        }
    }
    Ok(())
}

/// Selects the same named export schema for a caller that inspects MIR layouts directly, such as
/// the WebAssembly backend. It keeps the source names and drop roots without imposing Rust's
/// reference and representation restrictions on that caller.
pub fn prepare_web<'p>(
    source: Boundary<'p>,
    types: &mut Types<'p>,
    exports: &mut ExportSchema<'p>,
) -> Result<Vec<Instance>> {
    prepare_with(source, types, exports, false)
}

impl<'p> Builder<'_, 'p> {
    fn function(&mut self, it: &ExportedFunction, at: usize) -> Result<()> {
        if let Some(owner) = &it.owner {
            self.include(owner, at)?;
        }
        let mut callback = false;
        for parameter in &it.parameters {
            let surface = parameter.written.as_ref().map_err(Clone::clone)?;
            if self.for_rust {
                self.check(surface, parameter.ty)?;
            }
            self.include(surface, at)?;
            if let Surface::Callback(it) = surface {
                callback = true;
                if !self.for_rust {
                    continue;
                }
                for part in it.parameters.iter().chain([&*it.result]) {
                    let id = self
                        .target(part)
                        .map_err(|error| format!("a callback's `{}`: {error}", part.rust()))?;
                    self.check(part, id)
                        .map_err(|error| format!("a callback's `{}`: {error}", part.rust()))?;
                }
            }
        }
        let result = it.result.written.as_ref().map_err(Clone::clone)?;
        if self.for_rust && callback && self.may_borrow(result) {
            return Err("its result could keep the callback".into());
        }
        if self.for_rust {
            self.check(result, it.result.ty)?;
        }
        self.include(result, at)
    }

    fn include(&mut self, surface: &Surface, at: usize) -> Result<()> {
        if let Surface::Named { name, path, .. } = surface {
            let ty = self.target(surface)?;
            let modules = self.source.modules;
            let home = modules.iter().position(|it| it.of == crate_of(path));
            match self.pending.iter().find(|it| it.0 == ty) {
                Some(&(_, _, first)) if home.is_none() && first != at => {
                    let names = [first, at].map(|i| modules.name(i).unwrap_or("the crate"));
                    return Err(crate::library::twice(path, names));
                }
                None => self.pending.push((ty, name.clone(), home.unwrap_or(at))),
                _ => {}
            }
        } else if let Surface::Callback(it) = surface {
            for part in it.named() {
                self.include(part, at)?;
            }
        } else {
            for part in surface.parts() {
                self.include(part, at)?;
            }
        }
        Ok(())
    }

    fn named(&mut self, id: Id, at: usize, exports: &mut ExportSchema<'p>) -> Result<Named<'p>> {
        let path = self.path_of(id)?;
        let kind = self.kind(id)?;
        let shape = &self.interface.types[&path];
        let is_copy = self.is_copy(id)?;
        match &*kind {
            Kind::Opaque(_) if self.for_rust && !is_copy => {
                let drop = shape.drop.as_ref().ok_or(LINEAR)?;
                self.entries.push((drop.clone(), Vec::new()));
            }
            Kind::Value(value) => {
                for part in value.variants.iter().flat_map(|it| &it.2) {
                    self.include(&part.surface, at)?;
                }
            }
            _ => {}
        }
        if self.for_rust {
            for (index, it) in self.interface.impls.iter().enumerate() {
                let mut all = it.arguments.iter().chain([&it.ty]);
                if all.any(|it| it.any(&|ty| ty.path() == Some(&path)))
                    && self.converted.insert(index)
                    && let Some(own) = self.conversion(id, it, exports)?
                {
                    self.include(&own.from, at)?;
                    self.include(&own.to, at)?;
                    if let Some(error) = &own.error {
                        self.include(error, at)?;
                    }
                    self.entries.push((own.path.to_owned(), vec![]));
                    exports.conversions.push(own);
                }
            }
        }
        let numbers = &self
            .types
            .program
            .definitions
            .get(&path)
            .ok_or_else(|| format!("the type {path} isn't in the input"))?
            .repr
            .discriminants;
        let is_eq = self.is_eq(id)?;
        let compared = if is_eq && matches!(&*kind, Kind::Opaque(_)) {
            self.numbers(id, &[])?.ok_or("no numeric fields for Eq")?
        } else {
            Vec::new()
        };
        Ok(Named {
            ty: id,
            name: name_of(self.source.names, &path),
            path,
            module: self.source.modules.name(at).map(str::to_owned),
            shape,
            kind,
            numbers,
            is_copy,
            is_eq,
            is_hash: self.is_hash(id)?,
            is_zeroed: false,
            is_ref_unwind_safe: self.unwind.holds(self.types, id),
            compared,
        })
    }

    /// Marks the types that the manifests say safe Rust can make of zeros, or fails if it can't.
    fn zeroed(&mut self, exports: &mut ExportSchema<'p>) -> Result<()> {
        for module in self.source.modules.iter() {
            for (at, path) in module.zeroed.iter().enumerate() {
                let failed = |error: String| format!("can't make {path} of zeros: {error}");
                if module.zeroed[..at].contains(path) {
                    return Err(failed("`zeroed` lists it twice".into()));
                }
                let Some(it) = exports.named.iter_mut().find(|it| it.path == *path) else {
                    if self.interface.types.contains_key(path) && !module.has_all_exports {
                        continue;
                    }
                    return Err(failed("no export has a public type of this path".into()));
                };
                self.check_zeros(it.ty, &it.name).map_err(failed)?;
                it.is_zeroed = true;
            }
        }
        Ok(())
    }

    /// Fails unless zeros are a value of this type in MIR and in Rust, for which nothing has to be proved. This lists all that is
    /// known to be so, and refuses the rest. `place` says where it is.
    fn check_zeros(&mut self, id: Id, place: &str) -> Result<()> {
        let refused = |why: &str| Err(format!("`{place}` {why}"));
        let (path, arguments) = match self.types.get(id).clone() {
            Type::Unit
            | Type::Bool
            | Type::Usize
            | Type::Isize
            | Type::Int(_)
            | Type::Float(_)
            | Type::MaybeNan(_) => return Ok(()),
            Type::Array(element, _) => return self.check_zeros(element, &format!("{place}[_]")),
            Type::RawPointer | Type::NonNull => return refused("is a pointer or a reference"),
            Type::Named(path, arguments) => (path, arguments),
            Type::MaybeUninit(_) | Type::Simd(..) | Type::Const(_) | Type::Witness(..) => {
                return refused(&format!("is `{}`, which has no rule", self.types.name(id)));
            }
        };
        if let Some(fields) = self.tuple(id)? {
            for (at, field) in fields.into_iter().enumerate() {
                self.check_zeros(field, &format!("{place}.{at}"))?;
            }
            return Ok(());
        }
        if path == NON_ZERO {
            return refused("is a `NonZero`, which can't be zero");
        }
        let definition = self.types.program.definitions.get(&path);
        if let Some((first, last)) = definition.and_then(|it| it.repr.valid)
            && first != 0
        {
            return refused(&format!(
                "is a `{path}`, whose number is from {first} to {last}"
            ));
        }
        let interface: &Interface = self.interface;
        // Rattle records the invariants of no other type.
        let Some(shape) = interface.types.get(&path) else {
            return refused(&format!(
                "is a `{}`, which isn't a public type of a crate of ours, so nothing here says whether it has an invariant",
                self.types.name(id)
            ));
        };
        if shape.variants.is_some() || !self.is_struct(id)? {
            return refused(&format!(
                "is the enum `{path}`, for which zeros may be no tag"
            ));
        }
        if shape.has_owns {
            return refused(&format!(
                "is a `{path}`, whose own `Owns` can be an invariant that zeros break"
            ));
        }
        if let Some(ghost) = shape.ghosts.first() {
            return refused(&format!(
                "is a `{path}`, whose invariant `{ghost}` zeros could break"
            ));
        }
        if !self.is_copy(id)? {
            return refused(&format!(
                "is a `{path}`, which isn't `Copy`, so it may own something"
            ));
        }
        // `#[derive(Drop)]` only drops what the fields have, which is nothing in a `Copy` struct.
        if shape.drop.is_some() && !shape.is_derived_drop {
            return refused(&format!("is a `{path}`, which has a destructor of its own"));
        }
        if let Some(it) = shape.lifetimes.first() {
            return refused(&format!("is a `{path}`, which borrows for `{it}`"));
        }
        let variants = self.types.variants(&path, &arguments)?;
        let [fields] = &variants[..] else {
            return refused(&format!("has {} variants in its MIR", variants.len()));
        };
        if fields.len() != shape.fields.len() {
            return refused(&format!("has {} fields in its MIR", fields.len()));
        }
        for (field, own) in shape.fields.iter().zip(fields.clone()) {
            self.check_zeros(own, &format!("{place}.{}", field.name))?;
        }
        Ok(())
    }

    /// What a public type of the crate is in Rust, or why it can't be anything.
    pub fn kind(&mut self, id: Id) -> Result<Rc<Kind>> {
        match self.kinds.get(&id) {
            Some(Some(it)) => return it.clone(),
            Some(None) => return Err(format!("{} holds itself", self.types.name(id))),
            None => {}
        }
        self.kinds.insert(id, None);
        let kind = self.find_kind(id).map(Rc::new);
        self.kinds.insert(id, Some(kind.clone()));
        kind
    }

    fn find_kind(&mut self, id: Id) -> Result<Kind> {
        let path = self.path_of(id)?;
        let interface: &Interface = self.interface;
        let name = path.split("::").next().unwrap_or_default();
        if self.source.stand_ins.contains_key(name) {
            return Err(format!(
                "{path} is of a crate that a Rust module stands in for"
            ));
        }
        let shape = interface
            .types
            .get(&path)
            .ok_or_else(|| format!("{path} isn't a public type of the crate"))?;
        match shape.value_shape(self.for_rust) {
            ValueShape::Refused(error) => return Err(error),
            ValueShape::Opaque(reason) => return Ok(Kind::Opaque(reason)),
            ValueShape::Value => {}
        }
        if let Some(variants) = &shape.variants {
            return Ok(match self.value(id, &path, shape, variants) {
                Ok(it) => Kind::Value(it),
                // The web backend reads the layout itself, and refuses what it has no binding for.
                Err(error) if !self.for_rust => Kind::Opaque(Some(error)),
                Err(error) => return Err(error),
            });
        }
        let is_tuple = shape.fields[0].name == "0";
        let only = Variant {
            name: String::new(),
            docs: Vec::new(),
            form: if is_tuple { Form::Tuple } else { Form::Named },
            fields: shape.fields.clone(),
            ghosts: shape.ghosts.clone(),
        };
        Ok(match self.value(id, &path, shape, &[only]) {
            Ok(it) => Kind::Value(it),
            Err(error) => Kind::Opaque(Some(error)),
        })
    }

    /// Safe Rust can make any value of a type with these variants, so none may break what Rattle's proof assumes of one.
    fn value(&mut self, id: Id, path: &str, shape: &Shape, variants: &[Variant]) -> Result<Value> {
        let part = |variant: &str, field: &str| match variant {
            "" => format!("its field `{field}`"),
            _ => format!("its field `{variant}.{field}`"),
        };
        let whole = |variant: &str| match variant {
            "" => "it".to_string(),
            _ => format!("its variant `{variant}`"),
        };
        let own = self.types.variants(path, &[])?;
        if own.len() != variants.len() || own.is_empty() {
            return Err(format!("its MIR has {} variants", own.len()));
        }

        let mut markers = [true, true];
        let mut traits = Traits::ALL;
        let mut is_exact = shape.variants.is_some() || self.is_struct(id)?;
        let given = &self.types.program.definitions[path].repr.orders;
        let (mut found, mut orders) = (Vec::new(), Vec::new());
        for (index, (variant, own)) in variants.iter().zip(&own).enumerate() {
            let mut owners = 0;
            if own.len() != variant.fields.len() {
                return Err(format!(
                    "{} has {} fields in its MIR",
                    whole(&variant.name),
                    own.len()
                ));
            }
            let mut parts = Vec::new();
            for (field, &own) in variant.fields.iter().zip(own) {
                let (ty, docs) = (&field.ty, field.docs.clone());
                let field = &field.name;
                let refused = |error: String| format!("{}: {error}", part(&variant.name, field));
                let surface = shape.field_surface(ty).map_err(refused)?;
                self.check(&surface, own).map_err(refused)?;
                markers[0] &= self.is_marked(&surface, own, true)?;
                markers[1] &= self.is_marked(&surface, own, false)?;
                // This also finds what a type in it can't be.
                traits = traits.and(self.traits_of(&surface, own).map_err(refused)?);
                is_exact &= self.is_exact(&surface, own).map_err(refused)?;
                owners += usize::from(self.has_drop(&surface, own)?);
                parts.push(Part {
                    name: field.clone(),
                    docs,
                    surface,
                    id: own,
                });
            }
            let order = match given.get(index) {
                Some(it) if !it.is_empty() => it.clone(),
                _ => (0..own.len()).collect(),
            };
            // Fields that have only numbers keep their order, and so do two that Rust drops, in the order that it declares them.
            is_exact &= order.is_sorted() || (variant.form == Form::Named && owners < 2);
            orders.push(order);
            found.push((variant.name.clone(), variant.form, parts));
        }
        for (marker, in_rust, is_proved) in [
            ("Send", markers[0], shape.is_send),
            ("Sync", markers[1], shape.is_sync),
        ] {
            if in_rust && !is_proved {
                return Err(format!("Rust would make it `{marker}`, and Rattle doesn't"));
            }
        }

        // The crate's own comparison may be another one than Rust would derive.
        for name in &shape.implements {
            if !shape.has_own(name) {
                continue;
            }
            match name.as_str() {
                "PartialEq" => {
                    traits.partial_eq = false;
                    traits.eq = false;
                }
                "Eq" => traits.eq = false,
                "Hash" => traits.hash = false,
                "Clone" => traits.clone = false,
                "Debug" => {
                    traits.debug = false;
                    traits.rust_debug = false;
                }
                _ => return Err(format!("no rule for its `{name}`")),
            }
        }

        let tag = match is_exact && shape.variants.is_some() {
            true => self.tag(id, path)?,
            false => None,
        };
        is_exact &= tag.is_some() == shape.variants.is_some();
        Ok(Value {
            variants: found,
            memory: is_exact.then_some(Memory { tag, orders }),
            traits,
        })
    }

    /// The integer whose `#[repr]` gives a Rust enum MIR's tag, on each target. There is none if MIR has the tag in a niche, or
    /// makes it as large as a field that another target aligns differently.
    fn tag(&mut self, id: Id, path: &str) -> Result<Option<&'static str>> {
        let layouts = self.layouts(id)?;
        let is_first = |it: &Rc<Layout>| {
            it.tag.0 == 0 && it.untagged.is_none() && it.tags.iter().all(Option::is_some)
        };
        if !layouts.iter().all(is_first) {
            return Ok(None);
        }
        let numbers = &self.types.program.definitions[path].repr.discriminants;
        let is_signed = numbers.iter().any(|&it| it < 0);
        let sizes = layouts.each_ref().map(|it| it.tag.1);
        let (unsigned, signed) = match sizes {
            [1, 1, 1] => ("u8", "i8"),
            [2, 2, 2] => ("u16", "i16"),
            [4, 4, 4] => ("u32", "i32"),
            [8, 8, 8] => ("u64", "i64"),
            [4, 4, 8] => ("usize", "isize"),
            _ => return Ok(None),
        };
        let bits = 8 * sizes[0];
        let (least, end) = match is_signed {
            true => (-1i128 << (bits - 1), 1i128 << (bits - 1)),
            false => (0, 1i128 << bits),
        };
        let has_room = numbers.iter().all(|&it| (least..end).contains(&it.into()));
        Ok(has_room.then_some(if is_signed { signed } else { unsigned }))
    }

    /// Whether Rust's type is `Send`, or else `Sync`.
    fn is_marked(&self, surface: &Surface, id: Id, is_send: bool) -> Result<bool> {
        Ok(match (surface, self.types.get(id)) {
            (Surface::Named { .. }, Type::Named(path, _)) => {
                let shape = &self.interface.types[path];
                if is_send {
                    shape.is_send
                } else {
                    shape.is_sync
                }
            }
            // A `&[T]` is `Send` if a `T` is `Sync`.
            (
                Surface::Slice {
                    is_mut, element, ..
                },
                Type::Named(_, arguments),
            ) => self.is_marked(element, arguments[0], is_send && *is_mut)?,
            (Surface::Option(inner) | Surface::Vec(inner), Type::Named(_, arguments)) => {
                self.is_marked(inner, arguments[0], is_send)?
            }
            (Surface::Array { element, .. }, &Type::Array(own, _)) => {
                self.is_marked(element, own, is_send)?
            }
            (Surface::Tuple(fields), Type::Named(_, arguments)) => {
                let mut all = true;
                for (surface, &own) in fields.iter().zip(arguments) {
                    all &= self.is_marked(surface, own, is_send)?;
                }
                all
            }
            (Surface::Result(ok, err), Type::Named(_, arguments)) => {
                self.is_marked(ok, arguments[0], is_send)?
                    && self.is_marked(err, arguments[1], is_send)?
            }
            _ => true,
        })
    }

    /// `TryFrom` or `From`. An interface has no other, as they aren't safe Rust's to call.
    fn conversion(
        &mut self,
        owner: Id,
        it: &'p Impl,
        exports: &mut ExportSchema<'p>,
    ) -> Result<Option<Conversion<'p>>> {
        if !matches!(it.trait_name.as_str(), "TryFrom" | "From") {
            return Err(format!("no rule for its `{}`", it.trait_name));
        }
        let [argument] = &it.arguments[..] else {
            return Err(format!("its `{}` isn't of one type", it.trait_name));
        };
        let whole = format!("{}<{argument}> for {}", it.trait_name, it.ty);
        let refused = |error: String| format!("its `{whole}`: {error}");
        if self.is_internal(argument) {
            return Ok(None);
        }
        if it.is_bounded {
            return Err(refused("no translation for its bounds".into()));
        }
        interface::Signature::check_conversion(argument, &it.ty, it.error.as_ref())
            .map_err(refused)?;
        let from = Surface::read_for_rust(argument, None).map_err(refused)?;
        let to = Surface::read_for_rust(&it.ty, None).map_err(refused)?;
        let (own, ids) = self
            .find_conversion(owner, it, &from, &to)
            .map_err(refused)?;
        // MIR doesn't say what a reference leads to, and only the schema can once the program is frozen.
        for (surface, id) in [&own.from, &own.to].into_iter().chain(&own.error).zip(ids) {
            exports.describe(self.types, surface, id).map_err(refused)?;
        }
        Ok(Some(own))
    }

    /// Whether it is another crate's type that nothing which is exported has. Rust has no such type to convert.
    fn is_internal(&self, ty: &interface::Type) -> bool {
        let Some((of, _)) = ty.path().and_then(|it| it.split_once("::")) else {
            return false;
        };
        let start = format!("{of}::");
        !ty.path()
            .is_some_and(|it| self.interface.types.contains_key(it))
            && !self.source.modules.iter().any(|it| it.of == of)
            && !rattle_ir::stdlib::names().contains(&of)
            && self
                .types
                .program
                .functions
                .keys()
                .any(|it| it.starts_with(&start))
    }

    fn find_conversion(
        &mut self,
        owner: Id,
        it: &'p Impl,
        from: &Surface,
        to: &Surface,
    ) -> Result<(Conversion<'p>, Vec<Id>)> {
        let trait_name = it.trait_name.as_str();
        let program = self.types.program;
        if it.method_path.is_empty() {
            return Err("the interface has no conversion method path".into());
        }
        let path = it.method_path.as_str();
        let function = program
            .functions
            .get(path)
            .ok_or_else(|| format!("its method `{path}` isn't in the MIR"))?;
        if function.generics.parameters > 0 {
            return Err(format!("its method `{path}` has generic parameters"));
        }
        let (parameters, result) = self.types.signature(path, &[])?;
        let [parameter] = parameters[..] else {
            return Err(format!(
                "its method `{path}` has {} parameters",
                parameters.len()
            ));
        };
        let result_type = self.types.get(result).clone();
        let (own, error) = match (trait_name, result_type) {
            ("TryFrom", Type::Named(result_path, arguments))
                if result_path == interface::RESULT && arguments.len() == 2 =>
            {
                let error = arguments[1];
                let declared = it
                    .error
                    .as_ref()
                    .ok_or("its TryFrom impl has no declared error")?;
                let declared = Surface::read_for_rust(declared, None)?;
                self.check(&declared, error)
                    .map_err(|error| format!("its TryFrom::Error is wrong: {error}"))?;
                (arguments[0], Some((error, declared)))
            }
            ("TryFrom", _) => {
                return Err(format!(
                    "its method `{path}` doesn't return core::result::Result"
                ));
            }
            ("From", _) => {
                if it.error.is_some() {
                    return Err("its From impl declares a TryFrom error".into());
                }
                (result, None)
            }
            _ => return Err(format!("no rule for its `{trait_name}`")),
        };
        self.check(from, parameter)?;
        self.check(to, own)?;
        let ids = [parameter, own]
            .into_iter()
            .chain(error.as_ref().map(|it| it.0))
            .collect();
        let error = error.map(|it| it.1);
        let own = Conversion {
            owner,
            source: it,
            path,
            from: from.clone(),
            to: to.clone(),
            error,
        };
        Ok((own, ids))
    }

    pub fn path_of(&self, id: Id) -> Result<String> {
        match self.types.get(id) {
            Type::Named(path, _) => Ok(path.clone()),
            _ => Err(format!("{} isn't the crate's", self.types.name(id))),
        }
    }

    /// What a type that has it as a field can derive.
    pub fn traits_of(&mut self, surface: &Surface, id: Id) -> Result<Traits> {
        let all = Traits::ALL;
        let none = Traits {
            clone: false,
            debug: false,
            rust_debug: false,
            partial_eq: false,
            eq: false,
            hash: false,
        };
        let own = match (surface, self.types.get(id).clone()) {
            (Surface::Float(_) | Surface::MaybeNan(_), _) => {
                return Ok(Traits {
                    eq: false,
                    hash: false,
                    ..all
                });
            }
            (Surface::Reference { .. } | Surface::Callback(_), _) => return Ok(none),
            (Surface::Named { .. }, _) => {
                return Ok(match &*self.kind(id)? {
                    Kind::Value(it) => it.traits,
                    Kind::Opaque(_) => {
                        let is_eq = self.is_eq(id)?;
                        Traits {
                            clone: self.is_copy(id)?,
                            rust_debug: true,
                            partial_eq: is_eq,
                            eq: is_eq,
                            hash: self.is_hash(id)?,
                            ..none
                        }
                    }
                });
            }
            (Surface::Tuple(fields), _) if fields.len() > 12 => return Ok(none),
            (Surface::Tuple(_), _) => self.tuple(id)?.unwrap_or_default(),
            (Surface::Array { .. }, Type::Array(own, _)) => vec![own],
            (_, Type::Named(_, arguments)) => arguments,
            _ => Vec::new(),
        };
        let mut traits = all;
        for (surface, own) in surface.parts().into_iter().zip(own) {
            traits = traits.and(self.traits_of(surface, own)?);
        }
        if let Surface::Slice { is_mut: true, .. } = surface {
            traits.clone = false;
        }
        Ok(traits)
    }

    /// Whether dropping it does anything, for a type that Rust has just as MIR does.
    pub fn has_drop(&self, surface: &Surface, id: Id) -> Result<bool> {
        match (surface, self.types.get(id)) {
            (Surface::Array { element, .. }, &Type::Array(own, _)) => self.has_drop(element, own),
            (Surface::Named { .. }, _) => Ok(!self.is_copy(id)?),
            _ => Ok(false),
        }
    }

    /// Whether Rattle derives `==` for a type of the crate, and Rust's compares the same. One that the crate writes itself, or
    /// that a float has a part in, isn't.
    pub fn is_eq(&mut self, id: Id) -> Result<bool> {
        let path = self.path_of(id)?;
        let derives = &self.interface.types[&path].derives;
        let is_derived =
            ["PartialEq", "Eq"].map(|it| derives.iter().any(|own| own == it)) == [true; 2];
        Ok(is_derived
            && match &*self.kind(id)? {
                Kind::Value(it) => it.traits.partial_eq && it.traits.eq,
                Kind::Opaque(_) => self.is_copy(id)? && self.numbers(id, &[])?.is_some(),
            })
    }

    /// Whether Rust's type can have a hash of what its `==` compares. The crate's own may be another one, which nothing here
    /// translates.
    pub fn is_hash(&mut self, id: Id) -> Result<bool> {
        if !self.is_eq(id)? {
            return Ok(false);
        }
        Ok(match &*self.kind(id)? {
            Kind::Value(it) => it.traits.hash,
            Kind::Opaque(_) => self.has_no_own_hash(id)?,
        })
    }

    /// Whether no crate writes the hash of this type of numbers, nor of a part of it.
    fn has_no_own_hash(&mut self, id: Id) -> Result<bool> {
        let parts = match self.types.get(id).clone() {
            Type::Array(element, _) => vec![element],
            Type::Named(path, arguments) => {
                let shape = self.interface.types.get(&path);
                if shape.is_some_and(|it| it.has_own("Hash")) {
                    return Ok(false);
                }
                self.types.variants(&path, &arguments)?.concat()
            }
            _ => return Ok(true),
        };
        for it in parts {
            if !self.has_no_own_hash(it)? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// Each number of an opaque value, from the place that has it, if it has nothing else. A comparison of these reads no
    /// padding.
    pub fn numbers(&mut self, id: Id, place: &[usize]) -> Result<Option<Vec<Vec<usize>>>> {
        let (path, arguments) = match self.types.get(id).clone() {
            Type::Bool | Type::Int(_) | Type::Usize | Type::Isize => {
                return Ok(Some(vec![place.to_vec()]));
            }
            Type::Array(element, _) => {
                let is_number =
                    !matches!(self.types.get(element), Type::Named(..) | Type::Array(..));
                let own = self.numbers(element, &[])?;
                return Ok(own.filter(|_| is_number).map(|_| vec![place.to_vec()]));
            }
            Type::Named(path, arguments) => (path, arguments),
            _ => return Ok(None),
        };
        let interface: &Interface = self.interface;
        // A comparison of its own could find two equal that differ here.
        let is_derived = |it: &interface::Shape| it.derives.iter().any(|it| it == "PartialEq");
        if !interface.types.get(&path).is_some_and(is_derived) || !self.is_struct(id)? {
            return Ok(None);
        }
        let mut all = Vec::new();
        for (at, own) in self
            .types
            .variants(&path, &arguments)?
            .concat()
            .into_iter()
            .enumerate()
        {
            match self.numbers(own, &[place, &[at]].concat())? {
                Some(it) => all.extend(it),
                None => return Ok(None),
            }
        }
        Ok(Some(all))
    }
}

/// The same checks apply while selecting conversion roots and when matching a callback to a frozen dispatch.
pub trait Inspect {
    fn get(&self, id: Id) -> &Type;
    fn name(&self, id: Id) -> String;
    fn public(&self, path: &str) -> Option<&Shape>;
    fn target(&mut self, surface: &Surface) -> Result<Id>;
    fn is_struct(&self, id: Id) -> Result<bool>;
    fn tuple(&mut self, id: Id) -> Result<Option<Vec<Id>>>;
    fn is_exact(&mut self, surface: &Surface, id: Id) -> Result<bool>;
    fn layouts(&mut self, id: Id) -> Result<[Rc<Layout>; 3]>;

    /// Whether a value of this type could hold a reference that isn't `'static`.
    fn may_borrow(&self, surface: &Surface) -> bool {
        match surface {
            Surface::Unit
            | Surface::Scalar(_)
            | Surface::Float(_)
            | Surface::MaybeNan(_)
            | Surface::NonZero(_)
            | Surface::Range(_)
            | Surface::String => false,
            Surface::Vec(_)
            | Surface::Array { .. }
            | Surface::Tuple(_)
            | Surface::Option(_)
            | Surface::Result(..) => surface.parts().into_iter().any(|it| self.may_borrow(it)),
            // The source may leave its lifetimes out.
            Surface::Named { path, .. } => {
                let shape = self.public(path);
                shape.is_none_or(|it| !it.lifetimes.is_empty() || !it.generics.is_empty())
            }
            Surface::Slice { .. }
            | Surface::Str { .. }
            | Surface::Reference { .. }
            | Surface::Callback(_) => true,
        }
    }

    /// Each lifetime that a value of this type has, or `None` if one has no name, or if the source may have left one out.
    fn named_lifetimes(&self, surface: &Surface) -> Option<BTreeSet<String>> {
        let mut found = BTreeSet::new();
        let mut left = vec![surface];
        while let Some(it) = left.pop() {
            let own = match it {
                Surface::Slice { lifetime, .. }
                | Surface::Str { lifetime }
                | Surface::Reference { lifetime, .. } => std::slice::from_ref(lifetime.as_ref()?),
                Surface::Named {
                    path, lifetimes, ..
                } => {
                    let shape = self.public(path)?;
                    if !shape.generics.is_empty() || shape.lifetimes.len() != lifetimes.len() {
                        return None;
                    }
                    lifetimes
                }
                // It is only for one call.
                Surface::Callback(_) => return None,
                _ => &[],
            };
            if own.iter().any(|it| interface::is_elided(it)) {
                return None;
            }
            found.extend(own.iter().cloned());
            left.extend(it.parts());
        }
        Some(found)
    }

    fn is_wide(&self, id: Id) -> bool {
        match self.get(id) {
            Type::Int(it) => it.bits() == 128,
            Type::Array(it, _) => self.is_wide(*it),
            _ => false,
        }
    }

    fn is_vec(&self, id: Id, element: Id) -> bool {
        let Type::Named(path, args) = self.get(id) else {
            return false;
        };
        matches!(&args[..],[it,global,witness] if path == VEC && *it == element
            && matches!(self.get(*global),Type::Named(path,items) if path == GLOBAL && items.is_empty())
            && matches!(self.get(*witness),Type::Witness(path,items) if path == GLOBAL_ALLOCATOR && items.is_empty()))
    }

    /// Checks that MIR's type is this one, or names both.
    fn check(&mut self, surface: &Surface, id: Id) -> Result<()> {
        if self.is_same(surface, id)? {
            return Ok(());
        }
        Err(format!(
            "`{}` in the source is {} in its MIR",
            surface.rust(),
            self.name(id)
        ))
    }

    /// Whether MIR's type is this one. If it is, but Rust can't have it, this fails.
    fn is_same(&mut self, surface: &Surface, id: Id) -> Result<bool> {
        Ok(match (surface, self.get(id).clone()) {
            (Surface::Unit, Type::Unit) => true,
            (Surface::Scalar(name), Type::Bool | Type::Usize | Type::Isize | Type::Int(_)) => {
                *name == self.name(id)
            }
            (Surface::Float(format), Type::Float(own))
            | (Surface::MaybeNan(format), Type::MaybeNan(own)) => *format == own,
            // Rust and MIR read each other's, so it has to be as large as its number.
            (Surface::NonZero(name), Type::Named(path, arguments)) => match arguments[..] {
                [own, ..] if path == NON_ZERO && *name == self.name(own) => {
                    let [wrapped, plain] = [self.layouts(id)?, self.layouts(own)?];
                    let mut both = wrapped.iter().zip(&plain);
                    both.all(|(it, own)| (it.size, it.align) == (own.size, own.align))
                }
                _ => false,
            },
            (Surface::Range(inner), Type::Named(path, arguments)) => match arguments[..] {
                [own] if path == RANGE => self.is_same(inner, own)?,
                _ => false,
            },
            (
                Surface::Slice {
                    is_mut, element, ..
                },
                Type::Named(path, arguments),
            ) => {
                let expected = match is_mut {
                    true => "core::slice::MutSlice",
                    false => "core::slice::RefSlice",
                };
                match arguments[..] {
                    [own] if path == expected && self.is_same(element, own)? => {
                        self.check_element(element, own)?;
                        true
                    }
                    _ => false,
                }
            }
            (Surface::Str { .. }, Type::Named(path, _)) => path == "core::str::RefStr",
            (Surface::Vec(element), Type::Named(path, arguments)) => match arguments[..] {
                [own, ..]
                    if path == VEC && self.is_vec(id, own) && self.is_same(element, own)? =>
                {
                    self.check_room(element, own)?;
                    true
                }
                _ => false,
            },
            (Surface::String, Type::Named(path, _)) => path == STRING,
            (Surface::Array { element, len }, Type::Array(own, own_len)) => {
                *len == own_len && self.is_same(element, own)?
            }
            (Surface::Tuple(surfaces), Type::Named(..)) => match self.tuple(id)? {
                Some(own) if own.len() == surfaces.len() => {
                    let mut is_same = true;
                    for (surface, own) in surfaces.iter().zip(own) {
                        is_same = is_same && self.is_same(surface, own)?;
                    }
                    is_same
                }
                _ => false,
            },
            (Surface::Option(inner), Type::Named(path, arguments)) => match arguments[..] {
                [own] if path == "core::option::Option" && self.is_same(inner, own)? => {
                    // Rattle has no niche for one of 128 bits, which is converted.
                    if matches!(&**inner, Surface::NonZero(name) if !name.ends_with("128")) {
                        self.check_zero_is_none(id)?;
                    }
                    true
                }
                _ => false,
            },
            (Surface::Result(ok, err), Type::Named(path, arguments)) => match arguments[..] {
                [own_ok, own_err] if path == "core::result::Result" => {
                    self.is_same(ok, own_ok)? && self.is_same(err, own_err)?
                }
                _ => false,
            },
            (Surface::Named { path: known, .. }, Type::Named(path, arguments)) => {
                arguments.is_empty() && self.public(&path).is_some() && *known == path
            }
            (Surface::Reference { target, .. }, Type::NonNull) => {
                let own = self.target(target)?;
                self.check(target, own)?;
                if let (Surface::Array { element, .. }, &Type::Array(own, _)) =
                    (&**target, self.get(own))
                {
                    self.check_element(element, own)?;
                }
                true
            }
            (Surface::Callback(it), Type::Named(path, _)) => {
                path == match it.is_mut {
                    true => "core::object::MutDyn",
                    false => "core::object::RefDyn",
                }
            }
            _ => false,
        })
    }

    /// Rust promises that an `Option` of a `NonZero` is its integer, with zero for `None`. The pin does the same.
    fn check_zero_is_none(&mut self, id: Id) -> Result<()> {
        let is_zero = self.layouts(id)?.iter().all(|it| {
            it.tag == (0, it.size)
                && it.tags == [Some(0), None]
                && it.untagged == Some(1)
                && it.offsets == [vec![], vec![0]]
        });
        match is_zero {
            true => Ok(()),
            false => Err("its `Option` of a `NonZero` isn't the one that Rust promises".into()),
        }
    }

    /// Rust's slice or array behind a reference and MIR's have the same elements only if the wrapper is MIR's own type.
    fn check_element(&mut self, element: &Surface, id: Id) -> Result<()> {
        // `incoming` looks at the alignment of a `u128`.
        if let Surface::Scalar(_) = element {
            return Ok(());
        }
        if !self.is_exact(element, id)? {
            return Err(format!(
                "a reference to elements of `{}` would need a copy, as Rust lays it out in its own way",
                element.rust()
            ));
        }
        let mut element = element;
        let mut id = id;
        while let (Surface::Array { element: inner, .. }, Type::Array(own, _)) =
            (element, self.get(id))
        {
            (element, id) = (inner, *own);
        }
        match element {
            Surface::Named { name, .. } if !self.is_copy(id)? => Err(format!(
                "the elements of type `{name}` behind a reference aren't `Copy`"
            )),
            _ => Ok(()),
        }
    }

    /// The two count the room for elements without a size differently, and Rust may align a `u128` less.
    fn check_room(&mut self, element: &Surface, id: Id) -> Result<()> {
        let is_empty = self.layouts(id)?.iter().any(|it| it.size == 0);
        if is_empty || self.is_wide(id) {
            return Err(format!(
                "no translation for a `Vec` of `{}`, whose elements have no size or are of 128 bits",
                element.rust()
            ));
        }
        Ok(())
    }

    /// The Rust type for one of MIR's that has no source, if MIR says all that there is to know of it.
    fn surface_of(&mut self, id: Id) -> Result<Surface> {
        let own = self.get(id).clone();
        if matches!(own, Type::Bool | Type::Usize | Type::Isize | Type::Int(_)) {
            return Ok(Surface::Scalar(self.name(id)));
        }
        let refused = |emitter: &Self| Err(format!("no safe Rust type for {}", emitter.name(id)));
        Ok(match own {
            Type::Unit => Surface::Unit,
            Type::Array(element, len) => Surface::Array {
                element: Box::new(self.surface_of(element)?),
                len,
            },
            Type::Named(path, arguments) => match (path.as_str(), &arguments[..]) {
                (STRING, []) => Surface::String,
                (VEC, &[element, ..]) if self.is_vec(id, element) => {
                    Surface::Vec(Box::new(self.surface_of(element)?))
                }
                ("core::option::Option", &[inner]) => {
                    Surface::Option(Box::new(self.surface_of(inner)?))
                }
                ("core::result::Result", &[ok, err]) => Surface::Result(
                    Box::new(self.surface_of(ok)?),
                    Box::new(self.surface_of(err)?),
                ),
                (NON_ZERO, &[number, _]) => Surface::NonZero(self.name(number)),
                (RANGE, &[number]) => match self.surface_of(number)? {
                    it if it.is_number() => Surface::Range(Box::new(it)),
                    _ => return refused(self),
                },
                (_, []) if let Some(shape) = self.public(&path) => {
                    if let Some(it) = shape.lifetimes.first() {
                        return Err(format!("no name here for the lifetime `{it}` of {path}"));
                    }
                    Surface::Named {
                        name: path.rsplit("::").next().unwrap_or(&path).to_string(),
                        lifetimes: Vec::new(),
                        is_self: false,
                        path,
                    }
                }
                _ => match self.tuple(id)? {
                    Some(fields) if fields.len() > 1 => {
                        let fields: Result<_> =
                            fields.into_iter().map(|it| self.surface_of(it)).collect();
                        Surface::Tuple(fields?)
                    }
                    _ => return refused(self),
                },
            },
            _ => return refused(self),
        })
    }

    /// Whether a public type of the crate is `Copy`. If it isn't, its wrapper drops it.
    fn is_copy(&self, id: Id) -> Result<bool> {
        let shape = match self.get(id) {
            Type::Named(path, _) => self.public(path),
            _ => None,
        };
        let shape = shape.ok_or_else(|| format!("{} isn't the crate's", self.name(id)))?;
        Ok(shape.derives.iter().any(|it| it == "Copy"))
    }
}

impl Inspect for Builder<'_, '_> {
    fn get(&self, id: Id) -> &Type {
        self.types.get(id)
    }
    fn name(&self, id: Id) -> String {
        self.types.name(id)
    }
    fn public(&self, path: &str) -> Option<&Shape> {
        self.interface.types.get(path)
    }
    fn target(&mut self, surface: &Surface) -> Result<Id> {
        rattle_ir::written::id_of(self.types, surface)
    }
    fn layouts(&mut self, id: Id) -> Result<[Rc<Layout>; 3]> {
        let [a, b, c] = Abi::ALL.map(|abi| self.types.layout(id, abi));
        Ok([a?, b?, c?])
    }
    fn is_struct(&self, ty: Id) -> Result<bool> {
        let Type::Named(path, _) = self.types.get(ty) else {
            return Ok(false);
        };
        let definition = self
            .types
            .program
            .definitions
            .get(path)
            .ok_or(format!("the type {path} isn't in the input"))?;
        Ok(definition.variants.len() == 1 && definition.repr.tag.is_none())
    }

    fn tuple(&mut self, id: Id) -> Result<Option<Vec<Id>>> {
        let Type::Named(path, arguments) = self.types.get(id).clone() else {
            return Ok(None);
        };
        if !rattle_ir::written::is_generated(&path) || !self.is_struct(id)? {
            return Ok(None);
        }
        let variants = self.types.variants(&path, &arguments)?;
        Ok((variants == [arguments]).then(|| variants.concat()))
    }

    fn is_exact(&mut self, surface: &Surface, _id: Id) -> Result<bool> {
        exact(surface, &mut |path| {
            let id = self.types.intern(Type::Named(path.into(), vec![]));
            Ok(self.kind(id)?.exact())
        })
    }
}

impl Inspect for &ValidatedUnit<'_> {
    fn get(&self, id: Id) -> &Type {
        self.program.types.get(id)
    }
    fn name(&self, id: Id) -> String {
        self.program.types.name(id)
    }
    fn public(&self, path: &str) -> Option<&Shape> {
        self.exports.shape(path)
    }
    fn target(&mut self, surface: &Surface) -> Result<Id> {
        if let Surface::Named { path, .. } = surface {
            return self.program.types.find(&Type::Named(path.clone(), vec![]));
        }
        self.exports
            .types()
            .find(|(_, it)| it.written == *surface)
            .map(|(_, it)| it.ty)
            .ok_or_else(|| {
                format!(
                    "no translation for a reference to `{}` here",
                    surface.rust()
                )
            })
    }
    fn layouts(&mut self, id: Id) -> Result<[Rc<Layout>; 3]> {
        self.layouts.all(id)
    }
    fn is_struct(&self, id: Id) -> Result<bool> {
        let Type::Named(path, _) = self.get(id) else {
            return Ok(false);
        };
        let it = self
            .program
            .source
            .definitions
            .get(path)
            .ok_or_else(|| format!("the type {path} isn't in the input"))?;
        Ok(it.variants.len() == 1 && it.repr.tag.is_none())
    }
    fn tuple(&mut self, id: Id) -> Result<Option<Vec<Id>>> {
        let Type::Named(path, arguments) = self.get(id) else {
            return Ok(None);
        };
        if !rattle_ir::written::is_generated(path) || !self.is_struct(id)? {
            return Ok(None);
        }
        let fields = self.program.types.variants(id)?;
        Ok((fields == std::slice::from_ref(arguments)).then(|| fields.concat()))
    }
    fn is_exact(&mut self, surface: &Surface, _id: Id) -> Result<bool> {
        self.exports.is_exact(surface)
    }
}
