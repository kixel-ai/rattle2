//! The address calculations for a place. Adjacent field projections add one constant on each ABI.
//! The type they start from matters only where an index steps by whole values.

use super::{LoweredUnit, Scope};
use rattle_ir::interface::NON_ZERO;
use rattle_ir::layout::Abi;
use rattle_ir::syntax::{Operand, Place, Projection};
use rattle_ir::types::{Id, Result, Type};

pub struct Address<'p> {
    pub ty: Id,
    /// A field projection entered a NonZero, possibly all the way down to its integer.
    pub inside_non_zero: bool,
    pub unaligned: bool,
    pub steps: Vec<Step<'p>>,
}

pub enum Step<'p> {
    Bytes([u64; 3]),
    Index(Id, &'p Operand),
}

impl LoweredUnit<'_> {
    pub fn address<'p>(&self, scope: &Scope, place: &'p Place) -> Result<Address<'p>> {
        let types = &self.program.types;
        let mut ty = types.resolve(place.ty, &scope.environment)?;
        let mut steps = Vec::new();
        let mut unaligned = false;
        let mut inside_non_zero = false;
        let mut offset = [0u64; 3];
        let flush = |steps: &mut Vec<_>, offset: &mut [u64; 3]| {
            if *offset != [0; 3] {
                steps.push(Step::Bytes(std::mem::take(offset)));
            }
        };
        for part in &place.projections {
            match part {
                Projection::Unaligned => unaligned = true,
                Projection::Field(variant, index) => {
                    let missing = || format!("a place has no field {variant}.{index}");
                    ty = match *types.get(ty) {
                        Type::Array(element, len) | Type::Simd(element, len)
                            if *variant == 0 && (*index as u64) < len =>
                        {
                            for abi in Abi::ALL {
                                offset[abi as usize] +=
                                    self.layouts.get(element, abi)?.size * *index as u64;
                            }
                            element
                        }
                        Type::Named(ref path, _) => {
                            inside_non_zero |= path == NON_ZERO || self.non_zero_word(ty)?;
                            let field = types
                                .variants(ty)?
                                .get(*variant)
                                .and_then(|it| it.get(*index))
                                .ok_or_else(missing)?;
                            for abi in Abi::ALL {
                                offset[abi as usize] +=
                                    self.layouts.get(ty, abi)?.offsets[*variant][*index];
                            }
                            *field
                        }
                        _ => return Err(missing()),
                    };
                }
                Projection::Further(count) | Projection::Element(count) => {
                    flush(&mut steps, &mut offset);
                    if matches!(part, Projection::Element(_)) {
                        let (Type::Array(element, _) | Type::Simd(element, _)) = *types.get(ty)
                        else {
                            return Err(format!("{} isn't an array", types.name(ty)));
                        };
                        ty = element;
                    }
                    steps.push(Step::Index(ty, count));
                }
            }
        }
        flush(&mut steps, &mut offset);
        Ok(Address {
            ty,
            inside_non_zero,
            unaligned,
            steps,
        })
    }

    /// Also recognize the inner newtype when a place names it directly.
    pub fn non_zero_word(&self, id: Id) -> Result<bool> {
        let types = &self.program.types;
        let Type::Named(path, _) = types.get(id) else {
            return Ok(false);
        };
        let definition = self
            .program
            .source
            .definitions
            .get(path)
            .ok_or_else(|| format!("no definition of {path}"))?;
        if !definition.repr.valid.is_some_and(|(first, _)| first != 0) {
            return Ok(false);
        }
        let [fields] = types.variants(id)? else {
            return Ok(false);
        };
        Ok(
            matches!(fields.as_slice(), [field] if matches!(types.get(*field), Type::Usize | Type::Isize)),
        )
    }
}
