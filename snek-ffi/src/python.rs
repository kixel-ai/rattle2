//! The CPython extension of a crate, which calls it directly from Rattle, and the types of it for a type checker.
//!
//! - A number, a `bool`, a tuple and `None` are Python's own, and an enum without fields an `IntEnum`.
//! - Any other plain value is an instance of a class of its own, which has the value. Its functions make one of its parts, and give
//!   those.
//! - Of what stays Rust's, a `T` owns a value and a `TRef` borrows one. Every `T` is a `TRef` too, so what takes a `&T` takes both.
//! - `Err(it)` raises an exception, whose `error` is `it`.
//!
//! Rattle proves the functions of the extension, which [`crate::rattle::python`] writes, with the crate. That the package, its types and
//! CPython's tables fit them is only tested, against Rattle's interpreter.

use crate::abi::Abi;
use crate::collect::with_parts;
use crate::ir::{Access, Api, Arg, Form, Function, Mutability, Receiver, Type, Variant, each};
use crate::name::snake;
use crate::package::{Files, Library};
use crate::rattle::names::Names;
use crate::rattle::python::Glue;
use mir2llvm::python::{self as tables, Extension, Passes};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

#[cfg(test)]
mod test;

type Result<T> = std::result::Result<T, String>;

/// The files of the Python package, but for its extension, which [`crossing`] is the Rattle of.
pub fn files(library: &Library) -> Result<Files> {
    let api = with_parts(&library.api)?;
    let name = &library.name;
    let writer = Writer {
        library: name,
        python: Python {
            api: &api,
            package: "",
        },
        glue: None,
    };
    let made = writer.write()?;
    let docs = module_docs(name, &api.crates.join(", "));
    let mut files = vec![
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
    if let Some(tasks) = made.tasks {
        files[0].1 += "from ._tasks import *\n";
        files.push((format!("{name}/_tasks.py"), tasks));
        // The types are in that of the package.
        let own = made.stub.lines().filter_map(|it| {
            let (own, _) = it.strip_prefix("async def ")?.split_once('(')?;
            Some(own)
        });
        let own: Vec<&str> = own.collect();
        let mut stub = String::new();
        for it in &own {
            let _ = writeln!(stub, "from . import {it} as {it}");
        }
        let _ = writeln!(stub, "\n__all__ = {own:?}");
        files.push((format!("{name}/_tasks.pyi"), stub));
    }
    let names = made.stub.lines().filter_map(|it| {
        let words = ["class ", "def ", "async def "];
        let rest = words.iter().find_map(|word| it.strip_prefix(word))?;
        rest.split(['(', ':']).next()
    });
    let names: Vec<&str> = names.collect();
    let all_modules = modules(&api);
    for &module in &all_modules {
        let own = format!("{module}_");
        // The library's own `Bytes` and the like are of each module, unless that has another of the name.
        let mut all: BTreeMap<&str, &str> = BTreeMap::new();
        let (theirs, shared): (Vec<&str>, Vec<&str>) = names
            .iter()
            .partition(|it| module_of(&all_modules, it) == Some(module));
        let is_other = |it: &str| module_of(&all_modules, it).is_some();
        all.extend(
            shared
                .iter()
                .filter(|it| !is_other(it))
                .map(|it| (*it, *it)),
        );
        all.extend(theirs.iter().map(|it| (&it[own.len()..], *it)));
        let mut text = format!(
            "\"\"\"What `{module}` of {name} has. Written by `snek ffi`. Do not edit.\"\"\"\n\n"
        );
        for (local, it) in &all {
            let _ = writeln!(text, "from .. import {it} as {local}");
        }
        let _ = writeln!(text, "\n__all__ = {:?}", all.keys().collect::<Vec<_>>());
        files.push((format!("{name}/{module}/__init__.py"), text.clone()));
        files.push((format!("{name}/{module}/__init__.pyi"), text));
    }
    Ok(files)
}

/// The module that a native name starts with: the longest, as `moq` and `moq_mux` may both be there.
fn module_of<'a>(all: &BTreeSet<&'a str>, name: &str) -> Option<&'a str> {
    let is_of = |it: &&&str| {
        name.strip_prefix(**it)
            .is_some_and(|rest| rest.starts_with('_'))
    };
    all.iter().filter(is_of).max_by_key(|it| it.len()).copied()
}

/// The modules of a library of several crates, by the names that its `library.toml` gives them.
fn modules(api: &Api) -> BTreeSet<&str> {
    if api.crates.len() < 2 {
        return BTreeSet::new();
    }
    let types = (0..api.records.len()).map(Type::Record);
    let types = types.chain((0..api.enums.len()).map(Type::Enum));
    let types = types.chain((0..api.objects.len()).map(Type::Object));
    let types = types.filter_map(|it| api.path(&it));
    let functions = api.functions.iter().map(|it| &it.path);
    let all = types.chain(functions).filter(|it| it.len() == 3);
    all.map(|it| it[1].as_str()).collect()
}

/// The crates of Rattle with the functions of the extension, for the folder of all crates. Their `[c.python]` has CPython's tables.
pub fn crossing(library: &Library, names: &Names) -> Result<Files> {
    let api = with_parts(&library.api)?;
    let abi = Abi::for_names(&api, &library.name)?;
    let python = Python {
        api: &api,
        package: "",
    };
    let glue = Glue::new(&abi, python, &library.sources, names);
    let writer = Writer {
        library: &library.name,
        python,
        glue: Some(glue),
    };
    Ok(writer.write()?.crates)
}

fn module_docs(name: &str, crates: &str) -> String {
    format!(
        r#""""{name} calls {crates}, which is written in Rattle. Written by `snek ffi`. Do not edit.

Rattle proved the 64-bit MIR of {crates} and its entry points assuming the declared foreign contracts.
Drivers, the translation, CPython and these bindings are only tested.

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
            // Without the library's own.
            it[1..]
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
            Type::F32 | Type::F64 | Type::MaybeNanF32 | Type::MaybeNanF64 => {
                "_builtins.float".into()
            }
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
                let path: Vec<String> = function.path[1..]
                    .iter()
                    .map(|it| Self::segment(it))
                    .collect();
                format!("{}{}", self.package, escape(&path.join("_")))
            }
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
    /// Whether Python awaits it.
    is_async: bool,
    passes: Passes,
    /// Where Rattle has it.
    path: String,
}

#[derive(Default)]
struct Class {
    name: String,
    docs: String,
    base: Option<String>,
    /// Whether another is below it, which only the class of a borrow has.
    is_base: bool,
    methods: Vec<Method>,
    slots: Slots,
}

/// The functions of Python's own protocols.
#[derive(Default)]
struct Slots {
    compare: Option<String>,
    hash: Option<String>,
    repr: Option<String>,
    len: Option<String>,
}

struct Writer<'a> {
    library: &'a str,
    python: Python<'a>,
    /// None if only the package is wanted.
    glue: Option<Glue<'a>>,
}

struct Made {
    stub: String,
    /// The module of the asynchronous functions, if there are any.
    tasks: Option<String>,
    crates: Files,
}

impl Writer<'_> {
    fn write(mut self) -> Result<Made> {
        let api = self.python.api;
        let mut stub = String::new();
        let mut errors: Vec<&Type> = Vec::new();
        for (_, it) in api.all() {
            let named = it.err.iter().filter(|it| api.path(it).is_some());
            errors.extend(named.filter(|it| !errors.contains(it)).collect::<Vec<_>>());
        }
        // What the crate exports, with the number that its function here has.
        let mut functions: BTreeMap<Option<String>, Vec<Method>> = BTreeMap::new();
        let mut slots: BTreeMap<String, Slots> = BTreeMap::new();
        for (n, (owner, function)) in api.all().enumerate() {
            let path = function.path.join("::");
            // An `IntEnum` has those of Python's protocols.
            let is_bare = matches!(owner, Some(Type::Enum(i)) if api.enums[i].is_bare());
            let is_protocol = matches!(function.access, Access::Eq | Access::Hash | Access::Debug);
            if is_bare && is_protocol {
                continue;
            }
            let about = |error| format!("Python: `{path}`: {error}");
            self.check(function, owner.as_ref()).map_err(about)?;
            let called = self.called(owner.as_ref(), function);
            let error = function.err.as_ref().filter(|it| errors.contains(it));
            let error = error.map(|it| self.python.exception(it));
            let made = match &mut self.glue {
                Some(it) => it.function(n, owner.as_ref(), function, &called, error),
                None => Ok(String::new()),
            };
            let own = made.map_err(about)?;
            let class = owner.as_ref().map(|it| self.place(function, it));
            if owner.is_some() && is_protocol {
                let slots = slots.entry(class.unwrap_or_default()).or_default();
                *match function.access {
                    Access::Eq => &mut slots.compare,
                    Access::Hash => &mut slots.hash,
                    _ => &mut slots.repr,
                } = Some(own);
                continue;
            }
            let method = self.method(own, owner.as_ref(), function);
            functions.entry(class).or_default().push(method);
        }
        let mut classes = Vec::new();
        let mut attached = Vec::new();
        for i in (0..api.enums.len()).filter(|i| api.enums[*i].is_bare()) {
            let name = self.python.class(&Type::Enum(i));
            let methods = functions.remove(&Some(name)).unwrap_or_default();
            classes.push(self.enumeration(&mut attached, &mut stub, i, methods)?);
        }
        let mut specs = vec![tables::Class {
            name: format!("{}.Exporter", self.library),
            docs: "What a memoryview reads.".into(),
            has_buffer: true,
            ..tables::Class::default()
        }];
        let (awaited, mut hidden) = self.tasks(&mut specs, &errors)?;
        let records = (0..api.records.len()).map(|i| (Type::Record(i), &api.records[i].docs));
        let enums = (0..api.enums.len()).filter(|i| !api.enums[*i].is_bare());
        let enums = enums.map(|i| (Type::Enum(i), &api.enums[i].docs));
        for (ty, docs) in records.chain(enums) {
            let name = self.python.class(&ty);
            if let Some(it) = &mut self.glue {
                it.plain(&ty)?;
            }
            let class = Class {
                docs: docs.clone(),
                methods: functions.remove(&Some(name.clone())).unwrap_or_default(),
                slots: slots.remove(&name).unwrap_or_default(),
                name,
                ..Class::default()
            };
            self.class(&mut specs, &mut stub, &ty, &class);
            classes.push(class);
        }
        for (i, object) in api.objects.iter().enumerate() {
            if let Some(it) = &mut self.glue {
                it.object(i)
                    .map_err(|it| format!("Python: `{}`: {it}", object.path.join("::")))?;
            }
            let of = self.object(i, |name| {
                let methods = functions
                    .remove(&Some(name.to_string()))
                    .unwrap_or_default();
                (methods, slots.remove(name).unwrap_or_default())
            })?;
            for it in &of {
                self.class(&mut specs, &mut stub, &Type::Object(i), it);
            }
            classes.extend(of);
        }
        let own = functions.remove(&None).unwrap_or_default();
        if let Some(it) = functions.keys().flatten().chain(slots.keys()).next() {
            return Err(format!("Python: `{it}` has functions, but no class"));
        }
        let all: Vec<&Method> = own.iter().chain(&awaited).chain(&hidden).collect();
        self.claim(&classes, &all, &errors)?;
        let exception = |name: &str, docs: &str| tables::Exception {
            name: format!("{}.{name}", self.library),
            docs: docs.into(),
        };
        let mut exceptions = vec![
            exception(
                "BorrowError",
                "Rust's borrow checker would refuse this call, which did nothing.",
            ),
            exception(
                "RustError",
                "A call returned an `Err`, whose value is `error`. A type of error with a name has a class below this.",
            ),
        ];
        for it in &errors {
            let (name, of) = (self.python.exception(it), self.python.class(it));
            exceptions.push(exception(
                &name,
                &format!("A call returned an `Err`, whose `{of}` is `error`."),
            ));
            if let Some(it) = &mut self.glue {
                it.exception(&name, exceptions.len() - 1);
            }
            let _ = write!(stub, "\nclass {name}(RustError):\n\terror: {of}\n");
        }
        for it in own.iter().chain(&awaited) {
            stub.push('\n');
            method(&mut stub, it, false);
        }
        let tasks = (!awaited.is_empty()).then(|| tasks_module(&awaited));
        hidden.splice(0..0, own);
        let mut extension = Extension {
            name: "_native".into(),
            docs: format!(
                "The extension of {}, whose functions its package has.",
                self.library
            ),
            functions: hidden.iter().map(|it| table(it, false)).collect(),
            classes: specs,
            attached,
            exceptions,
            ..Extension::default()
        };
        let crates = match self.glue.take() {
            Some(it) => it.finish(&mut extension)?,
            None => Files::new(),
        };
        Ok(Made {
            stub: format!("{STUB}{stub}"),
            tasks,
            crates,
        })
    }

    /// The asynchronous functions as Python awaits them, and those of the extension under them.
    fn tasks(
        &mut self,
        specs: &mut Vec<tables::Class>,
        errors: &[&Type],
    ) -> Result<(Vec<Method>, Vec<Method>)> {
        let api = self.python.api;
        let (mut awaited, mut hidden) = (Vec::new(), Vec::new());
        for (n, it) in api.async_functions.iter().enumerate() {
            let function = &it.function;
            let about = |error| format!("Python: async `{}`: {error}", function.path.join("::"));
            self.check(function, None).map_err(about)?;
            let mut method = self.method(String::new(), None, function);
            method.name = format!("{}_async", self.called(None, function));
            method.is_async = true;
            method.docs = format!("{}\n\n{ASYNC}", method.docs).trim().into();
            let error = function.err.as_ref().filter(|it| errors.contains(it));
            let error = error.map(|it| self.python.exception(it));
            let path = match &mut self.glue {
                Some(glue) => glue.task(n, it, &method.name, error).map_err(about)?,
                None => String::new(),
            };
            hidden.push(Method {
                name: format!("_{}", method.name),
                params: method.params.clone(),
                returns: String::new(),
                docs: "Begins the call, for the package to run.".into(),
                has_self: false,
                is_async: false,
                passes: method.passes,
                path,
            });
            awaited.push(method);
        }
        if awaited.is_empty() {
            return Ok((awaited, hidden));
        }
        let [run, cancel, shutdown] = match &mut self.glue {
            Some(it) => it.shared_tasks(),
            None => Default::default(),
        };
        let own = |name: &str, docs: &str, path, has_self| Method {
            name: name.into(),
            params: Vec::new(),
            returns: String::new(),
            docs: docs.into(),
            has_self,
            is_async: false,
            passes: Passes::Alone,
            path,
        };
        let methods = [
            own("run", "Runs the call in this thread, once.", run, true),
            own(
                "cancel",
                "Has the call do and give nothing, if it can.",
                cancel,
                true,
            ),
        ];
        specs.push(tables::Class {
            name: format!("{}.Job", self.library),
            docs: "An asynchronous call.".into(),
            methods: methods.iter().map(|it| table(it, true)).collect(),
            ..tables::Class::default()
        });
        let docs = "Waits for the calls that run, and lets no other begin.";
        hidden.push(own("_shutdown", docs, shutdown, false));
        Ok((awaited, hidden))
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
    fn claim(&self, classes: &[Class], own: &[&Method], errors: &[&Type]) -> Result<()> {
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
        &mut self,
        attached: &mut Vec<tables::Method>,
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
        for v in &it.variants {
            let _ = write!(
                stub,
                "\t{} = {}\n{}",
                member(v),
                v.discriminant,
                docstring(&v.docs, "\t")
            );
        }
        for it in &methods {
            method(stub, it, true);
        }
        let first = attached.len();
        attached.extend(methods.iter().map(|it| table(it, true)));
        if let Some(glue) = &mut self.glue {
            let own = methods.iter().enumerate();
            let own: Vec<_> = own.map(|(n, it)| (it.name.clone(), first + n)).collect();
            glue.enumeration(i, &own)
                .map_err(|it| format!("Python: {it}"))?;
        }
        Ok(Class {
            name,
            docs: it.docs.clone(),
            methods,
            ..Class::default()
        })
    }

    /// The classes of object `i`: that of a borrow, that of the value, and for `Bytes` that of a `&mut [u8]`. `parts` has what the
    /// crate has for each.
    fn object(
        &mut self,
        i: usize,
        mut parts: impl FnMut(&str) -> (Vec<Method>, Slots),
    ) -> Result<Vec<Class>> {
        let it = &self.python.api.objects[i];
        let name = self.python.class(&Type::Object(i));
        let glue = &mut self.glue;
        let mut written = |how: &str| match glue {
            Some(it) => it.own(i, how),
            None => Ok(String::new()),
        };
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
        let mut of = |name: &str, returns: &str, docs: &str| -> Result<Method> {
            Ok(Method {
                name: name.into(),
                params: Vec::new(),
                returns: returns.into(),
                docs: docs.into(),
                has_self: true,
                is_async: false,
                passes: Passes::Alone,
                path: written(name)?,
            })
        };
        let docs = "Drops the value now, or raises `BorrowError` if something still borrows it. Each later use raises that too, but for another `free`, which does nothing.";
        own.methods.push(of("free", "None", docs)?);
        if !it.form.is_sliced() {
            return Ok(vec![lent, own]);
        }
        let view =
            |of: &mut dyn FnMut(&str, &str, &str) -> Result<Method>, takes: &str, docs: &str| {
                Ok::<_, String>(Method {
                    params: vec![("object".into(), takes.into())],
                    has_self: false,
                    passes: Passes::One,
                    ..of("view", &format!("{name}Ref"), docs)?
                })
            };
        if it.form == Form::String {
            let docs = "A borrow of Python's own text, with no copy. CPython makes UTF-8 of a text that isn't ASCII once, and keeps it.";
            own.methods.push(view(&mut of, "_builtins.str", docs)?);
            let docs = "Python's own text: a copy, with an allocation.";
            lent.methods.push(of("copy", "_builtins.str", docs)?);
        } else if let Some(item) = it.form.block() {
            let docs = "A borrow of Python's own numbers, with no copy: a `bytes`, or a `memoryview` of one or of what `read` gave. Of memory that may change, copy it first.";
            let takes = "_builtins.bytes | _builtins.memoryview";
            own.methods.push(view(&mut of, takes, docs)?);
            let docs = "A `memoryview` of the numbers where they lie, with no copy. Until it is released, a call that would change, move or free them raises `BorrowError`.";
            let kind = match item {
                Type::F32 | Type::F64 | Type::MaybeNanF32 | Type::MaybeNanF64 => {
                    "_builtins.memoryview[_builtins.float]"
                }
                _ => "_builtins.memoryview",
            };
            lent.methods.push(of("read", kind, docs)?);
        }
        let mut all = Vec::new();
        if it.form.is_bytes() {
            let docs = "Python's own bytes: a copy, with an allocation.";
            lent.methods.push(of("copy", "_builtins.bytes", docs)?);
            let docs = "`&mut` of all bytes, for a function that changes them. Any other use of `self` ends it.";
            own.methods.push(of("as_mut", &format!("{name}Mut"), docs)?);
            let docs =
                "`&mut [u8]`: a borrow of bytes that nothing else uses meanwhile.".to_string();
            let mut changing = class(format!("{name}Mut"), docs, None);
            let docs = "A `memoryview` that writes to the bytes where they lie. Until it is released, any other use of them raises `BorrowError`.";
            changing
                .methods
                .push(of("write", "_builtins.memoryview", docs)?);
            changing.slots.len = Some(written("len_mut")?);
            all.push(changing);
        }
        lent.slots.len = Some(written("len")?);
        all.splice(0..0, [lent, own]);
        Ok(all)
    }

    /// Writes a class to the tables and the stub.
    fn class(
        &mut self,
        specs: &mut Vec<tables::Class>,
        stub: &mut String,
        owner: &Type,
        it: &Class,
    ) {
        let name = &it.name;
        let base = it
            .base
            .as_ref()
            .map_or(String::new(), |it| format!("({it})"));
        // The reference hook rejects direct subclasses and cooperative multiple inheritance.
        // Only the generated owner may inherit in the stub, which @final cannot express.
        let exception = if it.base.is_some() {
            "  # type: ignore[misc]"
        } else {
            ""
        };
        let _ = write!(
            stub,
            "\n@_typing.final\nclass {name}{base}:{exception}\n{}",
            docstring(&it.docs, "\t")
        );
        for of in &it.methods {
            method(stub, of, true);
        }
        if it.slots.len.is_some() {
            stub.push_str("\tdef __len__(self) -> _builtins.int: ...\n");
        }
        let mut compare = it.slots.compare.clone();
        if it.base.is_none() {
            stub.push_str("\tdef __eq__(self, other: object, /) -> _builtins.bool: ...\n");
            stub.push_str(match it.slots.hash.is_some() {
                true => "\tdef __hash__(self) -> _builtins.int: ...\n",
                false => "\t__hash__: _typing.ClassVar[None]  # type: ignore[assignment]\n",
            });
            // CPython would say that two never are equal, unless they are one instance, and it hashes no class with only a `==`.
            if let (None, Some(glue)) = (&compare, &mut self.glue) {
                compare = Some(glue.incomparable(owner, name));
            }
        }
        if let Some(glue) = &mut self.glue {
            glue.made(name, specs.len(), it.base.as_deref());
        }
        specs.push(tables::Class {
            name: format!("{}.{name}", self.library),
            docs: it.docs.clone(),
            is_base: it.is_base,
            has_buffer: false,
            methods: it.methods.iter().map(|it| table(it, true)).collect(),
            repr: it.slots.repr.clone(),
            compare,
            hash: it.slots.hash.clone(),
            len: it.slots.len.clone(),
        });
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

    fn method(&self, path: String, owner: Option<&Type>, function: &Function) -> Method {
        let params = function.params.iter();
        let params = params.map(|it| (parameter(&it.name), self.python.annotation(&it.ty)));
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
        Method {
            name: self.python.name(function, owner),
            params: params.collect(),
            returns: self.python.annotation(&function.ok),
            docs: docs.join("\n\n"),
            has_self: function.receiver.is_some(),
            is_async: false,
            passes: match function.params.is_empty() {
                true => Passes::Alone,
                false => Passes::Fast,
            },
            path,
        }
    }
}

const STUB: &str = r#"
import builtins as _builtins
import enum as _enum
import typing as _typing

class BorrowError(RuntimeError):
	"""Rust's borrow checker would refuse this call, which did nothing."""

class RustError(Exception):
	"""A call returned an `Err`, whose value is `error`. A type of error with a name has a class below this."""
	error: _typing.Any
"#;

/// What the documentation of each asynchronous function ends with.
const ASYNC: &str = "The default executor of the running event loop runs it. Cancelling the task that awaits it drops what it takes, or what it gives.";

/// The module of the package that has the asynchronous functions.
fn tasks_module(all: &[Method]) -> String {
    let names: Vec<&str> = all.iter().map(|it| it.name.as_str()).collect();
    let mut out = format!(
        r#""""The asynchronous functions. Written by `snek ffi`. Do not edit."""

import asyncio as _asyncio
import atexit as _atexit

from . import _native

__all__ = {names:?}

# CPython has joined the threads of each executor by then. In a fork of a process that made such a call, it does nothing.
_atexit.register(_native._shutdown)


async def _run(job):
	try:
		# The loop gets the result by its `call_soon_threadsafe`, and drops that of a call that nobody awaits any more.
		return await _asyncio.get_running_loop().run_in_executor(None, job.run)
	except BaseException:
		job.cancel()
		raise
"#
    );
    for it in all {
        let params: Vec<&str> = it.params.iter().map(|it| it.0.as_str()).collect();
        let params = params.join(", ");
        let _ = write!(
            out,
            "\n\nasync def {name}({params}):\n{}\treturn await _run(_native._{name}({params}))\n",
            docstring(&it.docs, "\t"),
            name = it.name,
        );
    }
    out
}

/// A method in a stub.
fn method(stub: &mut String, it: &Method, is_inside: bool) {
    let indent = if is_inside { "\t" } else { "" };
    if is_inside && !it.has_self {
        let _ = writeln!(stub, "{indent}@staticmethod");
    }
    let mut params: Vec<String> = Vec::new();
    params.extend(it.has_self.then(|| "self".to_string()));
    params.extend(it.params.iter().map(|(name, ty)| format!("{name}: {ty}")));
    if it.passes == Passes::One {
        params.push("/".into());
    }
    let docs = docstring(&it.docs, &format!("{indent}\t"));
    let _ = write!(
        stub,
        "{indent}{}def {}({}) -> {}:\n{docs}",
        if it.is_async { "async " } else { "" },
        it.name,
        params.join(", "),
        it.returns
    );
}

/// What CPython's table of a class, or of the module, has of a method.
fn table(it: &Method, in_class: bool) -> tables::Method {
    let mut params: Vec<String> = Vec::new();
    params.extend(it.has_self.then(|| "$self, /".to_string()));
    params.extend(it.params.iter().map(|it| it.0.clone()));
    if it.passes == Passes::One {
        params.push("/".into());
    }
    tables::Method {
        name: it.name.clone(),
        // CPython reads the signature from the documentation's first line.
        docs: format!("{}({})\n--\n\n{}", it.name, params.join(", "), it.docs),
        path: it.path.clone(),
        passes: it.passes,
        is_static: !it.has_self && in_class,
    }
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
