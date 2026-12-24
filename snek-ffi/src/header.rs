//! The C header of an [`Abi`].

use crate::abi::{Abi, Back, Export, Lent, Output, Sig, Ty, owned};
use crate::ir::{Arg, Field, Function, Int, Mutability, Receiver, Type};
use crate::name::{escape, join, member};
use std::collections::BTreeSet;

/// A header, and the hash of all that it declares, which the library returns from `<library>_contract`.
pub struct Header {
    pub text: String,
    pub contract: u64,
}

pub fn header(abi: &Abi) -> Header {
    let mut writer = Writer {
        abi,
        out: String::new(),
        defined: BTreeSet::new(),
    };
    writer.write();
    let body = writer.out;
    let contract = fnv(&body);
    let library = &abi.prefix;
    let upper = library.to_uppercase();
    let crates = abi.api.crates.join(", ");
    let text = format!(
        r#"/* Written by `snek ffi`: the C ABI of {crates}. Do not edit.
 *
 * Rattle proved the MIR of {crates}. The Rust made of it, this header and the glue under it are only tested. */

#ifndef {upper}_H
#define {upper}_H

#include "snek/std.h"

#if SNEK_STD_ABI != 1
#error "{library}.h needs snek/std.h of ABI 1"
#endif

/** Marks a function whose result the caller must use, since dropping it leaks or loses something. */
#ifndef {upper}_MUST_USE
#if (defined(__cplusplus) && __cplusplus >= 201703L) || (defined(__STDC_VERSION__) && __STDC_VERSION__ >= 202311L)
#define {upper}_MUST_USE [[nodiscard]]
#elif defined(__GNUC__)
#define {upper}_MUST_USE __attribute__((warn_unused_result))
#else
#define {upper}_MUST_USE
#endif
#endif

#ifdef __cplusplus
extern "C" {{
#endif

/** Check that {library}_contract returns this before any other call: the library then is of this header. */
#define {upper}_CONTRACT ((uint64_t)0x{contract:016x}ULL)
uint64_t {library}_contract(void);

{body}
#ifdef __cplusplus
}}
#endif

#endif /* {upper}_H */
"#
    );
    Header { text, contract }
}

/// What the header declares, without its docs, and with a blank line between any two: what a review reads, and what a lock
/// compares.
pub fn outline(abi: &Abi) -> String {
    let mut writer = Writer {
        abi,
        out: String::new(),
        defined: BTreeSet::new(),
    };
    writer.write();
    let mut text = String::new();
    let mut rest = writer.out.as_str();
    while let Some((before, after)) = rest.split_once("/*") {
        text += before;
        rest = after.split_once("*/").map_or("", |it| it.1);
    }
    text += rest;
    let mut out = String::new();
    let (mut depth, mut is_inline) = (0_usize, false);
    for line in text.lines().filter(|it| !it.trim().is_empty()) {
        let line = line.trim_end();
        let opens = line.ends_with('{');
        // The body of an inline function is no promise.
        if depth == 0 {
            is_inline = opens && line.starts_with("static inline");
        }
        match (is_inline, depth) {
            (true, 0) => out += &format!("{};\n\n", line.trim_end_matches([' ', '{'])),
            (true, _) => {}
            (false, _) => out += &format!("{line}\n"),
        }
        depth += line.matches('{').count();
        depth = depth.saturating_sub(line.matches('}').count());
        if depth == 0 && !is_inline {
            out.push('\n');
        }
    }
    out.trim_end().to_string() + "\n"
}

/// FNV-1a, which is the same on every host.
fn fnv(text: &str) -> u64 {
    (text.bytes()).fold(0xcbf2_9ce4_8422_2325, |hash, it| {
        (hash ^ u64::from(it)).wrapping_mul(0x100_0000_01b3)
    })
}

struct Writer<'a> {
    abi: &'a Abi<'a>,
    out: String,
    /// The structs written so far, so that each is written after what it holds.
    defined: BTreeSet<String>,
}

impl Writer<'_> {
    fn line(&mut self, line: impl AsRef<str>) {
        self.out.push_str(line.as_ref());
        self.out.push('\n');
    }

    fn write(&mut self) {
        let abi = self.abi;
        let api = abi.api;
        let library = abi.prefix.clone();
        let must_use = format!("{}_MUST_USE", library.to_uppercase());
        self.line(format!(
            "/** The number of the ABI of snek/std.h that the library was built with: SNEK_STD_ABI, or else no other call is safe. */
uint32_t {library}_std_abi(void);

/** What a status says broke. */
const char *{library}_status_message(snek_status status);

/** The C function whose call or returned value held the borrow that this thread's last failed status met: NULL if none is
 * known, or for a status but SNEK_STATUS_EXCLUSIVE and SNEK_STATUS_BORROWED. */
const char *{library}_status_holder(void);

/** Free a buffer that any library made. */
void {library}_buf_free(snek_buf buf);

/** An owned copy of view's bytes, such as what a closure returns to Rust. */
{must_use} snek_buf {library}_buf_copy(snek_buf view);

/** A second owner of an owned buffer's bytes. */
{must_use} snek_buf {library}_buf_clone(snek_buf buf);

/** An owned copy of the bytes that a borrow leads to. */
{must_use} snek_buf {library}_ref_bytes(snek_bytes_ref borrowed, snek_status *status);

/** A borrow of an owned buffer's bytes, of any range of them, for a _ref function that takes a `[u8]`. A use of it fails with
 * SNEK_STATUS_OUTLIVED once the buffer is freed or moved into a call. It aborts for a view, or a buffer that another library
 * made: copy it with {library}_buf_copy first. */
{must_use} snek_bytes_ref {library}_buf_as_ref(snek_buf buf);

/** As {library}_buf_as_ref, for a `str`. It checks once that the bytes are UTF-8, and aborts if they aren't. */
{must_use} snek_str_ref {library}_str_as_ref(snek_buf buf);
"
        ));
        if api.unsent() {
            self.line(format!(
                "/** A value that isn't Send, freed on another thread than the one that made it, drops on that one at its next call on such
 * a value, or when it exits. A thread that may make no call for a while passes a wake, instead of any earlier one, which a
 * free elsewhere then calls from its own thread: it should have {library}_thread_drain called on this one. */
void {library}_thread_wake(snek_wake wake);
void {library}_thread_drain(void);
"
            ));
        }

        for i in 0..api.objects.len() {
            let name = abi.object(i);
            self.line(format!("typedef struct {name} {name};"));
            if abi.refable(i) {
                let [shared, exclusive] = ["ref", "mut"].map(|it| join(&name, it));
                self.line(format!(
                    "typedef struct {shared} {{ snek_ref raw; }} {shared};\n\
                     typedef struct {exclusive} {{ {shared} shared; }} {exclusive};"
                ));
            }
        }
        self.line("");

        for (i, it) in api.enums.iter().enumerate().filter(|(_, it)| it.plain()) {
            let name = abi.enumeration(i);
            let mut text = format!("{}typedef enum {name} {{\n", comment(&it.docs, ""));
            for v in &it.variants {
                text += &comment(&v.docs, "\t");
                text += &format!("\t{} = {},\n", abi.constant(i, &v.name), v.discriminant);
            }
            self.line(format!("{text}}} {name};\n"));
        }
        let made = (abi.lists.keys())
            .chain(abi.arrays.keys())
            .chain(abi.options.keys())
            .chain(abi.tuples.keys())
            .chain(abi.results.keys());
        for name in made {
            self.structure(&Ty::Struct(name.clone()));
        }
        for i in 0..api.records.len() {
            self.structure(&abi.ty(&Type::Record(i)));
        }
        for i in 0..api.enums.len() {
            self.structure(&abi.ty(&Type::Enum(i)));
        }
        for output in abi.outputs.values() {
            self.slot(output);
        }

        for (i, it) in api.objects.iter().enumerate() {
            let name = abi.object(i);
            self.line(format!(
                "{}/** Free the handle, and drop its value if it still has one. */",
                comment(&format!("{}\n\n{}", it.path.join("::"), it.docs), "")
            ));
            self.type_functions(&Type::Object(i));
            if abi.refable(i) {
                self.line(format!(
                    "/** A borrow of the handle's value, as a _ref function takes it. It is checked as the handle is on each call, and lives as
 * the handle does. A mutable borrow's shared field is for a call that takes a `&T`. */
static inline {name}_ref {name}_as_ref(const {name} *self) {{
	{name}_ref borrowed = {{ {{ self, 0, NULL, 0 }} }};
	return borrowed;
}}
static inline {name}_mut {name}_as_mut({name} *self) {{
	{name}_mut borrowed = {{ {{ {{ self, 0, NULL, 1 }} }} }};
	return borrowed;
}}"
                ));
            }
            self.functions(&it.methods, Some(&Type::Object(i)));
        }
        for (i, it) in api.records.iter().enumerate() {
            self.value(Type::Record(i), &it.methods);
        }
        for (i, it) in api.enums.iter().enumerate() {
            self.value(Type::Enum(i), &it.methods);
        }
        self.functions(&api.functions, None);
    }

    /// A value struct, after the structs that its fields hold.
    fn structure(&mut self, ty: &Ty) {
        let abi = self.abi;
        let Ty::Struct(name) = ty else { return };
        if !self.defined.insert(name.clone()) {
            return;
        }
        let whole = |docs: &str, fields: &str| {
            format!(
                "{}typedef struct {name} {{\n{fields}}} {name};\n",
                comment(docs, "")
            )
        };
        if let Some(n) = abi.arrays.get(name) {
            let n = (*n).max(1);
            return self.line(whole("", &format!("\tuint8_t items[{n}];\n")));
        }
        if let Some(item) = abi.lists.get(name) {
            let item = abi.ty(item);
            self.structure(&item);
            let ptr = match &item {
                Ty::Handle { name, .. } => format!("{name} *const *ptr"),
                item => decl(&Ty::In(Box::new(item.clone())), "ptr"),
            };
            let free = join(name, "free");
            let docs = format!(
                "Items. Passed in, an array that Rust reads during the call and never frees, but in a `&mut self` receiver, which Rust \
                 writes back.\nReturned, an array to free once with {free}, which frees its first len items too: set len to 0 first to keep \
                 them.\nA null ptr is None."
            );
            let fields = format!("\t{ptr};\n\tsize_t len;\n\tvoid *owner;\n");
            return self.line(whole(&docs, &fields) + &format!("\nvoid {free}({name} vec);\n"));
        }
        if let Some(inner) = abi.options.get(name) {
            let inner = abi.ty(inner);
            self.structure(&inner);
            let value = match inner {
                Ty::Void => String::new(),
                inner => format!("\t{};\n", decl(&inner, "value")),
            };
            return self.line(whole("", &format!("\tbool some;\n{value}")));
        }
        if let Some((ok, err)) = abi.results.get(name) {
            let mut fields = "\tbool ok;\n".to_string();
            for (ty, field) in [(ok, "value"), (err, "error")] {
                let ty = abi.ty(ty);
                if ty != Ty::Void {
                    self.structure(&ty);
                    fields += &format!("\t{};\n", decl(&ty, field));
                }
            }
            return self.line(whole(
                "Its value if ok, or else its error. The other is zeroed.",
                &fields,
            ));
        }
        if let Some(elements) = abi.tuples.get(name) {
            let mut fields = String::new();
            for (n, ty) in elements.iter().enumerate() {
                let ty = abi.ty(ty);
                self.structure(&ty);
                fields += &format!("\t{};\n", decl(&ty, &format!("_{n}")));
            }
            return self.line(whole("", &fields));
        }
        if let Some(i) = (0..abi.api.records.len()).find(|i| abi.record(*i) == *name) {
            let record = &abi.api.records[i];
            let fields = match &record.opaque {
                Some(it) => format!(
                    "\t/** Its bytes, which only Rust reads: copy it, but never make or change one. */\n\t{} opaque[{}];\n",
                    c_unit(it.unit()),
                    it.units()
                ),
                None => self.fields(&record.fields),
            };
            return self.line(whole(&record.docs, &fields));
        }
        let Some(i) = (0..abi.api.enums.len()).find(|i| abi.enumeration(*i) == *name) else {
            return;
        };
        let it = &abi.api.enums[i];
        let tag = join(name, "tag");
        let mut tags = String::new();
        let mut members = String::new();
        for (n, variant) in it.variants.iter().enumerate() {
            tags += &comment(&variant.docs, "\t");
            tags += &format!("\t{} = {n},\n", abi.constant(i, &variant.name));
            if variant.fields.is_empty() {
                continue;
            }
            let payload = abi.payload(i, &variant.name);
            let fields = self.fields(&variant.fields);
            members += &format!("\t\t{payload} {};\n", member(&variant.name));
            self.line(format!(
                "typedef struct {payload} {{\n{fields}}} {payload};\n"
            ));
        }
        self.line(format!("typedef enum {tag} {{\n{tags}}} {tag};\n"));
        self.line(whole(
            &it.docs,
            &format!("\t{tag} tag;\n\tunion {{\n{members}\t}};\n"),
        ));
    }

    /// The fields of a struct, after the structs that they need.
    fn fields(&mut self, fields: &[Field]) -> String {
        let mut text = String::new();
        for it in fields {
            let ty = self.abi.ty(&it.ty);
            self.structure(&ty);
            text += &comment(&it.docs, "\t");
            text += &format!("\t{};\n", decl(&ty, &escape(&it.name)));
        }
        text
    }

    /// Where a closure sets its output.
    fn slot(&mut self, output: &Output) {
        let abi = self.abi;
        let slot = join(&abi.output(output), "slot");
        self.line(format!("typedef struct {slot} {slot};"));
        let set = abi.slot_set(output);
        let fail = abi.slot_fail(output);
        let other = (fail.as_ref()).map_or(String::new(), |it| format!(", or else {}", it.name));
        self.line(comment(
            &format!(
                "What a closure returns. It calls {}{other} once with the slot that it got, before it returns.\n\
                 The value is taken as a parameter that is taken by value is.",
                set.name
            ),
            "",
        )
        .trim_end());
        for sig in [Some(set), fail].into_iter().flatten() {
            self.line(prototype(&sig, None));
        }
        self.line("");
    }

    fn value(&mut self, ty: Type, methods: &[Function]) {
        self.type_functions(&ty);
        self.functions(methods, Some(&ty));
    }

    fn type_functions(&mut self, ty: &Type) {
        for sig in self.abi.type_functions(ty) {
            let is_kept = matches!(sig.ret, Ty::Handle { .. } | Ty::Buf);
            if sig.name.ends_with("_drop") {
                self.line(
                    "/** Drop the value now, and leave the handle to be freed: a later call fails as moved, and a second drop does nothing. */",
                );
            }
            let library = is_kept.then_some(&*self.abi.prefix);
            self.line(prototype(&sig, library));
        }
    }

    fn functions(&mut self, functions: &[Function], owner: Option<&Type>) {
        for it in functions {
            self.function(it, owner);
        }
    }

    fn function(&mut self, function: &Function, owner: Option<&Type>) {
        let abi = self.abi;
        let plain = abi.export(function, owner);
        let twin = abi.twin(function, owner);
        let mut docs = function.docs.clone();
        let named = |lent: bool| if lent { "a `snek_ref`" } else { "a copy" };
        for (n, param) in function.params.iter().enumerate() {
            let name = crate::name::parameter(&param.name);
            if param.ty.written() && plain.is_some() {
                docs += &format!(
                    "\n\nRust writes what the call left in `{name}` through `{}`, whatever the call returns. The caller keeps what it \
                     passed, but for an owned buffer, which Rust takes, and frees what Rust wrote as a returned value.",
                    Abi::written(param)
                );
            }
            if let Type::Closure(closure) = param.ty.base() {
                docs += &format!(
                    "\n\nRust calls `{name}` with `{}` during the call only. What it passes lives until `{name}` returns: free none of it.",
                    Abi::data(param)
                );
                if let Some(output) = abi.closure_output(closure) {
                    let set = abi.slot_set(&output).name;
                    let fail = abi.slot_fail(&output);
                    let fail = fail.map_or(String::new(), |it| format!(" or {}", it.name));
                    docs += &format!(
                        "\nBefore it returns, it must set its last argument once with {set}{fail}."
                    );
                } else if abi.owns(&closure.ok)
                    || closure.err.as_ref().is_some_and(|it| abi.owns(it))
                {
                    docs += &format!(
                        "\nA buffer that it returns is Rust's: {}_buf_copy makes one.",
                        abi.prefix
                    );
                }
            }
            let is_moved = matches!(&param.ty, Type::Object(i) if !abi.api.objects[*i].copy)
                || matches!(&param.ty, Type::Option(it) if matches!(**it, Type::Object(_)));
            if is_moved {
                docs += &format!("\n\nIt moves the value out of `{name}`: free the handle after.");
            }
            let _ = n;
        }
        if function.receiver == Some(Receiver::Owned)
            && matches!(owner, Some(Type::Object(i)) if !abi.api.objects[*i].copy)
        {
            docs += "\n\nIt moves the value out of `self`: free the handle after.";
        }
        if function.holds
            && function
                .loans
                .iter()
                .any(|it| it.lenders.iter().any(|it| *it != Arg::Static))
        {
            docs += "\n\nWhat it returns borrows from its arguments: they stay borrowed until its value drops.";
        }
        if let Some(export) = &plain {
            let is_copied = |ty: &Type| {
                matches!(ty, Type::Ref(..))
                    || matches!(ty, Type::Option(it) if matches!(**it, Type::Ref(..)))
            };
            if function.slots().any(|(ty, _)| is_copied(ty)) {
                docs += &format!("\n\nIt returns {} of what it borrows.", named(false));
            }
            self.out += &comment(&docs, "");
            self.prototypes(export, function, false);
        }
        let Some(twin) = twin else { return };
        let mut docs = match &plain {
            Some(it) => format!("As {}, with checked borrows.", it.call.name),
            None => format!("{docs}\n\nIt has only this form, as what it returns can't be copied."),
        };
        for ((_, loan), back) in function.slots().zip(&twin.returns) {
            let Some(Back { m, lent, optional }) = back else {
                continue;
            };
            let what = match lent {
                Lent::Object(i) => abi.object(*i),
                Lent::Str => "text".into(),
                Lent::Bytes => "bytes".into(),
            };
            let how = match m {
                Mutability::Not => "a borrow",
                Mutability::Mut => "a mutable borrow",
            };
            docs += &match loan.lenders[..] {
                [Arg::Static] => {
                    format!(" It returns {how} of {what} that lives as long as the program.")
                }
                _ => format!(
                    " It returns {how} of {what} lent from what it borrows: a later use fails with SNEK_STATUS_OUTLIVED once that moved on."
                ),
            };
            if *optional {
                docs += " A null ptr is None.";
            }
        }
        self.out += &comment(&docs, "");
        self.prototypes(&twin.export, function, twin.returns[0].is_some());
    }

    fn prototypes(&mut self, export: &Export, function: &Function, is_lent: bool) {
        let abi = self.abi;
        let is_kept = match &export.call.ret {
            Ty::Handle { .. } | Ty::Buf => true,
            Ty::Struct(_) => !is_lent && abi.owns(&owned(&function.ok)),
            Ty::Bool => function.err.is_some(),
            _ => false,
        };
        let library = is_kept.then_some(&*abi.prefix);
        self.line(prototype(&export.call, library));
        if export.homed {
            self.line(prototype(&export.call.homed(), library));
        }
    }
}

/// The declaration of a function, whose result a caller must use if it gives the library's name.
fn prototype(sig: &Sig, library: Option<&str>) -> String {
    let must_use = library.map_or(String::new(), |it| {
        format!("{}_MUST_USE ", it.to_uppercase())
    });
    let params: Vec<String> = sig.params.iter().map(|(name, ty)| decl(ty, name)).collect();
    let params = match params.is_empty() {
        true => "void".to_string(),
        false => params.join(", "),
    };
    let whole = decl(&sig.ret, &format!("{}({params})", sig.name));
    format!("{must_use}{whole};")
}

/// `ty` declaring `name`: a parameter, a field or, with an empty name, a type.
pub fn decl(ty: &Ty, name: &str) -> String {
    let space = |it: &str| match name.is_empty() {
        true => it.to_string(),
        false => format!("{it} {name}"),
    };
    let std = |it: &str| space(&crate::abi::std_c(it));
    match ty {
        Ty::Void => space("void"),
        Ty::Bool => space("bool"),
        Ty::Int(int) => space(c_int(*int)),
        Ty::F32 => space("float"),
        Ty::F64 => space("double"),
        Ty::Buf => std("buf"),
        Ty::U128 => std("u128"),
        Ty::Struct(it) | Ty::Enum(it) | Ty::Ref(it) => space(it),
        Ty::Handle { name: it, constant } => match constant {
            true => format!("const {it} *{name}"),
            false => format!("{it} *{name}"),
        },
        Ty::BytesRef => std("bytes_ref"),
        Ty::BytesMut => std("bytes_mut"),
        Ty::StrRef => std("str_ref"),
        Ty::BytesArg => std("bytes_arg"),
        Ty::StrArg => std("str_arg"),
        Ty::Slot(it) => format!("{it} *{name}"),
        Ty::Status => std("status"),
        Ty::Out(inner) | Ty::InOut(inner) => decl(inner, &format!("*{name}")),
        Ty::In(inner) => format!("const {}", decl(inner, &format!("*{name}"))),
        Ty::Fn(params, ret) => {
            let params: Vec<String> = (["void *data".to_string()].into_iter())
                .chain(params.iter().map(|it| decl(it, "")))
                .collect();
            decl(ret, &format!("(*{name})({})", params.join(", ")))
        }
        Ty::Data => format!("void *{name}"),
    }
}

/// A comment that holds `docs`, each line indented by `indent`, or nothing for none.
pub fn comment(docs: &str, indent: &str) -> String {
    let docs = docs.trim();
    if docs.is_empty() {
        return String::new();
    }
    // Neither may be inside a C comment.
    let docs = docs.replace("*/", "* /").replace("/*", "/ *");
    let mut out = String::new();
    for (n, line) in docs.lines().enumerate() {
        let lead = if n == 0 { "/**" } else { " *" };
        let line = line.trim_end();
        let space = if line.is_empty() { "" } else { " " };
        // A `\` at a line's end would join it to the next.
        let line = line.trim_end_matches('\\');
        out += &format!("{indent}{lead}{space}{line}\n");
    }
    out.truncate(out.len() - 1);
    out + " */\n"
}

/// The C type of each unit that an opaque value's struct holds, of `bytes` bytes.
fn c_unit(bytes: u64) -> &'static str {
    match bytes {
        1 => "uint8_t",
        2 => "uint16_t",
        4 => "uint32_t",
        _ => "uint64_t",
    }
}

pub fn c_int(int: Int) -> &'static str {
    match int {
        Int::U8 => "uint8_t",
        Int::U16 => "uint16_t",
        Int::U32 => "uint32_t",
        Int::U64 => "uint64_t",
        Int::Usize => "size_t",
        Int::I8 => "int8_t",
        Int::I16 => "int16_t",
        Int::I32 => "int32_t",
        Int::I64 => "int64_t",
        Int::Isize => "ptrdiff_t",
    }
}
