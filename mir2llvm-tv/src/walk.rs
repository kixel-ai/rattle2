//! What is known on one way through a function's MIR and its LLVM, and how the two are compared.
//!
//! Both read one memory, as each change to it is made by both at once. What only LLVM has, its `alloca`s, is apart from that.

use crate::form::{Kind, Leaf};
use crate::llvm;
use crate::module::{Module, Symbol};
use crate::rope::{Piece, Provenance, Rope};
use crate::smt::{self, Question};
use crate::term::{Node, Space, T, mask};
use rattle_ir::syntax::Statement;
use rattle_ir::types::{Environment, Id};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::rc::Rc;

/// Why a way through a function goes no further.
#[derive(Clone, Debug, PartialEq)]
pub enum Stop {
    /// MIR says that nothing gets here.
    Dead,
    /// It needs a table that no function named yet.
    Later(String),
    /// There is no rule for a construct.
    Refused(String),
    /// The two differ.
    Failed(String),
}

pub type Step<A> = Result<A, Stop>;

impl From<String> for Stop {
    fn from(it: String) -> Stop {
        Stop::Refused(it)
    }
}

impl From<&str> for Stop {
    fn from(it: &str) -> Stop {
        Stop::Refused(it.into())
    }
}

pub fn failed<A>(why: impl Into<String>) -> Step<A> {
    Err(Stop::Failed(why.into()))
}

/// A value of MIR's.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    /// A `bool` has one bit.
    Scalar(T),
    /// A pointer with its explicit MIR provenance.
    Pointer(T, Option<Provenance>),
    Lanes(Vec<T>),
    /// Any other, by its bytes. Those that belong to no part of it are holes.
    Bytes(Rope),
}

/// An address in an `alloca`, which MIR has no name for.
#[derive(Clone, Debug, PartialEq)]
pub enum Private {
    At(usize, i64),
    Pick(T, Box<Private>, Box<Private>),
}

/// What a register of LLVM's has.
#[derive(Clone, Debug, PartialEq)]
pub enum Reg {
    Term(T),
    /// An address and its provenance, if any.
    Pointer(T, Option<Provenance>),
    /// This, or poison unless the second holds. It belongs to the register, as the same term may be fine in another.
    Lane(T, T),
    Private(Private),
    Undef,
    Poison,
    Lanes(Vec<Reg>),
    Struct(Vec<Reg>),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Owner {
    /// An `alloca`.
    Own,
    /// A large argument, which the callee only reads.
    Argument,
    /// Where a large result goes.
    Result,
}

/// Memory that only this function's LLVM has.
#[derive(Clone, Debug)]
pub struct Object {
    pub owner: Owner,
    pub size: u64,
    pub align: u64,
    pub bytes: Rc<Rope>,
    /// The address of the memory that MIR has for it, once a `storage` does.
    pub bound: Option<T>,
    /// How many bits it has, if those are no bytes. Then it only ever has a whole register, or nothing.
    pub narrow: Option<u32>,
}

/// Memory that MIR reads or writes here, so that LLVM may too.
#[derive(Clone, Debug, PartialEq)]
pub struct Region {
    pub space: Option<Space>,
    pub address: T,
    pub provenance: Option<Provenance>,
    pub size: T,
}

/// Memory of a `storage` around this statement.
#[derive(Clone, Debug, PartialEq)]
pub struct Live {
    pub object: usize,
    pub address: T,
    pub size: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Mark {
    /// MIR read this byte as a number, so it is one.
    Byte(Space, T, i64),
    /// Nothing in this term is undefined.
    Term(T),
}

#[derive(Clone)]
pub struct State {
    pub facts: Vec<T>,
    pub known: Rc<HashSet<T>>,
    pub marks: Rc<HashSet<Mark>>,
    pub space: Space,
    pub regions: Vec<Region>,
    /// An integer can recover an origin only if every path exposed that
    /// exact address with the same origin.
    pub exposed_origins: HashMap<T, Option<Provenance>>,
    /// The same exposed-provenance map on the MIR side, tracked independently
    /// of LLVM so LLVM cannot substitute another pointer's provenance.
    pub mir_exposed_origins: HashMap<T, Option<Provenance>>,
    pub locals: Vec<Option<Value>>,
    pub objects: Vec<Object>,
    /// During learning, byte ranges `[start, end)` overwritten on every path since each loop header.
    pub overwritten: HashMap<String, HashMap<usize, Vec<(u64, u64)>>>,
    /// Enum-guarded pointer slots that an enclosing loop header gave `Validity::Never`,
    /// mapped to that header's `Payload::active` predicate term.
    pub never_slots: HashMap<Slot, T>,
    pub live: Vec<Live>,
    /// Writes of bytes that MIR says nothing of. LLVM may leave them out.
    pub idle: Vec<(T, u64)>,
    /// Whether LLVM has done a part of one of MIR's writes.
    pub is_writing: bool,
    /// The block and the instruction in it that LLVM does next.
    pub at: (usize, usize),
}

/// Where a way through a function is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    /// The path of MIR's function. What finds its way by a table, and the allocator, have none.
    pub function: Option<String>,
    /// The number of MIR's statement, as `rattle_ir::marks::numbers` counts them. There is none before the first.
    pub statement: Option<usize>,
    /// Where that is written, if somebody asked for the lines of the crate: a file and a line.
    pub written: Option<String>,
    /// There is none before the first.
    pub instruction: Option<Position>,
}

/// An instruction of LLVM's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Position {
    /// The label of its block.
    pub block: String,
    /// Its number in the block.
    pub index: usize,
    pub text: String,
}

impl std::fmt::Display for Place {
    fn fmt(&self, to: &mut std::fmt::Formatter) -> std::fmt::Result {
        let mut parts = Vec::new();
        if let Some(it) = &self.function {
            parts.push(format!("MIR {it}"));
        }
        if let Some(it) = self.statement {
            parts.push(format!("statement {it}"));
        }
        if let Some(it) = &self.written {
            parts.push(it.clone());
        }
        if let Some(it) = &self.instruction {
            parts.push(format!(
                "LLVM block {}, instruction {}: `{}`",
                it.block, it.index, it.text
            ));
        }
        to.write_str(&parts.join(", "))
    }
}

/// Where the walk that runs now is. All that fails is there, so no rule has to say it.
#[derive(Default)]
pub struct Here<'p> {
    pub code: Option<&'p llvm::Function>,
    pub function: Option<String>,
    pub numbers: HashMap<*const Statement, usize>,
    pub statement: Option<usize>,
    /// The block and the instruction in it.
    pub at: Option<(usize, usize)>,
}

impl Here<'_> {
    /// `None` outside of a function.
    pub fn place(&self, at: Option<(usize, usize)>) -> Option<Place> {
        let code = self.code?;
        let position = |(block, index): (usize, usize)| {
            let label = code.labels.iter().find(|it| *it.1 == block)?.0;
            let line = code.blocks.get(block)?.get(index);
            Some(Position {
                block: label.clone(),
                index,
                text: line.map_or("the block has ended", |it| &it.text).into(),
            })
        };
        Some(Place {
            function: self.function.clone(),
            statement: self.statement,
            written: None,
            instruction: at.and_then(position),
        })
    }
}

/// A goal that has to follow from the facts.
#[derive(Clone, Debug)]
pub struct Obligation {
    pub place: Option<Place>,
    pub why: String,
    pub question: Question,
    /// What each unknown of the question is.
    pub names: Vec<String>,
}

/// A local of MIR's: in which copy of a `with_witness`'s body it is, or 0, and its number.
pub type Key = (usize, usize);

/// Object, byte offset and length of a spilled pointer.
pub type Slot = (usize, u64, u64);

#[derive(Default, Clone)]
pub struct LoopWrites {
    pub objects: BTreeSet<usize>,
    pub pointers: BTreeSet<Slot>,
    pub nullable: BTreeSet<Slot>,
    /// Byte ranges `[start, end)` per object read before being overwritten in the loop.
    pub carried: HashMap<usize, Vec<(u64, u64)>>,
}

impl LoopWrites {
    pub fn mark_carried(&mut self, index: usize, ranges: Vec<(u64, u64)>) {
        if ranges.is_empty() {
            return;
        }
        let entry = self.carried.entry(index).or_default();
        for range in ranges {
            add_range(entry, range);
        }
    }

    pub fn is_carried(&self, (index, at, len): Slot) -> bool {
        self.carried.get(&index).is_some_and(|ranges| {
            ranges
                .iter()
                .any(|&(start, end)| start < at + len && at < end)
        })
    }

    pub fn carried_bytes(&self) -> u64 {
        self.carried
            .values()
            .flatten()
            .map(|&(start, end)| end - start)
            .sum()
    }
}

/// Insert `[start, end)` into a sorted, disjoint range list.
pub fn add_range(ranges: &mut Vec<(u64, u64)>, (start, end): (u64, u64)) {
    if start >= end {
        return;
    }
    ranges.push((start, end));
    ranges.sort_unstable();
    let mut merged: Vec<(u64, u64)> = Vec::with_capacity(ranges.len());
    for (a, b) in ranges.drain(..) {
        if let Some(last) = merged.last_mut()
            && a <= last.1
        {
            last.1 = last.1.max(b);
        } else {
            merged.push((a, b));
        }
    }
    *ranges = merged;
}

/// Intersect two sorted, disjoint range lists.
pub fn intersect_ranges(a: &[(u64, u64)], b: &[(u64, u64)]) -> Vec<(u64, u64)> {
    let mut out = Vec::new();
    let (mut i, mut j) = (0, 0);
    while i < a.len() && j < b.len() {
        let start = a[i].0.max(b[j].0);
        let end = a[i].1.min(b[j].1);
        if start < end {
            out.push((start, end));
        }
        if a[i].1 < b[j].1 {
            i += 1;
        } else {
            j += 1;
        }
    }
    out
}

/// Return the subranges of `[start, end)` not covered by sorted, disjoint `covered`.
fn uncovered_ranges((start, end): (u64, u64), covered: &[(u64, u64)]) -> Vec<(u64, u64)> {
    let mut out = Vec::new();
    let mut at = start;
    for &(a, b) in covered {
        if b <= at {
            continue;
        }
        if a >= end {
            break;
        }
        if a > at {
            out.push((at, a));
        }
        at = at.max(b);
    }
    if at < end {
        out.push((at, end));
    }
    out
}

/// What the passes that learn find. The last checks all that it takes from here.
#[derive(Default)]
pub struct Notes {
    /// By local, when it is set and to what.
    pub sets: HashMap<Key, Vec<(usize, Rope)>>,
    pub types: HashMap<Key, Id>,
    /// The locals in the order in which they are first set.
    pub firsts: Vec<Key>,
    /// How often each is set.
    pub counts: HashMap<Key, usize>,
    /// By object, when LLVM writes there, and what is there then.
    pub writes: HashMap<usize, Vec<(usize, Rope)>>,
    /// The objects in the order of their first writes.
    pub order: Vec<usize>,
    /// By a loop's label, the objects that LLVM writes in it.
    pub loops: HashMap<String, LoopWrites>,
    /// Why a pass left out a case, whose table nothing named yet.
    pub missing: Option<String>,
    /// The object for each register of a local, or the one for all of it.
    pub pairs: HashMap<Key, Vec<usize>>,
}

impl Notes {
    pub fn pointer_count(&self) -> usize {
        self.loops
            .values()
            .map(|it| it.pointers.len() + it.nullable.len() + it.carried_bytes() as usize)
            .sum()
    }

    /// Leaves only what the next pass takes from here.
    pub fn forgets(&mut self) {
        *self = Notes {
            loops: std::mem::take(&mut self.loops),
            pairs: std::mem::take(&mut self.pairs),
            ..Notes::default()
        };
    }
}

/// How a local's value lies in the objects for it.
#[derive(Clone, Copy, Debug)]
pub enum Part {
    Leaf(Leaf),
    Whole(u64),
}

impl Part {
    pub fn bytes(&self) -> u64 {
        match self {
            // LLVM has a bit for each lane.
            Part::Leaf(it) if it.scalar.kind == Kind::Bool => it.bytes().div_ceil(8),
            Part::Leaf(it) => it.bytes(),
            Part::Whole(size) => *size,
        }
    }
}

pub struct Walk<'m, 'p> {
    pub m: &'m mut Module<'p>,
    pub code: &'p llvm::Function,
    pub is_learning: bool,
    pub registers: Vec<Option<Reg>>,
    /// The unknowns that stand for bytes that nobody wrote.
    pub raw: HashSet<T>,
    /// How many things both have done that the other can see.
    pub interval: usize,
    pub notes: Notes,
    /// The loops around this statement, and the objects that LLVM writes in each.
    pub loops: Vec<String>,

    pub environment: Environment,
    pub result: Id,
    pub types: Vec<Id>,
    pub keys: Vec<Key>,
    pub arms: usize,
    pub scopes: Vec<crate::lockstep::Scope>,
    /// Where LLVM's `noalias` parameters are, and what was read and written through each address.
    pub exclusive: Vec<T>,
    pub accesses: Vec<(T, u64, bool)>,
    /// The only object that may be written while a loop that fills one is read.
    pub filling: Option<usize>,
    /// While an operator goes through the lanes of a vector at 32 bits, what each lane needs to have a result.
    pub lanes: Option<Vec<crate::source::Strict>>,
}

impl<'p> Walk<'_, 'p> {
    pub fn start(&mut self) -> State {
        let space = self.m.terms.space();
        State {
            facts: Vec::new(),
            known: Rc::default(),
            marks: Rc::default(),
            space,
            regions: Vec::new(),
            exposed_origins: HashMap::new(),
            mir_exposed_origins: HashMap::new(),
            locals: Vec::new(),
            objects: Vec::new(),
            overwritten: HashMap::new(),
            never_slots: HashMap::new(),
            live: Vec::new(),
            idle: Vec::new(),
            is_writing: false,
            at: (0, 0),
        }
    }

    // ---- Facts and goals

    /// Adds what MIR's rules say. It ends the way if it can't be.
    pub fn given(&mut self, state: &mut State, fact: T) -> Step<()> {
        if self.m.terms.is_false(fact) {
            return Err(Stop::Dead);
        }
        if self.m.terms.is_true(fact) || state.known.contains(&fact) {
            return Ok(());
        }
        // Both of two are facts of their own.
        if self.m.terms.width(fact) == 1
            && let Node::Binary(crate::term::Op::And, a, b) = *self.m.terms.node(fact)
        {
            self.given(state, a)?;
            return self.given(state, b);
        }
        Rc::make_mut(&mut state.known).insert(fact);
        state.facts.push(fact);
        Ok(())
    }

    /// The same for an address that is aligned, and so to each smaller power of two.
    pub fn given_aligned(&mut self, state: &mut State, address: T, align: u64) -> Step<()> {
        let mut align = align;
        while align > 1 {
            let fact = self.m.terms.is_aligned(address, align);
            self.given(state, fact)?;
            align /= 2;
        }
        Ok(())
    }

    /// Notes that a goal has to hold here.
    pub fn must(&mut self, state: &State, goal: T, why: &dyn Fn() -> String) {
        if self.is_learning || self.m.terms.is_true(goal) || state.known.contains(&goal) {
            return;
        }
        if self.m.terms.width(goal) == 1
            && let Node::Binary(crate::term::Op::And, a, b) = *self.m.terms.node(goal)
        {
            let why = why();
            self.must(state, a, &|| why.clone());
            return self.must(state, b, &|| why.clone());
        }
        let question = smt::question(&self.m.terms, &state.facts, goal);
        let names = question
            .unknowns
            .iter()
            .map(|&it| self.m.describe(it))
            .collect();
        self.m.obligations.push(Obligation {
            place: self.m.here.place(Some(state.at)),
            why: why(),
            question,
            names,
        });
    }

    pub fn same(&mut self, state: &State, mir: T, llvm: T, why: &dyn Fn() -> String) -> Step<()> {
        if mir == llvm {
            return Ok(());
        }
        if self.is_learning {
            return self.learn(mir, llvm);
        }
        let (a, b) = (self.m.terms.width(mir), self.m.terms.width(llvm));
        if a != b {
            return failed(format!("{a} bits in MIR are {b} in LLVM: {}", why()));
        }
        let goal = self.m.terms.equal(mir, llvm);
        self.must(state, goal, why);
        Ok(())
    }

    /// Finds which name of LLVM's is for what in MIR, from terms that should be equal.
    fn learn(&mut self, mir: T, llvm: T) -> Step<()> {
        let mut left = vec![(mir, llvm)];
        let mut seen = HashSet::new();
        while let Some((a, b)) = left.pop() {
            if a == b || !seen.insert((a, b)) {
                continue;
            }
            match (self.m.terms.node(a).clone(), self.m.terms.node(b).clone()) {
                (Node::Address(a), Node::Address(b)) => self.m.guess(a, b)?,
                (Node::Load(_, a, _), Node::Load(_, b, _)) => left.push((a, b)),
                (Node::Sum(a, _), Node::Sum(b, _)) => {
                    // Terms are ordered by when we saw them. An index assigned on two
                    // branches can come after a static in MIR and before it in LLVM.
                    // Pair the bases first. The last pass still checks the entire sum.
                    let bases_first = |parts: Vec<(T, u128)>| {
                        let mut terms: Vec<T> = parts.into_iter().map(|it| it.0).collect();
                        terms.sort_by_key(|&it| !matches!(self.m.terms.node(it), Node::Address(_)));
                        terms
                    };
                    let own = bases_first(a);
                    let other = bases_first(b);
                    let own_rest = own.iter().filter(|it| !other.contains(it));
                    let other_rest = other.iter().filter(|it| !own.contains(it));
                    left.extend(own_rest.copied().zip(other_rest.copied()));
                }
                (Node::Binary(op, a, b), Node::Binary(other, c, d)) if op == other => {
                    left.extend([(a, c), (b, d)])
                }
                // An index that is unknown yet may be missing.
                (Node::Sum(terms, _), Node::Address(b)) => {
                    let is_address = |it: &T| matches!(self.m.terms.node(*it), Node::Address(_));
                    let own: Vec<T> = terms.iter().map(|it| it.0).filter(is_address).collect();
                    if let [only] = own[..]
                        && let Node::Address(a) = *self.m.terms.node(only)
                    {
                        self.m.guess(a, b)?;
                    }
                }
                // The two of an equality are in no order.
                (Node::Equal(a, b), Node::Equal(c, d)) if a == d || b == c => {
                    left.extend([(a, d), (b, c)])
                }
                (Node::Equal(a, b), Node::Equal(c, d))
                | (Node::Less(_, a, b), Node::Less(_, c, d)) => left.extend([(a, c), (b, d)]),
                (Node::If(a, b, c), Node::If(d, e, f)) => left.extend([(a, d), (b, e), (c, f)]),
                (Node::Extract(a, _), Node::Extract(b, _))
                | (Node::SignExtend(a), Node::SignExtend(b)) => left.push((a, b)),
                (Node::Concat(a), Node::Concat(b)) | (Node::Unknown(_, a), Node::Unknown(_, b)) => {
                    left.extend(a.into_iter().zip(b))
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// Whether LLVM's bytes are what MIR says. Where MIR has a hole, any are.
    pub fn same_bytes(
        &mut self,
        state: &State,
        mir: &Rope,
        llvm: &Rope,
        why: &dyn Fn() -> String,
    ) -> Step<()> {
        if mir.len() != llvm.len() {
            return failed(format!(
                "{} bytes in MIR are {} in LLVM: {}",
                mir.len(),
                llvm.len(),
                why()
            ));
        }
        if mir == llvm {
            return Ok(());
        }
        let (mut at, len) = (0, mir.len());
        let (mut own, mut other) = (Cursor::new(mir), Cursor::new(llvm));
        while at < len {
            let (a_left, a) = own.now();
            let (b_left, b) = other.now();
            let mut count = a_left.min(b_left);
            match (&a, &b) {
                (Piece::Hole, _) => {}
                (Piece::Slice(s, x, i, _), Piece::Slice(z, y, j, _))
                    if s == z && x == y && i == j => {}
                (Piece::Slice(s, x, i, _), Piece::Slice(z, y, j, _)) if s == z && count > 16 => {
                    let own = self.m.terms.plus(*x, *i);
                    let other = self.m.terms.plus(*y, *j);
                    self.same(state, own, other, why)?;
                }
                (Piece::Fill(a), Piece::Fill(b)) => self.same(state, *a, *b, why)?,
                (Piece::Narrow(a), Piece::Narrow(b)) if a_left == b_left => {
                    self.same(state, *a, *b, why)?
                }
                (Piece::Cycle(a), Piece::Cycle(b))
                    if a.len() == b.len() && own.is_even() && other.is_even() =>
                {
                    self.same_bytes(state, a, b, why)?;
                }
                // It doesn't know yet what a loop writes.
                (_, Piece::Hole) if self.is_learning => {}
                (_, Piece::Hole) => {
                    return failed(format!("LLVM never wrote byte {at}: {}", why()));
                }
                (a, b) => {
                    if a_left.max(b_left) > 4096
                        && !matches!((a, b), (Piece::Cycle(_), _) | (_, Piece::Cycle(_)))
                    {
                        return Err(format!("a large value that two ways write: {}", why()).into());
                    }
                    count = count.min(8);
                    let a = mir.part(&mut self.m.terms, at, count)?;
                    let b = llvm.part(&mut self.m.terms, at, count)?;
                    if a.is_hole() {
                    } else if a.pieces().iter().any(|it| it.1 == Piece::Hole)
                        || b.pieces().iter().any(|it| it.1 == Piece::Hole)
                    {
                        count = 1;
                        let a = mir.part(&mut self.m.terms, at, 1)?;
                        if !a.is_hole() {
                            let b = llvm.part(&mut self.m.terms, at, 1)?;
                            if b.is_hole() {
                                if self.is_learning {
                                    return Ok(());
                                }
                                return failed(format!("LLVM never wrote byte {at}: {}", why()));
                            }
                            self.same_terms(state, &a, &b, why)?;
                        }
                    } else {
                        self.same_terms(state, &a, &b, why)?;
                    }
                }
            }
            at += count;
            own.skip(count);
            other.skip(count);
        }
        Ok(())
    }

    fn same_terms(
        &mut self,
        state: &State,
        mir: &Rope,
        llvm: &Rope,
        why: &dyn Fn() -> String,
    ) -> Step<()> {
        let is_narrow = |it: &Rope| {
            it.pieces()
                .iter()
                .any(|it| matches!(it.1, Piece::Narrow(_)))
        };
        if is_narrow(mir) || is_narrow(llvm) {
            return failed(format!("a register that has no bytes: {}", why()));
        }
        let a = mir.whole(&mut self.m.terms)?.0;
        let b = llvm.whole(&mut self.m.terms)?.0;
        self.same(state, a, b, why)
    }

    // ---- What is defined

    /// Notes that MIR read all that is in this term, which is undefined if a byte isn't set.
    pub fn mark(&mut self, state: &mut State, it: T) {
        let marks = Rc::make_mut(&mut state.marks);
        for atom in smt::unknowns(&self.m.terms, it) {
            if let Node::Load(space, address, offset) = *self.m.terms.node(atom) {
                let bytes = i64::from(self.m.terms.width(atom) / 8);
                marks.extend((0..bytes).map(|at| Mark::Byte(space, address, offset + at)));
            }
        }
        marks.insert(Mark::Term(it));
    }

    /// Fails if LLVM computes with bytes that may be undefined.
    pub fn is_set(&mut self, state: &mut State, it: T) -> Step<()> {
        if self.is_learning || state.marks.contains(&Mark::Term(it)) {
            return Ok(());
        }
        for atom in smt::unknowns(&self.m.terms, it) {
            let is_set = match *self.m.terms.node(atom) {
                Node::Load(space, address, offset) => {
                    let bytes = i64::from(self.m.terms.width(atom) / 8);
                    let mut is_set = true;
                    for at in offset..offset + bytes {
                        is_set = is_set
                            && (state.marks.contains(&Mark::Byte(space, address, at))
                                || self.is_marked(state, atom, (space, address, at)));
                    }
                    is_set
                }
                _ => !self.raw.contains(&atom),
            };
            if !is_set {
                let name = self.m.describe(atom);
                return failed(format!(
                    "LLVM computes with {name}, which may have no value"
                ));
            }
        }
        Rc::make_mut(&mut state.marks).insert(Mark::Term(it));
        Ok(())
    }

    /// Leaves it to the solvers whether MIR read this byte through an address that is only written in another way. It gives `false` if
    /// MIR read nothing there is to compare with.
    fn is_marked(&mut self, state: &State, atom: T, byte: (Space, T, i64)) -> bool {
        let (space, address, offset) = byte;
        let mut others: Vec<(T, i64)> = Vec::new();
        for it in state.marks.iter() {
            if let Mark::Byte(own, other, at) = *it
                && own == space
                && self.m.terms.width(other) == self.m.terms.width(address)
            {
                others.push((other, at));
            }
        }
        others.sort_unstable();
        let own = self.m.terms.plus(address, offset);
        let mut any = self.m.terms.bit(false);
        for (other, at) in others {
            let other = self.m.terms.plus(other, at);
            let is_it = self.m.terms.equal(own, other);
            any = self.m.terms.or(any, is_it);
        }
        if self.m.terms.is_false(any) {
            return false;
        }
        let name = self.m.describe(atom);
        self.must(state, any, &|| {
            format!("LLVM computes with {name}, which may have no value")
        });
        true
    }

    // ---- Memory of LLVM's own

    pub fn object<'s>(&self, state: &'s State, index: usize) -> Step<&'s Object> {
        let it = state.objects.get(index);
        it.ok_or_else(|| Stop::Refused("an address in no object".into()))
    }

    pub fn read_private(
        &mut self,
        state: &mut State,
        from: &Private,
        size: u64,
        align: u64,
    ) -> Step<Rope> {
        match from {
            Private::At(index, offset) => {
                let object = self.object(state, *index)?;
                let end = u64::try_from(*offset)
                    .ok()
                    .and_then(|it| it.checked_add(size));
                if end.is_none_or(|it| it > object.size) {
                    return failed(format!(
                        "LLVM reads {size} bytes at {offset} of an object of {}",
                        object.size
                    ));
                }
                if object.owner == Owner::Result {
                    return Err("reading a result's memory".into());
                }
                if size > 0
                    && (object.align % align != 0 || !(*offset as u64).is_multiple_of(align))
                {
                    return failed(format!("an object isn't aligned to {align}"));
                }
                let start = *offset as u64;
                let range = (start, start + size);
                for (label, overwritten) in &state.overwritten {
                    let covered = overwritten.get(index).map_or(&[][..], Vec::as_slice);
                    let uncovered = uncovered_ranges(range, covered);
                    if !uncovered.is_empty() {
                        self.notes
                            .loops
                            .entry(label.clone())
                            .or_default()
                            .mark_carried(*index, uncovered);
                    }
                }
                let bytes = object.bytes.clone();
                if bytes.len() == size {
                    return Ok((*bytes).clone());
                }
                Ok(bytes.part(&mut self.m.terms, *offset as u64, size)?)
            }
            Private::Pick(condition, a, b) => {
                let a = self.read_private(state, a, size, align)?;
                let b = self.read_private(state, b, size, align)?;
                Ok(Rope::pick(&mut self.m.terms, *condition, &a, &b)?)
            }
        }
    }

    pub fn write_private(
        &mut self,
        state: &mut State,
        to: &Private,
        new: Rope,
        align: u64,
    ) -> Step<()> {
        let Private::At(index, offset) = to else {
            return Err("writing to one of two objects".into());
        };
        let object = self.object(state, *index)?;
        let end = u64::try_from(*offset).ok();
        if end
            .and_then(|it| it.checked_add(new.len()))
            .is_none_or(|it| it > object.size)
        {
            return failed(format!(
                "LLVM writes {} bytes at {offset} of an object of {}",
                new.len(),
                object.size
            ));
        }
        if object.owner == Owner::Argument {
            return failed("LLVM writes to an argument, which the caller may use again");
        }
        if self.filling.is_some_and(|it| it != *index) {
            return Err("a loop that fills more than one object".into());
        }
        if !new.is_empty() && (object.align % align != 0 || !(*offset as u64).is_multiple_of(align))
        {
            return failed(format!("an object isn't aligned to {align}"));
        }
        if let Some(bits) = object.narrow {
            let is_whole = match new.pieces() {
                [(_, Piece::Narrow(it))] => self.m.terms.width(*it) == bits,
                _ => new.is_hole(),
            };
            if !is_whole {
                return Err(format!("writing something else to memory for {bits} bits").into());
            }
        }
        let mut bytes = object.bytes.clone();
        let start = *offset as u64;
        let range = (start, start + new.len());
        for overwritten in state.overwritten.values_mut() {
            add_range(overwritten.entry(*index).or_default(), range);
        }
        if bytes.len() == new.len() {
            bytes = Rc::new(new);
        } else {
            Rc::make_mut(&mut bytes).write(&mut self.m.terms, start, &new)?;
        }
        self.wrote(state, *index, bytes)
    }

    fn wrote(&mut self, state: &mut State, index: usize, bytes: Rc<Rope>) -> Step<()> {
        if self.is_learning {
            let writes = self.notes.writes.entry(index).or_default();
            if writes.is_empty() {
                self.notes.order.push(index);
            }
            let values = bytes.for_pairing(&self.m.terms);
            match writes.last_mut() {
                Some(last) if last.0 == self.interval => last.1 = values,
                _ => writes.push((self.interval, values)),
            }
            for label in &self.loops {
                let written = self.notes.loops.entry(label.clone()).or_default();
                written.objects.insert(index);
                for (at, len, ..) in bytes.pointers() {
                    written.pointers.insert((index, at, len));
                }
            }
        } else if let Some(label) = self.loops.iter().find(|label| {
            self.notes
                .loops
                .get(*label)
                .is_none_or(|written| !written.objects.contains(&index))
        }) {
            return failed(format!(
                "the loop {label} writes to an object that it only wrote to now"
            ));
        }
        state.objects[index].bytes = bytes;
        Ok(())
    }

    // ---- Memory of both

    /// What both have read or written, or a call may have, is new after this.
    pub fn changes(&mut self, state: &mut State) {
        state.space = self.m.terms.space();
        self.interval += 1;
    }

    /// MIR reads or writes here, so there is memory.
    pub fn touches(
        &mut self,
        state: &mut State,
        space: Option<Space>,
        address: T,
        provenance: Option<Provenance>,
        size: u64,
    ) -> Step<()> {
        let size = self.m.terms.number(size)?;
        let region = Region {
            space,
            address,
            provenance,
            size,
        };
        if !state.regions.contains(&region) {
            state.regions.push(region);
        }
        Ok(())
    }

    /// Whether LLVM may touch these bytes, and the memory that they are in: one that never changes, or else the shared one.
    pub fn may_touch(
        &mut self,
        state: &State,
        address: T,
        size: u64,
        is_write: bool,
        origin: Option<T>,
    ) -> Step<Option<Space>> {
        let (base, offset) = self.m.terms.split_address(address);
        let mut all = state.regions.clone();
        for it in &state.live {
            let size = self.m.terms.number(it.size)?;
            let provenance = Some(Provenance::new(&mut self.m.terms, it.address));
            all.push(Region {
                space: None,
                address: it.address,
                provenance,
                size,
            });
        }
        // The last are the likeliest.
        for it in all.iter().rev() {
            let (own, start) = self.m.terms.split_address(it.address);
            let Some(room) = self.m.terms.known(it.size) else {
                continue;
            };
            // Addresses wrap around at their own width.
            let inside = i128::from(offset) - i128::from(start);
            let inside = inside as u128 & mask(self.m.terms.word());
            if own != base || inside + u128::from(size) > room {
                continue;
            }
            if let Some(origin) = origin {
                let Some(mir) = it.provenance else {
                    continue;
                };
                let matches = self.m.terms.origin_matches(mir.origin, origin);
                let allowed = self.m.terms.and(mir.valid, matches);
                if !self.m.terms.is_true(allowed) {
                    if it.space.is_some() && !self.m.terms.is_false(allowed) {
                        if is_write {
                            return failed("LLVM writes to what never changes");
                        }
                        self.must(state, allowed, &|| {
                            format!(
                                "LLVM touches {size} bytes where MIR touches nothing with that provenance"
                            )
                        });
                        return Ok(it.space);
                    }
                    continue;
                }
            }
            if is_write && it.space.is_some() {
                return failed("LLVM writes to what never changes");
            }
            return Ok(it.space);
        }
        if self.is_learning {
            return Ok(None);
        }
        let mut goal = self.m.terms.bit(false);
        let needed = self.m.terms.number(size)?;
        for it in all.iter().filter(|it| it.space.is_none()) {
            let inside = self.m.terms.sub(address, it.address);
            let fits = self.m.terms.at_most(false, needed, it.size);
            let room = self.m.terms.sub(it.size, needed);
            let is_inside = self.m.terms.at_most(false, inside, room);
            let both = self.m.terms.and(fits, is_inside);
            let matches = match (origin, it.provenance) {
                (Some(origin), Some(mir)) => {
                    let same = self.m.terms.origin_matches(mir.origin, origin);
                    self.m.terms.and(mir.valid, same)
                }
                (Some(_), None) => self.m.terms.bit(false),
                (None, _) => self.m.terms.bit(true),
            };
            let allowed = self.m.terms.and(matches, both);
            goal = self.m.terms.or(goal, allowed);
        }
        self.must(state, goal, &|| {
            format!("LLVM touches {size} bytes where MIR touches nothing with that provenance")
        });
        Ok(None)
    }

    /// `noalias` says that nothing else touches what is reached through a pointer, if one of both writes.
    pub fn accessed(&mut self, state: &State, address: T, size: u64, is_write: bool) -> Step<()> {
        if self.exclusive.is_empty() || size == 0 {
            return Ok(());
        }
        for (other, own, wrote) in self.accesses.clone() {
            if !(is_write || wrote) {
                continue;
            }
            for it in self.exclusive.clone() {
                let has =
                    |walk: &Self, address: T| smt::unknowns(&walk.m.terms, address).contains(&it);
                if has(self, address) == has(self, other) {
                    continue;
                }
                // They are apart if neither starts within the other.
                let first = self.m.terms.sub(address, other);
                let second = self.m.terms.sub(other, address);
                let (own, size) = (self.m.terms.number(own)?, self.m.terms.number(size)?);
                let a = self.m.terms.at_most(false, own, first);
                let b = self.m.terms.at_most(false, size, second);
                let goal = self.m.terms.and(a, b);
                self.must(state, goal, &|| {
                    "`noalias` on a pointer to what another pointer reaches".into()
                });
            }
        }
        self.accesses.push((address, size, is_write));
        Ok(())
    }

    // ---- Registers and their bytes

    /// The bytes that LLVM has for a register of this type. A bit has none, so it stays what it is.
    pub fn bytes_of(&mut self, ty: &llvm::Ty, it: &Reg) -> Step<Rope> {
        let size = llvm::stored_bytes(ty, self.m.llvm.target)?;
        let mut rope = Rope::new();
        match it {
            Reg::Lane(..) => return Err("storing what may be poison".into()),
            Reg::Term(it) if self.m.terms.width(*it).is_multiple_of(8) => {
                rope.push_term(&self.m.terms, *it)
            }
            Reg::Pointer(it, provenance) => rope.push_pointer(&self.m.terms, *it, *provenance),
            Reg::Term(it) => rope.push(size, Piece::Narrow(*it)),
            Reg::Undef => rope.push(size, Piece::Hole),
            Reg::Poison => return Err("storing poison".into()),
            Reg::Private(_) => return Err("the address of an `alloca` in memory".into()),
            Reg::Lanes(lanes) if ty.lane_bits(self.m.llvm.target)? % 8 == 0 => {
                for lane in lanes {
                    match lane {
                        Reg::Term(it) => rope.push_term(&self.m.terms, *it),
                        Reg::Undef => {
                            rope.push(size / lanes.len() as u64, Piece::Hole);
                        }
                        _ => return Err("a lane that isn't a number".into()),
                    }
                }
            }
            Reg::Lanes(lanes) => {
                let mut bits = Vec::new();
                for lane in lanes {
                    let Reg::Term(it) = lane else {
                        return Err("a lane that isn't a number".into());
                    };
                    bits.push(*it);
                }
                let bits = self.m.terms.concat(&bits);
                rope.push(size, Piece::Narrow(bits));
            }
            Reg::Struct(_) => return Err("a struct in memory".into()),
        }
        Ok(rope)
    }

    /// The register that has these bytes, which a load of this type or a call gives.
    pub fn register_of(&mut self, ty: &llvm::Ty, bytes: &Rope) -> Step<Reg> {
        if bytes.is_hole() {
            // On the first trip through a loop an enum may still have
            // its entry tag, with no bytes for a later variant's pointer.
            if self.is_learning && *ty == llvm::Ty::Pointer {
                return Ok(Reg::Pointer(self.m.terms.any_word(), None));
            }
            return Ok(Reg::Undef);
        }
        if let [(_, Piece::Narrow(it))] = bytes.pieces() {
            let it = *it;
            let bits = ty.lane_bits(self.m.llvm.target)?;
            if self.m.terms.width(it) != bits * ty.lanes().unwrap_or(1) {
                return Err("a register read as another type".into());
            }
            return Ok(match ty.lanes() {
                None => Reg::Term(it),
                Some(count) => {
                    let lane = |at| Reg::Term(self.m.terms.extract(it, at * bits, bits));
                    Reg::Lanes((0..count).map(lane).collect())
                }
            });
        }
        let bits = ty.lane_bits(self.m.llvm.target)?;
        if bits % 8 != 0 {
            return Err(format!("reading {bits} bits from bytes").into());
        }
        if let Some(count) = ty.lanes() {
            let size = u64::from(bits / 8);
            let mut lanes = Vec::new();
            for at in 0..u64::from(count) {
                let lane = bytes.part(&mut self.m.terms, at * size, size)?;
                lanes.push(self.term_of(&lane)?);
            }
            return Ok(Reg::Lanes(lanes));
        }
        match (ty, self.term_of(bytes)?) {
            (llvm::Ty::Pointer, Reg::Term(it)) => {
                let origin = bytes.provenance(&mut self.m.terms, it);
                Ok(Reg::Pointer(it, origin))
            }
            (_, it) => Ok(it),
        }
    }

    fn term_of(&mut self, bytes: &Rope) -> Step<Reg> {
        if bytes.is_hole() {
            return Ok(Reg::Undef);
        }
        let (it, holes) = bytes.whole(&mut self.m.terms)?;
        self.raw.extend(holes);
        Ok(Reg::Term(it))
    }

    /// The bytes of a part of a value of MIR's as LLVM's register for it has them.
    pub fn part_of(&mut self, part: &Part, bytes: &Rope) -> Step<Rope> {
        let leaf = match part {
            Part::Whole(_) => return Ok(bytes.clone()),
            Part::Leaf(leaf) => leaf,
        };
        let own = match bytes.len() == leaf.bytes() {
            true => bytes.clone(),
            false => bytes.part(&mut self.m.terms, leaf.offset, leaf.bytes())?,
        };
        if leaf.scalar.kind != Kind::Bool || own.is_hole() {
            return Ok(own);
        }
        let mut bits = Vec::new();
        for at in 0..leaf.lanes.unwrap_or(1) {
            let byte = own
                .part(&mut self.m.terms, at, 1)?
                .whole(&mut self.m.terms)?
                .0;
            bits.push(self.m.terms.extract(byte, 0, 1));
        }
        let bits = self.m.terms.concat(&bits);
        let mut rope = Rope::new();
        rope.push(part.bytes(), Piece::Narrow(bits));
        Ok(rope)
    }

    /// How the objects for a local of this type have it.
    pub fn parts_of(&mut self, ty: Id) -> Step<Vec<Part>> {
        let form = self.m.form(ty)?;
        Ok(match &form.leaves {
            Some(leaves) => leaves.iter().map(|&it| Part::Leaf(it)).collect(),
            None => vec![Part::Whole(form.shape.size)],
        })
    }

    pub fn symbol(&mut self, symbol: Symbol) -> T {
        self.m.address(symbol)
    }
}

/// Goes through a rope.
struct Cursor<'r> {
    pieces: std::slice::Iter<'r, (u64, Piece)>,
    now: Option<&'r (u64, Piece)>,
    /// How many bytes of this piece are behind.
    inside: u64,
}

impl<'r> Cursor<'r> {
    fn new(rope: &'r Rope) -> Cursor<'r> {
        let mut pieces = rope.pieces().iter();
        Cursor {
            now: pieces.next(),
            pieces,
            inside: 0,
        }
    }

    /// The rest of this piece, or of one round of a cycle.
    fn now(&self) -> (u64, Piece) {
        let Some((len, piece)) = self.now else {
            return (0, Piece::Hole);
        };
        let left = len - self.inside;
        match piece {
            Piece::Slice(space, address, offset, opaque) => (
                left,
                Piece::Slice(*space, *address, offset + self.inside as i64, *opaque),
            ),
            _ => (left, piece.clone()),
        }
    }

    /// Whether a cycle starts here, or anything else.
    fn is_even(&self) -> bool {
        match self.now {
            Some((_, Piece::Cycle(unit))) => self.inside.is_multiple_of(unit.len()),
            _ => true,
        }
    }

    fn skip(&mut self, count: u64) {
        self.inside += count;
        while let Some((len, _)) = self.now
            && self.inside >= *len
        {
            self.inside -= len;
            self.now = self.pieces.next();
        }
    }
}
