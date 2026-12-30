//! Stops the program at a value of C's that is none of ours: an enum whose number no variant has, or elements at null. C can make one,
//! and Rattle's proof takes each value that it gets as one of its type's.
//!
//! For an enum this looks at what C passes and at what a `&` or a `&mut` of it leads to. It doesn't look into a slice, or into what is
//! only room. For null it looks at a slice and at a borrow, which are parameters by themselves.

use crate::code::Code;
use crate::emit::Emitter;
use crate::value;
use rattle_ir::types::{Id, Result, Type};

/// Whether C gives a length for elements at null. A slice of none may be there.
pub(crate) fn is_missing(code: &mut Code, address: &str, len: &str) -> String {
    let is_null = code.value(format_args!("icmp eq ptr {address}, null"));
    let has_elements = code.value(format_args!("icmp ne i64 {len}, 0"));
    code.value(format_args!("and i1 {is_null}, {has_elements}"))
}

/// The same for C's struct of a borrow at an address. One that something lent has that one's address too, which says what is there.
pub(crate) fn is_borrow_missing(code: &mut Code, borrow: &str) -> String {
    let address = code.value(format_args!("load ptr, ptr {borrow}, align 8"));
    let len = value::at(code, borrow, 8);
    let len = code.value(format_args!("load i64, ptr {len}, align 8"));
    let node = value::at(code, borrow, 16);
    let node = code.value(format_args!("load ptr, ptr {node}, align 8"));
    let is_missing = is_missing(code, &address, &len);
    let has_no_node = code.value(format_args!("icmp eq ptr {node}, null"));
    code.value(format_args!("and i1 {is_missing}, {has_no_node}"))
}

/// Gives C's struct of a borrow that is none no length and no epoch, once ours wrote it. Ours leaves both without a value, so C could
/// get what the stack had there, and `is_borrow_missing` would stop it if C passed that back.
pub(crate) fn clears_none(code: &mut Code, borrow: &str) {
    let address = code.value(format_args!("load ptr, ptr {borrow}, align 8"));
    let node = value::at(code, borrow, 16);
    let node = code.value(format_args!("load ptr, ptr {node}, align 8"));
    let has_no_address = code.value(format_args!("icmp eq ptr {address}, null"));
    let has_no_node = code.value(format_args!("icmp eq ptr {node}, null"));
    let is_none = code.value(format_args!("and i1 {has_no_address}, {has_no_node}"));
    for offset in [8, 24] {
        let at = value::at(code, borrow, offset);
        let own = code.value(format_args!("load i64, ptr {at}, align 8"));
        let own = code.value(format_args!("select i1 {is_none}, i64 0, i64 {own}"));
        code.line(format_args!("store i64 {own}, ptr {at}, align 8"));
    }
}

/// The same for a borrow that ours wrote to room of C's, unless C gave null for that. After a call that failed, the room has whatever C
/// left there, which nobody may read.
pub(crate) fn clears_none_at(code: &mut Code, room: &str) {
    let id = code.number();
    let is_null = code.value(format_args!("icmp eq ptr {room}, null"));
    code.line(format_args!(
        "br i1 {is_null}, label %cleared{id}, label %written{id}"
    ));
    code.starts(format!("written{id}"));
    clears_none(code, room);
    code.line(format_args!("br label %cleared{id}"));
    code.starts(format!("cleared{id}"));
}

/// Aborts if the condition holds.
pub(crate) fn aborts_if(code: &mut Code, condition: &str) {
    let id = code.number();
    code.line(format_args!(
        "br i1 {condition}, label %wrong{id}, label %right{id}"
    ));
    code.starts(format!("wrong{id}"));
    code.line(format_args!("call void @mir2llvm_abort()"));
    code.line(format_args!("unreachable"));
    code.starts(format!("right{id}"));
}

impl Emitter<'_> {
    /// Whether a value of this type has the number of a variant in it.
    pub(crate) fn has_variant(&mut self, ty: Id) -> Result<bool> {
        // Of these C has an address or bytes that only we wrote, and room may have no value yet.
        if self.is_whole(ty) {
            return Ok(false);
        }
        match self.types.get(ty).clone() {
            Type::Array(it, _) => self.has_variant(it),
            Type::Named(..) => {
                if !self.is_struct(ty)? {
                    return Ok(true);
                }
                for it in self.types.variants(ty)?.concat() {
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
        let Type::Named(..) = self.types.get(ty) else {
            return Ok(());
        };
        let layout = self.layout(ty)?;
        let variants = self.types.variants(ty)?;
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
