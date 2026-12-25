//! Writes a program's functions, tables and statics.
//!
//! It starts with the exports and goes on to what they use, with every generic argument filled in. The whole program is known,
//! so a call through a `dyn` picks one of the functions that its tables can lead to.

use crate::body;
use crate::code::{Code, Scalar, literal};
use crate::debug::{Debug, Scope, quoted};
use crate::form::Form;
use crate::value::{self, Value};
use crate::{Binding, Options, Request, planted, symbol};
use rattle_ir::arms::Instance;
use rattle_ir::surface::Surface;
use rattle_ir::syntax::{Constant, Function, Inline, Term};
use rattle_ir::types::{Environment, HEAP, Held, Id, Result, Type, Types, lookup, pick};
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::fmt::Write;
use std::rc::Rc;

/// Whether Rattle's own heap keeps a freed block of this size. It is only a hint, whose contract allows any answer, and the
/// runtime's heap has none.
const HAS_KEPT: &str = "heap::alloc::kept::has";
/// What a thread of Rattle's drops as it ends. A thread of C's wouldn't.
const DROPPED_AT_EXIT: &str = "os::thread_local::REGISTERED";
/// The most bytes that a static may have, as each is written out.
const MOST_STATIC: u64 = 1 << 26;

/// What a pointer to a table is for. The code tells the tables apart at run time.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Purpose {
    Call(Method),
    Pointer(Method),
    Constant(usize, Id),
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Method {
    pub index: usize,
    /// The method's own generic arguments.
    pub more: Vec<Id>,
    pub parameters: Vec<Id>,
    pub result: Id,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Dispatch {
    pub trait_name: String,
    /// The part of the table's own witness that is of this trait, if it isn't that itself.
    pub part: Option<usize>,
    pub purpose: Purpose,
}

#[derive(Clone)]
enum Item {
    Function(usize, Instance),
    Dispatch(usize, Dispatch),
    Static(usize, String),
    ThreadLocal(usize, String),
}

struct Written {
    item: Item,
    text: String,
    /// How many tables there were when it first listed them, if it does. It has to be written again if there are more.
    tables: Option<usize>,
}

/// Numbers in the order in which something first asks for a name.
struct Names<K>(HashMap<K, usize>);

impl<K: Clone + Eq + std::hash::Hash> Names<K> {
    fn new() -> Self {
        Names(HashMap::new())
    }

    /// The number, and whether it is new.
    fn number(&mut self, key: &K) -> (usize, bool) {
        let next = self.0.len();
        match self.0.get(key) {
            Some(&number) => (number, false),
            None => {
                self.0.insert(key.clone(), next);
                (next, true)
            }
        }
    }
}

pub struct Emitter<'t, 'p> {
    pub types: &'t mut Types<'p>,
    pub options: &'t Options,
    pub request: &'t Request<'t>,
    /// The path and C's name of each function there that the program calls, by the path that MIR has for it.
    symbols: BTreeMap<String, (&'t str, &'t str)>,
    /// Their declarations.
    pub imported: Vec<String>,
    /// Every witness that has a table, by its number.
    tables: Vec<Id>,
    /// How many tables there were when what is being written first listed them. It may add one after that.
    listed: Option<usize>,
    /// Whether something compares two tables.
    compares_tables: bool,
    /// The functions that `arms::fits` found to use each witness as one of its own trait.
    pub fits: HashSet<Instance>,
    pub forms: HashMap<Id, Rc<Form>>,
    functions: Names<Instance>,
    dispatches: Names<Dispatch>,
    statics: Names<String>,
    thread_locals: Names<String>,
    queue: VecDeque<Item>,
    /// `None` if nobody asked for it.
    pub debug: Option<Debug<'t>>,
    /// The first number that a function with each path has.
    firsts: HashMap<String, usize>,
}

pub fn emit(types: &mut Types, request: &Request, options: &Options) -> Result<String> {
    let mut emitter = Emitter {
        types,
        options,
        request,
        symbols: request.binding.map(|it| it.symbols()).unwrap_or_default(),
        imported: Vec::new(),
        tables: Vec::new(),
        listed: None,
        compares_tables: false,
        fits: HashSet::new(),
        forms: HashMap::new(),
        functions: Names::new(),
        dispatches: Names::new(),
        statics: Names::new(),
        thread_locals: Names::new(),
        queue: VecDeque::new(),
        debug: options
            .has_debug
            .then(|| Debug::new(options, request.lines)),
        firsts: HashMap::new(),
    };
    for it in request.binding.iter().flat_map(|it| &it.opaque) {
        if !emitter.types.program.definitions.contains_key(it) {
            return Err(format!(
                "{it} can't be opaque: this program has no such type"
            ));
        }
        emitter.types.hide(it);
    }
    for it in request.binding.iter().flat_map(|it| &it.handles) {
        if !emitter.types.program.definitions.contains_key(it) {
            return Err(format!(
                "{it} can't be a handle: this program has no such type"
            ));
        }
        if request.binding.is_some_and(|all| all.opaque.contains(it)) {
            return Err(format!("{it} is opaque, so it can't be a handle of ours"));
        }
    }
    for it in request.binding.iter().flat_map(|it| &it.pointers) {
        if !emitter.types.program.definitions.contains_key(it) {
            return Err(format!(
                "{it} can't be a pointer: this program has no such type"
            ));
        }
        let has_other = |all: &Binding| all.opaque.contains(it) || all.handles.contains(it);
        if request.binding.is_some_and(has_other) {
            return Err(format!(
                "{it} is a pointer, so it can't be opaque or a handle too"
            ));
        }
    }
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
    let mut written: Vec<Written> = Vec::new();
    loop {
        while let Some(item) = emitter.queue.pop_front() {
            let it = emitter.write(item)?;
            written.push(it);
        }
        let count = emitter.tables.len();
        let mut is_done = true;
        for it in &mut written {
            if it.tables.is_some_and(|it| it < count) {
                *it = emitter.write(it.item.clone())?;
                is_done = false;
            }
        }
        if is_done {
            break;
        }
    }
    if emitter.compares_tables {
        emitter.check_types_differ()?;
    }
    if emitter.thread_locals.0.contains_key(DROPPED_AT_EXIT) {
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
    for (number, &witness) in emitter.tables.clone().iter().enumerate() {
        let ty = emitter.types.part(witness, 0, 0)?;
        let layout = emitter.layout(ty)?;
        let _ = writeln!(
            text,
            "@table.{number} = internal constant {{ i32, i64, i64 }} {{ i32 {number}, i64 {}, i64 {} }}",
            layout.size, layout.align
        );
    }
    for it in &written {
        text += &it.text;
    }
    text += &exports;
    text += DECLARATIONS;
    text.extend(emitter.imported.iter().map(String::as_str));
    text += &emitter.attributes();
    Ok(text)
}

/// What `runtime.c` has. Its own attributes are facts about that file. Those of the allocator are what LLVM knows of `malloc`,
/// and what rustc says of Rust's: a block is new, and may be left out if nothing needs it.
const DECLARATIONS: &str = "
declare noalias ptr @mir2llvm_allocate(i64, i64 allocalign) nounwind allockind(\"alloc,uninitialized,aligned\") allocsize(0) \"alloc-family\"=\"mir2llvm\"
declare noalias ptr @mir2llvm_allocate_zeroed(i64, i64 allocalign) nounwind allockind(\"alloc,zeroed,aligned\") allocsize(0) \"alloc-family\"=\"mir2llvm\"
declare ptr @mir2llvm_reallocate(ptr, i64, i64, i64) nounwind
declare void @mir2llvm_deallocate(ptr allocptr, i64, i64) nounwind allockind(\"free\") \"alloc-family\"=\"mir2llvm\"
declare void @mir2llvm_abort() noreturn nounwind cold
declare void @mir2llvm_holds(i1 zeroext) nounwind
declare void @mir2llvm_wait(ptr, i32, i64, i1 zeroext) nounwind
declare void @mir2llvm_wake(ptr, i32) nounwind
declare i64 @mir2llvm_write(i32, ptr, i64) nounwind
declare i32 @memcmp(ptr, ptr, i64) nounwind
";

/// Whether a crate of ours only declares this function, and the program defines it. In the standard library it is the allocator.
fn is_declared(path: &str) -> bool {
    let name = path.rsplit("::").next().unwrap_or(path);
    name.starts_with("extern-") && !path.starts_with("global::")
}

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

impl<'t, 'p> Emitter<'t, 'p> {
    /// No instruction of MIR unwinds, and neither does the runtime, so nothing here does.
    fn attributes(&self) -> String {
        let mut text = "\nattributes #0 = { nounwind".to_string();
        if !self.options.cpu.is_empty() {
            let _ = write!(text, " \"target-cpu\"=\"{}\"", self.options.cpu);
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

    fn write(&mut self, item: Item) -> Result<Written> {
        self.listed = None;
        let text = match &item {
            Item::Function(number, (path, arguments)) => {
                let own = format!("{path}{}", self.types.names(arguments));
                self.function_text(*number, path, arguments)
                    .map_err(|error| format!("in {own}: {error}"))?
            }
            Item::Dispatch(number, dispatch) => self.dispatch_text(*number, dispatch)?,
            Item::Static(number, path) => self
                .static_text(*number, path)
                .map_err(|error| format!("in the static {path}: {error}"))?,
            Item::ThreadLocal(number, path) => self
                .thread_local_text(*number, path)
                .map_err(|error| format!("in the thread local {path}: {error}"))?,
        };
        Ok(Written {
            item,
            text,
            tables: self.listed,
        })
    }

    // ---- Functions

    /// The name of a function with these arguments, which it adds to the output.
    pub fn function(&mut self, path: &str, arguments: &[Id]) -> Result<String> {
        self.item(path)?;
        if arguments.iter().any(|&it| self.types.nests_too_deeply(it)) {
            return Err(format!(
                "no translation for {path}, which needs a copy for each of endless types"
            ));
        }
        let key = (path.to_string(), arguments.to_vec());
        let (number, is_new) = self.functions.number(&key);
        if is_new {
            self.queue.push_back(Item::Function(number, key));
        }
        Ok(format!("@{}", self.internal(number, path)))
    }

    /// What LLVM calls the function with this number. A library keeps these names, and some symbolizers show them before all others, so
    /// with debug information it is the path.
    fn internal(&mut self, number: usize, path: &str) -> String {
        if self.debug.is_none() {
            return format!("f{number}.{}", short(path));
        }
        let first = *self.firsts.entry(path.into()).or_insert(number);
        match first == number {
            true => quoted(path),
            false => quoted(&format!("{path}.{number}")),
        }
    }

    fn item(&self, path: &str) -> Result<&'p Function> {
        self.types.program.functions.get(path).ok_or_else(|| {
            match path.starts_with('#') {
                // No crate has it, so it has only a number.
                true => "no translation for a call of foreign code".into(),
                false => format!("the function {path} isn't in the input"),
            }
        })
    }

    /// The types of a function's parameters and result.
    pub fn types_of(&mut self, path: &str, arguments: &[Id]) -> Result<(Vec<Id>, Id)> {
        let function = self.item(path)?;
        let environment = self.types.instantiate(&function.generics, arguments, 0)?;
        let parameters = &function.locals[..function.parameters];
        let parameters: Result<Vec<Id>> = parameters
            .iter()
            .map(|&it| self.types.resolve(it, &environment))
            .collect();
        Ok((
            parameters?,
            self.types.resolve(function.result, &environment)?,
        ))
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

    fn function_text(&mut self, number: usize, path: &str, arguments: &[Id]) -> Result<String> {
        let program = self.types.program;
        let function = &program.functions[path];
        let environment = self.types.instantiate(&function.generics, arguments, 0)?;
        let (parameters, result) = self.types_of(path, arguments)?;
        let signature = self.signature(&parameters, result)?;
        let names: Vec<String> = signature
            .parameters
            .iter()
            .enumerate()
            .map(|(index, it)| {
                let attribute = planted!(self.options, NoAlias if self.is_exclusive(path, index)
                    => "noalias ", "");
                format!("{it} {attribute}%a{index}")
            })
            .collect();
        // LLVM may ignore a hint, as Rattle may.
        let hint = function.hint;
        let inline = match hint.inline {
            // The hint is the model's.
            _ if self.symbols.contains_key(path) => " alwaysinline",
            None => "",
            Some(Inline::Always) => " alwaysinline",
            Some(Inline::Hint) => " inlinehint",
            Some(Inline::Never) => " noinline",
        };
        let cold = if hint.is_cold { " cold" } else { "" };
        let symbol = self.internal(number, path);
        let start = format!(
            "\n; {path}\ndefine internal fastcc {} @{symbol}({}) #0{inline}{cold} {{\nentry:\n",
            signature.result,
            names.join(", ")
        );
        // Of the others, the lines are those of a body that isn't used.
        let mut scope = None;
        let body = if let Some(operation) = path.strip_prefix(HEAP) {
            self.allocator_text(operation, &parameters, result)?
        } else if path == HAS_KEPT {
            "  ret i1 false\n".into()
        } else if let Some(&(path, symbol)) = self.symbols.get(path) {
            self.import_text(path, symbol, &parameters, result)?
        } else if is_declared(path) {
            return Err("no translation for a function that its crate only declares, and that no name in C is given to. The program's own definition of it may be a model".into());
        } else {
            let first = path.split("::").next().unwrap_or_default();
            if self.request.stand_ins.iter().any(|it| it == first) {
                return Err(format!(
                    "no translation for `{first}`, which a module of Rust stands in for"
                ));
            }
            if let Some(debug) = &mut self.debug {
                let written = debug.written(path);
                scope = Some(debug.function(&symbol, path, written));
            }
            body::text(self, function, environment, &parameters, scope)?
        };
        Ok(self.defined(scope, &symbol, path, format!("{start}{body}}}\n")))
    }

    /// Adds what debuggers know of a function to its text. Without a scope it is one that nobody wrote.
    pub fn defined(
        &mut self,
        scope: Option<Scope<'t>>,
        symbol: &str,
        name: &str,
        text: String,
    ) -> String {
        let Some(debug) = &mut self.debug else {
            return text;
        };
        let scope = scope.unwrap_or_else(|| debug.function(symbol, name, None));
        debug.define(scope, &text)
    }

    /// Whether a register parameter is a `&mut` of a public function. MIR doesn't say it, and `interface.txt` does. Nothing
    /// but a test and a measurement asks this: README.md says why `noalias` isn't a fact here.
    #[cfg(feature = "planted")]
    fn is_exclusive(&self, path: &str, index: usize) -> bool {
        let Some(interface) = self.request.interface else {
            // A test's own function.
            return path.ends_with("::exclusive");
        };
        let Some(function) = interface.functions.get(path) else {
            return false;
        };
        let is_mut = |it: &str| it.starts_with("&mut ") && !it.contains("dyn ");
        // Only where each parameter before it takes one register or two, as references do.
        let mut at = 0;
        let receiver = function.receiver.iter();
        for it in receiver.chain(function.parameters.iter().map(|it| &it.ty)) {
            if at == index {
                return is_mut(&it.text);
            }
            at += match it.text.as_str() {
                text if text.starts_with("&mut [") || text.starts_with("&[") => 2,
                text if text.starts_with('&') => 1,
                "u8" | "u16" | "u32" | "u64" | "usize" | "bool" => 1,
                _ => return false,
            };
        }
        false
    }

    fn allocator_text(&mut self, operation: &str, parameters: &[Id], result: Id) -> Result<String> {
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
            "allocate" if has(&["usize", "usize"]) => (
                "%a1",
                "%a2",
                "call ptr @mir2llvm_allocate(i64 %a1, i64 %a2)",
            ),
            "allocate_zeroed" if has(&["usize", "usize"]) => (
                "%a1",
                "%a2",
                "call ptr @mir2llvm_allocate_zeroed(i64 %a1, i64 %a2)",
            ),
            // The runtime itself handles both sizes of this one, also if they are 0.
            "reallocate" if has(&["raw_pointer", "usize", "usize", "usize"]) => (
                "1",
                "%a4",
                "call ptr @mir2llvm_reallocate(ptr %a1, i64 %a2, i64 %a3, i64 %a4)",
            ),
            "deallocate" if has(&["raw_pointer", "usize", "usize"]) => {
                let call = planted!(self.options, Leak => "",
                    "  call void @mir2llvm_deallocate(ptr %a1, i64 %a2, i64 %a3)\n");
                return Ok(format!(
                    "  %is_empty = icmp eq i64 %a2, 0\n  br i1 %is_empty, label %end, label %some\n\
                     some:\n{call}  br label %end\nend:\n  ret void\n"
                ));
            }
            _ => return Err(format!("no translation for the allocator's `{operation}`")),
        };
        // It gives `Result<raw_pointer, AllocError>`.
        let Type::Named(_, arguments) = self.types.get(result).clone() else {
            return Err("the allocator's result isn't a `Result`".into());
        };
        let pointer = self.types.intern(Type::RawPointer);
        let error = match arguments[..] {
            [first, error] if first == pointer => error,
            _ => return Err("the allocator's result has other types".into()),
        };
        if self.layout(error)?.size != 0 {
            return Err("the allocator's error has a size".into());
        }
        body::allocated(self, size, align, call, result)
    }

    // ---- Exports

    /// A function of C's that passes its arguments on.
    fn export(&mut self, path: &str) -> Result<String> {
        self.check_callbacks(path)?;
        let (parameters, result) = self.types_of(path, &[])?;
        let name = self.function(path, &[])?;
        let mut code = Code::new(self.options);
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
                let own = code.value(format_args!(
                    "alloca [{} x i8], align {}",
                    layout.size, layout.align
                ));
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
        let symbol = symbol(path);
        let text = format!(
            "\ndefine {declared} @{symbol}({}) #0 {{\nentry:\n{}}}\n",
            own.join(", "),
            code.text
        );
        Ok(self.defined(None, &symbol, &symbol, text))
    }

    /// A type that C passes by value, and how a caller has to extend it.
    fn by_value(&self, ty: Id) -> Option<(Scalar, &'static str)> {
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
        let extension = match self.types.get(ty) {
            Type::Bool => "zeroext ",
            Type::Int(it) if it.bits() < 32 && it.is_signed() => "signext ",
            Type::Int(it) if it.bits() < 32 => "zeroext ",
            _ => "",
        };
        Some((scalar, extension))
    }

    /// C has no closure, whose table would be none of ours.
    pub fn check_callbacks(&self, path: &str) -> Result<()> {
        let Some(it) = self.request.interface else {
            return Ok(());
        };
        let Some(signature) = it.functions.get(path) else {
            return Ok(());
        };
        let has_callback = |it: &Surface| {
            let mut left = vec![it];
            while let Some(it) = left.pop() {
                if matches!(it, Surface::Callback(_)) {
                    return true;
                }
                left.extend(it.parts());
            }
            false
        };
        for parameter in &signature.parameters {
            let text = &parameter.ty.text;
            // One that this can't read says so itself.
            let is_callback = match Surface::parse(text) {
                Ok(it) => has_callback(&it),
                Err(_) => text.contains("dyn "),
            };
            if is_callback {
                return Err(format!("no translation for the callback `{text}` from C"));
            }
        }
        Ok(())
    }

    // ---- Tables

    /// The address of a witness's table.
    pub fn table_pointer(&mut self, witness: Id) -> Result<String> {
        // A trait's first part is its `Self`.
        let ty = self.types.part(witness, 0, 0)?;
        if let Type::Witness(..) | Type::Const(_) = self.types.get(ty) {
            return Err(format!(
                "the table of {} has no type",
                self.types.name(witness)
            ));
        }
        let number = match self.tables.iter().position(|&it| it == witness) {
            Some(number) => number,
            None => {
                self.tables.push(witness);
                self.tables.len() - 1
            }
        };
        Ok(format!("@table.{number}"))
    }

    /// The tables that can be where one of this trait is asked for, with the witness of the trait in each.
    pub fn candidates(
        &mut self,
        trait_name: &str,
        part: Option<usize>,
    ) -> Result<Vec<(usize, Id)>> {
        self.listed.get_or_insert(self.tables.len());
        let mut found = Vec::new();
        for (number, table) in self.tables.clone().into_iter().enumerate() {
            let witness = match part {
                None => table,
                // Another trait may have fewer parts, or something else there.
                Some(index) => match self.types.part(table, index, 0) {
                    Ok(it) if matches!(self.types.get(it), Type::Witness(..)) => it,
                    _ => continue,
                },
            };
            if self.types.trait_of(witness)? == trait_name {
                found.push((number, witness));
            }
        }
        Ok(found)
    }

    pub fn dispatch(&mut self, dispatch: Dispatch) -> String {
        let (number, is_new) = self.dispatches.number(&dispatch);
        if is_new {
            self.queue.push_back(Item::Dispatch(number, dispatch));
        }
        format!("@dyn{number}")
    }

    fn dispatch_text(&mut self, number: usize, dispatch: &Dispatch) -> Result<String> {
        let (parameters, result) = match &dispatch.purpose {
            Purpose::Call(it) => (it.parameters.clone(), it.result),
            Purpose::Pointer(_) => (Vec::new(), self.types.intern(Type::RawPointer)),
            Purpose::Constant(_, ty) => (Vec::new(), *ty),
        };
        let signature = self.signature(&parameters, result)?;
        let mut code = Code::new(self.options);
        let mut arms = String::new();
        for (table, witness) in self.candidates(&dispatch.trait_name, dispatch.part)? {
            let label = format!("table{table}");
            let mut arm = Code::new(self.options);
            match &dispatch.purpose {
                Purpose::Constant(index, ty) => {
                    let value =
                        self.constant(&mut arm, witness, &dispatch.trait_name, *index, *ty)?;
                    let form = self.form(*ty)?;
                    value::give(&mut arm, &form, &value);
                }
                Purpose::Call(method) | Purpose::Pointer(method) => {
                    let (path, arguments) = self.types.method(
                        witness,
                        &dispatch.trait_name,
                        method.index,
                        &method.more,
                    )?;
                    if let Purpose::Pointer(_) = dispatch.purpose {
                        let name = self.function(&path, &arguments)?;
                        arm.line(format_args!("ret ptr {name}"));
                    } else {
                        let (own, own_result) = self.types_of(&path, &arguments)?;
                        // A call with other types would be undefined, so this table never gets here.
                        if !self.are_same(
                            &[&own[..], &[own_result]].concat(),
                            &[&parameters[..], &[result]].concat(),
                        ) {
                            continue;
                        }
                        let name = self.function(&path, &arguments)?;
                        let arguments: Vec<String> = signature
                            .parameters
                            .iter()
                            .enumerate()
                            .map(|(index, it)| format!("{it} %a{index}"))
                            .collect();
                        let call = format!(
                            "tail call fastcc {} {name}({})",
                            signature.result,
                            arguments.join(", ")
                        );
                        if signature.result == "void" {
                            arm.line(format_args!("{call}"));
                            arm.line(format_args!("ret void"));
                        } else {
                            let value = arm.value(format_args!("{call}"));
                            arm.line(format_args!("ret {} {value}", signature.result));
                        }
                    }
                }
            }
            let _ = write!(arms, " i32 {table}, label %{label}");
            // Each arm has registers of its own names.
            let text = arm
                .text
                .replace('%', &format!("%{label}."))
                .replace(&format!("%{label}.a"), "%a");
            let _ = write!(code.text, "{label}:\n{text}");
        }
        let mut names = vec!["ptr %table".to_string()];
        for (index, it) in signature.parameters.iter().enumerate() {
            names.push(format!("{it} %a{index}"));
        }
        let text = format!(
            "\n; a `dyn` of {}\ndefine internal fastcc {} @dyn{number}({}) #0 {{\nentry:\n  %id = load i32, ptr %table, align 8\n  \
             switch i32 %id, label %other [{arms} ]\n{}other:\n  call void @mir2llvm_abort()\n  unreachable\n}}\n",
            dispatch.trait_name,
            signature.result,
            names.join(", "),
            code.text
        );
        let name = format!("dyn {}", dispatch.trait_name);
        Ok(self.defined(None, &format!("dyn{number}"), &name, text))
    }

    /// Whether these are the same types. A pointer that isn't null is a pointer, and Rattle takes `usize` for `u64`.
    pub fn are_same(&mut self, left: &[Id], right: &[Id]) -> bool {
        let is_pointer =
            |it: Id, types: &Types| matches!(types.get(it), Type::RawPointer | Type::NonNull);
        left.len() == right.len()
            && left.iter().zip(right).all(|(&left, &right)| {
                left == right
                    || is_pointer(left, self.types) && is_pointer(right, self.types)
                    || self.types.in_rattle(left) == self.types.in_rattle(right)
            })
    }

    pub fn compares_tables(&mut self) {
        self.compares_tables = true;
    }

    /// `is_same` compares tables. That is wrong if two of `Any` are for types that Rattle takes for one.
    fn check_types_differ(&mut self) -> Result<()> {
        let mut seen = HashMap::new();
        for table in self.tables.clone() {
            if let Some(other) = seen.insert(self.types.in_rattle(table), table) {
                return Err(format!(
                    "no translation for `is_same` with both {} and {}",
                    self.types.name(other),
                    self.types.name(table)
                ));
            }
        }
        Ok(())
    }

    /// A witness's constant.
    pub fn constant(
        &mut self,
        code: &mut Code,
        witness: Id,
        trait_name: &str,
        index: usize,
        ty: Id,
    ) -> Result<Value> {
        let (own, value) = match self.types.constant(witness, trait_name, index)? {
            Held::Number(number) => (
                self.types.intern(Type::Usize),
                Value::one(number.to_string()),
            ),
            Held::Static(path) => {
                let item = &self.types.program.statics[&path];
                let environment = self.static_environment(&item.terms);
                let own = self.types.resolve(item.ty, &environment)?;
                let pointer = self.static_name(&path)?;
                let form = self.form(own)?;
                let value = match &form.leaves {
                    Some(leaves) => {
                        let one = |it: &_| value::load_leaf(code, *it, &pointer, false);
                        Value::Leaves(leaves.iter().map(one).collect())
                    }
                    None => Value::Memory {
                        pointer,
                        is_fixed: false,
                    },
                };
                (own, value)
            }
        };
        match self.are_same(&[own], &[ty]) {
            true => Ok(value),
            false => Err(format!("a constant of {trait_name} has another type")),
        }
    }

    // ---- Statics

    pub fn static_name(&mut self, path: &str) -> Result<String> {
        if !self.types.program.statics.contains_key(path) {
            // An item of Rattle's runtime, such as its arguments, is in no crate, so it has only a number.
            if path.starts_with('#') {
                return Err("no translation for a static of Rattle's runtime".into());
            }
            return Err(format!("the static {path} isn't in the input"));
        }
        let (number, is_new) = self.statics.number(&path.to_string());
        if is_new {
            self.queue.push_back(Item::Static(number, path.to_string()));
        }
        Ok(format!("@s{number}.{}", short(path)))
    }

    pub fn thread_local_name(&mut self, path: &str) -> Result<String> {
        if !self.types.program.thread_locals.contains_key(path) {
            return Err(format!("the thread local {path} isn't in the input"));
        }
        let (number, is_new) = self.thread_locals.number(&path.to_string());
        if is_new {
            self.queue
                .push_back(Item::ThreadLocal(number, path.to_string()));
        }
        Ok(format!("@l{number}.{}", short(path)))
    }

    fn static_environment(&mut self, terms: &[Term]) -> Environment {
        let mut environment = Vec::new();
        self.types.add_terms(terms, &mut environment, 0);
        environment
    }

    /// Any thread may write to a static if Rattle proved that it can, so each is a variable. LLVM finds those that nothing
    /// writes to.
    fn static_text(&mut self, number: usize, path: &str) -> Result<String> {
        let item = &self.types.program.statics[path];
        let environment = self.static_environment(&item.terms);
        let ty = self.types.resolve(item.ty, &environment)?;
        let layout = self.layout(ty)?;
        if layout.size > MOST_STATIC {
            return Err(format!("no translation for {} bytes", layout.size));
        }
        let mut image = Image {
            bytes: vec![0; layout.size as usize],
            pointers: BTreeMap::new(),
        };
        self.initial(&item.initial, &environment, 0, &mut image)?;
        Ok(format!(
            "@s{number}.{} = internal global {}, align {}\n",
            short(path),
            image.text(),
            layout.align
        ))
    }

    fn thread_local_text(&mut self, number: usize, path: &str) -> Result<String> {
        let item = &self.types.program.thread_locals[path];
        let environment = self.static_environment(&item.terms);
        let ty = self.types.resolve(item.ty, &environment)?;
        let layout = self.layout(ty)?;
        Ok(format!(
            "@l{number}.{} = internal thread_local global [{} x i8] zeroinitializer, align {}\n",
            short(path),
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
        let pointer = self.types.intern(Type::RawPointer);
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
                    if !self.are_same(&[found], &[own]) {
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
                let byte = self.types.intern(Type::Int(rattle_ir::syntax::Int::U8));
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
                image.pointers.insert(at, self.function(path, &arguments)?);
                pointer
            }
            Constant::Table(term) => {
                let witness = lookup(environment, *term)?;
                image.pointers.insert(at, self.table_pointer(witness)?);
                pointer
            }
            Constant::Static(path, offset) => {
                let name = self.static_name(path)?;
                let text = match offset {
                    0 => name,
                    _ => format!("getelementptr (i8, ptr {name}, i64 {offset})"),
                };
                image.pointers.insert(at, text);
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
            Type::Named(path, arguments) => {
                let mut variants = self.types.variants(&path, &arguments)?;
                if variant >= variants.len() {
                    return Err(format!("{path} has no variant {variant}"));
                }
                let layout = self.layout(ty)?;
                let mut offsets = layout.offsets[variant].clone();
                for it in offsets.iter_mut().skip(1) {
                    *it += planted!(self.options, FieldOffset => 1, 0);
                }
                Ok(Parts::Each(variants.swap_remove(variant), offsets))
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
    pointers: BTreeMap<u64, String>,
}

impl Image {
    fn put(&mut self, at: u64, bytes: &[u8]) -> Result<()> {
        let start = at as usize;
        let place = self.bytes.get_mut(start..start + bytes.len());
        place
            .ok_or("a constant doesn't fit in its static")?
            .copy_from_slice(bytes);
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
            done = at + 8;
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

/// So that the runtime's names here and there can't drift.
#[cfg(test)]
mod test {
    #[test]
    fn the_runtime_has_what_is_declared() {
        for line in super::DECLARATIONS.lines() {
            let Some((_, rest)) = line.split_once("@mir2llvm_") else {
                continue;
            };
            let name = rest.split('(').next().unwrap();
            assert!(
                crate::RUNTIME.contains(&format!("mir2llvm_{name}(")),
                "{name}"
            );
        }
    }
}
