//! Writes a function's body as TypeScript. `logic/semantics/denotation/src` in Rattle says what each statement does.
//!
//! The same walk runs twice. The first time finds what each pointer leads to, and nothing that it writes is kept. The
//! second time knows that from the start, and only its text goes out.

use crate::bounds::Known;
use crate::emit::Emitter;
use crate::facts::{Facts, Sum};
use crate::flow::Flow;
use crate::form::{Form, Leaf, OBJECT, Part, Unit};
use crate::lines::{Line, Lines, atom};
use crate::ops::{self, Literal, Number};
use crate::range::Range;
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
    /// Which parts TypeScript takes for integers that can have limbs. Without a word on one, it can't.
    pub wide: Vec<bool>,
    /// The range of each part, as far as it is known.
    pub ranges: Vec<Range>,
}

impl Value {
    pub fn new(ty: Id, parts: Vec<String>, vars: Vec<Var>) -> Value {
        Value {
            ty,
            parts,
            vars,
            sum: None,
            wide: Vec::new(),
            ranges: Vec::new(),
        }
    }

    /// One of constants, of which only those with limbs have names that start with a K.
    pub fn constant(ty: Id, parts: Vec<String>, vars: Vec<Var>) -> Value {
        let ranges = parts
            .iter()
            .map(|it| match it.trim_matches(['(', ')']).parse() {
                Ok(it) => Range::one(it),
                Err(_) => Range::ANY,
            });
        Value {
            wide: parts.iter().map(|it| it.starts_with('K')).collect(),
            ranges: ranges.collect(),
            ..Value::new(ty, parts, vars)
        }
    }

    fn is_wide(&self, part: usize) -> bool {
        self.wide.get(part) == Some(&true)
    }

    fn range(&self, part: usize) -> Range {
        self.ranges.get(part).copied().unwrap_or(Range::ANY)
    }

    /// Its one part, as an operand.
    fn number(&self) -> Number<'_> {
        Number {
            text: &self.parts[0],
            is_wide: self.is_wide(0),
            range: self.range(0),
        }
    }

    /// A part as a `number`, if that is what has to be there.
    fn fit(&self, part: usize, is_number: bool) -> String {
        ops::plain(&self.parts[part], is_number && self.is_wide(part))
    }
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
    /// Which parts are the length of a block.
    lengths: Vec<bool>,
}

fn one(ty: Id, text: String) -> Value {
    Value::new(ty, vec![text], Vec::new())
}

/// Whether a pointer's address is 0, or isn't.
fn is_null(op: Binary, pointer: &[String]) -> String {
    let not = if op == Binary::Ne { "!" } else { "" };
    format!("{not}rs.isNull({})", pointer.join(", "))
}

/// What the runtime gives for an integer of this type.
fn one_of(ty: Id, leaf: Leaf, text: String) -> Value {
    Value {
        wide: vec![matches!(leaf, Leaf::Wide(_))],
        ..one(ty, text)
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
    /// The ranges of all integers here. The first walk needs none.
    pub known: Option<Rc<Known>>,
    pub scopes: Vec<(bool, usize)>,
    pub labels: usize,
    pub lines: Lines,
    pub facts: Facts,
    /// Within a loop over lanes, how many there are. A vector then stands for its lane `i`.
    pub lanes: Option<u64>,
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

    pub fn kind(&self, var: Var) -> Kind {
        self.emitter.kind(var)
    }

    // ---- Statements

    fn declare(&mut self, name: &str, part: Part, vars: &[Var], is_number: bool) -> Result<()> {
        let (ty, zero) = self.emitter.declared(part, vars, is_number)?;
        self.lines.declare(name, ty, zero);
        Ok(())
    }

    fn is_final(&self) -> bool {
        self.known.is_some()
    }

    /// Whether a part of one of the flow's variables is always a plain number.
    fn is_number(&self, variable: usize, part: usize) -> bool {
        let known = self.known.as_ref();
        known.is_some_and(|it| it.is_number(variable, part))
    }

    /// Declares the variables of a value, and gives their names and whether each is one for any wide integer.
    fn variables(
        &mut self,
        variable: usize,
        form: &Form,
        vars: &[Var],
    ) -> Result<(Vec<String>, Vec<bool>)> {
        let (mut names, mut wide) = (Vec::new(), Vec::new());
        for (number, &part) in form.parts.iter().enumerate() {
            let name = self.variable(variable, number);
            let is_number = self.is_number(variable, number);
            self.declare(&name, part, vars, is_number)?;
            wide.push(matches!(part, Part::Leaf(Leaf::Wide(_))) && !is_number);
            names.push(name);
        }
        Ok((names, wide))
    }

    /// Looks at each number that becomes the length of a block, unless it is known to be one.
    fn check_length(&self, value: &mut Value, part: usize) {
        if value.range(part).is_in(Range::LENGTHS) {
            return;
        }
        value.parts[part] = format!("rs.length({})", value.parts[part]);
        if let Some(it) = value.wide.get_mut(part) {
            *it = false;
        }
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
        let (names, wide) = self.variables(variable, &form, &vars)?;
        if value.parts.len() != names.len() {
            return Err("a value has another number of parts".into());
        }
        // A later part may read what an earlier one would have changed.
        let clashes =
            (1..names.len()).any(|it| crate::lines::mentions(&value.parts[it], &names[..it]));
        self.facts.sets(&names, &value.parts, value.sum.clone());
        if let ([name], [text]) = (&names[..], &value.parts[..])
            && self.flow.is_set_once(variable)
        {
            self.facts.fix(name, value.sum.clone(), text);
        }
        let fitting = wide.iter().enumerate();
        let mut values: Vec<String> = fitting.map(|(at, wide)| value.fit(at, !wide)).collect();
        if clashes {
            for ((value, &part), wide) in values.iter_mut().zip(&form.parts).zip(wide) {
                let name = self.lines.temporary();
                self.declare(&name, part, &vars, !wide)?;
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
                let mut value = self.operand(operand)?;
                self.same(value.ty, own.ty)?;
                self.unify(&own.vars, &value.vars)?;
                // No value reads one of these: the statements that load from them give it to a local.
                self.facts.sets(&own.parts, &value.parts, None);
                let ty = self.resolve(place.ty)?;
                let lengths = self.emitter.lengths(ty, &place.projections)?;
                for (part, _) in lengths.iter().enumerate().filter(|it| *it.1) {
                    self.check_length(&mut value, part);
                }
                for (part, name) in own.parts.iter().enumerate() {
                    let value = value.fit(part, !own.is_wide(part));
                    self.lines.push(Line::Set(name.clone(), value));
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
            Statement::Vector(local, vector) => self.vector(statement, *local, vector)?,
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
                let own = self.emitter.fresh_of(ty)?;
                if self.flow.is_plain(*local, &form) {
                    let (mut names, mut wide) = (Vec::new(), Vec::new());
                    for (number, &part) in form.parts.iter().enumerate() {
                        let name = format!("_{local}$s{number}");
                        let known = self.known.as_ref();
                        let is_number = known.is_some_and(|it| it.is_stored_number(*local, number));
                        self.declare(&name, part, &own, is_number)?;
                        wide.push(matches!(part, Part::Leaf(Leaf::Wide(_))) && !is_number);
                        names.push(name);
                    }
                    let value = Value {
                        wide,
                        ..Value::new(ty, names, own)
                    };
                    self.plain.insert(*local, value);
                    return self.statements(body);
                }
                let var = self.emitter.vars.fresh();
                self.leads_to(var, ty, &own)?;
                let pointer = self.intern(Type::RawPointer);
                let block = match form.slots {
                    0 => "rs.NOTHING".into(),
                    _ => self.emitter.zeros(&form)?,
                };
                let value = Value::new(pointer, vec![block, "0".into()], vec![var]);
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
                let result = self.known.as_ref().map(|it| it.result.clone());
                let parts = (0..value.parts.len()).map(|part| {
                    let range = result.as_ref().and_then(|it| it.get(part));
                    value.fit(part, range.is_some_and(|it| it.is_plain()))
                });
                self.line(match &parts.collect::<Vec<String>>()[..] {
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
        let (path, arguments) = self.emitter.callee(callee, &self.environment)?;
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
        let (mut names, wide) = self.variables(variable, &form, &own)?;
        self.facts.sets(&names, &[], None);
        let Some(known) = self.known.clone() else {
            return Ok(());
        };
        let instance = (path, arguments);
        if self.emitter.known(&instance).is_err() {
            // Nothing gets here, so nothing is known of what this would call.
            self.unreachable();
            return Ok(());
        }
        let (name, callee) = self.emitter.function(&instance, &vars)?;
        let mut texts = Vec::new();
        for value in &values {
            for part in 0..value.parts.len() {
                let is_number = callee.parameters[texts.len()].is_plain();
                texts.push(value.fit(part, is_number));
            }
        }
        let text = format!("{name}({})", texts.join(", "));
        // What this call gives can be known to be plain where what others give isn't.
        let mut after = Vec::new();
        for (number, &part) in form.parts.iter().enumerate() {
            if !matches!(part, Part::Leaf(Leaf::Wide(_))) {
                continue;
            }
            let own = names[number].clone();
            if !wide[number] && !callee.result[number].is_plain() {
                let name = self.lines.temporary();
                self.declare(&name, part, &[], false)?;
                after.push(Line::Set(own.clone(), ops::plain(&name, true)));
                names[number] = name;
            }
            let range = known.write(statement, number);
            if self.emitter.is_debug && range.is_plain() && !range.is_none() {
                let Range { least, greatest } = range;
                let own = ops::plain(&own, wide[number]);
                after.push(Line::Text(format!(
                    "rs.strict({own}, {least}, {greatest});"
                )));
            }
        }
        self.lines.push(Line::Call(names, text));
        after.into_iter().for_each(|it| self.lines.push(it));
        Ok(())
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
                lengths: Vec::new(),
            });
        }
        let vars = self.emitter.fresh_of(ty)?;
        self.leads_to(var, ty, &vars)?;
        let mut at = Address {
            block: block.clone(),
            kind: self.kind(var),
            index,
            ty,
            vars,
            whole: Some(var),
            is_bytes: false,
            lengths: self.emitter.lengths(ty, &place.projections)?,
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
                    self.opaque(at.ty)?;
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
        let text = &count.parts[0];
        // No block has so many slots that an index isn't plain, but the output looks at one that isn't known to be.
        let index = match count.range(0).is_plain() {
            true => count.fit(0, true),
            false => format!("rs.index({text})"),
        };
        match (text.parse::<u64>(), slots) {
            (Ok(it), _) => at.index.more += it * slots,
            (_, 1) => at.index.plus(index),
            _ => at.index.plus(format!("{index} * {slots}")),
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
        Ok(Value::new(pointer, vec![block, index], vec![var]))
    }

    fn load(&mut self, at: &Address) -> Result<Value> {
        if at.is_bytes {
            let own = self.emitter.types.get(at.ty).clone();
            let Some(Leaf::Small(int) | Leaf::Wide(int)) = Leaf::of(&own) else {
                return Err("an unaligned place isn't of an integer".into());
            };
            let text = format!("rs.{}At({}, {})", int.rust(), at.block, at.index.at(0));
            return Ok(one_of(at.ty, self.leaf(at.ty)?, text));
        }
        let form = self.form(at.ty)?;
        let (mut parts, mut wide) = (Vec::new(), Vec::new());
        for ((&part, &start), &is_length) in form.parts.iter().zip(&form.starts).zip(&at.lengths) {
            wide.push(matches!(part, Part::Leaf(Leaf::Wide(_))) && !is_length);
            let (block, index) = (&at.block, at.index.at(start));
            let read = |name: &str| format!("rs.{name}({block}, {index})");
            parts.push(match part {
                Part::Leaf(leaf) if leaf.is_number() => match at.kind {
                    // A debug build looks whether the block has the slot.
                    Kind::Numbers if !self.emitter.is_debug => format!("{}[{index}]", atom(block)),
                    _ => read("num"),
                },
                Part::Leaf(Leaf::Bool) => read("boolean"),
                Part::Leaf(Leaf::Object) => read("slot"),
                Part::Leaf(_) if is_length => read("lengthAt"),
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
            wide,
            ..Value::new(at.ty, parts, at.vars.clone())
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
            let vars = self.emitter.fresh_of(ty)?;
            self.leads_to(var, ty, &vars)?;
        }
        self.emitter.vars.count(var);
        self.emitter
            .slots(var, sum, &self.lines, self.known.is_some())
    }

    fn bulk(&mut self, bulk: Bulk, operands: &[Operand]) -> Result<Value> {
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
            Bulk::Compare => {
                let byte = self.intern(Type::Int(Int::U8));
                for it in [&to, &second] {
                    self.leads_to(it.vars[0], byte, &[])
                        .and_then(|()| self.count_by(it.vars[0], byte))
                        .map_err(|it| {
                            format!("no translation for a comparison but of bytes: {it}")
                        })?;
                }
                let count = self.slots(to.vars[0], &size.parts[0])?;
                let [a, b] = [to, second].map(|it| it.parts.join(", "));
                let order = self.intern(Type::Int(Int::I8));
                return Ok(one(order, format!("rs.compareBytes({a}, {b}, {count})")));
            }
        }
        let unit = self.intern(Type::Unit);
        self.zero(unit)
    }

    // ---- Vectors

    /// A vector is an array of its lanes, which nothing changes.
    fn vector(&mut self, statement: &Statement, local: usize, vector: &Vector) -> Result<()> {
        let own = self.local(local)?;
        let own_type = self.emitter.types.get(own).clone();
        let (count, each) = match (vector, own_type) {
            (Vector::FromArray(operand), Type::Simd(lane, count)) => {
                let array = self.intern(Type::Array(lane, count));
                return self.retyped(statement, local, operand, array);
            }
            (Vector::ToArray(operand), Type::Array(lane, count)) => {
                let simd = self.intern(Type::Simd(lane, count));
                return self.retyped(statement, local, operand, simd);
            }
            (Vector::ToBitmask(operand), Type::Int(Int::U64)) => {
                let mask = self.operand(operand)?;
                let bits = match *self.emitter.types.get(mask.ty) {
                    Type::Simd(lane, ..=32) => match self.leaf(lane)? {
                        Leaf::Small(int) => int.bits(),
                        _ => return Err("no translation for a mask of such lanes".into()),
                    },
                    _ => return Err("no translation for a mask of more than 32 lanes".into()),
                };
                let value = one(own, format!("rs.topBits({}, {bits})", mask.parts[0]));
                return self.set(statement, local, value);
            }
            (Vector::EachLane(rvalue), Type::Simd(lane, count)) => {
                let value = self.lane(rvalue, lane, count)?;
                self.same(value.ty, lane)?;
                (count, value.parts[0].clone())
            }
            (Vector::AllOnesIf(rvalue), Type::Simd(lane, count)) => {
                let bool = self.intern(Type::Bool);
                let test = self.lane(rvalue, bool, count)?;
                self.same(test.ty, bool)?;
                let bits = match self.leaf(lane)? {
                    Leaf::Small(int) | Leaf::Wide(int) => u128::MAX >> (128 - int.bits()),
                    _ => return Err("a mask's lanes aren't integers".into()),
                };
                let ones = self.emitter.scalar(bits, lane)?;
                let test = atom(&test.parts[0]);
                (count, format!("{test} ? {} : 0", ones.parts[0]))
            }
            (it, _) => {
                let name = format!("{it:?}");
                let name = name.split('(').next().unwrap_or_default();
                return Err(format!("no translation for a vector's `{name}`"));
            }
        };
        let form = self.form(own)?;
        let new = self.emitter.zeros(&form)?;
        let variable = self.flow.write(statement)?;
        let (names, _) = self.variables(variable, &form, &[])?;
        let [name] = &names[..] else {
            return Err("a vector has no lanes".into());
        };
        self.facts.sets(&names, &[], None);
        let lanes = plant!(count, "js-lane" => count - 1);
        // What it had before may be an operand.
        if crate::lines::mentions(&each, &names) {
            let next = self.lines.temporary();
            self.declare(&next, form.parts[0], &[], false)?;
            self.lines.push(Line::Lanes(next.clone(), new, lanes, each));
            self.lines.push(Line::Set(name.clone(), next));
        } else {
            self.lines.push(Line::Lanes(name.clone(), new, lanes, each));
        }
        Ok(())
    }

    /// The same lanes as another type. Neither changes, so both can be one array.
    fn retyped(
        &mut self,
        statement: &Statement,
        local: usize,
        operand: &Operand,
        from: Id,
    ) -> Result<()> {
        let value = self.operand(operand)?;
        self.same(value.ty, from)?;
        let ty = self.local(local)?;
        self.set(statement, local, Value { ty, ..value })
    }

    /// An operator on the lanes `i` of its operands.
    fn lane(&mut self, rvalue: &Rvalue, hint: Id, count: u64) -> Result<Value> {
        self.lanes = Some(count);
        let value = self.rvalue(rvalue, hint);
        self.lanes = None;
        value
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
                let (parts, wide) = self.variables(variable, &form, &vars)?;
                let ranges = match &self.known {
                    Some(it) => (0..parts.len()).map(|at| it.read(operand, at)).collect(),
                    None => Vec::new(),
                };
                if let (Some(count), &Type::Simd(lane, own)) =
                    (self.lanes, self.emitter.types.get(ty))
                {
                    if own != count {
                        return Err("two vectors have other numbers of lanes".into());
                    }
                    let kind = self.emitter.array_kind(lane)?;
                    return self.load(&Address {
                        block: parts.concat(),
                        kind,
                        index: Index {
                            text: Some("i".into()),
                            more: 0,
                        },
                        ty: lane,
                        vars,
                        whole: None,
                        is_bytes: false,
                        lengths: vec![false],
                    });
                }
                Ok(Value {
                    wide,
                    ranges,
                    ..Value::new(ty, parts, vars)
                })
            }
            Operand::Constant(bits, ty) => {
                let ty = self.resolve(ty)?;
                self.emitter.scalar(bits, ty)
            }
        }
    }

    /// Refuses to make or to look into a value of JavaScript's own.
    fn opaque(&self, ty: Id) -> Result<()> {
        match Leaf::of(self.emitter.types.get(ty)) {
            Some(Leaf::Object) => Err(format!("no translation for what is in a {OBJECT}")),
            _ => Ok(()),
        }
    }

    fn leaf(&self, ty: Id) -> Result<Leaf> {
        self.opaque(ty)?;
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
                let plain = match leaf {
                    Leaf::Wide(int) => ops::plain_unary(*op, int, value.number(), is_debug),
                    _ => None,
                };
                match plain {
                    Some(it) => one(result, it),
                    None => {
                        let text = ops::unary(*op, leaf, &value.parts[0], is_debug)?;
                        one_of(result, leaf, text)
                    }
                }
            }
            Rvalue::Binary(op, ty, left, right) => {
                let a = self.operand_as(*ty, left)?;
                let b = self.operand(right)?;
                if self.is_pointer(a.ty) && self.is_pointer(b.ty) {
                    return self.compare(*op, &a, &b);
                }
                if let Some(it) = self.address_test(*op, &a, &b)? {
                    return Ok(one(bool, it));
                }
                let (left, right) = (self.leaf(a.ty)?, self.leaf(b.ty)?);
                let plain = match left {
                    Leaf::Wide(int) => {
                        ops::plain_binary(*op, int, a.number(), b.number(), right, is_debug)
                    }
                    _ => None,
                };
                let is_plain = plain.is_some();
                let text = match plain {
                    Some(it) => it,
                    None => ops::binary(*op, left, right, &a.parts[0], &b.parts[0], is_debug)?,
                };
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
                    wide: vec![!is_plain && matches!(self.leaf(result)?, Leaf::Wide(_))],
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
                match ops::plain_cast(*kind, own, leaf, value.number(), is_debug) {
                    Some(it) if !has_bits => one(to, it),
                    _ => {
                        let text = &value.parts[0];
                        let text = ops::cast(*kind, own, leaf, text, has_bits, is_debug)?;
                        one_of(to, leaf, text)
                    }
                }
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
                let pointer = self.intern(Type::RawPointer);
                Value::new(pointer, vec![name, "0".into()], vec![var])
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
        self.same_memory(a.vars[0], b.vars[0])?;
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

    /// Whether an address is 0, or that of another pointer. No other address is a number here.
    fn address_test(&mut self, op: Binary, a: &Value, b: &Value) -> Result<Option<String>> {
        if !matches!(op, Binary::Eq | Binary::Ne) {
            return Ok(None);
        }
        let [a, b] = [a, b].map(|it| self.facts.sum(&it.parts[0]));
        let zero = Sum::default();
        Ok(match (a.pointer(), b.pointer()) {
            (Some((a, x)), Some((b, y))) => {
                let pointer = self.intern(Type::RawPointer);
                let [a, b] = [(a, x), (b, y)]
                    .map(|(parts, var)| Value::new(pointer, parts.to_vec(), vec![var]));
                Some(self.compare(op, &a, &b)?.parts.concat())
            }
            (Some((it, _)), None) if b == zero => Some(is_null(op, it)),
            (None, Some((it, _))) if a == zero => Some(is_null(op, it)),
            _ => None,
        })
    }

    /// Refuses two pointers that don't lead to one type. The first field here needn't be where Rattle has a struct's start, so
    /// whether those two are at one address isn't known.
    fn same_memory(&self, a: Var, b: Var) -> Result<()> {
        let [a, b] = [a, b].map(|it| self.emitter.vars.target(it).map(|it| &it.unit));
        let is_one = plant!(a.is_some() && a == b, "js-any-address" => true);
        match !self.is_final() || is_one {
            true => Ok(()),
            false => Err("no translation for a comparison of pointers to two types".into()),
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
            Type::Named(..) => Ok(self.form(ty)?.has_tag),
            Type::Array(..) => Ok(false),
            _ => Err(format!("{} has no variants", self.name(ty))),
        }
    }

    fn construct(&mut self, ty: Id, variant: usize, values: Vec<Value>) -> Result<Value> {
        let form = self.form(ty)?;
        self.opaque(ty)?;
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
        result.wide = vec![false; form.parts.len()];
        if form.has_tag {
            result.parts[0] = plant!(variant, "js-enum-tag" => variant ^ 1).to_string();
        }
        for (field, mut value) in fields.iter().zip(values) {
            self.same(value.ty, field.ty)?;
            for index in 0..value.parts.len() {
                if form.lengths[field.part + index] {
                    self.check_length(&mut value, index);
                }
                result.wide[field.part + index] = value.is_wide(index);
            }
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
        let vars = self.emitter.fresh_of(element)?;
        for value in &values {
            self.unify(&vars, &value.vars)?;
        }
        if self.form(ty)?.parts.is_empty() {
            return Ok(Value::new(ty, Vec::new(), vars));
        }
        let has_arrays = inner.parts.iter().any(|it| matches!(it, Part::Array(..)));
        let text = if !has_arrays {
            let slots: Vec<String> = values.into_iter().flat_map(|it| it.parts).collect();
            format!("[{}]", slots.join(", "))
        } else {
            let name = self.lines.temporary();
            let form = self.form(ty)?;
            self.declare(&name, form.parts[0], &vars, false)?;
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
                    lengths: inner.lengths.clone(),
                };
                self.store(&at, value)?;
            }
            name
        };
        Ok(Value::new(ty, vec![text], vars))
    }

    fn extract(&mut self, value: &Value, variant: usize, index: usize) -> Result<Value> {
        let missing = || format!("a value has no field {variant}.{index}");
        if let Type::Array(element, count) = *self.emitter.types.get(value.ty) {
            if variant != 0 || index as u64 >= count {
                return Err(missing());
            }
            let inner = self.form(element)?;
            let slots = inner.slots;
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
                lengths: inner.lengths.clone(),
            };
            return self.load(&at);
        }
        self.opaque(value.ty)?;
        let form = self.form(value.ty)?;
        let field = form.fields.get(variant).and_then(|it| it.get(index));
        let field = *field.ok_or_else(missing)?;
        let own = self.form(field.ty)?;
        let parts = field.part..field.part + own.parts.len();
        Ok(Value {
            wide: parts.clone().map(|it| value.is_wide(it)).collect(),
            ranges: parts.clone().map(|it| value.range(it)).collect(),
            ..Value::new(
                field.ty,
                value.parts[parts].to_vec(),
                value.vars[field.pointer..field.pointer + own.pointers].to_vec(),
            )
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
                if carry.is_empty()
                    && let Leaf::Wide(int) = self.leaf(a.ty)?
                    && let Some([sum, over]) =
                        ops::plain_overflowing(sign, int, a.number(), b.number())
                {
                    let mut value = self.pair(&named, sum, over)?;
                    value.wide.clear();
                    return Ok(value);
                }
                let [first, mut over] = ops::overflowing(sign, ty, &a.parts[0], &b.parts[0]);
                let mut result = first;
                if let [carry] = carry {
                    // If both steps overflow then a signed number is back in range. An unsigned one overflows once at most.
                    let form = self.form(a.ty)?;
                    let name = self.lines.temporary();
                    self.declare(&name, form.parts[0], &[], false)?;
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
                self.declare(&name, Part::Leaf(wide), &[], false)?;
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
                let either = (0..a.parts.len()).map(|it| a.is_wide(it) || b.is_wide(it));
                Value {
                    parts: parts.map(|(a, b)| format!("{test} ? {a} : {b}")).collect(),
                    wide: either.collect(),
                    ranges: Vec::new(),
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
                let index = format!("{} + {more}", at.parts[1]);
                Value::new(pointer, vec![at.parts[0].clone(), index], vec![var])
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
                    None if self.is_final() => {
                        return Err(
                            "no translation for a distance in memory of an unknown type".into()
                        );
                    }
                    None => slots,
                };
                one(isize, text)
            }
            (Intrinsic::Addr, [at]) if self.is_pointer(at.ty) => Value {
                sum: Some(Sum::address(self.facts.same(&at.parts), at.vars[0])),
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
            // A module has one thread, so nothing comes between what these read and what they write. A wait for another
            // thread stays refused, as nothing could end it.
            (Intrinsic::Fetch(..) | Intrinsic::Swap(_), [at, value])
            | (Intrinsic::CompareExchange(_), [at, _, value])
                if self.is_pointer(at.ty)
                    && named.len() == 1
                    && values[1..].iter().all(|it| it.ty == named[0]) =>
            {
                let at = self.at(at, named[0])?;
                let leaf = self.leaf(named[0])?;
                let old = self.lines.temporary();
                self.declare(&old, Part::Leaf(leaf), &[], false)?;
                let before = self.load(&at)?.parts[0].clone();
                self.lines.push(Line::Set(old.clone(), before));
                let new = match intrinsic {
                    Intrinsic::Fetch(op, _) => {
                        let [a, b] = [&old, &value.parts[0]].map(|it| atom(it));
                        let more = plant!(b, "js-count" => "0".into());
                        ops::binary(*op, leaf, leaf, &a, &more, self.emitter.is_debug)?
                    }
                    Intrinsic::CompareExchange(_) => {
                        let [a, b] = [&old, &values[1].parts[0]].map(|it| atom(it));
                        let is_debug = self.emitter.is_debug;
                        let test = ops::binary(Binary::Eq, leaf, leaf, &a, &b, is_debug)?;
                        let is_same = plant!(test, "js-exchange" => "true".into());
                        format!("{} ? {} : {old}", atom(&is_same), atom(&value.parts[0]))
                    }
                    _ => value.parts[0].clone(),
                };
                self.store(&at, &one(named[0], new))?;
                one_of(named[0], leaf, old)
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
            let index = crate::emit::index(&address.parts[0], &self.lines);
            vec!["rs.NOWHERE".into(), index]
        } else {
            return Err("no translation for a pointer with another one's address".into());
        };
        Ok(Value::new(pointer, parts, at.vars.clone()))
    }

    /// The place that a pointer leads to.
    fn at(&mut self, pointer: &Value, ty: Id) -> Result<Address> {
        let form = self.form(ty)?;
        let vars = self.emitter.fresh_of(ty)?;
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
            lengths: form.lengths.clone(),
        })
    }

    fn repeat(&mut self, ty: Id, element: Id, count: u64, value: &Value) -> Result<Value> {
        let form = self.form(ty)?;
        let mut result = Value::new(ty, Vec::new(), value.vars.clone());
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
            // An array of one has the slots of those in it, too.
            (parts, _) if parts.iter().any(|it| matches!(it, Part::Array(..))) => {
                let one = self.intern(Type::Array(element, 1));
                let slots = self.array(one, element, vec![value.clone()])?;
                let name = match is_numbers {
                    true => "repeatNumbers",
                    false => "repeat",
                };
                format!("rs.{name}({count}, {})", slots.parts[0])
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
            let mut value = value.clone();
            value.ty = to;
            for (part, _) in form.lengths.iter().enumerate().filter(|it| *it.1) {
                self.check_length(&mut value, part);
            }
            return Ok(value);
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
                        Ok(one_of(to, self.leaf(to)?, text))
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
        let wide = form.parts.iter();
        let wide = wide.map(|it| matches!(it, Part::Leaf(Leaf::Wide(_))));
        Ok(Value {
            wide: wide.collect(),
            ..Value::new(*ty, vec![first, second], Vec::new())
        })
    }
}
