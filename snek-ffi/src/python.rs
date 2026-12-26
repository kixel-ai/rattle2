//! The CPython extension of a crate, which calls it directly through `snek-python`, and the types of it for a type checker.
//!
//! - A number, a `bool`, a tuple and `None` are Python's own, and an enum without fields an `IntEnum`.
//! - Any other plain value is an instance of a class of its own, which has the value. Its functions make one of its parts, and give
//!   those.
//! - Of what stays Rust's, a `T` owns a value and a `TRef` borrows one. Every `T` is a `TRef` too, so what takes a `&T` takes both.
//! - `Err(it)` raises an exception, whose `error` is `it`.
//!
//! Nothing here is proven: tests compare it with Rattle's interpreter.

use crate::call::{Call, Rust, ident};
use crate::collect::with_parts;
use crate::ir::{Access, Api, Arg, Form, Function, Mutability, Receiver, Type, Variant, each};
use crate::name::snake;
use crate::package::{Files, Library};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

#[cfg(test)]
mod test;

type Result<T> = std::result::Result<T, String>;

/// Where the packages are that the extension depends on.
pub struct Paths {
    /// The folder of `snek-python`.
    pub runtime: String,
    /// The folder with a package for each crate of the API. If it is relative, it is in the extension's, which then is a workspace.
    pub crates: String,
}

/// The files of the Python package, and of the Cargo package that builds its extension.
pub fn files(library: &Library, paths: &Paths) -> Result<Files> {
    files_without(library, paths, &[])
}

/// As [`files`], without the exports with these paths.
pub fn files_without(library: &Library, paths: &Paths, left_out: &[&str]) -> Result<Files> {
    let api = with_parts(&library.api)?;
    let name = &library.name;
    let writer = Writer {
        library: name,
        python: Python {
            api: &api,
            package: "",
        },
        rust: Rust { api: &api },
    };
    let made = writer.write(left_out)?;
    let docs = module_docs(name, &api.crates.join(", "));
    let mut files = vec![
        ("Cargo.toml".into(), manifest(library, paths)),
        ("build.rs".into(), BUILD.into()),
        ("src/lib.rs".into(), made.extension),
        (
            format!("{name}/__init__.py"),
            format!("{docs}\nfrom ._native import *\n"),
        ),
        (
            format!("{name}/__init__.pyi"),
            format!("{docs}\n{}", made.stub),
        ),
        (format!("{name}/py.typed"), String::new()),
    ];
    // A library exposes one Python module for each crate. The native
    // extension still owns the classes, while these small modules provide
    // the crate-local names that callers use.
    if api.crates.len() > 1 {
        for crate_name in &api.crates {
            let module = crate_name.replace('-', "_");
            let mut py = format!("\"\"\"The {crate_name} part of {name}.\"\"\"\n\n");
            let mut pyi = format!("\"\"\"The {crate_name} part of {name}.\"\"\"\n\n");
            // Classes are emitted by the native module with a crate prefix so
            // two crates can export the same Rust name.  Re-export the
            // crate-local spelling from its submodule as well.  This keeps a
            // multi-crate package pleasant to import while preserving one
            // unambiguous native namespace.
            for ty in (0..api.records.len())
                .map(Type::Record)
                .chain((0..api.enums.len()).map(Type::Enum))
                .chain((0..api.objects.len()).map(Type::Object))
            {
                let Some(path) = api.path(&ty) else { continue };
                if path.first() != Some(crate_name) {
                    continue;
                }
                let exported = Python {
                    api: &api,
                    package: "",
                }
                .class(&ty);
                let local = path[1..]
                    .iter()
                    .map(|it| Python::segment(it))
                    .collect::<Vec<_>>()
                    .join("_");
                if exported != local {
                    let _ = writeln!(py, "from .._native import {exported} as {local}");
                    let _ = writeln!(pyi, "from .._native import {exported} as {local}");
                }
            }
            for (owner, function) in api.all() {
                if function.path.first() != Some(crate_name) {
                    continue;
                }
                let exported = Python {
                    api: &api,
                    package: "",
                }
                .name(&function, owner.as_ref());
                let local = Python {
                    api: &api,
                    package: "",
                }
                .local_name(&function, owner.as_ref());
                if exported == local {
                    continue;
                }
                let _ = writeln!(py, "from .._native import {exported} as {local}");
                let _ = writeln!(pyi, "from .._native import {exported} as {local}");
            }
            let _ = writeln!(
                py,
                "\n__all__ = [name for name in globals() if not name.startswith('_')]"
            );
            files.push((format!("{name}/{module}/__init__.py"), py));
            files.push((format!("{name}/{module}/__init__.pyi"), pyi));
            files.push((format!("{name}/{module}/py.typed"), String::new()));
        }
    }
    Ok(files)
}

fn module_docs(name: &str, crates: &str) -> String {
    format!(
        r#""""{name} calls {crates}, which is written in Rattle. Written by `snek ffi`. Do not edit.

Rattle proved the MIR of {crates}. The Rust made of it, this package and all under it are only tested.

A `T` owns a value that stays Rust's. `free` drops it now, or else Python does with the last reference. A `TRef` is a borrow of one,
`&T`: functions lend them, and every `T` is one too. It keeps the value that lent it. A function that takes a `T` moves the value
out, and leaves an empty `T`. Each call checks what it gets, and one that Rust's borrow checker would refuse raises `BorrowError`
and does nothing. Any thread may use all of them.

Every other class has a plain value, which never changes. `==`, `hash()` and `repr()` are Rust's where it has them, and `==` raises
`TypeError` where it doesn't.

Nothing here converts or copies unless you call it. `Bytes.view` and `String.view` borrow Python's own memory, `clone` copies to a
value of Rust's, and `copy` to one of Python's. `read` gives a memoryview of numbers where they lie, and until it is released no
call may change or move what it is of. CPython allocates an object for each value that a call gives, and Rust what the call's
documentation says.
"""
"#
    )
}

/// An extension's calls of CPython stay undefined until that loads it, which a Mac's linker has to be told.
const BUILD: &str = r#"// Written by `snek ffi`. Do not edit.
fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_OS").is_ok_and(|it| it == "macos") {
        println!("cargo::rustc-cdylib-link-arg=-undefined");
        println!("cargo::rustc-cdylib-link-arg=dynamic_lookup");
    }
}
"#;

fn manifest(library: &Library, paths: &Paths) -> String {
    let mut out = format!(
        "# Written by `snek ffi`. Do not edit.\n[package]\nname = \"{0}-python\"\nversion = \"0.0.0\"\nedition = \"2024\"\npublish = false\n\n\
         [lib]\nname = \"{0}_native\"\ncrate-type = [\"cdylib\"]\n\n\
         [features]\ndefault = [\"abi3\"]\nabi3 = [\"snek-python/abi3\"]\nabi3t = [\"snek-python/abi3t\"]\n\n[dependencies]\n",
        library.name
    );
    for it in &library.api.crates {
        let _ = writeln!(
            out,
            "{it} = {{ path = {:?} }}",
            format!("{}/{it}", paths.crates)
        );
    }
    let _ = writeln!(
        out,
        "snek-python = {{ path = {:?}, default-features = false }}",
        paths.runtime
    );
    if Path::new(&paths.crates).is_relative() {
        out += "\n[workspace]\n";
    }
    out
}

/// How Python names what a library exports, which the extension and what tests it agree on.
#[derive(Clone, Copy)]
pub struct Python<'a> {
    /// With the functions of [`with_parts`].
    pub api: &'a Api,
    /// What comes before a name of the package: nothing inside of it, or else its own and a `.`.
    pub package: &'a str,
}

impl Python<'_> {
    fn segment(name: &str) -> String {
        let mut out = String::with_capacity(name.len());
        for byte in name.bytes() {
            out.push(match byte {
                b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'_' => byte as char,
                _ => '_',
            });
        }
        escape(&out)
    }

    /// The class of a type with a name, or that owns one of its values.
    pub fn class(&self, ty: &Type) -> String {
        let path = self.api.path(ty).map(|it| {
            let start = usize::from(self.api.crates.len() == 1);
            it[start..]
                .iter()
                .map(|it| Self::segment(it))
                .collect::<Vec<_>>()
                .join("_")
        });
        format!("{}{}", self.package, path.unwrap_or_default())
    }

    /// The type of what a function returns, or of what it takes unless the result keeps that borrowed.
    pub fn annotation(&self, ty: &Type) -> String {
        match ty {
            Type::Unit => "None".into(),
            Type::Bool => "_builtins.bool".into(),
            Type::Int(_) | Type::U128 | Type::I128 => "_builtins.int".into(),
            Type::F32 | Type::F64 => "_builtins.float".into(),
            Type::Option(it) => format!("{} | None", self.annotation(it)),
            Type::Tuple(all) => self.tuple(all.iter()),
            Type::Array(n, it) => self.tuple(std::iter::repeat_n(&**it, *n)),
            Type::Ref(_, it) if it.is_plain() => self.annotation(it),
            Type::Ref(Mutability::Not, it) => self.class(it) + "Ref",
            Type::Ref(_, it) if self.is_bytes(it) => self.class(it) + "Mut",
            Type::Ref(_, it) => self.class(it),
            ty => self.class(ty),
        }
    }

    fn tuple<'t>(&self, all: impl Iterator<Item = &'t Type>) -> String {
        let all: Vec<String> = all.map(|it| self.annotation(it)).collect();
        format!("_builtins.tuple[{}]", all.join(", "))
    }

    /// Whether a borrow of this is a `[u8]`.
    fn is_bytes(&self, ty: &Type) -> bool {
        matches!(ty, Type::Slice(i) if self.api.objects[*i].form.is_bytes())
    }

    /// The name of a function, below its class if it has one.
    pub fn name(&self, function: &Function, owner: Option<&Type>) -> String {
        match (owner, &function.access) {
            (Some(_), Access::Eq) => "__eq__".into(),
            (Some(_), Access::Hash) => "__hash__".into(),
            (Some(_), Access::Debug) => "__repr__".into(),
            (Some(_), _) => escape(function.name()),
            (None, _) => {
                let local = self.local_name(function, owner);
                let qualified = match self.api.crates.len() > 1 {
                    true => format!("{}_{}", Self::segment(&function.path[0]), local),
                    false => local,
                };
                format!("{}{}", self.package, escape(&qualified))
            }
        }
    }

    /// The unqualified Python name of an item in a crate-local module.
    fn local_name(&self, function: &Function, owner: Option<&Type>) -> String {
        match (owner, &function.access) {
            (Some(_), Access::Eq) => "__eq__".into(),
            (Some(_), Access::Hash) => "__hash__".into(),
            (Some(_), Access::Debug) => "__repr__".into(),
            (Some(_), _) => escape(function.name()),
            (None, _) => function.path[1..]
                .iter()
                .map(|it| Self::segment(it))
                .collect::<Vec<_>>()
                .join("_"),
        }
    }

    /// The exception that an error raises.
    pub fn exception(&self, error: &Type) -> String {
        match self.api.path(error) {
            Some(_) => self.class(error) + "Exception",
            None => format!("{}RustError", self.package),
        }
    }
}

/// A function of a class or of the module.
struct Method {
    name: String,
    /// The type of each parameter, but for `self`.
    params: Vec<(String, String)>,
    returns: String,
    docs: String,
    has_self: bool,
    /// Its `rt::Method`.
    how: String,
}

struct Class {
    name: String,
    docs: String,
    base: Option<String>,
    /// Whether another is below it, which only the class of a borrow has.
    is_base: bool,
    methods: Vec<Method>,
    /// The functions of Python's own protocols, by the names of their slots.
    slots: Vec<(&'static str, String)>,
}

struct Writer<'a> {
    library: &'a str,
    python: Python<'a>,
    rust: Rust<'a>,
}

struct Made {
    extension: String,
    stub: String,
}

/// The code of the extension, in the parts that it is made of.
#[derive(Default)]
struct Code {
    /// The types that stand for those of the crate, and the functions.
    items: String,
    /// The tables of methods.
    tables: String,
    /// What runs as the module loads.
    makes: String,
}

impl Writer<'_> {
    fn write(&self, left_out: &[&str]) -> Result<Made> {
        let api = self.python.api;
        let (mut code, mut stub) = (Code::default(), String::new());
        let mut errors: Vec<&Type> = Vec::new();
        for (_, it) in api.all() {
            let named = it.err.iter().filter(|it| api.path(it).is_some());
            errors.extend(named.filter(|it| !errors.contains(it)).collect::<Vec<_>>());
        }
        // What the crate exports, with the number that its Rust function has.
        let mut functions: BTreeMap<Option<String>, Vec<Method>> = BTreeMap::new();
        let mut slots: BTreeMap<String, Vec<(&'static str, String)>> = BTreeMap::new();
        for (n, (owner, function)) in api.all().enumerate() {
            let path = function.path.join("::");
            // An `IntEnum` has those of Python's protocols.
            let is_bare = matches!(owner, Some(Type::Enum(i)) if api.enums[i].is_bare());
            let is_protocol = matches!(function.access, Access::Eq | Access::Hash | Access::Debug);
            if left_out.contains(&&*path) || is_bare && is_protocol {
                continue;
            }
            let about = |error| format!("Python: `{path}`: {error}");
            self.check(function, owner.as_ref()).map_err(about)?;
            let error = function.err.as_ref();
            let error = error.map(|it| errors.iter().position(|other| *other == it));
            self.function(&mut code, n, owner.as_ref(), function, error);
            let class = owner.as_ref().map(|it| self.place(function, it));
            let slot = match (&function.access, &owner) {
                (Access::Eq, Some(_)) => "Py_tp_richcompare",
                (Access::Hash, Some(_)) => "Py_tp_hash",
                (Access::Debug, Some(_)) => "Py_tp_repr",
                _ => {
                    let method = self.method(n, owner.as_ref(), function);
                    functions.entry(class).or_default().push(method);
                    continue;
                }
            };
            let own = (slot, format!("f{n}"));
            slots
                .entry(class.unwrap_or_default())
                .or_default()
                .push(own);
        }
        let mut classes = Vec::new();
        for i in (0..api.enums.len()).filter(|i| api.enums[*i].is_bare()) {
            let name = self.python.class(&Type::Enum(i));
            let methods = functions.remove(&Some(name)).unwrap_or_default();
            classes.push(self.enumeration(&mut code, &mut stub, i, methods)?);
        }
        let first = classes.len();
        let mut plain = |ty: Type, docs: &str| {
            let name = self.python.class(&ty);
            let n = classes.len() - first;
            let own = self.rust.ty(&ty);
            let _ = writeln!(
                code.items,
                "static P{n}: rt::Class = rt::Class::new();\nimpl rt::Plain<{own}> for K {{\n\t\
                 unsafe fn give(value: {own}) -> rt::Made<rt::Owned> {{ rt::value(&P{n}, value) }}\n\t\
                 unsafe fn take(o: rt::Obj, at: &str) -> rt::Made<{own}> {{ rt::take(o, &P{n}, {name:?}, at) }}\n}}\n"
            );
            let class = Class {
                docs: docs.into(),
                base: None,
                is_base: false,
                methods: functions.remove(&Some(name.clone())).unwrap_or_default(),
                slots: slots.remove(&name).unwrap_or_default(),
                name,
            };
            let spec = self.class(&mut code.tables, &mut stub, &class);
            let _ = writeln!(
                code.makes,
                "\t\trt::plains::<{own}>(module, &P{n}, &{spec})?;"
            );
            classes.push(class);
        };
        for (i, it) in api.records.iter().enumerate() {
            plain(Type::Record(i), &it.docs);
        }
        for (i, it) in api.enums.iter().enumerate() {
            if !it.is_bare() {
                plain(Type::Enum(i), &it.docs);
            }
        }
        for i in 0..api.objects.len() {
            let name = self.python.class(&Type::Object(i));
            let of = self.object(i, |name| {
                let methods = functions
                    .remove(&Some(name.to_string()))
                    .unwrap_or_default();
                (methods, slots.remove(name).unwrap_or_default())
            });
            let specs: Vec<String> = (of.iter())
                .map(|it| self.class(&mut code.tables, &mut stub, it))
                .collect();
            let changing = match specs.get(2) {
                Some(it) => format!("Some(&{it})"),
                None => "None".into(),
            };
            let is_leaf = api.only_frees(i);
            let _ = writeln!(
                code.items,
                "static C{i}: rt::Classes = rt::Classes::new();\nstruct O{i};\nimpl rt::Handle for O{i} {{\n\t\
                 type Value = {};\n\tconst NAME: &'static str = {name:?};\n\tconst IS_LEAF: bool = {is_leaf};\n\t\
                 fn classes() -> &'static rt::Classes {{ &C{i} }}\n}}\n",
                self.rust.ty(&Type::Object(i))
            );
            let _ = writeln!(
                code.makes,
                "\t\trt::handles::<O{i}>(module, &{}, &{}, {changing})?;",
                specs[1], specs[0]
            );
            classes.extend(of);
        }
        let own = functions.remove(&None).unwrap_or_default();
        if let Some(it) = functions.keys().flatten().chain(slots.keys()).next() {
            return Err(format!("Python: `{it}` has functions, but no class"));
        }
        self.claim(&classes, &own, &errors)?;
        for (n, it) in errors.iter().enumerate() {
            let (name, of) = (self.python.exception(it), self.python.class(it));
            let _ = writeln!(
                code.makes,
                "\t\trt::exception(module, &E[{n}], {}, {}, rt::rust_error().object())?;",
                c(&format!("{}.{name}", self.library)),
                c(&format!(
                    "A call returned an `Err`, whose `{of}` is `error`."
                ))
            );
            let _ = write!(stub, "\nclass {name}(RustError):\n\terror: {of}\n");
        }
        for it in &own {
            stub.push('\n');
            method(&mut stub, it, false);
        }
        let table = table("FUNCTIONS", &own, "");
        Ok(Made {
            extension: self.extension(&code, &table, errors.len()),
            stub: format!("{STUB}{stub}"),
        })
    }

    /// The class that a function of a type is a method of. What only borrows is that of the borrow, which the owner's is below.
    fn place(&self, function: &Function, owner: &Type) -> String {
        let is_lent =
            function.receiver == Some(Receiver::Ref) && function.keeps() != Some(Arg::Receiver);
        let part = if owner.is_object() && is_lent {
            "Ref"
        } else {
            ""
        };
        self.python.class(owner) + part
    }

    /// Refuses what Python has no form for, or this none yet.
    fn check(&self, function: &Function, owner: Option<&Type>) -> Result<()> {
        if function.receiver == Some(Receiver::Mut) && owner.is_some_and(Type::is_plain) {
            return Err("it changes a plain value in place, which no value of Python's can".into());
        }
        if function.is_group() && function.err.is_some() {
            return Err("it returns a `Result` of an `Option` of a tuple that isn't plain".into());
        }
        let params = function.params.iter().map(|it| &it.ty);
        for ty in params.clone() {
            if matches!(ty.base(), Type::Closure(_)) {
                return Err("Python has no binding for a callback yet".into());
            }
            if matches!(ty, Type::Ref(Mutability::Mut, it) if it.is_plain()) {
                return Err("it changes a plain value of the caller's in place".into());
            }
        }
        for ty in params.chain(function.oks()).chain(&function.err) {
            let mut why = None;
            each(ty, &mut |it| match it {
                Type::Option(some) if matches!(**some, Type::Option(_) | Type::Unit) => {
                    why = Some("`None` would be two values of an `Option` in it");
                }
                Type::Result(..) => why = Some("it has a `Result` inside another type"),
                Type::Tuple(all) if it.is_plain() && all.len() > 4 => {
                    why = Some("it has a plain tuple of more than 4");
                }
                _ => {}
            });
            if let Some(why) = why {
                return Err(why.into());
            }
        }
        Ok(())
    }

    /// Refuses two items of one name.
    fn claim(&self, classes: &[Class], own: &[Method], errors: &[&Type]) -> Result<()> {
        let mut names: Vec<String> = vec!["BorrowError".into(), "RustError".into()];
        names.extend(errors.iter().map(|it| self.python.exception(it)));
        names.extend(own.iter().map(|it| it.name.clone()));
        for it in classes {
            names.push(it.name.clone());
            names.extend((it.methods.iter()).map(|of| format!("{}.{}", it.name, of.name)));
            // It has those of the borrow too.
            if let Some(base) = &it.base {
                let base = classes.iter().find(|it| it.name == *base);
                let all = base.iter().flat_map(|it| &it.methods);
                names.extend(all.map(|of| format!("{}.{}", it.name, of.name)));
            }
        }
        names.sort();
        match names.windows(2).find(|it| it[0] == it[1]) {
            Some(it) => Err(format!("Python: two items would both be `{}`", it[0])),
            None => Ok(()),
        }
    }

    // ---- Classes

    /// An `IntEnum`, with the crate's own functions.
    fn enumeration(
        &self,
        code: &mut Code,
        stub: &mut String,
        i: usize,
        methods: Vec<Method>,
    ) -> Result<Class> {
        let (it, ty) = (&self.python.api.enums[i], Type::Enum(i));
        let name = self.python.class(&ty);
        // What every `IntEnum` has.
        const TAKEN: &str = " as_integer_ratio bit_count bit_length conjugate denominator from_bytes imag is_integer name numerator real \
            to_bytes value ";
        if let Some(it) = (methods.iter()).find(|it| TAKEN.contains(&format!(" {} ", it.name))) {
            let message = format!("Python: `{name}.{}` is a name of every `IntEnum`", it.name);
            return Err(message);
        }
        let _ = writeln!(
            stub,
            "\nclass {name}(_enum.IntEnum):\n{}",
            docstring(&it.docs, "\t")
        );
        let (mut gives, mut takes, mut variants) = (String::new(), String::new(), String::new());
        let own = self.rust.ty(&ty);
        for (n, v) in it.variants.iter().enumerate() {
            let number = i64::try_from(v.discriminant)
                .map_err(|_| format!("Python: `{name}::{}` doesn't fit 64 bits", v.name))?;
            let member = member(v);
            let _ = write!(stub, "\t{member} = {number}\n{}", docstring(&v.docs, "\t"));
            let _ = write!(variants, "({}, {number}), ", c(&member));
            let _ = write!(gives, "{own}::{} => {n}, ", ident(&v.name));
            let _ = write!(takes, "{number} => Ok({own}::{}), ", ident(&v.name));
        }
        let count = it.variants.len();
        let _ = writeln!(
            code.items,
            "static E{i}: rt::Class = rt::Class::new();\nstatic M{i}: [rt::Class; {count}] = [const {{ rt::Class::new() }}; {count}];\n"
        );
        if !it.is_kind {
            let _ = writeln!(
                code.items,
                "impl rt::Plain<{own}> for K {{\n\t\
                 unsafe fn give(value: {own}) -> rt::Made<rt::Owned> {{ rt::member(&M{i}, match value {{ {gives}}}) }}\n\t\
                 unsafe fn take(o: rt::Obj, at: &str) -> rt::Made<{own}> {{\n\t\t\
                 match rt::chosen(o, &E{i}, {name:?}, at)? {{ {takes}_ => Err(rt::unexpected(at, {name:?}, o)) }}\n\t}}\n}}\n"
            );
        }
        for it in &methods {
            method(stub, it, true);
        }
        (code.tables).push_str(&table(&format!("OF_{name}"), &methods, &format!("{name}.")));
        let _ = writeln!(
            code.makes,
            "\t\trt::enumeration(module, (&E{i}, &M{i}), {}, {}, [{variants}], OF_{name}.get())?;",
            c(&format!("{}.{name}", self.library)),
            c(&it.docs)
        );
        Ok(Class {
            name,
            docs: it.docs.clone(),
            base: None,
            is_base: false,
            methods,
            slots: Vec::new(),
        })
    }

    /// The classes of object `i`: that of a borrow, that of the value, and for `Bytes` that of a `&mut [u8]`. `parts` has what the
    /// crate has for each.
    fn object(
        &self,
        i: usize,
        mut parts: impl FnMut(&str) -> (Vec<Method>, Vec<(&'static str, String)>),
    ) -> Vec<Class> {
        let it = &self.python.api.objects[i];
        let name = self.python.class(&Type::Object(i));
        let mut class = |name: String, docs: String, base: Option<String>| {
            let (methods, slots) = parts(&name);
            Class {
                name,
                docs,
                base,
                is_base: false,
                methods,
                slots,
            }
        };
        let docs = format!("`&{name}`: a borrow of a `{name}`, or one itself.");
        let mut lent = class(format!("{name}Ref"), docs, None);
        lent.is_base = true;
        let docs = format!("{}\n\nIt owns its value.", it.docs);
        let mut own = class(name.clone(), docs.trim().into(), Some(lent.name.clone()));
        let of = |how: &str, name: &str, returns: &str, docs: &str| Method {
            name: name.into(),
            params: Vec::new(),
            returns: returns.into(),
            docs: docs.into(),
            has_self: true,
            how: format!("rt::Method::Alone(rt::{how})"),
        };
        let docs = "Drops the value now, or raises `BorrowError` if something still borrows it. Each later use raises that too, but for another `free`, which does nothing.";
        own.methods
            .push(of(&format!("free::<O{i}>"), "free", "None", docs));
        let item = match &it.form {
            Form::String => "u8".to_string(),
            Form::List(it) => self.rust.ty(it),
            _ => return vec![lent, own],
        };
        let len = format!("rt::len::<O{i}, {item}>");
        lent.slots.push(("Py_sq_length", len));
        let mut view = |what: &str, takes: &str, docs: &str| {
            own.methods.push(Method {
                name: "view".into(),
                params: vec![("object".into(), takes.into())],
                returns: format!("{name}Ref"),
                docs: docs.into(),
                has_self: false,
                how: format!("rt::Method::One(rt::{what})"),
            });
        };
        if it.form == Form::String {
            let docs = "A borrow of Python's own text, with no copy. CPython makes UTF-8 of a text that isn't ASCII once, and keeps it.";
            view(&format!("view_text::<O{i}>"), "_builtins.str", docs);
            let docs = "Python's own text: a copy, with an allocation.";
            let copy = of(&format!("copy_text::<O{i}>"), "copy", "_builtins.str", docs);
            lent.methods.push(copy);
        } else if it.form.block().is_some() {
            let docs = "A borrow of Python's own numbers, with no copy: a `bytes`, or a `memoryview` of one or of what `read` gave. Of memory that may change, copy it first.";
            let takes = "_builtins.bytes | _builtins.memoryview";
            view(&format!("view::<O{i}, {item}>"), takes, docs);
            let docs = "A `memoryview` of the numbers where they lie, with no copy. Until it is released, a call that would change, move or free them raises `BorrowError`.";
            let read = format!("read::<O{i}, {item}>");
            let kind = match self.python.api.objects[i].form.block() {
                Some(Type::F32 | Type::F64) => "_builtins.memoryview[_builtins.float]",
                _ => "_builtins.memoryview",
            };
            lent.methods.push(of(&read, "read", kind, docs));
        }
        if !it.form.is_bytes() {
            return vec![lent, own];
        }
        let docs = "Python's own bytes: a copy, with an allocation.";
        let copy = of(
            &format!("copy_bytes::<O{i}>"),
            "copy",
            "_builtins.bytes",
            docs,
        );
        lent.methods.push(copy);
        let docs = "`&mut` of all bytes, for a function that changes them. Any other use of `self` ends it.";
        own.methods.push(of(
            &format!("as_mut::<O{i}>"),
            "as_mut",
            &format!("{name}Mut"),
            docs,
        ));
        let docs = "`&mut [u8]`: a borrow of bytes that nothing else uses meanwhile.".to_string();
        let mut changing = class(format!("{name}Mut"), docs, None);
        let docs = "A `memoryview` that writes to the bytes where they lie. Until it is released, any other use of them raises `BorrowError`.";
        let write = of(
            &format!("write::<O{i}>"),
            "write",
            "_builtins.memoryview",
            docs,
        );
        changing.methods.push(write);
        changing
            .slots
            .push(("Py_sq_length", format!("rt::len_mut::<O{i}>")));
        vec![lent, own, changing]
    }

    /// Writes a class to the tables and the stub, and gives its `rt::Spec`.
    fn class(&self, tables: &mut String, stub: &mut String, it: &Class) -> String {
        let name = &it.name;
        let base = it
            .base
            .as_ref()
            .map_or(String::new(), |it| format!("({it})"));
        let word = match it.is_base {
            true => "_disjoint_base",
            false => "_typing.final",
        };
        let _ = write!(
            stub,
            "\n@{word}\nclass {name}{base}:\n{}",
            docstring(&it.docs, "\t")
        );
        for of in &it.methods {
            method(stub, of, true);
        }
        let has = |slot: &str| it.slots.iter().any(|it| it.0 == slot);
        if has("Py_sq_length") {
            stub.push_str("\tdef __len__(self) -> _builtins.int: ...\n");
        }
        let mut slots = it.slots.clone();
        if it.base.is_none() {
            stub.push_str("\tdef __eq__(self, other: object, /) -> _builtins.bool: ...\n");
            stub.push_str(match has("Py_tp_hash") {
                true => "\tdef __hash__(self) -> _builtins.int: ...\n",
                false => "\t__hash__: _typing.ClassVar[None]  # type: ignore[assignment]\n",
            });
            // CPython would say that two never are equal, unless they are one instance, and it hashes no class with only a `==`.
            if !has("Py_tp_richcompare") {
                slots.push(("Py_tp_richcompare", "incomparable".into()));
            }
        }
        let table = format!("OF_{name}");
        tables.push_str(&self::table(&table, &it.methods, &format!("{name}.")));
        let slots: String = (slots.iter())
            .map(|(slot, function)| format!("rt::slot(rt::ffi::{slot}, {function} as *mut _), "))
            .collect();
        format!(
            "rt::Spec {{ name: {}, docs: {}, methods: {table}.get(), slots: &[{slots}] }}",
            c(&format!("{}.{name}", self.library)),
            c(&it.docs)
        )
    }

    // ---- Functions

    /// What Python calls a function by, for messages.
    fn called(&self, owner: Option<&Type>, function: &Function) -> String {
        let name = self.python.name(function, owner);
        match owner {
            Some(it) => format!("{}.{name}", self.python.class(it)),
            None => name,
        }
    }

    fn method(&self, n: usize, owner: Option<&Type>, function: &Function) -> Method {
        let params = function.params.iter().enumerate().map(|(at, it)| {
            let ty = match function.keeps() == Some(Arg::Param(at)) {
                true => self.python.class(it.ty.base()),
                false => self.python.annotation(&it.ty),
            };
            (parameter(&it.name), ty)
        });
        let notes = self.python.api.notes(function, &|it| parameter(it));
        let mut docs = vec![function.docs.trim().to_string(), notes.join("\n")];
        docs.extend(function.err.as_ref().map(|it| {
            let error = self.python.annotation(it).replace("_builtins.", "");
            format!(
                "Raises `{}` for an `Err`, whose `{error}` is its `error`.",
                self.python.exception(it)
            )
        }));
        docs.retain(|it| !it.is_empty());
        let form = if function.params.is_empty() {
            "Alone"
        } else {
            "Fast"
        };
        Method {
            name: self.python.name(function, owner),
            params: params.collect(),
            returns: self.python.annotation(&function.ok),
            docs: docs.join("\n\n"),
            has_self: function.receiver.is_some(),
            how: format!("rt::Method::{form}(f{n})"),
        }
    }

    /// The item of a slice.
    fn item(&self, i: usize) -> String {
        match &self.python.api.objects[i].form {
            Form::List(it) => self.rust.ty(it),
            _ => "u8".into(),
        }
    }

    /// What the call gets for the argument `o`, as a `rt::Made`: what [`crate::call`] says that a language passes.
    fn lift(&self, ty: &Type, o: &str, at: &str, keeps: bool) -> String {
        let own = |i: usize| format!("rt::owned::<O{i}>({o}, {at})");
        match ty {
            Type::Option(it) if !ty.is_plain() => {
                let none = match it.is_object() {
                    true => "::std::ptr::null()",
                    false => "rt::Ref::NONE",
                };
                let some = self.lift(it, "o", at, keeps);
                format!("rt::option({o}, |o| {some}).map(|it| it.unwrap_or({none}))")
            }
            Type::Object(i) => own(*i),
            Type::Ref(m, it) => match (&**it, m) {
                (Type::Object(i) | Type::Slice(i), _) if keeps => own(*i),
                (Type::Slice(i), Mutability::Mut) if self.python.is_bytes(it) => {
                    format!("rt::changing::<O{i}>({o}, {at})")
                }
                (Type::Object(i) | Type::Slice(i), Mutability::Mut) => own(*i),
                (Type::Object(i), _) => format!("rt::borrowed::<O{i}>({o}, {at})"),
                (Type::Slice(i), _) => {
                    format!("rt::sliced::<O{i}, {}>({o}, AT, {at})", self.item(*i))
                }
                (it, _) => self.lift(it, o, at, false),
            },
            ty => format!("<K as rt::Plain<{}>>::take({o}, {at})", self.rust.ty(ty)),
        }
    }

    /// What of slot `n` leaves the call: a value, a handle or a borrow.
    fn lower(&self, function: &Function, call: &Call, n: usize, ty: &Type, value: &str) -> String {
        match ty.some() {
            // Python's own text, made of this.
            _ if function.access == Access::Debug => value.into(),
            it if it.is_ref() => self.rust.borrow(call, n, ty, value),
            Type::Object(i) => format!(
                "rt::Fresh::<O{i}>::new({})",
                self.rust.own(function, ty, value)
            ),
            Type::Ref(..) => format!("::std::clone::Clone::clone({value})"),
            _ => value.into(),
        }
    }

    /// The object for that, as a `rt::Made`.
    fn give(&self, ty: &Type, lender: Option<Arg>, value: &str) -> String {
        match (ty.some(), ty.base()) {
            (it, _) if it.is_ref() => {
                let (Type::Ref(m, of), lender) = (
                    it,
                    match lender {
                        Some(Arg::Receiver) => "this".to_string(),
                        Some(Arg::Param(n)) => format!("o{n}"),
                        _ => "::std::ptr::null_mut()".into(),
                    },
                ) else {
                    return String::new();
                };
                let (Type::Object(i) | Type::Slice(i)) = **of else {
                    return String::new();
                };
                format!(
                    "rt::lent::<O{i}>({value}, {}, {})",
                    *m == Mutability::Mut,
                    lender
                )
            }
            (Type::Object(_), _) => format!("{value}.give()"),
            (_, Type::Enum(i)) if self.python.api.enums[*i].is_kind => {
                format!("rt::member(&M{i}, {value} as usize)")
            }
            (_, it) => format!("<K as rt::Plain<{}>>::give({value})", self.rust.ty(it)),
        }
    }

    fn function(
        &self,
        code: &mut Code,
        n: usize,
        owner: Option<&Type>,
        function: &Function,
        error: Option<Option<usize>>,
    ) {
        let name = self.called(owner, function);
        let at = |arg: &str| format!("\"{name}() argument '{arg}'\"");
        let params = &function.params;
        let mut lines = Vec::new();
        if !params.is_empty() && function.access != Access::Eq {
            let objects: Vec<String> = (0..params.len()).map(|n| format!("o{n}")).collect();
            let names: Vec<String> = (params.iter())
                .map(|it| format!("{:?}", parameter(&it.name)))
                .collect();
            lines.push(format!(
                "let [{}] = rt::arguments(AT, &[{}], given, count, keywords)?;",
                objects.join(", "),
                names.join(", ")
            ));
        }
        let keeps = |arg: Arg| function.keeps() == Some(arg);
        if let (Some(owner), Some(receiver)) = (owner, function.receiver) {
            let ty = receiver.of(self.python.api, owner);
            let lift = self.lift(&ty, "this", &at("self"), keeps(Arg::Receiver));
            lines.push(format!("let l = {lift}?;"));
        }
        for (n, it) in params.iter().enumerate() {
            let (o, at) = (format!("o{n}"), at(&parameter(&it.name)));
            let lift = match function.access {
                Access::Item => format!("rt::index({o}, l.len, {at})"),
                _ => self.lift(&it.ty, &o, &at, keeps(Arg::Param(n))),
            };
            lines.push(format!("let l{n} = {lift}?;"));
        }
        let call = self.rust.call(function, owner, &name, &|arg| match arg {
            Arg::Param(n) => format!("l{n}"),
            _ => "l".into(),
        });
        let slots: Vec<(&Type, Option<Arg>)> = function.slots().collect();
        let oks = &slots[..function.oks().len()];
        let is_whole = matches!(oks, [_])
            && !function.is_group()
            && !matches!(&function.ok, Type::Tuple(_) if !function.ok.is_plain());
        // The value itself, or each part of a tuple.
        let all = |part: &dyn Fn(usize) -> String| match is_whole {
            true => part(0),
            false => {
                let all: String = (0..oks.len()).map(|n| part(n) + ", ").collect();
                format!("({all})")
            }
        };
        let pattern = all(&|n| format!("r{n}"));
        let lowered = all(&|n| self.lower(function, &call, n, oks[n].0, &format!("r{n}")));
        let lowered = match (&function.err, function.is_group()) {
            (Some(err), _) => format!(
                "match given {{ Ok({pattern}) => Ok({lowered}), Err(it) => Err({}) }}",
                self.lower(function, &call, oks.len(), err, "it")
            ),
            (None, true) => format!("given.map(|{pattern}| {lowered})"),
            (None, false) => format!("{{ let {pattern} = given; {lowered} }}"),
        };
        let run = match is_leaf(function) {
            true => "(|| ",
            false => "rt::detached(|| ",
        };
        let end = if is_leaf(function) { ")()" } else { ")" };
        lines.push(format!(
            "let out = {run}-> ::std::result::Result<_, rt::Status> {{\n\t\t{}\n\t\tOk({lowered})\n\t}}{end};\n\tlet out = rt::checked(AT, out)?;",
            call.before()
        ));
        let given = match is_whole {
            true => self.give(oks[0].0, oks[0].1, "it"),
            false => {
                let parts: Vec<String> = (oks.iter().enumerate())
                    .map(|(n, (ty, lender))| {
                        format!("Ok({}?)", self.give(ty, *lender, &format!("r{n}")))
                    })
                    .collect();
                format!("{{ let {pattern} = it; rt::pack([{}]) }}", parts.join(", "))
            }
        };
        lines.push(match (error, function.is_group()) {
            (Some(error), _) => {
                let class = match error {
                    Some(n) => format!("&E[{n}]"),
                    None => "rt::rust_error()".into(),
                };
                let (err, lender) = slots[oks.len()];
                format!(
                    "match out {{\n\t\tOk(it) => {given},\n\t\tErr(it) => Err(rt::fail({class}, {})),\n\t}}",
                    self.give(err, lender, "it")
                )
            }
            (None, true) => format!("match out {{ Some(it) => {given}, None => rt::none() }}"),
            (None, false) => format!("let it = out;\n\t{given}"),
        });
        let (params, returns, before, after) = match (&function.access, owner) {
            (Access::Eq, Some(_)) => {
                lines.pop();
                lines.push("Ok(out)".into());
                (
                    "this: rt::Obj, other: rt::Obj, operation: ::std::ffi::c_int",
                    "rt::Obj",
                    "rt::compared(this, other, operation, Some(|this, o0| unsafe {",
                    "}))",
                )
            }
            (Access::Hash, Some(_)) => {
                lines.pop();
                lines.push("Ok(out)".into());
                (
                    "this: rt::Obj",
                    "rt::ffi::Py_hash_t",
                    "rt::hashed((|| {",
                    "})())",
                )
            }
            (Access::Debug, Some(_)) => {
                lines.pop();
                lines.push("rt::str(&out)".into());
                ("this: rt::Obj", "rt::Obj", "rt::called(|| {", "})")
            }
            _ if params.is_empty() => (
                "this: rt::Obj, _: rt::Obj",
                "rt::Obj",
                "rt::called(|| {",
                "})",
            ),
            _ => (
                "this: rt::Obj, given: *const rt::Obj, count: rt::ffi::Py_ssize_t, keywords: rt::Obj",
                "rt::Obj",
                "rt::called(|| {",
                "})",
            ),
        };
        let _ = writeln!(
            code.items,
            "unsafe extern \"C\" fn f{n}({params}) -> {returns} {{\n\tconst AT: &str = {name:?};\n\t{before}\n\t{}\n\t{after}\n}}\n",
            lines.join("\n\t")
        );
    }

    fn extension(&self, code: &Code, functions: &str, errors: usize) -> String {
        let name = self.library;
        let Code {
            items,
            tables,
            makes,
        } = code;
        let docs = c(&format!(
            "The extension of {name}, whose functions its package has."
        ));
        format!(
            r#"//! Written by `snek ffi`: the CPython extension of {name}. Do not edit. Only tests check it.
#![allow(clippy::all, dead_code, mismatched_lifetime_syntaxes, non_camel_case_types, non_snake_case, non_upper_case_globals, unreachable_patterns, unsafe_op_in_unsafe_fn, unused_braces, unused_mut, unused_parens, unused_unsafe, unused_variables)]
#![expect(clippy::undocumented_unsafe_blocks, reason = "CPython calls these attached, with live arguments")]

use snek_python as rt;

/// What says how the types of the crate cross.
struct K;

static E: [rt::Class; {errors}] = [const {{ rt::Class::new() }}; {errors}];

unsafe extern "C" fn incomparable(this: rt::Obj, other: rt::Obj, operation: ::std::ffi::c_int) -> rt::Obj {{
	rt::compared(this, other, operation, None)
}}

{items}{tables}{functions}
unsafe extern "C" fn execute(module: rt::Obj) -> ::std::ffi::c_int {{
	rt::executed(module, [c"{name}.BorrowError", c"{name}.RustError"], || {{
{makes}		Ok(())
	}})
}}

#[cfg(not(feature = "abi3t"))]
static MODULE: rt::Definition = rt::Definition::new(c"{name}._native", {docs}, FUNCTIONS.get(), execute);
#[cfg(feature = "abi3t")]
static MODULE: rt::Export = rt::Export::new(c"{name}._native", {docs}, FUNCTIONS.get(), execute);

#[cfg(not(feature = "abi3t"))]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn PyInit__native() -> rt::Obj {{
	rt::init(&MODULE)
}}

#[cfg(feature = "abi3t")]
#[unsafe(no_mangle)]
pub extern "C" fn PyModExport__native() -> *mut rt::ffi::PySlot {{
	MODULE.get()
}}
"#
        )
    }
}

/// Whether a call neither runs foreign code nor waits, so that it can keep the GIL.
fn is_leaf(function: &Function) -> bool {
    function.no_foreign_callback && function.no_block
}

const STUB: &str = r#"
import builtins as _builtins
import enum as _enum
import typing as _typing
from typing_extensions import disjoint_base as _disjoint_base

class BorrowError(RuntimeError):
	"""Rust's borrow checker would refuse this call, which did nothing."""

class RustError(Exception):
	"""A call returned an `Err`, whose value is `error`. A type of error with a name has a class below this."""
	error: _typing.Any
"#;

/// A method in a stub.
fn method(stub: &mut String, it: &Method, is_inside: bool) {
    let indent = if is_inside { "\t" } else { "" };
    if is_inside && !it.has_self {
        let _ = writeln!(stub, "{indent}@staticmethod");
    }
    let mut params: Vec<String> = Vec::new();
    params.extend(it.has_self.then(|| "self".to_string()));
    params.extend(it.params.iter().map(|(name, ty)| format!("{name}: {ty}")));
    if it.how.contains("::One(") {
        params.push("/".into());
    }
    let docs = docstring(&it.docs, &format!("{indent}\t"));
    let _ = write!(
        stub,
        "{indent}def {}({}) -> {}:\n{docs}",
        it.name,
        params.join(", "),
        it.returns
    );
}

/// The table of the methods of a class, or of the module.
fn table(name: &str, all: &[Method], owner: &str) -> String {
    let mut out = format!(
        "static {name}: rt::Table<rt::ffi::PyMethodDef, {}> = rt::Table::new([\n",
        all.len() + 1
    );
    for it in all {
        let mut params: Vec<String> = Vec::new();
        params.extend(it.has_self.then(|| "$self, /".to_string()));
        params.extend(it.params.iter().map(|it| it.0.clone()));
        if it.how.contains("::One(") {
            params.push("/".into());
        }
        // CPython reads the signature from the documentation's first line.
        let docs = format!("{}({})\n--\n\n{}", it.name, params.join(", "), it.docs);
        let _ = writeln!(
            out,
            "\t{}.entry({}, {}, {}),",
            it.how,
            c(&it.name),
            c(&docs),
            !it.has_self && !owner.is_empty()
        );
    }
    out + "\trt::ffi::PyMethodDef::zeroed(),\n]);\n\n"
}

/// A docstring as a line of its own, or nothing.
fn docstring(docs: &str, indent: &str) -> String {
    let docs = docs.trim().replace('\\', "\\\\").replace('"', "\\\"");
    if docs.is_empty() {
        return String::new();
    }
    let docs: Vec<String> = (docs.lines().enumerate())
        .map(|(n, line)| match n == 0 || line.is_empty() {
            true => line.to_string(),
            false => format!("{indent}{line}"),
        })
        .collect();
    format!("{indent}\"\"\"{}\"\"\"\n", docs.join("\n"))
}

/// A C string literal of Rust's.
fn c(text: &str) -> String {
    format!("c{:?}", text.replace('\0', ""))
}

/// A name that Python can have: `_` follows a keyword.
pub fn escape(name: &str) -> String {
    const WORDS: &str = " False None True and as assert async await break class continue def del elif else except finally for from \
        global if import in is lambda nonlocal not or pass raise return try while with yield ";
    match WORDS.contains(&format!(" {} ", name.trim_end_matches('_'))) {
        true => format!("{name}_"),
        false => name.into(),
    }
}

/// A parameter's name, next to `self`.
pub fn parameter(name: &str) -> String {
    match name.trim_end_matches('_') {
        "self" => format!("{name}_"),
        _ => escape(name),
    }
}

/// A member of an enumeration.
pub fn member(it: &Variant) -> String {
    snake(&it.name).to_uppercase()
}
