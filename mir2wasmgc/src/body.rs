//! Writes a function's body. `logic/semantics/denotation/src` in Rattle says what each statement does.
//!
//! The same walk runs twice. The first time finds what each pointer leads to, and writes nothing. The second time knows that from
//! the start.

use crate::emit::Emitter;
use crate::ir::{Expr, Statement as To, Val};
use crate::memory::{self, Code, Lead, Place as At};
use crate::ops;
use crate::shape::{Class, Form, Leaf, Shape, ShapeId, Unit};
use rattle_ir::layout::Layout;
use rattle_ir::syntax::*;
use rattle_ir::types::{Environment, Id, Result, Type, lookup};
use rattle_typed::facts::{ADDRESS, Facts, Sum};
use rattle_typed::flow::Flow;
use rattle_typed::vars::Var;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use wasm_encoder::{Instruction as I, ValType};

/// A value: the code of each of its parts, which the first walk has none of, and what its pointers lead to.
#[derive(Clone, Debug)]
pub struct Value {
    pub ty: Id,
    pub vars: Vec<Var>,
    pub parts: Vec<Val>,
    /// What else is known of a number of bytes, or of an address.
    pub sum: Option<Sum>,
}

impl Value {
    pub fn new(ty: Id, vars: Vec<Var>, parts: Vec<Val>) -> Value {
        Value {
            ty,
            vars,
            parts,
            sum: None,
        }
    }

    fn one(&self) -> Expr {
        let first = self.parts.first().and_then(|it| it.code.first());
        first.cloned().unwrap_or(Expr::I32(0))
    }

    fn name(&self) -> &str {
        self.parts.first().map_or("", |it| &it.name)
    }

    fn names(&self) -> Vec<String> {
        self.parts.iter().map(|it| it.name.clone()).collect()
    }

    fn codes(&self) -> Vec<Vec<Expr>> {
        self.parts.iter().map(|it| it.code.clone()).collect()
    }
}

/// A place in memory.
struct Address {
    /// Where it is, which the first walk doesn't know.
    at: At,
    ty: Id,
    /// What the pointers there lead to.
    vars: Vec<Var>,
    /// The pointer that it is at or after, if it isn't a field of what that leads to.
    whole: Option<Value>,
    /// The field that it is, by the shape of its struct, its variant and its number.
    field: Option<(ShapeId, usize, usize)>,
    /// Whether it isn't where the pointer is.
    is_after: bool,
    /// The bytes there are those of an integer.
    is_bytes: bool,
}

pub struct Body<'e, 't, 'p> {
    pub emitter: &'e mut Emitter<'t, 'p>,
    pub environment: Environment,
    pub locals: Vec<Id>,
    pub flow: Rc<Flow>,
    /// What each storage has that is locals and not memory, by the MIR's local with its address.
    pub plain: HashMap<usize, Value>,
    /// What the pointers in each storage lead to.
    pub storages: HashMap<*const Statement, Vec<Var>>,
    /// What the pointers of each of the flow's variables lead to.
    pub vars: Vec<Vec<Var>>,
    pub result: Id,
    pub result_vars: Vec<Var>,
    pub is_final: bool,
    pub code: Code,
    /// The locals of each part of the variables that have some.
    pub held: HashMap<usize, Vec<Vec<u32>>>,
    /// What has a name, and the pointer that it is.
    pub named: HashMap<String, (Vec<Expr>, Option<Var>)>,
    /// The label of each block and loop around here.
    pub scopes: Vec<usize>,
    pub facts: Facts,
}

pub fn ends(statements: &[Statement]) -> bool {
    matches!(
        statements.last(),
        Some(Statement::Return(_) | Statement::Abort | Statement::Unreachable | Statement::Exit(_))
    )
}

fn wrapped(it: Expr) -> Expr {
    match it {
        Expr::I64(it) => Expr::I32(it as i32),
        it => Expr::op(I::I32WrapI64, [it]),
    }
}

fn plus(a: Expr, b: Expr) -> Expr {
    match (a, b) {
        (it, Expr::I32(0)) | (Expr::I32(0), it) => it,
        (Expr::I32(a), Expr::I32(b)) => Expr::I32(a.wrapping_add(b)),
        (a, b) => Expr::op(I::I32Add, [a, b]),
    }
}

impl Body<'_, '_, '_> {
    pub fn run(&mut self, statements: &[Statement]) -> Result<()> {
        self.scopes.clear();
        self.facts.clear();
        self.plain.clear();
        self.statements(statements)
    }

    fn push(&mut self, it: To) {
        if self.is_final {
            self.code.push(it);
        }
    }

    /// The statements of a branch or a loop, on the way to which other ones may or may not have run.
    fn inner(&mut self, statements: &[Statement]) -> Result<Vec<To>> {
        let outer = std::mem::take(&mut self.code.statements);
        let given = self.statements(statements);
        let own = std::mem::replace(&mut self.code.statements, outer);
        self.facts.clear();
        given.map(|()| own)
    }

    fn statements(&mut self, statements: &[Statement]) -> Result<()> {
        statements.iter().try_for_each(|it| self.statement(it))
    }

    fn local(&self, index: usize) -> Result<Id> {
        let own = self.locals.get(index).copied();
        own.ok_or(format!("there is no local _{index}"))
    }

    fn resolve(&mut self, ty: Ty) -> Result<Id> {
        self.emitter.types.resolve(ty, &self.environment)
    }

    fn intern(&mut self, ty: Type) -> Id {
        self.emitter.types.intern(ty)
    }

    fn form(&mut self, ty: Id) -> Result<Rc<Form>> {
        self.emitter.form(ty)
    }

    fn name(&self, ty: Id) -> String {
        self.emitter.types.name(ty)
    }

    fn is_pointer(&self, ty: Id) -> bool {
        matches!(self.emitter.types.get(ty), Type::RawPointer | Type::NonNull)
    }

    fn is_double(&self, ty: Id) -> bool {
        matches!(self.emitter.types.get(ty), Type::Int(Int::U128 | Int::I128))
    }

    fn same(&self, found: Id, expected: Id) -> Result<()> {
        if found == expected || (self.is_pointer(found) && self.is_pointer(expected)) {
            return Ok(());
        }
        Err(format!(
            "a value is a {}, and not a {}",
            self.name(found),
            self.name(expected)
        ))
    }

    /// An expression as one that can be there often.
    fn atom(&mut self, ty: ValType, it: Expr) -> Expr {
        match it.is_atom() {
            true => it,
            false => self.code.hold(ty, it),
        }
    }

    // ---- Variables

    /// The locals of one of the flow's variables.
    pub fn variable(&mut self, variable: usize) -> Result<Vec<Vec<u32>>> {
        if let Some(it) = self.held.get(&variable) {
            return Ok(it.clone());
        }
        let ty = self.local(self.flow.variables[variable].0)?;
        let vars = self.vars[variable].clone();
        let all = self.new_locals(ty, &vars, &format!("v{variable}"))?;
        self.held.insert(variable, all.clone());
        Ok(all)
    }

    fn new_locals(&mut self, ty: Id, vars: &[Var], name: &str) -> Result<Vec<Vec<u32>>> {
        let reps = self.emitter.reps_of(ty, vars)?;
        let Some((_, info)) = self.emitter.info(ty)? else {
            return Ok(Vec::new());
        };
        let mut all = Vec::new();
        for (at, (rep, part)) in reps.iter().zip(&info.parts).enumerate() {
            let types = rep.types().into_iter();
            let own: Vec<u32> = types.map(|it| self.code.local(it)).collect();
            let var = match (part.class, &part.pointers[..]) {
                (Class::Pointer, [one]) => Some(vars[*one]),
                _ => None,
            };
            let code = own.iter().map(|it| Expr::Local(*it)).collect();
            self.named.insert(format!("{name}_{at}"), (code, var));
            all.push(own);
        }
        Ok(all)
    }

    fn names_of(&mut self, ty: Id, name: &str) -> Result<Vec<String>> {
        let count = self.emitter.info(ty)?.map_or(0, |it| it.1.parts.len());
        Ok((0..count).map(|at| format!("{name}_{at}")).collect())
    }

    fn values_of(names: Vec<String>, held: Vec<Vec<u32>>) -> Vec<Val> {
        let mut held = held.into_iter();
        let mut code = move || {
            let own = held.next().unwrap_or_default();
            own.into_iter().map(Expr::Local).collect()
        };
        let one = |name| Val { name, code: code() };
        names.into_iter().map(one).collect()
    }

    /// Sets these locals, all at once.
    fn set_all(&mut self, to: Vec<u32>, values: Vec<Expr>) -> Result<()> {
        if to.len() != values.len() {
            return Err("a value has another number of locals".into());
        }
        // A later one may read what an earlier one would have changed.
        let mut clashes = false;
        for (at, it) in values.iter().enumerate() {
            it.each(&mut |it| clashes |= matches!(it, Expr::Local(it) if to[..at].contains(it)));
        }
        let mut held = Vec::new();
        for (&to, it) in to.iter().zip(values) {
            held.push(match clashes {
                true => self.code.hold(self.code.locals[to as usize], it),
                false => {
                    self.code.push(To::Set(to, it));
                    continue;
                }
            });
        }
        for (to, it) in to.into_iter().zip(held) {
            self.code.push(To::Set(to, it));
        }
        Ok(())
    }

    /// Gives the variable that a statement sets this value.
    fn set(&mut self, statement: &Statement, local: usize, value: Value) -> Result<()> {
        let own = self.local(local)?;
        self.same(value.ty, own)
            .map_err(|it| format!("at _{local}: {it}"))?;
        let variable = self.flow.write(statement)?;
        let vars = self.vars[variable].clone();
        self.emitter
            .share(own, &vars, &value.vars)
            .map_err(|it| format!("at _{local}: {it}"))?;
        let names = self.names_of(own, &format!("v{variable}"))?;
        if value.parts.len() != names.len() {
            return Err("a value has another number of parts".into());
        }
        self.facts.sets(&names, &value.names(), value.sum.clone());
        if let ([name], [it]) = (&names[..], &value.parts[..])
            && self.flow.is_set_once(variable)
        {
            self.facts.fix(name, value.sum.clone(), &it.name);
        }
        if !self.is_final {
            return Ok(());
        }
        let codes = self.emitter.codes(&value, &vars)?;
        let to = self.variable(variable)?;
        self.set_all(to.concat(), codes.concat())
    }

    /// The pointers of the variable that a statement sets.
    fn target(&self, statement: &Statement) -> Result<Vec<Var>> {
        let variable = self.flow.write(statement)?;
        Ok(self.vars[variable].clone())
    }

    // ---- Statements

    fn statement(&mut self, statement: &Statement) -> Result<()> {
        match statement {
            Statement::Assign(local, rvalue) => {
                let hint = self.local(*local)?;
                let to = self.target(statement)?;
                let value = self.rvalue(rvalue, hint, &to)?;
                self.set(statement, *local, value)?;
            }
            Statement::Store(place, operand) if self.is_plain(place) => {
                let own = self.plain_at(place)?;
                let value = self.operand(operand)?;
                self.same(value.ty, own.ty)?;
                self.emitter.share(own.ty, &own.vars, &value.vars)?;
                // No value reads one of these: the statements that load from them give it to a local.
                self.facts.sets(&own.names(), &value.names(), None);
                if self.is_final {
                    let codes = self.emitter.codes(&value, &own.vars)?;
                    let to = own.codes().concat().into_iter().map(|it| match it {
                        Expr::Local(it) => Ok(it),
                        _ => Err("a storage isn't locals".to_string()),
                    });
                    self.set_all(to.collect::<Result<_>>()?, codes.concat())?;
                }
            }
            Statement::Store(place, operand) => {
                let at = self.place(place)?;
                let value = self.operand(operand)?;
                self.store(&at, &value)?;
            }
            Statement::Bulk(local, bulk, operands) => {
                let value = self.bulk(*bulk, operands)?;
                self.set(statement, *local, value)?;
            }
            Statement::Vector(local, vector) => {
                let ty = self.local(*local)?;
                let value = self.vector(ty, vector)?;
                self.set(statement, *local, value)?;
            }
            Statement::Call(local, callee, operands) => {
                self.call(statement, *local, callee, operands)?;
            }
            Statement::ReadConstant(local, witness, trait_name, index) => {
                let Generic::Known(term) = witness else {
                    return Err("no translation for a constant of a `dyn`".into());
                };
                let ty = self.local(*local)?;
                let witness = lookup(&self.environment, *term)?;
                let value = self.emitter.constant_of(witness, trait_name, *index, ty)?;
                self.set(statement, *local, value)?;
            }
            Statement::Storage(local, ty, body) => {
                let ty = self.resolve(*ty)?;
                // The first walk knows in the end what those of this one lead to from the start.
                let key = statement as *const Statement;
                let own = match self.storages.get(&key) {
                    Some(it) => it.clone(),
                    None => self.emitter.fresh_of(ty)?,
                };
                self.storages.insert(key, own.clone());
                if self.flow.is_plain(*local) && self.can_be_locals(ty)? {
                    let name = format!("s{local}");
                    let names = self.names_of(ty, &name)?;
                    let held = match self.is_final {
                        true => self.new_locals(ty, &own, &name)?,
                        false => Vec::new(),
                    };
                    let value = Value::new(ty, own, Self::values_of(names, held));
                    self.plain.insert(*local, value);
                    return self.statements(body);
                }
                let value = self.storage(ty, &own, self.target(statement)?[0])?;
                self.set(statement, *local, value)?;
                self.statements(body)?;
            }
            Statement::WithWitness(_) => return Err("no translation for a `dyn`".into()),
            Statement::Cond(condition, on_true, on_false) => {
                let condition = self.operand(condition)?;
                if *self.emitter.types.get(condition.ty) != Type::Bool {
                    return Err("a condition isn't a `bool`".into());
                }
                let on_true = self.inner(on_true)?;
                let on_false = self.inner(on_false)?;
                self.push(To::If(condition.one(), on_true, on_false));
            }
            Statement::Switch(operand, arms, otherwise) => {
                self.switch(operand, arms, otherwise)?;
            }
            Statement::Block(body) => {
                let label = self.code.label();
                self.scopes.push(label);
                let body = self.inner(body)?;
                self.scopes.pop();
                self.push(To::Block(label, body));
            }
            Statement::Loop(body) => {
                let label = self.code.label();
                self.scopes.push(label);
                self.facts.clear();
                let mut own = self.inner(body)?;
                self.scopes.pop();
                if !ends(body) {
                    own.push(To::Jump(label));
                }
                self.push(To::Loop(label, own));
            }
            Statement::Exit(depth) => {
                let label = self.scopes.iter().rev().nth(*depth);
                let label = *label.ok_or("an exit leaves the function")?;
                self.push(To::Jump(label));
            }
            Statement::Return(operand) => {
                let value = self.operand(operand)?;
                self.same(value.ty, self.result)?;
                let vars = self.result_vars.clone();
                self.emitter.share(self.result, &vars, &value.vars)?;
                if self.is_final {
                    let codes = self.emitter.codes(&value, &vars)?;
                    self.code.push(To::Return(codes.concat()));
                }
            }
            // A page sees a `RuntimeError` for either.
            Statement::Abort | Statement::Unreachable => self.push(To::Unreachable),
        }
        Ok(())
    }

    /// Whether each part of a value is of one kind, so that locals can stand for memory with it, and a field for some of those.
    fn can_be_locals(&mut self, ty: Id) -> Result<bool> {
        let info = self.emitter.info(ty)?;
        Ok(info.is_none_or(|(_, info)| {
            let mut parts = info.parts.iter();
            parts.all(|it| it.class != Class::Array && it.pointers.len() < 2)
        }))
    }

    /// New memory for a value of this type.
    fn storage(&mut self, ty: Id, own: &[Var], to: Var) -> Result<Value> {
        let pointer = self.intern(Type::RawPointer);
        self.emitter.leads_to(to, ty, own)?;
        self.emitter.is_on(to, Unit::Collected)?;
        let Some((shape, _)) = self.emitter.info(ty)? else {
            return self.nowhere(to, pointer);
        };
        let mut code = Vec::new();
        if self.is_final {
            let (count, element) = self.emitter.shapes.element(shape);
            code = match self.emitter.lead(to)? {
                Lead::Elements(array) => {
                    let new = I::ArrayNewDefault(array);
                    vec![Expr::op(new, [Expr::I32(count as i32)]), Expr::I32(0)]
                }
                Lead::Object(_) => {
                    let zeros = self.emitter.zeros(element, own)?;
                    let new = self
                        .emitter
                        .new_object(&mut self.code, element, own, zeros)?;
                    vec![new]
                }
                _ => return Err("a storage is in no heap".into()),
            };
        }
        Ok(Value::new(pointer, vec![to], vec![Val::code(code)]))
    }

    /// A pointer to something without a size, which has some address that isn't 0.
    fn nowhere(&mut self, to: Var, ty: Id) -> Result<Value> {
        self.emitter.vars.count(to);
        let code = vec![Expr::Dangling(1)];
        Ok(Value::new(ty, vec![to], vec![Val::code(code)]))
    }

    fn switch(
        &mut self,
        operand: &Operand,
        arms: &[(Vec<u128>, Vec<Statement>)],
        otherwise: &[Statement],
    ) -> Result<()> {
        let value = self.operand(operand)?;
        let own = self.emitter.types.get(value.ty).clone();
        let leaf = Leaf::of(&own).filter(|it| matches!(it, Leaf::Bool | Leaf::Int(_)));
        let leaf = leaf.ok_or("a switch isn't on an integer")?;
        let mut bodies = Vec::new();
        for (_, body) in arms {
            bodies.push(self.inner(body)?);
        }
        let otherwise = self.inner(otherwise)?;
        if !self.is_final {
            return Ok(());
        }
        let count: usize = arms.iter().map(|it| it.0.len()).sum();
        let most = arms.iter().flat_map(|it| &it.0).max().map_or(0, |it| *it);
        let value = value.one();
        if count > 2 && most < 4 * count as u128 {
            let value = match leaf.value() {
                ValType::I64 => {
                    let end = most as i64 + 1;
                    let is_in = Expr::op(I::I64LtU, [value.clone(), Expr::I64(end)]);
                    Expr::op(I::Select, [wrapped(value), Expr::I32(end as i32), is_in])
                }
                // Rattle's keys are the bits of the number.
                _ => match leaf {
                    Leaf::Int(int) => ops::bits_of(int, value),
                    _ => value,
                },
            };
            let keys = arms
                .iter()
                .map(|it| it.0.iter().map(|it| *it as u32).collect());
            self.code
                .push(To::Switch(value, keys.zip(bodies).collect(), otherwise));
            return Ok(());
        }
        let equal = match leaf.value() {
            ValType::I64 => I::I64Eq,
            _ => I::I32Eq,
        };
        let mut rest = otherwise;
        for ((keys, _), body) in arms.iter().zip(bodies).rev() {
            let mut test = Expr::I32(0);
            for &bits in keys {
                let key = match leaf {
                    Leaf::Int(int) => ops::integer(int, bits)?.0,
                    _ => Expr::I32(bits as i32),
                };
                let own = Expr::op(equal.clone(), [value.clone(), key]);
                test = match test {
                    Expr::I32(0) => own,
                    test => Expr::op(I::I32Or, [test, own]),
                };
            }
            rest = vec![To::If(test, body, rest)];
        }
        self.code.statements.extend(rest);
        Ok(())
    }

    fn call(
        &mut self,
        statement: &Statement,
        local: usize,
        callee: &Callee,
        operands: &[Operand],
    ) -> Result<()> {
        let mut values = Vec::new();
        for operand in operands {
            values.push(self.operand(operand)?);
        }
        let instance = self.emitter.callee(callee, &self.environment)?;
        let path = &instance.0;
        let (parameters, result, vars) = self.emitter.scheme(path, &instance.1)?;
        if parameters.len() != values.len() {
            return Err(format!("a call of {path} has another number of arguments"));
        }
        let mut rest = &vars[..];
        for (value, &ty) in values.iter().zip(&parameters) {
            let count = self.form(ty)?.pointers;
            let (own, more) = rest
                .split_at_checked(count)
                .ok_or_else(|| format!("a call of {path} has other pointers"))?;
            rest = more;
            self.same(value.ty, ty)
                .and_then(|()| self.emitter.share(ty, own, &value.vars))
                .map_err(|it| format!("in a call of {path}: {it}"))?;
        }
        // What takes the result may know more of it than the function does.
        let variable = self.flow.write(statement)?;
        let own = self.vars[variable].clone();
        self.same(result, self.local(local)?)?;
        self.emitter
            .share(result, &own, rest)
            .map_err(|it| format!("in what a call of {path} gives: {it}"))?;
        let names = self.names_of(result, &format!("v{variable}"))?;
        self.facts.sets(&names, &[], None);
        if !self.is_final {
            return Ok(());
        }
        if self.emitter.only_frees(&instance) {
            return Ok(());
        }
        let function = self.emitter.function(&instance, &vars);
        let mut given = Vec::new();
        let mut start = 0;
        for (value, &ty) in values.iter().zip(&parameters) {
            let count = self.form(ty)?.pointers;
            let codes = self.emitter.codes(value, &vars[start..start + count])?;
            given.extend(codes.concat());
            start += count;
        }
        let to = self.variable(variable)?;
        let gives = self.emitter.reps_of(result, &vars[start..])?;
        if gives == self.emitter.reps_of(result, &own)? {
            self.code.push(match to.concat()[..] {
                [one] => To::Set(one, Expr::Call(function, given)),
                ref all => To::Call(all.to_vec(), function, given),
            });
        } else {
            let types: Vec<ValType> = gives.iter().flat_map(|it| it.types()).collect();
            let all = self.emitter.call(&mut self.code, function, &types, given);
            let mut all = all.into_iter();
            let mut parts = Vec::new();
            for it in &gives {
                let count = it.types().len();
                parts.push(Val::code(all.by_ref().take(count).collect()));
            }
            let value = Value::new(result, vars[start..].to_vec(), parts);
            let codes = self.emitter.codes(&value, &own)?;
            self.set_all(to.concat(), codes.concat())?;
        }
        let form = self.form(result)?;
        if form.is_enum && form.fields.is_empty() {
            self.code.push(To::Unreachable);
        }
        Ok(())
    }

    // ---- Memory

    /// Whether a place is in a storage that is locals.
    fn is_plain(&self, place: &Place) -> bool {
        matches!(&place.pointer, Operand::Copy(local) if self.plain.contains_key(local))
    }

    /// The locals of a place in such a storage.
    fn plain_at(&mut self, place: &Place) -> Result<Value> {
        let own = match &place.pointer {
            Operand::Copy(local) => self.plain.get(local).cloned(),
            _ => None,
        };
        let mut value = own.ok_or("a storage isn't locals")?;
        for it in &place.projections {
            let Projection::Field(variant, index) = it else {
                return Err("a storage of locals has only fields".into());
            };
            value = self.emitter.extract(&value, *variant, *index)?;
        }
        Ok(value)
    }

    fn place(&mut self, place: &Place) -> Result<Address> {
        let pointer = self.operand(&place.pointer)?;
        if !self.is_pointer(pointer.ty) {
            return Err("a place isn't at a pointer".into());
        }
        let ty = self.resolve(place.ty)?;
        let is_unaligned = |it: &Projection| matches!(it, Projection::Unaligned);
        if place.projections.iter().any(is_unaligned) {
            let leaf = Leaf::of(self.emitter.types.get(ty));
            // Only bytes are where an integer can be at any address.
            if matches!(leaf, Some(Leaf::Int(int)) if int.bits() > 8) {
                if place.projections.len() != 1 {
                    return Err("no translation for a part of an unaligned place".into());
                }
                let byte = self.intern(Type::Int(Int::U8));
                return Ok(Address {
                    is_bytes: true,
                    ty,
                    ..self.at(pointer, byte)?
                });
            }
        }
        let mut at = self.at(pointer, ty)?;
        for projection in &place.projections {
            match projection {
                Projection::Unaligned => {}
                Projection::Field(variant, number) => self.field(&mut at, *variant, *number)?,
                Projection::Further(count) => self.step(&mut at, count)?,
                Projection::Element(index) => {
                    let Type::Array(element, _) = *self.emitter.types.get(at.ty) else {
                        let name = self.name(at.ty);
                        return Err(format!("{name} isn't an array"));
                    };
                    at.ty = element;
                    at.field = None;
                    self.step(&mut at, index)?;
                }
            }
        }
        Ok(at)
    }

    /// The place that a pointer leads to.
    fn at(&mut self, pointer: Value, ty: Id) -> Result<Address> {
        let vars = self.emitter.fresh_of(ty)?;
        let var = pointer.vars[0];
        self.emitter.leads_to(var, ty, &vars)?;
        let at = match self.is_final && self.form(ty)?.shape.is_some() {
            true => {
                let codes = self.emitter.codes(&pointer, &[var])?;
                self.emitter.place_at(codes.concat(), var)?
            }
            false => At::Nothing,
        };
        Ok(Address {
            at,
            ty,
            vars,
            whole: Some(pointer),
            field: None,
            is_after: false,
            is_bytes: false,
        })
    }

    fn field(&mut self, at: &mut Address, variant: usize, number: usize) -> Result<()> {
        let missing = || format!("a place has no field {variant}.{number}");
        if let Type::Array(element, count) = *self.emitter.types.get(at.ty) {
            if variant != 0 || number as u64 >= count {
                return Err(missing());
            }
            at.ty = element;
            at.field = None;
            return self.further(at, Expr::I32(number as i32));
        }
        let form = self.form(at.ty)?;
        let field = form.fields.get(variant).and_then(|it| it.get(number));
        let field = *field.ok_or_else(missing)?;
        let count = self.form(field.ty)?.pointers;
        let vars = at.vars[field.pointer..field.pointer + count].to_vec();
        match field.at {
            crate::shape::At::Whole => {}
            crate::shape::At::Nothing => {
                at.at = At::Nothing;
                at.whole = None;
                at.field = None;
            }
            crate::shape::At::Member(member) => {
                let shape = form.shape.ok_or("a field of nothing")?;
                if self.is_final {
                    let old = std::mem::replace(&mut at.at, At::Nothing);
                    let own = (shape, &at.vars[..]);
                    let which = (variant, member);
                    at.at = self.emitter.member(&mut self.code, old, own, which)?;
                }
                at.whole = None;
                at.field = Some((shape, variant, member));
            }
        }
        at.ty = field.ty;
        at.vars = vars;
        Ok(())
    }

    /// Goes on by some values of the place's type.
    fn step(&mut self, at: &mut Address, count: &Operand) -> Result<()> {
        let count = self.operand(count)?;
        if !matches!(self.emitter.types.get(count.ty), Type::Usize | Type::Isize) {
            return Err("an index isn't a `usize` or an `isize`".into());
        }
        self.further(at, wrapped(count.one()))
    }

    fn further(&mut self, at: &mut Address, count: Expr) -> Result<()> {
        // Something goes from one of these to the next, so the pointer has to be an array and an index.
        if let Some(it) = &at.whole {
            self.emitter.vars.count(it.vars[0]);
        }
        let Some(shape) = self.form(at.ty)?.shape else {
            return Ok(());
        };
        at.is_after = true;
        if !self.is_final {
            return Ok(());
        }
        let (each, element) = self.emitter.shapes.element(shape);
        let count = match (each, count) {
            (1, it) => it,
            (each, Expr::I32(it)) => Expr::I32(it.wrapping_mul(each as i32)),
            (each, it) => Expr::op(I::I32Mul, [it, Expr::I32(each as i32)]),
        };
        at.at = match std::mem::replace(&mut at.at, At::Nothing) {
            At::Elements {
                array,
                block,
                index,
            } => {
                let index = self.atom(ValType::I32, plus(index, count));
                At::Elements {
                    array,
                    block,
                    index,
                }
            }
            At::Linear(from) => {
                let Shape::Leaf(leaf) = self.emitter.shapes.info(element).shape else {
                    return Err("no translation for anything but numbers in linear memory".into());
                };
                let next = memory::element_of(leaf, from, count);
                At::Linear(self.atom(ValType::I32, next))
            }
            _ => return Err("a place goes on from what isn't an array".into()),
        };
        Ok(())
    }

    fn address(&mut self, at: Address, to: Var) -> Result<Value> {
        if at.is_bytes {
            return Err("no translation for the address of an unaligned place".into());
        }
        let pointer = self.intern(Type::RawPointer);
        if let Some(it) = &at.whole {
            if !at.is_after {
                return Ok(Value {
                    ty: pointer,
                    ..it.clone()
                });
            }
            self.emitter.derive(to, it.vars[0])?;
        } else {
            if self.form(at.ty)?.shape.is_none() {
                return self.nowhere(to, pointer);
            }
            self.emitter.leads_to(to, at.ty, &at.vars)?;
            self.emitter.is_on(to, Unit::Collected)?;
            if let Some(it) = at.field {
                self.emitter.taken.insert(it);
            }
        }
        let mut code = Vec::new();
        if self.is_final {
            let lead = self.emitter.lead(to)?;
            code = match (at.at, lead) {
                (At::Linear(it), Lead::Linear(_)) => vec![it],
                (At::Elements { block, index, .. }, Lead::Elements(_)) => vec![block, index],
                (At::Elements { block, index, .. }, Lead::Object(_)) => {
                    let (shape, _, vars) =
                        self.emitter.cell(to).ok_or("a pointer leads nowhere")?;
                    vec![self.emitter.object_at((shape, &vars), block, index)?]
                }
                (At::Object { object, .. }, Lead::Object(_)) => vec![object],
                // An array of the one object. Another one of it is no less a pointer to that.
                (At::Object { object, .. }, Lead::Elements(array)) => {
                    let (shape, ..) = self.emitter.cell(to).ok_or("a pointer leads nowhere")?;
                    self.emitter.alone.insert(shape);
                    let it = I::ArrayNewFixed {
                        array_type_index: array,
                        array_size: 1,
                    };
                    vec![Expr::op(it, [object]), Expr::I32(0)]
                }
                (at, lead) => return Err(format!("the address of {at:?} isn't {lead:?}")),
            };
        }
        Ok(Value::new(pointer, vec![to], vec![Val::code(code)]))
    }

    fn load(&mut self, at: &Address) -> Result<Value> {
        let vars = at.vars.clone();
        if at.is_bytes {
            let int = self.integer(at.ty)?;
            let code = match self.is_final {
                true => vec![self.bytes_at(&at.at, int)?],
                false => Vec::new(),
            };
            return Ok(Value::new(at.ty, Vec::new(), vec![Val::code(code)]));
        }
        let Some((shape, info)) = self.emitter.info(at.ty)? else {
            return Ok(Value::new(at.ty, vars, Vec::new()));
        };
        if !self.is_final {
            let parts = vec![Val::default(); info.parts.len()];
            return Ok(Value::new(at.ty, vars, parts));
        }
        let is_struct = matches!(info.shape, Shape::Pointer | Shape::Fields { .. });
        let place = match &at.at {
            // Nothing may have been stored there.
            At::Elements { block, index, .. } if is_struct && self.form(at.ty)?.is_uninit => {
                let ty = memory::object(self.emitter.struct_type(shape, &vars)?);
                let (block, index) = (block.clone(), index.clone());
                let object = self.emitter.object_at((shape, &vars), block, index)?;
                let object = self.code.hold(ty, object);
                self.emitter.object((shape, &vars), object)?
            }
            it => it.clone(),
        };
        let codes = self.emitter.load(&mut self.code, &place, shape, &vars)?;
        let parts = codes.into_iter().map(Val::code).collect();
        Ok(Value::new(at.ty, vars, parts))
    }

    fn store(&mut self, at: &Address, value: &Value) -> Result<()> {
        self.same(value.ty, at.ty)?;
        if at.is_bytes {
            let int = self.integer(at.ty)?;
            if self.is_final {
                self.put_bytes(&at.at, int, value.one())?;
            }
            return Ok(());
        }
        self.emitter.share(at.ty, &at.vars, &value.vars)?;
        let Some(shape) = self.form(at.ty)?.shape else {
            return Ok(());
        };
        if self.is_final {
            let codes = self.emitter.codes(value, &at.vars)?;
            self.emitter
                .store(&mut self.code, &at.at, shape, &at.vars, codes)?;
        }
        Ok(())
    }

    fn integer(&self, ty: Id) -> Result<Int> {
        match Leaf::of(self.emitter.types.get(ty)) {
            Some(Leaf::Int(int)) => Ok(int),
            _ => Err(format!("{} isn't an integer", self.name(ty))),
        }
    }

    /// An integer from the bytes at a place, of which the first are the low ones.
    fn bytes_at(&mut self, at: &At, int: Int) -> Result<Expr> {
        let (array, block, index) = match at {
            At::Linear(at) => return memory::linear_load(Leaf::Int(int), at.clone()),
            At::Elements {
                array,
                block,
                index,
            } => (*array, block.clone(), index.clone()),
            _ => return Err("an integer's bytes aren't in memory".into()),
        };
        let ty = Leaf::Int(int).value();
        let types = [memory::object(array), ValType::I32];
        let name = format!("{} at {array}", int.rust());
        let function = self.emitter.support(&name, &types, &[ty], |_, _, given| {
            let count = int.bits() / 8;
            let mut all: Option<Expr> = None;
            for byte in 0..count {
                let index = plus(given[1].clone(), Expr::I32(byte as i32));
                let it = Expr::op(I::ArrayGetU(array), [given[0].clone(), index]);
                let by = byte as i32 * 8;
                let it = match (ty, by) {
                    (ValType::I64, 0) => Expr::op(I::I64ExtendI32U, [it]),
                    (ValType::I64, by) => {
                        let it = Expr::op(I::I64ExtendI32U, [it]);
                        Expr::op(I::I64Shl, [it, Expr::I64(by.into())])
                    }
                    (_, 0) => it,
                    (_, by) => Expr::op(I::I32Shl, [it, Expr::I32(by)]),
                };
                all = Some(match all {
                    None => it,
                    Some(all) if ty == ValType::I64 => Expr::op(I::I64Or, [all, it]),
                    Some(all) => Expr::op(I::I32Or, [all, it]),
                });
            }
            let all = all.ok_or("an integer has no bytes")?;
            Ok(vec![match int {
                Int::I8 => Expr::op(I::I32Extend8S, [all]),
                Int::I16 => Expr::op(I::I32Extend16S, [all]),
                _ => all,
            }])
        })?;
        Ok(Expr::Call(function, vec![block, index]))
    }

    fn put_bytes(&mut self, at: &At, int: Int, value: Expr) -> Result<()> {
        let (array, block, index) = match at {
            At::Linear(at) => {
                let it = memory::linear_store(Leaf::Int(int), at.clone(), value)?;
                self.code.push(it);
                return Ok(());
            }
            At::Elements {
                array,
                block,
                index,
            } => (*array, block.clone(), index.clone()),
            _ => return Err("an integer's bytes aren't in memory".into()),
        };
        let types = [memory::object(array), ValType::I32, Leaf::Int(int).value()];
        let name = format!("put {} at {array}", int.rust());
        let function = self.emitter.support(&name, &types, &[], |_, code, given| {
            for (at, it) in bytes_of(int, &given[2]).into_iter().enumerate() {
                let index = plus(given[1].clone(), Expr::I32(at as i32));
                let all = vec![given[0].clone(), index, it];
                code.push(To::Do(I::ArraySet(array), all));
            }
            Ok(vec![])
        })?;
        let given = vec![block, index, value];
        self.code.push(To::Call(vec![], function, given));
        Ok(())
    }

    /// What is known of a number of bytes, from which this pointer goes on.
    fn sum_for(&mut self, var: Var, sum: &Sum) -> Result<()> {
        // Nothing here may load one, but a number of bytes that comes of a type's size counts its values.
        if let Some(ty) = sum.of
            && self.emitter.cell(var).is_none()
        {
            let vars = self.emitter.fresh_of(ty)?;
            self.emitter.leads_to(var, ty, &vars)?;
        }
        Ok(())
    }

    /// A number of bytes as one of what a pointer leads to.
    fn count_of(&mut self, var: Var, sum: &Sum) -> Result<Expr> {
        let mut named = HashMap::new();
        for (name, _) in &sum.terms {
            if let Some((code, None)) = self.named.get(name)
                && let [one] = &code[..]
            {
                named.insert(name.clone(), one.clone());
            }
        }
        self.emitter.count_of(var, sum, &named)
    }

    fn bulk(&mut self, bulk: Bulk, operands: &[Operand]) -> Result<Value> {
        let [first, second, size] = operands else {
            return Err("a bulk operation doesn't have three operands".into());
        };
        let to = self.operand(first)?;
        let second = self.operand(second)?;
        let size = self.operand(size)?;
        let sum = size.sum.clone().unwrap_or(self.facts.sum(size.name()));
        let unit = self.intern(Type::Unit);
        let byte = self.intern(Type::Int(Int::U8));
        let var = to.vars[0];
        match bulk {
            Bulk::Copy | Bulk::CopyNonoverlapping => {
                if sum.terms.is_empty() && sum.more == 0 {
                    return self.emitter.nothing(unit);
                }
                self.sum_for(var, &sum)?;
                self.sum_for(second.vars[0], &sum)?;
                self.emitter.same_cells(var, second.vars[0])?;
                let object = |it| {
                    self.emitter.cell(it).is_some_and(|(shape, _, _)| {
                        !self.emitter.is_linear(it)
                            && !self.emitter.vars.is_counted(it)
                            && !matches!(
                                self.emitter.shapes.info(shape).shape,
                                Shape::Leaf(_) | Shape::Simd(_)
                            )
                    })
                };
                if (object(var) || object(second.vars[0])) && sum.terms.is_empty() {
                    let Some((_, bytes, _)) = self.emitter.cell(var) else {
                        return Err("no translation for a part of a value in memory".into());
                    };
                    if bytes == 0 || sum.more % bytes as i64 != 0 {
                        return Err("no translation for a part of a value in memory".into());
                    }
                }
                let is_one = self.emitter.cell(var).is_some_and(|(_, bytes, _)| {
                    bytes > 0 && sum.terms.is_empty() && sum.more == bytes as i64
                });
                if !is_one {
                    self.emitter.vars.count(var);
                    self.emitter.vars.count(second.vars[0]);
                }
                if self.is_final {
                    self.copy(&to, &second, &sum)?;
                }
            }
            Bulk::Fill => {
                self.emitter
                    .leads_to(var, byte, &[])
                    .map_err(|it| format!("no translation for a fill but of bytes: {it}"))?;
                self.emitter.vars.count(var);
                if self.is_final {
                    let count = self.count_of(var, &sum)?;
                    let codes = self.emitter.codes(&to, &[var])?.concat();
                    match self.emitter.place_at(codes, var)? {
                        At::Linear(to) => {
                            let given = vec![to, second.one(), count];
                            self.code.push(To::Do(I::MemoryFill(0), given));
                        }
                        At::Elements {
                            array,
                            block,
                            index,
                        } => {
                            let given = vec![block, index, second.one(), count];
                            memory::some(&mut self.code, I::ArrayFill(array), given);
                        }
                        _ => return Err("a fill of nothing".into()),
                    }
                }
            }
            Bulk::Compare => {
                for it in [&to, &second] {
                    self.emitter.leads_to(it.vars[0], byte, &[]).map_err(|it| {
                        format!("no translation for a comparison but of bytes: {it}")
                    })?;
                    self.emitter.vars.count(it.vars[0]);
                }
                let order = self.intern(Type::Int(Int::I8));
                let mut code = Vec::new();
                if self.is_final {
                    let count = self.count_of(var, &sum)?;
                    let mut places = Vec::new();
                    for it in [&to, &second] {
                        let codes = self.emitter.codes(it, &it.vars)?.concat();
                        places.push(self.emitter.place_at(codes, it.vars[0])?);
                    }
                    code.push(self.emitter.compare_bytes(&places, count)?);
                }
                return Ok(Value::new(order, Vec::new(), vec![Val::code(code)]));
            }
        }
        self.emitter.nothing(unit)
    }

    /// Copies what one pointer leads to.
    fn copy(&mut self, to: &Value, from: &Value, sum: &Sum) -> Result<()> {
        let (var, other) = (to.vars[0], from.vars[0]);
        let Some((shape, cell_bytes, vars)) = self.emitter.cell(var) else {
            // Nothing says what is there, so nothing that runs gets here, or it has no size.
            return match sum.terms.is_empty() && sum.more == 0 {
                true => Ok(()),
                false => {
                    Err("no translation for a copy of memory that nothing says the type of".into())
                }
            };
        };
        let mut places = Vec::new();
        for it in [to, from] {
            let codes = self.emitter.codes(it, &it.vars)?.concat();
            places.push(self.emitter.place_at(codes, it.vars[0])?);
        }
        let leads = (self.emitter.lead(var)?, self.emitter.lead(other)?);
        let [to, from] = <[At; 2]>::try_from(places).map_err(|_| "a copy is of two places")?;
        if let (Lead::Object(_), _) | (_, Lead::Object(_)) = leads {
            if sum.terms.is_empty() && sum.more == 0 {
                return Ok(());
            }
            if !sum.terms.is_empty() || sum.more != cell_bytes as i64 {
                return Err("no translation for a part of a value in memory".into());
            }
            let value = self.emitter.load(&mut self.code, &from, shape, &vars)?;
            return self.emitter.store(&mut self.code, &to, shape, &vars, value);
        }
        let count = self.count_of(var, sum)?;
        match (to, from) {
            (
                At::Elements {
                    block: to,
                    index: at,
                    ..
                },
                At::Elements { block, index, .. },
            ) => {
                let own = (shape, &vars[..]);
                self.emitter
                    .copy(&mut self.code, own, (to, at), (block, index), count)
            }
            (to, from) => self
                .emitter
                .copy_linear(&mut self.code, shape, (to, from), count),
        }
    }

    // ---- Vectors

    fn vector(&mut self, own: Id, vector: &Vector) -> Result<Value> {
        let own_type = self.emitter.types.get(own).clone();
        self.form(own)?;
        let all = |codes: Vec<Expr>| {
            let parts = codes.into_iter().map(|it| Val::code(vec![it])).collect();
            Ok(Value::new(own, Vec::new(), parts))
        };
        match (vector, own_type) {
            (Vector::FromArray(operand), Type::Simd(lane, count)) => {
                let value = self.operand(operand)?;
                if memory::size(self.leaf(lane)?) != 1 {
                    return Err("no translation for a vector of an array but of bytes".into());
                }
                let mut codes = vec![Expr::I32(0); count as usize / 16];
                if self.is_final {
                    let element = self.emitter.info(lane)?.ok_or("a lane has no size")?.0;
                    let ty = self.emitter.array_type(element, &[])?;
                    let block = self.atom(memory::object(ty), value.one());
                    for (at, it) in codes.iter_mut().enumerate() {
                        *it = self.emitter.vector_of(ty, block.clone(), at as i32 * 16)?;
                    }
                }
                all(codes)
            }
            (Vector::ToArray(operand), Type::Array(lane, _)) => {
                let value = self.operand(operand)?;
                if memory::size(self.leaf(lane)?) != 1 {
                    return Err("no translation for an array of a vector but of bytes".into());
                }
                if !self.is_final {
                    return all(vec![Expr::I32(0)]);
                }
                let element = self.emitter.info(lane)?.ok_or("a lane has no size")?.0;
                let ty = self.emitter.array_type(element, &[])?;
                all(vec![self.emitter.array_of(ty, value.codes().concat())?])
            }
            (Vector::ToBitmask(operand), Type::Int(Int::U64)) => {
                let mask = self.operand(operand)?;
                let is_bytes = match *self.emitter.types.get(mask.ty) {
                    Type::Simd(lane, _) => memory::size(self.leaf(lane)?) == 1,
                    _ => false,
                };
                if !is_bytes {
                    return Err("no translation for a mask of lanes but of bytes".into());
                }
                let mut bits = Expr::I64(0);
                for (at, it) in mask.codes().concat().into_iter().enumerate() {
                    let own = Expr::op(I::I8x16Bitmask, [it]);
                    let own = Expr::op(I::I64ExtendI32U, [own]);
                    bits = match at {
                        0 => own,
                        _ => {
                            let up = [own, Expr::I64(at as i64 * 16)];
                            Expr::op(I::I64Or, [bits, Expr::op(I::I64Shl, up)])
                        }
                    };
                }
                all(vec![bits])
            }
            (Vector::EachLane(rvalue), Type::Simd(lane, _)) => {
                let leaf = self.leaf(lane)?;
                all(match rvalue {
                    Rvalue::Operand(operand) => self.lanes(operand, own)?,
                    Rvalue::Binary(op, _, a, b) => {
                        let (a, b) = (self.lanes(a, own)?, self.lanes(b, own)?);
                        let each = a.into_iter().zip(b);
                        each.map(|(a, b)| ops::lanes(*op, leaf, a, b))
                            .collect::<Result<_>>()?
                    }
                    _ => return Err("no translation for another vector's `EachLane`".into()),
                })
            }
            (Vector::AllOnesIf(rvalue), Type::Simd(_, count)) => {
                let Rvalue::Binary(op, ty, a, b) = rvalue else {
                    return Err("no translation for another vector's `AllOnesIf`".into());
                };
                let lane = self.resolve(*ty)?;
                let leaf = self.leaf(lane)?;
                let vector = self.intern(Type::Simd(lane, count));
                self.form(vector)?;
                let (a, b) = (self.lanes(a, vector)?, self.lanes(b, vector)?);
                let each = a.into_iter().zip(b);
                all(each
                    .map(|(a, b)| ops::mask(*op, leaf, a, b))
                    .collect::<Result<_>>()?)
            }
            (it, _) => {
                let name = format!("{it:?}");
                let name = name.split('(').next().unwrap_or_default();
                Err(format!("no translation for a vector's `{name}`"))
            }
        }
    }

    /// An operand of an operator on each lane, where a scalar stands for itself in all of them.
    fn lanes(&mut self, operand: &Operand, vector: Id) -> Result<Vec<Expr>> {
        let value = self.operand(operand)?;
        let Type::Simd(lane, _) = *self.emitter.types.get(vector) else {
            return Err("an operator isn't on a vector".into());
        };
        let count = self.emitter.info(vector)?.map_or(0, |it| it.1.parts.len());
        if value.ty == vector {
            return Ok(match self.is_final {
                true => value.codes().concat(),
                false => vec![Expr::I32(0); count],
            });
        }
        if let Type::Simd(..) = self.emitter.types.get(value.ty) {
            return Err("two vectors have other numbers of lanes".into());
        }
        self.same(value.ty, lane)?;
        let it = match (self.leaf(lane)?, value.one()) {
            (Leaf::Int(int), it) if int.bits() == 8 => Expr::op(I::I8x16Splat, [it]),
            (Leaf::Int(int), it) if int.bits() == 16 => Expr::op(I::I16x8Splat, [it]),
            (Leaf::Int(int), it) if int.bits() == 32 => Expr::op(I::I32x4Splat, [it]),
            (Leaf::Int(_), it) => Expr::op(I::I64x2Splat, [it]),
            (Leaf::Float(Format::F32), it) => Expr::op(I::F32x4Splat, [it]),
            (Leaf::Float(Format::F64), it) => Expr::op(I::F64x2Splat, [it]),
            _ => return Err("no translation for a vector of such lanes".into()),
        };
        Ok(vec![it; count])
    }

    // ---- Values

    fn operand(&mut self, operand: &Operand) -> Result<Value> {
        match *operand {
            Operand::Copy(local) => {
                let ty = self.local(local)?;
                let variable = self.flow.read(operand)?;
                let vars = self.vars[variable].clone();
                let names = self.names_of(ty, &format!("v{variable}"))?;
                let held = match self.is_final {
                    true => self.variable(variable)?,
                    false => Vec::new(),
                };
                Ok(Value::new(ty, vars, Self::values_of(names, held)))
            }
            Operand::Constant(bits, ty) => {
                let ty = self.resolve(ty)?;
                self.emitter.scalar(bits, ty)
            }
        }
    }

    fn leaf(&self, ty: Id) -> Result<Leaf> {
        Leaf::of(self.emitter.types.get(ty))
            .ok_or_else(|| format!("no translation for an operator on a {}", self.name(ty)))
    }

    /// An operand of an operator, which has to be of the type that the operator says.
    fn operand_as(&mut self, ty: Ty, operand: &Operand) -> Result<Value> {
        let expected = self.resolve(ty)?;
        let value = self.operand(operand)?;
        self.same(value.ty, expected)?;
        Ok(value)
    }

    /// A value of one part, whose code only the second walk writes.
    fn made(&mut self, ty: Id, write: impl FnOnce(&mut Self) -> Result<Expr>) -> Result<Value> {
        let code = match self.is_final {
            true => vec![write(self)?],
            false => Vec::new(),
        };
        Ok(Value::new(ty, Vec::new(), vec![Val::code(code)]))
    }

    /// `hint` is the type of the local that it goes to, which the operators with one possible result don't need. Pointers in the
    /// result can be those in `to`.
    fn rvalue(&mut self, rvalue: &Rvalue, hint: Id, to: &[Var]) -> Result<Value> {
        let u32 = self.intern(Type::Int(Int::U32));
        let usize = self.intern(Type::Usize);
        Ok(match rvalue {
            Rvalue::Operand(operand) => self.operand(operand)?,
            Rvalue::Unary(op, ty, operand) => {
                let value = self.operand_as(*ty, operand)?;
                if matches!(self.emitter.types.get(value.ty), Type::Int(Int::I128))
                    && *op == Unary::Neg
                {
                    let mut parts = value.parts.clone();
                    if self.is_final {
                        let zero = vec![Expr::I64(0); 2];
                        parts = ops::double(
                            self.emitter,
                            &mut self.code,
                            Binary::Sub(Mode::Strict),
                            true,
                            zero,
                            value.codes().concat(),
                        )?
                        .into_iter()
                        .map(|it| Val::code(vec![it]))
                        .collect();
                    }
                    return Ok(Value::new(value.ty, Vec::new(), parts));
                }
                if self.is_double(value.ty) && *op == Unary::SwapBytes {
                    let mut parts = value.parts;
                    parts.reverse();
                    if self.is_final {
                        for it in &mut parts {
                            it.code = vec![ops::unary(
                                self.emitter,
                                &mut self.code,
                                *op,
                                Leaf::Int(Int::U64),
                                it.code[0].clone(),
                            )?];
                        }
                    }
                    return Ok(Value::new(value.ty, Vec::new(), parts));
                }
                let leaf = self.leaf(value.ty)?;
                let result = match op {
                    Unary::IsNan => self.intern(Type::Bool),
                    _ => self.float_or(*ty, hint)?,
                };
                self.made(result, |own| {
                    ops::unary(own.emitter, &mut own.code, *op, leaf, value.one())
                })?
            }
            Rvalue::Binary(op, ty, left, right) => self.binary(*op, *ty, (left, right), hint)?,
            Rvalue::MulAdd(..) => return Err("no translation for `mul_add`".into()),
            Rvalue::Cast(kind, from, to, operand) => {
                let value = self.operand_as(*from, operand)?;
                let to = self.float_or(*to, hint)?;
                self.cast(*kind, value, to)?
            }
            // MIR lets us choose the NaN's bits.
            Rvalue::ChooseBits(format, operand) => {
                let value = self.operand_as(Ty::MaybeNan(*format), operand)?;
                let ty = self.resolve(Ty::Float(*format))?;
                self.made(ty, |own| {
                    Ok(ops::canonical(&mut own.code, *format, value.one()))
                })?
            }
            Rvalue::Construct(ty, variant, operands) => {
                let ty = self.resolve(*ty)?;
                let mut values = Vec::new();
                for operand in operands {
                    values.push(self.operand(operand)?);
                }
                if let Type::Array(element, count) = *self.emitter.types.get(ty) {
                    if *variant != 0 || values.len() as u64 != count {
                        return Err("an array has another number of elements".into());
                    }
                    return self.array(ty, element, values, to);
                }
                let form = self.form(ty)?;
                let fields = form.fields.get(*variant).map_or(&[][..], |it| it);
                for (value, field) in values.iter().zip(fields) {
                    self.same(value.ty, field.ty)?;
                }
                self.emitter.construct(ty, *variant, values, to.to_vec())?
            }
            Rvalue::Extract(operand, variant, index) => {
                let value = self.operand(operand)?;
                self.extract(&value, *variant, *index)?
            }
            Rvalue::VariantOf(operand) => {
                let value = self.operand(operand)?;
                self.tag(value, u32)?
            }
            Rvalue::VariantAt(place) if self.is_plain(place) => {
                let value = self.plain_at(place)?;
                self.tag(value, u32)?
            }
            Rvalue::Load(place) if self.is_plain(place) => self.plain_at(place)?,
            Rvalue::VariantAt(place) => {
                let at = self.place(place)?;
                match self.has_tag(at.ty)? {
                    false => self.emitter.scalar(0, u32)?,
                    true => {
                        let shape = self.form(at.ty)?.shape.ok_or("an enum has no size")?;
                        self.made(u32, |own| {
                            own.emitter.tag_at(&mut own.code, &at.at, shape, &at.vars)
                        })?
                    }
                }
            }
            Rvalue::Load(place) => {
                let at = self.place(place)?;
                self.load(&at)?
            }
            Rvalue::AddressOf(place) => {
                let at = self.place(place)?;
                self.address(at, to[0])?
            }
            Rvalue::SizeOf(ty) => {
                let ty = self.resolve(*ty)?;
                self.size_of(ty)?
            }
            Rvalue::SizeFrom(Generic::Known(term)) => {
                let ty = lookup(&self.environment, *term)?;
                self.size_of(ty)?
            }
            Rvalue::AlignOf(ty) => {
                let ty = self.resolve(*ty)?;
                let align = self.emitter.layout(ty)?.align;
                self.emitter.scalar(align.into(), usize)?
            }
            Rvalue::AlignFrom(Generic::Known(term)) => {
                let ty = lookup(&self.environment, *term)?;
                let align = self.emitter.layout(ty)?.align;
                self.emitter.scalar(align.into(), usize)?
            }
            Rvalue::ConstValue(term) => {
                let number = lookup(&self.environment, *term)?;
                let number = self.emitter.types.number(number)?;
                self.emitter.scalar(number.into(), usize)?
            }
            Rvalue::StaticPointer(path) => {
                let var = self.emitter.static_of(path)?;
                let pointer = self.intern(Type::RawPointer);
                let code = vec![Expr::Static(path.as_str().into())];
                Value::new(pointer, vec![var], vec![Val::code(code)])
            }
            Rvalue::Intrinsic(intrinsic, types, operands) => {
                self.intrinsic(intrinsic, types, operands, to)?
            }
            Rvalue::SizeFrom(_)
            | Rvalue::AlignFrom(_)
            | Rvalue::IsSame(..)
            | Rvalue::TablePointer(_) => {
                return Err("no translation for a `dyn`".into());
            }
            Rvalue::FunctionPointer(_) => {
                return Err("no translation for a pointer to a function".into());
            }
            Rvalue::ThreadLocalPointer(path) => {
                return Err(format!("no translation for the thread local {path}"));
            }
        })
    }

    fn binary(
        &mut self,
        op: Binary,
        ty: Ty,
        (left, right): (&Operand, &Operand),
        hint: Id,
    ) -> Result<Value> {
        let bool = self.intern(Type::Bool);
        let a = self.operand_as(ty, left)?;
        let b = self.operand(right)?;
        if self.is_pointer(a.ty) && self.is_pointer(b.ty) {
            return self.compare(op, &a, &b);
        }
        if let Some(it) = self.address_test(op, &a, &b)? {
            return Ok(it);
        }
        let result = match op {
            Binary::Eq | Binary::Ne | Binary::Lt | Binary::Le | Binary::Gt | Binary::Ge => bool,
            Binary::ThreeWay => self.intern(Type::Int(Int::I8)),
            _ => self.float_or(ty, hint)?,
        };
        if self.is_double(a.ty) {
            let signed = matches!(self.emitter.types.get(a.ty), Type::Int(Int::I128));
            let (left, right) = (a.codes().concat(), b.codes().concat());
            let count = if self.is_double(result) { 2 } else { 1 };
            let mut all = vec![Vec::new(); count];
            let by = match op {
                Binary::Shl(_) | Binary::Shr(_) if !signed => Some(self.integer(b.ty)?),
                _ if b.ty == a.ty => None,
                _ => {
                    let error = format!(
                        "no translation for the operator `{op:?}` on `{}`",
                        self.name(a.ty)
                    );
                    return Err(error);
                }
            };
            if self.is_final {
                let own = match by {
                    Some(int) => {
                        let by = (int, b.one());
                        ops::double_shift(self.emitter, &mut self.code, op, left, by)?
                    }
                    None => ops::double(self.emitter, &mut self.code, op, signed, left, right)?,
                };
                all = own.into_iter().map(|it| vec![it]).collect();
            }
            let parts = all.into_iter().map(Val::code).collect();
            return Ok(Value::new(result, Vec::new(), parts));
        }
        let leaves = (self.leaf(a.ty)?, self.leaf(b.ty)?);
        let mut value = self.made(result, |own| {
            ops::binary(own.emitter, &mut own.code, op, leaves, a.one(), b.one())
        })?;
        if let Type::Usize | Type::Isize = self.emitter.types.get(a.ty) {
            value.sum = self.facts.apply(op, a.name(), b.name());
        }
        Ok(value)
    }

    fn cast(&mut self, kind: Cast, value: Value, to: Id) -> Result<Value> {
        let refused = || Err("no translation for a cast of 128 bits".to_string());
        let is_from = self.is_double(value.ty);
        if self.is_double(to) {
            let is_kept = matches!(kind, Cast::Exact | Cast::Truncating);
            if is_from && is_kept {
                return Ok(Value { ty: to, ..value });
            }
            let int = match self.leaf(value.ty)? {
                Leaf::Int(int) if is_kept => int,
                Leaf::Bool if is_kept => Int::U32,
                _ => return refused(),
            };
            let mut all = [Vec::new(), Vec::new()];
            if self.is_final {
                let wide = Leaf::Int(match int.is_signed() {
                    true => Int::I64,
                    false => Int::U64,
                });
                let own = Leaf::Int(int);
                let low = ops::cast(&mut self.code, Cast::Exact, own, wide, value.one())?;
                let low = self.code.hold(ValType::I64, low);
                let high = match int.is_signed() {
                    true => Expr::op(I::I64ShrS, [low.clone(), Expr::I64(63)]),
                    false => Expr::I64(0),
                };
                all = [vec![low], vec![high]];
            }
            return Ok(Value::new(to, Vec::new(), all.map(Val::code).to_vec()));
        }
        let own = match is_from {
            // The low half has all bits that are left.
            true if matches!(kind, Cast::Exact | Cast::Truncating) => Leaf::Int(Int::U64),
            true => return refused(),
            false => self.leaf(value.ty)?,
        };
        let leaf = self.leaf(to)?;
        if is_from && !matches!(leaf, Leaf::Int(_)) {
            return refused();
        }
        let is_wide = |it: Leaf| matches!(it, Leaf::Int(int) if int.bits() == 64);
        let is_same = is_wide(own) && is_wide(leaf) && !is_from;
        let mut result = self.made(to, |body| {
            ops::cast(&mut body.code, kind, own, leaf, value.one())
        })?;
        if is_same && matches!(kind, Cast::Exact | Cast::Truncating) {
            result.parts[0].name = value.name().to_string();
        }
        Ok(result)
    }

    fn size_of(&mut self, ty: Id) -> Result<Value> {
        let size = self.emitter.layout(ty)?.size;
        let usize = self.intern(Type::Usize);
        let sum = Sum {
            more: i64::try_from(size).map_err(|_| "a type is too large")?,
            of: Some(ty),
            ..Sum::default()
        };
        Ok(Value {
            sum: Some(sum),
            ..self.emitter.scalar(size.into(), usize)?
        })
    }

    /// Whether two pointers are the same, or aren't.
    fn compare(&mut self, op: Binary, a: &Value, b: &Value) -> Result<Value> {
        let bool = self.intern(Type::Bool);
        if !matches!(op, Binary::Eq | Binary::Ne) {
            return Err(format!(
                "no translation for the operator `{op:?}` on a pointer"
            ));
        }
        self.made(bool, |own| {
            let test = match (a.name(), b.name()) {
                (_, "0") => own.is_null(a)?,
                ("0", _) => own.is_null(b)?,
                _ => own.is_same(a, b)?,
            };
            Ok(match op {
                Binary::Eq => test,
                _ => Expr::op(I::I32Eqz, [test]),
            })
        })
    }

    fn is_same(&mut self, a: &Value, b: &Value) -> Result<Expr> {
        let (x, y) = (a.vars[0], b.vars[0]);
        let refused = || Err("no translation for a comparison of pointers to two types".into());
        let shapes = [x, y].map(|it| self.emitter.cell(it).map(|it| it.0));
        // The first field here needn't be where Rattle has a struct's start, so whether those two are at one address isn't known.
        if shapes[0] != shapes[1] || shapes[0].is_none() {
            return refused();
        }
        let leads = [self.emitter.lead(x)?, self.emitter.lead(y)?];
        let mut codes = [a, b].map(|it| self.emitter.codes(it, &it.vars).map(|it| it.concat()));
        if let [Lead::Elements(_), Lead::Object(_)] | [Lead::Object(_), Lead::Elements(_)] = leads {
            let at = usize::from(matches!(leads[1], Lead::Elements(_)));
            let (shape, _, vars) = self
                .emitter
                .cell([x, y][at])
                .ok_or("a pointer leads nowhere")?;
            let [block, index] = codes[at].clone()?.try_into().map_err(|_| "not a pointer")?;
            codes[at] = Ok(vec![self.emitter.object_at(
                (shape, &vars),
                block,
                index,
            )?]);
        } else if leads[0] != leads[1] {
            return refused();
        }
        let [a, b] = codes;
        let (a, b) = (a?, b?);
        Ok(match (&a[..], &b[..]) {
            ([a, i], [b, j]) => {
                if let Some(it) = shapes[0] {
                    self.emitter.compared.insert(it);
                }
                let blocks = Expr::op(I::RefEq, [a.clone(), b.clone()]);
                let indices = Expr::op(I::I32Eq, [i.clone(), j.clone()]);
                Expr::op(I::I32And, [indices, blocks])
            }
            ([a], [b]) if matches!(leads[0], Lead::Linear(_)) => {
                Expr::op(I::I32Eq, [a.clone(), b.clone()])
            }
            ([a], [b]) => Expr::op(I::RefEq, [a.clone(), b.clone()]),
            _ => return refused(),
        })
    }

    /// Whether a pointer's address is 0.
    fn is_null(&mut self, pointer: &Value) -> Result<Expr> {
        let var = pointer.vars[0];
        let codes = self.emitter.codes(pointer, &pointer.vars)?.concat();
        Ok(match (self.emitter.lead(var)?, &codes[..]) {
            (Lead::Elements(_), [block, index]) => {
                let index = Expr::op(I::I32Eqz, [index.clone()]);
                Expr::op(I::I32And, [index, memory::is_null(block.clone())])
            }
            (Lead::Object(_), [it]) => memory::is_null(it.clone()),
            (_, [it]) => Expr::op(I::I32Eqz, [it.clone()]),
            _ => return Err("a pointer has other locals".into()),
        })
    }

    /// Whether an address is 0, or that of another pointer. No other address is a number here.
    fn address_test(&mut self, op: Binary, a: &Value, b: &Value) -> Result<Option<Value>> {
        if !matches!(op, Binary::Eq | Binary::Ne) {
            return Ok(None);
        }
        let zero = Sum::default();
        let sums = [a, b].map(|it| self.facts.sum(it.name()));
        let pointer = self.intern(Type::RawPointer);
        let null = self.emitter.scalar(0, pointer)?;
        let mut all = Vec::new();
        for sum in &sums {
            all.push(match sum.pointer() {
                Some(([name], var)) => {
                    let known = self.named.get(name).cloned();
                    let (code, own) = known.unwrap_or((vec![Expr::Dangling(0)], None));
                    let name = name.clone();
                    let part = Val { name, code };
                    Some(Value::new(pointer, vec![own.unwrap_or(var)], vec![part]))
                }
                _ if *sum == zero => Some(null.clone()),
                _ => None,
            });
        }
        let is_one = sums.iter().any(|it| it.pointer().is_some());
        match (&all[..], is_one) {
            ([Some(a), Some(b)], true) => Ok(Some(self.compare(op, a, b)?)),
            _ => Ok(None),
        }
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

    fn has_tag(&mut self, ty: Id) -> Result<bool> {
        match self.emitter.types.get(ty) {
            Type::Named(..) => {
                let form = self.form(ty)?;
                Ok(form.is_enum && form.shape.is_some())
            }
            Type::Array(..) => Ok(false),
            _ => Err(format!("{} has no variants", self.name(ty))),
        }
    }

    fn tag(&mut self, value: Value, u32: Id) -> Result<Value> {
        if !self.has_tag(value.ty)? {
            return self.emitter.scalar(0, u32);
        }
        Ok(Value::new(u32, Vec::new(), value.parts[..1].to_vec()))
    }

    /// An array of these, whose pointers at one place in each all lead to one type.
    fn array(&mut self, ty: Id, element: Id, values: Vec<Value>, to: &[Var]) -> Result<Value> {
        for value in &values {
            self.same(value.ty, element)?;
            self.emitter.unify(to, &value.vars)?;
        }
        let to = to.to_vec();
        let Some((shape, _)) = self.emitter.info(ty)? else {
            return Ok(Value::new(ty, to, Vec::new()));
        };
        if !self.is_final {
            return Ok(Value::new(ty, to, vec![Val::default()]));
        }
        let (all, inner) = self.emitter.shapes.element(shape);
        let own = self
            .emitter
            .info(element)?
            .ok_or("an element has no size")?
            .0;
        let array = self.emitter.array_type(inner, &to)?;
        let is_scalar = matches!(
            self.emitter.shapes.info(own).shape,
            Shape::Leaf(_) | Shape::Simd(_)
        );
        if is_scalar && values.len() <= crate::emit::MOST_IN_ONE {
            let mut codes = Vec::new();
            for it in &values {
                codes.extend(self.emitter.codes(it, &to)?.concat());
            }
            let it = I::ArrayNewFixed {
                array_type_index: array,
                array_size: codes.len() as u32,
            };
            return Ok(Value::new(
                ty,
                to,
                vec![Val::code(vec![Expr::Op(it, codes)])],
            ));
        }
        let new = Expr::op(I::ArrayNewDefault(array), [Expr::I32(all as i32)]);
        let new = self.code.hold(memory::object(array), new);
        let each = all / values.len() as u64;
        for (at, it) in values.iter().enumerate() {
            let codes = self.emitter.codes(it, &to)?;
            let place = At::Elements {
                array,
                block: new.clone(),
                index: Expr::I32((at as u64 * each) as i32),
            };
            self.emitter
                .store(&mut self.code, &place, own, &to, codes)?;
        }
        Ok(Value::new(ty, to, vec![Val::code(vec![new])]))
    }

    fn extract(&mut self, value: &Value, variant: usize, index: usize) -> Result<Value> {
        let Type::Array(element, count) = *self.emitter.types.get(value.ty) else {
            return self.emitter.extract(value, variant, index);
        };
        if variant != 0 || index as u64 >= count {
            return Err(format!("a value has no field {variant}.{index}"));
        }
        let mut at = Address {
            at: At::Nothing,
            ty: element,
            vars: value.vars.clone(),
            whole: None,
            field: None,
            is_after: false,
            is_bytes: false,
        };
        if self.is_final
            && let Some((shape, _)) = self.emitter.info(element)?
        {
            let (each, inner) = self.emitter.shapes.element(shape);
            let array = self.emitter.array_type(inner, &value.vars)?;
            let own = self.emitter.codes(value, &value.vars)?.concat();
            let own = own.into_iter().next().ok_or("an array has no block")?;
            at.at = At::Elements {
                array,
                block: self.atom(memory::object(array), own),
                index: Expr::I32((index as u64 * each) as i32),
            };
        }
        self.load(&at)
    }

    // ---- Intrinsics

    fn intrinsic(
        &mut self,
        intrinsic: &Intrinsic,
        types: &[Ty],
        operands: &[Operand],
        to: &[Var],
    ) -> Result<Value> {
        let mut values = Vec::new();
        for operand in operands {
            values.push(self.operand(operand)?);
        }
        let mut named = Vec::new();
        for &ty in types {
            named.push(self.resolve(ty)?);
        }
        let unit = self.intern(Type::Unit);
        let isize = self.intern(Type::Isize);
        let pointer = self.intern(Type::RawPointer);
        let wrong = || format!("the intrinsic {intrinsic:?} has other operands");
        Ok(match (intrinsic, &values[..]) {
            (
                Intrinsic::OverflowingAdd | Intrinsic::OverflowingSub | Intrinsic::OverflowingMul,
                [a, b, carry @ ..],
            ) if carry.len() < 2 && a.ty == b.ty => {
                let op = match intrinsic {
                    Intrinsic::OverflowingAdd => ops::Intrinsic::Add,
                    Intrinsic::OverflowingSub => ops::Intrinsic::Sub,
                    _ if carry.is_empty() => ops::Intrinsic::Mul,
                    _ => return Err(wrong()),
                };
                let int = self.integer(a.ty)?;
                let mut all = [Expr::I32(0), Expr::I32(0)];
                if self.is_final {
                    let (e, code) = (&mut *self.emitter, &mut self.code);
                    all = ops::overflowing(e, code, op, int, a.one(), b.one())?;
                    if let [carry] = carry {
                        // If both steps overflow then a signed number is back in range. An unsigned one overflows once at most.
                        let [first, over] = all;
                        let more =
                            ops::cast(code, Cast::Exact, Leaf::Bool, Leaf::Int(int), carry.one())?;
                        let first = code.hold(Leaf::Int(int).value(), first);
                        let over = code.hold(ValType::I32, over);
                        let [second, again] = ops::overflowing(e, code, op, int, first, more)?;
                        all = [second, Expr::op(I::I32Xor, [over, again])];
                    }
                }
                self.pair(&named, all)?
            }
            (Intrinsic::WideningMul, [a, b, more @ ..]) if matches!(more.len(), 0 | 2) => {
                if matches!(self.emitter.types.get(a.ty), Type::Int(it) if it.bits() == 128) {
                    return Err("no translation for `widening_mul` on 128 bits".into());
                }
                let int = self.integer(a.ty)?;
                let mut all = [Expr::I32(0), Expr::I32(0)];
                if self.is_final {
                    let more = more.iter().map(Value::one).collect();
                    let own = (a.one(), b.one());
                    all = ops::widening(self.emitter, &mut self.code, int, own, more)?;
                }
                self.pair(&named, all)?
            }
            (Intrinsic::Select, [condition, a, b]) if named.len() == 1 => {
                for it in [a, b] {
                    self.same(it.ty, named[0])?;
                    self.emitter.share(named[0], to, &it.vars)?;
                }
                let mut parts = vec![Val::default(); a.parts.len()];
                if self.is_final {
                    let mut all = Vec::new();
                    for it in self.emitter.reps_of(named[0], to)? {
                        let types = it.types().into_iter();
                        all.push(types.map(|it| self.code.local(it)).collect::<Vec<u32>>());
                    }
                    let mut arms = Vec::new();
                    for it in [a, b] {
                        let codes = self.emitter.codes(it, to)?.concat();
                        let sets = all.concat().into_iter().zip(codes);
                        arms.push(sets.map(|(to, it)| To::Set(to, it)).collect());
                    }
                    let [first, second] =
                        <[Vec<To>; 2]>::try_from(arms).map_err(|_| "a choice is of two")?;
                    self.code.push(To::If(condition.one(), first, second));
                    parts = Self::values_of(vec![String::new(); all.len()], all);
                }
                Value::new(named[0], to.to_vec(), parts)
            }
            (Intrinsic::Repeat, [value]) => {
                let Some(&ty) = named.first() else {
                    return Err(wrong());
                };
                let Type::Array(element, count) = *self.emitter.types.get(ty) else {
                    return Err(wrong());
                };
                self.same(value.ty, element)?;
                self.repeat(ty, element, count, value, to)?
            }
            (Intrinsic::BlackBox, [value]) => value.clone(),
            (Intrinsic::Transmute, [value]) if named.len() == 2 => {
                self.same(value.ty, named[0])?;
                self.transmute(value, named[1], to)?
            }
            // Only hints.
            (Intrinsic::Prefetch, [_]) => self.emitter.nothing(unit)?,
            (Intrinsic::Offset, [at, bytes]) if self.is_pointer(at.ty) && bytes.ty == isize => {
                let sum = self.facts.sum(bytes.name());
                self.go_on(at, &sum, to[0])?
            }
            (Intrinsic::Distance, [a, b]) if self.is_pointer(a.ty) => {
                self.emitter.same_memory(a.vars[0], b.vars[0])?;
                for it in [a, b] {
                    self.emitter.vars.count(it.vars[0]);
                }
                self.made(isize, |own| {
                    if let Some((shape, _, _)) = own.emitter.cell(a.vars[0]) {
                        own.emitter.compared.insert(shape);
                    }
                    let Some((_, bytes, _)) = own.emitter.cell(a.vars[0]) else {
                        return Err(
                            "no translation for a distance in memory of an unknown type".into()
                        );
                    };
                    let lead = own.emitter.lead(a.vars[0])?;
                    let [a, b] =
                        [a, b].map(|it| own.emitter.codes(it, &it.vars).map(|it| it.concat()));
                    let [a, b] = [a?, b?];
                    match lead {
                        Lead::Elements(_) => {
                            let [block_a, index_a] =
                                a.try_into().map_err(|_| "a pointer has other locals")?;
                            let [block_b, index_b] =
                                b.try_into().map_err(|_| "a pointer has other locals")?;
                            let same_block = Expr::op(I::RefEq, [block_a.clone(), block_b.clone()]);
                            own.code.push(To::If(
                                Expr::op(I::I32Eqz, [same_block]),
                                vec![To::Unreachable],
                                vec![],
                            ));
                            let both_null = Expr::op(
                                I::I32And,
                                [
                                    Expr::op(I::RefIsNull, [block_a]),
                                    Expr::op(I::RefIsNull, [block_b]),
                                ],
                            );
                            let different_index =
                                Expr::op(I::I32Ne, [index_a.clone(), index_b.clone()]);
                            own.code.push(To::If(
                                Expr::op(I::I32And, [both_null, different_index]),
                                vec![To::Unreachable],
                                vec![],
                            ));
                            let count = Expr::op(
                                I::I64ExtendI32S,
                                [Expr::op(I::I32Sub, [index_a, index_b])],
                            );
                            Ok(if bytes > 1 {
                                Expr::op(I::I64Mul, [count, Expr::I64(bytes as i64)])
                            } else {
                                count
                            })
                        }
                        _ => {
                            let a = a.into_iter().next().ok_or("a pointer has no code")?;
                            let b = b.into_iter().next().ok_or("a pointer has no code")?;
                            Ok(Expr::op(I::I64ExtendI32S, [Expr::op(I::I32Sub, [a, b])]))
                        }
                    }
                })?
            }
            (Intrinsic::Addr, [at]) if self.is_pointer(at.ty) => {
                let part = Val {
                    name: ADDRESS.into(),
                    code: vec![Expr::Address],
                };
                let ty = self.intern(Type::Usize);
                Value {
                    sum: Some(Sum::address(self.facts.same(&at.names()), at.vars[0])),
                    ..Value::new(ty, Vec::new(), vec![part])
                }
            }
            (Intrinsic::WithAddr, [at, address]) if self.is_pointer(at.ty) => {
                let own = self.facts.same(&at.names());
                let mut sum = self.facts.sum(address.name());
                let base = sum.base.take();
                if base.as_ref() == Some(&own) {
                    // It goes on from its own address.
                    return self.go_on(at, &sum, to[0]);
                }
                if base.is_some() || own != ["0"] {
                    return Err("no translation for a pointer with another one's address".into());
                }
                // One without memory. Rattle has it wherever a slice or a `Vec` is empty.
                self.emitter.vars.count(to[0]);
                let mut code = Vec::new();
                if self.is_final {
                    let address = wrapped(address.one());
                    code = match self.emitter.lead(to[0])? {
                        Lead::Elements(array) => {
                            let none = crate::ir::zero(memory::object(array));
                            vec![none, address]
                        }
                        _ => vec![address],
                    };
                }
                Value::new(pointer, to.to_vec(), vec![Val::code(code)])
            }
            // One thread runs the module, so nothing gets in between.
            (Intrinsic::AtomicLoad(_), [at]) if self.is_pointer(at.ty) && named.len() == 1 => {
                let at = self.at(at.clone(), named[0])?;
                self.load(&at)?
            }
            (Intrinsic::AtomicStore(_), [at, value])
                if self.is_pointer(at.ty) && named.len() == 1 =>
            {
                let at = self.at(at.clone(), named[0])?;
                self.store(&at, value)?;
                self.emitter.nothing(unit)?
            }
            (Intrinsic::CompareExchange(_), [at, expected, value])
                if self.is_pointer(at.ty)
                    && named.len() == 1
                    && expected.ty == named[0]
                    && value.ty == named[0] =>
            {
                let at = self.at(at.clone(), named[0])?;
                let leaf = self.leaf(named[0])?;
                if !matches!(leaf, Leaf::Int(_) | Leaf::Bool) {
                    return Err(format!(
                        "no translation for CompareExchange on {}",
                        self.name(named[0])
                    ));
                }
                let mut old = self.load(&at)?;
                if self.is_final {
                    old.parts[0].code = vec![self.code.hold(leaf.value(), old.one())];
                }
                let new = self.made(named[0], |own| {
                    let same = ops::binary(
                        own.emitter,
                        &mut own.code,
                        Binary::Eq,
                        (leaf, leaf),
                        old.one(),
                        expected.one(),
                    )?;
                    Ok(Expr::op(I::Select, [value.one(), old.one(), same]))
                })?;
                self.store(&at, &new)?;
                old
            }
            (Intrinsic::Fetch(..) | Intrinsic::Swap(_), [at, value])
                if self.is_pointer(at.ty) && named.len() == 1 && value.ty == named[0] =>
            {
                let at = self.at(at.clone(), named[0])?;
                let leaf = self.leaf(named[0])?;
                let old = self.load(&at)?;
                let mut old = Value::new(named[0], Vec::new(), old.parts);
                if self.is_final {
                    old.parts[0].code = vec![self.code.hold(leaf.value(), old.one())];
                }
                let new = match intrinsic {
                    Intrinsic::Fetch(op, _) => self.made(named[0], |own| {
                        let leaves = (leaf, leaf);
                        let (a, b) = (old.one(), value.one());
                        ops::binary(own.emitter, &mut own.code, *op, leaves, a, b)
                    })?,
                    _ => value.clone(),
                };
                self.store(&at, &new)?;
                old
            }
            // The message of a panic, which a trap has no room for.
            (Intrinsic::SystemCall(name), [_, _]) if name == "report" => {
                self.emitter.scalar(0, isize)?
            }
            (Intrinsic::SystemCall(name), _) => {
                return Err(format!("no translation for the system call `{name}`"));
            }
            _ => return Err(format!("no translation for the intrinsic `{intrinsic:?}`")),
        })
    }

    /// The pointer that is so many bytes after another one.
    fn go_on(&mut self, at: &Value, sum: &Sum, to: Var) -> Result<Value> {
        let pointer = self.intern(Type::RawPointer);
        if sum.terms.is_empty() && sum.more == 0 {
            return Ok(Value {
                ty: pointer,
                ..at.clone()
            });
        }
        let var = at.vars[0];
        self.sum_for(var, sum)?;
        self.emitter.vars.count(var);
        self.emitter.vars.count(to);
        self.emitter.derive(to, var)?;
        let mut code = Vec::new();
        if self.is_final {
            let more = self.count_of(var, sum)?;
            let codes = self.emitter.codes(at, &[var])?.concat();
            code = match (self.emitter.lead(var)?, &codes[..]) {
                (Lead::Elements(_), [block, index]) => {
                    vec![block.clone(), plus(index.clone(), more)]
                }
                (Lead::Linear(leaf), [it]) => {
                    vec![memory::element_of(leaf, it.clone(), more)]
                }
                _ => return Err("a pointer goes on from what isn't an array".into()),
            };
        }
        Ok(Value::new(pointer, vec![to], vec![Val::code(code)]))
    }

    fn repeat(
        &mut self,
        ty: Id,
        element: Id,
        count: u64,
        value: &Value,
        to: &[Var],
    ) -> Result<Value> {
        self.emitter.unify(to, &value.vars)?;
        let to = to.to_vec();
        let Some((shape, _)) = self.emitter.info(ty)? else {
            return Ok(Value::new(ty, to, Vec::new()));
        };
        if !self.is_final {
            return Ok(Value::new(ty, to, vec![Val::default()]));
        }
        let (all, inner) = self.emitter.shapes.element(shape);
        let own = self
            .emitter
            .info(element)?
            .ok_or("an element has no size")?
            .0;
        let array = self.emitter.array_type(inner, &to)?;
        let codes = self.emitter.codes(value, &to)?;
        let one = |code| Ok(Value::new(ty, to.clone(), vec![Val::code(vec![code])]));
        let number = |it: u64| Expr::I32(it as i32);
        if let Shape::Leaf(_) | Shape::Simd(_) = self.emitter.shapes.info(own).shape {
            let mut given = codes.concat();
            given.push(number(all));
            return one(Expr::Op(I::ArrayNew(array), given));
        }
        let new = Expr::op(I::ArrayNewDefault(array), [number(all)]);
        let new = self.code.hold(memory::object(array), new);
        let is_unset = |it: &Val| matches!(it.code[..], [Expr::Dangling(0)]);
        if self.form(element)?.is_uninit && value.parts.iter().all(is_unset) {
            return one(new);
        }
        let each = all / count;
        let emitter = &mut *self.emitter;
        let (block, vars) = (new.clone(), &to);
        self.code.each(number(count), Expr::I32(0), |code, round| {
            let index = match each {
                1 => round,
                _ => {
                    let index = Expr::op(I::I32Mul, [round, number(each)]);
                    code.hold(ValType::I32, index)
                }
            };
            let place = At::Elements {
                array,
                block,
                index,
            };
            emitter.store(code, &place, own, vars, codes)
        })?;
        one(new)
    }

    fn transmute(&mut self, value: &Value, to: Id, vars: &[Var]) -> Result<Value> {
        let (own, form) = (self.form(value.ty)?, self.form(to)?);
        let from_size = self.emitter.layout(value.ty)?.size;
        if from_size != self.emitter.layout(to)?.size {
            // Rattle panics too. The library has such code for sizes that a type doesn't have, and never runs it.
            self.push(To::Unreachable);
            return self.emitter.nothing(to);
        }
        if own.shape == form.shape && self.same_representation(value.ty, to)? {
            return Ok(Value {
                ty: to,
                sum: None,
                ..value.clone()
            });
        }
        let refused = Err(format!(
            "no translation for a `transmute` from {} to {}",
            self.name(value.ty),
            self.name(to)
        ));
        let types = (
            self.emitter.types.get(value.ty).clone(),
            self.emitter.types.get(to).clone(),
        );
        let byte = self.intern(Type::Int(Int::U8));
        match types {
            (Type::Array(element, _), ty) if element == byte => match Leaf::of(&ty) {
                Some(Leaf::Int(int)) => self.made(to, |own| {
                    let shape = own.emitter.info(byte)?.ok_or("a byte has no size")?.0;
                    let array = own.emitter.array_type(shape, &[])?;
                    let block = own.atom(memory::object(array), value.one());
                    let place = At::Elements {
                        array,
                        block,
                        index: Expr::I32(0),
                    };
                    own.bytes_at(&place, int)
                }),
                _ => refused,
            },
            (ty, Type::Array(element, _)) if element == byte => match Leaf::of(&ty) {
                Some(Leaf::Int(int)) => self.made(to, |own| {
                    let shape = own.emitter.info(byte)?.ok_or("a byte has no size")?.0;
                    let array = own.emitter.array_type(shape, &[])?;
                    let value = own.atom(Leaf::Int(int).value(), value.one());
                    let all = bytes_of(int, &value);
                    let it = I::ArrayNewFixed {
                        array_type_index: array,
                        array_size: all.len() as u32,
                    };
                    Ok(Expr::Op(it, all))
                }),
                _ => refused,
            },
            // An enum without fields is its discriminant.
            (Type::Named(..), Type::Int(int)) if self.is_tag(&own) && vars.is_empty() => {
                let layout = self.emitter.layout(value.ty)?;
                let mut all = Vec::new();
                for tag in &layout.tags {
                    let Some(tag) = *tag else {
                        return refused;
                    };
                    all.push(ops::integer(int, tag)?.0);
                }
                self.made(to, |own| {
                    let tag = own.atom(ValType::I32, value.one());
                    let mut all = all.into_iter().enumerate().rev();
                    let (_, mut it) = all.next().ok_or("an enum has no variants")?;
                    for (at, own) in all {
                        let is_own = Expr::op(I::I32Eq, [tag.clone(), Expr::I32(at as i32)]);
                        it = Expr::op(I::Select, [own, it, is_own]);
                    }
                    Ok(it)
                })
            }
            _ => refused,
        }
    }

    /// A shape says which locals a value occupies. A transmute also needs them to describe
    /// the same bytes, including the tags that Wasm holds as variant numbers.
    fn same_representation(&mut self, from: Id, to: Id) -> Result<bool> {
        // Several variants can contain the same pair of types at every level.
        let mut seen = HashSet::new();
        let mut open = vec![(from, to)];
        while let Some((from, to)) = open.pop() {
            if from == to || !seen.insert((from, to)) {
                continue;
            }
            let (a, b) = (self.emitter.layout(from)?, self.emitter.layout(to)?);
            if a.size != b.size {
                return Ok(false);
            }
            if let Some(inner) = self.transparent_inner(from, &a)? {
                open.push((inner, to));
                continue;
            }
            if let Some(inner) = self.transparent_inner(to, &b)? {
                open.push((from, inner));
                continue;
            }
            match (self.emitter.types.get(from), self.emitter.types.get(to)) {
                (Type::Array(x, n), Type::Array(y, m)) | (Type::Simd(x, n), Type::Simd(y, m))
                    if n == m =>
                {
                    open.push((*x, *y))
                }
                (Type::Named(..), Type::Named(..)) => {
                    if a.tag != b.tag
                        || a.tags != b.tags
                        || a.untagged != b.untagged
                        || a.offsets.len() != b.offsets.len()
                        || (a.offsets.len() != 1 && a.offsets != b.offsets)
                    {
                        return Ok(false);
                    }
                    let xs = self.transmute_fields(from, &a)?;
                    let ys = self.transmute_fields(to, &b)?;
                    if xs.len() != ys.len() {
                        return Ok(false);
                    }
                    for ((i, x), (j, y)) in xs.into_iter().zip(ys) {
                        if i != j {
                            return Ok(false);
                        }
                        open.push((x, y));
                    }
                }
                _ if self.is_pointer(from) && self.is_pointer(to) => {}
                _ if self.is_double(from) && self.is_double(to) => {}
                // Signed and unsigned sub-word integers extend differently.
                (x, y) if Leaf::of(x).is_some_and(|leaf| Some(leaf) == Leaf::of(y)) => {}
                _ => return Ok(false),
            }
        }
        Ok(true)
    }

    /// In declaration order, skipping only zero-sized struct fields. For enums we already
    /// checked every variant's offsets, so the variant boundaries agree too.
    fn transmute_fields(&mut self, ty: Id, layout: &Layout) -> Result<Vec<(u64, Id)>> {
        let form = self.form(ty)?;
        let mut all = Vec::new();
        for (fields, offsets) in form.fields.iter().zip(&layout.offsets) {
            for (field, &offset) in fields.iter().zip(offsets) {
                if form.is_enum || self.emitter.layout(field.ty)?.size != 0 {
                    all.push((offset, field.ty));
                }
            }
        }
        Ok(all)
    }

    fn transparent_inner(&mut self, ty: Id, layout: &Layout) -> Result<Option<Id>> {
        if let Type::MaybeUninit(inner) = self.emitter.types.get(ty) {
            return Ok(Some(*inner));
        }
        let form = self.form(ty)?;
        if let [fields] = &form.fields[..]
            && let Some(i) = fields.iter().position(|f| f.at == crate::shape::At::Whole)
            && layout.offsets[0][i] == 0
            && self.emitter.layout(fields[i].ty)?.size == layout.size
        {
            return Ok(Some(fields[i].ty));
        }
        Ok(None)
    }

    fn is_tag(&self, form: &Form) -> bool {
        let shape = form.shape.map(|it| self.emitter.shapes.info(it));
        shape.is_some_and(|it| matches!(it.shape, Shape::Leaf(Leaf::Tag(_))))
    }

    /// A struct of these two fields.
    fn pair(&mut self, types: &[Id], all: [Expr; 2]) -> Result<Value> {
        let [ty] = types else {
            return Err("an operator with two results doesn't say their type".into());
        };
        let form = self.form(*ty)?;
        let fields = match &form.fields[..] {
            [own] if own.len() == 2 && !form.is_enum => [own[0].ty, own[1].ty],
            _ => return Err("an operator's two results aren't in a struct".into()),
        };
        let mut values = Vec::new();
        for (ty, it) in fields.into_iter().zip(all) {
            self.leaf(ty)?;
            values.push(self.made(ty, |_| Ok(it))?);
        }
        self.emitter.construct(*ty, 0, values, Vec::new())
    }
}

/// The bytes of an integer, of which the first are the low ones.
fn bytes_of(int: Int, value: &Expr) -> Vec<Expr> {
    let byte = |at: u32| {
        let by = at as i32 * 8;
        let it = match (int.bits(), by) {
            (64, 0) => wrapped(value.clone()),
            (64, by) => wrapped(Expr::op(I::I64ShrU, [value.clone(), Expr::I64(by.into())])),
            (_, 0) => value.clone(),
            (_, by) => Expr::op(I::I32ShrU, [value.clone(), Expr::I32(by)]),
        };
        // An array of bytes drops the others, but not what reads them from the stack.
        Expr::op(I::I32And, [it, Expr::I32(0xff)])
    };
    (0..int.bits() / 8).map(byte).collect()
}
