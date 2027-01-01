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
pub mod node;
pub mod python;
mod retained;
mod tasks;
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
/// All of it is `#![never_panics]`, but for the exports of `Api::may_panic`, which say so themselves.
pub fn files(abi: &Abi, sources: &Sources, names: &Names, contract: u64) -> Result<Files> {
    let mut writer = Writer::new(abi, sources, names);
    writer.library(contract);
    if !abi.api.async_functions.is_empty() {
        writer.tasks()?;
    }
    (0..abi.api.objects.len()).for_each(|i| writer.holds(i));
    operations(writer, false)
}

/// The same typed operations over ffi_runtime, with only JNI entry points in the resulting library.
pub fn jni(abi: &Abi, sources: &Sources, names: &Names, contract: u64) -> Result<Files> {
    let mut writer = Writer::new(abi, sources, names);
    writer.jni_access();
    writer.line(
        "jni",
        format!(
            "pub unsafe fn contract() -> u64\n    requires {{ ⊤ }}\n{{\n    0x{contract:016x}\n}}\n"
        ),
    );
    writer
        .exports
        .insert("jni::contract".into(), "contract".into());
    if !abi.api.async_functions.is_empty() {
        writer.jni_tasks()?;
    }
    operations(writer, true)
}

fn operations(mut writer: Writer<'_>, jni: bool) -> Result<Files> {
    let abi = writer.abi;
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
    // A shared reference passed with Near::pass never constructs a Shared. Rattle asks
    // for that goal when a function lends from or through the value.
    if jni
        && !abi.api.objects.iter().any(|it| it.form.is_sliced())
        && !abi
            .api
            .all()
            .any(|(_, it)| it.loans.iter().any(Option::is_some))
    {
        writer.generics.remove("object-Shared");
    }
    match refused.is_empty() {
        true => Ok(writer.finish_for(jni)),
        false => Err(refused.join("\n")),
    }
}

const HEAD: &str = "// Written by `snek ffi`. Do not edit.\n";

/// What the contracts of each module of functions use.
const GHOSTS: &str = "\
ghost { from Rattle.ffi_runtime.specs.Cross use IsLoan, IsSome, IsThere };
ghost { from Rattle.ffi_runtime.specs.Nodes use IsLend };
";

/// What each module of functions uses.
const USES: &str = "\
use ffi_runtime::call::{self, Hold, Text, missing};
use ffi_runtime::cross::{Borrow, Loan, Near};
use ffi_runtime::exclusive::Exclusive;
use ffi_runtime::gate::{Status, unseen};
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

/// What stands between a function's result and its body, by whether what it calls may panic. No clause leaves the crate's
/// `#![never_panics]`.
fn panics(may: bool) -> &'static str {
    match may {
        true => "\n    panics_only_if { ⊤ }\n",
        false => " ",
    }
}

struct Writer<'a> {
    /// Whether it writes what Python calls, and not C.
    for_python: bool,
    abi: &'a Abi<'a>,
    sources: &'a Sources,
    names: &'a Names,
    /// Those that it names something of.
    crates: RefCell<BTreeSet<String>>,
    /// The declaration of what calls each callback, with the types of its function and data, and its model.
    callbacks: BTreeMap<String, Callback>,
    /// Linear work items passed to the dispatcher, declared beside its signature.
    work: String,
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
    /// Whether a handle has a value that borrows, in the runtime's `Kept`.
    has_kept: bool,
}

/// What a `Borrow` or a `Near` has inside.
const PACKED: &str = "cross-Packed";
/// What a `Nearby` has inside.
const NEARBY: [&str; 2] = [SINGLE, "object-Shared"];
/// What a `Passed` has inside.
const SINGLE: &str = "cross-Single";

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
    /// The runtime's types with an invariant that its use has.
    generics: &'static [&'static str],
}

#[derive(Clone, PartialEq, Eq)]
enum Lender {
    No,
    /// What C gave as this lends by itself, with no use that begins before the call. `fail` is what a refusal gives.
    Near {
        from: String,
        fail: String,
    },
    /// `ffi_runtime`'s `Nearby`, whose closure gets a `&T`, or a `Reading`, whose closure gets a `&[T]`.
    Shared,
    /// A `Nearby` of a handle that the result keeps a borrow of. The call gets this part of it.
    Whole {
        part: &'static str,
    },
    /// An `Owned`, whose closure gets a `&mut T`, or a `&mut Exclusive<T>`.
    Owned {
        is_exclusive: bool,
    },
    /// A `Sharing` of a value that borrows, whose closure gets the rest of the value and its items. What the call gets is made of the two.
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
            generics: &[],
        }
    }
}

impl<'a> Writer<'a> {
    fn new(abi: &'a Abi<'a>, sources: &'a Sources, names: &'a Names) -> Self {
        Self {
            for_python: false,
            abi,
            sources,
            names,
            crates: RefCell::default(),
            callbacks: BTreeMap::new(),
            work: String::new(),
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
    fn finish_for(self, jni: bool) -> Files {
        let name = if jni {
            crate::kotlin::crate_of(&self.abi.prefix)
        } else {
            crate_of(&self.abi.prefix)
        };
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
        // Only a library with a value that borrows names it.
        let kept = match self.has_kept {
            true => "use ffi_runtime::retained::Kept;\n",
            false => "",
        };
        let mut modules: BTreeMap<String, String> = self
            .modules
            .into_iter()
            .map(|(it, text)| {
                let retained = match text.contains("retained::") {
                    true => "use ffi_runtime::retained;\n",
                    false => "",
                };
                let text = format!("{HEAD}\n{GHOSTS}\n{uses}{USES}{retained}\n{text}");
                (it, text)
            })
            .collect();
        let types = format!(
            "{HEAD}\nuse ffi_runtime::call::Text;\nuse ffi_runtime::cross::{{Borrow, Loan, Near}};\nuse ffi_runtime::exclusive::Exclusive;\n\
             use ffi_runtime::handle::Handle;\n{kept}use std::mem::MaybeUninit;\n\n{}",
            self.types
        );
        let crates = self.abi.api.crates.join(", ");
        let named = self.crates.borrow();
        let mut deps: BTreeSet<&str> = named.iter().map(String::as_str).collect();
        deps.extend(["ffi_runtime", "history"]);
        let deps_of = |all: &BTreeSet<&str>| list("deps", all.iter().map(|it| it.to_string()));
        let below = deps_of(&deps);
        deps.insert("ffi_free");
        if jni {
            deps.insert("jni_raw");
        }
        let mut files = Vec::new();
        let types_in = if has_raw { &raw } else { &name };
        if has_raw {
            let mut calls = format!("{HEAD}\nuse crate::types::*;\n\n");
            calls += &self.work;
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
                 #![never_panics]\n\npub mod calls;\npub mod types;\n"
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
            "# Written by `snek ffi`. Do not edit.\n{}\n[c]\nno-interp-reason = \"These generated ABI entry points require a foreign caller.\"\n",
            deps_of(&deps)
        );
        if !jni {
            let mut handles = vec![
                "ffi_runtime::call::Hold".into(),
                "ffi_runtime::bench::Bench".into(),
            ];
            if !self.work.is_empty() {
                handles.push("ffi_runtime::task::Task".into());
                handles.push(format!("{raw}::calls::Work"));
            }
            manifest += &list("handles", handles.into_iter());
        }
        if jni {
            manifest += "jni = true\n";
            let text = format!(
                "{AXIOMS}\naxiom jni_raw::address, of the symbol `GetDirectBufferAddress`\n    // Why: JNI returns the direct buffer address or null. Rattle never dereferences it.\n    #[never_panics]\n    pub safe fn address(env: *const u8, buffer: *const u8) -> *mut u8;\n"
            );
            files.push((format!("{name}/imports.axioms"), text));
        }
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
        if jni {
            manifest += "\n[c.imports]\n\"jni_raw::address\" = \"GetDirectBufferAddress\"\n";
        }
        manifest += "\n[c.exports]\n";
        for (path, c) in &self.exports {
            let symbol = if jni {
                crate::kotlin::symbol(&self.abi.prefix, c)
            } else {
                c.clone()
            };
            let _ = writeln!(manifest, "\"{name}::{path}\" = \"{symbol}\"");
        }
        let mut main = format!(
            "{HEAD}//! The C functions of {crates}, which Rattle proves with them. `just c` makes the library.\n#![targets(\"x86_64-linux\")]\n\
             #![never_panics]\n\n"
        );
        if jni {
            main = format!(
                "{HEAD}//! JNI operations of {crates}. `mir2llvm` writes the JVM entry points.\n#![targets(\"x86_64-linux\")]\n#![never_panics]\n\n"
            );
        }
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
    #[allow(clippy::expect_used)] // checked signatures always carry their output slot.
    fn export(
        &mut self,
        module: &str,
        sig: &Sig,
        clauses: &str,
        body: &str,
        may_panic: bool,
    ) -> Result<()> {
        let mut params = Vec::new();
        // Only what calls into a crate that may panic is without the claim that all other glue has.
        let mut clauses = match may_panic {
            true => panics(true).trim_start_matches('\n').to_string(),
            false => clauses.to_string(),
        };
        let mut before = String::new();
        for (name, ty) in &sig.params {
            let ty_text = match ty {
                Ty::Fn(..) => format!("Option<&'static {}_{name}>", sig.name),
                Ty::Data => format!("Option<&'static {}_{name}>", sig.name),
                _ => self.parameter(ty)?,
            };
            let parameter = raw(name);
            if matches!(ty, Ty::Out(_)) && sig.has_status() {
                params.push(format!("{parameter}: Option<{ty_text}>"));
                clauses = format!(
                    "    requires {{ (it : _) → {parameter} ≡ Some it → it.old ≡ None }}\n{clauses}"
                );
                let _ = writeln!(
                    before,
                    "    let Some({parameter}) = {parameter} else {{ return call::NULL_OUT }};"
                );
            } else {
                params.push(format!("{parameter}: {ty_text}"));
                if matches!(ty, Ty::Out(_)) {
                    clauses = format!("    requires {{ {parameter}.old ≡ None }}\n{clauses}",);
                }
            }
        }
        let body = if sig.has_status() {
            let evaluate = match sig.value() {
                Ty::Void => format!("    let () = {{\n{body}    }};\n"),
                _ => {
                    let output = raw(&sig.params.last().expect("checked output").0);
                    format!("    let result = {{\n{body}    }};\n    {output}.put(result);\n")
                }
            };
            format!("{before}{evaluate}    0\n")
        } else {
            body.to_string()
        };
        if !clauses.contains("requires") {
            clauses = format!("    requires {{ ⊤ }}\n{clauses}");
        }
        for ty in sig.params.iter().map(|it| &it.1).chain([sig.value()]) {
            if let Ty::Ref(i) = ty
                && self.abi.api.objects[*i].form != Form::String
            {
                self.generics.insert(PACKED);
            }
        }
        let ret = match &sig.ret {
            Ty::Void => String::new(),
            it => format!(" -> {}", self.result(it)?),
        };
        if !clauses.contains("panics_only_if") {
            clauses += "    panics_only_if { ⊥ }\n";
        }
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

    fn jni_access(&mut self) {
        self.line(
            "jni",
            r#"#[unsafe(defines(jni_raw::address))]
fn model(_env: *const u8, _buffer: *const u8) -> *mut u8 {
    std::ptr::null_mut()
}

pub unsafe fn address(env: *const u8, buffer: *const u8) -> *mut u8
    requires { ⊤ }
{
    jni_raw::address(env, buffer)
}
"#,
        );
        self.exports.insert("jni::address".into(), "address".into());
        for (i, object) in self.abi.api.objects.iter().enumerate() {
            if object.form.block() == Some(&Type::Int(crate::ir::Int::U64)) {
                let ty = self.abi.object(i);
                let name = format!("{ty}_read");
                self.line("jni",format!(r#"pub unsafe fn {name}(source: {ty}_ref, index: usize, status: &mut i32) -> u64
    requires {{ ⊤ }}
{{
    if source.lent.is_none() {{ *status = 6; return 0; }}
    let held = match source.lent.begin() {{
        Ok(it) => it,
        Err(why) => {{ *status = call::code(why); return 0; }}
    }};
    let items = held.get();
    let value = if index < items.len() {{ items[index] }} else {{ *status = 6; 0 }};
    held.end();
    value
}}
"#));
                self.exports.insert(format!("jni::{name}"), name);
            }
            if !object.form.is_bytes() && object.form != Form::String {
                continue;
            }
            let ty = self.abi.object(i);
            for (suffix, borrow, get, dest, src, slice) in [
                (
                    "copy",
                    "ref",
                    if object.form == Form::String {
                        "get().as_bytes()"
                    } else {
                        "get()"
                    },
                    "bytes",
                    "value",
                    "&mut [u8]",
                ),
                (
                    "copy_mut",
                    "mut",
                    "get_mut()",
                    "bytes",
                    "value",
                    "&mut [u8]",
                ),
                (
                    "write",
                    "mut",
                    "get_mut()",
                    "value[offset..offset + bytes.len()]",
                    "bytes",
                    "&[u8]",
                ),
            ] {
                if borrow == "mut" && !object.form.is_bytes() {
                    continue;
                }
                let name = format!("{ty}_{suffix}");
                let (offset, fits) = if suffix == "write" {
                    (
                        "offset: usize, ",
                        "offset <= value.len() && bytes.len() <= value.len() - offset",
                    )
                } else {
                    ("", "value.len() == bytes.len()")
                };
                self.line("jni", format!(r#"pub unsafe fn {name}(source: {ty}_{borrow}, bytes: {slice}, {offset}status: &mut i32)
    requires {{ ⊤ }}
{{
    if source.lent.is_none() {{ *status = 6; return; }}
    let mut held = match source.lent.begin() {{
        Ok(it) => it,
        Err(why) => {{ *status = call::code(why); return; }}
    }};
    let value = held.{get};
    if {fits} {{
        {dest}.copy_from_slice({src});
    }} else {{
        *status = 6;
    }}
    held.end();
}}
"#));
                self.exports.insert(format!("jni::{name}"), name);
            }
        }
    }

    /// What every library has.
    fn library(&mut self, contract: u64) {
        let lib = self.abi.prefix.clone();
        let text = format!(
            r#"use std::mem::{{align_of, size_of}};
use std::process::abort;

/// C's typed hold token is exactly as large and aligned as the runtime token.
const _: () = if size_of::<Hold>() != {HOLD_WORDS} * 8 || align_of::<Hold>() != 8 {{ abort() }};

pub unsafe fn {lib}_contract() -> u64
    requires {{ ⊤ }}
{{
    0x{contract:016x}
}}

pub unsafe fn {lib}_abi_{contract:016x}()
    requires {{ ⊤ }}
{{}}

pub unsafe fn {lib}_status_message(status: i32) -> *const u8
    requires {{ ⊤ }}
{{
    call::message(status).as_ptr()
}}

pub unsafe fn {lib}_hold_release(held: &mut Hold) -> i32
    requires {{ ⊤ }}
{{
    held.release()
}}

pub unsafe fn {lib}_hold_ptr(held: &Hold) -> *const u8
    requires {{ ⊤ }}
{{
    held.ptr()
}}

pub unsafe fn {lib}_hold_len(held: &Hold) -> usize
    requires {{ ⊤ }}
{{
    held.len()
}}
"#
        );
        self.line("library", text);
        for it in [
            "contract",
            "status_message",
            "hold_release",
            "hold_ptr",
            "hold_len",
        ] {
            let name = format!("{lib}_{it}");
            self.exports.insert(format!("library::{name}"), name);
        }
        let witness = format!("{lib}_abi_{contract:016x}");
        self.exports.insert(format!("library::{witness}"), witness);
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
        // A !Sync value still has one exclusive gate. A second, shared gate keeps that
        // handle alive while a copied Near token is being used, including across free.
        let held = if object.sync {
            held
        } else {
            format!("Handle<{held}>")
        };
        let borrow = join(&name, "ref");
        if object.lifetimes > 0 {
            self.has_kept = true;
            let retained::Retained { rest, parts, .. } = self.retained(i, &name)?;
            self.types += &rest;
            self.types += &parts;
        }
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
            let clauses = "    panics_only_if { c_self ≡ None }\n";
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
                    if !object.sync {
                        return Err(format!("{name} is a list of what isn't `Sync`"));
                    }
                    format!(
                        "    let Some(c_self) = c_self else {{ missing() }};\n    let lent = match call::{lend} {{\n        \
                         Err(why) => {{\n            return call::code(why);\n        }}\n        \
                         Ok(it) => it,\n    }};\n    {borrow} {{ {wrap} }}\n"
                    )
                }
                Own::AsMut => {
                    let place = join(&name, "mut");
                    format!(
                        "    let Some(c_self) = c_self else {{ missing() }};\n    let own = match call::take(&c_self.handle) {{\n        \
                         Err(why) => {{\n            return call::code(why);\n        }}\n        \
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
                Own::AsRef => format!(
                    "    let Some(c_self) = c_self else {{ missing() }};\n    let lent = match call::lend_whole_value(&c_self.handle) {{\n        Err(why) => return call::code(why),\n        Ok(it) => it,\n    }};\n    {borrow} {{ lent }}\n"
                ),
                Own::View | Own::ViewMut => continue,
            };
            self.export(&module, &sig, clauses, &body, false)?;
        }
        Ok(())
    }

    /// What fills C's `hold` with each kind of borrow of an object's that C can read in place.
    fn holds(&mut self, i: usize) {
        let object = &self.abi.api.objects[i];
        // The items of other lists lie as only Rattle knows, so holding them gives C nothing.
        let mut all = match &object.form {
            Form::String => vec![("ref", "text")],
            it if it.block().is_some() => vec![("ref", "borrow")],
            _ => return,
        };
        if object.form.is_bytes() {
            all.push(("mut", "loan"));
        }
        let name = self.abi.object(i);
        let module = self.module(Some(&Type::Object(i)));
        for (suffix, method) in all {
            let borrow = join(&name, suffix);
            let symbol = format!("{borrow}_hold");
            self.line(
                &module,
                format!(
                    "pub unsafe fn {symbol}(c_self: {borrow}, c_held: Option<&mut Hold>) -> i32\n    requires {{ ⊤ }}\n{{\n    let Some(c_held) = c_held else {{ return call::NULL_OUT }};\n    c_held.{method}(c_self.lent)\n}}\n"
                ),
            );
            self.exports.insert(format!("{module}::{symbol}"), symbol);
        }
    }

    /// What gives up the `handle` of an object.
    fn freed(&self, i: usize) -> &'static str {
        match self.abi.api.objects[i].sync {
            true => "ffi_free::free(handle);",
            false => {
                "ffi_free::free_with(handle, |inner| panics_only_if { ⊥ } { ffi_free::free_alone(inner) });"
            }
        }
    }
}

fn variant_of<'a>(all: &'a [Variant], name: &Option<String>) -> Option<&'a Variant> {
    all.iter().find(|it| Some(&it.name) == name.as_ref())
}

/// A list of strings as `just fix` leaves it: in one line if that has room.
pub(crate) fn list(key: &str, all: impl Iterator<Item = String>) -> String {
    let all: Vec<String> = all.map(|it| toml::Value::String(it).to_string()).collect();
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
        goals.push("ffi_runtime-retained-State-is_parametric-goal".into());
    }
    let mut text = format!(
        "{INVARIANTS}from Rattle.{name}.crate.given use {}\nfrom Rattle.std.contracts use sync-keyed_mutex-KeyedMutex-read-Hidden\n\
         from Rattle.history.contracts use Ledger-read-Hidden\n",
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
            "\npub ffi_runtime-{it}-is_parametric {{𝓁}} :\n  ⦃the-sync-keyed_mutex-KeyedMutex-read : sync-keyed_mutex-KeyedMutex-read-Hidden {{𝓁}}⦄ → ⦃the-Ledger-read : Ledger-read-Hidden {{𝓁}}⦄ → ffi_runtime-{it}-is_parametric-goal {{𝓁}}\n\
             ffi_runtime-{it}-is_parametric = grind{}\n",
            with(it)
        );
    }
    if has_kept {
        text += "\npub ffi_runtime-retained-State-is_parametric {𝓁} :\n  ⦃the-sync-keyed_mutex-KeyedMutex-read : sync-keyed_mutex-KeyedMutex-read-Hidden {𝓁}⦄ → ⦃the-Ledger-read : Ledger-read-Hidden {𝓁}⦄ → ffi_runtime-retained-State-is_parametric-goal {𝓁}\nffi_runtime-retained-State-is_parametric = grind length-map\n";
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
