//! The types of a package, for a type checker and for whoever reads them: its `__init__.pyi`.

use super::{Registered, Result, Writer, docstring, escape, field, parameter, variant};
use crate::direct::{Kind, owned};
use crate::ir::{Field, Function, Type};
use std::collections::BTreeSet;
use std::fmt::Write as _;

/// The names of Python's own types that a stub says, which a field or a method of the same name would hide.
const BUILTINS: [&str; 8] = [
    "bool",
    "bytearray",
    "bytes",
    "int",
    "list",
    "memoryview",
    "str",
    "tuple",
];

struct Types<'a> {
    writer: &'a Writer<'a>,
    /// Those of [`BUILTINS`] that the API has a name for too.
    hidden: BTreeSet<&'static str>,
}

impl Types<'_> {
    fn builtin(&self, name: &'static str) -> String {
        match self.hidden.contains(name) {
            true => format!("_builtins.{name}"),
            false => name.into(),
        }
    }

    /// What a value has to be that Rust takes, or that a field of a record holds.
    fn takes(&self, ty: &Type) -> String {
        match ty {
            Type::Vec | Type::Slice => "_Bytes".into(),
            Type::Ref(_, inner) => self.takes(inner),
            Type::List(_, item) => {
                let item = self.takes(item);
                let [list, tuple] = ["list", "tuple"].map(|it| self.builtin(it));
                format!("{list}[{item}] | {tuple}[{item}, ...]")
            }
            Type::Option(inner) => format!("{} | None", self.takes(inner)),
            Type::Tuple(all) => {
                let all: Vec<String> = all.iter().map(|it| self.takes(it)).collect();
                format!("{}[{}]", self.builtin("tuple"), all.join(", "))
            }
            ty => self.gives(ty),
        }
    }

    /// What a function returns.
    fn gives(&self, ty: &Type) -> String {
        match ty {
            Type::Unit => "None".into(),
            Type::Bool => self.builtin("bool"),
            Type::Int(_) => self.builtin("int"),
            Type::String | Type::Str => self.builtin("str"),
            Type::Vec | Type::Slice => self.builtin("memoryview"),
            Type::Ref(_, inner) => self.gives(inner),
            Type::List(_, item) => format!("{}[{}]", self.builtin("list"), self.gives(item)),
            Type::Option(inner) => format!("{} | None", self.gives(inner)),
            Type::Tuple(all) => {
                let all: Vec<String> = all.iter().map(|it| self.gives(it)).collect();
                format!("{}[{}]", self.builtin("tuple"), all.join(", "))
            }
            ty => self.writer.name_of(ty).into(),
        }
    }

    fn function(&self, out: &mut String, owner: Option<&Type>, function: &Function, indent: &str) {
        let mut params: Vec<String> = Vec::new();
        params.extend(function.receiver.map(|_| "self".to_string()));
        for it in &function.params {
            params.push(format!("{}: {}", parameter(&it.name), self.takes(&it.ty)));
        }
        if owner.is_some() && function.receiver.is_none() {
            let _ = writeln!(out, "{indent}@staticmethod");
        }
        let docs = docstring(&self.writer.about(owner, function), &format!("{indent}\t"));
        let body = match docs.is_empty() {
            true => " ...\n".into(),
            false => format!("\n{docs}"),
        };
        let _ = write!(
            out,
            "{indent}def {}({}) -> {}:{body}",
            escape(function.name()),
            params.join(", "),
            self.gives(&owned(&function.ok))
        );
    }

    /// The fields of a record or a variant, and what makes one.
    fn fields(&self, out: &mut String, fields: &[Field], indent: &str) {
        let names = super::listed(fields.iter().map(|it| field(&it.name)));
        let _ = writeln!(out, "{indent}__match_args__ = {names}");
        let mut params = vec!["_cls".to_string()];
        for it in fields {
            let ty = self.takes(&it.ty);
            let _ = write!(
                out,
                "{indent}@property\n{indent}def {}(self) -> {ty}:",
                field(&it.name)
            );
            match docstring(&it.docs, &format!("{indent}\t")) {
                it if it.is_empty() => out.push_str(" ...\n"),
                it => {
                    let _ = write!(out, "\n{it}");
                }
            }
            params.push(format!("{}: {ty}", field(&it.name)));
        }
        let _ = writeln!(
            out,
            "{indent}def __new__({}) -> _typing.Self: ...",
            params.join(", ")
        );
    }

    fn methods(&self, out: &mut String, ty: &Type, methods: &[Function]) {
        for it in methods {
            self.function(out, Some(ty), it, "\t");
        }
    }
}

impl Writer<'_> {
    pub(super) fn stub(&self) -> Result<String> {
        let mut names = BTreeSet::new();
        for (owner, it) in self.api.all() {
            names.insert(escape(it.name()));
            names.extend(owner.map(|it| self.name_of(&it).to_string()));
        }
        for (_, fields) in self.fields() {
            names.extend(fields.iter().map(|it| field(&it.name)));
        }
        let types = Types {
            writer: self,
            hidden: (BUILTINS.into_iter())
                .filter(|it| names.contains(*it))
                .collect(),
        };
        let [bytes, bytearray, memoryview] =
            ["bytes", "bytearray", "memoryview"].map(|it| types.builtin(it));
        let mut out = format!(
            "\"\"\"The Rust crate {}. Rattle proved its MIR, and the rest is only tested. Written by `snek ffi`. Do not edit.\"\"\"\n\n\
             import builtins as _builtins\nimport enum as _enum\nimport typing as _typing\n\n{}\n\
             _Bytes: _typing.TypeAlias = {bytes} | {bytearray} | {memoryview}\n\n\
             class BorrowError(RuntimeError):\n\t\"\"\"A call broke a rule of Rust's borrows, and did nothing.\"\"\"\n\n\
             class RustError(Exception):\n\t\"\"\"A call returned an error. Each type of error has a class of its own below this one.\"\"\"\n\
             \terror: _typing.Any\n\tdef __init__(self, error: _typing.Any) -> None: ...\n",
            self.library.name,
            self.all()
        );
        for (i, it) in self.api.records.iter().enumerate() {
            let ty = Type::Record(i);
            if it.opaque.is_some() {
                continue;
            }
            let docs = docstring(&it.docs, "\t");
            let _ = write!(
                out,
                "\n@_typing.final\nclass {}:\n{docs}",
                self.name_of(&ty)
            );
            types.fields(&mut out, &it.fields, "\t");
            types.methods(&mut out, &ty, &it.methods);
        }
        for (i, it) in self.api.enums.iter().enumerate() {
            let ty = Type::Enum(i);
            let (name, docs) = (self.name_of(&ty), docstring(&it.docs, "\t"));
            if it.plain() {
                let _ = write!(out, "\nclass {name}(_enum.IntEnum):\n{docs}");
                for v in &it.variants {
                    let _ = writeln!(out, "\t{} = {}", variant(it, &v.name), v.discriminant);
                    out.push_str(&docstring(&v.docs, "\t"));
                }
            } else {
                let _ = write!(out, "\nclass {name}:\n{docs}");
                for v in &it.variants {
                    let _ = write!(
                        out,
                        "\t@_typing.final\n\tclass {}({name}):\n{}",
                        variant(it, &v.name),
                        docstring(&v.docs, "\t\t")
                    );
                    types.fields(&mut out, &v.fields, "\t\t");
                }
            }
            types.methods(&mut out, &ty, &it.methods);
        }
        for ty in &self.natives {
            let (name, docs) = (self.name_of(ty), docstring(self.docs(ty), "\t"));
            let methods = match ty {
                Type::Object(i) => &self.api.objects[*i].methods,
                Type::Record(i) => &self.api.records[*i].methods,
                _ => continue,
            };
            let _ = write!(out, "\n@_typing.final\nclass {name}:\n{docs}");
            let is_handle = self.direct.kind(ty) == Some(Kind::Handle);
            if !is_handle {
                out.push_str(
                    "\t__hash__: _typing.ClassVar[None]  # type: ignore[assignment]\n\
                     \tdef __eq__(self, other: object, /) -> bool:\n\
                     \t\t\"\"\"Raises `TypeError` for another of this class: the binding has no `==` of Rust's.\"\"\"\n",
                );
            }
            if is_handle {
                out.push_str(
                    "\tdef __enter__(self) -> _typing.Self: ...\n\
                     \tdef __exit__(self, *raised: _typing.Any) -> None:\n\
                     \t\t\"\"\"Drops the value as its `with` ends. A later use raises `BorrowError`.\"\"\"\n",
                );
            }
            types.methods(&mut out, ty, methods);
        }
        for it in &self.registered {
            if let Registered::Error(ty) = it {
                let _ = write!(
                    out,
                    "\nclass {}(RustError):\n\terror: {1}\n\tdef __init__(self, error: {1}) -> None: ...\n",
                    self.exception(ty),
                    self.name_of(ty)
                );
            }
        }
        out.push('\n');
        for it in &self.api.functions {
            types.function(&mut out, None, it, "");
        }
        Ok(out)
    }

    fn fields(&self) -> impl Iterator<Item = (Type, &[Field])> {
        let records =
            (self.api.records.iter().enumerate()).map(|(i, it)| (Type::Record(i), &it.fields[..]));
        let enums = (self.api.enums.iter().enumerate()).flat_map(|(i, it)| {
            (it.variants.iter()).map(move |it| (Type::Enum(i), &it.fields[..]))
        });
        records.chain(enums)
    }
}
