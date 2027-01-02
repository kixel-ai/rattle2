//! The types of a program and their layouts, once nothing adds another.

use super::MonoTypeId;
use rattle_ir::layout::{Abi, Layout};
use rattle_ir::syntax::{Format, Int, Ty};
use rattle_ir::types::{Environment, Id, Result, Type, Types, lookup};
use std::collections::HashMap;
use std::sync::Arc;

/// Every type that the program has, and those that make them up.
#[derive(Debug)]
pub struct TypeTable {
    pub known: Primitives,
    types: Vec<Type>,
    ids: HashMap<Type, Id>,
    /// By type, the one that Rattle takes each for.
    same: Vec<Id>,
    /// By type, the field types of each variant.
    variants: Vec<Result<Vec<Vec<Id>>>>,
}

macro_rules! primitives {
    ($($name:ident: $ty:expr,)*) => {
        /// The types that every table has.
        #[derive(Clone, Copy, Debug)]
        pub struct Primitives {
            $(pub $name: MonoTypeId,)*
        }

        impl Primitives {
            fn new(types: &mut Types) -> Primitives {
                Primitives { $($name: types.intern($ty),)* }
            }
        }
    };
}

primitives! {
    unit: Type::Unit,
    bool: Type::Bool,
    usize: Type::Usize,
    isize: Type::Isize,
    pointer: Type::RawPointer,
    non_null: Type::NonNull,
    u8: Type::Int(Int::U8),
    u16: Type::Int(Int::U16),
    u32: Type::Int(Int::U32),
    u64: Type::Int(Int::U64),
    u128: Type::Int(Int::U128),
    i8: Type::Int(Int::I8),
    i16: Type::Int(Int::I16),
    i32: Type::Int(Int::I32),
    i64: Type::Int(Int::I64),
    i128: Type::Int(Int::I128),
    f32: Type::Float(Format::F32),
    f64: Type::Float(Format::F64),
    maybe_nan_f32: Type::MaybeNan(Format::F32),
    maybe_nan_f64: Type::MaybeNan(Format::F64),
}

/// What an `Arc` leads to: its counts, and then its value. MIR's pointers don't say so.
pub const INNER: &str = "std::sync::arc::ArcInner";

/// The types that lead to an [`INNER`] of their argument.
pub const COUNTED: [&str; 3] = [
    "std::sync::arc::Arc",
    "std::sync::arc::counts::Counts",
    "std::sync::arc::counts::Observer",
];

/// Takes all types that there are, and adds what backends ask of each: its fields, the one that Rattle takes it for, the array of a
/// vector's lanes, and what an `Arc` leads to. Nothing can add another one later.
pub(super) fn freeze(mut types: Types) -> (TypeTable, LayoutTable) {
    let known = Primitives::new(&mut types);
    let has_inner = types.program.definitions.contains_key(INNER);
    let (mut same, mut variants) = (Vec::new(), Vec::new());
    // Each can add more at the end, but none that nests deeper than what a program can have.
    while let Some(id) = types.nth(same.len()) {
        same.push(types.in_rattle(id));
        variants.push(match types.get(id).clone() {
            Type::Named(..) if types.nests_too_deeply(id) => {
                Err(format!("the type {} nests too deeply", types.name(id)))
            }
            Type::Named(path, arguments) => {
                if has_inner && COUNTED.contains(&&*path) {
                    types.intern(Type::Named(INNER.into(), arguments.clone()));
                }
                types.variants(&path, &arguments)
            }
            Type::Simd(lane, count) => {
                types.intern(Type::Array(lane, count));
                Err(format!("{} has no variants", types.name(id)))
            }
            _ => Err(format!("{} has no variants", types.name(id))),
        });
    }
    let mut all = Vec::new();
    while let Some(id) = types.nth(all.len()) {
        all.push(Abi::ALL.map(|it| types.layout(id, it)));
    }
    let (types, ids) = types.into_parts();
    let table = TypeTable {
        known,
        types,
        ids,
        same,
        variants,
    };
    (table, LayoutTable { all })
}

impl TypeTable {
    pub fn ids(&self) -> impl Iterator<Item = Id> + '_ {
        self.types.iter().map(|ty| self.ids[ty])
    }

    pub fn len(&self) -> usize {
        self.types.len()
    }

    pub fn is_empty(&self) -> bool {
        self.types.is_empty()
    }

    pub fn get(&self, id: MonoTypeId) -> &Type {
        &self.types[id.index()]
    }

    /// The number of a type that the program has.
    pub fn find(&self, ty: &Type) -> Result<MonoTypeId> {
        let own = self.ids.get(ty).copied();
        own.ok_or_else(|| format!("the program has no type {}", self.name_of(ty)))
    }

    /// As MIR would write it, for people. Two types can share one, since it ends early if it gets too long.
    pub fn name(&self, id: MonoTypeId) -> String {
        self.name_of(self.get(id))
    }

    fn name_of(&self, ty: &Type) -> String {
        let mut text = String::new();
        rattle_ir::types::write_name(&self.types, ty, &mut text);
        text
    }

    pub fn names(&self, arguments: &[MonoTypeId]) -> String {
        let mut text = String::new();
        rattle_ir::types::write_names(&self.types, arguments, &mut text);
        text
    }

    pub fn resolve(&self, ty: Ty, environment: &Environment) -> Result<MonoTypeId> {
        match ty.known() {
            Ok(it) => self.find(&it),
            Err(term) => lookup(environment, term),
        }
    }

    pub fn number(&self, id: MonoTypeId) -> Result<u64> {
        match self.get(id) {
            Type::Const(number) => Ok(*number),
            _ => Err(format!("{} isn't a number", self.name(id))),
        }
    }

    /// The field types of each variant of a struct or an enum.
    pub fn variants(&self, id: MonoTypeId) -> Result<&[Vec<MonoTypeId>]> {
        match &self.variants[id.index()] {
            Ok(it) => Ok(it),
            Err(error) => Err(error.clone()),
        }
    }

    /// Whether these are the same types. A pointer that isn't null is a pointer, and Rattle takes `usize` for `u64`.
    pub fn are_same(&self, left: &[MonoTypeId], right: &[MonoTypeId]) -> bool {
        let is_pointer = |it: Id| matches!(self.get(it), Type::RawPointer | Type::NonNull);
        left.len() == right.len()
            && left.iter().zip(right).all(|(&left, &right)| {
                left == right
                    || is_pointer(left) && is_pointer(right)
                    || self.same[left.index()] == self.same[right.index()]
            })
    }
}

/// Where the parts of each type lie, in the order of [`Abi::ALL`].
#[derive(Debug)]
pub struct LayoutTable {
    all: Vec<[Result<Arc<Layout>>; 3]>,
}

impl LayoutTable {
    /// In ABI order, for a backend that emits one program for all targets.
    pub fn all(&self, id: MonoTypeId) -> Result<[Arc<Layout>; 3]> {
        let [a, b, c] = self.all[id.index()].clone();
        Ok([a?, b?, c?])
    }

    pub fn get(&self, id: MonoTypeId, abi: impl Into<Abi>) -> Result<Arc<Layout>> {
        self.all[id.index()][abi.into() as usize].clone()
    }
}
