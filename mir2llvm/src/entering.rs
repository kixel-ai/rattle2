//! Stops the program at a value of C's that is none of ours: an enum whose number no variant has, or elements at null. C can make one,
//! and Rattle's proof takes each value that it gets as one of its type's.
//!
//! It checks enum tags, bool bytes, pointer values and slice elements before
//! proven code can attach validity metadata to loads. For null it looks at a
//! slice and at a borrow, which are parameters by themselves.

use crate::code::{Code, POINTER};
use crate::emit::Emitter;
use crate::value;
use rattle_ir::types::{Id, Result, Type};
use rattle_lower::export::Exposure;
use std::collections::BTreeSet;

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
    /// The alignment promised by storage at an entry boundary.
    pub(crate) fn entering_alignment(&mut self, ty: Id) -> u64 {
        if matches!(
            self.types.get(ty),
            Type::Named(path, _) if self.unit.exports.exposure(path) == Exposure::Opaque
        ) {
            1
        } else {
            self.layout(ty).map_or(8, |layout| layout.align)
        }
    }

    /// A transparent wrapper may have the C representation of an opaque
    /// pointer even though its MIR type is named. Such a value has one pointer
    /// leaf and reaches an erased `NonNull` or opaque target below it. The
    /// boundary can check only the pointer's nullability in that case.
    fn is_erased_pointer(&mut self, ty: Id) -> bool {
        let Ok(form) = self.form(ty) else {
            return false;
        };
        if !matches!(form.leaves.as_deref(), Some([leaf]) if leaf.offset == 0 && leaf.scalar == POINTER)
        {
            return false;
        }
        self.contains_erased_pointer(ty, &mut BTreeSet::new())
    }

    fn contains_erased_pointer(&mut self, ty: Id, seen: &mut BTreeSet<Id>) -> bool {
        if !seen.insert(ty) {
            return false;
        }
        match self.types.get(ty).clone() {
            Type::NonNull => true,
            Type::Named(path, _) if self.unit.exports.exposure(&path) == Exposure::Opaque => true,
            Type::Array(inner, _) | Type::MaybeUninit(inner) => {
                self.contains_erased_pointer(inner, seen)
            }
            Type::Named(_, arguments) if !arguments.is_empty() => arguments
                .into_iter()
                .any(|inner| self.contains_erased_pointer(inner, seen)),
            _ => self.types.variants(ty).ok().is_some_and(|variants| {
                variants.concat().into_iter().any(|field| {
                    self.layout(field).ok().is_some_and(|layout| {
                        layout.size > 0 && self.contains_erased_pointer(field, seen)
                    })
                })
            }),
        }
    }

    /// The alignment of a pointer stored in a value that crosses by value.
    /// `NonNull` and configured pointer wrappers erase their pointee, so their
    /// only checkable invariant is non-nullness. A `Box` keeps its pointee in
    /// the MIR type. Opaque pointees already report alignment one.
    pub(crate) fn pointer_value_alignment(&mut self, ty: Id) -> u64 {
        match self.types.get(ty).clone() {
            Type::NonNull => 1,
            Type::Named(path, _) if self.unit.exports.exposure(&path) == Exposure::Opaque => 1,
            Type::Named(path, arguments) if path == "alloc::boxed::Box" => arguments
                .first()
                .map_or(1, |&inner| self.pointer_value_alignment(inner)),
            Type::Named(path, _) if self.unit.exports.exposure(&path) == Exposure::Pointer => 1,
            _ if self.is_erased_pointer(ty) => 1,
            _ => self.entering_alignment(ty),
        }
    }

    /// Whether a value entering from C or JNI needs a run-time validity check.
    pub(crate) fn needs_entry_check(&mut self, ty: Id) -> Result<bool> {
        self.needs_check(ty, true)
    }

    /// Whether an imported function result needs the entry bit-pattern check.
    /// Imported results use the same boundary bit-pattern checks as incoming
    /// [c.values] parameters.
    pub(crate) fn needs_written_check(&mut self, ty: Id) -> Result<bool> {
        // Imported slice results use a two-word `(address, length)` ABI even
        // when their MIR type is `Option<&[T]>`. That ABI is already decoded
        // by the importer, so the enum checker must not read the address
        // as an option discriminant.
        if matches!(
            self.types.get(ty),
            Type::Named(path, arguments)
                if path == "core::option::Option"
                    && arguments.len() == 1
                    && matches!(
                        self.types.get(arguments[0]),
                        Type::Named(path, _)
                            if ["core::slice::RefSlice", "core::slice::MutSlice"]
                                .contains(&path.as_str())
                    )
        ) {
            return Ok(false);
        }
        self.needs_check(ty, true)
    }

    fn needs_check(&mut self, ty: Id, c_values: bool) -> Result<bool> {
        match self.types.get(ty).clone() {
            Type::Bool | Type::NonNull => Ok(true),
            Type::Array(it, _) => self.needs_check(it, c_values),
            Type::Named(path, _) if path == "alloc::boxed::Box" => Ok(true),
            Type::Named(path, _) if self.unit.exports.exposure(&path) == Exposure::Pointer => {
                Ok(true)
            }
            // Option and Result are represented by a pointer at this boundary. A null value is
            // valid, while a non-null one still has to be aligned.
            Type::Named(path, arguments)
                if ["core::option::Option", "core::result::Result"].contains(&path.as_str()) =>
            {
                match arguments.first() {
                    Some(&it) => self.needs_check(it, c_values),
                    None => Ok(false),
                }
            }
            // C values are copied as raw numbers, so their contents still need
            // recursive validation even though `is_whole` normally skips
            // opaque, handle, pointer, and unknown types whose layout MIR
            // cannot describe here.
            Type::Named(path, _)
                if self.is_whole(ty)
                    && (!c_values
                        || !self
                            .unit
                            .exports
                            .binding
                            .is_some_and(|binding| binding.values.contains_key(&path))) =>
            {
                Ok(false)
            }
            Type::Named(..) => {
                if !self.is_struct(ty)? {
                    return Ok(true);
                }
                self.types
                    .variants(ty)?
                    .concat()
                    .into_iter()
                    .map(|it| self.needs_check(it, c_values))
                    .try_fold(false, |found, next| Ok(found || next?))
            }
            _ => Ok(false),
        }
    }

    pub(crate) fn check_pointer_value(
        &mut self,
        code: &mut Code,
        pointer: &str,
        align: u64,
        nullable: bool,
    ) {
        let is_null = code.value(format_args!("icmp eq ptr {pointer}, null"));
        let misaligned = if align > 1 {
            let address = code.value(format_args!("ptrtoint ptr {pointer} to i64"));
            let mask = align - 1;
            let bits = code.value(format_args!("and i64 {address}, {mask}"));
            code.value(format_args!("icmp ne i64 {bits}, 0"))
        } else {
            "false".into()
        };
        let invalid = if nullable {
            let present = code.value(format_args!("xor i1 {is_null}, true"));
            code.value(format_args!("and i1 {present}, {misaligned}"))
        } else {
            code.value(format_args!("or i1 {is_null}, {misaligned}"))
        };
        aborts_if(code, &invalid);
    }

    pub(crate) fn check_entering_address(
        &mut self,
        code: &mut Code,
        ty: Id,
        pointer: &str,
        nullable: bool,
    ) -> Result<()> {
        // Opaque targets have no layout in MIR. Their boundary representation
        // still gets a null check, while alignment is checked when the target
        // layout is known.
        let align = self.entering_alignment(ty);
        self.check_pointer_value(code, pointer, align, nullable);
        Ok(())
    }

    /// Checks a pointer passed for a reference, including the value it points at when present.
    pub(crate) fn check_entering_pointer(
        &mut self,
        code: &mut Code,
        ty: Id,
        pointer: &str,
        nullable: bool,
    ) -> Result<()> {
        let align = self.entering_alignment(ty);
        self.check_pointer_value(code, pointer, align, nullable);
        if !self.needs_entry_check(ty)? {
            return Ok(());
        }
        if nullable {
            let is_null = code.value(format_args!("icmp eq ptr {pointer}, null"));
            let id = code.number();
            code.line(format_args!(
                "br i1 {is_null}, label %skip{id}, label %check{id}"
            ));
            code.starts(format!("check{id}"));
            self.check_entering(code, ty, pointer)?;
            code.goes_to(&format!("skip{id}"));
            code.starts(format!("skip{id}"));
        } else {
            self.check_entering(code, ty, pointer)?;
        }
        Ok(())
    }

    /// Checks a caller-owned result buffer before the callee writes it.
    pub(crate) fn check_entering_output(
        &mut self,
        code: &mut Code,
        ty: Id,
        pointer: &str,
        nullable: bool,
    ) -> Result<()> {
        let align = self.entering_alignment(ty);
        self.check_pointer_value(code, pointer, align, nullable);
        Ok(())
    }

    /// Checks the address and length pair that represents a slice at an FFI boundary.
    pub(crate) fn check_entering_slice(
        &mut self,
        code: &mut Code,
        element: Id,
        address: &str,
        len: &str,
    ) -> Result<()> {
        // Element offsets are formed as `index * size` below. Keep that
        // multiplication inside the target's signed address range so an
        // inbounds GEP cannot wrap before the validity scan runs.
        let isize_bits = self.options.target().width().bytes() * 8;
        let isize_max = (1_u128 << (isize_bits - 1)) - 1;
        let size = self.layout(element)?.size;
        let cap = if size == 0 {
            isize_max
        } else {
            isize_max / u128::from(size)
        };
        let oversized = code.value(format_args!("icmp ugt i64 {len}, {cap}"));
        aborts_if(code, &oversized);
        let align = self.layout(element)?.align;
        if align > 1 {
            let has_elements = code.value(format_args!("icmp ne i64 {len}, 0"));
            let address_bits = code.value(format_args!("ptrtoint ptr {address} to i64"));
            let bits = code.value(format_args!("and i64 {address_bits}, {}", align - 1));
            let misaligned = code.value(format_args!("icmp ne i64 {bits}, 0"));
            let invalid = code.value(format_args!("and i1 {has_elements}, {misaligned}"));
            aborts_if(code, &invalid);
        }
        if self.needs_entry_check(element)? {
            let is_null = code.value(format_args!("icmp eq ptr {address}, null"));
            let scan_address = code.value(format_args!(
                "select i1 {is_null}, ptr inttoptr (i64 {} to ptr), ptr {address}",
                align.max(1)
            ));
            self.check_entering_slice_elements(code, element, &scan_address, len)?;
        }
        Ok(())
    }

    fn check_entering_slice_elements(
        &mut self,
        code: &mut Code,
        element: Id,
        address: &str,
        len: &str,
    ) -> Result<()> {
        let size = self.layout(element)?.size;
        let id = code.number();
        let index_at = code.alloca("i64", 8);
        code.line(format_args!("store i64 0, ptr {index_at}, align 8"));
        let empty = code.value(format_args!("icmp eq i64 {len}, 0"));
        code.line(format_args!(
            "br i1 {empty}, label %done{id}, label %scan{id}"
        ));
        code.starts(format!("scan{id}"));
        let index = code.value(format_args!("load i64, ptr {index_at}, align 8"));
        let offset = code.value(format_args!("mul i64 {index}, {size}"));
        let at = code.value(format_args!(
            "getelementptr i8, ptr {address}, i64 {offset}"
        ));
        self.check_entering(code, element, &at)?;
        code.line(format_args!("br label %body{id}"));
        code.starts(format!("body{id}"));
        let next = code.value(format_args!("add i64 {index}, 1"));
        code.line(format_args!("store i64 {next}, ptr {index_at}, align 8"));
        let done = code.value(format_args!("icmp eq i64 {next}, {len}"));
        code.line(format_args!(
            "br i1 {done}, label %done{id}, label %scan{id}"
        ));
        code.starts(format!("done{id}"));
        Ok(())
    }

    /// Whether a value at an address has an invalid bit pattern or pointer.
    pub(crate) fn check_entering(&mut self, code: &mut Code, ty: Id, at: &str) -> Result<()> {
        let pointer_option = match self.types.get(ty) {
            Type::Named(path, arguments)
                if ["core::option::Option", "core::result::Result"].contains(&path.as_str()) =>
            {
                arguments
                    .first()
                    .map(|&it| self.is_address(it))
                    .transpose()?
            }
            _ => None,
        };
        match self.types.get(ty).clone() {
            Type::Bool => {
                let byte = code.value(format_args!("load i8, ptr {at}, align 1"));
                let invalid = code.value(format_args!("icmp ugt i8 {byte}, 1"));
                aborts_if(code, &invalid);
                Ok(())
            }
            Type::NonNull => {
                let pointer = code.value(format_args!("load ptr, ptr {at}, align 8"));
                // MIR has erased the pointee of `NonNull<T>`, so only its
                // non-null invariant can be checked here. References use
                // their concrete pointee alignment in `check_entering_pointer`.
                self.check_pointer_value(code, &pointer, 1, false);
                Ok(())
            }
            Type::Array(it, len) => {
                let size = self.layout(it)?.size;
                for index in 0..len {
                    let one = value::at(code, at, index * size);
                    self.check_entering(code, it, &one)?;
                }
                Ok(())
            }
            Type::MaybeUninit(_) => Ok(()),
            Type::Named(path, _)
                if path == "alloc::boxed::Box"
                    || self.unit.exports.exposure(&path) == Exposure::Pointer =>
            {
                let pointer = code.value(format_args!("load ptr, ptr {at}, align 8"));
                let align = self.pointer_value_alignment(ty);
                self.check_pointer_value(code, &pointer, align, false);
                Ok(())
            }
            Type::Named(path, _arguments)
                if ["core::option::Option", "core::result::Result"].contains(&path.as_str())
                    && pointer_option == Some(true) =>
            {
                // Option and Result are represented by a nullable pointer only
                // when their success value is an address. Check the stored
                // pointer with the concrete pointee alignment, including Box.
                let inner = match self.types.get(ty).clone() {
                    Type::Named(_, arguments) => arguments[0],
                    _ => unreachable!(),
                };
                let pointer = code.value(format_args!("load ptr, ptr {at}, align 8"));
                let align = self.pointer_value_alignment(inner);
                self.check_pointer_value(code, &pointer, align, true);
                Ok(())
            }
            Type::Named(..) => {
                let layout = self.layout(ty)?;
                let variants = self.types.variants(ty)?;
                let is_struct = self.is_struct(ty)?;
                if !is_struct && layout.tags.iter().all(Option::is_none) {
                    let Some(variant) = layout.untagged else {
                        aborts_if(code, "true");
                        return Ok(());
                    };
                    for (&field, &offset) in variants[variant].iter().zip(&layout.offsets[variant])
                    {
                        if self.needs_entry_check(field)? {
                            let one = value::at(code, at, offset);
                            self.check_entering(code, field, &one)?;
                        }
                    }
                    return Ok(());
                }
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
                    let default = layout.untagged.map_or_else(
                        || format!("%none{id}"),
                        |variant| format!("%is{id}.{variant}"),
                    );
                    code.line(format_args!(
                        "switch i{own} {tag}, label {default} [ {} ]",
                        arms.join(" ")
                    ));
                    if layout.untagged.is_none() {
                        code.starts(format!("none{id}"));
                        code.line(format_args!("call void @mir2llvm_abort()"));
                        code.line(format_args!("unreachable"));
                    }
                }
                for (n, (fields, offsets)) in variants.iter().zip(&layout.offsets).enumerate() {
                    if !is_struct {
                        code.starts(format!("is{id}.{n}"));
                    }
                    for (&field, &offset) in fields.iter().zip(offsets) {
                        if self.needs_entry_check(field)? {
                            let one = value::at(code, at, offset);
                            self.check_entering(code, field, &one)?;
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
            _ => Ok(()),
        }
    }
}
