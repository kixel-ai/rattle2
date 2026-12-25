//! What memory is: structs and arrays of WebAssembly's garbage collector, and the module's own linear memory for what a host lends.
//!
//! Each value in memory that a pointer can lead to is one object, which stays the same however often a program stores there. So
//! whoever else has a pointer to it sees that, as in MIR. A store changes the object's fields, and a load copies them out:
//!
//! - An array of scalars is an array of those, and one of anything else is an array of structs. A slot that nothing was stored to
//!   may have none yet.
//! - A struct has the fields of the structs in it. But if the program takes the address of a field, that is an object of its own.
//! - An enum has the number of its variant, and slots that all variants share.

use crate::emit::Emitter;
use crate::ir::{self, Expr, Function, Statement, memory, reference};
use crate::shape::{Class, Leaf, Part, Shape, ShapeId, Unit};
use rattle_ir::plant;
use rattle_ir::syntax::{Format, Int};
use rattle_ir::typed::vars::Var;
use rattle_ir::types::Result;
use std::rc::Rc;
use wasm_encoder::{AbstractHeapType, FieldType, HeapType, Instruction as I, StorageType, ValType};

pub const EQ: HeapType = HeapType::Abstract {
    shared: false,
    ty: AbstractHeapType::Eq,
};

/// The locals or the fields for one part of a value.
#[derive(Clone, Debug, PartialEq)]
pub enum Rep {
    Plain(ValType),
    /// Something of the garbage collector's, and then an index there or an address.
    Pointer {
        block: Option<HeapType>,
        has_index: bool,
    },
}

impl Rep {
    pub fn types(&self) -> Vec<ValType> {
        match self {
            Rep::Plain(it) => vec![*it],
            Rep::Pointer { block, has_index } => {
                let block = block.map(|heap_type| {
                    ValType::Ref(wasm_encoder::RefType {
                        nullable: true,
                        heap_type,
                    })
                });
                let index = has_index.then_some(ValType::I32);
                block.into_iter().chain(index).collect()
            }
        }
    }
}

/// What a pointer is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Lead {
    /// Nothing says what is there, so it is just a number.
    Unknown,
    /// An address in linear memory.
    Linear(Leaf),
    /// An array and an index.
    Elements(u32),
    /// The struct itself.
    Object(u32),
}

/// A code for each part of a value, with one expression for each of its locals.
pub type Codes = Vec<Vec<Expr>>;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Slot {
    pub field: FieldType,
    pub is_signed: bool,
}

/// What a struct has of a value: where each field is among its slots.
#[derive(Debug)]
pub struct Memory {
    pub slots: Vec<Slot>,
    /// Whether the slots are just the locals of the value, in order.
    pub is_direct: bool,
    pub members: Vec<Vec<Piece>>,
}

impl Memory {
    fn zeros(&self) -> Vec<Expr> {
        let zero = |it: &Slot| match it.field.element_type {
            StorageType::Val(it) => ir::zero(it),
            _ => Expr::I32(0),
        };
        self.slots.iter().map(zero).collect()
    }
}

#[derive(Clone, Debug)]
pub struct Piece {
    pub slots: Vec<usize>,
    pub memory: Option<Rc<Memory>>,
    /// Whether the one slot has an object with the value.
    pub is_cell: bool,
}

/// Where a value is.
#[derive(Clone, Debug)]
pub enum Place {
    /// It has no size, or nothing is written yet.
    Nothing,
    Elements {
        array: u32,
        block: Expr,
        index: Expr,
    },
    Linear(Expr),
    Object {
        object: Expr,
        ty: u32,
        root: Rc<Memory>,
        slots: Vec<usize>,
        memory: Option<Rc<Memory>>,
    },
}

/// The statements of a function that is being written.
#[derive(Default)]
pub struct Code {
    pub locals: Vec<ValType>,
    pub statements: Vec<Statement>,
    pub labels: usize,
}

impl Code {
    pub fn push(&mut self, it: Statement) {
        self.statements.push(it);
    }

    pub fn local(&mut self, ty: ValType) -> u32 {
        self.locals.push(ty);
        self.locals.len() as u32 - 1
    }

    /// The value as one that can be read often.
    pub fn hold(&mut self, ty: ValType, value: Expr) -> Expr {
        if value.is_atom() && !matches!(value, Expr::Local(_)) {
            return value;
        }
        let to = self.local(ty);
        self.push(Statement::Set(to, value));
        Expr::Local(to)
    }

    /// The statements that `write` adds.
    pub fn within<T>(
        &mut self,
        write: impl FnOnce(&mut Code) -> Result<T>,
    ) -> Result<(Vec<Statement>, T)> {
        let outer = std::mem::take(&mut self.statements);
        let given = write(self);
        let own = std::mem::replace(&mut self.statements, outer);
        Ok((own, given?))
    }

    pub fn label(&mut self) -> usize {
        self.labels += 1;
        self.labels - 1
    }

    /// Runs `write` with each number below `count`, from the last one if `is_down` is so.
    pub fn each(
        &mut self,
        count: Expr,
        is_down: Expr,
        write: impl FnOnce(&mut Code, Expr) -> Result<()>,
    ) -> Result<()> {
        let round = self.local(ValType::I32);
        let count = self.hold(ValType::I32, count);
        self.push(Statement::Set(round, Expr::I32(0)));
        let (end, start) = (self.label(), self.label());
        let (mut body, ()) = self.within(|code| {
            let is_done = Expr::op(I::I32GeU, [Expr::Local(round), count.clone()]);
            code.push(Statement::If(is_done, vec![Statement::Jump(end)], vec![]));
            let up = Expr::Local(round);
            let at = match is_down {
                Expr::I32(0) => up,
                is_down => {
                    let last = Expr::op(I::I32Sub, [count, Expr::I32(1)]);
                    let down = Expr::op(I::I32Sub, [last, up.clone()]);
                    Expr::op(I::Select, [down, up, is_down])
                }
            };
            let at = code.hold(ValType::I32, at);
            write(code, at)
        })?;
        let next = Expr::op(I::I32Add, [Expr::Local(round), Expr::I32(1)]);
        body.push(Statement::Set(round, next));
        body.push(Statement::Jump(start));
        self.push(Statement::Block(end, vec![Statement::Loop(start, body)]));
        Ok(())
    }
}

/// Has the value of a part, which a variant shares with others, be what this one takes it for.
pub fn narrow(code: Vec<Expr>, whole: &Rep, own: &Rep) -> Result<Vec<Expr>> {
    // Whoever takes it says what it is.
    if whole == own || matches!(code[..], [Expr::Dangling(_)]) {
        return Ok(code);
    }
    let (
        Rep::Pointer { block, has_index },
        Rep::Pointer {
            block: own,
            has_index: own_index,
        },
    ) = (whole, own)
    else {
        return Err("a part of a value is of another kind".into());
    };
    let mut code = code.into_iter();
    let given = block.and_then(|_| code.next());
    let index = has_index.then(|| code.next()).flatten();
    let mut all = Vec::new();
    if let Some(ty) = *own {
        let given = given.ok_or("a pointer has no block")?;
        all.push(match *block == Some(ty) {
            true => given,
            false => Expr::op(I::RefCastNullable(ty), [given]),
        });
    }
    if *own_index {
        all.push(index.ok_or("a pointer has no index")?);
    }
    Ok(all)
}

/// The other way around.
pub fn widen(code: Vec<Expr>, own: &Rep, whole: &Rep) -> Result<Vec<Expr>> {
    if whole == own {
        return Ok(code);
    }
    let (
        Rep::Pointer {
            block: own,
            has_index: own_index,
        },
        Rep::Pointer { block, has_index },
    ) = (own, whole)
    else {
        return Err("a part of a value is of another kind".into());
    };
    let mut code = code.into_iter();
    let given = own.and_then(|_| code.next());
    let mut all = Vec::new();
    if let Some(ty) = *block {
        all.push(given.unwrap_or(Expr::Null(ty)));
    }
    if *has_index {
        all.push(match own_index {
            true => code.next().ok_or("a pointer has no index")?,
            false => Expr::I32(0),
        });
    }
    Ok(all)
}

fn slot(storage: StorageType, is_signed: bool) -> Slot {
    Slot {
        field: FieldType {
            element_type: storage,
            mutable: true,
        },
        is_signed,
    }
}

fn get(object: Expr, ty: u32, root: &Memory, at: usize) -> Expr {
    let (struct_type_index, field_index) = (ty, at as u32);
    let own = &root.slots[at];
    let it = match (own.field.element_type, own.is_signed) {
        (StorageType::Val(_), _) => I::StructGet {
            struct_type_index,
            field_index,
        },
        (_, true) => I::StructGetS {
            struct_type_index,
            field_index,
        },
        (_, false) => I::StructGetU {
            struct_type_index,
            field_index,
        },
    };
    Expr::op(it, [object])
}

fn set(object: Expr, ty: u32, at: usize, value: Expr) -> Statement {
    let it = I::StructSet {
        struct_type_index: ty,
        field_index: at as u32,
    };
    Statement::Do(it, vec![object, value])
}

pub fn is_null(it: Expr) -> Expr {
    Expr::op(I::RefIsNull, [it])
}

/// The most locals of a value that each load or store of one gets or sets by itself, and not in a function for all of them.
const FEW: usize = 4;

impl Emitter<'_, '_> {
    // ---- Types

    /// What a pointer leads to, and what the pointers there do.
    pub fn cell(&self, var: Var) -> Option<(ShapeId, u64, Vec<Var>)> {
        let own = self.vars.target(var)?;
        let there = self.vars.target(*own.vars.first()?)?;
        match there.unit {
            Unit::Cell { shape, bytes, .. } => Some((shape, bytes, there.vars.clone())),
            _ => None,
        }
    }

    pub fn is_linear(&self, var: Var) -> bool {
        let own = self.vars.target(var).and_then(|it| it.vars.get(1));
        let heap = own.and_then(|it| self.vars.target(*it));
        heap.is_some_and(|it| it.unit == Unit::Linear)
    }

    pub fn lead(&mut self, var: Var) -> Result<Lead> {
        let Some((shape, _, vars)) = self.cell(var) else {
            return Ok(Lead::Unknown);
        };
        if let (true, Shape::Leaf(leaf)) = (self.is_linear(var), &self.shapes.info(shape).shape) {
            return Ok(Lead::Linear(*leaf));
        }
        if self.is_linear(var) {
            return Err("no translation for anything but numbers in linear memory".into());
        }
        let is_scalar = matches!(
            self.shapes.info(shape).shape,
            Shape::Leaf(_) | Shape::Simd(_)
        );
        Ok(match is_scalar || self.vars.is_counted(var) {
            true => Lead::Elements(self.array_type(shape, &vars)?),
            false => Lead::Object(self.struct_type(shape, &vars)?),
        })
    }

    pub fn rep(&mut self, part: &Part, vars: &[Var]) -> Result<Rep> {
        let mut all = Vec::new();
        match part.class {
            Class::Plain(it) => return Ok(Rep::Plain(it)),
            Class::Pointer => {
                for &it in &part.pointers {
                    all.push(match self.lead(vars[it])? {
                        Lead::Unknown | Lead::Linear(_) => (None, true),
                        Lead::Elements(it) => (Some(HeapType::Concrete(it)), true),
                        Lead::Object(it) => (Some(HeapType::Concrete(it)), false),
                    });
                }
            }
            Class::Array => {
                for &(element, _, first) in &part.arrays {
                    let count = self.shapes.info(element).pointers;
                    let (_, element) = self.shapes.element(element);
                    let own = self.array_type(element, &vars[first..first + count])?;
                    all.push((Some(HeapType::Concrete(own)), false));
                }
            }
        }
        let blocks = all.iter().filter_map(|it| it.0);
        Ok(Rep::Pointer {
            block: blocks.reduce(|a, b| if a == b { a } else { EQ }),
            has_index: all.iter().any(|it| it.1),
        })
    }

    pub fn reps(&mut self, shape: ShapeId, vars: &[Var]) -> Result<Vec<Rep>> {
        let info = self.shapes.info(shape).clone();
        info.parts.iter().map(|it| self.rep(it, vars)).collect()
    }

    /// The locals of a value.
    pub fn value_types(&mut self, shape: ShapeId, vars: &[Var]) -> Result<Vec<ValType>> {
        let reps = self.reps(shape, vars)?;
        Ok(reps.iter().flat_map(Rep::types).collect())
    }

    /// The array whose elements are of this shape, which isn't an array's.
    pub fn array_type(&mut self, element: ShapeId, vars: &[Var]) -> Result<u32> {
        let key = format!("[{element:?}]{}", self.vars.key(vars));
        if let Some(&it) = self.gc.known.get(&key) {
            return Ok(it);
        }
        let own = self.gc.reserve(key);
        let storage = match self.shapes.info(element).shape {
            Shape::Leaf(leaf) => leaf.storage(),
            Shape::Simd(_) => StorageType::Val(ValType::V128),
            _ => StorageType::Val(reference(self.struct_type(element, vars)?)),
        };
        self.gc.types[own as usize] = Some(Defined::Array(slot(storage, false).field));
        Ok(own)
    }

    /// The struct for a value of this shape in memory.
    pub fn struct_type(&mut self, shape: ShapeId, vars: &[Var]) -> Result<u32> {
        let key = format!("{shape:?}{}", self.vars.key(vars));
        if let Some(&it) = self.gc.known.get(&key) {
            return Ok(it);
        }
        let own = self.gc.reserve(key);
        let memory = Rc::new(self.memory(shape, vars)?);
        let fields = memory.slots.iter().map(|it| it.field).collect();
        self.gc.types[own as usize] = Some(Defined::Struct(fields));
        self.gc.memories.insert(own, memory);
        Ok(own)
    }

    fn memory_of(&mut self, shape: ShapeId, vars: &[Var]) -> Result<Rc<Memory>> {
        let ty = self.struct_type(shape, vars)?;
        match self.gc.memories.get(&ty) {
            Some(it) => Ok(it.clone()),
            // It is being made right now, which only what a pointer leads to could want.
            None => Err("a type has itself as a field".into()),
        }
    }

    fn piece(
        &mut self,
        shape: ShapeId,
        vars: &[Var],
        is_taken: bool,
    ) -> Result<(Vec<Slot>, Option<Rc<Memory>>, bool)> {
        let info = self.shapes.info(shape).clone();
        Ok(match (&info.shape, is_taken) {
            (Shape::Leaf(leaf), false) => {
                (vec![slot(leaf.storage(), leaf.is_signed())], None, false)
            }
            (Shape::Simd(_), false) => (
                vec![slot(StorageType::Val(ValType::V128), false)],
                None,
                false,
            ),
            (Shape::Pointer, false) => {
                let types = self.value_types(shape, vars)?.into_iter();
                let slots = types.map(|it| slot(StorageType::Val(it), false));
                (slots.collect(), None, false)
            }
            (Shape::Leaf(_) | Shape::Simd(_) | Shape::Array(..), _) => {
                let (_, element) = self.shapes.element(shape);
                let ty = reference(self.array_type(element, vars)?);
                (vec![slot(StorageType::Val(ty), false)], None, true)
            }
            (Shape::Pointer | Shape::Fields { .. }, true) => {
                let ty = reference(self.struct_type(shape, vars)?);
                (vec![slot(StorageType::Val(ty), false)], None, true)
            }
            (Shape::Fields { .. }, false) => {
                let memory = Rc::new(self.memory(shape, vars)?);
                (memory.slots.clone(), Some(memory), false)
            }
        })
    }

    fn memory(&mut self, shape: ShapeId, vars: &[Var]) -> Result<Memory> {
        let info = self.shapes.info(shape).clone();
        let Shape::Fields { is_enum, .. } = info.shape else {
            let (slots, ..) = self.piece(shape, vars, false)?;
            return Ok(Memory {
                slots,
                is_direct: true,
                members: Vec::new(),
            });
        };
        let mut all = Vec::new();
        let mut is_direct = true;
        for (variant, members) in info.members.iter().enumerate() {
            let mut own = Vec::new();
            for (at, it) in members.iter().enumerate() {
                let is_taken = self.taken.contains(&(shape, variant, at));
                let count = self.shapes.info(it.shape).pointers;
                let vars = &vars[it.pointer..it.pointer + count];
                let piece = self.piece(it.shape, vars, is_taken)?;
                is_direct &= !piece.2 && piece.1.as_ref().is_none_or(|it| it.is_direct);
                own.push(piece);
            }
            all.push(own);
        }
        let mut slots = Vec::new();
        let mut pieces = Vec::new();
        if is_enum && is_direct {
            // Those of the value, whose parts the variants share already.
            let mut starts = Vec::new();
            for rep in self.reps(shape, vars)? {
                starts.push(slots.len()..slots.len() + rep.types().len());
                let types = rep.types().into_iter();
                slots.extend(types.map(|it| slot(StorageType::Val(it), false)));
            }
            for (members, own) in info.members.iter().zip(all) {
                let mut variant = Vec::new();
                for (member, (own, memory, _)) in members.iter().zip(own) {
                    // A part that other variants fill too can have a block or an index more.
                    let mut found = Vec::new();
                    let count = self.shapes.info(member.shape).pointers;
                    let vars = &vars[member.pointer..member.pointer + count];
                    let reps = self.reps(member.shape, vars)?;
                    for (rep, &part) in reps.iter().zip(&member.parts) {
                        let all = starts[part].clone();
                        found.extend(match rep {
                            Rep::Pointer {
                                block: None,
                                has_index: true,
                            } => vec![all.end - 1],
                            _ => all.take(rep.types().len()).collect(),
                        });
                    }
                    debug_assert_eq!(found.len(), own.len());
                    variant.push(Piece {
                        slots: found,
                        memory,
                        is_cell: false,
                    });
                }
                pieces.push(variant);
            }
            return Ok(Memory {
                slots,
                is_direct,
                members: pieces,
            });
        }
        if is_enum {
            slots.push(slot(StorageType::I8, false));
        }
        for own in all {
            let mut taken = vec![false; slots.len()];
            let mut variant = Vec::new();
            for (own, memory, is_cell) in own {
                let mut found = Vec::new();
                for it in own {
                    let is_reference = |it: &Slot| {
                        matches!(it.field.element_type, StorageType::Val(ValType::Ref(_)))
                    };
                    let is_free = |at: &usize| {
                        is_enum
                            && !taken[*at]
                            && (slots[*at] == it || is_reference(&slots[*at]) && is_reference(&it))
                    };
                    let first = (1..slots.len()).find(is_free);
                    let at = first.unwrap_or_else(|| {
                        slots.push(it);
                        taken.push(false);
                        slots.len() - 1
                    });
                    if slots[at] != it {
                        let any = ValType::Ref(wasm_encoder::RefType {
                            nullable: true,
                            heap_type: EQ,
                        });
                        slots[at] = slot(StorageType::Val(any), false);
                    }
                    taken[at] = true;
                    found.push(at);
                }
                variant.push(Piece {
                    slots: found,
                    memory,
                    is_cell,
                });
            }
            pieces.push(variant);
        }
        Ok(Memory {
            slots,
            is_direct,
            members: pieces,
        })
    }

    // ---- Functions for all that do the same

    /// The number of the function with this key, which `write` writes unless there is one. It gets the parameters.
    fn helper(
        &mut self,
        key: String,
        parameters: Vec<ValType>,
        results: Vec<ValType>,
        write: impl FnOnce(&mut Self, &mut Code, Vec<Expr>) -> Result<Vec<Expr>>,
    ) -> Result<usize> {
        if let Some(&it) = self.helpers.get(&key) {
            return Ok(it);
        }
        let number = self.functions.len();
        self.functions.push(Function::default());
        self.helpers.insert(key.clone(), number);
        let mut code = Code {
            locals: parameters.clone(),
            ..Code::default()
        };
        let given = (0..parameters.len() as u32).map(Expr::Local).collect();
        let all = write(self, &mut code, given)?;
        code.push(Statement::Return(all));
        self.functions[number] = Function {
            path: key,
            parameters,
            results,
            locals: code.locals,
            body: code.statements,
        };
        Ok(number)
    }

    /// The results of a call, in locals.
    pub fn call(
        &mut self,
        code: &mut Code,
        function: usize,
        results: &[ValType],
        given: Vec<Expr>,
    ) -> Vec<Expr> {
        let to: Vec<u32> = results.iter().map(|it| code.local(*it)).collect();
        match to[..] {
            [one] => code.push(Statement::Set(one, Expr::Call(function, given))),
            _ => code.push(Statement::Call(to.clone(), function, given)),
        }
        to.into_iter().map(Expr::Local).collect()
    }

    fn grouped(reps: &[Rep], all: Vec<Expr>) -> Codes {
        let mut all = all.into_iter();
        let count = |it: &Rep| it.types().len();
        reps.iter()
            .map(|it| all.by_ref().take(count(it)).collect())
            .collect()
    }

    pub fn zeros(&mut self, shape: ShapeId, vars: &[Var]) -> Result<Codes> {
        let reps = self.reps(shape, vars)?;
        let zeros = |it: &Rep| it.types().into_iter().map(ir::zero).collect();
        Ok(reps.iter().map(zeros).collect())
    }

    /// A new struct with a value.
    pub fn new_object(
        &mut self,
        code: &mut Code,
        shape: ShapeId,
        vars: &[Var],
        value: Codes,
    ) -> Result<Expr> {
        let ty = self.struct_type(shape, vars)?;
        let root = self.memory_of(shape, vars)?;
        let given: Vec<Expr> = value.into_iter().flatten().collect();
        if root.is_direct {
            return Ok(Expr::op(I::StructNew(ty), given));
        }
        if self.is_constant {
            let reps = self.reps(shape, vars)?;
            let value = Self::grouped(&reps, given);
            let mut slots = root.zeros();
            let all: Vec<usize> = (0..root.slots.len()).collect();
            let own = (&all[..], &mut slots[..]);
            self.fill(code, (shape, vars), &root, own, value, &mut Vec::new())?;
            return Ok(Expr::op(I::StructNew(ty), slots));
        }
        let key = format!("new {shape:?}{}", self.vars.key(vars));
        let types = self.value_types(shape, vars)?;
        let function = self.helper(key, types, vec![reference(ty)], |own, code, given| {
            let reps = own.reps(shape, vars)?;
            let value = Self::grouped(&reps, given);
            let mut slots = root.zeros();
            let mut later = Vec::new();
            let all: Vec<usize> = (0..root.slots.len()).collect();
            own.fill(
                code,
                (shape, vars),
                &root,
                (&all, &mut slots),
                value,
                &mut later,
            )?;
            let object = code.hold(reference(ty), Expr::op(I::StructNew(ty), slots));
            for (shape, vars, slots, memory, value) in later {
                let place = Place::Object {
                    object: object.clone(),
                    ty,
                    root: root.clone(),
                    slots,
                    memory: Some(memory),
                };
                own.store(code, &place, shape, &vars, value)?;
            }
            Ok(vec![object])
        })?;
        let given = self.call(code, function, &[reference(ty)], given);
        given.into_iter().next().ok_or("no object".into())
    }

    /// The first value of each slot of a struct. That of an enum with objects of its own is stored later.
    #[expect(clippy::type_complexity, reason = "nothing else has these")]
    fn fill(
        &mut self,
        code: &mut Code,
        (shape, vars): (ShapeId, &[Var]),
        memory: &Rc<Memory>,
        (at, slots): (&[usize], &mut [Expr]),
        value: Codes,
        later: &mut Vec<(ShapeId, Vec<Var>, Vec<usize>, Rc<Memory>, Codes)>,
    ) -> Result<()> {
        let info = self.shapes.info(shape).clone();
        if memory.is_direct {
            for (&at, it) in at.iter().zip(value.into_iter().flatten()) {
                slots[at] = it;
            }
            return Ok(());
        }
        let is_enum = matches!(info.shape, Shape::Fields { is_enum: true, .. });
        let variant = match (is_enum, value.first().map(|it| &it[..])) {
            (false, _) => 0,
            // Only a constant says now which variant it is.
            (true, Some([Expr::I32(tag)])) if self.is_constant => {
                slots[at[0]] = Expr::I32(*tag);
                *tag as usize
            }
            _ => {
                later.push((shape, vars.to_vec(), at.to_vec(), memory.clone(), value));
                return Ok(());
            }
        };
        let reps = self.reps(shape, vars)?;
        for (member, piece) in info.members[variant].iter().zip(&memory.members[variant]) {
            let count = self.shapes.info(member.shape).pointers;
            let vars = &vars[member.pointer..member.pointer + count];
            let own_reps = self.reps(member.shape, vars)?;
            let mut own: Codes = Vec::new();
            for (rep, &part) in own_reps.iter().zip(&member.parts) {
                own.push(narrow(value[part].clone(), &reps[part], rep)?);
            }
            let own_at: Vec<usize> = piece.slots.iter().map(|&it| at[it]).collect();
            if piece.is_cell {
                slots[own_at[0]] = self.new_cell(code, member.shape, vars, own)?;
            } else if let Some(memory) = &piece.memory {
                let own_at = (&own_at[..], &mut *slots);
                self.fill(code, (member.shape, vars), memory, own_at, own, later)?;
            } else {
                for (at, it) in own_at.into_iter().zip(own.into_iter().flatten()) {
                    slots[at] = it;
                }
            }
        }
        Ok(())
    }

    /// A new object with a value that is one of its own in a struct.
    pub fn new_cell(
        &mut self,
        code: &mut Code,
        shape: ShapeId,
        vars: &[Var],
        value: Codes,
    ) -> Result<Expr> {
        let info = self.shapes.info(shape).clone();
        let (count, element) = self.shapes.element(shape);
        match info.shape {
            Shape::Leaf(_) | Shape::Simd(_) => {
                let it = I::ArrayNewFixed {
                    array_type_index: self.array_type(element, vars)?,
                    array_size: 1,
                };
                Ok(Expr::Op(it, value.concat()))
            }
            Shape::Array(..) => {
                let block = value.concat().pop().ok_or("an array has no block")?;
                if self.is_constant {
                    let ty = self.array_type(element, vars)?;
                    return Ok(match block {
                        Expr::Null(_) => {
                            Expr::op(I::ArrayNewDefault(ty), [Expr::I32(count as i32)])
                        }
                        // Only this constant has it.
                        it => it,
                    });
                }
                self.copied((element, vars), count, block, Expr::I32(0))
            }
            _ => self.new_object(code, shape, vars, value),
        }
    }

    /// A new array with these elements of another one.
    fn copied(
        &mut self,
        (element, vars): (ShapeId, &[Var]),
        count: u64,
        block: Expr,
        index: Expr,
    ) -> Result<Expr> {
        let ty = self.array_type(element, vars)?;
        let key = format!("copied {ty} {count}");
        let types = vec![reference(ty), ValType::I32];
        let function = self.helper(key, types, vec![reference(ty)], |own, code, given| {
            let count = Expr::I32(count as i32);
            let new = Expr::op(I::ArrayNewDefault(ty), [count.clone()]);
            let new = code.hold(reference(ty), new);
            let [block, index] = &given[..] else {
                return Err("a copy takes two values".into());
            };
            // An array that nothing was stored to has no block.
            let there = Expr::op(I::I32Eqz, [is_null(block.clone())]);
            let (body, ()) = code.within(|code| {
                let to = (new.clone(), Expr::I32(0));
                let from = (block.clone(), index.clone());
                own.copy(code, (element, vars), to, from, count)
            })?;
            code.push(Statement::If(there, body, vec![]));
            Ok(vec![new])
        })?;
        Ok(Expr::Call(function, vec![block, index]))
    }

    /// Copies elements from one array to another or the same one. Each object there stays the one that it was.
    pub fn copy(
        &mut self,
        code: &mut Code,
        (element, vars): (ShapeId, &[Var]),
        to: (Expr, Expr),
        from: (Expr, Expr),
        count: Expr,
    ) -> Result<()> {
        let ty = self.array_type(element, vars)?;
        let shape = &self.shapes.info(element).shape;
        let given = vec![to.0, to.1, from.0, from.1, count];
        if matches!(shape, Shape::Leaf(_) | Shape::Simd(_)) {
            let it = I::ArrayCopy {
                array_type_index_dst: ty,
                array_type_index_src: ty,
            };
            some(code, it, given);
            return Ok(());
        }
        let key = format!("copy {element:?}{}", self.vars.key(vars));
        let int = ValType::I32;
        let types = vec![reference(ty), int, reference(ty), int, int];
        let function = self.helper(key, types, vec![], |own, code, given| {
            let [to, at, from, start, count] = &given[..] else {
                return Err("a copy takes five values".into());
            };
            // Upwards it would read what it wrote, if it goes to a later place in the same array.
            let is_later = plant!(
                Expr::op(I::I32GtS, [at.clone(), start.clone()]),
                "gc-overlap" => Expr::I32(0)
            );
            code.each(count.clone(), is_later, |code, round| {
                let index = |it: &Expr| Expr::op(I::I32Add, [it.clone(), round.clone()]);
                let object = reference(own.struct_type(element, vars)?);
                let there = Expr::op(I::ArrayGet(ty), [from.clone(), index(start)]);
                let there = code.hold(object, there);
                let place = own.object((element, vars), there.clone())?;
                let (store, ()) = code.within(|code| {
                    let value = own.load(code, &place, element, vars)?;
                    let place = Place::Elements {
                        array: ty,
                        block: to.clone(),
                        index: index(at),
                    };
                    own.store(code, &place, element, vars, value)
                })?;
                let gone = vec![to.clone(), index(at), there.clone()];
                let gone = vec![Statement::Do(I::ArraySet(ty), gone)];
                code.push(Statement::If(is_null(there), gone, store));
                Ok(())
            })?;
            Ok(vec![])
        })?;
        code.push(Statement::Call(vec![], function, given));
        Ok(())
    }

    /// The place that is all of a struct.
    pub fn object(&mut self, (shape, vars): (ShapeId, &[Var]), object: Expr) -> Result<Place> {
        let ty = self.struct_type(shape, vars)?;
        let root = self.memory_of(shape, vars)?;
        Ok(Place::Object {
            object,
            ty,
            slots: (0..root.slots.len()).collect(),
            memory: Some(root.clone()),
            root,
        })
    }

    /// The struct at an index, which is a new one if nothing was stored there. There is none without an array, or past its end,
    /// where a pointer can be that nothing uses.
    pub fn object_at(
        &mut self,
        (shape, vars): (ShapeId, &[Var]),
        block: Expr,
        index: Expr,
    ) -> Result<Expr> {
        let array = self.array_type(shape, vars)?;
        let ty = reference(self.struct_type(shape, vars)?);
        let key = format!("at {shape:?}{}", self.vars.key(vars));
        let types = vec![reference(array), ValType::I32];
        let function = self.helper(key, types, vec![ty], |own, code, given| {
            let nowhere = vec![Statement::Return(vec![ir::zero(ty)])];
            code.push(Statement::If(
                is_null(given[0].clone()),
                nowhere.clone(),
                vec![],
            ));
            let length = Expr::op(I::ArrayLen, [given[0].clone()]);
            let is_past = Expr::op(I::I32GeU, [given[1].clone(), length]);
            code.push(Statement::If(is_past, nowhere, vec![]));
            let there = Expr::op(I::ArrayGet(array), given.clone());
            let there = code.hold(ty, there);
            let (body, ()) = code.within(|code| {
                let zeros = own.zeros(shape, vars)?;
                let new = own.new_object(code, shape, vars, zeros)?;
                if let Expr::Local(it) = there {
                    code.push(Statement::Set(it, new));
                }
                let given = [given, vec![there.clone()]].concat();
                code.push(Statement::Do(I::ArraySet(array), given));
                Ok(())
            })?;
            code.push(Statement::If(is_null(there.clone()), body, vec![]));
            Ok(vec![there])
        })?;
        Ok(Expr::Call(function, vec![block, index]))
    }

    /// The place of a field.
    pub fn member(
        &mut self,
        code: &mut Code,
        place: Place,
        (shape, vars): (ShapeId, &[Var]),
        (variant, at): (usize, usize),
    ) -> Result<Place> {
        let place = match place {
            Place::Elements { block, index, .. } => {
                let ty = reference(self.struct_type(shape, vars)?);
                let object = self.object_at((shape, vars), block, index)?;
                let object = code.hold(ty, object);
                self.object((shape, vars), object)?
            }
            it => it,
        };
        let info = self.shapes.info(shape).clone();
        let member = &info.members[variant][at];
        let count = self.shapes.info(member.shape).pointers;
        let vars = &vars[member.pointer..member.pointer + count];
        let Place::Object {
            object,
            ty,
            root,
            slots,
            memory: Some(memory),
        } = place
        else {
            return Err("a field of what isn't a struct in memory".into());
        };
        let piece = &memory.members[variant][at];
        let slots: Vec<usize> = piece.slots.iter().map(|&it| slots[it]).collect();
        self.piece_at(code, (object, ty, root), slots, piece, (member.shape, vars))
    }

    /// The type of an object with a field that has its own.
    fn cell_type(&mut self, shape: ShapeId, vars: &[Var]) -> Result<u32> {
        match self.shapes.info(shape).shape {
            Shape::Pointer | Shape::Fields { .. } => self.struct_type(shape, vars),
            _ => {
                let (_, element) = self.shapes.element(shape);
                self.array_type(element, vars)
            }
        }
    }

    fn piece_at(
        &mut self,
        code: &mut Code,
        (object, ty, root): (Expr, u32, Rc<Memory>),
        slots: Vec<usize>,
        piece: &Piece,
        (shape, vars): (ShapeId, &[Var]),
    ) -> Result<Place> {
        if !piece.is_cell {
            return Ok(Place::Object {
                object,
                ty,
                root,
                slots,
                memory: piece.memory.clone(),
            });
        }
        let is_struct = matches!(
            self.shapes.info(shape).shape,
            Shape::Pointer | Shape::Fields { .. }
        );
        let own = self.cell_type(shape, vars)?;
        let there = get(object, ty, &root, slots[0]);
        let there =
            match root.slots[slots[0]].field.element_type == StorageType::Val(reference(own)) {
                true => there,
                false => Expr::op(I::RefCastNullable(HeapType::Concrete(own)), [there]),
            };
        let there = code.hold(reference(own), there);
        match is_struct {
            true => self.object((shape, vars), there),
            false => Ok(Place::Elements {
                array: own,
                block: there,
                index: Expr::I32(0),
            }),
        }
    }

    // ---- Loads and stores

    pub fn load(
        &mut self,
        code: &mut Code,
        place: &Place,
        shape: ShapeId,
        vars: &[Var],
    ) -> Result<Codes> {
        let info = self.shapes.info(shape).clone();
        let (count, element) = self.shapes.element(shape);
        match (place, &info.shape) {
            (Place::Nothing, _) => Err("a value without a size has a part".into()),
            (
                Place::Elements {
                    array,
                    block,
                    index,
                },
                Shape::Leaf(leaf),
            ) => {
                let it = match (leaf.storage(), leaf.is_signed()) {
                    (StorageType::Val(_), _) => I::ArrayGet(*array),
                    (_, true) => I::ArrayGetS(*array),
                    (_, false) => I::ArrayGetU(*array),
                };
                Ok(vec![vec![Expr::op(it, [block.clone(), index.clone()])]])
            }
            (
                Place::Elements {
                    array,
                    block,
                    index,
                },
                Shape::Simd(_),
            ) => {
                let it = I::ArrayGet(*array);
                Ok(vec![vec![Expr::op(it, [block.clone(), index.clone()])]])
            }
            (Place::Elements { block, index, .. }, Shape::Array(..)) => {
                let (block, index) = (block.clone(), index.clone());
                let new =
                    plant!(self.copied((element, vars), count, block, index)?, "gc-alias" => block);
                Ok(vec![vec![new]])
            }
            (
                Place::Elements {
                    array,
                    block,
                    index,
                },
                _,
            ) => {
                let ty = reference(self.struct_type(shape, vars)?);
                let there = Expr::op(I::ArrayGet(*array), [block.clone(), index.clone()]);
                let there = code.hold(ty, there);
                let place = self.object((shape, vars), there)?;
                self.load(code, &place, shape, vars)
            }
            (Place::Linear(at), Shape::Leaf(leaf)) => {
                Ok(vec![vec![linear_load(*leaf, at.clone())?]])
            }
            (Place::Linear(at), Shape::Array(..)) => {
                let new = self.copied_in(element, count, at.clone())?;
                Ok(vec![vec![new]])
            }
            (Place::Linear(_), _) => {
                Err("no translation for anything but numbers in linear memory".into())
            }
            (
                Place::Object {
                    object,
                    ty,
                    root,
                    slots,
                    memory,
                },
                own,
            ) => {
                let gets = |all: &[usize]| -> Vec<Expr> {
                    let own = all.iter().map(|&it| get(object.clone(), *ty, root, it));
                    own.collect()
                };
                let reps = self.reps(shape, vars)?;
                if let Shape::Array(..) = own {
                    return Err("an array has no object of its own".into());
                }
                let Some(memory) = memory
                    .as_ref()
                    .filter(|_| matches!(own, Shape::Fields { .. }))
                else {
                    // A slot that variants share can be of any object.
                    let mut all = Vec::new();
                    let types = reps.iter().flat_map(Rep::types);
                    for ((it, ty), &at) in gets(slots).into_iter().zip(types).zip(slots) {
                        let is_same = root.slots[at].field.element_type.unpack() == ty;
                        all.push(match ty {
                            ValType::Ref(to) if !is_same => {
                                Expr::op(I::RefCastNullable(to.heap_type), [it])
                            }
                            _ => it,
                        });
                    }
                    return Ok(vec![all]);
                };
                let types: Vec<ValType> = reps.iter().flat_map(Rep::types).collect();
                if types.len() > FEW || !memory.is_direct {
                    let key = format!("get {ty} {slots:?} {shape:?}{}", self.vars.key(vars));
                    let given = vec![object.clone()];
                    let own = vec![reference(*ty)];
                    let results = types.clone();
                    let function = self.helper(key, own, results, |own, code, given| {
                        let object = given[0].clone();
                        let all =
                            own.loaded(code, (object, *ty, root), slots, memory, (shape, vars))?;
                        Ok(all.concat())
                    })?;
                    let all = self.call(code, function, &types, given);
                    return Ok(Self::grouped(&reps, all));
                }
                self.loaded(
                    code,
                    (object.clone(), *ty, root),
                    slots,
                    memory,
                    (shape, vars),
                )
            }
        }
    }

    /// The parts of a struct or an enum in an object.
    fn loaded(
        &mut self,
        code: &mut Code,
        (object, ty, root): (Expr, u32, &Rc<Memory>),
        slots: &[usize],
        memory: &Rc<Memory>,
        (shape, vars): (ShapeId, &[Var]),
    ) -> Result<Codes> {
        let info = self.shapes.info(shape).clone();
        let reps = self.reps(shape, vars)?;
        if memory.is_direct {
            let mut all = Vec::new();
            let types = reps.iter().flat_map(Rep::types);
            for (&at, own) in slots.iter().zip(types) {
                let it = get(object.clone(), ty, root, at);
                all.push(match own {
                    ValType::Ref(to) if root.slots[at].field.element_type.unpack() != own => {
                        Expr::op(I::RefCastNullable(to.heap_type), [it])
                    }
                    _ => it,
                });
            }
            return Ok(Self::grouped(&reps, all));
        }
        let mut value: Codes = Vec::new();
        for it in &reps {
            let own = it.types().into_iter();
            value.push(own.map(|it| Expr::Local(code.local(it))).collect());
        }
        let is_enum = matches!(info.shape, Shape::Fields { is_enum: true, .. });
        let mut arms = Vec::new();
        for (variant, members) in info.members.iter().enumerate() {
            let (body, ()) = code.within(|code| {
                for (member, piece) in members.iter().zip(&memory.members[variant]) {
                    let count = self.shapes.info(member.shape).pointers;
                    let vars = &vars[member.pointer..member.pointer + count];
                    let own = piece.slots.iter().map(|&it| slots[it]).collect();
                    let from = (object.clone(), ty, root.clone());
                    let own_place = (member.shape, vars);
                    let place = self.piece_at(code, from, own, piece, own_place)?;
                    let own = self.load(code, &place, member.shape, vars)?;
                    let own_reps = self.reps(member.shape, vars)?;
                    for ((own, rep), &part) in own.into_iter().zip(&own_reps).zip(&member.parts) {
                        let own = widen(own, rep, &reps[part])?;
                        for (to, it) in value[part].iter().zip(own) {
                            if let Expr::Local(to) = to {
                                code.push(Statement::Set(*to, it));
                            }
                        }
                    }
                }
                Ok(())
            })?;
            arms.push((vec![variant as u32], body));
        }
        if !is_enum {
            code.statements.extend(arms.into_iter().flat_map(|it| it.1));
            return Ok(value);
        }
        if let Some(Expr::Local(to)) = value[0].first() {
            let tag = get(object, ty, root, slots[0]);
            code.push(Statement::Set(*to, tag));
        }
        let arms = arms.into_iter().filter(|it| !it.1.is_empty()).collect();
        code.push(Statement::Switch(value[0][0].clone(), arms, vec![]));
        Ok(value)
    }

    pub fn store(
        &mut self,
        code: &mut Code,
        place: &Place,
        shape: ShapeId,
        vars: &[Var],
        value: Codes,
    ) -> Result<()> {
        let info = self.shapes.info(shape).clone();
        let (count, element) = self.shapes.element(shape);
        match (place, &info.shape) {
            (Place::Nothing, _) => Err("a value without a size has a part".into()),
            (
                Place::Elements {
                    array,
                    block,
                    index,
                },
                Shape::Leaf(_) | Shape::Simd(_),
            ) => {
                let given = [vec![block.clone(), index.clone()], value.concat()].concat();
                code.push(Statement::Do(I::ArraySet(*array), given));
                Ok(())
            }
            (
                Place::Elements {
                    array,
                    block,
                    index,
                },
                Shape::Array(..),
            ) => {
                let from = value.concat().pop().ok_or("an array has no block")?;
                let from = code.hold(reference(*array), from);
                // One that nothing was stored to has no block.
                let there = Expr::op(I::I32Eqz, [is_null(from.clone())]);
                let (body, ()) = code.within(|code| {
                    let to = (block.clone(), index.clone());
                    let count = Expr::I32(count as i32);
                    self.copy(code, (element, vars), to, (from, Expr::I32(0)), count)
                })?;
                code.push(Statement::If(there, body, vec![]));
                Ok(())
            }
            (
                Place::Elements {
                    array,
                    block,
                    index,
                },
                _,
            ) => {
                let key = format!("put {shape:?}{}", self.vars.key(vars));
                let reps = self.reps(shape, vars)?;
                let mut types = vec![reference(*array), ValType::I32];
                types.extend(reps.iter().flat_map(Rep::types));
                let function = self.helper(key, types, vec![], |own, code, mut given| {
                    let value = Self::grouped(&reps, given.split_off(2));
                    let ty = reference(own.struct_type(shape, vars)?);
                    let there = Expr::op(I::ArrayGet(*array), given.clone());
                    let there = code.hold(ty, there);
                    let (new, ()) = code.within(|code| {
                        let new = own.new_object(code, shape, vars, value.clone())?;
                        given.push(new);
                        code.push(Statement::Do(I::ArraySet(*array), given));
                        Ok(())
                    })?;
                    let place = own.object((shape, vars), there.clone())?;
                    let (old, ()) =
                        code.within(|code| own.store(code, &place, shape, vars, value))?;
                    code.push(Statement::If(is_null(there), new, old));
                    Ok(vec![])
                })?;
                let given = [vec![block.clone(), index.clone()], value.concat()].concat();
                code.push(Statement::Call(vec![], function, given));
                Ok(())
            }
            (Place::Linear(at), Shape::Leaf(leaf)) => {
                let value = value.concat().pop().ok_or("a number has no value")?;
                code.push(linear_store(*leaf, at.clone(), value)?);
                Ok(())
            }
            (Place::Linear(_), _) => {
                Err("no translation for anything but numbers in linear memory".into())
            }
            (
                Place::Object {
                    object,
                    ty,
                    root,
                    slots,
                    memory,
                },
                own,
            ) => {
                let Some(memory) = memory
                    .as_ref()
                    .filter(|_| matches!(own, Shape::Fields { .. }))
                else {
                    for (&at, it) in slots.iter().zip(value.into_iter().flatten()) {
                        code.push(set(object.clone(), *ty, at, it));
                    }
                    return Ok(());
                };
                let types = self.value_types(shape, vars)?;
                if types.len() > FEW || !memory.is_direct {
                    let key = format!("set {ty} {slots:?} {shape:?}{}", self.vars.key(vars));
                    let own = [vec![reference(*ty)], types].concat();
                    let function = self.helper(key, own, vec![], |own, code, mut given| {
                        let reps = own.reps(shape, vars)?;
                        let value = Self::grouped(&reps, given.split_off(1));
                        let object = (given[0].clone(), *ty, root);
                        own.stored(code, object, slots, memory, (shape, vars), value)?;
                        Ok(vec![])
                    })?;
                    let given = [vec![object.clone()], value.concat()].concat();
                    code.push(Statement::Call(vec![], function, given));
                    return Ok(());
                }
                let object = (object.clone(), *ty, root);
                self.stored(code, object, slots, memory, (shape, vars), value)
            }
        }
    }

    fn stored(
        &mut self,
        code: &mut Code,
        (object, ty, root): (Expr, u32, &Rc<Memory>),
        slots: &[usize],
        memory: &Rc<Memory>,
        (shape, vars): (ShapeId, &[Var]),
        value: Codes,
    ) -> Result<()> {
        if memory.is_direct {
            for (&at, it) in slots.iter().zip(value.into_iter().flatten()) {
                code.push(set(object.clone(), ty, at, it));
            }
            return Ok(());
        }
        let info = self.shapes.info(shape).clone();
        let reps = self.reps(shape, vars)?;
        let is_enum = matches!(info.shape, Shape::Fields { is_enum: true, .. });
        if is_enum {
            code.push(set(object.clone(), ty, slots[0], value[0][0].clone()));
        }
        let mut arms = Vec::new();
        for (variant, members) in info.members.iter().enumerate() {
            let (body, ()) = code.within(|code| {
                for (member, piece) in members.iter().zip(&memory.members[variant]) {
                    let count = self.shapes.info(member.shape).pointers;
                    let vars = &vars[member.pointer..member.pointer + count];
                    let own_reps = self.reps(member.shape, vars)?;
                    let mut own = Vec::new();
                    for (rep, &part) in own_reps.iter().zip(&member.parts) {
                        own.push(narrow(value[part].clone(), &reps[part], rep)?);
                    }
                    let own_slots: Vec<usize> = piece.slots.iter().map(|&it| slots[it]).collect();
                    let at = own_slots[0];
                    let from = (object.clone(), ty, root.clone());
                    if !piece.is_cell {
                        let place =
                            self.piece_at(code, from, own_slots, piece, (member.shape, vars))?;
                        self.store(code, &place, member.shape, vars, own)?;
                        continue;
                    }
                    // An object that is there already stays, as something may have its address. One in an enum may be of another
                    // variant, or not be there yet.
                    let there = get(object.clone(), ty, root, at);
                    let own_type = self.cell_type(member.shape, vars)?;
                    let is_own =
                        root.slots[at].field.element_type == StorageType::Val(reference(own_type));
                    let is_kept = match is_own {
                        true => Expr::op(I::I32Eqz, [is_null(there)]),
                        false => Expr::op(I::RefTestNonNull(HeapType::Concrete(own_type)), [there]),
                    };
                    let (old, ()) = code.within(|code| {
                        let place =
                            self.piece_at(code, from, own_slots, piece, (member.shape, vars))?;
                        self.store(code, &place, member.shape, vars, own.clone())
                    })?;
                    let (new, ()) = code.within(|code| {
                        let new = self.new_cell(code, member.shape, vars, own)?;
                        code.push(set(object.clone(), ty, at, new));
                        Ok(())
                    })?;
                    code.push(Statement::If(is_kept, old, new));
                }
                Ok(())
            })?;
            arms.push((vec![variant as u32], body));
        }
        match is_enum {
            true => {
                let arms = arms.into_iter().filter(|it| !it.1.is_empty()).collect();
                code.push(Statement::Switch(value[0][0].clone(), arms, vec![]));
            }
            false => code.statements.extend(arms.into_iter().flat_map(|it| it.1)),
        }
        Ok(())
    }

    /// A new array with numbers of linear memory.
    fn copied_in(&mut self, element: ShapeId, count: u64, at: Expr) -> Result<Expr> {
        let Shape::Leaf(leaf) = self.shapes.info(element).shape else {
            return Err("no translation for anything but numbers in linear memory".into());
        };
        let ty = self.array_type(element, &[])?;
        let key = format!("from linear {ty} {count}");
        let results = vec![reference(ty)];
        let function = self.helper(key, vec![ValType::I32], results, |_, code, given| {
            let count = Expr::I32(count as i32);
            let new = Expr::op(I::ArrayNewDefault(ty), [count.clone()]);
            let new = code.hold(reference(ty), new);
            code.each(count, Expr::I32(0), |code, at| {
                let value = linear_load(leaf, element_of(leaf, given[0].clone(), at.clone()))?;
                code.push(Statement::Do(I::ArraySet(ty), vec![new.clone(), at, value]));
                Ok(())
            })?;
            Ok(vec![new])
        })?;
        Ok(Expr::Call(function, vec![at]))
    }

    /// Copies numbers between linear memory and arrays, or within the former.
    pub fn copy_linear(
        &mut self,
        code: &mut Code,
        element: ShapeId,
        (to, from): (Place, Place),
        count: Expr,
    ) -> Result<()> {
        let Shape::Leaf(leaf) = self.shapes.info(element).shape else {
            return Err("no translation for anything but numbers in linear memory".into());
        };
        let bytes = Expr::op(I::I32Mul, [count.clone(), Expr::I32(size(leaf) as i32)]);
        let int = ValType::I32;
        let (key, types, given) = match (&to, &from) {
            (Place::Linear(to), Place::Linear(from)) => {
                let it = I::MemoryCopy {
                    src_mem: 0,
                    dst_mem: 0,
                };
                let given = vec![to.clone(), from.clone(), bytes];
                code.push(Statement::Do(it, given));
                return Ok(());
            }
            (
                Place::Linear(to),
                Place::Elements {
                    array,
                    block,
                    index,
                },
            ) => (
                format!("to linear {array}"),
                vec![int, reference(*array), int, int],
                vec![to.clone(), block.clone(), index.clone(), count],
            ),
            (
                Place::Elements {
                    array,
                    block,
                    index,
                },
                Place::Linear(from),
            ) => (
                format!("linear to {array}"),
                vec![reference(*array), int, int, int],
                vec![block.clone(), index.clone(), from.clone(), count],
            ),
            _ => return Err("a copy between other places".into()),
        };
        let is_out = matches!(to, Place::Linear(_));
        let function = self.helper(key, types, vec![], |own, code, given| {
            code.each(given[3].clone(), Expr::I32(0), |code, round| {
                let index = |it: &Expr| Expr::op(I::I32Add, [it.clone(), round.clone()]);
                let array = own.array_type(element, &[])?;
                let (linear, block, start) = match is_out {
                    true => (&given[0], &given[1], &given[2]),
                    false => (&given[2], &given[0], &given[1]),
                };
                let there = Place::Linear(element_of(leaf, linear.clone(), round.clone()));
                let here = Place::Elements {
                    array,
                    block: block.clone(),
                    index: index(start),
                };
                let (to, from) = if is_out { (there, here) } else { (here, there) };
                let value = own.load(code, &from, element, &[])?;
                own.store(code, &to, element, &[], value)
            })?;
            Ok(vec![])
        })?;
        code.push(Statement::Call(vec![], function, given));
        Ok(())
    }

    /// The number of an enum's variant.
    pub fn tag_at(
        &mut self,
        code: &mut Code,
        place: &Place,
        shape: ShapeId,
        vars: &[Var],
    ) -> Result<Expr> {
        let place = match (place, &self.shapes.info(shape).shape) {
            (place, Shape::Leaf(_)) => {
                let codes = self.load(code, place, shape, vars)?;
                return codes.concat().pop().ok_or("a tag has no value".into());
            }
            (
                Place::Elements {
                    array,
                    block,
                    index,
                },
                _,
            ) => {
                let ty = reference(self.struct_type(shape, vars)?);
                let there = Expr::op(I::ArrayGet(*array), [block.clone(), index.clone()]);
                let there = code.hold(ty, there);
                self.object((shape, vars), there)?
            }
            (place, _) => place.clone(),
        };
        match place {
            Place::Object {
                object,
                ty,
                root,
                slots,
                ..
            } => Ok(get(object, ty, &root, slots[0])),
            _ => Err("an enum isn't in memory".into()),
        }
    }

    /// The order of the bytes at two places, as an `i8`.
    pub fn compare_bytes(&mut self, places: &[Place], count: Expr) -> Result<Expr> {
        let (mut key, mut types, mut given) = ("compare".to_string(), Vec::new(), Vec::new());
        for place in places {
            match place {
                Place::Linear(at) => {
                    key += " linear";
                    types.push(ValType::I32);
                    given.push(at.clone());
                }
                Place::Elements {
                    array,
                    block,
                    index,
                } => {
                    key += &format!(" {array}");
                    types.extend([reference(*array), ValType::I32]);
                    given.extend([block.clone(), index.clone()]);
                }
                _ => return Err("a comparison of nothing".into()),
            }
        }
        types.push(ValType::I32);
        given.push(count);
        let function = self.helper(key, types, vec![ValType::I32], |_, code, given| {
            let count = given.last().cloned().ok_or("a comparison has no length")?;
            code.each(count, Expr::I32(0), |code, round| {
                let mut all = given.iter();
                let mut next = || all.next().cloned().ok_or("a comparison has no place");
                let mut bytes = Vec::new();
                for place in places {
                    let byte = match place {
                        Place::Elements { array, .. } => {
                            let block = next()?;
                            let index = Expr::op(I::I32Add, [next()?, round.clone()]);
                            Expr::op(I::ArrayGetU(*array), [block, index])
                        }
                        _ => {
                            let at = Expr::op(I::I32Add, [next()?, round.clone()]);
                            linear_load(Leaf::Int(Int::U8), at)?
                        }
                    };
                    bytes.push(code.hold(ValType::I32, byte));
                }
                let differs = Expr::op(I::I32Ne, bytes.clone());
                let less = Expr::op(I::I32LtU, bytes);
                let order = Expr::op(I::Select, [Expr::I32(-1), Expr::I32(1), less]);
                let found = vec![Statement::Return(vec![order])];
                code.push(Statement::If(differs, found, vec![]));
                Ok(())
            })?;
            Ok(vec![Expr::I32(0)])
        })?;
        Ok(Expr::Call(function, given))
    }

    /// A vector of 16 bytes in an array. WebAssembly has no instruction for that.
    pub fn vector_of(&mut self, array: u32, block: Expr, start: i32) -> Result<Expr> {
        let key = format!("vector of {array}");
        let types = vec![reference(array), ValType::I32];
        let function = self.helper(key, types, vec![ValType::V128], |_, _, given| {
            let byte = |at: u8| {
                let index = Expr::op(I::I32Add, [given[1].clone(), Expr::I32(at.into())]);
                Expr::op(I::ArrayGetU(array), [given[0].clone(), index])
            };
            let first = Expr::op(I::I8x16Splat, [byte(0)]);
            let all = (1..16).fold(first, |all, at| {
                Expr::op(I::I8x16ReplaceLane(at), [all, byte(at)])
            });
            Ok(vec![all])
        })?;
        Ok(Expr::Call(function, vec![block, Expr::I32(start)]))
    }

    pub fn array_of(&mut self, array: u32, vectors: Vec<Expr>) -> Result<Expr> {
        let count = vectors.len();
        let key = format!("array of {count} vectors {array}");
        let types = vec![ValType::V128; count];
        let results = vec![reference(array)];
        let function = self.helper(key, types, results, |_, _, given| {
            let mut all = Vec::new();
            for it in &given {
                all.extend((0..16).map(|at| Expr::op(I::I8x16ExtractLaneU(at), [it.clone()])));
            }
            let it = I::ArrayNewFixed {
                array_type_index: array,
                array_size: all.len() as u32,
            };
            Ok(vec![Expr::Op(it, all)])
        })?;
        Ok(Expr::Call(function, vectors))
    }

    /// A function of the module's own that isn't of any MIR.
    pub fn support(
        &mut self,
        name: &str,
        parameters: &[ValType],
        results: &[ValType],
        write: impl FnOnce(&mut Self, &mut Code, Vec<Expr>) -> Result<Vec<Expr>>,
    ) -> Result<usize> {
        self.helper(name.into(), parameters.to_vec(), results.to_vec(), write)
    }
}

/// An instruction that does something to as many elements as its last operand says. A list without any may have no array, which is
/// a trap even for none.
pub fn some(code: &mut Code, it: I<'static>, mut given: Vec<Expr>) {
    let count = given.pop().unwrap_or(Expr::I32(0));
    let count = code.hold(ValType::I32, count);
    given.push(count.clone());
    let own = Statement::Do(it, given);
    code.push(match count {
        Expr::I32(1..) => own,
        _ => Statement::If(count, vec![own], vec![]),
    });
}

/// The type of a reference to a struct or an array.
pub fn object(ty: u32) -> ValType {
    reference(ty)
}

pub fn size(leaf: Leaf) -> u32 {
    match leaf {
        Leaf::Bool | Leaf::Tag(_) => 1,
        Leaf::Int(int) => int.bits() / 8,
        Leaf::Float(Format::F32) => 4,
        Leaf::Float(Format::F64) => 8,
    }
}

/// The address of an element.
pub fn element_of(leaf: Leaf, at: Expr, index: Expr) -> Expr {
    let by = match (size(leaf).trailing_zeros(), index) {
        (_, Expr::I32(0)) => return at,
        (0, it) => it,
        (shift, it) => Expr::op(I::I32Shl, [it, Expr::I32(shift as i32)]),
    };
    Expr::op(I::I32Add, [at, by])
}

pub fn linear_load(leaf: Leaf, at: Expr) -> Result<Expr> {
    // A host may lend memory at any address.
    let it = match leaf {
        Leaf::Bool | Leaf::Int(Int::U8) => I::I32Load8U(memory(0)),
        Leaf::Int(Int::I8) => I::I32Load8S(memory(0)),
        Leaf::Int(Int::U16) => I::I32Load16U(memory(0)),
        Leaf::Int(Int::I16) => I::I32Load16S(memory(0)),
        Leaf::Int(Int::U32 | Int::I32) => I::I32Load(memory(0)),
        Leaf::Int(Int::U64 | Int::I64) => I::I64Load(memory(0)),
        Leaf::Float(Format::F32) => I::F32Load(memory(0)),
        Leaf::Float(Format::F64) => I::F64Load(memory(0)),
        _ => return Err("no translation for an enum in linear memory".into()),
    };
    Ok(Expr::op(it, [at]))
}

pub fn linear_store(leaf: Leaf, at: Expr, value: Expr) -> Result<Statement> {
    let it = match (size(leaf), leaf) {
        (1, _) => I::I32Store8(memory(0)),
        (2, _) => I::I32Store16(memory(0)),
        (_, Leaf::Float(Format::F32)) => I::F32Store(memory(0)),
        (_, Leaf::Float(Format::F64)) => I::F64Store(memory(0)),
        (4, _) => I::I32Store(memory(0)),
        (8, _) => I::I64Store(memory(0)),
        _ => return Err("no translation for an enum in linear memory".into()),
    };
    Ok(Statement::Do(it, vec![at, value]))
}

#[derive(Clone, Debug, PartialEq)]
pub enum Defined {
    Struct(Vec<FieldType>),
    Array(FieldType),
}

/// The module's types, by the numbers that instructions have for them until the end.
#[derive(Default)]
pub struct Types {
    pub types: Vec<Option<Defined>>,
    known: std::collections::HashMap<String, u32>,
    memories: std::collections::HashMap<u32, Rc<Memory>>,
}

impl Types {
    fn reserve(&mut self, key: String) -> u32 {
        let own = self.types.len() as u32;
        self.types.push(None);
        self.known.insert(key, own);
        own
    }
}
