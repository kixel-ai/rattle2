//! How a value of each type is held: in registers if it has one or two scalars, and otherwise in memory.

use crate::code::{Kind, POINTER, Scalar};
use crate::emit::Emitter;
use rattle_ir::layout::{Layout, Width};
use rattle_ir::types::{Id, Result, Type};
use std::rc::Rc;

/// The numbers that a scalar in memory can have.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Valid {
    Any,
    /// 0 or 1.
    Bool,
    /// Not 0.
    NonNull,
}

/// A scalar in a value.
#[derive(Clone, Copy, Debug)]
pub struct Leaf {
    pub offset: u64,
    pub scalar: Scalar,
    pub valid: Valid,
}

/// How many scalars a value in registers has at most, as a slice does.
const MOST_LEAVES: usize = 2;

/// The bytes of a value in memory that a call still passes in registers.
const MOST_WORDS: u64 = 16;

pub struct Form {
    pub layout: Rc<Layout>,
    /// The scalars of a value in registers, by the numbers of the fields that they are in, or `None` if it is in memory.
    pub leaves: Option<Vec<Leaf>>,
    /// For a small one in memory, the registers that a call passes it in: each offset and type.
    pub words: Option<Vec<(u64, String)>>,
}

impl Form {
    /// The types of the registers that a call passes one in. `None` if it passes the address.
    pub fn registers(&self) -> Option<Vec<String>> {
        match (&self.leaves, &self.words) {
            (Some(leaves), _) => Some(leaves.iter().map(|it| it.scalar.text()).collect()),
            (None, Some(words)) => Some(words.iter().map(|it| it.1.clone()).collect()),
            (None, None) => None,
        }
    }
}

impl Emitter<'_, '_> {
    pub fn layout(&mut self, id: Id) -> Result<Rc<Layout>> {
        self.types.layout(id, Width::Bits64)
    }

    pub fn form(&mut self, id: Id) -> Result<Rc<Form>> {
        if let Some(it) = self.forms.get(&id) {
            return Ok(it.clone());
        }
        let layout = self.layout(id)?;
        let mut leaves = Vec::new();
        let is_flat = self.leaves(id, 0, &mut leaves)?;
        let mut words = None;
        if !is_flat && layout.size <= MOST_WORDS {
            // LLVM has to see a pointer as one, also where another variant has a number.
            let mut pointers = Vec::new();
            self.pointers(id, 0, &mut pointers)?;
            let word = |at: u64| match layout.size - at {
                8.. if pointers.contains(&at) => (at, "ptr".to_string()),
                left => (at, format!("i{}", 8 * left.min(8))),
            };
            words = Some((0..layout.size).step_by(8).map(word).collect());
        }
        let form = Rc::new(Form {
            layout,
            leaves: is_flat.then_some(leaves),
            words,
        });
        self.forms.insert(id, form.clone());
        Ok(form)
    }

    /// Adds the scalars of a value at this offset, or gives `false` if it is held in memory.
    fn leaves(&mut self, id: Id, offset: u64, into: &mut Vec<Leaf>) -> Result<bool> {
        let layout = self.layout(id)?;
        if layout.size == 0 {
            return Ok(true);
        }
        if let Some(scalar) = Scalar::of(self.types, id) {
            let valid = match self.types.get(id) {
                Type::NonNull => Valid::NonNull,
                _ if scalar.kind == Kind::Bool => Valid::Bool,
                _ => Valid::Any,
            };
            into.push(Leaf {
                offset,
                scalar,
                valid,
            });
            return Ok(into.len() <= MOST_LEAVES);
        }
        Ok(match self.types.get(id).clone() {
            // Its bytes may be anything, so only one that has no gaps can be in a register.
            Type::MaybeUninit(inner) => {
                let mut own = Vec::new();
                match (self.leaves(inner, offset, &mut own)?, own.as_slice()) {
                    (true, [only]) if only.scalar.bytes() == layout.size => {
                        into.push(Leaf {
                            scalar: only.scalar.stored(),
                            valid: Valid::Any,
                            ..*only
                        });
                        into.len() <= MOST_LEAVES
                    }
                    _ => false,
                }
            }
            Type::Array(element, len) if len <= MOST_LEAVES as u64 => {
                let size = self.layout(element)?.size;
                for index in 0..len {
                    if !self.leaves(element, offset + index * size, into)? {
                        return Ok(false);
                    }
                }
                true
            }
            Type::Named(path, arguments) if self.is_struct(id)? => {
                let fields = self.types.variants(&path, &arguments)?;
                for (field, at) in fields[0].iter().zip(&layout.offsets[0]) {
                    if !self.leaves(*field, offset + at, into)? {
                        return Ok(false);
                    }
                }
                true
            }
            _ => false,
        })
    }

    /// The offsets of the pointers in any variant of a small type.
    fn pointers(&mut self, id: Id, offset: u64, into: &mut Vec<u64>) -> Result<()> {
        if Scalar::of(self.types, id) == Some(POINTER) {
            into.push(offset);
            return Ok(());
        }
        match self.types.get(id).clone() {
            Type::MaybeUninit(inner) => self.pointers(inner, offset, into)?,
            Type::Array(element, len) => {
                let size = self.layout(element)?.size;
                // One of no size has no pointers, however long it is.
                for index in 0..len.min(MOST_WORDS) {
                    self.pointers(element, offset + index * size, into)?;
                }
            }
            Type::Named(path, arguments) => {
                let layout = self.layout(id)?;
                let variants = self.types.variants(&path, &arguments)?;
                for (fields, offsets) in variants.iter().zip(&layout.offsets) {
                    for (field, at) in fields.iter().zip(offsets) {
                        self.pointers(*field, offset + at, into)?;
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// Whether a type is a struct, which has no tag.
    pub fn is_struct(&self, id: Id) -> Result<bool> {
        let Type::Named(path, _) = self.types.get(id) else {
            return Ok(false);
        };
        let definition = self
            .types
            .program
            .definitions
            .get(path)
            .ok_or(format!("the type {path} isn't in the input"))?;
        Ok(definition.variants.len() == 1 && definition.repr.tag.is_none())
    }
}
