//! What Node, Bun and Deno find an addon by: the functions that it registers, with the small ones between Node-API and Rattle's, and
//! what a crate imports as `mir2llvm_node_NAME`, which calls Node-API. All that decides anything is in Rattle.
//!
//! An addon has no table of its own for this, as JavaScript gets each function as a property. Each has to have the signature that the
//! code here calls it with, which [`Addon::add`] checks before the types are lost.
//!
//! A value of Rattle's is an external, with the address of a global of this library and that of its finalizer as its tag. So one of
//! another library, or of another copy of this one, is refused. All targets have pointers of 64 bits.

use crate::abi::{self, Value, Way};
use crate::code::{Kind, POINTER, U64};
use crate::crossing::result_text;
use crate::{Binding, Module, Target};
use rattle_ir::interface::{Access, Interface, OPTION, RESULT, Type, is_elided};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

type Result<T> = std::result::Result<T, String>;

/// The start of the name of each import that this defines.
pub const PREFIX: &str = "mir2llvm_node_";

/// The names that a loader looks for.
const ENTRIES: [&str; 2] = [
    "napi_register_module_v1",
    "node_api_module_get_api_version_v1",
];

/// What calls an addon, and has the functions of Node-API.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Host {
    /// A process that loads it.
    Process,
}

impl Host {
    fn name(self, name: &str) -> String {
        match self {
            Host::Process => name.into(),
        }
    }

    /// The names that the host calls.
    pub fn entries(self) -> [String; 2] {
        ENTRIES.map(|it| self.name(it))
    }
}

/// An addon.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Addon {
    /// What takes a `Box` of the value that an external had, once JavaScript has lost it.
    pub end: Option<String>,
    /// The MIR path of each function, by its name in JavaScript.
    #[serde(default)]
    pub functions: BTreeMap<String, String>,
}

/// More would need room that isn't on the stack.
const MOST: usize = 64;

/// The one lifetime of a function's arguments and result, which no other name in it has.
fn scope(ty: &Type) -> Option<&str> {
    match ty {
        Type::Reference {
            access: Access::Unique,
            target,
            lifetime,
        } if is_elided(lifetime) => match &**target {
            Type::Named {
                path,
                arguments,
                lifetimes,
            } if path == "napi_raw::Env" && arguments.is_empty() => match &lifetimes[..] {
                [it] if !is_elided(it) && it != "'static" => Some(it),
                _ => None,
            },
            _ => None,
        },
        _ => None,
    }
}

fn is_js(ty: &Type, scope: &str) -> bool {
    matches!(ty, Type::Reference { access: Access::Shared, target, lifetime }
        if lifetime == scope && matches!(&**target, Type::Named { path, arguments, lifetimes }
            if path == "napi_raw::Js" && arguments.is_empty() && lifetimes.is_empty()))
}

fn arguments<'t>(ty: &'t Type, name: &str) -> &'t [Type] {
    match ty {
        Type::Named {
            path, arguments, ..
        } if path == name => arguments,
        _ => &[],
    }
}

fn is_raised(ty: &Type) -> bool {
    matches!(ty, Type::Named { path, .. } if path == "napi_raw::Raised")
}

/// The type of what an external has, if this is a `Box` of one that has no parameters.
fn boxed(ty: &Type) -> Option<&str> {
    match ty {
        Type::Named {
            path, arguments, ..
        } if path == "alloc::boxed::Box" => match &arguments[..] {
            [
                Type::Named {
                    path,
                    arguments,
                    lifetimes,
                },
                Type::Named { path: from, .. },
            ] if arguments.is_empty() && lifetimes.is_empty() && from == "alloc::alloc::Global" => {
                Some(path)
            }
            _ => None,
        },
        _ => None,
    }
}

struct Writer<'a> {
    binding: &'a Binding,
    interface: &'a Interface,
    out: String,
}

impl Writer<'_> {
    /// The symbol of a function that JavaScript calls, and how many arguments it takes beside the environment.
    fn function(&self, path: &str) -> Result<(&str, usize)> {
        let wrong = || format!("unsupported Node-API callback signature for {path}");
        let function = self.interface.functions.get(path).ok_or_else(wrong)?;
        let (env, own) = function.parameters.split_first().ok_or_else(wrong)?;
        let scope = scope(&env.ty).ok_or_else(wrong)?;
        let gives = arguments(&function.result, RESULT);
        let is_right = own.iter().all(|it| is_js(&it.ty, scope))
            && matches!(gives, [ok, error] if is_js(ok, scope) && is_raised(error))
            && own.len() <= MOST
            && !function.is_unsafe
            && function.receiver.is_none()
            && function.generics.is_empty()
            && !function.clauses.iter().any(|it| it == "requires");
        let symbol = self.binding.exports.get(path).filter(|_| is_right);
        Ok((symbol.ok_or_else(wrong)?, own.len()))
    }

    /// The symbol of `end`, whose type has to be that of what `store` takes and `value` gives.
    fn end(&self, path: &str) -> Result<&str> {
        let wrong = || format!("unsupported Node-API finalizer signature for {path}");
        let function = self.interface.functions.get(path).ok_or_else(wrong)?;
        let ty = match &function.parameters[..] {
            [it] => boxed(&it.ty),
            _ => None,
        };
        let ty = ty.ok_or_else(wrong)?;
        for (name, wants) in [("value", 0), ("store", 1)] {
            let symbol = format!("{PREFIX}{name}");
            let mut imports = self.binding.imports.iter();
            let Some((path, _)) = imports.find(|it| *it.1 == symbol) else {
                continue;
            };
            let import = self.interface.imports.get(path).ok_or_else(wrong)?;
            let of = match wants {
                0 => match arguments(&import.result, OPTION) {
                    [Type::Reference { target, .. }] => match &**target {
                        Type::Named { path, .. } => Some(path.as_str()),
                        _ => None,
                    },
                    _ => None,
                },
                _ => match import.parameters.last().map(|it| &it.ty) {
                    Some(it) => boxed(it),
                    None => None,
                },
            };
            if of != Some(ty) {
                return Err(format!("{path} has another type than the finalizer"));
            }
        }
        let is_right = !function.is_unsafe
            && function.receiver.is_none()
            && function.generics.is_empty()
            && function.result == Type::Unit
            && !function.clauses.iter().any(|it| it == "requires");
        let symbol = self.binding.exports.get(path).filter(|_| is_right);
        symbol.map(String::as_str).ok_or_else(wrong)
    }

    fn imports(&self, name: &str) -> bool {
        self.binding.imports.values().any(|it| it == name)
    }
}

impl Addon {
    /// Adds the functions to a translated module, and all that it imports as `mir2llvm_node_NAME`. It gives what the addon calls of its
    /// host.
    pub fn add(
        &self,
        module: &mut Module,
        target: Target,
        binding: &Binding,
        interface: &Interface,
        host: Host,
    ) -> Result<BTreeSet<String>> {
        binding.check(Some(interface))?;
        if let Some((path, it)) = (binding.imports.iter()).find(|it| !it.1.starts_with(PREFIX)) {
            return Err(format!("no addon has {it}, which {path} is"));
        }
        let mut taken = binding.exports.values().chain(binding.imports.values());
        let entries = host.entries();
        if let Some(it) = taken.find(|it| entries.contains(it)) {
            return Err(format!("duplicate Node-API entry point {it}"));
        }
        let mut own = Writer {
            binding,
            interface,
            out: String::new(),
        };
        let mut table = String::new();
        for (n, (name, path)) in self.functions.iter().enumerate() {
            let is_name = |it: u8| it.is_ascii_alphanumeric() || b"_:".contains(&it);
            if name.is_empty() || !name.bytes().all(is_name) {
                return Err(format!("invalid Node-API function name {name:?}"));
            }
            let (symbol, count) = own.function(path)?;
            let text = CALL.replace("SYMBOL", symbol);
            let loads: String = (0..count)
                .map(|n| {
                    format!(
                        "  %at.{n} = getelementptr ptr, ptr %args, i64 {n}\n  %a.{n} = load ptr, ptr %at.{n}, align 8\n"
                    )
                })
                .collect();
            let passed: String = (0..count).map(|n| format!(", ptr %a.{n}")).collect();
            let text = text
                .replace("NUMBER", &n.to_string())
                .replace("ROOM", &count.max(1).to_string())
                .replace("COUNT", &count.to_string())
                .replace("LOADS\n", &loads)
                .replace("PASSED", &passed);
            let _ = write!(
                own.out,
                "@node.name.{n} = private unnamed_addr constant [{} x i8] c\"{name}\\00\"\n{text}",
                name.len() + 1
            );
            let _ = writeln!(
                table,
                "  %node.function {{ ptr @node.name.{n}, i64 {}, ptr @node.call.{n} }},",
                name.len()
            );
        }
        let count = self.functions.len();
        let _ = writeln!(
            own.out,
            "%node.function = type {{ ptr, i64, ptr }}\n@node.functions = private constant [{} x %node.function] [\n{table}  %node.function zeroinitializer\n]",
            count + 1
        );
        own.out += &REGISTER.replace("COUNT", &count.to_string());
        let has_values = ["value", "store"]
            .iter()
            .any(|it| own.imports(&format!("{PREFIX}{it}")));
        if has_values {
            let end = (self.end.as_deref())
                .ok_or("nothing drops what the values of JavaScript's have")?;
            let end = own.end(end)?;
            let text = VALUES.replace("END", end);
            own.out += &text;
        }
        for (name, _) in OWN {
            if own.imports(&format!("{PREFIX}{name}")) {
                own.out += &helper(name, target)?;
            }
        }
        let mut known = binding.imports.values();
        if let Some(it) = known.find(|it| !own.out.contains(&format!("@{it}("))) {
            return Err(format!("nothing is known as {it}"));
        }
        Ok(join(&mut module.text, own.out, target, host))
    }
}

/// The Node-API helpers have C signatures, so their definitions must follow the same target ABI as the calls generated from MIR.
fn helper(name: &str, target: Target) -> Result<String> {
    let text = OWN
        .iter()
        .find(|(own, _)| *own == name)
        .map(|(_, text)| *text)
        .ok_or_else(|| format!("unknown Node-API helper {name}"))?;
    let bool = abi::extension(target, Kind::Bool);
    Ok(match name {
        "boolean" | "get_boolean" | "bigint" => text.replace("BOOL", bool),
        "get_bigint" => text.replace("sret([4 x i64]) align 8", "sret([32 x i8]) align 8"),
        "bytes" => bytes(target)?,
        _ => text.into(),
    })
}

/// The bytes helper returns C's `{ ptr, i64 }`, whose ABI differs on ARM64 and Windows x64.
fn bytes(target: Target) -> Result<String> {
    let value = Value {
        size: 16,
        align: 8,
        scalars: vec![(0, POINTER), (8, U64)],
        is_aggregate: true,
    };
    let way = abi::convention(target, &[], Some(&value))?.result;
    let result = result_text(&way);
    let (signature, end, no) = match &way {
        Way::Address(attributes) => (
            format!("define void @mir2llvm_node_bytes(ptr {attributes} %out, ptr %env, ptr %js)"),
            "  store ptr %place, ptr %out, align 8\n  %out.n = getelementptr i8, ptr %out, i64 8\n  store i64 %n, ptr %out.n, align 8\n  ret void\n",
            "  store [16 x i8] zeroinitializer, ptr %out, align 8\n  ret void\n",
        ),
        Way::Parts(_) if result == "{ ptr, i64 }" => (
            "define { ptr, i64 } @mir2llvm_node_bytes(ptr %env, ptr %js)".into(),
            "  %a = insertvalue { ptr, i64 } undef, ptr %place, 0\n  %b = insertvalue { ptr, i64 } %a, i64 %n, 1\n  ret { ptr, i64 } %b\n",
            "  ret { ptr, i64 } zeroinitializer\n",
        ),
        Way::Parts(_) if result == "[2 x i64]" => (
            "define [2 x i64] @mir2llvm_node_bytes(ptr %env, ptr %js)".into(),
            "  %address = ptrtoint ptr %place to i64\n  %a = insertvalue [2 x i64] undef, i64 %address, 0\n  %b = insertvalue [2 x i64] %a, i64 %n, 1\n  ret [2 x i64] %b\n",
            "  ret [2 x i64] zeroinitializer\n",
        ),
        _ => return Err(format!("no Node-API bytes ABI on {}", target.name())),
    };
    Ok(format!(
        "{signature} {{\n  %type = alloca i32, align 4\n  %len = alloca i64, align 8\n  %data = alloca ptr, align 8\n  %buffer = alloca ptr, align 8\n  %offset = alloca i64, align 8\n  %is = alloca i8, align 1\n  %detached = alloca i8, align 1\n  store i32 -1, ptr %type, align 4\n  store ptr null, ptr %data, align 8\n  store i8 0, ptr %is, align 1\n  %status = call i32 @napi_get_typedarray_info(ptr %env, ptr %js, ptr %type, ptr %len, ptr %data, ptr %buffer, ptr %offset)\n  %is_ok = icmp eq i32 %status, 0\n  %its = load i32, ptr %type, align 4\n  %is_u8 = icmp eq i32 %its, 1\n  %is_array = and i1 %is_ok, %is_u8\n  br i1 %is_array, label %array, label %no\narray:\n  %of = load ptr, ptr %buffer, align 8\n  %asked = call i32 @napi_is_arraybuffer(ptr %env, ptr %of, ptr %is)\n  %it = load i8, ptr %is, align 1\n  %is_own_buffer = icmp ne i8 %it, 0\n  store i8 0, ptr %detached, align 1\n  %detached_status = call i32 @napi_is_detached_arraybuffer(ptr %env, ptr %of, ptr %detached)\n  %detached_it = load i8, ptr %detached, align 1\n  %is_detached = icmp ne i8 %detached_it, 0\n  %is_attached = xor i1 %is_detached, true\n  %is_detached_ok = icmp eq i32 %detached_status, 0\n  %is_own_attached = and i1 %is_own_buffer, %is_attached\n  %is_own = and i1 %is_own_attached, %is_detached_ok\n  br i1 %is_own, label %own, label %no\nown:\n  %n = load i64, ptr %len, align 8\n  %at = load ptr, ptr %data, align 8\n  %is_empty = icmp eq i64 %n, 0\n  br i1 %is_empty, label %yes, label %some\nsome:\n  %is_none = icmp eq ptr %at, null\n  br i1 %is_none, label %no, label %yes\nyes:\n  %place = phi ptr [ inttoptr (i64 1 to ptr), %own ], [ %at, %some ]\n{end}no:\n{no}}}\n"
    ))
}

/// Node-API fills in `undefined` for each argument that JavaScript didn't give. The environment has no scope of its own in the call.
const CALL: &str = "\
define internal ptr @node.call.NUMBER(ptr %env, ptr %info) {
  %args = alloca [ROOM x ptr], align 8
  %count = alloca i64, align 8
  store i64 COUNT, ptr %count, align 8
  %status = call i32 @napi_get_cb_info(ptr %env, ptr %info, ptr %count, ptr %args, ptr null, ptr null)
  %is_ok = icmp eq i32 %status, 0
  br i1 %is_ok, label %go, label %no
go:
LOADS
  %r = call ptr @SYMBOL(ptr %envPASSED)
  ret ptr %r
no:
  call void @node.failed(ptr %env)
  ret ptr null
}
";

/// Version 8 has all that this calls: type tags, `bigint` and externals.
const REGISTER: &str = "\
@node.text.failed = private unnamed_addr constant [22 x i8] c\"Node-API call failed.\\00\"
define internal void @node.failed(ptr %env) cold noinline {
  %is = alloca i8, align 1
  store i8 0, ptr %is, align 1
  %status = call i32 @napi_is_exception_pending(ptr %env, ptr %is)
  %it = load i8, ptr %is, align 1
  %is_pending = icmp ne i8 %it, 0
  br i1 %is_pending, label %end, label %throw
throw:
  %thrown = call i32 @napi_throw_error(ptr %env, ptr null, ptr @node.text.failed)
  br label %end
end:
  ret void
}
define i32 @node_api_module_get_api_version_v1() {
  ret i32 8
}
define ptr @napi_register_module_v1(ptr %env, ptr %exports) {
  %made = alloca ptr, align 8
  br label %next
next:
  %n = phi i64 [ 0, %0 ], [ %after, %put ]
  %is_end = icmp eq i64 %n, COUNT
  br i1 %is_end, label %end, label %one
one:
  %of = getelementptr %node.function, ptr @node.functions, i64 %n
  %name = load ptr, ptr %of, align 8
  %len.at = getelementptr %node.function, ptr %of, i64 0, i32 1
  %len = load i64, ptr %len.at, align 8
  %call.at = getelementptr %node.function, ptr %of, i64 0, i32 2
  %call = load ptr, ptr %call.at, align 8
  %status = call i32 @napi_create_function(ptr %env, ptr %name, i64 %len, ptr %call, ptr null, ptr %made)
  %is_ok = icmp eq i32 %status, 0
  br i1 %is_ok, label %put, label %no
put:
  %it = load ptr, ptr %made, align 8
  %set = call i32 @napi_set_named_property(ptr %env, ptr %exports, ptr %name, ptr %it)
  %after = add i64 %n, 1
  %is_set = icmp eq i32 %set, 0
  br i1 %is_set, label %next, label %no
no:
  call void @node.failed(ptr %env)
  ret ptr null
end:
  ret ptr %exports
}
";

/// The tag is made of two addresses that nothing else in the process has while this library is there.
const VALUES: &str = "\
@node.mark = private global i64 0
define internal void @node.end(ptr %env, ptr %data, ptr %hint) {
  call void @END(ptr %data)
  ret void
}
define internal void @node.tag(ptr %to) alwaysinline {
  store i64 ptrtoint (ptr @node.mark to i64), ptr %to, align 8
  %second = getelementptr i64, ptr %to, i64 1
  store i64 ptrtoint (ptr @node.end to i64), ptr %second, align 8
  ret void
}
";

/// What the crates can import, by its name after [`PREFIX`]. `value` and `store` are in the addon's own crate, as only that knows the
/// type, and the rest in `napi_raw`.
const OWN: &[(&str, &str)] = &[
    (
        "value",
        "\
define ptr @mir2llvm_node_value(ptr %env, ptr %js) {
  %tag = alloca [2 x i64], align 8
  %is = alloca i8, align 1
  %out = alloca ptr, align 8
  %kind = alloca i32, align 4
  store i32 0, ptr %kind, align 4
  %typed = call i32 @napi_typeof(ptr %env, ptr %js, ptr %kind)
  %its = load i32, ptr %kind, align 4
  %is_external = icmp eq i32 %its, 8
  br i1 %is_external, label %external, label %no
external:
  call void @node.tag(ptr %tag)
  store i8 0, ptr %is, align 1
  %checked = call i32 @napi_check_object_type_tag(ptr %env, ptr %js, ptr %tag, ptr %is)
  %it = load i8, ptr %is, align 1
  %is_ours = icmp ne i8 %it, 0
  br i1 %is_ours, label %ours, label %no
ours:
  store ptr null, ptr %out, align 8
  %got = call i32 @napi_get_value_external(ptr %env, ptr %js, ptr %out)
  %at = load ptr, ptr %out, align 8
  ret ptr %at
no:
  ret ptr null
}
",
    ),
    (
        // Once the external is there, it has the value, and its finalizer runs also if it gets no tag.
        "store",
        "\
define ptr @mir2llvm_node_store(ptr %env, ptr %it) {
  %tag = alloca [2 x i64], align 8
  %out = alloca ptr, align 8
  %made = call i32 @napi_create_external(ptr %env, ptr %it, ptr @node.end, ptr null, ptr %out)
  %is_made = icmp eq i32 %made, 0
  br i1 %is_made, label %mark, label %lost
lost:
  call void @node.end(ptr %env, ptr %it, ptr null)
  br label %no
mark:
  %js = load ptr, ptr %out, align 8
  call void @node.tag(ptr %tag)
  %tagged = call i32 @napi_type_tag_object(ptr %env, ptr %js, ptr %tag)
  %is_ok = icmp eq i32 %tagged, 0
  br i1 %is_ok, label %yes, label %no
yes:
  ret ptr %js
no:
  call void @node.failed(ptr %env)
  ret ptr null
}
",
    ),
    (
        "kind",
        "\
define i32 @mir2llvm_node_kind(ptr %env, ptr %js) {
  %out = alloca i32, align 4
  store i32 0, ptr %out, align 4
  %status = call i32 @napi_typeof(ptr %env, ptr %js, ptr %out)
  %r = load i32, ptr %out, align 4
  ret i32 %r
}
",
    ),
    (
        "null",
        "\
define ptr @mir2llvm_node_null(ptr %env) {
  %out = alloca ptr, align 8
  %status = call i32 @napi_get_null(ptr %env, ptr %out)
  %is_ok = icmp eq i32 %status, 0
  br i1 %is_ok, label %yes, label %no
yes:
  %r = load ptr, ptr %out, align 8
  ret ptr %r
no:
  call void @node.failed(ptr %env)
  ret ptr null
}
",
    ),
    (
        "boolean",
        "\
define ptr @mir2llvm_node_boolean(ptr %env, i1 BOOL %value) {
  %out = alloca ptr, align 8
  %status = call i32 @napi_get_boolean(ptr %env, i1 BOOL %value, ptr %out)
  %is_ok = icmp eq i32 %status, 0
  br i1 %is_ok, label %yes, label %no
yes:
  %r = load ptr, ptr %out, align 8
  ret ptr %r
no:
  call void @node.failed(ptr %env)
  ret ptr null
}
",
    ),
    (
        "get_boolean",
        "\
define BOOL i1 @mir2llvm_node_get_boolean(ptr %env, ptr %js) {
  %out = alloca i8, align 1
  store i8 0, ptr %out, align 1
  %status = call i32 @napi_get_value_bool(ptr %env, ptr %js, ptr %out)
  %it = load i8, ptr %out, align 1
  %r = icmp ne i8 %it, 0
  ret i1 %r
}
",
    ),
    (
        "number",
        "\
define ptr @mir2llvm_node_number(ptr %env, double %value) {
  %out = alloca ptr, align 8
  %status = call i32 @napi_create_double(ptr %env, double %value, ptr %out)
  %is_ok = icmp eq i32 %status, 0
  br i1 %is_ok, label %yes, label %no
yes:
  %r = load ptr, ptr %out, align 8
  ret ptr %r
no:
  call void @node.failed(ptr %env)
  ret ptr null
}
",
    ),
    (
        "get_number",
        "\
define double @mir2llvm_node_get_number(ptr %env, ptr %js) {
  %out = alloca double, align 8
  store double 0x7FF8000000000000, ptr %out, align 8
  %status = call i32 @napi_get_value_double(ptr %env, ptr %js, ptr %out)
  %r = load double, ptr %out, align 8
  ret double %r
}
",
    ),
    (
        "get_integer",
        "\
define i64 @mir2llvm_node_get_integer(ptr %env, ptr %js) {
  %out = alloca i64, align 8
  store i64 0, ptr %out, align 8
  %status = call i32 @napi_get_value_int64(ptr %env, ptr %js, ptr %out)
  %r = load i64, ptr %out, align 8
  ret i64 %r
}
",
    ),
    (
        "bigint",
        "\
define ptr @mir2llvm_node_bigint(ptr %env, i1 BOOL %is_negative, i64 %low, i64 %high) {
  %out = alloca ptr, align 8
  %words = alloca [2 x i64], align 8
  store i64 %low, ptr %words, align 8
  %second = getelementptr i64, ptr %words, i64 1
  store i64 %high, ptr %second, align 8
  %sign = zext i1 %is_negative to i32
  %is_long = icmp ne i64 %high, 0
  %count = select i1 %is_long, i64 2, i64 1
  %status = call i32 @napi_create_bigint_words(ptr %env, i32 %sign, i64 %count, ptr %words, ptr %out)
  %is_ok = icmp eq i32 %status, 0
  br i1 %is_ok, label %yes, label %no
yes:
  %r = load ptr, ptr %out, align 8
  ret ptr %r
no:
  call void @node.failed(ptr %env)
  ret ptr null
}
",
    ),
    (
        // Its result is C's `{ i32, i64, i64, i64 }`, which comes by an address.
        "get_bigint",
        "\
define void @mir2llvm_node_get_bigint(ptr sret([4 x i64]) align 8 %out, ptr %env, ptr %js) {
  store [4 x i64] zeroinitializer, ptr %out, align 8
  %count = getelementptr i64, ptr %out, i64 1
  store i64 2, ptr %count, align 8
  %words = getelementptr i64, ptr %out, i64 2
  %status = call i32 @napi_get_value_bigint_words(ptr %env, ptr %js, ptr %out, ptr %count, ptr %words)
  %is_ok = icmp eq i32 %status, 0
  br i1 %is_ok, label %end, label %no
no:
  store i64 -1, ptr %count, align 8
  br label %end
end:
  ret void
}
",
    ),
    (
        // An `ArrayBuffer` of its own says that no other thread has it. Only a list without bytes may have no address.
        "bytes",
        "\
define { ptr, i64 } @mir2llvm_node_bytes(ptr %env, ptr %js) {
  %type = alloca i32, align 4
  %len = alloca i64, align 8
  %data = alloca ptr, align 8
  %buffer = alloca ptr, align 8
  %offset = alloca i64, align 8
  %is = alloca i8, align 1
  store i32 -1, ptr %type, align 4
  store ptr null, ptr %data, align 8
  store i8 0, ptr %is, align 1
  %status = call i32 @napi_get_typedarray_info(ptr %env, ptr %js, ptr %type, ptr %len, ptr %data, ptr %buffer, ptr %offset)
  %is_ok = icmp eq i32 %status, 0
  %its = load i32, ptr %type, align 4
  %is_u8 = icmp eq i32 %its, 1
  %is_array = and i1 %is_ok, %is_u8
  br i1 %is_array, label %array, label %no
array:
  %of = load ptr, ptr %buffer, align 8
  %asked = call i32 @napi_is_arraybuffer(ptr %env, ptr %of, ptr %is)
  %it = load i8, ptr %is, align 1
  %is_own = icmp ne i8 %it, 0
  br i1 %is_own, label %own, label %no
own:
  %n = load i64, ptr %len, align 8
  %at = load ptr, ptr %data, align 8
  %is_empty = icmp eq i64 %n, 0
  br i1 %is_empty, label %yes, label %some
some:
  %is_none = icmp eq ptr %at, null
  br i1 %is_none, label %no, label %yes
yes:
  %place = phi ptr [ inttoptr (i64 1 to ptr), %own ], [ %at, %some ]
  %a = insertvalue { ptr, i64 } undef, ptr %place, 0
  %b = insertvalue { ptr, i64 } %a, i64 %n, 1
  ret { ptr, i64 } %b
no:
  ret { ptr, i64 } zeroinitializer
}
",
    ),
    (
        "copied",
        "\
define ptr @mir2llvm_node_copied(ptr %env, ptr %from, i64 %len) {
  %data = alloca ptr, align 8
  %buffer = alloca ptr, align 8
  %out = alloca ptr, align 8
  %made = call i32 @napi_create_arraybuffer(ptr %env, i64 %len, ptr %data, ptr %buffer)
  %is_made = icmp eq i32 %made, 0
  br i1 %is_made, label %room, label %no
room:
  %is_empty = icmp eq i64 %len, 0
  br i1 %is_empty, label %array, label %copy
copy:
  %to = load ptr, ptr %data, align 8
  call void @llvm.memcpy.p0.p0.i64(ptr %to, ptr %from, i64 %len, i1 false)
  br label %array
array:
  %of = load ptr, ptr %buffer, align 8
  %status = call i32 @napi_create_typedarray(ptr %env, i32 1, i64 %len, ptr %of, i64 0, ptr %out)
  %is_ok = icmp eq i32 %status, 0
  br i1 %is_ok, label %yes, label %no
yes:
  %r = load ptr, ptr %out, align 8
  ret ptr %r
no:
  call void @node.failed(ptr %env)
  ret ptr null
}
",
    ),
    (
        "array",
        "\
define ptr @mir2llvm_node_array(ptr %env, i32 %len) {
  %out = alloca ptr, align 8
  %n = zext i32 %len to i64
  %status = call i32 @napi_create_array_with_length(ptr %env, i64 %n, ptr %out)
  %is_ok = icmp eq i32 %status, 0
  br i1 %is_ok, label %yes, label %no
yes:
  %r = load ptr, ptr %out, align 8
  ret ptr %r
no:
  call void @node.failed(ptr %env)
  ret ptr null
}
",
    ),
    (
        "length",
        "\
define i64 @mir2llvm_node_length(ptr %env, ptr %js) {
  %is = alloca i8, align 1
  %len = alloca i32, align 4
  store i8 0, ptr %is, align 1
  %asked = call i32 @napi_is_array(ptr %env, ptr %js, ptr %is)
  %it = load i8, ptr %is, align 1
  %is_array = icmp ne i8 %it, 0
  br i1 %is_array, label %array, label %no
array:
  %status = call i32 @napi_get_array_length(ptr %env, ptr %js, ptr %len)
  %is_ok = icmp eq i32 %status, 0
  br i1 %is_ok, label %yes, label %no
yes:
  %n = load i32, ptr %len, align 4
  %r = zext i32 %n to i64
  ret i64 %r
no:
  ret i64 -1
}
",
    ),
    (
        "item",
        "\
define ptr @mir2llvm_node_item(ptr %env, ptr %array, i32 %at) {
  %out = alloca ptr, align 8
  %status = call i32 @napi_get_element(ptr %env, ptr %array, i32 %at, ptr %out)
  %is_ok = icmp eq i32 %status, 0
  br i1 %is_ok, label %yes, label %no
yes:
  %r = load ptr, ptr %out, align 8
  ret ptr %r
no:
  call void @node.failed(ptr %env)
  ret ptr null
}
",
    ),
    (
        "put",
        "\
define i32 @mir2llvm_node_put(ptr %env, ptr %array, i32 %at, ptr %item) {
  %status = call i32 @napi_set_element(ptr %env, ptr %array, i32 %at, ptr %item)
  %is_ok = icmp eq i32 %status, 0
  br i1 %is_ok, label %end, label %no
no:
  call void @node.failed(ptr %env)
  br label %end
end:
  ret i32 %status
}
",
    ),
    (
        "throw",
        "\
define void @mir2llvm_node_throw(ptr %env, i32 %class, ptr %message, i64 %len) cold {
  %text = alloca ptr, align 8
  %error = alloca ptr, align 8
  %written = call i32 @napi_create_string_utf8(ptr %env, ptr %message, i64 %len, ptr %text)
  %is_written = icmp eq i32 %written, 0
  br i1 %is_written, label %make, label %no
make:
  %it = load ptr, ptr %text, align 8
  %is_type = icmp eq i32 %class, 0
  br i1 %is_type, label %type, label %range
type:
  %first = call i32 @napi_create_type_error(ptr %env, ptr null, ptr %it, ptr %error)
  br label %made
range:
  %other = call i32 @napi_create_range_error(ptr %env, ptr null, ptr %it, ptr %error)
  br label %made
made:
  %status = phi i32 [ %first, %type ], [ %other, %range ]
  %is_made = icmp eq i32 %status, 0
  br i1 %is_made, label %throw, label %no
throw:
  %own = load ptr, ptr %error, align 8
  %thrown = call i32 @napi_throw(ptr %env, ptr %own)
  %is_thrown = icmp eq i32 %thrown, 0
  br i1 %is_thrown, label %end, label %no
no:
  call void @node.failed(ptr %env)
  br label %end
end:
  ret void
}
",
    ),
];

/// What the text above calls of Node-API.
const API: &[(&str, &str)] = &[
    ("napi_check_object_type_tag", "(ptr, ptr, ptr, ptr)"),
    ("napi_create_array_with_length", "(ptr, i64, ptr)"),
    ("napi_create_arraybuffer", "(ptr, i64, ptr, ptr)"),
    ("napi_create_bigint_words", "(ptr, i32, i64, ptr, ptr)"),
    ("napi_create_double", "(ptr, double, ptr)"),
    ("napi_create_external", "(ptr, ptr, ptr, ptr, ptr)"),
    ("napi_create_function", "(ptr, ptr, i64, ptr, ptr, ptr)"),
    ("napi_create_range_error", "(ptr, ptr, ptr, ptr)"),
    ("napi_create_string_utf8", "(ptr, ptr, i64, ptr)"),
    ("napi_create_type_error", "(ptr, ptr, ptr, ptr)"),
    ("napi_create_typedarray", "(ptr, i32, i64, ptr, i64, ptr)"),
    ("napi_get_array_length", "(ptr, ptr, ptr)"),
    ("napi_get_boolean", "(ptr, i1 zeroext, ptr)"),
    ("napi_get_cb_info", "(ptr, ptr, ptr, ptr, ptr, ptr)"),
    ("napi_get_element", "(ptr, ptr, i32, ptr)"),
    ("napi_get_null", "(ptr, ptr)"),
    (
        "napi_get_typedarray_info",
        "(ptr, ptr, ptr, ptr, ptr, ptr, ptr)",
    ),
    ("napi_get_value_bigint_words", "(ptr, ptr, ptr, ptr, ptr)"),
    ("napi_get_value_bool", "(ptr, ptr, ptr)"),
    ("napi_get_value_double", "(ptr, ptr, ptr)"),
    ("napi_get_value_external", "(ptr, ptr, ptr)"),
    ("napi_get_value_int64", "(ptr, ptr, ptr)"),
    ("napi_is_array", "(ptr, ptr, ptr)"),
    ("napi_is_arraybuffer", "(ptr, ptr, ptr)"),
    ("napi_is_detached_arraybuffer", "(ptr, ptr, ptr)"),
    ("napi_is_exception_pending", "(ptr, ptr)"),
    ("napi_set_element", "(ptr, ptr, i32, ptr)"),
    ("napi_set_named_property", "(ptr, ptr, ptr, ptr)"),
    ("napi_throw", "(ptr, ptr)"),
    ("napi_throw_error", "(ptr, ptr, ptr)"),
    ("napi_type_tag_object", "(ptr, ptr, ptr)"),
    ("napi_typeof", "(ptr, ptr, ptr)"),
];

/// Adds the text to the module, which declared what that defines.
fn join(module: &mut String, mut own: String, target: Target, host: Host) -> BTreeSet<String> {
    let is_ours =
        |line: &&str| line.starts_with("declare ") && line.contains(&format!("@{PREFIX}"));
    let kept: Vec<&str> = module.lines().filter(|it| !is_ours(it)).collect();
    let mut all = kept.join("\n") + "\n";
    if own.contains("@llvm.memcpy.p0.p0.i64(")
        && !all.contains("declare void @llvm.memcpy.p0.p0.i64(")
    {
        all += "declare void @llvm.memcpy.p0.p0.i64(ptr, ptr, i64, i1)\n";
    }
    let mut calls = BTreeSet::new();
    for (name, takes) in API {
        let (from, to) = (format!("@{name}("), host.name(name));
        if own.contains(&from) {
            own = own.replace(&from, &format!("@{to}("));
            let takes = match *name {
                "napi_get_boolean" => takes.replace(
                    "i1 zeroext",
                    &format!("i1 {}", abi::extension(target, Kind::Bool)),
                ),
                _ => (*takes).into(),
            };
            let _ = writeln!(all, "declare i32 @{to}{takes}");
            calls.insert(to);
        }
    }
    for name in ENTRIES {
        own = own.replace(&format!("@{name}("), &format!("@{}(", host.name(name)));
    }
    all += &own;
    *module = all;
    calls
}
