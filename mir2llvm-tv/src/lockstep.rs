//! Goes through MIR's statements and LLVM's blocks at once. Each thing that the rest of the program can see has to happen in both, in the
//! same order: a write, a call, a branch, a return, an atomic.
//!
//! Where ways join, and at the top of each loop, both go on from one state that says no more than each way there. A local that differs
//! is a new unknown then, and so are the bytes of LLVM's `alloca` for it, after a check that both had one value on each way. That is the
//! byte comparison. Pointer slots also carry an origin and the condition under which that origin is valid. Both must hold on every way back.

mod provenance;

use crate::llvm::{
    Instruction, Line, Operand as Llvm, Order as Ordering, Target, Ty as Type_, Update,
};
use crate::module::{Module, Purpose, Symbol, Table, Way};
use crate::rope::{Piece, Provenance, Rope};
use crate::source::{Address, Witness};
use crate::term::{T, mask, signed};
use crate::walk::{
    Here, Key, Live, Mark, Notes, Object, Owner, Part, Private, Reg, State, Step, Stop, Value,
    Walk, failed, intersect_ranges,
};
use rattle_ir::syntax::*;
use rattle_ir::types::{Environment, Id, Type};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::rc::Rc;

/// When a part of a local is set, and to what.
type Sets = Vec<(usize, Rope)>;

/// Resolved MIR callee: either an indirect function pointer with provenance or a direct symbol.
enum TargetCallee {
    Indirect(T, Option<Provenance>),
    Symbol(Symbol),
}

/// What an `exit` can leave or go round.
pub struct Scope {
    is_loop: bool,
    /// LLVM's block for it.
    label: Option<String>,
    /// The ways to its end.
    ways: Vec<State>,
    storages: usize,
    locals: usize,
    /// At the top of a loop, what each way back there has to have again.
    top: Option<Top>,
}

/// The locals that a loop changes, and the objects for them.
struct Top {
    pairs: Vec<(usize, Vec<usize>)>,
    live: Vec<Live>,
    header: provenance::Header,
}

/// Checks a function of LLVM's against one of MIR's.
pub fn check<'p>(
    m: &mut Module<'p>,
    code: &'p crate::llvm::Function,
    path: &str,
    arguments: &[Id],
) -> Step<()> {
    let program = m.types.program;
    let function = program.functions.get(path);
    let function = function.ok_or_else(|| format!("the function {path} isn't in the input"))?;
    let body = function
        .body
        .as_ref()
        .map_err(|it| Stop::Refused(it.clone()))?;
    let environment = m.types.instantiate(&function.generics, arguments, 0)?;
    for (index, it) in environment.iter().enumerate() {
        if let Err(why) = it {
            return Err(format!("the term t{index} has no value: {why}").into());
        }
    }
    m.here = Here {
        function: Some(path.into()),
        numbers: rattle_ir::marks::numbers(body),
        ..Here::default()
    };
    // Each pass that learns finds more pairs that are sure, as the values of those that it knows are the same after they join.
    let mut notes = Notes::default();
    let mut is_learning = true;
    loop {
        let (known, named) = (notes.pairs.len(), m.names.len());
        let slots = notes.pointer_count();
        let mut walk = Walk::new(
            m,
            code,
            environment.clone(),
            function.result,
            is_learning,
            notes,
        )?;
        let mut state = walk.start();
        walk.add_locals(&function.locals)?;
        state.locals = vec![None; function.locals.len()];
        walk.enters(&mut state, function.parameters)?;
        let end = walk.statements(state, body)?;
        if end.is_some() {
            return failed("MIR's function ends without a `return`");
        }
        if !is_learning {
            return Ok(());
        }
        let guesses = walk.finds_pairs()?;
        notes = walk.notes;
        if let Some(why) = notes.missing.take() {
            if m.names.len() == named {
                return Err(Stop::Later(why));
            }
            // It didn't see all that sets each local.
            notes.pairs.clear();
        } else if guesses.is_empty() || notes.pairs.len() == known {
            let before = notes.pairs.len();
            notes.pairs.extend(guesses);
            // A newly paired local or header slot can propagate through copies
            // and enum payloads to other slots. Each extra pass must add a pair,
            // a pointer slot, a carried object, or a guard.
            is_learning = notes.pairs.len() > before || notes.pointer_count() > slots;
        }
        notes.forgets();
    }
}

fn assigned(statements: &[Statement], into: &mut BTreeSet<usize>) {
    for it in statements {
        match it {
            Statement::Assign(local, _)
            | Statement::Bulk(local, ..)
            | Statement::Vector(local, _)
            | Statement::Call(local, ..)
            | Statement::ReadConstant(local, ..) => {
                into.insert(*local);
            }
            Statement::Storage(local, _, body) => {
                into.insert(*local);
                assigned(body, into);
            }
            Statement::WithWitness(opened) => assigned(&opened.body, into),
            Statement::Cond(_, yes, no) => {
                assigned(yes, into);
                assigned(no, into);
            }
            Statement::Switch(_, arms, otherwise) => {
                arms.iter().for_each(|it| assigned(&it.1, into));
                assigned(otherwise, into);
            }
            Statement::Block(body) | Statement::Loop(body) => assigned(body, into),
            Statement::Store(..)
            | Statement::Exit(_)
            | Statement::Return(_)
            | Statement::Abort
            | Statement::Unreachable => {}
        }
    }
}

impl<'m, 'p> Walk<'m, 'p> {
    pub fn new(
        m: &'m mut Module<'p>,
        code: &'p crate::llvm::Function,
        environment: Environment,
        result: Ty,
        is_learning: bool,
        notes: Notes,
    ) -> Step<Walk<'m, 'p>> {
        let result = m.types.resolve(result, &environment)?;
        m.here.code = Some(code);
        m.here.statement = None;
        m.here.at = None;
        Ok(Walk {
            m,
            code,
            is_learning,
            registers: vec![None; code.registers],
            raw: HashSet::new(),
            interval: 0,
            notes,
            loops: Vec::new(),
            environment,
            result,
            types: Vec::new(),
            keys: Vec::new(),
            arms: 0,
            scopes: Vec::new(),
            exclusive: Vec::new(),
            accesses: Vec::new(),
            filling: None,
            lanes: None,
        })
    }

    pub fn add_locals(&mut self, types: &[Ty]) -> Step<()> {
        for &ty in types {
            let ty = self.resolve(ty)?;
            // Rattle aborts where one has no layout.
            self.shape(ty)?;
            self.keys.push((self.arms, self.types.len()));
            self.types.push(ty);
        }
        Ok(())
    }

    /// Gives the parameters their values, and LLVM the registers for them.
    fn enters(&mut self, state: &mut State, count: usize) -> Step<()> {
        let types: Vec<Id> = self.types[..count].to_vec();
        let mut values = Vec::new();
        for (index, ty) in types.iter().enumerate() {
            let value = self.any_value(state, *ty, format!("_{index}"))?;
            values.push((value.clone(), *ty));
            self.set(state, index, value)?;
        }
        self.passes(state, &values, self.result, 0)
    }

    /// Gives LLVM's function its arguments, after the first `before`.
    pub fn passes(
        &mut self,
        state: &mut State,
        values: &[(Value, Id)],
        result: Id,
        before: usize,
    ) -> Step<()> {
        let parameters = &self.code.parameters;
        let mut next = before;
        let mut give = |walk: &mut Self, ty: &Type_, it: Reg| -> Step<()> {
            let own = parameters
                .get(next)
                .ok_or_else(|| Stop::Failed("LLVM's function has fewer parameters".into()))?;
            if own.ty != *ty {
                return failed(format!(
                    "LLVM's parameter {next} is a {:?}, and not a {ty:?}",
                    own.ty
                ));
            }
            if own.noalias {
                let Reg::Pointer(it, _) = it else {
                    return Err("`noalias` on what isn't a pointer of MIR's".into());
                };
                walk.exclusive.push(it);
            }
            walk.registers[own.register] = Some(it);
            next += 1;
            Ok(())
        };
        let form = self.m.form(result)?;
        let registers = form.registers();
        let expected = match registers.as_deref() {
            None | Some([]) => Type_::Void,
            Some([only]) => only.clone(),
            Some(all) => Type_::Struct(all.to_vec()),
        };
        if self.code.result != expected {
            return failed(format!(
                "LLVM's function gives a {:?}, and not a {expected:?}",
                self.code.result
            ));
        }
        if registers.is_none() {
            let index = state.objects.len();
            let shape = form.shape.clone();
            state.objects.push(Object {
                owner: Owner::Result,
                size: shape.size,
                align: shape.align,
                bytes: Rope::hole(shape.size).into(),
                bound: None,
                narrow: None,
            });
            give(self, &Type_::Pointer, Reg::Private(Private::At(index, 0)))?;
        }
        for (value, ty) in values {
            let bytes = self.encode(*ty, value)?;
            let form = self.m.form(*ty)?;
            if form.registers().is_none() {
                let index = state.objects.len();
                state.objects.push(Object {
                    owner: Owner::Argument,
                    size: form.shape.size,
                    align: form.shape.align,
                    bytes: bytes.into(),
                    bound: None,
                    narrow: None,
                });
                give(self, &Type_::Pointer, Reg::Private(Private::At(index, 0)))?;
                continue;
            }
            for (ty, own) in self.in_registers(*ty, &bytes)? {
                let it = self.register_of(&ty, &own)?;
                give(self, &ty, it)?;
            }
        }
        match next == parameters.len() {
            true => Ok(()),
            false => failed("LLVM's function has more parameters"),
        }
    }

    /// What a call has in each register for a value of this type, if it doesn't pass the address.
    fn in_registers(&mut self, ty: Id, bytes: &Rope) -> Step<Vec<(Type_, Rope)>> {
        let form = self.m.form(ty)?;
        let mut all = Vec::new();
        if let Some(leaves) = &form.leaves {
            for leaf in leaves {
                let own = self.part_of(&Part::Leaf(*leaf), bytes)?;
                all.push((leaf.register(), own));
            }
        } else if let Some(words) = &form.words {
            for (at, size, ty) in words {
                let own = bytes.part(&mut self.m.terms, *at, *size)?;
                all.push((ty.clone(), own));
            }
        }
        Ok(all)
    }

    pub fn set(&mut self, state: &mut State, local: usize, value: Value) -> Step<()> {
        if self.is_learning {
            let key = self.keys[local];
            let ty = self.types[local];
            let bytes = self.encode(ty, &value)?.for_pairing(&self.m.terms);
            self.notes.types.insert(key, ty);
            *self.notes.counts.entry(key).or_default() += 1;
            let sets = self.notes.sets.entry(key).or_default();
            if sets.is_empty() {
                self.notes.firsts.push(key);
            }
            match sets.last_mut() {
                Some(last) if last.0 == self.interval => last.1 = bytes,
                _ => sets.push((self.interval, bytes)),
            }
        }
        state.locals[local] = Some(value);
        Ok(())
    }

    // ---- Statements

    /// Goes through a list. `None` if nothing gets to its end.
    pub fn statements(&mut self, state: State, statements: &'p [Statement]) -> Step<Option<State>> {
        let mut state = Some(state);
        let around = self.m.here.statement;
        for it in statements {
            let Some(before) = state else { break };
            self.m.here.statement = self.m.here.numbers.get(&std::ptr::from_ref(it)).copied();
            self.m.here.at = Some(before.at);
            state = match self.statement(before, it) {
                Err(Stop::Dead) => None,
                it => it?,
            };
        }
        // What comes next is of the statement around these.
        self.m.here.statement = around;
        Ok(state)
    }

    fn statement(&mut self, state: State, statement: &'p Statement) -> Step<Option<State>> {
        let mut state = state;
        match statement {
            Statement::Assign(local, rvalue) => {
                let value = match rvalue {
                    Rvalue::Intrinsic(intrinsic, types, operands) => {
                        match self.pure_intrinsic(&mut state, intrinsic, types, operands)? {
                            Some(it) => it,
                            None => self.intrinsic(&mut state, intrinsic, types, operands)?,
                        }
                    }
                    Rvalue::FunctionPointer(callee) => self.function_pointer(&mut state, callee)?,
                    _ => self.rvalue(&mut state, rvalue)?,
                };
                self.set(&mut state, *local, value)?;
            }
            Statement::Store(destination, operand) => {
                let place = self.place(&mut state, destination)?;
                let (bytes, _) = self.operand_bytes(&state, operand)?;
                if self.m.terms.word() == 32 {
                    self.store_valid(&mut state, destination, &bytes)?;
                }
                let shape = self.shape(place.ty)?;
                self.accesses(&mut state, &place, &shape)?;
                self.writes(&mut state, &place, &bytes)?;
            }
            Statement::Bulk(local, bulk, operands) => {
                let it = self.bulk(&mut state, *bulk, operands)?;
                self.set(&mut state, *local, it)?;
            }
            Statement::Vector(local, vector) => {
                let ty = self.types[*local];
                let it = self.vector(&mut state, vector, ty)?;
                self.set(&mut state, *local, it)?;
            }
            Statement::Call(local, callee, operands) => {
                let mut values = Vec::new();
                for it in operands {
                    values.push(self.value(&state, it)?);
                }
                let result = self.types[*local];
                let it = self.call(&mut state, callee, &values, result)?;
                self.set(&mut state, *local, it)?;
            }
            Statement::ReadConstant(local, witness, trait_name, index, _) => {
                let ty = self.types[*local];
                let it = match self.generic(&state, witness)? {
                    Witness::Known(it) => self.read_constant(&mut state, it, trait_name, *index)?,
                    Witness::Table(table, _, part) => {
                        let purpose = Purpose::Constant(*index, ty);
                        let symbol = Symbol::Dispatch(trait_name.clone(), part, purpose);
                        self.calls(&mut state, Err(symbol), Some(table), &[], ty)?
                    }
                };
                self.set(&mut state, *local, it)?;
            }
            Statement::Storage(local, ty, body) => return self.storage(state, *local, *ty, body),
            Statement::WithWitness(opened) => return self.with_witness(state, opened),
            Statement::Cond(condition, yes, no) => {
                let condition = self.word(&state, condition)?;
                let line = self.next(&mut state)?;
                let Instruction::Branch(own, to_yes, to_no) = &line.does else {
                    return self.differs(line, "a branch");
                };
                let own = self.number(&mut state, &Type_::Int(1), own)?;
                self.same(&state, condition, own, &|| {
                    "a branch has another condition".into()
                })?;
                self.interval += 1;
                let opposite = self.m.terms.not(condition);
                let mut ways = Vec::new();
                let mut label = None;
                for (body, to, fact) in [(yes, to_yes, condition), (no, to_no, opposite)] {
                    self.arm(&state, body, to, &[fact], &mut label, &mut ways)?;
                }
                return self.joins(ways, label);
            }
            Statement::Switch(operand, arms, otherwise) => {
                return self.switch(state, operand, arms, otherwise);
            }
            Statement::Block(body) => {
                self.scopes.push(Scope {
                    is_loop: false,
                    label: None,
                    ways: Vec::new(),
                    storages: state.live.len(),
                    locals: state.locals.len(),
                    top: None,
                });
                let end = self.statements(state, body);
                let mut scope = self.scopes.pop().ok_or("a scope ends twice")?;
                if let Some(mut state) = end? {
                    self.jumps(&mut state, &mut scope.label)?;
                    scope.ways.push(state);
                }
                return self.joins(scope.ways, scope.label);
            }
            Statement::Loop(body) => return self.goes_round(state, body),
            Statement::Exit(depth) => {
                let index = self.scopes.len().checked_sub(depth + 1);
                let index = index.ok_or("an exit leaves the function")?;
                let storages = self.scopes[index].storages;
                while state.live.len() > storages {
                    self.ends_storage(&mut state)?;
                }
                let mut label = self.scopes[index].label.take();
                self.jumps(&mut state, &mut label)?;
                state.locals.truncate(self.scopes[index].locals);
                self.scopes[index].label = label;
                if self.scopes[index].is_loop {
                    self.comes_back(&state, index)?;
                } else {
                    self.scopes[index].ways.push(state);
                }
                return Ok(None);
            }
            Statement::Return(operand) => {
                let (bytes, ty) = self.operand_bytes(&state, operand)?;
                self.returns(&mut state, &bytes, ty)?;
                return Ok(None);
            }
            Statement::Abort => {
                self.stops(&mut state, "mir2llvm_abort", "an abort")?;
                return Ok(None);
            }
            // The proof that nothing gets there is for 64 bits alone.
            Statement::Unreachable if self.m.terms.word() == 32 => {
                self.stops(&mut state, "llvm.trap", "`unreachable`")?;
                return Ok(None);
            }
            Statement::Unreachable => return Ok(None),
        }
        Ok(Some(state))
    }

    /// LLVM's next line has to be a call of this, which never returns.
    pub fn stops(&mut self, state: &mut State, by: &str, expected: &str) -> Step<()> {
        let line = self.next(state)?;
        match &line.does {
            Instruction::Call {
                callee: Llvm::Global(name, 0),
                ..
            } if name == by => Ok(()),
            _ => self.differs(line, expected),
        }
    }

    /// Goes past LLVM's tests of a strict operator at 32 bits, each of which is a branch to a block that only traps. MIR has a result just
    /// where `holds`, and nothing that comes after the operator is known yet. So two things are to show:
    ///
    /// - LLVM never traps where MIR has a result: `holds` gives the condition of each test.
    /// - It always does where MIR has none: the conditions give `holds`. What LLVM does up to a test, it does without knowing that.
    pub fn traps_unless(
        &mut self,
        state: &mut State,
        holds: T,
        tests: usize,
        what: &dyn Fn() -> String,
    ) -> Step<()> {
        let mut defined = state.clone();
        let has_result = match self.given(&mut defined, holds) {
            Err(Stop::Dead) => false,
            it => it.map(|()| true)?,
        };
        for _ in 0..tests {
            let line = self.next(state)?;
            let Instruction::Branch(condition, on, trap) = &line.does else {
                break;
            };
            if !self.only_traps(trap) {
                break;
            }
            let condition = self.number(state, &Type_::Int(1), condition)?;
            if has_result {
                defined.at = state.at;
                self.must(&defined, condition, &|| {
                    format!("{} has a result where LLVM traps", what())
                });
            }
            self.interval += 1;
            match self.given(state, condition) {
                // A loop's memory still has what it had on the way in, with which a round may be sure to trap. The rest has to be seen
                // too, or the second pass meets writes that this one didn't note.
                Err(Stop::Dead) if self.is_learning => {}
                it => it?,
            }
            self.goes_to(state, on)?;
        }
        self.must(state, holds, &|| {
            format!("{} has a result where LLVM goes on", what())
        });
        self.given(state, holds)
    }

    /// Whether the block does nothing but trap.
    fn only_traps(&self, label: &str) -> bool {
        let block = self.code.labels.get(label);
        let block = block.and_then(|it| self.code.blocks.get(*it));
        let first = block.and_then(|it| it.first()).map(|it| &it.does);
        matches!(first, Some(Instruction::Call { callee: Llvm::Global(name, 0), .. }) if name == "llvm.trap")
    }

    fn differs<A>(&self, line: &Line, expected: &str) -> Step<A> {
        failed(format!(
            "MIR does {expected} next, and LLVM `{}`",
            line.text
        ))
    }

    // ---- Ways that part and join

    fn arm(
        &mut self,
        state: &State,
        body: &'p [Statement],
        to: &str,
        facts: &[T],
        label: &mut Option<String>,
        ways: &mut Vec<State>,
    ) -> Step<()> {
        let mut within = state.clone();
        for &fact in facts {
            match self.given(&mut within, fact) {
                // Nothing goes there.
                Err(Stop::Dead) => return Ok(()),
                it => it?,
            }
        }
        self.goes_to(&mut within, to)?;
        if let Some(mut state) = self.statements(within, body)? {
            self.jumps(&mut state, label)?;
            ways.push(state);
        }
        // Back to the branch.
        self.m.here.at = Some(state.at);
        Ok(())
    }

    /// Each way to a place goes to one block.
    fn jumps(&mut self, state: &mut State, label: &mut Option<String>) -> Step<()> {
        let line = self.next(state)?;
        let Instruction::Jump(to) = &line.does else {
            return self.differs(line, "a jump");
        };
        match label {
            Some(it) if it != to => return failed(format!("two ways join in {it} and {to}")),
            Some(_) => {}
            None => *label = Some(to.clone()),
        }
        self.interval += 1;
        Ok(())
    }

    /// Goes on from where all of these are.
    fn joins(&mut self, ways: Vec<State>, label: Option<String>) -> Step<Option<State>> {
        let mut ways = ways;
        let Some(label) = label.filter(|_| !ways.is_empty()) else {
            return Ok(None);
        };
        let mut state = match ways.len() {
            1 => ways.swap_remove(0),
            _ => self.merges(&ways)?,
        };
        self.goes_to(&mut state, &label)?;
        Ok(Some(state))
    }

    fn merges(&mut self, ways: &[State]) -> Step<State> {
        let mut state = ways[0].clone();
        let rest = &ways[1..];
        if rest.iter().any(|it| it.live != state.live) {
            return failed("two ways join with other memory");
        }
        let count = state.objects.len();
        if rest.iter().any(|it| it.objects.len() != count) {
            return Err("an `alloca` that only one of two ways has".into());
        }
        state
            .facts
            .retain(|it| rest.iter().all(|way| way.known.contains(it)));
        state.known = Rc::new(state.facts.iter().copied().collect());
        if rest.iter().any(|it| !Rc::ptr_eq(&it.marks, &state.marks)) {
            let is_everywhere = |it: &Mark| rest.iter().all(|way| way.marks.contains(it));
            state.marks = Rc::new(state.marks.iter().copied().filter(is_everywhere).collect());
        }
        if rest.iter().any(|it| it.space != state.space) {
            state.space = self.m.terms.space();
        }
        state
            .regions
            .retain(|it| rest.iter().all(|way| way.regions.contains(it)));
        state.exposed_origins.retain(|address, origin| {
            rest.iter()
                .all(|way| way.exposed_origins.get(address) == Some(origin))
        });
        state.mir_exposed_origins.retain(|address, origin| {
            rest.iter()
                .all(|way| way.mir_exposed_origins.get(address) == Some(origin))
        });
        if self.is_learning {
            // A header value can reach a read after exiting its loop.
            // Intersect overwritten ranges only over paths that visited that header.
            for way in rest {
                for (label, writes) in &way.overwritten {
                    state
                        .overwritten
                        .entry(label.clone())
                        .and_modify(|own| {
                            own.retain(|index, ranges| {
                                let Some(other) = writes.get(index) else {
                                    return false;
                                };
                                *ranges = intersect_ranges(ranges, other);
                                !ranges.is_empty()
                            });
                        })
                        .or_insert_with(|| writes.clone());
                }
            }
        }
        state.idle.clear();
        // An object that a way bound to memory that is gone is unbound again.
        for index in 0..state.objects.len() {
            let bound = state.objects[index].bound;
            if rest.iter().any(|it| it.objects[index].bound != bound) {
                state.objects[index].bound = None;
            }
        }
        let varies = |index: &usize| {
            let own = &ways[0].objects[*index].bytes;
            rest.iter().any(|it| {
                !Rc::ptr_eq(&it.objects[*index].bytes, own) && it.objects[*index].bytes != *own
            })
        };
        let mut objects: HashSet<usize> = (0..state.objects.len()).filter(varies).collect();
        let varies = |index: &usize| {
            rest.iter()
                .any(|it| it.locals[*index] != ways[0].locals[*index])
        };
        let locals: BTreeSet<usize> = (0..state.locals.len()).filter(varies).collect();
        let pairs = self.renews(&mut state, ways, &locals, &objects)?;
        objects.extend(pairs.iter().flat_map(|(_, pair)| pair));
        self.join_pointers(&mut state, ways, &objects, &locals, &pairs)?;
        Ok(state)
    }

    /// Makes these locals and objects unknown, where those of one local stay the same if they are on each way.
    fn renews(
        &mut self,
        state: &mut State,
        ways: &[State],
        locals: &BTreeSet<usize>,
        objects: &HashSet<usize>,
    ) -> Step<Vec<(usize, Vec<usize>)>> {
        let mut left = objects.clone();
        let mut pairs = Vec::new();
        for local in 0..state.locals.len() {
            let pair = self.notes.pairs.get(&self.keys[local]).cloned();
            let pair = pair.unwrap_or_default();
            let is_changed = locals.contains(&local) || pair.iter().any(|it| objects.contains(it));
            if !is_changed
                || ways.iter().all(|it| it.locals[local].is_none()) && !locals.contains(&local)
            {
                continue;
            }
            let value = match self.any_value(
                state,
                self.types[local],
                format!("_{local} where ways join"),
            ) {
                // It has no value on any way.
                Err(Stop::Dead) => {
                    state.locals[local] = None;
                    continue;
                }
                it => it?,
            };
            if !pair.is_empty() {
                for way in ways {
                    self.is_paired(way, local, &pair)?;
                }
                let bytes = self.encode(self.types[local], &value)?;
                let parts = self.parts_of(self.types[local])?;
                for (part, &index) in parts.iter().zip(&pair) {
                    let bytes = self.part_of(part, &bytes)?;
                    let own = &mut state.objects[index];
                    let mut whole = Rope::hole(own.size);
                    whole.write(&mut self.m.terms, 0, &bytes)?;
                    own.bytes = whole.into();
                    left.remove(&index);
                }
                pairs.push((local, pair));
            }
            state.locals[local] = Some(value);
        }
        for index in left {
            let space = self.m.terms.space();
            let start = self.m.terms.zero();
            let own = &mut state.objects[index];
            own.bytes = match own.narrow {
                None => Rope::slice(space, start, 0, own.size),
                Some(bits) => {
                    let any = self.m.terms.variable(bits);
                    // A way may not have written it.
                    self.raw.insert(any);
                    let mut whole = Rope::default();
                    whole.push(own.size, Piece::Narrow(any));
                    whole
                }
            }
            .into();
        }
        Ok(pairs)
    }

    /// Checks that LLVM's objects have a local's value on this way.
    fn is_paired(&mut self, way: &State, local: usize, pair: &[usize]) -> Step<()> {
        let Some(value) = way.locals[local].clone() else {
            // Nothing may read it.
            return Ok(());
        };
        let ty = self.types[local];
        let bytes = self.encode(ty, &value)?;
        for (part, &index) in self.parts_of(ty)?.iter().zip(pair) {
            let own = self.part_of(part, &bytes)?;
            let other = way.objects[index]
                .bytes
                .part(&mut self.m.terms, 0, part.bytes())?;
            self.same_bytes(way, &own, &other, &|| format!("LLVM's memory for _{local}"))?;
        }
        Ok(())
    }

    // ---- Loops

    fn goes_round(&mut self, state: State, body: &'p [Statement]) -> Step<Option<State>> {
        if !self.exclusive.is_empty() {
            // One round would have to be compared with every other.
            return Err("`noalias` in a function with a loop".into());
        }
        let mut state = state;
        let mut label = None;
        self.jumps(&mut state, &mut label)?;
        let label = label.ok_or("a loop has no block")?;
        let entry = state.clone();
        let mut changed = BTreeSet::new();
        assigned(body, &mut changed);
        changed.retain(|it| *it < state.locals.len());
        let written = self.notes.loops.entry(label.clone()).or_default().clone();
        if self.is_learning {
            state.overwritten.insert(label.clone(), HashMap::new());
        }
        self.loops.push(label.clone());
        let mut objects = written
            .objects
            .iter()
            .copied()
            .filter(|it| *it < state.objects.len())
            .collect();
        // Each time round has other memory, and MIR touches it anew.
        state.space = self.m.terms.space();
        state.regions.clear();
        state.idle.clear();
        for it in &mut state.objects {
            if !state.live.iter().any(|live| Some(live.address) == it.bound) {
                it.bound = None;
            }
        }
        let pairs = self.renews(&mut state, std::slice::from_ref(&entry), &changed, &objects)?;
        objects.extend(pairs.iter().flat_map(|(_, pair)| pair));
        let header = self.loop_pointers(&mut state, &entry, objects, &written, &pairs)?;
        self.goes_to(&mut state, &label)?;
        self.scopes.push(Scope {
            is_loop: true,
            label: Some(label.clone()),
            ways: Vec::new(),
            storages: state.live.len(),
            locals: state.locals.len(),
            top: Some(Top {
                header,
                pairs,
                live: state.live.clone(),
            }),
        });
        if let Some(mut state) = self.statements(state, body)? {
            self.jumps(&mut state, &mut Some(label.clone()))?;
            self.comes_back(&state, self.scopes.len() - 1)?;
        }
        self.scopes.pop();
        self.loops.pop().ok_or("a loop ends twice")?;
        // Only an `exit` of a block around it goes on.
        Ok(None)
    }

    fn comes_back(&mut self, state: &State, scope: usize) -> Step<()> {
        let Some(top) = &self.scopes[scope].top else {
            return Err("a loop has no top".into());
        };
        if state.live != top.live {
            return failed("a loop goes round with other memory");
        }
        if self.is_learning {
            // Only writes reaching this header affect its invariant. An
            // assignment on a return path cannot weaken another iteration.
            let label = self.scopes[scope]
                .label
                .as_ref()
                .ok_or("a loop has no block")?;
            let written = self
                .notes
                .loops
                .get_mut(label)
                .ok_or("a loop has no record")?;
            for &index in &written.objects {
                let Some(object) = state.objects.get(index) else {
                    continue;
                };
                for (at, len, _, p) in object.bytes.pointers() {
                    written.pointers.insert((index, at, len));
                    if p.is_none_or(|p| !self.m.terms.is_true(p.valid)) {
                        written.nullable.insert((index, at, len));
                    }
                }
            }
        }
        let pairs = top.pairs.clone();
        self.check_pointers(state, &top.header.clone(), "on the way back")?;
        for (local, pair) in pairs {
            self.is_paired(state, local, &pair)?;
        }
        Ok(())
    }

    // ---- What the first pass learns

    /// Finds the `alloca`s of each local, by when each is written. It notes those whose values are the same, and gives the rest.
    pub fn finds_pairs(&mut self) -> Step<HashMap<Key, Vec<usize>>> {
        let count = self.code.blocks.first().map_or(0, |it| {
            it.iter()
                .filter(|it| matches!(it.does, Instruction::Alloca(..)))
                .count()
        });
        let is_alloca = |line: &&Line| matches!(line.does, Instruction::Alloca(..));
        let sizes: Vec<u64> = self
            .code
            .blocks
            .iter()
            .flatten()
            .filter(is_alloca)
            .map(|it| match it.does {
                Instruction::Alloca(size, ..) => size,
                _ => 0,
            })
            .collect();
        // Arguments and results come before them.
        let first = self
            .code
            .parameters
            .iter()
            .filter(|it| {
                self.registers[it.register]
                    .as_ref()
                    .is_some_and(|it| matches!(it, Reg::Private(_)))
            })
            .count();
        let order = std::mem::take(&mut self.notes.order);
        let is_own = |index: &usize| *index >= first && *index < first + count;
        let mut by_times: HashMap<(u64, usize), Vec<usize>> = HashMap::new();
        for index in order.into_iter().filter(is_own) {
            let own = &self.notes.writes[&index];
            for (time, _) in own {
                by_times
                    .entry((sizes[index - first], *time))
                    .or_default()
                    .push(index);
            }
        }
        let mut taken: HashSet<usize> = self.notes.pairs.values().flatten().copied().collect();
        let mut guesses = HashMap::new();
        // In the order in which they are first set, as LLVM's are. Where two have the same values at the same times, only that says whose
        // each `alloca` is.
        let keys = std::mem::take(&mut self.notes.firsts);
        // First those whose values are the same, and then whatever is written at the same times. A local that is set once mostly has no
        // memory, so those that have several values choose before it.
        for (is_sure, is_often) in [(true, true), (true, false), (false, true), (false, false)] {
            // By when they are first set, the values of the locals before this one whose `alloca`s aren't sure.
            let mut open: HashMap<usize, Vec<Sets>> = HashMap::new();
            for key in &keys {
                let is_done = self.notes.pairs.contains_key(key) || guesses.contains_key(key);
                if is_done || (self.notes.counts[key] > 1) != is_often {
                    continue;
                }
                let parts = self.sets_of(*key)?;
                // One of those has the same values, and its `alloca` comes first. So this one waits until that is sure, or guesses after it.
                let is_open = |it: &Sets| open.get(&it[0].0).is_some_and(|all| all.contains(it));
                let waits = is_sure && is_often && parts.iter().any(|it| is_open(&it.1));
                let pair = match waits {
                    true => None,
                    false => self.finds_pair(&parts, &by_times, &taken, is_sure),
                };
                if pair.is_none() && is_sure && is_often {
                    for (_, own) in parts {
                        open.entry(own[0].0).or_default().push(own);
                    }
                    continue;
                }
                if let Some(pair) = pair {
                    taken.extend(pair.iter().copied());
                    let into = if is_sure {
                        &mut self.notes.pairs
                    } else {
                        &mut guesses
                    };
                    into.insert(*key, pair);
                }
            }
        }
        // What is written to both at once is equal, whatever its names are.
        let all: Vec<_> = self.notes.pairs.iter().chain(&guesses).collect();
        let all: Vec<_> = all.into_iter().map(|it| (*it.0, it.1.clone())).collect();
        for (key, pair) in all {
            let parts = self.parts_of(self.notes.types[&key])?;
            for (part, index) in parts.iter().zip(pair) {
                for (time, bytes) in self.notes.sets[&key].clone() {
                    let own = self.part_of(part, &bytes)?;
                    let other = self.notes.writes[&index]
                        .iter()
                        .find(|it| it.0 == time)
                        .cloned();
                    if let Some((_, other)) = other {
                        let other = other.part(&mut self.m.terms, 0, part.bytes())?;
                        self.learns(&own, &other)?;
                    }
                }
            }
        }
        Ok(guesses)
    }

    /// Finds names in what should be the same bytes.
    fn learns(&mut self, mir: &Rope, llvm: &Rope) -> Step<()> {
        let state = self.start();
        match self.same_bytes(&state, mir, llvm, &String::new) {
            // Only the second pass checks.
            Ok(()) | Err(Stop::Refused(_) | Stop::Failed(_)) => Ok(()),
            Err(it) => Err(it),
        }
    }

    /// The size of each part of a local, with when it is set and to what.
    fn sets_of(&mut self, key: Key) -> Step<Vec<(u64, Sets)>> {
        let sets = self.notes.sets[&key].clone();
        let mut all = Vec::new();
        for part in &self.parts_of(self.notes.types[&key])? {
            let mut own = Vec::new();
            for (time, bytes) in &sets {
                own.push((*time, self.part_of(part, bytes)?));
            }
            all.push((part.bytes(), own));
        }
        Ok(all)
    }

    fn finds_pair(
        &self,
        parts: &[(u64, Sets)],
        by_times: &HashMap<(u64, usize), Vec<usize>>,
        taken: &HashSet<usize>,
        is_sure: bool,
    ) -> Option<Vec<usize>> {
        let mut pair = Vec::new();
        for (size, own) in parts {
            // LLVM may leave out a write of nothing.
            let sure = own.iter().find(|it| !it.1.is_hole())?;
            let candidates = by_times.get(&(*size, sure.0));
            let mut best: Option<(usize, usize)> = None;
            for &index in candidates.into_iter().flatten() {
                if taken.contains(&index) || pair.contains(&index) {
                    continue;
                }
                let writes = &self.notes.writes[&index];
                let has = |time: usize| writes.iter().any(|it| it.0 == time);
                let is_like = own.iter().all(|it| it.1.is_hole() || has(it.0))
                    && writes.iter().all(|it| own.iter().any(|own| own.0 == it.0));
                if !is_like {
                    continue;
                }
                let is_same = |it: &&(usize, Rope)| own.iter().any(|own| own == *it);
                let score = writes.iter().filter(is_same).count();
                if (score > 0 || !is_sure) && best.is_none_or(|it| score > it.0) {
                    best = Some((score, index));
                }
            }
            pair.push(best?.1);
        }
        (!pair.is_empty()).then_some(pair)
    }

    // ---- Switches

    fn switch(
        &mut self,
        state: State,
        operand: &Operand,
        arms: &'p [(Vec<u128>, Vec<Statement>)],
        otherwise: &'p [Statement],
    ) -> Step<Option<State>> {
        let mut state = state;
        let (value, own_ty) = self.one(&state, operand, None)?;
        // LLVM has a `bool` as a byte here.
        let value = match self.m.terms.width(value) {
            1 => self.m.terms.zero_extend(value, 8),
            _ => value,
        };
        let width = self.m.terms.width(value);
        let line = self.next(&mut state)?;
        let Instruction::Switch((ty, own), other, cases) = &line.does else {
            return self.differs(line, "a switch");
        };
        let own = self.number(&mut state, ty, own)?;
        self.same(&state, value, own, &|| {
            "a switch is on another number".into()
        })?;
        self.interval += 1;
        let limit = crate::term::mask(width);
        let mut left: HashMap<u128, &String> = HashMap::new();
        for (key, to) in cases {
            if left.insert(key & limit, to).is_some() {
                return failed("a switch has two cases of one number");
            }
        }
        let (mut ways, mut label) = (Vec::new(), None);
        let mut rest = Vec::new();
        for (keys, body) in arms {
            // One that the type can't have is never there, but what only 64 bits of a word hold is refused.
            let mut own = Vec::new();
            for &key in keys {
                match self.m.types.get(own_ty) {
                    Type::Usize | Type::Isize => own.push(self.m.narrow(key, own_ty)?),
                    _ if key <= limit => own.push(key),
                    _ => {}
                }
            }
            let mut target: Option<&String> = None;
            let mut any = self.m.terms.bit(false);
            for key in own {
                let to = left.remove(&key);
                let to =
                    to.ok_or_else(|| Stop::Failed(format!("LLVM's switch has no case for {key}")))?;
                if target.is_some_and(|it| it != to) {
                    return failed("one arm of a switch is two blocks");
                }
                target = Some(to);
                let key = self.m.terms.constant(key, width);
                let is_it = self.m.terms.equal(value, key);
                any = self.m.terms.or(any, is_it);
                rest.push(self.m.terms.not(is_it));
            }
            if let Some(to) = target {
                self.arm(&state, body, to, &[any], &mut label, &mut ways)?;
            }
        }
        if !left.is_empty() {
            return failed("LLVM's switch has a case that MIR doesn't have");
        }
        self.arm(&state, otherwise, other, &rest, &mut label, &mut ways)?;
        self.joins(ways, label)
    }

    /// LLVM tells the tables apart by their numbers, and has the body once for each.
    fn with_witness(&mut self, state: State, opened: &'p Opened) -> Step<Option<State>> {
        let mut state = state;
        let (table, table_prov) = self.pointer(&state, &opened.table)?;
        let number = self.table_field(&mut state, table, table_prov, 0, 4)?;
        let line = self.next(&mut state)?;
        let Instruction::Switch((ty, own), other, cases) = &line.does else {
            return self.differs(line, "a switch on a table");
        };
        let own = self.number(&mut state, ty, own)?;
        self.same(&state, number, own, &|| {
            "a switch is on another number than a table's".into()
        })?;
        self.interval += 1;
        self.is_abort(&state, other)?;
        let (terms, locals) = (self.environment.len(), self.types.len());
        if opened.witness != terms || !opened.variables.1.is_empty() && opened.variables.0 != locals
        {
            return Err("a witness's numbers aren't the next ones".into());
        }
        let (mut ways, mut label) = (Vec::new(), None);
        for (key, to) in cases {
            self.arms += 1;
            let witness = match self.witness_of(*key, &opened.trait_name, None) {
                // This function may be the one that names the table, further on.
                Err(Stop::Later(why)) if self.is_learning => {
                    self.notes.missing = Some(why);
                    continue;
                }
                it => it?,
            };
            self.environment.push(Ok(witness));
            self.m
                .types
                .add_terms(&opened.terms, &mut self.environment, 0);
            if let Some(Err(why)) = self.environment.iter().find(|it| it.is_err()) {
                return Err(format!("a term has no value: {why}").into());
            }
            self.add_locals(&opened.variables.1)?;
            let mut within = state.clone();
            within.locals.resize(self.types.len(), None);
            let key = self.m.terms.constant(*key, 32);
            let is_it = self.m.terms.equal(number, key);
            let before = ways.len();
            self.arm(&within, &opened.body, to, &[is_it], &mut label, &mut ways)?;
            for it in &mut ways[before..] {
                it.locals.truncate(locals);
            }
            self.environment.truncate(terms);
            self.types.truncate(locals);
            self.keys.truncate(locals);
        }
        self.m.opens(Table {
            trait_name: opened.trait_name.clone(),
            part: None,
            numbers: cases.iter().map(|it| it.0).collect(),
            way: Way::Opened(opened, self.environment.clone()),
        });
        self.joins(ways, label)
    }

    /// The witness of this trait in the table with this number.
    pub fn witness_of(&mut self, number: u128, trait_name: &str, part: Option<usize>) -> Step<Id> {
        let table = self.m.tables.get(&number).copied();
        let table =
            table.ok_or_else(|| Stop::Later(format!("nothing names the table {number}")))?;
        let witness = match part {
            None => table,
            Some(index) => self.m.types.part(table, index, 0)?,
        };
        match self.m.types.trait_of(witness)? == trait_name {
            true => Ok(witness),
            false => failed(format!(
                "the table {number} is of another trait than {trait_name}"
            )),
        }
    }

    /// Whether the block only aborts.
    pub fn is_abort(&mut self, state: &State, label: &str) -> Step<()> {
        let mut within = state.clone();
        self.goes_to(&mut within, label)?;
        self.stops(&mut within, "mir2llvm_abort", "an abort")?;
        self.m.here.at = Some(state.at);
        Ok(())
    }

    // ---- Memory

    fn storage(
        &mut self,
        state: State,
        local: usize,
        ty: Ty,
        body: &'p [Statement],
    ) -> Step<Option<State>> {
        let mut state = state;
        let ty = self.resolve(ty)?;
        let shape = self.shape(ty)?;
        let line = self.next(&mut state)?;
        let object = self.lifetime(&mut state, line, "llvm.lifetime.start.p0")?;
        let Some(index) = object else {
            return self.differs(line, "the start of a storage");
        };
        if state.live.iter().any(|it| it.object == index) {
            return failed("an `alloca` has two values at once");
        }
        let own = &state.objects[index];
        if own.owner != Owner::Own
            || own.size < shape.size
            || !own.align.is_multiple_of(shape.align)
        {
            return failed("an `alloca` is smaller than its value, or less aligned");
        }
        let address = self.m.terms.any_word();
        state.objects[index].bound = Some(address);
        state.live.push(Live {
            object: index,
            address,
            size: shape.size,
        });
        state.at.1 += 1;
        self.interval += 1;
        self.given_aligned(&mut state, address, shape.align)?;
        self.given_not_zero(&mut state, address)?;
        self.given_in_space(&mut state, address, shape.size)?;
        let prov = Some(Provenance::new(&mut self.m.terms, address));
        self.set(&mut state, local, Value::Pointer(address, prov))?;
        let Some(mut state) = self.statements(state, body)? else {
            return Ok(None);
        };
        self.ends_storage(&mut state)?;
        Ok(Some(state))
    }

    /// `allocate` of Rattle's `logic/semantics/memory` only places a block where `address + size < 2^W`. So not even its end is 0, and
    /// neither is an address inside it. For no bytes it says nothing.
    fn given_in_space(&mut self, state: &mut State, address: T, size: u64) -> Step<()> {
        let word = self.m.terms.word();
        let Some(last) = mask(word).checked_sub(size.into()) else {
            return Err(format!("a storage of {size} bytes, which no address has room for").into());
        };
        let last = self.m.terms.constant(last, word);
        let fact = self.m.terms.at_most(false, address, last);
        self.given(state, fact)
    }

    /// The object whose storage this starts or ends.
    fn lifetime(&mut self, state: &mut State, line: &Line, expected: &str) -> Step<Option<usize>> {
        let Instruction::Call {
            callee: Llvm::Global(name, 0),
            arguments,
            ..
        } = &line.does
        else {
            return Ok(None);
        };
        if name != expected {
            return Ok(None);
        }
        let Llvm::Register(it) = arguments[0].value.1 else {
            return Ok(None);
        };
        // As it is, and not as the address that MIR has for it.
        Ok(match &self.registers[it] {
            Some(Reg::Private(Private::At(index, 0))) if *index < state.objects.len() => {
                Some(*index)
            }
            _ => None,
        })
    }

    fn ends_storage(&mut self, state: &mut State) -> Step<()> {
        let line = self.next(state)?;
        let object = self.lifetime(state, line, "llvm.lifetime.end.p0")?;
        let live = state.live.pop().ok_or("a storage ends twice")?;
        if object != Some(live.object) {
            return self.differs(line, "the end of a storage");
        }
        state.at.1 += 1;
        state.regions.clear();
        // Its bytes are gone.
        self.changes(state);
        Ok(())
    }

    fn writes(&mut self, state: &mut State, place: &Address, bytes: &Rope) -> Step<()> {
        let size = bytes.len();
        if size == 0 {
            return Ok(());
        }
        if bytes.is_hole() {
            state.idle.push((place.pointer, size));
            return Ok(());
        }
        // Which bytes have no value yet, and need one.
        let mut left: Vec<(u64, u64)> = Vec::new();
        let mut at = 0;
        for (len, piece) in bytes.pieces() {
            if *piece != Piece::Hole {
                left.push((at, at + len));
            }
            at += len;
        }
        while !left.is_empty() {
            let line = self.next(state)?;
            let write = self.write(state, line)?;
            let len = write.bytes.len();
            let offset = self.m.terms.sub(write.to, place.pointer);
            let offset = match self.m.terms.known(offset) {
                Some(it) => it as u64,
                None => {
                    self.same(state, place.pointer, write.to, &|| {
                        "a write is to another address".into()
                    })?;
                    0
                }
            };
            let end = offset.checked_add(len).filter(|it| *it <= size);
            let Some(end) = end else {
                return failed(format!(
                    "LLVM writes {len} bytes at {} of a value of {size}",
                    signed(offset.into(), self.m.terms.word())
                ));
            };
            let own = bytes.part(&mut self.m.terms, offset, len)?;
            self.same_bytes(state, &own, &write.bytes, &|| {
                format!("a value that `{}` writes", line.text)
            })?;
            state.is_writing = true;
            state.at.1 += 1;
            let mut rest = Vec::new();
            for (from, to) in left {
                rest.extend([(from, to.min(offset)), (from.max(end), to)]);
            }
            rest.retain(|it| it.0 < it.1);
            left = rest;
        }
        state.is_writing = false;
        self.changes(state);
        Ok(())
    }

    fn bulk(&mut self, state: &mut State, bulk: Bulk, operands: &[Operand]) -> Step<Value> {
        let [first, second, size] = operands else {
            return Err("a bulk operation without three operands".into());
        };
        let (first, first_prov) = self.pointer(state, first)?;
        let (second, second_prov) = if bulk == Bulk::Fill {
            (self.word(state, second)?, None)
        } else {
            let (addr, prov) = self.pointer(state, second)?;
            (addr, Some(prov))
        };
        let size = self.word(state, size)?;
        if !self.exclusive.is_empty() {
            let never = self.m.terms.bit(false);
            self.must(state, never, &|| {
                "`noalias` in a function that copies or compares".into()
            });
        }
        let mut touched = vec![(first, first_prov)];
        if let Some(prov) = second_prov {
            touched.push((second, prov));
        }
        for (address, provenance) in touched {
            let region = crate::walk::Region {
                space: None,
                address,
                provenance,
                size,
            };
            if !state.regions.contains(&region) {
                state.regions.push(region);
            }
        }
        let expected = match bulk {
            Bulk::Compare => {
                // It loads both runs, and no block of Rattle's is at null.
                let zero = self.m.terms.zero();
                let is_empty = self.m.terms.equal(size, zero);
                for address in [first, second] {
                    let is_null = self.m.terms.equal(address, zero);
                    let is_some = self.m.terms.not(is_null);
                    let fact = self.m.terms.or(is_empty, is_some);
                    self.given(state, fact)?;
                }
                let space = self.m.in_space(state.space);
                let all = vec![space, first, second, size];
                let it = self
                    .m
                    .terms
                    .intern(crate::term::Node::Unknown("memcmp", all), 32);
                let zero = self.m.terms.constant(0, 32);
                return Ok(Value::Scalar(self.m.terms.three_way(true, it, zero)));
            }
            Bulk::Copy => ["llvm.memmove.p0.p0", "llvm.memmove.p0.p0"],
            // Its two runs are apart, so either will do.
            Bulk::CopyNonoverlapping => ["llvm.memcpy.p0.p0", "llvm.memmove.p0.p0"],
            Bulk::Fill => ["llvm.memset.p0", "llvm.memset.p0"],
        };
        let line = self.next(state)?;
        let Instruction::Call {
            callee: Llvm::Global(name, 0),
            arguments,
            ..
        } = &line.does
        else {
            return self.differs(line, "a bulk operation");
        };
        if !expected.iter().any(|it| self.writer(it) == *name)
            || arguments.iter().any(|it| it.align != 1)
        {
            return self.differs(line, "a bulk operation");
        }
        let expected_args = [
            (first, Some(first_prov)),
            (second, second_prov),
            (size, None),
        ];
        for ((own, own_prov), it) in expected_args.into_iter().zip(arguments) {
            let it = if it.value.0 == Type_::Pointer {
                self.run_pointer(state, it, size, own_prov)?
            } else {
                self.number(state, &it.value.0, &it.value.1)?
            };
            self.same(state, own, it, &|| format!("an operand of `{}`", line.text))?;
        }
        state.at.1 += 1;
        self.changes(state);
        Ok(Value::Bytes(Rope::new()))
    }

    // ---- Calls

    /// The function that a call runs, or the one that finds it by a table, and that table.
    fn callee(
        &mut self,
        state: &State,
        callee: &Callee,
        purpose: impl FnOnce(usize, Vec<Id>) -> Purpose,
    ) -> Step<(TargetCallee, Option<T>)> {
        Ok(match callee {
            Callee::Indirect(it, _) => {
                let (addr, prov) = self.pointer(state, it)?;
                (TargetCallee::Indirect(addr, prov), None)
            }
            Callee::Function(path, arguments, _) => {
                let arguments = self.known(arguments)?;
                (
                    TargetCallee::Symbol(Symbol::Function(path.clone(), arguments)),
                    None,
                )
            }
            Callee::Method(witness, trait_name, index, more, _) => {
                let more = self.known(more)?;
                match self.generic(state, witness)? {
                    Witness::Known(it) => {
                        let (path, arguments) =
                            self.m.types.method(it, trait_name, *index, &more)?;
                        (
                            TargetCallee::Symbol(Symbol::Function(path, arguments)),
                            None,
                        )
                    }
                    Witness::Table(table, _, part) => {
                        let symbol =
                            Symbol::Dispatch(trait_name.clone(), part, purpose(*index, more));
                        (TargetCallee::Symbol(symbol), Some(table))
                    }
                }
            }
        })
    }

    fn call(
        &mut self,
        state: &mut State,
        callee: &Callee,
        values: &[(Value, Id)],
        result: Id,
    ) -> Step<Value> {
        let types: Vec<Id> = values.iter().map(|it| it.1).collect();
        let purpose = |index, more| Purpose::Call(index, more, types, result);
        let (callee, table) = self.callee(state, callee, purpose)?;
        let callee = match callee {
            TargetCallee::Indirect(it, _) => Ok(it),
            TargetCallee::Symbol(symbol) => Err(symbol),
        };
        self.calls(state, callee, table, values, result)
    }

    fn function_pointer(&mut self, state: &mut State, callee: &Callee) -> Step<Value> {
        let (callee, table) = self.callee(state, callee, Purpose::Pointer)?;
        Ok(match (callee, table) {
            (TargetCallee::Indirect(it, prov), _) => Value::Pointer(it, prov),
            (TargetCallee::Symbol(symbol), None) => {
                self.m.points_to(&symbol);
                let it = self.symbol(symbol);
                let prov = Some(Provenance::new(&mut self.m.terms, it));
                Value::Pointer(it, prov)
            }
            (TargetCallee::Symbol(symbol), Some(table)) => {
                let pointer = self.m.types.intern(Type::RawPointer);
                self.calls(state, Err(symbol), Some(table), &[], pointer)?
            }
        })
    }

    /// LLVM's next call has to be of this, with these arguments. Both then go on with one unknown result, which holds as each function
    /// that a call can reach is checked too.
    pub fn calls(
        &mut self,
        state: &mut State,
        callee: Result<T, Symbol>,
        table: Option<T>,
        values: &[(Value, Id)],
        result: Id,
    ) -> Step<Value> {
        let types: Vec<Id> = values.iter().map(|it| it.1).collect();
        match &callee {
            Err(Symbol::Function(path, arguments)) => {
                self.m.takes(path, arguments, &types, result)?;
            }
            Err(_) => {}
            // Which functions that can be, the module checks once it has them all.
            Ok(_) => self.m.calls_pointer(types, result),
        }
        let line = self.next(state)?;
        let Instruction::Call {
            is_fast: true,
            result: ty,
            callee: own,
            arguments,
            ..
        } = &line.does
        else {
            return self.differs(line, "a call");
        };
        match (callee, own) {
            (Err(symbol), Llvm::Global(name, 0)) => self.m.bind(&symbol, name)?,
            (Err(symbol), _) => {
                let own = self.number(state, &Type_::Pointer, own)?;
                let it = self.symbol(symbol);
                self.same(state, it, own, &|| "a call of another function".into())?;
            }
            (Ok(it), _) => {
                let own = self.number(state, &Type_::Pointer, own)?;
                self.same(state, it, own, &|| "a call of another function".into())?;
            }
        }
        let mut left = arguments.iter();
        let mut take = |ty: &Type_| match left.next() {
            Some(it) if it.value.0 == *ty => Ok(it),
            _ => failed(format!("an argument of `{}` has another type", line.text)),
        };
        if let Some(table) = table {
            let it = take(&Type_::Pointer)?;
            let it = self.number(state, &Type_::Pointer, &it.value.1)?;
            self.same(state, table, it, &|| "a call by another table".into())?;
        }
        let form = self.m.form(result)?;
        let registers = form.registers();
        let mut room = None;
        if registers.is_none() {
            let it = take(&Type_::Pointer)?;
            let Reg::Private(it) = self.operand(state, &Type_::Pointer, &it.value.1)? else {
                return failed("a call's result goes to memory that MIR has");
            };
            room = Some(it);
        }
        for (index, (value, ty)) in values.iter().enumerate() {
            let bytes = self.encode(*ty, value)?;
            let why = || format!("the argument {index} of `{}`", line.text);
            if self.m.form(*ty)?.registers().is_none() {
                let it = take(&Type_::Pointer)?;
                let shape = self.shape(*ty)?;
                let Reg::Private(it) = self.operand(state, &Type_::Pointer, &it.value.1)? else {
                    return failed("a call passes the address of memory that MIR has");
                };
                if room.as_ref().is_some_and(|room| touches(room, &it)) {
                    return failed("a call reads an argument where its result goes");
                }
                let own = self.read_private(state, &it, shape.size, shape.align)?;
                self.same_bytes(state, &bytes, &own, &why)?;
                continue;
            }
            for (ty, own) in self.in_registers(*ty, &bytes)? {
                let it = take(&ty)?;
                let it = self.operand(state, &ty, &it.value.1)?;
                let it = self.bytes_of(&ty, &it)?;
                self.same_bytes(state, &own, &it, &why)?;
            }
        }
        if left.next().is_some() {
            return failed(format!("`{}` has more arguments", line.text));
        }
        if !self.exclusive.is_empty() {
            let never = self.m.terms.bit(false);
            self.must(state, never, &|| {
                "`noalias` in a function that calls another".into()
            });
        }
        state.regions.clear();
        self.changes(state);
        let value = self.any_value(state, result, "the result of a call".into())?;
        let bytes = self.encode(result, &value)?;
        if let Some(room) = room {
            // The callee may write anything between the parts of a value, and that is all of it.
            self.write_private(state, &room, bytes, form.shape.align)?;
            if *ty != Type_::Void {
                return failed("a call gives a large result in a register");
            }
        } else {
            let mut all = Vec::new();
            let mut types = Vec::new();
            for (ty, own) in self.in_registers(result, &bytes)? {
                all.push(self.register_of(&ty, &own)?);
                types.push(ty);
            }
            let expected = match &types[..] {
                [] => Type_::Void,
                [only] => only.clone(),
                _ => Type_::Struct(types.clone()),
            };
            if *ty != expected {
                return failed(format!("`{}` gives a {expected:?}", line.text));
            }
            if let Some(index) = line.result {
                self.registers[index] = Some(match all.len() {
                    1 => all.swap_remove(0),
                    _ => Reg::Struct(all),
                });
            }
        }
        state.at.1 += 1;
        Ok(value)
    }

    /// LLVM returns these bytes next.
    pub fn returns(&mut self, state: &mut State, bytes: &Rope, ty: Id) -> Step<()> {
        let line = self.next(state)?;
        let Instruction::Return(own) = &line.does else {
            return self.differs(line, "a return");
        };
        let form = self.m.form(ty)?;
        if form.registers().is_none() {
            let index = state
                .objects
                .iter()
                .position(|it| it.owner == Owner::Result);
            let it = state.objects[index.ok_or("no memory for a large result")?]
                .bytes
                .clone();
            return match own {
                None => self.same_bytes(state, bytes, &it, &|| "the result".into()),
                Some(_) => failed("LLVM returns a large result in a register"),
            };
        }
        let expected = self.in_registers(ty, bytes)?;
        let all = match own {
            None => Vec::new(),
            Some((Type_::Struct(types), it)) => match self.operand(state, &Type_::Void, it)? {
                Reg::Struct(all) => types.iter().cloned().zip(all).collect(),
                Reg::Undef => types.iter().map(|it| (it.clone(), Reg::Undef)).collect(),
                _ => return Err("a struct of one register".into()),
            },
            Some((ty, it)) => vec![(ty.clone(), self.operand(state, ty, it)?)],
        };
        if all.len() != expected.len() {
            return failed("LLVM returns another number of registers");
        }
        for ((own, it), (ty, bytes)) in all.into_iter().zip(expected) {
            if own != ty {
                return failed("LLVM returns a register of another type");
            }
            let it = self.bytes_of(&ty, &it)?;
            self.same_bytes(state, &bytes, &it, &|| "the result".into())?;
        }
        Ok(())
    }

    // ---- What other threads and the system see

    fn intrinsic(
        &mut self,
        state: &mut State,
        intrinsic: &Intrinsic,
        types: &[Ty],
        operands: &[Operand],
    ) -> Step<Value> {
        let mut all = Vec::new();
        for it in operands {
            all.push(self.one(state, it, None)?);
        }
        // WebAssembly has nowhere to show the message of a panic, so LLVM leaves that out, and nothing of it is written.
        if self.m.llvm.target == Target::Wasm32
            && matches!(intrinsic, Intrinsic::SystemCall(name) if name == "report")
        {
            return Ok(Value::Scalar(self.m.terms.zero()));
        }
        let line = self.next(state)?;
        let unit = Value::Bytes(Rope::new());
        let order = |it: Order, weakest: Ordering| match it {
            Order::AcquireRelease => weakest,
            Order::SeqCst => Ordering::Sequential,
        };
        let mut result = None;
        match intrinsic {
            Intrinsic::Fence => {
                if line.does != Instruction::Fence(Ordering::Sequential) {
                    return self.differs(line, "a fence");
                }
            }
            Intrinsic::Wait | Intrinsic::Wake | Intrinsic::SystemCall(_) => {
                let (name, own) = self.system(intrinsic, &all)?;
                let Instruction::Call {
                    callee: Llvm::Global(found, 0),
                    arguments,
                    is_fast: false,
                    ..
                } = &line.does
                else {
                    return self.differs(line, "a call of the runtime");
                };
                if found != name || arguments.len() != own.len() {
                    return self.differs(line, "another call of the runtime");
                }
                for (own, it) in own.into_iter().zip(arguments) {
                    let it = self.number(state, &it.value.0, &it.value.1)?;
                    self.same(state, own, it, &|| {
                        format!("an argument of `{}`", line.text)
                    })?;
                }
                if let Intrinsic::SystemCall(_) = intrinsic {
                    let it = self.m.terms.any_word();
                    self.registers[line.result.ok_or("a call without a result")?] =
                        Some(Reg::Term(it));
                    result = Some(Value::Scalar(it));
                }
            }
            _ => {
                let &[ty] = types else {
                    return Err(format!("no rule for {intrinsic:?}").into());
                };
                let ty = self.resolve(ty)?;
                // A pointer fetch changes the address by a `usize` in bytes. LLVM returns the old
                // word, which `inttoptr` preserves. MIR decodes the same bytes as a pointer below.
                let operand = match (intrinsic, self.m.types.get(ty)) {
                    (Intrinsic::Fetch(..), Type::RawPointer) => self.m.types.intern(Type::Usize),
                    _ => ty,
                };
                let scalar = self
                    .m
                    .scalar(operand)
                    .filter(|it| !it.is_float() && it.bytes <= 8);
                let scalar = scalar.ok_or("an atomic of another type")?;
                let register = match scalar.register() {
                    Type_::Int(1) => Type_::Int(8),
                    it => it,
                };
                let first = operands.first().ok_or("an atomic without an address")?;
                let (at, at_prov) = self.pointer(state, first)?;
                let mut own = Vec::new();
                for (it, given) in &all[1..] {
                    if !self.m.are_same(*given, operand) {
                        let expected = self.m.types.name(operand);
                        let found = self.m.types.name(*given);
                        return Err(format!("{intrinsic:?} expects {expected}, got {found}").into());
                    }
                    own.push(self.m.terms.zero_extend(*it, 8 * scalar.bytes as u32));
                }
                self.given_aligned(state, at, scalar.bytes)?;
                self.touches(state, None, at, at_prov, scalar.bytes)?;
                // Only the ones that MIR asks for, or stronger ones, would do. LLVM's are the same.
                let (to, given, orders, align) = match (&line.does, intrinsic) {
                    (
                        Instruction::Load {
                            ty,
                            from,
                            align,
                            order: Some(own),
                            range: None,
                            nonnull: false,
                        },
                        Intrinsic::AtomicLoad(it),
                    ) if *ty == register => {
                        (from, vec![], *own == order(*it, Ordering::Acquire), *align)
                    }
                    (
                        Instruction::Store {
                            value: (ty, value),
                            to,
                            align,
                            order: Some(own),
                        },
                        Intrinsic::AtomicStore(it),
                    ) if *ty == register => (
                        to,
                        vec![value],
                        *own == order(*it, Ordering::Release),
                        *align,
                    ),
                    (Instruction::Update(how, to, (ty, value), own), _) if *ty == register => {
                        let (name, it) = self.update(intrinsic, scalar.is_signed())?;
                        if *how != name {
                            return self.differs(line, "another atomic");
                        }
                        (
                            to,
                            vec![value],
                            *own == order(it, Ordering::Both),
                            Some(scalar.bytes),
                        )
                    }
                    (
                        Instruction::CompareExchange(to, (ty, old), (_, new), first, second),
                        Intrinsic::CompareExchange(it),
                    ) if *ty == register => {
                        let is_strong = *first == order(*it, Ordering::Both)
                            && *second == order(*it, Ordering::Acquire);
                        (to, vec![old, new], is_strong, Some(scalar.bytes))
                    }
                    _ => return self.differs(line, "an atomic"),
                };
                if !orders || align != Some(scalar.bytes) || given.len() != own.len() {
                    return self.differs(line, "an atomic of another order or alignment");
                }
                let Reg::Pointer(to, provenance) = self.operand(state, &Type_::Pointer, to)? else {
                    return failed("LLVM performs an atomic at no address");
                };
                let origin = self.dereference(state, provenance, "performs an atomic")?;
                self.is_set(state, to)?;
                self.same(state, at, to, &|| "an atomic at another address".into())?;
                self.reaches(state, to, scalar.bytes, scalar.bytes, true, origin)?;
                for (own, it) in own.into_iter().zip(given) {
                    let it = self.number(state, &register, it)?;
                    self.same(state, own, it, &|| "an operand of an atomic".into())?;
                }
                if let Some(index) = line.result {
                    let space = self.m.terms.space();
                    let start = self.m.terms.zero();
                    let bytes = Rope::slice(space, start, 0, scalar.bytes);
                    let it = self.register_of(&register, &bytes)?;
                    self.registers[index] = Some(match &line.does {
                        // Whether it was the expected one comes second, and nothing asks for it.
                        Instruction::CompareExchange(..) => Reg::Struct(vec![it, Reg::Undef]),
                        _ => it,
                    });
                    result = Some(self.decode(state, ty, bytes)?);
                }
            }
        }
        if !self.exclusive.is_empty() {
            let never = self.m.terms.bit(false);
            self.must(state, never, &|| {
                "`noalias` in a function that others run with".into()
            });
        }
        state.at.1 += 1;
        if matches!(intrinsic, Intrinsic::Fetch(..))
            && let [ty] = types
            && {
                let ty = self.resolve(*ty)?;
                self.m.types.get(ty) == &Type::RawPointer
            }
        {
            let Some(Value::Pointer(old, _)) = result else {
                return failed("a pointer fetch without an old address");
            };
            self.pointer_cast(state, crate::llvm::Cast::IntToPtr, old)?;
        }
        state.regions.clear();
        self.changes(state);
        Ok(result.unwrap_or(unit))
    }

    /// What LLVM does for an atomic that changes a number.
    fn update(&self, intrinsic: &Intrinsic, is_signed: bool) -> Step<(Update, Order)> {
        let (op, order) = match intrinsic {
            Intrinsic::Swap(it) => return Ok((Update::Exchange, *it)),
            Intrinsic::Fetch(op, it) => (op, *it),
            _ => return failed("LLVM changes a number where MIR doesn't"),
        };
        let name = match (op, is_signed) {
            (Binary::Add(Mode::Wrapping), _) => Update::Add,
            (Binary::Sub(Mode::Wrapping), _) => Update::Sub,
            (Binary::BitAnd, _) => Update::And,
            (Binary::BitNand, _) => Update::Nand,
            (Binary::BitOr, _) => Update::Or,
            (Binary::BitXor, _) => Update::Xor,
            (Binary::Min, true) => Update::Min,
            (Binary::Max, true) => Update::Max,
            (Binary::Min, false) => Update::UMin,
            (Binary::Max, false) => Update::UMax,
            _ => return Err(format!("no rule for an atomic `{op:?}`").into()),
        };
        Ok((name, order))
    }

    /// The function of `runtime.c` for an intrinsic, and its arguments. Its header says what each does.
    fn system(&mut self, it: &Intrinsic, all: &[(T, Id)]) -> Step<(&'static str, Vec<T>)> {
        if self.m.llvm.target == Target::Wasm32 {
            return Err(format!("{it:?}, as wasm32 has no system and no other thread").into());
        }
        let own: Vec<T> = all.iter().map(|it| it.0).collect();
        Ok(match (it, &own[..]) {
            (Intrinsic::Wait, &[word, expected]) => {
                let (time, no) = (self.m.terms.zero(), self.m.terms.bit(false));
                ("mir2llvm_wait", vec![word, expected, time, no])
            }
            (Intrinsic::Wait, &[word, expected, time]) => {
                let yes = self.m.terms.bit(true);
                ("mir2llvm_wait", vec![word, expected, time, yes])
            }
            (Intrinsic::Wake, &[word]) => {
                let all = self.m.terms.constant(u32::MAX.into(), 32);
                ("mir2llvm_wake", vec![word, all])
            }
            (Intrinsic::Wake, &[word, count]) => ("mir2llvm_wake", vec![word, count]),
            (Intrinsic::SystemCall(name), &[bytes, size]) if name == "report" => {
                let file = self.m.terms.constant(2, 32);
                ("mir2llvm_write", vec![file, bytes, size])
            }
            (Intrinsic::SystemCall(name), &[file, bytes, size]) if name == "write" => {
                let file = self.resize(file, true, 32);
                ("mir2llvm_write", vec![file, bytes, size])
            }
            _ => return Err(format!("no rule for {it:?}").into()),
        })
    }
}

/// Whether two places are in one object.
fn touches(a: &Private, b: &Private) -> bool {
    match (a, b) {
        (Private::At(a, _), Private::At(b, _)) => a == b,
        (Private::Pick(_, first, second), it) | (it, Private::Pick(_, first, second)) => {
            touches(first, it) || touches(second, it)
        }
    }
}
