//! The C header of an [`Abi`].

use crate::abi::{Abi, Own, Sig, Ty};
use crate::ir::{AsyncFunction, Field, Function, Int, Object, Type};
use crate::name::{escape, join, member, parameter};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;

#[cfg(test)]
mod test;

/// A header, and the hash of all that it declares, which the library returns from `<library>_contract`.
pub struct Header {
    pub text: String,
    pub contract: u64,
}

/// The types that every header shares.
pub const STD: &str = include_str!("../include/snek/std.h");

/// How many words of 8 bytes C has as room for a hold. The crate with the C functions doesn't build if the runtime needs another number.
pub const HOLD_WORDS: usize = 7;

pub fn header(abi: &Abi) -> Header {
    let mut writer = Writer {
        abi,
        out: String::new(),
        defined: BTreeSet::new(),
    };
    writer.write();
    let body = writer.out;
    // A library made with another snek/std.h is another one too.
    let contract = contract_hash(abi);
    let library = &abi.prefix;
    let upper = library.to_uppercase();
    let crates = abi.api.crates.join(", ");
    let checks = |keyword: &str| -> String {
        (0..abi.api.enums.len())
            .map(|i| {
                let name = abi.tag(i);
                format!("{keyword}(sizeof({name}) == 4, \"{name} must be four bytes\");\n")
            })
            .collect()
    };
    let cpp_checks = checks("static_assert");
    let c_checks = checks("_Static_assert");
    let text = format!(
        r#"/* Written by `snek ffi`: the C ABI of {crates}. Do not edit.
 *
 * Rattle proved the 64-bit MIR of {crates} and its C entry points assuming the declared foreign contracts and the caller's
 * obligations in this header. Drivers, the translation and this header are only tested. */

#ifndef {upper}_H
#define {upper}_H

#include "snek/std.h"

/** Marks a function whose result the caller must use, since dropping it leaks or loses something. */
#ifndef {upper}_MUST_USE
#if (defined(__cplusplus) && __cplusplus >= 201703L) || (defined(_MSVC_LANG) && _MSVC_LANG >= 201703L) || (defined(__STDC_VERSION__) && __STDC_VERSION__ >= 202311L)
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
/* Every generated header references this versioned witness. A header/library mismatch
 * is a hard link-time error, even when no function is called. */
void {library}_abi_{contract:016x}(void);
#if defined(_MSC_VER)
#pragma comment(linker, "/include:{library}_abi_{contract:016x}")
#else
/* Without `retain`, such as before GCC 11, a linker that drops unused sections may drop the reference too. {library}_contract still tells. */
#if defined(__ELF__) && defined(__has_attribute)
#if __has_attribute(retain)
__attribute__((retain))
#endif
#endif
__attribute__((used))
static void (*const {library}_abi_witness)(void) = &{library}_abi_{contract:016x};
#endif

{body}
#ifdef __cplusplus
}}
{cpp_checks}#else
{c_checks}#endif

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
    declarations(&writer.out)
}

fn declarations(mut rest: &str) -> String {
    let mut text = String::new();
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
        // Keep the anonymous constants with the typedef that names them in the lock.
        if depth == 0 && !is_inline && !line.starts_with("typedef int32_t ") {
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

/// The lock covers the doc-free API, opaque layouts, tags and rule version. The outline adds the C declarations.
#[allow(clippy::expect_used)] // ABI serialization and the fixed digest prefix are structurally infallible.
pub(crate) fn contract_hash(abi: &Abi) -> u64 {
    let lock = crate::lock::Lock::new(abi.api, &abi.prefix);
    let input =
        serde_json::to_vec(&(lock, outline(abi), declarations(STD))).expect("serializable ABI");
    let digest = Sha256::digest(input);
    u64::from_be_bytes(digest[..8].try_into().expect("eight digest bytes"))
}

/// The Node addon keeps opaque values inside Rattle and has no C ABI for them.
/// Its load-time contract still covers the semantic lock and shared runtime
/// declarations, while avoiding C layout lowering that Node does not use.
#[allow(clippy::expect_used)] // ABI serialization and the fixed digest prefix are structurally infallible.
pub(crate) fn native_contract_hash(abi: &Abi) -> u64 {
    let lock = crate::lock::Lock::new(abi.api, &abi.prefix);
    let input = serde_json::to_vec(&(lock, declarations(STD))).expect("serializable ABI");
    let digest = Sha256::digest(input);
    u64::from_be_bytes(digest[..8].try_into().expect("eight digest bytes"))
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
        let upper = library.to_uppercase();
        self.line(format!(
            "/** What a status says broke. */
const char *{library}_status_message(snek_status status);

/** What keeps a borrow open, to read it in place whatever other threads do. Start it as all zeros, which holds nothing. T_ref_hold and
 * T_mut_hold fill it, and until {library}_hold_release a call that would end the borrow fails. The holder of a T_mut may write through
 * the address, and is the only one. It allocates nothing. Copy it nowhere, and let one thread at a time use it.
 *
 * Filling one that holds something fails with SNEK_STATUS_BORROWED, and leaves it as it was. Releasing one that holds nothing fails
 * with SNEK_STATUS_OUTLIVED and does nothing, so a second release is harmless, and the status may be ignored. The address is NULL and
 * the length 0 then. */
typedef struct {library}_hold {{
	uint64_t room[{HOLD_WORDS}];
}} {library}_hold;
snek_status {library}_hold_release({library}_hold *held);
const void *{library}_hold_ptr(const {library}_hold *held);
size_t {library}_hold_len(const {library}_hold *held);

/* A `T *` is a handle: the caller owns it, and frees it once with T_free, whatever became of its value. A function that takes a
 * `T *` where Rattle takes a `T` moves the value out, and leaves the handle empty. Every later use of it fails with
 * SNEK_STATUS_MOVED. Any thread may use a handle, but none while another frees it. A value that a
 * {library}_hold or a call still uses when you free its handle stays until the last use ends. T_free then allocates one small
 * block, and drops nothing: the thread that ends the last use does, or either one if both happen at once.
 *
 * A handle whose value borrows from another handle's is one use of that, until its own value is dropped or moves out: nothing changes or
 * moves the other value before. If you free the other handle first, what would read the borrow fails with SNEK_STATUS_OUTLIVED.
 *
 * A `T_ref` is a borrow, `&T`: a value with nothing to free, of which a copy is the same borrow. T_as_ref makes one of a handle,
 * and functions lend them. Each use checks it, and fails with SNEK_STATUS_OUTLIVED once what lent it was changed, moved out or
 * freed. Its words are private: only the functions here make one or change it. Text and lists of numbers can be read in place, while a
 * {library}_hold holds them. T_ref_len is how many items it has. Where a function takes or gives an `Option`, none is a T_ref that is
 * all zeros, for which T_ref_is_some is false. None anywhere else ends the program, and so does a number that no variant of an enum has.
 *
 * Every other struct is a plain value, which is copied as C copies it.
 *
 * The comment of each function says what passing its values copies and allocates. What the crate's own code does comes on top. */
"
        ));

        if !api.async_functions.is_empty() {
            self.line(format!(r#"typedef struct {library}_task {library}_task;
typedef struct {library}_work {library}_work;
typedef void (*{library}_dispatcher)(void *user_data, {library}_work *work);

/** Install once before starting tasks. A second ends the process. The dispatcher owns each work item and must
 * run it once, inline or on another thread. Keep its user_data alive until shutdown returns.
 * Neither dispatcher nor callbacks may unwind or call shutdown. */
void {library}_set_dispatcher({library}_dispatcher dispatcher, void *user_data);
void {library}_work_run({library}_work *work);

/** Request cancellation. If completion already won this does nothing. As anywhere but in a free, NULL ends the process. */
void {library}_task_cancel(const {library}_task *task);
/** Detach without cancelling. Free once, after the last use of the task pointer. NULL is allowed. */
void {library}_task_free({library}_task *task);

/** Stop starting tasks before shutdown. Keep pumping queued work on another thread
 * until shutdown returns. It waits for all dispatch calls and callbacks, including inline ones. */
void {library}_shutdown(void);
/** Lock-free, sticky once the async runtime is used. Safe to query after fork. */
bool {library}_started(void);
"#));
        }
        for (i, object) in api.objects.iter().enumerate() {
            let name = abi.object(i);
            self.line(format!("typedef struct {name} {name};"));
            let form = &object.form;
            let borrow = |name: &str| {
                let mut text = format!(
                    "typedef struct {name} {{\n\tuint64_t _snek_opaque[4];\n}} {name};\nstatic inline bool {name}_is_some({name} it) {{\n\treturn it._snek_opaque[0] != 0;\n}}"
                );
                if form.is_sliced() {
                    text += &format!(
                        "\nstatic inline size_t {name}_len({name} it) {{\n\treturn (size_t)it._snek_opaque[1];\n}}"
                    );
                }
                if form.is_readable() {
                    text += &format!(
                        "\n{upper}_MUST_USE snek_status {name}_hold({name} self, {library}_hold *held);"
                    );
                }
                text + "\n"
            };
            self.out += &comment(alone(object), "");
            self.line(borrow(&join(&name, "ref")));
            if form.is_bytes() {
                self.line("/** `&mut [u8]`: a borrow whose bytes the caller may change, until it uses what lent it. */");
                self.line(borrow(&join(&name, "mut")));
            }
        }

        // Only the constants are an enum. A named C enum could shrink under -fshort-enums.
        for (i, it) in api.enums.iter().enumerate() {
            if it.is_bare() {
                self.out += &comment(&it.docs, "");
            }
            self.line(format!("typedef int32_t {};\nenum {{", abi.tag(i)));
            for v in &it.variants {
                self.out += &comment(&v.docs, "\t");
                let discriminant = match v.discriminant {
                    -2_147_483_648 => "-2147483647 - 1".into(),
                    it => it.to_string(),
                };
                self.line(format!(
                    "\t{} = {},",
                    abi.constant(i, &v.name),
                    discriminant
                ));
            }
            self.line("};\n");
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
        for function in &api.async_functions {
            self.async_function(function);
        }
    }

    fn async_function(&mut self, async_function: &AsyncFunction) {
        let abi = self.abi;
        let sig = abi.async_sig(async_function);
        let callback = join(&sig.name, "callback");
        let slots = sig
            .callback
            .iter()
            .map(|(name, ty)| declare(ty, name, abi))
            .collect::<Vec<_>>();
        self.line(format!(
            "typedef void (*{callback})(void *user_data, {});",
            slots.join(", ")
        ));
        let mut params = sig
            .params
            .iter()
            .map(|(name, ty)| declare(ty, name, abi))
            .collect::<Vec<_>>();
        params.extend([format!("{callback} callback"), "void *user_data".into()]);
        let task = abi.rt("task");
        let (gives, returns) = match sig.has_status {
            false => ("Returns a non-null task", format!("{task} *")),
            true => {
                params.push(format!("{task} **out"));
                (
                    "Any status but SNEK_STATUS_OK says why a handle or a NULL `out` was refused. Then this takes nothing, writes nothing and never calls back, so user_data stays the caller's. Else it writes a non-null task to `out`",
                    "snek_status ".into(),
                )
            }
        };
        self.out += &comment(
            &format!(
                "Dispatch `{}` with owned arguments. {gives}, which the caller frees. The callback runs exactly once, owns any handles it receives and releases user_data. Cancellation delivers neither error nor value. A unit slot is true when present. A callback may run before this returns. Once shutdown began it does so, cancelled. With no callback or no dispatcher this ends the process.",
                async_function.function.path.join("::")
            ),
            "",
        );
        self.line(format!(
            "{}_MUST_USE {returns}{}({});\n",
            abi.prefix.to_uppercase(),
            sig.name,
            params.join(", ")
        ));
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
        let tag = abi.tag(i);
        let mut members = String::new();
        for variant in &it.variants {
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
        let (docs, body) = match own {
            Own::Free => (format!("{about}\n\nFree the handle, and drop its value if it still has one."), None),
            Own::AsRef => (
                "A borrow of all of it. Copies and allocates nothing.".to_string(),
                None,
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
                Some(VIEW),
            ),
            Own::ViewMut => (
                format!("As {name}_view, for a function to change. Nothing else may use the bytes meanwhile."),
                Some(VIEW),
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
        if abi.api.may_panic.contains(&function.path) {
            docs += "\n\nmay-panic: the defining crate allows this call to panic.";
        }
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
        let is_kept = sig.has_status()
            || matches!(sig.ret, Ty::Handle { .. })
            || sig.ret == Ty::Bool && function.err.is_some();
        self.line(prototype(&sig, is_kept.then_some(&*abi.prefix), abi) + "\n");
    }
}

/// The borrow of C's own `ptr` and `len`. An empty one gets an address that isn't null and is aligned, as Rattle's slices need. Any other
/// null stays null, so that a call that needs it aborts.
const VIEW: &str =
    "{ {(uint64_t)(uintptr_t)(len ? (const void *)ptr : snek_empty_ptr()), len, 0, 0} }";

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
