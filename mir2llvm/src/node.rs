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
use crate::{Binding, Module, NativeTarget};
use mir2llvm_ir::{
    BasicBlock, Function, Instruction, Linkage, Parameter, Type as IrType, Value as IrValue,
};
use rattle_ir::interface::{Access, Interface, OPTION, RESULT, Type, is_elided};
use std::collections::BTreeSet;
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

pub use snek_manifest::{Addon, Tasks};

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

    /// The symbols of what queued work goes through. Its types have to be that of what `queue` takes, and one of the answer.
    fn tasks(&self, tasks: &Tasks) -> Result<[&str; 4]> {
        let wrong = |path: &str| format!("unsupported Node-API task signature for {path}");
        let of = |path: &str| {
            let function = self.interface.functions.get(path).filter(|it| {
                !it.is_unsafe
                    && it.receiver.is_none()
                    && it.generics.is_empty()
                    && !it.clauses.iter().any(|it| it == "requires")
            });
            let symbol = self.binding.exports.get(path);
            function.zip(symbol).ok_or_else(|| wrong(path))
        };
        let (run, run_symbol) = of(&tasks.run)?;
        let (work, answer) = match &run.parameters[..] {
            [it] => boxed(&it.ty).zip(boxed(&run.result)),
            _ => None,
        }
        .ok_or_else(|| wrong(&tasks.run))?;
        let (skip, skip_symbol) = of(&tasks.skip)?;
        let is_skip = matches!(&skip.parameters[..], [it] if boxed(&it.ty) == Some(work));
        if !is_skip || skip.result != Type::Unit {
            return Err(wrong(&tasks.skip));
        }
        let (deliver, deliver_symbol) = of(&tasks.deliver)?;
        let is_delivery = match &deliver.parameters[..] {
            [env, it] => scope(&env.ty).is_some_and(|scope| {
                boxed(&it.ty) == Some(answer)
                    && matches!(arguments(&deliver.result, RESULT), [ok, error] if is_js(ok, scope) && is_raised(error))
            }),
            _ => false,
        };
        if !is_delivery {
            return Err(wrong(&tasks.deliver));
        }
        let (lose, lose_symbol) = of(&tasks.lose)?;
        let is_loss = matches!(&lose.parameters[..], [it] if boxed(&it.ty) == Some(answer));
        if !is_loss || lose.result != Type::Unit {
            return Err(wrong(&tasks.lose));
        }
        let symbol = format!("{PREFIX}queue");
        let queued = (self.binding.imports.iter()).find(|it| *it.1 == symbol);
        let (path, _) = queued.ok_or("nothing queues the work of the addon's tasks")?;
        let import = self.interface.imports.get(path);
        let takes = import.and_then(|it| boxed(&it.parameters.last()?.ty));
        if takes != Some(work) {
            return Err(format!("{path} has another type than {}", tasks.run));
        }
        Ok([run_symbol, skip_symbol, deliver_symbol, lose_symbol])
    }

    fn imports(&self, name: &str) -> bool {
        self.binding.imports.values().any(|it| it == name)
    }
}

/// Adds the functions to a translated module, and all that it imports as `mir2llvm_node_NAME`. It gives what the addon calls of its
/// host.
pub fn add(
    addon: &Addon,
    module: &mut Module,
    target: NativeTarget,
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
    for (n, (name, path)) in addon.functions.iter().enumerate() {
        let is_name = |it: u8| it.is_ascii_alphanumeric() || b"_:".contains(&it);
        if name.is_empty() || !name.bytes().all(is_name) {
            return Err(format!("invalid Node-API function name {name:?}"));
        }
        let (symbol, count) = own.function(path)?;
        let text = call_text(n, symbol, count);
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
    let count = addon.functions.len();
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
        let end =
            (addon.end.as_deref()).ok_or("nothing drops what the values of JavaScript's have")?;
        let end = own.end(end)?;
        let text = VALUES.replace("END", end);
        own.out += &text;
    }
    if let Some(tasks) = &addon.tasks {
        let [run, skip, deliver, lose] = own.tasks(tasks)?;
        let text = TASKS
            .replace("RUN", run)
            .replace("SKIP", skip)
            .replace("DELIVER", deliver)
            .replace("LOSE", lose);
        own.out += &text;
    } else if own.imports(&format!("{PREFIX}queue")) {
        return Err("nothing runs the work that the addon queues".into());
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

/// The Node-API helpers have C signatures, so their definitions must follow the same target ABI as the calls generated from MIR.
fn helper(name: &str, target: NativeTarget) -> Result<String> {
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
fn bytes(target: NativeTarget) -> Result<String> {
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

/// Node-API fills in `undefined` for each argument that JavaScript didn't give. The environment has no scope of its own in the call. One
/// extra argument is allowed, so that even hosts that cap argc at the supplied capacity detect excess arguments.
fn call_text(number: usize, symbol: &str, count: usize) -> String {
    let ptr = IrType::Pointer;
    let i1 = IrType::Integer(1);
    let i32 = IrType::Integer(32);
    let i64 = IrType::Integer(64);
    let room = count + 1;
    let mut function = Function::new(format!("node.call.{number}"), ptr.clone());
    function.linkage = Linkage::Internal;
    function.parameters = vec![
        Parameter {
            ty: ptr.clone(),
            name: "env".into(),
            attributes: Vec::new(),
        },
        Parameter {
            ty: ptr.clone(),
            name: "info".into(),
            attributes: Vec::new(),
        },
    ];
    let mut entry = BasicBlock::new("entry");
    entry.push(Instruction::Alloca {
        result: "args".into(),
        ty: IrType::array(room as u64, ptr.clone()),
        align: 8,
    });
    entry.push(Instruction::Alloca {
        result: "count".into(),
        ty: i64.clone(),
        align: 8,
    });
    entry.push(Instruction::Store {
        value: IrValue::Integer {
            ty: i64.clone(),
            value: room as u128,
        },
        pointer: IrValue::register("count", ptr.clone()),
        align: 8,
    });
    entry.push(Instruction::Call {
        result: Some("status".into()),
        return_type: i32.clone(),
        callee: IrValue::global("napi_get_cb_info", ptr.clone()),
        arguments: vec![
            IrValue::register("env", ptr.clone()),
            IrValue::register("info", ptr.clone()),
            IrValue::register("count", ptr.clone()),
            IrValue::register("args", ptr.clone()),
            IrValue::Null(ptr.clone()),
            IrValue::Null(ptr.clone()),
        ],
        is_fast: false,
    });
    entry.push(Instruction::Icmp {
        result: "is_ok".into(),
        predicate: "eq".into(),
        ty: i32.clone(),
        lhs: IrValue::register("status", i32.clone()),
        rhs: IrValue::Integer {
            ty: i32.clone(),
            value: 0,
        },
    });
    entry.push(Instruction::Branch {
        condition: IrValue::register("is_ok", i1.clone()),
        yes: "check_count".into(),
        no: "no".into(),
    });
    let mut check_count = BasicBlock::new("check_count");
    check_count.push(Instruction::Load {
        result: "got".into(),
        ty: i64.clone(),
        pointer: IrValue::register("count", ptr.clone()),
        align: 8,
    });
    check_count.push(Instruction::Icmp {
        result: "is_count".into(),
        predicate: "eq".into(),
        ty: i64.clone(),
        lhs: IrValue::register("got", i64.clone()),
        rhs: IrValue::Integer {
            ty: i64.clone(),
            value: count as u128,
        },
    });
    check_count.push(Instruction::Branch {
        condition: IrValue::register("is_count", i1.clone()),
        yes: "go".into(),
        no: "arity".into(),
    });
    let mut go = BasicBlock::new("go");
    let mut arguments = vec![IrValue::register("env", ptr.clone())];
    for index in 0..count {
        let at = format!("at.{index}");
        let argument = format!("a.{index}");
        go.push(Instruction::GetElementPtr {
            result: at.clone(),
            element_type: ptr.clone(),
            pointer: IrValue::register("args", ptr.clone()),
            indices: vec![IrValue::Integer {
                ty: i64.clone(),
                value: index as u128,
            }],
        });
        go.push(Instruction::Load {
            result: argument.clone(),
            ty: ptr.clone(),
            pointer: IrValue::register(at, ptr.clone()),
            align: 8,
        });
        arguments.push(IrValue::register(argument, ptr.clone()));
    }
    go.push(Instruction::Call {
        result: Some("r".into()),
        return_type: ptr.clone(),
        callee: IrValue::global(symbol, ptr.clone()),
        arguments,
        is_fast: false,
    });
    go.push(Instruction::Return(Some(IrValue::register(
        "r",
        ptr.clone(),
    ))));
    // Each reports its error to JavaScript, and gives nothing back.
    let refuse = |label: &str, report: &str| {
        let mut block = BasicBlock::new(label);
        block.push(Instruction::Call {
            result: None,
            return_type: IrType::Void,
            callee: IrValue::global(report, ptr.clone()),
            arguments: vec![IrValue::register("env", ptr.clone())],
            is_fast: false,
        });
        block.push(Instruction::Return(Some(IrValue::Null(ptr.clone()))));
        block
    };
    let no = refuse("no", "node.failed");
    let arity = refuse("arity", "node.wrong_arity");
    function.blocks = vec![entry, check_count, go, no, arity];
    function.to_ll()
}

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
@node.text.arity = private unnamed_addr constant [26 x i8] c\"wrong number of arguments\\00\"
define internal void @node.wrong_arity(ptr %env) cold noinline {
  %thrown = call i32 @napi_throw_type_error(ptr %env, ptr null, ptr @node.text.arity)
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

/// Queues the work of a call, and gives its answer to a function of JavaScript's once.
///
/// The work runs on the host's pool for `napi_async_work`, and the answer goes through a thread-safe function. Node frees such a
/// function as the environment ends, though a thread still has it. So a hook that is newer than the function, and which the host
/// therefore calls first, waits for a thread that has begun. What is in the function's queue then is dropped.
///
/// It must not wait for work that nobody has begun: Bun never runs that once its thread stops, and only says so on that thread, by
/// `complete`. So the hook claims such work instead, and whoever gets to it later leaves the function alone. The state goes from 0 to 1
/// as a thread begins, and to 2 as it is done, or from 0 to 3 by the hook. Both hosts settle all work before they unload the library.
///
/// Work that never begins still has to end, as it owes its completion. `skip` does that without the call, which could take long.
const TASKS: &str = "\
%node.task = type { ptr, ptr, ptr, i32 }
@node.text.task = private unnamed_addr constant [7 x i8] c\"rattle\\00\"
define internal void @node.task.give(ptr %env, ptr %callback, ptr %context, ptr %answer) {
  %args = alloca [2 x ptr], align 8
  %out = alloca ptr, align 8
  %second = getelementptr ptr, ptr %args, i64 1
  %is_ended = icmp eq ptr %env, null
  %is_unset = icmp eq ptr %callback, null
  %is_gone = or i1 %is_ended, %is_unset
  br i1 %is_gone, label %gone, label %make
gone:
  call void @LOSE(ptr %answer)
  ret void
make:
  %js = call ptr @DELIVER(ptr %env, ptr %answer)
  store ptr %js, ptr %args, align 8
  %is_raised = icmp eq ptr %js, null
  br i1 %is_raised, label %raised, label %give
raised:
  %empty = call i32 @napi_get_null(ptr %env, ptr %args)
  %caught = call i32 @napi_get_and_clear_last_exception(ptr %env, ptr %second)
  br label %give
give:
  %count = phi i64 [ 1, %make ], [ 2, %raised ]
  %called = call i32 @napi_call_function(ptr %env, ptr %callback, ptr %callback, i64 %count, ptr %args, ptr %out)
  ret void
}
define internal void @node.task.execute(ptr %env, ptr %task) {
  %state = getelementptr %node.task, ptr %task, i64 0, i32 3
  %claim = cmpxchg ptr %state, i32 0, i32 1 acq_rel acquire, align 4
  %is_ours = extractvalue { i32, i1 } %claim, 1
  br i1 %is_ours, label %run, label %ended
ended:
  ; The environment has ended, and the function with it.
  %late.at = getelementptr %node.task, ptr %task, i64 0, i32 2
  %late = load ptr, ptr %late.at, align 8
  call void @node.task.skip(ptr %late)
  br label %done
run:
  %function = load ptr, ptr %task, align 8
  %work.at = getelementptr %node.task, ptr %task, i64 0, i32 2
  %work = load ptr, ptr %work.at, align 8
  %answer = call ptr @RUN(ptr %work)
  %sent = call i32 @napi_call_threadsafe_function(ptr %function, ptr %answer, i32 0)
  %is_sent = icmp eq i32 %sent, 0
  br i1 %is_sent, label %release, label %lost
lost:
  call void @LOSE(ptr %answer)
  ; `napi_closing` says that this thread gave the function up by asking.
  %is_closing = icmp eq i32 %sent, 16
  br i1 %is_closing, label %done, label %release
release:
  %released = call i32 @napi_release_threadsafe_function(ptr %function, i32 0)
  br label %done
done:
  store atomic i32 2, ptr %state release, align 4
  call void @mir2llvm_wake(ptr %state, i32 1)
  ret void
}
define internal void @node.task.skip(ptr %work) {
  call void @SKIP(ptr %work)
  ret void
}
define internal void @node.task.wait(ptr %task) {
  %state = getelementptr %node.task, ptr %task, i64 0, i32 3
  %claim = cmpxchg ptr %state, i32 0, i32 3 acq_rel acquire, align 4
  %is_unbegun = extractvalue { i32, i1 } %claim, 1
  br i1 %is_unbegun, label %end, label %look
look:
  %it = load atomic i32, ptr %state acquire, align 4
  %is_running = icmp eq i32 %it, 1
  br i1 %is_running, label %sleep, label %end
sleep:
  call void @mir2llvm_wait(ptr %state, i32 1, i64 0, i1 zeroext false)
  br label %look
end:
  ret void
}
define internal void @node.task.complete(ptr %env, i32 %status, ptr %task) {
  %state = getelementptr %node.task, ptr %task, i64 0, i32 3
  %it = load atomic i32, ptr %state acquire, align 4
  %is_done = icmp eq i32 %it, 2
  br i1 %is_done, label %end, label %skipped
skipped:
  call void @node.task.execute(ptr %env, ptr %task)
  br label %end
end:
  %unhooked = call i32 @napi_remove_env_cleanup_hook(ptr %env, ptr @node.task.wait, ptr %task)
  %own.at = getelementptr %node.task, ptr %task, i64 0, i32 1
  %own = load ptr, ptr %own.at, align 8
  %deleted = call i32 @napi_delete_async_work(ptr %env, ptr %own)
  call void @mir2llvm_deallocate(ptr %task, i64 32, i64 8)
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
        "queue",
        "\
define i32 @mir2llvm_node_queue(ptr %env, ptr %callback, ptr %work) {
  %name = alloca ptr, align 8
  %task = call ptr @mir2llvm_allocate(i64 32, i64 8)
  %is_none = icmp eq ptr %task, null
  br i1 %is_none, label %lost, label %room
room:
  %own = getelementptr %node.task, ptr %task, i64 0, i32 1
  %work.at = getelementptr %node.task, ptr %task, i64 0, i32 2
  store ptr %work, ptr %work.at, align 8
  %state = getelementptr %node.task, ptr %task, i64 0, i32 3
  store i32 0, ptr %state, align 8
  %named = call i32 @napi_create_string_utf8(ptr %env, ptr @node.text.task, i64 6, ptr %name)
  %is_named = icmp eq i32 %named, 0
  br i1 %is_named, label %function, label %free
function:
  %text = load ptr, ptr %name, align 8
  %made = call i32 @napi_create_threadsafe_function(ptr %env, ptr %callback, ptr null, ptr %text, i64 0, i64 1, ptr null, ptr null, ptr null, ptr @node.task.give, ptr %task)
  %is_made = icmp eq i32 %made, 0
  br i1 %is_made, label %async, label %free
async:
  %created = call i32 @napi_create_async_work(ptr %env, ptr null, ptr %text, ptr @node.task.execute, ptr @node.task.complete, ptr %task, ptr %own)
  %is_created = icmp eq i32 %created, 0
  br i1 %is_created, label %hook, label %release
hook:
  %hooked = call i32 @napi_add_env_cleanup_hook(ptr %env, ptr @node.task.wait, ptr %task)
  %is_hooked = icmp eq i32 %hooked, 0
  br i1 %is_hooked, label %queue, label %delete
queue:
  %it = load ptr, ptr %own, align 8
  %queued = call i32 @napi_queue_async_work(ptr %env, ptr %it)
  %is_queued = icmp eq i32 %queued, 0
  br i1 %is_queued, label %yes, label %unhook
yes:
  ret i32 0
unhook:
  %unhooked = call i32 @napi_remove_env_cleanup_hook(ptr %env, ptr @node.task.wait, ptr %task)
  br label %delete
delete:
  %unused = load ptr, ptr %own, align 8
  %deleted = call i32 @napi_delete_async_work(ptr %env, ptr %unused)
  br label %release
release:
  %unsent = load ptr, ptr %task, align 8
  %released = call i32 @napi_release_threadsafe_function(ptr %unsent, i32 0)
  br label %free
free:
  call void @mir2llvm_deallocate(ptr %task, i64 32, i64 8)
  br label %lost
lost:
  call void @node.task.skip(ptr %work)
  call void @node.failed(ptr %env)
  ret i32 1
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
    ("napi_add_env_cleanup_hook", "(ptr, ptr, ptr)"),
    ("napi_call_function", "(ptr, ptr, ptr, i64, ptr, ptr)"),
    ("napi_call_threadsafe_function", "(ptr, ptr, i32)"),
    ("napi_check_object_type_tag", "(ptr, ptr, ptr, ptr)"),
    ("napi_create_array_with_length", "(ptr, i64, ptr)"),
    ("napi_create_arraybuffer", "(ptr, i64, ptr, ptr)"),
    (
        "napi_create_async_work",
        "(ptr, ptr, ptr, ptr, ptr, ptr, ptr)",
    ),
    ("napi_create_bigint_words", "(ptr, i32, i64, ptr, ptr)"),
    ("napi_create_double", "(ptr, double, ptr)"),
    ("napi_create_external", "(ptr, ptr, ptr, ptr, ptr)"),
    ("napi_create_function", "(ptr, ptr, i64, ptr, ptr, ptr)"),
    ("napi_create_range_error", "(ptr, ptr, ptr, ptr)"),
    ("napi_create_string_utf8", "(ptr, ptr, i64, ptr)"),
    (
        "napi_create_threadsafe_function",
        "(ptr, ptr, ptr, ptr, i64, i64, ptr, ptr, ptr, ptr, ptr)",
    ),
    ("napi_create_type_error", "(ptr, ptr, ptr, ptr)"),
    ("napi_create_typedarray", "(ptr, i32, i64, ptr, i64, ptr)"),
    ("napi_delete_async_work", "(ptr, ptr)"),
    ("napi_get_and_clear_last_exception", "(ptr, ptr)"),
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
    ("napi_queue_async_work", "(ptr, ptr)"),
    ("napi_release_threadsafe_function", "(ptr, i32)"),
    ("napi_remove_env_cleanup_hook", "(ptr, ptr, ptr)"),
    ("napi_set_element", "(ptr, ptr, i32, ptr)"),
    ("napi_set_named_property", "(ptr, ptr, ptr, ptr)"),
    ("napi_throw", "(ptr, ptr)"),
    ("napi_throw_error", "(ptr, ptr, ptr)"),
    ("napi_throw_type_error", "(ptr, ptr, ptr)"),
    ("napi_type_tag_object", "(ptr, ptr, ptr)"),
    ("napi_typeof", "(ptr, ptr, ptr)"),
];

/// Adds the text to the module, which declared what that defines.
fn join(
    module: &mut String,
    mut own: String,
    target: NativeTarget,
    host: Host,
) -> BTreeSet<String> {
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
