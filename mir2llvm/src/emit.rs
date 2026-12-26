//! Writes a program's functions, tables and statics.
//!
//! It starts with the exports and goes on to what they use, with every generic argument filled in. The whole program is known,
//! so a call through a `dyn` picks one of the functions that its tables can lead to.

use crate::abi;
use crate::body;
use crate::code::{Code, Scalar, literal};
use crate::debug::{Debug, quoted};
use crate::form::Form;
use crate::value::{self, Value};
use crate::{Module, Options, Request, Scalarized, symbol};
use rattle_ir::interface;
use rattle_ir::syntax::{Constant, Inline};
use rattle_ir::types::{Environment, Id, Result, Type, Types, lookup, pick};
use rattle_lower::export::{self, ExportSchema};
use rattle_lower::lines::{Lines, Written};
use rattle_lower::mono::{
    self, ConstantTarget, DispatchArm, DispatchId, FuncKind, HeapOp, Item, LoweredUnit,
    MonoDispatch, MonoFuncId, MonoSignature, Purpose, RuntimeHook, StaticId, ThreadLocalId,
    TypeTable,
};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write;
use std::rc::Rc;

/// What a thread of Rattle's drops as it ends. A thread of C's wouldn't.
const DROPPED_AT_EXIT: &str = "os::thread_local::REGISTERED";
/// The most bytes that a static may have, as each is written out.
const MOST_STATIC: u64 = 1 << 26;

pub struct Emitter<'t> {
    pub unit: &'t LoweredUnit<'t>,
    pub types: &'t TypeTable,
    pub options: &'t Options,
    /// The declarations of the functions of C's that the program calls.
    pub imported: Vec<String>,
    pub forms: HashMap<Id, Rc<Form>>,
    /// `None` if nobody asked for it.
    pub debug: Option<Debug<'t>>,
    /// Where the functions are written, if that is known.
    lines: Option<&'t Lines>,
    /// What [`has_cell`](Emitter::has_cell) found.
    pub cells: HashMap<Id, bool>,
    /// What [`Module`] says of the functions so far.
    needs_wide: bool,
    pub scalarized: BTreeSet<Scalarized>,
    /// The first number that a function with each path has.
    firsts: HashMap<&'t str, MonoFuncId>,
}

/// Lowers the program from the exports on, without the types that only C knows.
fn lowered<'t>(mut types: Types<'t>, request: &Request<'t>) -> Result<LoweredUnit<'t>> {
    if let Some(it) = request.binding {
        it.check_types(types.program, request.interface)?;
        it.opaque.iter().for_each(|it| types.hide(it));
    }
    let modules = request.interface.iter().map(|interface| export::Module {
        name: None,
        of: &interface.name,
        interface,
    });
    let mut exports = ExportSchema::new(modules.collect(), request.binding, request.stand_ins);
    let named = request.binding.iter().flat_map(|it| it.exports.keys());
    for path in request.exports.iter().chain(named) {
        check_callbacks(&exports, path)
            .and_then(|()| exports.add(&mut types, path, &[]))
            .map_err(|error| format!("can't export {path}: {error}"))?;
    }
    let own = mono::Request {
        hooks: &[RuntimeHook::HasKept],
        ..mono::Request::default()
    };
    Ok(mono::lower(types, exports, &own))
}

/// C has no closure, whose table would be none of ours.
fn check_callbacks(exports: &ExportSchema, path: &str) -> Result<()> {
    let is_dyn = |it: &interface::Type| matches!(it, interface::Type::Dyn(_));
    let parameters = exports.signature(path).into_iter();
    for parameter in parameters.flat_map(|it| &it.parameters) {
        if parameter.ty.any(&is_dyn) {
            return Err(format!(
                "no translation for the callback `{}` from C",
                parameter.ty
            ));
        }
    }
    Ok(())
}

pub fn emit(types: Types, request: &Request, options: &Options) -> Result<Module> {
    let unit = &lowered(types, request)?;
    let mut firsts = HashMap::new();
    for (id, it) in unit.program.functions() {
        firsts.entry(it.path).or_insert(id);
    }
    let mut emitter = Emitter {
        unit,
        types: &unit.program.types,
        options,
        imported: Vec::new(),
        forms: HashMap::new(),
        debug: options.has_debug.then(|| Debug::new(options)),
        lines: request.lines,
        cells: HashMap::new(),
        needs_wide: false,
        scalarized: BTreeSet::new(),
        firsts,
    };
    let mut exports = String::new();
    for path in request.exports {
        exports += &emitter
            .export(path)
            .map_err(|error| format!("can't export {path}: {error}"))?;
    }
    for (path, symbol) in request.binding.iter().flat_map(|it| &it.exports) {
        exports += &emitter
            .c_export(path, symbol)
            .map_err(|error| format!("can't export {path}: {error}"))?;
    }
    let mut written = String::new();
    for &it in &unit.program.items {
        written += &emitter.write(it)?;
    }
    unit.program.compares.clone()?;
    if unit.program.thread_local_id(DROPPED_AT_EXIT).is_ok() {
        let why =
            "no translation for a thread local with a drop, which a thread of C's wouldn't run";
        return Err(why.to_string());
    }

    let target = options.target;
    let mut text = format!(
        "; Written by mir2llvm. Don't edit it.\ntarget datalayout = \"{}\"\ntarget triple = \"{}\"\n\n",
        target.data_layout(),
        target.triple()
    );
    for (id, table) in unit.program.tables() {
        let (number, layout) = (id.index(), emitter.layout(table.ty)?);
        let _ = writeln!(
            text,
            "@table.{number} = internal constant {{ i32, i64, i64 }} {{ i32 {number}, i64 {}, i64 {} }}",
            layout.size, layout.align
        );
    }
    text += &written;
    text += &exports;
    text += DECLARATIONS;
    text.extend(emitter.imported.iter().map(String::as_str));
    text += &emitter.attributes();
    Ok(Module {
        text,
        needs_wide: emitter.needs_wide,
        scalarized: emitter.scalarized.into_iter().collect(),
    })
}

/// What `runtime.c` has. Its own attributes are facts about that file. Those of the allocator say that a block is new,
/// and how large and how aligned it is. They leave out `allockind` and `alloc-family`, which `malloc` has: with those, LLVM takes an
/// allocation that nothing needs as one that worked and drops it, so a size that no system has would be `Ok`, and not the error that
/// `fallible_allocations` lets a program count on.
const DECLARATIONS: &str = "
declare noalias ptr @mir2llvm_allocate(i64, i64 allocalign) nounwind allocsize(0)
declare noalias ptr @mir2llvm_allocate_zeroed(i64, i64 allocalign) nounwind allocsize(0)
declare ptr @mir2llvm_reallocate(ptr, i64, i64, i64) nounwind
declare void @mir2llvm_deallocate(ptr, i64, i64) nounwind
declare void @mir2llvm_abort() noreturn nounwind cold
declare void @mir2llvm_holds(i1 zeroext) nounwind
declare void @mir2llvm_wait(ptr, i32, i64, i1 zeroext) nounwind
declare void @mir2llvm_wake(ptr, i32) nounwind
declare i64 @mir2llvm_write(i32, ptr, i64) nounwind
declare i32 @mir2llvm_compare_bytes(ptr, ptr, i64) nofree nounwind willreturn memory(argmem: read)
declare i32 @memcmp(ptr, ptr, i64) nounwind
";

/// The end of a path as a name for LLVM.
fn short(path: &str) -> String {
    let end = path.rsplit("::").next().unwrap_or(path);
    end.chars()
        .map(|it| if it.is_ascii_alphanumeric() { it } else { '_' })
        .collect()
}

/// A function's parameters and result, as LLVM's types.
pub struct Signature {
    /// The first is the address for the result, if that is large.
    pub parameters: Vec<String>,
    pub result: String,
    pub is_result_in_memory: bool,
}

impl<'t> Emitter<'t> {
    /// No instruction of MIR unwinds, and neither does the runtime, so nothing here does.
    fn attributes(&self) -> String {
        let mut text = "\nattributes #0 = { nounwind".to_string();
        if !self.options.cpu.is_empty() {
            let _ = write!(text, " \"target-cpu\"=\"{}\"", self.options.cpu);
        }
        if !self.options.features.is_empty() {
            let _ = write!(text, " \"target-features\"=\"{}\"", self.options.features);
        }
        if self.options.is_sanitized {
            text += " sanitize_address";
        }
        if self.debug.is_some() {
            text += self.options.target.traceable();
        }
        text += " }\n!0 = !{}\n!1 = !{i8 0, i8 2}\n";
        text.extend(self.debug.iter().map(Debug::text));
        text
    }

    fn write(&mut self, item: Item) -> Result<String> {
        let program = &self.unit.program;
        match item {
            Item::Function(id) => {
                let own = &program[id];
                self.function_text(id).map_err(|error| {
                    format!(
                        "in {}{}: {error}",
                        own.path,
                        self.types.names(&own.arguments)
                    )
                })
            }
            Item::Dispatch(id) => self.dispatch_text(id),
            Item::Static(id) => self
                .static_text(id)
                .map_err(|error| format!("in the static {}: {error}", program[id].path)),
            Item::ThreadLocal(id) => self
                .thread_local_text(id)
                .map_err(|error| format!("in the thread local {}: {error}", program[id].path)),
        }
    }

    // ---- Functions

    /// What a function is called where something uses it.
    pub fn function(&self, id: MonoFuncId) -> String {
        format!("@{}", self.internal(id))
    }

    /// What LLVM calls a function. A library keeps these names, and some symbolizers show them before all others, so with debug
    /// information it is the path.
    fn internal(&self, id: MonoFuncId) -> String {
        let (number, path) = (id.index(), self.unit.program[id].path);
        if self.debug.is_none() {
            return format!("f{number}.{}", short(path));
        }
        match self.firsts.get(path) == Some(&id) {
            true => quoted(path),
            false => quoted(&format!("{path}.{number}")),
        }
    }

    pub fn signature(&mut self, parameters: &[Id], result: Id) -> Result<Signature> {
        let result = self.form(result)?.registers();
        let mut types = Vec::new();
        if result.is_none() {
            types.push("ptr".into());
        }
        for &it in parameters {
            types.extend(self.form(it)?.registers().unwrap_or(vec!["ptr".into()]));
        }
        Ok(Signature {
            parameters: types,
            is_result_in_memory: result.is_none(),
            result: match result.as_deref() {
                None | Some([]) => "void".into(),
                Some([only]) => only.clone(),
                Some(several) => format!("{{ {} }}", several.join(", ")),
            },
        })
    }

    fn function_text(&mut self, id: MonoFuncId) -> Result<String> {
        let own = &self.unit.program[id];
        let path = own.path;
        let MonoSignature { parameters, result } = own.signature.as_ref().map_err(Clone::clone)?;
        let result = *result;
        let signature = self.signature(parameters, result)?;
        let names: Vec<String> = signature
            .parameters
            .iter()
            .enumerate()
            .map(|(index, it)| format!("{it} %a{index}"))
            .collect();
        // LLVM may ignore a hint, as Rattle may.
        let hint = own.source.hint;
        let inline = match hint.inline {
            // The hint is the model's.
            _ if matches!(own.kind, FuncKind::ForeignImport { .. }) => " alwaysinline",
            None => "",
            Some(Inline::Always) => " alwaysinline",
            Some(Inline::Hint) => " inlinehint",
            Some(Inline::Never) => " noinline",
        };
        let cold = if hint.is_cold { " cold" } else { "" };
        let symbol = self.internal(id);
        let start = format!(
            "\n; {path}\ndefine internal fastcc {} @{symbol}({}) #0{inline}{cold}",
            signature.result,
            names.join(", ")
        );
        // Of the others, the lines are those of a body that isn't used.
        let written = match &own.kind {
            FuncKind::Body => self.lines.and_then(|it| it.0.get(path)),
            _ => None,
        };
        let mut code = self.code(&symbol, path, written);
        let code = match &own.kind {
            FuncKind::Heap(operation) => {
                self.allocator_text(code, *operation, &own.scope, parameters, result)?
            }
            FuncKind::Hook(RuntimeHook::HasKept) => {
                code.line(format_args!("ret i1 false"));
                code
            }
            FuncKind::Hook(it) => return Err(format!("the runtime has no {}", it.path())),
            FuncKind::ForeignImport { path, symbol } => {
                self.import_text(code, path, symbol, parameters, result)?
            }
            FuncKind::Declared => {
                return Err("no translation for a function that its crate only declares, and that no name in C is given to. The program's own definition of it may be a model".into());
            }
            FuncKind::Refused(why) => return Err(why.clone()),
            FuncKind::StandIn(it) => {
                return Err(format!(
                    "no translation for `{it}`, which a module of Rust stands in for"
                ));
            }
            FuncKind::Body => body::text(self, code, own, written, parameters, result)?,
        };
        Ok(self.defined(&start, code))
    }

    /// Starts the code of a function with this name in LLVM's text, and this one for debuggers. One that nobody wrote is `written`
    /// nowhere.
    pub fn code(&mut self, symbol: &str, name: &str, written: Option<&'t Written>) -> Code<'t> {
        let debug = self.debug.as_mut();
        let scope = debug.map(|it| it.function(symbol, name, written));
        Code::new(self.options, scope)
    }

    /// The text of a function that is complete, whose `head` is all before its body.
    pub fn defined(&mut self, head: &str, code: Code) -> String {
        self.needs_wide |= code.needs_wide;
        format!("{head} {}", code.body())
    }

    fn allocator_text(
        &mut self,
        mut code: Code<'t>,
        operation: HeapOp,
        known: &'t mono::Scope,
        parameters: &[Id],
        result: Id,
    ) -> Result<Code<'t>> {
        let mut words = Vec::new();
        for &parameter in parameters {
            words.push(self.types.name(parameter));
        }
        // The first is `&self`, which says nothing.
        let has = |expected: &[&str]| {
            words
                .split_first()
                .is_some_and(|(first, rest)| first == "non_null" && rest == expected)
        };
        let (size, align, call) = match operation {
            HeapOp::Allocate if has(&["usize", "usize"]) => (
                "%a1",
                "%a2",
                "call ptr @mir2llvm_allocate(i64 %a1, i64 %a2)",
            ),
            HeapOp::AllocateZeroed if has(&["usize", "usize"]) => (
                "%a1",
                "%a2",
                "call ptr @mir2llvm_allocate_zeroed(i64 %a1, i64 %a2)",
            ),
            // The runtime itself handles both sizes of this one, also if they are 0.
            HeapOp::Reallocate if has(&["raw_pointer", "usize", "usize", "usize"]) => (
                "1",
                "%a4",
                "call ptr @mir2llvm_reallocate(ptr %a1, i64 %a2, i64 %a3, i64 %a4)",
            ),
            HeapOp::Deallocate if has(&["raw_pointer", "usize", "usize"]) => {
                let is_empty = code.value(format_args!("icmp eq i64 %a2, 0"));
                code.line(format_args!("br i1 {is_empty}, label %end, label %some"));
                code.starts("some".into());
                code.line(format_args!(
                    "call void @mir2llvm_deallocate(ptr %a1, i64 %a2, i64 %a3)"
                ));
                code.goes_to("end");
                code.starts("end".into());
                code.line(format_args!("ret void"));
                return Ok(code);
            }
            _ => {
                let operation = operation.name();
                return Err(format!("no translation for the allocator's `{operation}`"));
            }
        };
        // It gives `Result<raw_pointer, AllocError>`.
        let Type::Named(_, arguments) = self.types.get(result).clone() else {
            return Err("the allocator's result isn't a `Result`".into());
        };
        let pointer = self.types.known.pointer;
        let error = match arguments[..] {
            [first, error] if first == pointer => error,
            _ => return Err("the allocator's result has other types".into()),
        };
        if self.layout(error)?.size != 0 {
            return Err("the allocator's error has a size".into());
        }
        body::allocated(self, code, known, [size, align, call], result)
    }

    // ---- Exports

    /// A function of C's that passes its arguments on.
    fn export(&mut self, path: &str) -> Result<String> {
        let id = self.unit.program.function(path, &[])?;
        let own = self.unit.program[id].signature.clone()?;
        let MonoSignature { parameters, result } = own;
        let name = self.function(id);
        let symbol = symbol(path);
        let mut code = self.code(&symbol, &symbol, None);
        let mut own = Vec::new();
        let mut arguments = Vec::new();
        for (index, &ty) in parameters.iter().enumerate() {
            let form = self.form(ty)?;
            if let Some((scalar, extension)) = self.by_value(ty) {
                own.push(format!("{} {extension}%a{index}", scalar.text()));
                arguments.push(format!("{} %a{index}", scalar.text()));
                continue;
            }
            own.push(format!("ptr %a{index}"));
            let mut from = format!("%a{index}");
            if form.registers().is_none() {
                // The callee has it for itself, and the caller's may change.
                let layout = &form.layout;
                let own = code.alloca(&format!("[{} x i8]", layout.size), layout.align);
                value::copy(&mut code, layout, &own, &from, false);
                from = own;
            }
            arguments.extend(value::passed(&mut code, &form, &from));
        }
        let form = self.form(result)?;
        let signature = self.signature(&parameters, result)?;
        let (declared, end) = match self.by_value(result) {
            Some((scalar, extension)) => (format!("{extension}{}", scalar.text()), true),
            None => ("void".into(), false),
        };
        if !end && *self.types.get(result) != Type::Unit {
            own.insert(0, "ptr %result".into());
            if signature.is_result_in_memory {
                arguments.insert(0, "ptr %result".into());
            }
        }
        let call = format!(
            "call fastcc {} {name}({})",
            signature.result,
            arguments.join(", ")
        );
        if signature.result == "void" {
            code.line(format_args!("{call}"));
            code.line(format_args!("ret void"));
        } else {
            let value = code.value(format_args!("{call}"));
            if end {
                code.line(format_args!("ret {} {value}", signature.result));
            } else {
                let count = form.registers().map_or(0, |it| it.len());
                let registers = value::split(&mut code, &signature.result, count, value);
                value::put(&mut code, &form, &registers, "%result");
                code.line(format_args!("ret void"));
            }
        }
        let head = format!("\ndefine {declared} @{symbol}({}) #0", own.join(", "));
        Ok(self.defined(&head, code))
    }

    /// A type that C passes by value, and how a caller has to extend it, with a space after that.
    fn by_value(&self, ty: Id) -> Option<(Scalar, String)> {
        let is_plain = matches!(
            self.types.get(ty),
            Type::Bool
                | Type::Usize
                | Type::Isize
                | Type::Int(_)
                | Type::Float(_)
                | Type::MaybeNan(_)
                | Type::RawPointer
                | Type::NonNull
        );
        let scalar = Scalar::of(self.types, ty).filter(|it| is_plain && it.bits() <= 64)?;
        let extension = match abi::extension(self.options.target, scalar.kind) {
            "" => String::new(),
            it => format!("{it} "),
        };
        Some((scalar, extension))
    }

    // ---- Tables

    /// The address of a witness's table.
    pub fn table_pointer(&self, witness: Id) -> Result<String> {
        let id = self.unit.program.table(witness)?;
        Ok(format!("@table.{}", id.index()))
    }

    pub fn dispatch(&self, id: DispatchId) -> String {
        format!("@dyn{}", id.index())
    }

    fn dispatch_text(&mut self, id: DispatchId) -> Result<String> {
        let MonoDispatch { dispatch, arms } = &self.unit.program[id];
        let number = id.index();
        let (parameters, result) = match &dispatch.purpose {
            Purpose::Call(it) => (&it.parameters[..], it.result),
            Purpose::Pointer(_) => (&[][..], self.types.known.pointer),
            Purpose::Constant(_, ty) => (&[][..], *ty),
        };
        let signature = self.signature(parameters, result)?;
        let arms = arms.as_ref().map_err(Clone::clone)?;
        let name = format!("dyn {}", dispatch.trait_name);
        let mut code = self.code(&format!("dyn{number}"), &name, None);
        let id = code.value(format_args!("load i32, ptr %table, align 8"));
        let mut cases = String::new();
        for (table, _) in arms {
            let table = table.index();
            let _ = write!(cases, " i32 {table}, label %table{table}");
        }
        code.line(format_args!("switch i32 {id}, label %other [{cases} ]"));
        for (table, target) in arms {
            code.starts(format!("table{}", table.index()));
            match (target, &dispatch.purpose) {
                (DispatchArm::Constant(target), _) => {
                    let value = self.constant(&mut code, *target)?;
                    let form = self.form(result)?;
                    value::give(&mut code, &form, &value);
                }
                (DispatchArm::Function(it), Purpose::Pointer(_)) => {
                    code.line(format_args!("ret ptr {}", self.function(*it)));
                }
                (DispatchArm::Function(it), _) => {
                    let arguments: Vec<String> = signature
                        .parameters
                        .iter()
                        .enumerate()
                        .map(|(index, it)| format!("{it} %a{index}"))
                        .collect();
                    let call = format!(
                        "tail call fastcc {} {}({})",
                        signature.result,
                        self.function(*it),
                        arguments.join(", ")
                    );
                    if signature.result == "void" {
                        code.line(format_args!("{call}"));
                        code.line(format_args!("ret void"));
                    } else {
                        let value = code.value(format_args!("{call}"));
                        code.line(format_args!("ret {} {value}", signature.result));
                    }
                }
            }
        }
        code.starts("other".into());
        code.line(format_args!("call void @mir2llvm_abort()"));
        code.line(format_args!("unreachable"));
        let mut names = vec!["ptr %table".to_string()];
        for (index, it) in signature.parameters.iter().enumerate() {
            names.push(format!("{it} %a{index}"));
        }
        let head = format!(
            "\n; a `dyn` of {}\ndefine internal fastcc {} @dyn{number}({}) #0",
            dispatch.trait_name,
            signature.result,
            names.join(", ")
        );
        Ok(self.defined(&head, code))
    }

    /// The value of a witness's constant, which isn't one of a table.
    pub fn constant(&mut self, code: &mut Code, target: ConstantTarget) -> Result<Value> {
        let id = match target {
            ConstantTarget::Number(number) => return Ok(Value::one(number.to_string())),
            ConstantTarget::Static(id) => id,
            ConstantTarget::Dispatch(_) => return Err("a table's constant is in another".into()),
        };
        let pointer = self.static_name(id);
        let form = self.form(self.unit.program[id].ty.clone()?)?;
        Ok(match &form.leaves {
            Some(leaves) => {
                let one = |it: &_| value::load_leaf(code, *it, &pointer, false);
                Value::Leaves(leaves.iter().map(one).collect())
            }
            None => Value::Memory {
                pointer,
                is_fixed: false,
            },
        })
    }

    // ---- Statics

    pub fn static_name(&self, id: StaticId) -> String {
        format!("@s{}.{}", id.index(), short(self.unit.program[id].path))
    }

    pub fn thread_local_name(&self, id: ThreadLocalId) -> String {
        format!("@l{}.{}", id.index(), short(self.unit.program[id].path))
    }

    /// Any thread may write to a static if Rattle proved that it can, so each is a variable. LLVM finds those that nothing
    /// writes to.
    fn static_text(&mut self, id: StaticId) -> Result<String> {
        let own = &self.unit.program[id];
        let layout = self.layout(own.ty.clone()?)?;
        if layout.size > MOST_STATIC {
            return Err(format!("no translation for {} bytes", layout.size));
        }
        let mut image = Image {
            bytes: vec![0; layout.size as usize],
            pointers: BTreeMap::new(),
        };
        let initial = &self.unit.program.source.statics[own.path].initial;
        self.initial(initial, &own.environment, 0, &mut image)?;
        Ok(format!(
            "{} = internal global {}, align {}\n",
            self.static_name(id),
            image.text(),
            layout.align
        ))
    }

    fn thread_local_text(&mut self, id: ThreadLocalId) -> Result<String> {
        let layout = self.layout(self.unit.program[id].ty.clone()?)?;
        Ok(format!(
            "{} = internal thread_local global [{} x i8] zeroinitializer, align {}\n",
            self.thread_local_name(id),
            layout.size,
            layout.align
        ))
    }

    /// Writes a constant into a static's bytes at this offset, and gives its type.
    fn initial(
        &mut self,
        constant: &Constant,
        environment: &Environment,
        at: u64,
        image: &mut Image,
    ) -> Result<Id> {
        let pointer = self.types.known.pointer;
        Ok(match constant {
            Constant::Scalar(bits, ty) => {
                let ty = self.types.resolve(*ty, environment)?;
                let layout = self.layout(ty)?;
                match Scalar::of(self.types, ty) {
                    Some(scalar) if scalar.lanes.is_none() => {
                        literal(scalar.stored(), *bits)?;
                        image.put(at, &bits.to_le_bytes()[..layout.size as usize])?;
                    }
                    _ if *bits == 0
                        && matches!(self.types.get(ty), Type::Unit | Type::MaybeUninit(_)) => {}
                    _ => return Err(format!("{bits} isn't a {}", self.types.name(ty))),
                }
                ty
            }
            Constant::Aggregate(ty, variant, fields) => {
                let ty = self.types.resolve(*ty, environment)?;
                let parts = self.parts(ty, *variant)?;
                if parts.len() as usize != fields.len() {
                    return Err(format!(
                        "{} has another number of fields",
                        self.types.name(ty)
                    ));
                }
                for (index, field) in fields.iter().enumerate() {
                    let (own, offset) = parts.get(index).ok_or("a constant has no such field")?;
                    let found = self.initial(field, environment, at + offset, image)?;
                    if !self.types.are_same(&[found], &[own]) {
                        return Err("a constant's field has another type".into());
                    }
                }
                if let Some((offset, size, tag)) = self.tag(ty, *variant)? {
                    image.put(at + offset, &tag.to_le_bytes()[..size as usize])?;
                }
                ty
            }
            Constant::Bytes(ty, 0, bytes) => {
                let ty = self.types.resolve(*ty, environment)?;
                let byte = self.types.known.u8;
                if *self.types.get(ty) != Type::Array(byte, bytes.len() as u64) {
                    return Err("some bytes aren't an array's".into());
                }
                image.put(at, bytes)?;
                ty
            }
            Constant::Bytes(..) => return Err("an array has the one variant 0".into()),
            Constant::Repeat(ty, count, element) => {
                let ty = self.types.resolve(*ty, environment)?;
                let &Type::Array(own, len) = self.types.get(ty) else {
                    return Err("a repeated constant isn't an array".into());
                };
                if len != *count {
                    return Err("a repeated constant isn't an array".into());
                }
                let size = self.layout(own)?.size;
                for index in 0..if size == 0 { 0 } else { len } {
                    self.initial(element, environment, at + index * size, image)?;
                }
                ty
            }
            Constant::Function(path, arguments) => {
                let arguments = pick(environment, arguments)?;
                let id = self.unit.program.function(path, &arguments)?;
                image.put_pointer(at, self.function(id))?;
                pointer
            }
            Constant::Table(term) => {
                let witness = lookup(environment, *term)?;
                image.put_pointer(at, self.table_pointer(witness)?)?;
                pointer
            }
            Constant::Static(path, offset) => {
                let name = self.static_name(self.unit.program.static_id(path)?);
                let text = match offset {
                    0 => name,
                    _ => format!("getelementptr (i8, ptr {name}, i64 {offset})"),
                };
                image.put_pointer(at, text)?;
                pointer
            }
        })
    }

    /// The offset, the size and the number of a variant's tag, if it has one.
    pub fn tag(&mut self, ty: Id, variant: usize) -> Result<Option<(u64, u64, u128)>> {
        let layout = self.layout(ty)?;
        let (offset, size) = layout.tag;
        match layout.tags.get(variant) {
            Some(Some(tag)) => Ok(Some((offset, size, *tag))),
            None | Some(None) if layout.untagged == Some(variant) || layout.tags.is_empty() => {
                Ok(None)
            }
            _ => Err(format!(
                "{} has no values of variant {variant}",
                self.types.name(ty)
            )),
        }
    }

    /// The types of a variant's fields, and where they are. An array or a vector has the one variant 0.
    pub fn parts(&mut self, ty: Id, variant: usize) -> Result<Parts> {
        match self.types.get(ty).clone() {
            Type::Array(element, len) | Type::Simd(element, len) if variant == 0 => {
                let size = self.layout(element)?.size;
                Ok(Parts::Same(element, size, len))
            }
            Type::Named(path, _) => {
                let fields = self.types.variants(ty)?.get(variant).cloned();
                let fields = fields.ok_or_else(|| format!("{path} has no variant {variant}"))?;
                let offsets = self.layout(ty)?.offsets[variant].clone();
                Ok(Parts::Each(fields, offsets))
            }
            _ => Err(format!("{} has no variant {variant}", self.types.name(ty))),
        }
    }
}

/// The types and the offsets of the fields of a value.
pub enum Parts {
    Each(Vec<Id>, Vec<u64>),
    /// A type, its size, and how many.
    Same(Id, u64, u64),
}

impl Parts {
    pub fn get(&self, index: usize) -> Option<(Id, u64)> {
        match self {
            Parts::Each(types, offsets) => Some((*types.get(index)?, *offsets.get(index)?)),
            Parts::Same(ty, size, count) => {
                ((index as u64) < *count).then_some((*ty, size * index as u64))
            }
        }
    }

    pub fn len(&self) -> u64 {
        match self {
            Parts::Each(types, _) => types.len() as u64,
            Parts::Same(_, _, count) => *count,
        }
    }
}

/// The bytes of a static, and the addresses in it.
struct Image {
    bytes: Vec<u8>,
    /// By where each starts. All of them fit, and no two overlap.
    pointers: BTreeMap<u64, String>,
}

/// The bytes of a pointer.
const POINTER: u64 = 8;

impl Image {
    fn put(&mut self, at: u64, bytes: &[u8]) -> Result<()> {
        let start = at as usize;
        let end = start.checked_add(bytes.len());
        let place = end.and_then(|end| self.bytes.get_mut(start..end));
        place
            .ok_or("a constant doesn't fit in its static")?
            .copy_from_slice(bytes);
        Ok(())
    }

    fn put_pointer(&mut self, at: u64, pointer: String) -> Result<()> {
        let end = at.checked_add(POINTER);
        let end = end.filter(|&end| end <= self.bytes.len() as u64);
        let end = end.ok_or_else(|| {
            let size = self.bytes.len();
            format!("a pointer at byte {at} doesn't fit in its static of {size} bytes")
        })?;
        let mut before = self.pointers.range(..end);
        if let Some((other, _)) = before.next_back()
            && other + POINTER > at
        {
            return Err(format!(
                "a pointer at byte {at} of a static overlaps the one at byte {other}"
            ));
        }
        self.pointers.insert(at, pointer);
        Ok(())
    }

    /// Its type, and its value.
    fn text(&self) -> String {
        let (mut types, mut values) = (Vec::new(), Vec::new());
        let mut add = |bytes: &[u8]| {
            if bytes.is_empty() {
                return;
            }
            types.push(format!("[{} x i8]", bytes.len()));
            values.push(if bytes.iter().all(|&it| it == 0) {
                "zeroinitializer".to_string()
            } else {
                let mut text = "c\"".to_string();
                for it in bytes {
                    match it {
                        b' ' | b'!' | b'#'..=b'[' | b']'..=b'~' => text.push(*it as char),
                        _ => {
                            let _ = write!(text, "\\{it:02X}");
                        }
                    }
                }
                text + "\""
            });
        };
        let mut done = 0;
        let mut ends = Vec::new();
        for (&at, name) in &self.pointers {
            ends.push((at as usize, name));
        }
        // The closure can't be used while something else is added, so a pointer has a mark.
        let mut order = Vec::new();
        for (at, name) in ends {
            add(&self.bytes[done.min(at)..at]);
            order.push((at > done, Some(name)));
            done = at + POINTER as usize;
        }
        add(&self.bytes[done.min(self.bytes.len())..]);
        let mut bytes = types.into_iter().zip(values);
        let mut parts = Vec::new();
        for (has_bytes, name) in order {
            if has_bytes && let Some((ty, value)) = bytes.next() {
                parts.push((ty, value));
            }
            if let Some(name) = name {
                parts.push(("ptr".into(), name.clone()));
            }
        }
        parts.extend(bytes);
        let types: Vec<&str> = parts.iter().map(|it| it.0.as_str()).collect();
        let both: Vec<String> = parts
            .iter()
            .map(|it| format!("{} {}", it.0, it.1))
            .collect();
        format!("<{{ {} }}> <{{ {} }}>", types.join(", "), both.join(", "))
    }
}

#[cfg(test)]
mod test;
