//! At 32 bits a restricted integer is a goal at its point of creation or write.
//! In particular, decoding a load supplies no such fact.

use crate::module::Module;
use crate::rope::Rope;
use crate::walk::{State, Step, Walk};
use rattle_ir::syntax::{Place, Projection, valid_interval};
use rattle_ir::types::{Id, Type};
use std::ops::Range;

impl Module<'_> {
    pub(crate) fn restriction(&mut self, ty: Id) -> Step<Option<Range<u128>>> {
        let shape = self.shape(ty)?;
        let Some(bounds) = shape.valid else {
            return Ok(None);
        };
        if !(1..=8).contains(&shape.size) || !self.integer_bytes(ty)? {
            return Err(format!(
                "unsupported wasm32 repr.valid on {}: expected integers without padding",
                self.types.name(ty)
            )
            .into());
        }
        let range = valid_interval(bounds, shape.size);
        Ok((range != (0..1u128 << (8 * shape.size))).then_some(range))
    }

    fn integer_bytes(&mut self, ty: Id) -> Step<bool> {
        match *self.types.get(ty) {
            Type::Int(_) | Type::Isize | Type::Usize => Ok(true),
            Type::Array(element, _) => self.integer_bytes(element),
            _ => {
                let Some(fields) = self.fields(ty)? else {
                    return Ok(false);
                };
                let mut size = 0;
                for field in fields {
                    if !self.integer_bytes(field)? {
                        return Ok(false);
                    }
                    size += self.shape(field)?.size;
                }
                Ok(size == self.shape(ty)?.size)
            }
        }
    }
}

impl Walk<'_, '_> {
    pub(crate) fn guard_valid(&mut self, state: &mut State, ty: Id, bytes: &Rope) -> Step<()> {
        let Some(range) = self.m.restriction(ty)? else {
            return Ok(());
        };
        let (value, holes) = bytes.whole(&mut self.m.terms)?;
        if !holes.is_empty() || bytes.len() != self.shape(ty)?.size {
            return Err(
                format!("incomplete repr.valid bytes for {}", self.m.types.name(ty)).into(),
            );
        }
        self.mark(state, value);
        let terms = &mut self.m.terms;
        let width = terms.width(value);
        let low = terms.constant(range.start, width);
        let high = terms.constant(range.end - 1, width);
        let below = terms.less(false, value, low);
        let above = terms.less(false, high, value);
        let outside = terms.or(below, above);
        let holds = terms.not(outside);
        let name = self.m.types.name(ty);
        self.traps_unless(state, holds, 1, &|| format!("repr.valid of {name}"))
    }

    /// Descend through the destination layout, never assuming that a niche stands for a payload.
    pub(crate) fn restricted_parts(&mut self, state: &mut State, ty: Id, bytes: &Rope) -> Step<()> {
        if !self.has_restriction(ty)? {
            return Ok(());
        }
        self.guard_valid(state, ty, bytes)?;
        if let Type::Array(element, count) = *self.m.types.get(ty) {
            let size = self.shape(element)?.size;
            for index in 0..count {
                let part = bytes.part(&mut self.m.terms, index * size, size)?;
                self.restricted_parts(state, element, &part)?;
            }
        } else {
            // A niche-bearing enum selects whether its payload exists. Its
            // discriminant/niche is checked by the enum's ordinary MIR path,
            // so never treat a payload check as unconditional here.
            let Some(fields) = self.m.fields(ty)? else {
                return Ok(());
            };
            let shape = self.shape(ty)?;
            for (field, &at) in fields.into_iter().zip(&shape.offsets[0]) {
                let size = self.shape(field)?.size;
                let part = bytes.part(&mut self.m.terms, at, size)?;
                self.restricted_parts(state, field, &part)?;
            }
        }
        Ok(())
    }

    pub(crate) fn reject_enum_restrictions(&mut self, ty: Id) -> Step<()> {
        match self.m.types.get(ty).clone() {
            Type::Array(element, len) if len != 0 => self.reject_enum_restrictions(element),
            Type::MaybeUninit(_) => Ok(()),
            Type::Named(path, args) => {
                let definition = self
                    .m
                    .types
                    .program
                    .definitions
                    .get(&path)
                    .ok_or_else(|| format!("the type {path} isn't in the input"))?;
                if definition.variants.len() > 1 || definition.repr.tag.is_some() {
                    if self.has_restriction(ty)? && !self.option_is_fully_valid(ty)? {
                        return Err(format!(
                            "unsupported wasm32 repr.valid transmute into enum {}",
                            self.m.types.name(ty)
                        )
                        .into());
                    }
                    return Ok(());
                }
                for field in self.m.types.variants(&path, &args)?.into_iter().flatten() {
                    self.reject_enum_restrictions(field)?;
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }

    fn is_option(&self, ty: Id) -> bool {
        matches!(self.m.types.get(ty), Type::Named(path, _) if path == "core::option::Option")
    }

    fn option_is_fully_valid(&mut self, ty: Id) -> Step<bool> {
        if !self.is_option(ty) {
            return Ok(false);
        }
        let Type::Named(path, args) = self.m.types.get(ty).clone() else {
            return Ok(false);
        };
        let variants = self.m.types.variants(&path, &args)?;
        if variants.len() != 2 || variants.iter().filter(|it| it.is_empty()).count() != 1 {
            return Ok(false);
        }
        let Some([payload]) = variants.iter().find(|it| it.len() == 1).map(Vec::as_slice) else {
            return Ok(false);
        };
        let Some(range) = self.restriction_through_wrappers(*payload)? else {
            return Ok(false);
        };
        let size = self.shape(*payload)?.size;
        Ok(self.shape(ty)?.size == size && range.start == 1 && range.end == 1u128 << (8 * size))
    }

    fn restriction_through_wrappers(&mut self, mut ty: Id) -> Step<Option<Range<u128>>> {
        loop {
            if let Some(range) = self.m.restriction(ty)? {
                return Ok(Some(range));
            }
            let Type::Named(path, args) = self.m.types.get(ty).clone() else {
                return Ok(None);
            };
            let variants = self.m.types.variants(&path, &args)?;
            let Some([field]) = variants.first().map(Vec::as_slice) else {
                return Ok(None);
            };
            if variants.len() != 1 || self.shape(*field)?.size != self.shape(ty)?.size {
                return Ok(None);
            }
            ty = *field;
        }
    }

    fn has_restriction(&mut self, ty: Id) -> Step<bool> {
        match self.m.types.get(ty).clone() {
            Type::Array(element, len) if len != 0 => self.has_restriction(element),
            Type::Named(path, args) => {
                if self.m.restriction(ty)?.is_some() {
                    return Ok(true);
                }
                for field in self.m.types.variants(&path, &args)?.into_iter().flatten() {
                    if self.has_restriction(field)? {
                        return Ok(true);
                    }
                }
                Ok(false)
            }
            _ => Ok(false),
        }
    }

    pub(crate) fn store_valid(
        &mut self,
        state: &mut State,
        place: &Place,
        bytes: &Rope,
    ) -> Step<()> {
        let mut ty = self.resolve(place.ty)?;
        for projection in &place.projections {
            let next = match projection {
                Projection::Field(variant, index) => self.field(ty, *variant, *index)?.0,
                Projection::Element(_) => match *self.m.types.get(ty) {
                    Type::Array(element, _) | Type::Simd(element, _) => element,
                    _ => return Err("no element in store".into()),
                },
                _ => continue,
            };
            self.guard_valid(state, ty, bytes)?;
            ty = next;
        }
        self.restricted_parts(state, ty, bytes)
    }
}
