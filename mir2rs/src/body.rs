//! Writes a function's body as Rust. `logic/semantics/denotation/src` in Rattle says what each statement does.

use crate::emit::{Emitter, number};
use crate::fuse::{Argument, Fused, Reader, Steps};
use crate::ops::{self, Scalar};
use crate::syntax::*;
use crate::types::{Id, Result, Type, lookup};
use rattle_ir::marks;
use rattle_lower::mono::{self, CallTarget, ConstantTarget, MonoFunc};
use std::collections::{BTreeSet, HashMap};
use std::fmt::Write;

/// What an `exit` can leave or go round.
struct Scope {
    is_loop: bool,
    label: usize,
    /// How many locals there are around it. A witness's own end inside, and the next witness's have the same numbers.
    locals: usize,
    /// What has a value at every `exit` that leaves it.
    exits: Assigned,
}

/// The locals that have a value on every way to here, or `None` if there is no way.
type Assigned = Option<BTreeSet<usize>>;

/// Where two ways join.
fn join(left: Assigned, right: Assigned) -> Assigned {
    match (left, right) {
        (Some(left), Some(right)) => Some(left.intersection(&right).copied().collect()),
        (left, right) => left.or(right),
    }
}

struct Body<'e, 't, 'p> {
    emitter: &'e mut Emitter<'t, 'p>,
    mono: &'t mono::Scope,
    lines: Vec<Option<usize>>,
    locals: Vec<Id>,
    result: Id,
    scopes: Vec<Scope>,
    labels: usize,
    used: BTreeSet<usize>,
    assigned: Assigned,
    /// The locals that something may read before they have a value. Only these start as zeros. rustc refuses to build
    /// a function where this lacks one.
    read_early: BTreeSet<usize>,
    text: String,
    depth: usize,
    /// Within `each_lane`, how many lanes there are. A vector then stands for its lane `i`.
    lanes: Option<u64>,
    /// What gave the locals here their values.
    steps: Steps,
    /// Vector locals that are known to contain one scalar in every lane.
    splats: HashMap<usize, Argument>,
    numbers: HashMap<*const Statement, usize>,
    /// The number of the one that it writes.
    statement: Option<usize>,
}

/// Tests the top bit of an integer lane.
const TOP_BIT: &str = "it.leading_zeros() == 0";

/// What `simd.rs` calls an operator that has no way to fail.
fn register_op(op: Binary) -> Option<&'static str> {
    Some(match op {
        Binary::Add(Mode::Wrapping | Mode::AnyNan) => "Add",
        Binary::Sub(Mode::Wrapping | Mode::AnyNan) => "Sub",
        Binary::Mul(Mode::Wrapping | Mode::AnyNan) => "Mul",
        Binary::Div(Mode::AnyNan) => "Div",
        Binary::Add(Mode::Saturating) => "SaturatingAdd",
        Binary::Sub(Mode::Saturating) => "SaturatingSub",
        Binary::Min => "Min",
        Binary::Max => "Max",
        Binary::BitAnd => "And",
        Binary::BitOr => "Or",
        Binary::BitXor => "Xor",
        _ => return None,
    })
}

/// Whether an operator on integers gives the same for its operands in any order.
fn has_any_order(op: Binary) -> bool {
    matches!(
        op,
        Binary::Add(Mode::Wrapping)
            | Binary::Mul(Mode::Wrapping)
            | Binary::Min
            | Binary::Max
            | Binary::BitAnd
            | Binary::BitOr
            | Binary::BitXor
    )
}

/// A place in memory.
struct Address {
    pointer: String,
    ty: Id,
    inside_non_zero: bool,
    is_unaligned: bool,
}

pub fn text<'t, 'p>(
    emitter: &mut Emitter<'t, 'p>,
    name: &str,
    own: &'t MonoFunc<'p>,
) -> Result<(String, Vec<Option<usize>>)> {
    let function = own.source;
    let statements = function.body.as_ref().map_err(Clone::clone)?;
    let result = own.signature.as_ref().map_err(Clone::clone)?.result;
    let mut body = Body {
        emitter,
        mono: &own.scope,
        lines: Vec::new(),
        locals: Vec::new(),
        result,
        scopes: Vec::new(),
        labels: 0,
        used: BTreeSet::new(),
        assigned: Some((0..function.parameters).collect()),
        read_early: BTreeSet::new(),
        text: String::new(),
        depth: 1,
        lanes: None,
        steps: Steps::default(),
        splats: HashMap::new(),
        numbers: marks::numbers(statements),
        statement: None,
    };
    body.emitter.layouts(result)?;
    body.add_locals()?;
    let mut parameters = Vec::new();
    for index in 0..function.parameters {
        let ty = body.emitter.ty(body.locals[index])?;
        parameters.push(format!("mut _{index}: {ty}"));
    }
    body.statements(statements)?;
    // Rattle proved that every way through the body returns.
    if !ends(statements) {
        body.line("rt::unreachable()");
    }
    let declarations = body.declarations(function.parameters..function.locals.len())?;
    let result = body.emitter.ty(result)?;
    let mut lines = vec![None; 1 + declarations.lines().count()];
    lines.append(&mut body.lines);
    lines.push(None);
    Ok((
        format!(
            "pub unsafe fn {name}({}) -> {result} {{\n{declarations}{}}}\n",
            parameters.join(", "),
            body.text
        ),
        lines,
    ))
}

fn ends(statements: &[Statement]) -> bool {
    matches!(
        statements.last(),
        Some(Statement::Return(_) | Statement::Abort | Statement::Unreachable | Statement::Exit(_))
    )
}

/// Locals that any statement in this tree writes, including statements in nested control flow.
fn written_locals(statements: &[Statement]) -> BTreeSet<usize> {
    let mut written = BTreeSet::new();
    fn visit(statements: &[Statement], written: &mut BTreeSet<usize>) {
        for statement in statements {
            match statement {
                Statement::Assign(local, _)
                | Statement::Bulk(local, ..)
                | Statement::Vector(local, _)
                | Statement::Call(local, ..)
                | Statement::ReadConstant(local, ..) => {
                    written.insert(*local);
                }
                Statement::Storage(local, _, body) => {
                    written.insert(*local);
                    visit(body, written);
                }
                Statement::WithWitness(opened) => visit(&opened.body, written),
                Statement::Cond(_, on_true, on_false) => {
                    visit(on_true, written);
                    visit(on_false, written);
                }
                Statement::Switch(_, arms, otherwise) => {
                    for (_, body) in arms {
                        visit(body, written);
                    }
                    visit(otherwise, written);
                }
                Statement::Block(body) | Statement::Loop(body) => visit(body, written),
                Statement::Store(..)
                | Statement::Exit(_)
                | Statement::Return(_)
                | Statement::Abort
                | Statement::Unreachable => {}
            }
        }
    }
    visit(statements, &mut written);
    written
}

impl Body<'_, '_, '_> {
    /// Rattle aborts on entry if a term has no value or a local no layout. We refuse the program instead.
    fn add_locals(&mut self) -> Result<()> {
        for ty in &self.mono.locals[self.locals.len()..] {
            let ty = ty.clone()?;
            self.emitter.layouts(ty)?;
            self.locals.push(ty);
        }
        Ok(())
    }

    fn declarations(&mut self, locals: std::ops::Range<usize>) -> Result<String> {
        let mut text = String::new();
        for index in locals {
            if self.used.remove(&index) {
                let ty = self.emitter.ty(self.locals[index])?;
                let indent = "    ".repeat(self.depth);
                let initial = match self.read_early.remove(&index) {
                    true => " = rt::zeroed()",
                    false => "",
                };
                let _ = writeln!(text, "{indent}let mut _{index}: {ty}{initial};");
            }
        }
        Ok(text)
    }

    fn line(&mut self, text: &str) {
        self.lines.push(self.statement);
        self.lines.extend(text.matches('\n').map(|_| None));
        self.text += &"    ".repeat(self.depth);
        self.text += text;
        self.text += "\n";
    }

    fn inner(&mut self, statements: &[Statement]) -> Result<()> {
        self.depth += 1;
        // Another branch may have come before this one in the text, but not as it runs.
        self.steps.clear();
        let outer_splats = self.splats.clone();
        let written = written_locals(statements);
        self.invalidate_splats(&written);
        self.statements(statements)?;
        self.depth -= 1;
        // A branch or a block may not run, so values discovered only inside it cannot be assumed afterwards. A loop uses
        // `inner_loop` below when an outer, loop-hoisted splat is deliberately useful inside its body.
        self.invalidate_splats(&written);
        self.splats
            .retain(|local, source| outer_splats.get(local) == Some(source));
        Ok(())
    }

    fn inner_loop(&mut self, statements: &[Statement]) -> Result<()> {
        self.depth += 1;
        self.steps.clear();
        let written = written_locals(statements);
        self.invalidate_splats(&written);
        self.statements(statements)?;
        self.depth -= 1;
        self.invalidate_splats(&written);
        Ok(())
    }

    fn invalidate_splats(&mut self, written: &BTreeSet<usize>) {
        self.splats.retain(|local, splat| {
            !written.contains(local)
                && !matches!(splat, Argument::Local(source) if written.contains(source))
        });
    }

    fn statements(&mut self, statements: &[Statement]) -> Result<()> {
        for it in statements {
            if self.assigned.is_none() {
                break;
            }
            self.statement(it)?;
        }
        Ok(())
    }

    fn local(&mut self, index: usize) -> Result<Id> {
        self.used.insert(index);
        self.locals
            .get(index)
            .copied()
            .ok_or(format!("there is no local _{index}"))
    }

    fn resolve(&mut self, ty: Ty) -> Result<Id> {
        self.emitter.types.resolve(ty, &self.mono.environment)
    }

    /// Two types have to be the same, and rustc would see it if they aren't. This error is easier to read.
    fn same(&self, found: Id, expected: Id) -> Result<()> {
        if found == expected || self.pointers(found, expected) {
            return Ok(());
        }
        let names = &self.emitter.types;
        Err(format!(
            "a value is a {}, and not a {}",
            names.name(found),
            names.name(expected)
        ))
    }

    fn pointers(&self, left: Id, right: Id) -> bool {
        let is_pointer =
            |it| matches!(self.emitter.types.get(it), Type::RawPointer | Type::NonNull);
        is_pointer(left) && is_pointer(right)
    }

    fn assign(&mut self, local: usize, value: &str, ty: Id) -> Result<()> {
        let own = self.local(local)?;
        self.same(ty, own)
            .map_err(|it| format!("at _{local}: {it}"))?;
        self.set(local, value);
        Ok(())
    }

    fn set(&mut self, local: usize, value: &str) {
        self.line(&format!("_{local} = {value};"));
        if let Some(assigned) = &mut self.assigned {
            assigned.insert(local);
        }
    }

    fn unit(&mut self) -> Id {
        self.emitter.types.known.unit
    }

    fn statement(&mut self, statement: &Statement) -> Result<()> {
        let number = self.numbers.get(&std::ptr::from_ref(statement)).copied();
        let around = std::mem::replace(&mut self.statement, number);
        let reader = Reader {
            program: &self.emitter.unit.program,
        };
        let step = reader.step(statement, &self.locals, self.mono);
        let fused = match &step {
            Some(step) => self.steps.fused(self.emitter.types, step),
            None => None,
        };
        // Other statements hold more of them, or go elsewhere, and other calls may do anything.
        let written_any = match statement {
            Statement::Assign(local, _) | Statement::Vector(local, _) => Some(*local),
            Statement::Call(local, ..) => Some(*local),
            Statement::Bulk(local, ..)
            | Statement::ReadConstant(local, ..)
            | Statement::Storage(local, ..) => Some(*local),
            _ => None,
        };
        if let Some(local) = written_any {
            self.splats.remove(&local);
            self.splats
                .retain(|_, splat| !matches!(splat, Argument::Local(source) if *source == local));
        }
        // Unknown calls cannot be tracked as steps, but they still invalidate the local they write.
        let written = match statement {
            Statement::Assign(local, _) | Statement::Vector(local, _) => Some(*local),
            Statement::Call(local, ..) if step.is_some() => Some(*local),
            _ => None,
        };
        if written.is_none() {
            self.steps.clear();
        }
        let is_done = match (written, fused) {
            (Some(local), Some(fused)) => self.fused(local, &fused)?,
            _ => false,
        };
        let is_shift = if let (Some(step), Statement::Call(local, _, _)) = (&step, statement)
            && let Some((op, arguments)) = Steps::shift(step)
        {
            self.shift_call(*local, op, arguments)?
        } else {
            false
        };
        if !is_done && !is_shift {
            self.lines_of(statement)?;
        }
        match written {
            Some(local) => {
                let splat = step
                    .as_ref()
                    .and_then(Steps::splat)
                    .and_then(|splat| self.known_splat(splat));
                if matches!(self.emitter.types.get(self.locals[local]), Type::Simd(..))
                    && let Some(splat) = splat
                {
                    self.splats.insert(local, splat);
                }
                self.steps.assign(local, step)
            }
            None => self.steps.clear(),
        }
        self.statement = around;
        Ok(())
    }

    /// Does several steps at once, if the locals are vectors of what they take and give.
    fn fused(&mut self, local: usize, fused: &Fused) -> Result<bool> {
        let (function, sources, lane) = match *fused {
            Fused::PackU8(a) => ("pack_u8", vec![a], Int::I16),
            Fused::AvgU8(a, b) => ("avg_u8", vec![a, b], Int::U8),
        };
        let own = self.local(local)?;
        let Type::Simd(byte, count) = *self.emitter.types.get(own) else {
            return Ok(false);
        };
        if *self.emitter.types.get(byte) != Type::Int(Int::U8) {
            return Ok(false);
        }
        let mut values = String::new();
        for it in sources {
            // A scalar broadcast needn't have a vector of the source lane type in the program.
            let source = self.local(it)?;
            let Type::Simd(element, len) = *self.emitter.types.get(source) else {
                return Ok(false);
            };
            if len != count || *self.emitter.types.get(element) != Type::Int(lane) {
                return Ok(false);
            }
            let (value, _) = self.operand(&Operand::Copy(it))?;
            let _ = write!(values, ", {value}.0");
        }
        let name = self.emitter.ty(own)?;
        self.set(local, &format!("{name}(simd::{function}(SET{values}))"));
        Ok(true)
    }

    fn shift_call(&mut self, local: usize, op: Binary, arguments: [Argument; 2]) -> Result<bool> {
        let own = self.local(local)?;
        let Type::Simd(lane, count) = *self.emitter.types.get(own) else {
            return Ok(false);
        };
        let Ok(result @ Scalar::Number(_)) = self.registers_hold(lane) else {
            return Ok(false);
        };
        let [a, b] = arguments;
        let (a_lanes, left) = match a {
            Argument::Local(local) => self.lanes_of(&Operand::Copy(local), count)?,
            Argument::Constant(bits, ty) => (
                format!("[{}; {count}]", self.emitter.scalar(bits, ty)?),
                self.scalar(ty)?,
            ),
        };
        if left != result {
            return Ok(false);
        }
        let is_left = matches!(op, Binary::Shl(_));
        let amount = match b {
            Argument::Local(local) => self.scalar_shift_amount(&Operand::Copy(local), count)?,
            Argument::Constant(bits, ty) => {
                Some((self.emitter.scalar(bits, ty)?, self.scalar(ty)?))
            }
        };
        let Some((amount, right)) = amount else {
            return Ok(false);
        };
        let step = ops::binary(op, left, right, "a", &amount)?;
        let value =
            format!("simd::shift_scalar(SET, {is_left}, {a_lanes}, {amount} as u32, |a| {step})");
        let name = self.emitter.ty(own)?;
        self.set(local, &format!("{name}({value})"));
        Ok(true)
    }

    fn lines_of(&mut self, statement: &Statement) -> Result<()> {
        match statement {
            Statement::Assign(local, rvalue) => {
                let hint = self.local(*local)?;
                let (value, ty) = self.rvalue(rvalue, hint)?;
                self.assign(*local, &value, ty)?;
            }
            Statement::Store(place, operand) => {
                let place = self.place(place)?;
                let (value, ty) = self.operand(operand)?;
                self.same(ty, place.ty)?;
                let value =
                    self.emitter
                        .check_non_zero_fields(place.ty, value, place.inside_non_zero)?;
                let method = if place.is_unaligned {
                    "write_unaligned"
                } else {
                    "write"
                };
                let pointer = self.cast(&place)?;
                self.line(&format!("{pointer}.{method}({value});"));
            }
            Statement::Bulk(local, bulk, operands) => self.bulk(*local, *bulk, operands)?,
            Statement::Vector(local, vector) => self.vector(*local, vector)?,
            Statement::Call(local, callee, operands) => {
                let result = self.local(*local)?;
                let mut values = Vec::new();
                let mut types = Vec::new();
                for operand in operands {
                    let (value, ty) = self.operand(operand)?;
                    values.push(value);
                    types.push(ty);
                }
                let call = self.call(callee, &types, result, values)?;
                self.set(*local, &call);
            }
            Statement::ReadConstant(local, witness, ..) => {
                let ty = self.local(*local)?;
                let value = match self.mono.constant(statement)? {
                    ConstantTarget::Dispatch(id) => {
                        let pointer = self.dispatch_table(witness)?;
                        format!("{}({pointer})", self.emitter.dispatch(id))
                    }
                    target => self.emitter.constant_of(target, ty)?,
                };
                self.set(*local, &value);
            }
            Statement::Storage(local, ty, body) => {
                let ty = self.resolve(*ty)?;
                let ty = self.emitter.stored(ty)?;
                self.local(*local)?;
                self.line("{");
                self.depth += 1;
                self.line(&format!(
                    "let mut storage = core::mem::MaybeUninit::<{ty}>::uninit();"
                ));
                self.set(*local, "(&raw mut storage).cast::<u8>()");
                self.statements(body)?;
                self.depth -= 1;
                self.line("}");
            }
            Statement::WithWitness(opened) => self.with_witness(opened)?,
            Statement::Cond(condition, on_true, on_false) => {
                let (condition, ty) = self.operand(condition)?;
                if *self.emitter.types.get(ty) != Type::Bool {
                    return Err("a condition isn't a `bool`".into());
                }
                self.line(&format!("if {condition} {{"));
                let before = self.assigned.clone();
                self.inner(on_true)?;
                let after = std::mem::replace(&mut self.assigned, before);
                if !on_false.is_empty() {
                    self.line("} else {");
                    self.inner(on_false)?;
                }
                self.assigned = join(after, self.assigned.take());
                self.line("}");
            }
            Statement::Switch(operand, arms, otherwise) => {
                let (value, ty) = self.operand(operand)?;
                let value = match Scalar::of(self.emitter.types.get(ty)) {
                    Some(Scalar::Bool) => format!("{value} as u8"),
                    // Keys are 64-bit bit patterns. Sign-extend a narrow isize to match a negative one.
                    Some(Scalar::Number(it)) if it.is_word() => {
                        for &key in arms.iter().flat_map(|(keys, _)| keys) {
                            if let Some(check) = ops::word_check(it, key)? {
                                self.line(&format!("const _: {} = {check};", it.rust()));
                            }
                        }
                        format!("{value} as u64")
                    }
                    Some(Scalar::Number(it)) => format!("{value} as {}", it.unsigned()),
                    _ => return Err("a switch isn't on an integer".into()),
                };
                self.line(&format!("match {value} {{"));
                self.depth += 1;
                let before = self.assigned.clone();
                let mut after = None;
                for (keys, body) in arms {
                    let keys: Vec<String> = keys.iter().map(u128::to_string).collect();
                    self.line(&format!("{} => {{", keys.join(" | ")));
                    self.inner(body)?;
                    after = join(after, std::mem::replace(&mut self.assigned, before.clone()));
                    self.line("}");
                }
                self.line("_ => {");
                self.inner(otherwise)?;
                self.assigned = join(after, self.assigned.take());
                self.line("}");
                self.depth -= 1;
                self.line("}");
            }
            Statement::Block(body) => self.scope(false, body)?,
            Statement::Loop(body) => self.scope(true, body)?,
            Statement::Exit(depth) => {
                let mut assigned = self.assigned.take();
                let scope = self.scopes.iter_mut().rev().nth(*depth);
                let scope = scope.ok_or("an exit leaves the function")?;
                let text = if scope.is_loop {
                    format!("continue 'l{};", scope.label)
                } else {
                    if let Some(assigned) = &mut assigned {
                        assigned.retain(|&it| it < scope.locals);
                    }
                    scope.exits = join(scope.exits.take(), assigned);
                    format!("break 'b{};", scope.label)
                };
                self.line(&text);
            }
            Statement::Return(operand) => {
                let (value, ty) = self.operand(operand)?;
                self.same(ty, self.result)?;
                self.line(&format!("return {value};"));
                self.assigned = None;
            }
            Statement::Abort => {
                self.line("rt::abort();");
                self.assigned = None;
            }
            Statement::Unreachable => {
                self.line("rt::unreachable();");
                self.assigned = None;
            }
        }
        Ok(())
    }

    fn scope(&mut self, is_loop: bool, body: &[Statement]) -> Result<()> {
        let label = self.labels;
        self.labels += 1;
        self.scopes.push(Scope {
            is_loop,
            label,
            locals: self.locals.len(),
            exits: None,
        });
        self.line(&if is_loop {
            format!("'l{label}: loop {{")
        } else {
            format!("'b{label}: {{")
        });
        let outer_splats = self.splats.clone();
        if is_loop {
            self.inner_loop(body)?;
        } else {
            self.inner(body)?;
        }
        self.line("}");
        let exits = self.scopes.pop().and_then(|it| it.exits);
        if is_loop {
            // Keep only splats that were already established before the loop and survived every pass through its body.
            // New assignments in a loop are not available after its first iteration is complete.
            self.splats
                .retain(|local, source| outer_splats.get(local) == Some(source));
        }
        // A loop's end goes round again, so only an `exit` of a block around it gets any further.
        self.assigned = match is_loop {
            true => None,
            false => join(exits, self.assigned.take()),
        };
        Ok(())
    }

    /// Writes the body once for each type that the `dyn` can hide.
    fn with_witness(&mut self, opened: &Opened) -> Result<()> {
        let (table, _) = self.operand(&opened.table)?;
        let outer = self.mono;
        let outer_locals = self.locals.len();
        self.line(&format!("match rt::table({table}).id {{"));
        self.depth += 1;
        let entry = self.assigned.clone();
        let mut after = None;
        for arm in outer.arms(opened)? {
            let id = arm.table.index();
            self.mono = &arm.scope;
            self.add_locals()?;
            self.line(&format!("{id} => {{"));
            let start = self.lines.len();
            let before = std::mem::take(&mut self.text);
            self.inner(&opened.body)?;
            self.depth += 1;
            let declarations = self.declarations(outer_locals..self.locals.len())?;
            self.depth -= 1;
            let body = std::mem::replace(&mut self.text, before);
            self.lines
                .splice(start..start, declarations.lines().map(|_| None));
            self.text += &declarations;
            self.text += &body;
            self.line("}");
            self.mono = outer;
            self.locals.truncate(outer_locals);
            // Each arm has its own locals with these numbers.
            if let Some(assigned) = &mut self.assigned {
                assigned.retain(|&it| it < outer_locals);
            }
            after = join(after, std::mem::replace(&mut self.assigned, entry.clone()));
        }
        self.assigned = after;
        // Only a table created by this program can reach here.
        self.line("_ => rt::abort(),");
        self.depth -= 1;
        self.line("}");
        Ok(())
    }

    fn bulk(&mut self, local: usize, bulk: Bulk, operands: &[Operand]) -> Result<()> {
        let [first, second, size] = operands else {
            return Err("a bulk operation doesn't have three operands".into());
        };
        let (first, _) = self.operand(first)?;
        let (second, _) = self.operand(second)?;
        let (size, _) = self.operand(size)?;
        let unit = self.unit();
        let (value, ty) = match bulk {
            Bulk::Copy => (format!("rt::copy_bytes({second}, {first}, {size})"), unit),
            Bulk::CopyNonoverlapping => (
                format!("rt::copy_bytes_nonoverlapping({second}, {first}, {size})"),
                unit,
            ),
            Bulk::Fill => (format!("rt::fill_bytes({first}, {second}, {size})"), unit),
            Bulk::Compare => (
                format!("rt::compare_bytes({first}, {second}, {size})"),
                self.emitter.types.known.i8,
            ),
        };
        self.assign(local, &value, ty)
    }

    fn vector(&mut self, local: usize, vector: &Vector) -> Result<()> {
        let own = self.local(local)?;
        let own_type = self.emitter.types.get(own).clone();
        let name = self.emitter.ty(own)?;
        let value = match (vector, own_type) {
            (Vector::EachLane(rvalue), Type::Simd(lane, count)) => {
                self.lanes = Some(count);
                let value = self.rvalue(rvalue, lane);
                self.lanes = None;
                let (value, ty) = value?;
                self.same(ty, lane)?;
                match self.in_registers(rvalue, lane, count)? {
                    Some(lanes) => format!("{name}({lanes})"),
                    None => format!("{name}(core::array::from_fn(|i| {{ {value} }}))"),
                }
            }
            (Vector::AllOnesIf(rvalue), Type::Simd(lane, count)) => {
                let bool = self.emitter.types.known.bool;
                self.lanes = Some(count);
                let value = self.rvalue(rvalue, bool);
                self.lanes = None;
                let (value, ty) = value?;
                self.same(ty, bool)?;
                let Some(Scalar::Number(it)) = Scalar::of(self.emitter.types.get(lane)) else {
                    return Err("a mask's lanes aren't integers".into());
                };
                let ty = it.rust();
                let ones = |test: &str| format!("if {{ {test} }} {{ !(0 as {ty}) }} else {{ 0 }}");
                match self.comparison(rvalue, lane, count)? {
                    Some((op, a, b, test)) => format!(
                        "{name}(simd::zip(SET, simd::Op::{op}, {a}, {b}, |a, b| {}))",
                        ones(&test)
                    ),
                    None => format!("{name}(core::array::from_fn(|i| {{ {} }}))", ones(&value)),
                }
            }
            (Vector::FromArray(operand), Type::Simd(lane, count)) => {
                let (value, ty) = self.operand(operand)?;
                let array = self.emitter.types.find(&Type::Array(lane, count))?;
                self.same(ty, array)?;
                format!("{name}({value})")
            }
            (Vector::ToArray(operand), Type::Array(lane, count)) => {
                let (value, ty) = self.operand(operand)?;
                let simd = self.emitter.types.find(&Type::Simd(lane, count))?;
                self.same(ty, simd)?;
                if self.registers_hold(lane).is_ok() {
                    format!("simd::whole(SET, {value}.0)")
                } else {
                    format!("{value}.0")
                }
            }
            (Vector::ToBitmask(operand), Type::Int(Int::U64)) => {
                let (value, ty) = self.operand(operand)?;
                let Type::Simd(lane, count) = *self.emitter.types.get(ty) else {
                    return Err("a mask isn't a vector".into());
                };
                let lanes = match Scalar::of(self.emitter.types.get(lane)) {
                    Some(Scalar::Bool) if count <= 64 => format!("{value}.0.map(|it| -(it as i8))"),
                    Some(Scalar::Number(it)) if count <= 64 && it.fits_register() => {
                        format!("{value}.0")
                    }
                    _ => return Err("a mask's lanes are too many, or have no top bit".into()),
                };
                format!("simd::bitmask(SET, {lanes}, |it| {TOP_BIT})")
            }
            (Vector::Select(mask, chosen, a, b), Type::Simd(lane, count)) => {
                let (a, b) = (self.vector_operand(a, own)?, self.vector_operand(b, own)?);
                self.registers_hold(lane)?;
                let (chosen, ty) = self.operand(chosen)?;
                match (mask, self.emitter.types.get(ty).clone()) {
                    (Mask::TopBits, Type::Simd(mask, own)) if own == count => {
                        if !matches!(self.registers_hold(mask)?, Scalar::Number(_)) {
                            return Err("a mask's lanes aren't integers".into());
                        }
                        format!(
                            "{name}(simd::select(SET, {chosen}.0, {a}.0, {b}.0, |it| {TOP_BIT}))"
                        )
                    }
                    (Mask::SetBits, Type::Int(bits)) if !bits.is_signed() && bits.bits() <= 64 => {
                        if u64::from(bits.bits()) < count {
                            return Err("a mask has too few bits".into());
                        }
                        format!("{name}(simd::select_by_bits({chosen} as u64, {a}.0, {b}.0))")
                    }
                    _ => return Err("a mask isn't what its kind says".into()),
                }
            }
            (Vector::Fold(op, start, vector), _) => {
                let (start, found) = self.operand(start)?;
                self.same(found, own)?;
                let (vector, ty) = self.operand(vector)?;
                let Type::Simd(lane, _) = *self.emitter.types.get(ty) else {
                    return Err("what a fold combines isn't a vector".into());
                };
                self.same(lane, own)?;
                let scalar = self.scalar(lane)?;
                let step = ops::binary(*op, scalar, scalar, "a", "b")?;
                match scalar {
                    Scalar::Number(it) if it.fits_register() && has_any_order(*op) => {
                        let op = register_op(*op).ok_or("a fold has no such operator")?;
                        format!(
                            "simd::fold(SET, simd::Op::{op}, {start}, {vector}.0, |a, b| {step})"
                        )
                    }
                    _ => format!("{vector}.0.into_iter().fold({start}, |a, b| {step})"),
                }
            }
            (Vector::Shuffle(a, b, indices), Type::Simd(lane, count)) => {
                let mut sources = Vec::new();
                let mut both = Vec::new();
                for operand in [a, b] {
                    let (value, ty) = self.operand(operand)?;
                    let Type::Simd(found, count) = *self.emitter.types.get(ty) else {
                        return Err("what a shuffle moves isn't a vector".into());
                    };
                    self.same(found, lane)?;
                    sources.extend((0..count).map(|it| format!("{value}.0[{it}]")));
                    both.push((value, count as usize));
                }
                if indices.len() as u64 != count {
                    return Err("a shuffle has another number of lanes".into());
                }
                let mut lanes = Vec::new();
                for &index in indices {
                    lanes.push(
                        sources
                            .get(index)
                            .ok_or("a shuffle has no such lane")?
                            .as_str(),
                    );
                }
                let mut lanes = format!("[{}]", lanes.join(", "));
                let bits = match self.scalar(lane)? {
                    Scalar::Number(it) => it.bits(),
                    Scalar::Float(Format::F32) => Some(32),
                    _ => None,
                };
                if let Some(bits) = bits
                    && let [(a, first), (b, second)] = &both[..]
                    && let Some(it) = interleaves(indices, [*first, *second], 128 / bits as usize)
                {
                    lanes = format!("simd::interleaved(SET, &{a}.0, &{b}.0, {it:?}, || {lanes})");
                }
                if self.registers_hold(lane).is_ok() {
                    format!("{name}(simd::kept(SET, {lanes}))")
                } else {
                    format!("{name}({lanes})")
                }
            }
            (Vector::Swizzle(table, indices), Type::Simd(lane, count)) => {
                let (table, ty) = self.operand(table)?;
                let Type::Simd(found, _) = *self.emitter.types.get(ty) else {
                    return Err("a swizzle's table isn't a vector".into());
                };
                self.same(found, lane)?;
                let (indices, ty) = self.operand(indices)?;
                let Type::Simd(index, own) = *self.emitter.types.get(ty) else {
                    return Err("a swizzle's indices aren't a vector".into());
                };
                self.same(index, lane)?;
                let bytes = self.emitter.types.known.u8;
                self.same(lane, bytes)?;
                if own != count {
                    return Err("two vectors have other numbers of lanes".into());
                }
                format!("{name}(simd::look_up(SET, {table}.0, {indices}.0, |it| it as usize))")
            }
            (Vector::Sha256Rounds(state, words), Type::Simd(lane, 8))
                if *self.emitter.types.get(lane) == Type::Int(Int::U32) =>
            {
                let state = self
                    .vector_operand(state, own)
                    .map_err(|e| format!("sha256_rounds: {e}"))?;
                let (words, ty) = self.operand(words)?;
                if *self.emitter.types.get(ty) != Type::Simd(lane, 4) {
                    return Err("sha256_rounds needs 4 u32 words".into());
                }
                format!("{name}(rt::sha256_rounds({state}.0, {words}.0))")
            }
            (Vector::Sha256Schedule(words), Type::Simd(lane, 4))
                if *self.emitter.types.get(lane) == Type::Int(Int::U32) =>
            {
                let (words, ty) = self.operand(words)?;
                if *self.emitter.types.get(ty) != Type::Simd(lane, 16) {
                    return Err("sha256_schedule needs 16 u32 words".into());
                }
                format!("{name}(rt::sha256_schedule({words}.0))")
            }
            (Vector::Sha256Rounds(..), _) => {
                return Err("sha256_rounds must give eight u32 lanes".into());
            }
            (Vector::Sha256Schedule(..), _) => {
                return Err("sha256_schedule must give four u32 lanes".into());
            }
            _ => return Err("a vector operation's result has another type".into()),
        };
        self.set(local, &value);
        Ok(())
    }

    fn vector_operand(&mut self, operand: &Operand, ty: Id) -> Result<String> {
        let (value, found) = self.operand(operand)?;
        self.same(found, ty)?;
        Ok(value)
    }

    fn registers_hold(&mut self, lane: Id) -> Result<Scalar> {
        match self.scalar(lane)? {
            it @ Scalar::Float(_) => Ok(it),
            it @ Scalar::Number(number) if number.fits_register() => Ok(it),
            it => Err(format!("no translation for a vector of `{it:?}`")),
        }
    }

    /// The operand's lanes as an array. A scalar is all of them.
    fn lanes_of(&mut self, operand: &Operand, count: u64) -> Result<(String, Scalar)> {
        let (value, ty) = self.operand(operand)?;
        Ok(match *self.emitter.types.get(ty) {
            Type::Simd(lane, _) => (format!("{value}.0"), self.scalar(lane)?),
            _ => (format!("[{value}; {count}]"), self.scalar(ty)?),
        })
    }

    /// A shift amount that is one scalar in every lane, either because MIR gave a scalar operand or because the vector was
    /// made by a `Simd::splat` whose source has not been reassigned.
    fn scalar_shift_amount(
        &mut self,
        operand: &Operand,
        count: u64,
    ) -> Result<Option<(String, Scalar)>> {
        let (value, ty) = self.operand(operand)?;
        match *self.emitter.types.get(ty) {
            Type::Simd(lane, lanes) if lanes == count => {
                let Operand::Copy(local) = *operand else {
                    return Ok(None);
                };
                let Some(splat) = self.splats.get(&local).copied() else {
                    return Ok(None);
                };
                match splat {
                    Argument::Local(source) => {
                        let (value, found) = self.operand(&Operand::Copy(source))?;
                        if found != lane {
                            return Ok(None);
                        }
                        Ok(Some((value, self.scalar(found)?)))
                    }
                    Argument::Constant(bits, ty) => {
                        self.same(ty, lane)?;
                        let value = self.emitter.scalar(bits, ty)?;
                        Ok(Some((value, self.scalar(ty)?)))
                    }
                }
            }
            _ => Ok(Some((value, self.scalar(ty)?))),
        }
    }

    fn known_splat(&self, splat: Argument) -> Option<Argument> {
        match splat {
            Argument::Constant(..) => Some(splat),
            Argument::Local(source)
                if !matches!(self.emitter.types.get(self.locals[source]), Type::Simd(..)) =>
            {
                Some(splat)
            }
            Argument::Local(source) => self
                .splats
                .get(&source)
                .copied()
                .and_then(|splat| self.known_splat(splat)),
        }
    }

    /// The lanes of an operator that some target has an instruction for. The caller has checked its types.
    fn in_registers(&mut self, rvalue: &Rvalue, lane: Id, count: u64) -> Result<Option<String>> {
        let Ok(result) = self.registers_hold(lane) else {
            return Ok(None);
        };
        Ok(match (rvalue, result) {
            (Rvalue::Unary(Unary::Not, _, operand), Scalar::Number(it)) => {
                let (a, _) = self.lanes_of(operand, count)?;
                let ty = it.rust();
                Some(format!(
                    "simd::zip(SET, simd::Op::Xor, {a}, [!(0 as {ty}); {count}], |a, b| a ^ b)"
                ))
            }
            (Rvalue::Unary(op @ Unary::Abs(Mode::Wrapping), _, operand), Scalar::Number(_))
            | (Rvalue::Unary(op @ Unary::Abs(Mode::Strict), _, operand), Scalar::Float(_)) => {
                let (a, _) = self.lanes_of(operand, count)?;
                let step = ops::unary(*op, result, "a")?;
                Some(format!("simd::abs(SET, {a}, |a| {step})"))
            }
            (Rvalue::Binary(op @ (Binary::Shl(mode) | Binary::Shr(mode)), _, a, b), _)
                if *mode == Mode::Wrapping =>
            {
                let ((a_lanes, left), (b_lanes, right)) =
                    (self.lanes_of(a, count)?, self.lanes_of(b, count)?);
                if left != right || !matches!(left, Scalar::Number(_)) {
                    return Ok(None);
                }
                let is_left = matches!(op, Binary::Shl(_));
                match self.scalar_shift_amount(b, count)? {
                    Some((amount, _)) => {
                        let step = ops::binary(*op, left, right, "a", &amount)?;
                        Some(format!(
                            "simd::shift_scalar(SET, {is_left}, {a_lanes}, {amount} as u32, |a| {step})"
                        ))
                    }
                    None => {
                        let step = ops::binary(*op, left, right, "a", "b")?;
                        Some(format!(
                            "simd::shift(SET, {is_left}, {a_lanes}, {b_lanes}, |a| a as u32, |a, b| {step})"
                        ))
                    }
                }
            }
            (Rvalue::Binary(op, _, a, b), _) => {
                let Some(name) = register_op(*op) else {
                    return Ok(None);
                };
                let ((a, left), (b, right)) = (self.lanes_of(a, count)?, self.lanes_of(b, count)?);
                if left != result || right != result {
                    return Ok(None);
                }
                let step = ops::binary(*op, left, right, "a", "b")?;
                Some(format!(
                    "simd::zip(SET, simd::Op::{name}, {a}, {b}, |a, b| {step})"
                ))
            }
            (Rvalue::Cast(kind, _, _, operand), _) => {
                let (a, from) = self.lanes_of(operand, count)?;
                use Scalar::{Float, Number};
                let helper = match (kind, from, result) {
                    (Cast::Exact | Cast::Truncating, Number(own), Number(to))
                        if own.fits_register() && (*kind != Cast::Exact || own.always_fits(to)) =>
                    {
                        "cast"
                    }
                    (Cast::Bits, Float(_), Number(_)) | (Cast::Bits, Number(_), Float(_)) => "bits",
                    (Cast::Exact | Cast::Rounding, Number(own), Float(Format::F32))
                        if matches!(own.bits(), Some(8 | 16 | 32)) =>
                    {
                        "cast"
                    }
                    (Cast::Saturating, Float(Format::F32), Number(to)) if to.bits() == Some(32) => {
                        "cast"
                    }
                    (Cast::Exact | Cast::Truncating, Float(Format::F32), Number(to))
                        if to.bits() == Some(32) =>
                    {
                        "float_to_int"
                    }
                    _ => return Ok(None),
                };
                let step = ops::cast(*kind, from, result, "a")?;
                Some(format!("simd::{helper}(SET, {a}, |a| {step})"))
            }
            _ => None,
        })
    }

    /// The operator, its operands, and what it tests in one lane, if some target has an instruction for it.
    fn comparison(
        &mut self,
        rvalue: &Rvalue,
        lane: Id,
        count: u64,
    ) -> Result<Option<(&'static str, String, String, String)>> {
        let Rvalue::Binary(op, _, a, b) = rvalue else {
            return Ok(None);
        };
        let name = match op {
            Binary::Eq => "Eq",
            Binary::Ne => "Ne",
            Binary::Lt => "Lt",
            Binary::Le => "Le",
            Binary::Gt => "Gt",
            Binary::Ge => "Ge",
            _ => return Ok(None),
        };
        if self.registers_hold(lane).is_err() {
            return Ok(None);
        }
        let same_operand = a == b;
        let ((a, left), (b, right)) = (self.lanes_of(a, count)?, self.lanes_of(b, count)?);
        let supported = match left {
            // Comparing a float with itself tests for NaN or has a constant answer.
            // Keep that visible to LLVM so an inlined maximum with a constant
            // bound loses the NaN test. An x86 comparison intrinsic hides it.
            Scalar::Float(_) => !same_operand,
            Scalar::Number(it) => it.fits_register(),
            _ => false,
        };
        if !supported || left != right {
            return Ok(None);
        }
        Ok(Some((name, a, b, ops::binary(*op, left, right, "a", "b")?)))
    }

    // ---- What code a call runs

    fn dispatch_table(&mut self, witness: &Generic) -> Result<String> {
        match witness {
            Generic::Table(it) | Generic::TablePart(it, _) => Ok(self.operand(it)?.0),
            Generic::Known(_) => Err("a known witness has no dispatch".into()),
        }
    }

    /// A call, with a table before the other arguments for a method.
    fn call(
        &mut self,
        callee: &Callee,
        parameters: &[Id],
        result: Id,
        mut values: Vec<String>,
    ) -> Result<String> {
        Ok(match self.mono.call(callee)? {
            CallTarget::Direct(id) => {
                self.emitter.check_call(id, parameters, result)?;
                self.emitter.call(id, &values.join(", "))
            }
            CallTarget::Dispatch(id) => {
                let Callee::Method(witness, ..) = callee else {
                    return Err("only a method has a dispatch".into());
                };
                let name = self.emitter.dispatch(id);
                values.insert(0, self.dispatch_table(witness)?);
                format!("{name}({})", values.join(", "))
            }
            CallTarget::Indirect => {
                let Callee::Indirect(operand, _) = callee else {
                    return Err("an indirect call has no address".into());
                };
                let (pointer, _) = self.operand(operand)?;
                let mut types = Vec::new();
                for &ty in parameters {
                    types.push(self.emitter.ty(ty)?);
                }
                let result = self.emitter.ty(result)?;
                let ty = format!("unsafe fn({}) -> {result}", types.join(", "));
                format!(
                    "core::mem::transmute::<*mut u8, {ty}>({pointer})({})",
                    values.join(", ")
                )
            }
        })
    }

    // ---- Values

    fn operand(&mut self, operand: &Operand) -> Result<(String, Id)> {
        match *operand {
            Operand::Copy(local) => {
                let ty = self.local(local)?;
                if self
                    .assigned
                    .as_ref()
                    .is_some_and(|it| !it.contains(&local))
                {
                    self.read_early.insert(local);
                }
                if let (Some(count), &Type::Simd(lane, own)) =
                    (self.lanes, self.emitter.types.get(ty))
                {
                    if count != own {
                        return Err("two vectors have other numbers of lanes".into());
                    }
                    return Ok((format!("_{local}.0[i]"), lane));
                }
                Ok((format!("_{local}"), ty))
            }
            Operand::Constant(bits, ty) => {
                let ty = self.resolve(ty)?;
                Ok((self.emitter.scalar(bits, ty)?, ty))
            }
        }
    }

    fn scalar(&self, ty: Id) -> Result<Scalar> {
        Scalar::of(self.emitter.types.get(ty)).ok_or_else(|| {
            let name = self.emitter.types.name(ty);
            format!("no translation for an operator on a {name}")
        })
    }

    /// An operand of an operator, which has to be of the type that the operator says.
    fn operand_as(&mut self, ty: Ty, operand: &Operand) -> Result<(String, Scalar)> {
        let expected = self.resolve(ty)?;
        let (value, found) = self.operand(operand)?;
        self.same(found, expected)?;
        Ok((value, self.scalar(expected)?))
    }

    /// `hint` is the type of the local that it goes to, which the operators with one possible result don't need.
    fn rvalue(&mut self, rvalue: &Rvalue, hint: Id) -> Result<(String, Id)> {
        let usize = self.emitter.types.known.usize;
        let u32 = self.emitter.types.known.u32;
        let bool = self.emitter.types.known.bool;
        let pointer = self.emitter.types.known.pointer;
        Ok(match rvalue {
            Rvalue::Operand(operand) => self.operand(operand)?,
            Rvalue::Unary(op, ty, operand) => {
                let (value, scalar) = self.operand_as(*ty, operand)?;
                let result = match op {
                    Unary::IsNan => bool,
                    // This gives a `float`, and the others may too.
                    _ => self.float_or(*ty, hint)?,
                };
                (ops::unary(*op, scalar, &value)?, result)
            }
            Rvalue::Binary(op, ty, left, right) => {
                let (a, left) = self.operand_as(*ty, left)?;
                let (b, right) = self.operand(right)?;
                let right = self.scalar(right)?;
                let value = ops::binary(*op, left, right, &a, &b)?;
                let result = match op {
                    Binary::Eq | Binary::Ne | Binary::Lt | Binary::Le | Binary::Gt | Binary::Ge => {
                        bool
                    }
                    Binary::ThreeWay => self.emitter.types.known.i8,
                    _ => self.float_or(*ty, hint)?,
                };
                (value, result)
            }
            Rvalue::MulAdd(ty, operands) => {
                // One instruction with FMA, and a call of a function without.
                let mut values = Vec::new();
                for operand in operands {
                    let (value, ty) = self.operand(operand)?;
                    values.push(value);
                    if !matches!(self.scalar(ty)?, Scalar::Float(_)) {
                        return Err("no translation for `mul_add` on an integer".into());
                    }
                }
                let value = format!("{}.mul_add({}, {})", values[0], values[1], values[2]);
                (value, self.float_or(*ty, hint)?)
            }
            Rvalue::Cast(kind, from, to, operand) => {
                let (value, from) = self.operand_as(*from, operand)?;
                let ty = self.resolve(*to)?;
                let to_scalar = self.scalar(ty)?;
                (
                    ops::cast(*kind, from, to_scalar, &value)?,
                    self.float_or(*to, hint)?,
                )
            }
            // The NaN has bits already. MIR lets us choose which.
            Rvalue::ChooseBits(format, operand) => {
                let (value, scalar) = self.operand_as(Ty::MaybeNan(*format), operand)?;
                if scalar != Scalar::Float(*format) {
                    return Err("`choose_bits` isn't on a float".into());
                }
                (value, self.resolve(Ty::Float(*format))?)
            }
            Rvalue::Construct(ty, variant, operands) => {
                let ty = self.resolve(*ty)?;
                let types = self.fields(ty, *variant)?;
                let mut values = Vec::new();
                for (index, operand) in operands.iter().enumerate() {
                    let (value, found) = self.operand(operand)?;
                    let expected = types.get(index).ok_or("a value has too many fields")?;
                    self.same(found, expected)?;
                    // MIR faults where a value isn't of its type, and Rattle proves that no program does. A `non_null`'s
                    // address is at least 1, also after an `offset` that wraps. LLVM can't tell, and would ask of each
                    // `Some` of one whether it is null, as that is `None`.
                    let is_non_null = *self.emitter.types.get(expected) == Type::NonNull;
                    values.push(match is_non_null {
                        true => format!("rt::non_null_field({value})"),
                        false => value,
                    });
                }
                let mut value = self.emitter.construct(ty, *variant, &values)?;
                if self.emitter.is_non_zero(ty) {
                    value = self.emitter.check_non_zero_fields(ty, value, false)?;
                }
                (value, ty)
            }
            Rvalue::Extract(operand, variant, index) => {
                let (value, ty) = self.operand(operand)?;
                let field = self.fields(ty, *variant)?.get(*index);
                let field = field.ok_or(format!("a value has no field {variant}.{index}"))?;
                let value = match self.emitter.types.get(ty) {
                    Type::Array(..) => format!("{value}[{index}]"),
                    Type::Simd(..) => format!("{value}.0[{index}]"),
                    _ if self.emitter.is_struct(ty)? => format!("{value}.f{index}"),
                    _ => {
                        let layouts = self.emitter.layouts(ty)?;
                        let offset = number(layouts.map(|it| it.offsets[*variant][*index]));
                        let field = self.emitter.ty(field)?;
                        format!("rt::field::<_, {field}>(&{value}, {variant}, {offset})")
                    }
                };
                (value, field)
            }
            Rvalue::VariantOf(operand) => {
                let (value, ty) = self.operand(operand)?;
                let value = if self.has_tag(ty)? {
                    format!("rt::Enum::variant_of(&{value})")
                } else {
                    "0u32".to_string()
                };
                (value, u32)
            }
            Rvalue::VariantAt(place) => {
                let place = self.place(place)?;
                let value = if self.has_tag(place.ty)? {
                    let ty = self.emitter.ty(place.ty)?;
                    format!(
                        "<{ty} as rt::Enum>::variant({}, {})",
                        place.pointer, !place.is_unaligned
                    )
                } else {
                    "0u32".to_string()
                };
                (value, u32)
            }
            Rvalue::Load(place) => {
                let place = self.place(place)?;
                let method = if place.is_unaligned {
                    "read_unaligned"
                } else {
                    "read"
                };
                let value = format!("{}.{method}()", self.cast(&place)?);
                // Rattle proves that the bytes are a value of the type, so not zero.
                let value = match self.emitter.types.get(place.ty) {
                    Type::NonNull => format!("rt::non_null({value})"),
                    _ => value,
                };
                (value, place.ty)
            }
            Rvalue::AddressOf(place) => (self.place(place)?.pointer, pointer),
            Rvalue::SizeOf(ty) | Rvalue::AlignOf(ty) => {
                let ty = self.resolve(*ty)?;
                let is_size = matches!(rvalue, Rvalue::SizeOf(_));
                self.emitter.layouts(ty)?;
                let asks = if is_size {
                    format!("size_of::<{}>()", self.emitter.ty(ty)?)
                } else {
                    format!("align_of::<{}>()", self.emitter.stored(ty)?)
                };
                (asks, usize)
            }
            Rvalue::SizeFrom(generic) => (self.table_field(generic, "size")?, usize),
            Rvalue::AlignFrom(generic) => (self.table_field(generic, "align")?, usize),
            Rvalue::ConstValue(term) => {
                let number = lookup(&self.mono.environment, *term)?;
                let number = self.emitter.types.number(number)?;
                (self.emitter.word(number)?, usize)
            }
            Rvalue::IsSame(left, right) => {
                let (left, right) = (self.table_of(left)?, self.table_of(right)?);
                (
                    format!("rt::table({left}).id == rt::table({right}).id"),
                    bool,
                )
            }
            Rvalue::FunctionPointer(callee) => (self.function_pointer(callee)?, pointer),
            Rvalue::TablePointer(term) => {
                let witness = lookup(&self.mono.environment, *term)?;
                (self.emitter.table_pointer(witness)?, pointer)
            }
            Rvalue::StaticPointer(path) => (
                format!("{}.get()", self.emitter.static_name(path)?),
                pointer,
            ),
            Rvalue::ThreadLocalPointer(path) => {
                let name = self.emitter.thread_local_name(path)?;
                (format!("{name}.with(|it| it.get())"), pointer)
            }
            Rvalue::Intrinsic(intrinsic, types, operands) => {
                self.intrinsic(intrinsic, types, operands)?
            }
        })
    }

    /// The type of an operator's result. A float's may be of the other kind, whose NaN has bits.
    fn float_or(&mut self, ty: Ty, hint: Id) -> Result<Id> {
        let ty = self.resolve(ty)?;
        let is_kind = |own: Id| match self.emitter.types.get(own) {
            Type::Float(format) | Type::MaybeNan(format) => Some(*format),
            _ => None,
        };
        Ok(match (is_kind(ty), is_kind(hint)) {
            (Some(own), Some(other)) if own == other => hint,
            _ => ty,
        })
    }

    fn table_field(&mut self, generic: &Generic, field: &str) -> Result<String> {
        match generic {
            // A trait's first part is its `Self`.
            Generic::TablePart(operand, 0) => {
                let (pointer, _) = self.operand(operand)?;
                Ok(format!("rt::table({pointer}).{field}"))
            }
            Generic::Known(term) => {
                let ty = lookup(&self.mono.environment, *term)?;
                Ok(format!("{field}_of::<{}>()", self.emitter.stored(ty)?))
            }
            _ => Err("no translation for the size of a table's other parts".into()),
        }
    }

    fn table_of(&mut self, generic: &Generic) -> Result<String> {
        match generic {
            Generic::Known(term) => self
                .emitter
                .table_pointer(lookup(&self.mono.environment, *term)?),
            Generic::Table(it) => Ok(self.operand(it)?.0),
            Generic::TablePart(..) => Err("no translation for `is_same` on a table's part".into()),
        }
    }

    fn function_pointer(&mut self, callee: &Callee) -> Result<String> {
        match (self.mono.call(callee)?, callee) {
            (CallTarget::Direct(id), _) => Ok(self.emitter.address(id)),
            (CallTarget::Dispatch(id), Callee::Method(witness, ..)) => {
                let pointer = self.dispatch_table(witness)?;
                Ok(format!("{}({pointer})", self.emitter.dispatch(id)))
            }
            (CallTarget::Indirect, Callee::Indirect(it, _)) => Ok(self.operand(it)?.0),
            _ => Err("a function pointer has no address".into()),
        }
    }

    // ---- Places

    /// The types of a variant's fields. An array or a vector has the one variant 0.
    fn fields(&mut self, ty: Id, variant: usize) -> Result<Fields> {
        match self.emitter.types.get(ty).clone() {
            Type::Array(element, len) | Type::Simd(element, len) if variant == 0 => {
                Ok(Fields::Same(element, len))
            }
            Type::Named(path, _) => {
                let variants = self.emitter.types.variants(ty)?;
                if variant < variants.len() {
                    Ok(Fields::Each(variants[variant].clone()))
                } else {
                    Err(format!("{path} has no variant {variant}"))
                }
            }
            _ => {
                let name = self.emitter.types.name(ty);
                Err(format!("{name} has no variant {variant}"))
            }
        }
    }

    fn has_tag(&self, ty: Id) -> Result<bool> {
        match self.emitter.types.get(ty) {
            Type::Named(..) => Ok(!self.emitter.is_struct(ty)?),
            Type::Array(..) | Type::Simd(..) => Ok(false),
            _ => Err(format!("{} has no variants", self.emitter.types.name(ty))),
        }
    }

    fn cast(&mut self, place: &Address) -> Result<String> {
        Ok(match self.emitter.ty(place.ty)?.as_str() {
            "u8" => place.pointer.clone(),
            ty => format!("{}.cast::<{ty}>()", place.pointer),
        })
    }

    fn place(&mut self, place: &Place) -> Result<Address> {
        let (pointer, found) = self.operand(&place.pointer)?;
        if self.scalar(found)? != Scalar::Pointer {
            return Err("a place isn't at a pointer".into());
        }
        let plan = self.emitter.unit.address(self.mono, place)?;
        let mut at = Address {
            pointer,
            ty: plan.ty,
            inside_non_zero: plan.inside_non_zero,
            is_unaligned: plan.unaligned,
        };
        for step in plan.steps {
            match step {
                mono::place::Step::Bytes(offset) => {
                    let _ = write!(at.pointer, ".wrapping_add({})", number(offset));
                }
                mono::place::Step::Index(ty, count) => {
                    at.ty = ty;
                    self.step(&mut at, count)?;
                }
            }
        }
        at.ty = plan.ty;
        Ok(at)
    }

    /// Goes on by some values of the place's type.
    fn step(&mut self, at: &mut Address, count: &Operand) -> Result<()> {
        let (count, ty) = self.operand(count)?;
        let method = match self.scalar(ty)? {
            Scalar::Number(it) if it.is_word() && it.is_signed => "wrapping_offset",
            Scalar::Number(it) if it.is_word() => "wrapping_add",
            _ => return Err("an index isn't a `usize` or an `isize`".into()),
        };
        let start = self.cast(at)?;
        let back = if start == at.pointer {
            ""
        } else {
            ".cast::<u8>()"
        };
        at.pointer = format!("{start}.{method}({count}){back}");
        Ok(())
    }

    // ---- Intrinsics

    fn intrinsic(
        &mut self,
        intrinsic: &Intrinsic,
        types: &[Ty],
        operands: &[Operand],
    ) -> Result<(String, Id)> {
        let mut values = Vec::new();
        let mut found = Vec::new();
        for operand in operands {
            let (value, ty) = self.operand(operand)?;
            values.push(value);
            found.push(ty);
        }
        let mut named = Vec::new();
        for &ty in types {
            named.push(self.resolve(ty)?);
        }
        let unit = self.unit();
        let usize = self.emitter.types.known.usize;
        let isize = self.emitter.types.known.isize;
        let pointer = self.emitter.types.known.pointer;
        let texts: Vec<&str> = values.iter().map(String::as_str).collect();
        let wrong = || format!("the intrinsic {intrinsic:?} has other operands");
        let is_pointer = |ty: Option<&Id>| {
            ty.is_some_and(|&it| {
                matches!(self.emitter.types.get(it), Type::RawPointer | Type::NonNull)
            })
        };
        let first_is_pointer = is_pointer(found.first());
        let number_of =
            |ty: Option<&Id>| match ty.and_then(|&it| Scalar::of(self.emitter.types.get(it))) {
                Some(Scalar::Number(it)) => Ok(it),
                _ => Err(wrong()),
            };
        let atomic = |ty: Option<&Id>| -> Result<(&'static str, Scalar)> {
            let ty = *ty.ok_or_else(wrong)?;
            let own = self.emitter.types.get(ty);
            let scalar = Scalar::of(own).ok_or_else(wrong)?;
            Ok((
                atomic(own).ok_or(format!(
                    "no translation for an atomic {}",
                    self.emitter.types.name(ty)
                ))?,
                scalar,
            ))
        };
        Ok(match (intrinsic, &texts[..]) {
            (
                Intrinsic::OverflowingAdd | Intrinsic::OverflowingSub | Intrinsic::OverflowingMul,
                [a, b, carry @ ..],
            ) if carry.len() < 2
                && found[0] == found[1]
                && found
                    .get(2)
                    .is_none_or(|&ty| ty == self.emitter.types.known.bool) =>
            {
                let it = number_of(found.first())?;
                let name = match intrinsic {
                    Intrinsic::OverflowingAdd => "add",
                    Intrinsic::OverflowingSub => "sub",
                    _ if carry.is_empty() => "mul",
                    _ => return Err(wrong()),
                };
                let value = ops::overflowing(name, it, a, b, carry.first().copied());
                self.pair(&named, value)?
            }
            (Intrinsic::WideningMul, [a, b, more @ ..])
                if matches!(more.len(), 0 | 2) && found.iter().all(|&ty| ty == found[0]) =>
            {
                let it = number_of(found.first())?;
                let more: Vec<String> = more.iter().map(|it| it.to_string()).collect();
                let value = ops::widening(it, a, b, &more)?;
                self.pair(&named, value)?
            }
            (Intrinsic::WideningCarrylessMul, [a, b]) if found[0] == found[1] => {
                let it = number_of(found.first())?;
                let &[pair] = named.as_slice() else {
                    return Err(wrong());
                };
                if !self.emitter.is_struct(pair)? {
                    return Err(wrong());
                }
                let fields = self.fields(pair, 0)?;
                let low = fields.get(0).ok_or_else(wrong)?;
                let types = &self.emitter.types;
                if !types.get(low).is_unsigned_of(types.get(found[0]))
                    || fields.get(1) != Some(found[0])
                    || fields.get(2).is_some()
                {
                    return Err(wrong());
                }
                let value = ops::widening_carryless(it, a, b);
                self.pair(&named, value)?
            }
            (Intrinsic::FunnelShl | Intrinsic::FunnelShr, [high, low, amount])
                if found[0] == found[1] =>
            {
                let it = number_of(found.first())?;
                let by = number_of(found.get(2))?;
                let is_left = *intrinsic == Intrinsic::FunnelShl;
                (ops::funnel(is_left, it, high, low, (by, amount)), found[0])
            }
            (Intrinsic::Select, [condition, a, b]) if named.len() == 1 => {
                self.same(found[1], named[0])?;
                self.same(found[2], named[0])?;
                (
                    format!("core::hint::select_unpredictable({condition}, {a}, {b})"),
                    named[0],
                )
            }
            (Intrinsic::Repeat, [value]) => {
                match named.first().map(|&it| (it, self.emitter.types.get(it))) {
                    Some((ty, &Type::Array(element, count))) => {
                        self.same(found[0], element)?;
                        (format!("[{value}; {count}]"), ty)
                    }
                    _ => return Err(wrong()),
                }
            }
            (Intrinsic::BlackBox, [value]) => (format!("core::hint::black_box({value})"), found[0]),
            (Intrinsic::Transmute, [value]) if named.len() == 2 => {
                self.same(found[0], named[0])?;
                let (from, to) = (self.emitter.ty(named[0])?, self.emitter.ty(named[1])?);
                let sizes = self.emitter.layouts(named[0])?.map(|it| it.size);
                // A size guard in MIR can leave one layout's transmute unreachable.
                let call = if sizes == self.emitter.layouts(named[1])?.map(|it| it.size) {
                    format!("rt::transmute::<{from}, {to}>({value})")
                } else {
                    format!("rt::transmute_or_abort::<{from}, {to}>({value})")
                };
                let call = self.emitter.check_non_zero_fields(named[1], call, false)?;
                (call, named[1])
            }
            // Only a hint.
            (Intrinsic::Prefetch, [_]) if first_is_pointer => ("()".into(), unit),
            (Intrinsic::SpinLoop, []) => ("core::hint::spin_loop()".into(), unit),
            (Intrinsic::Offset, [at, bytes]) if first_is_pointer && found[1] == isize => {
                (format!("{at}.wrapping_offset({bytes})"), pointer)
            }
            (Intrinsic::Distance, [to, from]) if first_is_pointer => (
                format!("{to}.addr().wrapping_sub({from}.addr()) as isize"),
                isize,
            ),
            (Intrinsic::Addr, [at]) if first_is_pointer => (format!("{at}.addr()"), usize),
            (Intrinsic::WithAddr, [at, address]) if first_is_pointer && found[1] == usize => {
                (format!("{at}.with_addr({address})"), pointer)
            }
            (Intrinsic::ExposeProvenance, [at]) if first_is_pointer => {
                (format!("{at}.expose_provenance()"), usize)
            }
            (Intrinsic::WithExposedProvenance, [address]) if found[0] == usize => (
                format!("core::ptr::with_exposed_provenance_mut::<u8>({address})"),
                pointer,
            ),
            (Intrinsic::AtomicLoad(order), [at]) if first_is_pointer => {
                let (name, _) = atomic(named.first())?;
                let order = ordering(*order, "Acquire");
                (format!("{}.load({order})", at_atomic(name, at)), named[0])
            }
            (Intrinsic::AtomicStore(order), [at, value]) if first_is_pointer => {
                let (name, _) = atomic(named.first())?;
                self.same(found[1], named[0])?;
                let order = ordering(*order, "Release");
                (
                    format!("{}.store({value}, {order})", at_atomic(name, at)),
                    unit,
                )
            }
            (Intrinsic::Swap(order), [at, value]) if first_is_pointer => {
                let (name, _) = atomic(named.first())?;
                self.same(found[1], named[0])?;
                let order = ordering(*order, "AcqRel");
                (
                    format!("{}.swap({value}, {order})", at_atomic(name, at)),
                    named[0],
                )
            }
            (Intrinsic::CompareExchange(order), [at, old, new]) if first_is_pointer => {
                let (name, _) = atomic(named.first())?;
                self.same(found[1], named[0])?;
                self.same(found[2], named[0])?;
                let (success, failure) = (ordering(*order, "AcqRel"), ordering(*order, "Acquire"));
                let at = at_atomic(name, at);
                (
                    format!("rt::old({at}.compare_exchange({old}, {new}, {success}, {failure}))"),
                    named[0],
                )
            }
            (Intrinsic::Fetch(op, order), [at, value]) if first_is_pointer => {
                let (name, scalar) = atomic(named.first())?;
                let order = ordering(*order, "AcqRel");
                let method = match (op, scalar) {
                    (Binary::Add(Mode::Wrapping), Scalar::Pointer) => "fetch_byte_add",
                    (Binary::Sub(Mode::Wrapping), Scalar::Pointer) => "fetch_byte_sub",
                    (Binary::Add(Mode::Wrapping), Scalar::Number(_)) => "fetch_add",
                    (Binary::Sub(Mode::Wrapping), Scalar::Number(_)) => "fetch_sub",
                    (Binary::BitAnd, _) => "fetch_and",
                    (Binary::BitOr, _) => "fetch_or",
                    (Binary::BitXor, _) => "fetch_xor",
                    (Binary::BitNand, Scalar::Bool | Scalar::Number(_)) => "fetch_nand",
                    (Binary::Min, Scalar::Number(_)) => "fetch_min",
                    (Binary::Max, Scalar::Number(_)) => "fetch_max",
                    _ => return Err(format!("no translation for an atomic `{op:?}` on {name}")),
                };
                let expected = if scalar == Scalar::Pointer {
                    usize
                } else {
                    named[0]
                };
                self.same(found[1], expected)?;
                (
                    format!("{}.{method}({value}, {order})", at_atomic(name, at)),
                    named[0],
                )
            }
            (Intrinsic::Fence, []) => (
                "core::sync::atomic::fence(core::sync::atomic::Ordering::SeqCst)".into(),
                unit,
            ),
            (Intrinsic::Wait, [word, expected]) if first_is_pointer => {
                (format!("rt::wait({word}, {expected}, None)"), unit)
            }
            (Intrinsic::Wait, [word, expected, nanoseconds]) if first_is_pointer => {
                let time = format!("core::time::Duration::from_nanos({nanoseconds})");
                (format!("rt::wait({word}, {expected}, Some({time}))"), unit)
            }
            (Intrinsic::Wake, [word]) if first_is_pointer => {
                (format!("rt::wake({word}, u32::MAX)"), unit)
            }
            (Intrinsic::Wake, [word, count]) if first_is_pointer => {
                (format!("rt::wake({word}, {count})"), unit)
            }
            (Intrinsic::Spawn, ..) => return Err("no translation for `intrinsic spawn`".into()),
            (Intrinsic::MapPages, ..) => {
                return Err("no translation for `intrinsic map_pages`".into());
            }
            (Intrinsic::RemapPages, ..) => {
                return Err("no translation for `intrinsic remap_pages`".into());
            }
            (Intrinsic::UnmapPages, ..) => {
                return Err("no translation for `intrinsic unmap_pages`".into());
            }
            (Intrinsic::SystemCall(name), [file, bytes, size]) if name == "write" => {
                (format!("rt::write({file} as u32, {bytes}, {size})"), isize)
            }
            // The message of a panic.
            (Intrinsic::SystemCall(name), [bytes, size]) if name == "report" => {
                (format!("rt::write(2, {bytes}, {size})"), isize)
            }
            (Intrinsic::SystemCall(name), _) => {
                return Err(format!("no translation for the system call `{name}`"));
            }
            _ => return Err(wrong()),
        })
    }

    /// A struct of two fields, from a Rust tuple.
    fn pair(&mut self, types: &[Id], tuple: String) -> Result<(String, Id)> {
        let [ty] = types else {
            return Err("an operator with two results doesn't say their type".into());
        };
        if !self.emitter.is_struct(*ty)? {
            return Err("an operator's two results aren't in a struct".into());
        }
        let value =
            self.emitter
                .construct(*ty, 0, &["pair.0".to_string(), "pair.1".to_string()])?;
        Ok((format!("{{ let pair = {tuple}; {value} }}"), *ty))
    }
}

enum Fields {
    Each(Vec<Id>),
    Same(Id, u64),
}

impl Fields {
    fn get(&self, index: usize) -> Option<Id> {
        match self {
            Fields::Each(types) => types.get(index).copied(),
            Fields::Same(ty, count) => ((index as u64) < *count).then_some(*ty),
        }
    }
}

fn atomic(ty: &Type) -> Option<&'static str> {
    Some(match ty {
        Type::Bool => "AtomicBool",
        Type::Usize => "AtomicUsize",
        Type::Isize => "AtomicIsize",
        Type::RawPointer | Type::NonNull => "AtomicPtr::<u8>",
        Type::Int(Int::U8) => "AtomicU8",
        Type::Int(Int::U16) => "AtomicU16",
        Type::Int(Int::U32) => "AtomicU32",
        Type::Int(Int::U64) => "AtomicU64",
        Type::Int(Int::I8) => "AtomicI8",
        Type::Int(Int::I16) => "AtomicI16",
        Type::Int(Int::I32) => "AtomicI32",
        Type::Int(Int::I64) => "AtomicI64",
        // Stable Rust has none with 128 bits.
        _ => return None,
    })
}

fn at_atomic(name: &str, pointer: &str) -> String {
    let at = format!("core::sync::atomic::{name}::from_ptr({pointer}.cast())");
    match name {
        "AtomicU64" | "AtomicI64" => format!(
            "{{ const _: () = assert!(align_of::<u64>() == align_of::<core::sync::atomic::{name}>(), \"mir2rs requires 64-bit atomics to have the alignment of u64\"); {at} }}"
        ),
        _ => at,
    }
}

/// Rattle's weakest order acquires and releases, so none is relaxed.
fn ordering(order: Order, weakest: &str) -> String {
    let order = match order {
        Order::AcquireRelease => weakest,
        Order::SeqCst => "SeqCst",
    };
    format!("core::sync::atomic::Ordering::{order}")
}

/// For each register of a shuffle that takes lanes from two registers in turn: how many at a time, whether from their second
/// halves, and which two, counting through both vectors. None if one of them does something else.
fn interleaves(
    indices: &[usize],
    counts: [usize; 2],
    lanes: usize,
) -> Option<Vec<(usize, bool, usize, usize)>> {
    let is_whole = |count: usize| count.is_multiple_of(lanes);
    if !counts.into_iter().chain([indices.len()]).all(is_whole) {
        return None;
    }
    let register = |to: &[usize]| {
        let units = (0..lanes.ilog2()).map(|it| 1 << it);
        units
            .flat_map(|unit| [(unit, false), (unit, true)])
            .find_map(|(unit, is_high)| {
                let start = if is_high { lanes / 2 } else { 0 };
                let (a, b) = (to[0] / lanes, to[unit] / lanes);
                let mut each = to.iter().enumerate();
                let is_it = each.all(|(at, index)| {
                    let from = if at / unit % 2 == 0 { a } else { b };
                    *index == from * lanes + start + at / (2 * unit) * unit + at % unit
                });
                is_it.then_some((unit, is_high, a, b))
            })
    };
    indices.chunks(lanes).map(register).collect()
}
