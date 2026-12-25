//! The C++ header of a library: classes over its C functions, for C++23 with exceptions. Nothing of it is proven: tests check it.
//!
//! Its namespace has the library's name, and an item's name in it is its C name without that. `_` follows a name that C++ can't
//! have.
//!
//! - A plain value is C's own struct or enum. Its methods are functions of the namespace, as C has them.
//! - An object is a class that owns its handle, with the methods that change it, take it or keep it borrowed.
//! - Its `_ref` is C's, with the methods that only borrow it.
//! - An `Option` of these is a `std::optional`, several values are a `std::tuple`, a `Result` is a `std::expected`, and a status
//!   that isn't 0 throws a `snek::error`.
//!
//! So nothing here copies a value: what C says of a call's costs goes for C++ too.

use crate::abi::{Abi, Own, Ty};
use crate::header::{comment, declare};
use crate::ir::{Access, Arg, Closure, Function, Mutability, Receiver, Type};
use crate::name::{escape, join, parameter};
use crate::package::{Files, Library};
use rattle_ir::plant;

#[cfg(test)]
mod test;

/// The headers of a library that C++ needs beside [`crate::files`].
pub fn files(library: &Library) -> Result<Files, String> {
    let abi = Abi::new(&library.api, &library.name)?;
    Ok(vec![
        (format!("include/{}.hpp", abi.prefix), header(&abi)),
        ("include/snek/std.hpp".into(), runtime()),
    ])
}

fn runtime() -> String {
    const STD: &str = include_str!("../../snek-std/include/snek/std.hpp");
    plant!(
        STD.to_string(),
        "cpp-freed-twice" => STD.replace("raw_(::std::exchange(other.raw_, nullptr))", "raw_(other.raw_)")
    )
}

fn header(abi: &Abi) -> String {
    let Writer {
        declared, defined, ..
    } = Writer::write(abi);
    let library = &abi.prefix;
    let upper = library.to_uppercase();
    let crates = abi.api.crates.join(", ");
    format!(
        r#"/* Written by `snek ffi`: C++ over the C ABI of {crates}. Do not edit. It needs C++23, and exceptions.
 *
 * Rattle proved the MIR of {crates}. The Rust made of it, this header and all under it are only tested.
 *
 * A class owns a value that stays Rust's, and frees it once. `T_ref` is a borrow of one, `&T`: x.as_ref() makes it, and functions
 * lend others. Copy it freely, but one of x.as_ref() must not outlive x. A function that takes a `T &&` moves the value out, and
 * leaves x empty. Each call checks what it gets, and one that Rust's borrow checker would refuse throws a `snek::error` and takes
 * nothing. Structs and enums whose names start with `{library}_` are plain values, and C's own.
 *
 * Only text and lists of numbers can be read in place, through ptr and len of their `T_ref`, which nothing checks: only until what
 * lent it changes. Nothing here converts or copies unless you call it: `T::view` borrows memory of C++'s, and `clone` copies.
 *
 * Rust calls a `snek::callback` during the call only, and if that throws, the program ends. */

#ifndef {upper}_HPP
#define {upper}_HPP

#include "{library}.h"
#include "snek/std.hpp"

{declared}
{defined}
#endif /* {upper}_HPP */
"#
    )
}

/// What the C++ header declares, without its docs or any definition, for a review to read.
pub fn outline(library: &Library) -> Result<String, String> {
    let abi = Abi::new(&library.api, &library.name)?;
    let declared = Writer::write(&abi).declared;
    let mut out = String::new();
    let mut rest = declared.as_str();
    while let Some((before, after)) = rest.split_once("/*") {
        out += before;
        rest = after.split_once("*/").map_or("", |it| it.1);
    }
    out += rest;
    let lines = out.lines().filter(|it| !it.trim().is_empty());
    Ok(lines.map(|it| format!("{}\n", it.trim_end())).collect())
}

/// Where C++ has a function.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Place {
    /// In an object's class.
    Class(usize),
    /// In its class, called on none.
    Static(usize),
    /// In its `_ref`.
    Ref(usize),
    Namespace,
}

/// How C++ names and passes what a library exports, which the header and what tests it agree on.
#[derive(Clone, Copy)]
pub struct Cpp<'a>(pub &'a Abi<'a>);

impl Cpp<'_> {
    /// A name of ours never starts as one of the header's own does.
    fn apart(name: String) -> String {
        match name.starts_with("c_") {
            true => name + "_",
            false => name,
        }
    }

    fn bare(&self, c: &str) -> String {
        escape(&c[self.0.prefix.len() + 1..])
    }

    pub fn class(&self, i: usize) -> String {
        format!("::{}::{}", self.0.prefix, self.bare(&self.0.object(i)))
    }

    /// The name of a function where it is.
    pub fn name(&self, function: &Function, place: Place) -> String {
        match place {
            Place::Namespace => self.bare(&self.0.name(&function.path)),
            Place::Class(i) | Place::Static(i) | Place::Ref(i) => {
                let name = Self::apart(escape(function.name()));
                // C++ has only constructors of that name.
                let class = self.bare(&self.0.object(i));
                let is_taken = name == class || name == join(&class, "ref");
                if is_taken { name + "_" } else { name }
            }
        }
    }

    pub fn place(&self, function: &Function, owner: Option<&Type>) -> Place {
        let is_kept = function.keeps() == Some(Arg::Receiver);
        match (owner, function.receiver) {
            (Some(Type::Object(i)), None) => Place::Static(*i),
            (Some(Type::Object(i)), Some(Receiver::Ref)) if !is_kept => Place::Ref(*i),
            (Some(Type::Object(i)), _) => Place::Class(*i),
            _ => Place::Namespace,
        }
    }

    fn c(&self, ty: &Ty) -> String {
        let name = declare(ty, "", self.0).trim_end().to_string();
        match ty {
            Ty::Struct(_) | Ty::Enum(_) | Ty::Ref(_) | Ty::Mut(_) | Ty::Handle { .. } => {
                format!("::{name}")
            }
            _ => name,
        }
    }

    /// The type of what Rust gives, from a call or to a callback.
    pub fn gives(&self, ty: &Type) -> String {
        match (ty, self.0.ty(ty)) {
            (Type::Option(it), _) if !ty.is_plain() => {
                format!("::std::optional<{}>", self.gives(it))
            }
            (_, Ty::Handle { object, .. }) => self.class(object),
            (_, Ty::Ref(i)) => self.class(i) + "_ref",
            (_, Ty::Mut(i)) => self.class(i) + "_mut",
            (_, it) => self.c(&it),
        }
    }

    /// The type of what one function returns, or a callback does.
    fn result(&self, oks: &[Type], is_group: bool, err: Option<&Type>) -> String {
        let all: Vec<String> = oks.iter().map(|it| self.gives(it)).collect();
        let ok = match &all[..] {
            [one] if !is_group => one.clone(),
            _ => format!("::std::tuple<{}>", all.join(", ")),
        };
        match err {
            _ if is_group => format!("::std::optional<{ok}>"),
            None => ok,
            Some(Type::Unit) => format!("::std::expected<{ok}, ::std::monostate>"),
            Some(err) => format!("::std::expected<{ok}, {}>", self.gives(err)),
        }
    }

    /// The type of what a callback returns.
    pub fn answers(&self, closure: &Closure) -> String {
        let ok = std::slice::from_ref(&closure.ok);
        self.result(ok, false, closure.err.as_ref())
    }

    fn callback(&self, closure: &Closure) -> String {
        let params: Vec<String> = closure.params.iter().map(|it| self.gives(it)).collect();
        format!(
            "::snek::callback<{}({})>",
            self.answers(closure),
            params.join(", ")
        )
    }

    /// The type of a parameter.
    fn takes(&self, ty: &Type, is_kept: bool) -> String {
        match (ty, ty.base()) {
            (_, Type::Closure(it)) => format!("const {} &", self.callback(it)),
            _ if ty.some().is_object() => format!("{} &&", self.gives(ty)),
            (Type::Ref(Mutability::Mut, _), it) if it.is_plain() => {
                format!("{} &", self.gives(it))
            }
            (Type::Ref(Mutability::Mut, _), _) if !matches!(self.0.ty(ty), Ty::Mut(_)) => {
                format!("{} &", self.gives(ty))
            }
            (_, Type::Object(i) | Type::Slice(i)) if is_kept => {
                format!("const {} &", self.class(*i))
            }
            _ => self.gives(ty),
        }
    }

    /// What C gets for an argument of this name.
    fn passes(&self, ty: &Type, name: &str, is_kept: bool) -> Vec<String> {
        let is_optional = ty.some() != ty && !ty.is_plain();
        vec![match (ty.base(), self.0.ty(ty)) {
            (Type::Closure(it), _) => {
                let data = format!("const_cast<void *>(static_cast<const void *>(&{name}))");
                return vec![self.trampoline(it), data];
            }
            (it, _) if it.is_plain() && matches!(ty, Type::Ref(Mutability::Mut, _)) => {
                format!("&{name}")
            }
            (_, Ty::Handle { .. }) if is_optional => format!("{name} ? {name}->c_raw() : nullptr"),
            (_, Ty::Handle { .. }) => format!("{name}.c_raw()"),
            (_, Ty::Ref(_)) if is_kept => format!("{name}.c_raw()"),
            (_, it @ Ty::Ref(_)) if is_optional => {
                let c = self.c(&it);
                format!("{name} ? {c}(*{name}) : {c}{{}}")
            }
            _ => name.to_string(),
        }]
    }

    /// What Rust gave, in the C variable of this name.
    fn lifts(&self, ty: &Type, name: &str) -> String {
        let is_optional = ty.some() != ty && !ty.is_plain();
        let it = self.gives(ty.some());
        match self.0.ty(ty) {
            Ty::Handle { .. } if is_optional => {
                format!("{name} ? ::std::optional({it}({name})) : ::std::nullopt")
            }
            Ty::Ref(_) | Ty::Mut(_) if is_optional => {
                let is_there = plant!("ptr", "cpp-empty-none" => "len");
                format!("{name}.{is_there} ? ::std::optional({it}({name})) : ::std::nullopt")
            }
            Ty::Handle { object, .. } if plant!(false, "cpp-silent-copy" => self.0.object(object).contains("boundary_Bytes")) =>
            {
                let c = self.0.object(object);
                format!("{it}(::{c}_clone(::{c}_as_ref({name}, nullptr), nullptr))")
            }
            Ty::Handle { .. } | Ty::Ref(_) | Ty::Mut(_) => format!("{it}({name})"),
            _ => name.to_string(),
        }
    }

    /// The C function that calls a callback, which its data points at.
    fn trampoline(&self, closure: &Closure) -> String {
        let Ty::Fn(types, ret) = self.0.ty(&Type::Closure(Box::new(closure.clone()))) else {
            return String::new();
        };
        let ret = self.c(&ret);
        let params: Vec<String> = (types.iter().enumerate())
            .map(|(n, it)| format!(", {}", declare(it, &format!("c_{n}"), self.0)))
            .collect();
        let args: Vec<String> = (closure.params.iter().enumerate())
            .map(|(n, it)| self.lifts(it, &format!("c_{n}")))
            .collect();
        let call = format!(
            "(*static_cast<const {} *>(c_data))({})",
            self.callback(closure),
            args.join(", ")
        );
        // Rust owns the handle that it gets.
        let release = plant!("c_release", "cpp-given-kept" => "c_raw");
        let gives = |ty: &Type, it: &str| match ty.some() {
            Type::Object(_) if ty.some() == ty => format!("{it}.{release}()"),
            Type::Object(_) => format!("{it} ? {it}->{release}() : nullptr"),
            _ => it.to_string(),
        };
        let body = match &closure.err {
            None if closure.ok == Type::Unit => format!("{call};"),
            None => format!(
                "auto c_it = {call};\n\t\treturn {};",
                gives(&closure.ok, "c_it")
            ),
            Some(err) => {
                let first = closure.params.len();
                let second = first + usize::from(closure.ok != Type::Unit);
                let set = |ty: &Type, at: usize, it: &str| match ty {
                    Type::Unit => String::new(),
                    ty => format!("*c_{at} = {};", gives(ty, it)),
                };
                format!(
                    "auto c_it = {call};\n\t\tif (c_it) {{ {} }} else {{ {} }}\n\t\treturn c_it.has_value();",
                    set(&closure.ok, first, "(*c_it)"),
                    set(err, second, "c_it.error()")
                )
            }
        };
        format!(
            "[](void *c_data{}) noexcept -> {ret} {{\n\t\t{body}\n\t}}",
            params.concat()
        )
    }
}

struct Writer<'a> {
    cpp: Cpp<'a>,
    /// All declarations, and the inline definitions of those that aren't defined at once.
    declared: String,
    defined: String,
}

impl<'a> Writer<'a> {
    fn write(abi: &'a Abi<'a>) -> Self {
        let api = abi.api;
        let mut it = Self {
            cpp: Cpp(abi),
            declared: format!("namespace {} {{\n\n", abi.prefix),
            defined: String::new(),
        };
        let bare: Vec<String> = (0..api.objects.len())
            .map(|i| it.cpp.bare(&abi.object(i)))
            .collect();
        for (object, class) in api.objects.iter().zip(&bare) {
            it.declared += &format!("class {class};\nstruct {class}_ref;\n");
            if object.form.is_bytes() {
                it.declared += &format!("struct {class}_mut;\n");
            }
        }
        for (i, class) in bare.iter().enumerate() {
            it.class(i, class);
        }
        for (owner, function) in api.all() {
            if it.cpp.place(function, owner.as_ref()) == Place::Namespace
                && !matches!(function.access, Access::Eq | Access::Hash)
            {
                it.function(function, owner.as_ref());
            }
        }
        it.declared += &format!("}} // namespace {}\n", abi.prefix);
        for (owner, function) in api.all() {
            it.compared(function, owner.as_ref());
        }
        it
    }

    fn class(&mut self, i: usize, class: &str) {
        let abi = self.cpp.0;
        let object = &abi.api.objects[i];
        let c = format!("::{}", abi.object(i));
        let owner = Type::Object(i);
        self.declared += &format!(
            "\n{}struct {class}_ref : {c}_ref {{\n\texplicit {class}_ref(const {c}_ref &raw) noexcept : {c}_ref(raw) {{}}\n",
            comment(&format!("A borrow of a `{class}`."), "")
        );
        let mut others = Vec::new();
        for it in &object.methods {
            match self.cpp.place(it, Some(&owner)) {
                _ if matches!(it.access, Access::Eq | Access::Hash) => {}
                Place::Ref(_) => self.function(it, Some(&owner)),
                _ => others.push(it),
            }
        }
        self.declared += "};\n\n";
        if object.form.is_bytes() {
            self.declared += &format!(
                "{}struct {class}_mut : {c}_mut {{\n\texplicit {class}_mut(const {c}_mut &raw) noexcept : {c}_mut(raw) {{}}\n}};\n\n",
                comment(
                    "`&mut [u8]`: a borrow whose bytes the caller may change, until it uses what lent it.",
                    ""
                )
            );
        }
        let docs = format!("{}\n\n{}", object.path.join("::"), object.docs);
        self.declared += &format!(
            "{}class {class} : public ::snek::handle<{c}, {c}_free> {{\npublic:\n\texplicit {class}({c} *c_raw) noexcept : \
             ::snek::handle<{c}, {c}_free>(c_raw) {{}}\n",
            comment(&docs, "")
        );
        for (own, sig) in abi.own(i) {
            self.own(i, class, own, sig.has_status());
        }
        for it in others {
            self.function(it, Some(&owner));
        }
        self.declared += "};\n";
    }

    /// The functions that an object has for its handle, but for the one that frees it.
    fn own(&mut self, i: usize, class: &str, own: Own, has_status: bool) {
        let abi = self.cpp.0;
        let c = format!("::{}", abi.object(i));
        let item = abi.api.objects[i].form.block();
        let item = item.map_or(String::new(), |it| self.cpp.gives(it));
        let status = if has_status { ", &c_status" } else { "" };
        let lend = |part: &str, give: &str| {
            let check = match has_status {
                true => format!(
                    "\n\t\t::snek_status c_status = 0;\n\t\tauto c_ok = {c}_{part}(this->c_raw(){status});\n\t\t{}\n\t\treturn {class}_{give}(c_ok);\n\t",
                    checked(abi, &format!("{class}::{part}"))
                ),
                false => format!(" return {class}_{give}({c}_{part}(this->c_raw())); "),
            };
            format!(
                "{class}_{give} {part}() {}{{{check}}}",
                if give == "ref" { "const " } else { "" }
            )
        };
        let (docs, text) = match own {
            Own::Free => return,
            Own::AsRef => ("A borrow of all of it.", lend("as_ref", "ref")),
            Own::AsMut => (
                "A borrow of all of it, whose bytes the caller may change until it uses this again.",
                lend("as_mut", "mut"),
            ),
            Own::View => (
                "A borrow of the caller's own, which nothing checks: it has to stay as it is for as long as anything borrows from it.",
                format!(
                    "static {class}_ref view(::std::span<const {item}> own) noexcept {{ return {class}_ref({c}_view(own.data(), own.size())); }}"
                ),
            ),
            Own::ViewMut => (
                "As `view`, for a function to change. Nothing else may use the bytes meanwhile.",
                format!(
                    "static {class}_mut view_mut(::std::span<{item}> own) noexcept {{ return {class}_mut({c}_view_mut(own.data(), own.size())); }}"
                ),
            ),
            Own::ViewText => (
                "A borrow of the caller's own text, if that is UTF-8. Nothing checks after that: it has to stay as it is for as long as anything borrows \
                 from it.",
                format!(
                    "static ::std::optional<{class}_ref> view(::std::string_view own) noexcept {{\n\t\t{c}_ref c_out;\n\t\treturn {c}_view(own.data(), \
                     own.size(), &c_out) ? ::std::optional({class}_ref(c_out)) : ::std::nullopt;\n\t}}"
                ),
            ),
        };
        self.declared += &comment(&format!("{docs} Copies and allocates nothing."), "\t");
        self.declared += &format!("\t{text}\n");
    }

    fn function(&mut self, function: &Function, owner: Option<&Type>) {
        let (cpp, abi) = (self.cpp, self.cpp.0);
        let place = cpp.place(function, owner);
        let is_kept = |arg| function.keeps() == Some(arg);
        let (mut params, mut args) = (Vec::new(), Vec::new());
        match place {
            Place::Ref(_) => args.push("*this".to_string()),
            Place::Class(_) => args.push("this->c_raw()".to_string()),
            Place::Static(_) => {}
            Place::Namespace => {
                if let (Some(receiver), Some(owner)) = (function.receiver, owner) {
                    let ty = receiver.of(abi.api, owner);
                    params.push(format!("{} self", cpp.takes(&ty, false)));
                    args.extend(cpp.passes(&ty, "self", false));
                }
            }
        }
        let first = args.len();
        for (n, it) in function.params.iter().enumerate() {
            let name = Cpp::apart(parameter(&it.name));
            let kept = is_kept(Arg::Param(n));
            let ty = cpp.takes(&it.ty, kept);
            let space = if ty.ends_with('&') { "" } else { " " };
            params.push(format!("{ty}{space}{name}"));
            args.extend(cpp.passes(&it.ty, &name, kept));
        }
        if plant!(false, "cpp-argument-swap" => matches!(&function.params[..], [one, other] if one.ty == other.ty))
        {
            args.swap(first, first + 1);
        }
        let oks = function.oks();
        let err = function.err.as_ref();
        let ret = cpp.result(oks, function.is_group(), err);
        let name = cpp.name(function, place);
        let (inside, before, after) = match place {
            Place::Namespace => (String::new(), "", ""),
            Place::Static(i) => (cpp.class(i), "static ", ""),
            Place::Ref(i) => (cpp.class(i) + "_ref", "", " const"),
            Place::Class(i) => {
                let after = match function.receiver {
                    Some(Receiver::Owned) => " &&",
                    Some(Receiver::Ref) => " const",
                    _ => "",
                };
                (cpp.class(i), "", after)
            }
        };
        let docs = [
            &*function.docs,
            &abi.api.notes(function, &parameter).join("\n"),
        ]
        .join("\n\n");
        let is_used = err.is_some() || function.slots().any(|it| it.0.some().is_object());
        let must_use = if is_used { "[[nodiscard]] " } else { "" };
        let (indent, scope) = match place {
            Place::Namespace => ("", format!("{}::", abi.prefix)),
            _ => ("\t", format!("{}::", &inside[2..])),
        };
        let params = params.join(", ");
        self.declared += &comment(&docs, indent);
        self.declared += &format!("{indent}{must_use}{before}{ret} {name}({params}){after};\n");
        if place == Place::Namespace {
            self.declared.push('\n');
        }

        let sig = abi.sig(function, owner);
        let is_alone = oks.len() == 1 && err.is_none() && !function.is_group();
        let mut body = String::new();
        let (mut lifted, mut failure) = (Vec::new(), "::std::monostate{}".to_string());
        if !is_alone {
            let names = (0..oks.len()).map(|n| format!("c_out{n}"));
            for (name, ty) in names
                .zip(oks)
                .chain(err.map(|it| ("c_err".to_string(), it)))
            {
                if *ty == Type::Unit {
                    continue;
                }
                body += &format!("\t{}{{}};\n", self.local(&abi.ty(ty), &name));
                args.push(format!("&{name}"));
                match &*name {
                    "c_err" => failure = cpp.lifts(ty, &name),
                    _ => lifted.push(cpp.lifts(ty, &name)),
                }
            }
        }
        if sig.has_status() {
            body = format!("\t::snek_status c_status = 0;\n{body}");
            args.push("&c_status".into());
        }
        let call = format!("::{}({})", sig.name, args.join(", "));
        body += &match sig.ret {
            Ty::Void => format!("\t{call};\n"),
            _ => format!("\tauto c_ok = {call};\n"),
        };
        if sig.has_status() {
            body += &format!("\t{}\n", checked(abi, &format!("{scope}{name}")));
        }
        if function.is_group() {
            body += "\tif (!c_ok) return ::std::nullopt;\n";
        } else if err.is_some() {
            body += &format!("\tif (!c_ok) return ::std::unexpected({failure});\n");
        }
        let whole = lifted.join(", ");
        body += &match (is_alone, oks.len()) {
            (true, _) if oks[0] == Type::Unit => String::new(),
            (true, _) => format!("\treturn {};\n", cpp.lifts(&oks[0], "c_ok")),
            (_, 1) if whole.is_empty() => "\treturn {};\n".into(),
            (_, 1) => format!("\treturn {whole};\n"),
            _ => {
                let types: Vec<String> = oks.iter().map(|it| cpp.gives(it)).collect();
                format!("\treturn ::std::tuple<{}>({whole});\n", types.join(", "))
            }
        };
        let place = if inside.is_empty() {
            format!("::{scope}")
        } else {
            format!("{inside}::")
        };
        self.defined +=
            &format!("inline auto {place}{name}({params}){after} -> {ret} {{\n{body}}}\n\n");
    }

    fn local(&self, ty: &Ty, name: &str) -> String {
        declare(ty, name, self.cpp.0)
    }

    /// The `==` and the `std::hash` of a type for which the library has them. An enumeration has C++'s own, and what owns a value
    /// compares as its borrow does, for which `snek/std.hpp` sees.
    fn compared(&mut self, function: &Function, owner: Option<&Type>) {
        let abi = self.cpp.0;
        let ty = match owner {
            Some(Type::Object(i)) => self.cpp.class(*i) + "_ref",
            Some(it) if !matches!(abi.ty(it), Ty::Enum(_)) => self.cpp.gives(it),
            _ => return,
        };
        let c = format!("::{}", abi.name(&function.path));
        let is_equal = function.access == Access::Eq;
        let (args, name) = match function.access {
            Access::Eq => ("one, other", "operator=="),
            Access::Hash => ("it", "std::hash"),
            _ => return,
        };
        let body = match abi.sig(function, owner).has_status() {
            true => format!(
                "::snek_status c_status = 0;\n\tauto c_ok = {c}({args}, &c_status);\n\t{}\n\treturn c_ok;",
                checked(abi, &format!("{}: {name}", &ty[2..]))
            ),
            false => format!("return {c}({args});"),
        };
        let docs = comment(&abi.api.notes(function, &parameter).join("\n"), "");
        let (before, head) = match (is_equal, owner) {
            // Found with the operands, wherever the call is.
            (true, Some(Type::Object(_))) => (
                format!("namespace {} {{\n", abi.prefix),
                "\n} // namespace\n",
            ),
            _ => (String::new(), "\n"),
        };
        self.declared += &match is_equal {
            true => format!(
                "\n{before}{docs}inline bool operator==(const {ty} &one, const {ty} &other) {{\n\t{body}\n}}{head}"
            ),
            false => format!(
                "\n{docs}template <>\nstruct std::hash<{ty}> {{\n\tsize_t operator()(const {ty} &it) const {{\n\t{body}\n\t}}\n}};\n"
            ),
        };
    }
}

/// Throws if a check of the call failed.
fn checked(abi: &Abi, call: &str) -> String {
    let lib = &abi.prefix;
    plant!(
        format!("::snek::detail::check(c_status, \"{call}\", ::{lib}_status_message, ::{lib}_status_holder);"),
        "cpp-status" => "(void)c_status;".to_string()
    )
}
