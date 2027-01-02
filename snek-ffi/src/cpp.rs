//! The C++ header of a library: classes over its C functions, for C++23 with exceptions. Nothing of it is proven: tests check it.
//!
//! Its namespace has the library's name, and an item's name in it is its C name without that. `_` follows a name that C++ can't
//! have.
//!
//! - A plain value uses C's own type, including the `int32_t` typedefs for enums. Its methods are functions of the namespace.
//! - An object is a class that owns its handle, with the methods that change it, take it or keep it borrowed.
//! - Its `_ref` is C's, with the methods that only borrow it.
//! - An `Option` of these is a `std::optional`, several values are a `std::tuple`, a `Result` is a `std::expected`, and a status
//!   that isn't 0 throws a `snek::error`.
//!
//! So nothing here copies a value: what C says of a call's costs goes for C++ too.

use crate::abi::{Abi, Own, Ty};
use crate::header::{alone, comment, declare};
use crate::ir::{Access, Arg, AsyncFunction, Closure, Form, Function, Mutability, Receiver, Type};
use crate::name::{escape, join, member, parameter};
use crate::package::{Files, Library};

#[cfg(test)]
mod test;

/// The headers of a library that C++ needs beside [`crate::files`].
pub fn files(library: &Library) -> Result<Files, String> {
    let abi = checked_abi(library)?;
    Ok(vec![
        (format!("include/{}.hpp", abi.prefix), header(&abi)),
        ("include/snek/std.hpp".into(), runtime()),
    ])
}

fn checked_abi(library: &Library) -> Result<Abi<'_>, String> {
    let abi = Abi::new(&library.api, &library.name)?;
    for (_, function) in abi.api.all() {
        for param in &function.params {
            let Type::Closure(closure) = param.ty.base() else {
                continue;
            };
            let fallback = closure.err.as_ref().unwrap_or(&closure.ok);
            if let Err(unconstructible) = check_callback_fallback(abi.api, fallback) {
                return Err(format!(
                    "{}: no valid C++ callback failure result for {unconstructible}",
                    function.path.join("::"),
                ));
            }
        }
    }
    Ok(abi)
}

/// Checks whether constructing the value used after a callback throws would materialize a value
/// that only the defining crate can construct or that C++ cannot fabricate safely. `first`
/// follows the same fallback shape below, with `None` for an option and `Err` for a result, so
/// neither of those inspects its skipped payload.
fn check_callback_fallback(api: &crate::ir::Api, ty: &Type) -> Result<(), String> {
    // Only a top-level bytes/string handle gets a constructor in the trampoline, and a top-level
    // Option<Object> falls back to nullptr.
    match ty {
        Type::Object(i) => {
            let object = &api.objects[*i];
            let has_ctor = (object.form.is_bytes()
                && object.methods.iter().any(|it| it.access == Access::Zeroed))
                || (object.form == Form::String
                    && object.methods.iter().any(|it| it.access == Access::Clone));
            if has_ctor {
                Ok(())
            } else {
                Err(object.path.join("::"))
            }
        }
        Type::Option(inner) if matches!(inner.as_ref(), Type::Object(_)) => Ok(()),
        _ => check_plain_fallback(api, ty),
    }
}

fn check_plain_fallback(api: &crate::ir::Api, ty: &Type) -> Result<(), String> {
    match ty {
        Type::Unit
        | Type::Bool
        | Type::Int(_)
        | Type::U128
        | Type::I128
        | Type::F32
        | Type::F64
        | Type::MaybeNanF32
        | Type::MaybeNanF64 => Ok(()),
        Type::Option(inner) => {
            if inner.is_plain() {
                Ok(())
            } else {
                Err(format!("Option<{}>", describe_type(api, inner)))
            }
        }
        Type::Result(ok, err) => {
            if !ok.is_plain() {
                return Err(format!("Result<{}, _>", describe_type(api, ok)));
            }
            check_plain_fallback(api, err)
        }
        Type::Tuple(all) => {
            for it in all {
                check_plain_fallback(api, it)?;
            }
            Ok(())
        }
        Type::Array(_, it) => check_plain_fallback(api, it),
        Type::Record(i) => {
            let record = &api.records[*i];
            if record.opaque.is_some() {
                return Err(record.path.join("::"));
            }
            for field in &record.fields {
                check_plain_fallback(api, &field.ty)?;
            }
            Ok(())
        }
        Type::Enum(i) => {
            let enumeration = &api.enums[*i];
            let Some(variant) = enumeration.variants.first() else {
                return Err(enumeration.path.join("::"));
            };
            for field in &variant.fields {
                check_plain_fallback(api, &field.ty)?;
            }
            Ok(())
        }
        Type::Object(i) => Err(api.objects[*i].path.join("::")),
        Type::Slice(i) => Err(format!("slice {}", api.objects[*i].path.join("::"))),
        Type::Ref(mutability, inner) => {
            let prefix = match mutability {
                Mutability::Not => "&",
                Mutability::Mut => "&mut ",
            };
            Err(format!("{prefix}{}", describe_type(api, inner)))
        }
        Type::Closure(_) => Err("closure".into()),
    }
}

fn describe_type(api: &crate::ir::Api, ty: &Type) -> String {
    match ty {
        Type::Unit => "()".into(),
        Type::Bool => "bool".into(),
        Type::Int(int) => int.rust().into(),
        Type::U128 => "u128".into(),
        Type::I128 => "i128".into(),
        Type::F32 => "f32".into(),
        Type::F64 => "f64".into(),
        Type::MaybeNanF32 => "MaybeNan<f32>".into(),
        Type::MaybeNanF64 => "MaybeNan<f64>".into(),
        Type::Array(n, it) => format!("[{}; {n}]", describe_type(api, it)),
        Type::Option(it) => format!("Option<{}>", describe_type(api, it)),
        Type::Result(ok, err) => format!(
            "Result<{}, {}>",
            describe_type(api, ok),
            describe_type(api, err)
        ),
        Type::Tuple(all) => {
            let parts: Vec<String> = all.iter().map(|it| describe_type(api, it)).collect();
            format!("({})", parts.join(", "))
        }
        Type::Record(i) => api.records[*i].path.join("::"),
        Type::Enum(i) => api.enums[*i].path.join("::"),
        Type::Object(i) => api.objects[*i].path.join("::"),
        Type::Slice(i) => format!("[{}]", api.objects[*i].path.join("::")),
        Type::Ref(mutability, it) => {
            let prefix = match mutability {
                Mutability::Not => "&",
                Mutability::Mut => "&mut ",
            };
            format!("{prefix}{}", describe_type(api, it))
        }
        Type::Closure(_) => "closure".into(),
    }
}

fn runtime() -> String {
    include_str!("../include/snek/std.hpp").to_string()
}

fn header(abi: &Abi) -> String {
    let Writer {
        declared, defined, ..
    } = Writer::write(abi);
    let library = &abi.prefix;
    let upper = library.to_uppercase();
    let contract = crate::header::contract_hash(abi);
    let crates = abi.api.crates.join(", ");
    format!(
        r#"/* Written by `snek ffi`: C++ over the C ABI of {crates}. Do not edit. It needs C++23, and exceptions.
 *
 * Rattle proved the 64-bit MIR of {crates} and its C entry points assuming the declared foreign contracts.
 * Drivers, the translation and the C++ bindings are only tested.
 *
 * A class owns a value that stays the library's, and frees it once. `T_ref` is a borrow of one, `&T`: x.as_ref() makes it, and functions
 * lend others. Copy it freely, but one of x.as_ref() must not outlive x. A function that takes a `T &&` moves the value out, and
 * leaves x empty. Each call checks what it gets, and one that Rust's borrow checker would refuse throws a `snek::error` and takes
 * nothing. Structs and enums whose names start with `{library}_` are plain values, and C's own.
 *
 * Only text and lists of numbers can be read in place, through a scoped hold or with_bytes. Nothing here converts or copies unless you call it: `T::view` borrows memory of C++'s, and `clone` copies.
 *
 * A function calls a `snek::callback` during the call only, and reports an exception as a snek::error after native cleanup. */

#ifndef {upper}_HPP
#define {upper}_HPP

#include "{library}.h"
#include "snek/std.hpp"
#include <cstdlib>

static_assert({upper}_CONTRACT == 0x{contract:016x}ULL, "C and C++ header ABI mismatch");
namespace snek::detail {{
inline const bool {library}_abi_checked = [] {{
    if (::{library}_contract() != {upper}_CONTRACT) ::std::abort();
    return true;
}}();
}}

{declared}
{defined}
#endif /* {upper}_HPP */
"#
    )
}

/// What the C++ header declares, without its docs or any definition, for a review to read.
pub fn outline(library: &Library) -> Result<String, String> {
    let abi = checked_abi(library)?;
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
            _ if matches!(self.0.ty(ty), Ty::Mut(_)) => format!("const {} &", self.gives(ty)),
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
                let data = format!("&c_invoke_{name}");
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
                format!(
                    "{name} ? ::std::optional(::snek::detail::factory::adopt<{it}>({name})) : ::std::nullopt"
                )
            }
            raw @ (Ty::Ref(_) | Ty::Mut(_)) if is_optional => {
                format!(
                    "{}_is_some({name}) ? ::std::optional({it}({name})) : ::std::nullopt",
                    self.c(&raw)
                )
            }
            Ty::Handle { .. } => format!("::snek::detail::factory::adopt<{it}>({name})"),
            Ty::Ref(_) | Ty::Mut(_) => format!("{it}({name})"),
            _ => name.to_string(),
        }
    }

    /// A plain value that the library takes for a `ty`, for a callback that has none to give. Zeros are one, but for an enum.
    fn first(&self, ty: &Type) -> String {
        let mut sets = String::new();
        self.settle(ty, "c_first", &mut sets);
        match sets.is_empty() {
            true => "{}".into(),
            false => format!(
                "[&] {{ {} c_first{{}}; {sets}return c_first; }}()",
                self.c(&self.0.ty(ty))
            ),
        }
    }

    /// Sets each enum that `place` has to its first variant, as the glue does of what it gives.
    fn settle(&self, ty: &Type, place: &str, sets: &mut String) {
        let api = self.0.api;
        match ty {
            Type::Enum(i) => {
                let first = &api.enums[*i].variants[0];
                let constant = self.0.constant(*i, &first.name);
                if api.enums[*i].is_bare() {
                    *sets += &format!("{place} = {constant}; ");
                    return;
                }
                *sets += &format!("{place}.tag = {constant}; ");
                for it in &first.fields {
                    let of = format!("{place}.{}.{}", member(&first.name), escape(&it.name));
                    self.settle(&it.ty, &of, sets);
                }
            }
            Type::Record(i) => {
                for it in &api.records[*i].fields {
                    self.settle(&it.ty, &format!("{place}.{}", escape(&it.name)), sets);
                }
            }
            Type::Tuple(all) => {
                for (n, it) in all.iter().enumerate() {
                    self.settle(it, &format!("{place}._{n}"), sets);
                }
            }
            Type::Array(count, it) => {
                for n in 0..*count {
                    self.settle(it, &format!("{place}.items[{n}]"), sets);
                }
            }
            Type::Result(_, err) => self.settle(err, &format!("{place}.error"), sets),
            _ => {}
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
        let call = format!("c_state.invoke({})", args.join(", "));
        let gives = |ty: &Type, it: &str| match ty.some() {
            Type::Object(i) => {
                let c = self.0.object(*i);
                let transfer =
                    |e: &str| format!("::snek::detail::transfer({e}, ::{c}_callback_check)");
                if ty.some() == ty {
                    transfer(it)
                } else {
                    format!("{it} ? {} : nullptr", transfer(&format!("*{it}")))
                }
            }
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
        // An infallible native callback must still produce a valid value so the
        // native stack can unwind normally. The wrapper discards its result.
        let empty = |ty: &Type| match ty {
            Type::Object(i) if self.0.api.objects[*i].form.is_bytes() => {
                format!("::{}_zeroed(0)", self.0.object(*i))
            }
            Type::Object(i) => {
                let c = self.0.object(*i);
                format!(
                    "[&] {{ ::{c}_ref text{{}}; ::{c} *copy = nullptr; [[maybe_unused]] const bool valid = ::{c}_view(\"\", 0, &text); [[maybe_unused]] const auto status = ::{c}_clone(text, &copy); return copy; }}()"
                )
            }
            ty => self.first(ty),
        };
        let fallback = match &closure.err {
            Some(Type::Unit) => "return false;".into(),
            Some(err) => {
                let n = closure.params.len() + usize::from(closure.ok != Type::Unit);
                format!("*c_{n} = {}; return false;", empty(err))
            }
            None if closure.ok == Type::Unit => "return;".into(),
            None => format!("return {};", empty(&closure.ok)),
        };
        format!(
            "[](void *c_data{}) noexcept -> {ret} {{\n\t\tauto &c_state = *static_cast<::snek::detail::invocation<{}> *>(c_data);\n\t\ttry {{ {body} }} catch (...) {{ c_state.failed(); {fallback} }}\n\t}}",
            params.concat(),
            self.callback(closure)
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
        for c in abi.returned().into_iter().map(|i| abi.object(i)) {
            it.declared = format!(
                "extern \"C\" ::snek_status {c}_callback_check(const {c} *);\n{}",
                it.declared
            );
        }
        if !api.async_functions.is_empty() {
            it.runtime();
        }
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
        for function in &api.async_functions {
            it.async_function(function);
        }
        it.declared += &format!("}} // namespace {}\n", abi.prefix);
        for (owner, function) in api.all() {
            it.compared(function, owner.as_ref());
        }
        it
    }

    fn runtime(&mut self) {
        let abi = self.cpp.0;
        let library = &abi.prefix;
        self.declared += &format!(
            "class task {{\n\t::{} *_raw;\npublic:\n\texplicit task(::{} *raw) noexcept : _raw(raw) {{}}\n\ttask(task &&other) noexcept : _raw(::std::exchange(other._raw, nullptr)) {{}}\n\ttask &operator=(task other) noexcept {{ ::std::swap(_raw, other._raw); return *this; }}\n\t~task() {{ if (_raw) ::{}_task_free(_raw); }}\n\tvoid cancel() noexcept {{ if (_raw) ::{}_task_cancel(_raw); }}\n\t::{} *c_release() noexcept {{ return ::std::exchange(_raw, nullptr); }}\n}};\n\n",
            abi.rt("task"),
            abi.rt("task"),
            library,
            library,
            abi.rt("task")
        );
        self.declared += &format!(
            "inline void set_dispatcher(::{}_dispatcher dispatcher, void *user_data) noexcept {{ ::{}_set_dispatcher(dispatcher, user_data); }}\ninline void shutdown() noexcept {{ ::{}_shutdown(); }}\ninline bool started() noexcept {{ return ::{}_started(); }}\n\n",
            library, library, library, library
        );
    }

    fn async_function(&mut self, async_function: &AsyncFunction) {
        let (cpp, abi) = (self.cpp, self.cpp.0);
        let function = &async_function.function;
        let sig = abi.async_sig(async_function);
        let name = cpp.bare(&sig.name);
        let callback = join(&sig.name, "callback");
        let mut params = Vec::new();
        let mut args = Vec::new();
        for param in &function.params {
            let parameter = Cpp::apart(parameter(&param.name));
            params.push(format!("{} {parameter}", cpp.takes(&param.ty, false)));
            args.extend(cpp.passes(&param.ty, &parameter, false));
        }
        params.push(format!("::{callback} callback"));
        params.push("void *user_data".into());
        args.push("callback".into());
        args.push("user_data".into());
        // A refused handle throws, as in the call itself.
        let (noexcept, body) = match sig.has_status {
            false => (
                " noexcept",
                format!(
                    "return ::{}::task(::{}({}));",
                    abi.prefix,
                    sig.name,
                    args.join(", ")
                ),
            ),
            true => (
                "",
                format!(
                    "::{} *c_ok = nullptr; auto c_status = ::{}({}, &c_ok); {} return ::{}::task(c_ok);",
                    abi.rt("task"),
                    sig.name,
                    args.join(", "),
                    checked(abi, &format!("{}::{name}", abi.prefix)),
                    abi.prefix
                ),
            ),
        };
        self.declared += &format!(
            "[[nodiscard]] inline task {name}({}){noexcept};\n",
            params.join(", ")
        );
        self.defined += &format!(
            "inline auto ::{}::{}({}){noexcept} -> ::{}::task {{ {body} }}\n\n",
            abi.prefix,
            name,
            params.join(", "),
            abi.prefix,
        );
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
        if object.form.is_sliced() {
            self.declared += &format!(
                "\t::std::size_t size() const noexcept {{ return {c}_ref_len(*this); }}\n"
            );
        }
        let lib = &abi.prefix;
        let hold = |suffix: &str, item: &str| {
            let mut text = format!(
                "\tusing guard = ::snek::hold_guard<{item}, ::{lib}_hold, ::{lib}_hold_release, ::{lib}_hold_ptr, ::{lib}_hold_len>;\n\t/** Keeps it open until the guard goes, to read it in place. */\n\tguard hold() const {{ return guard(static_cast<const {c}_{suffix} &>(*this), {c}_{suffix}_hold); }}\n"
            );
            if object.form.is_bytes() || object.form == Form::String {
                text += "\t/** Calls `body` with a `std::span` of them, which it must not keep. */\n\ttemplate <class F>\n\tdecltype(auto) with_bytes(F &&body) const {\n\t\tconst guard held = hold();\n\t\treturn ::std::invoke(::std::forward<F>(body), held.span());\n\t}\n";
            }
            text
        };
        if object.form == Form::String {
            self.declared += &hold("ref", "const char");
        } else if let Some(item) = object.form.block() {
            self.declared += &hold("ref", &format!("const {}", self.cpp.gives(item)));
        }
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
                "{}struct {class}_mut : {c}_mut {{\n\texplicit {class}_mut(const {c}_mut &raw) noexcept : {c}_mut(raw) {{}}\n\t{class}_mut(const {class}_mut &) = delete;\n\t{class}_mut &operator=(const {class}_mut &) = delete;\n\t{class}_mut({class}_mut &&other) noexcept : {c}_mut(::std::exchange(static_cast<{c}_mut &>(other), {{}})) {{}}\n\t{class}_mut &operator=({class}_mut &&other) noexcept {{ static_cast<{c}_mut &>(*this) = ::std::exchange(static_cast<{c}_mut &>(other), {{}}); return *this; }}\n\t::std::size_t size() const noexcept {{ return {c}_mut_len(*this); }}\n{guard}}};\n\n",
                comment(
                    "`&mut [u8]`: a borrow whose bytes the caller may change, until it uses what lent it.",
                    ""
                ),
                guard = hold("mut", "uint8_t")
            );
        }
        let docs = format!(
            "{}\n\n{}\n\n{}",
            object.path.join("::"),
            object.docs,
            alone(object)
        );
        self.declared += &format!(
            "{}class {class} : public ::snek::handle<{class}, {c}, {c}_free> {{\n\tfriend struct ::snek::detail::factory;\n\texplicit {class}({c} *c_raw) noexcept : \
             ::snek::handle<{class}, {c}, {c}_free>(c_raw) {{}}\npublic:\n",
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
        let lend = |part: &str, give: &str| {
            let check = match has_status {
                true => format!(
                    "\n\t\t{c}_{give} c_ok{{}};\n\t\tauto c_status = {c}_{part}(this->c_raw(), &c_ok);\n\t\t{}\n\t\treturn {class}_{give}(c_ok);\n\t",
                    checked(abi, &format!("{class}::{part}"))
                ),
                false => format!(" return {class}_{give}({c}_{part}(this->c_raw())); "),
            };
            format!(
                "{class}_{give} {part}() {qualifier}& SNEK_LIFETIMEBOUND {{{check}}}\n\t{class}_{give} {part}() {qualifier}&& = delete;",
                qualifier = if give == "ref" { "const " } else { "" }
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
                    "static {class}_ref view(::std::span<const {item}> own) noexcept {{ return {class}_ref({c}_view(own.data(), own.size())); }}\n\ttemplate<class R> requires (::std::ranges::range<R> && !::std::ranges::borrowed_range<R>) static {class}_ref view(R &&) = delete;"
                ),
            ),
            Own::ViewMut => (
                "As `view`, for a function to change. Nothing else may use the bytes meanwhile.",
                format!(
                    "static {class}_mut view_mut(::std::span<{item}> own) noexcept {{ return {class}_mut({c}_view_mut(own.data(), own.size())); }}\n\ttemplate<class R> requires (::std::ranges::range<R> && !::std::ranges::borrowed_range<R>) static {class}_mut view_mut(R &&) = delete;"
                ),
            ),
            Own::ViewText => (
                "A borrow of the caller's own text, if that is UTF-8. Nothing checks after that: it has to stay as it is for as long as anything borrows \
                 from it.",
                format!(
                    "static ::std::optional<{class}_ref> view(::std::string_view own) noexcept {{\n\t\t{c}_ref c_out;\n\t\treturn {c}_view(own.data(), \
                     own.size(), &c_out) ? ::std::optional({class}_ref(c_out)) : ::std::nullopt;\n\t}}\n\ttemplate<class R> requires (::std::ranges::range<R> && !::std::ranges::borrowed_range<R>) static ::std::optional<{class}_ref> view(R &&) = delete;"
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
        for (n, it) in function.params.iter().enumerate() {
            let name = Cpp::apart(parameter(&it.name));
            let kept = is_kept(Arg::Param(n));
            let ty = cpp.takes(&it.ty, kept);
            let space = if ty.ends_with('&') { "" } else { " " };
            params.push(format!("{ty}{space}{name}"));
            args.extend(cpp.passes(&it.ty, &name, kept));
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
        let mut callbacks = Vec::new();
        for param in &function.params {
            if let Type::Closure(closure) = param.ty.base() {
                let id = Cpp::apart(parameter(&param.name));
                body += &format!(
                    "\t::snek::detail::invocation<{}> c_invoke_{id}{{{id}}};\n",
                    cpp.callback(closure)
                );
                callbacks.push(id);
            }
        }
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
        if sig.has_status() && *sig.value() != Ty::Void {
            body += &format!("\t{}{{}};\n", self.local(sig.value(), "c_ok"));
            args.push("&c_ok".into());
        }
        let call = format!("::{}({})", sig.name, args.join(", "));
        body += &match sig.ret {
            Ty::Status => format!("\tauto c_status = {call};\n"),
            Ty::Void => format!("\t{call};\n"),
            _ => format!("\tauto c_ok = {call};\n"),
        };
        if sig.has_status() {
            body += &format!("\t{}\n", checked(abi, &format!("{scope}{name}")));
        }
        for id in callbacks {
            body += &format!("\tif (c_invoke_{id}.status) {{\n");
            for (n, ty) in oks.iter().enumerate() {
                if let Type::Object(i) = ty.some() {
                    let slot = if is_alone {
                        "c_ok".into()
                    } else {
                        format!("c_out{n}")
                    };
                    body += &format!("\t\t::{}_free({slot});\n", abi.object(*i));
                }
            }
            if let Some(Type::Object(i)) = err.map(Type::some) {
                body += &format!("\t\t::{}_free(c_err);\n", abi.object(*i));
            }
            body += &format!(
                "\t\tthrow ::snek::error(c_invoke_{id}.status, \"{scope}{name}: callback failed\");\n\t}}\n"
            );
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

    /// The `==` and the `std::hash` of a type for which the library has them. An enumeration uses those of `int32_t`, and what owns a value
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
        let sig = abi.sig(function, owner);
        let local = self.local(sig.value(), "c_ok");
        let body = match sig.has_status() {
            true => format!(
                "{local}{{}};\n\tauto c_status = {c}({args}, &c_ok);\n\t{}\n\treturn c_ok;",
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
    format!("::snek::detail::check(c_status, \"{call}\", ::{lib}_status_message);")
}
