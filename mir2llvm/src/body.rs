//! Writes a function's body. `logic/semantics/denotation/src` in Rattle says what each statement does.

use crate::code::{BOOL, Code, Kind, POINTER, Scalar, U8, U32, U64, literal};
use crate::debug::{self, Scope as Written};
use crate::emit::{Dispatch, Emitter, Method, Purpose};
use crate::form::Form;
use crate::once;
use crate::planted;
use crate::value::{self, Value};
use rattle_ir::arms;
use rattle_ir::layout::Layout;
use rattle_ir::marks;
use rattle_ir::syntax::*;
use rattle_ir::types::{Environment, Id, Result, Type, lookup};
use std::collections::HashMap;
use std::fmt::Write;
use std::rc::Rc;

/// What an `exit` can leave or go round.
struct Scope {
    is_loop: bool,
    label: String,
    is_left: bool,
    /// How many storages there are around it.
    storages: usize,
}

struct Local {
    ty: Id,
    form: Rc<Form>,
    /// Whether [`once`] found that it needs no memory.
    is_once: bool,
    /// The value of one that needs none.
    held: Option<Value>,
    /// The memory for each scalar, or for the whole value if its form is in memory.
    rooms: Vec<String>,
}

pub struct Body<'e, 't, 'p> {
    pub emitter: &'e mut Emitter<'t, 'p>,
    pub code: Code<'t>,
    /// They go first in the entry block, so that LLVM makes room for each only once.
    allocas: String,
    environment: Environment,
    locals: Vec<Local>,
    result: Id,
    scopes: Vec<Scope>,
    /// The memory of each `storage` around this statement.
    storages: Vec<String>,
    /// Whether something leads to the next instruction. What nothing leads to isn't written.
    is_live: bool,
    /// Within `each_lane`, how many lanes there are. A vector then stands for all its lanes, and a scalar for one in each.
    pub lanes: Option<u64>,
    /// The local that the statement sets, if its memory is free for the result.
    goal: Option<usize>,
    /// The function for debuggers, and the number of each statement in it.
    written: Option<(Written<'t>, HashMap<*const Statement, usize>)>,
}

/// A place in memory.
pub struct Address {
    pub pointer: String,
    pub ty: Id,
    pub is_unaligned: bool,
}

pub enum Witness {
    Known(Id),
    /// A pointer to its table, and which part of that it is.
    Table(String, Option<usize>),
}

pub fn text<'t>(
    emitter: &mut Emitter<'t, '_>,
    function: &Function,
    environment: Environment,
    parameters: &[Id],
    written: Option<Written<'t>>,
) -> Result<String> {
    let statements = function.body.as_ref().map_err(Clone::clone)?;
    let result = emitter.types.resolve(function.result, &environment)?;
    let mut body = Body::new(emitter, environment, result);
    body.written = written.map(|it| (it, marks::numbers(statements)));
    body.check_terms()?;
    let count = function.locals.len();
    let once = once::find(statements, 0..count, function.parameters);
    body.add_locals(&function.locals, once)?;

    let is_large = body.emitter.form(result)?.registers().is_none();
    let mut next = usize::from(is_large);
    for index in 0..parameters.len() {
        let form = body.locals[index].form.clone();
        let value = match form.registers() {
            None => {
                next += 1;
                // The caller doesn't write there before this returns.
                Value::Memory {
                    pointer: format!("%a{}", next - 1),
                    is_fixed: true,
                }
            }
            Some(registers) => {
                let own: Vec<String> = registers
                    .iter()
                    .enumerate()
                    .map(|(at, _)| format!("%a{}", next + at))
                    .collect();
                next += own.len();
                match form.leaves {
                    Some(_) => Value::Leaves(own),
                    None => {
                        let pointer = body.room(index);
                        value::put(&mut body.code, &form, &own, &pointer);
                        Value::Memory {
                            pointer,
                            is_fixed: true,
                        }
                    }
                }
            }
        };
        body.set(index, value);
    }
    if let Some(written) = written {
        body.names(written, statements, parameters)?;
    }
    body.statements(statements)?;
    if body.is_live {
        // Rattle proved that every way through the body returns.
        body.code.never();
    }
    Ok(body.allocas + &body.code.text)
}

/// What the allocator gives for a size, as its own `Result`.
pub fn allocated(
    emitter: &mut Emitter,
    size: &str,
    align: &str,
    call: &str,
    result: Id,
) -> Result<String> {
    let mut body = Body::new(emitter, Vec::new(), result);
    let [empty, some, works, fails] = ["empty", "some", "works", "fails"].map(|it| body.label(it));
    let is_empty = body.code.value(format_args!("icmp eq i64 {size}, 0"));
    let line = format!("br i1 {is_empty}, label %{empty}, label %{some}");
    body.code.line(format_args!("{line}"));
    // A block without bytes is just its alignment. `malloc` never sees one, as LLVM may take what that gives for an address that
    // no other block has.
    body.code.starts(empty.clone());
    let address = body.code.value(format_args!("inttoptr i64 {align} to ptr"));
    body.code.goes_to(&works);
    body.code.starts(some.clone());
    let block = body.code.value(format_args!("{call}"));
    let is_null = body.code.value(format_args!("icmp eq ptr {block}, null"));
    let line = format!("br i1 {is_null}, label %{fails}, label %{works}");
    body.code.line(format_args!("{line}"));
    let form = body.emitter.form(result)?;
    for (label, variant) in [(works, 0), (fails, 1)] {
        body.code.starts(label);
        let value = match variant {
            0 => Value::one(body.code.value(format_args!(
                "phi ptr [ {address}, %{empty} ], [ {block}, %{some} ]"
            ))),
            _ => Value::unit(),
        };
        let value = body.build(result, variant, &[value])?;
        value::give(&mut body.code, &form, &value);
    }
    Ok(body.allocas + &body.code.text)
}

impl<'e, 't, 'p> Body<'e, 't, 'p> {
    fn new(emitter: &'e mut Emitter<'t, 'p>, environment: Environment, result: Id) -> Self {
        let options = emitter.options;
        Body {
            emitter,
            code: Code::new(options),
            allocas: String::new(),
            environment,
            locals: Vec::new(),
            result,
            scopes: Vec::new(),
            storages: Vec::new(),
            is_live: true,
            lanes: None,
            goal: None,
            written: None,
        }
    }

    /// Rattle aborts on entry if a term has no value or a local no layout. We refuse the program instead.
    fn check_terms(&self) -> Result<()> {
        for (index, term) in self.environment.iter().enumerate() {
            if let Err(error) = term {
                return Err(format!("the term t{index} has no value: {error}"));
            }
        }
        Ok(())
    }

    /// Tells debuggers what the parameters are called, and where the value of each is.
    fn names(&mut self, written: Written, body: &[Statement], types: &[Id]) -> Result<()> {
        let mut all = Vec::new();
        let known = written.parameters(types.len());
        for (index, it) in known.iter().enumerate() {
            let next = &known[(index + 1) % known.len()].name;
            let name = planted!(self.code.options, NextName => next, &it.name);
            if name == "_" {
                continue;
            }
            let Some(ty) = self.emitter.debug_type(types[index])? else {
                continue;
            };
            let Some(own) = &mut self.emitter.debug else {
                continue;
            };
            let variable = own.variable(written, index, name, ty);
            let place = own.location(written, None);
            all.push(variable);
            let mut tells = |what: &str, value: &str, how: &str| {
                let _ = writeln!(
                    self.code.text,
                    "  #dbg_{what}({value}, !{variable}, {how}, !{place})"
                );
            };
            let local = &self.locals[index];
            match &local.held {
                // Each statement that changes it writes there.
                None => {
                    let ways = debug::parts(&local.form, false);
                    for (room, how) in local.rooms.iter().zip(&ways) {
                        tells("declare", &format!("ptr {room}"), how);
                    }
                }
                // Nothing says whether it lives there from then on, or the statement only copies it.
                Some(_)
                    if local.is_once
                        && debug::is_stored(body, index)
                        && (it.is_mutable || self.emitter.has_cell(types[index])?) => {}
                Some(Value::Leaves(values)) => {
                    let ways = debug::parts(&local.form, true);
                    let leaves = local.form.leaves.iter().flatten();
                    for ((leaf, value), how) in leaves.zip(values).zip(&ways) {
                        tells("value", &format!("{} {value}", leaf.scalar.text()), how);
                    }
                }
                Some(Value::Memory { pointer, .. }) => {
                    tells("declare", &format!("ptr {pointer}"), "!DIExpression()");
                }
                Some(Value::Any) => {}
            }
        }
        if let Some(own) = &mut self.emitter.debug {
            own.keep(written, &all);
        }
        Ok(())
    }

    fn add_locals(&mut self, types: &[Ty], once: Vec<bool>) -> Result<()> {
        for (&ty, is_once) in types.iter().zip(once) {
            let ty = self.resolve(ty)?;
            self.locals.push(Local {
                ty,
                form: self.emitter.form(ty)?,
                is_once,
                held: None,
                rooms: Vec::new(),
            });
        }
        Ok(())
    }

    pub fn resolve(&mut self, ty: Ty) -> Result<Id> {
        self.emitter.types.resolve(ty, &self.environment)
    }

    pub fn term(&self, index: usize) -> Result<Id> {
        lookup(&self.environment, index)
    }

    pub fn label(&mut self, name: &str) -> String {
        format!("{name}{}", self.code.number())
    }

    /// Two types have to be the same. A pointer that isn't null is a pointer.
    pub fn same(&mut self, found: Id, expected: Id) -> Result<()> {
        if self.emitter.are_same(&[found], &[expected]) {
            return Ok(());
        }
        let names = &self.emitter.types;
        Err(format!(
            "a value is a {}, and not a {}",
            names.name(found),
            names.name(expected)
        ))
    }

    // ---- Memory of the function's own

    fn alloca(&mut self, what: &str, align: u64) -> String {
        let name = format!("%v{}", self.code.number());
        let _ = writeln!(self.allocas, "  {name} = alloca {what}, align {align}");
        name
    }

    /// Memory that nothing else uses.
    pub fn fresh(&mut self, layout: &Layout) -> String {
        self.alloca(&format!("[{} x i8]", layout.size), layout.align)
    }

    /// The memory of a local whose form is in memory.
    fn room(&mut self, local: usize) -> String {
        if self.locals[local].rooms.is_empty() {
            let layout = self.locals[local].form.layout.clone();
            let room = self.fresh(&layout);
            self.locals[local].rooms.push(room);
        }
        self.locals[local].rooms[0].clone()
    }

    /// Where to put a result of this type: right into the local that the statement sets, if it can go there.
    pub fn target(&mut self, ty: Id) -> Result<String> {
        if let Some(goal) = self.goal.take()
            && self.locals[goal].ty == ty
        {
            return Ok(self.room(goal));
        }
        let layout = self.emitter.layout(ty)?;
        Ok(self.fresh(&layout))
    }

    pub fn load(&mut self, ty: Id, from: &str, is_unaligned: bool) -> Result<Value> {
        let form = self.emitter.form(ty)?;
        if let Some(leaves) = &form.leaves {
            let one = |it: &_| value::load_leaf(&mut self.code, *it, from, is_unaligned);
            return Ok(Value::Leaves(leaves.iter().map(one).collect()));
        }
        let to = self.target(ty)?;
        value::copy(&mut self.code, &form.layout, &to, from, is_unaligned);
        Ok(Value::Memory {
            pointer: to,
            is_fixed: true,
        })
    }

    pub fn store(&mut self, ty: Id, to: &str, value: &Value, is_unaligned: bool) -> Result<()> {
        let form = self.emitter.form(ty)?;
        value::store(&mut self.code, &form, to, value, is_unaligned);
        Ok(())
    }

    /// The address of a value that no register has.
    pub fn address_of(&mut self, ty: Id, value: &Value) -> Result<String> {
        if let Value::Memory { pointer, .. } = value {
            return Ok(pointer.clone());
        }
        let layout = self.emitter.layout(ty)?;
        let own = self.fresh(&layout);
        self.store(ty, &own, value, false)?;
        Ok(own)
    }

    // ---- Locals

    fn local(&self, index: usize) -> Result<&Local> {
        self.locals
            .get(index)
            .ok_or(format!("there is no local _{index}"))
    }

    fn type_of(&self, index: usize) -> Result<Id> {
        Ok(self.local(index)?.ty)
    }

    /// The memory for each scalar of a local that has several values.
    fn scalar_rooms(&mut self, local: usize) -> Vec<(Scalar, String)> {
        let form = self.locals[local].form.clone();
        let leaves = form.leaves.as_deref().unwrap_or_default();
        if self.locals[local].rooms.len() < leaves.len() {
            for leaf in leaves {
                let room = self.alloca(&leaf.scalar.text(), leaf.scalar.bytes().max(1));
                self.locals[local].rooms.push(room);
            }
        }
        let scalars = leaves.iter().map(|it| it.scalar);
        scalars.zip(self.locals[local].rooms.clone()).collect()
    }

    fn get(&mut self, index: usize) -> Result<Value> {
        let local = self.local(index)?;
        if local.is_once {
            let held = local.held.clone();
            return held.ok_or(format!("_{index} has no value yet"));
        }
        if local.form.leaves.is_none() {
            return Ok(Value::Memory {
                pointer: self.room(index),
                is_fixed: false,
            });
        }
        let mut values = Vec::new();
        for (scalar, room) in self.scalar_rooms(index) {
            values.push(
                self.code
                    .value(format_args!("load {}, ptr {room}", scalar.text())),
            );
        }
        Ok(Value::Leaves(values))
    }

    /// The caller has checked the type.
    fn set(&mut self, index: usize, value: Value) {
        let (is_once, is_flat) = {
            let local = &self.locals[index];
            (local.is_once, local.form.leaves.is_some())
        };
        match value {
            Value::Leaves(values) if is_flat && !is_once => {
                for ((scalar, room), value) in self.scalar_rooms(index).into_iter().zip(values) {
                    self.code
                        .line(format_args!("store {} {value}, ptr {room}", scalar.text()));
                }
            }
            Value::Memory { pointer, is_fixed } if !(is_once && is_fixed) => {
                let room = self.room(index);
                let layout = self.locals[index].form.layout.clone();
                value::copy(&mut self.code, &layout, &room, &pointer, false);
                self.locals[index].held = Some(Value::Memory {
                    pointer: room,
                    is_fixed: true,
                });
            }
            value => self.locals[index].held = Some(value),
        }
    }

    fn assign(&mut self, index: usize, value: Value, ty: Id) -> Result<()> {
        let own = self.type_of(index)?;
        self.same(ty, own)
            .map_err(|it| format!("at _{index}: {it}"))?;
        self.set(index, value);
        Ok(())
    }

    pub fn unit(&mut self) -> Id {
        self.emitter.types.intern(Type::Unit)
    }

    // ---- Statements

    fn statements(&mut self, statements: &[Statement]) -> Result<()> {
        let around = self.code.place;
        for statement in statements {
            // Rattle refuses nothing here, and what is refused may be here.
            if !self.is_live {
                break;
            }
            self.goal = match statement {
                Statement::Assign(local, _)
                | Statement::Vector(local, _)
                | Statement::Call(local, ..) => {
                    // An operand may still be read while the result is written.
                    let is_free = !once::has_operand(statement, *local);
                    (is_free && self.local(*local)?.form.leaves.is_none()).then_some(*local)
                }
                _ => None,
            };
            if let (Some((scope, numbers)), Some(debug)) = (&self.written, &mut self.emitter.debug)
            {
                let number = numbers.get(&std::ptr::from_ref(statement)).copied();
                self.code.place = Some(debug.location(*scope, number));
            }
            self.statement(statement)?;
        }
        self.code.place = around;
        Ok(())
    }

    fn statement(&mut self, statement: &Statement) -> Result<()> {
        match statement {
            Statement::Assign(local, rvalue) => {
                let hint = self.type_of(*local)?;
                let (value, ty) = self.rvalue(rvalue, hint)?;
                self.assign(*local, value, ty)?;
            }
            Statement::Store(place, operand) => {
                let place = self.place(place)?;
                let (value, ty) = self.operand(operand)?;
                self.same(ty, place.ty)?;
                self.store(place.ty, &place.pointer, &value, place.is_unaligned)?;
            }
            Statement::Bulk(local, bulk, operands) => {
                let (value, ty) = self.bulk(*bulk, operands)?;
                self.assign(*local, value, ty)?;
            }
            Statement::Vector(local, vector) => {
                let own = self.type_of(*local)?;
                let value = self.vector(vector, own)?;
                self.set(*local, value);
            }
            Statement::Call(local, callee, operands) => {
                let result = self.type_of(*local)?;
                let value = self.call(callee, operands, result)?;
                self.set(*local, value);
            }
            Statement::ReadConstant(local, witness, trait_name, index) => {
                let ty = self.type_of(*local)?;
                let value = match self.generic(witness)? {
                    Witness::Known(witness) => {
                        self.emitter
                            .constant(&mut self.code, witness, trait_name, *index, ty)?
                    }
                    Witness::Table(pointer, part) => {
                        let name = self.emitter.dispatch(Dispatch {
                            trait_name: trait_name.clone(),
                            part,
                            purpose: Purpose::Constant(*index, ty),
                        });
                        self.call_named(&name, vec![format!("ptr {pointer}")], Vec::new(), ty)?
                    }
                };
                self.set(*local, value);
            }
            Statement::Storage(local, ty, body) => self.storage(*local, *ty, body)?,
            Statement::WithWitness(opened) => self.with_witness(opened)?,
            Statement::Cond(condition, on_true, on_false) => {
                let (condition, ty) = self.scalar_operand(condition)?;
                if self.scalar(ty)? != BOOL {
                    return Err("a condition isn't a `bool`".into());
                }
                let (yes, no, end) = (self.label("yes"), self.label("no"), self.label("end"));
                self.code
                    .line(format_args!("br i1 {condition}, label %{yes}, label %{no}"));
                let mut is_live = false;
                for (label, body) in [(yes, on_true), (no, on_false)] {
                    is_live |= self.arm(label, body, &end)?;
                }
                self.joins(end, is_live);
            }
            Statement::Switch(operand, arms, otherwise) => self.switch(operand, arms, otherwise)?,
            Statement::Block(body) => self.scope(false, body)?,
            Statement::Loop(body) => self.scope(true, body)?,
            Statement::Exit(depth) => {
                let count = self.scopes.len();
                let index = count.checked_sub(depth + 1);
                let index = index.ok_or("an exit leaves the function")?;
                let scope = &mut self.scopes[index];
                scope.is_left = true;
                let (label, storages) = (scope.label.clone(), scope.storages);
                for it in self.storages[storages..].to_vec().iter().rev() {
                    self.ends_storage(it);
                }
                self.code.goes_to(&label);
                self.is_live = false;
            }
            Statement::Return(operand) => {
                let (value, ty) = self.operand(operand)?;
                self.same(ty, self.result)?;
                let form = self.emitter.form(self.result)?;
                value::give(&mut self.code, &form, &value);
                self.is_live = false;
            }
            Statement::Abort => {
                self.code.line(format_args!("call void @mir2llvm_abort()"));
                self.code.line(format_args!("unreachable"));
                self.is_live = false;
            }
            Statement::Unreachable => {
                self.code.never();
                self.is_live = false;
            }
        }
        Ok(())
    }

    /// Writes one way of several, and says whether it gets to the end.
    fn arm(&mut self, label: String, body: &[Statement], end: &str) -> Result<bool> {
        self.code.starts(label);
        self.is_live = true;
        self.statements(body)?;
        if self.is_live {
            self.code.goes_to(end);
        }
        Ok(self.is_live)
    }

    fn joins(&mut self, end: String, is_live: bool) {
        self.is_live = is_live;
        if is_live {
            self.code.starts(end);
        }
    }

    fn ends_storage(&mut self, storage: &str) {
        self.code.line(format_args!(
            "call void @llvm.lifetime.end.p0(ptr {storage})"
        ));
    }

    fn storage(&mut self, local: usize, ty: Ty, body: &[Statement]) -> Result<()> {
        let ty = self.resolve(ty)?;
        let layout = self.emitter.layout(ty)?;
        let room = self.fresh(&layout);
        self.code.line(format_args!(
            "call void @llvm.lifetime.start.p0(ptr {room})"
        ));
        let pointer = self.emitter.types.intern(Type::RawPointer);
        self.assign(local, Value::one(room.clone()), pointer)?;
        self.storages.push(room);
        self.statements(body)?;
        if let Some(room) = self.storages.pop()
            && self.is_live
        {
            self.ends_storage(&room);
        }
        Ok(())
    }

    fn switch(
        &mut self,
        operand: &Operand,
        arms: &[(Vec<u128>, Vec<Statement>)],
        otherwise: &[Statement],
    ) -> Result<()> {
        let (value, ty) = self.scalar_operand(operand)?;
        let scalar = self.scalar(ty)?;
        let stored = scalar.stored();
        if !matches!(stored.kind, Kind::Int { .. }) || stored.lanes.is_some() {
            return Err("a switch isn't on an integer".into());
        }
        let value = value::to_stored(&mut self.code, scalar, &value);
        let ty = stored.text();
        let (other, end) = (self.label("other"), self.label("end"));
        let mut labels = Vec::new();
        let mut table = String::new();
        for (keys, _) in arms {
            let label = self.label("case");
            for &key in keys {
                // One that the type can't have is never there.
                if let Ok(key) = literal(stored, key) {
                    let _ = write!(table, " {ty} {key}, label %{label}");
                }
            }
            labels.push(label);
        }
        self.code.line(format_args!(
            "switch {ty} {value}, label %{other} [{table} ]"
        ));
        let mut is_live = false;
        for (label, (_, body)) in labels.into_iter().zip(arms) {
            is_live |= self.arm(label, body, &end)?;
        }
        is_live |= self.arm(other, otherwise, &end)?;
        self.joins(end, is_live);
        Ok(())
    }

    fn scope(&mut self, is_loop: bool, body: &[Statement]) -> Result<()> {
        let label = self.label(if is_loop { "loop" } else { "end" });
        self.scopes.push(Scope {
            is_loop,
            label: label.clone(),
            is_left: false,
            storages: self.storages.len(),
        });
        if is_loop {
            self.code.goes_to(&label);
            self.code.starts(label.clone());
        }
        self.statements(body)?;
        let scope = self.scopes.pop().ok_or("a scope ends twice")?;
        if self.is_live {
            self.code.goes_to(&label);
        }
        // A loop's end goes round again, so only an `exit` of a block around it gets any further.
        let is_live = !scope.is_loop && (scope.is_left || self.is_live);
        self.joins(label, is_live);
        Ok(())
    }

    /// Writes the body once for each type that the `dyn` can hide.
    fn with_witness(&mut self, opened: &Opened) -> Result<()> {
        let (table, _) = self.scalar_operand(&opened.table)?;
        let (outer_terms, outer_locals) = (self.environment.len(), self.locals.len());
        if opened.witness != outer_terms {
            return Err("a witness's number isn't the next term's".into());
        }
        let (first, variables) = &opened.variables;
        if !variables.is_empty() && *first != outer_locals {
            return Err("a scope's variables aren't the next locals".into());
        }
        let own = outer_locals..outer_locals + variables.len();
        let once = once::find(&opened.body, own, 0);
        let id = self.table_field(&table, 0, U32);
        let (other, end) = (self.label("other"), self.label("end"));
        // Which arms there are is only known after each.
        let before = std::mem::take(&mut self.code.text);
        let mut cases = String::new();
        let mut is_live = false;
        for (number, witness) in self.emitter.candidates(&opened.trait_name, None)? {
            self.environment.push(Ok(witness));
            self.emitter
                .types
                .add_terms(&opened.terms, &mut self.environment, 0);
            let fits = arms::fits(
                self.emitter.types,
                &mut self.emitter.fits,
                &opened.body,
                &self.environment,
            );
            if fits {
                self.check_terms()?;
                self.add_locals(variables, once.clone())?;
                let label = self.label("table");
                let _ = write!(cases, " i32 {number}, label %{label}");
                is_live |= self.arm(label, &opened.body, &end)?;
                self.locals.truncate(outer_locals);
            }
            self.environment.truncate(outer_terms);
        }
        let arms = std::mem::replace(&mut self.code.text, before);
        self.code
            .line(format_args!("switch i32 {id}, label %{other} [{cases} ]"));
        self.code.text += &arms;
        self.code.starts(other);
        self.code.line(format_args!("call void @mir2llvm_abort()"));
        self.code.line(format_args!("unreachable"));
        self.joins(end, is_live);
        Ok(())
    }

    fn bulk(&mut self, bulk: Bulk, operands: &[Operand]) -> Result<(Value, Id)> {
        let [first, second, size] = operands else {
            return Err("a bulk operation doesn't have three operands".into());
        };
        let mut values = Vec::new();
        let expected = if bulk == Bulk::Fill { U8 } else { POINTER };
        for (operand, expected) in [(first, POINTER), (second, expected), (size, U64)] {
            let (value, ty) = self.scalar_operand(operand)?;
            if self.scalar(ty)? != expected {
                return Err("a bulk operation has another operand".into());
            }
            values.push(value);
        }
        let [first, second, size] = [&values[0], &values[1], &values[2]];
        let code = &mut self.code;
        match bulk {
            Bulk::Copy => code.line(format_args!(
                "call void @llvm.memmove.p0.p0.i64(ptr {first}, ptr {second}, i64 {size}, i1 false)"
            )),
            Bulk::CopyNonoverlapping => code.line(format_args!(
                "call void @llvm.memcpy.p0.p0.i64(ptr {first}, ptr {second}, i64 {size}, i1 false)"
            )),
            Bulk::Fill => code.line(format_args!(
                "call void @llvm.memset.p0.i64(ptr {first}, i8 {second}, i64 {size}, i1 false)"
            )),
            Bulk::Compare => {
                let order = code.value(format_args!(
                    "call i32 @memcmp(ptr {first}, ptr {second}, i64 {size})"
                ));
                let order = code.three_way(Scalar::integer(32, true), &order, "0");
                let ty = self.emitter.types.intern(Type::Int(Int::I8));
                return Ok((Value::one(order), ty));
            }
        }
        Ok((Value::unit(), self.unit()))
    }

    // ---- What code a call runs

    fn generic(&mut self, generic: &Generic) -> Result<Witness> {
        Ok(match generic {
            Generic::Known(term) => Witness::Known(self.term(*term)?),
            Generic::Table(operand) => Witness::Table(self.scalar_operand(operand)?.0, None),
            Generic::TablePart(operand, part) => {
                Witness::Table(self.scalar_operand(operand)?.0, Some(*part))
            }
        })
    }

    /// Rattle gives a table no generic arguments, so only a `with_witness` opens one.
    fn known(&self, generics: &[Generic]) -> Result<Vec<Id>> {
        generics
            .iter()
            .map(|generic| match generic {
                Generic::Known(term) => self.term(*term),
                _ => Err("a table is a generic argument".into()),
            })
            .collect()
    }

    fn call(&mut self, callee: &Callee, operands: &[Operand], result: Id) -> Result<Value> {
        let mut values = Vec::new();
        let mut types = Vec::new();
        for operand in operands {
            let (value, ty) = self.operand(operand)?;
            values.push(value);
            types.push(ty);
        }
        let (name, first) = self.callee(callee, &types, result)?;
        let mut arguments = Vec::new();
        for (value, &ty) in values.iter().zip(&types) {
            let form = self.emitter.form(ty)?;
            match (value, &form.leaves, &form.words) {
                (Value::Leaves(values), Some(leaves), _) => {
                    let typed = |(leaf, value): (&crate::form::Leaf, &String)| {
                        format!("{} {value}", leaf.scalar.text())
                    };
                    arguments.extend(leaves.iter().zip(values).map(typed));
                }
                (Value::Any, _, Some(words)) => {
                    arguments.extend(words.iter().map(|it| format!("{} undef", it.1)));
                }
                _ => {
                    let pointer = self.address_of(ty, value)?;
                    arguments.extend(value::passed(&mut self.code, &form, &pointer));
                }
            }
        }
        let first = first.map(|it| format!("ptr {it}")).into_iter().collect();
        self.call_named(&name, first, arguments, result)
    }

    /// Calls by LLVM's name or a pointer. The address for a large result goes after the `first` arguments.
    fn call_named(
        &mut self,
        name: &str,
        first: Vec<String>,
        arguments: Vec<String>,
        result: Id,
    ) -> Result<Value> {
        let form = self.emitter.form(result)?;
        let signature = self.emitter.signature(&[], result)?;
        let to = match form.leaves {
            None => Some(self.target(result)?),
            Some(_) => None,
        };
        let mut all = first;
        if signature.is_result_in_memory {
            all.extend(to.iter().map(|it| format!("ptr {it}")));
        }
        all.extend(arguments);
        let ty = &signature.result;
        let call = format!("call fastcc {ty} {name}({})", all.join(", "));
        let registers = if ty == "void" {
            self.code.line(format_args!("{call}"));
            Vec::new()
        } else {
            let value = self.code.value(format_args!("{call}"));
            let count = form.registers().map_or(0, |it| it.len());
            value::split(&mut self.code, ty, count, value)
        };
        Ok(match to {
            None => Value::Leaves(registers),
            Some(pointer) => {
                value::put(&mut self.code, &form, &registers, &pointer);
                Value::Memory {
                    pointer,
                    is_fixed: true,
                }
            }
        })
    }

    /// What to call, and a table to give it first.
    fn callee(
        &mut self,
        callee: &Callee,
        parameters: &[Id],
        result: Id,
    ) -> Result<(String, Option<String>)> {
        let (path, arguments) = match callee {
            Callee::Function(path, arguments) => (path.clone(), self.known(arguments)?),
            Callee::Method(witness, trait_name, index, more) => {
                let more = self.known(more)?;
                match self.generic(witness)? {
                    Witness::Known(witness) => self
                        .emitter
                        .types
                        .method(witness, trait_name, *index, &more)?,
                    Witness::Table(pointer, part) => {
                        let name = self.emitter.dispatch(Dispatch {
                            trait_name: trait_name.clone(),
                            part,
                            purpose: Purpose::Call(Method {
                                index: *index,
                                more,
                                parameters: parameters.to_vec(),
                                result,
                            }),
                        });
                        return Ok((name, Some(pointer)));
                    }
                }
            }
            // Its type is what the call says, as in Rattle.
            Callee::Indirect(operand) => return Ok((self.scalar_operand(operand)?.0, None)),
        };
        let (own, own_result) = self.emitter.types_of(&path, &arguments)?;
        if !self.emitter.are_same(&own, parameters) {
            return Err(format!("a call of {path} has other arguments"));
        }
        self.same(result, own_result)?;
        Ok((self.emitter.function(&path, &arguments)?, None))
    }

    fn function_pointer(&mut self, callee: &Callee) -> Result<String> {
        let (path, arguments) = match callee {
            Callee::Indirect(operand) => return Ok(self.scalar_operand(operand)?.0),
            Callee::Function(path, arguments) => (path.clone(), self.known(arguments)?),
            Callee::Method(witness, trait_name, index, more) => {
                let more = self.known(more)?;
                match self.generic(witness)? {
                    Witness::Known(witness) => self
                        .emitter
                        .types
                        .method(witness, trait_name, *index, &more)?,
                    Witness::Table(pointer, part) => {
                        let result = self.unit();
                        let name = self.emitter.dispatch(Dispatch {
                            trait_name: trait_name.clone(),
                            part,
                            purpose: Purpose::Pointer(Method {
                                index: *index,
                                more,
                                parameters: Vec::new(),
                                result,
                            }),
                        });
                        return Ok(self
                            .code
                            .value(format_args!("call fastcc ptr {name}(ptr {pointer})")));
                    }
                }
            }
        };
        self.emitter.function(&path, &arguments)
    }

    /// The number at an offset of a table.
    fn table_field(&mut self, table: &str, offset: u64, scalar: Scalar) -> String {
        let from = value::at(&mut self.code, table, offset);
        self.code
            .value(format_args!("load {}, ptr {from}, align 8", scalar.text()))
    }

    // ---- Values

    /// An operand as it is, also where the statement is of lanes.
    pub fn operand(&mut self, operand: &Operand) -> Result<(Value, Id)> {
        match *operand {
            Operand::Copy(local) => {
                let ty = self.type_of(local)?;
                Ok((self.get(local)?, ty))
            }
            Operand::Constant(bits, ty) => {
                let ty = self.resolve(ty)?;
                Ok((self.constant(bits, ty)?, ty))
            }
        }
    }

    fn constant(&mut self, bits: u128, ty: Id) -> Result<Value> {
        let wrong = format!("{bits} isn't a {}", self.emitter.types.name(ty));
        match self.emitter.types.get(ty) {
            Type::Unit if bits == 0 => return Ok(Value::unit()),
            Type::MaybeUninit(_) if bits == 0 => {
                let form = self.emitter.form(ty)?;
                let any = |it: &Vec<_>| Value::Leaves(vec!["undef".into(); it.len()]);
                return Ok(form.leaves.as_ref().map_or(Value::Any, any));
            }
            Type::NonNull => return Err(wrong),
            _ => {}
        }
        let scalar = Scalar::of(self.emitter.types, ty).filter(|it| it.lanes.is_none());
        let scalar = scalar.ok_or_else(|| wrong.clone())?;
        let number = literal(scalar.stored(), bits)?;
        Ok(Value::one(match scalar.kind {
            Kind::Bool if bits < 2 => (bits == 1).to_string(),
            Kind::Bool => return Err(wrong),
            Kind::Int { .. } => number,
            Kind::Float(_) => format!("bitcast (i{} {number} to {})", scalar.bits(), scalar.text()),
            Kind::Pointer if bits == 0 => "null".into(),
            Kind::Pointer => format!("inttoptr (i64 {number} to ptr)"),
        }))
    }

    /// An operand in one register. Within `each_lane` that has all the lanes, and the type is a lane's.
    pub fn scalar_operand(&mut self, operand: &Operand) -> Result<(String, Id)> {
        let (value, ty) = self.operand(operand)?;
        let mut value = match value {
            Value::Leaves(mut values) if values.len() == 1 => values.remove(0),
            _ => {
                let name = self.emitter.types.name(ty);
                return Err(format!("no translation for an operator on a {name}"));
            }
        };
        let Some(count) = self.lanes else {
            return Ok((value, ty));
        };
        if let Type::Simd(lane, own) = *self.emitter.types.get(ty) {
            if count != own {
                return Err("two vectors have other numbers of lanes".into());
            }
            return Ok((value, lane));
        }
        let scalar = Scalar::of(self.emitter.types, ty).ok_or("a lane isn't a scalar")?;
        value = self.code.splat(scalar, &value, count);
        Ok((value, ty))
    }

    /// What registers of this type have. Within `each_lane` it is a vector of them.
    pub fn scalar(&self, ty: Id) -> Result<Scalar> {
        let scalar = Scalar::of(self.emitter.types, ty).ok_or_else(|| {
            let name = self.emitter.types.name(ty);
            format!("no translation for an operator on a {name}")
        })?;
        Ok(match self.lanes {
            Some(_) => Scalar {
                lanes: self.lanes,
                ..scalar
            },
            None => scalar,
        })
    }

    /// An operand of an operator, which has to be of the type that the operator says.
    fn operand_as(&mut self, ty: Ty, operand: &Operand) -> Result<(String, Scalar)> {
        let expected = self.resolve(ty)?;
        let (value, found) = self.scalar_operand(operand)?;
        self.same(found, expected)?;
        Ok((value, self.scalar(expected)?))
    }

    /// `hint` is the type of the local that it goes to, which the operators with one possible result don't need.
    pub fn rvalue(&mut self, rvalue: &Rvalue, hint: Id) -> Result<(Value, Id)> {
        let usize = self.emitter.types.intern(Type::Usize);
        let u32 = self.emitter.types.intern(Type::Int(Int::U32));
        let bool = self.emitter.types.intern(Type::Bool);
        let pointer = self.emitter.types.intern(Type::RawPointer);
        let (value, ty) = match rvalue {
            Rvalue::Unary(op, ty, operand) => {
                let (value, scalar) = self.operand_as(*ty, operand)?;
                let result = match op {
                    Unary::IsNan => bool,
                    // This gives a `float`, and the others may too.
                    _ => self.float_or(*ty, hint)?,
                };
                (self.code.unary(*op, scalar, &value)?, result)
            }
            Rvalue::Binary(op, ty, left, right) => {
                let (a, left) = self.operand_as(*ty, left)?;
                let (b, right) = self.scalar_operand(right)?;
                let right = self.scalar(right)?;
                let value = self.code.binary(*op, left, right, &a, &b)?;
                let result = match op {
                    Binary::Eq | Binary::Ne | Binary::Lt | Binary::Le | Binary::Gt | Binary::Ge => {
                        bool
                    }
                    Binary::ThreeWay => self.emitter.types.intern(Type::Int(Int::I8)),
                    _ => self.float_or(*ty, hint)?,
                };
                (value, result)
            }
            Rvalue::MulAdd(ty, operands) => {
                let mut values = Vec::new();
                let mut scalar = None;
                for operand in operands {
                    let (value, own) = self.operand_as(*ty, operand)?;
                    values.push(value);
                    scalar = Some(own);
                }
                let scalar = scalar.ok_or("`mul_add` has no operand")?;
                let operands = [&values[0], &values[1], &values[2]].map(String::as_str);
                (
                    self.code.mul_add(scalar, operands)?,
                    self.float_or(*ty, hint)?,
                )
            }
            Rvalue::Cast(kind, from, to, operand) => {
                let (value, from) = self.operand_as(*from, operand)?;
                let ty = self.resolve(*to)?;
                let to_scalar = self.scalar(ty)?;
                (
                    self.code.cast(*kind, from, to_scalar, &value)?,
                    self.float_or(*to, hint)?,
                )
            }
            // The NaN has bits already. MIR lets us choose which.
            Rvalue::ChooseBits(format, operand) => {
                let (value, _) = self.operand_as(Ty::MaybeNan(*format), operand)?;
                (value, self.resolve(Ty::Float(*format))?)
            }
            Rvalue::Operand(operand) if self.lanes.is_some() => self.scalar_operand(operand)?,
            _ if self.lanes.is_some() => {
                let text = format!("{rvalue:?}");
                let name = text.split(['(', ' ']).next().unwrap_or_default();
                return Err(format!("no translation for `{name}` in each lane"));
            }
            Rvalue::Operand(operand) => return self.operand(operand),
            Rvalue::Construct(ty, variant, operands) => {
                let ty = self.resolve(*ty)?;
                let parts = self.emitter.parts(ty, *variant)?;
                if operands.len() as u64 != parts.len() {
                    let name = self.emitter.types.name(ty);
                    return Err(format!("{name} has another number of fields"));
                }
                let mut values = Vec::new();
                for (index, operand) in operands.iter().enumerate() {
                    let (value, found) = self.operand(operand)?;
                    let (expected, _) = parts.get(index).ok_or("a value has too many fields")?;
                    self.same(found, expected)?;
                    values.push(value);
                }
                return Ok((self.build(ty, *variant, &values)?, ty));
            }
            Rvalue::Extract(operand, variant, index) => {
                let (value, ty) = self.operand(operand)?;
                return self.extract(value, ty, *variant, *index);
            }
            Rvalue::VariantOf(operand) => {
                let (value, ty) = self.operand(operand)?;
                let value = match value {
                    Value::Memory { pointer, .. } => self.variant(ty, &pointer, false)?,
                    // It has no size, or one variant.
                    _ => self.variant(ty, "undef", false)?,
                };
                (value, u32)
            }
            Rvalue::VariantAt(place) => {
                let place = self.place(place)?;
                (
                    self.variant(place.ty, &place.pointer, place.is_unaligned)?,
                    u32,
                )
            }
            Rvalue::Load(place) => {
                let place = self.place(place)?;
                return Ok((
                    self.load(place.ty, &place.pointer, place.is_unaligned)?,
                    place.ty,
                ));
            }
            Rvalue::AddressOf(place) => (self.place(place)?.pointer, pointer),
            Rvalue::SizeOf(ty) => {
                let ty = self.resolve(*ty)?;
                (self.emitter.layout(ty)?.size.to_string(), usize)
            }
            Rvalue::AlignOf(ty) => {
                let ty = self.resolve(*ty)?;
                (self.emitter.layout(ty)?.align.to_string(), usize)
            }
            Rvalue::SizeFrom(generic) => (self.size_or_align(generic, true)?, usize),
            Rvalue::AlignFrom(generic) => (self.size_or_align(generic, false)?, usize),
            Rvalue::ConstValue(term) => {
                let number = self.term(*term)?;
                (self.emitter.types.number(number)?.to_string(), usize)
            }
            Rvalue::IsSame(left, right) => {
                let (left, right) = (self.table_of(left)?, self.table_of(right)?);
                self.emitter.compares_tables();
                let left = self.table_field(&left, 0, U32);
                let right = self.table_field(&right, 0, U32);
                let value = self.code.value(format_args!("icmp eq i32 {left}, {right}"));
                (value, bool)
            }
            Rvalue::FunctionPointer(callee) => (self.function_pointer(callee)?, pointer),
            Rvalue::TablePointer(term) => {
                let witness = self.term(*term)?;
                (self.emitter.table_pointer(witness)?, pointer)
            }
            Rvalue::StaticPointer(path) => (self.emitter.static_name(path)?, pointer),
            Rvalue::ThreadLocalPointer(path) => {
                let name = self.emitter.thread_local_name(path)?;
                let value = self.code.value(format_args!(
                    "call ptr @llvm.threadlocal.address.p0(ptr {name})"
                ));
                (value, pointer)
            }
            Rvalue::Intrinsic(intrinsic, types, operands) => {
                return self.intrinsic(intrinsic, types, operands);
            }
        };
        Ok((Value::one(value), ty))
    }

    /// The type of an operator's result. A float's may be of the other kind, whose NaN has bits.
    fn float_or(&mut self, ty: Ty, hint: Id) -> Result<Id> {
        let ty = self.resolve(ty)?;
        let hint = match (self.lanes, self.emitter.types.get(hint)) {
            (Some(_), &Type::Simd(lane, _)) => lane,
            _ => hint,
        };
        let is_kind = |own: Id| match self.emitter.types.get(own) {
            Type::Float(format) | Type::MaybeNan(format) => Some(*format),
            _ => None,
        };
        Ok(match (is_kind(ty), is_kind(hint)) {
            (Some(own), Some(other)) if own == other => hint,
            _ => ty,
        })
    }

    fn size_or_align(&mut self, generic: &Generic, is_size: bool) -> Result<String> {
        match generic {
            // A trait's first part is its `Self`.
            Generic::TablePart(operand, 0) => {
                let (table, _) = self.scalar_operand(operand)?;
                Ok(self.table_field(&table, if is_size { 8 } else { 16 }, U64))
            }
            Generic::Known(term) => {
                let ty = self.term(*term)?;
                let layout = self.emitter.layout(ty)?;
                Ok(if is_size { layout.size } else { layout.align }.to_string())
            }
            _ => Err("no translation for the size of a table's other parts".into()),
        }
    }

    fn table_of(&mut self, generic: &Generic) -> Result<String> {
        match self.generic(generic)? {
            Witness::Known(witness) => self.emitter.table_pointer(witness),
            Witness::Table(pointer, None) => Ok(pointer),
            Witness::Table(..) => Err("no translation for `is_same` on a table's part".into()),
        }
    }

    // ---- Structs, enums, arrays and vectors

    /// Makes a value of its fields, whose types the caller has checked.
    pub fn build(&mut self, ty: Id, variant: usize, fields: &[Value]) -> Result<Value> {
        let form = self.emitter.form(ty)?;
        if let Some(scalar) = Scalar::of(self.emitter.types, ty) {
            // Only a vector has fields.
            let (whole, lane) = (scalar.text(), scalar.lane().text());
            let mut value = "poison".to_string();
            for (index, field) in fields.iter().enumerate() {
                let Value::Leaves(field) = field else {
                    return Err("a lane isn't a scalar".into());
                };
                let field = field.first().ok_or("a lane isn't a scalar")?;
                value = self.code.value(format_args!(
                    "insertelement {whole} {value}, {lane} {field}, i64 {index}"
                ));
            }
            return Ok(Value::one(value));
        }
        if form.leaves.is_some() {
            let leaves = fields.iter().flat_map(|it| match it {
                Value::Leaves(values) => values.clone(),
                _ => Vec::new(),
            });
            return Ok(Value::Leaves(leaves.collect()));
        }
        let layout = &form.layout;
        let is_missing = layout.tags.get(variant).is_some_and(Option::is_none)
            && layout.untagged != Some(variant);
        if is_missing {
            // It has a field with no values, so nothing gets here.
            self.code.line(format_args!("call void @mir2llvm_abort()"));
            return Ok(Value::Any);
        }
        let to = self.target(ty)?;
        let parts = self.emitter.parts(ty, variant)?;
        for (index, field) in fields.iter().enumerate() {
            let (own, offset) = parts.get(index).ok_or("a value has too many fields")?;
            let at = value::at(&mut self.code, &to, offset);
            self.store(own, &at, field, false)?;
        }
        if let Some((offset, size, tag)) = self.emitter.tag(ty, variant)? {
            let at = value::at(&mut self.code, &to, offset);
            let align = tag_align(layout, false);
            self.code.line(format_args!(
                "store i{} {tag}, ptr {at}, align {align}",
                8 * size
            ));
        }
        Ok(Value::Memory {
            pointer: to,
            is_fixed: true,
        })
    }

    fn extract(
        &mut self,
        value: Value,
        ty: Id,
        variant: usize,
        index: usize,
    ) -> Result<(Value, Id)> {
        let parts = self.emitter.parts(ty, variant)?;
        let missing = || format!("a value has no field {variant}.{index}");
        let (field, offset) = parts.get(index).ok_or_else(missing)?;
        if let Some(scalar) = Scalar::of(self.emitter.types, ty) {
            let Value::Leaves(values) = &value else {
                return Err(missing());
            };
            let whole = values.first().ok_or_else(missing)?;
            let value = self.code.value(format_args!(
                "extractelement {} {whole}, i64 {index}",
                scalar.text()
            ));
            return Ok((Value::one(value), field));
        }
        let form = self.emitter.form(field)?;
        let value = match value {
            Value::Leaves(values) => {
                let count = form.leaves.as_ref().map_or(0, Vec::len);
                let mut first = 0;
                // Those of an array are all alike, and there are few.
                for before in 0..if count == 0 { 0 } else { index } {
                    let (ty, _) = parts.get(before).ok_or_else(missing)?;
                    first += self.emitter.form(ty)?.leaves.as_ref().map_or(0, Vec::len);
                }
                let own = values.get(first..first + count).ok_or_else(missing)?;
                Value::Leaves(own.to_vec())
            }
            Value::Memory { pointer, is_fixed } => {
                let from = value::at(&mut self.code, &pointer, offset);
                match form.leaves {
                    Some(_) => self.load(field, &from, false)?,
                    None => Value::Memory {
                        pointer: from,
                        is_fixed,
                    },
                }
            }
            Value::Any => match &form.leaves {
                Some(leaves) => Value::Leaves(vec!["undef".into(); leaves.len()]),
                None => Value::Any,
            },
        };
        Ok((value, field))
    }

    /// Which variant is at an address, by its tag.
    ///
    /// The bytes there are a value of the type, so with `values` the tag's `!range` says that it is one of a variant's. In a niche,
    /// any other number stands for the variant without a tag, and then nothing is said.
    fn variant(&mut self, ty: Id, pointer: &str, is_unaligned: bool) -> Result<String> {
        match self.emitter.types.get(ty) {
            Type::Named(..) if !self.emitter.is_struct(ty)? => {}
            Type::Named(..) | Type::Array(..) | Type::Simd(..) => return Ok("0".into()),
            _ => {
                let name = self.emitter.types.name(ty);
                return Err(format!("{name} has no variants"));
            }
        }
        let layout = self.emitter.layout(ty)?;
        let tagged: Vec<(usize, u128)> = layout
            .tags
            .iter()
            .enumerate()
            .filter_map(|(variant, tag)| Some((variant, (*tag)?)))
            .collect();
        let Some(&(first, start)) = tagged.first() else {
            return Ok(match layout.untagged {
                Some(variant) => variant.to_string(),
                None => {
                    self.code.line(format_args!("call void @mir2llvm_abort()"));
                    "0".into()
                }
            });
        };
        let (offset, size) = layout.tag;
        let scalar = Scalar::integer(8 * size as u32, false);
        let own = scalar.text();
        let from = value::at(&mut self.code, pointer, offset);
        let align = tag_align(&layout, is_unaligned);
        let is_on = self.code.facts().values && layout.untagged.is_none();
        let least = tagged.iter().map(|it| it.1).min().unwrap_or(0);
        let most = tagged.iter().map(|it| it.1).max().unwrap_or(0);
        let mut range = String::new();
        // All numbers aren't a range to LLVM.
        if self.code.trusts(is_on) && most - least + 1 < 1 << (8 * size) {
            let short = planted!(self.code.options, ShortRange if most > least => 1, 0);
            let end = (most + 1 - short) % (1 << (8 * size));
            range = format!(", !range !{{{own} {least}, {own} {end}}}");
        }
        let tag = self
            .code
            .value(format_args!("load {own}, ptr {from}, align {align}{range}"));
        if is_on {
            let above = format!("{least}");
            let distance = self.code.value(format_args!("sub {own} {tag}, {above}"));
            self.code
                .checks(format_args!("icmp ule {own} {distance}, {}", most - least));
        }
        // Mostly the numbers go up with the variants.
        let modulus = 1u128 << (8 * size);
        let is_even = tagged
            .iter()
            .all(|&(variant, tag)| tag == (start + (variant - first) as u128) % modulus);
        let count = tagged.last().map_or(0, |it| it.0) - first + 1;
        if is_even && (layout.untagged.is_none() || count == tagged.len()) {
            let distance = match start {
                0 => tag,
                _ => self.code.value(format_args!("sub {own} {tag}, {start}")),
            };
            let number = self.code.resize(scalar, U32, &distance);
            let number = match first {
                0 => number,
                _ => self.code.value(format_args!("add i32 {number}, {first}")),
            };
            return Ok(match layout.untagged {
                None => number,
                Some(other) => {
                    let has_tag = self
                        .code
                        .value(format_args!("icmp ult {own} {distance}, {count}"));
                    self.code.value(format_args!(
                        "select i1 {has_tag}, i32 {number}, i32 {other}"
                    ))
                }
            });
        }
        let mut number = layout.untagged.unwrap_or(first).to_string();
        for &(variant, own_tag) in &tagged {
            if layout.untagged.is_none() && variant == first {
                continue;
            }
            let is_it = self
                .code
                .value(format_args!("icmp eq {own} {tag}, {own_tag}"));
            number = self.code.value(format_args!(
                "select i1 {is_it}, i32 {variant}, i32 {number}"
            ));
        }
        Ok(number)
    }

    // ---- Places

    fn place(&mut self, place: &Place) -> Result<Address> {
        let (pointer, found) = self.scalar_operand(&place.pointer)?;
        if self.scalar(found)? != POINTER {
            return Err("a place isn't at a pointer".into());
        }
        let mut at = Address {
            pointer,
            ty: self.resolve(place.ty)?,
            is_unaligned: false,
        };
        // Bytes that no instruction adds yet.
        let mut offset = 0;
        for projection in &place.projections {
            match projection {
                Projection::Unaligned => at.is_unaligned = true,
                Projection::Field(variant, index) => {
                    let parts = self.emitter.parts(at.ty, *variant)?;
                    let part = parts.get(*index);
                    let (field, more) =
                        part.ok_or(format!("a place has no field {variant}.{index}"))?;
                    offset += more;
                    at.ty = field;
                }
                Projection::Further(count) => {
                    at.pointer = value::at(&mut self.code, &at.pointer, offset);
                    offset = 0;
                    self.step(&mut at, count)?;
                }
                Projection::Element(index) => {
                    at.pointer = value::at(&mut self.code, &at.pointer, offset);
                    offset = 0;
                    let (Type::Array(element, _) | Type::Simd(element, _)) =
                        *self.emitter.types.get(at.ty)
                    else {
                        let name = self.emitter.types.name(at.ty);
                        return Err(format!("{name} isn't an array"));
                    };
                    at.ty = element;
                    self.step(&mut at, index)?;
                }
            }
        }
        at.pointer = value::at(&mut self.code, &at.pointer, offset);
        Ok(at)
    }

    /// Goes on by some values of the place's type.
    fn step(&mut self, at: &mut Address, count: &Operand) -> Result<()> {
        let (count, ty) = self.scalar_operand(count)?;
        if !matches!(self.emitter.types.get(ty), Type::Usize | Type::Isize) {
            return Err("an index isn't a `usize` or an `isize`".into());
        }
        let size = self.emitter.layout(at.ty)?.size;
        let count = planted!(self.code.options, Bounds
            => self.code.value(format_args!("add i64 {count}, 1")), count);
        if size > 0 {
            at.pointer = self.code.value(format_args!(
                "getelementptr [{size} x i8], ptr {}, i64 {count}",
                at.pointer
            ));
        }
        Ok(())
    }
}

/// The alignment that a tag surely has. One in the middle of a struct's valid numbers may have less than its size, and Rattle
/// proves no more than a pointer's.
fn tag_align(layout: &Layout, is_unaligned: bool) -> u64 {
    let (offset, size) = layout.tag;
    if !is_unaligned && offset % size == 0 && layout.align >= size && size <= 8 {
        size
    } else {
        1
    }
}
