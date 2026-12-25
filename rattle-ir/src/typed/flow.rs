//! Which assignments of a local each read of it may see.
//!
//! MIR uses one local for many things that have nothing to do with each other, such as pointers to other types. Here, each
//! set of assignments that some read sees together becomes a variable of its own.

use crate::syntax::*;
use crate::types::Result;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::rc::Rc;

/// The assignments that may have been the last one, for each local.
type State = Vec<Rc<BTreeSet<usize>>>;

/// Statements and operands go by their addresses, which stay the same while the program is borrowed.
#[derive(Default)]
pub struct Flow {
    reads: HashMap<*const Operand, usize>,
    writes: HashMap<*const Statement, usize>,
    /// The local of each variable, and how many of that local came before.
    pub variables: Vec<(usize, usize)>,
    /// The variables that one statement sets, and nothing else.
    set_once: HashSet<usize>,
    /// The variables that the parameters start in.
    pub parameters: Vec<usize>,
    /// The locals with the address of a storage that only loads and stores of its own fields use. It can be variables.
    plain: HashSet<usize>,
}

impl Flow {
    pub fn read(&self, operand: &Operand) -> Result<usize> {
        let it = self.reads.get(&(operand as *const Operand));
        it.copied().ok_or("a read that nothing leads to".into())
    }

    pub fn write(&self, statement: &Statement) -> Result<usize> {
        let it = self.writes.get(&(statement as *const Statement));
        it.copied()
            .ok_or("a store to a local that nothing leads to".into())
    }

    /// The variable that a statement sets, if it sets one.
    pub fn written(&self, statement: *const Statement) -> Option<usize> {
        self.writes.get(&statement).copied()
    }

    /// Whether one statement sets a variable. If that is to a constant, then every read sees it.
    pub fn is_set_once(&self, variable: usize) -> bool {
        self.set_once.contains(&variable)
    }

    /// Whether only loads and stores of its own fields use the storage with this local's address, so that it can be variables.
    pub fn is_plain(&self, local: usize) -> bool {
        self.plain.contains(&local)
    }
}

struct Walk {
    /// The local of each assignment. The first ones are each local's value from before the function starts.
    owners: Vec<usize>,
    numbers: HashMap<*const Statement, usize>,
    seen: HashMap<*const Operand, Rc<BTreeSet<usize>>>,
    /// What every `exit` to each block or loop around here has. `None` while there is none.
    scopes: Vec<Option<State>>,
}

pub fn flow(function: &Function, body: &[Statement]) -> Result<Flow> {
    let count = function.locals.len();
    let mut walk = Walk {
        owners: (0..count).collect(),
        numbers: HashMap::new(),
        seen: HashMap::new(),
        scopes: Vec::new(),
    };
    let start = (0..count).map(|it| Rc::new(BTreeSet::from([it]))).collect();
    walk.statements(body, Some(start))?;

    let mut parents: Vec<usize> = (0..walk.owners.len()).collect();
    fn root(parents: &mut [usize], mut it: usize) -> usize {
        while parents[it] != it {
            parents[it] = parents[parents[it]];
            it = parents[it];
        }
        it
    }
    for set in walk.seen.values() {
        let mut members = set.iter();
        if let Some(&first) = members.next() {
            for &it in members {
                let (a, b) = (root(&mut parents, first), root(&mut parents, it));
                parents[a.max(b)] = a.min(b);
            }
        }
    }
    let mut flow = Flow {
        plain: plain(body),
        ..Flow::default()
    };
    let mut numbers = HashMap::new();
    let mut of_local = vec![0; count];
    let mut variable = |flow: &mut Flow, parents: &mut Vec<usize>, it: usize| {
        let root = root(parents, it);
        *numbers.entry(root).or_insert_with(|| {
            let local = walk.owners[root];
            flow.variables.push((local, of_local[local]));
            of_local[local] += 1;
            flow.variables.len() - 1
        })
    };
    for local in 0..function.parameters {
        let it = variable(&mut flow, &mut parents, local);
        flow.parameters.push(it);
    }
    let mut writes: Vec<_> = walk.numbers.iter().collect();
    writes.sort_by_key(|it| it.1);
    let mut members = vec![0; walk.owners.len()];
    for it in 0..walk.owners.len() {
        members[root(&mut parents, it)] += 1;
    }
    for (&statement, &it) in writes {
        let is_only = members[root(&mut parents, it)] == 1;
        let it = variable(&mut flow, &mut parents, it);
        flow.writes.insert(statement, it);
        if is_only {
            flow.set_once.insert(it);
        }
    }
    for (&operand, set) in &walk.seen {
        if let Some(&first) = set.first() {
            let it = variable(&mut flow, &mut parents, first);
            flow.reads.insert(operand, it);
        }
    }
    Ok(flow)
}

/// How something uses a local.
#[derive(Default)]
struct Uses<'a> {
    /// The type of the storage whose address it is.
    storage: Option<Ty>,
    places: Vec<&'a Place>,
    /// Anything but a load or a store there, or a second storage.
    has_other: bool,
}

fn plain(body: &[Statement]) -> HashSet<usize> {
    let mut uses = HashMap::new();
    find_uses(body, &mut uses);
    let is_plain = |it: &Uses| {
        !it.has_other
            && it.storage.is_some_and(|ty| {
                it.places.iter().all(|place| {
                    let mut projections = place.projections.iter();
                    place.ty == ty && projections.all(|it| matches!(it, Projection::Field(..)))
                })
            })
    };
    uses.iter()
        .filter(|(_, it)| is_plain(it))
        .map(|(&local, _)| local)
        .collect()
}

fn find_uses<'a>(body: &'a [Statement], uses: &mut HashMap<usize, Uses<'a>>) {
    for statement in body {
        let mut read = Vec::new();
        let mut set = None;
        match statement {
            Statement::Assign(local, rvalue) => {
                set = Some(*local);
                in_rvalue(rvalue, &mut read);
                if let Rvalue::Load(place) | Rvalue::VariantAt(place) = rvalue {
                    read.remove(0);
                    at_place(place, uses);
                }
            }
            Statement::Store(place, operand) => {
                in_place(place, &mut read);
                read.remove(0);
                read.push(operand);
                at_place(place, uses);
            }
            Statement::Bulk(local, _, operands) => {
                set = Some(*local);
                read.extend(operands);
            }
            Statement::Call(local, callee, operands) => {
                set = Some(*local);
                in_callee(callee, &mut read);
                read.extend(operands);
            }
            Statement::Storage(local, ty, body) => {
                let own = uses.entry(*local).or_default();
                own.has_other |= own.storage.replace(*ty).is_some();
                find_uses(body, uses);
            }
            Statement::Cond(condition, on_true, on_false) => {
                read.push(condition);
                find_uses(on_true, uses);
                find_uses(on_false, uses);
            }
            Statement::Switch(operand, arms, otherwise) => {
                read.push(operand);
                arms.iter().for_each(|(_, body)| find_uses(body, uses));
                find_uses(otherwise, uses);
            }
            Statement::Block(body) | Statement::Loop(body) => find_uses(body, uses),
            Statement::Return(operand) => read.push(operand),
            Statement::Vector(local, vector) => {
                set = Some(*local);
                in_vector(vector, &mut read);
            }
            Statement::ReadConstant(local, witness, ..) => {
                set = Some(*local);
                in_generic(witness, &mut read);
            }
            Statement::WithWitness(_)
            | Statement::Exit(_)
            | Statement::Abort
            | Statement::Unreachable => {}
        }
        let locals = read.into_iter().filter_map(|it| match it {
            Operand::Copy(local) => Some(*local),
            _ => None,
        });
        for local in locals.chain(set) {
            uses.entry(local).or_default().has_other = true;
        }
    }
}

fn at_place<'a>(place: &'a Place, uses: &mut HashMap<usize, Uses<'a>>) {
    if let Operand::Copy(local) = place.pointer {
        uses.entry(local).or_default().places.push(place);
    }
}

fn join(left: Option<State>, right: Option<State>) -> Option<State> {
    let (Some(mut left), Some(right)) = (left.clone(), right.clone()) else {
        return left.or(right);
    };
    for (a, b) in left.iter_mut().zip(right) {
        if !Rc::ptr_eq(a, &b) && !b.is_subset(a) {
            Rc::make_mut(a).extend(b.iter());
        }
    }
    Some(left)
}

impl Walk {
    /// What there is after these statements, or `None` if nothing gets there. MIR has no code after an `exit`, but the walk
    /// would miss its reads, so it goes on with no assignments.
    fn statements(
        &mut self,
        statements: &[Statement],
        mut state: Option<State>,
    ) -> Result<Option<State>> {
        for it in statements {
            state = self.statement(it, state)?;
        }
        Ok(state)
    }

    fn sees(&mut self, operand: &Operand, state: &Option<State>) -> Result<()> {
        let Operand::Copy(local) = operand else {
            return Ok(());
        };
        let own = match state {
            Some(state) => state
                .get(*local)
                .ok_or(format!("there is no local _{local}"))?
                .clone(),
            None => Rc::new(BTreeSet::from([*local])),
        };
        let seen = self.seen.entry(operand).or_default();
        if !own.is_subset(seen) {
            Rc::make_mut(seen).extend(own.iter());
        }
        Ok(())
    }

    fn sees_all<'a>(
        &mut self,
        operands: impl IntoIterator<Item = &'a Operand>,
        state: &Option<State>,
    ) -> Result<()> {
        operands.into_iter().try_for_each(|it| self.sees(it, state))
    }

    fn sets(
        &mut self,
        statement: &Statement,
        local: usize,
        state: &mut Option<State>,
    ) -> Result<()> {
        let next = self.owners.len();
        let number = *self.numbers.entry(statement).or_insert(next);
        if number == next {
            self.owners.push(local);
        }
        if let Some(state) = state {
            *state
                .get_mut(local)
                .ok_or(format!("there is no local _{local}"))? = Rc::new(BTreeSet::from([number]));
        }
        Ok(())
    }

    fn statement(
        &mut self,
        statement: &Statement,
        mut state: Option<State>,
    ) -> Result<Option<State>> {
        let mut read = Vec::new();
        match statement {
            Statement::Assign(local, rvalue) => {
                in_rvalue(rvalue, &mut read);
                self.sees_all(read, &state)?;
                self.sets(statement, *local, &mut state)?;
            }
            Statement::Store(place, operand) => {
                in_place(place, &mut read);
                read.push(operand);
                self.sees_all(read, &state)?;
            }
            Statement::Bulk(local, _, operands) => {
                self.sees_all(operands, &state)?;
                self.sets(statement, *local, &mut state)?;
            }
            Statement::Vector(local, vector) => {
                in_vector(vector, &mut read);
                self.sees_all(read, &state)?;
                self.sets(statement, *local, &mut state)?;
            }
            Statement::WithWitness(_) => return Err("no translation for a `dyn`".into()),
            Statement::Call(local, callee, operands) => {
                in_callee(callee, &mut read);
                read.extend(operands);
                self.sees_all(read, &state)?;
                self.sets(statement, *local, &mut state)?;
            }
            Statement::ReadConstant(local, witness, ..) => {
                in_generic(witness, &mut read);
                self.sees_all(read, &state)?;
                self.sets(statement, *local, &mut state)?;
            }
            Statement::Storage(local, _, body) => {
                self.sets(statement, *local, &mut state)?;
                state = self.statements(body, state)?;
            }
            Statement::Cond(condition, on_true, on_false) => {
                self.sees(condition, &state)?;
                let after = self.statements(on_true, state.clone())?;
                state = join(after, self.statements(on_false, state)?);
            }
            Statement::Switch(operand, arms, otherwise) => {
                self.sees(operand, &state)?;
                let mut after = self.statements(otherwise, state.clone())?;
                for (_, body) in arms {
                    after = join(after, self.statements(body, state.clone())?);
                }
                state = after;
            }
            Statement::Block(body) => {
                self.scopes.push(None);
                let end = self.statements(body, state)?;
                let exits = self.scopes.pop().flatten();
                state = join(end, exits);
            }
            Statement::Loop(body) => {
                // Each round can add what the last one left, until there is nothing new.
                loop {
                    self.scopes.push(None);
                    let end = self.statements(body, state.clone())?;
                    let exits = self.scopes.pop().flatten();
                    let next = join(state.clone(), join(end, exits));
                    if next == state {
                        break;
                    }
                    state = next;
                }
                state = None;
            }
            Statement::Exit(depth) => {
                let scope = self.scopes.iter_mut().rev().nth(*depth);
                let scope = scope.ok_or("an exit leaves the function")?;
                *scope = join(scope.take(), state.take());
            }
            Statement::Return(operand) => {
                self.sees(operand, &state)?;
                state = None;
            }
            Statement::Abort | Statement::Unreachable => state = None,
        }
        Ok(state)
    }
}

/// The operands that a statement reads itself, and not those of the statements inside of it.
pub fn operands(statement: &Statement) -> Vec<&Operand> {
    let mut read = Vec::new();
    match statement {
        Statement::Assign(_, rvalue) => in_rvalue(rvalue, &mut read),
        Statement::Store(place, operand) => {
            in_place(place, &mut read);
            read.push(operand);
        }
        Statement::Bulk(_, _, operands) => read.extend(operands),
        Statement::Vector(_, vector) => in_vector(vector, &mut read),
        Statement::Call(_, callee, operands) => {
            in_callee(callee, &mut read);
            read.extend(operands);
        }
        Statement::Cond(it, ..) | Statement::Switch(it, ..) | Statement::Return(it) => {
            read.push(it);
        }
        Statement::WithWitness(opened) => read.push(&opened.table),
        Statement::ReadConstant(_, witness, ..) => in_generic(witness, &mut read),
        Statement::Storage(..)
        | Statement::Block(_)
        | Statement::Loop(_)
        | Statement::Exit(_)
        | Statement::Abort
        | Statement::Unreachable => {}
    }
    read
}

fn in_place<'a>(place: &'a Place, read: &mut Vec<&'a Operand>) {
    read.push(&place.pointer);
    for projection in &place.projections {
        if let Projection::Further(it) | Projection::Element(it) = projection {
            read.push(it);
        }
    }
}

fn in_callee<'a>(callee: &'a Callee, read: &mut Vec<&'a Operand>) {
    match callee {
        Callee::Function(_, arguments) => {
            arguments.iter().for_each(|it| in_generic(it, read));
        }
        Callee::Method(witness, _, _, arguments) => {
            in_generic(witness, read);
            arguments.iter().for_each(|it| in_generic(it, read));
        }
        Callee::Indirect(it) => read.push(it),
    }
}

/// The address of a `dyn`'s table is read where MIR names the witness that it stands for.
fn in_generic<'a>(generic: &'a Generic, read: &mut Vec<&'a Operand>) {
    match generic {
        Generic::Known(_) => {}
        Generic::Table(it) | Generic::TablePart(it, _) => read.push(it),
    }
}

/// The operands of an operator on vectors.
pub fn in_vector<'a>(vector: &'a Vector, read: &mut Vec<&'a Operand>) {
    match vector {
        Vector::EachLane(it) | Vector::AllOnesIf(it) => in_rvalue(it, read),
        Vector::FromArray(it) | Vector::ToArray(it) | Vector::ToBitmask(it) => read.push(it),
        Vector::Select(_, mask, a, b) => read.extend([mask, a, b]),
        Vector::Fold(_, a, b) | Vector::Shuffle(a, b, _) | Vector::Swizzle(a, b) => {
            read.extend([a, b]);
        }
    }
}

fn in_rvalue<'a>(rvalue: &'a Rvalue, read: &mut Vec<&'a Operand>) {
    match rvalue {
        Rvalue::Operand(it)
        | Rvalue::Unary(_, _, it)
        | Rvalue::Cast(_, _, _, it)
        | Rvalue::ChooseBits(_, it)
        | Rvalue::Extract(it, ..)
        | Rvalue::VariantOf(it) => read.push(it),
        Rvalue::Binary(_, _, a, b) => read.extend([a, b]),
        Rvalue::MulAdd(_, it) => read.extend(it),
        Rvalue::Construct(_, _, it) | Rvalue::Intrinsic(_, _, it) => read.extend(it),
        Rvalue::Load(it) | Rvalue::AddressOf(it) | Rvalue::VariantAt(it) => in_place(it, read),
        Rvalue::FunctionPointer(it) => in_callee(it, read),
        Rvalue::SizeFrom(it) | Rvalue::AlignFrom(it) => in_generic(it, read),
        Rvalue::IsSame(left, right) => {
            in_generic(left, read);
            in_generic(right, read);
        }
        Rvalue::SizeOf(_)
        | Rvalue::AlignOf(_)
        | Rvalue::ConstValue(_)
        | Rvalue::TablePointer(_)
        | Rvalue::StaticPointer(_)
        | Rvalue::ThreadLocalPointer(_) => {}
    }
}
