//! The C++ header of a library: classes over its C header, for C++23 with exceptions. A port of rust2's, for what an [`Abi`] has.
//! Nothing of it is proven: tests check it.
//!
//! Its namespace has the library's name, and an item's name in it is its C name without that. `_` follows a name that C++ can't
//! have, or that something else in its class has.
//!
//! - An object is a class that owns its handle. Its methods call the plain C functions, so what they lend is a copy.
//! - `snek::ref<T>` and `snek::ref_mut<T>` are checked borrows of it, whose methods call the `_ref` twins and copy nothing.
//! - A function whose receiver isn't lent calls its twin, whose parameters take views and objects too. If that returns a borrow,
//!   an overload of the plain function returns a copy, unless the borrow is `'static`.
//! - A record is a struct, an enum without fields an `enum class`, and one with fields a `std::variant` of a struct for each.
//! - A `Result` is a `std::expected`, and a status that isn't 0 throws a `snek::error`.
//!
//! The `_homed` twins are left out, as a C++ thread stays put.

use crate::abi::{Abi, Back, Export, Lent, Sig, Twin, Ty};
use crate::header::{comment, decl};
use crate::ir::{
    Arg, Closure, Collection, Field, Function, Int, Mutability, Param, Receiver, Type, Variant,
};
use crate::name::{escape, join, member, parameter, single};
use crate::package::{Files, Library};
use rattle_ir::plant;
use std::collections::BTreeSet;

#[cfg(test)]
mod test;

type Result<T> = std::result::Result<T, String>;

/// The headers of a library that C++ needs beside [`crate::files`].
pub fn files(library: &Library) -> Result<Files> {
    let abi = Abi::new(&library.api, &library.name)?;
    Ok(vec![
        (format!("include/{}.hpp", abi.prefix), header(&abi)?),
        ("include/snek/std.hpp".into(), runtime()),
    ])
}

fn runtime() -> String {
    const STD: &str = include_str!("../../snek-std/include/snek/std.hpp");
    let std = plant!(
        STD.to_string(),
        "cpp-given-stays" => STD.replace("::std::exchange(raw_, {})", "raw_")
    );
    plant!(
        std,
        "cpp-empty-null" => STD.replace("return ptr != nullptr ? ptr :", "return true ? ptr :")
    )
}

fn header(abi: &Abi) -> Result<String> {
    let Writer {
        declared, defined, ..
    } = Writer::write(abi)?;
    let library = &abi.prefix;
    let upper = library.to_uppercase();
    let crates = abi.api.crates.join(", ");
    Ok(format!(
        r#"/* Written by `snek ffi`: C++ over the C ABI of {crates}. Do not edit. It needs C++23, and exceptions.
 *
 * Rattle proved the MIR of {crates}. The Rust made of it, this header and all under it are only tested.
 *
 * An object's methods return copies of what Rust lends, and those of `snek::ref` and `snek::ref_mut` checked borrows. A call that
 * Rust's borrow checker would refuse throws a `snek::error`. Rust calls a `snek::callback` during the call only, and if that
 * throws, the program ends. */

#ifndef {upper}_HPP
#define {upper}_HPP

#include "{library}.h"
#include "snek/std.hpp"

{declared}
{defined}
#endif /* {upper}_HPP */
"#
    ))
}

/// What the C++ header declares, without its docs or any definition, for a review to read.
pub fn outline(library: &Library) -> Result<String> {
    let abi = Abi::new(&library.api, &library.name)?;
    let declared = Writer::write(&abi)?.declared;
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

/// How C++ names what a library exports, which the header and what tests it agree on.
pub struct Names<'a> {
    abi: &'a Abi<'a>,
}

/// The C++ names of a type's members.
pub struct Members {
    pub debug: String,
    /// Those of its methods, in order.
    pub methods: Vec<String>,
}

impl<'a> Names<'a> {
    pub fn new(abi: &'a Abi<'a>) -> Self {
        Self { abi }
    }

    /// A C name without the library's.
    fn bare(&self, c: &str) -> String {
        escape(&c[self.abi.prefix.len() + 1..])
    }

    fn inside(&self, name: &str) -> String {
        format!("::{}::{name}", self.abi.prefix)
    }

    /// A record's, an enum's or an object's name in the namespace.
    pub fn class(&self, ty: &Type) -> String {
        match ty {
            Type::Record(i) => self.bare(&self.abi.record(*i)),
            Type::Enum(i) => self.bare(&self.abi.enumeration(*i)),
            Type::Object(i) => self.bare(&self.abi.object(*i)),
            _ => String::new(),
        }
    }

    /// The name of the struct of a variant's fields.
    pub fn payload(&self, i: usize, variant: &Variant) -> String {
        self.bare(&self.abi.payload(i, &variant.name))
    }

    /// The name of a function that isn't in a class.
    pub fn free(&self, function: &Function) -> String {
        escape(&single(&function.path[1..].join("_")))
    }

    /// The name of the function that shows an enum without fields as text.
    pub fn debug(&self, i: usize) -> String {
        self.bare(&join(&self.abi.enumeration(i), "debug"))
    }

    pub fn members(&self, ty: &Type) -> Members {
        let api = self.abi.api;
        let strings = |all: &[&str]| all.iter().map(|it| it.to_string()).collect::<Vec<_>>();
        let (own, methods) = match ty {
            Type::Record(i) => {
                let it = &api.records[*i];
                let own = match it.opaque {
                    Some(_) => strings(&["raw"]),
                    None => it.fields.iter().map(|it| escape(&it.name)).collect(),
                };
                (own, &it.methods)
            }
            Type::Enum(i) => {
                const VARIANT: [&str; 6] = [
                    "emplace",
                    "index",
                    "swap",
                    "valueless_by_exception",
                    "variant",
                    "visit",
                ];
                (strings(&VARIANT), &api.enums[*i].methods)
            }
            Type::Object(i) => (
                strings(&["raw", "drop", "clone", "as_ref", "as_mut"]),
                &api.objects[*i].methods,
            ),
            _ => {
                return Members {
                    debug: String::new(),
                    methods: Vec::new(),
                };
            }
        };
        let mut taken = own;
        taken.push(self.class(ty));
        let apart = |name: &str, taken: &[String]| {
            let mut name = escape(name);
            while taken.contains(&name) {
                name.push('_');
            }
            name
        };
        let debug = apart("debug", &taken);
        taken.push(debug.clone());
        Members {
            debug,
            methods: methods.iter().map(|it| apart(it.name(), &taken)).collect(),
        }
    }

    /// The type of a value that C++ owns.
    pub fn owned(&self, ty: &Type) -> String {
        match ty {
            // Only an `Option` or a `Result` holds one.
            Type::Unit => "::std::monostate".into(),
            Type::Bool => "bool".into(),
            Type::Int(it) => int(*it).into(),
            Type::U128 => "::snek::u128".into(),
            Type::I128 => "::snek::i128".into(),
            Type::F32 => "float".into(),
            Type::F64 => "double".into(),
            Type::Str | Type::String => "::snek::text".into(),
            Type::Slice | Type::Vec => "::snek::bytes".into(),
            Type::Array(n) => format!("::std::array<::std::uint8_t, {n}>"),
            Type::List(Collection::Array(n), it) => {
                format!("::std::array<{}, {n}>", self.owned(it))
            }
            Type::List(_, it) => format!("::std::vector<{}>", self.owned(it)),
            Type::Option(it) => format!("::std::optional<{}>", self.owned(it)),
            Type::Result(ok, err) => self.expected(self.nothing(ok), self.owned(err)),
            Type::Ref(_, it) => self.owned(it),
            Type::Record(_) | Type::Enum(_) | Type::Object(_) => self.inside(&self.class(ty)),
            Type::Closure(it) => format!("::snek::callback<{}>", self.signature(it)),
            Type::Tuple(all) => {
                let all: Vec<String> = all.iter().map(|it| self.owned(it)).collect();
                format!("::std::tuple<{}>", all.join(", "))
            }
        }
    }

    fn expected(&self, ok: String, err: String) -> String {
        format!("::std::expected<{ok}, {err}>")
    }

    /// As [`Self::owned`], but `()` is no value.
    fn nothing(&self, ty: &Type) -> String {
        match ty {
            Type::Unit => "void".into(),
            ty => self.owned(ty),
        }
    }

    fn signature(&self, closure: &Closure) -> String {
        let params: Vec<String> = closure.params.iter().map(|it| self.lent(it)).collect();
        format!("{}({})", self.returns(closure), params.join(", "))
    }

    /// What a callback returns.
    pub fn returns(&self, closure: &Closure) -> String {
        let ok = self.nothing(&closure.ok);
        match &closure.err {
            Some(err) => self.expected(ok, self.owned(err)),
            None => ok,
        }
    }

    /// What a callback takes.
    fn lent(&self, ty: &Type) -> String {
        match ty {
            Type::Ref(_, it) if Abi::is_buf(it) => view(it).into(),
            ty => self.owned(ty),
        }
    }
}

/// Whether a function whose receiver isn't lent has an overload for its plain form, which copies what the twin lends. A parameter
/// has to tell the two apart: one that takes views as well as borrows can't.
pub fn overloads(abi: &Abi, function: &Function, twin: &Twin) -> bool {
    let is_told = |(n, it): (usize, &Option<Lent>)| it.is_some() && !abi.api.call_view(function, n);
    twin.receiver.is_none()
        && twin.returns.iter().any(Option::is_some)
        && twin.params.iter().enumerate().any(is_told)
}

/// What a call does to lower an argument.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Cost {
    Nothing,
    /// It may throw, so it goes before all that gives something up.
    Throws,
    /// It gives a buffer to Rust.
    Gives,
}

struct Writer<'a> {
    abi: &'a Abi<'a>,
    names: Names<'a>,
    declared: String,
    defined: String,
    /// The structs declared so far, so that each comes after what it holds.
    done: BTreeSet<String>,
    /// Every name in the namespace.
    all: BTreeSet<String>,
}

/// Where a function is.
#[derive(Clone, Copy)]
enum Place<'t> {
    /// In its type's own class, by this name.
    Class(&'t Type, &'t str),
    /// In a checked borrow's.
    Borrow(&'t Type, &'t str),
    /// In the namespace. A method takes its type's value first.
    Free(Option<&'t Type>),
}

impl<'a> Writer<'a> {
    fn write(abi: &'a Abi<'a>) -> Result<Self> {
        let mut it = Self {
            abi,
            names: Names::new(abi),
            declared: String::new(),
            defined: String::new(),
            done: BTreeSet::new(),
            all: BTreeSet::new(),
        };
        it.all()?;
        Ok(it)
    }

    fn declare(&mut self, line: impl AsRef<str>) {
        self.declared.push_str(line.as_ref());
        self.declared.push('\n');
    }

    fn define(&mut self, text: impl AsRef<str>) {
        self.defined.push_str(text.as_ref());
        self.defined.push('\n');
    }

    fn claim(&mut self, name: &str) -> Result<()> {
        match self.all.insert(name.to_string()) {
            true => Ok(()),
            false => Err(format!("two items would both be `{name}` in C++")),
        }
    }

    fn all(&mut self) -> Result<()> {
        let abi = self.abi;
        let api = abi.api;
        let library = abi.prefix.clone();
        self.claim("detail")?;
        let records = (0..api.records.len()).map(Type::Record);
        let enums = (0..api.enums.len()).map(Type::Enum);
        let objects: Vec<Type> = (0..api.objects.len()).map(Type::Object).collect();
        let values: Vec<Type> = records.chain(enums).collect();

        self.declare(format!("namespace {library} {{\n"));
        for ty in objects.iter().chain(&values) {
            let name = self.names.class(ty);
            self.claim(&name)?;
            match ty {
                Type::Enum(i) if api.enums[*i].plain() => self.plain_enum(*i)?,
                Type::Enum(i) => {
                    for it in &api.enums[*i].variants {
                        let payload = self.names.payload(*i, it);
                        self.claim(&payload)?;
                    }
                    self.declare(format!("struct {name};"));
                }
                Type::Record(i) if api.records[*i].opaque.is_none() => {
                    self.declare(format!("struct {name};"));
                }
                _ => self.declare(format!("class {name};")),
            }
        }
        self.declare(format!("\n}} // namespace {library}\n"));

        let is_refable = |ty: &&Type| matches!(ty, Type::Object(i) if abi.refable(*i));
        let refable: Vec<&Type> = objects.iter().filter(is_refable).collect();
        if !refable.is_empty() {
            self.declare("namespace snek {\n");
            for ty in &refable {
                let name = self.names.owned(ty);
                self.declare(format!(
                    "template <>\nclass ref<{name}>;\ntemplate <>\nclass ref_mut<{name}>;"
                ));
            }
            self.declare("\n} // namespace snek\n");
        }

        self.conversions(&values);
        self.declare(format!("namespace {library} {{\n"));
        for ty in &objects {
            self.object(ty)?;
        }
        for ty in &values {
            self.value(ty)?;
        }
        self.runtime();
        for (i, it) in api.enums.iter().enumerate().filter(|(_, it)| it.plain()) {
            if it.traits.debug {
                let name = self.names.debug(i);
                self.claim(&name)?;
                self.debug(&Type::Enum(i), &name);
            }
            for method in &it.methods {
                let name = self.names.free(method);
                self.claim(&name)?;
                self.function(method, Place::Free(Some(&Type::Enum(i))))?;
            }
        }
        for it in &api.functions {
            let name = self.names.free(it);
            self.claim(&name)?;
            self.function(it, Place::Free(None))?;
        }
        self.declare(format!("}} // namespace {library}\n"));
        if !refable.is_empty() {
            self.declare("namespace snek {\n");
            for ty in refable {
                self.borrow(ty)?;
            }
            self.declare("} // namespace snek");
        }
        Ok(())
    }

    /// What every library has for buffers, by the names that C has.
    fn runtime(&mut self) {
        let library = self.abi.prefix.clone();
        self.declare(
            "/** A copy of these bytes, or of this text, in a buffer of this library's. */
[[nodiscard]] ::snek::bytes buf_copy(::std::span<const ::std::uint8_t> from);
[[nodiscard]] ::snek::text buf_copy(::std::string_view from);

/** A checked borrow of a buffer, which has to be of this library, or the program ends: `buf_copy` makes one. */
[[nodiscard]] ::snek::ref<::snek::bytes> buf_as_ref(const ::snek::bytes &from);
[[nodiscard]] ::snek::ref<::snek::text> str_as_ref(const ::snek::text &from);

/** A copy of what a checked borrow leads to. */
[[nodiscard]] ::snek::bytes ref_bytes(::snek::ref<::snek::bytes> from);
[[nodiscard]] ::snek::text ref_bytes(::snek::ref<::snek::text> from);
",
        );
        self.define(format!(
            r#"inline ::snek::bytes {library}::buf_copy(::std::span<const ::std::uint8_t> from) {{
	return ::snek::bytes::adopt(::{library}_buf_copy(::snek::detail::lower(from)));
}}

inline ::snek::text {library}::buf_copy(::std::string_view from) {{
	return ::snek::text::adopt(::{library}_buf_copy(::snek::detail::lower(from)));
}}

inline ::snek::ref<::snek::bytes> {library}::buf_as_ref(const ::snek::bytes &from) {{
	return ::snek::ref<::snek::bytes>(::{library}_buf_as_ref(from.raw()));
}}

inline ::snek::ref<::snek::text> {library}::str_as_ref(const ::snek::text &from) {{
	return ::snek::ref<::snek::text>(::{library}_str_as_ref(from.raw()));
}}

inline ::snek::bytes {library}::ref_bytes(::snek::ref<::snek::bytes> from) {{
	::snek_status c_status = 0;
	auto c_out = ::{library}_ref_bytes(from.raw(), &c_status);
	{library}::detail::check(c_status, "{library}::ref_bytes");
	return ::snek::bytes::adopt(c_out);
}}

inline ::snek::text {library}::ref_bytes(::snek::ref<::snek::text> from) {{
	return ::snek::text::adopt(ref_bytes(::snek::ref<::snek::bytes>(from)).give());
}}
"#
        ));
    }

    // ---- Values to C

    /// The C value of the C++ value `e`, which keeps what that points at.
    fn lower(&self, ty: &Type, e: &str) -> String {
        let abi = self.abi;
        match ty {
            Type::Unit | Type::Bool | Type::Int(_) | Type::F32 | Type::F64 => e.into(),
            Type::U128 | Type::I128 => format!("::snek::detail::lower({e})"),
            ty if Abi::is_buf(ty) => format!("::snek::detail::lower({e})"),
            Type::Array(n) => format!("::snek::detail::lower_array<::{}>({e})", abi.array(*n)),
            Type::List(_, item) => {
                let c = abi.list(item);
                if matches!(**item, Type::Int(_) | Type::F32 | Type::F64) {
                    return format!("::snek::detail::block<::{c}>({e})");
                }
                let it = format!("it{}", lists(item));
                format!(
                    "c_arena.list<::{c}>({e}, [&](const auto &{it}) {{ return {}; }})",
                    self.lower(item, &it)
                )
            }
            Type::Option(inner) => {
                let value = self.lower(inner, &format!("(*{e})"));
                match (inner.base(), Abi::nullable(inner)) {
                    (Type::Object(_), _) => format!("({e} ? {value} : nullptr)"),
                    (Type::List(_, item), _) => {
                        let c = abi.list(item);
                        format!("({e} ? {value} : ::{c}{{}})")
                    }
                    (_, true) => format!("({e} ? {value} : ::snek_buf{{}})"),
                    (Type::Unit, _) => format!("::{}{{{e}.has_value()}}", abi.option(inner)),
                    (_, false) => {
                        let c = abi.option(inner);
                        format!("({e} ? ::{c}{{true, {value}}} : ::{c}{{}})")
                    }
                }
            }
            Type::Result(ok, err) => {
                let c = abi.result(ok, err);
                let side = |is_ok: bool| {
                    let mut fields = vec![is_ok.to_string()];
                    let sides = [
                        (ok, true, format!("(*{e})")),
                        (err, false, format!("{e}.error()")),
                    ];
                    for (ty, side, value) in sides {
                        if **ty != Type::Unit {
                            fields.push(match side == is_ok {
                                true => self.lower(ty, &value),
                                false => "{}".into(),
                            });
                        }
                    }
                    format!("::{c}{{{}}}", fields.join(", "))
                };
                format!("({e}.has_value() ? {} : {})", side(true), side(false))
            }
            Type::Ref(_, inner) => self.lower(inner, e),
            Type::Tuple(all) => {
                let fields: Vec<String> = (all.iter().enumerate())
                    .map(|(n, it)| self.lower(it, &format!("::std::get<{n}>({e})")))
                    .collect();
                format!("::{}{{{}}}", abi.tuple(all), fields.join(", "))
            }
            Type::Record(i) if abi.api.records[*i].opaque.is_some() => format!("{e}.raw()"),
            Type::Enum(i) if abi.api.enums[*i].plain() => {
                format!("static_cast<::{}>({e})", abi.enumeration(*i))
            }
            Type::Record(_) | Type::Enum(_) => {
                format!("::{}::detail::lower({e}, c_arena)", abi.prefix)
            }
            Type::Object(_) => format!("{e}.raw()"),
            _ => e.into(),
        }
    }

    /// The C++ value of the C value `e`, named by a variable. `takes` says whether C++ takes over what that owns.
    fn lift(&self, ty: &Type, e: &str, takes: &str) -> String {
        let abi = self.abi;
        let cpp = self.names.owned(ty);
        match ty {
            Type::Bool | Type::Int(_) | Type::F32 | Type::F64 => e.into(),
            Type::Unit => format!("{cpp}{{}}"),
            Type::U128 | Type::I128 => format!("::snek::detail::lift<{cpp}>({e})"),
            ty if Abi::is_buf(ty) => {
                format!("::snek::detail::lift<{}>({e}, {takes})", char_of(ty))
            }
            Type::Array(n) => format!("::snek::detail::lift_array<{n}>({e})"),
            Type::List(collection, item) => {
                let free = plant!(
                    format!("&::{}", join(&abi.list(item), "free")),
                    "cpp-free-items" => format!("+[](::{}) {{}}", abi.list(item))
                );
                let it = format!("c{}", lists(item));
                let each = self.lift(item, &it, takes);
                let item = self.names.owned(item);
                let to = match collection {
                    Collection::Array(n) => format!("lift_items<{item}, {n}>"),
                    _ => format!("lift_list<{item}>"),
                };
                format!(
                    "::snek::detail::{to}({e}, {takes}, {free}, [&](const auto &{it}) {{ return {each}; }})"
                )
            }
            Type::Option(inner) => {
                let (is_some, value) = match inner.base() {
                    Type::Object(_) => (e.to_string(), e.to_string()),
                    base if Abi::nullable(base) => (format!("{e}.ptr"), e.to_string()),
                    _ => (format!("{e}.some"), format!("{e}.value")),
                };
                format!(
                    "({is_some} ? {cpp}(::std::in_place, {}) : {cpp}())",
                    self.lift(inner, &value, takes)
                )
            }
            Type::Result(ok, err) => {
                let [value, error] = [(ok, "value"), (err, "error")]
                    .map(|(ty, field)| self.lift(ty, &format!("{e}.{field}"), takes));
                expected(&cpp, &format!("{e}.ok"), ok, &value, &error)
            }
            Type::Ref(_, inner) => self.lift(inner, e, takes),
            Type::Tuple(all) => {
                let all: Vec<String> = (all.iter().enumerate())
                    .map(|(n, it)| self.lift(it, &format!("{e}._{n}"), takes))
                    .collect();
                format!("{cpp}({})", all.join(", "))
            }
            Type::Enum(i) if abi.api.enums[*i].plain() => format!("static_cast<{cpp}>({e})"),
            Type::Record(i) if abi.api.records[*i].opaque.is_some() => format!("{cpp}({e})"),
            Type::Record(_) | Type::Enum(_) => {
                format!("::{}::detail::lift({e}, {takes})", abi.prefix)
            }
            _ => format!("{cpp}({e})"),
        }
    }

    /// The functions that take each record and enum with fields to C and back, and what checks a status.
    fn conversions(&mut self, values: &[Type]) {
        let abi = self.abi;
        let library = abi.prefix.clone();
        let upper = library.to_uppercase();
        let (mut before, mut after) = (String::new(), String::new());
        for ty in values {
            let (name, c) = (self.names.owned(ty), abi.ty(ty));
            let Ty::Struct(c) = c else { continue };
            let (lowered, lifted) = match ty {
                Type::Record(i) => {
                    let it = &abi.api.records[*i];
                    if it.opaque.is_some() {
                        continue;
                    }
                    (
                        format!("\treturn {{{}}};\n", self.lowered(&it.fields, "it")),
                        format!("\treturn {{{}}};\n", self.lifted(&it.fields, "c")),
                    )
                }
                Type::Enum(i) => self.converted(*i, &name, &c),
                _ => continue,
            };
            let lower = format!(
                "::{c} lower([[maybe_unused]] const {name} &it, [[maybe_unused]] ::snek::detail::arena &c_arena)"
            );
            let lift = format!(
                "{name} lift([[maybe_unused]] const ::{c} &c, [[maybe_unused]] bool takes)"
            );
            before += &format!("{lower};\n{lift};\n");
            after += &format!("inline {lower} {{\n{lowered}}}\n\ninline {lift} {{\n{lifted}}}\n\n");
        }
        self.define(format!(
            r#"namespace {library}::detail {{

/** Ends the program before any other call if the library isn't of this header. */
inline const bool is_linked = ::{library}_contract() == {upper}_CONTRACT && ::{library}_std_abi() == SNEK_STD_ABI
	? true
	: (::snek::detail::fail("the library isn't of {library}.hpp"), false);

inline void check(::snek_status status, const char *call) {{
	if (status != 0) [[unlikely]] ::snek::detail::refuse(status, call, ::{library}_status_message(status), ::{library}_status_holder());
}}

/** The handle that an object has, unless its value moved out. */
template <class T>
T *held(T *raw, const char *type) {{
	if (raw == nullptr) [[unlikely]] ::snek::detail::refuse(SNEK_STATUS_MOVED, type, ::{library}_status_message(SNEK_STATUS_MOVED), nullptr);
	return raw;
}}

/** What Rust takes of a buffer that a callback returned, which has to be Rust's own. */
inline ::snek_buf give(auto &it) {{
	return it.raw().owner != nullptr ? it.give() : ::{library}_buf_copy(::snek::detail::lower(it));
}}

{before}
{after}}} // namespace {library}::detail
"#
        ));
    }

    fn lowered(&self, fields: &[Field], e: &str) -> String {
        let all: Vec<String> = (fields.iter())
            .map(|it| self.lower(&it.ty, &format!("{e}.{}", escape(&it.name))))
            .collect();
        all.join(", ")
    }

    fn lifted(&self, fields: &[Field], e: &str) -> String {
        let all: Vec<String> = (fields.iter())
            .map(|it| self.lift(&it.ty, &format!("{e}.{}", escape(&it.name)), "takes"))
            .collect();
        all.join(", ")
    }

    /// The bodies that convert an enum with fields.
    fn converted(&self, i: usize, name: &str, c: &str) -> (String, String) {
        let abi = self.abi;
        let variants = &abi.api.enums[i].variants;
        let mut lowered = format!("\t::{c} c{{}};\n\tswitch (it.index()) {{\n");
        let mut lifted = "\tswitch (c.tag) {\n".to_string();
        for (n, it) in variants.iter().enumerate() {
            let tag = abi.constant(i, &it.name);
            let given = plant!(&tag, "cpp-tag" => &abi.constant(i, &variants[0].name));
            let payload = format!("::{}::{}", abi.prefix, self.names.payload(i, it));
            lowered += &format!("\t\tcase {n}: {{\n\t\t\tc.tag = ::{given};\n");
            if !it.fields.is_empty() {
                lowered += &format!(
                    "\t\t\tconst auto &held = ::std::get<{n}>(it);\n\t\t\tc.{} = {{{}}};\n",
                    member(&it.name),
                    self.lowered(&it.fields, "held")
                );
            }
            lowered += "\t\t\tbreak;\n\t\t}\n";
            let fields = self.lifted(&it.fields, &format!("c.{}", member(&it.name)));
            lifted += &format!("\t\tcase ::{tag}: return {name}({payload}{{{fields}}});\n");
        }
        lowered += "\t\tdefault: throw ::std::bad_variant_access();\n\t}\n\treturn c;\n";
        lifted += "\t}\n\t::snek::detail::fail(\"an enum has no such variant\");\n";
        (lowered, lifted)
    }

    // ---- Types

    fn plain_enum(&mut self, i: usize) -> Result<()> {
        let it = &self.abi.api.enums[i];
        let name = self.names.class(&Type::Enum(i));
        let mut text = format!("{}enum class {name} : int {{\n", comment(&it.docs, ""));
        let mut all = BTreeSet::new();
        for v in &it.variants {
            let constant = escape(&v.name);
            if !all.insert(constant.clone()) {
                return Err(format!("two variants would both be `{name}::{constant}`"));
            }
            text += &comment(&v.docs, "\t");
            text += &format!("\t{constant} = {},\n", v.discriminant);
        }
        self.declare(format!("{text}}};"));
        Ok(())
    }

    fn object(&mut self, ty: &Type) -> Result<()> {
        let Type::Object(i) = ty else { return Ok(()) };
        let abi = self.abi;
        let it = &abi.api.objects[*i];
        let (library, c) = (&abi.prefix, abi.object(*i));
        let name = self.names.class(ty);
        let class = format!("{library}::{name}");
        self.declare(format!(
            "{}class {name} {{
	::std::unique_ptr<::{c}, ::snek::detail::freeing<&::{c}_free>> raw_;

public:
	/** For the C functions: takes over a handle that one returned. */
	explicit {name}(::{c} *raw) noexcept;
	/** For the C functions: the handle, which this still owns. */
	::{c} *raw() const;",
            comment(&it.docs, "")
        ));
        self.define(format!(
            "inline {class}::{name}(::{c} *raw) noexcept : raw_(raw) {{}}

inline ::{c} *{class}::raw() const {{
	return ::{library}::detail::held(raw_.get(), \"{class}\");
}}
"
        ));
        if abi.checked[*i] {
            self.declare(
                "	/** Drops the value now, and says if it can't. The destructor leaves one that something borrows until that ends. */
	void drop();",
            );
            self.define(format!(
                "inline void {class}::drop() {{\n\t::snek_status c_status = 0;\n\t::{c}_drop(raw(), &c_status);\n\t\
                 {library}::detail::check(c_status, \"{class}::drop\");\n\traw_.reset();\n}}\n"
            ));
        }
        if it.traits.clone {
            self.declare(format!("\t[[nodiscard]] {name} clone() const;"));
            self.define(format!(
                "inline {class} {class}::clone() const {{\n\t::snek_status c_status = 0;\n\t\
                 auto *c_out = ::{c}_clone(raw(), &c_status);\n\t{library}::detail::check(c_status, \"{class}::clone\");\n\t\
                 return {name}(c_out);\n}}\n"
            ));
        }
        if abi.refable(*i) {
            let own = self.names.owned(ty);
            for (m, constant, part) in [("ref", " const", "as_ref"), ("ref_mut", "", "as_mut")] {
                self.declare(format!("\t::snek::{m}<{own}> {part}(){constant};"));
                self.define(format!(
                    "inline ::snek::{m}<{own}> {class}::{part}(){constant} {{\n\treturn *this;\n}}\n"
                ));
            }
        }
        let members = self.names.members(ty);
        if it.traits.debug {
            self.debug(ty, &members.debug);
        }
        self.methods(ty, &it.methods, &members)?;
        self.declare("};");
        if it.traits.eq {
            self.equal(ty);
        }
        self.declare("");
        Ok(())
    }

    /// The two checked borrows of an object.
    fn borrow(&mut self, ty: &Type) -> Result<()> {
        let Type::Object(i) = ty else { return Ok(()) };
        let abi = self.abi;
        let c = abi.object(*i);
        let name = self.names.owned(ty);
        let methods = &abi.api.objects[*i].methods;
        let members = self.names.members(ty);
        for (class, m, part, from) in [
            ("ref", Receiver::Ref, "as_ref", format!("const {name} &")),
            ("ref_mut", Receiver::Mut, "as_mut", format!("{name} &")),
        ] {
            let raw = match m {
                Receiver::Ref => format!("::{c}_ref"),
                _ => format!("::{c}_mut"),
            };
            match m {
                Receiver::Ref => self.declare(format!(
                    "template <>\nclass ref<{name}> {{\n\t{raw} raw_;\n\npublic:"
                )),
                _ => self.declare(format!(
                    "template <>\nclass ref_mut<{name}> : public ref<{name}> {{\npublic:"
                )),
            }
            self.declare(format!(
                "\texplicit {class}({raw} raw) noexcept;\n\t{class}({from}from);\n\t{class}({from}&from) = delete;\n\t{raw} raw() const noexcept;"
            ));
            let full = format!("snek::{class}<{name}>");
            let [init, read] = match m {
                Receiver::Ref => ["raw_(raw)", "raw_"],
                _ => ["ref(raw.shared)", "{ref::raw()}"],
            };
            self.define(format!(
                "inline {full}::{class}({raw} raw) noexcept : {init} {{}}\n\n\
                 inline {full}::{class}({from}from) : {class}(::{c}_{part}(from.raw())) {{}}\n\n\
                 inline {raw} {full}::raw() const noexcept {{\n\treturn {read};\n}}\n"
            ));
            for (it, name) in methods.iter().zip(&members.methods) {
                let twin = abi.twin(it, Some(ty));
                if it.receiver == Some(m) && twin.is_some_and(|it| it.receiver.is_some()) {
                    self.function(it, Place::Borrow(ty, name))?;
                }
            }
            self.declare("};\n");
        }
        Ok(())
    }

    /// Declares a record or an enum with fields, after what it holds.
    fn value(&mut self, ty: &Type) -> Result<()> {
        let abi = self.abi;
        let name = self.names.class(ty);
        if matches!(ty, Type::Enum(i) if abi.api.enums[*i].plain())
            || !self.done.insert(name.clone())
        {
            return Ok(());
        }
        let (docs, traits, methods) = match ty {
            Type::Record(i) => {
                let it = &abi.api.records[*i];
                for it in &it.fields {
                    self.needed(&it.ty)?;
                }
                (&it.docs, it.traits, &it.methods)
            }
            Type::Enum(i) => {
                let it = &abi.api.enums[*i];
                for it in it.variants.iter().flat_map(|it| &it.fields) {
                    self.needed(&it.ty)?;
                }
                (&it.docs, it.traits, &it.methods)
            }
            _ => return Ok(()),
        };
        let docs = comment(docs, "");
        match ty {
            Type::Record(i) if abi.api.records[*i].opaque.is_some() => {
                let c = abi.record(*i);
                let class = format!("{}::{name}", abi.prefix);
                self.declare(format!(
                    "{docs}class {name} {{\n\t::{c} raw_;\n\npublic:\n\
                     \t/** For the C functions, which alone make one. */\n\
                     \texplicit {name}(const ::{c} &raw) noexcept;\n\tconst ::{c} &raw() const noexcept;"
                ));
                self.define(format!(
                    "inline {class}::{name}(const ::{c} &raw) noexcept : raw_(raw) {{}}\n\n\
                     inline const ::{c} &{class}::raw() const noexcept {{\n\treturn raw_;\n}}\n"
                ));
            }
            Type::Record(i) => {
                let fields = self.fields(&abi.api.records[*i].fields);
                self.declare(format!("{docs}struct {name} {{\n{}", fields.trim_end()));
            }
            Type::Enum(i) => {
                let mut all = Vec::new();
                for it in &abi.api.enums[*i].variants {
                    let payload = self.names.payload(*i, it);
                    let docs = comment(&it.docs, "");
                    let text = match it.fields.is_empty() {
                        true => format!("{docs}struct {payload} {{}};"),
                        false => {
                            format!("{docs}struct {payload} {{\n{}}};", self.fields(&it.fields))
                        }
                    };
                    self.declare(text);
                    all.push(payload);
                }
                self.declare(format!(
                    "{docs}struct {name} : ::std::variant<{}> {{\n\tusing variant::variant;",
                    all.join(", ")
                ));
            }
            _ => {}
        }
        let members = self.names.members(ty);
        if traits.debug {
            self.debug(ty, &members.debug);
        }
        self.methods(ty, methods, &members)?;
        self.declare("};");
        if traits.eq {
            self.equal(ty);
        }
        self.declare("");
        Ok(())
    }

    /// Declares each record and enum in `ty` first.
    fn needed(&mut self, ty: &Type) -> Result<()> {
        let mut all = Vec::new();
        crate::ir::each(ty, &mut |it| {
            if matches!(it, Type::Record(_) | Type::Enum(_)) {
                all.push(it.clone());
            }
        });
        all.iter().try_for_each(|it| self.value(it))
    }

    fn fields(&self, fields: &[Field]) -> String {
        (fields.iter())
            .map(|it| {
                let (docs, ty) = (comment(&it.docs, "\t"), self.names.owned(&it.ty));
                format!("{docs}\t{ty} {};\n", escape(&it.name))
            })
            .collect()
    }

    /// The C function of a type's trait.
    fn trait_function(&self, ty: &Type, name: &str) -> Option<Sig> {
        let all = self.abi.type_functions(ty);
        all.into_iter().find(|it| it.name.ends_with(name))
    }

    fn equal(&mut self, ty: &Type) {
        let Some(sig) = self.trait_function(ty, "_eq") else {
            return;
        };
        let (library, name) = (self.abi.prefix.clone(), self.names.owned(ty));
        self.declare(format!(
            "bool operator==(const {name} &a, const {name} &b);"
        ));
        let body = self.shared(ty, &sig, &["a", "b"], "bool c_out", "operator==");
        self.define(format!(
            "inline bool {library}::operator==(const {name} &a, const {name} &b) {{\n{body}\treturn c_out;\n}}\n"
        ));
    }

    /// Declares and defines what shows a value as Rust's `{:?}` does: a member, or of an enum without fields a function.
    fn debug(&mut self, ty: &Type, name: &str) {
        let Some(sig) = self.trait_function(ty, "_debug") else {
            return;
        };
        let library = self.abi.prefix.clone();
        let is_free = matches!(self.abi.ty(ty), Ty::Enum(_));
        let own = self.names.owned(ty);
        let (indent, scope, params, e) = match is_free {
            true => ("", library.clone(), format!("({own} self)"), "self"),
            false => (
                "\t",
                format!("{library}::{}", self.names.class(ty)),
                "() const".to_string(),
                "*this",
            ),
        };
        self.declare(format!(
            "{indent}/** As Rust's `{{:?}}` shows it. */\n{indent}[[nodiscard]] ::snek::text {name}{params};"
        ));
        let call = format!("{scope}::{name}");
        let body = self.shared(ty, &sig, &[e], "auto c_out", &call);
        self.define(format!(
            "inline ::snek::text {call}{params} {{\n{body}\treturn ::snek::text::adopt(c_out);\n}}\n"
        ));
    }

    /// The call of a trait's function on these values.
    fn shared(&self, ty: &Type, sig: &Sig, on: &[&str], out: &str, call: &str) -> String {
        let is_object = matches!(ty, Type::Object(_));
        let mut lines = Vec::new();
        let mut args = Vec::new();
        for (n, e) in on.iter().enumerate() {
            let value = self.lower(ty, &format!("({e})"));
            if is_object {
                args.push(value);
            } else {
                lines.push(format!("const auto c_{n} = {value};"));
                args.push(format!("&c_{n}"));
            }
        }
        if sig.has_status() {
            args.push("&c_status".into());
            lines.push("::snek_status c_status = 0;".into());
        }
        lines.push(format!("{out} = ::{}({});", sig.name, args.join(", ")));
        if sig.has_status() {
            lines.push(self.check(call));
        }
        body(lines)
    }

    fn check(&self, call: &str) -> String {
        plant!(
            format!("::{}::detail::check(c_status, \"{call}\");", self.abi.prefix),
            "cpp-status" => "(void)c_status;".into()
        )
    }

    fn methods(&mut self, ty: &Type, methods: &[Function], members: &Members) -> Result<()> {
        let mut all = BTreeSet::new();
        for (it, name) in methods.iter().zip(&members.methods) {
            if !all.insert(name) {
                return Err(format!(
                    "two methods would both be `{}::{name}` in C++",
                    self.names.class(ty)
                ));
            }
            self.function(it, Place::Class(ty, name))?;
        }
        Ok(())
    }

    // ---- Functions

    /// Each C++ form of a function at this place.
    fn function(&mut self, function: &Function, place: Place) -> Result<()> {
        let abi = self.abi;
        let (Place::Class(owner, _) | Place::Borrow(owner, _) | Place::Free(Some(owner))) = place
        else {
            return self.forms(function, None, place);
        };
        self.forms(function, Some(owner), place).map_err(|error| {
            let path = abi.api.path(owner).map(|it| it.join("::"));
            format!("{}: {error}", path.unwrap_or_default())
        })
    }

    fn forms(&mut self, function: &Function, owner: Option<&Type>, place: Place) -> Result<()> {
        let plain = self.abi.export(function, owner);
        let twin = self.abi.twin(function, owner);
        let abi = self.abi;
        let is_lent = twin.as_ref().is_some_and(|it| it.receiver.is_some());
        match (place, plain, twin) {
            (Place::Class(..), Some(plain), _) if is_lent => {
                self.form(function, place, &plain, None)
            }
            (_, plain, Some(twin)) => {
                if let (true, Some(plain)) = (overloads(abi, function, &twin), plain) {
                    self.form(function, place, &plain, None)?;
                }
                self.form(function, place, &twin.export, Some(&twin))
            }
            (_, Some(plain), None) => self.form(function, place, &plain, None),
            (_, None, None) => Err(format!("`{}` has no C form", function.name())),
        }
    }

    fn form(
        &mut self,
        function: &Function,
        place: Place,
        export: &Export,
        twin: Option<&Twin>,
    ) -> Result<()> {
        let abi = self.abi;
        let sig = &export.call;
        let library = &abi.prefix;
        let (owner, name, scope) = match place {
            Place::Class(ty, name) => (
                Some(ty),
                name.to_string(),
                format!("{library}::{}", self.names.class(ty)),
            ),
            Place::Borrow(ty, name) => {
                let m = match function.receiver {
                    Some(Receiver::Mut) => "ref_mut",
                    _ => "ref",
                };
                let scope = format!("snek::{m}<{}>", self.names.owned(ty));
                (Some(ty), name.to_string(), scope)
            }
            Place::Free(owner) => (owner, self.names.free(function), library.clone()),
        };
        let is_free = matches!(place, Place::Free(_));
        let call = format!("{scope}::{name}");
        let mut params = Vec::new();
        let mut args: Vec<(String, Cost)> = Vec::new();
        let mut before = Vec::new();
        // What happens once the call went through.
        let mut after = Vec::new();
        let mut qualifier = "";
        if let (Some(receiver), Some(ty)) = (function.receiver, owner) {
            let value = if is_free { "self" } else { "(*this)" };
            if is_free {
                let by = match receiver {
                    Receiver::Mut => " &self",
                    _ => " self",
                };
                params.push(format!("{}{by}", self.names.owned(ty)));
            }
            let is_moved = receiver == Receiver::Owned && self.moves(ty);
            qualifier = match receiver {
                _ if is_free => "",
                _ if is_moved => " &&",
                Receiver::Mut if !matches!(place, Place::Borrow(..)) => "",
                _ => " const",
            };
            match &sig.params[0].1 {
                Ty::Ref(_) if matches!(place, Place::Borrow(..)) => {
                    args.push(("raw()".into(), Cost::Nothing));
                }
                Ty::Ref(_) => {
                    let part = match receiver {
                        Receiver::Mut => "as_mut",
                        _ => "as_ref",
                    };
                    args.push((format!("{part}().raw()"), Cost::Throws));
                }
                Ty::Handle { .. } => {
                    args.push(("raw()".into(), Cost::Throws));
                    if is_moved {
                        after.push("raw_.reset();".to_string());
                    }
                }
                _ => {
                    before.push(format!("auto c_self = {};", self.lower(ty, value)));
                    args.push(("&c_self".into(), Cost::Nothing));
                    if receiver == Receiver::Mut {
                        let new = self.lift(ty, "c_self", "true");
                        after.push(format!("{value} = {new};"));
                    } else if is_moved {
                        after.push(gone("(*this)", "self"));
                    }
                }
            }
        }
        for (n, param) in function.params.iter().enumerate() {
            let mut own = parameter(&param.name);
            // The variables in a body start like this, and none ends with `_`.
            if own.starts_with("c_") {
                own.push('_');
            }
            let lent = twin.and_then(|it| it.params[n]);
            if let Type::Closure(it) = param.ty.base() {
                params.push(format!("{} {own}", self.names.owned(param.ty.base())));
                args.push((self.closure(it, &own)?, Cost::Nothing));
                continue;
            }
            if let (Some(lent), Type::Ref(m, _)) = (lent, &param.ty) {
                let is_view = abi.api.call_view(function, n);
                params.push(format!("{} {own}", self.lending(lent, *m, is_view)));
                args.push((format!("{own}.raw()"), Cost::Nothing));
                continue;
            }
            params.push(format!("{}{own}", self.param(&param.ty)));
            args.push(self.argument(&param.ty, &own));
            if self.moves(&param.ty) {
                after.push(gone(&own, &own));
            }
            if param.ty.written() {
                let out = written(param);
                let new = self.lift(param.ty.base(), &format!("c_{out}"), "true");
                after.push(format!("{own} = {new};"));
            }
        }
        // Nothing that throws may come after what gives a buffer up, and C++ evaluates arguments in any order.
        if args.iter().any(|it| it.1 == Cost::Gives) {
            for (n, (it, _)) in (args.iter_mut().enumerate()).filter(|it| it.1.1 == Cost::Throws) {
                before.push(format!("const auto c_arg{n} = {it};"));
                *it = format!("c_arg{n}");
            }
        }
        if plant!(false, "cpp-argument-swap" => true) {
            swap(&mut args, sig);
        }
        let mut args: Vec<String> = args.into_iter().map(|it| it.0).collect();
        let has_status = sig.has_status();
        let mut outs = Vec::new();
        for (name, ty) in &sig.params {
            if let Ty::Out(inner) = ty {
                let is_status = **inner == Ty::Status;
                let local = format!("c_{name}");
                before.push(format!("{}{{}};", decl(inner, &local)));
                outs.push(format!("&{local}"));
                if is_status {
                    continue;
                }
            }
        }
        args.append(&mut outs);

        let backs = twin.map_or(&[][..], |it| &it.returns);
        let (ret, value) = self.returned(function, backs);
        let c_call = format!("::{}({})", sig.name, args.join(", "));
        before.push(match (&function.err, &function.ok) {
            (Some(_), _) => format!("const bool c_ok = {c_call};"),
            (None, Type::Unit | Type::Tuple(_)) => format!("{c_call};"),
            (None, _) => format!("auto c_out = {c_call};"),
        });
        if has_status {
            before.push(self.check(&call.replace("::snek::", "").replace("<::", "<")));
        }
        before.append(&mut after);
        before.extend((!value.is_empty()).then(|| format!("return {value};")));

        let params = params.join(", ");
        let indent = if is_free { "" } else { "\t" };
        let is_static = !is_free && function.receiver.is_none();
        let mut docs = function.docs.clone();
        let is_kept = |it: &Arg| *it != Arg::Static;
        if function.holds
            && function
                .loans
                .iter()
                .any(|it| it.lenders.iter().any(is_kept))
        {
            docs += "\n\nWhat it returns borrows from its arguments: they stay borrowed until that drops.";
        }
        self.declare(format!(
            "{}{indent}{}{}{ret} {name}({params}){qualifier};",
            comment(&docs, indent),
            if function.err.is_some() {
                "[[nodiscard]] "
            } else {
                ""
            },
            if is_static { "static " } else { "" },
        ));
        self.define(format!(
            "inline {ret} {call}({params}){qualifier} {{\n{}}}\n",
            body(before)
        ));
        Ok(())
    }

    /// Whether a call that takes a `ty` moves a value out of a handle in it.
    fn moves(&self, ty: &Type) -> bool {
        let mut all = Vec::new();
        self.abi.api.handles(ty, &mut all, &mut Vec::new());
        !matches!(ty, Type::Ref(..))
            && !matches!(ty, Type::Option(it) if matches!(**it, Type::Ref(..)))
            && all.iter().any(|it| !self.abi.api.objects[*it].copy)
    }

    /// The type of a checked borrow that a parameter takes.
    fn lending(&self, lent: Lent, m: Mutability, is_view: bool) -> String {
        let of = match lent {
            Lent::Object(i) => self.names.owned(&Type::Object(i)),
            Lent::Str if is_view => return "::snek::argument<char>".into(),
            Lent::Bytes if is_view => return "::snek::argument<::std::uint8_t>".into(),
            Lent::Str => "::snek::text".into(),
            Lent::Bytes => "::snek::bytes".into(),
        };
        match m {
            Mutability::Not => format!("::snek::ref<{of}>"),
            Mutability::Mut => format!("::snek::ref_mut<{of}>"),
        }
    }

    /// The type of a parameter, up to its name.
    fn param(&self, ty: &Type) -> String {
        let own = self.names.owned(ty);
        if ty.written() {
            return format!("{own} &");
        }
        if self.moves(ty) {
            return format!("{own} &&");
        }
        match ty {
            Type::Ref(m, it) if matches!(**it, Type::Object(_)) => match m {
                Mutability::Not => format!("const {own} &"),
                Mutability::Mut => format!("{own} &"),
            },
            // Null for `None`.
            Type::Option(it) if matches!(&**it, Type::Ref(_, it) if matches!(**it, Type::Object(_))) =>
            {
                let object = self.names.owned(it);
                match **it {
                    Type::Ref(Mutability::Mut, _) => format!("{object} *"),
                    _ => format!("const {object} *"),
                }
            }
            Type::Option(it) if Abi::is_buf(it) => match **it {
                Type::Ref(..) => format!("::std::optional<{}> ", view(it)),
                _ => format!("::std::optional<::snek::input<{}>> ", char_of(it)),
            },
            Type::String | Type::Vec => format!("::snek::input<{}> ", char_of(ty)),
            Type::Ref(_, it) if Abi::is_buf(it) => format!("{} ", view(it)),
            Type::Ref(_, it) => self.param(it),
            // A `std::vector<bool>` has no items that a span could lead to.
            Type::List(Collection::Vec | Collection::Slice, it) if **it != Type::Bool => {
                format!("::std::span<const {}> ", self.names.owned(it))
            }
            Type::Bool | Type::Int(_) | Type::F32 | Type::F64 | Type::U128 | Type::I128 => {
                format!("{own} ")
            }
            Type::Enum(i) if self.abi.api.enums[*i].plain() => format!("{own} "),
            _ => format!("const {own} &"),
        }
    }

    /// The C value of a parameter that [`Self::param`] declares.
    fn argument(&self, ty: &Type, e: &str) -> (String, Cost) {
        match ty {
            Type::Ref(Mutability::Mut, it) if Abi::is_buf(it) => {
                (format!("{e}.give()"), Cost::Gives)
            }
            Type::String | Type::Vec => (format!("{e}.give()"), Cost::Gives),
            Type::Option(it) if matches!(**it, Type::String | Type::Vec) => {
                (format!("({e} ? {e}->give() : ::snek_buf{{}})"), Cost::Gives)
            }
            ty => {
                let cost = match ty.scalar() || Abi::is_buf(ty) {
                    true => Cost::Nothing,
                    false => Cost::Throws,
                };
                (self.lower(ty, e), cost)
            }
        }
    }

    /// What a function returns, and the expression of it, or nothing for `()`.
    fn returned(&self, function: &Function, backs: &[Option<Back>]) -> (String, String) {
        let slot = |n: usize, ty: &Type, e: &str| match backs.get(n).copied().flatten() {
            Some(back) => self.back(back, e),
            None => (self.names.owned(ty), self.lift(ty, e, "true")),
        };
        let (ok, value) = match &function.ok {
            Type::Unit => ("void".into(), String::new()),
            Type::Tuple(all) => {
                let (types, values): (Vec<String>, Vec<String>) = (all.iter().enumerate())
                    .map(|(n, it)| slot(n, it, &format!("c_out{n}")))
                    .unzip();
                let ty = format!("::std::tuple<{}>", types.join(", "));
                let value = format!("{ty}({})", values.join(", "));
                (ty, value)
            }
            ty => slot(0, ty, "c_out"),
        };
        let Some(err) = &function.err else {
            return (ok, value);
        };
        let (err, error) = slot(function.loans.len() - 1, err, "c_err");
        let ty = self.names.expected(ok, err);
        let value = expected(&ty, "c_ok", &function.ok, &value, &error);
        (ty, value)
    }

    /// The type of a checked borrow that a twin returns, and the expression of it.
    fn back(&self, back: Back, e: &str) -> (String, String) {
        let ty = self.lending(back.lent, back.m, false);
        let value = format!("{ty}({e})");
        if !back.optional {
            return (ty, value);
        }
        let raw = match (back.lent, back.m) {
            (Lent::Str, _) => "bytes.raw",
            (_, Mutability::Mut) => "shared.raw",
            _ => "raw",
        };
        let optional = format!("::std::optional<{ty}>");
        let value = format!("({e}.{raw}.ptr ? {optional}({value}) : ::std::nullopt)");
        (optional, value)
    }

    /// The C function that calls the callback in the parameter `e`, and its data.
    fn closure(&self, closure: &Closure, e: &str) -> Result<String> {
        let abi = self.abi;
        let mut params = vec!["void *c_data".to_string()];
        let mut args = Vec::new();
        for (n, ty) in closure.params.iter().enumerate() {
            let name = format!("c_{n}");
            params.push(decl(&abi.ty(ty), &name));
            args.push(match ty {
                Type::Ref(_, it) if Abi::is_buf(it) => {
                    format!("::snek::detail::view<{}>({name})", char_of(it))
                }
                ty => self.lift(ty, &name, plant!("false", "cpp-lent-taken" => "true")),
            });
        }
        let own = self.names.owned(&Type::Closure(Box::new(closure.clone())));
        let call = format!("(*static_cast<{own} *>(c_data))({})", args.join(", "));
        let mut lines = vec![match (&closure.ok, &closure.err) {
            (Type::Unit, None) => format!("{call};"),
            _ => format!("auto c_got = {call};"),
        }];
        let ret = if let Some(output) = abi.closure_output(closure) {
            params.push(format!("{} *c_slot", join(&abi.output(&output), "slot")));
            let set = |sig: Sig, ty: &Type, e: &str| match ty {
                Type::Unit => format!("::{}(c_slot);", sig.name),
                ty => format!("::{}(c_slot, {});", sig.name, self.lower(ty, e)),
            };
            let ok = abi.slot_set(&output);
            lines.push(match (&output.err, abi.slot_fail(&output)) {
                (Some(err), Some(fail)) => {
                    let ok = set(ok, &output.ok, "(*c_got)");
                    let fail = set(fail, err, "c_got.error()");
                    format!("if (c_got) {{\n\t\t\t{ok}\n\t\t}} else {{\n\t\t\t{fail}\n\t\t}}")
                }
                _ => set(ok, &output.ok, "c_got"),
            });
            "void".to_string()
        } else if let Some(err) = &closure.err {
            for (ty, name) in [(&closure.ok, "c_out"), (err, "c_err")] {
                if *ty != Type::Unit {
                    params.push(decl(&Ty::Out(Box::new(abi.ty(ty))), name));
                }
            }
            for (ty, test, name, e) in [
                (&closure.ok, "c_got", "c_out", "(*c_got)"),
                (err, "!c_got", "c_err", "c_got.error()"),
            ] {
                if *ty != Type::Unit {
                    lines.push(format!("if ({test}) *{name} = {};", self.given(ty, e)?));
                }
            }
            lines.push("return c_got.has_value();".into());
            "bool".to_string()
        } else {
            if closure.ok != Type::Unit {
                lines.push(format!("return {};", self.given(&closure.ok, "c_got")?));
            }
            decl(&abi.ty(&closure.ok), "")
        };
        if lines.iter().any(|it| it.contains("c_arena")) {
            lines.insert(0, ARENA.into());
        }
        Ok(format!(
            "[]({}) noexcept -> {} {{\n\t\t{}\n\t}}, &{e}",
            params.join(", "),
            ret.trim_end(),
            lines.join("\n\t\t")
        ))
    }

    /// The C value that a callback returns to Rust, which then owns its buffer.
    fn given(&self, ty: &Type, e: &str) -> Result<String> {
        let give = format!("::{}::detail::give", self.abi.prefix);
        match ty {
            ty if Abi::is_buf(ty) => Ok(format!("{give}({e})")),
            Type::Option(it) if Abi::is_buf(it) => {
                Ok(format!("({e} ? {give}(*{e}) : ::snek_buf{{}})"))
            }
            ty if self.abi.owns(ty) => Err(format!(
                "C++ can't give Rust the `{}` that a callback returns",
                self.names.owned(ty)
            )),
            ty => Ok(self.lower(ty, e)),
        }
    }
}

const ARENA: &str = "::snek::detail::arena c_arena;";

/// These lines as a function's, after the arena if any needs it.
fn body(mut lines: Vec<String>) -> String {
    let is_needed = |it: &String| it.replace(ARENA, "").contains("c_arena");
    if lines.iter().any(is_needed) {
        lines.insert(0, ARENA.into());
    }
    lines.iter().map(|it| format!("\t{it}\n")).collect()
}

/// Has what a call moved out of `e` end now, with its handles.
fn gone(e: &str, name: &str) -> String {
    plant!(
        format!("[[maybe_unused]] const auto c_gone_{name} = ::std::move({e});"),
        "cpp-moved-stays" => String::new()
    )
}

/// Swaps the first two arguments of one type.
fn swap(args: &mut [(String, Cost)], sig: &Sig) {
    for n in 1..args.len().min(sig.params.len()) {
        if sig.params[n - 1].1 == sig.params[n].1 {
            return args.swap(n - 1, n);
        }
    }
}

fn written(param: &Param) -> String {
    Abi::written(param)
}

/// A `std::expected` of either of two expressions.
fn expected(cpp: &str, is_ok: &str, ok: &Type, value: &str, error: &str) -> String {
    let value = match ok {
        Type::Unit => format!("{cpp}()"),
        _ => format!("{cpp}(::std::in_place, {value})"),
    };
    format!("({is_ok} ? {value} : {cpp}(::std::unexpect, {error}))")
}

/// How many lists are nested in `ty`, so that the names in theirs differ.
fn lists(ty: &Type) -> usize {
    let mut count = 0;
    crate::ir::each(ty, &mut |it| {
        count += usize::from(matches!(it, Type::List(..)))
    });
    count
}

fn is_text(ty: &Type) -> bool {
    matches!(ty.base(), Type::Str | Type::String)
}

fn char_of(ty: &Type) -> &'static str {
    if is_text(ty) {
        "char"
    } else {
        "::std::uint8_t"
    }
}

fn view(ty: &Type) -> &'static str {
    if is_text(ty) {
        "::std::string_view"
    } else {
        "::std::span<const ::std::uint8_t>"
    }
}

fn int(int: Int) -> &'static str {
    match int {
        Int::U8 => "::std::uint8_t",
        Int::U16 => "::std::uint16_t",
        Int::U32 => "::std::uint32_t",
        Int::U64 => "::std::uint64_t",
        Int::Usize => "::std::size_t",
        Int::I8 => "::std::int8_t",
        Int::I16 => "::std::int16_t",
        Int::I32 => "::std::int32_t",
        Int::I64 => "::std::int64_t",
        Int::Isize => "::std::ptrdiff_t",
    }
}
