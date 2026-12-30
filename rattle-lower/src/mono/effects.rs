//! What each function may do, found once from the whole program. A binding may hold what other threads wait for, such as Python's
//! GIL, across a call that never waits itself.
//!
//! A flag that is missing is a promise, and a wrong one can be a deadlock. So whatever nothing here can follow has every flag.
//!
//! Rattle proves the MIR, and not this, which only tests check.

use super::{
    CallTarget, ConstantTarget, DispatchArm, DispatchId, FuncKind, MonoFuncId, MonoProgram,
    RuntimeHook, Scope,
};
use rattle_ir::syntax::{
    Constant, Function, ImplConstant, Int, Intrinsic, Operand, Program, Rvalue, Statement, Term,
    Ty, Vector, operands,
};
use rattle_ir::types::{Result, Type};
use std::collections::BTreeSet;
use std::fmt::{self, Debug, Formatter};
use std::ops::{BitOr, BitOrAssign, Index};

/// A set of things that a function may do, itself or through what it calls.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct EffectFlags(u8);

impl EffectFlags {
    pub const NONE: EffectFlags = EffectFlags(0);
    /// It waits on a futex, wakes a thread or calls the system.
    pub const MAY_BLOCK: EffectFlags = EffectFlags(1);
    /// It allocates or frees, and an allocator may take a lock.
    pub const MAY_ALLOC: EffectFlags = EffectFlags(1 << 1);
    /// It runs code that isn't the program's: a closure of the caller's, a function of C's, or what stands in for a crate.
    pub const MAY_CALLBACK: EffectFlags = EffectFlags(1 << 2);
    /// It has a vector, or a `mul_add`, for either of which a CPU may have better instructions than each has.
    pub const USES_SIMD: EffectFlags = EffectFlags(1 << 3);
    /// Rattle proves it only for pointers of 64 bits. See [`Wide`].
    pub const NEEDS_64BIT: EffectFlags = EffectFlags(1 << 4);
    /// Nothing here bounds its steps: it has a loop, or can get back to a function that is still running.
    pub const LOOPS_OR_RECURSES: EffectFlags = EffectFlags(1 << 5);
    pub const ALL: EffectFlags = EffectFlags((1 << 6) - 1);

    /// All that code which isn't the program's can do. What is in that code isn't in the program.
    const FOREIGN: EffectFlags = EffectFlags(
        Self::MAY_BLOCK.0 | Self::MAY_ALLOC.0 | Self::MAY_CALLBACK.0 | Self::LOOPS_OR_RECURSES.0,
    );

    const NAMES: [(EffectFlags, &str); 6] = [
        (Self::MAY_BLOCK, "MAY_BLOCK"),
        (Self::MAY_ALLOC, "MAY_ALLOC"),
        (Self::MAY_CALLBACK, "MAY_CALLBACK"),
        (Self::USES_SIMD, "USES_SIMD"),
        (Self::NEEDS_64BIT, "NEEDS_64BIT"),
        (Self::LOOPS_OR_RECURSES, "LOOPS_OR_RECURSES"),
    ];

    pub fn contains(self, all: EffectFlags) -> bool {
        self.0 & all.0 == all.0
    }

    pub fn intersects(self, some: EffectFlags) -> bool {
        self.0 & some.0 != 0
    }

    /// Whether it ends in a bounded number of steps, whatever other threads do, and runs only code of the program: no loop, no call
    /// of itself again, no wait, no system call, no allocation and no callback.
    pub fn is_leaf(self) -> bool {
        !self.intersects(Self::FOREIGN)
    }
}

impl BitOr for EffectFlags {
    type Output = EffectFlags;

    fn bitor(self, other: EffectFlags) -> EffectFlags {
        EffectFlags(self.0 | other.0)
    }
}

impl BitOrAssign for EffectFlags {
    fn bitor_assign(&mut self, other: EffectFlags) {
        *self = *self | other;
    }
}

impl Debug for EffectFlags {
    fn fmt(&self, to: &mut Formatter<'_>) -> fmt::Result {
        let own = Self::NAMES.iter().filter(|it| self.contains(it.0));
        let own: Vec<&str> = own.map(|it| it.1).collect();
        match own[..] {
            [] => to.write_str("NONE"),
            _ => to.write_str(&own.join(" | ")),
        }
    }
}

/// The [`EffectFlags`] of each function of a program.
#[derive(Debug)]
pub struct EffectTable {
    functions: Vec<EffectFlags>,
    direct_simd: Vec<bool>,
}

impl Index<MonoFuncId> for EffectTable {
    type Output = EffectFlags;

    fn index(&self, id: MonoFuncId) -> &EffectFlags {
        &self.functions[id.0]
    }
}

/// What a function or a dispatch does itself, and what it calls. A dispatch has a number after those of all functions.
#[derive(Default)]
struct Node {
    flags: EffectFlags,
    calls: Vec<usize>,
}

impl EffectTable {
    /// Only vector locals, vector statements and fused multiply-adds in the function's own MIR.
    /// Unlike USES_SIMD this is neither inherited from callees nor assumed for unknown calls.
    pub fn has_direct_simd(&self, id: MonoFuncId) -> bool {
        self.direct_simd[id.0]
    }

    /// Goes once through the program, each function after all that it calls. Those that call each other share what they do.
    pub(super) fn new(program: &MonoProgram) -> EffectTable {
        let mut nodes = Vec::new();
        let mut direct_simd = Vec::with_capacity(program.functions.len());
        let wide = Wide::new(program.source);
        for it in &program.functions {
            let mut seeds = Seeds {
                program,
                wide: &wide,
                own: Node::default(),
                direct_simd: false,
            };
            match &it.kind {
                FuncKind::Body => seeds.function(it.source, &it.scope),
                // An allocator may take a lock, but it calls nothing of ours.
                FuncKind::Heap(_) => seeds.own.flags = EffectFlags::MAY_ALLOC,
                // A constant is all that a backend gives for one.
                FuncKind::Hook(RuntimeHook::HasKept | RuntimeHook::SkipValid) => {}
                FuncKind::StandIn(_)
                | FuncKind::ForeignImport { .. }
                | FuncKind::RustShim(_)
                | FuncKind::Declared
                | FuncKind::ModelOnly(_)
                | FuncKind::Refused(_) => seeds.own.flags = EffectFlags::ALL,
            }
            if seeds.direct_simd {
                seeds.own.flags |= EffectFlags::USES_SIMD;
            }
            direct_simd.push(seeds.direct_simd);
            nodes.push(seeds.own);
        }
        for it in &program.dispatches {
            // The table may be one of the caller's.
            let mut own = Node {
                flags: EffectFlags::FOREIGN,
                calls: Vec::new(),
            };
            match &it.arms {
                Ok(arms) => own.calls.extend(arms.iter().filter_map(|it| match it.1 {
                    DispatchArm::Function(it) => Some(it.0),
                    DispatchArm::Constant(_) => None,
                })),
                Err(_) => own.flags = EffectFlags::ALL,
            }
            nodes.push(own);
        }
        let mut functions = settle(&nodes);
        functions.truncate(program.functions.len());
        EffectTable {
            functions,
            direct_simd,
        }
    }
}

/// The flags of each node with those of all that it reaches, by Tarjan's algorithm. It has a stack of its own, as a chain of calls
/// can be longer than ours.
fn settle(nodes: &[Node]) -> Vec<EffectFlags> {
    let mut flags: Vec<EffectFlags> = nodes.iter().map(|it| it.flags).collect();
    // When each was first seen, from 1 on, and the first that it gets back to. One that is done is in no later cycle.
    let mut order = vec![0; nodes.len()];
    let mut lowest = vec![0; nodes.len()];
    let mut is_done = vec![false; nodes.len()];
    let mut seen = 0;
    let mut cycle = Vec::new();
    for start in 0..nodes.len() {
        if order[start] != 0 {
            continue;
        }
        let mut open = vec![(start, 0)];
        while let Some(&(node, next)) = open.last() {
            if next == 0 {
                seen += 1;
                (order[node], lowest[node]) = (seen, seen);
                cycle.push(node);
            }
            if let Some(&called) = nodes[node].calls.get(next) {
                if let Some(it) = open.last_mut() {
                    it.1 += 1;
                }
                if order[called] == 0 {
                    open.push((called, 0));
                } else if !is_done[called] {
                    lowest[node] = lowest[node].min(order[called]);
                }
                continue;
            }
            open.pop();
            if let Some(&(caller, _)) = open.last() {
                lowest[caller] = lowest[caller].min(lowest[node]);
            }
            if lowest[node] != order[node] {
                continue;
            }
            let at = cycle.iter().rposition(|it| *it == node).unwrap_or(0);
            let own = cycle.split_off(at);
            let mut all = EffectFlags::NONE;
            for &it in &own {
                is_done[it] = true;
                all |= flags[it];
                for &called in &nodes[it].calls {
                    all |= flags[called];
                }
            }
            if own.len() > 1 || nodes[node].calls.contains(&node) {
                all |= EffectFlags::LOOPS_OR_RECURSES;
            }
            for it in own {
                flags[it] = all;
            }
        }
    }
    flags
}

struct Seeds<'t, 'p> {
    program: &'t MonoProgram<'p>,
    wide: &'t Wide<'p>,
    own: Node,
    direct_simd: bool,
}

impl Seeds<'_, '_> {
    fn function(&mut self, source: &Function, scope: &Scope) {
        let Ok(body) = &source.body else {
            self.own.flags = EffectFlags::ALL;
            return;
        };
        if scope.check_terms().is_err() {
            self.own.flags = EffectFlags::ALL;
            return;
        }
        let types = &self.program.types;
        let is_vector = |it: &Result<_>| match it {
            Ok(it) => matches!(types.get(*it), Type::Simd(..)),
            Err(_) => false,
        };
        if scope.locals.iter().any(is_vector) {
            self.direct_simd = true;
        }
        let kind = |ty: Ty| {
            let own = types.resolve(ty, &scope.environment);
            own.ok().map(|it| types.get(it).clone())
        };
        if has_wide(source, kind) || self.wide.reaches(mentions(source)) {
            self.own.flags |= EffectFlags::NEEDS_64BIT;
        }
        self.statements(body, Some(scope));
    }

    fn call(&mut self, target: Result<CallTarget>) {
        match target {
            Ok(CallTarget::Direct(it)) => self.own.calls.push(it.0),
            Ok(CallTarget::Dispatch(DispatchId(it))) => {
                self.own.calls.push(self.program.functions.len() + it);
            }
            Ok(CallTarget::Indirect) | Err(_) => self.own.flags = EffectFlags::ALL,
        }
    }

    fn constant(&mut self, target: ConstantTarget) {
        match target {
            ConstantTarget::Number(_) => {}
            ConstantTarget::Static(id) => {
                let own = Named::Static(self.program[id].path);
                if self.wide.reaches(vec![own]) {
                    self.own.flags |= EffectFlags::NEEDS_64BIT;
                }
            }
            ConstantTarget::Dispatch(id) => {
                for (_, it) in self.program[id].arms.iter().flatten() {
                    if let DispatchArm::Constant(it) = *it {
                        self.constant(it);
                    }
                }
            }
        }
    }

    /// Without a scope, no table in the program gets there, and one of the caller's may.
    fn statements(&mut self, statements: &[Statement], scope: Option<&Scope>) {
        for it in statements {
            self.statement(it, scope);
        }
    }

    fn statement(&mut self, statement: &Statement, scope: Option<&Scope>) {
        match statement {
            Statement::Assign(_, rvalue) => self.rvalue(rvalue),
            Statement::Vector(_, vector) => {
                self.direct_simd = true;
                if let Vector::EachLane(it) | Vector::AllOnesIf(it) = vector {
                    self.rvalue(it);
                }
            }
            // Nothing runs a call that nothing leads to.
            Statement::Call(_, callee, _) => match scope {
                Some(it) if !it.has_call(callee) => {}
                Some(it) => self.call(it.call(callee)),
                None => self.own.flags = EffectFlags::ALL,
            },
            Statement::Loop(body) => {
                self.own.flags |= EffectFlags::LOOPS_OR_RECURSES;
                self.statements(body, scope);
            }
            Statement::Storage(_, _, body) | Statement::Block(body) => {
                self.statements(body, scope);
            }
            Statement::WithWitness(opened) => {
                // For a table of the caller's.
                self.statements(&opened.body, None);
                match scope.map(|it| it.arms(opened)) {
                    // Only a table of the caller's gets past it, so the program has nothing of what comes next.
                    Some(Ok([])) => self.own.flags = EffectFlags::ALL,
                    Some(Ok(arms)) => {
                        for it in arms {
                            self.statements(&opened.body, Some(&it.scope));
                        }
                    }
                    Some(Err(_)) => self.own.flags = EffectFlags::ALL,
                    None => {}
                }
            }
            Statement::Cond(_, on_true, on_false) => {
                self.statements(on_true, scope);
                self.statements(on_false, scope);
            }
            Statement::Switch(_, arms, otherwise) => {
                arms.iter().for_each(|it| self.statements(&it.1, scope));
                self.statements(otherwise, scope);
            }
            // The source may name only a parameter, and here it is known. Whoever makes a table of its own names that one's.
            Statement::ReadConstant(..) => {
                if let Some(Ok(it)) = scope.map(|it| it.constant(statement)) {
                    self.constant(it);
                }
            }
            // Each copies no more than a value or a slice that the caller has.
            Statement::Store(..)
            | Statement::Bulk(..)
            | Statement::Exit(_)
            | Statement::Return(_)
            | Statement::Abort
            | Statement::Unreachable => {}
        }
    }

    /// It names all that there is, so that a new one doesn't compile until someone says here what it does.
    fn rvalue(&mut self, rvalue: &Rvalue) {
        let intrinsic = match rvalue {
            Rvalue::Intrinsic(it, ..) => it,
            // One instruction with FMA, and a call of a function without.
            Rvalue::MulAdd(..) => {
                self.direct_simd = true;
                return;
            }
            _ => return,
        };
        self.own.flags |= match intrinsic {
            Intrinsic::Wait | Intrinsic::Wake | Intrinsic::SystemCall(_) => EffectFlags::MAY_BLOCK,
            // Only the hosted backend supplies these. A library binding cannot make promises
            // about the allocator or the thread entry supplied by another runtime.
            Intrinsic::MapPages
            | Intrinsic::RemapPages
            | Intrinsic::UnmapPages
            | Intrinsic::Spawn => EffectFlags::FOREIGN,
            Intrinsic::OverflowingAdd
            | Intrinsic::OverflowingSub
            | Intrinsic::OverflowingMul
            | Intrinsic::WideningMul
            | Intrinsic::WideningCarrylessMul
            | Intrinsic::FunnelShl
            | Intrinsic::FunnelShr
            | Intrinsic::Select
            | Intrinsic::Repeat
            | Intrinsic::BlackBox
            | Intrinsic::Transmute
            | Intrinsic::Prefetch
            | Intrinsic::SpinLoop
            | Intrinsic::Offset
            | Intrinsic::Distance
            | Intrinsic::Addr
            | Intrinsic::WithAddr
            | Intrinsic::ExposeProvenance
            | Intrinsic::WithExposedProvenance
            | Intrinsic::AtomicLoad(_)
            | Intrinsic::AtomicStore(_)
            | Intrinsic::Swap(_)
            | Intrinsic::CompareExchange(_)
            | Intrinsic::Fetch(..)
            | Intrinsic::Fence => EffectFlags::NONE,
        };
    }
}

/// Which functions Rattle proves only for pointers of 64 bits. Each has one of these:
///
/// - a `usize` or `isize` constant, an `isize` that a `switch` looks for or a const argument that a word of 32 bits can't hold as
///   it stands
/// - an atomic of 64 bits
/// - a static with a negative `isize`, also through a type, an `impl` or another static that its MIR names
///
/// It takes the MIR as it is written, with no generic argument filled in, as Rattle's own compiler does.
#[derive(Debug)]
pub struct Wide<'p> {
    program: &'p Program,
    /// The statics that have a negative `isize` themselves.
    negative: BTreeSet<&'p str>,
}

/// Something that MIR names and that can lead to a static.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Named<'p> {
    Type(&'p str),
    Impl(&'p str),
    Static(&'p str),
}

impl<'p> Wide<'p> {
    pub fn new(program: &'p Program) -> Wide<'p> {
        let statics = program.statics.iter();
        let negative = statics.filter(|it| has_negative(&it.1.initial));
        Wide {
            program,
            negative: negative.map(|it| it.0.as_str()).collect(),
        }
    }

    pub fn needs_64_bits(&self, function: &Function) -> bool {
        has_wide(function, |ty| ty.known().ok()) || self.reaches(mentions(function))
    }

    /// Whether one of these leads to a static with a negative `isize`.
    fn reaches<'t>(&'t self, mut open: Vec<Named<'t>>) -> bool {
        if self.negative.is_empty() {
            return false;
        }
        let mut seen = BTreeSet::new();
        while let Some(it) = open.pop() {
            if !seen.insert(it) {
                continue;
            }
            match it {
                Named::Type(path) => {
                    if let Some(it) = self.program.definitions.get(path) {
                        open.extend(in_terms(&it.generics.terms));
                    }
                }
                Named::Impl(path) => {
                    if let Some(it) = self.program.impls.get(path) {
                        open.extend(in_terms(&it.generics.terms));
                        open.extend(it.constants.iter().filter_map(|it| match it {
                            ImplConstant::Static(it) => Some(Named::Static(it)),
                            ImplConstant::Forwarded(..) | ImplConstant::Parameter(_) => None,
                        }));
                    }
                }
                Named::Static(path) => {
                    if self.negative.contains(path) {
                        return true;
                    }
                    if let Some(it) = self.program.statics.get(path) {
                        open.extend(in_terms(&it.terms));
                        in_constant(&it.initial, &mut open);
                    }
                }
            }
        }
        false
    }
}

fn in_terms(terms: &[Term]) -> impl Iterator<Item = Named<'_>> {
    terms.iter().filter_map(|it| match it {
        Term::Named(it, _) => Some(Named::Type(it)),
        Term::Impl(it, _) => Some(Named::Impl(it)),
        _ => None,
    })
}

fn in_constant<'t>(constant: &'t Constant, found: &mut Vec<Named<'t>>) {
    match constant {
        Constant::Static(it, _) => found.push(Named::Static(it)),
        Constant::Aggregate(_, _, fields) => fields.iter().for_each(|it| in_constant(it, found)),
        Constant::Repeat(_, _, it) => in_constant(it, found),
        Constant::Scalar(..)
        | Constant::Bytes(..)
        | Constant::Function(..)
        | Constant::Table(_) => {}
    }
}

fn has_negative(constant: &Constant) -> bool {
    match constant {
        Constant::Scalar(bits, ty) => matches!(ty.known(), Ok(Type::Isize)) && *bits >= 1 << 63,
        Constant::Aggregate(_, _, fields) => fields.iter().any(has_negative),
        Constant::Repeat(_, _, it) => has_negative(it),
        // Its elements are bytes.
        Constant::Bytes(..)
        | Constant::Function(..)
        | Constant::Table(_)
        | Constant::Static(..) => false,
    }
}

/// What a function's own MIR names.
fn mentions(function: &Function) -> Vec<Named<'_>> {
    let mut found: Vec<Named> = in_terms(&function.generics.terms).collect();
    let Ok(body) = &function.body else {
        return found;
    };
    let mut open: Vec<&[Statement]> = vec![body];
    while let Some(body) = open.pop() {
        for statement in body {
            open.extend(rattle_ir::marks::bodies(statement));
            match statement {
                Statement::Assign(_, Rvalue::StaticPointer(it)) => found.push(Named::Static(it)),
                Statement::WithWitness(it) => found.extend(in_terms(&it.terms)),
                _ => {}
            }
        }
    }
    found
}

/// Whether its own MIR has something that is too wide, where `kind` says what a type is, or `None` if nobody knows.
fn has_wide(function: &Function, kind: impl Fn(Ty) -> Option<Type>) -> bool {
    let Ok(body) = &function.body else {
        return false;
    };
    let mut terms = function.generics.terms.iter();
    let mut is_wide = terms.any(|it| matches!(it, Term::Const(it) if *it >= 1 << 32));
    rattle_ir::marks::walk(body, &mut |statement| {
        for it in operands(statement) {
            if let Operand::Constant(bits, ty) = *it {
                is_wide |= match kind(ty) {
                    Some(Type::Usize) => bits >= 1 << 32,
                    // A negative one is stored as a word, so its upper half isn't zero.
                    Some(Type::Isize) => bits >= 1 << 31,
                    _ => false,
                };
            }
        }
        if let Statement::Switch(Operand::Copy(local), arms, _) = statement
            && let Some(Type::Isize) = function.locals.get(*local).and_then(|it| kind(*it))
        {
            is_wide |= arms.iter().flat_map(|it| &it.0).any(|it| *it >= 1 << 31);
        }
        if let Statement::Assign(_, Rvalue::Intrinsic(it, types, _)) = statement {
            let is_atomic = matches!(
                it,
                Intrinsic::AtomicLoad(_)
                    | Intrinsic::AtomicStore(_)
                    | Intrinsic::Swap(_)
                    | Intrinsic::CompareExchange(_)
                    | Intrinsic::Fetch(..)
            );
            let is_long = |it: &Ty| matches!(kind(*it), Some(Type::Int(Int::U64 | Int::I64)));
            is_wide |= is_atomic && types.iter().any(is_long);
        }
    });
    is_wide
}

#[cfg(test)]
mod test;
