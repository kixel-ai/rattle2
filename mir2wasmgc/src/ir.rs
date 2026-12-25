//! What a function is before it is bytes: trees of WebAssembly's own instructions, whose types are numbers of [`crate::memory::Types`].

use crate::shape::ShapeId;
use rattle_ir::types::Result;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use wasm_encoder::{HeapType, Instruction, MemArg, MemArgTarget, RefType, ValType};

/// An instruction with its operands, or what has none.
#[derive(Clone, Debug)]
pub enum Expr {
    Local(u32),
    I32(i32),
    I64(i64),
    /// The bits of a float.
    F32(u32),
    F64(u64),
    V128(i128),
    Null(HeapType),
    Op(Instruction<'static>, Vec<Expr>),
    /// Of a function with one result, by its number.
    Call(usize, Vec<Expr>),
    /// The address of a pointer as a number, which none has. A program that reads one is refused.
    Address,
    /// A pointer to no memory with this address, or a value that nothing was stored to. Whoever takes one says of what kind it is.
    Dangling(i64),
    /// The pointer to a static, whose kind is only known once all of the program is.
    Static(Rc<str>),
    /// A constant array of these over and over.
    Elements(ShapeId, Vec<Vec<Val>>, u64),
}

/// One part of a value: what `Facts` calls it, or nothing, and its code, which the first walk through a function has none of.
#[derive(Clone, Debug, Default)]
pub struct Val {
    pub name: String,
    pub code: Vec<Expr>,
}

impl Val {
    pub fn code(code: Vec<Expr>) -> Val {
        Val {
            name: String::new(),
            code,
        }
    }
}

#[derive(Clone, Debug)]
pub enum Statement {
    Set(u32, Expr),
    /// Of a function with any other number of results.
    Call(Vec<u32>, usize, Vec<Expr>),
    /// An instruction without a result.
    Do(Instruction<'static>, Vec<Expr>),
    /// The end of a block, and the start of a loop, are where a jump to its label goes.
    Block(usize, Vec<Statement>),
    Loop(usize, Vec<Statement>),
    If(Expr, Vec<Statement>, Vec<Statement>),
    /// By the number that each arm is of, from 0 on. All others go to the last body.
    Switch(Expr, Vec<(Vec<u32>, Vec<Statement>)>, Vec<Statement>),
    Jump(usize),
    Return(Vec<Expr>),
    Unreachable,
}

#[derive(Clone, Debug, Default)]
pub struct Function {
    /// What it is a translation of.
    pub path: String,
    pub parameters: Vec<ValType>,
    pub results: Vec<ValType>,
    /// All locals, of which the parameters are the first.
    pub locals: Vec<ValType>,
    pub body: Vec<Statement>,
}

/// What an instruction has to do with memory.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Effect {
    pub reads: bool,
    pub writes: bool,
}

pub fn of_instruction(it: &Instruction) -> Effect {
    use Instruction as I;
    let reads = matches!(
        it,
        I::StructGet { .. }
            | I::StructGetS { .. }
            | I::StructGetU { .. }
            | I::ArrayGet(_)
            | I::ArrayGetS(_)
            | I::ArrayGetU(_)
            | I::I32Load(_)
            | I::I64Load(_)
            | I::F32Load(_)
            | I::F64Load(_)
            | I::V128Load(_)
            | I::I32Load8U(_)
            | I::I32Load8S(_)
            | I::I32Load16U(_)
            | I::I32Load16S(_)
    );
    Effect {
        reads,
        writes: false,
    }
}

impl Expr {
    pub fn op(it: Instruction<'static>, operands: impl Into<Vec<Expr>>) -> Expr {
        Expr::Op(it, operands.into())
    }

    /// Whether it costs nothing to have it twice.
    pub fn is_atom(&self) -> bool {
        !matches!(self, Expr::Op(..) | Expr::Call(..))
    }

    pub fn each(&self, visit: &mut impl FnMut(&Expr)) {
        visit(self);
        if let Expr::Op(_, all) | Expr::Call(_, all) = self {
            all.iter().for_each(|it| it.each(visit));
        }
    }

    pub fn effect(&self) -> Effect {
        let mut all = Effect::default();
        self.each(&mut |it| match it {
            Expr::Op(it, _) => all.reads |= of_instruction(it).reads,
            Expr::Call(..) => {
                all = Effect {
                    reads: true,
                    writes: true,
                }
            }
            _ => {}
        });
        all
    }
}

impl Statement {
    /// The expressions that it takes, in the order in which they run.
    pub fn operands(&self) -> Vec<&Expr> {
        match self {
            Statement::Set(_, it) | Statement::If(it, ..) | Statement::Switch(it, ..) => vec![it],
            Statement::Call(_, _, all) | Statement::Do(_, all) | Statement::Return(all) => {
                all.iter().collect()
            }
            _ => Vec::new(),
        }
    }

    pub fn operands_mut(&mut self) -> Vec<&mut Expr> {
        match self {
            Statement::Set(_, it) | Statement::If(it, ..) | Statement::Switch(it, ..) => vec![it],
            Statement::Call(_, _, all) | Statement::Do(_, all) | Statement::Return(all) => {
                all.iter_mut().collect()
            }
            _ => Vec::new(),
        }
    }

    pub fn bodies(&self) -> Vec<&Vec<Statement>> {
        match self {
            Statement::Block(_, it) | Statement::Loop(_, it) => vec![it],
            Statement::If(_, a, b) => vec![a, b],
            Statement::Switch(_, arms, last) => arms.iter().map(|it| &it.1).chain([last]).collect(),
            _ => Vec::new(),
        }
    }

    pub fn bodies_mut(&mut self) -> Vec<&mut Vec<Statement>> {
        match self {
            Statement::Block(_, it) | Statement::Loop(_, it) => vec![it],
            Statement::If(_, a, b) => vec![a, b],
            Statement::Switch(_, arms, last) => {
                arms.iter_mut().map(|it| &mut it.1).chain([last]).collect()
            }
            _ => Vec::new(),
        }
    }

    pub fn sets(&self) -> &[u32] {
        match self {
            Statement::Set(it, _) => std::slice::from_ref(it),
            Statement::Call(all, ..) => all,
            _ => &[],
        }
    }

    /// Whether nothing runs after it.
    pub fn ends(&self) -> bool {
        matches!(
            self,
            Statement::Jump(_) | Statement::Return(_) | Statement::Unreachable
        )
    }
}

pub fn ends(body: &[Statement]) -> bool {
    match body.last() {
        Some(Statement::If(_, a, b)) => ends(a) && ends(b),
        Some(Statement::Loop(label, inner)) => {
            // One that nothing leaves but by a jump to somewhere else.
            matches!(inner.last(), Some(Statement::Jump(it)) if it == label)
        }
        Some(Statement::Switch(_, arms, last)) => ends(last) && arms.iter().all(|it| ends(&it.1)),
        Some(it) => it.ends(),
        None => false,
    }
}

pub fn reference(ty: u32) -> ValType {
    ValType::Ref(RefType {
        nullable: true,
        heap_type: HeapType::Concrete(ty),
    })
}

/// The value that a variable of this type starts with.
pub fn zero(ty: ValType) -> Expr {
    match ty {
        ValType::I32 => Expr::I32(0),
        ValType::I64 => Expr::I64(0),
        ValType::F32 => Expr::F32(0),
        ValType::F64 => Expr::F64(0),
        ValType::V128 => Expr::V128(0),
        ValType::Ref(it) => Expr::Null(it.heap_type),
    }
}

pub fn memory(align: u32) -> MemArg {
    MemArg {
        offset: 0,
        align,
        target: MemArgTarget::Memory(0),
        ordering: None,
    }
}

/// Writes one function's statements, with a place for the number of each function that it calls.
#[derive(Default)]
pub struct Encoder<'a> {
    pub bytes: Vec<u8>,
    /// Where each call's number goes, and of which function it is.
    pub calls: Vec<(usize, usize)>,
    pub labels: Vec<Option<usize>>,
    /// The final number of each local and of each type.
    pub locals: &'a [u32],
    pub types: &'a [u32],
}

fn heap(it: HeapType, types: &[u32]) -> HeapType {
    match it {
        HeapType::Concrete(at) => HeapType::Concrete(types.get(at as usize).copied().unwrap_or(at)),
        it => it,
    }
}

pub fn value_type(it: ValType, types: &[u32]) -> ValType {
    match it {
        ValType::Ref(it) => ValType::Ref(RefType {
            heap_type: heap(it.heap_type, types),
            ..it
        }),
        it => it,
    }
}

/// The same instruction with other numbers for the types of the garbage collector's in it.
pub fn retyped(
    it: &Instruction<'static>,
    own: &mut impl FnMut(u32) -> u32,
) -> Instruction<'static> {
    use Instruction as I;
    match *it {
        I::StructNew(it) => I::StructNew(own(it)),
        I::StructNewDefault(it) => I::StructNewDefault(own(it)),
        I::StructGet {
            struct_type_index,
            field_index,
        } => I::StructGet {
            struct_type_index: own(struct_type_index),
            field_index,
        },
        I::StructGetS {
            struct_type_index,
            field_index,
        } => I::StructGetS {
            struct_type_index: own(struct_type_index),
            field_index,
        },
        I::StructGetU {
            struct_type_index,
            field_index,
        } => I::StructGetU {
            struct_type_index: own(struct_type_index),
            field_index,
        },
        I::StructSet {
            struct_type_index,
            field_index,
        } => I::StructSet {
            struct_type_index: own(struct_type_index),
            field_index,
        },
        I::ArrayNew(it) => I::ArrayNew(own(it)),
        I::ArrayNewDefault(it) => I::ArrayNewDefault(own(it)),
        I::ArrayNewFixed {
            array_type_index,
            array_size,
        } => I::ArrayNewFixed {
            array_type_index: own(array_type_index),
            array_size,
        },
        I::ArrayGet(it) => I::ArrayGet(own(it)),
        I::ArrayGetS(it) => I::ArrayGetS(own(it)),
        I::ArrayGetU(it) => I::ArrayGetU(own(it)),
        I::ArraySet(it) => I::ArraySet(own(it)),
        I::ArrayFill(it) => I::ArrayFill(own(it)),
        I::ArrayCopy {
            array_type_index_dst,
            array_type_index_src,
        } => I::ArrayCopy {
            array_type_index_dst: own(array_type_index_dst),
            array_type_index_src: own(array_type_index_src),
        },
        I::RefNull(HeapType::Concrete(it)) => I::RefNull(HeapType::Concrete(own(it))),
        I::RefCastNullable(HeapType::Concrete(it)) => {
            I::RefCastNullable(HeapType::Concrete(own(it)))
        }
        I::RefTestNonNull(HeapType::Concrete(it)) => I::RefTestNonNull(HeapType::Concrete(own(it))),
        ref it => it.clone(),
    }
}

fn renumbered(it: &Instruction<'static>, types: &[u32]) -> Instruction<'static> {
    retyped(it, &mut |it| types.get(it as usize).copied().unwrap_or(it))
}

impl Encoder<'_> {
    fn put(&mut self, it: &Instruction) {
        wasm_encoder::Encode::encode(it, &mut self.bytes);
    }

    fn call(&mut self, function: usize) {
        self.bytes.push(0x10);
        self.calls.push((self.bytes.len(), function));
    }

    fn all(&mut self, all: &[Expr]) -> Result<()> {
        all.iter().try_for_each(|it| self.expr(it))
    }

    pub fn expr(&mut self, it: &Expr) -> Result<()> {
        match it {
            Expr::Local(it) => {
                let it = self.locals.get(*it as usize).copied().unwrap_or(*it);
                self.put(&Instruction::LocalGet(it));
            }
            Expr::I32(it) => self.put(&Instruction::I32Const(*it)),
            Expr::I64(it) => self.put(&Instruction::I64Const(*it)),
            Expr::F32(it) => self.put(&Instruction::F32Const(f32::from_bits(*it).into())),
            Expr::F64(it) => self.put(&Instruction::F64Const(f64::from_bits(*it).into())),
            Expr::V128(it) => self.put(&Instruction::V128Const(*it)),
            Expr::Null(it) => self.put(&Instruction::RefNull(heap(*it, self.types))),
            Expr::Op(it, operands) => {
                self.all(operands)?;
                self.put(&renumbered(it, self.types));
            }
            Expr::Call(function, operands) => {
                self.all(operands)?;
                self.call(*function);
            }
            Expr::Dangling(_) | Expr::Static(_) | Expr::Elements(..) => {
                return Err("a value has no kind".into());
            }
            Expr::Address => return Err("no translation for an address as a number".into()),
        }
        Ok(())
    }

    fn within(&mut self, label: Option<usize>, body: &[Statement]) -> Result<()> {
        self.labels.push(label);
        self.statements(body)?;
        self.labels.pop();
        Ok(())
    }

    fn depth(&self, label: usize) -> Result<u32> {
        let depth = self.labels.iter().rev().position(|it| *it == Some(label));
        depth
            .map(|it| it as u32)
            .ok_or("a jump goes nowhere".into())
    }

    pub fn statements(&mut self, all: &[Statement]) -> Result<()> {
        use wasm_encoder::BlockType::Empty;
        for it in all {
            match it {
                Statement::Set(to, value) => {
                    self.expr(value)?;
                    let to = self.locals.get(*to as usize).copied().unwrap_or(*to);
                    self.put(&Instruction::LocalSet(to));
                }
                Statement::Call(to, function, operands) => {
                    self.all(operands)?;
                    self.call(*function);
                    for it in to.iter().rev() {
                        // Nothing reads the others, which have no number.
                        let it = self.locals.get(*it as usize).copied().unwrap_or(*it);
                        self.put(&match it {
                            u32::MAX => Instruction::Drop,
                            it => Instruction::LocalSet(it),
                        });
                    }
                }
                Statement::Do(it, operands) => {
                    self.all(operands)?;
                    self.put(&renumbered(it, self.types));
                }
                Statement::Block(label, body) => {
                    self.put(&Instruction::Block(Empty));
                    self.within(Some(*label), body)?;
                    self.put(&Instruction::End);
                }
                Statement::Loop(label, body) => {
                    self.put(&Instruction::Loop(Empty));
                    self.within(Some(*label), body)?;
                    self.put(&Instruction::End);
                }
                Statement::If(condition, a, b) => {
                    if let ([Statement::Jump(label)], []) = (&a[..], &b[..]) {
                        self.expr(condition)?;
                        let depth = self.depth(*label)?;
                        self.put(&Instruction::BrIf(depth));
                        continue;
                    }
                    self.expr(condition)?;
                    self.put(&Instruction::If(Empty));
                    self.within(None, a)?;
                    if !b.is_empty() {
                        self.put(&Instruction::Else);
                        self.within(None, b)?;
                    }
                    self.put(&Instruction::End);
                }
                Statement::Switch(value, arms, last) => self.switch(value, arms, last)?,
                Statement::Jump(label) => {
                    let depth = self.depth(*label)?;
                    self.put(&Instruction::Br(depth));
                }
                Statement::Return(all) => {
                    self.all(all)?;
                    self.put(&Instruction::Return);
                }
                Statement::Unreachable => self.put(&Instruction::Unreachable),
            }
        }
        Ok(())
    }

    /// A block for each arm, one in the other, of which the innermost has the jump to the ends of them all.
    fn switch(
        &mut self,
        value: &Expr,
        arms: &[(Vec<u32>, Vec<Statement>)],
        last: &[Statement],
    ) -> Result<()> {
        use wasm_encoder::BlockType::Empty;
        let count = arms.len() as u32;
        for _ in 0..count + 2 {
            self.put(&Instruction::Block(Empty));
            self.labels.push(None);
        }
        self.expr(value)?;
        let most = arms
            .iter()
            .flat_map(|it| &it.0)
            .max()
            .map_or(0, |it| it + 1);
        let mut table = vec![count; most as usize];
        for (arm, (keys, _)) in arms.iter().enumerate() {
            keys.iter().for_each(|&it| table[it as usize] = arm as u32);
        }
        self.put(&Instruction::BrTable(table.into(), count));
        let bodies = arms.iter().map(|it| &it.1[..]).chain([last]);
        for (at, body) in bodies.enumerate() {
            self.labels.pop();
            self.put(&Instruction::End);
            self.statements(body)?;
            if at as u32 != count && !ends(body) {
                self.put(&Instruction::Br(count - at as u32));
            }
        }
        self.labels.pop();
        self.put(&Instruction::End);
        Ok(())
    }
}

/// How often each local is set and read.
#[derive(Clone, Copy, Default)]
struct Uses {
    sets: u32,
    reads: u32,
}

fn count(body: &[Statement], uses: &mut [Uses]) {
    for it in body {
        for operand in it.operands() {
            operand.each(&mut |it| {
                if let Expr::Local(it) = it {
                    uses[*it as usize].reads += 1;
                }
            });
        }
        for &to in it.sets().iter().filter(|it| **it != u32::MAX) {
            uses[to as usize].sets += 1;
        }
        it.bodies().into_iter().for_each(|it| count(it, uses));
    }
}

/// Drops what nothing reads, and has the one reader of a value take it from the stack. Neither changes what a function does.
pub fn tidy(function: &mut Function) {
    loop {
        let mut uses = vec![Uses::default(); function.locals.len()];
        count(&function.body, &mut uses);
        for it in uses.iter_mut().take(function.parameters.len()) {
            it.sets += 1;
        }
        let mut is_changed = false;
        spread(
            &mut function.body,
            &uses,
            &mut HashMap::new(),
            &mut is_changed,
        );
        // Those that it reads instead have more readers now.
        uses.fill(Uses::default());
        count(&function.body, &mut uses);
        for it in uses.iter_mut().take(function.parameters.len()) {
            it.sets += 1;
        }
        tidied(&mut function.body, &uses, &mut is_changed);
        if !is_changed {
            return;
        }
    }
}

fn is_same(a: &Expr, b: u32) -> bool {
    matches!(a, Expr::Local(it) if *it == b)
}

fn all_sets(body: &[Statement], found: &mut HashSet<u32>) {
    for it in body {
        found.extend(it.sets());
        it.bodies().into_iter().for_each(|it| all_sets(it, found));
    }
}

/// Has the readers of a local that is only ever set to a constant, or to a local that keeps its value, read that instead.
fn spread(
    body: &mut [Statement],
    uses: &[Uses],
    known: &mut HashMap<u32, Expr>,
    is_changed: &mut bool,
) {
    fn put(expr: &mut Expr, known: &HashMap<u32, Expr>, is_changed: &mut bool) {
        match expr {
            Expr::Local(it) => {
                if let Some(it) = known.get(it) {
                    *expr = it.clone();
                    *is_changed = true;
                }
            }
            Expr::Op(_, all) | Expr::Call(_, all) => {
                all.iter_mut().for_each(|it| put(it, known, is_changed));
            }
            _ => {}
        }
    }
    let forget = |known: &mut HashMap<u32, Expr>, sets: &HashSet<u32>| {
        known.retain(|_, it| !matches!(it, Expr::Local(from) if sets.contains(from)));
    };
    for it in body {
        it.operands_mut()
            .into_iter()
            .for_each(|it| put(it, known, is_changed));
        if let Statement::Loop(_, inner) = it {
            // An earlier round of it may have set one.
            let mut sets = HashSet::new();
            all_sets(inner, &mut sets);
            forget(known, &sets);
        }
        for inner in it.bodies_mut() {
            // What a branch knows of another local needn't hold after it.
            let before: HashSet<u32> = known.keys().copied().collect();
            spread(inner, uses, known, is_changed);
            known.retain(|own, it| before.contains(own) || !matches!(it, Expr::Local(_)));
            let mut sets = HashSet::new();
            all_sets(inner, &mut sets);
            forget(known, &sets);
        }
        forget(known, &it.sets().iter().copied().collect());
        if let Statement::Set(to, value) = it
            && uses[*to as usize].sets == 1
        {
            let is_fixed = match value {
                Expr::Local(from) => uses[*from as usize].sets <= 1 && from != to,
                Expr::I32(_) | Expr::I64(_) | Expr::F32(_) | Expr::F64(_) | Expr::Null(_) => true,
                _ => false,
            };
            if is_fixed {
                known.insert(*to, value.clone());
            }
        }
    }
}

/// Puts `value` where the one read of `local` is, if all that runs before that in `expr` could as well run after it.
fn place(expr: &mut Expr, local: u32, value: &mut Option<Expr>, is_free: &mut bool) {
    if value.is_none() {
        return;
    }
    match expr {
        Expr::Local(it) if *it == local => {
            if *is_free && let Some(it) = value.take() {
                *expr = it;
            }
        }
        Expr::Op(it, all) => {
            for operand in all {
                place(operand, local, value, is_free);
            }
            let effect = of_instruction(it);
            let own = value.as_ref().map(Expr::effect).unwrap_or_default();
            if effect.reads && own.writes {
                *is_free = false;
            }
        }
        Expr::Call(_, all) => {
            for operand in all {
                place(operand, local, value, is_free);
            }
            let own = value.as_ref().map(Expr::effect).unwrap_or_default();
            if own.reads || own.writes {
                *is_free = false;
            }
        }
        _ => {}
    }
}

fn mentions(expr: &Expr, locals: &[u32]) -> bool {
    let mut found = false;
    expr.each(&mut |it| found |= matches!(it, Expr::Local(it) if locals.contains(it)));
    found
}

fn tidied(body: &mut Vec<Statement>, uses: &[Uses], is_changed: &mut bool) {
    let mut at = 0;
    while at < body.len() {
        for inner in body[at].bodies_mut() {
            tidied(inner, uses, is_changed);
        }
        let own = &body[at];
        // Nothing gets there.
        if own.ends() && at + 1 < body.len() {
            body.truncate(at + 1);
            *is_changed = true;
        }
        if let Statement::If(condition, a, b) = &mut body[at] {
            if a.is_empty() && b.is_empty() && !condition.effect().writes {
                body.remove(at);
                *is_changed = true;
                continue;
            }
            if a.is_empty() {
                let not = std::mem::replace(condition, Expr::I32(0));
                *condition = Expr::Op(Instruction::I32Eqz, vec![not]);
                std::mem::swap(a, b);
                *is_changed = true;
            }
        }
        if let Statement::Call(to, ..) = &mut body[at] {
            for it in to.iter_mut() {
                if *it != u32::MAX && uses[*it as usize].reads == 0 {
                    *it = u32::MAX;
                }
            }
        }
        let Statement::Set(to, value) = &body[at] else {
            at += 1;
            continue;
        };
        let (to, effect) = (*to, value.effect());
        let own = uses[to as usize];
        if is_same(value, to) || (own.reads == 0 && !effect.writes) {
            body.remove(at);
            *is_changed = true;
            continue;
        }
        if own.reads == 0 && matches!(value, Expr::Call(..)) {
            let own = std::mem::replace(&mut body[at], Statement::Unreachable);
            if let Statement::Set(_, Expr::Call(function, operands)) = own {
                body[at] = Statement::Call(vec![u32::MAX], function, operands);
            }
            *is_changed = true;
        } else if own.reads == 1 && own.sets == 1 && moved(body, at, to, effect) {
            *is_changed = true;
            continue;
        }
        at += 1;
    }
}

/// Moves what the statement at `at` sets `local` to into its reader, a later statement here.
fn moved(body: &mut Vec<Statement>, at: usize, local: u32, effect: Effect) -> bool {
    let Statement::Set(_, value) = &body[at] else {
        return false;
    };
    let mut inputs = Vec::new();
    value.each(&mut |it| {
        if let Expr::Local(it) = it {
            inputs.push(*it);
        }
    });
    let value = value.clone();
    for next in at + 1..body.len() {
        let is_reader = body[next]
            .operands()
            .iter()
            .any(|it| mentions(it, &[local]));
        if is_reader {
            let mut value = Some(value);
            let mut is_free = true;
            for operand in body[next].operands_mut() {
                place(operand, local, &mut value, &mut is_free);
            }
            if value.is_some() {
                return false;
            }
            body.remove(at);
            return true;
        }
        let own = &body[next];
        // What it sets may be an input, and what it does may be what this one reads, or the other way around.
        let is_plain = matches!(
            own,
            Statement::Set(..) | Statement::Do(..) | Statement::Call(..)
        );
        let mut own_effect = Effect::default();
        for it in own.operands() {
            let it = it.effect();
            own_effect.reads |= it.reads;
            own_effect.writes |= it.writes;
        }
        own_effect.writes |= !matches!(own, Statement::Set(..));
        let clashes = effect.writes && (own_effect.reads || own_effect.writes)
            || effect.reads && own_effect.writes;
        if !is_plain || clashes || own.sets().iter().any(|it| inputs.contains(it)) {
            return false;
        }
    }
    false
}

/// The number of each local once those that nothing uses are gone, and the types of the others. Those that are used the most get
/// the numbers that take a byte.
pub fn numbered(function: &Function) -> (Vec<u32>, Vec<ValType>) {
    let mut uses = vec![Uses::default(); function.locals.len()];
    count(&function.body, &mut uses);
    let given = function.parameters.len();
    let mut types: Vec<(ValType, u32)> = Vec::new();
    let mut rest: Vec<usize> = Vec::new();
    for at in given..function.locals.len() {
        let own = uses[at].sets + uses[at].reads;
        if own == 0 {
            continue;
        }
        rest.push(at);
        match types.iter_mut().find(|it| it.0 == function.locals[at]) {
            Some(it) => it.1 += own,
            None => types.push((function.locals[at], own)),
        }
    }
    types.sort_by_key(|it| std::cmp::Reverse(it.1));
    let rank = |at: usize| types.iter().position(|it| it.0 == function.locals[at]);
    rest.sort_by_key(|&at| (rank(at), std::cmp::Reverse(uses[at].sets + uses[at].reads)));
    let mut numbers = vec![u32::MAX; function.locals.len()];
    (0..given).for_each(|it| numbers[it] = it as u32);
    for (number, &at) in rest.iter().enumerate() {
        numbers[at] = (given + number) as u32;
    }
    (
        numbers,
        rest.iter().map(|&at| function.locals[at]).collect(),
    )
}
