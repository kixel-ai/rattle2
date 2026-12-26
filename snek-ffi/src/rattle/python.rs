//! The Rattle under a CPython extension: a crate with each function that CPython calls, over the proven crates, `ffi_runtime`,
//! `cpython` and `cpython_glue`, and one below it with the type that says what an instance has. Rattle proves both, and `mir2llvm`
//! writes CPython's tables of what `[c.python]` in the `snek.toml` lists.
//!
//! Each function first makes Rattle's values of Python's numbers, then begins a use of all that it borrows and reserves all that it
//! takes. If one of these is refused it gives back the ones before it, raises, and does nothing else. No body has `unsafe`.

use super::functions::{ends, inside, lend_for};
use super::*;
use crate::ir::Api;
use crate::python::{Python, member, parameter};
use mir2llvm::python::Extension;

mod models;

/// The name of the crate with the functions of an extension.
pub fn crate_of(library: &str) -> String {
    format!("{library}_py")
}

/// The crate below that, whose type CPython's instances have: a program defines the models of what reaches one.
pub fn raw_of(library: &str) -> String {
    format!("{library}_pyraw")
}

/// What each module of functions uses.
const USES: &str = "\
use crate::classes;
use crate::types::*;
use cpython_values::arguments::arguments;
use cpython_values::error::{fail, raise_known, str, unexpected};
use cpython_values::number::*;
use cpython_glue::kept;
use cpython_glue::lent::{again, checked};
use cpython_glue::protocols::{compares, hashed, holds, incomparable, outside};
use cpython_glue::refused;
use cpython_glue::view::{Exporter, Items, memory};
use cpython_raw::{Buffer, Known, Object, Owned, PyBytes_FromStringAndSize, Python, Raised};
use ffi_runtime::call::{self, missing};
use ffi_runtime::cross::Borrow;
use ffi_runtime::exclusive::Exclusive;
use ffi_runtime::gate::Status;
use std::slice::from_ref;
";

/// What the module of conversions uses beside that.
const TYPES: &str = "\
use crate::classes;
use cpython_values::error::unexpected;
use cpython_values::number::*;
use cpython_glue::Cell;
use cpython_glue::kept::{Keeping, Kept, Parts, Sharing};
use cpython_glue::lent::{Lent, Slice, Str, again, checked, take};
use cpython_glue::protocols::{chosen, member};
use cpython_glue::view::Exporter;
use cpython_raw::{Known, Object, Owned, Py_NewRef, Python, Raised};
use ffi_runtime::call::{self, Taken, Text};
use ffi_runtime::cross::{Borrow, Loan, Nearby, Packed, Writing};
use ffi_runtime::exclusive::Exclusive;
use ffi_runtime::handle::Handle;
use std::slot::Slot;
";

/// Python's name for the type of an instance that no caller gets: what a `memoryview` reads.
const EXPORTER: &str = "Exporter_";

/// The arguments of a function that CPython calls with them by position and by name.
const FAST: &str = "python: Python<'_>, this: &Object, given: &[&Object], names: Option<&Object>";

/// What a value that keeps a borrow has beside that: how the type is made of its parts.
struct Parted {
    /// The type of an item of what it borrows.
    item: String,
}

/// Writes the Rattle under an extension.
pub(crate) struct Glue<'a> {
    writer: Writer<'a>,
    python: Python<'a>,
    /// The tuples and arrays that cross, each with a function of its place here.
    tuples: RefCell<Vec<Type>>,
    /// The variants of the type that an instance has.
    values: String,
    /// What takes one apart that nothing has any more.
    drops: String,
    /// Of what kind of instance a borrow has another lender than that itself.
    keepers: String,
    /// The text of the conversions.
    types: String,
    cells: String,
    /// What runs as the module loads.
    makes: String,
    /// The path of each function, and the name of its symbol.
    exports: Vec<String>,
}

impl<'a> Glue<'a> {
    pub fn new(
        abi: &'a Abi<'a>,
        python: Python<'a>,
        sources: &'a Sources,
        names: &'a Names,
        may_panic: bool,
    ) -> Self {
        let mut writer = Writer::new(abi, sources, names, may_panic);
        writer.for_python = true;
        Self {
            writer,
            python,
            tuples: RefCell::default(),
            values: String::new(),
            drops: String::new(),
            keepers: String::new(),
            types: String::new(),
            cells: String::new(),
            makes: String::new(),
            exports: Vec::new(),
        }
    }

    fn api(&self) -> &'a Api {
        self.writer.abi.api
    }

    fn class(&self, ty: &Type) -> String {
        self.python.class(ty)
    }

    fn cell(&mut self, name: &str) {
        let _ = writeln!(self.cells, "pub static {name}: Cell = Cell::new();");
    }

    /// Adds a function to a module, and gives the path that `[c.python]` has for it.
    fn add(&mut self, module: &str, name: &str, text: &str) -> String {
        self.writer.line(module, text);
        let path = format!("{module}::{name}");
        self.exports.push(path.clone());
        format!("{}::{path}", crate_of(&self.writer.abi.prefix))
    }

    // ---- What an instance has

    /// Has a class be made as the module loads, with the place `at` in the table.
    pub fn made(&mut self, name: &str, at: usize, base: Option<&str>) {
        self.cell(name);
        let base = base.map_or("None".into(), |it| format!("Some(&classes::{it})"));
        let _ = writeln!(
            self.makes,
            "    add(python, module, &classes::{name}, \"{name}\", {at}, {base}, size)?;"
        );
    }

    /// The class of an exception for the errors of one type, with the place `at` in the table.
    pub fn exception(&mut self, name: &str, at: usize) {
        self.cell(name);
        let _ = writeln!(
            self.makes,
            "    exception(python, module, &classes::{name}, \"{name}\", {at}, RUST_ERROR.get(python)?)?;"
        );
    }

    /// An `IntEnum`, whose functions have these names and places in the table of those.
    pub fn enumeration(&mut self, i: usize, functions: &[(String, usize)]) -> Result<()> {
        let it = &self.api().enums[i];
        let ty = Type::Enum(i);
        let name = self.class(&ty);
        let count = it.variants.len();
        self.cell(&name);
        let _ = writeln!(
            self.cells,
            "pub static {name}_members: [Cell; {count}] = [{}];",
            vec!["Cell::new()"; count].join(", ")
        );
        let (mut variants, mut give, mut take) = (Vec::new(), String::new(), String::new());
        for (n, v) in it.variants.iter().enumerate() {
            let number = i64::try_from(v.discriminant)
                .map_err(|_| format!("`{name}::{}` doesn't fit 64 bits", v.name))?;
            variants.push(format!("({:?}, {number})", member(v)));
            if !it.is_kind {
                let path = format!("{}::{}", self.writer.path(&ty)?, ident(&v.name));
                let _ = write!(give, "{path} => {n}, ");
                let _ = write!(take, "{number} => Ok({path}), ");
            }
        }
        let functions: Vec<String> = functions
            .iter()
            .map(|(name, at)| format!("({name:?}, {at})"))
            .collect();
        let _ = writeln!(
            self.makes,
            "    enumeration(python, module, &classes::{name}, &classes::{name}_members, {:?}, {name:?}, {}, &[{}], &[{}])?;",
            self.writer.abi.prefix,
            text(&it.docs),
            variants.join(", "),
            functions.join(", ")
        );
        if !it.is_kind {
            let own = self.writer.own(&ty)?;
            let _ = write!(
                self.types,
                "pub fn give_{name}(python: Python<'_>, value: {own}) -> Result<Owned, Raised> {{\n    \
                 member(python, &classes::{name}_members, match value {{ {give}}})\n}}\n\n\
                 pub fn take_{name}(python: Python<'_>, object: &Object, at: &str) -> Result<{own}, Raised> {{\n    \
                 match chosen(python, object, &classes::{name}, \"{name}\", at)? {{\n        {take}\n        \
                 _ => Err(unexpected(python, at, \"{name}\", object)),\n    }}\n}}\n\n"
            );
        }
        Ok(())
    }

    /// A plain value of a type that Python has no value of its own for.
    pub fn plain(&mut self, ty: &Type) -> Result<()> {
        let (name, own) = (self.class(ty), self.writer.own(ty)?);
        let _ = writeln!(self.values, "    {name}({own}),");
        let _ = writeln!(self.drops, "        Value::{name}(_) => {{}}");
        self.is_of(&name, &[&name]);
        let _ = write!(
            self.types,
            "pub fn give_{name}(python: Python<'_>, value: {own}) -> Result<Owned, Raised> {{\n    \
             made(python, &classes::{name}, Value::{name}(value))\n}}\n\n\
             pub fn take_{name}(python: Python<'_>, object: &Object, at: &str) -> Result<{own}, Raised> {{\n    \
             match value(object) {{\n        Some(Value::{name}(it)) => Ok(it.clone()),\n        \
             _ => Err(unexpected(python, at, \"{name}\", object)),\n    }}\n}}\n\n"
        );
        Ok(())
    }

    /// Whether an object is of a class or of the one below it.
    fn is_of(&mut self, name: &str, all: &[&str]) {
        let arms: String = all
            .iter()
            .map(|it| format!("        Some(Value::{it}(..)) => true,\n"))
            .collect();
        let _ = write!(
            self.types,
            "pub fn is_{name}(object: &Object) -> bool {{\n    match value(object) {{\n{arms}        _ => false,\n    }}\n}}\n\n"
        );
    }

    fn keeps_lender(&mut self, name: &str) {
        let _ = writeln!(
            self.keepers,
            "        Some(Value::{name}(it)) => again(python, it.lender()),"
        );
    }

    /// Both classes of an object, and for `Bytes` the third.
    pub fn object(&mut self, i: usize) -> Result<()> {
        let object = &self.api().objects[i];
        let name = self.class(&Type::Object(i));
        if object.lifetimes > 0 {
            return self.kept(i, &name);
        }
        let held = self.writer.held(i)?;
        let free = self.detached(
            self.api().only_frees(i),
            &format!(
                "ffi_free::{}(it)",
                if object.sync { "free" } else { "free_alone" }
            ),
        );
        let _ = writeln!(self.values, "    {name}(Handle<{held}>),");
        let _ = writeln!(self.drops, "        Value::{name}(it) => {free},");
        let _ = write!(
            self.types,
            "pub fn own_{name}<'a>(python: Python<'_>, object: &'a Object, at: &str) -> Result<&'a Handle<{held}>, Raised> {{\n    \
             match value(object) {{\n        Some(Value::{name}(it)) => Ok(it),\n        \
             _ => Err(unexpected(python, at, \"{name}\", object)),\n    }}\n}}\n\n\
             pub fn taken_{name}<'a>(python: Python<'_>, object: &'a Object, what: &str, at: &str) -> Result<Taken<'a, {held}>, Raised> {{\n    \
             take(python, what, own_{name}(python, object, at)?)\n}}\n\n\
             pub fn give_{name}(python: Python<'_>, value: {}) -> Result<Owned, Raised> {{\n    \
             made(python, &classes::{name}, Value::{name}(call::handle({})))\n}}\n\n",
            self.writer.own(&Type::Object(i))?,
            if object.sync {
                "value"
            } else {
                "Exclusive::new(value)"
            },
        );
        if !object.sync {
            if object.form.is_sliced() {
                return Err(format!("{name} is a list of what isn't `Sync`"));
            }
            // No part of a value that one use at a time has is lent as such, so nothing makes one.
            self.is_of(&name, &[&name]);
            return Ok(());
        }
        let lent = format!("{name}Ref");
        self.is_of(&name, &[&name, &lent]);
        let (borrow, begun, uses, whole, part) = match &object.form {
            Form::String => (
                "Text".to_string(),
                "Text",
                "Str".to_string(),
                "Str::whole(it)",
                "Str::part(it)",
            ),
            Form::List(it) => {
                let item = self.writer.own(it)?;
                (
                    format!("Borrow<{item}>"),
                    "Borrow",
                    format!("Slice<{item}>"),
                    "Slice::whole(it)",
                    "Slice::part(it)",
                )
            }
            _ => (
                format!("Packed<{held}>"),
                "Packed",
                format!("Nearby<{held}>"),
                "call::share(it)",
                "it.begin()",
            ),
        };
        if begun != "Text" {
            self.writer.generics.insert(PACKED);
        }
        self.writer.generics.extend(NEARBY);
        let _ = writeln!(self.values, "    {lent}(Lent<{borrow}>),");
        let _ = writeln!(self.drops, "        Value::{lent}(it) => it.end(python),");
        self.keeps_lender(&lent);
        let _ = write!(
            self.types,
            "pub fn read_{name}(python: Python<'_>, object: &Object, what: &str, at: &str) -> Result<{uses}, Raised> {{\n    \
             let begun = match value(object) {{\n        Some(Value::{name}(it)) => {whole},\n        \
             Some(Value::{lent}(it)) => {part},\n        \
             _ => return Err(unexpected(python, at, \"{name} or {lent}\", object)),\n    }};\n    \
             checked(python, what, begun)\n}}\n\n\
             pub fn give_{lent}(python: Python<'_>, borrow: {borrow}, lender: Option<Owned>) -> Result<Owned, Raised> {{\n    \
             made(python, &classes::{lent}, Value::{lent}(Lent::new(borrow, lender)))\n}}\n\n"
        );
        if object.form.is_bytes() {
            let place = format!("{name}Mut");
            let _ = writeln!(self.values, "    {place}(Lent<Loan>),");
            let _ = writeln!(self.drops, "        Value::{place}(it) => it.end(python),");
            self.keeps_lender(&place);
            self.is_of(&place, &[&place]);
            let _ = write!(
                self.types,
                "pub fn write_{name}(python: Python<'_>, object: &Object, what: &str, at: &str) -> Result<Writing, Raised> {{\n    \
                 match value(object) {{\n        Some(Value::{place}(it)) => checked(python, what, it.begin()),\n        \
                 _ => Err(unexpected(python, at, \"{place}\", object)),\n    }}\n}}\n\n\
                 pub fn give_{place}(python: Python<'_>, borrow: Loan, lender: Option<Owned>) -> Result<Owned, Raised> {{\n    \
                 made(python, &classes::{place}, Value::{place}(Lent::new(borrow, lender)))\n}}\n\n"
            );
        }
        Ok(())
    }

    /// Runs `body` where other threads of Python's go on, unless it neither waits nor runs another's code.
    fn detached(&self, is_leaf: bool, body: &str) -> String {
        match is_leaf {
            true => body.into(),
            false => format!("cpython::detached(python, move || {body})"),
        }
    }

    /// A value that keeps a borrow: its items, and a type for the rest of it.
    fn kept(&mut self, i: usize, name: &str) -> Result<()> {
        let object = &self.api().objects[i];
        let path = self.writer.path(&Type::Object(i))?;
        let item = self.parted(i)?.item;
        self.writer.has_kept = true;
        let variants: Vec<(String, &[Field])> = match &object.form {
            Form::Struct(all) => vec![(String::new(), all)],
            Form::Enum(all) => all
                .iter()
                .map(|it| (format!("::{}", ident(&it.name)), &it.fields[..]))
                .collect(),
            _ => Vec::new(),
        };
        let is_enum = matches!(object.form, Form::Enum(_));
        let (mut text, mut join, mut split) = (String::new(), String::new(), String::new());
        for (variant, fields) in &variants {
            let rest: Vec<&Field> = fields.iter().filter(|it| it.ty.is_plain()).collect();
            let lent = fields.iter().find(|it| !it.ty.is_plain());
            let mut declared = Vec::new();
            for it in &rest {
                let public = if is_enum { "" } else { "pub " };
                let own = self.writer.own(&it.ty)?;
                declared.push(format!("{public}{}: {own}", ident(&it.name)));
            }
            let plain: Vec<String> = rest
                .iter()
                .map(|it| format!("{}: f_{}", ident(&it.name), it.name))
                .collect();
            let mut whole = plain.clone();
            whole.extend(lent.map(|it| format!("{}: items", ident(&it.name))));
            let of = |all: &[String]| match all.is_empty() {
                true => String::new(),
                false => format!(" {{ {} }}", all.join(", ")),
            };
            let own = variant.trim_start_matches(':');
            let _ = match is_enum {
                true => writeln!(text, "    {own}{},", of(&declared)),
                false => writeln!(text, "    {},", declared.join(",\n    ")),
            };
            // One that borrows nothing leaves the items.
            let (all, none) = (of(&whole), if lent.is_some() { "items" } else { "&[]" });
            let rest = match (is_enum, plain.is_empty()) {
                (false, true) => " {}".to_string(),
                _ => of(&plain),
            };
            let _ = writeln!(
                join,
                "        {name}_rest{variant}{rest} => {path}{variant}{all},"
            );
            let _ = writeln!(
                split,
                "        {path}{variant}{all} => ({name}_rest{variant}{rest}, {none}),"
            );
        }
        if variants.is_empty() {
            let _ = writeln!(
                join,
                "        {name}_rest {{}} => {path}::from_parts(items),"
            );
            let _ = writeln!(
                split,
                "        whole => ({name}_rest {{}}, {path}::into_parts(whole)),"
            );
        }
        let kind = if is_enum { "enum" } else { "struct" };
        let text = text.replace("    ,\n", "");
        let _ = write!(
            self.values,
            "    {name}(Kept<{item}, {name}_rest>),\n@/// All of a `{name}` but what it borrows.\n#[derive(Clone, Drop)]\npub {kind} {name}_rest {{\n{text}}}\n\n@"
        );
        let _ = writeln!(self.drops, "        Value::{name}(it) => it.end(python),");
        // A kept value copies its owner through Sharing before the shared use ends.
        self.is_of(name, &[name]);
        let _ = write!(
            self.types,
            "/// The value of its parts.\npub fn join_{name}<'a>(rest: {name}_rest, items: &'a [{item}]) -> {path}<'a> {{\n    match rest {{\n{join}    }}\n}}\n\n\
             /// The parts of a value.\npub fn split_{name}<'a>(value: {path}<'a>) -> ({name}_rest, &'a [{item}]) {{\n    match value {{\n{split}    }}\n}}\n\n\
             pub fn own_{name}<'a>(python: Python<'_>, object: &'a Object, at: &str) -> Result<&'a Kept<{item}, {name}_rest>, Raised> {{\n    \
             match value(object) {{\n        Some(Value::{name}(it)) => Ok(it),\n        _ => Err(unexpected(python, at, \"{name}\", object)),\n    }}\n}}\n\n\
             pub fn read_{name}<'a>(python: Python<'_>, object: &'a Object, what: &str, at: &str) -> Result<Sharing<'a, {item}, {name}_rest>, Raised> {{\n    \
             checked(python, what, own_{name}(python, object, at)?.share())\n}}\n\n\
             pub fn taken_{name}<'a>(python: Python<'_>, object: &'a Object, what: &str, at: &str) -> Result<Keeping<'a, {item}, {name}_rest>, Raised> {{\n    \
             checked(python, what, own_{name}(python, object, at)?.take())\n}}\n\n\
             pub fn give_{name}(python: Python<'_>, parts: Parts<{item}, {name}_rest>, lender: Option<Owned>) -> Result<Owned, Raised> {{\n    \
             made(python, &classes::{name}, Value::{name}(Kept::new(parts, lender)))\n}}\n\n"
        );
        Ok(())
    }

    /// Refuses a type that keeps more than one slice, or keeps it where only its crate can reach.
    fn parted(&self, i: usize) -> Result<Parted> {
        let object = &self.api().objects[i];
        let path = object.path.join("::");
        if object.lifetimes != 1 {
            return Err(format!("{path} keeps borrows of more than one lifetime"));
        }
        let variants: Vec<&[Field]> = match &object.form {
            Form::Struct(all) => vec![all],
            Form::Enum(all) => all.iter().map(|it| &it.fields[..]).collect(),
            _ => {
                let parts = &self.writer.sources.parts;
                let item = parts.get(&self.writer.source(&Type::Object(i))?);
                let item = item.cloned().ok_or(format!(
                    "{path} keeps a borrow in a field that isn't public, so nothing outside of its crate makes one again: give it a \
                     `from_parts` and an `into_parts`, and name it in `parts` of its `snek.toml`"
                ))?;
                return Ok(Parted { item });
            }
        };
        let mut item: Option<String> = None;
        for fields in variants {
            let lent: Vec<&Field> = fields.iter().filter(|it| !it.ty.is_plain()).collect();
            let [it] = lent[..] else {
                match lent.is_empty() {
                    true => continue,
                    false => return Err(format!("{path} keeps more than one borrow")),
                }
            };
            let own = match &it.ty {
                Type::Ref(Mutability::Not, it) => match &**it {
                    Type::Slice(i) => match &self.api().objects[*i].form {
                        Form::List(it) => Some(self.writer.own(it)?),
                        _ => None,
                    },
                    _ => None,
                },
                _ => None,
            };
            let own = own.ok_or_else(|| {
                format!(
                    "{path} keeps `{}`, and Python has no form for a value that keeps other than a slice",
                    it.name
                )
            })?;
            if item.as_ref().is_some_and(|it| *it != own) {
                return Err(format!("{path} keeps slices of more than one type"));
            }
            item = Some(own);
        }
        let item = item.ok_or(format!("{path} keeps no borrow that others see"))?;
        Ok(Parted { item })
    }

    // ---- Plain values

    /// The function for a tuple or an array.
    fn tuple(&self, ty: &Type) -> usize {
        let mut all = self.tuples.borrow_mut();
        match all.iter().position(|it| it == ty) {
            Some(n) => n,
            None => {
                all.push(ty.clone());
                all.len() - 1
            }
        }
    }

    fn number(ty: &Type) -> Option<&'static str> {
        Some(match ty {
            Type::Unit => "unit",
            Type::Bool => "bool",
            Type::Int(it) => it.rust(),
            Type::U128 => "u128",
            Type::I128 => "i128",
            Type::F32 => "f32",
            Type::F64 => "f64",
            _ => return None,
        })
    }

    /// Rattle's value of the object `o`, in a function that raises.
    fn take(&self, ty: &Type, o: &str, at: &str) -> Result<String> {
        if let Some(it) = Self::number(ty) {
            return Ok(format!("take_{it}(python, {o}, {at})?"));
        }
        Ok(match ty {
            Type::Option(it) => format!(
                "if is_none({o}) {{ None }} else {{ Some({}) }}",
                self.take(it, o, at)?
            ),
            Type::Tuple(_) | Type::Array(..) => {
                format!("take_tuple_{}(python, {o}, {at})?", self.tuple(ty))
            }
            Type::Record(_) | Type::Enum(_) => {
                format!("take_{}(python, {o}, {at})?", self.class(ty))
            }
            _ => return Err("it has an argument that isn't plain".into()),
        })
    }

    /// The object of a plain value, as a `Result`.
    fn give_plain(&self, ty: &Type, value: &str) -> Result<String> {
        if let Some(it) = Self::number(ty) {
            return Ok(format!("give_{it}(python, {value})"));
        }
        Ok(match ty {
            Type::Option(it) => format!(
                "match {value} {{ None => Ok(known(python, Known::None)), Some(it) => {} }}",
                self.give_plain(it, "it")?
            ),
            Type::Tuple(_) | Type::Array(..) => {
                format!("give_tuple_{}(python, {value})", self.tuple(ty))
            }
            Type::Enum(i) if self.api().enums[*i].is_kind => {
                let name = self.class(ty);
                format!(
                    "cpython_glue::protocols::member(python, &classes::{name}_members, {value})"
                )
            }
            Type::Record(_) | Type::Enum(_) => {
                format!("give_{}(python, {value})", self.class(ty))
            }
            _ => return Err("it gives a value that isn't plain".into()),
        })
    }

    /// The object for a part of what a call gave.
    fn give(&self, ty: &Type, value: &str) -> Result<String> {
        Ok(match ty {
            ty if ty.is_plain() => self.give_plain(ty, value)?,
            Type::Option(it) => format!(
                "match {value} {{ None => Ok(known(python, Known::None)), Some(it) => {} }}",
                self.give(it, "it")?
            ),
            Type::Object(i) if self.api().objects[*i].lifetimes == 0 => {
                format!("give_{}(python, {value})", self.class(ty))
            }
            Type::Object(_) => {
                return Err("it gives a value that keeps a borrow beside another value".into());
            }
            Type::Ref(_, it) if it.is_plain() => {
                self.give_plain(it, &format!("{value}.clone()"))?
            }
            _ => return Err("it gives a borrow beside another value".into()),
        })
    }

    /// A tuple of these, as a block that gives a `Result`.
    fn pack(all: &[String]) -> String {
        let mut out = format!("{{ let it = tuple(python, {})?; ", all.len());
        for (n, it) in all.iter().enumerate() {
            let _ = write!(out, "let it = put(python, it, {n}, {it})?; ");
        }
        out + "Ok(it) }"
    }

    /// The functions of the tuples and arrays, each of which may need another.
    fn write_tuples(&mut self) -> Result<()> {
        let mut n = 0;
        while let Some(ty) = self.tuples.borrow().get(n).cloned() {
            let own = self.writer.own(&ty)?;
            let (parts, open, close): (Vec<&Type>, _, _) = match &ty {
                Type::Tuple(all) => (all.iter().collect(), "(", ",)"),
                Type::Array(count, it) => (vec![&**it; *count], "[", "]"),
                _ => return Err("it is no tuple".into()),
            };
            let names: Vec<String> = (0..parts.len()).map(|n| format!("f{n}")).collect();
            let names = names.join(", ");
            let (mut takes, mut gives) = (String::new(), Vec::new());
            for (n, it) in parts.iter().enumerate() {
                let take = self.take(it, "it", "at")?;
                let _ = writeln!(
                    takes,
                    "    let it = item(python, object, {n}, at)?;\n    let f{n} = {take};"
                );
                gives.push(self.give_plain(it, &format!("f{n}"))?);
            }
            let _ = write!(
                self.types,
                "pub fn take_tuple_{n}(python: Python<'_>, object: &Object, at: &str) -> Result<{own}, Raised> {{\n    \
                 check_tuple(python, object, {}, at)?;\n{takes}    Ok({open}{names}{close})\n}}\n\n\
                 pub fn give_tuple_{n}(python: Python<'_>, value: {own}) -> Result<Owned, Raised> {{\n    \
                 let {open}{names}{close} = value;\n    {}\n}}\n\n",
                parts.len(),
                Self::pack(&gives)
            );
            n += 1;
        }
        Ok(())
    }

    // ---- Functions

    /// The use of an argument that isn't plain: what begins it, as a `Result`, and how the call goes on with it.
    fn begin(
        &self,
        name: &str,
        ty: &Type,
        o: &str,
        what: &str,
        at: &str,
    ) -> Result<(String, Pass)> {
        let api = self.api();
        let (of, access) = match ty {
            Type::Object(_) => (ty, None),
            Type::Ref(m, it) => (&**it, Some(*m)),
            _ => return Err("it has an argument that Python has no form for".into()),
        };
        let (Type::Object(i) | Type::Slice(i)) = of else {
            return Err("it takes a callback".into());
        };
        let (object, class) = (&api.objects[*i], self.class(&Type::Object(*i)));
        let is_slice = matches!(of, Type::Slice(_));
        if object.lifetimes > 0 {
            let join = format!("join_{class}({name}.parts.rest.clone(), {name}.parts.items.get())");
            // One that only reads shares it, and any other has it alone.
            let (how, word, undo, end) = match access {
                None => ("taken", "", "put_back", "finish"),
                Some(Mutability::Mut) => ("taken", "&", "put_back", "put_back"),
                Some(Mutability::Not) => ("read", "&", "end", "end"),
            };
            let begin = format!("{how}_{class}(python, {o}, {what}, {at})");
            let value = format!("k{name}");
            let pass = Pass {
                undo: Some(format!("{name}.{undo}();")),
                ready: Some(format!("let {value} = {join};")),
                end: Some(format!("{name}.{end}();")),
                lender: match access {
                    Some(Mutability::Not) => Lender::Kept {
                        value: format!("&join_{class}(rest, it)"),
                    },
                    _ => Lender::No,
                },
                ..Pass::plain(format!("{word}{value}"))
            };
            return Ok((begin, pass));
        }
        let taken = format!("taken_{class}(python, {o}, {what}, {at})");
        let undo = Some(format!("{name}.undo();"));
        Ok(match access {
            None => {
                let inner = if object.sync { "" } else { ".into_inner()" };
                let pass = Pass {
                    undo,
                    ready: Some(format!("let {name} = {name}.into_value(){inner};")),
                    ..Pass::plain(name)
                };
                (taken, pass)
            }
            Some(Mutability::Mut) if is_slice && object.form.is_bytes() => {
                let end = Some(format!("{name}.end();"));
                let pass = Pass {
                    undo: end.clone(),
                    ready: Some(format!("let mut {name} = {name};")),
                    end,
                    ..Pass::plain(format!("{name}.get_mut()"))
                };
                (format!("write_{class}(python, {o}, {what}, {at})"), pass)
            }
            Some(m) if m == Mutability::Mut || !object.sync => {
                let is_exclusive = !object.sync;
                let more = if is_exclusive { ".get_mut()" } else { "" };
                let pass = Pass {
                    undo,
                    ready: Some(format!("let mut {name} = {name}.own();")),
                    end: Some(format!("call::put_back({name});")),
                    lender: Lender::Owned { is_exclusive },
                    ..Pass::plain(format!("{name}.get_mut(){more}"))
                };
                (taken, pass)
            }
            Some(_) => {
                let end = Some(format!("{name}.end();"));
                let lender = match object.form == Form::String {
                    true => Lender::No,
                    false => Lender::Shared,
                };
                let pass = Pass {
                    undo: end.clone(),
                    end,
                    lender,
                    ..Pass::plain(format!("{name}.get()"))
                };
                (format!("read_{class}(python, {o}, {what}, {at})"), pass)
            }
        })
    }

    /// The same for an argument that may be `None`.
    fn optional((begin, pass): (String, Pass), name: &str, o: &str) -> Result<(String, Pass)> {
        let some = |it: &Option<String>| {
            let body = it.as_ref()?.replace(name, "it");
            Some(format!(
                "match {name} {{ None => {{}}, Some(it) => {{ {body} }} }}"
            ))
        };
        let begin = format!(
            "if is_none({o}) {{ Ok(None) }} else {{ match {begin} {{ Ok(it) => Ok(Some(it)), Err(raised) => Err(raised) }} }}"
        );
        let value = match &pass.ready {
            // It has the value itself.
            Some(ready) if pass.value == name => {
                let own = ready
                    .trim_start_matches(&format!("let {name} = "))
                    .trim_end_matches(';')
                    .replace(name, "it");
                let pass = Pass {
                    undo: some(&pass.undo),
                    ready: Some(format!(
                        "let {name} = match {name} {{ None => None, Some(it) => Some({own}) }};"
                    )),
                    ..Pass::plain(name)
                };
                return Ok((begin, pass));
            }
            Some(_) => return Err("it takes an optional `&mut`".into()),
            None => pass.value.replace(name, "it"),
        };
        let pass = Pass {
            undo: some(&pass.undo),
            end: some(&pass.end),
            ..Pass::plain(format!(
                "match &{name} {{ None => None, Some(it) => Some({value}) }}"
            ))
        };
        Ok((begin, pass))
    }

    /// The function of one of the crate's, by the place `n` that it has among all. It gives the path of it. `error` is the exception
    /// of what it fails with.
    pub fn function(
        &mut self,
        n: usize,
        owner: Option<&Type>,
        function: &Function,
        called: &str,
        error: Option<String>,
    ) -> Result<String> {
        let what = format!("{called:?}");
        let at = |arg: &str| format!("\"{called}() argument '{arg}'\"");
        let mut args: Vec<(Arg, Type)> = Vec::new();
        if let (Some(receiver), Some(owner)) = (function.receiver, owner) {
            args.push((Arg::Receiver, receiver.of(self.api(), owner)));
        }
        let params = function.params.iter().enumerate();
        args.extend(params.map(|(n, it)| (Arg::Param(n), it.ty.clone())));
        let is_protocol =
            owner.is_some() && matches!(function.access, Access::Eq | Access::Hash | Access::Debug);
        let has_params = !function.params.is_empty() && function.access != Access::Eq;
        let mut lines = String::new();
        if has_params {
            let all = function.params.iter().enumerate();
            let (objects, names): (Vec<String>, Vec<String>) = all
                .map(|(n, it)| (format!("o{n}"), format!("{:?}", parameter(&it.name))))
                .unzip();
            let _ = writeln!(
                lines,
                "    let [{}] = arguments(python, {what}, &[{}], given, names)?;",
                objects.join(", "),
                names.join(", ")
            );
        }
        let place = |arg: Arg| match arg {
            Arg::Param(n) => (
                format!("a{n}"),
                format!("o{n}"),
                at(&parameter(&function.params[n].name)),
            ),
            _ => ("own".into(), "this".into(), at("self")),
        };
        // What runs code of Python's comes first, while nothing is in use.
        let mut passes: Vec<Option<Pass>> = Vec::new();
        for (arg, ty) in &args {
            let (name, o, at) = place(*arg);
            let plain = match ty {
                Type::Ref(_, it) if it.is_plain() => Some((&**it, "&")),
                it if it.is_plain() => Some((it, "")),
                _ => None,
            };
            passes.push(match plain {
                _ if function.access == Access::Item && *arg != Arg::Receiver => None,
                None => None,
                Some((it, word)) => {
                    let _ = writeln!(lines, "    let {name} = {};", self.take(it, &o, &at)?);
                    Some(Pass::plain(format!("{word}{name}")))
                }
            });
        }
        let undo = |passes: &[Option<Pass>], own: usize| -> String {
            let all = passes[..own].iter().rev().flatten();
            all.filter_map(|it| it.undo.as_ref())
                .map(|it| format!("            {it}\n"))
                .collect()
        };
        for (at_arg, (arg, ty)) in args.iter().enumerate() {
            if passes[at_arg].is_some() {
                continue;
            }
            let (name, o, at) = place(*arg);
            let (begin, pass) = match (ty.some() != ty, function.access == Access::Item) {
                (_, true) if *arg != Arg::Receiver => (
                    format!("index(python, {o}, own.get().len(), {at})"),
                    Pass::plain(&*name),
                ),
                (false, _) => self.begin(&name, ty, &o, &what, &at)?,
                (true, _) => {
                    Self::optional(self.begin(&name, ty.some(), &o, &what, &at)?, &name, &o)?
                }
            };
            // Each plain one is there already, and has nothing to undo.
            let undo = undo(&passes, at_arg);
            let _ = match undo.is_empty() {
                true if !begin.starts_with("if ") => {
                    writeln!(lines, "    let {name} = {begin}?;")
                }
                _ => writeln!(
                    lines,
                    "    let {name} = match {begin} {{\n        Ok(it) => it,\n        Err(raised) => {{\n{undo}            return Err(raised);\n        }}\n    }};"
                ),
            };
            passes[at_arg] = Some(pass);
        }
        let mut passes: Vec<Pass> = passes.into_iter().flatten().collect();
        // Finish each consuming use in the call, but decref its exporter only after the thread reattaches.
        let mut releases = Vec::new();
        for ((arg, ty), pass) in args.iter().zip(&mut passes) {
            if matches!(ty, Type::Object(i) if self.api().objects[*i].lifetimes > 0) {
                pass.end = None;
                releases.push(place(*arg).0);
            }
        }
        let (body, give) = self.call(
            function, owner, &args, &passes, error, &what, &place, &mut lines,
        )?;
        let is_leaf = function.no_foreign_callback && function.no_block;
        let mut body: String = body.lines().map(|it| format!("    {it}\n")).collect();
        let mut result = String::from("given");
        let mut release = String::new();
        if !releases.is_empty() {
            let mut returned = String::from("given");
            for name in releases {
                let _ = write!(result, ", owner_{name}");
                let _ = write!(returned, ", {name}.finish()");
                let _ = writeln!(
                    release,
                    "    cpython_glue::lent::end(python, owner_{name});"
                );
            }
            result = format!("({result})");
            body = format!("        let given = {{\n{body}        }};\n        ({returned})\n");
        }
        let run = self.detached(is_leaf, &format!("{{\n{body}    }}"));
        let _ = writeln!(lines, "    let {result} = {run};");
        lines += &release;
        lines += &give;
        let module = self.writer.module(owner);
        let own = format!("f{n}_{}", snake(function.name()));
        let text = match (&function.access, owner) {
            (Access::Eq, Some(owner)) => format!(
                "pub fn {own}(python: Python<'_>, this: &Object, o0: &Object, operation: i32) -> Result<Owned, Raised> {{\n    \
                 if !compares(is_{}(o0), operation) {{\n        return Ok(known(python, Known::NotImplemented));\n    }}\n{lines}    \
                 give_bool(python, holds(given, operation))\n}}\n",
                self.class(owner)
            ),
            (Access::Hash, Some(_)) => format!(
                "fn {own}_of(python: Python<'_>, this: &Object) -> Result<u64, Raised> {{\n    let keys = cpython_glue::module::hash_keys(python)?;\n{lines}    Ok(given)\n}}\n\n\
                 pub fn {own}(python: Python<'_>, this: &Object) -> isize {{\n    hashed({own}_of(python, this))\n}}\n"
            ),
            (Access::Debug, Some(_)) => format!(
                "pub fn {own}(python: Python<'_>, this: &Object) -> Result<Owned, Raised> {{\n{lines}    str(python, &given)\n}}\n"
            ),
            _ => {
                let params = match has_params {
                    true => FAST,
                    false => "python: Python<'_>, this: &Object",
                };
                // Nothing reads the class or the module that a function without `self` gets.
                let params = match function.receiver.is_some() || is_protocol {
                    true => params.to_string(),
                    false => params.replace("this: ", "_this: "),
                };
                format!("pub fn {own}({params}) -> Result<Owned, Raised> {{\n{lines}}}\n")
            }
        };
        Ok(self.add(&module, &own, &text))
    }

    /// The block with the call, which gives what `given` has then, and the lines that make an object of that.
    #[expect(clippy::too_many_arguments, reason = "each is one part of a function")]
    fn call(
        &self,
        function: &Function,
        owner: Option<&Type>,
        args: &[(Arg, Type)],
        passes: &[Pass],
        error: Option<String>,
        what: &str,
        place: &dyn Fn(Arg) -> (String, String, String),
        before: &mut String,
    ) -> Result<(String, String)> {
        let mut body = String::new();
        let changes = args.iter().position(|(_, ty)| match ty {
            Type::Ref(Mutability::Mut, it) => {
                matches!(&**it, Type::Object(i) if self.api().objects[*i].lifetimes > 0)
            }
            _ => false,
        });
        for (n, it) in passes.iter().enumerate() {
            if let Some(ready) = it.ready.as_ref().filter(|_| changes != Some(n)) {
                let _ = writeln!(body, "    {ready}");
            }
        }
        let mut keeper = |arg: Option<Arg>| match arg {
            Some(arg)
                if args.iter().zip(passes).any(|((a, _), pass)| {
                    *a == arg && matches!(pass.lender, Lender::Kept { .. })
                }) =>
            {
                let _ = writeln!(before, "    let owner = {}.owner(python);", place(arg).0);
                "owner".to_string()
            }
            Some(arg @ (Arg::Receiver | Arg::Param(_))) => {
                format!("keeper(python, {})", place(arg).1)
            }
            _ => "None".to_string(),
        };
        let values: Vec<String> = passes.iter().map(|it| it.value.clone()).collect();
        let checked = format!("    let given = checked(python, {what}, given)?;\n");
        let kept = match &function.ok {
            Type::Object(i) if self.api().objects[*i].lifetimes > 0 => Some(*i),
            _ => None,
        };
        if let Some(i) = kept {
            if function.err.is_some() || changes.is_some() {
                return Err("it gives a value that keeps a borrow beside another value".into());
            }
            let class = self.class(&Type::Object(i));
            let from = match (function.keeps(), &function.access) {
                (Some(it), _) => Some(it),
                // A clone of what borrows borrows the same.
                (None, Access::Clone) => Some(Arg::Receiver),
                (None, _) => None,
            };
            let split = |call: &str| {
                format!(
                    "{{\n            let (rest, items) = split_{class}({call});\n            *some = Some(rest);\n            items\n        }}"
                )
            };
            match from {
                None => {
                    let call = self.writer.value(function, owner, &values)?;
                    let _ = writeln!(
                        body,
                        "    let (rest, items) = split_{class}({call});\n        kept::parts(Borrow::View(Some(items)), Some(rest))"
                    );
                }
                Some(arg) => {
                    let at = args.iter().position(|it| it.0 == arg);
                    let at = at.ok_or("it borrows from no argument")?;
                    let inner = inside(&mut body, passes, at)?;
                    let call = self.writer.value(function, owner, &inner)?;
                    body += "    let mut rest = None;\n    let some = &mut rest;\n";
                    let make = match passes[at].lender {
                        Lender::Kept { .. } => format!("{}.retain", place(arg).0),
                        _ => "kept::parts".into(),
                    };
                    let then = format!("    let made = {make}(lent, rest);\n");
                    body += &lend_for(args, passes, at, &split(&call), (false, false), &then)?;
                    body += "    made\n";
                }
            }
            let keep = keeper(from);
            let checked = if keep == "owner" {
                format!(
                    "    let given = match given {{\n        Ok(it) => it,\n        Err(status) => {{\n            cpython_glue::lent::end(python, owner);\n            return Err(refused(python, {what}, status));\n        }}\n    }};\n"
                )
            } else {
                checked
            };
            let give = format!("{checked}    give_{class}(python, given, {keep})\n");
            return Ok((body, give));
        }
        if let Some(at) = changes {
            let (class, name) = (
                self.class(args[at].1.base()),
                match args[at].0 {
                    Arg::Param(n) => format!("a{n}"),
                    _ => "own".into(),
                },
            );
            let mut inner = values;
            inner[at] = "&mut it".into();
            for (n, value) in inner.iter_mut().enumerate() {
                if n != at && value.contains(['.', '&', ' ']) {
                    let _ = writeln!(body, "    let p{n} = {value};");
                    *value = format!("p{n}");
                }
            }
            let call = self.writer.value(function, owner, &inner)?;
            let _ = write!(
                body,
                "    let mut given = None;\n        let some = &mut given;\n        let changed = {name}.change(move |rest, items, after| {{\n            \
                 let mut it = join_{class}(rest, items);\n            *some = Some({call});\n            let (rest, items) = split_{class}(it);\n            \
                 *after = Some(rest);\n            items\n        }});\n"
            );
            ends(&mut body, passes, Some(at));
            body += "    match changed {\n            Err(failed) => Err(failed),\n            Ok(it) => {\n                it.put_back();\n                \
                     match given { None => Err((Status::Outlived, None)), Some(it) => Ok(it) }\n            }\n        }\n";
            let give = self.gives(function, error)?;
            let changed = format!(
                "    let given = match given {{\n        Ok(it) => it,\n        Err((status, owner)) => {{\n            cpython_glue::lent::end(python, owner);\n            return Err(refused(python, {what}, status));\n        }}\n    }};\n"
            );
            return Ok((body, changed + &give));
        }
        if let Some(it) = self.writer.lending(function, owner, args, passes)? {
            body += &it.lines;
            let class = self.class(&Type::Object(it.object));
            let class = format!("{class}{}", if it.is_mut { "Mut" } else { "Ref" });
            let lender = function.slots().find(|it| it.0.some().is_ref());
            let keeper = keeper(lender.and_then(|it| it.1));
            let none = match (&function.access, it.is_static) {
                (Access::Item, _) => {
                    let at = function.params.first().map_or("", |it| &it.name);
                    format!(
                        "Err(outside(python, \"{} argument '{at}'\"))",
                        what.trim_matches('"').to_string() + "()"
                    )
                }
                _ => "Ok(known(python, Known::None))".into(),
            };
            let lent = if it.is_one {
                format!("{}.packed()", it.lent)
            } else {
                it.lent.clone()
            };
            // The borrow of one value is none if nothing lent it, which is so for no call.
            let mut give = String::new();
            let is_some = match (it.is_option, it.is_static) {
                (false, _) => "true",
                (true, true) => "!given.is_none()",
                (true, false) => "is_some",
            };
            let _ = match it.is_option && !it.is_static {
                true => {
                    give += "    let (is_some, given) = given;\n";
                    writeln!(body, "    (is_some, {lent})")
                }
                false => writeln!(body, "    {lent}"),
            };
            let discard = if keeper == "owner" {
                "        cpython_glue::lent::end(python, owner);\n"
            } else {
                ""
            };
            if is_some != "true" {
                let _ = writeln!(
                    give,
                    "    if !({is_some}) {{\n{discard}        return {none};\n    }}"
                );
            }
            if it.is_one {
                give += "    let Some(given) = given else {\n";
                give += discard;
                give += "        return Err(refused(python, ";
                give += what;
                give += ", Status::Outlived));\n    };\n";
            }
            let _ = writeln!(give, "    give_{class}(python, given, {keeper})");
            return Ok((body, give));
        }
        if let (Access::Take(Some(variant)), Some(Type::Object(i))) = (&function.access, owner) {
            if self.api().objects[*i].lifetimes > 0 {
                return Err("it takes a value apart that keeps a borrow".into());
            }
            body = "    let mut own = own.own();\n".into();
            let taken = self
                .writer
                .taken(owner, variant, function.is_group(), "@")?;
            // A block has no `return`, so what comes after it is the other half of it.
            let taken = taken.replace(
                "        @\n    }\n    let given = ",
                "        None\n    } else {\n        ",
            );
            body += taken.trim_end().trim_end_matches(';');
            body += "\n    }\n";
            return Ok((body, self.gives(function, error)?));
        }
        let call = self.writer.value(function, owner, &values)?;
        let _ = writeln!(body, "    let given = {call};");
        ends(&mut body, passes, None);
        body += "    given\n";
        let is_protocol =
            owner.is_some() && matches!(function.access, Access::Eq | Access::Hash | Access::Debug);
        let give = match is_protocol {
            true => String::new(),
            false => self.gives(function, error)?,
        };
        Ok((body, give))
    }

    /// Makes the object of a value `given`, or raises for an error.
    fn gives(&self, function: &Function, error: Option<String>) -> Result<String> {
        let oks = function.oks();
        let is_whole = oks.len() == 1
            && !function.is_group()
            && !matches!(&function.ok, Type::Tuple(_) if !function.ok.is_plain());
        let some = |value: &str| -> Result<(String, String)> {
            if is_whole {
                return Ok((value.into(), self.give(&oks[0], value)?));
            }
            let names: Vec<String> = (0..oks.len()).map(|n| format!("r{n}")).collect();
            let all: Result<Vec<String>> = oks
                .iter()
                .zip(&names)
                .map(|(ty, name)| self.give(ty, name))
                .collect();
            Ok((format!("({},)", names.join(", ")), Self::pack(&all?)))
        };
        Ok(match (&function.err, function.is_group()) {
            (Some(err), _) => {
                let (pattern, give) = some("it")?;
                let class = error.map_or("cpython_glue::module::RUST_ERROR".into(), |it| {
                    format!("classes::{it}")
                });
                format!(
                    "    match given {{\n        Ok({pattern}) => {give},\n        Err(it) => Err(fail(python, {class}.get(python)?, {})),\n    }}\n",
                    self.give(err, "it")?
                )
            }
            (None, true) => {
                let (pattern, give) = some("it")?;
                format!(
                    "    match given {{\n        None => Ok(known(python, Known::None)),\n        Some({pattern}) => {give},\n    }}\n"
                )
            }
            (None, false) if function.access == Access::Item => {
                let (_, give) = some("it")?;
                format!(
                    "    match given {{\n        None => Err(outside(python, \"argument\")),\n        Some(it) => {give},\n    }}\n"
                )
            }
            (None, false) => {
                let (pattern, give) = some("given")?;
                match is_whole {
                    true => format!("    {give}\n"),
                    false => format!("    let {pattern} = given;\n    {give}\n"),
                }
            }
        })
    }

    // ---- What no crate has

    /// The function of an object that is Python's own, by its name there, and what its class is called. It gives the path of it.
    pub fn own(&mut self, i: usize, how: &str) -> Result<String> {
        let object = &self.api().objects[i];
        let ty = Type::Object(i);
        let class = self.class(&ty);
        let at = |of: &str, arg: &str| format!("\"{class}.{of}() argument '{arg}'\"");
        let one = |name: &str, body: String| {
            format!(
                "pub fn {name}(python: Python<'_>, this: &Object) -> Result<Owned, Raised> {{\n{body}}}\n"
            )
        };
        let read = |of: &str| {
            format!(
                "    let own = read_{class}(python, this, \"{class}.{of}\", {})?;\n",
                at(of, "self")
            )
        };
        let text = match how {
            "free" if object.lifetimes > 0 => one(
                how,
                format!(
                    "    match own_{class}(python, this, {})?.take() {{\n        Ok(it) => cpython_glue::lent::end(python, it.finish()),\n        Err(Status::Moved) => {{}}\n        \
                     Err(status) => return Err(refused(python, \"{class}.free\", status)),\n    }}\n    give_unit(python, ())\n",
                    at("free", "self")
                ),
            ),
            "free" => {
                let inner = if object.sync { "" } else { ".into_inner()" };
                let end = self.detached(
                    self.api().only_frees(i),
                    &format!("{{ let _ = it.into_value(){inner}; }}"),
                );
                one(
                    how,
                    format!(
                        "    match call::take(own_{class}(python, this, {})?) {{\n        Ok(it) => {end},\n        Err(Status::Moved) => {{}}\n        \
                         Err(status) => return Err(refused(python, \"{class}.free\", status)),\n    }}\n    give_unit(python, ())\n",
                        at("free", "self")
                    ),
                )
            }
            "copy" => {
                let make = match object.form == Form::String {
                    true => "str(python, own.get())",
                    false => "PyBytes_FromStringAndSize(python, own.get())",
                };
                one(
                    how,
                    read("copy") + &format!("    let made = {make};\n    own.end();\n    made\n"),
                )
            }
            "read" => one(
                how,
                read("read")
                    + "    let items = Items::of(own.get());\n    \
                       let it = Exporter::new(items, false, own.hold(), keeper(python, this));\n    exported(python, it)\n",
            ),
            "write" => one(
                how,
                format!(
                    "    let mut own = write_{class}(python, this, \"{class}Mut.write\", \"{class}Mut.write() argument 'self'\")?;\n    \
                     let items = Items::of_mut(own.get_mut());\n    \
                     let it = Exporter::new(items, true, own.hold(), keeper(python, this));\n    exported(python, it)\n"
                ),
            ),
            "as_mut" => one(
                how,
                format!(
                    "    let own = taken_{class}(python, this, \"{class}.as_mut\", {})?;\n    \
                     let lent = call::lend_mut(own.own(), |it| it.as_mut_slice());\n    give_{class}Mut(python, lent, keeper(python, this))\n",
                    at("as_mut", "self")
                ),
            ),
            "view" => {
                let (view, wrap) = match &object.form {
                    Form::String => (
                        "cpython_glue::view::view_text(python, object, \"view() argument\")"
                            .to_string(),
                        "lent",
                    ),
                    Form::List(it) => {
                        let name = Self::number(it).ok_or("it is no list of numbers")?;
                        (
                            format!(
                                "cpython_glue::view::view_{name}(python, object, \"view() argument\", is_frozen)"
                            ),
                            "Borrow::View(Some(lent))",
                        )
                    }
                    _ => return Err("it is no list".into()),
                };
                format!(
                    "pub fn view(python: Python<'_>, object: &Object) -> Result<Owned, Raised> {{\n    let (lent, lender) = {view}?;\n    \
                     give_{class}Ref(python, {wrap}, Some(lender))\n}}\n"
                )
            }
            "len" | "len_mut" => {
                let (word, begin) = match how {
                    "len" => (
                        "",
                        format!("read_{class}(python, this, \"{class}.__len__\", \"self\")"),
                    ),
                    _ => (
                        "mut ",
                        format!("write_{class}(python, this, \"{class}Mut.__len__\", \"self\")"),
                    ),
                };
                let get = if how == "len" { "get" } else { "get_mut" };
                format!(
                    "pub fn {how}(python: Python<'_>, this: &Object) -> isize {{\n    match {begin} {{\n        Err(raised) => raised.leave() as isize,\n        \
                     Ok({word}own) => {{\n            let len = own.{get}().len();\n            own.end();\n            len.cast_signed()\n        }}\n    }}\n}}\n"
                )
            }
            _ => return Err(format!("no function {how}")),
        };
        let module = self.writer.module(Some(&ty));
        Ok(self.add(&module, how, &text))
    }

    /// The `==` of a class whose values have none.
    pub fn incomparable(&mut self, owner: &Type, class: &str) -> String {
        let module = self.writer.module(Some(owner));
        let name = format!("incomparable_{class}");
        // Of a class that has no instance, no function says what one is.
        let is = match owner {
            Type::Object(i)
                if class.ends_with("Ref") && class == self.class(&Type::Object(*i)) + "Ref" =>
            {
                self.class(owner)
            }
            _ => class.to_string(),
        };
        let text = format!(
            "pub fn {name}(python: Python<'_>, this: &Object, other: &Object, operation: i32) -> Result<Owned, Raised> {{\n    \
             incomparable(python, this, is_{is}(other), operation)\n}}\n"
        );
        self.add(&module, &name, &text)
    }

    // ---- The crates

    /// The files of both crates, whose tables are `extension`, which this gives its first class and the functions of all of them.
    pub fn finish(mut self, extension: &mut Extension) -> Result<Files> {
        self.write_tuples()?;
        let library = self.writer.abi.prefix.clone();
        let (name, raw) = (crate_of(&library), raw_of(&library));
        extension.execute = Some(format!("{name}::module::execute"));
        extension.end = Some(format!("{name}::module::dropped"));
        extension.buffer = Some(format!("{name}::module::buffer"));
        self.exports
            .extend(["execute", "dropped", "buffer"].map(|it| format!("module::{it}")));
        let crates = self.api().crates.join(", ");
        let (values, rests): (Vec<&str>, Vec<&str>) = {
            let parts: Vec<&str> = self.values.split('@').collect();
            (
                parts.iter().step_by(2).copied().collect(),
                parts.iter().skip(1).step_by(2).copied().collect(),
            )
        };
        let raw_text = format!(
            r#"{HEAD}
//! What an instance of each class of {library} has, and the two functions that reach it. `mir2llvm` writes them, as only CPython knows
//! where an instance has its bytes.

#![targets("x86_64-linux")]

use cpython_glue::kept::Kept;
use cpython_glue::lent::Lent;
use cpython_glue::view::Exporter;
use cpython_raw::{{Object, Owned, Python, Raised}};
use ffi_runtime::call::Text;
use ffi_runtime::cross::{{Borrow, Loan, Packed}};
use ffi_runtime::exclusive::Exclusive;
use ffi_runtime::handle::Handle;
use std::slot::Slot;

{}/// The variant says which class it is of.
pub enum Value {{
    {EXPORTER}(Exporter),
{}}}

unsafe extern "Rattle" {{
{VALUE}
{STORE}
}}
"#,
            rests.concat(),
            values.concat(),
        );
        let types = format!(
            r#"{HEAD}
//! What makes a value of an object, and an object of a value.

{TYPES}use {raw}::*;

/// What nothing has an instance for any more.
pub fn end(python: Python<'_>, it: Value) {{
    match it {{
        Value::{EXPORTER}(it) => it.end(python),
{}    }}
}}

/// A new instance.
pub fn made(python: Python<'_>, class: &Cell, it: Value) -> Result<Owned, Raised> {{
    let class = match class.get(python) {{
        Ok(it) => it,
        Err(raised) => {{
            end(python, it);
            return Err(raised);
        }}
    }};
    let [mut slot] = std::slot::empty_array();
    slot.put(it);
    match store(python, class, &mut slot, size_of::<Value>()) {{
        Ok(object) => Ok(object),
        Err(raised) => {{
            end(python, slot.take());
            Err(raised)
        }}
    }}
}}

/// What has to stay for a borrow of this instance: of one that borrows itself, what lent it.
pub fn keeper(python: Python<'_>, object: &Object) -> Option<Owned> {{
    match value(object) {{
{}        _ => Some(Py_NewRef(python, object)),
    }}
}}

/// Whether this shows memory of ours to which nobody can write through it.
pub fn is_frozen(object: &Object) -> bool {{
    match value(object) {{
        Some(Value::{EXPORTER}(it)) => it.is_frozen(),
        _ => false,
    }}
}}

/// A `memoryview` of what this shows.
pub fn exported(python: Python<'_>, it: Exporter) -> Result<Owned, Raised> {{
    cpython_glue::view::memory(python, made(python, &classes::{EXPORTER}, Value::{EXPORTER}(it))?)
}}

{}"#,
            self.drops, self.keepers, self.types
        );
        let module = format!(
            r#"{HEAD}
//! What CPython calls as it loads the module, and as an instance goes.

ghost {{ use Rattle.core.specs.Unsafe.Slot as slot }};

use crate::classes;
use crate::types::end;
use cpython_values::error::unexpected;
use cpython_glue::module::{{RUST_ERROR, add, class, enumeration, errors, exception}};
use cpython_raw::{{Buffer, Object, Python, Raised}};
use {raw}::{{Value, value}};
use std::slot::Slot;

/// CPython calls it as an instance goes, whose memory it frees after that.
pub fn dropped(python: Python<'_>, it: &mut Slot<Value>)
    requires {{ slot.IsFull it.old }}
{{
    end(python, it.take());
}}

pub fn buffer(python: Python<'_>, this: &Object, out: &mut Buffer, flags: i32) -> i32 {{
    match value(this) {{
        Some(Value::{EXPORTER}(it)) => it.fill(python, this, out, flags),
        _ => unexpected(python, "self", "an exporter", this).leave(),
    }}
}}

fn made(python: Python<'_>, module: &Object) -> Result<(), Raised> {{
    errors(python, module)?;
    let size = size_of::<Value>();
    class(python, &classes::{EXPORTER}, 0, None, size)?;
{}    Ok(())
}}

pub fn execute(python: Python<'_>, module: &Object) -> i32 {{
    match made(python, module) {{
        Ok(()) => 0,
        Err(raised) => raised.leave(),
    }}
}}
"#,
            self.makes
        );
        let classes = format!(
            "{HEAD}\n//! The classes of the process, once an import made them.\n\nuse cpython_glue::Cell;\n\npub static {EXPORTER}: Cell = Cell::new();\n{}",
            self.cells
        );
        let named = self.writer.crates.borrow().clone();
        let mut deps: BTreeSet<&str> = named.iter().map(String::as_str).collect();
        deps.extend(["cpython_glue", "cpython_raw", "ffi_runtime", "history"]);
        let deps_of = |all: &BTreeSet<&str>| list("deps", all.iter().map(|it| it.to_string()));
        let below = deps_of(&deps);
        deps.extend(["cpython", "cpython_values", "ffi_free", &raw]);
        let mut manifest = format!(
            "# Written by `snek ffi`. Do not edit.\n{}\n[c]\nhandles = [\"{raw}::Value\"]\nopaque = [\n  \"cpython_raw::ModuleDef\",\n  \"cpython_raw::Object\",\n  \"cpython_raw::ThreadState\",\n]\n",
            deps_of(&deps)
        );
        let imports = models::imports(&raw);
        manifest += "# What only CPython has.\nhost = [\n";
        for (_, symbol) in imports.iter().filter(|it| !it.1.starts_with("mir2llvm_")) {
            let _ = writeln!(manifest, "  \"{symbol}\",");
        }
        manifest += "]\n\n";
        manifest += &tables(extension);
        manifest += "\n[c.exports]\n\"cpython::init\" = \"cpython_init\"\n";
        self.exports.sort();
        for path in &self.exports {
            let symbol = format!("{name}_{}", path.replace("::", "_"));
            let _ = writeln!(manifest, "\"{name}::{path}\" = \"{symbol}\"");
        }
        manifest += "\n[c.imports]\n";
        for (path, symbol) in &imports {
            let _ = writeln!(manifest, "\"{path}\" = \"{symbol}\"");
        }
        let mut main = format!(
            "{HEAD}\n//! The CPython extension of {crates}, which Rattle proves with them. `snek c {name} --python abi3` makes the library.\n\n#![targets(\"x86_64-linux\")]\n\n"
        );
        self.writer.modules.values_mut().for_each(|it| {
            *it = format!("{HEAD}\n{USES}\n{it}");
        });
        let modules = &mut self.writer.modules;
        modules.insert("classes".into(), classes);
        modules.insert("types".into(), types);
        modules.insert("module".into(), module);
        modules.insert("models".into(), models::rattle(&raw));
        for it in modules.keys() {
            let public = if it == "models" { "" } else { "pub " };
            let _ = writeln!(main, "{public}mod {it};");
        }
        main += "\nfn main() {}\n";
        let mut files = vec![
            (
                format!("{raw}/snek.toml"),
                format!("# Written by `snek ffi`. Do not edit.\n{below}"),
            ),
            (format!("{raw}/src/lib.rt"), raw_text),
            (format!("{raw}/proofs/Lib.antt"), TACTIC.into()),
            (format!("{name}/snek.toml"), manifest),
            (format!("{name}/src/main.rt"), main),
            (format!("{name}/imports.axioms"), models::axioms(&raw)),
            (format!("{name}/proofs/Lib.antt"), TACTIC.into()),
        ];
        // Rattle has no such goal of a type that no function uses, and refuses a file that names one.
        if !self.writer.generics.is_empty() || self.writer.has_kept {
            let text = invariants(&name, &self.writer.generics, self.writer.has_kept);
            files.push((format!("{name}/proofs/Invariants.antt"), text));
        }
        let sources = std::mem::take(&mut self.writer.modules).into_iter();
        files.extend(sources.map(|(it, text)| (format!("{name}/src/{it}.rt"), text)));
        Ok(files)
    }
}

const VALUE: &str = "    /// What an instance has, for as long as something has a reference to that. It is none for an object of any class but ours.
    #[never_panics]
    pub safe fn value(object: &Object) -> Option<&Value>;
";

const STORE: &str = "    /// A new instance of a class of ours. It takes the value unless there is no memory for one.
    #[never_panics]
    pub safe fn store(python: Python<'_>, class: &Object, value: &mut Slot<Value>, size: usize) -> Result<Owned, Raised>
        ensures { elim result [ Ok _ ↦ value.new ≡ None | Err _ ↦ value.new ≡ value.old ] };";

/// The `[c.python]` of an extension.
fn tables(it: &Extension) -> String {
    let mut out = format!(
        "[c.python]\nname = {}\ndocs = {}\n",
        text(&it.name),
        text(&it.docs)
    );
    for (key, value) in [
        ("execute", &it.execute),
        ("end", &it.end),
        ("buffer", &it.buffer),
    ] {
        if let Some(value) = value {
            let _ = writeln!(out, "{key} = {}", text(value));
        }
    }
    let method = |out: &mut String, table: &str, it: &mir2llvm::python::Method| {
        let passes = format!("{:?}", it.passes).to_lowercase();
        let _ = write!(
            out,
            "\n[[c.python.{table}]]\nname = {}\npasses = \"{passes}\"\npath = {}\ndocs = {}\n",
            text(&it.name),
            text(&it.path),
            text(&it.docs)
        );
        if it.is_static {
            *out += "is_static = true\n";
        }
    };
    for it in &it.exceptions {
        let _ = write!(
            out,
            "\n[[c.python.exceptions]]\nname = {}\ndocs = {}\n",
            text(&it.name),
            text(&it.docs)
        );
    }
    for class in &it.classes {
        let _ = write!(
            out,
            "\n[[c.python.classes]]\nname = {}\ndocs = {}\n",
            text(&class.name),
            text(&class.docs)
        );
        for (key, is) in [("is_base", class.is_base), ("has_buffer", class.has_buffer)] {
            if is {
                let _ = writeln!(out, "{key} = true");
            }
        }
        for (key, value) in [
            ("repr", &class.repr),
            ("compare", &class.compare),
            ("hash", &class.hash),
            ("len", &class.len),
        ] {
            if let Some(value) = value {
                let _ = writeln!(out, "{key} = {}", text(value));
            }
        }
        for it in &class.methods {
            method(&mut out, "classes.methods", it);
        }
    }
    for it in &it.functions {
        method(&mut out, "functions", it);
    }
    for it in &it.attached {
        method(&mut out, "attached", it);
    }
    out
}

/// A text in a line of its own, as TOML and Rattle both have one.
fn text(it: &str) -> String {
    let mut out = "\"".to_string();
    for it in it.chars() {
        match it {
            '"' => out += "\\\"",
            '\\' => out += "\\\\",
            '\n' => out += "\\n",
            '\t' => out += "\\t",
            it if it.is_control() => {}
            it => out.push(it),
        }
    }
    out + "\""
}
