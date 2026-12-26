//! Static CPython tables. Rattle supplies the callbacks and the typed call to
//! PyModuleDef_Init. The loader supplies the attached thread and live arguments.
//! All supported targets have 64-bit pointers and Py_ssize_t.

use crate::{Binding, Module};
use rattle_ir::interface::{Access, Interface, OPTION, RESULT, Type, is_elided};
use std::collections::BTreeSet;
use std::fmt::Write;

/// A module function that takes one positional argument (METH_O).
pub struct Method<'a> {
    pub name: &'a str,
    pub docs: &'a str,
    /// The MIR path of a function taking Python and a borrowed object.
    pub path: &'a str,
}

fn named(ty: &Type, name: &str) -> bool {
    matches!(ty, Type::Named { path, arguments, lifetimes }
        if path == name && arguments.is_empty() && lifetimes.is_empty())
}

fn shared(ty: &Type, name: &str, permanent: bool) -> bool {
    matches!(ty, Type::Reference { access: Access::Shared, target, lifetime }
        if named(target, name) && if permanent { lifetime == "'static" } else { is_elided(lifetime) })
}

/// Check the Rattle types before erasing them to LLVM pointers. In particular,
/// a function that takes ownership can't be called with a borrowed argument.
fn callback<'a>(
    binding: &'a Binding,
    interface: &Interface,
    path: &str,
    init: bool,
) -> Result<&'a str, String> {
    let wrong = || format!("unsupported CPython callback signature for {path}");
    let function = interface.functions.get(path).ok_or_else(wrong)?;
    let [token, arg] = &function.parameters[..] else {
        return Err(wrong());
    };
    let python = matches!(&token.ty, Type::Named { path, arguments, lifetimes }
        if path == "cpython_raw::Python" && arguments.is_empty()
            && matches!(&lifetimes[..], [it] if is_elided(it)));
    let Type::Named {
        path: kind,
        arguments,
        lifetimes,
    } = &function.result
    else {
        return Err(wrong());
    };
    let valid = if init {
        shared(&arg.ty, "cpython_raw::ModuleDef", true)
            && kind == OPTION
            && matches!(&arguments[..], [it] if shared(it, "cpython_raw::Object", true))
    } else {
        shared(&arg.ty, "cpython_raw::Object", false)
            && kind == RESULT
            && matches!(&arguments[..], [ok, err] if named(ok, "cpython_raw::Owned") && named(err, "cpython_raw::Raised"))
    };
    if !valid
        || !python
        || !lifetimes.is_empty()
        || function.is_unsafe
        || function.receiver.is_some()
        || !function.generics.is_empty()
        || function.clauses.iter().any(|it| it == "requires")
    {
        return Err(wrong());
    }
    binding
        .exports
        .get(path)
        .map(String::as_str)
        .ok_or_else(wrong)
}

fn string(out: &mut String, id: &str, text: &str) -> Result<(), String> {
    if text.as_bytes().contains(&0) {
        return Err(format!("embedded null in CPython {id}"));
    }
    let _ = write!(
        out,
        "@py.{id} = private constant [{} x i8] c\"",
        text.len() + 1
    );
    for byte in text.bytes() {
        let _ = write!(out, "\\{byte:02X}");
    }
    out.push_str("\\00\"\n");
    Ok(())
}

/// Entry points for the two stable ABIs. Choose which one to publish when
/// linking, so the other table and its imports can be discarded.
pub struct Entries {
    pub abi3: String,
    pub abi3t: String,
}

/// Add a multi-phase extension to a translated module.
pub fn extension(
    module: &mut Module,
    binding: &Binding,
    interface: &Interface,
    name: &str,
    methods: &[Method<'_>],
) -> Result<Entries, String> {
    binding.check(Some(interface))?;
    let valid = |s: &str| {
        !s.is_empty()
            && !s.starts_with(|c: char| c.is_ascii_digit())
            && s.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
    };
    if !valid(name) {
        return Err(format!("invalid CPython module name {name:?}"));
    }
    let entry = format!("PyInit_{name}");
    let export = format!("PyModExport_{name}");
    if binding
        .exports
        .values()
        .chain(binding.imports.values())
        .any(|it| it == &entry || it == &export)
    {
        return Err(format!("duplicate CPython entry point for {name}"));
    }
    let init = callback(binding, interface, "cpython::init", true)?;
    let mut names = BTreeSet::new();
    let mut out = String::new();
    string(&mut out, "name", name)?;
    let mut table = String::new();
    for (index, method) in methods.iter().enumerate() {
        if !valid(method.name) || !names.insert(method.name) {
            return Err(format!(
                "invalid or repeated CPython method {:?}",
                method.name
            ));
        }
        let call = callback(binding, interface, method.path, false)?;
        string(&mut out, &format!("name.{index}"), method.name)?;
        string(&mut out, &format!("doc.{index}"), method.docs)?;
        // CPython passes its module as the first argument. A Rattle module
        // function only needs the second. The attached token takes no bytes.
        let _ = writeln!(
            out,
            "define internal ptr @py.call.{index}(ptr %module, ptr %arg) {{\n  %r = call ptr @{call}(ptr %arg)\n  ret ptr %r\n}}"
        );
        let _ = writeln!(
            table,
            "  %py.method {{ ptr @py.name.{index}, ptr @py.call.{index}, i32 8, ptr @py.doc.{index} }},"
        );
    }
    let count = methods.len() + 1;
    let _ = writeln!(out, "%py.method = type {{ ptr, ptr, i32, ptr }}
@py.methods = private constant [{count} x %py.method] [
{table}  %py.method zeroinitializer
]
@py.slots = private constant [1 x {{ i32, ptr }}] zeroinitializer
%py.def = type {{ i64, ptr, ptr, i64, ptr, ptr, ptr, i64, ptr, ptr, ptr, ptr, ptr }}
@py.def = private global %py.def {{ i64 1, ptr null, ptr null, i64 0, ptr null, ptr @py.name, ptr null, i64 0, ptr @py.methods, ptr @py.slots, ptr null, ptr null, ptr null }}
define ptr @{entry}() {{
  %r = call ptr @{init}(ptr @py.def)
  ret ptr %r
}}");
    // PySlot (3.15): STATIC_DATA for the ABI, name and methods, DATA for
    // the interpreter and GIL policies. The ABI flags declare stable (1)
    // and compatible with either GIL mode (2 | 4). All storage is static.
    let version = 0x030f_0000;
    let _ = writeln!(
        out,
        "%py.abi = type {{ i8, i8, i16, i32, i32 }}
@py.abi = private constant %py.abi {{ i8 1, i8 0, i16 7, i32 {version}, i32 {version} }}
%py.slot = type {{ i16, i16, i32, ptr }}
@py.export.slots = private constant [6 x %py.slot] [
  %py.slot {{ i16 109, i16 2, i32 0, ptr @py.abi }},
  %py.slot {{ i16 100, i16 2, i32 0, ptr @py.name }},
  %py.slot {{ i16 103, i16 2, i32 0, ptr @py.methods }},
  %py.slot {{ i16 86, i16 4, i32 0, ptr null }},
  %py.slot {{ i16 87, i16 4, i32 0, ptr inttoptr (i64 1 to ptr) }},
  %py.slot zeroinitializer
]
define ptr @{export}() {{ ret ptr @py.export.slots }}"
    );
    module.text.push_str(&out);
    Ok(Entries {
        abi3: entry,
        abi3t: export,
    })
}
