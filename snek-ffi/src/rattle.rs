//! The Rattle under an [`Abi`]: a crate with each C function over the proven crates and `ffi_runtime`. Rattle proves it with them, and
//! `mir2llvm` makes the library of its MIR.
//!
//! Each function first begins a use of all that it borrows and reserves all that it takes. If one of these is refused it gives back
//! the ones before it, says why, and does nothing else. No body has `unsafe`, so the types alone say that nothing is freed twice,
//! leaks, or is used after it ends. It refuses by name what the runtime has no way to do.

use crate::abi::{Abi, Own, Sig, Ty};
use crate::call::ident;
use crate::collect::Sources;
use crate::ir::{Access, Arg, Closure, Field, Form, Function, Mutability, Type, Variant};
use crate::name::{escape, join, parameter, snake};
use crate::package::Files;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

pub mod names;

use names::Names;

type Result<T> = std::result::Result<T, String>;

/// The name of the crate with the C functions of a library.
pub fn crate_of(library: &str) -> String {
    format!("{library}_c")
}

/// The crate below that one, if the library has callbacks: a program defines a model of each, and has to have the declaration below it.
pub fn raw_of(library: &str) -> String {
    format!("{library}_raw")
}

/// The crates with the C functions of a library whose header has the hash `contract`: the files, each from the folder of all crates.
pub fn files(abi: &Abi, sources: &Sources, names: &Names, contract: u64) -> Result<Files> {
    let mut crates = abi.api.crates.iter();
    let mut writer = Writer {
        never_panics: crates.all(|it| names.never_panics(it)),
        abi,
        sources,
        names,
        crates: RefCell::default(),
        callbacks: BTreeMap::new(),
        types: String::new(),
        modules: BTreeMap::new(),
        exports: BTreeMap::new(),
        pointers: BTreeSet::new(),
        borrows: BTreeSet::new(),
        values: BTreeMap::new(),
    };
    writer.library(contract);
    writer.plain()?;
    let mut refused = Vec::new();
    for i in 0..abi.api.objects.len() {
        if let Err(error) = writer.object(i) {
            refused.push(format!("no glue for {}: {error}", abi.object(i)));
        }
    }
    for (owner, function) in abi.api.all() {
        if let Err(error) = writer.function(function, owner.as_ref()) {
            refused.push(format!("no glue for {}: {error}", function.path.join("::")));
        }
    }
    match refused.is_empty() {
        true => Ok(writer.finish()),
        false => Err(refused.join("\n")),
    }
}

const HEAD: &str = "// Written by `snek ffi`. Do not edit.\n";

/// What the contracts of each module of functions use.
const GHOSTS: &str = "\
ghost { from Rattle.ffi_runtime.specs.Cross use IsLoan, IsSome, IsThere, IsWhole };
ghost { from Rattle.ffi_runtime.specs.Nodes use IsLend };
";

/// What each module of functions uses.
const USES: &str = "\
use ffi_runtime::call::{self, Text, missing, refused};
use ffi_runtime::cross::{Borrow, Loan, Near};
use ffi_runtime::exclusive::Exclusive;
use ffi_runtime::gate::unseen;
use std::mem::MaybeUninit;
use std::slice::from_ref;
use std::slot::Slot;
";

/// The runtime's invariants speak of lifetimes and lengths, and Rattle asks each crate that uses them for its own proof of that.
const INVARIANTS: &str = "\
-- Written by `snek ffi`. The runtime's invariants speak of lifetimes and lengths, and so mean the same whatever the values are.
from RattleGenerated.Prelude use ThisTarget
mod invariants ⦃this_target : ThisTarget⦄ where
";

/// The start of the file with what a proof takes as given of C, as `mir2llvm` compares it.
const AXIOMS: &str = "the proof holds only if C keeps these contracts and none of these functions unwinds, and nothing here is proven of C\n";

const TACTIC: &str = "\
-- Written by `snek ffi`.
pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic
";

struct Writer<'a> {
    /// Whether no function of the crates panics. If one may, no contract here says when a function of ours does.
    never_panics: bool,
    abi: &'a Abi<'a>,
    sources: &'a Sources,
    names: &'a Names,
    /// Those that it names something of.
    crates: RefCell<BTreeSet<String>>,
    /// The declaration of what calls each callback, with the types of its function and data, and its model.
    callbacks: BTreeMap<String, Callback>,
    /// The C types, and what makes a value of each and back.
    types: String,
    modules: BTreeMap<String, String>,
    /// C's name of each function by its path.
    exports: BTreeMap<String, String>,
    pointers: BTreeSet<String>,
    borrows: BTreeSet<String>,
    /// The types that C copies and never looks into: the bytes of each unit, and how many.
    values: BTreeMap<String, String>,
}

struct Callback {
    signature: String,
    model: String,
}

/// One argument of a call, as its body goes.
struct Pass {
    /// What the call gets.
    value: String,
    /// What gives it back if a later check fails.
    undo: Option<String>,
    /// What ends its use after the call.
    end: Option<String>,
    /// What comes after all checks, before the call.
    ready: Option<String>,
    /// How it lends, if it can.
    lender: Lender,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Lender {
    No,
    /// `ffi_runtime`'s `Nearby`, whose closure gets a `&T`, or a `Reading`, whose closure gets a `&[T]`.
    Shared,
    /// An `Owned`, whose closure gets a `&mut T`, or a `&mut Exclusive<T>`.
    Owned {
        is_exclusive: bool,
    },
}

impl Pass {
    fn plain(value: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            undo: None,
            end: None,
            ready: None,
            lender: Lender::No,
        }
    }
}

impl Writer<'_> {
    fn finish(self) -> Files {
        let name = crate_of(&self.abi.prefix);
        let raw = raw_of(&self.abi.prefix);
        let has_raw = !self.callbacks.is_empty();
        let own = |of: &str| match has_raw {
            true => format!("use {raw}::{of}::*;\n"),
            false => format!("use crate::{of}::*;\n"),
        };
        let uses = match has_raw {
            true => own("calls") + &own("types"),
            false => own("types"),
        };
        let mut modules: BTreeMap<String, String> = self
            .modules
            .into_iter()
            .map(|(it, text)| (it, format!("{HEAD}\n{GHOSTS}\n{uses}{USES}\n{text}")))
            .collect();
        let types = format!(
            "{HEAD}\nuse ffi_runtime::call::Text;\nuse ffi_runtime::cross::{{Borrow, Loan, Near}};\nuse ffi_runtime::exclusive::Exclusive;\n\
             use ffi_runtime::handle::Handle;\nuse std::mem::MaybeUninit;\n\n{}",
            self.types
        );
        let crates = self.abi.api.crates.join(", ");
        let mark = if self.never_panics {
            "#![never_panics]\n"
        } else {
            ""
        };
        let named = self.crates.borrow();
        let mut deps: BTreeSet<&str> = named.iter().map(String::as_str).collect();
        deps.extend(["ffi_runtime", "history"]);
        let deps_of = |all: &BTreeSet<&str>| {
            let all: Vec<String> = all.iter().map(|it| format!("\"{it}\"")).collect();
            all.join(", ")
        };
        let below = deps_of(&deps);
        let mut files = Vec::new();
        let types_in = if has_raw { &raw } else { &name };
        if has_raw {
            let mut calls = format!("{HEAD}\nuse crate::types::*;\n\n");
            let mut declared = String::new();
            let mut models = format!(
                "{HEAD}\n{}{}use ffi_runtime::call;\n\n",
                own("calls"),
                own("types")
            );
            for (it, callback) in &self.callbacks {
                // Only C knows what is there.
                let _ = write!(
                    calls,
                    "pub struct {it} {{\n    _at: (),\n}}\n\npub struct {it}_data {{\n    _at: (),\n}}\n\n"
                );
                let _ = writeln!(declared, "    pub safe fn {it}_call{};", callback.signature);
                let _ = write!(
                    models,
                    "#[unsafe(defines({raw}::calls::{it}_call))]\nfn {it}_call{}\n",
                    callback.model
                );
            }
            let _ = write!(calls, "unsafe extern \"Rattle\" {{\n{declared}}}\n");
            let lib = format!(
                "{HEAD}//! The types that C has for {crates}, and the callbacks that it passes.\n#![targets(\"x86_64-linux\")]\n\
                 {mark}\npub mod calls;\npub mod types;\n"
            );
            files.extend([
                (
                    format!("{raw}/snek.toml"),
                    format!("# Written by `snek ffi`. Do not edit.\ndeps = [{below}]\n"),
                ),
                (format!("{raw}/src/lib.rt"), lib),
                (format!("{raw}/src/calls.rt"), calls),
                (
                    format!("{raw}/src/types.rt"),
                    types.replace("pub(crate) ", "pub "),
                ),
                (format!("{raw}/proofs/Lib.antt"), TACTIC.into()),
            ]);
            modules.insert("models".into(), models);
            deps.insert(&raw);
        } else {
            modules.insert("types".into(), types);
        }
        let list = |all: &BTreeSet<String>| {
            all.iter()
                .map(|it| format!("  \"{types_in}::types::{it}\",\n"))
                .collect::<String>()
        };
        let mut manifest = format!(
            "# Written by `snek ffi`. Do not edit.\ndeps = [{}]\n\n[c]\nhandles = [\"ffi_runtime::call::Held\", \"ffi_runtime::node::Node\"]\n",
            deps_of(&deps)
        );
        if has_raw {
            let all = self.callbacks.keys();
            let all = all
                .map(|it| format!("  \"{raw}::calls::{it}\",\n  \"{raw}::calls::{it}_data\",\n"));
            let _ = write!(manifest, "opaque = [\n{}]\n", all.collect::<String>());
        }
        let _ = write!(
            manifest,
            "pointers = [\n{}]\nborrows = [\n{}]\n\n[c.values]\n",
            list(&self.pointers),
            list(&self.borrows)
        );
        for (path, unit) in &self.values {
            let _ = writeln!(manifest, "\"{path}\" = \"{unit}\"");
        }
        if has_raw {
            manifest += "\n[c.imports]\n";
            let mut axioms = AXIOMS.to_string();
            for (it, callback) in &self.callbacks {
                let _ = writeln!(manifest, "\"{raw}::calls::{it}_call\" = \"*\"");
                let _ = write!(
                    axioms,
                    "\naxiom {raw}::calls::{it}_call, of the function that its first argument leads to\n    \
                     // Why: the header says that a callback has to return, may not unwind, and owns the handles that it gets and gives.\n    \
                     pub safe fn {it}_call{};\n",
                    callback.signature
                );
            }
            files.push((format!("{name}/imports.axioms"), axioms));
        }
        manifest += "\n[c.exports]\n";
        for (path, c) in &self.exports {
            let _ = writeln!(manifest, "\"{name}::{path}\" = \"{c}\"");
        }
        let mut main = format!(
            "{HEAD}//! The C functions of {crates}, which Rattle proves with them. `just c` makes the library.\n#![targets(\"x86_64-linux\")]\n\
             {mark}\n"
        );
        for it in modules.keys() {
            let public = if it == "models" { "" } else { "pub " };
            let _ = writeln!(main, "{public}mod {it};");
        }
        main += "\nfn main() {}\n";
        files.extend([
            (format!("{name}/snek.toml"), manifest),
            (format!("{name}/src/main.rt"), main),
            (format!("{name}/proofs/Invariants.antt"), invariants(&name)),
            (format!("{name}/proofs/Lib.antt"), TACTIC.into()),
        ]);
        let sources = modules
            .into_iter()
            .map(|(it, text)| (format!("{name}/src/{it}.rt"), text));
        files.extend(sources);
        files
    }

    fn line(&mut self, module: &str, text: impl AsRef<str>) {
        let own = self.modules.entry(module.to_string()).or_default();
        own.push_str(text.as_ref());
        own.push('\n');
    }

    /// A function that C has by this name.
    fn export(&mut self, module: &str, sig: &Sig, clauses: &str, body: &str) -> Result<()> {
        let mut params = Vec::new();
        let mut clauses = match self.never_panics {
            true => clauses.to_string(),
            false => String::new(),
        };
        for (name, ty) in &sig.params {
            let ty_text = match ty {
                Ty::Fn(..) => format!("Option<&'static {}_{name}>", sig.name),
                Ty::Data => format!("Option<&'static {}_{name}>", sig.name),
                _ => self.parameter(ty)?,
            };
            params.push(format!("{}: {ty_text}", raw(name)));
            // C has room there, and nothing in it that would be lost.
            if matches!(ty, Ty::Out(it) if **it != Ty::Status) {
                clauses = format!("    requires {{ {}.old ≡ None }}\n{clauses}", raw(name));
            }
        }
        if !clauses.contains("requires") {
            clauses = format!("    requires {{ ⊤ }}\n{clauses}");
        }
        let ret = match &sig.ret {
            Ty::Void => String::new(),
            it => format!(" -> {}", self.result(it, sig.has_status())?),
        };
        let name = &sig.name;
        self.line(
            module,
            format!(
                "pub unsafe fn {name}({}){ret}\n{clauses}{{\n{body}}}\n",
                params.join(", ")
            ),
        );
        self.exports
            .insert(format!("{module}::{name}"), name.clone());
        Ok(())
    }

    /// What every library has.
    fn library(&mut self, contract: u64) {
        let lib = self.abi.prefix.clone();
        let hold_panics = match self.never_panics {
            true => "    panics_only_if { status ≡ None }\n",
            false => "",
        };
        let text = format!(
            r#"use ffi_runtime::call::Held;
use ffi_runtime::node::Node;
use history::Seen;
use std::boxed::Box;

pub unsafe fn {lib}_contract() -> u64
    requires {{ ⊤ }}
{{
    0x{contract:016x}
}}

pub unsafe fn {lib}_status_message(status: i32) -> *const u8
    requires {{ ⊤ }}
{{
    call::message(status).as_ptr()
}}

pub unsafe fn {lib}_status_holder() -> *const u8
    requires {{ ⊤ }}
{{
    call::holder()
}}

/// C has the node and the epoch of a borrow that this library lent, or of its own bytes, which have no node.
pub unsafe fn {lib}_hold(
    node: Option<&'static Node>,
    epoch: u64,
    seen: Seen,
    is_mut: bool,
    status: Option<&mut i32>,
) -> Option<Box<Held>>
    requires {{ (it : _) → node ≡ Some it → IsLend it.now epoch seen }}
{hold_panics}{{
    call::hold(node, epoch, seen, is_mut, status)
}}

/// The rest says again what was held, which the block knows.
pub unsafe fn {lib}_release(_node: Option<&'static Node>, _epoch: u64, _is_mut: bool, held: Option<Box<Held>>)
    requires {{ ⊤ }}
{{
    call::release(held);
}}
"#
        );
        self.line("library", text);
        for it in [
            "contract",
            "status_message",
            "status_holder",
            "hold",
            "release",
        ] {
            let name = format!("{lib}_{it}");
            self.exports.insert(format!("library::{name}"), name);
        }
    }

    // ---- Types

    /// Rattle's own type.
    fn own(&self, ty: &Type) -> Result<String> {
        let api = self.abi.api;
        Ok(match ty {
            Type::Unit => "()".into(),
            Type::Bool => "bool".into(),
            Type::Int(int) => int.rust().into(),
            Type::U128 => "u128".into(),
            Type::I128 => "i128".into(),
            // C's may be NaN. A crate with one that never is has another type, which Rattle refuses then.
            Type::F32 => "std::num::MaybeNan<f32>".into(),
            Type::F64 => "std::num::MaybeNan<f64>".into(),
            Type::Array(n, it) => format!("[{}; {n}]", self.own(it)?),
            Type::Option(it) => format!("Option<{}>", self.own(it)?),
            Type::Result(ok, err) => format!("Result<{}, {}>", self.own(ok)?, self.own(err)?),
            Type::Tuple(all) => self.tuple(all)?,
            Type::Ref(Mutability::Not, it) => format!("&{}", self.own(it)?),
            Type::Ref(Mutability::Mut, it) => format!("&mut {}", self.own(it)?),
            Type::Enum(i) if api.enums[*i].is_kind => "i32".into(),
            Type::Record(_) | Type::Enum(_) => self.path(ty)?,
            Type::Closure(_) => return Err("it takes a callback".into()),
            Type::Slice(i) => match &api.objects[*i].form {
                Form::List(it) => format!("[{}]", self.own(it)?),
                _ => "str".into(),
            },
            Type::Object(i) => match &api.objects[*i].form {
                _ if api.objects[*i].lifetimes > 0 => {
                    return Err(format!(
                        "{} borrows from another value",
                        api.objects[*i].path.join("::")
                    ));
                }
                Form::String => "std::string::String".into(),
                Form::List(it) => format!("std::vec::Vec<{}>", self.own(it)?),
                Form::Array(n, it) => format!("[{}; {n}]", self.own(it)?),
                Form::Tuple(all) => self.tuple(all)?,
                _ => self.path(ty)?,
            },
        })
    }

    fn tuple(&self, all: &[Type]) -> Result<String> {
        let all: Result<Vec<String>> = all.iter().map(|it| Ok(self.own(it)? + ", ")).collect();
        Ok(format!("({})", all?.concat()))
    }

    /// Where the crate has a type that it has a name for.
    fn path(&self, ty: &Type) -> Result<String> {
        self.public(&self.source(ty)?)
    }

    /// Where the source of a type is, which is its name in MIR.
    fn source(&self, ty: &Type) -> Result<String> {
        let path = self.abi.api.path(ty).cloned().unwrap_or_default();
        let found = self.sources.types.get(&path);
        found
            .cloned()
            .ok_or(format!("no source has the type {}", path.join("::")))
    }

    /// How this crate names what a source has at this path.
    fn public(&self, path: &str) -> Result<String> {
        let found = self.names.public(path);
        let found = found.ok_or(format!(
            "no crate exports {path}, which others can't name then"
        ))?;
        let name = found.split("::").next().unwrap_or_default().to_string();
        self.crates.borrow_mut().insert(name);
        Ok(found)
    }

    /// What a handle of an object has.
    fn held(&self, i: usize) -> Result<String> {
        let own = self.own(&Type::Object(i))?;
        Ok(match self.abi.api.objects[i].sync {
            true => own,
            false => format!("Exclusive<{own}>"),
        })
    }

    /// The type that C passes.
    fn c(&self, ty: &Ty) -> Result<String> {
        Ok(match ty {
            Ty::Void => "()".into(),
            Ty::Bool => "bool".into(),
            Ty::Int(int) => int.rust().into(),
            Ty::F32 => "std::num::MaybeNan<f32>".into(),
            Ty::F64 => "std::num::MaybeNan<f64>".into(),
            Ty::U128 => "snek_u128".into(),
            Ty::Struct(name) | Ty::Enum(name) => name.clone(),
            Ty::Status => "i32".into(),
            Ty::Handle { object, .. } => self.abi.object(*object),
            Ty::Ref(i) => join(&self.abi.object(*i), "ref"),
            Ty::Mut(i) => join(&self.abi.object(*i), "mut"),
            Ty::Fn(..) | Ty::Data => return Err("it takes a callback".into()),
            Ty::Out(it) | Ty::InOut(it) => format!("&mut {}", self.c(it)?),
            Ty::In(it) => format!("&[{}]", self.c(it)?),
            Ty::Text => "&'static [u8]".into(),
        })
    }

    /// The crate's own type, where C has only its bytes.
    fn opaque(&self, ty: &Type) -> Option<Result<String>> {
        match ty {
            Type::Record(i) if self.abi.api.records[*i].opaque.is_some() => Some(self.path(ty)),
            _ => None,
        }
    }

    /// The type that C passes for a value of the API's.
    fn passed(&self, ty: &Type) -> Result<String> {
        match self.opaque(ty) {
            Some(it) => it,
            None => self.c(&self.abi.ty(ty)),
        }
    }

    fn named(&self, name: &str) -> Option<Type> {
        let api = self.abi.api;
        let records = (0..api.records.len()).map(Type::Record);
        let enums = (0..api.enums.len()).map(Type::Enum);
        let mut all = records.chain(enums);
        let found = all.find(|it| match it {
            Type::Record(i) => self.abi.record(*i) == name,
            Type::Enum(i) => self.abi.enumeration(*i) == name,
            _ => false,
        });
        found.or_else(|| self.abi.structs.get(name).cloned())
    }

    /// The type of a C parameter.
    fn parameter(&self, ty: &Ty) -> Result<String> {
        Ok(match ty {
            Ty::Struct(name) | Ty::Enum(name) => match self.named(name) {
                Some(it) => self.passed(&it)?,
                None => name.clone(),
            },
            Ty::Handle { object, .. } => format!("Option<&{}>", self.abi.object(*object)),
            Ty::Ref(i) if !self.abi.api.objects[*i].form.is_sliced() => {
                format!("&mut {}", self.c(ty)?)
            }
            Ty::Out(it) if **it == Ty::Status => "Option<&mut i32>".into(),
            Ty::Out(it) => format!(
                "&mut Slot<{}>",
                match &**it {
                    // Null is none, and room for one that is never none has the same bytes.
                    Ty::Handle { object, .. } => format!("Option<{}>", self.abi.object(*object)),
                    it => self.parameter(it)?.replace("&mut ", ""),
                }
            ),
            Ty::InOut(it) => format!("&mut {}", self.parameter(it)?),
            _ => self.c(ty)?,
        })
    }

    /// The type of what a function gives.
    fn result(&self, ty: &Ty, has_status: bool) -> Result<String> {
        Ok(match ty {
            // One that may fail gives something then, and no safe code makes an opaque value of nothing.
            Ty::Struct(name) if has_status => match self.named(name) {
                Some(it) if self.zero(&it).is_none() => format!("{name}_given"),
                Some(it) => self.passed(&it)?,
                None => name.clone(),
            },
            Ty::Struct(_) => self.parameter(ty)?,
            Ty::Handle { object, .. } => format!("Option<{}>", self.abi.object(*object)),
            _ => self.c(ty)?,
        })
    }

    /// Whether C's type is Rattle's own.
    fn is_same(&self, ty: &Type) -> bool {
        matches!(ty, Type::Bool | Type::Int(_) | Type::F32 | Type::F64) || self.opaque(ty).is_some()
    }

    /// C's value of a Rattle one.
    fn lower(&self, ty: &Type, value: &str) -> String {
        match ty {
            // Only a `match` of our own makes one.
            Type::Enum(i) if self.abi.api.enums[*i].is_kind => value.into(),
            _ if self.is_same(ty) => value.into(),
            Type::U128 => format!("lower_u128({value})"),
            Type::I128 => format!("lower_i128({value})"),
            _ => format!("lower_{}({value})", self.key(ty)),
        }
    }

    fn lift(&self, ty: &Type, value: &str) -> String {
        match ty {
            _ if self.is_same(ty) => value.into(),
            Type::U128 => format!("lift_u128({value})"),
            Type::I128 => format!("lift_i128({value})"),
            _ => format!("lift_{}({value})", self.key(ty)),
        }
    }

    fn key(&self, ty: &Type) -> String {
        match self.abi.ty(ty) {
            Ty::Struct(name) | Ty::Enum(name) => name,
            _ => "unit".into(),
        }
    }

    /// A value to give where there is none, unless it has one inside that only its crate can make.
    fn zero(&self, ty: &Type) -> Option<String> {
        let api = self.abi.api;
        let fields = |all: &[Field]| -> Option<String> {
            let all = all.iter().filter(|it| it.ty != Type::Unit);
            let all: Option<Vec<String>> = all
                .map(|it| {
                    Some(format!(
                        "{}: {}",
                        ident(&escape(&it.name)),
                        self.zero(&it.ty)?
                    ))
                })
                .collect();
            Some(all?.join(", "))
        };
        Some(match ty {
            Type::Bool => "false".into(),
            Type::Int(_) => "0".into(),
            Type::F32 => "std::num::MaybeNan::<f32>::new(0.0)".into(),
            Type::F64 => "std::num::MaybeNan::<f64>::new(0.0)".into(),
            Type::U128 | Type::I128 => "snek_u128 { lo: 0, hi: 0 }".into(),
            Type::Option(_) => format!("{}::None", self.key(ty)),
            Type::Result(_, err) => match &**err {
                Type::Unit => format!("{}::Err", self.key(ty)),
                err => format!(
                    "{}::Err(MaybeUninit::uninit(), {})",
                    self.key(ty),
                    self.zero(err)?
                ),
            },
            Type::Tuple(all) => {
                let all: Option<Vec<String>> = (all.iter().enumerate())
                    .map(|(n, it)| Some(format!("_{n}: {}", self.zero(it)?)))
                    .collect();
                format!("{} {{ {} }}", self.key(ty), all?.join(", "))
            }
            Type::Array(n, it) => {
                let all = vec![self.zero(it)?; *n].join(", ");
                format!("{} {{ items: [{all}] }}", self.key(ty))
            }
            Type::Record(i) if api.records[*i].opaque.is_some() => return None,
            Type::Record(i) => {
                format!(
                    "{} {{ {} }}",
                    self.key(ty),
                    fields(&api.records[*i].fields)?
                )
            }
            Type::Enum(i) => {
                let first = api.enums[*i].variants.first()?;
                let variant = format!("{}::{}", self.key(ty), ident(&first.name));
                match first.fields.is_empty() {
                    true => variant,
                    false => {
                        let payload = self.abi.payload(*i, &first.name);
                        let pad = self.pad(*i).map_or("", |_| "MaybeUninit::uninit(), ");
                        format!("{variant}({pad}{payload} {{ {} }})", fields(&first.fields)?)
                    }
                }
            }
            _ => return None,
        })
    }

    /// C's alignment of a plain value.
    fn align(&self, ty: &Type) -> u64 {
        let api = self.abi.api;
        let most = |all: &[Field]| all.iter().map(|it| self.align(&it.ty)).max().unwrap_or(1);
        match ty {
            Type::Unit | Type::Bool => 1,
            Type::Int(it) => match it.rust().trim_start_matches(['u', 'i']) {
                "8" => 1,
                "16" => 2,
                "32" => 4,
                _ => 8,
            },
            Type::F32 => 4,
            Type::Array(_, it) | Type::Option(it) => self.align(it),
            Type::Result(ok, err) => self.align(ok).max(self.align(err)),
            Type::Tuple(all) => all.iter().map(|it| self.align(it)).max().unwrap_or(1),
            Type::Record(i) => match &api.records[*i].opaque {
                Some(it) => it.unit(),
                None => most(&api.records[*i].fields),
            },
            Type::Enum(i) => {
                let all = api.enums[*i].variants.iter();
                all.map(|it| most(&it.fields)).max().unwrap_or(1).max(4)
            }
            _ => 8,
        }
    }

    /// What is between the number of an enum with data and C's `union`, where some variant alone would begin earlier.
    fn pad(&self, i: usize) -> Option<&'static str> {
        (self.align(&Type::Enum(i)) > 4).then_some("MaybeUninit<u32>")
    }

    // ---- Plain values

    fn plain(&mut self) -> Result<()> {
        self.types += "\
/// C has no number of 128 bits.
#[repr(C)]
#[derive(Clone, Copy, Drop)]
pub struct snek_u128 {
    pub lo: u64,
    pub hi: u64,
}

#[inline]
pub(crate) fn lower_u128(it: u128) -> snek_u128 {
    snek_u128 { lo: (it & 0xffff_ffff_ffff_ffff) as u64, hi: (it >> 64) as u64 }
}

#[inline]
pub(crate) fn lift_u128(it: snek_u128) -> u128 {
    (it.hi as u128) << 64 | it.lo as u128
}

#[inline]
pub(crate) fn lower_i128(it: i128) -> snek_u128 {
    lower_u128(it.cast_unsigned())
}

#[inline]
pub(crate) fn lift_i128(it: snek_u128) -> i128 {
    lift_u128(it).cast_signed()
}

";
        let structs: Vec<Type> = self.abi.structs.values().cloned().collect();
        for ty in &structs {
            self.unnamed(ty)?;
        }
        for i in 0..self.abi.api.records.len() {
            self.record(i)?;
        }
        for i in 0..self.abi.api.enums.len() {
            self.enumeration(i)?;
        }
        Ok(())
    }

    /// A C type, with what makes one of a value and back.
    fn structure(&mut self, ty: &Type, text: &str, lower: &str, lift: &str) -> Result<()> {
        let (name, own) = (self.key(ty), self.own(ty)?);
        let _ = write!(
            self.types,
            "#[derive(Drop)]\n{text}\n\n#[inline]\npub(crate) fn lower_{name}(it: {own}) -> {name} {{\n    {lower}\n}}\n\n\
             #[inline]\npub(crate) fn lift_{name}(it: {name}) -> {own} {{\n    {lift}\n}}\n\n"
        );
        self.given(ty)
    }

    /// What a call gives that may fail, and then has no value.
    fn given(&mut self, ty: &Type) -> Result<()> {
        if self.zero(ty).is_none() {
            let (name, passed) = (self.key(ty), self.passed(ty)?);
            let _ = write!(
                self.types,
                "#[repr(C)]\n#[derive(Drop)]\npub struct {name}_given {{\n    pub(crate) value: MaybeUninit<{passed}>,\n}}\n\n"
            );
        }
        Ok(())
    }

    fn unnamed(&mut self, ty: &Type) -> Result<()> {
        let name = self.key(ty);
        match ty {
            Type::Option(it) => {
                // C has a `bool` in the place of the number, and never reads the value of none.
                self.structure(
                    ty,
                    &format!(
                        "#[repr(u8)]\npub enum {name} {{\n    None,\n    Some({}),\n}}",
                        self.passed(it)?
                    ),
                    &format!(
                        "match it {{ None => {name}::None, Some(it) => {name}::Some({}) }}",
                        self.lower(it, "it")
                    ),
                    &format!(
                        "match it {{ {name}::None => None, {name}::Some(it) => Some({}) }}",
                        self.lift(it, "it")
                    ),
                )
            }
            Type::Result(ok, err) => {
                let is_unit = [**ok == Type::Unit, **err == Type::Unit];
                let ok_c = if is_unit[0] {
                    String::new()
                } else {
                    format!("({})", self.passed(ok)?)
                };
                // The error is behind the room of the value.
                let err_c = match is_unit {
                    [_, true] => String::new(),
                    [true, false] => format!("({})", self.passed(err)?),
                    [false, false] => {
                        format!("(MaybeUninit<{}>, {})", self.passed(ok)?, self.passed(err)?)
                    }
                };
                let (bind, room) = match is_unit {
                    [_, true] => ("", ""),
                    [true, false] => ("(it)", ""),
                    [false, false] => ("(_, it)", "MaybeUninit::uninit(), "),
                };
                let make = |name: &str, unit: bool, room: &str, value: String| match unit {
                    true => name.to_string(),
                    false => format!("{name}({room}{value})"),
                };
                let ok_bind = if is_unit[0] { "" } else { "(it)" };
                let unit = |is: bool, it: String| if is { "()".to_string() } else { it };
                self.structure(
                    ty,
                    &format!("#[repr(u8)]\npub enum {name} {{\n    Err{err_c},\n    Ok{ok_c},\n}}"),
                    &format!(
                        "match it {{ Ok(it) => {}, Err(it) => {} }}",
                        make(&format!("{name}::Ok"), is_unit[0], "", self.lower(ok, "it")),
                        make(&format!("{name}::Err"), is_unit[1], room, self.lower(err, "it"))
                    ),
                    &format!(
                        "match it {{ {name}::Ok{ok_bind} => Ok({}), {name}::Err{bind} => Err({}) }}",
                        unit(is_unit[0], self.lift(ok, "it")),
                        unit(is_unit[1], self.lift(err, "it"))
                    ),
                )
            }
            Type::Tuple(all) => {
                let mut fields = String::new();
                let (mut lower, mut lift, mut bind) = (Vec::new(), String::new(), String::new());
                for (n, it) in all.iter().enumerate() {
                    let _ = writeln!(fields, "    pub _{n}: {},", self.passed(it)?);
                    lower.push(format!("_{n}: {}", self.lower(it, &format!("f{n}"))));
                    lift += &format!("{}, ", self.lift(it, &format!("it._{n}")));
                    bind += &format!("f{n}, ");
                }
                self.structure(
                    ty,
                    &format!("#[repr(C)]\npub struct {name} {{\n{fields}}}"),
                    &format!("let ({bind}) = it;\n    {name} {{ {} }}", lower.join(", ")),
                    &format!("({lift})"),
                )
            }
            Type::Array(n, it) => {
                let (lower, lift) = match self.is_same(it) {
                    true => ("it".to_string(), "it.items".to_string()),
                    false => {
                        let all: Vec<String> = (0..*n).map(|n| format!("f{n}")).collect();
                        let bind = format!("[{}]", all.join(", "));
                        let each = |f: &dyn Fn(&str) -> String| {
                            let all: Vec<String> = all.iter().map(|it| f(it)).collect();
                            all.join(", ")
                        };
                        (
                            format!("{{ let {bind} = it; [{}] }}", each(&|x| self.lower(it, x))),
                            format!(
                                "{{ let {bind} = it.items; [{}] }}",
                                each(&|x| self.lift(it, x))
                            ),
                        )
                    }
                };
                self.structure(
                    ty,
                    &format!(
                        "#[repr(C)]\npub struct {name} {{\n    pub items: [{}; {n}],\n}}",
                        self.passed(it)?
                    ),
                    &format!("{name} {{ items: {lower} }}"),
                    &lift,
                )
            }
            _ => Ok(()),
        }
    }

    /// The fields of a C struct, and the ones that a value of each side is made of.
    fn fields(&self, all: &[Field], bound: &str) -> Result<[String; 3]> {
        let (mut fields, mut lower, mut lift) = (String::new(), Vec::new(), Vec::new());
        for it in all {
            let (own, c) = (ident(&it.name), ident(&escape(&it.name)));
            if it.ty == Type::Unit {
                lift.push(format!("{own}: ()"));
                continue;
            }
            let _ = writeln!(fields, "    pub {c}: {},", self.passed(&it.ty)?);
            lower.push(format!(
                "{c}: {}",
                self.lower(&it.ty, &format!("f_{}", it.name))
            ));
            lift.push(format!(
                "{own}: {}",
                self.lift(&it.ty, &format!("{bound}.{c}"))
            ));
        }
        Ok([fields, lower.join(", "), lift.join(", ")])
    }

    /// The fields of a Rattle value, each bound to a name.
    fn bound(all: &[Field]) -> String {
        let all = all
            .iter()
            .map(|it| format!("{}: f_{}", ident(&it.name), it.name));
        all.collect::<Vec<_>>().join(", ")
    }

    fn record(&mut self, i: usize) -> Result<()> {
        let ty = Type::Record(i);
        let record = &self.abi.api.records[i];
        if let Some(room) = &record.opaque {
            let unit = format!("[u{}; {}]", 8 * room.unit(), room.units());
            self.values.insert(self.source(&ty)?, unit);
            return self.given(&ty);
        }
        let (name, own) = (self.key(&ty), self.own(&ty)?);
        let [fields, lower, lift] = self.fields(&record.fields, "it")?;
        let bound = Self::bound(&record.fields);
        self.structure(
            &ty,
            &format!("#[repr(C)]\npub struct {name} {{\n{fields}}}"),
            &format!("let {own} {{ {bound} }} = it;\n    {name} {{ {lower} }}"),
            &format!("{own} {{ {lift} }}"),
        )
    }

    fn enumeration(&mut self, i: usize) -> Result<()> {
        let it = &self.abi.api.enums[i];
        let ty = Type::Enum(i);
        let name = self.key(&ty);
        if it.is_bare() {
            let mut variants = String::new();
            let (mut lower, mut lift) = (String::new(), String::new());
            let own = self.own(&ty)?;
            for it in &it.variants {
                let variant = ident(&it.name);
                let _ = writeln!(variants, "    {variant} = {},", it.discriminant);
                lower += &format!("{own}::{variant} => {name}::{variant}, ");
                lift += &format!("{name}::{variant} => {own}::{variant}, ");
            }
            let text = format!("#[repr(i32)]\npub enum {name} {{\n{variants}}}");
            if it.is_kind {
                let _ = write!(self.types, "#[derive(Drop)]\n{text}\n\n");
                return Ok(());
            }
            return self.structure(
                &ty,
                &text,
                &format!("match it {{ {lower}}}"),
                &format!("match it {{ {lift}}}"),
            );
        }
        let own = self.own(&ty)?;
        let pad = self.pad(i);
        let (mut variants, mut lower, mut lift) = (String::new(), String::new(), String::new());
        for it in &it.variants {
            let variant = ident(&it.name);
            if it.fields.is_empty() {
                let _ = writeln!(variants, "    {variant},");
                lower += &format!("{own}::{variant} => {name}::{variant}, ");
                lift += &format!("{name}::{variant} => {own}::{variant}, ");
                continue;
            }
            let payload = self.abi.payload(i, &it.name);
            let [fields, lowered, lifted] = self.fields(&it.fields, "it")?;
            let _ = write!(
                self.types,
                "#[repr(C)]\n#[derive(Drop)]\npub struct {payload} {{\n{fields}}}\n\n"
            );
            let (room, value, skip) = match pad {
                Some(it) => (format!("{it}, "), "MaybeUninit::uninit(), ", "_, "),
                None => (String::new(), "", ""),
            };
            let _ = writeln!(variants, "    {variant}({room}{payload}),");
            lower += &format!(
                "{own}::{variant} {{ {} }} => {name}::{variant}({value}{payload} {{ {lowered} }}), ",
                Self::bound(&it.fields)
            );
            lift += &format!("{name}::{variant}({skip}it) => {own}::{variant} {{ {lifted} }}, ");
        }
        self.structure(
            &ty,
            &format!("#[repr(i32)]\npub enum {name} {{\n{variants}}}"),
            &format!("match it {{ {lower}}}"),
            &format!("match it {{ {lift}}}"),
        )
    }

    // ---- Objects

    fn module(&self, owner: Option<&Type>) -> String {
        match owner.and_then(|it| self.abi.api.path(it)) {
            Some(path) => format!("of_{}", snake(&path[1..].join("_"))),
            None => "functions".into(),
        }
    }

    fn object(&mut self, i: usize) -> Result<()> {
        let (name, held) = (self.abi.object(i), self.held(i)?);
        let object = &self.abi.api.objects[i];
        let borrow = join(&name, "ref");
        let _ = write!(
            self.types,
            "pub struct {name} {{\n    pub(crate) handle: Handle<{held}>,\n}}\n\n"
        );
        self.pointers.insert(name.clone());
        let (derive, lent) = match &object.form {
            Form::String => ("#[derive(Drop)]\n", "Text".to_string()),
            Form::List(it) => ("#[derive(Drop)]\n", format!("Borrow<{}>", self.own(it)?)),
            _ => ("", format!("Near<{held}>")),
        };
        let _ = write!(
            self.types,
            "{derive}pub struct {borrow} {{\n    pub(crate) lent: {lent},\n}}\n\n"
        );
        self.borrows.insert(borrow.clone());
        if object.form.is_bytes() {
            let place = join(&name, "mut");
            let _ = write!(
                self.types,
                "#[derive(Drop)]\npub struct {place} {{\n    pub(crate) lent: Loan,\n}}\n\n"
            );
            self.borrows.insert(place);
        }
        let module = self.module(Some(&Type::Object(i)));
        for (own, sig) in self.abi.own(i) {
            let clauses = "    panics_only_if { (c_self ≡ None) ⊎ (c_status ≡ None) }\n";
            let body = match own {
                Own::Free => {
                    let end = self.freed(i);
                    // A handle that is given up isn't lent.
                    self.line(
                        &module,
                        format!(
                            "pub unsafe fn {}(c_self: Option<{name}>)\n    requires {{ ⊤ }}\n{{\n    let Some(c_self) = c_self else {{ return }};\n    \
                             let {name} {{ handle }} = c_self;\n    {end}\n}}\n",
                            sig.name
                        ),
                    );
                    self.exports
                        .insert(format!("{module}::{}", sig.name), sig.name.clone());
                    continue;
                }
                Own::AsRef if object.form.is_sliced() => {
                    let (lend, wrap) = match object.form {
                        Form::String => ("lend_text(|it| it.as_str())", "lent"),
                        _ => ("lend(|it| it.as_slice())", "lent"),
                    };
                    let none = match object.form {
                        Form::String => "Text::none()",
                        _ => "Borrow::none()",
                    };
                    if !object.sync {
                        return Err(format!("{name} is a list of what isn't `Sync`"));
                    }
                    format!(
                        "    let Some(c_self) = c_self else {{ missing() }};\n    let own = match call::share(&c_self.handle) {{\n        \
                         Err(why) => {{\n            refused(c_status, why);\n            return {borrow} {{ lent: {none} }};\n        }}\n        \
                         Ok(it) => it,\n    }};\n    let (own, lent) = own.{lend};\n    own.end();\n    {borrow} {{ {wrap} }}\n"
                    )
                }
                Own::AsMut => {
                    let place = join(&name, "mut");
                    format!(
                        "    let Some(c_self) = c_self else {{ missing() }};\n    let own = match call::take(&c_self.handle) {{\n        \
                         Err(why) => {{\n            refused(c_status, why);\n            return {place} {{ lent: Loan::none() }};\n        }}\n        \
                         Ok(it) => it,\n    }};\n    {place} {{ lent: call::lend_mut(own.own(), |it| it.as_mut_slice()) }}\n"
                    )
                }
                Own::ViewText => {
                    self.line(
                        &module,
                        format!(
                            "pub unsafe fn {}(c_text: &'static [u8], c_out: &mut Slot<{borrow}>) -> bool\n    requires {{ c_out.old ≡ None }}\n{{\n    \
                             match Text::view(c_text) {{\n        None => false,\n        Some(lent) => {{\n            c_out.put({borrow} {{ lent }});\n            \
                             true\n        }}\n    }}\n}}\n",
                            sig.name
                        ),
                    );
                    self.exports
                        .insert(format!("{module}::{}", sig.name), sig.name.clone());
                    continue;
                }
                // C makes these itself.
                Own::AsRef | Own::View | Own::ViewMut => continue,
            };
            self.export(&module, &sig, clauses, &body)?;
        }
        Ok(())
    }

    /// What gives up the `handle` of an object.
    fn freed(&self, i: usize) -> &'static str {
        match self.abi.api.objects[i].sync {
            true => "let _ = call::free(handle);",
            false => {
                "match call::free(handle) { None => {}, Some(it) => { let _ = it.into_inner(); } }"
            }
        }
    }

    // ---- Functions

    /// The closure of ours that calls a function of C's, whose declaration has this name.
    fn closure(&mut self, name: &str, closure: &Closure) -> Result<String> {
        let mut signature = format!("(function: &{name}, data: Option<&{name}_data>");
        let mut model =
            "(_function: &".to_string() + &format!("{name}, _data: Option<&{name}_data>");
        let (mut params, mut passed, mut ends) = (Vec::new(), String::new(), String::new());
        for (n, ty) in closure.params.iter().enumerate() {
            params.push(format!("p{n}: {}", self.own(ty)?));
            let (c, value, end) = match ty.some() {
                Type::Object(i) => {
                    let object = self.abi.object(*i);
                    let (make, end) = (self.handle(*i, "it"), self.freed(*i));
                    let end = format!("let {object} {{ handle }} = it; {end}");
                    match ty.some() == ty {
                        true => (
                            object,
                            make.replace("(it)", &format!("(p{n})")),
                            format!("    let it = p{n};\n    {end}\n"),
                        ),
                        false => (
                            format!("Option<{object}>"),
                            format!("match p{n} {{ None => None, Some(it) => Some({make}) }}"),
                            format!("    match p{n} {{ None => {{}}, Some(it) => {{ {end} }} }}\n"),
                        ),
                    }
                }
                _ => (
                    self.passed(ty)?,
                    self.lower(ty, &format!("p{n}")),
                    format!("    let _ = p{n};\n"),
                ),
            };
            signature += &format!(", p{n}: {c}");
            model += &format!(", p{n}: {c}");
            passed += &format!(", {value}");
            ends += &end;
        }
        // The room for what C gives: its type there, and what is in it if C puts nothing there.
        let room = |ty: &Type| -> Result<[String; 2]> {
            Ok(match ty.some() {
                Type::Object(i) => [format!("Option<{}>", self.abi.object(*i)), "None".into()],
                _ => {
                    let zero = self.zero(ty);
                    let zero = zero.ok_or("a callback gives a value that only its crate makes")?;
                    [self.passed(ty)?, zero]
                }
            })
        };
        // What ours is of that.
        let take = |ty: &Type, value: &str| match ty.some() {
            Type::Unit => "()".to_string(),
            some @ Type::Object(i) => {
                let object = self.abi.object(*i);
                let inner = if self.abi.api.objects[*i].sync {
                    "it"
                } else {
                    "it.into_inner()"
                };
                let it = format!(
                    "{{ let {object} {{ handle }} = it; match call::free(handle) {{ None => missing(), Some(it) => {inner} }} }}"
                );
                match some == ty {
                    true => format!("match {value} {{ None => missing(), Some(it) => {it} }}"),
                    false => format!("match {value} {{ None => None, Some(it) => Some({it}) }}"),
                }
            }
            _ => self.lift(ty, value),
        };
        let call = |outs: &str| format!("{name}_call(function, data{passed}{outs})");
        let body = match &closure.err {
            None => {
                if closure.ok == Type::Unit {
                    model += &format!(") {{\n{ends}}}\n");
                    signature += ")";
                    call("")
                } else {
                    let [c, zero] = room(&closure.ok)?;
                    signature += &format!(") -> {c}");
                    model += &format!(") -> {c} {{\n{ends}    {zero}\n}}\n");
                    format!("let given = {}; {}", call(""), take(&closure.ok, "given"))
                }
            }
            Some(err) => {
                let (mut lets, mut outs) = (String::new(), String::new());
                // What C put in the room that its answer isn't about.
                let mut rests = [String::new(), String::new()];
                for (n, (at, ty)) in [("ok", &closure.ok), ("err", err)].into_iter().enumerate() {
                    if *ty == Type::Unit {
                        continue;
                    }
                    let [c, zero] = room(ty)?;
                    lets += &format!("let mut {at}: {c} = {zero}; ");
                    outs += &format!(", &mut {at}");
                    signature += &format!(", {at}: &mut {c}");
                    model += &format!(", _{at}: &mut {c}");
                    if let Type::Object(i) = ty.some() {
                        rests[n] = format!(
                            "match {at} {{ None => {{}}, Some(it) => {{ let {} {{ handle }} = it; {} }} }} ",
                            self.abi.object(*i),
                            self.freed(*i)
                        );
                    }
                }
                signature += ") -> bool";
                model += &format!(") -> bool {{\n{ends}    false\n}}\n");
                format!(
                    "{lets}if {} {{ {}Ok({}) }} else {{ {}Err({}) }}",
                    call(&outs),
                    rests[1],
                    take(&closure.ok, "ok"),
                    rests[0],
                    take(err, "err")
                )
            }
        };
        let mutable = if closure.is_mut { "mut " } else { "" };
        // A closure has the crate's mark unless it says so itself.
        let clause = match self.never_panics && body.contains("missing()") {
            true => "panics_only_if { ⊤ } ",
            false => "",
        };
        let text = format!("&{mutable}|{}| {clause}{{ {body} }}", params.join(", "));
        self.callbacks
            .insert(name.to_string(), Callback { signature, model });
        Ok(text)
    }

    fn function(&mut self, function: &Function, owner: Option<&Type>) -> Result<()> {
        if function.holds {
            return Err("what it returns keeps a borrow of an argument".into());
        }
        let sig = self.abi.sig(function, owner);
        let mut args: Vec<(Arg, Type)> = Vec::new();
        if let (Some(receiver), Some(owner)) = (function.receiver, owner) {
            args.push((Arg::Receiver, receiver.of(self.abi.api, owner)));
        }
        let params = function.params.iter().enumerate();
        args.extend(params.map(|(n, it)| (Arg::Param(n), it.ty.clone())));

        let zero = match &sig.ret {
            Ty::Void => String::new(),
            ret => format!(" {}", self.nothing(ret)?),
        };
        let mut checks = String::new();
        let mut panics: Vec<String> = Vec::new();
        if sig.has_status() {
            panics.push("(c_status ≡ None)".into());
        }
        if function.access == Access::Item {
            // The length that says so is the value's.
            panics.push("⊤".into());
        }
        let mut passes: Vec<Pass> = Vec::new();
        for (arg, ty) in &args {
            let undo: String = passes
                .iter()
                .rev()
                .filter_map(|it| it.undo.as_ref())
                .map(|it| format!("            {it}\n"))
                .collect();
            let fail = format!(
                "Err(why) => {{\n{undo}            refused(c_status, why);\n            return{zero};\n        }}"
            );
            if let (Type::Closure(closure), Arg::Param(n)) = (ty.base(), arg) {
                let c = raw(&parameter(&function.params[*n].name));
                let name = format!("{}_{}", sig.name, parameter(&function.params[*n].name));
                let value = self.closure(&name, closure)?;
                // C may give no handle, or one that is still in use, where one is needed.
                panics.push(match value.contains("missing()") {
                    true => "⊤".into(),
                    false => format!("({c} ≡ None)"),
                });
                let ready = format!(
                    "let function = match {c} {{ None => missing(), Some(it) => it }};\n    let data = {};\n    let a{n} = {value};",
                    raw(&Abi::data(&function.params[*n]))
                );
                passes.push(Pass {
                    ready: Some(ready),
                    ..Pass::plain(format!("a{n}"))
                });
                continue;
            }
            let pass = self.argument(function, *arg, ty, &fail, &mut checks, &mut panics)?;
            passes.push(pass);
        }
        for it in passes.iter().filter_map(|it| it.ready.as_ref()) {
            let _ = writeln!(checks, "    {it}");
        }
        let body = self.body(function, owner, &sig, &args, &passes)?;
        let clauses = match panics.is_empty() {
            true => String::new(),
            false => format!("    panics_only_if {{ {} }}\n", panics.join(" ⊎ ")),
        };
        let module = self.module(owner);
        self.export(&module, &sig, &clauses, &(checks + &body))
    }

    /// What a call gives that failed.
    fn nothing(&self, ret: &Ty) -> Result<String> {
        Ok(match ret {
            Ty::Void => "()".into(),
            Ty::Bool => "false".into(),
            Ty::Int(_) => "0".into(),
            Ty::F32 => "std::num::MaybeNan::<f32>::new(0.0)".into(),
            Ty::F64 => "std::num::MaybeNan::<f64>::new(0.0)".into(),
            Ty::U128 => "snek_u128 { lo: 0, hi: 0 }".into(),
            Ty::Struct(name) | Ty::Enum(name) => match self.named(name) {
                Some(it) => match self.zero(&it) {
                    Some(it) => it,
                    None => format!("{name}_given {{ value: MaybeUninit::uninit() }}"),
                },
                None => return Err(format!("no value of {name}")),
            },
            Ty::Handle { .. } => "None".into(),
            Ty::Ref(i) => format!(
                "{} {{ lent: {}::none() }}",
                self.c(ret)?,
                match self.abi.api.objects[*i].form {
                    Form::String => "Text",
                    Form::List(_) => "Borrow",
                    _ => "Near",
                }
            ),
            Ty::Mut(_) => format!("{} {{ lent: Loan::none() }}", self.c(ret)?),
            _ => return Err("no value of what it gives".into()),
        })
    }

    /// Begins what a call does with an argument.
    fn argument(
        &self,
        function: &Function,
        arg: Arg,
        ty: &Type,
        fail: &str,
        checks: &mut String,
        panics: &mut Vec<String>,
    ) -> Result<Pass> {
        let (name, c) = match arg {
            Arg::Param(n) => (format!("a{n}"), raw(&parameter(&function.params[n].name))),
            _ => ("own".to_string(), raw("self")),
        };
        let some = ty.some();
        let is_option = some != ty;
        let mut begin = |how: &str, null: &str, missing: &str, wrap: bool| {
            let begin = format!("match {how} {{\n        {fail}\n        Ok(it) => it,\n    }}");
            let _ = match (is_option, wrap) {
                (true, _) => writeln!(
                    checks,
                    "    let {name} = if {null} {{ None }} else {{ Some({begin}) }};"
                ),
                (false, _) => {
                    panics.push(missing.to_string());
                    writeln!(
                        checks,
                        "    if {null} {{ missing() }}\n    let {name} = {begin};"
                    )
                }
            };
        };
        let api = self.abi.api;
        match some {
            it if it.is_plain() => Ok(Pass::plain(self.lift(it, &c))),
            Type::Ref(Mutability::Not, it) if it.is_plain() => {
                let _ = writeln!(checks, "    let {name} = {};", self.lift(it, &c));
                Ok(Pass::plain(format!("&{name}")))
            }
            Type::Ref(Mutability::Mut, it) if it.is_plain() => {
                let zero = self
                    .zero(it)
                    .ok_or("it changes a value that only its crate makes")?;
                let _ = writeln!(
                    checks,
                    "    let mut {name} = {};",
                    self.lift(it, &format!("std::mem::replace({c}, {zero})"))
                );
                Ok(Pass {
                    end: Some(format!("*{c} = {};", self.lower(it, &name))),
                    ..Pass::plain(format!("&mut {name}"))
                })
            }
            Type::Object(i) => {
                let inner = if api.objects[*i].sync {
                    ""
                } else {
                    ".into_inner()"
                };
                let begin = format!(
                    "match call::take(&it.handle) {{\n        {fail}\n        Ok(it) => it,\n    }}"
                );
                match is_option {
                    true => {
                        let _ = writeln!(
                            checks,
                            "    let {name} = match {c} {{ None => None, Some(it) => Some({begin}) }};"
                        );
                        Ok(Pass {
                            undo: Some(format!("if let Some(it) = {name} {{ it.undo(); }}")),
                            ready: Some(format!(
                                "let {name} = match {name} {{ None => None, Some(it) => Some(it.into_value(){inner}) }};"
                            )),
                            ..Pass::plain(name)
                        })
                    }
                    false => {
                        panics.push(format!("({c} ≡ None)"));
                        let _ = writeln!(
                            checks,
                            "    let {name} = match {c} {{ None => missing(), Some(it) => {begin} }};"
                        );
                        Ok(Pass {
                            undo: Some(format!("{name}.undo();")),
                            ready: Some(match (&function.access, arg) {
                                // It stays, if it is another variant.
                                (Access::Take(Some(_)), Arg::Receiver) => {
                                    format!("let mut {name} = {name}.own();")
                                }
                                _ => format!("let {name} = {name}.into_value(){inner};"),
                            }),
                            ..Pass::plain(name)
                        })
                    }
                }
            }
            Type::Ref(Mutability::Mut, it) => match &**it {
                Type::Slice(i) if api.objects[*i].form.is_bytes() => {
                    begin(
                        &format!("{c}.lent.begin()"),
                        &format!("{c}.lent.is_none()"),
                        &format!("(¬ (IsLoan {c}.lent))"),
                        true,
                    );
                    if is_option {
                        return Err("it takes an optional `&mut`".into());
                    }
                    Ok(Pass {
                        undo: Some(format!("{name}.end();")),
                        end: Some(format!("{name}.end();")),
                        ready: Some(format!("let mut {name} = {name};")),
                        ..Pass::plain(format!("{name}.get_mut()"))
                    })
                }
                Type::Object(i) | Type::Slice(i) => {
                    if is_option {
                        return Err("it takes an optional `&mut`".into());
                    }
                    let is_exclusive = !api.objects[*i].sync;
                    panics.push(format!("({c} ≡ None)"));
                    let _ = writeln!(
                        checks,
                        "    let {name} = match {c} {{ None => missing(), Some(it) => match call::take(&it.handle) {{\n        {fail}\n        Ok(it) => it,\n    }} }};"
                    );
                    let value = match is_exclusive {
                        true => format!("{name}.get_mut().get_mut()"),
                        false => format!("{name}.get_mut()"),
                    };
                    Ok(Pass {
                        undo: Some(format!("{name}.undo();")),
                        ready: Some(format!("let mut {name} = {name}.own();")),
                        end: Some(format!("call::put_back({name});")),
                        lender: Lender::Owned { is_exclusive },
                        ..Pass::plain(value)
                    })
                }
                _ => Err("it takes a callback".into()),
            },
            Type::Ref(Mutability::Not, it) => match &**it {
                Type::Object(i) if !api.objects[*i].sync => {
                    if is_option {
                        return Err("it takes an optional borrow of what isn't `Sync`".into());
                    }
                    panics.push(format!("(¬ (IsWhole {c}.old.lent))"));
                    let _ = writeln!(
                        checks,
                        "    let {name} = match {c}.lent.whole() {{ None => missing(), Some(it) => match call::take(it) {{\n        {fail}\n        Ok(it) => it,\n    }} }};"
                    );
                    Ok(Pass {
                        undo: Some(format!("{name}.undo();")),
                        ready: Some(format!("let mut {name} = {name}.own();")),
                        end: Some(format!("call::put_back({name});")),
                        lender: Lender::Owned { is_exclusive: true },
                        ..Pass::plain(format!("{name}.get_mut().get_mut()"))
                    })
                }
                Type::Object(_) => {
                    begin(
                        &format!("{c}.lent.begin()"),
                        &format!("{c}.lent.is_none()"),
                        &format!("(¬ (IsThere {c}.old.lent))"),
                        true,
                    );
                    self.used(&name, is_option)
                }
                Type::Slice(i) => {
                    let is_some = match api.objects[*i].form {
                        Form::String => format!("(¬ (IsSome {c}.lent.lent))"),
                        _ => format!("(¬ (IsSome {c}.lent))"),
                    };
                    begin(
                        &format!("{c}.lent.begin()"),
                        &format!("{c}.lent.is_none()"),
                        &is_some,
                        true,
                    );
                    self.used(&name, is_option)
                }
                _ => Err("it takes a callback".into()),
            },
            _ => Err("it has an argument that no C function takes".into()),
        }
    }

    /// A use that shares what it borrows.
    fn used(&self, name: &str, is_option: bool) -> Result<Pass> {
        let end = match is_option {
            true => format!("if let Some(it) = {name} {{ it.end(); }}"),
            false => format!("{name}.end();"),
        };
        let value = match is_option {
            true => format!("match &{name} {{ None => None, Some(it) => Some(it.get()) }}"),
            false => format!("{name}.get()"),
        };
        Ok(Pass {
            undo: Some(end.clone()),
            end: Some(end),
            lender: if is_option {
                Lender::No
            } else {
                Lender::Shared
            },
            ..Pass::plain(value)
        })
    }

    /// The call, what comes after it, and what it gives.
    fn body(
        &self,
        function: &Function,
        owner: Option<&Type>,
        sig: &Sig,
        args: &[(Arg, Type)],
        passes: &[Pass],
    ) -> Result<String> {
        let mut out = String::new();
        let ends = |out: &mut String, without: Option<usize>| {
            for (n, it) in passes.iter().enumerate() {
                if let Some(end) = it.end.as_ref().filter(|_| Some(n) != without) {
                    let _ = writeln!(out, "    {end}");
                }
            }
        };
        let borrowed: Vec<(usize, Option<Arg>)> = function
            .slots()
            .enumerate()
            .filter(|(_, it)| it.0.some().is_ref())
            .map(|(n, it)| (n, it.1))
            .collect();
        let values: Vec<String> = passes.iter().map(|it| it.value.clone()).collect();
        let [(_, lender)] = borrowed[..] else {
            if !borrowed.is_empty() {
                return Err("it gives more than one borrow".into());
            }
            if let (Access::Take(Some(variant)), Some(Type::Object(_))) = (&function.access, owner)
            {
                return self.taken(function, owner, sig, variant);
            }
            let value = self.value(function, owner, &values)?;
            let _ = writeln!(out, "    let given = {value};");
            ends(&mut out, None);
            out += &self.give(function, sig, "given")?;
            return Ok(out);
        };
        if function.err.is_some() || function.oks().len() != 1 || function.is_group() {
            return Err("it gives a borrow beside another value".into());
        }
        let ty = &function.ok;
        let is_item = function.access == Access::Item;
        let (is_option, lent) = (is_item || ty.some() != ty, ty.some());
        let Type::Ref(m, target) = lent else {
            return Err("it gives no borrow".into());
        };
        let ret = self.c(&sig.ret)?;
        let (Type::Object(i) | Type::Slice(i)) = &**target else {
            return Err("it gives a borrow of a plain value".into());
        };
        let form = &self.abi.api.objects[*i].form;
        let is_text = *form == Form::String;
        let is_one = matches!(**target, Type::Object(_));
        let at = match lender {
            None | Some(Arg::Static) => {
                let value = self.value(function, owner, &values)?;
                let _ = writeln!(out, "    let given = {value};");
                ends(&mut out, None);
                if is_text || is_one || *m == Mutability::Mut {
                    return Err("it gives a `'static` borrow that isn't of a list".into());
                }
                let given = if is_option { "given" } else { "Some(given)" };
                let _ = writeln!(out, "    {ret} {{ lent: Borrow::View({given}) }}");
                return Ok(out);
            }
            Some(it) => args.iter().position(|own| own.0 == it),
        };
        let at = at.ok_or("it borrows from no argument")?;
        let name = match args[at].0 {
            Arg::Param(n) => format!("a{n}"),
            _ => "own".into(),
        };
        // What the closure gets has the name of the use, whose place it takes.
        let mut inner = values.clone();
        let is_shared = passes[at].lender == Lender::Shared;
        inner[at] = match passes[at].lender {
            Lender::No => return Err("it borrows from what can't lend".into()),
            Lender::Shared
            | Lender::Owned {
                is_exclusive: false,
            } => "it".into(),
            Lender::Owned { is_exclusive: true } => "it.get_mut()".into(),
        };
        for (n, value) in inner.iter_mut().enumerate() {
            if n != at && value.contains(['.', '&', ' ']) {
                let _ = writeln!(out, "    let p{n} = {value};");
                *value = format!("p{n}");
            }
        }
        let call = self.value(function, owner, &inner)?;
        let one = |it: &str| match is_one {
            true => format!("from_ref({it})"),
            false => it.to_string(),
        };
        let none = match (is_text, m) {
            (true, _) => "\"\"",
            (_, Mutability::Mut) => "&mut []",
            _ => "&[]",
        };
        let closure = match is_option {
            true => {
                out += "    let mut is_some = false;\n    let some = &mut is_some;\n";
                format!(
                    "move |it| match {call} {{\n        None => {none},\n        Some(it) => {{\n            *some = true;\n            {}\n        }}\n    }}",
                    one("it")
                )
            }
            false => format!("move |it| {}", one(&call)),
        };
        let lent = match (is_shared, m) {
            (true, Mutability::Mut) => return Err("a `&` lends no `&mut`".into()),
            (true, _) => {
                let how = if is_text { "lend_text" } else { "lend" };
                let _ = writeln!(out, "    let ({name}, lent) = {name}.{how}({closure});");
                ends(&mut out, None);
                "lent".to_string()
            }
            (false, Mutability::Mut) => {
                let _ = writeln!(out, "    let lent = call::lend_mut({name}, {closure});");
                ends(&mut out, Some(at));
                "lent".into()
            }
            (false, _) => {
                let how = if is_text {
                    "call::lend_text"
                } else {
                    "call::lend"
                };
                let _ = writeln!(out, "    let lent = {how}({name}, {closure});");
                ends(&mut out, Some(at));
                "lent".into()
            }
        };
        let lent = if is_one {
            format!("{lent}.near()")
        } else {
            lent
        };
        let _ = match is_option {
            true => writeln!(
                out,
                "    if !is_some {{ {}; }}\n    {ret} {{ lent: {lent} }}",
                match is_item {
                    true => "missing()".to_string(),
                    false => format!("return {}", self.nothing(&sig.ret)?),
                }
            ),
            false => writeln!(out, "    {ret} {{ lent: {lent} }}"),
        };
        Ok(out)
    }

    /// Takes one variant apart, or leaves any other where it is.
    fn taken(
        &self,
        function: &Function,
        owner: Option<&Type>,
        sig: &Sig,
        variant: &str,
    ) -> Result<String> {
        let own = owner.ok_or("it has no type")?;
        let Type::Object(i) = own else {
            return Err("only a handle leaves a value where it is".into());
        };
        let object = &self.abi.api.objects[*i];
        let Form::Enum(all) = &object.form else {
            return Err("it has no variants".into());
        };
        let it = variant_of(all, &Some(variant.to_string())).ok_or("no such variant")?;
        let path = format!("{}::{}", self.path(own)?, ident(&it.name));
        let names: Vec<String> = (0..it.fields.len()).map(|n| format!("f{n}")).collect();
        let fields = it.fields.iter().zip(&names);
        let fields: Vec<String> = fields
            .map(|(field, name)| format!("{}: {name}", ident(&field.name)))
            .collect();
        let whole = match &names[..] {
            [it] if !function.is_group() => it.clone(),
            _ => format!("({},)", names.join(", ")),
        };
        let (get, inner) = match object.sync {
            true => ("get_mut()", ""),
            false => ("get_mut().get_mut()", ".into_inner()"),
        };
        let other = match all.len() {
            1 => "",
            _ => ", _other => unreachable!()",
        };
        let mut out = format!(
            "    let is_it = match own.{get} {{ {path} {{ .. }} => true{} }};\n    if !is_it {{\n        call::put_back(own);\n        return {};\n    }}\n    \
             let given = match call::move_out(own){inner} {{ {path} {{ {} }} => Some({whole}){other} }};\n",
            if all.len() == 1 { "" } else { ", _ => false" },
            self.nothing(&sig.ret)?,
            fields.join(", ")
        );
        out += &self.give(function, sig, "given")?;
        Ok(out)
    }

    /// The new handle of a value.
    fn handle(&self, i: usize, value: &str) -> String {
        let name = self.abi.object(i);
        match self.abi.api.objects[i].sync {
            true => format!("{name} {{ handle: call::handle({value}) }}"),
            false => format!("{name} {{ handle: call::handle(Exclusive::new({value})) }}"),
        }
    }

    /// Gives C what a call gave.
    fn give(&self, function: &Function, sig: &Sig, value: &str) -> Result<String> {
        let oks = function.oks();
        let one = |ty: &Type, value: &str| -> Result<String> {
            Ok(match ty.some() {
                Type::Object(i) => {
                    let make = |value: &str| self.handle(*i, value);
                    match ty.some() == ty {
                        true => make(value),
                        false => format!(
                            "match {value} {{ None => None, Some(it) => Some({}) }}",
                            make("it")
                        ),
                    }
                }
                Type::Ref(_, it) => self.lower(it, &format!("{value}.clone()")),
                it => self.lower(it, value),
            })
        };
        if oks.len() == 1 && function.err.is_none() && !function.is_group() {
            let made = one(&oks[0], value)?;
            return Ok(match (&oks[0], &sig.ret) {
                (Type::Unit, _) => format!("    {value}\n"),
                (ty, Ty::Handle { .. }) if ty.is_object() => format!("    Some({made})\n"),
                (_, Ty::Struct(name)) if sig.has_status() => match self.named(name) {
                    Some(it) if self.zero(&it).is_none() => {
                        format!("    {name}_given {{ value: MaybeUninit::new({made}) }}\n")
                    }
                    _ => format!("    {made}\n"),
                },
                _ => format!("    {made}\n"),
            });
        }
        let names: Vec<String> = (0..oks.len()).map(|n| format!("r{n}")).collect();
        let write = |name: &str, ty: &Type, value: &str| -> Result<String> {
            Ok(match ty {
                Type::Unit => String::new(),
                ty if ty.is_object() => {
                    format!(
                        "            {}.put(Some({}));\n",
                        raw(name),
                        one(ty, value)?
                    )
                }
                ty => format!("            {}.put({});\n", raw(name), one(ty, value)?),
            })
        };
        let mut writes = String::new();
        for (n, ty) in oks.iter().enumerate() {
            writes += &write(&Abi::out(function, n), ty, &names[n])?;
        }
        let is_whole =
            oks.len() == 1 && !matches!(&function.ok, Type::Tuple(_) if !function.ok.is_plain());
        let pattern = match is_whole && !function.is_group() {
            true => "r0".to_string(),
            false => format!("({},)", names.join(", ")),
        };
        Ok(match (&function.err, function.is_group()) {
            (Some(err), _) => format!(
                "    match {value} {{\n        Ok({pattern}) => {{\n{writes}            true\n        }}\n        Err(it) => {{\n{}            false\n        }}\n    }}\n",
                write("err", err, "it")?
            ),
            (None, true) => format!(
                "    match {value} {{\n        Some({pattern}) => {{\n{writes}            true\n        }}\n        None => false,\n    }}\n"
            ),
            (None, false) => format!("    let {pattern} = {value};\n{writes}"),
        })
    }

    /// The expression of the call.
    fn value(&self, function: &Function, owner: Option<&Type>, pass: &[String]) -> Result<String> {
        let api = self.abi.api;
        let all = pass.join(", ");
        let first = pass.first().map_or("", String::as_str);
        let form = match owner {
            Some(Type::Object(i)) => Some(api.objects[*i].form.clone()),
            Some(Type::Record(i)) => Some(Form::Struct(api.records[*i].fields.clone())),
            Some(Type::Enum(i)) => Some(Form::Enum(api.enums[*i].variants.clone())),
            _ => None,
        };
        let form = form.as_ref();
        let path = || self.path(owner.ok_or("it has no type")?);
        let fields_of = |fields: &[Field], value: &dyn Fn(usize) -> String| {
            let all = fields.iter().enumerate();
            let all: Vec<String> = all
                .map(|(n, it)| format!("{}: {}", ident(&it.name), value(n)))
                .collect();
            all.join(", ")
        };
        Ok(match &function.access {
            Access::Call => {
                let source = self.sources.functions.get(&function.path);
                let source = source.ok_or("no source has it")?;
                match owner {
                    Some(_) => format!("{}::{}({all})", path()?, ident(function.name())),
                    None => format!("{}({all})", self.public(source)?),
                }
            }
            Access::From { fallible } => {
                let (from, how) = match fallible {
                    true => ("TryFrom", "try_from"),
                    false => ("From", "from"),
                };
                let source = function.params.first().ok_or("it converts nothing")?;
                let source = self.own(&source.ty)?;
                format!("<{} as {from}<{source}>>::{how}({all})", path()?)
            }
            Access::Into => format!(
                "<{} as From<{}>>::from({all})",
                self.own(&function.ok)?,
                path()?
            ),
            Access::Make(variant) => match form {
                Some(Form::Tuple(_)) => format!("({all},)"),
                Some(Form::Array(..)) => format!("[{all}]"),
                Some(Form::Struct(fields)) => {
                    format!(
                        "{} {{ {} }}",
                        path()?,
                        fields_of(fields, &|n| pass[n].clone())
                    )
                }
                Some(Form::Enum(all)) => {
                    let it = variant_of(all, variant).ok_or("no such variant")?;
                    let name = format!("{}::{}", path()?, ident(&it.name));
                    match it.fields.is_empty() {
                        true => name,
                        false => format!(
                            "{name} {{ {} }}",
                            fields_of(&it.fields, &|n| pass[n].clone())
                        ),
                    }
                }
                _ => return Err("no such type".into()),
            },
            Access::Which => {
                let (Some(Form::Enum(variants)), Some(kind)) = (form, self.kind(function)) else {
                    return Err("no such type".into());
                };
                let path = path()?;
                let arms: String = variants
                    .iter()
                    .map(|it| {
                        let name = ident(&it.name);
                        let rest = if it.fields.is_empty() { "" } else { " { .. }" };
                        format!("{path}::{name}{rest} => {kind}::{name}, ")
                    })
                    .collect();
                format!("match {all} {{ {arms}}}")
            }
            Access::Take(_) => match form {
                Some(Form::Struct(fields)) => {
                    let names = |n: usize| format!("f{n}");
                    let parts: Vec<String> = (0..fields.len()).map(names).collect();
                    let whole = match parts.len() {
                        1 => parts[0].clone(),
                        _ => format!("({},)", parts.join(", ")),
                    };
                    format!(
                        "{{ let {} {{ {} }} = {first}; {whole} }}",
                        path()?,
                        fields_of(fields, &names)
                    )
                }
                Some(Form::Tuple(_)) => first.to_string(),
                Some(Form::Array(n, _)) => {
                    let parts: Vec<String> = (0..*n).map(|n| format!("f{n}")).collect();
                    let parts = parts.join(", ");
                    format!("{{ let [{parts}] = {first}; ({parts},) }}")
                }
                _ => return Err("it takes one variant apart".into()),
            },
            Access::Get(variant, n) => match form {
                Some(Form::Struct(fields)) => self.lend(
                    &fields[*n].ty,
                    &format!("{first}.{}", ident(&fields[*n].name)),
                    false,
                ),
                Some(Form::Tuple(all)) => self.lend(&all[*n], &format!("{first}.{n}"), false),
                Some(Form::Array(_, it)) => self.lend(it, &format!("{first}[{n}]"), false),
                Some(Form::Enum(all)) => {
                    let it = variant_of(all, variant).ok_or("no such variant")?;
                    let field = &it.fields[*n];
                    let lent = self.lend(&field.ty, "it", true);
                    let lent = match field.ty {
                        Type::Option(_) => lent,
                        _ => format!("Some({lent})"),
                    };
                    let is_only = all.len() == 1;
                    format!(
                        "match {first} {{ {}::{} {{ {}: it, .. }} => {lent}{} }}",
                        path()?,
                        ident(&it.name),
                        ident(&field.name),
                        if is_only { "" } else { ", _ => None" }
                    )
                }
                _ => return Err("no such field".into()),
            },
            Access::New => format!("std::vec::Vec::with_capacity({all})"),
            Access::Zeroed => match form {
                Some(Form::List(it)) => {
                    let zero = self.zero(it).filter(|_| self.is_same(it));
                    let zero = zero.ok_or("only a list of numbers is filled with zeros")?;
                    format!("call::zeroed({all}, {zero})")
                }
                _ => return Err("only a list is filled with zeros".into()),
            },
            Access::Push => format!("{first}.push({})", pass[1]),
            Access::Pop => match function.is_group() {
                true => format!("match {first}.pop() {{ None => None, Some(it) => Some((it,)) }}"),
                false => format!("{first}.pop()"),
            },
            Access::Item => match form {
                Some(Form::List(it)) => {
                    let lent = self.lend(it, "it", true);
                    match it.is_plain() {
                        true => format!(
                            "match {first}.get({}) {{ None => missing(), Some(it) => {lent} }}",
                            pass[1]
                        ),
                        // The caller of this looks at whether it is there.
                        false => format!(
                            "match {first}.get({}) {{ None => None, Some(it) => Some({lent}) }}",
                            pass[1]
                        ),
                    }
                }
                _ => return Err("only a list has items".into()),
            },
            Access::Clone => match form {
                Some(Form::String) => format!("std::string::String::from({first})"),
                Some(Form::List(_)) => format!("{first}.to_vec()"),
                _ => format!("{first}.clone()"),
            },
            Access::Eq => format!("{first} == {}", pass[1]),
            // A list is no type by itself there.
            Access::Hash if form.is_some_and(Form::is_sliced) => {
                format!("std::hash::hash_one(&{first})")
            }
            Access::Hash => format!("std::hash::hash_one({first})"),
            Access::Debug if form.is_some_and(Form::is_sliced) => format!("call::debug(&{first})"),
            Access::Debug => format!("call::debug({first})"),
        })
    }

    /// C's enum of the variants, which a `which` gives.
    fn kind(&self, function: &Function) -> Option<String> {
        match function.ok {
            Type::Enum(i) => Some(self.abi.enumeration(i)),
            _ => None,
        }
    }

    /// What a field at this place gives: a plain one's copy, or else a borrow. The place may be a reference to it.
    fn lend(&self, ty: &Type, place: &str, is_ref: bool) -> String {
        let form = |ty: &Type| match ty {
            Type::Object(i) => Some(&self.abi.api.objects[*i].form),
            _ => None,
        };
        let lent = |ty: &Type, place: &str, is_ref: bool| match form(ty) {
            Some(Form::String) => format!("{place}.as_str()"),
            Some(Form::List(_)) => format!("{place}.as_slice()"),
            _ if is_ref => place.to_string(),
            _ => format!("&{place}"),
        };
        match ty {
            ty if ty.is_plain() => format!("{place}.clone()"),
            Type::Option(it) => {
                let target = if is_ref {
                    place.to_string()
                } else {
                    format!("&{place}")
                };
                format!(
                    "match {target} {{ None => None, Some(it) => Some({}) }}",
                    lent(it, "it", true)
                )
            }
            ty => lent(ty, place, is_ref),
        }
    }
}

fn variant_of<'a>(all: &'a [Variant], name: &Option<String>) -> Option<&'a Variant> {
    all.iter().find(|it| Some(&it.name) == name.as_ref())
}

/// The name of a C parameter, which no local has.
fn raw(name: &str) -> String {
    format!("c_{name}")
}

fn invariants(name: &str) -> String {
    const TYPES: [(&str, &str); 3] = [
        ("cross-Packed", ""),
        ("cross-Single", " length-map"),
        ("object-Shared", ""),
    ];
    let goals: Vec<String> = TYPES
        .iter()
        .map(|it| format!("ffi_runtime-{}-is_parametric-goal", it.0))
        .collect();
    let mut text = format!(
        "{INVARIANTS}from Rattle.{name}.crate.given use {}\nfrom Rattle.ffi_runtime.contracts use node-Node-read-Hidden\n\
         from Rattle.history.contracts use Seen-read-Hidden\nfrom native.List use length-map\n",
        goals.join(", ")
    );
    for (it, with) in TYPES {
        let _ = write!(
            text,
            "\npub ffi_runtime-{it}-is_parametric {{𝓁}} :\n  ⦃the-Seen-read : Seen-read-Hidden {{𝓁}}⦄ → ⦃the-node-Node-read : node-Node-read-Hidden {{𝓁}}⦄ → ffi_runtime-{it}-is_parametric-goal {{𝓁}}\n\
             ffi_runtime-{it}-is_parametric = grind{with}\n"
        );
    }
    text
}
