//! The C header of an [`Abi`].

use crate::abi::{Abi, Own, Sig, Ty};
use crate::ir::{Field, Form, Function, Int, Object, Type};
use crate::name::{escape, join, member, parameter};
use std::collections::BTreeSet;

/// A header, and the hash of all that it declares, which the library returns from `<library>_contract`.
pub struct Header {
    pub text: String,
    pub contract: u64,
}

/// The types that every header shares.
pub const STD: &str = include_str!("../../snek-std/include/snek/std.h");

/// How many words of 8 bytes C has as room for a hold. The crate with the C functions doesn't build if the runtime needs another number.
pub const HOLD_WORDS: usize = 4;

pub fn header(abi: &Abi) -> Header {
    let mut writer = Writer {
        abi,
        out: String::new(),
        defined: BTreeSet::new(),
    };
    writer.write();
    let body = writer.out;
    // A library made with another snek/std.h is another one too.
    let contract = fnv(&(STD.to_string() + &body));
    let library = &abi.prefix;
    let upper = library.to_uppercase();
    let crates = abi.api.crates.join(", ");
    let text = format!(
        r#"/* Written by `snek ffi`: the C ABI of {crates}. Do not edit.
 *
 * Rattle proved the MIR of {crates} and of the C functions here, if C keeps to what this header asks. What LLVM makes of that MIR, and
 * that this header says the same, are only tested. */

#ifndef {upper}_H
#define {upper}_H

#include "snek/std.h"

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

/// What there is to say of a type that isn't `Sync`.
pub fn alone(it: &Object) -> &'static str {
    match it.sync {
        true => "",
        false => {
            "One use of the value goes at a time, and each ends what the value lent before, also one that changes nothing."
        }
    }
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
        let library = &abi.prefix;
        self.line(format!(
            "/** What a status says broke. */
const char *{library}_status_message(snek_status status);

/** The C function whose call or returned value held the borrow that this thread's last failed status met: NULL if none is
 * known, or for a status but SNEK_STATUS_EXCLUSIVE and SNEK_STATUS_BORROWED. */
const char *{library}_status_holder(void);

/** Hold what lent a borrow of text or of a list of numbers, whose node and epoch these are, to read it in place, whatever other
 * threads do: until {library}_release, a call that would end the borrow fails. With is_mut, of a T_mut, the holder may write, and is the
 * only one. It allocates nothing: what it needs goes to held, room of the caller's, which it writes whatever was there. Copy that
 * nowhere, and release it once: a hold that failed left nothing there to release, but releasing it anyway does nothing. */
typedef struct {library}_hold_room {{
	uint64_t room[{HOLD_WORDS}];
}} {library}_hold_room;
void {library}_hold(const void *node, uint64_t epoch, bool is_mut, snek_status *status, {library}_hold_room *held);
void {library}_release(const void *node, uint64_t epoch, bool is_mut, {library}_hold_room *held);

/* A `T *` is a handle: the caller owns it, and frees it once with T_free, whatever became of its value. A function that takes a
 * `T *` where Rattle takes a `T` moves the value out, and leaves the handle empty. Every later use of it fails with
 * SNEK_STATUS_MOVED. Any thread may use a handle, but none while another frees it. A value that a
 * {library}_hold or a call still uses when you free its handle stays until the last use ends. T_free then allocates one small
 * block, and drops nothing: the thread that ends the last use does, or either one if both happen at once.
 *
 * A `T_ref` is a borrow, `&T`: a value with nothing to free, of which a copy is the same borrow. T_as_ref makes one of a handle,
 * and functions lend them. Each use checks it, and fails with SNEK_STATUS_OUTLIVED once what lent it was changed, moved out or
 * freed. Only text and lists of numbers can be read in place, through ptr and len, which nothing checks: only until then, or
 * while {library}_hold holds it. Of any other, len is how many items it has, and only the functions here follow ptr. Take node and epoch
 * as they are: a null node says that nothing checks ptr. Where a function takes or gives an `Option`, a null handle or a null ptr is
 * none. Anywhere else a null one ends the program, as a number does that no variant of an enum has.
 *
 * Every other struct is a plain value, which is copied as C copies it.
 *
 * The comment of each function says what passing its values copies and allocates. What the crate's own code does comes on top. */
"
        ));
        for (i, object) in api.objects.iter().enumerate() {
            let name = abi.object(i);
            self.line(format!("typedef struct {name} {name};"));
            let form = &object.form;
            let item = match (form, form.block()) {
                (Form::String, _) => "char".to_string(),
                (_, Some(item)) => declare(&abi.ty(item), "", abi),
                _ => "void".into(),
            };
            let borrow = |name: String, ptr: String| {
                format!(
                    "typedef struct {name} {{\n\t{ptr} *ptr;\n\tsize_t len;\n\tconst void *node;\n\tuint64_t epoch;\n}} {name};\n"
                )
            };
            self.out += &comment(alone(object), "");
            self.line(borrow(join(&name, "ref"), format!("const {item}")));
            if form.is_bytes() {
                self.line("/** `&mut [u8]`: a borrow whose bytes the caller may change, until it uses what lent it. */");
                self.line(borrow(join(&name, "mut"), item));
            }
        }

        for (i, it) in api.enums.iter().enumerate().filter(|(_, it)| it.is_bare()) {
            let name = abi.enumeration(i);
            let mut text = format!("{}typedef enum {name} {{\n", comment(&it.docs, ""));
            for v in &it.variants {
                text += &comment(&v.docs, "\t");
                text += &format!("\t{} = {},\n", abi.constant(i, &v.name), v.discriminant);
            }
            self.line(format!("{text}}} {name};\n"));
        }
        for ty in abi.structs.values() {
            self.structure(ty);
        }
        for i in 0..api.records.len() {
            self.structure(&Type::Record(i));
        }
        for i in 0..api.enums.len() {
            self.structure(&Type::Enum(i));
        }

        for (i, it) in api.objects.iter().enumerate() {
            let about = format!("{}\n\n{}", it.path.join("::"), it.docs);
            for (n, (own, sig)) in abi.own(i).into_iter().enumerate() {
                let about = if n == 0 { about.as_str() } else { "" };
                self.own(i, own, &sig, about);
            }
            self.functions(&it.methods, Some(&Type::Object(i)));
        }
        for (i, it) in api.records.iter().enumerate() {
            self.functions(&it.methods, Some(&Type::Record(i)));
        }
        for (i, it) in api.enums.iter().enumerate() {
            self.functions(&it.methods, Some(&Type::Enum(i)));
        }
        self.functions(&api.functions, None);
    }

    /// The struct of a plain value, after the structs that its fields hold.
    fn structure(&mut self, ty: &Type) {
        let abi = self.abi;
        let Ty::Struct(name) = abi.ty(ty) else { return };
        if !self.defined.insert(name.clone()) {
            return;
        }
        let whole = |docs: &str, fields: &str| {
            format!(
                "{}typedef struct {name} {{\n{fields}}} {name};\n",
                comment(docs, "")
            )
        };
        let mut part = |ty: &Type, field: &str| {
            self.structure(ty);
            match abi.ty(ty) {
                Ty::Void => String::new(),
                ty => format!("\t{};\n", declare(&ty, field, abi)),
            }
        };
        let (docs, fields) = match ty {
            Type::Array(n, it) => ("", part(it, &format!("items[{n}]"))),
            Type::Option(it) => ("", "\tbool some;\n".to_string() + &part(it, "value")),
            Type::Result(ok, err) => (
                "Its value if ok, or else its error.",
                "\tbool ok;\n".to_string() + &part(ok, "value") + &part(err, "error"),
            ),
            Type::Tuple(all) => {
                let all = all.iter().enumerate();
                ("", all.map(|(n, it)| part(it, &format!("_{n}"))).collect())
            }
            Type::Record(i) => {
                let record = &abi.api.records[*i];
                let fields = match &record.opaque {
                    Some(it) => format!(
                        "\t/** Its bytes, which only {} reads: copy it, but never make, change or compare one. */\n\tuint{}_t opaque[{}];\n",
                        abi.prefix,
                        8 * it.unit(),
                        it.units()
                    ),
                    None => self.fields(&record.fields),
                };
                (record.docs.as_str(), fields)
            }
            Type::Enum(i) => return self.tagged(*i, &name),
            _ => return,
        };
        self.line(whole(docs, &fields));
    }

    /// The struct of an enum with data: a tag, and a union of what each variant has.
    fn tagged(&mut self, i: usize, name: &str) {
        let abi = self.abi;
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
        let docs = comment(&it.docs, "");
        self.line(format!(
            "{docs}typedef struct {name} {{\n\t{tag} tag;\n\tunion {{\n{members}\t}};\n}} {name};\n"
        ));
    }

    /// The fields of a struct, after the structs that they need.
    fn fields(&mut self, fields: &[Field]) -> String {
        let mut text = String::new();
        for it in fields {
            self.structure(&it.ty);
            text += &comment(&it.docs, "\t");
            text += &format!(
                "\t{};\n",
                declare(&self.abi.ty(&it.ty), &escape(&it.name), self.abi)
            );
        }
        text
    }

    /// A function that an object has for its handle.
    fn own(&mut self, i: usize, own: Own, sig: &Sig, about: &str) {
        let name = self.abi.object(i);
        let item = self.abi.api.objects[i].form.block();
        let item = item.map_or(String::new(), |it| named(&self.abi.ty(it), self.abi));
        let (docs, body) = match own {
            Own::Free => (format!("{about}\n\nFree the handle, and drop its value if it still has one."), None),
            Own::AsRef if sig.has_status() => (
                "A borrow of all of it. Copies and allocates nothing.".to_string(),
                None,
            ),
            Own::AsRef => (
                "A borrow of the handle's value, which is checked as the handle is, and lives as the handle does. Copies and allocates nothing."
                    .to_string(),
                Some("{ self, 0, NULL, 0 }".to_string()),
            ),
            Own::AsMut => (
                "A borrow of all of it, whose bytes the caller may change until it uses the handle again. Copies and allocates nothing."
                    .to_string(),
                None,
            ),
            Own::View => (
                format!(
                    "A borrow of the caller's own, which nothing checks: it has to stay as it is for as long as anything borrows from it. Copies \
                     and allocates nothing. {name}_clone makes a handle of its own. A null ptr is an empty one if len is 0, and else a null one."
                ),
                Some(view(&format!("const {item}"), &item)),
            ),
            Own::ViewMut => (
                format!("As {name}_view, for a function to change. Nothing else may use the bytes meanwhile."),
                Some(view(&item, &item)),
            ),
            Own::ViewText => (
                format!(
                    "Borrow the caller's own text, and give whether it is UTF-8. Nothing checks after that: it has to stay as it is for as long as \
                     anything borrows from it. Copies and allocates nothing. {name}_clone makes a handle of its own."
                ),
                None,
            ),
        };
        self.out += &comment(&docs, "");
        let is_given = own != Own::Free;
        match body {
            None => {
                self.line(prototype(sig, is_given.then_some(&*self.abi.prefix), self.abi) + "\n")
            }
            Some(value) => {
                let head = prototype(sig, None, self.abi);
                let head = head.trim_end_matches(';');
                let ret = named(&sig.ret, self.abi);
                self.line(format!(
                    "static inline {head} {{\n\t{ret} borrowed = {value};\n\treturn borrowed;\n}}\n"
                ));
            }
        }
    }

    fn functions(&mut self, functions: &[Function], owner: Option<&Type>) {
        for it in functions {
            self.function(it, owner);
        }
    }

    fn function(&mut self, function: &Function, owner: Option<&Type>) {
        let abi = self.abi;
        let sig = abi.sig(function, owner);
        let mut docs = function.docs.clone();
        for it in &function.params {
            if let Type::Closure(closure) = it.ty.base() {
                let (name, data) = (parameter(&it.name), Abi::data(it));
                docs += &format!("\n\nIt calls `{name}` with `{data}` during the call only.");
                let has_handles = (closure
                    .params
                    .iter()
                    .chain([&closure.ok])
                    .chain(&closure.err))
                .any(|it| it.some().is_object());
                if has_handles {
                    docs += " That gets handles of its own, to free, and gives up the ones that it returns.";
                }
            }
        }
        docs += "\n\n";
        docs += &abi.api.notes(function, &parameter).join("\n");
        self.out += &comment(&docs, "");
        let is_kept =
            matches!(sig.ret, Ty::Handle { .. }) || sig.ret == Ty::Bool && function.err.is_some();
        self.line(prototype(&sig, is_kept.then_some(&*abi.prefix), abi) + "\n");
    }
}

/// The borrow of C's own `ptr` and `len`, to which `pointee` is what `ptr` points at. An empty one gets an address that isn't null and is
/// aligned, as Rattle's slices need. Any other null stays null, so that a call that needs it aborts.
fn view(pointee: &str, item: &str) -> String {
    format!(
        "{{ ptr ? ptr : (len == 0 ? ({pointee} *)(uintptr_t)SNEK_ALIGNOF({item}) : NULL), len, NULL, 0 }}"
    )
}

/// The declaration of a function, whose result a caller must use if it gives the library's name.
fn prototype(sig: &Sig, library: Option<&str>, abi: &Abi) -> String {
    let must_use = library.map_or(String::new(), |it| {
        format!("{}_MUST_USE ", it.to_uppercase())
    });
    let params = sig.params.iter().map(|(name, ty)| declare(ty, name, abi));
    let params: Vec<String> = params.collect();
    let params = match params.is_empty() {
        true => "void".to_string(),
        false => params.join(", "),
    };
    let whole = declare(&sig.ret, &format!("{}({params})", sig.name), abi);
    format!("{must_use}{whole};")
}

/// `ty` by itself.
fn named(ty: &Ty, abi: &Abi) -> String {
    declare(ty, "", abi).trim_end().to_string()
}

/// `ty` declaring `name`: a parameter, a field or, with an empty name, a type.
pub fn declare(ty: &Ty, name: &str, abi: &Abi) -> String {
    let space = |it: &str| match name.is_empty() {
        true => it.to_string(),
        false => format!("{it} {name}"),
    };
    match ty {
        Ty::Void => space("void"),
        Ty::Bool => space("bool"),
        Ty::Int(int) => space(c_int(*int)),
        Ty::F32 => space("float"),
        Ty::F64 => space("double"),
        Ty::U128 => space("snek_u128"),
        Ty::Status => space("snek_status"),
        Ty::Struct(it) | Ty::Enum(it) => space(it),
        Ty::Ref(i) => space(&join(&abi.object(*i), "ref")),
        Ty::Mut(i) => space(&join(&abi.object(*i), "mut")),
        Ty::Handle { object, constant } => {
            let constant = if *constant { "const " } else { "" };
            format!("{constant}{} *{name}", abi.object(*object))
        }
        Ty::Out(it) | Ty::InOut(it) => declare(it, &format!("*{name}"), abi),
        Ty::In(it) => format!("const {}", declare(it, &format!("*{name}"), abi)),
        Ty::Text => format!("const char *{name}"),
        Ty::Fn(params, ret) => {
            let params: Vec<String> = (["void *data".to_string()].into_iter())
                .chain(params.iter().map(|it| declare(it, "", abi)))
                .collect();
            declare(ret, &format!("(*{name})({})", params.join(", ")), abi)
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
    let mut lines: Vec<&str> = docs.lines().map(str::trim_end).collect();
    lines.dedup_by(|one, other| one.is_empty() && other.is_empty());
    for (n, line) in lines.into_iter().enumerate() {
        let lead = if n == 0 { "/**" } else { " *" };
        let space = if line.is_empty() { "" } else { " " };
        // A `\` at a line's end would join it to the next.
        let line = line.trim_end_matches('\\');
        out += &format!("{indent}{lead}{space}{line}\n");
    }
    out.truncate(out.len() - 1);
    out + " */\n"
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
