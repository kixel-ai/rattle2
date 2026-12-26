//! The Rattle under an [`Abi`]: a crate with each C function over the proven crates and `ffi_runtime`. Rattle proves it with them, and
//! `mir2llvm` makes the library of its MIR.
//!
//! Each function first begins a use of all that it borrows and reserves all that it takes. If one of these is refused it gives back
//! the ones before it, says why, and does nothing else. No body has `unsafe`, so the types alone say that nothing is freed twice,
//! leaks, or is used after it ends. It refuses by name what the runtime has no way to do.

use crate::abi::{Abi, Own, Sig, Ty};
use crate::collect::Sources;
use crate::header::HOLD_WORDS;
use crate::ir::{Access, Arg, Closure, Field, Form, Function, Mutability, Type, Variant};
use crate::name::{escape, join, parameter, snake};
use crate::package::Files;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

mod functions;
pub mod names;
pub mod python;
#[cfg(test)]
mod test;
mod types;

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
/// `may_panic` says that some function of the library's may.
pub fn files(
    abi: &Abi,
    sources: &Sources,
    names: &Names,
    contract: u64,
    may_panic: bool,
) -> Result<Files> {
    let mut writer = Writer::new(abi, sources, names, may_panic);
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
const AXIOMS: &str = "the proof holds only if C keeps these contracts, none of these functions unwinds, and each leaves the thread rounding to the nearest, a half to even, without FTZ or DAZ, and nothing here is proven of C\n";

const TACTIC: &str = "\
-- Written by `snek ffi`.
pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic
";

struct Writer<'a> {
    /// Whether it writes what Python calls, and not C.
    for_python: bool,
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
    /// The runtime's types with an invariant that some function here has at a type of its own, of which Rattle asks a proof then.
    generics: BTreeSet<&'static str>,
    /// Whether Python glue keeps a retained borrow in a `Kept` value.
    has_kept: bool,
}

/// What a `Borrow` or a `Near` has inside.
const PACKED: &str = "cross-Packed";
/// What a `Nearby` has inside.
const NEARBY: [&str; 2] = ["cross-Single", "object-Shared"];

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

#[derive(Clone, PartialEq, Eq)]
enum Lender {
    No,
    /// A C getter lends a field under one lock. Its refusal uses the signature’s empty result.
    Field {
        fail: String,
    },
    /// `ffi_runtime`'s `Nearby`, whose closure gets a `&T`, or a `Reading`, whose closure gets a `&[T]`.
    Shared,
    /// An `Owned`, whose closure gets a `&mut T`, or a `&mut Exclusive<T>`.
    Owned {
        is_exclusive: bool,
    },
    /// `cpython_glue`'s `Keeping`, whose closure gets the rest of the value and its items. What the call gets is made of the two.
    Kept {
        value: String,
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

impl<'a> Writer<'a> {
    fn new(abi: &'a Abi<'a>, sources: &'a Sources, names: &'a Names, may_panic: bool) -> Self {
        Self {
            for_python: false,
            never_panics: !may_panic,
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
            generics: BTreeSet::new(),
            has_kept: false,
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
        let deps_of = |all: &BTreeSet<&str>| list("deps", all.iter().map(|it| it.to_string()));
        let below = deps_of(&deps);
        deps.insert("ffi_free");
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
                    format!("# Written by `snek ffi`. Do not edit.\n{below}"),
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
        let listed = |key: &str, all: &BTreeSet<String>| {
            list(key, all.iter().map(|it| format!("{types_in}::types::{it}")))
        };
        let mut manifest = format!(
            "# Written by `snek ffi`. Do not edit.\n{}\n[c]\nhandles = [\"ffi_runtime::call::Hold\", \"ffi_runtime::node::Node\"]\n",
            deps_of(&deps)
        );
        if has_raw {
            let all = self.callbacks.keys();
            let all =
                all.flat_map(|it| ["", "_data"].map(|end| format!("{raw}::calls::{it}{end}")));
            manifest += &list("opaque", all);
        }
        manifest += &listed("pointers", &self.pointers);
        manifest += &listed("borrows", &self.borrows);
        manifest += "\n[c.values]\n";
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
            (format!("{name}/proofs/Lib.antt"), TACTIC.into()),
        ]);
        // Rattle has no such goal of a type that no function uses, and refuses a file that names one.
        if !self.generics.is_empty() || self.has_kept {
            let text = invariants(&name, &self.generics, self.has_kept);
            files.push((format!("{name}/proofs/Invariants.antt"), text));
        }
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
        for ty in sig.params.iter().map(|it| &it.1).chain([&sig.ret]) {
            if let Ty::Ref(i) = ty
                && self.abi.api.objects[*i].form != Form::String
            {
                self.generics.insert(PACKED);
            }
        }
        for (_, ty) in &sig.params {
            // It begins a use of what a `Near` leads to, unless each use has to have that alone.
            if let Ty::Ref(i) = ty
                && self.abi.api.objects[*i].sync
                && !self.abi.api.objects[*i].form.is_sliced()
            {
                self.generics.extend(NEARBY);
            }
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
            r#"use ffi_runtime::call::Hold;
use ffi_runtime::node::Node;
use history::Seen;
use std::mem::{{align_of, size_of}};
use std::process::abort;

/// C's `{lib}_hold_room` is as large and as aligned as what this writes there.
const _: () = if size_of::<Hold>() != {HOLD_WORDS} * 8 || align_of::<Hold>() != 8 {{ abort() }};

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
    out: &mut MaybeUninit<Hold>,
)
    requires {{ (it : _) → node ≡ Some it → IsLend it.now epoch seen }}
{hold_panics}{{
    call::hold(node, epoch, seen, is_mut, status, out)
}}

/// The rest says again what was held, which the room knows.
pub unsafe fn {lib}_release(_node: Option<&'static Node>, _epoch: u64, _is_mut: bool, held: &mut Hold)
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
                        Form::String => {
                            ("lend_whole_text(&c_self.handle, |it| it.as_str())", "lent")
                        }
                        _ => ("lend_whole(&c_self.handle, |it| it.as_slice())", "lent"),
                    };
                    let none = match object.form {
                        Form::String => "Text::none()",
                        _ => "Borrow::none()",
                    };
                    if !object.sync {
                        return Err(format!("{name} is a list of what isn't `Sync`"));
                    }
                    self.generics.extend(NEARBY);
                    format!(
                        "    let Some(c_self) = c_self else {{ missing() }};\n    let lent = match call::{lend} {{\n        \
                         Err(why) => {{\n            refused(c_status, why);\n            return {borrow} {{ lent: {none} }};\n        }}\n        \
                         Ok(it) => it,\n    }};\n    {borrow} {{ {wrap} }}\n"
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
            true => "ffi_free::free(handle);",
            false => "ffi_free::free_alone(handle);",
        }
    }
}

fn variant_of<'a>(all: &'a [Variant], name: &Option<String>) -> Option<&'a Variant> {
    all.iter().find(|it| Some(&it.name) == name.as_ref())
}

/// A list of strings as `just fix` leaves it: in one line if that has room.
fn list(key: &str, all: impl Iterator<Item = String>) -> String {
    let all: Vec<String> = all.map(|it| format!("\"{it}\"")).collect();
    let line = format!("{key} = [{}]\n", all.join(", "));
    match line.trim_end().len() <= 80 {
        true => line,
        false => format!("{key} = [\n  {},\n]\n", all.join(",\n  ")),
    }
}

/// The name of a C parameter, which no local has.
fn raw(name: &str) -> String {
    format!("c_{name}")
}

fn invariants(name: &str, generics: &BTreeSet<&str>, has_kept: bool) -> String {
    let mut goals: Vec<String> = generics
        .iter()
        .map(|it| format!("ffi_runtime-{it}-is_parametric-goal"))
        .collect();
    if has_kept {
        goals.push("cpython_glue-kept-State-is_parametric-goal".into());
    }
    let mut text = format!(
        "{INVARIANTS}from Rattle.{name}.crate.given use {}\nfrom Rattle.std.contracts use sync-keyed_mutex-KeyedMutex-read-Hidden\n\
         from Rattle.history.contracts use Ledger-read-Hidden, Seen-read-Hidden\n",
        goals.join(", ")
    );
    // A `Single` speaks of a length.
    let with = |it: &str| {
        if it == "cross-Single" {
            " length-map"
        } else {
            ""
        }
    };
    if has_kept || generics.iter().any(|it| !with(it).is_empty()) {
        text += "from native.List use length-map\n";
    }
    for it in generics {
        let _ = write!(
            text,
            "\npub ffi_runtime-{it}-is_parametric {{𝓁}} :\n  ⦃the-Seen-read : Seen-read-Hidden {{𝓁}}⦄ → ⦃the-sync-keyed_mutex-KeyedMutex-read : sync-keyed_mutex-KeyedMutex-read-Hidden {{𝓁}}⦄ → ⦃the-Ledger-read : Ledger-read-Hidden {{𝓁}}⦄ → ffi_runtime-{it}-is_parametric-goal {{𝓁}}\n\
             ffi_runtime-{it}-is_parametric = grind{}\n",
            with(it)
        );
    }
    if has_kept {
        text += "\npub cpython_glue-kept-State-is_parametric {𝓁} :\n  ⦃the-Seen-read : Seen-read-Hidden {𝓁}⦄ → ⦃the-sync-keyed_mutex-KeyedMutex-read : sync-keyed_mutex-KeyedMutex-read-Hidden {𝓁}⦄ → ⦃the-Ledger-read : Ledger-read-Hidden {𝓁}⦄ → cpython_glue-kept-State-is_parametric-goal {𝓁}\ncpython_glue-kept-State-is_parametric = grind length-map\n";
    }
    text
}

/// An identifier of Rattle's, raw where it is a keyword.
fn ident(name: &str) -> String {
    const WORDS: &str = " abstract as async await become box break const continue do dyn else enum extern false final fn for gen \
        if impl in let loop macro match mod move mut override priv pub ref return static struct trait true try type typeof unsafe \
        unsized use virtual where while yield ";
    match WORDS.contains(&format!(" {name} ")) {
        true => format!("r#{name}"),
        false => name.into(),
    }
}
