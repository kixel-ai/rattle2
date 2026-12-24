//! Writes a function's body as TypeScript. `logic/semantics/denotation/src` in Rattle says what each statement does.
//!
//! The same walk runs twice. The first time finds what each pointer leads to, and nothing that it writes is kept. The
//! second time knows that from the start, and only its text goes out.

use crate::emit::Emitter;
use crate::facts::{Facts, Sum};
use crate::flow::Flow;
use crate::form::{Form, Leaf, Part, Unit};
use crate::lines::{Line, Lines, atom};
use crate::ops::{self, Literal};
use crate::vars::{Target, Var};
use rattle_ir::plant;
use rattle_ir::syntax::*;
use rattle_ir::types::{Environment, Id, Result, Type, lookup};
use std::collections::HashMap;
use std::rc::Rc;

/// What stands for an address until nothing reads it. A block has none, so a program that needs the number is refused.
pub const ADDRESS: &str = "rs.ADDRESS";

/// What a block's slots are to TypeScript.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    /// Each of them holds a number.
    Numbers,
    Slots,
    /// Nothing in the function looks.
    Unknown,
}

impl Kind {
    pub fn ty(self) -> &'static str {
        match self {
            Kind::Numbers => "rs.Numbers",
            Kind::Slots => "rs.Slots",
            Kind::Unknown => "rs.Block",
        }
    }
}

/// A value: the text of each of its variables, and what its pointers lead to.
#[derive(Clone, Debug)]
pub struct Value {
    pub ty: Id,
    pub parts: Vec<String>,
    pub vars: Vec<Var>,
    /// What else is known of a number of bytes, or of an address.
    pub sum: Option<Sum>,
}

/// A number of slots, some of which is known.
#[derive(Clone, Debug)]
struct Index {
    text: Option<String>,
    more: u64,
}

impl Index {
    fn plus(&mut self, text: String) {
        self.text = Some(match self.text.take() {
            None => text,
            Some(it) => format!("{it} + {text}"),
        });
    }

    fn at(&self, offset: u64) -> String {
        match (&self.text, self.more + offset) {
            (None, more) => more.to_string(),
            (Some(it), 0) => it.clone(),
            (Some(it), more) => format!("{it} + {more}"),
        }
    }
}

/// A place in memory.
struct Address {
    block: String,
    kind: Kind,
    index: Index,
    ty: Id,
    /// What the pointers there lead to.
    vars: Vec<Var>,
    /// What the pointer leads to, if the place is one of those and not a field of one.
    whole: Option<Var>,
    /// The bytes there are those of an integer.
    is_bytes: bool,
}

fn one(ty: Id, text: String) -> Value {
    Value {
        ty,
        parts: vec![text],
        vars: Vec::new(),
        sum: None,
    }
}

pub struct Body<'e, 't, 'p> {
    pub emitter: &'e mut Emitter<'t, 'p>,
    pub path: &'e str,
    pub environment: Environment,
    pub locals: Vec<Id>,
    pub flow: Rc<Flow>,
    /// What each storage has that is variables and not memory, by the local with its address.
    pub plain: HashMap<usize, Value>,
    /// What the pointers of each variable lead to.
    pub vars: Vec<Vec<Var>>,
    pub result: Id,
    pub result_vars: Vec<Var>,
    pub is_final: bool,
    pub scopes: Vec<(bool, usize)>,
    pub labels: usize,
    pub lines: Lines,
    pub facts: Facts,
}

pub fn ends(statements: &[Statement]) -> bool {
    matches!(
        statements.last(),
        Some(Statement::Return(_) | Statement::Abort | Statement::Unreachable | Statement::Exit(_))
    )
}

impl Body<'_, '_, '_> {
    pub fn run(&mut self, statements: &[Statement]) -> Result<()> {
        self.lines = Lines::default();
        self.scopes.clear();
        self.labels = 0;
        self.facts.clear();
        self.plain.clear();
        self.statements(statements)?;
        // Rattle proved that every way through the body returns.
        if !ends(statements) {
            self.unreachable();
        }
        Ok(())
    }

    fn unreachable(&mut self) {
        let path = self.path;
        self.line(format!("throw rs.unreachable({path:?});"));
    }

    fn line(&mut self, text: String) {
        self.lines.push(Line::Text(text));
    }

    /// The statements of a branch or a loop, on the way to which other ones may or may not have run.
    fn inner(&mut self, statements: &[Statement]) -> Result<()> {
        self.lines.depth += 1;
        self.statements(statements)?;
        self.lines.depth -= 1;
        self.facts.clear();
        Ok(())
    }

    fn statements(&mut self, statements: &[Statement]) -> Result<()> {
        statements.iter().try_for_each(|it| self.statement(it))
    }

    fn local(&self, index: usize) -> Result<Id> {
        self.locals
            .get(index)
            .copied()
            .ok_or(format!("there is no local _{index}"))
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

    pub fn variable(&self, variable: usize, part: usize) -> String {
        let (local, more) = self.flow.variables[variable];
        let mut name = format!("_{local}");
        if more > 0 {
            name += &format!("${more}");
        }
        if part > 0 {
            name += &format!("_{part}");
        }
        name
    }

    fn unify(&mut self, left: &[Var], right: &[Var]) -> Result<()> {
        if left.len() != right.len() {
            return Err("two values of a type have other pointers".into());
        }
        for (&a, &b) in left.iter().zip(right) {
            self.emitter.vars.unify(a, b)?;
        }
        Ok(())
    }

    fn fresh(&mut self, count: usize) -> Vec<Var> {
        (0..count).map(|_| self.emitter.vars.fresh()).collect()
    }

    pub fn kind(&self, var: Var) -> Kind {
        self.emitter.kind(var)
    }

    // ---- Statements

    fn declare(&mut self, name: &str, part: Part, vars: &[Var]) -> Result<()> {
        let (ty, zero) = self.emitter.declared(part, vars)?;
        self.lines.declare(name, ty, zero);
        Ok(())
    }

    /// Gives the variables that a statement sets these values, all at once.
    fn set(&mut self, statement: &Statement, local: usize, value: Value) -> Result<()> {
        let own = self.local(local)?;
        self.same(value.ty, own)
            .map_err(|it| format!("at _{local}: {it}"))?;
        let variable = self.flow.write(statement)?;
        let vars = self.vars[variable].clone();
        self.unify(&vars, &value.vars)
            .map_err(|it| format!("at _{local}: {it}"))?;
        let form = self.form(own)?;
        let names: Vec<String> = (0..form.parts.len())
            .map(|it| self.variable(variable, it))
            .collect();
        for (name, &part) in names.iter().zip(&form.parts) {
            self.declare(name, part, &vars)?;
        }
        if value.parts.len() != names.len() {
            return Err("a value has another number of parts".into());
        }
        // A later part may read what an earlier one would have changed.
        let clashes =
            (1..names.len()).any(|it| crate::lines::mentions(&value.parts[it], &names[..it]));
        let sum = value.sum;
        let mut values = value.parts;
        self.facts.sets(&names, &values, sum);
        if clashes {
            for (value, &part) in values.iter_mut().zip(&form.parts) {
                let name = self.lines.temporary();
                self.declare(&name, part, &vars)?;
                self.lines
                    .push(Line::Set(name.clone(), std::mem::replace(value, name)));
            }
        }
        for (name, value) in names.into_iter().zip(values) {
            self.lines.push(Line::Set(name, value));
        }
        Ok(())
    }

    fn statement(&mut self, statement: &Statement) -> Result<()> {
        match statement {
            Statement::Assign(local, rvalue) => {
                let hint = self.local(*local)?;
                let value = self.rvalue(rvalue, hint)?;
                self.set(statement, *local, value)?;
            }
            Statement::Store(place, operand) if self.is_plain(place) => {
                let own = self.plain_at(place)?;
                let value = self.operand(operand)?;
                self.same(value.ty, own.ty)?;
                self.unify(&own.vars, &value.vars)?;
                // No value reads one of these: the statements that load from them give it to a local.
                self.facts.sets(&own.parts, &value.parts, None);
                for (name, value) in own.parts.into_iter().zip(value.parts) {
                    self.lines.push(Line::Set(name, value));
                }
            }
            Statement::Store(place, operand) => {
                let at = self.place(place)?;
                let value = self.operand(operand)?;
                self.store(&at, &value)?;
            }
            Statement::Bulk(local, bulk, operands) => {
                self.bulk(*bulk, operands)?;
                let unit = self.intern(Type::Unit);
                let value = self.zero(unit)?;
                self.set(statement, *local, value)?;
            }
            Statement::Vector(..) => return Err("no translation for a vector".into()),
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
                let form = self.form(ty)?;
                let own = self.fresh(form.pointers);
                let has_array = form.parts.iter().any(|it| matches!(it, Part::Array(..)));
                if self.flow.plain.contains(local) && !has_array {
                    let names = 0..form.parts.len();
                    let names: Vec<String> = names.map(|it| format!("_{local}$s{it}")).collect();
                    for (name, &part) in names.iter().zip(&form.parts) {
                        self.declare(name, part, &own)?;
                    }
                    let value = Value {
                        ty,
                        parts: names,
                        vars: own,
                        sum: None,
                    };
                    self.plain.insert(*local, value);
                    return self.statements(body);
                }
                let var = self.emitter.vars.fresh();
                self.leads_to(var, ty, &own)?;
                let pointer = self.intern(Type::RawPointer);
                let block = self.emitter.zeros(&form)?;
                let value = Value {
                    ty: pointer,
                    parts: vec![block, "0".into()],
                    vars: vec![var],
                    sum: None,
                };
                self.set(statement, *local, value)?;
                self.statements(body)?;
            }
            Statement::WithWitness(_) => return Err("no translation for a `dyn`".into()),
            Statement::Cond(condition, on_true, on_false) => {
                let condition = self.operand(condition)?;
                if *self.emitter.types.get(condition.ty) != Type::Bool {
                    return Err("a condition isn't a `bool`".into());
                }
                let condition = &condition.parts[0];
                if on_true.is_empty() {
                    self.line(format!("if (!{condition}) {{"));
                    self.inner(on_false)?;
                } else {
                    self.line(format!("if ({condition}) {{"));
                    self.inner(on_true)?;
                    if !on_false.is_empty() {
                        self.line("} else {".into());
                        self.inner(on_false)?;
                    }
                }
                self.line("}".into());
            }
            Statement::Switch(operand, arms, otherwise) => {
                self.switch(operand, arms, otherwise)?;
            }
            Statement::Block(body) => self.scope(false, body)?,
            Statement::Loop(body) => self.scope(true, body)?,
            Statement::Exit(depth) => {
                // A jump back to a loop would never end, so the mistake is only one out of it.
                let depth = plant!(*depth, "js-exit-depth" => match self.scopes.iter().rev().nth(depth.saturating_sub(1)) {
                    Some((false, _)) => depth.saturating_sub(1),
                    _ => *depth,
                });
                let scope = self.scopes.iter().rev().nth(depth);
                let &(is_loop, label) = scope.ok_or("an exit leaves the function")?;
                self.line(match is_loop {
                    true => format!("continue l{label};"),
                    false => format!("break b{label};"),
                });
            }
            Statement::Return(operand) => {
                let value = self.operand(operand)?;
                self.same(value.ty, self.result)?;
                let vars = self.result_vars.clone();
                self.unify(&vars, &value.vars)?;
                self.line(match &value.parts[..] {
                    [] => "return;".into(),
                    [one] => format!("return {one};"),
                    all => format!("return [{}];", all.join(", ")),
                });
            }
            Statement::Abort => {
                let path = self.path;
                self.line(format!("throw rs.abort({path:?});"));
            }
            Statement::Unreachable => self.unreachable(),
        }
        Ok(())
    }

    fn scope(&mut self, is_loop: bool, body: &[Statement]) -> Result<()> {
        let label = self.labels;
        self.labels += 1;
        self.scopes.push((is_loop, label));
        if is_loop {
            self.facts.clear();
        }
        self.line(match is_loop {
            true => format!("l{label}: while (true) {{"),
            false => format!("b{label}: {{"),
        });
        self.inner(body)?;
        self.line("}".into());
        self.scopes.pop();
        Ok(())
    }

    fn switch(
        &mut self,
        operand: &Operand,
        arms: &[(Vec<u128>, Vec<Statement>)],
        otherwise: &[Statement],
    ) -> Result<()> {
        let value = self.operand(operand)?;
        let own = self.emitter.types.get(value.ty).clone();
        let text = value.parts.first().cloned().unwrap_or_default();
        // Rattle's keys are the bits of the number.
        let key = |bits: u128| -> Result<Literal> {
            match Leaf::of(&own) {
                Some(Leaf::Bool) if bits < 2 => Ok(Literal::Number((bits == 1).to_string())),
                Some(Leaf::Small(int) | Leaf::Wide(int)) => ops::integer(int, bits),
                _ => Err("a switch isn't on an integer".into()),
            }
        };
        let mut keys = Vec::new();
        for (bits, _) in arms {
            let own: Result<Vec<Literal>> = bits.iter().map(|&it| key(it)).collect();
            keys.push(own?);
        }
        let has_limbs = keys
            .iter()
            .flatten()
            .any(|it| matches!(it, Literal::Limbs(_)));
        if !has_limbs {
            // A number is never equal to limbs, so those get to the `default`.
            self.line(format!("switch ({text}) {{"));
            self.lines.depth += 1;
            for (keys, (_, body)) in keys.iter().zip(arms) {
                let labels: Vec<String> = keys
                    .iter()
                    .map(|it| {
                        let (Literal::Number(it) | Literal::Limbs(it)) = it;
                        format!("case {it}:")
                    })
                    .collect();
                self.line(format!("{} {{", labels.join(" ")));
                self.inner(body)?;
                self.line(match ends(body) {
                    true => "}".into(),
                    false => "} break;".into(),
                });
            }
            self.line("default: {".into());
            self.inner(otherwise)?;
            self.line("}".into());
            self.lines.depth -= 1;
            self.line("}".into());
            return Ok(());
        }
        let mut start = "";
        for (keys, (_, body)) in keys.into_iter().zip(arms) {
            let tests: Vec<String> = keys
                .into_iter()
                .map(|it| {
                    let key = match it {
                        Literal::Number(it) => it,
                        Literal::Limbs(it) => self.emitter.limbs(it),
                    };
                    format!("rs.eq({text}, {key})")
                })
                .collect();
            self.line(format!("{start}if ({}) {{", tests.join(" || ")));
            self.inner(body)?;
            start = "} else ";
        }
        self.line("} else {".into());
        self.inner(otherwise)?;
        self.line("}".into());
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
        let (path, arguments) = self.callee(callee)?;
        let (parameters, result, vars) = self.emitter.scheme(&path, &arguments)?;
        if parameters.len() != values.len() {
            return Err(format!("a call of {path} has another number of arguments"));
        }
        let mut given = Vec::new();
        for (value, &ty) in values.iter().zip(&parameters) {
            self.same(value.ty, ty)
                .map_err(|it| format!("in a call of {path}: {it}"))?;
            given.extend(value.vars.iter().copied());
        }
        let form = self.form(result)?;
        let count = given.len();
        if vars.len() != count + form.pointers {
            return Err(format!("a call of {path} has other pointers"));
        }
        self.unify(&given, &vars[..count])
            .map_err(|it| format!("in a call of {path}: {it}"))?;
        // What takes the result may know more of it than the function does.
        let variable = self.flow.write(statement)?;
        let own = self.vars[variable].clone();
        self.same(result, self.local(local)?)?;
        self.unify(&own, &vars[count..])
            .map_err(|it| format!("in what a call of {path} gives: {it}"))?;
        let names: Vec<String> = (0..form.parts.len())
            .map(|it| self.variable(variable, it))
            .collect();
        self.facts.sets(&names, &[], None);
        if !self.is_final {
            return Ok(());
        }
        let name = self.emitter.function(&path, &arguments, &vars)?;
        let texts: Vec<String> = values.into_iter().flat_map(|it| it.parts).collect();
        let text = format!("{name}({})", texts.join(", "));
        for (name, &part) in names.iter().zip(&form.parts) {
            self.declare(name, part, &own)?;
        }
        self.lines.push(Line::Call(names, text));
        Ok(())
    }

    fn callee(&mut self, callee: &Callee) -> Result<(String, Vec<Id>)> {
        let known = |body: &Self, generics: &[Generic]| -> Result<Vec<Id>> {
            generics
                .iter()
                .map(|it| match it {
                    Generic::Known(term) => lookup(&body.environment, *term),
                    _ => Err("no translation for a `dyn`".into()),
                })
                .collect()
        };
        match callee {
            Callee::Function(path, arguments) => Ok((path.clone(), known(self, arguments)?)),
            Callee::Method(Generic::Known(term), trait_name, index, more) => {
                let more = known(self, more)?;
                let witness = lookup(&self.environment, *term)?;
                self.emitter
                    .types
                    .method(witness, trait_name, *index, &more)
            }
            Callee::Method(..) => Err("no translation for a call through a `dyn`".into()),
            Callee::Indirect(_) => Err("no translation for a call through a pointer".into()),
        }
    }

    // ---- Memory

    /// Says that a pointer leads to a value of this type, whose pointers lead to these.
    fn leads_to(&mut self, var: Var, ty: Id, vars: &[Var]) -> Result<()> {
        if let Some(unit) = self.emitter.unit(ty)? {
            let vars = vars.to_vec();
            self.emitter.vars.leads_to(var, Target { unit, vars })?;
        }
        Ok(())
    }

    /// Whether a place is in a storage that is variables.
    fn is_plain(&self, place: &Place) -> bool {
        matches!(&place.pointer, Operand::Copy(local) if self.plain.contains_key(local))
    }

    /// The variables of a place in such a storage.
    fn plain_at(&mut self, place: &Place) -> Result<Value> {
        let own = match &place.pointer {
            Operand::Copy(local) => self.plain.get(local).cloned(),
            _ => None,
        };
        let mut value = own.ok_or("a storage isn't variables")?;
        for it in &place.projections {
            let Projection::Field(variant, index) = it else {
                return Err("a storage of variables has only fields".into());
            };
            value = self.extract(&value, *variant, *index)?;
        }
        Ok(value)
    }

    fn place(&mut self, place: &Place) -> Result<Address> {
        let pointer = self.operand(&place.pointer)?;
        if !self.is_pointer(pointer.ty) {
            return Err("a place isn't at a pointer".into());
        }
        let [block, start] = &pointer.parts[..] else {
            return Err("a pointer isn't a block and an index".into());
        };
        let var = pointer.vars[0];
        let ty = self.resolve(place.ty)?;
        let mut index = Index {
            text: None,
            more: 0,
        };
        match start.parse() {
            Ok(it) => index.more = it,
            Err(_) => index.plus(atom(start)),
        }
        let is_unaligned = place
            .projections
            .iter()
            .any(|it| matches!(it, Projection::Unaligned));
        let is_wide = matches!(
            Leaf::of(self.emitter.types.get(ty)),
            Some(Leaf::Small(int) | Leaf::Wide(int)) if int.bits() > 8
        );
        // Only bytes are where an integer can be at any address.
        if is_unaligned && is_wide {
            if place.projections.len() != 1 {
                return Err("no translation for a part of an unaligned place".into());
            }
            let byte = self.intern(Type::Int(Int::U8));
            self.leads_to(var, byte, &[])?;
            self.count_by(var, byte)?;
            return Ok(Address {
                block: block.clone(),
                kind: Kind::Numbers,
                index,
                ty,
                vars: Vec::new(),
                whole: Some(var),
                is_bytes: true,
            });
        }
        let form = self.form(ty)?;
        let vars = self.fresh(form.pointers);
        self.leads_to(var, ty, &vars)?;
        let mut at = Address {
            block: block.clone(),
            kind: self.kind(var),
            index,
            ty,
            vars,
            whole: Some(var),
            is_bytes: false,
        };
        for projection in &place.projections {
            match projection {
                Projection::Unaligned => {}
                Projection::Field(variant, number) => {
                    let form = self.form(at.ty)?;
                    if let Type::Array(element, count) = *self.emitter.types.get(at.ty) {
                        if *variant != 0 || *number as u64 >= count {
                            return Err(format!("a place has no field {variant}.{number}"));
                        }
                        at.index.more += self.form(element)?.slots * *number as u64;
                        at.ty = element;
                        self.count(&at)?;
                        continue;
                    }
                    let field = form.fields.get(*variant).and_then(|it| it.get(*number));
                    let field = *field.ok_or(format!("a place has no field {variant}.{number}"))?;
                    let own = self.form(field.ty)?.pointers;
                    at.index.more += plant!(
                        field.slot,
                        "js-field-slot" => if *number > 0 { field.slot - 1 } else { field.slot }
                    );
                    at.ty = field.ty;
                    at.vars = at.vars[field.pointer..field.pointer + own].to_vec();
                    at.whole = None;
                }
                Projection::Further(count) => self.step(&mut at, count)?,
                Projection::Element(index) => {
                    let Type::Array(element, _) = *self.emitter.types.get(at.ty) else {
                        let name = self.name(at.ty);
                        return Err(format!("{name} isn't an array"));
                    };
                    at.ty = element;
                    self.step(&mut at, index)?;
                }
            }
        }
        Ok(at)
    }

    /// Notes that something goes from one of these to the next, so that a pointer can't lead to a larger type.
    fn count(&mut self, at: &Address) -> Result<()> {
        match at.whole {
            Some(var) => self.count_by(var, at.ty),
            None => Ok(()),
        }
    }

    fn count_by(&mut self, var: Var, ty: Id) -> Result<()> {
        match self.emitter.unit(ty)? {
            Some(unit) => self.emitter.vars.count_by(var, &unit),
            None => Ok(()),
        }
    }

    /// Goes on by some values of the place's type.
    fn step(&mut self, at: &mut Address, count: &Operand) -> Result<()> {
        let slots = self.form(at.ty)?.slots;
        let count = self.operand(count)?;
        let is_word = matches!(self.emitter.types.get(count.ty), Type::Usize | Type::Isize);
        if !is_word {
            return Err("an index isn't a `usize` or an `isize`".into());
        }
        self.count(at)?;
        if slots == 0 {
            return Ok(());
        }
        let count = &count.parts[0];
        match (count.parse::<u64>(), slots) {
            (Ok(it), _) => at.index.more += it * slots,
            (_, 1) => at.index.plus(format!("rs.index({count})")),
            _ => at.index.plus(format!("rs.index({count}) * {slots}")),
        }
        Ok(())
    }

    fn address(&mut self, at: Address) -> Result<Value> {
        if at.is_bytes {
            return Err("no translation for the address of an unaligned place".into());
        }
        let var = match at.whole {
            Some(var) => var,
            None => {
                let var = self.emitter.vars.fresh();
                self.leads_to(var, at.ty, &at.vars)?;
                var
            }
        };
        let block = match (at.kind, self.kind(var)) {
            // Only TypeScript minds.
            (Kind::Slots, Kind::Numbers) => format!("rs.numbers({})", at.block),
            _ => at.block.clone(),
        };
        let pointer = self.intern(Type::RawPointer);
        let index = plant!(at.index.at(0), "js-slice-offset" => match at.index.text {
            Some(_) => at.index.more.to_string(),
            None => at.index.at(0),
        });
        Ok(Value {
            ty: pointer,
            parts: vec![block, index],
            vars: vec![var],
            sum: None,
        })
    }

    fn load(&mut self, at: &Address) -> Result<Value> {
        if at.is_bytes {
            let own = self.emitter.types.get(at.ty).clone();
            let Some(Leaf::Small(int) | Leaf::Wide(int)) = Leaf::of(&own) else {
                return Err("an unaligned place isn't of an integer".into());
            };
            let text = format!("rs.{}At({}, {})", int.rust(), at.block, at.index.at(0));
            return Ok(Value {
                ty: at.ty,
                parts: vec![text],
                vars: Vec::new(),
                sum: None,
            });
        }
        let form = self.form(at.ty)?;
        let mut parts = Vec::new();
        for (&part, &start) in form.parts.iter().zip(&form.starts) {
            let (block, index) = (&at.block, at.index.at(start));
            let read = |name: &str| format!("rs.{name}({block}, {index})");
            parts.push(match part {
                Part::Leaf(leaf) if leaf.is_number() => match at.kind {
                    // A debug build looks whether the block has the slot.
                    Kind::Numbers if !self.emitter.is_debug => format!("{}[{index}]", atom(block)),
                    _ => read("num"),
                },
                Part::Leaf(Leaf::Bool) => read("boolean"),
                Part::Leaf(_) => read("wide"),
                Part::Block(number) => match self.kind(at.vars[number]) {
                    Kind::Numbers => read("numbersAt"),
                    Kind::Slots => read("slotsAt"),
                    Kind::Unknown => read("blockAt"),
                },
                Part::Index => read("num"),
                Part::Array(element, count, _) => {
                    let inner = self.form(element)?;
                    let slots = inner.slots * count;
                    let is_numbers = self.emitter.array_kind(element)? == Kind::Numbers;
                    let name = match is_numbers {
                        true => "sliceNumbers",
                        false => "slice",
                    };
                    format!("rs.{name}({block}, {index}, {slots})")
                }
            });
        }
        Ok(Value {
            ty: at.ty,
            parts,
            vars: at.vars.clone(),
            sum: None,
        })
    }

    fn store(&mut self, at: &Address, value: &Value) -> Result<()> {
        self.same(value.ty, at.ty)?;
        if at.is_bytes {
            let own = self.emitter.types.get(at.ty).clone();
            let Some(Leaf::Small(int) | Leaf::Wide(int)) = Leaf::of(&own) else {
                return Err("an unaligned place isn't of an integer".into());
            };
            let bytes = int.bits() / 8;
            let (block, index) = (&at.block, at.index.at(0));
            let value = &value.parts[0];
            self.line(format!("rs.store{bytes}({block}, {index}, {value});"));
            return Ok(());
        }
        self.unify(&at.vars.clone(), &value.vars)?;
        let form = self.form(at.ty)?;
        for ((&part, &start), value) in form.parts.iter().zip(&form.starts).zip(&value.parts) {
            let (block, index) = (&at.block, at.index.at(start));
            let text = match part {
                Part::Array(element, count, _) => {
                    let slots = self.form(element)?.slots * count;
                    format!("rs.put({block}, {index}, {value}, {slots});")
                }
                _ if self.emitter.is_debug => {
                    format!("{0}[rs.at({0}, {index})] = {value};", atom(block))
                }
                _ => format!("{}[{index}] = {value};", atom(block)),
            };
            self.line(text);
        }
        Ok(())
    }

    /// The text of a number of bytes as slots of what a pointer leads to.
    fn slots(&mut self, var: Var, bytes: &str) -> Result<String> {
        let sum = self.facts.sum(bytes);
        self.slots_of(var, &sum)
    }

    fn slots_of(&mut self, var: Var, sum: &Sum) -> Result<String> {
        // Nothing here may load one, but a number of bytes that comes of a type's size counts its values.
        if let Some(ty) = sum.of
            && self.emitter.vars.target(var).is_none()
        {
            let vars = self.form(ty)?.pointers;
            let vars = self.fresh(vars);
            self.leads_to(var, ty, &vars)?;
        }
        self.emitter.vars.count(var);
        self.emitter.slots(var, sum, self.is_final)
    }

    fn bulk(&mut self, bulk: Bulk, operands: &[Operand]) -> Result<()> {
        let [first, second, size] = operands else {
            return Err("a bulk operation doesn't have three operands".into());
        };
        let to = self.operand(first)?;
        let second = self.operand(second)?;
        let size = self.operand(size)?;
        match bulk {
            Bulk::Copy | Bulk::CopyNonoverlapping => {
                self.unify(&to.vars, &second.vars)?;
                let count = self.slots(to.vars[0], &size.parts[0])?;
                let [to, from] = [to, second].map(|it| it.parts.join(", "));
                self.line(format!("rs.copy({to}, {from}, {count});"));
            }
            Bulk::Fill => {
                let byte = self.intern(Type::Int(Int::U8));
                self.leads_to(to.vars[0], byte, &[])
                    .and_then(|()| self.count_by(to.vars[0], byte))
                    .map_err(|it| format!("no translation for a fill but of bytes: {it}"))?;
                let count = self.slots(to.vars[0], &size.parts[0])?;
                let (to, value) = (to.parts.join(", "), &second.parts[0]);
                self.line(format!("rs.fill({to}, {value}, {count});"));
            }
            Bulk::Compare => return Err("no translation for a comparison of memory".into()),
        }
        Ok(())
    }

    // ---- Values

    fn zero(&mut self, ty: Id) -> Result<Value> {
        self.emitter.zero(ty)
    }

    fn operand(&mut self, operand: &Operand) -> Result<Value> {
        match *operand {
            Operand::Copy(local) => {
                let ty = self.local(local)?;
                let variable = self.flow.read(operand)?;
                let form = self.form(ty)?;
                let vars = self.vars[variable].clone();
                let parts: Vec<String> = (0..form.parts.len())
                    .map(|it| self.variable(variable, it))
                    .collect();
                for (name, &part) in parts.iter().zip(&form.parts) {
                    self.declare(name, part, &vars)?;
                }
                Ok(Value {
                    ty,
                    parts,
                    vars,
                    sum: None,
                })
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

    /// Whether the type is a float whose NaN has bits.
    fn has_bits(&self, ty: Id) -> bool {
        matches!(self.emitter.types.get(ty), Type::Float(_))
    }

    /// `hint` is the type of the local that it goes to, which the operators with one possible result don't need.
    fn rvalue(&mut self, rvalue: &Rvalue, hint: Id) -> Result<Value> {
        let is_debug = self.emitter.is_debug;
        let usize = self.intern(Type::Usize);
        let u32 = self.intern(Type::Int(Int::U32));
        let bool = self.intern(Type::Bool);
        Ok(match rvalue {
            Rvalue::Operand(operand) => self.operand(operand)?,
            Rvalue::Unary(op, ty, operand) => {
                let value = self.operand_as(*ty, operand)?;
                let leaf = self.leaf(value.ty)?;
                let result = match op {
                    Unary::IsNan => bool,
                    _ => self.float_or(*ty, hint)?,
                };
                one(result, ops::unary(*op, leaf, &value.parts[0], is_debug)?)
            }
            Rvalue::Binary(op, ty, left, right) => {
                let a = self.operand_as(*ty, left)?;
                let b = self.operand(right)?;
                if self.is_pointer(a.ty) && self.is_pointer(b.ty) {
                    return self.compare(*op, &a, &b);
                }
                let (left, right) = (self.leaf(a.ty)?, self.leaf(b.ty)?);
                let text = ops::binary(*op, left, right, &a.parts[0], &b.parts[0], is_debug)?;
                let result = match op {
                    Binary::Eq | Binary::Ne | Binary::Lt | Binary::Le | Binary::Gt | Binary::Ge => {
                        bool
                    }
                    Binary::ThreeWay => self.intern(Type::Int(Int::I8)),
                    _ => self.float_or(*ty, hint)?,
                };
                Value {
                    sum: match self.emitter.types.get(a.ty) {
                        Type::Usize | Type::Isize => {
                            self.facts.apply(*op, &a.parts[0], &b.parts[0])
                        }
                        _ => None,
                    },
                    ..one(result, text)
                }
            }
            Rvalue::MulAdd(ty, [a, b, c]) => {
                let values = [a, b, c].map(|it| self.operand_as(*ty, it));
                let [a, b, c] = values;
                let (a, b, c) = (a?, b?, c?);
                let Leaf::Float(format) = self.leaf(a.ty)? else {
                    return Err("no translation for `mul_add` on an integer".into());
                };
                let text = ops::mul_add(format, [&a.parts[0], &b.parts[0], &c.parts[0]]);
                one(self.float_or(*ty, hint)?, text)
            }
            Rvalue::Cast(kind, from, to, operand) => {
                let value = self.operand_as(*from, operand)?;
                let to = self.float_or(*to, hint)?;
                let (own, leaf) = (self.leaf(value.ty)?, self.leaf(to)?);
                let has_bits = self.has_bits(to);
                one(
                    to,
                    ops::cast(*kind, own, leaf, &value.parts[0], has_bits, is_debug)?,
                )
            }
            // MIR lets us choose the NaN's bits, and the runtime always gives the same.
            Rvalue::ChooseBits(format, operand) => {
                let value = self.operand_as(Ty::MaybeNan(*format), operand)?;
                Value {
                    ty: self.resolve(Ty::Float(*format))?,
                    ..value
                }
            }
            Rvalue::Construct(ty, variant, operands) => {
                let ty = self.resolve(*ty)?;
                let mut values = Vec::new();
                for operand in operands {
                    values.push(self.operand(operand)?);
                }
                self.construct(ty, *variant, values)?
            }
            Rvalue::Extract(operand, variant, index) => {
                let value = self.operand(operand)?;
                self.extract(&value, *variant, *index)?
            }
            Rvalue::VariantOf(operand) => {
                let value = self.operand(operand)?;
                let text = match self.has_tag(value.ty)? {
                    true => value.parts[0].clone(),
                    false => "0".into(),
                };
                one(u32, text)
            }
            Rvalue::VariantAt(place) if self.is_plain(place) => {
                let value = self.plain_at(place)?;
                let text = match self.has_tag(value.ty)? {
                    true => value.parts[0].clone(),
                    false => "0".into(),
                };
                one(u32, text)
            }
            Rvalue::Load(place) if self.is_plain(place) => self.plain_at(place)?,
            Rvalue::VariantAt(place) => {
                let at = self.place(place)?;
                let text = match (self.has_tag(at.ty)?, at.kind) {
                    (false, _) => "0".into(),
                    (true, Kind::Numbers) => format!("{}[{}]", atom(&at.block), at.index.at(0)),
                    (true, _) => format!("rs.num({}, {})", at.block, at.index.at(0)),
                };
                one(u32, text)
            }
            Rvalue::Load(place) => {
                let at = self.place(place)?;
                self.load(&at)?
            }
            Rvalue::AddressOf(place) => {
                let at = self.place(place)?;
                self.address(at)?
            }
            Rvalue::SizeOf(ty) => {
                let ty = self.resolve(*ty)?;
                self.size_of(ty)?
            }
            Rvalue::AlignOf(ty) => {
                let ty = self.resolve(*ty)?;
                one(usize, self.emitter.layout(ty)?.align.to_string())
            }
            Rvalue::SizeFrom(Generic::Known(term)) => {
                let ty = lookup(&self.environment, *term)?;
                self.size_of(ty)?
            }
            Rvalue::AlignFrom(Generic::Known(term)) => {
                let ty = lookup(&self.environment, *term)?;
                one(usize, self.emitter.layout(ty)?.align.to_string())
            }
            Rvalue::ConstValue(term) => {
                let number = lookup(&self.environment, *term)?;
                let number = self.emitter.types.number(number)?;
                self.emitter.scalar(number.into(), usize)?
            }
            Rvalue::StaticPointer(path) => {
                let (name, var) = self.emitter.static_of(path)?;
                Value {
                    ty: self.intern(Type::RawPointer),
                    parts: vec![name, "0".into()],
                    vars: vec![var],
                    sum: None,
                }
            }
            Rvalue::Intrinsic(intrinsic, types, operands) => {
                self.intrinsic(intrinsic, types, operands)?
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

    fn size_of(&mut self, ty: Id) -> Result<Value> {
        let size = self.emitter.layout(ty)?.size;
        let sum = Sum {
            more: i64::try_from(size).map_err(|_| "a type is too large")?,
            of: Some(ty),
            ..Sum::default()
        };
        Ok(Value {
            sum: Some(sum),
            ..one(self.intern(Type::Usize), size.to_string())
        })
    }

    fn compare(&mut self, op: Binary, a: &Value, b: &Value) -> Result<Value> {
        let bool = self.intern(Type::Bool);
        let ([a, i], [b, j]) = (&a.parts[..], &b.parts[..]) else {
            return Err("a pointer isn't a block and an index".into());
        };
        let text = match op {
            Binary::Eq => format!("{a} === {b} && {i} === {j}"),
            Binary::Ne => format!("{a} !== {b} || {i} !== {j}"),
            _ => {
                return Err(format!(
                    "no translation for the operator `{op:?}` on a pointer"
                ));
            }
        };
        Ok(one(bool, text))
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
            Type::Named(..) => Ok(self.form(ty)?.has_tag),
            Type::Array(..) => Ok(false),
            _ => Err(format!("{} has no variants", self.name(ty))),
        }
    }

    fn construct(&mut self, ty: Id, variant: usize, values: Vec<Value>) -> Result<Value> {
        let form = self.form(ty)?;
        if let Type::Array(element, count) = *self.emitter.types.get(ty) {
            if variant != 0 || values.len() as u64 != count {
                return Err("an array has another number of elements".into());
            }
            for value in &values {
                self.same(value.ty, element)?;
            }
            return self.array(ty, element, values);
        }
        let fields = form
            .fields
            .get(variant)
            .ok_or(format!("{} has no variant {variant}", self.name(ty)))?;
        if fields.len() != values.len() {
            return Err(format!("{} has another number of fields", self.name(ty)));
        }
        let mut result = self.zero(ty)?;
        if form.has_tag {
            result.parts[0] = plant!(variant, "js-enum-tag" => variant ^ 1).to_string();
        }
        for (field, value) in fields.iter().zip(values) {
            self.same(value.ty, field.ty)?;
            for (index, text) in value.parts.into_iter().enumerate() {
                result.parts[field.part + index] = text;
            }
            for (index, var) in value.vars.into_iter().enumerate() {
                result.vars[field.pointer + index] = var;
            }
        }
        Ok(result)
    }

    /// An array of these, whose pointers at one place in each all lead to one type.
    fn array(&mut self, ty: Id, element: Id, values: Vec<Value>) -> Result<Value> {
        let inner = self.form(element)?;
        let vars = self.fresh(inner.pointers);
        for value in &values {
            self.unify(&vars, &value.vars)?;
        }
        if self.form(ty)?.parts.is_empty() {
            return Ok(Value {
                ty,
                parts: Vec::new(),
                vars,
                sum: None,
            });
        }
        let has_arrays = inner.parts.iter().any(|it| matches!(it, Part::Array(..)));
        let text = if !has_arrays {
            let slots: Vec<String> = values.into_iter().flat_map(|it| it.parts).collect();
            format!("[{}]", slots.join(", "))
        } else {
            let name = self.lines.temporary();
            let form = self.form(ty)?;
            self.declare(&name, form.parts[0], &vars)?;
            let zeros = self.emitter.zeros(&form)?;
            self.line(format!("{name} = {zeros};"));
            for (number, value) in values.iter().enumerate() {
                let at = Address {
                    block: name.clone(),
                    kind: self.emitter.array_kind(element)?,
                    index: Index {
                        text: None,
                        more: inner.slots * number as u64,
                    },
                    ty: element,
                    vars: vars.clone(),
                    whole: None,
                    is_bytes: false,
                };
                self.store(&at, value)?;
            }
            name
        };
        Ok(Value {
            ty,
            parts: vec![text],
            vars,
            sum: None,
        })
    }

    fn extract(&mut self, value: &Value, variant: usize, index: usize) -> Result<Value> {
        let missing = || format!("a value has no field {variant}.{index}");
        if let Type::Array(element, count) = *self.emitter.types.get(value.ty) {
            if variant != 0 || index as u64 >= count {
                return Err(missing());
            }
            let slots = self.form(element)?.slots;
            let at = Address {
                block: value.parts.first().cloned().unwrap_or_default(),
                kind: self.emitter.array_kind(element)?,
                index: Index {
                    text: None,
                    more: slots * index as u64,
                },
                ty: element,
                vars: value.vars.clone(),
                whole: None,
                is_bytes: false,
            };
            return self.load(&at);
        }
        let form = self.form(value.ty)?;
        let field = form.fields.get(variant).and_then(|it| it.get(index));
        let field = *field.ok_or_else(missing)?;
        let own = self.form(field.ty)?;
        Ok(Value {
            ty: field.ty,
            parts: value.parts[field.part..field.part + own.parts.len()].to_vec(),
            vars: value.vars[field.pointer..field.pointer + own.pointers].to_vec(),
            sum: None,
        })
    }

    // ---- Intrinsics

    fn intrinsic(
        &mut self,
        intrinsic: &Intrinsic,
        types: &[Ty],
        operands: &[Operand],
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
        let int = |body: &Self, value: &Value| match body.leaf(value.ty)? {
            Leaf::Small(int) | Leaf::Wide(int) => Ok(int),
            _ => Err(wrong()),
        };
        Ok(match (intrinsic, &values[..]) {
            (
                Intrinsic::OverflowingAdd | Intrinsic::OverflowingSub | Intrinsic::OverflowingMul,
                [a, b, carry @ ..],
            ) if carry.len() < 2 && a.ty == b.ty => {
                let sign = match intrinsic {
                    Intrinsic::OverflowingAdd => '+',
                    Intrinsic::OverflowingSub => '-',
                    _ if carry.is_empty() => '*',
                    _ => return Err(wrong()),
                };
                let ty = int(self, a)?;
                let [first, mut over] = ops::overflowing(sign, ty, &a.parts[0], &b.parts[0]);
                let mut result = first;
                if let [carry] = carry {
                    // If both steps overflow then a signed number is back in range. An unsigned one overflows once at most.
                    let form = self.form(a.ty)?;
                    let name = self.lines.temporary();
                    self.declare(&name, form.parts[0], &[])?;
                    self.lines.push(Line::Set(name.clone(), result));
                    let more = format!("Number({})", carry.parts[0]);
                    let [second, again] = ops::overflowing(sign, ty, &name, &more);
                    (result, over) = (
                        plant!(second, "js-carry-in" => name),
                        format!("({over}) !== ({again})"),
                    );
                }
                self.pair(&named, result, over)?
            }
            (Intrinsic::WideningMul, [a, b, more @ ..]) if matches!(more.len(), 0 | 2) => {
                let own = int(self, a)?;
                let double =
                    ops::double(own).ok_or("no translation for `widening_mul` on 128 bits")?;
                let wide = Leaf::of(&Type::Int(double)).ok_or_else(wrong)?;
                let leaf = self.leaf(a.ty)?;
                let cast =
                    |kind, from, to, text: &str| ops::cast(kind, from, to, text, false, false);
                let up = |value: &Value| cast(Cast::Exact, leaf, wide, &value.parts[0]);
                let wrapping = |op, a: &str, b: &str| ops::binary(op, wide, wide, a, b, false);
                let mut text =
                    wrapping(Binary::Mul(Mode::Wrapping), &atom(&up(a)?), &atom(&up(b)?))?;
                for it in more {
                    text = wrapping(Binary::Add(Mode::Wrapping), &atom(&text), &atom(&up(it)?))?;
                }
                let name = self.lines.temporary();
                self.declare(&name, Part::Leaf(wide), &[])?;
                self.lines.push(Line::Set(name.clone(), text));
                let low = Leaf::of(&Type::Int(ops::unsigned(own))).ok_or_else(wrong)?;
                let low = cast(Cast::Truncating, wide, low, &name)?;
                let by = own.bits().to_string();
                let amount = Leaf::Small(Int::U32);
                let shift = Binary::Shr(Mode::Wrapping);
                let high = ops::binary(shift, wide, amount, &name, &by, false)?;
                let high = cast(Cast::Truncating, wide, leaf, &atom(&high))?;
                self.pair(&named, low, high)?
            }
            (Intrinsic::Select, [condition, a, b]) if named.len() == 1 => {
                self.same(a.ty, named[0])?;
                self.same(b.ty, named[0])?;
                self.unify(&a.vars, &b.vars)?;
                let test = &condition.parts[0];
                let parts = a.parts.iter().zip(&b.parts);
                Value {
                    parts: parts.map(|(a, b)| format!("{test} ? {a} : {b}")).collect(),
                    ..a.clone()
                }
            }
            (Intrinsic::Repeat, [value]) => {
                let Some(&ty) = named.first() else {
                    return Err(wrong());
                };
                let Type::Array(element, count) = *self.emitter.types.get(ty) else {
                    return Err(wrong());
                };
                self.same(value.ty, element)?;
                self.repeat(ty, element, count, value)?
            }
            (Intrinsic::BlackBox, [value]) => value.clone(),
            (Intrinsic::Transmute, [value]) if named.len() == 2 => {
                self.same(value.ty, named[0])?;
                self.transmute(value, named[1])?
            }
            // Only hints.
            (Intrinsic::Prefetch, [_]) => self.zero(unit)?,
            (Intrinsic::Offset, [at, bytes]) if self.is_pointer(at.ty) && bytes.ty == isize => {
                let var = at.vars[0];
                let more = self.slots(var, &bytes.parts[0])?;
                Value {
                    ty: pointer,
                    parts: vec![at.parts[0].clone(), format!("{} + {more}", at.parts[1])],
                    vars: vec![var],
                    sum: None,
                }
            }
            (Intrinsic::Distance, [to, from]) if self.is_pointer(to.ty) => {
                self.unify(&to.vars, &from.vars)?;
                let var = to.vars[0];
                self.emitter.vars.count(var);
                let slots = format!("({} - {})", to.parts[1], from.parts[1]);
                let text = match self.emitter.vars.target(var).map(|it| &it.unit) {
                    Some(it) if it.slots != it.bytes => {
                        format!("{slots} / {} * {}", it.slots, it.bytes)
                    }
                    Some(_) => slots,
                    None if self.is_final => {
                        return Err(
                            "no translation for a distance in memory of an unknown type".into()
                        );
                    }
                    None => slots,
                };
                one(isize, text)
            }
            (Intrinsic::Addr, [at]) if self.is_pointer(at.ty) => Value {
                sum: Some(Sum::address(self.facts.same(&at.parts))),
                ..one(self.intern(Type::Usize), ADDRESS.into())
            },
            (Intrinsic::WithAddr, [at, address]) if self.is_pointer(at.ty) => {
                self.with_address(at, address)?
            }
            // One thread runs the module, so nothing gets in between.
            (Intrinsic::AtomicLoad(_), [at]) if self.is_pointer(at.ty) && named.len() == 1 => {
                let at = self.at(at, named[0])?;
                self.load(&at)?
            }
            (Intrinsic::AtomicStore(_), [at, value])
                if self.is_pointer(at.ty) && named.len() == 1 =>
            {
                let at = self.at(at, named[0])?;
                self.store(&at, value)?;
                self.zero(unit)?
            }
            // A lock would need `CompareExchange`, which stays refused with the wait for one.
            (Intrinsic::Fetch(..) | Intrinsic::Swap(_), [at, value])
                if self.is_pointer(at.ty) && named.len() == 1 && value.ty == named[0] =>
            {
                let at = self.at(at, named[0])?;
                let leaf = self.leaf(named[0])?;
                let old = self.lines.temporary();
                self.declare(&old, Part::Leaf(leaf), &[])?;
                let before = self.load(&at)?.parts[0].clone();
                self.lines.push(Line::Set(old.clone(), before));
                let new = match intrinsic {
                    Intrinsic::Fetch(op, _) => {
                        let [a, b] = [&old, &value.parts[0]].map(|it| atom(it));
                        ops::binary(*op, leaf, leaf, &a, &b, self.emitter.is_debug)?
                    }
                    _ => value.parts[0].clone(),
                };
                self.store(&at, &one(named[0], new))?;
                one(named[0], old)
            }
            // The message of a panic.
            (Intrinsic::SystemCall(name), [bytes, size]) if name == "report" => {
                let byte = self.intern(Type::Int(Int::U8));
                self.leads_to(bytes.vars[0], byte, &[])?;
                self.count_by(bytes.vars[0], byte)?;
                let bytes = bytes.parts.join(", ");
                self.line(format!("rs.report({bytes}, {});", size.parts[0]));
                one(isize, "0".into())
            }
            (Intrinsic::SystemCall(name), _) => {
                return Err(format!("no translation for the system call `{name}`"));
            }
            _ => return Err(format!("no translation for the intrinsic `{intrinsic:?}`")),
        })
    }

    /// The pointer into the same memory that has this address.
    fn with_address(&mut self, at: &Value, address: &Value) -> Result<Value> {
        let pointer = self.intern(Type::RawPointer);
        let own = self.facts.same(&at.parts);
        let mut sum = self.facts.sum(&address.parts[0]);
        let base = sum.base.take();
        let parts = if base.as_ref() == Some(&own) {
            // It goes on from its own address.
            let more = self.slots_of(at.vars[0], &sum)?;
            vec![at.parts[0].clone(), format!("{} + {more}", at.parts[1])]
        } else if base.is_none() && own == ["rs.NOWHERE", "0"] {
            // One without memory. Rattle has it wherever a slice or a `Vec` is empty.
            vec!["rs.NOWHERE".into(), crate::emit::index(&address.parts[0])]
        } else {
            return Err("no translation for a pointer with another one's address".into());
        };
        Ok(Value {
            ty: pointer,
            parts,
            vars: at.vars.clone(),
            sum: None,
        })
    }

    /// The place that a pointer leads to.
    fn at(&mut self, pointer: &Value, ty: Id) -> Result<Address> {
        let form = self.form(ty)?;
        let vars = self.fresh(form.pointers);
        self.leads_to(pointer.vars[0], ty, &vars)?;
        Ok(Address {
            block: pointer.parts[0].clone(),
            kind: self.kind(pointer.vars[0]),
            index: Index {
                text: Some(atom(&pointer.parts[1])),
                more: 0,
            },
            ty,
            vars,
            whole: Some(pointer.vars[0]),
            is_bytes: false,
        })
    }

    fn repeat(&mut self, ty: Id, element: Id, count: u64, value: &Value) -> Result<Value> {
        let form = self.form(ty)?;
        let mut result = Value {
            ty,
            parts: Vec::new(),
            vars: value.vars.clone(),
            sum: None,
        };
        if form.parts.is_empty() {
            return Ok(result);
        }
        let inner = self.form(element)?;
        let is_numbers = self.emitter.array_kind(element)? == Kind::Numbers;
        let unit = self.emitter.unit(element)?;
        let array = unit
            .as_ref()
            .and_then(Unit::leaf)
            .and_then(crate::emit::array_type);
        let text = match (&inner.parts[..], array) {
            ([Part::Array(..)], _) => {
                let name = if is_numbers {
                    "repeatNumbers"
                } else {
                    "repeat"
                };
                format!("rs.{name}({count}, {})", value.parts[0])
            }
            (parts, _) if parts.iter().any(|it| matches!(it, Part::Array(..))) => {
                return Err(
                    "no translation for an array of the same value with an array in it".into(),
                );
            }
            (_, _) if form.slots <= crate::emit::LITERAL => {
                let one = value.parts.join(", ");
                format!("[{}]", vec![one; count as usize].join(", "))
            }
            // One of several parts repeats all of them, below.
            ([_], Some(array)) => match value.parts[0].as_str() {
                "0" => format!("new {array}({count})"),
                it => format!("new {array}({count}).fill({it})"),
            },
            _ => {
                let name = if is_numbers {
                    "repeatNumbers"
                } else {
                    "repeat"
                };
                format!("rs.{name}({count}, [{}])", value.parts.join(", "))
            }
        };
        result.parts.push(text);
        Ok(result)
    }

    fn transmute(&mut self, value: &Value, to: Id) -> Result<Value> {
        let (own, form) = (self.form(value.ty)?, self.form(to)?);
        let sizes = [value.ty, to].map(|it| self.emitter.layout(it).map(|it| it.size));
        let [from_size, to_size] = sizes;
        if from_size? != to_size? {
            // Rattle panics too. The library has such code for sizes that a type doesn't have, and never runs it.
            let path = self.path;
            self.line(format!("throw rs.abort({path:?});"));
            return self.zero(to);
        }
        if own.items == form.items && own.parts.len() == form.parts.len() {
            return Ok(Value {
                ty: to,
                ..value.clone()
            });
        }
        let types = (
            self.emitter.types.get(value.ty).clone(),
            self.emitter.types.get(to).clone(),
        );
        let refused = Err(format!(
            "no translation for a `transmute` from {} to {}",
            self.name(value.ty),
            self.name(to)
        ));
        match types {
            (Type::Array(element, _), ty)
                if *self.emitter.types.get(element) == Type::Int(Int::U8) =>
            {
                match Leaf::of(&ty) {
                    Some(Leaf::Small(int) | Leaf::Wide(int)) => {
                        let text = format!("rs.{}At({}, 0)", int.rust(), value.parts[0]);
                        Ok(one(to, text))
                    }
                    _ => refused,
                }
            }
            (ty, Type::Array(element, count))
                if *self.emitter.types.get(element) == Type::Int(Int::U8) =>
            {
                match Leaf::of(&ty) {
                    Some(Leaf::Small(_) | Leaf::Wide(_)) => {
                        let text = format!("rs.bytesOf{count}({})", value.parts[0]);
                        Ok(one(to, text))
                    }
                    _ => refused,
                }
            }
            // An enum without fields is its discriminant.
            (Type::Named(..), Type::Int(int)) if own.has_tag && own.parts.len() == 1 => {
                let layout = self.emitter.layout(value.ty)?;
                let mut numbers = Vec::new();
                for tag in &layout.tags {
                    match tag.map(|it| ops::integer(int, it)).transpose()? {
                        Some(Literal::Number(it)) => numbers.push(it),
                        _ => return refused,
                    }
                }
                let text = format!("rs.pick([{}], {})", numbers.join(", "), value.parts[0]);
                Ok(one(to, text))
            }
            _ => refused,
        }
    }

    /// A struct of these two fields.
    fn pair(&mut self, types: &[Id], first: String, second: String) -> Result<Value> {
        let [ty] = types else {
            return Err("an operator with two results doesn't say their type".into());
        };
        let form = self.form(*ty)?;
        if form.has_tag || form.parts.len() != 2 || form.fields.first().map(Vec::len) != Some(2) {
            return Err("an operator's two results aren't in a struct".into());
        }
        Ok(Value {
            ty: *ty,
            parts: vec![first, second],
            vars: Vec::new(),
            sum: None,
        })
    }
}
