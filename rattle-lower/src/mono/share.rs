//! Structural equality for backends that give aggregates with the same fields a common representation.
//!
//! The program retains every identity. Only the code and storage types can be shared. In particular a witness,
//! a static and an addressed entry are never identified by the layout of what they point to.

use super::{CallTarget, ConstantTarget, FuncKind, LoweredUnit, MonoFuncId, Scope};
use rattle_ir::interface::NON_ZERO;
use rattle_ir::layout::Layout;
use rattle_ir::syntax::*;
use rattle_ir::types::{Id, Result, Type, lookup};
use std::collections::HashMap;
use std::rc::Rc;

/// Representatives in order of first use. The extra aliases are for size-sensitive narrow targets only.
/// On wide targets, keeping separate callers can make the difference between inlining a hot loop and calling it.
pub struct Sharing {
    types: Vec<Id>,
    pointers: HashMap<Id, bool>,
    wide: Vec<MonoFuncId>,
    narrow: Vec<MonoFuncId>,
}

impl Sharing {
    pub fn has_pointer(&self, id: Id) -> Result<bool> {
        self.pointers
            .get(&id)
            .copied()
            .ok_or_else(|| format!("no pointer information for {id:?}"))
    }

    pub fn ty(&self, id: Id) -> Id {
        self.types[id.index()]
    }

    pub fn function(&self, id: MonoFuncId) -> MonoFuncId {
        self.wide[id.index()]
    }

    pub fn narrow(&self, id: MonoFuncId) -> MonoFuncId {
        self.narrow[id.index()]
    }

    pub fn new(unit: &LoweredUnit, entries: &[String]) -> Self {
        let mut shapes = Storage::default();
        let types: Vec<_> = unit
            .program
            .types
            .ids()
            .map(|id| shapes.representative(unit, id))
            .collect();
        let mut bodies = HashMap::new();
        let mut wide = Vec::new();
        let mut narrow = Vec::new();
        for (id, function) in unit.program.functions() {
            let mut key = Key {
                unit,
                types: &types,
                ops: Vec::new(),
                calls: Vec::new(),
                queries: Vec::new(),
            };
            // Leave unsupported bodies for the backend to diagnose, including anything in an unopened scope.
            let supported = function.kind == FuncKind::Body
                && !entries.iter().any(|it| it == function.path)
                && key.body(&function.scope, function.source).is_ok();
            let unique = (!supported).then_some(id);
            let next = bodies.len();
            let shape = *bodies
                .entry((unique, function.source.hint, key.ops))
                .or_insert(next);
            let mut sizes = Vec::new();
            let mut asked = Vec::new();
            for (ty, size, values) in key.queries {
                asked.push((ty, size));
                sizes.push(if values == [values[0]; 3] {
                    Query::Type(ty, size)
                } else {
                    Query::Layout(values)
                });
            }
            wide.push((shape, asked, key.calls.clone()));
            narrow.push((shape, sizes, key.calls));
        }
        Self {
            types,
            pointers: shapes.pointers,
            wide: refine(wide),
            narrow: refine(narrow),
        }
    }
}

#[derive(PartialEq, Eq, Hash)]
enum Query {
    Type(Id, bool),
    Layout([u64; 3]),
}

/// Start with equal bodies, then split on callees until no class splits, including in recursive components.
fn refine<T: Eq + std::hash::Hash>(
    functions: Vec<(usize, Vec<T>, Vec<MonoFuncId>)>,
) -> Vec<MonoFuncId> {
    let mut classes = vec![MonoFuncId(0); functions.len()];
    loop {
        let mut first = HashMap::new();
        let next: Vec<_> = functions
            .iter()
            .enumerate()
            .map(|(at, (shape, queries, edges))| {
                let calls: Vec<_> = edges.iter().map(|it| classes[it.index()]).collect();
                *first
                    .entry((shape, queries, calls))
                    .or_insert(MonoFuncId(at))
            })
            .collect();
        if next == classes {
            return next;
        }
        classes = next;
    }
}

#[derive(Default)]
struct Storage {
    seen: HashMap<Id, Id>,
    known: HashMap<Shape, Id>,
    pointers: HashMap<Id, bool>,
    visiting: std::collections::HashSet<Id>,
}

#[derive(PartialEq, Eq, Hash)]
enum Shape {
    Leaf(Type),
    Blob([(u64, u64); 3], bool),
    Aggregate {
        representation: Representation,
        variants: Vec<Vec<Id>>,
    },
    Unique(Id),
}

#[derive(PartialEq, Eq, Hash)]
enum Representation {
    // A niche matters to an enclosing enum. It doesn't change a struct with the same storage fields.
    Struct(u64, Vec<usize>),
    Enum([Rc<Layout>; 3]),
}

impl Storage {
    /// Whether any of the type's bytes are a pointer's.
    fn has_pointer(&mut self, unit: &LoweredUnit, id: Id) -> Result<bool> {
        // Types that share a part could have it more often than we can count.
        if let Some(&it) = self.pointers.get(&id) {
            return Ok(it);
        }
        if !self.visiting.insert(id) {
            return Err(format!(
                "recursive storage for {}",
                unit.program.types.name(id)
            ));
        }
        let result = self.fields_have_pointer(unit, id);
        self.visiting.remove(&id);
        let found = result?;
        self.pointers.insert(id, found);
        Ok(found)
    }

    fn fields_have_pointer(&mut self, unit: &LoweredUnit, id: Id) -> Result<bool> {
        Ok(match unit.program.types.get(id).clone() {
            Type::RawPointer | Type::NonNull => true,
            Type::Array(inner, _) | Type::Simd(inner, _) | Type::MaybeUninit(inner) => {
                self.has_pointer(unit, inner)?
            }
            Type::Named(..) => {
                let mut any = false;
                for ty in unit.program.types.variants(id)?.concat() {
                    if self.has_pointer(unit, ty)? {
                        any = true;
                    }
                }
                any
            }
            _ => false,
        })
    }

    fn representative(&mut self, unit: &LoweredUnit, id: Id) -> Id {
        if let Some(&known) = self.seen.get(&id) {
            return known;
        }
        self.seen.insert(id, id);
        let shape = self.shape(unit, id).unwrap_or(Shape::Unique(id));
        let first = *self.known.entry(shape).or_insert(id);
        self.seen.insert(id, first);
        first
    }

    fn shape(&mut self, unit: &LoweredUnit, id: Id) -> Option<Shape> {
        let types = &unit.program.types;
        let ty = match types.get(id) {
            Type::NonNull => Type::RawPointer,
            Type::MaybeNan(it) => Type::Float(*it),
            Type::Array(inner, len) => Type::Array(self.representative(unit, *inner), *len),
            Type::MaybeUninit(_) => {
                let room = unit.layouts.all(id).ok()?.map(|it| (it.size, it.align));
                return Some(Shape::Blob(room, self.has_pointer(unit, id).ok()?));
            }
            Type::Simd(inner, len) => Type::Simd(self.representative(unit, *inner), *len),
            Type::Named(path, _) => {
                let layouts = unit.layouts.all(id).ok()?;
                self.has_pointer(unit, id).ok()?;
                // Storage equality propagates through aggregates to the keys of stores and
                // transmutes. A plain integer wrapper must never supply a checked one's body.
                if path == NON_ZERO || unit.non_zero_word(id).ok()? {
                    return Some(Shape::Unique(id));
                }
                let repr = &unit.program.source.definitions.get(path)?.repr;
                let fields = types.variants(id).ok()?;
                let representation = if fields.len() == 1 && repr.tag.is_none() {
                    let order = repr
                        .orders
                        .first()
                        .filter(|it| !it.is_empty())
                        .cloned()
                        .unwrap_or_else(|| (0..fields[0].len()).collect());
                    Representation::Struct(repr.align, order)
                } else {
                    Representation::Enum(layouts)
                };
                let variants = fields
                    .iter()
                    .map(|it| it.iter().map(|&id| self.representative(unit, id)).collect())
                    .collect();
                return Some(Shape::Aggregate {
                    representation,
                    variants,
                });
            }
            other => other.clone(),
        };
        Some(Shape::Leaf(ty))
    }
}

/// A body in which each use of a term is resolved, including uses in constants and place projections.
/// Operands are listed in MIR order. Nested scopes and variable-length lists have explicit boundaries.
struct Key<'a> {
    unit: &'a LoweredUnit<'a>,
    types: &'a [Id],
    ops: Vec<Op<'a>>,
    calls: Vec<MonoFuncId>,
    queries: Vec<(Id, bool, [u64; 3])>,
}

#[derive(PartialEq, Eq, Hash)]
enum Op<'a> {
    Statement,
    Type(Id),
    Local(usize),
    Constant(u128, Id),
    Parameters(usize),
    Assign(usize),
    Store,
    Bulk(usize, Bulk),
    Vector(usize),
    Call(usize),
    Indirect,
    Direct,
    Storage(usize),
    Cond,
    Switch,
    Cases(&'a [u128]),
    Block,
    Loop,
    End,
    Exit(usize),
    Return,
    Abort,
    Unreachable,
    Operand,
    Unary(Unary),
    Binary(Binary),
    MulAdd,
    Cast(Cast),
    Choose(Format),
    Construct(usize),
    Extract(usize, usize),
    Variant,
    Load,
    Address,
    VariantAt,
    Offset([u64; 3]),
    Stride(Id),
    Unaligned,
    NonNull,
    NonNullField(usize),
    /// The address leads into a NonZero whose type the projection erased.
    NonZero,
    Query,
    Number(u64),
    Read(usize, ConstantTarget),
    Static(&'a str),
    ThreadLocal(&'a str),
    Intrinsic(&'a Intrinsic),
    Each,
    Ones,
    FromArray,
    ToArray,
    Bitmask,
    Select(Mask),
    Fold(Binary),
    Shuffle(&'a [usize]),
    Swizzle,
    Rounds,
    Schedule,
}

impl<'a> Key<'a> {
    fn body(&mut self, scope: &Scope, function: &'a Function) -> Result<()> {
        scope.check_terms()?;
        self.ops.push(Op::Parameters(function.parameters));
        self.ty(scope, function.result)?;
        for ty in &scope.locals {
            self.ops.push(Op::Type(self.types[ty.clone()?.index()]));
        }
        self.statements(scope, function.body.as_ref().map_err(Clone::clone)?)
    }

    fn ty(&mut self, scope: &Scope, ty: Ty) -> Result<()> {
        let id = self.unit.program.types.resolve(ty, &scope.environment)?;
        self.ops.push(Op::Type(self.types[id.index()]));
        Ok(())
    }

    fn statements(&mut self, scope: &Scope, body: &'a [Statement]) -> Result<()> {
        for it in body {
            self.ops.push(Op::Statement);
            for operand in operands(it) {
                self.ops.push(match *operand {
                    Operand::Copy(i) => Op::Local(i),
                    Operand::Constant(bits, ty) => {
                        let id = self.unit.program.types.resolve(ty, &scope.environment)?;
                        Op::Constant(bits, self.types[id.index()])
                    }
                });
            }
            match it {
                Statement::Assign(i, value) => {
                    self.ops.push(Op::Assign(*i));
                    self.value(scope, value)?;
                }
                Statement::Store(place, _) => {
                    self.ops.push(Op::Store);
                    self.place(scope, place, false)?;
                }
                Statement::Bulk(i, op, _) => self.ops.push(Op::Bulk(*i, *op)),
                Statement::Vector(i, op) => {
                    self.ops.push(Op::Vector(*i));
                    let op = match op {
                        Vector::EachLane(value) | Vector::AllOnesIf(value) => {
                            self.ops.push(if matches!(op, Vector::EachLane(_)) {
                                Op::Each
                            } else {
                                Op::Ones
                            });
                            self.value(scope, value)?;
                            continue;
                        }
                        Vector::FromArray(_) => Op::FromArray,
                        Vector::ToArray(_) => Op::ToArray,
                        Vector::ToBitmask(_) => Op::Bitmask,
                        Vector::Select(mask, ..) => Op::Select(*mask),
                        Vector::Fold(op, ..) => Op::Fold(*op),
                        Vector::Shuffle(_, _, lanes) => Op::Shuffle(lanes),
                        Vector::Swizzle(..) => Op::Swizzle,
                        Vector::Sha256Rounds(..) => Op::Rounds,
                        Vector::Sha256Schedule(_) => Op::Schedule,
                    };
                    self.ops.push(op);
                }
                Statement::Call(i, callee, _) => {
                    self.ops.push(Op::Call(*i));
                    match scope.call(callee)? {
                        CallTarget::Direct(id) => {
                            self.calls.push(id);
                            self.ops.push(Op::Direct);
                        }
                        CallTarget::Indirect => self.ops.push(Op::Indirect),
                        CallTarget::Dispatch(_) => return Err("table dispatch".into()),
                    }
                }
                Statement::Storage(i, ty, inner) => {
                    self.ops.push(Op::Storage(*i));
                    self.ty(scope, *ty)?;
                    self.statements(scope, inner)?;
                }
                Statement::Cond(_, yes, no) => {
                    self.ops.push(Op::Cond);
                    self.statements(scope, yes)?;
                    self.statements(scope, no)?;
                }
                Statement::Switch(_, arms, otherwise) => {
                    self.ops.push(Op::Switch);
                    for (cases, inner) in arms {
                        self.ops.push(Op::Cases(cases));
                        self.statements(scope, inner)?;
                    }
                    self.statements(scope, otherwise)?;
                }
                Statement::Block(inner) | Statement::Loop(inner) => {
                    self.ops.push(if matches!(it, Statement::Loop(_)) {
                        Op::Loop
                    } else {
                        Op::Block
                    });
                    self.statements(scope, inner)?;
                }
                Statement::Exit(i) => self.ops.push(Op::Exit(*i)),
                Statement::Return(_) => self.ops.push(Op::Return),
                Statement::Abort => self.ops.push(Op::Abort),
                Statement::Unreachable => self.ops.push(Op::Unreachable),
                Statement::WithWitness(_) => return Err("witness".into()),
                Statement::ReadConstant(local, ..) => {
                    let target = scope.constant(it)?;
                    if matches!(target, ConstantTarget::Dispatch(_)) {
                        return Err("table dispatch".into());
                    }
                    self.ops.push(Op::Read(*local, target));
                }
            }
        }
        self.ops.push(Op::End);
        Ok(())
    }

    fn place(&mut self, scope: &Scope, place: &Place, address_only: bool) -> Result<Id> {
        let address = self.unit.address(scope, place)?;
        for step in address.steps {
            self.ops.push(match step {
                super::place::Step::Bytes(offset) => Op::Offset(offset),
                super::place::Step::Index(ty, _) => Op::Stride(self.types[ty.index()]),
            });
        }
        if !address_only {
            if address.inside_non_zero {
                self.ops.push(Op::NonZero);
            }
            if address.unaligned {
                self.ops.push(Op::Unaligned);
            }
            self.ops.push(Op::Type(self.types[address.ty.index()]));
        }
        Ok(address.ty)
    }

    fn value(&mut self, scope: &Scope, value: &'a Rvalue) -> Result<()> {
        let op = match value {
            Rvalue::Operand(_) => Op::Operand,
            Rvalue::Unary(op, ty, _) => {
                self.ty(scope, *ty)?;
                Op::Unary(*op)
            }
            Rvalue::Binary(op, ty, ..) => {
                self.ty(scope, *ty)?;
                Op::Binary(*op)
            }
            Rvalue::MulAdd(ty, _) => {
                self.ty(scope, *ty)?;
                Op::MulAdd
            }
            Rvalue::Cast(op, from, to, _) => {
                self.ty(scope, *from)?;
                self.ty(scope, *to)?;
                Op::Cast(*op)
            }
            Rvalue::ChooseBits(format, _) => Op::Choose(*format),
            Rvalue::Construct(ty, i, _) => {
                self.ty(scope, *ty)?;
                let types = &self.unit.program.types;
                let id = types.resolve(*ty, &scope.environment)?;
                match types.get(id) {
                    Type::Named(..) => {
                        for (at, &field) in types
                            .variants(id)?
                            .get(*i)
                            .ok_or("no variant")?
                            .iter()
                            .enumerate()
                        {
                            if field == types.known.non_null {
                                self.ops.push(Op::NonNullField(at));
                            }
                        }
                    }
                    Type::Array(field, _) | Type::Simd(field, _)
                        if *field == types.known.non_null =>
                    {
                        self.ops.push(Op::NonNull)
                    }
                    _ => {}
                }
                Op::Construct(*i)
            }
            Rvalue::Extract(_, i, j) => Op::Extract(*i, *j),
            Rvalue::VariantOf(_) => Op::Variant,
            Rvalue::Load(it) => {
                let ty = self.place(scope, it, false)?;
                if ty == self.unit.program.types.known.non_null {
                    self.ops.push(Op::NonNull);
                }
                Op::Load
            }
            Rvalue::AddressOf(it) => {
                let start = self.ops.len();
                self.place(scope, it, true)?;
                if start == self.ops.len() {
                    Op::Operand
                } else {
                    Op::Address
                }
            }
            Rvalue::VariantAt(it) => {
                self.place(scope, it, false)?;
                Op::VariantAt
            }
            Rvalue::SizeOf(ty) | Rvalue::AlignOf(ty) => {
                let id = self.unit.program.types.resolve(*ty, &scope.environment)?;
                let size = matches!(value, Rvalue::SizeOf(_));
                let values = self
                    .unit
                    .layouts
                    .all(id)?
                    .map(|it| if size { it.size } else { it.align });
                self.queries.push((self.types[id.index()], size, values));
                Op::Query
            }
            Rvalue::ConstValue(term) => Op::Number(
                self.unit
                    .program
                    .types
                    .number(lookup(&scope.environment, *term)?)?,
            ),
            Rvalue::StaticPointer(path) => Op::Static(path),
            Rvalue::ThreadLocalPointer(path) => Op::ThreadLocal(path),
            Rvalue::Intrinsic(it, types, _) => {
                for &ty in types {
                    self.ty(scope, ty)?;
                }
                Op::Intrinsic(it)
            }
            Rvalue::TablePointer(_)
            | Rvalue::IsSame(..)
            | Rvalue::FunctionPointer(_)
            | Rvalue::SizeFrom(_)
            | Rvalue::AlignFrom(_) => return Err("identity".into()),
        };
        self.ops.push(op);
        Ok(())
    }
}

#[cfg(test)]
mod test;
