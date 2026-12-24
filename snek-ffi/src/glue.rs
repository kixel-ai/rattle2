//! The Rust side of an [`Abi`]: each C function, which checks its handles, lifts its arguments, calls the crate's safe API and
//! lowers what that returns. Nothing here is proven: tests check it.

use crate::abi::{Abi, Back, Export, Lent, Output, Sig, Twin, Ty, owned};
use crate::ir::{Access, Arg, Closure, Collection, Field, Function, Mutability, Receiver, Type};
use rattle_ir::plant;
use std::fmt::Write as _;

/// The glue of a library whose header has the hash `contract`: a module to include in a crate that depends on each of the
/// API's crates by its own name, and on `snek-std`.
pub fn glue(abi: &Abi, contract: u64) -> String {
    let mut writer = Writer {
        abi,
        out: String::new(),
    };
    writer.write(contract);
    let Writer { out, .. } = writer;
    format!(
        "// Written by `snek ffi`: the C functions of {}. Do not edit. Only tests check it.\n\
         #[allow(clippy::all, dead_code, non_camel_case_types, non_snake_case, unused_braces, unused_mut, unused_parens, \
         unused_unsafe, unused_variables, mismatched_lifetime_syntaxes)]\n\
         #[expect(clippy::undocumented_unsafe_blocks, reason = \"the header has the contract of each C function\")]\n\
         pub mod {}_c {{\nuse ::snek_std as rt;\nuse ::std::ffi::c_void;\n\n{out}}}\n",
        abi.api.crates.join(", "),
        abi.prefix,
    )
}

struct Writer<'a> {
    abi: &'a Abi<'a>,
    out: String,
}

/// How a call gets one argument.
struct Made {
    /// What reserves the values that it moves out of handles.
    reserve: String,
    /// What binds its local.
    bind: String,
    /// The expression that passes it.
    pass: String,
    /// Whether `bind` may fail a check.
    is_checked: bool,
}

/// What a call does before it runs, in the order that a refused call needs: first what can't fail, so that what the caller
/// gave Rust drops if a check fails, then what checks a handle, and last what moves a value out, once every check passed.
#[derive(Default)]
struct Steps {
    binds: Vec<String>,
    checks: Vec<String>,
    reserves: Vec<String>,
    moves: Vec<String>,
    /// What frees the buffers of an argument that moves, if the call is refused before it takes them.
    releases: Vec<String>,
    /// What ends the loan that a moved value held, once the call returned.
    ends: Vec<String>,
    /// Whether a copy that the call takes borrows, so its handle has to keep its loan until the call has ended.
    is_borrowing: bool,
}

impl Steps {
    fn add(&mut self, made: &Made) {
        if !made.reserve.is_empty() {
            self.reserves.push(made.reserve.clone());
            self.moves.push(made.bind.clone());
        } else if made.is_checked {
            self.checks.push(made.bind.clone());
        } else {
            self.binds.push(made.bind.clone());
        }
    }

    fn lines(&self) -> Vec<String> {
        let mut all = Vec::new();
        let is_moving = !self.reserves.is_empty();
        if !self.releases.is_empty() {
            let releases = self.releases.join(" ");
            all.push(format!(
                "let unlifted = rt::Unlifted::new(|| {{ {releases} }});"
            ));
        }
        if is_moving {
            all.push("let mut reserved = rt::Takes::default();".into());
            all.push("let takes = &mut reserved;".into());
        }
        all.extend(
            self.binds
                .iter()
                .chain(&self.checks)
                .chain(&self.reserves)
                .cloned(),
        );
        if is_moving {
            all.push("takes.commit();".into());
        }
        if !self.releases.is_empty() {
            all.push("unlifted.lifted();".into());
        }
        all.extend(self.moves.iter().cloned());
        if is_moving && !(self.is_borrowing && !plant!(false, "early-end" => true)) {
            // The copies are made, so their borrows end before the call.
            all.push("drop(reserved);".into());
        }
        all.retain(|it| !it.is_empty());
        all
    }
}

impl Writer<'_> {
    fn line(&mut self, line: impl AsRef<str>) {
        self.out.push_str(line.as_ref());
        self.out.push('\n');
    }

    fn write(&mut self, contract: u64) {
        let abi = self.abi;
        self.runtime(contract);
        for (name, n) in &abi.arrays {
            let n = (*n).max(1);
            self.structure(name, &format!("\tpub items: [u8; {n}],\n"));
        }
        for (name, item) in &abi.lists {
            let c = rs(&abi.ty(item));
            self.line(format!("pub type {name} = rt::List<{c}>;\n"));
            let free = format!("{name}_free");
            let each = self.free(item, "c").unwrap_or_default();
            let each = plant!(each, "free-items" => String::new());
            self.function(
                &free,
                &[format!("this: {name}")],
                "()",
                &format!("unsafe {{ this.free(w, |c| {{ {each} }}) }}"),
            );
        }
        for (name, inner) in &abi.options {
            let value = self.member("value", inner);
            self.structure(name, &format!("\tpub some: bool,\n{value}"));
        }
        for (name, (ok, err)) in &abi.results {
            let [value, error] = [("value", ok), ("error", err)].map(|it| self.member(it.0, it.1));
            self.structure(name, &format!("\tpub ok: bool,\n{value}{error}"));
        }
        for (name, elements) in &abi.tuples {
            let fields = elements.iter().enumerate();
            let fields: String = fields
                .map(|(n, ty)| self.member(&format!("_{n}"), ty))
                .collect();
            self.structure(name, &fields);
        }
        for i in 0..abi.api.records.len() {
            self.record(i);
        }
        for i in 0..abi.api.enums.len() {
            self.enumeration(i);
        }
        for output in abi.outputs.values() {
            self.setters(output);
        }
        for i in 0..abi.api.objects.len() {
            self.type_functions(&Type::Object(i));
        }
        for (owner, function) in abi.api.all() {
            let owner = owner.as_ref();
            if let Some(export) = abi.export(function, owner) {
                self.export(function, owner, &export, None);
            }
            if let Some(twin) = abi.twin(function, owner) {
                self.export(function, owner, &twin.export, Some(&twin));
            }
        }
    }

    fn member(&self, name: &str, ty: &Type) -> String {
        match self.abi.ty(ty) {
            Ty::Void => String::new(),
            ty => format!("\tpub {name}: {},\n", rs(&ty)),
        }
    }

    fn structure(&mut self, name: &str, fields: &str) {
        self.line(format!(
            "#[repr(C)]\n#[derive(Clone, Copy)]\npub struct {name} {{\n{fields}}}\n"
        ));
    }

    /// A C function whose body can't fail a check.
    fn function(&mut self, name: &str, params: &[String], ret: &str, body: &str) {
        self.line(format!(
            "#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {name}({}) -> {ret} {{\n\tlet w = \"{name}\";\n\t{body}\n}}\n",
            params.join(", ")
        ));
    }

    /// A C function whose body returns early with `?` when a check fails, which it then says through `status`.
    fn checked(&mut self, name: &str, params: &[String], ret: &str, before: &str, body: &str) {
        self.function(
            name,
            params,
            ret,
            &format!(
                "{before}let checked = (|| -> ::std::result::Result<{ret}, rt::Status> {{\n\tOk({{\n\t{body}\n\t}})\n\t}})();\n\t\
                 match checked {{\n\t\tOk(v) => v,\n\t\tErr(s) => unsafe {{ rt::failed(status, s, w) }},\n\t}}"
            ),
        );
    }

    fn runtime(&mut self, contract: u64) {
        let p = self.abi.prefix.clone();
        self.line(format!(
            r#"#[unsafe(no_mangle)]
pub extern "C" fn {p}_contract() -> u64 {{
	0x{contract:016x}
}}

#[unsafe(no_mangle)]
pub extern "C" fn {p}_std_abi() -> u32 {{
	rt::ABI
}}

#[unsafe(no_mangle)]
pub extern "C" fn {p}_status_message(status: i32) -> *const ::std::ffi::c_char {{
	rt::Status::text(status).as_ptr()
}}

#[unsafe(no_mangle)]
pub extern "C" fn {p}_status_holder() -> *const ::std::ffi::c_char {{
	rt::status_holder_ptr()
}}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn {p}_buf_free(buf: rt::Buf) {{
	unsafe {{ buf.free() }}
}}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn {p}_buf_copy(view: rt::Buf) -> rt::Buf {{
	rt::Buf::vec(unsafe {{ view.bytes("{p}_buf_copy") }}.to_vec())
}}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn {p}_buf_clone(buf: rt::Buf) -> rt::Buf {{
	unsafe {{ buf.share("{p}_buf_clone") }}
}}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn {p}_buf_as_ref(buf: rt::Buf) -> rt::BytesRef {{
	unsafe {{ buf.lend("{p}_buf_as_ref") }}
}}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn {p}_str_as_ref(buf: rt::Buf) -> rt::StrRef {{
	unsafe {{ buf.lend_str("{p}_str_as_ref") }}
}}
"#
        ));
        self.checked(
            &format!("{p}_ref_bytes"),
            &["borrowed: rt::BytesRef".into(), "status: *mut i32".into()],
            "rt::Buf",
            "",
            "unsafe { rt::ref_bytes(borrowed, w) }?",
        );
        if self.abi.api.unsent() {
            self.line(format!(
                r#"#[unsafe(no_mangle)]
pub unsafe extern "C" fn {p}_thread_wake(wake: rt::ForeignWake) {{
	wake.set_here()
}}

#[unsafe(no_mangle)]
pub extern "C" fn {p}_thread_drain() {{
	rt::Thread::drain_here()
}}
"#
            ));
        }
    }

    // ---- Types

    /// The Rust path of an item.
    fn path(&self, path: &[String]) -> String {
        let segments: Vec<String> = path.iter().map(|it| ident(it)).collect();
        format!("::{}", segments.join("::"))
    }

    /// The Rust type `ty`, with each lifetime of an object `'static`.
    fn rust(&self, ty: &Type) -> String {
        let api = self.abi.api;
        match ty {
            Type::Unit => "()".into(),
            Type::Bool => "bool".into(),
            Type::Int(int) => int.rust().into(),
            Type::U128 => "u128".into(),
            Type::I128 => "i128".into(),
            Type::F32 => "f32".into(),
            Type::F64 => "f64".into(),
            Type::Str => "str".into(),
            Type::String => "::std::string::String".into(),
            Type::Slice => "[u8]".into(),
            Type::Vec => "::std::vec::Vec<u8>".into(),
            Type::Array(n) => format!("[u8; {n}]"),
            Type::List(Collection::Vec, it) => format!("::std::vec::Vec<{}>", self.rust(it)),
            Type::List(Collection::Slice, it) => format!("[{}]", self.rust(it)),
            Type::List(Collection::Array(n), it) => format!("[{}; {n}]", self.rust(it)),
            Type::Option(it) => format!("::std::option::Option<{}>", self.rust(it)),
            Type::Result(ok, err) => self.result(ok, Some(err)),
            Type::Ref(Mutability::Not, it) => format!("&{}", self.rust(it)),
            Type::Ref(Mutability::Mut, it) => format!("&mut {}", self.rust(it)),
            Type::Record(i) => self.path(&api.records[*i].path),
            Type::Enum(i) => self.path(&api.enums[*i].path),
            Type::Object(i) => {
                let object = &api.objects[*i];
                let path = self.path(&object.path);
                match object.lifetimes {
                    0 => path,
                    n => format!("{path}<{}>", vec!["'static"; n].join(", ")),
                }
            }
            Type::Tuple(elements) => {
                let all: String = elements.iter().map(|it| self.rust(it) + ", ").collect();
                format!("({all})")
            }
            Type::Closure(_) => "()".into(),
        }
    }

    fn result(&self, ok: &Type, err: Option<&Type>) -> String {
        let ok = self.rust(ok);
        match err {
            Some(err) => format!("::std::result::Result<{ok}, {}>", self.rust(err)),
            None => ok,
        }
    }

    /// The runtime's type of object `i`'s handles, to call its functions on.
    fn holder(&self, i: usize) -> String {
        let object = &self.abi.api.objects[i];
        let ty = self.rust(&Type::Object(i));
        if self.is_plain(i) {
            format!("rt::Plain::<{ty}>")
        } else if object.send {
            format!("rt::Object::<{ty}>")
        } else {
            format!("rt::Object::<rt::Unsent<{ty}>>")
        }
    }

    /// Whether a handle of object `i` holds a `Copy` value that no call borrows for longer.
    fn is_plain(&self, i: usize) -> bool {
        let object = &self.abi.api.objects[i];
        object.copy && !object.traits.borrows && !self.abi.checked[i]
    }

    /// A new handle of object `i`, of the value `e`, which holds `loan` if any.
    fn handle(&self, i: usize, e: &str, loan: Option<&str>) -> String {
        let ty = self.rust(&Type::Object(i));
        match (loan, self.is_plain(i), self.abi.api.objects[i].send) {
            (Some(loan), ..) => format!("rt::Object::<{ty}>::holding({e}, {loan})"),
            (None, true, _) => format!("rt::Plain::<{ty}>::new({e})"),
            (None, false, true) => format!("rt::Object::<{ty}>::new({e})"),
            (None, false, false) => format!("rt::Object::<rt::Unsent<{ty}>>::unsent({e})"),
        }
    }

    /// What borrows the handle `c` of object `i` for a call that the C function `name` makes, whether that may fail, and what
    /// leads from its local to the value.
    fn borrow(&self, i: usize, m: Mutability, c: &str, name: &str) -> (String, bool, &'static str) {
        let object = &self.abi.api.objects[i];
        let holder = self.holder(i);
        let deref = if object.send { "*" } else { "**" };
        match m {
            Mutability::Not if !self.abi.checked[i] => {
                (format!("unsafe {{ {holder}::peek({c}, w) }}"), false, deref)
            }
            Mutability::Not => {
                let borrow = if object.sync {
                    "borrow"
                } else {
                    "borrow_local"
                };
                (
                    format!("unsafe {{ {holder}::{borrow}({c}, w) }}?"),
                    true,
                    deref,
                )
            }
            Mutability::Mut => (
                format!(
                    "unsafe {{ {holder}::borrow_mut({c}, w) }}.map(|b| b.held_by(c\"{name}\"))?"
                ),
                true,
                deref,
            ),
        }
    }

    // ---- Values from C

    /// The Rust value of the C value `e`: owned, with a borrow in `ty` as what it leads to. `take` says whether Rust takes the
    /// buffers that `e` owns. The value of an object is moved out of its handle, which [`Self::reserve`] did reserve.
    fn lift(&self, ty: &Type, e: &str, take: &str) -> String {
        match ty {
            Type::Unit => "()".into(),
            Type::Bool | Type::Int(_) | Type::F32 | Type::F64 => e.into(),
            Type::U128 => format!("{e}.lift()"),
            Type::I128 => format!("{e}.lift().cast_signed()"),
            Type::Str | Type::String => format!("unsafe {{ {e}.string_in(w, {take}) }}"),
            Type::Slice | Type::Vec => format!("unsafe {{ {e}.vec_in(w, {take}) }}"),
            Type::Array(0) => "[]".into(),
            Type::Array(_) => format!("{e}.items"),
            // The items of an array are the caller's, so none is taken.
            Type::List(collection, item) => {
                let items = match item.scalar() {
                    true => format!("unsafe {{ {e}.items(w) }}.to_vec()"),
                    false => format!(
                        "unsafe {{ {e}.items(w) }}.iter().map(|c| {}).collect::<::std::vec::Vec<_>>()",
                        self.lift(item, "(*c)", "false")
                    ),
                };
                match collection {
                    Collection::Array(n) => format!(
                        "<[_; {n}]>::try_from({items}).unwrap_or_else(|_| rt::fail(w, \"an array's length is not {n}\"))"
                    ),
                    Collection::Vec | Collection::Slice => items,
                }
            }
            Type::Option(inner) => {
                let (is_some, value) = self.present(inner, e);
                format!(
                    "if {is_some} {{ Some({}) }} else {{ None }}",
                    self.lift(inner, &value, take)
                )
            }
            Type::Result(ok, err) => format!(
                "if {e}.ok {{ Ok({}) }} else {{ Err({}) }}",
                self.lift(ok, &format!("{e}.value"), take),
                self.lift(err, &format!("{e}.error"), take)
            ),
            Type::Tuple(elements) => {
                let all = elements.iter().enumerate();
                let all = all.map(|(n, it)| self.lift(it, &format!("{e}._{n}"), take) + ", ");
                format!("({})", all.collect::<String>())
            }
            Type::Record(i) => format!("lift_{}(&{e}, w, {take})", self.abi.record(*i)),
            Type::Enum(i) => format!("lift_{}(&{e}, w, {take})", self.abi.enumeration(*i)),
            Type::Object(i) => {
                let object = &self.abi.api.objects[*i];
                let holder = self.holder(*i);
                let inner = if object.send { "" } else { ".into_inner()" };
                match (object.copy, self.abi.checked[*i]) {
                    (true, false) => format!("*unsafe {{ {holder}::peek({e}, w) }}"),
                    (true, true) => format!("unsafe {{ {holder}::held({e}) }}{inner}"),
                    (false, _) => format!("unsafe {{ {holder}::taken({e}) }}{inner}"),
                }
            }
            Type::Ref(_, inner) => self.lift(inner, e, take),
            Type::Closure(closure) => self.closure(closure, e),
        }
    }

    /// Whether an `Option<inner>` in C is `Some`, and its value.
    fn present(&self, inner: &Type, e: &str) -> (String, String) {
        match inner.base() {
            Type::Object(_) => (format!("!{e}.is_null()"), e.into()),
            base if Abi::nullable(base) => (format!("!{e}.is_none()"), e.into()),
            _ => (format!("{e}.some"), format!("{e}.value")),
        }
    }

    /// Whether lifting a value of `ty` needs [`Self::reserve`] first.
    fn reserves(&self, ty: &Type) -> bool {
        let mut handles = Vec::new();
        self.abi.api.handles(ty, &mut handles, &mut Vec::new());
        (handles.iter()).any(|i| !self.abi.api.objects[*i].copy || self.abi.checked[*i])
    }

    /// What reserves each value that lifting the C value `e` moves out of a handle, and borrows each that it copies out of a
    /// checked one, so that nothing moves unless every check passes. `is_ending` if the call ends each such value, so that one
    /// which holds a loan may move.
    fn reserve(&self, ty: &Type, e: &str, is_ending: bool) -> String {
        let part = |ty: &Type, e: &str| match self.reserves(ty) {
            true => self.reserve(ty, e, is_ending),
            false => String::new(),
        };
        match ty {
            Type::Object(i) => {
                let object = &self.abi.api.objects[*i];
                let reserve = match (object.copy, object.sync, is_ending) {
                    (true, true, _) => "hold",
                    (true, false, _) => "hold_local",
                    (false, _, true) => "reserve_ending",
                    (false, _, false) => "reserve",
                };
                format!(
                    "unsafe {{ {}::{reserve}({e}, takes, w) }}?;",
                    self.holder(*i)
                )
            }
            Type::Ref(_, inner) => self.reserve(inner, e, is_ending),
            Type::Option(inner) => {
                let (is_some, value) = self.present(inner, e);
                format!("if {is_some} {{ {} }}", part(inner, &value))
            }
            Type::Result(ok, err) => format!(
                "if {e}.ok {{ {} }} else {{ {} }}",
                part(ok, &format!("{e}.value")),
                part(err, &format!("{e}.error"))
            ),
            Type::List(_, item) => format!(
                "for c in unsafe {{ {e}.items(w) }} {{ {} }}",
                part(item, "(*c)")
            ),
            Type::Tuple(elements) => (elements.iter().enumerate())
                .map(|(n, it)| part(it, &format!("{e}._{n}")))
                .collect(),
            _ => String::new(),
        }
    }

    /// What frees the buffers of the C value `e`, which holds a handle, if the call is refused before it takes them.
    fn release(&self, ty: &Type, e: &str) -> String {
        if !self.abi.has_handles(ty) {
            return match self.abi.owns(ty) {
                true => format!("drop({});", self.lift(ty, e, "true")),
                false => String::new(),
            };
        }
        match ty {
            Type::Option(inner) => {
                let (is_some, value) = self.present(inner, e);
                match self.release(inner, &value) {
                    it if it.is_empty() => it,
                    it => format!("if {is_some} {{ {it} }}"),
                }
            }
            Type::Result(ok, err) => {
                let ok = self.release(ok, &format!("{e}.value"));
                let err = self.release(err, &format!("{e}.error"));
                match ok.is_empty() && err.is_empty() {
                    true => String::new(),
                    false => format!("if {e}.ok {{ {ok} }} else {{ {err} }}"),
                }
            }
            Type::Tuple(elements) => (elements.iter().enumerate())
                .map(|(n, it)| self.release(it, &format!("{e}._{n}")))
                .collect(),
            _ => String::new(),
        }
    }

    // ---- Values to C

    /// The C value of the Rust value `e`, which it owns, or copies if `ty` is a borrow. An object that borrows holds `loan`.
    fn lower(&self, ty: &Type, e: &str, loan: Option<&str>) -> String {
        match ty {
            Type::Unit => format!("{{ let () = {e}; }}"),
            Type::Bool | Type::Int(_) | Type::F32 | Type::F64 => e.into(),
            Type::U128 => format!("rt::U128::lower({e})"),
            Type::I128 => format!("rt::U128::lower({e}.cast_unsigned())"),
            Type::String | Type::Str => format!("rt::Buf::string({e})"),
            Type::Vec | Type::Slice => format!("rt::Buf::vec({e})"),
            Type::Array(0) => format!("{} {{ items: [0] }}", self.abi.array(0)),
            Type::Array(n) => format!("{} {{ items: {e} }}", self.abi.array(*n)),
            Type::List(_, item) => format!(
                "rt::List::owned({e}.into_iter().map(|v| {}).collect())",
                self.lower(item, "v", loan)
            ),
            Type::Option(inner) => {
                let value = self.lower(inner, "v", loan);
                if Abi::nullable(inner) {
                    let none = match inner.base() {
                        Type::Object(_) => "::std::ptr::null()",
                        base if Abi::is_buf(base) => "rt::Buf::NONE",
                        _ => "rt::List::NONE",
                    };
                    return format!("match {e} {{ Some(v) => {value}, None => {none} }}");
                }
                let name = self.abi.option(inner);
                let value = match **inner {
                    Type::Unit => String::new(),
                    _ => format!("value: {value}"),
                };
                format!(
                    "match {e} {{ Some(v) => {name} {{ some: true, {value} }}, None => unsafe {{ ::std::mem::zeroed() }} }}"
                )
            }
            Type::Result(ok, err) => {
                let name = self.abi.result(ok, err);
                let side = |is_ok: bool| {
                    let fields = [("value", ok, true), ("error", err, false)];
                    let fields = fields.into_iter().filter(|it| **it.1 != Type::Unit);
                    let fields = fields.map(|(field, ty, side)| match side == is_ok {
                        true => format!("{field}: {}", self.lower(ty, "v", loan)),
                        false => format!("{field}: unsafe {{ ::std::mem::zeroed() }}"),
                    });
                    let fields: Vec<String> = fields.collect();
                    format!("{name} {{ ok: {is_ok}, {} }}", fields.join(", "))
                };
                format!(
                    "match {e} {{ Ok(v) => {}, Err(v) => {} }}",
                    side(true),
                    side(false)
                )
            }
            Type::Tuple(elements) => {
                let names = names("v", elements.len());
                let fields = elements.iter().zip(&names).enumerate();
                let fields: Vec<String> = fields
                    .map(|(n, (it, v))| format!("_{n}: {}", self.lower(it, v, loan)))
                    .collect();
                format!(
                    "{{ let ({},) = {e}; {} {{ {} }} }}",
                    names.join(", "),
                    self.abi.tuple(elements),
                    fields.join(", ")
                )
            }
            Type::Record(i) => format!("lower_{}({e})", self.abi.record(*i)),
            Type::Enum(i) => format!("lower_{}({e})", self.abi.enumeration(*i)),
            Type::Object(i) => {
                let loan = loan.filter(|_| self.abi.api.objects[*i].traits.borrows);
                self.handle(*i, e, loan)
            }
            Type::Ref(_, inner) => match &**inner {
                Type::Str => format!("rt::Buf::vec({e}.as_bytes().to_vec())"),
                Type::Slice => format!("rt::Buf::vec({e}.to_vec())"),
                Type::List(Collection::Slice, item) => {
                    let item = Type::Ref(Mutability::Not, item.clone());
                    format!(
                        "rt::List::owned({e}.iter().map(|v| {}).collect())",
                        self.lower(&item, "v", loan)
                    )
                }
                inner => {
                    let copy = match self.abi.api.auto_copy(inner) {
                        true => format!("(*{e})"),
                        false => format!("::std::clone::Clone::clone(&*{e})"),
                    };
                    self.lower(inner, &copy, loan)
                }
            },
            Type::Closure(_) => String::new(),
        }
    }

    /// The statement that frees the C value `e`, which Rust lowered, if it owns anything.
    fn free(&self, ty: &Type, e: &str) -> Option<String> {
        if !self.abi.owns(ty) {
            return None;
        }
        Some(match ty {
            _ if Abi::is_buf(ty) => format!("unsafe {{ {e}.free() }};"),
            Type::Ref(_, inner) => self.free(inner, e)?,
            Type::List(_, item) => format!(
                "unsafe {{ {e}.free(w, |c| {{ {} }}) }};",
                plant!(self.free(item, "c").unwrap_or_default(), "free-inside" => String::new())
            ),
            Type::Object(i) => format!("unsafe {{ {}::free({e}) }};", self.holder(*i)),
            Type::Option(inner) => {
                let (is_some, value) = self.present(inner, e);
                format!("if {is_some} {{ {} }}", self.free(inner, &value)?)
            }
            Type::Result(ok, err) => format!(
                "if {e}.ok {{ {} }} else {{ {} }}",
                self.free(ok, &format!("{e}.value")).unwrap_or_default(),
                self.free(err, &format!("{e}.error")).unwrap_or_default()
            ),
            Type::Tuple(elements) => (elements.iter().enumerate())
                .filter_map(|(n, it)| self.free(it, &format!("{e}._{n}")))
                .collect(),
            Type::Record(i) => format!("free_{}({e}, w);", self.abi.record(*i)),
            Type::Enum(i) => format!("free_{}({e}, w);", self.abi.enumeration(*i)),
            _ => return None,
        })
    }

    /// The C value `e` with each buffer that a call could take as a view, for C to read what Rust still owns.
    fn view(&self, ty: &Type, e: &str) -> String {
        if !self.abi.owns(ty) {
            return e.into();
        }
        match ty {
            _ if Abi::is_buf(ty) => {
                format!("rt::Buf {{ owner: ::std::ptr::null_mut(), ..{e} }}")
            }
            Type::Ref(_, inner) => self.view(inner, e),
            Type::Option(inner) if Abi::nullable(inner) => self.view(inner, e),
            Type::Option(inner) => format!(
                "{} {{ some: {e}.some, value: {} }}",
                self.abi.option(inner),
                self.view(inner, &format!("{e}.value"))
            ),
            Type::Result(ok, err) => {
                let fields = [("value", ok), ("error", err)];
                let fields = fields.into_iter().filter(|it| **it.1 != Type::Unit);
                let fields: String = fields
                    .map(|(name, it)| {
                        format!(", {name}: {}", self.view(it, &format!("{e}.{name}")))
                    })
                    .collect();
                format!("{} {{ ok: {e}.ok{fields} }}", self.abi.result(ok, err))
            }
            Type::Tuple(elements) => {
                let fields = elements.iter().enumerate();
                let fields: Vec<String> = fields
                    .map(|(n, it)| format!("_{n}: {}", self.view(it, &format!("{e}._{n}"))))
                    .collect();
                format!("{} {{ {} }}", self.abi.tuple(elements), fields.join(", "))
            }
            Type::Record(i) => format!("view_{}(&{e})", self.abi.record(*i)),
            Type::Enum(i) => format!("view_{}(&{e})", self.abi.enumeration(*i)),
            // Rust reads the items of an array that it is passed, and takes none.
            _ => e.into(),
        }
    }

    // ---- Closures

    /// The Rust closure that calls the C function `e` with its data.
    fn closure(&self, closure: &Closure, e: &str) -> String {
        let mut params = Vec::new();
        let mut args = vec!["data.get()".to_string()];
        let mut before = Vec::new();
        let mut after = Vec::new();
        for (n, ty) in closure.params.iter().enumerate() {
            params.push(format!("c{n}: {}", self.rust(ty)));
            if let Type::Ref(_, inner) = ty
                && Abi::is_buf(inner)
            {
                let bytes = if **inner == Type::Str {
                    ".as_bytes()"
                } else {
                    ""
                };
                args.push(format!("rt::Buf::view(c{n}{bytes})"));
                continue;
            }
            before.push(format!(
                "let l{n} = {};",
                self.lower(ty, &format!("c{n}"), None)
            ));
            args.push(self.view(ty, &format!("l{n}")));
            after.extend(self.free(ty, &format!("l{n}")));
        }
        let output = self.abi.closure_output(closure);
        let ret = self.result(&closure.ok, closure.err.as_ref());
        let lifted = match (&output, &closure.err) {
            (Some(_), _) => {
                let call = format!("unsafe {{ f({}, slot.cast()) }}", args.join(", "));
                format!("rt::Slot::<{ret}>::call(w, |slot| {call})")
            }
            (None, None) => {
                let call = format!("unsafe {{ f({}) }}", args.join(", "));
                format!(
                    "{{ let result = {call}; {} }}",
                    self.lift(&closure.ok, "result", "true")
                )
            }
            (None, Some(err)) => {
                let mut sides = Vec::new();
                for (ty, name) in [(&closure.ok, "out"), (err, "err")] {
                    if *ty == Type::Unit {
                        sides.push("()".to_string());
                        continue;
                    }
                    let c = rs(&self.abi.ty(ty));
                    before.push(format!(
                        "let mut {name} = ::std::mem::MaybeUninit::<{c}>::zeroed();"
                    ));
                    args.push(format!("{name}.as_mut_ptr()"));
                    let value = format!("{name}_value");
                    let lifted = self.lift(ty, &value, "true");
                    sides.push(format!(
                        "{{ let {value} = unsafe {{ {name}.assume_init() }}; {lifted} }}"
                    ));
                }
                format!(
                    "if unsafe {{ f({}) }} {{ Ok({}) }} else {{ Err({}) }}",
                    args.join(", "),
                    sides[0],
                    sides[1]
                )
            }
        };
        format!(
            "{{\n\t\tlet f = {e}.unwrap_or_else(|| rt::fail(w, \"a function is null\"));\n\t\t\
             let data = rt::Data::new({e}_data);\n\t\t\
             move |{}| -> {ret} {{\n\t\t\t{}\n\t\t\tlet lifted = {lifted};\n\t\t\t{}\n\t\t\tlifted\n\t\t}}\n\t}}",
            params.join(", "),
            before.join("\n\t\t\t"),
            after.join("\n\t\t\t"),
        )
    }

    fn setters(&mut self, output: &Output) {
        let ret = self.result(&output.ok, output.err.as_ref());
        let set = self.abi.slot_set(output);
        let fail = self.abi.slot_fail(output);
        let wrap = if fail.is_some() { "Ok" } else { "" };
        let setters = [
            (Some(set), Some(&output.ok), wrap),
            (fail, output.err.as_ref(), "Err"),
        ];
        for (sig, ty, wrap) in setters {
            let (Some(sig), Some(ty)) = (sig, ty) else {
                continue;
            };
            let mut params = vec!["slot: *mut c_void".to_string()];
            if *ty != Type::Unit {
                params.push(format!("p0: {}", rs(&self.abi.ty(ty))));
            }
            let value = self.lift(ty, "p0", "true");
            self.function(
                &sig.name,
                &params,
                "()",
                &format!("unsafe {{ rt::Slot::<{ret}>::set(slot.cast(), {wrap}({value}), w) }}"),
            );
        }
    }

    // ---- Records and enums

    fn record(&mut self, i: usize) {
        let abi = self.abi;
        let record = &abi.api.records[i];
        let name = abi.record(i);
        let path = self.path(&record.path);
        if let Some(opaque) = &record.opaque {
            let unit = opaque.unit() * 8;
            let (units, size, align) = (opaque.units(), opaque.size, opaque.align);
            self.structure(&name, &format!("\tpub opaque: [u{unit}; {units}],\n"));
            self.line(format!(
                "// The API says that no byte of it is padding, so C may copy and hold each.\n\
                 const _: () = assert!(::std::mem::size_of::<{path}>() == {size} && ::std::mem::align_of::<{path}>() == {align});\n\
                 fn lift_{name}(c: &{name}, w: &str, take: bool) -> {path} {{\n\
                 \tunsafe {{ c.opaque.as_ptr().cast::<{path}>().read_unaligned() }}\n}}\n\
                 fn lower_{name}(v: {path}) -> {name} {{\n\
                 \tlet mut c = {name} {{ opaque: [0; {units}] }};\n\
                 \tunsafe {{ c.opaque.as_mut_ptr().cast::<{path}>().write_unaligned(v) }};\n\tc\n}}\n"
            ));
        } else {
            let fields: String = (record.fields.iter().enumerate())
                .map(|(n, it)| self.member(&format!("f{n}"), &it.ty))
                .collect();
            self.structure(&name, &fields);
            let pattern = pattern(&path, &record.fields, record.tuple, "f");
            let lifted = self.lifted_fields(&path, &record.fields, record.tuple, "c");
            let lowered = self.lowered_fields(&record.fields);
            self.line(format!(
                "fn lift_{name}(c: &{name}, w: &str, take: bool) -> {path} {{\n\t{lifted}\n}}\n\
                 fn lower_{name}(v: {path}) -> {name} {{\n\tlet {pattern} = v;\n\t{name} {{ {lowered} }}\n}}\n"
            ));
            if abi.owns(&Type::Record(i)) {
                let freed = self.freed_fields(&record.fields, "c");
                let viewed = self.viewed_fields(&record.fields, "c");
                self.line(format!(
                    "fn free_{name}(c: {name}, w: &str) {{\n\t{freed}\n}}\n\
                     fn view_{name}(c: &{name}) -> {name} {{\n\t{name} {{ {viewed} }}\n}}\n"
                ));
            }
        }
        self.type_functions(&Type::Record(i));
    }

    fn lifted_fields(&self, path: &str, fields: &[Field], tuple: bool, c: &str) -> String {
        let values = fields.iter().enumerate();
        let values: Vec<String> = values
            .map(|(n, it)| self.lift(&it.ty, &format!("{c}.f{n}"), "take"))
            .collect();
        built(path, fields, tuple, &values)
    }

    fn lowered_fields(&self, fields: &[Field]) -> String {
        (fields.iter().enumerate())
            .map(|(n, it)| format!("f{n}: {}, ", self.lower(&it.ty, &format!("f{n}"), None)))
            .collect()
    }

    fn freed_fields(&self, fields: &[Field], c: &str) -> String {
        (fields.iter().enumerate())
            .filter_map(|(n, it)| self.free(&it.ty, &format!("{c}.f{n}")))
            .collect()
    }

    fn viewed_fields(&self, fields: &[Field], c: &str) -> String {
        (fields.iter().enumerate())
            .map(|(n, it)| format!("f{n}: {}, ", self.view(&it.ty, &format!("{c}.f{n}"))))
            .collect()
    }

    fn enumeration(&mut self, i: usize) {
        let abi = self.abi;
        let it = &abi.api.enums[i];
        let name = abi.enumeration(i);
        let path = self.path(&it.path);
        let variant = |v: &crate::ir::Variant| format!("{path}::{}", ident(&v.name));
        let mut lifts = String::new();
        let mut lowers = String::new();
        if it.plain() {
            self.line(format!("pub type {name} = i32;\n"));
            // The header has the numbers that Rattle's source gives the variants, and Rust's own have to be the same.
            for v in &it.variants {
                let at = built(&variant(v), &v.fields, v.tuple, &[]);
                self.line(format!(
                    "const _: () = assert!({at} as i128 == {});",
                    v.discriminant
                ));
            }
            for v in &it.variants {
                let n = v.discriminant;
                // Rust gives C another variant's number.
                let n = plant!(n, "variant-number" => it.variants[0].discriminant);
                let at = built(&variant(v), &v.fields, v.tuple, &[]);
                let _ = writeln!(lifts, "\t\t{n} => {at},");
                let _ = writeln!(lowers, "\t\t{at} => {n},");
            }
            self.line(format!(
                "fn lift_{name}(c: &{name}, w: &str, take: bool) -> {path} {{\n\tmatch *c {{\n{lifts}\t\t_ => rt::fail(w, \"no variant of {name} has this value\"),\n\t}}\n}}\n\
                 fn lower_{name}(v: {path}) -> {name} {{\n\tmatch v {{\n{lowers}\t}}\n}}\n"
            ));
            return self.type_functions(&Type::Enum(i));
        }
        // Neither name can be another item's, which has no two `_` in a row.
        let union = format!("{name}__fields");
        let mut members = String::new();
        let mut frees = String::new();
        let mut views = String::new();
        for (n, v) in it.variants.iter().enumerate() {
            let path = variant(v);
            let member = format!("v{n}");
            let at = pattern(&path, &v.fields, v.tuple, "f");
            if v.fields.is_empty() {
                let _ = writeln!(lifts, "\t\t{n} => {at},");
                let _ = writeln!(
                    lowers,
                    "\t\t{at} => {name} {{ tag: {n}, fields: unsafe {{ ::std::mem::zeroed() }} }},"
                );
                let _ = writeln!(views, "\t\t{n} => *c,");
                continue;
            }
            let payload = abi.payload(i, &v.name);
            let fields: String = (v.fields.iter().enumerate())
                .map(|(n, it)| self.member(&format!("f{n}"), &it.ty))
                .collect();
            self.structure(&payload, &fields);
            let _ = writeln!(members, "\tpub {member}: {payload},");
            let read = format!("let c = unsafe {{ c.fields.{member} }};");
            let _ = writeln!(
                lifts,
                "\t\t{n} => {{ {read} {} }}",
                self.lifted_fields(&path, &v.fields, v.tuple, "c")
            );
            let _ = writeln!(
                lowers,
                "\t\t{at} => {name} {{ tag: {n}, fields: {union} {{ {member}: {payload} {{ {} }} }} }},",
                self.lowered_fields(&v.fields)
            );
            let _ = writeln!(
                frees,
                "\t\t{n} => {{ {read} {} }}",
                self.freed_fields(&v.fields, "c")
            );
            let _ = writeln!(
                views,
                "\t\t{n} => {{ {read} {name} {{ tag: {n}, fields: {union} {{ {member}: {payload} {{ {} }} }} }} }}",
                self.viewed_fields(&v.fields, "c")
            );
        }
        self.line(format!(
            "#[repr(C)]\n#[derive(Clone, Copy)]\npub union {union} {{\n{members}}}\n"
        ));
        self.structure(&name, &format!("\tpub tag: i32,\n\tpub fields: {union},\n"));
        let unknown = format!("_ => rt::fail(w, \"no variant of {name} has this tag\"),");
        self.line(format!(
            "fn lift_{name}(c: &{name}, w: &str, take: bool) -> {path} {{\n\tmatch c.tag {{\n{lifts}\t\t{unknown}\n\t}}\n}}\n\
             fn lower_{name}(v: {path}) -> {name} {{\n\tmatch v {{\n{lowers}\t}}\n}}\n"
        ));
        if abi.owns(&Type::Enum(i)) {
            self.line(format!(
                "fn free_{name}(c: {name}, w: &str) {{\n\tmatch c.tag {{\n{frees}\t\t_ => {{}}\n\t}}\n}}\n\
                 fn view_{name}(c: &{name}) -> {name} {{\n\tmatch c.tag {{\n{views}\t\t_ => *c,\n\t}}\n}}\n"
            ));
        }
        self.type_functions(&Type::Enum(i));
    }

    // ---- Functions of types

    /// What [`Abi::type_functions`] names.
    fn type_functions(&mut self, ty: &Type) {
        let abi = self.abi;
        let rust = self.rust(ty);
        let object = match ty {
            Type::Object(i) => Some(*i),
            _ => None,
        };
        for sig in abi.type_functions(ty) {
            let part = sig.name.rsplit('_').next().unwrap_or_default();
            let names: Vec<&str> = match part {
                "eq" => vec!["a", "b"],
                _ => vec!["this"],
            };
            let mut params: Vec<String> = names
                .iter()
                .zip(&sig.params)
                .map(|(name, (_, ty))| format!("{name}: {}", rs(ty)))
                .collect();
            let ret = rs(&sig.ret);
            let mut binds = String::new();
            let mut all = Vec::new();
            for (n, c) in names.iter().enumerate() {
                match object {
                    Some(i) if !matches!(part, "free" | "drop") => {
                        let (borrow, _, deref) = self.borrow(i, Mutability::Not, c, &sig.name);
                        let _ = write!(binds, "let b{n} = {borrow};\n\t");
                        all.push(format!("&{deref}b{n}"));
                    }
                    _ => {
                        let c = format!("unsafe {{ *{c} }}");
                        all.push(format!("&{}", self.lift(ty, &c, "false")));
                    }
                }
            }
            let body = match (part, object) {
                ("free", Some(i)) => format!("unsafe {{ {}::free(this) }}", self.holder(i)),
                ("free", None) => {
                    let free = self.free(ty, "unsafe { this.read() }").unwrap_or_default();
                    format!("if !this.is_null() {{ {free} }}")
                }
                ("drop", Some(i)) => {
                    format!("unsafe {{ {}::close(this, w) }}?", self.holder(i))
                }
                ("clone", Some(i)) => {
                    let clone = format!("<{rust} as ::std::clone::Clone>::clone({})", all[0]);
                    let loan = abi.held[i].then_some("b0.loan()");
                    format!("{binds}{}", self.handle(i, &clone, loan))
                }
                ("eq", _) => format!(
                    "{binds}<{rust} as ::std::cmp::PartialEq>::eq({}, {})",
                    all[0], all[1]
                ),
                _ => format!(
                    "{binds}rt::Buf::string(::std::format!(\"{{:?}}\", {}))",
                    all[0]
                ),
            };
            if sig.has_status() {
                params.push("status: *mut i32".into());
                let home = object.and_then(|i| self.home(&Type::Object(i), names[0]));
                let before = away(&sig.name, &params, home.as_slice());
                // A drop on another thread is queued there.
                let before = if part == "drop" {
                    String::new()
                } else {
                    before
                };
                self.checked(&sig.name, &params, &ret, &before, &body);
            } else {
                self.function(&sig.name, &params, &ret, &body);
            }
        }
    }

    // ---- Functions

    /// The thread that the value of the handle in the C value `e` stays on, if it has one: an `Option<&rt::Thread>`.
    fn home(&self, ty: &Type, e: &str) -> Option<String> {
        let object = match ty {
            Type::Option(inner) | Type::Ref(_, inner) => inner.base(),
            ty => ty,
        };
        match object {
            Type::Object(i) if !self.abi.api.objects[*i].send => {
                Some(format!("unsafe {{ {}::owner({e}) }}", self.holder(*i)))
            }
            _ => None,
        }
    }

    /// As [`Self::home`], of a checked borrow.
    fn ref_home(&self, lent: Lent, e: &str) -> Option<String> {
        match lent {
            Lent::Object(i) if !self.abi.api.objects[i].sync => {
                Some(format!("unsafe {{ {}::ref_owner({e}) }}", self.holder(i)))
            }
            _ => None,
        }
    }

    /// One form of `function`: the plain one, or its twin.
    fn export(
        &mut self,
        function: &Function,
        owner: Option<&Type>,
        export: &Export,
        twin: Option<&Twin>,
    ) {
        let sig = &export.call;
        let name = &sig.name;
        let mut steps = Steps::default();
        let mut args = Vec::new();
        let mut homes = Vec::new();
        // The Rust name of each C parameter, as a C name may be a Rust keyword.
        let mut locals = Vec::new();
        // What Rust writes back once the call returned.
        let mut writes = Vec::new();
        let lends = |arg: Arg| {
            let mut loans = function.loans.iter();
            function.holds && loans.any(|it| it.lenders.contains(&arg))
        };
        // What a returned value goes on borrowing.
        let mut kept = Vec::new();

        if let (Some(receiver), Some(owner)) = (function.receiver, owner) {
            locals.push("this".to_string());
            let m = match receiver {
                Receiver::Mut => Mutability::Mut,
                _ => Mutability::Not,
            };
            let lent = twin.and_then(|it| it.receiver);
            let as_param = match receiver {
                Receiver::Owned => owner.clone(),
                _ => Type::Ref(m, Box::new(owner.clone())),
            };
            let is_object = matches!(owner, Type::Object(_));
            let made = if let Some(lent) = lent {
                homes.extend(self.ref_home(lent, "this"));
                self.lent(lent, m, sig, 0, "a_self", name)
            } else if is_object {
                homes.extend(self.home(owner, "this"));
                if lends(Arg::Receiver) && receiver != Receiver::Owned {
                    kept.push("a_self".to_string());
                    self.kept(owner, "this", "a_self", name)
                } else {
                    self.argument(&as_param, "this", "a_self", name)
                }
            } else {
                if lends(Arg::Receiver) && receiver != Receiver::Owned {
                    kept.push("a_self".to_string());
                }
                let value = self.lift(owner, "unsafe { *this }", "false");
                let (bind, pass) = match (receiver, lends(Arg::Receiver)) {
                    (Receiver::Owned, _) => ("let a_self", "a_self"),
                    (Receiver::Ref, false) => ("let a_self", "&a_self"),
                    (Receiver::Ref, true) => ("let a_self", "unsafe { a_self.lent() }"),
                    (Receiver::Mut, _) => ("let mut a_self", "&mut a_self"),
                };
                let value = match kept.is_empty() {
                    true => value,
                    false => format!("rt::Kept::<{}>::new({value})", self.rust(owner)),
                };
                if receiver == Receiver::Mut {
                    let free = self
                        .free(owner, "unsafe { this.read() }")
                        .unwrap_or_default();
                    let new = self.lower(owner, "a_self", None);
                    // What the caller still held of the old value goes once nothing reads it.
                    writes.push(format!(
                        "let new_self = {new};\n\t{free}\n\tunsafe {{ this.write(new_self) }};"
                    ));
                }
                Made {
                    reserve: String::new(),
                    bind: format!("{bind} = {value};"),
                    pass: pass.into(),
                    is_checked: false,
                }
            };
            self.note_end(owner, receiver == Receiver::Owned, "this", &mut steps);
            steps.add(&made);
            args.push(made.pass);
        }
        let mut outs = Vec::new();
        for (n, param) in function.params.iter().enumerate() {
            let (c, local) = (format!("p{n}"), format!("a{n}"));
            let place = locals.len();
            locals.push(c.clone());
            let ty = &param.ty;
            if matches!(ty.base(), Type::Closure(_)) {
                locals.push(format!("{c}_data"));
            }
            let lent = twin.and_then(|it| it.params[n]);
            let made = if let Some(lent) = lent {
                let m = match ty {
                    Type::Ref(m, _) => *m,
                    _ => Mutability::Not,
                };
                homes.extend(self.ref_home(lent, &c));
                self.lent(lent, m, sig, place, &local, name)
            } else if let (true, Type::Ref(_, inner)) = (lends(Arg::Param(n)), ty) {
                kept.push(local.clone());
                homes.extend(self.home(ty, &c));
                self.kept(inner, &c, &local, name)
            } else {
                homes.extend(self.home(ty, &c));
                self.argument(ty, &c, &local, name)
            };
            if !made.reserve.is_empty() {
                let release = self.release(ty, &c);
                steps
                    .releases
                    .extend((!release.is_empty()).then_some(release));
            }
            self.note_end(ty, true, &c, &mut steps);
            if let (Type::Ref(_, inner), true) = (ty, ty.written()) {
                outs.push(format!("{c}_out"));
                writes.push(format!(
                    "unsafe {{ rt::write::<{}>({c}_out.cast(), || {}) }};",
                    rs(&self.abi.ty(&owned(ty))),
                    self.lower(inner, &local, None)
                ));
            }
            steps.add(&made);
            args.push(made.pass);
        }
        locals.append(&mut outs);
        // The outs of what it returns, and the status, are its last.
        let rest = sig.params.iter().skip(locals.len());
        locals.extend(rest.map(|it| it.0.clone()));

        let call = self.call(function, owner, &args);
        let loan =
            (!kept.is_empty()).then(|| format!("Some(rt::Loan::new(({},)))", kept.join(", ")));
        let finish = self.finish(function, twin, loan.as_deref());
        let mut body = steps.lines();
        body.push(format!("let result = {call};"));
        // What it returns may borrow what the ended values did, so they end after its copy is made.
        plant!(&mut writes, "end-first" => &mut body).append(&mut steps.ends);
        match writes.is_empty() {
            true => body.push(finish),
            false => {
                body.push(format!("let returned = {{ {finish} }};"));
                body.append(&mut writes);
                body.push("returned".into());
            }
        }
        let params: Vec<String> = (locals.iter().zip(&sig.params))
            .map(|(name, (_, ty))| format!("{name}: {}", rs(ty)))
            .collect();
        let ret = rs(&sig.ret);
        let before = away(name, &params, &homes);
        let body = body.join("\n\t");
        match sig.has_status() {
            true => self.checked(name, &params, &ret, &before, &body),
            false => self.function(name, &params, &ret, &body),
        }
        if export.homed {
            self.homed(sig, &params, &ret, &homes);
        }
    }

    /// Notes that the call ends the value of a handle that may hold a loan, which then ends with it, or takes a copy of one.
    fn note_end(&self, ty: &Type, is_owned: bool, c: &str, steps: &mut Steps) {
        let objects = &self.abi.api.objects;
        let mut handles = Vec::new();
        if is_owned {
            self.abi.api.handles(ty, &mut handles, &mut Vec::new());
        }
        steps.is_borrowing |=
            (handles.iter()).any(|i| objects[*i].copy && objects[*i].traits.borrows);
        if let Type::Object(i) = ty
            && is_owned
            && self.abi.held[*i]
            && !self.abi.api.objects[*i].copy
        {
            steps
                .ends
                .push(format!("unsafe {{ {}::end({c}) }};", self.holder(*i)));
        }
    }

    /// The twin of `sig` that runs it on a home, unless a handle that it takes has one.
    fn homed(&mut self, sig: &Sig, params: &[String], ret: &str, homes: &[String]) {
        let name = &sig.name;
        let args = params_as_args(params);
        let present = match homes {
            [] => String::new(),
            homes => format!(
                "if {}.is_some() {{\n\t\treturn unsafe {{ {name}({args}) }};\n\t}}\n\t",
                first(homes)
            ),
        };
        self.function(
            &sig.homed().name,
            params,
            ret,
            &format!("{present}unsafe {{ rt::Thread::on_home(move || {name}({args})) }}"),
        );
    }

    /// An argument that a returned value goes on borrowing: a handle's borrow, or a copy.
    fn kept(&self, inner: &Type, c: &str, local: &str, name: &str) -> Made {
        let shared = match inner {
            Type::Object(i) if !self.is_plain(*i) => Some(*i),
            _ => None,
        };
        let (value, is_checked) = match shared {
            Some(i) => (
                format!(
                    "unsafe {{ {}::borrow_arc({c}, w) }}?.held_by(c\"{name}\")",
                    self.holder(i)
                ),
                true,
            ),
            None => {
                let value = match inner {
                    Type::Object(_) => self.lift(inner, c, "true"),
                    // Taken once lifted, so that no buffer leaks.
                    inner => self.lift(inner, c, "true"),
                };
                (
                    format!("rt::Kept::<{}>::new({value})", self.rust(inner)),
                    false,
                )
            }
        };
        Made {
            reserve: String::new(),
            bind: format!("let {local} = {value};"),
            pass: format!("unsafe {{ {local}.lent() }}"),
            is_checked,
        }
    }

    /// An argument that crosses as a checked borrow, which the C parameter at `place` is.
    fn lent(
        &self,
        lent: Lent,
        m: Mutability,
        sig: &Sig,
        place: usize,
        local: &str,
        name: &str,
    ) -> Made {
        let c = match place {
            0 if local == "a_self" => "this".to_string(),
            _ => local.replacen('a', "p", 1),
        };
        let ty = sig.params.get(place).map(|it| &it.1);
        let (value, pass) = match (lent, ty) {
            (_, Some(Ty::BytesArg | Ty::StrArg)) => {
                (format!("unsafe {{ {c}.lift(w) }}?"), format!("&*{local}"))
            }
            (Lent::Str, _) => (
                format!("unsafe {{ rt::UsedStr::of({c}, w) }}?"),
                format!("&*{local}"),
            ),
            (Lent::Bytes, _) => (
                format!("unsafe {{ rt::UsedBytes::of({c}, w) }}?"),
                format!("&*{local}"),
            ),
            (Lent::Object(i), _) => {
                let object = &self.abi.api.objects[i];
                let holder = self.holder(i);
                let deref = if object.send { "*" } else { "**" };
                match m {
                    Mutability::Not => {
                        let used = if object.sync { "used" } else { "used_local" };
                        (
                            format!("unsafe {{ {holder}::{used}({c}, w) }}?"),
                            format!("&{deref}{local}"),
                        )
                    }
                    Mutability::Mut => (
                        format!("unsafe {{ {holder}::used_mut({c}, w) }}?.held_by(c\"{name}\")"),
                        format!("&mut {deref}{local}"),
                    ),
                }
            }
        };
        Made {
            reserve: String::new(),
            bind: format!("let mut {local} = {value};"),
            pass,
            is_checked: true,
        }
    }

    /// Any other argument, of the C value `c`.
    fn argument(&self, ty: &Type, c: &str, local: &str, name: &str) -> Made {
        let mut is_checked = false;
        let (bind, pass) = match ty {
            Type::Ref(m, inner) => match (&**inner, m) {
                (Type::Object(i), m) => {
                    let (borrow, may_fail, deref) = self.borrow(*i, *m, c, name);
                    is_checked = may_fail;
                    let pass = match m {
                        Mutability::Not => format!("&{deref}{local}"),
                        Mutability::Mut => format!("&mut {deref}{local}"),
                    };
                    (format!("let mut {local} = {borrow};"), pass)
                }
                (Type::Closure(closure), m) => {
                    let mutable = if *m == Mutability::Mut { "mut " } else { "" };
                    (
                        format!("let mut {local} = {};", self.closure(closure, c)),
                        format!("&{mutable}{local}"),
                    )
                }
                (Type::Str, _) => (
                    format!("let {local} = unsafe {{ {c}.hold(w) }};"),
                    format!("{local}.str(w)"),
                ),
                (Type::Slice, Mutability::Not) => (
                    format!("let {local} = unsafe {{ {c}.hold(w) }};"),
                    format!("{local}.bytes()"),
                ),
                (Type::List(Collection::Slice, item), Mutability::Not) if item.scalar() => (
                    format!("let {local} = unsafe {{ {c}.items(w) }};"),
                    local.to_string(),
                ),
                (inner, m) => {
                    let mutable = if *m == Mutability::Mut { "mut " } else { "" };
                    (
                        format!("let mut {local} = {};", self.lift(inner, c, "true")),
                        format!("&{mutable}{local}"),
                    )
                }
            },
            Type::Option(option) if let Type::Ref(m, inner) = &**option => {
                let (is_some, _) = self.present(inner, c);
                match &**inner {
                    Type::Object(i) => {
                        let (borrow, may_fail, deref) = self.borrow(*i, *m, c, name);
                        is_checked = may_fail;
                        let pass = match m {
                            Mutability::Not => format!("{local}.as_ref().map(|v| &*{deref}v)"),
                            Mutability::Mut => format!("{local}.as_mut().map(|v| &mut *{deref}v)"),
                        };
                        (
                            format!(
                                "let mut {local} = if {is_some} {{ Some({borrow}) }} else {{ None }};"
                            ),
                            pass,
                        )
                    }
                    Type::Str | Type::Slice => {
                        let view = if **inner == Type::Str {
                            "str(w)"
                        } else {
                            "bytes()"
                        };
                        (
                            format!(
                                "let {local} = if {is_some} {{ Some(unsafe {{ {c}.hold(w) }}) }} else {{ None }};"
                            ),
                            format!("{local}.as_ref().map(|v| v.{view})"),
                        )
                    }
                    _ => {
                        let pass = match &**inner {
                            Type::List(Collection::Slice, _) => "as_deref",
                            _ => "as_ref",
                        };
                        (
                            format!("let {local} = {};", self.lift(ty, c, "true")),
                            format!("{local}.{pass}()"),
                        )
                    }
                }
            }
            ty => (
                format!("let {local} = {};", self.lift(ty, c, "true")),
                local.to_string(),
            ),
        };
        let is_borrow = matches!(ty, Type::Ref(_, inner) if matches!(**inner, Type::Object(_)))
            || matches!(ty, Type::Option(it) if matches!(**it, Type::Ref(..)) && matches!(it.base(), Type::Object(_)));
        let reserve = match !is_borrow && self.reserves(ty) {
            // A value that the call takes ends in it, with any loan that it holds.
            true => self.reserve(ty, c, matches!(ty, Type::Object(i) if self.abi.held[*i])),
            false => String::new(),
        };
        Made {
            reserve,
            bind,
            pass,
            is_checked,
        }
    }

    /// The call, or what stands for one.
    fn call(&self, function: &Function, owner: Option<&Type>, args: &[String]) -> String {
        let ty = owner.map_or(String::new(), |it| self.rust(it));
        let path = owner
            .and_then(|it| self.abi.api.path(it))
            .map(|it| self.path(it));
        let path = path.unwrap_or_default();
        let args = &swapped(function, args)[..];
        let source = |n: usize| self.rust(&function.params[n].ty);
        match &function.access {
            Access::Call => {
                let callee = match owner {
                    Some(_) => format!("<{ty}>::{}", ident(function.name())),
                    None => self.path(&function.path),
                };
                format!("{callee}({})", args.join(", "))
            }
            Access::From { fallible: true } => format!(
                "<{ty} as ::std::convert::TryFrom<{}>>::try_from({})",
                source(0),
                args[0]
            ),
            Access::From { fallible: false } => {
                format!(
                    "<{ty} as ::std::convert::From<{}>>::from({})",
                    source(0),
                    args[0]
                )
            }
            Access::Into => format!(
                "<{} as ::std::convert::From<{ty}>>::from({})",
                self.rust(&function.ok),
                args[0]
            ),
            Access::Make(variant) => {
                let (path, fields, tuple) = self.shape(owner, variant.as_deref(), &path);
                built(&path, fields, tuple, args)
            }
            Access::Which => {
                let variants = self.variants(owner);
                let arms = variants.iter().enumerate();
                let arms: String = arms
                    .map(|(n, it)| format!("{path}::{} {{ .. }} => {n}, ", ident(&it.name)))
                    .collect();
                format!("match {} {{ {arms} }}", args[0])
            }
            Access::Take(variant) => {
                let (at, fields, tuple) = self.shape(owner, variant.as_deref(), &path);
                let names = names("f", fields.len());
                let values = match &names[..] {
                    [one] => one.clone(),
                    all => format!("({})", all.join(", ")),
                };
                let at = pattern(&at, fields, tuple, "f");
                match variant {
                    None => format!("{{ let {at} = {}; {values} }}", args[0]),
                    Some(_) => {
                        let other = match self.variants(owner).len() {
                            1 => "",
                            _ => "_ => None,",
                        };
                        format!("match {} {{ {at} => Some({values}), {other} }}", args[0])
                    }
                }
            }
        }
    }

    /// The variants of the object that `owner` is, if it is an enum.
    fn variants(&self, owner: Option<&Type>) -> &[crate::ir::Variant] {
        match owner {
            Some(Type::Object(i)) => &self.abi.api.objects[*i].variants,
            _ => &[],
        }
    }

    /// The path and the fields of a variant of the object that `owner` is, or of the struct that it is.
    fn shape(
        &self,
        owner: Option<&Type>,
        variant: Option<&str>,
        path: &str,
    ) -> (String, &[Field], bool) {
        let mut variants = self.variants(owner).iter();
        match variants.find(|it| variant.is_none_or(|name| it.name == name)) {
            Some(it) if variant.is_some() => {
                (format!("{path}::{}", ident(&it.name)), &it.fields, it.tuple)
            }
            Some(it) => (path.to_string(), &it.fields, it.tuple),
            None => (path.to_string(), &[], false),
        }
    }

    /// What hands the call's `result` to C: returns it, or for a `Result` or a tuple writes it through its outs. A borrow that
    /// a twin returns is read before any lender lends it, as that ends what a `&mut` lent before.
    fn finish(&self, function: &Function, twin: Option<&Twin>, loan: Option<&str>) -> String {
        let is_tuple = matches!(function.ok, Type::Tuple(_));
        let is_returned = function.err.is_none() && !is_tuple;
        let slots: Vec<_> = function.slots().collect();
        let mut reads = Vec::new();
        let mut makes = Vec::new();
        let mut error = String::new();
        for (n, (ty, loans)) in slots.iter().enumerate() {
            let is_err = function.err.is_some() && n + 1 == slots.len();
            let (v, out) = match (is_err, is_tuple) {
                (true, _) => ("v".to_string(), "err".to_string()),
                (false, true) => (format!("v{n}"), format!("out{n}")),
                (false, false) => ("v".to_string(), "out".to_string()),
            };
            let back = twin.and_then(|it| it.returns[n]);
            let (read, make) = match back {
                Some(back) => {
                    let Some(twin) = twin else { continue };
                    let (read, made) = self.borrowed(function, twin, back, &loans.lenders);
                    let carrier = rs(&self.abi.ref_ty(back.m, back.lent));
                    let read = format!("let slot{n} = {{ let v = {v}; {read} }};");
                    let made = format!("{{ let slot = slot{n}; {made} }}");
                    let make = match is_returned {
                        true => made,
                        false => format!(
                            "let made = {made}; unsafe {{ rt::write::<{carrier}>({out}.cast(), || made) }};"
                        ),
                    };
                    (read, make)
                }
                None if **ty == Type::Unit && !is_returned => {
                    (format!("let () = {v};"), String::new())
                }
                None => {
                    let lowered = self.lower(ty, &v, loan);
                    match is_returned {
                        true => (String::new(), lowered),
                        false => (
                            format!(
                                "unsafe {{ rt::write::<{}>({out}.cast(), || {lowered}) }};",
                                rs(&self.abi.ty(&owned(ty)))
                            ),
                            String::new(),
                        ),
                    }
                }
            };
            match is_err {
                true => error = format!("{read} {make}"),
                false => {
                    reads.push(read);
                    makes.push(make);
                }
            }
        }
        if let Type::Tuple(elements) = &function.ok {
            reads.insert(
                0,
                format!("let ({},) = v;", names("v", elements.len()).join(", ")),
            );
        }
        reads.append(&mut makes);
        reads.retain(|it| !it.is_empty());
        let success = reads.join("\n\t");
        match function.err {
            None => format!("let v = result;\n\t{success}"),
            Some(_) => format!(
                "match result {{\n\t\tOk(v) => {{ {success} true }}\n\t\tErr(v) => {{ {error} false }}\n\t}}"
            ),
        }
    }

    /// How a borrow `v` that a twin returns crosses: what reads its address and length, and what then makes the C value of
    /// them, lent by `lenders`.
    fn borrowed(
        &self,
        function: &Function,
        twin: &Twin,
        back: Back,
        lenders: &[Arg],
    ) -> (String, String) {
        let objects = &self.abi.api.objects;
        let is_send = |lent: Lent| !matches!(lent, Lent::Object(i) if !objects[i].send);
        let is_sync = |lent: Lent| !matches!(lent, Lent::Object(i) if !objects[i].sync);
        // The locks of lenders that are `Send` but not `Sync` keep a borrow on one thread at a time, so a call may act as the
        // one that made it.
        let mut is_acting = is_send(back.lent);
        let mut lends = Vec::new();
        for lender in lenders {
            let (local, lent, m) = match lender {
                Arg::Static => continue,
                Arg::Receiver => {
                    let m = match function.receiver {
                        Some(Receiver::Mut) => Mutability::Mut,
                        _ => Mutability::Not,
                    };
                    ("a_self".to_string(), twin.receiver, m)
                }
                Arg::Param(n) => {
                    let m = match function.params[*n].ty {
                        Type::Ref(m, _) => m,
                        _ => Mutability::Not,
                    };
                    (format!("a{n}"), twin.params[*n], m)
                }
            };
            let Some(lent) = lent else { continue };
            is_acting &= is_send(lent) && !is_sync(lent);
            lends.push(match m {
                Mutability::Not => format!("{local}.lends()"),
                Mutability::Mut => format!("{local}.lends_mut({})", !is_sync(lent)),
            });
        }
        let lends = lends.join(", ");
        // The type is written out, so that `v` can't deref to another than the next call reads.
        let (ty, len) = match back.lent {
            Lent::Str => ("str".to_string(), "v.len()"),
            Lent::Bytes => ("[u8]".to_string(), "v.len()"),
            Lent::Object(i) => (self.rust(&Type::Object(i)), "0"),
        };
        let address = match back.m {
            Mutability::Not => format!("::std::ptr::from_ref::<{ty}>(v).cast()"),
            Mutability::Mut => format!("::std::ptr::from_mut::<{ty}>(v).cast_const().cast()"),
        };
        let made = match back.m {
            Mutability::Mut => {
                format!("rt::Ref::new_mut(p, n, &[{lends}], {})", is_send(back.lent))
            }
            Mutability::Not if !is_sync(back.lent) => {
                format!("rt::Ref::new_local(p, n, &[{lends}], {is_acting})")
            }
            Mutability::Not => format!("rt::Ref::new(p, n, &[{lends}])"),
        };
        let wrap = |raw: &str| match back.lent {
            Lent::Str => format!("rt::StrRef {{ bytes: rt::BytesRef {{ raw: {raw} }} }}"),
            Lent::Bytes => format!("rt::BytesRef {{ raw: {raw} }}"),
            Lent::Object(_) => raw.to_string(),
        };
        let read = format!("let n: usize = {len}; let p: *const c_void = {address}; (p, n)");
        match back.optional {
            false => (read, format!("let (p, n) = slot; {}", wrap(&made))),
            true => (
                format!("match v {{ Some(v) => Some({{ {read} }}), None => None }}"),
                format!(
                    "match slot {{ Some((p, n)) => {}, None => {} }}",
                    wrap(&made),
                    wrap("rt::Ref::none()")
                ),
            ),
        }
    }
}

/// The arguments in the order that Rust takes them.
fn swapped(function: &Function, args: &[String]) -> Vec<String> {
    let mut args = args.to_vec();
    // Of one type, or rustc sees it.
    let is_alike = matches!(&function.params[..], [one, two, ..] if one.ty == two.ty);
    if is_alike && plant!(false, "argument-swap" => true) {
        // A receiver comes before them.
        let first = args.len() - function.params.len();
        args.swap(first, first + 1);
    }
    args
}

/// The first of `homes` that there is.
fn first(homes: &[String]) -> String {
    let mut homes = homes.iter();
    let first = homes.next().cloned().unwrap_or_default();
    homes.fold(first, |all, it| format!("{all}.or_else(|| {it})"))
}

/// What runs the C function `name` on the thread of the first of `homes` that there is, if Rust owns that thread and it is
/// another.
fn away(name: &str, params: &[String], homes: &[String]) -> String {
    match homes {
        [] => String::new(),
        homes => format!(
            "if let Some(home) = {}.filter(|it| it.away()) {{\n\t\treturn unsafe {{ home.run(move || {name}({})) }};\n\t}}\n\t",
            first(homes),
            params_as_args(params)
        ),
    }
}

fn params_as_args(params: &[String]) -> String {
    let names = params.iter().map(|it| it.split(": ").next().unwrap_or(it));
    names.collect::<Vec<_>>().join(", ")
}

fn names(stem: &str, n: usize) -> Vec<String> {
    (0..n).map(|n| format!("{stem}{n}")).collect()
}

/// The pattern of a struct or variant at `path`, which binds field `n` as `<stem><n>`.
fn pattern(path: &str, fields: &[Field], tuple: bool, stem: &str) -> String {
    built(path, fields, tuple, &names(stem, fields.len()))
}

/// The expression that makes a struct or variant at `path` of `values`.
fn built(path: &str, fields: &[Field], tuple: bool, values: &[String]) -> String {
    match (tuple, fields) {
        (_, []) => format!("{path} {{}}"),
        (true, _) => format!("{path}({})", values.join(", ")),
        (false, _) => {
            let all = fields.iter().zip(values);
            let all: Vec<String> = all
                .map(|(it, v)| format!("{}: {v}", ident(&it.name)))
                .collect();
            format!("{path} {{ {} }}", all.join(", "))
        }
    }
}

/// `name` as a Rust identifier.
fn ident(name: &str) -> String {
    const WORDS: &str = " abstract as async await become box break const continue do dyn else enum extern false final fn for gen \
        if impl in let loop macro match mod move mut override priv pub ref return static struct trait true try type typeof unsafe \
        unsized use virtual where while yield ";
    match WORDS.contains(&format!(" {name} ")) {
        true => format!("r#{name}"),
        false => name.into(),
    }
}

/// The Rust of a C type.
pub fn rs(ty: &Ty) -> String {
    match ty {
        Ty::Void => "()".into(),
        Ty::Bool => "bool".into(),
        Ty::Int(int) => int.rust().into(),
        Ty::F32 => "f32".into(),
        Ty::F64 => "f64".into(),
        Ty::Buf => "rt::Buf".into(),
        Ty::U128 => "rt::U128".into(),
        Ty::Struct(name) | Ty::Enum(name) => name.clone(),
        Ty::Handle { .. } => "*const c_void".into(),
        Ty::Slot(_) | Ty::Data => "*mut c_void".into(),
        Ty::Status => "i32".into(),
        Ty::Out(it) | Ty::InOut(it) => format!("*mut {}", rs(it)),
        Ty::In(it) => format!("*const {}", rs(it)),
        Ty::Fn(params, ret) => {
            let params: String = params.iter().map(|it| format!(", {}", rs(it))).collect();
            format!(
                "::std::option::Option<unsafe extern \"C\" fn(*mut c_void{params}) -> {}>",
                rs(ret)
            )
        }
        Ty::Ref(_) => "rt::Ref".into(),
        Ty::BytesRef | Ty::BytesMut => "rt::BytesRef".into(),
        Ty::StrRef => "rt::StrRef".into(),
        Ty::BytesArg => "rt::BytesArg".into(),
        Ty::StrArg => "rt::StrArg".into(),
    }
}
