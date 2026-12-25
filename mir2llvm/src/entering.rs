//! Stops the program at a value of C's that is none of ours: an enum whose number no variant has. C can make one, and Rattle's proof
//! takes each value that it gets as one of its type's.
//!
//! This looks at what C passes and at what a `&` or a `&mut` of it leads to. It doesn't look into a slice, or into what is only room.

use crate::code::Code;
use crate::emit::Emitter;
use crate::value;
use rattle_ir::types::{Id, Result, Type};

impl Emitter<'_, '_> {
    /// Whether a value of this type has the number of a variant in it.
    pub(crate) fn has_variant(&mut self, ty: Id) -> Result<bool> {
        // Of these C has an address or bytes that only we wrote, and room may have no value yet.
        if self.is_whole(ty) {
            return Ok(false);
        }
        match self.types.get(ty).clone() {
            Type::Array(it, _) => self.has_variant(it),
            Type::Named(path, arguments) => {
                if !self.is_struct(ty)? {
                    return Ok(true);
                }
                for it in self.types.variants(&path, &arguments)?.concat() {
                    if self.has_variant(it)? {
                        return Ok(true);
                    }
                }
                Ok(false)
            }
            _ => Ok(false),
        }
    }

    /// Aborts if the value at an address has a number that no variant has.
    pub(crate) fn check_variants(&mut self, code: &mut Code, ty: Id, at: &str) -> Result<()> {
        if !self.has_variant(ty)? {
            return Ok(());
        }
        if let Type::Array(it, len) = self.types.get(ty).clone() {
            let size = self.layout(it)?.size;
            for index in 0..len {
                let one = value::at(code, at, index * size);
                self.check_variants(code, it, &one)?;
            }
            return Ok(());
        }
        let Type::Named(path, arguments) = self.types.get(ty).clone() else {
            return Ok(());
        };
        let layout = self.layout(ty)?;
        let variants = self.types.variants(&path, &arguments)?;
        let is_struct = self.is_struct(ty)?;
        let id = code.number();
        if !is_struct {
            let (offset, size) = layout.tag;
            let from = value::at(code, at, offset);
            let own = 8 * size;
            let tag = code.value(format_args!("load i{own}, ptr {from}, align {size}"));
            let arms = layout.tags.iter().enumerate();
            let arms: Vec<String> = arms
                .filter_map(|(n, it)| Some(format!("i{own} {}, label %is{id}.{n}", (*it)?)))
                .collect();
            let arms = arms.join(" ");
            code.line(format_args!(
                "switch i{own} {tag}, label %none{id} [ {arms} ]"
            ));
            code.starts(format!("none{id}"));
            code.line(format_args!("call void @mir2llvm_abort()"));
            code.line(format_args!("unreachable"));
        }
        for (n, (fields, offsets)) in variants.iter().zip(&layout.offsets).enumerate() {
            if !is_struct {
                code.starts(format!("is{id}.{n}"));
            }
            for (&field, &offset) in fields.iter().zip(offsets) {
                if self.has_variant(field)? {
                    let one = value::at(code, at, offset);
                    self.check_variants(code, field, &one)?;
                }
            }
            if !is_struct {
                code.goes_to(&format!("after{id}"));
            }
        }
        if !is_struct {
            code.starts(format!("after{id}"));
        }
        Ok(())
    }
}
