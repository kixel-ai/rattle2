//! Which wide integers are always plain numbers, so that JavaScript's own operators do for them.
//!
//! A wide integer is a number up to 2^53 - 1 and an object past that, so an operator on two of any kind has to look at both.
//! This follows the range of each integer through the whole program, and only one whose range ends by then is taken for a
//! number. The MIR says where a range comes from, and nothing here is a guess:
//!
//! - **A constant, or an integer of up to 32 bits.** It is its own range, whatever it is cast to.
//! - **The length of a slice or a `Vec`** whose elements take room. The output's blocks are JavaScript's arrays, so there are no
//!   more elements than one can have slots, for which [`LENGTH`](crate::range::LENGTH) leaves far more room than any engine. The
//!   output looks at each length that comes from memory, or from any other number, and stops at one past that. An element
//!   without room has no such end, so the length of a `[()]` is as wide as any `usize`.
//! - **An index,** once the program has read or written a value there, which Rattle proved to be in the block.
//! - **A difference** that Rattle proved not to wrap. What is taken off is no more than what it is taken off from.
//! - **What a test leaves:** where `i < n` holds, `i` ends before `n` does.
//! - **The result of an operator** whose operands' ranges leave it no room for more, such as a sum of two lengths.
//! - **What a function takes and gives,** which is all that its callers give it, and all that it then returns.
//!
//! Anything else keeps the type's whole range, and then the runtime's operators take it, as they take any integer. A debug
//! build looks at each range that the output relies on.

use crate::emit::Emitter;
use crate::form::{Form, Leaf, Part};
use crate::range::{self, Range, SAFE};
use rattle_ir::plant;
use rattle_ir::syntax::*;
use rattle_ir::typed::flow::{Flow, in_vector};
use rattle_ir::types::{Environment, Held, Id, Result, Type, lookup};
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::rc::Rc;

/// A function with its generic arguments.
pub type Instance = (String, Vec<Id>);

/// How many calls of one function each have ranges of their own. All others are any call.
const MOST_CALLS: usize = 8;
/// After this many rounds a loop, or a function that others keep giving more to, gets to where ranges stop sooner.
const PATIENCE: usize = 3;

/// The ranges in one function, whoever calls it.
#[derive(Default)]
pub struct Known {
    /// Of each part of all parameters.
    pub parameters: Vec<Range>,
    pub result: Vec<Range>,
    /// Of each part of a value that is read, where that is.
    reads: HashMap<*const Operand, Vec<Range>>,
    /// Of each part of what a statement gives a local, or a storage that is variables.
    writes: HashMap<*const Statement, Vec<Range>>,
    /// The first variable of a storage that a statement stores to, by the storage's local.
    stores: HashMap<*const Statement, (usize, usize)>,
    /// The parts of the flow's variables, and those of storages, that are always plain.
    variables: HashMap<(usize, usize), bool>,
    storages: HashMap<(usize, usize), bool>,
    calls: Vec<(Instance, Vec<Range>)>,
}

impl Known {
    /// The range of a part of what an operand reads. Without one, no call gets there.
    pub fn read(&self, operand: &Operand, part: usize) -> Range {
        let it = self.reads.get(&(operand as *const Operand));
        it.and_then(|it| it.get(part))
            .copied()
            .unwrap_or(Range::ANY)
    }

    /// The range of a part of what a statement gives.
    pub fn write(&self, statement: &Statement, part: usize) -> Range {
        let it = self.writes.get(&(statement as *const Statement));
        it.and_then(|it| it.get(part))
            .copied()
            .unwrap_or(Range::ANY)
    }

    /// Whether everything that sets this part of a variable gives it a plain number.
    pub fn is_number(&self, variable: usize, part: usize) -> bool {
        self.variables.get(&(variable, part)) == Some(&true)
    }

    pub fn is_stored_number(&self, local: usize, part: usize) -> bool {
        self.storages.get(&(local, part)) == Some(&true)
    }
}

fn join_all(all: &mut Vec<Range>, more: &[Range]) {
    match all.is_empty() {
        true => *all = more.to_vec(),
        false => {
            for (own, it) in all.iter_mut().zip(more) {
                *own = own.join(*it);
            }
        }
    }
}

/// What each function of a program knows, if only others that it has call them, but for these and those at any path that
/// `is_any` says.
pub fn find(
    emitter: &mut Emitter,
    exports: &[Instance],
    is_any: impl Fn(&str) -> bool,
) -> Result<HashMap<Instance, Rc<Known>>> {
    let mut bounds = Bounds {
        emitter,
        found: HashMap::new(),
        calls: HashMap::new(),
    };
    let mut given: HashMap<Instance, (Vec<Range>, usize)> = HashMap::new();
    let mut queue = VecDeque::new();
    for it in exports {
        given.insert(it.clone(), (bounds.any_call(it)?, 0));
        queue.push_back(it.clone());
    }
    let mut known = HashMap::new();
    while let Some(instance) = queue.pop_front() {
        let own = given[&instance].0.clone();
        let mut found = bounds.walk(&instance, &own, true)?;
        for (callee, ranges) in std::mem::take(&mut found.calls) {
            let is_new = !given.contains_key(&callee);
            if is_any(&callee.0) {
                if is_new {
                    given.insert(callee.clone(), (bounds.any_call(&callee)?, 0));
                    queue.push_back(callee);
                }
                continue;
            }
            let (all, times) = given.entry(callee.clone()).or_default();
            let mut next = all.clone();
            join_all(
                &mut next,
                plant!(&ranges, "js-first-caller" => if is_new { &ranges } else { all }),
            );
            if *times > PATIENCE {
                for (own, next) in all.iter().zip(&mut next) {
                    *next = own.widen(*next);
                }
            }
            if is_new || next != *all {
                *all = next;
                *times += 1;
                if !queue.contains(&callee) {
                    queue.push_back(callee);
                }
            }
        }
        known.insert(instance, Rc::new(found));
    }
    Ok(known)
}

struct Bounds<'e, 't, 'p> {
    emitter: &'e mut Emitter<'t, 'p>,
    /// What a function gives for parameters of these ranges, or nothing while it is being found.
    found: HashMap<(Instance, Vec<Range>), Option<Vec<Range>>>,
    calls: HashMap<Instance, usize>,
}

impl Bounds<'_, '_, '_> {
    /// The range of each part of any value of a type.
    fn any(&mut self, ty: Id) -> Result<Vec<Range>> {
        let form = self.emitter.form(ty)?;
        let parts = form.parts.iter().zip(&form.lengths);
        Ok(parts
            .map(|(part, is_length)| any(*part, *is_length))
            .collect())
    }

    fn any_call(&mut self, (path, arguments): &Instance) -> Result<Vec<Range>> {
        let (parameters, _) = self.emitter.signature(path, arguments)?;
        let mut all = Vec::new();
        for ty in parameters {
            all.extend(self.any(ty)?);
        }
        Ok(all)
    }

    /// What a call with these ranges gives.
    fn call(&mut self, instance: &Instance, given: Vec<Range>) -> Result<Vec<Range>> {
        let key = (instance.clone(), given);
        match self.found.get(&key) {
            Some(Some(it)) => return Ok(it.clone()),
            Some(None) => return self.any_result(instance),
            None => {}
        }
        let any = self.any_call(instance)?;
        let calls = self.calls.entry(instance.clone()).or_default();
        *calls += 1;
        if *calls > MOST_CALLS && key.1 != any {
            return self.call(instance, any);
        }
        self.found.insert(key.clone(), None);
        let result = self.walk(instance, &key.1, false)?.result;
        self.found.insert(key, Some(result.clone()));
        Ok(result)
    }

    fn any_result(&mut self, (path, arguments): &Instance) -> Result<Vec<Range>> {
        let (_, result) = self.emitter.signature(path, arguments)?;
        self.any(result)
    }

    fn walk(&mut self, instance: &Instance, given: &[Range], is_kept: bool) -> Result<Known> {
        let (path, arguments) = instance;
        let mut known = Known {
            parameters: given.to_vec(),
            ..Known::default()
        };
        if crate::emit::is_special(path) {
            known.result = self.any_result(instance)?;
            let flow = self.emitter.flow(path)?;
            let forms = self.forms(instance)?;
            known.note_parameters(&flow, &forms, given);
            return Ok(known);
        }
        let function = self.emitter.function_of(path)?;
        let environment = self
            .emitter
            .types
            .instantiate(&function.generics, arguments, 0)?;
        let flow = self.emitter.flow(path)?;
        let forms = self.forms(instance)?;
        let statements = function.body.as_ref().map_err(Clone::clone)?;
        let mut walk = Walk {
            bounds: self,
            environment,
            forms: forms.clone(),
            flow: flow.clone(),
            values: HashMap::new(),
            ranges: Vec::new(),
            tests: HashMap::new(),
            sums: HashMap::new(),
            scopes: Vec::new(),
            is_kept,
            known,
        };
        let mut slots = Vec::new();
        let mut given_to = given.iter();
        for (local, form) in forms.iter().enumerate() {
            let is_parameter = local < function.parameters;
            let own = (0..form.parts.len()).map(|part| {
                let range = match is_parameter {
                    true => given_to.next().copied().unwrap_or(Range::ANY),
                    false => Range::NONE,
                };
                walk.define(Key::Start(local, part), range)
            });
            slots.push(own.collect());
        }
        slots.resize(2 * forms.len(), Rc::from([]));
        let start = State {
            slots,
            tighter: BTreeMap::new(),
        };
        walk.statements(statements, Some(start))?;
        let mut known = walk.known;
        if known.result.is_empty() {
            // It never returns, or gives nothing.
            known.result = self.any_result(instance)?;
        }
        if is_kept {
            known.note_parameters(&flow, &forms, given);
            known.note_writes(&flow);
        }
        Ok(known)
    }

    /// The form of each local.
    fn forms(&mut self, (path, arguments): &Instance) -> Result<Vec<Rc<Form>>> {
        let function = self.emitter.function_of(path)?;
        let environment = self
            .emitter
            .types
            .instantiate(&function.generics, arguments, 0)?;
        let mut forms = Vec::new();
        for &ty in &function.locals {
            let ty = self.emitter.types.resolve(ty, &environment)?;
            forms.push(self.emitter.form(ty)?);
        }
        Ok(forms)
    }
}

impl Known {
    fn note(&mut self, variable: usize, part: usize, range: Range) {
        let is_number = self.variables.entry((variable, part)).or_insert(true);
        *is_number &= range.is_plain();
    }

    fn note_parameters(&mut self, flow: &Flow, forms: &[Rc<Form>], given: &[Range]) {
        let mut given = given.iter();
        for (local, &variable) in flow.parameters.iter().enumerate() {
            for part in 0..forms[local].parts.len() {
                let range = given.next().copied().unwrap_or(Range::ANY);
                self.note(variable, part, range);
            }
        }
    }

    fn note_writes(&mut self, flow: &Flow) {
        for (statement, ranges) in std::mem::take(&mut self.writes) {
            for (part, range) in ranges.iter().enumerate() {
                if let Some((local, first)) = self.stores.get(&statement) {
                    let is_number = self.storages.entry((*local, first + part)).or_insert(true);
                    *is_number &= range.is_plain();
                } else if let Some(variable) = flow.written(statement) {
                    self.note(variable, part, *range);
                }
            }
            self.writes.insert(statement, ranges);
        }
    }
}

fn any(part: Part, is_length: bool) -> Range {
    match part {
        Part::Leaf(_) if is_length => Range::LENGTHS,
        Part::Leaf(Leaf::Bool) => Range::BOOL,
        Part::Leaf(Leaf::Small(int) | Leaf::Wide(int)) => Range::of(int),
        Part::Leaf(Leaf::Tag(_)) => Range::of(Int::U32),
        _ => Range::ANY,
    }
}

/// A value, which never changes. Two places with the same one have the same number, so what a test says of one is true of
/// both. A loop starts with new ones for all that a round of it changes, or that would not hold for a value of the last round.
type Value = usize;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Key {
    /// What a part of a local has before the function starts.
    Start(usize, usize),
    /// A part of what a statement gives.
    Of(*const Statement, usize),
    /// One of several values, where ways through a statement meet, or where a loop starts.
    Either(*const Statement, bool, usize, usize),
    Constant(i128),
    /// Anything that has no range, such as a pointer.
    Other,
}

/// What a `bool` says.
#[derive(Clone, Copy)]
enum Test {
    Not(Value),
    Both(Value, Value),
    Either(Value, Value),
    Less(Value, Value),
    AtMost(Value, Value),
    Equal(Value, Value),
    /// That a sum, a difference or a product isn't this value, for which it would have to be in the range.
    Wraps(Sum, Value, Range),
}

#[derive(Clone, Copy, PartialEq)]
enum Sign {
    Plus,
    Minus,
    Other,
}

/// Two values of which another one is the exact sum or difference.
#[derive(Clone, Copy)]
struct Sum(Sign, Value, Value);

#[derive(Clone)]
struct State {
    /// The value of each part of each local, and then of each storage that is variables, by the local with its address.
    slots: Vec<Rc<[Value]>>,
    /// The values of which the way here says more than where they come from.
    tighter: BTreeMap<Value, Range>,
}

struct Walk<'a, 'e, 't, 'p> {
    bounds: &'a mut Bounds<'e, 't, 'p>,
    environment: Environment,
    forms: Vec<Rc<Form>>,
    flow: Rc<Flow>,
    values: HashMap<Key, Value>,
    /// What each value is, whichever way the program gets to it. These only grow.
    ranges: Vec<Range>,
    tests: HashMap<Value, Test>,
    sums: HashMap<Value, Sum>,
    /// Each block or loop around here, and what every `exit` to it has.
    scopes: Vec<(*const Statement, Option<State>)>,
    /// Whether to keep the ranges of what is read and written.
    is_kept: bool,
    known: Known,
}

/// The end of a range moved by this, if it is one.
fn next_to(end: i128, by: i128) -> i128 {
    match end == Range::ANY.least || end == Range::ANY.greatest {
        true => end,
        false => end + by,
    }
}

impl Walk<'_, '_, '_, '_> {
    // ---- Values

    fn define(&mut self, key: Key, range: Range) -> Value {
        let next = self.ranges.len();
        let value = *self.values.entry(key).or_insert(next);
        if value == next {
            self.ranges.push(range);
        } else {
            self.ranges[value] = self.ranges[value].join(range);
            self.tests.remove(&value);
            self.sums.remove(&value);
        }
        value
    }

    fn constant(&mut self, value: i128) -> Value {
        self.define(Key::Constant(value), Range::one(value))
    }

    fn other(&mut self) -> Value {
        self.define(Key::Other, Range::ANY)
    }

    /// A new value of this range, which is what a statement gives.
    fn result(&mut self, state: &mut State, of: &Statement, part: usize, range: Range) -> Value {
        let value = self.define(Key::Of(of, part), range);
        state.tighter.remove(&value);
        value
    }

    fn all_new(&mut self, state: &mut State, of: &Statement, ranges: &[Range]) -> Vec<Value> {
        let all = ranges.iter().enumerate();
        all.map(|(part, it)| self.result(state, of, part, *it))
            .collect()
    }

    fn range(&self, state: &State, value: Value) -> Range {
        match state.tighter.get(&value) {
            Some(it) => self.ranges[value].meet(*it),
            None => self.ranges[value],
        }
    }

    /// Notes that a value is in this range from here on.
    fn tighten(&self, state: &mut State, value: Value, to: Range) {
        self.tighten_by(state, value, to, 3);
    }

    fn tighten_by(&self, state: &mut State, value: Value, to: Range, steps: usize) {
        let own = self.range(state, value);
        let next = own.meet(to);
        if own.is_none() || next == own {
            return;
        }
        state.tighter.insert(value, next);
        if steps > 0
            && let Some(&sum) = self.sums.get(&value)
        {
            self.relate(state, sum, value, steps - 1);
        }
    }

    /// What an exact sum says of what it is the sum of.
    fn relate(&self, state: &mut State, Sum(sign, a, b): Sum, sum: Value, steps: usize) {
        let [x, y, all] = [a, b, sum].map(|it| self.range(state, it));
        if x.is_none() || y.is_none() || all.is_none() {
            return;
        }
        match sign {
            Sign::Plus => {
                self.tighten_by(state, a, all.minus(y), steps);
                self.tighten_by(state, b, all.minus(x), steps);
            }
            Sign::Minus => {
                self.tighten_by(state, a, all.plus(y), steps);
                self.tighten_by(state, b, x.minus(all), steps);
            }
            Sign::Other => {}
        }
    }

    /// Notes what a `bool` says where it has this value.
    fn holds(&self, state: &mut State, value: Value, is_true: bool) {
        let Some(test) = self.tests.get(&value).copied() else {
            return;
        };
        match (test, is_true) {
            (Test::Not(it), _) => self.holds(state, it, !is_true),
            (Test::Both(a, b), true) | (Test::Either(a, b), false) => {
                self.holds(state, a, is_true);
                self.holds(state, b, is_true);
            }
            (Test::Less(a, b), true) | (Test::AtMost(b, a), false) => {
                self.ordered(state, a, b, 1);
            }
            (Test::AtMost(a, b), true) | (Test::Less(b, a), false) => {
                self.ordered(state, a, b, 0);
            }
            (Test::Equal(a, b), true) => {
                let [x, y] = [a, b].map(|it| self.range(state, it));
                self.tighten(state, a, y);
                self.tighten(state, b, x);
            }
            (Test::Wraps(sum, value, exact), false) => {
                self.tighten(state, value, exact);
                self.relate(state, sum, value, 2);
            }
            (Test::Both(..) | Test::Equal(..), false)
            | (Test::Either(..) | Test::Wraps(..), true) => {}
        }
    }

    /// Notes that one value is less than another by this at least.
    fn ordered(&self, state: &mut State, a: Value, b: Value, by: i128) {
        let [x, y] = [a, b].map(|it| self.range(state, it));
        let Range { least, greatest } = Range::ANY;
        self.tighten(state, a, Range::new(least, next_to(y.greatest, -by)));
        self.tighten(state, b, Range::new(next_to(x.least, by), greatest));
    }

    // ---- Ways through the function

    /// What holds after both of these. `is_head` is for the start of a loop, and `is_long` for one that goes on and on.
    fn join(
        &mut self,
        at: *const Statement,
        is_head: bool,
        is_long: bool,
        left: Option<State>,
        right: Option<State>,
    ) -> Option<State> {
        let (Some(left), Some(right)) = (&left, &right) else {
            return left.or(right);
        };
        let mut slots = Vec::with_capacity(left.slots.len());
        for (slot, (a, b)) in left.slots.iter().zip(&right.slots).enumerate() {
            if Rc::ptr_eq(a, b) || a == b {
                slots.push(a.clone());
                continue;
            }
            if a.len() != b.len() {
                // A storage that only one of them is in.
                slots.push(Rc::from([]));
                continue;
            }
            let mut own = Vec::with_capacity(a.len());
            for (part, (&a, &b)) in a.iter().zip(b.iter()).enumerate() {
                if a == b {
                    own.push(a);
                    continue;
                }
                let (x, y) = (self.range(left, a), self.range(right, b));
                let key = Key::Either(at, is_head, slot, part);
                let either = match self.values.get(&key).copied() {
                    Some(it) if is_long => self.ranges[it].widen(x.join(y)),
                    _ => x.join(y),
                };
                own.push(self.define(key, either));
            }
            slots.push(own.into());
        }
        let both = left.tighter.iter().filter_map(|(&value, a)| {
            let b = right.tighter.get(&value)?;
            Some((value, a.join(*b)))
        });
        Some(State {
            slots,
            tighter: both.collect(),
        })
    }

    /// The values of all slots, with their ranges.
    fn view(&self, state: &State) -> Vec<(Value, Range)> {
        let all = state.slots.iter().flat_map(|it| it.iter());
        all.map(|&it| (it, self.range(state, it))).collect()
    }

    /// What holds after these statements, or `None` if nothing gets there.
    fn statements(
        &mut self,
        statements: &[Statement],
        mut state: Option<State>,
    ) -> Result<Option<State>> {
        for it in statements {
            let Some(own) = state else { break };
            state = self.statement(it, own)?;
        }
        Ok(state)
    }

    fn statement(&mut self, statement: &Statement, mut state: State) -> Result<Option<State>> {
        let at: *const Statement = statement;
        match statement {
            Statement::Assign(local, rvalue) => {
                let values = self.rvalue(&mut state, statement, *local, rvalue)?;
                self.set(&mut state, statement, *local, values)?;
            }
            Statement::Store(place, operand) => {
                let values = self.operand(&state, operand)?;
                if let Some((slot, first, form)) = self.stored(&state, place)? {
                    self.check_lengths(&mut state, &form, first, &values);
                    let mut all = state.slots[slot].to_vec();
                    all[first..first + values.len()].copy_from_slice(&values);
                    state.slots[slot] = all.into();
                    self.write(&state, statement, &values);
                    if self.is_kept {
                        let local = slot - self.forms.len();
                        self.known.stores.insert(at, (local, first));
                    }
                } else {
                    self.place(&mut state, place, true)?;
                }
            }
            Statement::Bulk(local, _, operands) => {
                for it in operands {
                    self.operand(&state, it)?;
                }
                // Only a comparison gives something.
                let ranges = self.any_local(*local);
                let values = self.all_new(&mut state, statement, &ranges);
                self.set(&mut state, statement, *local, values)?;
            }
            Statement::Vector(local, vector) => {
                let mut read = Vec::new();
                in_vector(vector, &mut read);
                let mut ranges = self.any_local(*local);
                for it in read {
                    self.operand(&state, it)?;
                }
                if let Vector::ToBitmask(it) = vector
                    && let Type::Simd(_, count @ ..53) = self.operand_type(it)?
                {
                    ranges = vec![Range::new(0, (1 << count) - 1)];
                }
                let values = self.all_new(&mut state, statement, &ranges);
                self.set(&mut state, statement, *local, values)?;
            }
            Statement::WithWitness(_) => return Err("no translation for a `dyn`".into()),
            Statement::Call(local, callee, operands) => {
                let mut given = Vec::new();
                for it in operands {
                    for value in self.operand(&state, it)? {
                        given.push(self.range(&state, value));
                    }
                }
                let instance = self.bounds.emitter.callee(callee, &self.environment)?;
                let ranges = self.bounds.call(&instance, given.clone())?;
                if self.is_kept {
                    self.known.calls.push((instance, given));
                }
                let values = self.all_new(&mut state, statement, &ranges);
                self.set(&mut state, statement, *local, values)?;
            }
            Statement::ReadConstant(local, witness, trait_name, index) => {
                let mut value = None;
                if let Generic::Known(term) = witness {
                    let witness = lookup(&self.environment, *term)?;
                    let types = &mut self.bounds.emitter.types;
                    if let Held::Number(it) = types.constant(witness, trait_name, *index)? {
                        value = Some(i128::from(it));
                    }
                }
                let values = match value {
                    Some(it) => vec![self.constant(it)],
                    None => {
                        let ranges = self.any_local(*local);
                        self.all_new(&mut state, statement, &ranges)
                    }
                };
                self.set(&mut state, statement, *local, values)?;
            }
            Statement::Storage(local, ty, body) => {
                let form = self.form_of(*ty)?;
                if !(self.flow.is_plain(*local) && form.is_scalars()) {
                    let pointer = vec![self.other(); 2];
                    self.set(&mut state, statement, *local, pointer)?;
                    return self.statements(body, Some(state));
                }
                let slot = self.forms.len() + local;
                let ranges = vec![Range::NONE; form.parts.len()];
                state.slots[slot] = self.all_new(&mut state, statement, &ranges).into();
                let mut after = self.statements(body, Some(state))?;
                if let Some(it) = &mut after {
                    it.slots[slot] = Rc::from([]);
                }
                return Ok(after);
            }
            Statement::Cond(condition, on_true, on_false) => {
                let values = self.operand(&state, condition)?;
                let [is_true] = values[..] else {
                    return Err("a condition isn't a `bool`".into());
                };
                let mut other = state.clone();
                self.holds(
                    &mut state,
                    is_true,
                    plant!(true, "js-other-branch" => false),
                );
                self.holds(
                    &mut other,
                    is_true,
                    plant!(false, "js-other-branch" => true),
                );
                let after = self.statements(on_true, Some(state))?;
                let other = self.statements(on_false, Some(other))?;
                return Ok(self.join(at, false, false, after, other));
            }
            Statement::Switch(operand, arms, otherwise) => {
                let value = self.operand(&state, operand)?.first().copied();
                let ty = self.operand_type(operand)?;
                let mut after = self.statements(otherwise, Some(state.clone()))?;
                for (keys, body) in arms {
                    let mut own = state.clone();
                    let keys = keys.iter().map(|&it| Range::one(number(&ty, it)));
                    if let Some(value) = value
                        && let Some(all) = keys.reduce(Range::join)
                    {
                        self.tighten(&mut own, value, all);
                        if ty == Type::Bool && all.least == all.greatest {
                            self.holds(&mut own, value, all.least == 1);
                        }
                    }
                    let end = self.statements(body, Some(own))?;
                    after = self.join(at, false, false, after, end);
                }
                return Ok(after);
            }
            Statement::Block(body) => {
                self.scopes.push((at, None));
                let end = self.statements(body, Some(state))?;
                let exits = self.scopes.pop().and_then(|it| it.1);
                return Ok(self.join(at, false, false, end, exits));
            }
            Statement::Loop(body) => {
                let mut head = state;
                for round in 0.. {
                    let before = self.view(&head);
                    self.scopes.push((at, None));
                    let end = self.statements(body, Some(head.clone()))?;
                    let exits = self.scopes.pop().and_then(|it| it.1);
                    let again = self.join(at, false, false, end, exits);
                    if plant!(false, "js-one-round" => true) {
                        break;
                    }
                    let is_long = round >= PATIENCE;
                    let next = self.join(at, true, is_long, Some(head), again);
                    head = next.ok_or("a loop has no start")?;
                    if self.view(&head) == before {
                        break;
                    }
                }
                return Ok(None);
            }
            Statement::Exit(depth) => {
                let place = self.scopes.len().checked_sub(depth + 1);
                let place = place.ok_or("an exit leaves the function")?;
                let (at, others) = &mut self.scopes[place];
                let (at, others) = (*at, others.take());
                let all = self.join(at, false, false, others, Some(state));
                self.scopes[place].1 = all;
                return Ok(None);
            }
            Statement::Return(operand) => {
                let values = self.operand(&state, operand)?;
                let ranges: Vec<Range> = values.iter().map(|&it| self.range(&state, it)).collect();
                join_all(&mut self.known.result, &ranges);
                return Ok(None);
            }
            Statement::Abort | Statement::Unreachable => return Ok(None),
        }
        Ok(Some(state))
    }

    /// Gives a local these values.
    fn set(
        &mut self,
        state: &mut State,
        statement: &Statement,
        local: usize,
        values: Vec<Value>,
    ) -> Result<()> {
        let count = self.forms.get(local).map(|it| it.parts.len());
        if count != Some(values.len()) {
            return Err(format!("_{local} has another number of parts"));
        }
        self.write(state, statement, &values);
        state.slots[local] = values.into();
        Ok(())
    }

    fn write(&mut self, state: &State, statement: &Statement, values: &[Value]) {
        if self.is_kept {
            let ranges: Vec<Range> = values.iter().map(|&it| self.range(state, it)).collect();
            join_all(self.known.writes.entry(statement).or_default(), &ranges);
        }
    }

    fn any_local(&self, local: usize) -> Vec<Range> {
        let form = &self.forms[local];
        let parts = form.parts.iter().zip(&form.lengths);
        parts
            .map(|(part, is_length)| any(*part, *is_length))
            .collect()
    }

    /// The output looks at each number that becomes a length, unless it is known to be one.
    fn check_lengths(&self, state: &mut State, form: &Form, first: usize, values: &[Value]) {
        for (part, &value) in values.iter().enumerate() {
            if form.lengths.get(first + part) == Some(&true) {
                self.tighten(state, value, Range::LENGTHS);
            }
        }
    }

    // ---- Types

    fn resolve(&mut self, ty: Ty) -> Result<Id> {
        self.bounds.emitter.types.resolve(ty, &self.environment)
    }

    fn form_of(&mut self, ty: Ty) -> Result<Rc<Form>> {
        let ty = self.resolve(ty)?;
        self.bounds.emitter.form(ty)
    }

    /// The type of an operand of one part.
    fn operand_type(&mut self, operand: &Operand) -> Result<Type> {
        match operand {
            Operand::Constant(_, ty) => {
                let ty = self.resolve(*ty)?;
                Ok(self.bounds.emitter.types.get(ty).clone())
            }
            Operand::Copy(local) => {
                let form = self.forms.get(*local);
                let form = form.ok_or(format!("there is no local _{local}"))?;
                Ok(match form.parts[..] {
                    [Part::Leaf(Leaf::Bool)] => Type::Bool,
                    [Part::Leaf(Leaf::Small(int) | Leaf::Wide(int))] => Type::Int(int),
                    // Only an integer or a `bool` matters here.
                    _ => Type::Unit,
                })
            }
        }
    }

    // ---- What is read

    fn operand(&mut self, state: &State, operand: &Operand) -> Result<Vec<Value>> {
        let values = match operand {
            Operand::Copy(local) => {
                let own = state.slots.get(*local);
                own.ok_or(format!("there is no local _{local}"))?.to_vec()
            }
            Operand::Constant(bits, ty) => {
                let id = self.resolve(*ty)?;
                let form = self.bounds.emitter.form(id)?;
                let own = self.bounds.emitter.types.get(id).clone();
                match form.parts[..] {
                    [Part::Leaf(Leaf::Small(_) | Leaf::Wide(_) | Leaf::Bool)] => {
                        vec![self.constant(number(&own, *bits))]
                    }
                    [Part::Leaf(Leaf::Float(_))] => vec![self.other()],
                    // Others are all zeros, or a pointer.
                    _ => self.zero(&form),
                }
            }
        };
        if self.is_kept {
            let ranges: Vec<Range> = values.iter().map(|&it| self.range(state, it)).collect();
            join_all(self.known.reads.entry(operand).or_default(), &ranges);
        }
        Ok(values)
    }

    fn zero(&mut self, form: &Form) -> Vec<Value> {
        let parts = form.parts.iter();
        parts
            .map(|part| match part {
                Part::Leaf(_) => self.constant(0),
                _ => self.other(),
            })
            .collect()
    }

    /// Where a place is in a storage that is variables: the storage's slot, the first part, and the storage's form.
    fn stored(&mut self, state: &State, place: &Place) -> Result<Option<(usize, usize, Rc<Form>)>> {
        let Operand::Copy(local) = place.pointer else {
            return Ok(None);
        };
        let slot = self.forms.len() + local;
        let whole = self.form_of(place.ty)?;
        if !(self.flow.is_plain(local) && whole.is_scalars()) {
            return Ok(None);
        }
        if state.slots[slot].len() != whole.parts.len() {
            return Err("a storage is used outside of its scope".into());
        }
        let (mut form, mut first) = (whole.clone(), 0);
        for it in &place.projections {
            let Projection::Field(variant, index) = it else {
                return Err("a storage of variables has only fields".into());
            };
            let field = form.fields.get(*variant).and_then(|it| it.get(*index));
            let field = *field.ok_or(format!("a place has no field {variant}.{index}"))?;
            first += field.part;
            form = self.bounds.emitter.form(field.ty)?;
        }
        Ok(Some((slot, first, whole)))
    }

    /// Reads what a place in memory needs, and gives the type of what is there. Each index is one that the output looks at, and
    /// one of a value that the program gets to is in the block.
    fn place(&mut self, state: &mut State, place: &Place, is_reached: bool) -> Result<Id> {
        self.operand(state, &place.pointer)?;
        let mut ty = self.resolve(place.ty)?;
        let mut indexes = Vec::new();
        let mut has_sign = false;
        for projection in &place.projections {
            let index = match projection {
                Projection::Unaligned => continue,
                Projection::Field(variant, number) => {
                    if let Type::Array(element, _) = *self.bounds.emitter.types.get(ty) {
                        ty = element;
                        continue;
                    }
                    let form = self.bounds.emitter.form(ty)?;
                    let field = form.fields.get(*variant).and_then(|it| it.get(*number));
                    ty = field
                        .ok_or(format!("a place has no field {variant}.{number}"))?
                        .ty;
                    continue;
                }
                Projection::Further(index) => index,
                Projection::Element(index) => {
                    let Type::Array(element, _) = *self.bounds.emitter.types.get(ty) else {
                        return Err("an element of what isn't an array".into());
                    };
                    ty = element;
                    index
                }
            };
            let values = self.operand(state, index)?;
            if self.bounds.emitter.form(ty)?.slots > 0 {
                has_sign |= matches!(self.operand_type(index)?, Type::Int(it) if it.is_signed());
                indexes.extend(values);
            }
        }
        // One of several could make up for how far another one goes past the end, if it can be negative.
        let is_reached = is_reached && self.bounds.emitter.form(ty)?.slots > 0;
        let end = match is_reached && (!has_sign || indexes.len() == 1) {
            true => Range::LENGTHS.greatest,
            false => SAFE,
        };
        for it in indexes {
            self.tighten(state, it, Range::new(-end, end));
        }
        Ok(ty)
    }

    // ---- What a statement gives

    fn rvalue(
        &mut self,
        state: &mut State,
        of: &Statement,
        local: usize,
        rvalue: &Rvalue,
    ) -> Result<Vec<Value>> {
        let any = self.any_local(local);
        Ok(match rvalue {
            Rvalue::Operand(it) => self.operand(state, it)?,
            Rvalue::Unary(op, _, operand) => {
                let a = self.operand(state, operand)?;
                let ty = self.operand_type(operand)?;
                match (ty, &a[..]) {
                    (Type::Bool, &[a]) if *op == Unary::Not => {
                        let value = self.result(state, of, 0, Range::BOOL);
                        self.tests.insert(value, Test::Not(a));
                        vec![value]
                    }
                    (ty, &[a]) if let Some(int) = integer(&ty) => {
                        let range = range::unary(*op, int, self.range(state, a));
                        vec![self.result(state, of, 0, range)]
                    }
                    _ => self.all_new(state, of, &any),
                }
            }
            Rvalue::Binary(op, _, left, right) => {
                let (a, b) = (self.operand(state, left)?, self.operand(state, right)?);
                let ty = self.operand_type(left)?;
                match (&a[..], &b[..]) {
                    (&[a], &[b]) => vec![self.binary(state, of, *op, &ty, a, b, any[0])],
                    _ => self.all_new(state, of, &any),
                }
            }
            Rvalue::MulAdd(_, operands) => {
                for it in operands {
                    self.operand(state, it)?;
                }
                self.all_new(state, of, &any)
            }
            Rvalue::Cast(kind, _, to, operand) => {
                let a = self.operand(state, operand)?;
                let from = self.operand_type(operand)?;
                let to = self.resolve(*to)?;
                let to = self.bounds.emitter.types.get(to).clone();
                match (integer(&from), integer(&to), &a[..]) {
                    (Some(_), Some(to), &[a]) => {
                        let own = self.range(state, a);
                        let range = range::cast(*kind, to, own);
                        // It is the same number, so what is known of one is known of the other.
                        let is_same = *kind == Cast::Exact || (!own.is_none() && range == own);
                        if is_same {
                            self.tighten(state, a, range);
                            vec![a]
                        } else {
                            vec![self.result(state, of, 0, range)]
                        }
                    }
                    (None, Some(_), _) if from == Type::Bool => {
                        vec![self.result(state, of, 0, Range::BOOL)]
                    }
                    _ => self.all_new(state, of, &any),
                }
            }
            Rvalue::ChooseBits(_, operand) => {
                self.operand(state, operand)?;
                self.all_new(state, of, &any)
            }
            Rvalue::Construct(ty, variant, operands) => {
                let form = self.form_of(*ty)?;
                let mut all = self.zero(&form);
                if form.has_tag {
                    all[0] = self.constant(*variant as i128);
                }
                let mut values = Vec::new();
                for it in operands {
                    values.push(self.operand(state, it)?);
                }
                // An array is one part.
                if let Some(fields) = form.fields.get(*variant) {
                    for (field, values) in fields.iter().zip(values) {
                        self.check_lengths(state, &form, field.part, &values);
                        all[field.part..field.part + values.len()].copy_from_slice(&values);
                    }
                }
                all
            }
            Rvalue::Extract(operand, variant, index) => {
                let all = self.operand(state, operand)?;
                let form = match operand {
                    Operand::Copy(local) => self.forms[*local].clone(),
                    Operand::Constant(_, ty) => self.form_of(*ty)?,
                };
                match form.fields.get(*variant).and_then(|it| it.get(*index)) {
                    Some(it) => all[it.part..it.part + any.len()].to_vec(),
                    None => self.all_new(state, of, &any),
                }
            }
            Rvalue::VariantOf(operand) => {
                let all = self.operand(state, operand)?;
                let has_tag = match operand {
                    Operand::Copy(local) => self.forms[*local].has_tag,
                    Operand::Constant(_, ty) => self.form_of(*ty)?.has_tag,
                };
                match has_tag {
                    true => vec![all[0]],
                    false => vec![self.constant(0)],
                }
            }
            Rvalue::Load(place) | Rvalue::VariantAt(place) => {
                let is_variant = matches!(rvalue, Rvalue::VariantAt(_));
                if let Some((slot, first, _)) = self.stored(state, place)? {
                    let has_tag = match is_variant {
                        true => self.has_tag_at(place)?,
                        false => true,
                    };
                    match has_tag {
                        true => state.slots[slot][first..first + any.len()].to_vec(),
                        false => vec![self.constant(0)],
                    }
                } else {
                    self.place(state, place, true)?;
                    let mut any = any;
                    if !is_variant {
                        let ty = self.resolve(place.ty)?;
                        let lengths = self.bounds.emitter.lengths(ty, &place.projections)?;
                        for (range, _) in any.iter_mut().zip(lengths).filter(|it| it.1) {
                            *range = Range::LENGTHS;
                        }
                    }
                    self.all_new(state, of, &any)
                }
            }
            Rvalue::AddressOf(place) => {
                self.place(state, place, false)?;
                vec![self.other(); 2]
            }
            Rvalue::SizeOf(ty) => {
                let ty = self.resolve(*ty)?;
                let size = self.bounds.emitter.layout(ty)?.size;
                vec![self.constant(size.into())]
            }
            Rvalue::AlignOf(ty) => {
                let ty = self.resolve(*ty)?;
                let align = self.bounds.emitter.layout(ty)?.align;
                vec![self.constant(align.into())]
            }
            Rvalue::SizeFrom(Generic::Known(term)) => {
                let ty = lookup(&self.environment, *term)?;
                let size = self.bounds.emitter.layout(ty)?.size;
                vec![self.constant(size.into())]
            }
            Rvalue::AlignFrom(Generic::Known(term)) => {
                let ty = lookup(&self.environment, *term)?;
                let align = self.bounds.emitter.layout(ty)?.align;
                vec![self.constant(align.into())]
            }
            Rvalue::ConstValue(term) => {
                let number = lookup(&self.environment, *term)?;
                let number = self.bounds.emitter.types.number(number)?;
                vec![self.constant(number.into())]
            }
            Rvalue::Intrinsic(intrinsic, types, operands) => {
                self.intrinsic(state, of, local, intrinsic, types, operands)?
            }
            // A pointer, or something that isn't translated.
            Rvalue::StaticPointer(_)
            | Rvalue::ThreadLocalPointer(_)
            | Rvalue::FunctionPointer(_)
            | Rvalue::TablePointer(_)
            | Rvalue::IsSame(..)
            | Rvalue::SizeFrom(_)
            | Rvalue::AlignFrom(_) => self.all_new(state, of, &any),
        })
    }

    fn has_tag_at(&mut self, place: &Place) -> Result<bool> {
        let mut form = self.form_of(place.ty)?;
        for it in &place.projections {
            if let Projection::Field(variant, index) = it
                && let Some(field) = form.fields.get(*variant).and_then(|it| it.get(*index))
            {
                form = self.bounds.emitter.form(field.ty)?;
            }
        }
        Ok(form.has_tag)
    }

    #[expect(clippy::too_many_arguments, reason = "they are an operator's")]
    fn binary(
        &mut self,
        state: &mut State,
        of: &Statement,
        op: Binary,
        ty: &Type,
        a: Value,
        b: Value,
        any: Range,
    ) -> Value {
        if *ty == Type::Bool {
            let value = self.result(state, of, 0, any);
            match op {
                Binary::BitAnd => self.tests.insert(value, Test::Both(a, b)),
                Binary::BitOr => self.tests.insert(value, Test::Either(a, b)),
                _ => None,
            };
            return value;
        }
        let Some(int) = integer(ty) else {
            return self.result(state, of, 0, any);
        };
        let (x, y) = (self.range(state, a), self.range(state, b));
        let range = match op {
            Binary::Shl(_) | Binary::Shr(_) => range::shift(op, int, x, y),
            _ => {
                let exact = range::binary(op, int, x, y);
                plant!(exact, "js-sum-of-any" => match op {
                    Binary::Add(Mode::Strict) if exact.greatest > SAFE => Range::new(0, SAFE),
                    _ => exact,
                })
            }
        };
        let value = self.result(state, of, 0, range);
        let test = match op {
            Binary::Lt => Test::Less(a, b),
            Binary::Gt => Test::Less(b, a),
            Binary::Le => Test::AtMost(a, b),
            Binary::Ge => Test::AtMost(b, a),
            Binary::Eq => Test::Equal(a, b),
            Binary::Ne => {
                // Only its other side says something.
                return value;
            }
            _ => {
                // Rattle proved that a strict one is exact.
                let is_exact = range::exact(op, x, y).is_some_and(|(exact, mode)| {
                    mode == Mode::Strict || range::has_room(exact, int)
                });
                let sum = Sum(sign(op), a, b);
                if is_exact && !x.is_none() && !y.is_none() && a != value && b != value {
                    self.sums.insert(value, sum);
                    self.relate(state, sum, value, 2);
                }
                return value;
            }
        };
        self.tests.insert(value, test);
        value
    }

    fn intrinsic(
        &mut self,
        state: &mut State,
        of: &Statement,
        local: usize,
        intrinsic: &Intrinsic,
        types: &[Ty],
        operands: &[Operand],
    ) -> Result<Vec<Value>> {
        let any = self.any_local(local);
        let mut given = Vec::new();
        for it in operands {
            given.push(self.operand(state, it)?);
        }
        let op = match intrinsic {
            Intrinsic::OverflowingAdd => Some(Binary::Add(Mode::Wrapping)),
            Intrinsic::OverflowingSub => Some(Binary::Sub(Mode::Wrapping)),
            Intrinsic::OverflowingMul => Some(Binary::Mul(Mode::Wrapping)),
            _ => None,
        };
        Ok(match (intrinsic, &given[..]) {
            (_, [a, b]) if let (Some(op), &[a], &[b]) = (op, &a[..], &b[..]) => {
                let int = integer(&self.operand_type(&operands[0])?);
                let (x, y) = (self.range(state, a), self.range(state, b));
                let (Some(int), Some((exact, _))) = (int, range::exact(op, x, y)) else {
                    return Ok(self.all_new(state, of, &any));
                };
                let value = self.result(state, of, 0, range::binary(op, int, x, y));
                if range::has_room(exact, int) && !x.is_none() && !y.is_none() {
                    return Ok(vec![value, self.constant(0)]);
                }
                let wraps = self.result(state, of, 1, Range::BOOL);
                if !x.is_none() && !y.is_none() {
                    let exact = Range::of(int).meet(exact);
                    let sum = Sum(sign(op), a, b);
                    self.tests.insert(wraps, Test::Wraps(sum, value, exact));
                }
                vec![value, wraps]
            }
            (Intrinsic::Select, [_, a, b]) if a.len() == b.len() => {
                let ranges: Vec<Range> = a
                    .iter()
                    .zip(b)
                    .map(|(&a, &b)| self.range(state, a).join(self.range(state, b)))
                    .collect();
                self.all_new(state, of, &ranges)
            }
            (Intrinsic::BlackBox, [value]) => value.clone(),
            (Intrinsic::Transmute, [value]) if let &[from, to] = types => {
                let (from, to) = (self.form_of(from)?, self.form_of(to)?);
                if from.items != to.items || from.parts.len() != to.parts.len() {
                    return Ok(self.all_new(state, of, &any));
                }
                self.check_lengths(state, &to, 0, value);
                value.clone()
            }
            // The indexes in one block, or in none, times what a slot of it has in bytes.
            (Intrinsic::Distance, _) => {
                vec![self.result(state, of, 0, Range::new(-SAFE, SAFE))]
            }
            _ => self.all_new(state, of, &any),
        })
    }
}

fn sign(op: Binary) -> Sign {
    match op {
        Binary::Add(_) => Sign::Plus,
        Binary::Sub(_) => Sign::Minus,
        _ => Sign::Other,
    }
}

fn integer(ty: &Type) -> Option<Int> {
    match Leaf::of(ty)? {
        Leaf::Small(int) | Leaf::Wide(int) => Some(int),
        _ => None,
    }
}

/// The number that these bits are in a type.
fn number(ty: &Type, bits: u128) -> i128 {
    let Some(int) = integer(ty) else {
        return bits as i128;
    };
    let unused = 128 - int.bits();
    match int.is_signed() {
        true => ((bits << unused) as i128) >> unused,
        false => i128::try_from(bits).unwrap_or(i128::MAX),
    }
}
