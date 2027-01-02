//! How a call passes a value of each type, as `docs/mir2llvm.md` and its `form.rs` say. It is written anew from
//! those rules, and a mistake in it can only fail a check: both sides of each call are held to the same registers.

use crate::layout::Shape;
use crate::llvm::Ty;
use crate::module::Module;
use rattle_ir::syntax::Format;
use rattle_ir::types::{Id, Result, Type};
use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Bool,
    Unsigned,
    Signed,
    Float(Format),
    Pointer,
    NonNull,
}

/// A number of MIR's, with the bytes that it has in memory.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scalar {
    pub kind: Kind,
    pub bytes: u64,
}

impl Scalar {
    /// The bits that a term of it has.
    pub fn width(self) -> u32 {
        match self.kind {
            Kind::Bool => 1,
            _ => 8 * self.bytes as u32,
        }
    }

    pub fn is_signed(self) -> bool {
        self.kind == Kind::Signed
    }

    pub fn is_float(self) -> bool {
        matches!(self.kind, Kind::Float(_))
    }

    pub fn is_pointer(self) -> bool {
        matches!(self.kind, Kind::Pointer | Kind::NonNull)
    }

    /// The register of LLVM's for it.
    pub fn register(self) -> Ty {
        match self.kind {
            Kind::Bool => Ty::Int(1),
            Kind::Unsigned | Kind::Signed => Ty::Int(self.width()),
            Kind::Float(Format::F32) => Ty::Float,
            Kind::Float(Format::F64) => Ty::Double,
            Kind::Pointer | Kind::NonNull => Ty::Pointer,
        }
    }
}

/// A scalar or a vector within a value.
#[derive(Clone, Copy, Debug)]
pub struct Leaf {
    pub offset: u64,
    pub scalar: Scalar,
    pub lanes: Option<u64>,
    /// Whether any bytes will do, as within a `MaybeUninit`.
    pub is_any: bool,
}

impl Leaf {
    pub fn bytes(&self) -> u64 {
        self.scalar.bytes * self.lanes.unwrap_or(1)
    }

    pub fn register(&self) -> Ty {
        let one = self.scalar.register();
        match self.lanes {
            None => one,
            Some(count) => Ty::Vector(count as u32, Box::new(one)),
        }
    }
}

/// The most scalars of a value in registers.
const MOST_LEAVES: usize = 2;
/// The most words of any other value that a call passes in registers. Each has the size of a pointer.
const MOST_WORDS: u64 = 2;

pub struct Form {
    pub shape: Rc<Shape>,
    pub leaves: Option<Vec<Leaf>>,
    /// Each word's offset, bytes and register.
    pub words: Option<Vec<(u64, u64, Ty)>>,
}

impl Form {
    /// The registers for it, or `None` if a call passes its address.
    pub fn registers(&self) -> Option<Vec<Ty>> {
        if let Some(leaves) = &self.leaves {
            return Some(leaves.iter().map(Leaf::register).collect());
        }
        let words = self.words.as_ref()?;
        Some(words.iter().map(|it| it.2.clone()).collect())
    }
}

impl Module<'_> {
    pub fn shape(&mut self, id: Id) -> Result<Rc<Shape>> {
        self.layouts.of(&mut self.types, id)
    }

    pub fn scalar(&self, id: Id) -> Option<Scalar> {
        let word = self.llvm.target.pointer_bytes();
        let (kind, bytes) = match self.types.get(id) {
            Type::Bool => (Kind::Bool, 1),
            Type::Usize => (Kind::Unsigned, word),
            Type::Isize => (Kind::Signed, word),
            Type::Int(it) if it.is_signed() => (Kind::Signed, u64::from(it.bits() / 8)),
            Type::Int(it) => (Kind::Unsigned, u64::from(it.bits() / 8)),
            Type::Float(it) | Type::MaybeNan(it) => {
                (Kind::Float(*it), if *it == Format::F32 { 4 } else { 8 })
            }
            Type::RawPointer => (Kind::Pointer, word),
            Type::NonNull => (Kind::NonNull, word),
            _ => return None,
        };
        Some(Scalar { kind, bytes })
    }

    /// The lanes of a vector.
    pub fn lanes(&self, id: Id) -> Option<(Scalar, Id, u64)> {
        match *self.types.get(id) {
            Type::Simd(lane, count) => Some((self.scalar(lane)?, lane, count)),
            _ => None,
        }
    }

    /// The fields of a struct without a tag.
    pub fn fields(&mut self, id: Id) -> Result<Option<Vec<Id>>> {
        let Type::Named(path, arguments) = self.types.get(id).clone() else {
            return Ok(None);
        };
        let mut variants = self.types.variants(&path, &arguments)?;
        let has_tag = self.types.program.definitions[&path].repr.tag.is_some();
        Ok((variants.len() == 1 && !has_tag).then(|| variants.swap_remove(0)))
    }

    pub fn form(&mut self, id: Id) -> Result<Rc<Form>> {
        if let Some(it) = self.forms.get(&id) {
            return Ok(it.clone());
        }
        let shape = self.shape(id)?;
        let mut leaves = Vec::new();
        let is_flat = self.add_leaves(id, 0, &mut leaves)?;
        let mut words = None;
        let pointer = self.llvm.target.pointer_bytes();
        if !is_flat && shape.size <= MOST_WORDS * pointer {
            let mut pointers = Vec::new();
            self.add_pointers(id, 0, &mut pointers)?;
            let word = |at: u64| {
                let bytes = (shape.size - at).min(pointer);
                let ty = match bytes == pointer && pointers.contains(&at) {
                    true => Ty::Pointer,
                    false => Ty::Int(8 * bytes as u32),
                };
                (at, bytes, ty)
            };
            words = Some(
                (0..shape.size)
                    .step_by(pointer as usize)
                    .map(word)
                    .collect(),
            );
        }
        let form = Rc::new(Form {
            shape,
            leaves: is_flat.then_some(leaves),
            words,
        });
        self.forms.insert(id, form.clone());
        Ok(form)
    }

    fn add_leaves(&mut self, id: Id, offset: u64, into: &mut Vec<Leaf>) -> Result<bool> {
        if self.shape(id)?.size == 0 {
            return Ok(true);
        }
        let own = match self.lanes(id) {
            Some((scalar, _, count)) => Some((scalar, Some(count))),
            None => self.scalar(id).map(|it| (it, None)),
        };
        if let Some((scalar, lanes)) = own {
            into.push(Leaf {
                offset,
                scalar,
                lanes,
                is_any: false,
            });
            return Ok(into.len() <= MOST_LEAVES);
        }
        match self.types.get(id).clone() {
            Type::MaybeUninit(inner) => {
                let mut own = Vec::new();
                let is_flat = self.add_leaves(inner, offset, &mut own)?;
                let size = self.shape(id)?.size;
                let [mut only] = own[..] else {
                    return Ok(false);
                };
                if !is_flat || only.bytes() != size {
                    return Ok(false);
                }
                if only.scalar.kind == Kind::Bool {
                    only.scalar.kind = Kind::Unsigned;
                }
                only.is_any = true;
                into.push(only);
                Ok(into.len() <= MOST_LEAVES)
            }
            Type::Array(element, count) if count <= MOST_LEAVES as u64 => {
                let size = self.shape(element)?.size;
                for index in 0..count {
                    if !self.add_leaves(element, offset + index * size, into)? {
                        return Ok(false);
                    }
                }
                Ok(true)
            }
            _ => {
                let Some(fields) = self.fields(id)? else {
                    return Ok(false);
                };
                let shape = self.shape(id)?;
                for (field, at) in fields.into_iter().zip(&shape.offsets[0]) {
                    if !self.add_leaves(field, offset + at, into)? {
                        return Ok(false);
                    }
                }
                Ok(true)
            }
        }
    }

    /// Whether any variant of `id` contains a pointer scalar at any offset.
    pub fn contains_pointer(&mut self, id: Id) -> Result<bool> {
        if self.shape(id)?.size == 0 {
            return Ok(false);
        }
        match self.types.get(id).clone() {
            Type::RawPointer | Type::NonNull => Ok(true),
            Type::MaybeUninit(inner) => self.contains_pointer(inner),
            Type::Array(element, count) => Ok(count > 0 && self.contains_pointer(element)?),
            Type::Named(path, arguments) => {
                let variants = self.types.variants(&path, &arguments)?;
                for field in variants.into_iter().flatten() {
                    if self.contains_pointer(field)? {
                        return Ok(true);
                    }
                }
                Ok(false)
            }
            _ => Ok(false),
        }
    }

    /// Where any variant has a pointer.
    fn add_pointers(&mut self, id: Id, offset: u64, into: &mut Vec<u64>) -> Result<()> {
        match self.types.get(id).clone() {
            Type::RawPointer | Type::NonNull => into.push(offset),
            Type::MaybeUninit(inner) => self.add_pointers(inner, offset, into)?,
            Type::Array(element, count) => {
                let size = self.shape(element)?.size;
                if size != 0 && count != 0 && self.contains_pointer(element)? {
                    for index in 0..count {
                        self.add_pointers(element, offset + index * size, into)?;
                    }
                }
            }
            Type::Named(path, arguments) => {
                let shape = self.shape(id)?;
                let variants = self.types.variants(&path, &arguments)?;
                for (fields, offsets) in variants.iter().zip(&shape.offsets) {
                    for (field, at) in fields.iter().zip(offsets) {
                        self.add_pointers(*field, offset + at, into)?;
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// Whether any variant of `id` has a pointer scalar at byte offset `target`.
    pub fn has_pointer_at(&mut self, id: Id, target: u64) -> Result<bool> {
        if target >= self.shape(id)?.size {
            return Ok(false);
        }
        match self.types.get(id).clone() {
            Type::RawPointer | Type::NonNull => Ok(target == 0),
            Type::MaybeUninit(inner) => self.has_pointer_at(inner, target),
            Type::Array(element, count) => {
                let size = self.shape(element)?.size;
                if size == 0 || target / size >= count {
                    return Ok(false);
                }
                self.has_pointer_at(element, target % size)
            }
            Type::Named(path, arguments) => {
                let shape = self.shape(id)?;
                let variants = self.types.variants(&path, &arguments)?;
                for (fields, offsets) in variants.iter().zip(&shape.offsets) {
                    for (&field, &at) in fields.iter().zip(offsets) {
                        if target >= at && self.has_pointer_at(field, target - at)? {
                            return Ok(true);
                        }
                    }
                }
                Ok(false)
            }
            _ => Ok(false),
        }
    }

    /// All byte offsets where any variant of `id` has a pointer scalar.
    pub fn pointer_offsets(&mut self, id: Id) -> Result<Vec<u64>> {
        let mut offsets = Vec::new();
        self.add_pointers(id, 0, &mut offsets)?;
        offsets.sort_unstable();
        offsets.dedup();
        Ok(offsets)
    }
}
