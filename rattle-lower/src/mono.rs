//! A whole program with nothing generic left, which every backend can read and none can change.
//!
//! [`lower`] starts from some entries and follows all that they reach. The whole program is known, so a call through a `dyn` is
//! one of the functions that its tables lead to, and [`LoweredUnit`] lists them all. A backend writes each item once.
//!
//! Lowering refuses nothing itself. What it can't follow is an error at the call, constant or type that has it, so a backend
//! refuses it only if it gets there, and [`effects`] takes it for the worst.
//!
//! Only tests check this. Rattle's proof ends at the MIR.

pub mod effects;
mod lower;
mod table;

use crate::export::ExportSchema;
use effects::EffectTable;
use rattle_ir::arms::Instance;
use rattle_ir::interface::declared;
use rattle_ir::syntax::{Callee, Function, Opened, Program, Statement};
use rattle_ir::types::{Environment, HEAP, Id, Result};
use std::collections::HashMap;
use std::ops::Index;

pub use lower::lower;
pub use table::{COUNTED, INNER, LayoutTable, Primitives, TypeTable};

/// A type, a number or a witness of the program, by its number in the [`TypeTable`].
pub type MonoTypeId = Id;

macro_rules! numbered {
    ($($(#[$doc:meta])* $name:ident,)*) => {$(
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $name(pub(crate) usize);

        impl $name {
            pub fn index(self) -> usize {
                self.0
            }
        }
    )*};
}

numbered! {
    /// A function with its generic arguments.
    MonoFuncId,
    /// A witness whose table something takes the address of.
    VTableId,
    /// What a call through a table, or a constant in one, can be.
    DispatchId,
    StaticId,
    ThreadLocalId,
}

/// What a backend puts in the place of some functions, and what to lower beside the exports.
#[derive(Clone, Copy, Debug, Default)]
pub struct Request<'t> {
    /// More functions to start from, after the exports.
    pub entries: &'t [Instance],
    /// The functions that the backend writes itself.
    pub hooks: &'t [RuntimeHook],
    /// Whether a function that a crate only declares runs the program's own definition, which may be a model.
    pub runs_models: bool,
}

/// A program and all that is known of it.
#[derive(Debug)]
pub struct LoweredUnit<'p> {
    pub program: MonoProgram<'p>,
    pub layouts: LayoutTable,
    pub effects: EffectTable,
    pub exports: ExportSchema<'p>,
}

/// The functions, tables and statics that the entries reach. Each number is that of the first request for the item.
#[derive(Debug)]
pub struct MonoProgram<'p> {
    pub source: &'p Program,
    pub types: TypeTable,
    pub(crate) functions: Vec<MonoFunc<'p>>,
    pub(crate) dispatches: Vec<MonoDispatch>,
    pub(crate) statics: Vec<MonoStatic<'p>>,
    pub(crate) thread_locals: Vec<MonoStatic<'p>>,
    pub(crate) tables: Vec<VTable>,
    /// Everything that can be asked for by name, or why there is none.
    pub(crate) known: HashMap<Instance, Result<MonoFuncId>>,
    pub(crate) table_ids: HashMap<Id, Result<VTableId>>,
    /// All items, in the order in which something first reached them.
    pub items: Vec<Item>,
    /// `is_same` compares tables, which is wrong if two are for types that Rattle takes for one. This is the error if so.
    pub compares: Result<()>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Item {
    Function(MonoFuncId),
    Dispatch(DispatchId),
    Static(StaticId),
    ThreadLocal(ThreadLocalId),
}

/// How a backend gets the body of a function.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FuncKind {
    /// From its MIR.
    Body,
    /// Rattle's own heap, whose place the target's allocator takes.
    Heap(HeapOp),
    /// From the backend's runtime.
    Hook(RuntimeHook),
    /// From another crate or language, in the place of this Rattle crate.
    StandIn(String),
    /// From C, by this path in the crate's interface and this name.
    ForeignImport { path: String, symbol: String },
    /// From nowhere: a crate only declares it, and nothing gives it a name in C.
    Declared,
    /// From nowhere, for this reason.
    Refused(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeapOp {
    Allocate,
    AllocateZeroed,
    Reallocate,
    Deallocate,
}

impl HeapOp {
    pub fn read(name: &str) -> Option<HeapOp> {
        Some(match name {
            "allocate" => HeapOp::Allocate,
            "allocate_zeroed" => HeapOp::AllocateZeroed,
            "reallocate" => HeapOp::Reallocate,
            "deallocate" => HeapOp::Deallocate,
            _ => return None,
        })
    }

    pub fn name(self) -> &'static str {
        match self {
            HeapOp::Allocate => "allocate",
            HeapOp::AllocateZeroed => "allocate_zeroed",
            HeapOp::Reallocate => "reallocate",
            HeapOp::Deallocate => "deallocate",
        }
    }
}

/// A function of Rattle's library that a backend can answer without its MIR.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuntimeHook {
    /// Whether Rattle's own heap keeps a freed block of this size. It is only a hint, whose contract allows any answer.
    HasKept,
    /// A number of bytes from the start that are UTF-8, which it finds with vectors. Its contract asks for no more than that, so
    /// 0 is always right, and its caller then goes on without vectors.
    SkipValid,
}

impl RuntimeHook {
    pub fn path(self) -> &'static str {
        match self {
            RuntimeHook::HasKept => "heap::alloc::kept::has",
            RuntimeHook::SkipValid => "core::str::utf8::automaton::skip_valid",
        }
    }
}

/// The types of a function's parameters and of its result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MonoSignature {
    pub parameters: Vec<Id>,
    pub result: Id,
}

#[derive(Debug)]
pub struct MonoFunc<'p> {
    pub path: &'p str,
    pub arguments: Vec<Id>,
    pub source: &'p Function,
    pub kind: FuncKind,
    pub signature: Result<MonoSignature>,
    /// Empty but for [`FuncKind::Body`].
    pub scope: Scope,
}

/// What the generic parts of a body are, where these terms and locals are known.
///
/// Its keys are the addresses of parts of the MIR, as those of [`rattle_ir::marks`] are, so only the parts of the program itself have
/// anything here, and a copy of one has nothing.
#[derive(Clone, Debug, Default)]
pub struct Scope {
    pub environment: Environment,
    /// The type of each local, with those of the scopes around this one first.
    pub locals: Vec<Result<Id>>,
    pub(crate) calls: HashMap<*const Callee, Result<CallTarget>>,
    pub(crate) constants: HashMap<*const Statement, Result<ConstantTarget>>,
    pub(crate) opened: HashMap<*const Opened, Result<Vec<Arm>>>,
}

/// A table that a `with_witness` can open, and its body for that.
#[derive(Clone, Debug)]
pub struct Arm {
    pub table: VTableId,
    pub scope: Scope,
}

/// What a call runs, or a function pointer leads to. What the function itself is, its [`FuncKind`] says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CallTarget {
    Direct(MonoFuncId),
    /// The function that a table has. For a function pointer, the dispatch gives that.
    Dispatch(DispatchId),
    /// Any function, by its address.
    Indirect,
}

/// Where a witness's constant is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConstantTarget {
    /// A `usize`.
    Number(u64),
    Static(StaticId),
    /// The table has it.
    Dispatch(DispatchId),
}

/// What a pointer to a table is for. The code tells the tables apart at run time.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Purpose {
    Call(Method),
    Pointer(Method),
    /// By its index, and of this type.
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

#[derive(Debug)]
pub struct MonoDispatch {
    pub dispatch: Dispatch,
    /// What each table that can be there leads to.
    pub arms: Result<Vec<(VTableId, DispatchArm)>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DispatchArm {
    Function(MonoFuncId),
    Constant(ConstantTarget),
}

/// A witness that has a table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VTable {
    pub witness: Id,
    /// The type that it is for, whose size and alignment the table has.
    pub ty: Id,
}

#[derive(Debug)]
pub struct MonoStatic<'p> {
    pub path: &'p str,
    pub environment: Environment,
    pub ty: Result<Id>,
}

macro_rules! indexed {
    ($($id:ident, $field:ident, $item:ty;)*) => {$(
        impl<'p> Index<$id> for MonoProgram<'p> {
            type Output = $item;

            fn index(&self, id: $id) -> &$item {
                &self.$field[id.0]
            }
        }
    )*};
}

indexed! {
    MonoFuncId, functions, MonoFunc<'p>;
    DispatchId, dispatches, MonoDispatch;
    StaticId, statics, MonoStatic<'p>;
    ThreadLocalId, thread_locals, MonoStatic<'p>;
    VTableId, tables, VTable;
}

impl<'p> MonoProgram<'p> {
    pub fn functions(&self) -> impl Iterator<Item = (MonoFuncId, &MonoFunc<'p>)> {
        let all = self.functions.iter().enumerate();
        all.map(|(at, it)| (MonoFuncId(at), it))
    }

    pub fn tables(&self) -> impl Iterator<Item = (VTableId, &VTable)> {
        let all = self.tables.iter().enumerate();
        all.map(|(at, it)| (VTableId(at), it))
    }

    /// A function that an entry, a call or a static asked for. Without one it says why.
    pub fn function(&self, path: &str, arguments: &[Id]) -> Result<MonoFuncId> {
        match self.known.get(&(path.to_string(), arguments.to_vec())) {
            Some(it) => it.clone(),
            None => {
                self.source.function(path)?;
                Err(format!("nothing that was lowered asks for {path}"))
            }
        }
    }

    /// The table of a witness.
    pub fn table(&self, witness: Id) -> Result<VTableId> {
        let own = self.table_ids.get(&witness).cloned();
        own.unwrap_or_else(|| Err("nothing that was lowered asks for this table".into()))
    }

    pub fn static_id(&self, path: &str) -> Result<StaticId> {
        let own = self.statics.iter().position(|it| it.path == path);
        match own {
            Some(it) => Ok(StaticId(it)),
            None => Err(no_static(self.source, path)),
        }
    }

    pub fn thread_local_id(&self, path: &str) -> Result<ThreadLocalId> {
        let own = self.thread_locals.iter().position(|it| it.path == path);
        let own = own.ok_or(format!("the thread local {path} isn't in the input"))?;
        Ok(ThreadLocalId(own))
    }

    /// Whether these are the same types. A pointer that isn't null is a pointer, and Rattle takes `usize` for `u64`.
    pub fn are_same(&self, left: &[Id], right: &[Id]) -> bool {
        self.types.are_same(left, right)
    }
}

fn no_static(program: &Program, path: &str) -> String {
    if program.statics.contains_key(path) {
        return format!("nothing that was lowered asks for the static {path}");
    }
    // An item of Rattle's runtime, such as its arguments, is in no crate, so it has only a number.
    match path.starts_with('#') {
        true => "no translation for a static of Rattle's runtime".into(),
        false => format!("the static {path} isn't in the input"),
    }
}

/// Whether a crate of ours only declares this function, and the program defines it. In the standard library it is the allocator.
fn is_declared(path: &str) -> bool {
    let name = path.rsplit("::").next().unwrap_or(path);
    name.starts_with("extern-") && !path.starts_with("global::")
}

/// The one place that says where each function comes from.
fn kind_of(path: &str, request: &Request, exports: &ExportSchema) -> FuncKind {
    if let Some(operation) = path.strip_prefix(HEAP) {
        return match HeapOp::read(operation) {
            Some(it) => FuncKind::Heap(it),
            None => FuncKind::Refused(format!("no translation for the allocator's `{operation}`")),
        };
    }
    if let Some(it) = request.hooks.iter().find(|it| it.path() == path) {
        return FuncKind::Hook(*it);
    }
    let mut imports = exports.binding.iter().flat_map(|it| &it.imports);
    let import = imports.find(|(own, _)| declared(own) == path);
    if let Some((path, symbol)) = import {
        return FuncKind::ForeignImport {
            path: path.clone(),
            symbol: symbol.clone(),
        };
    }
    if is_declared(path) && !request.runs_models {
        return FuncKind::Declared;
    }
    let of = path.split("::").next().unwrap_or_default();
    match exports.stand_ins.iter().any(|it| it == of) {
        true => FuncKind::StandIn(of.into()),
        false => FuncKind::Body,
    }
}

impl Scope {
    /// What a call or a function pointer in this body leads to.
    pub fn call(&self, callee: &Callee) -> Result<CallTarget> {
        let own = self.calls.get(&std::ptr::from_ref(callee)).cloned();
        own.unwrap_or_else(|| Err("a call that nothing gets to".into()))
    }

    fn has_call(&self, callee: &Callee) -> bool {
        self.calls.contains_key(&std::ptr::from_ref(callee))
    }

    /// Where the constant is that a [`Statement::ReadConstant`] loads.
    pub fn constant(&self, statement: &Statement) -> Result<ConstantTarget> {
        let own = self.constants.get(&std::ptr::from_ref(statement)).cloned();
        own.unwrap_or_else(|| Err("a constant that nothing gets to".into()))
    }

    /// The tables that a `with_witness` can open.
    pub fn arms(&self, opened: &Opened) -> Result<&[Arm]> {
        match self.opened.get(&std::ptr::from_ref(opened)) {
            Some(Ok(it)) => Ok(it),
            Some(Err(error)) => Err(error.clone()),
            None => Err("a `with_witness` that nothing gets to".into()),
        }
    }

    /// Fails if a term has no value. Rattle aborts on entry there, and the program is refused instead.
    pub fn check_terms(&self) -> Result<()> {
        for (index, term) in self.environment.iter().enumerate() {
            if let Err(error) = term {
                return Err(format!("the term t{index} has no value: {error}"));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod test;
