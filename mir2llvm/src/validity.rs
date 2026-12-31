//! Checks on the bytes that MIR gives a restricted type on wasm32.

use crate::body::Body;
use crate::code::Kind;
use crate::emit::Emitter;
use crate::value::{self, Value};
use rattle_ir::syntax::{Place, Projection, valid_interval};
use rattle_ir::types::{Id, Result, Type};
use std::ops::Range;

pub(crate) struct Check {
    offset: u64,
    size: u64,
    range: Range<u128>,
}

impl Emitter<'_> {
    /// Only integer fields with no padding can be read as a single number.
    pub(crate) fn restriction(&self, ty: Id, offset: u64) -> Result<Option<Check>> {
        let Type::Named(path, _) = self.types.get(ty) else {
            return Ok(None);
        };
        let Some(bounds) = self.unit.program.source.definitions[path].repr.valid else {
            return Ok(None);
        };
        let size = self.layout(ty)?.size;
        if !(1..=8).contains(&size) || !self.integers(ty)? {
            return Err(format!(
                "unsupported wasm32 repr.valid on {path}: expected integers without padding"
            ));
        }
        let range = valid_interval(bounds, size);
        Ok((range != (0..1u128 << (8 * size))).then_some(Check {
            offset,
            size,
            range,
        }))
    }

    fn integers(&self, ty: Id) -> Result<bool> {
        match *self.types.get(ty) {
            Type::Usize | Type::Isize | Type::Int(_) => Ok(true),
            Type::Array(element, _) => self.integers(element),
            Type::Named(..) if self.is_struct(ty)? => {
                let mut used = 0;
                for &field in &self.types.variants(ty)?[0] {
                    if !self.integers(field)? {
                        return Ok(false);
                    }
                    used += self.layout(field)?.size;
                }
                Ok(used == self.layout(ty)?.size)
            }
            _ => Ok(false),
        }
    }

    /// Only expand an array if its element has checks. MaybeUninit carries no obligations.
    pub(crate) fn checks(&self, ty: Id, offset: u64, out: &mut Vec<Check>) -> Result<()> {
        let start = out.len();
        match *self.types.get(ty) {
            Type::Array(element, len) if len > 0 => {
                self.checks(element, offset, out)?;
                let end = out.len();
                if end > start {
                    let stride = self.layout(element)?.size;
                    for index in 1..len {
                        for i in start..end {
                            let own = &out[i];
                            out.push(Check {
                                offset: own.offset + index * stride,
                                size: own.size,
                                range: own.range.clone(),
                            });
                        }
                    }
                }
            }
            Type::MaybeUninit(_) => {}
            Type::Named(..) => {
                if let Some(check) = self.restriction(ty, offset)? {
                    out.push(check);
                }
                if !self.is_struct(ty)? {
                    return Ok(());
                }
                let layout = self.layout(ty)?;
                for (fields, offsets) in self.types.variants(ty)?.iter().zip(&layout.offsets) {
                    for (&field, at) in fields.iter().zip(offsets) {
                        self.checks(field, offset + at, out)?;
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }

    pub(crate) fn check_static(&self, ty: Id, at: u64, image: &[u8]) -> Result<()> {
        if let Some(check) = self.restriction(ty, at)? {
            let bytes = image
                .get(at as usize..(at + check.size) as usize)
                .ok_or("repr.valid outside static")?;
            let mut little = [0; 16];
            little[..bytes.len()].copy_from_slice(bytes);
            let value = u128::from_le_bytes(little);
            if !check.range.contains(&value) {
                return Err(format!(
                    "wasm32 static {value} outside repr.valid of {}",
                    self.types.name(ty)
                ));
            }
        }
        Ok(())
    }

    fn is_option(&self, ty: Id) -> bool {
        matches!(self.types.get(ty), Type::Named(path, _) if path == "core::option::Option")
    }

    fn option_is_fully_valid(&self, ty: Id) -> Result<bool> {
        if !self.is_option(ty) {
            return Ok(false);
        }
        let variants = self.types.variants(ty)?;
        if variants.len() != 2 || variants.iter().filter(|it| it.is_empty()).count() != 1 {
            return Ok(false);
        }
        let Some([payload]) = variants.iter().find(|it| it.len() == 1).map(Vec::as_slice) else {
            return Ok(false);
        };
        let Some(check) = self.restriction_through_wrappers(*payload)? else {
            return Ok(false);
        };
        let size = check.size;
        Ok(self.layout(ty)?.size == size
            && check.range.start == 1
            && check.range.end == 1u128 << (8 * size))
    }

    fn restriction_through_wrappers(&self, mut ty: Id) -> Result<Option<Check>> {
        loop {
            if let Some(check) = self.restriction(ty, 0)? {
                return Ok(Some(check));
            }
            if !matches!(self.types.get(ty), Type::Named(..)) || !self.is_struct(ty)? {
                return Ok(None);
            }
            let variants = self.types.variants(ty)?;
            let Some([field]) = variants.first().map(Vec::as_slice) else {
                return Ok(None);
            };
            if variants.len() != 1 || self.layout(*field)?.size != self.layout(ty)?.size {
                return Ok(None);
            }
            ty = *field;
        }
    }

    pub(crate) fn reject_enum_restrictions(&self, ty: Id) -> Result<()> {
        match *self.types.get(ty) {
            Type::Array(element, len) if len != 0 => self.reject_enum_restrictions(element),
            Type::MaybeUninit(_) => Ok(()),
            Type::Named(..) if !self.is_struct(ty)? => {
                if self.has_restriction(ty)? && !self.option_is_fully_valid(ty)? {
                    return Err(format!(
                        "unsupported wasm32 repr.valid transmute into enum {}",
                        self.types.name(ty)
                    ));
                }
                Ok(())
            }
            Type::Named(..) => self
                .types
                .variants(ty)?
                .iter()
                .flatten()
                .try_for_each(|field| self.reject_enum_restrictions(*field)),
            _ => Ok(()),
        }
    }

    fn has_restriction(&self, ty: Id) -> Result<bool> {
        match *self.types.get(ty) {
            Type::Array(element, len) if len != 0 => self.has_restriction(element),
            Type::MaybeUninit(_) => Ok(false),
            Type::Named(..) => {
                if self.restriction(ty, 0)?.is_some() {
                    return Ok(true);
                }
                self.types
                    .variants(ty)?
                    .iter()
                    .flatten()
                    .try_fold(false, |found, field| {
                        Ok(found || self.has_restriction(*field)?)
                    })
            }
            _ => Ok(false),
        }
    }
}

impl Body<'_, '_> {
    /// A projected write must replace every byte of each restricted ancestor.
    pub(crate) fn store_checks(&mut self, place: &Place, out: &mut Vec<Check>) -> Result<()> {
        let mut ty = self.resolve(place.ty)?;
        for projection in &place.projections {
            let next = match projection {
                Projection::Field(variant, index) => {
                    self.emitter
                        .parts(ty, *variant)?
                        .get(*index)
                        .ok_or("missing store field")?
                        .0
                }
                Projection::Element(_) => match *self.emitter.types.get(ty) {
                    Type::Array(element, _) | Type::Simd(element, _) => element,
                    _ => return Err("no element in store".into()),
                },
                _ => continue,
            };
            if let Some(check) = self.emitter.restriction(ty, 0)? {
                out.push(check);
            }
            if !out.is_empty() && self.emitter.layout(next)?.size != self.emitter.layout(ty)?.size {
                return Err(format!(
                    "partial wasm32 repr.valid store into {}",
                    self.emitter.types.name(ty)
                ));
            }
            ty = next;
        }
        Ok(())
    }

    pub(crate) fn guard(&mut self, ty: Id, value: &Value, checks: &[Check]) -> Result<()> {
        if checks.is_empty() {
            return Ok(());
        }
        let size = self.emitter.layout(ty)?.size;
        let mut room = None;
        for check in checks {
            let bits = 8 * check.size;
            let v = match value {
                Value::Leaves(values)
                    if values.len() == 1
                        && size == check.size
                        && self
                            .emitter
                            .form(ty)?
                            .leaves
                            .as_ref()
                            .is_some_and(|leaves| {
                                leaves.len() == 1
                                    && matches!(leaves[0].scalar.kind, Kind::Int { .. })
                                    && leaves[0].scalar.bits() == 8 * check.size as u32
                            }) =>
                {
                    values[0].clone()
                }
                _ => {
                    if room.is_none() {
                        room = Some(self.address_of(ty, value)?);
                    }
                    let room = room
                        .as_deref()
                        .ok_or("repr.valid check has no temporary storage")?;
                    let at = value::at(&mut self.code, room, check.offset);
                    self.code
                        .value(format_args!("load i{bits}, ptr {at}, align 1"))
                }
            };
            let (first, past) = (check.range.start, check.range.end);
            let condition = if past == 1u128 << bits {
                if first == 1 {
                    self.code.value(format_args!("icmp ne i{bits} {v}, 0"))
                } else {
                    self.code
                        .value(format_args!("icmp uge i{bits} {v}, {first}"))
                }
            } else {
                let upper = self
                    .code
                    .value(format_args!("icmp ult i{bits} {v}, {past}"));
                if first == 0 {
                    upper
                } else {
                    let lower = self
                        .code
                        .value(format_args!("icmp uge i{bits} {v}, {first}"));
                    self.code.value(format_args!("and i1 {lower}, {upper}"))
                }
            };
            self.code.test(&condition, None);
        }
        Ok(())
    }
}
