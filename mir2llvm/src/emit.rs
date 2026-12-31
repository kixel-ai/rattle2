//! Writes a program's functions, tables and statics.
//!
//! It starts with the exports and goes on to what they use, with every generic argument filled in. The whole program is known,
//! so a call through a `dyn` picks one of the functions that its tables can lead to.

use crate::abi;
use crate::body;
use crate::code::{Code, Kind, Scalar, literal, narrowed, word};
use crate::debug::{Debug, quoted};
use crate::form::Form;
use crate::form::Valid;
use crate::tools::Image;
use crate::value::{self, Value};
use crate::{Input, Module, ModuleMeta, Options, Request, Scalarized, symbol};
use mir2llvm_ir::{
    Attribute, AttributeSet, BasicBlock, Function as IrFunction, Instruction as IrInstruction,
    Module as IrModule, Type as IrType, Value as IrValue,
};
use rattle_ir::interface;
use rattle_ir::layout::Width;
use rattle_ir::syntax::{Constant, Function, Inline, Operand, Program, Rvalue, Statement};
use rattle_ir::types::{Environment, Id, Result, Type, Types, lookup, pick};
use rattle_lower::export::{self, ExportSchema};
use rattle_lower::lines::{Lines, Written};
use rattle_lower::mono::effects::Wide;
use rattle_lower::mono::{
    self, ConstantTarget, DispatchArm, DispatchId, FuncKind, HeapOp, Item, MonoDispatch,
    MonoFuncId, MonoSignature, Purpose, RuntimeHook, StaticId, ThreadLocalId, TypeTable, VTableId,
    ValidatedUnit,
};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write;
use std::rc::Rc;

/// What a thread of Rattle's drops as it ends. A thread of C's wouldn't.
pub(crate) const DROPPED_AT_EXIT: &str = "os::thread_local::REGISTERED";
/// The methods of `usize` and `isize` whose arrays have 8 bytes at any width.
const COUNTS_BYTES: [&str; 6] = [
    "to_le_bytes",
    "to_be_bytes",
    "to_ne_bytes",
    "from_le_bytes",
    "from_be_bytes",
    "from_ne_bytes",
];
/// The only function of Rattle's library that reads `usize::BITS`. The package records uses in application crates.
const SHOWS_ADDRESS: &str = "std::fmt::pointers::show_address";
/// The most bytes that a static may have, as each is written out.
const MOST_STATIC: u64 = 1 << 26;

pub struct Emitter<'t> {
    pub unit: &'t ValidatedUnit<'t>,
    pub types: &'t TypeTable,
    /// What the module is a part of. An executable has the hosted process and OS intrinsic ABI.
    image: Image,
    /// Whether these are functions that LLVM itself may call. Without `no-builtins` it could make a call to itself of such a body.
    pub is_helper: bool,
    /// What the names of a program in units start with. The linker sees those that units share, and another program has the same numbers.
    pub tag: String,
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
    /// What the code so far names of ours.
    pub uses: RefCell<BTreeSet<Symbol>>,
    /// What says which functions need 64 bits, for a target that has 32.
    wide: Option<Wide<'t>>,
    /// Whether body lowering may use the typed MIR handoff.
    allow_typed: bool,
}

/// Something of ours that code can name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Symbol {
    Item(Item),
    Table(VTableId),
}

/// An item's text, but for its linkage. Which units use an item is known only once all of them are written.
pub struct Definition {
    before: String,
    after: String,
}

impl Definition {
    pub fn linked(&self, linkage: &str) -> String {
        format!("{}{linkage}{}", self.before, self.after)
    }
}

/// Lowers the program from the exports on, without the types that only C knows.
pub fn lowered<'t>(
    mut types: Types<'t>,
    request: &Request<'t>,
    main: Option<&str>,
) -> Result<ValidatedUnit<'t>> {
    if let Some(it) = request.binding {
        it.check_types(types.program, request.interface)?;
        it.opaque.iter().for_each(|it| types.hide(it));
    }
    let modules = request.interface.iter().map(|interface| export::Module {
        name: None,
        of: &interface.name,
        interface,
    });
    let mut exports = ExportSchema::new(
        modules.collect(),
        request.binding.map(|it| &**it),
        request.stand_ins,
    );
    let named = request.binding.iter().flat_map(|it| it.exports.keys());
    for path in request.exports.iter().chain(named) {
        check_callbacks(&exports, path)
            .and_then(|()| exports.add(&mut types, path, &[]))
            .map_err(|error| format!("can't export {path}: {error}"))?;
    }
    let mut entries = Vec::new();
    if let Some(path) = main {
        entries.push((path.to_owned(), vec![]));
        if types.program.functions.contains_key(crate::hosted::DESTROY) {
            entries.push((crate::hosted::DESTROY.into(), vec![]));
        }
    }
    let own = mono::Request {
        entries: &entries,
        hooks: &[RuntimeHook::HasKept],
        extern_policy: request
            .binding
            .map_or(mono::ExternPolicy::Refuse, mono::ExternPolicy::Checked),
        model_only: request.model_only,
    };
    mono::lower(types, exports, &own).finalize()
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

pub fn emit(
    types: Types,
    request: &Request,
    options: &Options,
    main: Option<&str>,
) -> Result<Module> {
    let unit = &lowered(types, request, main)?;
    let mut emitter = Emitter::new(unit, request, options, Image::of(main));
    let mut exports = emitter.exports(request)?;
    if let Some(path) = main {
        exports += &emitter.hosted_entry(path)?;
    }
    emitter.whole(&exports)
}

/// Translates a crate of ours whose functions stand for some that LLVM knows by name.
pub fn helpers(program: &Program, request: &Request, options: Options) -> Result<Module> {
    let unit = &lowered(Types::new(program), request, None)?;
    let mut emitter = Emitter::new(unit, request, &options, Image::Library);
    emitter.is_helper = true;
    let exports = emitter.exports(request)?;
    emitter.whole(&exports)
}

/// Builds the small typed MIR slice without formatting it through the normal
/// LLVM text emitter. This is used by `mir2llvm-tv` to compare the direct AST
/// handoff with its independent text parser on a real production function.
pub fn typed_vertical_slice<'p>(
    program: impl Into<Input<'p>>,
    path: &str,
    options: impl Into<Options>,
) -> Result<IrModule> {
    let (program, options) = (program.into(), options.into());
    let exports = [path.to_owned()];
    let request = Request {
        exports: &exports,
        ..Request::default()
    };
    crate::check(program, &request, &options, None)?;
    let unit = lowered(Types::new(program.program()), &request, None)?;
    let mut emitter = Emitter::new(&unit, &request, &options, Image::Library);
    let (id, own) = unit
        .program
        .functions()
        .find(|(_, function)| function.path == path)
        .ok_or_else(|| format!("lowering did not retain `{path}`"))?;
    let mono::MonoSignature { parameters, result } =
        own.signature.as_ref().map_err(Clone::clone)?;
    let signature = emitter.signature(parameters, *result)?;
    let name = emitter.internal(id);
    let function = typed_mir_function(&mut emitter, name, own, &signature)?
        .ok_or_else(|| format!("`{path}` is outside the typed vertical slice"))?;
    let target = options.target();
    let mut module = IrModule::new(target.data_layout(), target.triple());
    module.attributes.push((0, emitter.attribute_set()));
    module.functions.push(function);
    Ok(module)
}

/// Translates a module through the established text emitter while disabling
/// the typed MIR body handoff. The output retains the ordinary export wrappers
/// and all declarations, so consumers can run the normal module checks.
pub fn translate_text<'p>(
    program: impl Into<Input<'p>>,
    request: &Request,
    options: impl Into<Options>,
) -> Result<Module> {
    let (program, options) = (program.into(), options.into());
    crate::check(program, request, &options, None)?;
    let unit = lowered(Types::new(program.program()), request, None)?;
    let mut emitter = Emitter::new(&unit, request, &options, Image::Library);
    emitter.allow_typed = false;
    let exports = emitter.exports(request)?;
    emitter.whole(&exports)
}

/// What `runtime.c` has. Its own attributes are facts about that file. Those of the allocator say that a block is new,
/// and how large and how aligned it is. They leave out `allockind` and `alloc-family`, which `malloc` has: with those, LLVM takes an
/// allocation that nothing needs as one that worked and drops it, so a size that no system has would be `Ok`, and not the error that
/// `fallible_allocations` lets a program count on. [`crate::whole`] keeps C's own allocator behind them as opaque.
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

/// What `wasm32.c` has of these. There is no other thread to wait for, and no system to write to.
pub(crate) const WASM32_DECLARATIONS: &str = "
declare noalias ptr @mir2llvm_allocate(i32, i32 allocalign) nounwind allocsize(0)
declare noalias ptr @mir2llvm_allocate_zeroed(i32, i32 allocalign) nounwind allocsize(0)
declare ptr @mir2llvm_reallocate(ptr, i32, i32, i32) nounwind
declare void @mir2llvm_deallocate(ptr, i32, i32) nounwind
declare void @mir2llvm_abort() noreturn nounwind cold
declare i32 @mir2llvm_compare_bytes(ptr, ptr, i32) nofree nounwind willreturn memory(argmem: read)
declare i32 @memcmp(ptr, ptr, i32) nounwind
";

/// What the runtime has by name in each native module, and in a hosted one.
pub(crate) fn declared(is_hosted: bool) -> Vec<&'static str> {
    let own = DECLARATIONS.lines().filter_map(|it| it.split_once('@'));
    let own = own.filter_map(|it| it.1.split_once('(')).map(|it| it.0);
    own.chain(is_hosted.then(crate::hosted::names).into_iter().flatten())
        .collect()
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

impl<'t> Emitter<'t> {
    pub fn new(
        unit: &'t ValidatedUnit<'t>,
        request: &Request<'t>,
        options: &'t Options,
        image: Image,
    ) -> Self {
        let mut firsts = HashMap::new();
        for (id, it) in unit.program.functions() {
            firsts.entry(it.path).or_insert(id);
        }
        Emitter {
            unit,
            types: &unit.program.types,
            image,
            is_helper: false,
            tag: String::new(),
            options,
            imported: Vec::new(),
            forms: HashMap::new(),
            debug: options.has_debug().then(|| Debug::new(options)),
            lines: request.lines,
            cells: HashMap::new(),
            needs_wide: false,
            scalarized: BTreeSet::new(),
            firsts,
            uses: RefCell::default(),
            wide: match options.target().width() {
                Width::Bits32 => Some(Wide::new(unit.program.source)),
                Width::Bits64 => None,
            },
            allow_typed: true,
        }
    }

    pub fn is_hosted(&self) -> bool {
        self.image == Image::Executable
    }

    /// All functions that C calls.
    pub fn exports(&mut self, request: &Request) -> Result<String> {
        let mut exports = String::new();
        for path in request.exports {
            exports += &self
                .export(path)
                .map_err(|error| format!("can't export {path}: {error}"))?;
        }
        for (path, symbol) in request.binding.iter().flat_map(|it| &it.exports) {
            exports += &self
                .c_export(path, symbol)
                .map_err(|error| format!("can't export {path}: {error}"))?;
        }
        Ok(exports)
    }

    /// The one module of a program, with these functions for C.
    pub fn whole(&mut self, exports: &str) -> Result<Module> {
        let unit = self.unit;
        let mut written = String::new();
        for &it in &unit.program.items {
            written += &self.write(it)?.linked("internal");
        }
        self.check_whole()?;
        let mut tables = String::new();
        for (id, _) in unit.program.tables() {
            tables += &self.table_text(id, "internal")?;
        }
        Ok(self.module([&tables, &written, exports]))
    }

    /// Refuses what no one item shows.
    pub fn check_whole(&self) -> Result<()> {
        if self.image == Image::Library
            && self.unit.program.thread_local_id(DROPPED_AT_EXIT).is_ok()
        {
            let why =
                "no translation for a thread local with a drop, which a thread of C's wouldn't run";
            return Err(why.to_string());
        }
        Ok(())
    }

    /// A module of these items, and of all that was found on the way to them. It leaves nothing of that for another.
    pub fn module(&mut self, items: [&str; 3]) -> Module {
        let target = self.options.target();
        let mut text = format!(
            "; Written by mir2llvm. Don't edit it.\ntarget datalayout = \"{}\"\ntarget triple = \"{}\"\n\n",
            target.data_layout(),
            target.triple()
        );
        text.extend(items);
        text += match target.is_wasm() {
            true => WASM32_DECLARATIONS,
            false => DECLARATIONS,
        };
        if self.image == Image::Executable {
            crate::hosted::declarations(&mut text);
        }
        text.extend(std::mem::take(&mut self.imported));
        text += &self.attributes();
        self.debug = self.options.has_debug().then(|| Debug::new(self.options));
        Module {
            text,
            needs_wide: std::mem::take(&mut self.needs_wide),
            scalarized: std::mem::take(&mut self.scalarized).into_iter().collect(),
            meta: ModuleMeta::new(*self.options, self.image),
        }
    }

    /// No instruction of MIR unwinds, and neither does the runtime, so nothing here does.
    fn attribute_set(&self) -> AttributeSet {
        let mut attributes = AttributeSet::new([Attribute::bare("nounwind")]);
        if self.is_helper {
            attributes.push(Attribute::bare("no-builtins"));
        }
        if !self.options.target().is_wasm() {
            for it in crate::whole::OPAQUE {
                attributes.push(Attribute::bare(format!("no-builtin-{it}")));
            }
        }
        for (name, value) in [
            ("target-cpu", self.options.cpu().to_string()),
            ("target-features", self.options.features()),
        ] {
            if !value.is_empty() {
                attributes.push(Attribute::valued(name, value));
            }
        }
        if self.options.is_small() {
            attributes.push(Attribute::bare("minsize"));
            attributes.push(Attribute::bare("optsize"));
        }
        if self.options.is_sanitized() {
            attributes.push(Attribute::bare("sanitize_address"));
        }
        if let (true, Some(it)) = (self.debug.is_some(), self.options.target().native()) {
            attributes.push(Attribute::bare("uwtable"));
            if let Some(it) = it.frame_pointer() {
                attributes.push(Attribute::valued("frame-pointer", it));
            }
        }
        attributes
    }

    fn attributes(&self) -> String {
        let mut text = format!(
            "\n{}\n!0 = !{{}}\n!1 = !{{i8 0, i8 2}}\n",
            self.attribute_set().render_line(0)
        );
        if self.image == Image::Executable {
            text += crate::hosted::EXECUTABLE;
        }
        text.extend(self.debug.iter().map(Debug::text));
        text
    }

    pub fn write(&mut self, item: Item) -> Result<Definition> {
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
        self.is_used(Symbol::Item(Item::Function(id)));
        format!("@{}", self.internal(id))
    }

    fn is_used(&self, it: Symbol) {
        self.uses.borrow_mut().insert(it);
    }

    /// What LLVM calls a function. A library keeps these names, and some symbolizers show them before all others, so with debug
    /// information it is the path.
    pub fn internal(&self, id: MonoFuncId) -> String {
        let (number, path) = (id.index(), self.unit.program[id].path);
        if self.debug.is_none() {
            return format!("{}f{number}.{}", self.tag, short(path));
        }
        // C may have a name without a `::`, such as `main` or `write`, and may call it or have it from us.
        let root = if path.contains("::") { "" } else { "::" };
        let root = format!("{}{root}", self.tag);
        match self.firsts.get(path) == Some(&id) {
            true => quoted(&format!("{root}{path}")),
            false => quoted(&format!("{root}{path}.{number}")),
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

    fn function_text(&mut self, id: MonoFuncId) -> Result<Definition> {
        let allow_typed = self.allow_typed;
        let own = &self.unit.program[id];
        let path = own.path;
        self.check_width(path, own.source)?;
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
            _ if matches!(
                own.kind,
                FuncKind::ForeignImport { .. } | FuncKind::RustShim(_)
            ) =>
            {
                " alwaysinline"
            }
            None => "",
            // For the smallest module LLVM may refuse, as many callers would each have a copy. `mir2rs` does the same.
            Some(Inline::Always) if self.options.inlines_always() => " alwaysinline",
            Some(Inline::Always | Inline::Hint) => " inlinehint",
            Some(Inline::Never) => " noinline",
        };
        let cold = if hint.is_cold { " cold" } else { "" };
        let symbol = self.internal(id);
        let head = format!(
            " fastcc {} @{symbol}({}) #0{inline}{cold}",
            signature.result,
            names.join(", ")
        );
        // Of the others, the lines are those of a body that isn't used.
        let written = match &own.kind {
            FuncKind::Body => self.lines.and_then(|it| it.0.get(path)),
            _ => None,
        };
        let typed_body = (allow_typed && matches!(own.kind, FuncKind::Body))
            .then(|| typed_mir_function(self, self.internal(id), own, &signature))
            .transpose()?
            .flatten();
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
            FuncKind::RustShim(shim) => self.shim_text(code, shim, parameters, result)?,
            FuncKind::Declared => {
                return Err("no translation for a function that its crate only declares, and that no name in C is given to. The program's own definition of it may be a model".into());
            }
            FuncKind::ModelOnly(of) => return Err(mono::model_only(of)),
            FuncKind::Refused(why) => return Err(why.clone()),
            FuncKind::StandIn(it) => {
                return Err(format!(
                    "no translation for `{it}`, which a module of Rust stands in for"
                ));
            }
            FuncKind::Body if typed_body.is_some() => code,
            FuncKind::Body => body::text(self, code, own, written, parameters, result)?,
        };
        let after = match typed_body {
            Some(function) => format!("{head} {}", function.body_to_ll()),
            None => self.defined(&head, code),
        };
        Ok(Definition {
            before: format!("\n; {path}\ndefine "),
            after,
        })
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

    /// Refuses what holds only where a `usize` has 64 bits, for a target that has fewer.
    fn check_width(&self, path: &str, source: &Function) -> Result<()> {
        let Some(wide) = &self.wide else {
            return Ok(());
        };
        if wide.needs_64_bits(source) {
            return Err("no translation on wasm32 for what Rattle proves only with 64 bits: a `usize` or `isize` constant that 32 bits don't hold, or an atomic of 64 bits".into());
        }
        // These say 64 bits or 8 bytes also in Rattle's own proof for 32, so no constant shows it.
        if path == SHOWS_ADDRESS {
            return Err("no translation on wasm32 for `{:p}`, which takes its width from `usize::BITS`, that Rattle's `core` has as 64".into());
        }
        let method = path.strip_prefix("core::num::").and_then(|it| {
            let (of, name) = it.rsplit_once("::")?;
            let owner = of.rsplit("::").next()?.strip_prefix("impl-")?;
            let owner = owner.split('-').next()?;
            (matches!(owner, "usize" | "isize") && COUNTS_BYTES.contains(&name))
                .then_some((owner, name))
        });
        match method {
            Some((owner, name)) => Err(format!(
                "no translation on wasm32 for `{owner}::{name}`, which has 8 bytes in Rattle's `core`"
            )),
            None => Ok(()),
        }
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
        let word = code.word().text();
        let (size, align, call) = match operation {
            HeapOp::Allocate if has(&["usize", "usize"]) => (
                "%a1",
                "%a2",
                format!("call ptr @mir2llvm_allocate({word} %a1, {word} %a2)"),
            ),
            HeapOp::AllocateZeroed if has(&["usize", "usize"]) => (
                "%a1",
                "%a2",
                format!("call ptr @mir2llvm_allocate_zeroed({word} %a1, {word} %a2)"),
            ),
            // The runtime itself handles both sizes of this one, also if they are 0.
            HeapOp::Reallocate if has(&["raw_pointer", "usize", "usize", "usize"]) => (
                "1",
                "%a4",
                format!(
                    "call ptr @mir2llvm_reallocate(ptr %a1, {word} %a2, {word} %a3, {word} %a4)"
                ),
            ),
            HeapOp::Deallocate if has(&["raw_pointer", "usize", "usize"]) => {
                let is_empty = code.value(format_args!("icmp eq {word} %a2, 0"));
                code.line(format_args!("br i1 {is_empty}, label %end, label %some"));
                code.starts("some".into());
                code.line(format_args!(
                    "call void @mir2llvm_deallocate(ptr %a1, {word} %a2, {word} %a3)"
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
        body::allocated(self, code, known, [size, align, &call], result)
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
        let scalar = self
            .scalar_of(ty)
            .filter(|it| is_plain && it.bits() <= 64)?;
        let extension = match abi::extension(self.options.target(), scalar.kind) {
            "" => String::new(),
            it => format!("{it} "),
        };
        Some((scalar, extension))
    }

    // ---- Tables

    /// The address of a witness's table.
    pub fn table_pointer(&self, witness: Id) -> Result<String> {
        let id = self.unit.program.table(witness)?;
        self.is_used(Symbol::Table(id));
        Ok(self.table_name(id))
    }

    /// The table with this number, which nothing but its address and its first word tells from another.
    pub fn table_text(&self, id: VTableId, linkage: &str) -> Result<String> {
        let (number, layout) = (id.index(), self.layout(self.unit.program[id].ty)?);
        let word = word(self.options.target().width()).text();
        Ok(format!(
            "{} = {linkage} constant {{ i32, {word}, {word} }} {{ i32 {number}, {word} {}, {word} {} }}\n",
            self.table_name(id),
            layout.size,
            layout.align
        ))
    }

    fn table_name(&self, id: VTableId) -> String {
        format!("@{}table.{}", self.tag, id.index())
    }

    pub fn dispatch(&self, id: DispatchId) -> String {
        self.is_used(Symbol::Item(Item::Dispatch(id)));
        format!("@{}", self.dispatch_name(id))
    }

    /// What LLVM calls the function of a `dyn`. No name of C's has a dot.
    pub fn dispatch_name(&self, id: DispatchId) -> String {
        format!("{}dyn.{}", self.tag, id.index())
    }

    /// What a `dyn`'s function takes after the table, and gives.
    pub fn dispatched(&self, id: DispatchId) -> (&'t [Id], Id) {
        match &self.unit.program[id].dispatch.purpose {
            Purpose::Call(it) => (&it.parameters, it.result),
            Purpose::Pointer(_) => (&[], self.types.known.pointer),
            Purpose::Constant(_, ty) => (&[], *ty),
        }
    }

    fn dispatch_text(&mut self, id: DispatchId) -> Result<Definition> {
        let MonoDispatch { dispatch, arms } = &self.unit.program[id];
        let symbol = self.dispatch_name(id);
        let (parameters, result) = self.dispatched(id);
        let signature = self.signature(parameters, result)?;
        let arms = arms.as_ref().map_err(Clone::clone)?;
        let name = format!("dyn {}", dispatch.trait_name);
        let mut code = self.code(&symbol, &name, None);
        let align = code.width().bytes();
        let id = code.value(format_args!("load i32, ptr %table, align {align}"));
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
            " fastcc {} @{symbol}({}) #0",
            signature.result,
            names.join(", ")
        );
        Ok(Definition {
            before: format!("\n; a `dyn` of {}\ndefine ", dispatch.trait_name),
            after: self.defined(&head, code),
        })
    }

    /// The value of a witness's constant, which isn't one of a table.
    pub fn constant(&mut self, code: &mut Code, target: ConstantTarget) -> Result<Value> {
        let id = match target {
            ConstantTarget::Number(number) => return Ok(Value::one(self.count(number)?)),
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
        self.is_used(Symbol::Item(Item::Static(id)));
        format!(
            "@{}s{}.{}",
            self.tag,
            id.index(),
            short(self.unit.program[id].path)
        )
    }

    pub fn thread_local_name(&self, id: ThreadLocalId) -> String {
        self.is_used(Symbol::Item(Item::ThreadLocal(id)));
        format!(
            "@{}l{}.{}",
            self.tag,
            id.index(),
            short(self.unit.program[id].path)
        )
    }

    /// Any thread may write to a static if Rattle proved that it can, so each is a variable. LLVM finds those that nothing
    /// writes to.
    fn static_text(&mut self, id: StaticId) -> Result<Definition> {
        let own = &self.unit.program[id];
        let layout = self.layout(own.ty.clone()?)?;
        if layout.size > MOST_STATIC {
            return Err(format!("no translation for {} bytes", layout.size));
        }
        let mut image = Contents {
            bytes: vec![0; layout.size as usize],
            pointers: BTreeMap::new(),
        };
        let initial = &self.unit.program.source.statics[own.path].initial;
        self.initial(initial, &own.environment, 0, &mut image)?;
        let text = image.text(self.options.target().width().bytes());
        Ok(Definition {
            before: format!("{} = ", self.static_name(id)),
            after: format!(" global {text}, align {}\n", layout.align),
        })
    }

    fn thread_local_text(&mut self, id: ThreadLocalId) -> Result<Definition> {
        let layout = self.layout(self.unit.program[id].ty.clone()?)?;
        // WebAssembly has one thread here, so its own are the module's.
        let how = match self.options.target().is_wasm() {
            true => "",
            false => "thread_local ",
        };
        Ok(Definition {
            before: format!("{} = ", self.thread_local_name(id)),
            after: format!(
                " {how}global [{} x i8] zeroinitializer, align {}\n",
                layout.size, layout.align
            ),
        })
    }

    /// Writes a constant into a static's bytes at this offset, and gives its type.
    fn initial(
        &mut self,
        constant: &Constant,
        environment: &Environment,
        at: u64,
        image: &mut Contents,
    ) -> Result<Id> {
        let pointer = self.types.known.pointer;
        Ok(match constant {
            Constant::Scalar(bits, ty) => {
                let ty = self.types.resolve(*ty, environment)?;
                let layout = self.layout(ty)?;
                match self.scalar_of(ty) {
                    Some(scalar) if scalar.lanes.is_none() => {
                        let bits = self.narrowed(ty, *bits)?;
                        let stored = match scalar.kind {
                            Kind::Pointer => word(self.options.target().width()),
                            _ => scalar.stored(),
                        };
                        literal(stored, bits)?;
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
                    if !self.are_same(found, own) {
                        return Err("a constant's field has another type".into());
                    }
                }
                if let Some((offset, size, tag)) = self.tag(ty, *variant)? {
                    image.put(at + offset, &tag.to_le_bytes()[..size as usize])?;
                }
                if self.options.is_guarded() {
                    self.check_static(ty, at, &image.bytes)?;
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
                image.pointers.insert(at, self.function(id));
                pointer
            }
            Constant::Table(term) => {
                let witness = lookup(environment, *term)?;
                image.pointers.insert(at, self.table_pointer(witness)?);
                pointer
            }
            Constant::Static(path, offset) => {
                let name = self.static_name(self.unit.program.static_id(path)?);
                let text = match offset {
                    0 => name,
                    // Rattle counted it by its own layouts, and a part of a part may lie elsewhere even in a type of the same size.
                    _ if self.options.target().is_wasm() => {
                        return Err(format!(
                            "no translation on wasm32 for an address {offset} bytes into the static {path}, which Rattle has only for 64 bits"
                        ));
                    }
                    _ => {
                        let word = word(self.options.target().width()).text();
                        let offset = self.count(*offset)?;
                        format!("getelementptr (i8, ptr {name}, {word} {offset})")
                    }
                };
                image.pointers.insert(at, text);
                pointer
            }
        })
    }

    /// The bits of a constant of this type at the target's width.
    pub fn narrowed(&self, ty: Id, bits: u128) -> Result<u128> {
        let is_signed = match self.types.get(ty) {
            Type::Usize => false,
            Type::Isize => true,
            _ => return Ok(bits),
        };
        narrowed(bits, is_signed, self.options.target().width())
    }

    /// A `usize` that only the type table has, such as a const argument.
    pub fn count(&self, number: u64) -> Result<String> {
        let width = self.options.target().width();
        Ok(narrowed(number.into(), false, width)?.to_string())
    }

    /// Whether these are the same types. A pointer that isn't null is a pointer. Rattle takes `usize` for `u64`, which they are only
    /// with 64 bits.
    pub fn are_same(&self, left: Id, right: Id) -> bool {
        let is_pointer = |it: Id| matches!(self.types.get(it), Type::RawPointer | Type::NonNull);
        match self.options.target().width() {
            Width::Bits64 => self.types.are_same(&[left], &[right]),
            Width::Bits32 => left == right || is_pointer(left) && is_pointer(right),
        }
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

/// Emits the smallest real MIR functions through the typed AST. Keeping this
/// deliberately narrow lets larger bodies stay on the established emitter
/// until every instruction family has an adapter and verifier parity test.
fn typed_mir_function(
    emitter: &mut Emitter<'_>,
    name: String,
    own: &mono::MonoFunc<'_>,
    signature: &Signature,
) -> Result<Option<IrFunction>> {
    // This is deliberately a MIR shape check. The previous implementation
    // scanned `Code::text` for a `ret` line, which made the typed path a
    // post-hoc text rewrite and lost the source operands. Keep the first
    // production slice small until each instruction family has independent TV
    // rules.
    if emitter.debug.is_some() {
        return Ok(None);
    }
    let statements = match own.source.body.as_ref() {
        Ok(statements) if !statements.is_empty() => statements,
        _ => return Ok(None),
    };
    own.scope.check_terms()?;
    let returns = |emitter: &Emitter<'_>, ty| {
        let signature = own.signature.as_ref();
        signature.is_ok_and(|it| emitter.are_same(ty, it.result))
    };
    if statements.len() == 1
        && let Statement::Return(Operand::Copy(parameter)) = &statements[0]
        && !signature.is_result_in_memory
    {
        let Some(parameter_id) = own
            .signature
            .as_ref()
            .ok()
            .and_then(|signature| signature.parameters.get(*parameter))
        else {
            return Ok(None);
        };
        // The text path names what is wrong with ill-typed MIR.
        if !returns(emitter, *parameter_id) {
            return Ok(None);
        }
        let Ok(parameter_form) = emitter.form(*parameter_id) else {
            return Ok(None);
        };
        let Some(parameter_text) = parameter_form
            .registers()
            .filter(|types| types.len() == 1)
            .and_then(|types| types.into_iter().next())
        else {
            return Ok(None);
        };
        let (Some(parameter_type), Some(result_type)) =
            (typed_type(&parameter_text), typed_type(&signature.result))
        else {
            return Ok(None);
        };
        if parameter_type != result_type {
            return Ok(None);
        }
        let Ok(mut function) = typed_function_header(name, result_type.clone(), signature) else {
            return Ok(None);
        };
        let mut entry = BasicBlock::new("entry");
        let Some(parameter_register) = typed_parameter_register(emitter, own, *parameter) else {
            return Ok(None);
        };
        entry.push(IrInstruction::Return(Some(IrValue::register(
            format!("a{parameter_register}"),
            result_type,
        ))));
        function.blocks.push(entry);
        return Ok(Some(function));
    }
    if statements.len() == 2
        && let Statement::Assign(
            result_local,
            Rvalue::Extract(Operand::Copy(parameter), variant, index),
        ) = &statements[0]
        && let Statement::Return(Operand::Copy(return_local)) = &statements[1]
        && result_local == return_local
        && !signature.is_result_in_memory
    {
        let Some(parameter_id) = own
            .signature
            .as_ref()
            .ok()
            .and_then(|signature| signature.parameters.get(*parameter))
        else {
            return Ok(None);
        };
        let source_type = *parameter_id;
        let Ok(parts) = emitter.parts(source_type, *variant) else {
            return Ok(None);
        };
        let Some((field_type, field_offset)) = parts.get(*index) else {
            return Ok(None);
        };
        let Ok(source_form) = emitter.form(source_type) else {
            return Ok(None);
        };
        let Some(field_register) = source_form
            .leaves
            .as_ref()
            .and_then(|leaves| leaves.iter().position(|leaf| leaf.offset == field_offset))
        else {
            return Ok(None);
        };
        let Some(local_type) = own
            .scope
            .locals
            .get(*result_local)
            .and_then(|type_id| type_id.clone().ok())
        else {
            return Ok(None);
        };
        if !emitter.are_same(field_type, local_type) || !returns(emitter, local_type) {
            return Ok(None);
        }
        let Ok(form) = emitter.form(local_type) else {
            return Ok(None);
        };
        if form
            .leaves
            .as_ref()
            .is_some_and(|leaves| leaves.iter().any(|leaf| leaf.valid != Valid::Any))
        {
            return Ok(None);
        }
        let Some(field_text) = form
            .registers()
            .filter(|types| types.len() == 1)
            .and_then(|types| types.into_iter().next())
        else {
            return Ok(None);
        };
        let Some(result_type) = typed_type(&field_text) else {
            return Ok(None);
        };
        let Some(signature_type) = typed_type(&signature.result) else {
            return Ok(None);
        };
        if signature_type != result_type {
            return Ok(None);
        }
        let Ok(mut function) = typed_function_header(name, result_type.clone(), signature) else {
            return Ok(None);
        };
        let Some(parameter_register) = typed_parameter_register(emitter, own, *parameter) else {
            return Ok(None);
        };
        let mut entry = BasicBlock::new("entry");
        entry.push(IrInstruction::Return(Some(IrValue::register(
            format!("a{}", parameter_register + field_register),
            result_type,
        ))));
        function.blocks.push(entry);
        return Ok(Some(function));
    }
    if statements.len() != 2 {
        return Ok(None);
    }
    let Statement::Assign(result_local, Rvalue::Load(place)) = &statements[0] else {
        return Ok(None);
    };
    let Statement::Return(Operand::Copy(return_local)) = &statements[1] else {
        return Ok(None);
    };
    if result_local != return_local || signature.is_result_in_memory {
        return Ok(None);
    }
    let Some(result_type) = typed_type(&signature.result) else {
        return Ok(None);
    };
    // MIR booleans are stored as bytes. The established emitter loads i8 and
    // truncates to i1, while the first typed instruction family has no cast
    // instruction yet.
    if result_type == IrType::Integer(1) {
        return Ok(None);
    }

    let Operand::Copy(parameter) = place.pointer else {
        return Ok(None);
    };
    let Some(pointer_id) = own
        .signature
        .as_ref()
        .ok()
        .and_then(|signature| signature.parameters.get(parameter))
    else {
        return Ok(None);
    };
    let Ok(pointer_form) = emitter.form(*pointer_id) else {
        return Ok(None);
    };
    let Some(pointer_text) = pointer_form
        .registers()
        .filter(|types| types.len() == 1)
        .and_then(|types| types.into_iter().next())
    else {
        return Ok(None);
    };
    let Some(pointer_type) = typed_type(&pointer_text) else {
        return Ok(None);
    };
    if pointer_type != IrType::Pointer {
        return Ok(None);
    }
    let Ok(mut current) = emitter.types.resolve(place.ty, &own.scope.environment) else {
        return Ok(None);
    };
    let mut offset = 0;
    let mut unaligned = false;
    for projection in &place.projections {
        match projection {
            rattle_ir::syntax::Projection::Field(variant, index) => {
                let Ok(parts) = emitter.parts(current, *variant) else {
                    return Ok(None);
                };
                let Some((field, field_offset)) = parts.get(*index) else {
                    return Ok(None);
                };
                current = field;
                offset += field_offset;
            }
            rattle_ir::syntax::Projection::Unaligned => unaligned = true,
            _ => return Ok(None),
        }
    }
    let Some(local_type) = own
        .scope
        .locals
        .get(*result_local)
        .and_then(|type_id| type_id.clone().ok())
    else {
        return Ok(None);
    };
    if !emitter.are_same(current, local_type) || !returns(emitter, local_type) {
        return Ok(None);
    }
    let Ok(form) = emitter.form(local_type) else {
        return Ok(None);
    };
    if form
        .leaves
        .as_ref()
        .is_some_and(|leaves| leaves.iter().any(|leaf| leaf.valid != Valid::Any))
    {
        return Ok(None);
    }
    let Some(local_text) = form
        .registers()
        .and_then(|types| (types.len() == 1).then(|| types[0].clone()))
    else {
        return Ok(None);
    };
    let Some(local_type) = typed_type(&local_text) else {
        return Ok(None);
    };
    if local_type != result_type {
        return Ok(None);
    }
    let Ok(layout) = emitter.layout(current) else {
        return Ok(None);
    };
    let align = layout.align;
    let Ok(mut function) = typed_function_header(name, result_type.clone(), signature) else {
        return Ok(None);
    };
    let mut entry = BasicBlock::new("entry");
    let Some(parameter_register) = typed_parameter_register(emitter, own, parameter) else {
        return Ok(None);
    };
    let pointer = IrValue::register(format!("a{parameter_register}"), IrType::Pointer);
    let pointer = if offset == 0 {
        pointer
    } else {
        let offset = IrValue::integer(IrType::Integer(64), u128::from(offset))?;
        let result = "field_ptr";
        entry.push(IrInstruction::GetElementPtr {
            result: result.into(),
            element_type: IrType::Integer(8),
            pointer,
            indices: vec![offset],
        });
        IrValue::register(result, IrType::Pointer)
    };
    entry.push(IrInstruction::Load {
        result: "loaded".into(),
        ty: result_type.clone(),
        pointer,
        align: if unaligned { 1 } else { align },
    });
    entry.push(IrInstruction::Return(Some(IrValue::register(
        "loaded",
        result_type,
    ))));
    function.blocks.push(entry);
    Ok(Some(function))
}

fn typed_function_header(
    name: String,
    result_type: IrType,
    signature: &Signature,
) -> Result<IrFunction> {
    let parameters = signature
        .parameters
        .iter()
        .enumerate()
        .map(|(index, parameter)| {
            Some(mir2llvm_ir::Parameter {
                ty: typed_type(parameter)?,
                name: format!("a{index}"),
                attributes: Vec::new(),
            })
        })
        .collect::<Option<Vec<_>>>()
        .ok_or_else(|| "typed MIR parameter has an unsupported LLVM type".to_string())?;
    let mut function = IrFunction::new(name, result_type);
    function.linkage = mir2llvm_ir::Linkage::Internal;
    function.parameters = parameters;
    function.is_fast = true;
    function.attributes.push("#0".into());
    Ok(function)
}

/// Returns the first LLVM register occupied by a MIR parameter. MIR local
/// numbers count source locals, while LLVM flattens register-passed aggregates
/// and gives memory-passed values one pointer register. A large result pointer
/// occupies the first register before all parameters.
fn typed_parameter_register(
    emitter: &mut Emitter<'_>,
    own: &mono::MonoFunc<'_>,
    parameter: usize,
) -> Option<usize> {
    let signature = own.signature.as_ref().ok()?;
    let mut next = usize::from(emitter.form(signature.result).ok()?.registers().is_none());
    for index in 0..parameter {
        let ty = signature.parameters.get(index)?;
        let count = emitter.form(*ty).ok()?.registers().map_or(1, |it| it.len());
        next += count;
    }
    Some(next)
}

fn typed_type(text: &str) -> Option<IrType> {
    match text {
        "void" => Some(IrType::Void),
        "ptr" => Some(IrType::Pointer),
        "float" => Some(IrType::Float),
        "double" => Some(IrType::Double),
        text => text
            .strip_prefix('i')
            .and_then(|bits| bits.parse().ok())
            .and_then(|bits| IrType::integer(bits).ok()),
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
struct Contents {
    bytes: Vec<u8>,
    pointers: BTreeMap<u64, String>,
}

impl Contents {
    fn put(&mut self, at: u64, bytes: &[u8]) -> Result<()> {
        let start = at as usize;
        let place = self.bytes.get_mut(start..start + bytes.len());
        place
            .ok_or("a constant doesn't fit in its static")?
            .copy_from_slice(bytes);
        Ok(())
    }

    /// Its type, and its value.
    fn text(&self, pointer: u64) -> String {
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
            done = at + pointer as usize;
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
