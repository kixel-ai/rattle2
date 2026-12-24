//! The CPython extension of a crate: a Rust crate that calls it directly through `snek-python`, and the Python package around it.
//!
//! - An object is a class of the extension's own, whose instances have a handle, or the value itself if that is `Copy`.
//! - A record or an enum is a class of `__init__.py`, whose instances are tuples of the fields, or members of an `IntEnum`.
//! - `Err(it)` raises an exception of the error's own class, whose `error` is `it`.
//! - Bytes that Rust returns are a `memoryview` of them. One of what a value still has borrows that value until it is released.
//!
//! Nothing here is proven: tests compare it with Rattle's interpreter.

mod stub;
#[cfg(test)]
mod test;

use crate::direct::{Direct, Given, Kind, built, is_leaf, names};
use crate::ir::{Api, Enum, Field, Function, Mutability, Receiver, Type};
use crate::name::snake;
use crate::package::{Files, Library};
use rattle_ir::plant;
use std::collections::BTreeMap;
use std::fmt::Write as _;

type Result<T> = std::result::Result<T, String>;

/// Where the packages are that the extension depends on.
pub struct Paths {
    /// The folder of `snek-python`.
    pub runtime: String,
    /// The folder with a package for each crate of the API.
    pub crates: String,
}

/// The files of the Python package, and of the Cargo package that builds its extension.
pub fn files(library: &Library, paths: &Paths) -> Result<Files> {
    let writer = Writer::new(library)?;
    let name = &library.name;
    Ok(vec![
        ("Cargo.toml".into(), manifest(library, paths)),
        ("build.rs".into(), BUILD.into()),
        ("src/lib.rs".into(), writer.extension()?),
        (format!("{name}/__init__.py"), writer.package()?),
        (format!("{name}/__init__.pyi"), writer.stub()?),
        (
            format!("{name}/_value.py"),
            include_str!("python/value.py").into(),
        ),
        (format!("{name}/py.typed"), String::new()),
    ])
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
    out
}

/// A class of `__init__.py`, or a member of one, that calls make values of.
#[derive(Clone, PartialEq, Eq, Debug)]
enum Registered {
    Record(usize),
    /// An enum's own class, just before its members or the classes of its variants.
    Enum(usize),
    Variant(usize, usize),
    Error(Type),
}

struct Writer<'a> {
    library: &'a Library,
    api: &'a Api,
    direct: Direct<'a>,
    /// Each class of the extension's own.
    natives: Vec<Type>,
    registered: Vec<Registered>,
}

impl<'a> Writer<'a> {
    fn new(library: &'a Library) -> Result<Self> {
        let api = &library.api;
        let direct = Direct { api };
        direct.check().map_err(|why| format!("Python: {why}"))?;
        let objects = (0..api.objects.len()).map(Type::Object);
        let records = (0..api.records.len()).map(Type::Record);
        let natives = (objects.chain(records)).filter(|it| direct.kind(it).is_some());
        let mut registered = Vec::new();
        for (i, it) in api.records.iter().enumerate() {
            if it.opaque.is_none() {
                registered.push(Registered::Record(i));
            }
        }
        for (i, it) in api.enums.iter().enumerate() {
            registered.push(Registered::Enum(i));
            registered.extend((0..it.variants.len()).map(|n| Registered::Variant(i, n)));
        }
        let mut errors = Vec::new();
        for (_, function) in api.all() {
            errors.extend(function.err.clone().filter(|it| !errors.contains(it)));
        }
        registered.extend(errors.into_iter().map(Registered::Error));
        let writer = Self {
            library,
            api,
            direct,
            natives: natives.collect(),
            registered,
        };
        writer.claim()?;
        Ok(writer)
    }

    // ---- Names

    fn name_of(&self, ty: &Type) -> &str {
        let path = self.api.path(ty).and_then(|it| it.last());
        path.map_or("", String::as_str)
    }

    fn exception(&self, error: &Type) -> String {
        format!("{}Exception", self.name_of(error))
    }

    /// What Python calls a function by, for messages.
    fn called(&self, owner: Option<&Type>, function: &Function) -> String {
        match owner {
            Some(it) => format!("{}.{}", self.name_of(it), escape(function.name())),
            None => escape(function.name()),
        }
    }

    /// Refuses two items of one name in Python.
    fn claim(&self) -> Result<()> {
        let mut taken: BTreeMap<String, String> = BTreeMap::new();
        let mut claim = |name: String, what: String| match taken.insert(name.clone(), what.clone())
        {
            Some(other) => Err(format!("Python: {what} and {other} are both {name}")),
            None => Ok(()),
        };
        claim(
            "BorrowError".into(),
            "the exception of a broken borrow".into(),
        )?;
        claim("RustError".into(), "the class of all errors".into())?;
        for ty in self.types() {
            let name = self.name_of(&ty);
            let what = self
                .api
                .path(&ty)
                .map(|it| it.join("::"))
                .unwrap_or_default();
            claim(name.into(), what.clone())?;
            let mut members: Vec<(String, String)> = Vec::new();
            let (fields, methods): (Vec<String>, &[Function]) = match &ty {
                Type::Record(i) => {
                    let it = &self.api.records[*i];
                    (
                        it.fields.iter().map(|it| field(&it.name)).collect(),
                        &it.methods,
                    )
                }
                Type::Enum(i) => {
                    let it = &self.api.enums[*i];
                    let names = it.variants.iter().map(|v| variant(it, &v.name));
                    (names.collect(), &it.methods)
                }
                Type::Object(i) => (Vec::new(), &self.api.objects[*i].methods),
                _ => continue,
            };
            members.extend(
                fields
                    .into_iter()
                    .map(|it| (it, "a field or variant".into())),
            );
            members.extend(
                methods
                    .iter()
                    .map(|it| (escape(it.name()), "a method".into())),
            );
            // An instance of a variant's class has its fields next to what the enum's class has.
            if let Type::Enum(i) = &ty {
                for of in &self.api.enums[*i].variants {
                    let mut fields = of.fields.iter().map(|it| field(&it.name));
                    if let Some(it) = fields.find(|it| members.iter().any(|(name, _)| name == it)) {
                        let of = &of.name;
                        return Err(format!(
                            "Python: {what} and its variant {of} both have a {it}"
                        ));
                    }
                }
            }
            for (name, kind) in members {
                claim(
                    format!("{}.{name}", self.name_of(&ty)),
                    format!("{kind} of {what}"),
                )?;
            }
        }
        for it in &self.registered {
            if let Registered::Error(ty) = it {
                claim(
                    self.exception(ty),
                    format!("the exception of {}", self.name_of(ty)),
                )?;
            }
        }
        for it in &self.api.functions {
            claim(escape(it.name()), it.path.join("::"))?;
        }
        Ok(())
    }

    fn types(&self) -> impl Iterator<Item = Type> + use<> {
        (0..self.api.records.len())
            .map(Type::Record)
            .chain((0..self.api.enums.len()).map(Type::Enum))
            .chain((0..self.api.objects.len()).map(Type::Object))
    }

    fn native(&self, ty: &Type) -> Option<usize> {
        self.natives.iter().position(|it| it == ty)
    }

    /// The static of a class that `__init__.py` has.
    fn class(&self, it: &Registered) -> String {
        let at = self.registered.iter().position(|other| other == it);
        format!("&CLASSES[{}]", at.unwrap_or(usize::MAX))
    }

    /// What the extension and the package have to agree on: the API, and the version of this file.
    fn contract(&self) -> Result<u64> {
        let api = serde_json::to_string(&self.api.without_docs()).map_err(|it| it.to_string())?;
        // FNV-1a, which any run of this gives the same.
        let hash = api.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |hash, it| {
            (hash ^ u64::from(it)).wrapping_mul(0x0100_0000_01b3)
        });
        Ok(hash >> 1)
    }

    // ---- The extension

    fn extension(&self) -> Result<String> {
        let name = &self.library.name;
        let mut out = format!(
            "//! Written by `snek ffi`: the CPython extension of {name}. Do not edit. Only tests check it.\n\
             #![allow(clippy::all, dead_code, non_snake_case, non_upper_case_globals, unsafe_op_in_unsafe_fn, unused_braces, unused_mut, unused_parens, \
             unused_unsafe, unused_variables)]\n\
             #![expect(clippy::undocumented_unsafe_blocks, reason = \"CPython calls these attached, with live arguments\")]\n\n\
             use snek_python as rt;\n\n\
             static NATIVE: [rt::Class; {}] = [const {{ rt::Class::new() }}; _];\n\
             static CLASSES: [rt::Class; {}] = [const {{ rt::Class::new() }}; _];\n\n",
            self.natives.len(),
            self.registered.len()
        );
        for i in 0..self.api.records.len() {
            if self.native(&Type::Record(i)).is_none() {
                self.record(&mut out, i);
            }
        }
        for i in 0..self.api.enums.len() {
            self.enumeration(&mut out, i);
        }
        let mut tables: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for (n, (owner, function)) in self.api.all().enumerate() {
            self.function(&mut out, n, owner.as_ref(), function);
            let table = match &owner {
                Some(it) => format!("OF_{}", self.name_of(it)),
                None => "FUNCTIONS".into(),
            };
            let entry = self.entry(n, owner.as_ref(), function);
            tables.entry(table).or_default().push(entry);
        }
        tables
            .entry("FUNCTIONS".into())
            .or_default()
            .push("rt::Method::Fast(register).entry(c\"_register\", c\"\", false)".into());
        let mut makes = String::new();
        for (n, ty) in self.natives.iter().enumerate() {
            let (name, rust) = (self.name_of(ty), self.direct.rust(ty));
            let entries = tables.entry(format!("OF_{name}")).or_default();
            let make = match self.direct.kind(ty) {
                Some(Kind::Plain) => "plains",
                _ => {
                    let of =
                        "Drops the value as its `with` ends. A later use raises `BorrowError`.";
                    entries
                        .push("rt::Method::Alone(this).entry(c\"__enter__\", c\"\", false)".into());
                    entries.push(format!(
                        "rt::Method::Fast(exit::<{rust}>).entry(c\"__exit__\", {}, false)",
                        c(of)
                    ));
                    "handles"
                }
            };
            let _ = writeln!(
                makes,
                "\t\trt::{make}::<{rust}>(&NATIVE[{n}], {}, {}, OF_{name}.get())?;\n\t\trt::define(module, {}, &NATIVE[{n}])?;",
                c(&format!("{}.{name}", self.library.name)),
                c(self.docs(ty)),
                c(name)
            );
        }
        let mut gives = String::new();
        for (table, entries) in &tables {
            let owner = table.strip_prefix("OF_").unwrap_or_default();
            let is_ours = |it: &&Registered| match it {
                Registered::Record(i) => self.name_of(&Type::Record(*i)) == owner,
                Registered::Enum(i) => self.name_of(&Type::Enum(*i)) == owner,
                _ => false,
            };
            if let Some(it) = self.registered.iter().find(is_ours) {
                let _ = writeln!(gives, "\trt::methods({}, {table}.get())?;", self.class(it));
            }
            let _ = writeln!(
                out,
                "static {table}: rt::Table<rt::ffi::PyMethodDef, {}> = rt::Table::new([\n{}\trt::ffi::PyMethodDef::zeroed(),\n]);\n",
                entries.len() + 1,
                entries
                    .iter()
                    .map(|it| format!("\t{it},\n"))
                    .collect::<String>()
            );
        }
        let docs = c(&format!(
            "The extension of {name}, which its __init__.py is for."
        ));
        let _ = write!(
            out,
            r#"unsafe extern "C" fn this(this: rt::Obj, _: rt::Obj) -> rt::Obj {{
	rt::called(|| Ok(rt::Owned::to(this)))
}}

unsafe extern "C" fn exit<T: Send + 'static>(
	this: rt::Obj, _: *const rt::Obj, _: rt::ffi::Py_ssize_t, _: rt::Obj,
) -> rt::Obj {{
	rt::close::<T>(this, this)
}}

unsafe extern "C" fn register(
	_: rt::Obj, given: *const rt::Obj, count: rt::ffi::Py_ssize_t, _: rt::Obj,
) -> rt::Obj {{
	rt::called(|| {{
	rt::contract({contract}, &CLASSES, given, count)?;
{gives}	rt::none()
	}})
}}

unsafe extern "C" fn execute(module: rt::Obj) -> std::ffi::c_int {{
	rt::executed(module, c"{name}.BorrowError", || {{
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
"#,
            contract = self.contract()?,
        );
        Ok(out)
    }

    /// The functions that take a record apart and make one.
    fn record(&self, out: &mut String, i: usize) {
        let (it, ty) = (&self.api.records[i], Type::Record(i));
        let (name, path) = (self.name_of(&ty), self.direct.rust(&ty));
        let class = self.class(&Registered::Record(i));
        let take = self.take_fields(&path, &it.fields, it.tuple);
        let _ = writeln!(
            out,
            "unsafe fn take_{name}(o: rt::Obj, at: &str) -> rt::Made<{path}> {{\n\t\
             if rt::of(o) != ({class}).get() {{\n\t\treturn Err(rt::unexpected(at, {name:?}, o));\n\t}}\n\t{take}\n}}\n\n\
             unsafe fn give_{name}(v: {path}) -> rt::Made<rt::Owned> {{\n\tlet {} = v;\n\t{}\n}}\n",
            built(&path, &it.fields, it.tuple, &names("f", it.fields.len())),
            self.give_fields(&class, &it.fields),
        );
    }

    /// The same for an enum.
    fn enumeration(&self, out: &mut String, i: usize) {
        let (it, ty) = (&self.api.enums[i], Type::Enum(i));
        let (name, path) = (self.name_of(&ty), self.direct.rust(&ty));
        let (mut takes, mut gives) = (String::new(), String::new());
        for (n, v) in it.variants.iter().enumerate() {
            let class = self.class(&Registered::Variant(i, n));
            let at = format!("{path}::{}", v.name);
            let pattern = built(&at, &v.fields, v.tuple, &names("f", v.fields.len()));
            if it.plain() {
                let number = plant!(v.discriminant, "python-variant" => v.discriminant ^ 1);
                let _ = writeln!(takes, "\t\t{number} => Ok({pattern}),");
                let _ = writeln!(
                    gives,
                    "\t\t{pattern} => Ok(rt::Owned::to(({class}).object())),"
                );
            } else {
                let _ = writeln!(
                    takes,
                    "\tif class == ({class}).get() {{\n\t\treturn {};\n\t}}",
                    self.take_fields(&at, &v.fields, v.tuple)
                );
                let _ = writeln!(
                    gives,
                    "\t\t{pattern} => {},",
                    self.give_fields(&class, &v.fields)
                );
            }
        }
        let wrong = format!("Err(rt::unexpected(at, {name:?}, o))");
        let take = if it.plain() {
            format!(
                "if rt::of(o) != ({}).get() {{\n\t\treturn {wrong};\n\t}}\n\tmatch rt::integer::<i64>(o, at)? {{\n{takes}\t\t_ => {wrong},\n\t}}",
                self.class(&Registered::Enum(i))
            )
        } else {
            format!("let class = rt::of(o);\n{takes}\t{wrong}")
        };
        let _ = writeln!(
            out,
            "unsafe fn take_{name}(o: rt::Obj, at: &str) -> rt::Made<{path}> {{\n\t{take}\n}}\n\n\
             unsafe fn give_{name}(v: {path}) -> rt::Made<rt::Owned> {{\n\tmatch v {{\n{gives}\t}}\n}}\n"
        );
    }

    fn take_fields(&self, path: &str, fields: &[Field], tuple: bool) -> String {
        let locals = names("o", fields.len());
        let values: Vec<String> = (fields.iter().zip(&locals))
            .map(|(it, o)| self.take(&it.ty, o, "at") + "?")
            .collect();
        format!(
            "{{ let [{}] = rt::fields(o, at)?; Ok({}) }}",
            locals.join(", "),
            built(path, fields, tuple, &values)
        )
    }

    fn give_fields(&self, class: &str, fields: &[Field]) -> String {
        let values = fields.iter().enumerate();
        let values: Vec<String> = values
            .map(|(n, it)| self.give(&it.ty, &format!("f{n}")) + "?")
            .collect();
        format!("rt::record({class}, [{}])", values.join(", "))
    }

    /// The Rust value of the object `o`, as a `rt::Made`. `at` says for a message where it is.
    fn take(&self, ty: &Type, o: &str, at: &str) -> String {
        match ty {
            Type::Unit => format!("rt::nothing({o}, {at})"),
            Type::Bool => format!("rt::boolean({o}, {at})"),
            Type::Int(int) => format!("rt::integer::<{}>({o}, {at})", int.rust()),
            Type::String => format!("rt::text({o}, {at}).map(String::from)"),
            Type::Vec => format!("rt::bytes({o}, {at})"),
            Type::Ref(_, inner) if **inner == Type::Str => format!("rt::text({o}, {at})"),
            Type::Ref(_, inner) if **inner == Type::Slice => format!("rt::Bytes::read({o}, {at})"),
            Type::List(_, item) => {
                format!("rt::list({o}, {at}, |o| {})", self.take(item, "o", at))
            }
            Type::Option(inner) => format!("rt::option({o}, |o| {})", self.take(inner, "o", at)),
            Type::Tuple(elements) => {
                let locals = names("t", elements.len());
                let values = elements.iter().zip(&locals);
                let values: String = values.map(|(it, o)| self.take(it, o, at) + "?, ").collect();
                format!(
                    "rt::tuple({o}, {at}).and_then(|[{}]| Ok(({values})))",
                    locals.join(", ")
                )
            }
            ty => match self.native(ty) {
                Some(n) => format!(
                    "rt::plain::<{}>({o}, &NATIVE[{n}], {:?}, {at})",
                    self.direct.rust(ty),
                    self.name_of(ty)
                ),
                None => format!("take_{}({o}, {at})", self.name_of(ty)),
            },
        }
    }

    /// The object for the Rust value `v`, as a `rt::Made`.
    fn give(&self, ty: &Type, v: &str) -> String {
        match ty {
            Type::Unit => format!("{{ let () = {v}; rt::none() }}"),
            Type::Bool => format!("rt::bool({v})"),
            Type::Int(int) if int.rust().starts_with('u') => format!("rt::unsigned({v} as u64)"),
            Type::Int(_) => format!("rt::signed({v} as i64)"),
            Type::String => format!("rt::str(&{v})"),
            Type::Vec => format!("rt::view({v})"),
            Type::List(_, item) => format!("rt::items({v}, |v| {})", self.give(item, "v")),
            Type::Option(inner) => format!("rt::optional({v}, |v| {})", self.give(inner, "v")),
            Type::Tuple(elements) => {
                let locals = names("t", elements.len());
                let values = elements.iter().zip(&locals);
                let values: String = values.map(|(it, v)| self.give(it, v) + "?, ").collect();
                let pattern: String = locals.iter().map(|it| format!("{it}, ")).collect();
                format!("{{ let ({pattern}) = {v}; rt::pack([{values}]) }}")
            }
            ty => match (self.native(ty), self.direct.kind(ty)) {
                (Some(n), Some(Kind::Plain)) => format!("rt::value(&NATIVE[{n}], {v})"),
                (Some(n), _) => format!("rt::own(&NATIVE[{n}], {v})"),
                (None, _) => format!("give_{}({v})", self.name_of(ty)),
            },
        }
    }

    /// What lifts the argument `o`, and what the call then passes.
    fn argument(&self, ty: &Type, o: &str, at: &str) -> (String, Given) {
        let base = ty.base();
        if let (Type::Object(i), Some(Kind::Handle)) = (base, self.direct.kind(base)) {
            let receiver = match ty {
                Type::Ref(Mutability::Mut, _) => Receiver::Mut,
                Type::Ref(..) => Receiver::Ref,
                _ => Receiver::Owned,
            };
            let lift = format!(
                "let {o} = rt::handle({o}, &NATIVE[{}], {:?}, {at})?;",
                self.native(base).unwrap_or(usize::MAX),
                self.name_of(base)
            );
            return (lift, Given::Handle(*i, o.into(), receiver));
        }
        let (ty, pass) = match ty {
            Type::Ref(_, inner) if **inner == Type::Str => (ty.clone(), o.to_string()),
            Type::Ref(_, inner) if **inner == Type::Slice => (ty.clone(), format!("{o}.get()")),
            Type::Ref(_, inner) => ((**inner).clone(), format!("&{o}")),
            Type::Option(inner) if matches!(&**inner, Type::Ref(_, it) if **it == Type::Slice) => {
                (ty.clone(), format!("{o}.as_ref().map(|it| it.get())"))
            }
            ty => (ty.clone(), o.to_string()),
        };
        // A slice is lifted as the list that owns its items.
        (
            format!("let {o} = {}?;", self.take(&ty, o, at)),
            Given::Value(pass),
        )
    }

    fn function(&self, out: &mut String, n: usize, owner: Option<&Type>, function: &Function) {
        let what = self.called(owner, function);
        let at = |name: &str| format!("\"{what}() argument '{name}'\"");
        let count = function.params.len();
        let (mut lines, mut given) = (Vec::new(), Vec::new());
        if count > 0 {
            let names: Vec<String> = (function.params.iter())
                .map(|it| format!("{:?}", parameter(&it.name)))
                .collect();
            lines.push(format!(
                "let [{}] = rt::arguments(W, &[{}], given, count, keywords)?;",
                self::names("a", count).join(", "),
                names.join(", ")
            ));
        }
        if let (Some(owner), Some(receiver)) = (owner, function.receiver) {
            let ty = match receiver {
                Receiver::Owned => owner.clone(),
                Receiver::Ref => Type::Ref(Mutability::Not, Box::new(owner.clone())),
                Receiver::Mut => Type::Ref(Mutability::Mut, Box::new(owner.clone())),
            };
            let (lift, it) = self.argument(&ty, "this", &at("self"));
            lines.push(lift);
            given.push(it);
        }
        for (n, it) in function.params.iter().enumerate() {
            let (lift, it) = self.argument(&it.ty, &format!("a{n}"), &at(&parameter(&it.name)));
            lines.push(lift);
            given.push(it);
        }
        let body = self.direct.body(function, owner, &given, &what);
        let run = match is_leaf(function) {
            true => format!("let out = (|| {{\n\t\t\t{body}\n\t\t}})();"),
            false => format!("let out = rt::detached(|| {{\n\t\t\t{body}\n\t\t}});"),
        };
        lines.push(run);
        lines.push("let out = rt::checked(W, out)?;".into());
        let ok = |v: &str| match self.direct.lending(function) {
            None => self.give(&function.ok, v),
            Some(it) => {
                let lender = match it.lender {
                    crate::ir::Arg::Param(n) => format!("o{n}"),
                    _ => "o".into(),
                };
                match function.ok {
                    Type::Option(_) => format!("rt::optional({v}, |v| rt::lent(v, {lender}))"),
                    _ => format!("rt::lent({v}, {lender})"),
                }
            }
        };
        lines.push(match &function.err {
            None => ok("out"),
            Some(err) => format!(
                "match out {{\n\t\t\tOk(v) => {},\n\t\t\tErr(e) => Err(rt::fail({}, {}?)),\n\t\t}}",
                ok("v"),
                self.class(&Registered::Error(err.clone())),
                self.give(err, "e")
            ),
        });
        // The lender's object outlives the lines that shadow it with its handle.
        let keeps = match self.direct.lending(function).map(|it| it.lender) {
            Some(crate::ir::Arg::Param(n)) => {
                lines.insert(1, format!("let o{n} = a{n};"));
                ""
            }
            Some(_) => "let o = this;\n\t\t",
            None => "",
        };
        let params = match count {
            0 => "this: rt::Obj, _: rt::Obj",
            _ => {
                "this: rt::Obj, given: *const rt::Obj, count: rt::ffi::Py_ssize_t, keywords: rt::Obj"
            }
        };
        let _ = writeln!(
            out,
            "unsafe extern \"C\" fn f{n}({params}) -> rt::Obj {{\n\tconst W: &str = {what:?};\n\trt::called(|| {{\n\t\t{keeps}{}\n\t}})\n}}\n",
            lines.join("\n\t\t")
        );
    }

    /// A function's entry in the table of its class or of the module.
    fn entry(&self, n: usize, owner: Option<&Type>, function: &Function) -> String {
        let name = escape(function.name());
        let form = if function.params.is_empty() {
            "Alone"
        } else {
            "Fast"
        };
        let mut params: Vec<String> = Vec::new();
        params.extend(function.receiver.map(|_| "$self, /".to_string()));
        params.extend(function.params.iter().map(|it| parameter(&it.name)));
        // CPython reads the signature from the documentation's first line.
        let docs = format!(
            "{name}({})\n--\n\n{}",
            params.join(", "),
            self.about(owner, function)
        );
        format!(
            "rt::Method::{form}(f{n}).entry({}, {}, {})",
            c(&name),
            c(&docs),
            owner.is_some() && function.receiver.is_none()
        )
    }

    fn docs(&self, ty: &Type) -> &str {
        match ty {
            Type::Record(i) => &self.api.records[*i].docs,
            Type::Enum(i) => &self.api.enums[*i].docs,
            Type::Object(i) => &self.api.objects[*i].docs,
            _ => "",
        }
    }

    /// What crosses as a copy in a value of this type, such as `text and lists`. Rust owns its bytes, so it only takes a copy of
    /// Python's, but Python gets a view of those.
    fn copies(&self, ty: &Type, is_taken: bool) -> Option<String> {
        let (mut text, mut bytes, mut lists) = (false, false, false);
        let (mut found, mut left) = (Vec::new(), vec![ty.clone()]);
        while let Some(ty) = left.pop() {
            crate::ir::each(&ty, &mut |it| match it {
                Type::String => text = true,
                Type::Vec => bytes = is_taken,
                Type::List(..) => lists = true,
                Type::Record(_) | Type::Enum(_) if !found.contains(it) => {
                    let parts = self.direct.fields().into_iter().filter(|(of, _)| of == it);
                    left.extend(parts.flat_map(|(_, all)| all).map(|it| it.ty.clone()));
                    found.push(it.clone());
                }
                _ => {}
            });
        }
        let all = [(text, "text"), (bytes, "bytes"), (lists, "lists")];
        let all: Vec<&str> = all.iter().filter(|it| it.0).map(|it| it.1).collect();
        let (last, others) = all.split_last()?;
        Some(match others {
            [] => last.to_string(),
            _ => format!("{} and {last}", others.join(", ")),
        })
    }

    /// A function's documentation, with what Python adds to it.
    fn about(&self, owner: Option<&Type>, function: &Function) -> String {
        let receiver = function.receiver.and(owner);
        let this = receiver.map(|it| (it, format!("this `{}`", self.name_of(it))));
        let params = function.params.iter();
        let params = params.map(|it| (&it.ty, format!("`{}`", parameter(&it.name))));
        let mut copied: Vec<String> = (this.into_iter().chain(params))
            .filter_map(|(ty, name)| Some((self.copies(ty, true)?, name)))
            .map(|(what, name)| format!("Rust gets a copy of the {what} in {name}."))
            .collect();
        let returned = self.copies(&function.ok, false);
        copied.extend(returned.map(|it| format!("Returns a copy of Rust's {it}.")));
        let copied = copied.join(" ");
        let lent = match self.direct.lending(function) {
            None => String::new(),
            Some(it) => {
                let lender = match it.lender {
                    crate::ir::Arg::Param(n) => {
                        format!("`{}`", parameter(&function.params[n].name))
                    }
                    _ => format!("this `{}`", owner.map_or("", |it| self.name_of(it))),
                };
                match it.mutability {
                    Mutability::Not => format!(
                        "The memoryview borrows from {lender}. Until it is released, a call that changes {lender} raises `BorrowError`."
                    ),
                    Mutability::Mut => format!(
                        "The memoryview writes to {lender}. Until it is released, any other use of {lender} raises `BorrowError`."
                    ),
                }
            }
        };
        let raises = match &function.err {
            None => String::new(),
            Some(it) => {
                let copied = self.copies(it, false);
                let copied = copied.map(|it| format!(", with a copy of Rust's {it}"));
                let copied = copied.unwrap_or_default();
                format!("Raises `{}`{copied}.", self.exception(it))
            }
        };
        let parts = [function.docs.trim(), &copied, &lent, &raises];
        let parts: Vec<&str> = parts.into_iter().filter(|it| !it.is_empty()).collect();
        parts.join("\n\n")
    }

    // ---- The package

    /// What the extension itself has.
    fn in_native(&self) -> Vec<String> {
        let mut all = vec!["BorrowError".to_string()];
        all.extend(self.natives.iter().map(|it| self.name_of(it).into()));
        all.extend(self.api.functions.iter().map(|it| escape(it.name())));
        all
    }

    /// `__all__`, the names that a package has.
    fn all(&self) -> String {
        let mut all = self.in_native();
        all.push("RustError".into());
        let records = self.api.records.iter().enumerate();
        let records = records.filter(|(_, it)| it.opaque.is_none());
        all.extend(records.map(|(i, _)| self.name_of(&Type::Record(i)).into()));
        all.extend((0..self.api.enums.len()).map(|i| self.name_of(&Type::Enum(i)).into()));
        all.extend(self.registered.iter().filter_map(|it| match it {
            Registered::Error(ty) => Some(self.exception(ty)),
            _ => None,
        }));
        all.sort();
        format!("__all__ = {}\n", listed(all.into_iter()))
    }

    fn package(&self) -> Result<String> {
        let name = &self.library.name;
        let mut out = format!(
            "\"\"\"The Rust crate {name}. Rattle proved its MIR, and the rest is only tested. Written by `snek ffi`. Do not edit.\"\"\"\n\n\
             import enum as _enum\n\nfrom . import _native\n\
             from ._value import RustError, _fields, _Value, _variants\nfrom ._native import (\n"
        );
        for it in self.in_native() {
            let _ = writeln!(out, "\t{it},");
        }
        out.push_str(")\n");
        for (i, it) in self.api.records.iter().enumerate() {
            let name = self.name_of(&Type::Record(i));
            if it.opaque.is_some() {
                continue;
            }
            let _ = write!(
                out,
                "\n\nclass {name}(_Value, _fields({name:?}, {})):\n{}\t__slots__ = ()\n",
                listed(it.fields.iter().map(|it| field(&it.name))),
                docstring(&it.docs, "\t")
            );
        }
        for (i, it) in self.api.enums.iter().enumerate() {
            let name = self.name_of(&Type::Enum(i));
            let docs = docstring(&it.docs, "\t");
            if it.plain() {
                let _ = write!(out, "\n\nclass {name}(_enum.IntEnum):\n{docs}\n");
                for v in &it.variants {
                    let _ = writeln!(out, "\t{} = {}", variant(it, &v.name), v.discriminant);
                }
                continue;
            }
            let _ = write!(
                out,
                "\n\nclass {name}(_Value):\n{docs}\t__slots__ = ()\n\n\n_variants(\n\t{name},\n"
            );
            for v in &it.variants {
                let fields = listed(v.fields.iter().map(|it| field(&it.name)));
                let _ = writeln!(out, "\t{}={fields},", variant(it, &v.name));
            }
            out.push_str(")\n");
        }
        let mut classes = Vec::new();
        for it in &self.registered {
            classes.push(match it {
                Registered::Record(i) => self.name_of(&Type::Record(*i)).to_string(),
                Registered::Enum(i) => self.name_of(&Type::Enum(*i)).to_string(),
                Registered::Variant(i, n) => {
                    let it = &self.api.enums[*i];
                    let name = self.name_of(&Type::Enum(*i));
                    format!("{name}.{}", variant(it, &it.variants[*n].name))
                }
                Registered::Error(ty) => {
                    let name = self.exception(ty);
                    let _ = write!(
                        out,
                        "\n\nclass {name}(RustError):\n\t\"\"\"A call returned an error, which `error` has: a `{}`.\"\"\"\n",
                        self.name_of(ty)
                    );
                    name
                }
            });
        }
        let _ = write!(out, "\n\n_native._register(\n\t{},\n", self.contract()?);
        for it in classes {
            let _ = writeln!(out, "\t{it},");
        }
        let _ = write!(out, ")\n\n{}", self.all());
        Ok(out)
    }
}

/// A Python tuple of texts.
fn listed(names: impl Iterator<Item = String>) -> String {
    let all: String = names.map(|it| format!("{it:?}, ")).collect();
    format!("({})", all.strip_suffix(' ').unwrap_or(&all))
}

/// A docstring as a line of its own, or nothing.
fn docstring(docs: &str, indent: &str) -> String {
    let docs = docs.trim().replace('\\', "\\\\").replace('"', "\\\"");
    if docs.is_empty() {
        return String::new();
    }
    let docs = docs.replace('\n', &format!("\n{indent}"));
    format!("{indent}\"\"\"{docs}\"\"\"\n")
}

/// A C string literal of Rust's.
fn c(text: &str) -> String {
    format!("c{:?}", text.replace('\0', ""))
}

/// A name that Python can have: `_` follows a keyword.
fn escape(name: &str) -> String {
    const WORDS: &str = " False None True and as assert async await break class continue def del elif else except finally for from \
        global if import in is lambda nonlocal not or pass raise return try while with yield ";
    match WORDS.contains(&format!(" {} ", name.trim_end_matches('_'))) {
        true => format!("{name}_"),
        false => name.into(),
    }
}

/// A field's name, `_0` for the first of a tuple.
fn field(name: &str) -> String {
    match name.starts_with(|it: char| it.is_ascii_digit()) {
        true => format!("_{name}"),
        false => escape(name),
    }
}

/// A parameter's name, next to `self`.
fn parameter(name: &str) -> String {
    match name.trim_end_matches('_') {
        "self" => format!("{name}_"),
        _ => escape(name),
    }
}

/// A variant's name: a member in capitals, or a class of its own.
fn variant(of: &Enum, name: &str) -> String {
    match of.plain() {
        true => snake(name).to_uppercase(),
        false => escape(name),
    }
}
