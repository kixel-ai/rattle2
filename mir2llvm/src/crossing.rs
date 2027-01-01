//! Functions that C calls by the names of a [`Binding`], and those of C's that a crate only declares.
//!
//! Between our own functions a value goes as `form.rs` says, and C has the ways of `abi.rs`. Where those differ, a value goes
//! through memory, which LLVM then removes.

mod jni;

use crate::abi::{self, Convention, Part, Value, Way};
use crate::code::{Code, Kind, POINTER, Scalar, U64};
use crate::emit::Emitter;
use crate::entering::{aborts_if, clears_none, clears_none_at, is_borrow_missing, is_missing};
use crate::form::{Form, Valid};
use crate::value::{self, at};
use rattle_ir::interface::{self, Access, MUT_SLICE, SLICE, Shape, Signature};
use rattle_ir::layout::{Layout, Width};
use rattle_ir::types::{Id, Result, Type};
use rattle_ir::written;
use rattle_lower::binding::{CALLED, numbers};
use rattle_lower::export::Exposure;
use rattle_lower::mono::MonoSignature;

/// A parameter on its way to or from C.
struct Crossing {
    ty: Id,
    /// A slice's address and its length, or one value.
    values: Vec<Value>,
    /// For a slice, what an address that isn't null has to be aligned to.
    slice: Option<u64>,
    /// How C passes a reference that it passes the value of.
    lent: Option<Lent>,
    /// The type of the value that a reference leads to, in memory of C's.
    target: Option<Id>,
    /// Whether a reference uses a null niche for `None` or a zero-sized error.
    nullable: bool,
    /// Whether the reference points at caller-owned output storage. Such
    /// storage may be uninitialized until the callee writes it.
    output: bool,
    /// Whether the source reference leads to an opaque type. Opaque targets
    /// are only an address at this boundary, so their erased `NonNull` MIR
    /// type must not trigger a load of pointed-to bytes.
    opaque: bool,
}

/// What C can change, to validate before MIR uses it.
enum Written {
    Value {
        ty: Id,
        at: String,
    },
    Reference {
        ty: Id,
        at: String,
        nullable: bool,
        output: bool,
    },
    Slice {
        element: Id,
        address: String,
        len: String,
    },
}

/// What ours gets a reference to, where C passes a value.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Lent {
    /// A type that is one address. C passes the address itself, and ours gets a `&` of a copy that lasts for the call.
    Pointer,
    /// The same, or null for none.
    Maybe,
    /// A borrow, whose struct C passes in memory that is the callee's.
    Borrow,
}

/// What a function takes from C and gives back, or the other way around.
struct Boundary {
    parameters: Vec<Crossing>,
    convention: Convention,
}

impl<'t> Emitter<'t> {
    // ---- What C has a type for

    /// `source` is what the crate says of this function. The first `skipped` parameters aren't C's.
    fn boundary(
        &mut self,
        source: &Signature,
        parameters: &[Id],
        result: Id,
        skipped: usize,
        is_import: bool,
    ) -> Result<Boundary> {
        let written = source.receiver.iter();
        let written: Vec<_> = written
            .chain(source.parameters.iter().map(|it| &it.ty))
            .collect();
        if written.len() != parameters.len() {
            return Err("its interface has other parameters".into());
        }
        let (mut lent, mut targets, mut nullable, mut output, mut opaque) =
            (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for (&ty, it) in parameters.iter().zip(&written) {
            let slice = option_of(it).unwrap_or(it);
            if let interface::Type::Named {
                path, arguments, ..
            } = slice
                && ["core::slice::RefSlice", "core::slice::MutSlice"].contains(&path.as_str())
                && arguments
                    .first()
                    .is_some_and(|it| self.has_unsupported_nested_reference(it))
            {
                return Err("nested references are unsupported at a C boundary".into());
            }
            targets.push(self.target_of(it));
            lent.push(self.lent(it)?);
            let is_nullable = self.is_nullable(it)?;
            nullable.push(is_nullable);
            let reference = if is_nullable {
                nullable_of(it).unwrap_or(it)
            } else {
                it
            };
            output.push(is_output(reference));
            opaque.push(self.is_opaque_reference(reference)?);
            if lent.last() == Some(&None) {
                self.check_address(ty, it, false)?;
            }
        }
        self.check_crossing_result(source, result, lent.iter().any(Option::is_some))?;
        let mut crossings = Vec::new();
        for (((((&ty, lent), target), nullable), output), opaque) in parameters
            .iter()
            .zip(lent)
            .zip(targets)
            .zip(nullable)
            .zip(output)
            .zip(opaque)
        {
            crossings.push(match lent {
                Some(Lent::Borrow) => Crossing {
                    ty,
                    values: vec![borrow()],
                    slice: None,
                    lent,
                    target: None,
                    nullable: false,
                    output: false,
                    opaque: false,
                },
                _ => Crossing {
                    lent,
                    target: target?,
                    nullable,
                    output,
                    opaque,
                    ..self.crossing(ty)?
                },
            });
        }
        let is_token = self.is_token(result)?;
        let result = match self.types.get(result) {
            Type::Unit => None,
            _ if is_token => None,
            _ if self.slice_of(result).is_some() => {
                return Err(self.no_type(result, "C can't return a slice"));
            }
            _ => match self.maybe_slice(result) {
                Some(_) if !is_import => {
                    return Err(self.no_type(result, "only an import can return a slice"));
                }
                Some(_) => Some(Value {
                    size: 16,
                    align: 8,
                    scalars: vec![(0, POINTER), (8, U64)],
                    is_aggregate: true,
                }),
                None => Some(self.c_value(result)?),
            },
        };
        let mut values: Vec<Value> = Vec::new();
        for it in crossings.iter().skip(skipped) {
            values.extend(it.values.iter().cloned());
        }
        Ok(Boundary {
            convention: abi::convention(
                abi::with_c(self.options.target())?,
                &values,
                result.as_ref(),
            )?,
            parameters: crossings,
        })
    }

    fn crossing(&mut self, ty: Id) -> Result<Crossing> {
        if self.is_token(ty)? {
            return Ok(Crossing {
                ty,
                values: Vec::new(),
                slice: None,
                lent: None,
                target: None,
                nullable: false,
                output: false,
                opaque: false,
            });
        }
        let Some(element) = self.slice_of(ty) else {
            return Ok(Crossing {
                ty,
                values: vec![self.c_value(ty)?],
                slice: None,
                lent: None,
                target: None,
                nullable: false,
                output: false,
                opaque: false,
            });
        };
        let one = |scalar: Scalar| Value {
            size: 8,
            align: 8,
            scalars: vec![(0, scalar)],
            is_aggregate: false,
        };
        Ok(Crossing {
            ty,
            values: vec![one(POINTER), one(U64)],
            slice: Some(self.layout(element)?.align),
            lent: None,
            target: None,
            nullable: false,
            output: false,
            opaque: false,
        })
    }

    /// Whether C passes nothing for this, as it is a struct of ours without a `repr` that has no bytes. Such a value stands for what
    /// its owner may do, and for whoever calls us that is one more promise.
    fn is_token(&mut self, ty: Id) -> Result<bool> {
        let Type::Named(path, _) = self.types.get(ty) else {
            return Ok(false);
        };
        let shape = self.unit.exports.shape(path);
        let is_ours = shape.is_some_and(|it| it.reprs.is_empty() && it.variants.is_none());
        Ok(is_ours && !self.is_opaque(ty) && self.layout(ty)?.size == 0)
    }

    /// Whether only C knows what is in one.
    fn is_opaque(&self, ty: Id) -> bool {
        let Type::Named(path, _) = self.types.get(ty) else {
            return false;
        };
        self.unit.exports.exposure(path) == Exposure::Opaque
    }

    /// Whether only one side knows what is in one, so that all the other can have is its address: the type is opaque, or a handle.
    pub(crate) fn is_known_by_one(&self, ty: Id) -> bool {
        let Type::Named(path, _) = self.types.get(ty) else {
            return false;
        };
        let own = self.unit.exports.exposure(path);
        own == Exposure::Opaque || own == Exposure::Handle
    }

    /// Whether C has nothing to say of what is in one: it is an address, room, or what it only copies.
    pub(crate) fn is_whole(&self, ty: Id) -> bool {
        const OTHERS: [&str; 5] = [OPTION, RESULT, BOX, MAYBE_UNINIT, PHANTOM];
        let Type::Named(path, _) = self.types.get(ty) else {
            return false;
        };
        let is_known = self.unit.program.source.definitions.contains_key(path);
        !is_known
            || self.is_known_by_one(ty)
            || self.is_pointer_path(path)
            || self.is_borrow_path(path)
            || self.numbers_of(path).is_some()
            || OTHERS.contains(&path.as_str())
    }

    /// The type of the value that C has where this leads, if it is one that C can make.
    fn interface_id(&self, written: &interface::Type) -> Result<Id> {
        written::resolve(written, &mut |ty| self.types.find(&ty).ok())
            .ok_or_else(|| format!("nothing says that C has the layout of `{written}`"))
    }

    /// Whether a boundary result or parameter uses a nullable reference niche. Results only
    /// have that ABI when their error arm is zero-sized, like `ZstErr`.
    fn is_nullable(&mut self, written: &interface::Type) -> Result<bool> {
        let Some(inner) = nullable_of(written) else {
            return Ok(false);
        };
        let interface::Type::Named {
            path, arguments, ..
        } = written
        else {
            return Ok(false);
        };
        if path == OPTION {
            return Ok(true);
        }
        if path != RESULT
            || arguments.len() != 2
            || !matches!(inner, interface::Type::Reference { .. })
        {
            return Ok(false);
        }
        let error = self.interface_id(&arguments[1])?;
        Ok(self.layout(error)?.size == 0)
    }

    fn target_of(&mut self, written: &interface::Type) -> Result<Option<Id>> {
        let written = if self.is_nullable(written)? {
            nullable_of(written).unwrap_or(written)
        } else {
            written
        };
        if is_output(written) {
            return self.output_target(written).map(Some);
        }
        let interface::Type::Reference { target, .. } = written else {
            return Ok(None);
        };
        if self.has_unsupported_nested_reference(target) {
            return Err("nested references are unsupported at a C boundary".into());
        }
        let target = self.interface_id(target)?;
        // Slice references have a two-word `(address, length)` ABI. Their
        // element alignment and length are checked by `check_entering_slice`
        // at the boundary, so a generic pointee check would incorrectly use
        // the slice wrapper's alignment.
        if self.slice_of(target).is_some() {
            Ok(None)
        } else {
            Ok(Some(target))
        }
    }

    /// The type of the value that ours writes where this leads. A `Slot` and a `MaybeUninit` are laid out as what they hold.
    fn output_target(&self, written: &interface::Type) -> Result<Id> {
        let place = match written {
            interface::Type::Reference { target, .. } => match &**target {
                interface::Type::MaybeUninit(it) => Some(&**it),
                interface::Type::Named { arguments, .. } => arguments.first(),
                _ => None,
            },
            _ => None,
        };
        let place = place.ok_or("an output is no reference to a place")?;
        if self.has_unsupported_nested_reference(place) {
            return Err("nested references are unsupported at a C boundary".into());
        }
        self.interface_id(place)
    }

    fn is_opaque_reference(&mut self, written: &interface::Type) -> Result<bool> {
        let written = if self.is_nullable(written)? {
            nullable_of(written).unwrap_or(written)
        } else {
            written
        };
        let interface::Type::Reference { target, .. } = written else {
            return Ok(false);
        };
        Ok(plain(target).is_some_and(|path| self.unit.exports.exposure(path) == Exposure::Opaque))
    }

    /// Whether a reference nested below a boundary value cannot be represented
    /// safely by the existing pointer checks. References directly to an opaque
    /// type are already just an address to this crate and are used by the
    /// Python callback ABI, whose `&[&Object]` arguments still get scanned as
    /// `NonNull` elements after lowering.
    fn has_unsupported_nested_reference(&self, ty: &interface::Type) -> bool {
        match ty {
            interface::Type::Reference { target, .. } => {
                let directly_opaque = plain(target)
                    .is_some_and(|path| self.unit.exports.exposure(path) == Exposure::Opaque);
                !directly_opaque || self.has_unsupported_nested_reference(target)
            }
            interface::Type::Array(inner, _) | interface::Type::MaybeUninit(inner) => {
                self.has_unsupported_nested_reference(inner)
            }
            interface::Type::Named { arguments, .. } => arguments
                .iter()
                .any(|it| self.has_unsupported_nested_reference(it)),
            _ => false,
        }
    }

    /// Whether C has one as the address in it.
    fn is_pointer(&self, ty: Id) -> bool {
        let Type::Named(path, _) = self.types.get(ty) else {
            return false;
        };
        self.is_pointer_path(path)
    }

    fn is_pointer_path(&self, path: &str) -> bool {
        self.unit.exports.exposure(path) == Exposure::Pointer
    }

    /// Refuses a type that is said to be one address, and has more than that or may change where only a `&` leads to it.
    fn check_pointer(&mut self, ty: Id, path: &str) -> Result<()> {
        let shape = self.unit.exports.shape(path);
        let Some(shape) = shape else {
            return Err(self.no_type(ty, "it isn't a public type of our crates"));
        };
        if !shape.generics.is_empty() || !shape.lifetimes.is_empty() {
            return Err(self.no_type(ty, "C has no generic types"));
        }
        let form = self.form(ty)?;
        let is_address =
            matches!(form.leaves.as_deref(), Some([it]) if it.offset == 0 && it.scalar == POINTER);
        if !is_address || form.layout.size != 8 {
            return Err(self.no_type(ty, "it isn't one address, and nothing more"));
        }
        // C's address is the value, so what ours gets a `&` of is a copy.
        match self.has_cell(ty)? {
            true => Err(self.no_type(ty, "it may change where a `&` leads to it")),
            false => Ok(()),
        }
    }

    /// Whether C passes the value for this reference.
    fn lent(&mut self, written: &interface::Type) -> Result<Option<Lent>> {
        let inner = option_of(written);
        let is_maybe = inner.is_some();
        let interface::Type::Reference {
            access,
            lifetime,
            target,
        } = inner.unwrap_or(written)
        else {
            return Ok(None);
        };
        let Some(path) = plain(target) else {
            return Ok(None);
        };
        // A borrow has its own way to be missing. What ours changes in one is lost with the copy, as in any struct that C passes.
        let is_borrow = self.is_borrow_path(path)
            && !is_maybe
            && [Access::Shared, Access::Unique].contains(access);
        if !is_borrow && !(self.is_pointer_path(path) && *access == Access::Shared) {
            return Ok(None);
        }
        if !interface::is_elided(lifetime) {
            return Err(format!(
                "no translation for `{written}` in C: C passes the value alone, so the reference is to a copy, which lasts for the call. Leave its lifetime out"
            ));
        }
        // The reference is an address whatever it leads to, so nothing else looks at that.
        let ty = self.types.find(&Type::Named(path.into(), Vec::new()))?;
        if is_borrow {
            self.check_borrow(ty, path)?;
            return Ok(Some(Lent::Borrow));
        }
        self.check_pointer(ty, path)?;
        Ok(Some(if is_maybe { Lent::Maybe } else { Lent::Pointer }))
    }

    /// Whether C has this value as its struct of a borrow, also as the only field of a `repr(transparent)` one.
    fn is_borrow(&mut self, ty: Id) -> Result<bool> {
        let is_listed = |it: &Self, ty| matches!(it.types.get(ty), Type::Named(path, _) if it.is_borrow_path(path));
        if is_listed(self, ty) {
            return Ok(true);
        }
        let within = self.within(ty)?;
        Ok(is_listed(self, within))
    }

    /// Whether a parameter is room of C's for a borrow, which ours writes.
    fn is_room_for_borrow(&self, written: &interface::Type) -> bool {
        matches!(
            option_of(written).unwrap_or(written),
            interface::Type::Reference { access: Access::Unique, target, .. }
                if room_for(target).is_some_and(|(path, is_maybe)| !is_maybe && self.is_borrow_path(path))
        )
    }

    fn is_borrow_path(&self, path: &str) -> bool {
        self.unit.exports.exposure(path) == Exposure::Borrow
    }

    /// Refuses a type that is said to be a borrow, if any scalar in it isn't one of the four that C's struct has there. A variant
    /// may leave some of them out, which C then never reads.
    fn check_borrow(&mut self, ty: Id, path: &str) -> Result<()> {
        let shape = self.unit.exports.shape(path);
        let Some(shape) = shape else {
            return Err(self.no_type(ty, "it isn't a public type of our crates"));
        };
        if !shape.generics.is_empty() || !shape.lifetimes.is_empty() {
            return Err(self.no_type(ty, "C has no generic types"));
        }
        let layout = self.layout(ty)?;
        let mut scalars = Vec::new();
        self.scalars_within(ty, 0, &mut scalars)?;
        // A tag in an address is that address.
        let is_known = |it: &(u64, Scalar)| match it.0 {
            0 | 16 => it.1.bytes(Width::Bits64) == 8,
            8 | 24 => it.1 == U64,
            _ => false,
        };
        if (layout.size, layout.align) != (32, 8) || !scalars.iter().all(is_known) {
            return Err(self.no_type(
                ty,
                "a borrow there is an address and a length, then the address of what lent it and an epoch",
            ));
        }
        match self.has_cell(ty)? {
            true => Err(self.no_type(ty, "it may change where a `&` leads to it")),
            false => Ok(()),
        }
    }

    /// The numbers that C has for a value that it never looks into.
    fn numbers_of(&self, path: &str) -> Option<&str> {
        let binding = self.unit.exports.binding?;
        binding.values.get(path).map(String::as_str)
    }

    fn has_unchecked_enum(&mut self, ty: Id) -> Result<bool> {
        match self.types.get(ty).clone() {
            Type::Array(inner, _) | Type::MaybeUninit(inner) => self.has_unchecked_enum(inner),
            Type::Named(path, arguments) if [OPTION, RESULT].contains(&path.as_str()) => {
                let is_address = match arguments.first() {
                    Some(&inner) => self.is_address(inner)?,
                    None => false,
                };
                if !is_address {
                    return Ok(true);
                }
                arguments
                    .into_iter()
                    .map(|it| self.has_unchecked_enum(it))
                    .try_fold(false, |found, next| Ok(found || next?))
            }
            Type::Named(path, _) => {
                if !self.is_struct(ty)? && self.layout(ty)?.untagged.is_some() {
                    return Ok(true);
                }
                if self.is_whole(ty) && self.numbers_of(&path).is_none() {
                    return Ok(false);
                }
                self.types
                    .variants(ty)?
                    .concat()
                    .into_iter()
                    .map(|it| self.has_unchecked_enum(it))
                    .try_fold(false, |found, next| Ok(found || next?))
            }
            _ => Ok(false),
        }
    }

    /// Refuses a type that C is said to copy as numbers, if a copy may be wrong or has other bytes.
    fn check_numbers(&mut self, ty: Id, path: &str, text: &str) -> Result<()> {
        let shape = self.unit.exports.shape(path);
        let Some(shape) = shape else {
            return Err(self.no_type(ty, "it isn't a public type of our crates"));
        };
        if !shape.generics.is_empty() || !shape.lifetimes.is_empty() {
            return Err(self.no_type(ty, "C has no generic types"));
        }
        if !shape.implements.iter().any(|it| it == "Copy")
            && !shape.derives.iter().any(|it| it == "Copy")
        {
            return Err(self.no_type(ty, "a [c.values] type has to implement Copy"));
        }
        if shape.drop.is_some() {
            return Err(self.no_type(ty, "a [c.values] type may not implement Drop"));
        }
        if self.has_cell(ty)? {
            return Err(self.no_type(ty, "a [c.values] type may not contain UnsafeCell"));
        }
        if self.has_unchecked_enum(ty)? {
            return Err(self.no_type(
                ty,
                "a [c.values] type may not contain an enum with unchecked bit patterns",
            ));
        }
        let (bits, count) = numbers(text)?;
        let bytes = u64::from(bits / 8);
        let layout = self.layout(ty)?;
        if (layout.size, layout.align) != (bytes * count, bytes) {
            let own = format!("it has {} bytes, aligned to {}", layout.size, layout.align);
            return Err(self.no_type(ty, &format!("{own}, and not those of `{text}`")));
        }
        // LLVM turns the bytes of an address that leaves as a number into a `ptrtoint`, and those of one that enters into an `inttoptr`,
        // so ours may still follow it once C gives it back.
        Ok(())
    }

    fn check_crossing_result(
        &mut self,
        source: &Signature,
        result: Id,
        has_lent: bool,
    ) -> Result<()> {
        if has_lent {
            Self::check_leaves_nothing(source)?;
        }
        // Of a slice that the caller gives, what matters is where its elements are.
        let given = match self.maybe_slice(result) {
            Some(_) => option_of(&source.result).unwrap_or(&source.result),
            None => &source.result,
        };
        self.check_address(result, given, false)
    }

    /// Refuses a result that may have the lifetime of a copy. A parameter without a name for its lifetime leaves it nowhere else.
    fn check_leaves_nothing(source: &Signature) -> Result<()> {
        match source.result.lifetimes().is_empty() {
            true => Ok(()),
            false => Err(format!(
                "no translation for the result `{}` in C: it may lead to the copy of an address that lasts for the call",
                source.result
            )),
        }
    }

    /// Whether this is an address that is never null, and that C has as nothing more. A `Box` is one of what one side alone knows:
    /// nothing of ours can free what only C knows, and C can only give a handle back. The `check_c` of it comes first.
    pub(crate) fn is_address(&mut self, ty: Id) -> Result<bool> {
        // A `repr(transparent)` one is on the list itself, and not what it has inside.
        let is_listed =
            matches!(self.types.get(ty), Type::Named(path, _) if self.is_pointer_path(path));
        let ty = if is_listed { ty } else { self.within(ty)? };
        let answer = match self.types.get(ty).clone() {
            Type::NonNull => true,
            Type::Named(path, arguments) if path == BOX => {
                let is_only = arguments
                    .first()
                    .is_some_and(|&it| self.is_known_by_one(it));
                // An allocator may have bytes too.
                is_only && self.layout(ty)?.size == 8
            }
            Type::Named(path, _) if self.is_pointer_path(&path) => {
                self.check_pointer(ty, &path)?;
                let form = self.form(ty)?;
                let leaves = form.leaves.as_deref();
                leaves.is_some_and(|it| it.iter().all(|it| it.valid == Valid::NonNull))
            }
            _ => false,
        };
        Ok(answer)
    }

    /// What C has for a `repr(transparent)` struct: its one field with bytes. Any other type is itself.
    fn within(&mut self, mut ty: Id) -> Result<Id> {
        while let Type::Named(path, _) = self.types.get(ty).clone() {
            let shape = self.unit.exports.shape(&path);
            if !shape.is_some_and(|it| it.reprs == ["transparent"]) {
                break;
            }
            let mut found = None;
            for field in self.types.variants(ty)?.concat() {
                if self.layout(field)?.size > 0 && found.replace(field).is_some() {
                    return Err(self.no_type(ty, "two of its fields have a size"));
                }
            }
            ty = found.ok_or_else(|| self.no_type(ty, "nothing there has no size"))?;
        }
        Ok(ty)
    }

    /// The type of a slice's elements.
    fn slice_of(&self, ty: Id) -> Option<Id> {
        match self.types.get(ty) {
            Type::Named(path, arguments) if [SLICE, MUT_SLICE].contains(&path.as_str()) => {
                arguments.first().copied()
            }
            _ => None,
        }
    }

    /// The elements of a slice that may be missing. C has a struct of the address, which is null then, and the length.
    fn maybe_slice(&self, ty: Id) -> Option<Id> {
        match self.types.get(ty) {
            Type::Named(path, arguments) if path == OPTION => {
                arguments.first().and_then(|&it| self.slice_of(it))
            }
            _ => None,
        }
    }

    fn no_type(&self, ty: Id, why: &str) -> String {
        format!("no translation for {} in C: {why}", self.types.name(ty))
    }

    /// A value that C passes by itself.
    fn c_value(&mut self, ty: Id) -> Result<Value> {
        self.check_c(ty, false)?;
        let ty = self.within(ty)?;
        let mut scalars = Vec::new();
        self.scalars(ty, 0, &mut scalars)?;
        if self.layout(ty)?.size <= 16 && self.has_lost_floats(ty)? {
            return Err(self.no_type(
                ty,
                "`clang` 23 loses a part of an enum by value, if its number has 64 bits and only some variants have an `f64` or two `f32` after it. Give it a smaller number, or pass its address",
            ));
        }
        scalars.sort_by_key(|it| it.0);
        // The variants of an enum have their tag in one place.
        scalars.dedup();
        let is_aggregate = match self.types.get(ty) {
            _ if self.is_pointer(ty) => false,
            Type::Named(path, _) if [OPTION, RESULT, BOX].contains(&path.as_str()) => false,
            // An enum without data is its tag.
            Type::Named(..) => {
                self.is_struct(ty)? || self.layout(ty)?.size != self.layout(ty)?.tag.1
            }
            _ => false,
        };
        let layout = self.layout(ty)?;
        Ok(Value {
            size: layout.size,
            align: layout.align,
            scalars,
            is_aggregate,
        })
    }

    /// Refuses a type that C may lay out in another way, or has none of. Rattle allows these for its own `extern "C"`.
    fn check_c(&mut self, ty: Id, is_inside: bool) -> Result<()> {
        // A parameter that is a slice never gets here. In a struct, `repr(transparent)` or not, nothing would look for null.
        if self.slice_of(ty).is_some() {
            return Err(self.no_type(
                ty,
                "a slice is a parameter there, as an address and a length, and no field or element",
            ));
        }
        match self.types.get(ty).clone() {
            Type::Bool
            | Type::Usize
            | Type::Isize
            | Type::RawPointer
            | Type::NonNull
            | Type::Float(_)
            | Type::MaybeNan(_) => Ok(()),
            Type::Int(it) if it.bits() <= 64 => Ok(()),
            Type::Int(_) => Err(self.no_type(ty, "Windows has no such number")),
            Type::Unit => Err(self.no_type(ty, "nothing there has no size")),
            Type::Simd(..) => {
                Err(self.no_type(ty, "how a vector is passed depends on the processor"))
            }
            Type::MaybeUninit(_) | Type::Array(..) if !is_inside => {
                Err(self.no_type(ty, "it is only a field there"))
            }
            Type::Array(_, 0) => Err(self.no_type(ty, "nothing there has no size")),
            Type::MaybeUninit(inner) | Type::Array(inner, _) => self.check_c(inner, true),
            Type::Named(path, arguments) if path == OPTION => match arguments[..] {
                [it] if *self.types.get(it) == Type::NonNull => Ok(()),
                [it] if self.is_address(it)? => self.check_c(it, false),
                _ => Err(self.no_type(ty, "only an address can be missing")),
            },
            // Null is the error, and has no more to say.
            Type::Named(path, arguments) if path == RESULT => match arguments[..] {
                [it, error] if *self.types.get(it) == Type::NonNull && self.is_token(error)? => {
                    Ok(())
                }
                [it, error] if self.is_address(it)? && self.is_token(error)? => {
                    self.check_c(it, false)
                }
                _ => Err(self.no_type(ty, "it needs an address, and an error without bytes")),
            },
            Type::Named(path, _) if path == BOX => match self.is_address(ty)? {
                true => Ok(()),
                false => Err(self.no_type(
                    ty,
                    "only our heap can free one, unless its type is opaque or a handle",
                )),
            },
            Type::Named(path, _) if self.is_pointer_path(&path) => match is_inside {
                true => Err(self.no_type(
                    ty,
                    "C has the address in it, which goes by itself, as a `&` without `mut` or to a `&mut MaybeUninit`",
                )),
                false => self.check_pointer(ty, &path),
            },
            Type::Named(path, _) if self.is_borrow_path(&path) => self.check_borrow(ty, &path),
            Type::Named(path, _) if self.numbers_of(&path).is_some() => {
                let text = self.numbers_of(&path).unwrap_or_default().to_string();
                self.check_numbers(ty, &path, &text)
            }
            // Rattle's own is a struct of that one field.
            Type::Named(path, arguments) if path == MAYBE_UNINIT => match arguments[..] {
                [inner] if is_inside => self.check_c(inner, true),
                _ => Err(self.no_type(ty, "it is only a field there")),
            },
            // C has no such field, and its struct is the same.
            Type::Named(path, _) if path == PHANTOM && is_inside => Ok(()),
            Type::Named(path, _) => {
                let shape = self.check_repr(ty, &path)?;
                let written = match &shape.variants {
                    Some(variants) => variants.iter().map(|it| &it.fields).collect(),
                    None => vec![&shape.fields],
                };
                let variants = self.types.variants(ty)?;
                let counts = variants.iter().map(Vec::len);
                if !counts.eq(written.iter().map(|it| it.len())) {
                    return Err(self.no_type(ty, "its interface has other fields"));
                }
                let is_inside = is_inside || shape.reprs != ["transparent"];
                for (ty, field) in variants.iter().flatten().zip(written.into_iter().flatten()) {
                    let is_phantom =
                        matches!(self.types.get(*ty), Type::Named(it, _) if it == PHANTOM);
                    self.check_c(*ty, is_inside || is_phantom)?;
                    self.check_address(*ty, &field.ty, true)?;
                }
                match self.layout(ty)?.size {
                    0 => Err(self.no_type(ty, "nothing there has no size")),
                    _ => Ok(()),
                }
            }
            Type::Const(_) | Type::Witness(..) => Err(self.no_type(ty, "it is no type")),
        }
    }

    /// Refuses a reference to what C may lay out in another way. MIR has no more of one than that it is an address, so the source
    /// has to say where it leads. A raw pointer is only an address to both sides, and nobody promised what it leads to.
    fn check_address(&mut self, ty: Id, written: &interface::Type, is_field: bool) -> Result<()> {
        if !self.has_address(ty) {
            return Ok(());
        }
        self.check_target(written, is_field)
            .map_err(|why| format!("no translation for `{written}` in C: {why}"))
    }

    /// Whether the source may have a reference here.
    fn has_address(&self, ty: Id) -> bool {
        match self.types.get(ty) {
            Type::NonNull => true,
            Type::MaybeUninit(inner) | Type::Array(inner, _) => self.has_address(*inner),
            Type::Named(path, arguments) if [OPTION, MAYBE_UNINIT].contains(&path.as_str()) => {
                arguments.iter().any(|it| self.has_address(*it))
            }
            Type::Named(path, arguments) if path == RESULT => {
                (arguments.first()).is_some_and(|it| *self.types.get(*it) == Type::NonNull)
            }
            Type::Named(..) => self.slice_of(ty).is_some(),
            _ => false,
        }
    }

    fn check_target(&mut self, written: &interface::Type, is_field: bool) -> Result<()> {
        use interface::Type as Of;
        if is_field {
            let mut field = written;
            loop {
                field = match field {
                    Of::MaybeUninit(inner) | Of::Array(inner, _) => inner,
                    Of::Named {
                        path, arguments, ..
                    } if [OPTION, MAYBE_UNINIT, SLOT].contains(&path.as_str()) => {
                        arguments.first().ok_or("a wrapper has no field")?
                    }
                    Of::Reference { target, .. } => {
                        let supported = match &**target {
                            Of::Pointer { .. } => true,
                            Of::Scalar(name) => matches!(name.as_str(), "u8" | "i8"),
                            Of::Named {
                                path, arguments, ..
                            } => {
                                arguments.is_empty()
                                    && (path == NON_NULL
                                        || self.unit.exports.exposure(path) == Exposure::Opaque)
                            }
                            _ => false,
                        };
                        if !supported {
                            return Err(format!(
                                "nothing says that C has the layout of `{target}` because a reference field needs a concrete pointee check"
                            ));
                        }
                        break;
                    }
                    _ => break,
                };
            }
        }
        // C has room there for the address, which is all that one is, or null.
        if let Of::Reference {
            access: Access::Unique,
            target,
            ..
        } = option_of(written).unwrap_or(written)
            && let Some((path, is_maybe)) = room_for(target)
            && (self.is_pointer_path(path) || self.is_borrow_path(path))
        {
            let ty = self.types.find(&Type::Named(path.into(), Vec::new()))?;
            if self.is_borrow_path(path) && !is_maybe {
                return self.check_borrow(ty, path);
            }
            self.check_pointer(ty, path)?;
            return match !is_maybe || self.is_address(ty)? {
                true => Ok(()),
                false => Err("only an address can be missing".into()),
            };
        }
        // Goes past all that is before a number or a type of our crates.
        let mut ty = written;
        let mut is_indexed = false;
        loop {
            ty = match ty {
                Of::Pointer { .. } => return Ok(()),
                // What is there isn't next to anything, whatever has the address.
                Of::Reference { target, .. } => {
                    is_indexed = false;
                    target
                }
                Of::MaybeUninit(it) => it,
                Of::Array(it, _) => {
                    is_indexed = true;
                    it
                }
                Of::Named {
                    path, arguments, ..
                } => match (path.as_str(), &arguments[..]) {
                    (NON_NULL, _) => return Ok(()),
                    (MAYBE_UNINIT | SLOT, [it]) => it,
                    (SLICE | MUT_SLICE, [it]) => {
                        // Nothing looks for null in memory of C's.
                        if !std::ptr::eq(ty, written) {
                            return Err("a slice is a parameter there, as an address and a length, and nothing leads to one".into());
                        }
                        is_indexed = true;
                        it
                    }
                    (OPTION, [it]) => {
                        let is_address = matches!(it, Of::Reference { .. })
                            || [Some(NON_NULL), Some(SLICE), Some(MUT_SLICE)].contains(&it.path());
                        if !is_address {
                            return Err("only an address can be missing".into());
                        }
                        it
                    }
                    // `check_c` says that null is all that the error is.
                    (RESULT, [it, _]) if matches!(it, Of::Reference { .. }) => it,
                    _ => break,
                },
                _ => break,
            };
        }
        match ty {
            Of::Float(_) | Of::MaybeNan(_) => return Ok(()),
            // All that MIR has of a private field.
            Of::Other(_) => return Err("nothing says where a private field leads".into()),
            Of::Scalar(name) if !["char", "u128", "i128"].contains(&name.as_str()) => {
                return Ok(());
            }
            Of::Named {
                path, arguments, ..
            // One in a field could lead back to the type that has it.
            } if arguments.is_empty() && !is_field => {
                let own = self.types.find(&Type::Named(path.clone(), Vec::new()))?;
                let shape = self.unit.exports.shape(path);
                if self.is_known_by_one(own) {
                    return match is_indexed {
                        true => Err(format!(
                            "only one side knows the size of a `{ty}`, so the other can't find the next one"
                        )),
                        false => Ok(()),
                    };
                }
                if shape.is_some() {
                    return self.check_c(own, true);
                }
            }
            _ => {}
        }
        Err(format!(
            "nothing says that C has the layout of `{ty}`. A reference leads to numbers or, but for one in a field, to a public type of our crates"
        ))
    }

    /// MIR has each type's layout, and not whether the source promised that it is C's.
    fn check_repr(&self, ty: Id, path: &str) -> Result<&'t Shape> {
        let shape = self.unit.exports.shape(path);
        let Some(shape) = shape else {
            return Err(self.no_type(ty, "it isn't a public type of our crates, with a `repr`"));
        };
        if !shape.generics.is_empty() {
            return Err(self.no_type(ty, "C has no generic types"));
        }
        let reprs: Vec<&str> = shape.reprs.iter().map(String::as_str).collect();
        let is_number = |it: &str| {
            let digits = it.strip_prefix(['u', 'i']).unwrap_or_default();
            ["8", "16", "32", "64"].contains(&digits)
        };
        match (&reprs[..], shape.variants.is_some()) {
            (["C"] | ["transparent"], false) => Ok(shape),
            ([it], true) if is_number(it) => Ok(shape),
            (_, true) => Err(self.no_type(ty, "an enum needs a `repr` with just its number")),
            (_, false) => Err(self.no_type(ty, "a struct needs `repr(C)`, and nothing else in it")),
        }
    }

    /// Adds each scalar of a value at this offset, in every variant, as C has it.
    fn scalars(&mut self, ty: Id, offset: u64, into: &mut Vec<(u64, Scalar)>) -> Result<()> {
        if matches!(self.types.get(ty), Type::Named(path, _) if self.is_borrow_path(path)) {
            into.extend(borrow().scalars.iter().map(|it| (offset + it.0, it.1)));
            return Ok(());
        }
        if let Type::Named(path, _) = self.types.get(ty)
            && let Some(text) = self.numbers_of(path)
        {
            let (bits, count) = numbers(text)?;
            let all = 0..count.min(33);
            let all = all.map(|it| {
                (
                    offset + it * u64::from(bits / 8),
                    Scalar::integer(bits, false),
                )
            });
            into.extend(all);
            return Ok(());
        }
        self.scalars_within(ty, offset, into)
    }

    fn scalars_within(&mut self, ty: Id, offset: u64, into: &mut Vec<(u64, Scalar)>) -> Result<()> {
        if let Some(it) = self.scalar_of(ty) {
            into.push((offset, it));
            return Ok(());
        }
        match self.types.get(ty).clone() {
            Type::MaybeUninit(inner) => self.scalars(inner, offset, into)?,
            Type::Array(element, len) => {
                let size = self.layout(element)?.size;
                // Nobody asks about more than fits in registers, which is 32 bytes.
                for index in 0..len.min(33) {
                    self.scalars(element, offset + index * size, into)?;
                }
            }
            Type::Named(path, _) if [OPTION, RESULT, BOX].contains(&path.as_str()) => {
                into.push((offset, POINTER));
            }
            Type::Named(..) => {
                let layout = self.layout(ty)?;
                let (at, bytes) = layout.tag;
                if bytes > 0 {
                    let bits = 8 * bytes as u32;
                    into.push((offset + at, self.tag_of(ty, bits)));
                }
                let variants = self.types.variants(ty)?;
                for (fields, offsets) in variants.iter().zip(&layout.offsets) {
                    for (field, at) in fields.iter().zip(offsets) {
                        self.scalars(*field, offset + at, into)?;
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// Whether `clang` may drop half of what comes after the number of an enum in this value. For x86-64 it takes the type of these eight
    /// bytes from the first of the largest variants. If that has one `f32` there, it passes only four bytes, whatever the others have.
    fn has_lost_floats(&mut self, ty: Id) -> Result<bool> {
        match self.types.get(ty).clone() {
            Type::MaybeUninit(inner) | Type::Array(inner, _) => return self.has_lost_floats(inner),
            Type::Named(path, _)
                if [OPTION, RESULT, BOX].contains(&path.as_str())
                    || self.slice_of(ty).is_some() =>
            {
                return Ok(false);
            }
            Type::Named(..) => {}
            _ => return Ok(false),
        }
        let layout = self.layout(ty)?;
        let variants = self.types.variants(ty)?;
        let mut kinds = Vec::new();
        for (fields, offsets) in variants.iter().zip(&layout.offsets) {
            let mut scalars = Vec::new();
            for (&field, &at) in fields.iter().zip(offsets) {
                if self.has_lost_floats(field)? {
                    return Ok(true);
                }
                self.scalars(field, at, &mut scalars)?;
            }
            scalars.sort_by_key(|it| it.0);
            if !scalars.is_empty() {
                kinds.push(scalars);
            }
        }
        let is_float = |it: &(u64, Scalar)| matches!(it.1.kind, Kind::Float(_));
        Ok(layout.tag == (0, 8)
            && kinds.iter().flatten().all(is_float)
            && kinds.iter().any(|it| Some(it) != kinds.first()))
    }

    /// An enum's number, which its `repr` says the sign of.
    fn tag_of(&self, ty: Id, bits: u32) -> Scalar {
        let tag = match self.types.get(ty) {
            Type::Named(path, _) => self.unit.program.source.definitions.get(path),
            _ => None,
        };
        let tag = tag.and_then(|it| it.repr.tag);
        Scalar::integer(bits, tag.is_some_and(|it| it.is_signed()))
    }

    // ---- C calls us

    /// A function of C's with this name, which passes its arguments on to ours.
    pub fn c_export(&mut self, path: &str, symbol: &str) -> Result<String> {
        let id = self.unit.program.function(path, &[])?;
        let own = self.unit.program[id].signature.clone()?;
        let MonoSignature { parameters, result } = own;
        let source = self.unit.exports.signature(path);
        let source = source.ok_or("its interface lacks it")?;
        if self.unit.exports.binding.is_some_and(|binding| binding.jni) {
            return self.jni_export(symbol, id, source, &parameters, result);
        }
        let boundary = self.boundary(source, &parameters, result, 0, false)?;
        let signature = self.signature(&parameters, result)?;
        let name = self.function(id);
        let form = self.form(result)?;
        let mut code = self.code(symbol, symbol, None);
        let (mut own, mut arguments) = (Vec::new(), Vec::new());
        let returned = match &boundary.convention.result {
            Way::Address(attributes) => {
                own.push(format!("ptr {attributes} %result"));
                "%result".to_string()
            }
            Way::Parts(parts) if signature.is_result_in_memory => {
                room(&mut code, &form.layout, end(parts), 8)
            }
            Way::Parts(_) => String::new(),
        };
        if signature.is_result_in_memory {
            arguments.push(format!("ptr {returned}"));
        }
        let mut ways = boundary.convention.parameters.iter();
        // Where C's values with an enum are.
        // A C value can contain the address of a referenced target. Keep the pointer check
        // separate from the bit-pattern check of the value that stores that address.
        let mut pointers: Vec<(Id, String, bool)> = Vec::new();
        // Lent pointer values are already pointers, rather than addresses of
        // pointer values. They only need their nullable invariant checked here.
        let mut pointer_values: Vec<(String, bool, u64)> = Vec::new();
        let mut slices: Vec<(Id, String, String)> = Vec::new();
        // Whether C gave a length for elements at null, for each slice and borrow.
        let mut missing: Vec<String> = Vec::new();
        // C's room for each borrow that ours writes.
        let mut rooms: Vec<String> = Vec::new();
        let written = source.receiver.iter();
        let written = written.chain(source.parameters.iter().map(|it| &it.ty));
        for (it, written) in boundary.parameters.iter().zip(written) {
            let is_borrow = self.is_borrow(it.ty)?;
            let form = self.form(it.ty)?;
            let first = arguments.len();
            let mut taken = Vec::new();
            let c_ways: Vec<_> = ways.by_ref().take(it.values.len()).cloned().collect();
            let mut c_values = Vec::new();
            for way in &c_ways {
                let mut registers = Vec::new();
                for ty in self.boundary_types(it.ty, way) {
                    let name = format!("%a{}", own.len());
                    own.push(format!("{ty} {name}"));
                    registers.push(name);
                }
                c_values.push((way.clone(), registers));
            }
            // Validate the C representation before converting bools, pointers, or
            // enum tags to their narrower MIR representations. Those conversions
            // can otherwise erase the invalid bits before the check runs.
            if it.lent.is_none() && it.slice.is_none() && !it.output {
                let opaque_target =
                    it.opaque || it.target.is_some_and(|target| self.is_opaque(target));
                if it.target.is_none()
                    && let Some((Way::Address(_), registers)) = c_values.first()
                {
                    self.check_entering_address(
                        &mut code,
                        it.ty,
                        &registers[0],
                        it.opaque && it.nullable,
                    )?;
                }
                let raw = match c_values.first() {
                    Some((Way::Address(_), registers)) => Some(registers[0].clone()),
                    Some((Way::Parts(parts), _)) => {
                        let raw = room(&mut code, &form.layout, end(parts), 8);
                        for (way, registers) in &c_values {
                            if self.is_raw_bool(it.ty, way) {
                                code.line(format_args!(
                                    "store i8 {}, ptr {raw}, align 1",
                                    registers[0]
                                ));
                            } else if let Way::Parts(parts) = way {
                                put(&mut code, parts, registers, &raw);
                            }
                        }
                        Some(raw)
                    }
                    None => None,
                };
                if let Some(raw) = raw
                    && !opaque_target
                    && self.needs_entry_check(it.ty)?
                {
                    self.check_entering(&mut code, it.ty, &raw)?;
                }
            }
            for (way, registers) in c_values {
                if matches!(it.lent, Some(Lent::Pointer | Lent::Maybe)) {
                    let align = it
                        .target
                        .map(|target| self.pointer_value_alignment(target))
                        .unwrap_or(8);
                    pointer_values.push((registers[0].clone(), it.nullable, align));
                }
                if is_borrow || it.lent == Some(Lent::Borrow) {
                    // Validate the borrow struct before reading its fields. A
                    // null or misaligned caller address must fail closed.
                    self.check_entering_address(&mut code, it.ty, &registers[0], false)?;
                    // Every target passes its 32 bytes by their address.
                    missing.push(is_borrow_missing(&mut code, &registers[0]));
                }
                if self.is_room_for_borrow(written) {
                    rooms.push(registers[0].clone());
                }
                if it.slice.is_some() {
                    taken.extend(registers);
                } else if it.lent == Some(Lent::Pointer) {
                    let room = code.alloca("ptr", 8);
                    code.line(format_args!(
                        "store ptr {}, ptr {room}, align 8",
                        registers[0]
                    ));
                    arguments.push(format!("ptr {room}"));
                } else if it.lent == Some(Lent::Maybe) {
                    let room = code.alloca("ptr", 8);
                    let own = &registers[0];
                    code.line(format_args!("store ptr {own}, ptr {room}, align 8"));
                    let is_none = code.value(format_args!("icmp eq ptr {own}, null"));
                    let lent =
                        code.value(format_args!("select i1 {is_none}, ptr null, ptr {room}"));
                    arguments.push(format!("ptr {lent}"));
                } else if it.lent == Some(Lent::Borrow) {
                    arguments.push(format!("ptr {}", registers[0]));
                } else {
                    let registers = if self.is_raw_bool(it.ty, &way) {
                        vec![code.value(format_args!("trunc i8 {} to i1", registers[0]))]
                    } else {
                        registers
                    };
                    arguments.extend(ours(&mut code, &form, &way, &registers));
                }
            }
            if let (Some(align), [address, len]) = (it.slice, &taken[..]) {
                // C may give null for a slice without elements, and Rattle has no such slice.
                missing.push(is_missing(&mut code, address, len));
                let element = self.slice_of(it.ty).ok_or("slice has no element")?;
                slices.push((element, address.clone(), len.clone()));
                let is_null = code.value(format_args!("icmp eq ptr {address}, null"));
                let address = code.value(format_args!(
                    "select i1 {is_null}, ptr inttoptr (i64 {align} to ptr), ptr {address}"
                ));
                arguments.extend([format!("ptr {address}"), format!("i64 {len}")]);
            }
            if it.lent.is_none() && it.slice.is_none() {
                let bare = |it: &String| it.rsplit(' ').next().unwrap_or_default().to_string();
                let registers: Vec<String> = arguments[first..].iter().map(bare).collect();
                if it.output {
                    // A unique reference is caller-owned output storage. Check
                    // the storage address itself, without loading its possibly
                    // uninitialized contents.
                    let target = it.target.ok_or("an output leads nowhere")?;
                    self.check_entering_address(&mut code, target, &registers[0], it.nullable)?;
                    continue;
                }
                if let Some(target) = it.target {
                    let at = located(&mut code, &form, &registers);
                    let pointer = code.value(format_args!(
                        "load ptr, ptr {at}, align {}",
                        self.layout(it.ty)?.align.min(8)
                    ));
                    pointers.push((target, pointer, it.nullable));
                }
            }
        }
        // Only now, as LLVM wants each `alloca` in the first block.
        for it in missing {
            aborts_if(&mut code, &it);
        }
        for (element, address, len) in slices {
            self.check_entering_slice(&mut code, element, &address, &len)?;
        }
        for (target, pointer, nullable) in pointers {
            self.check_entering_pointer(&mut code, target, &pointer, nullable)?;
        }
        for (pointer, nullable, align) in pointer_values {
            self.check_pointer_value(&mut code, &pointer, align, nullable);
        }
        if matches!(boundary.convention.result, Way::Address(_)) || signature.is_result_in_memory {
            self.check_entering_output(&mut code, result, &returned, false)?;
        }
        let call = format!(
            "call fastcc {} {name}({})",
            signature.result,
            arguments.join(", ")
        );
        let registers = if signature.result == "void" {
            code.line(format_args!("{call}"));
            Vec::new()
        } else {
            let value = code.value(format_args!("{call}"));
            let count = form.registers().map_or(0, |it| it.len());
            value::split(&mut code, &signature.result, count, value)
        };
        for it in rooms {
            clears_none_at(&mut code, &it);
        }
        let way = &boundary.convention.result;
        match way {
            Way::Address(_) => {
                if !signature.is_result_in_memory {
                    value::put(&mut code, &form, &registers, &returned);
                }
                if self.is_borrow(result)? {
                    clears_none(&mut code, &returned);
                }
                code.line(format_args!("ret void"));
            }
            Way::Parts(parts) => {
                let registers = match signature.is_result_in_memory {
                    true => vec![returned],
                    false => registers,
                };
                let values = match parts[..] {
                    [] => Vec::new(),
                    _ => theirs(&mut code, &form, way, &registers),
                };
                let values = if self.is_raw_bool(result, way) {
                    values
                        .into_iter()
                        .map(|value| code.value(format_args!("zext i1 {value} to i8")))
                        .collect()
                } else {
                    values
                };
                let raw_bool = self.is_raw_bool(result, way);
                let typed = parts.iter().zip(values);
                let typed: Vec<_> = typed
                    .map(|(it, value)| {
                        let ty = if raw_bool { "i8" } else { it.ty.as_str() };
                        format!("{ty} {value}")
                    })
                    .collect();
                value::returns(&mut code, &typed);
            }
        }
        let head = format!(
            "\n; {path}\ndefine {} @{symbol}({}) #0",
            self.boundary_result_text(result, way),
            own.join(", ")
        );
        Ok(self.defined(&head, code))
    }

    fn is_raw_bool(&mut self, ty: Id, way: &Way) -> bool {
        let is_bool = self
            .within(ty)
            .ok()
            .is_some_and(|ty| matches!(self.types.get(ty), Type::Bool));
        is_bool
            && matches!(way, Way::Parts(parts) if parts.len() == 1 && ["i1", "i8"].contains(&parts[0].ty.as_str()))
    }

    fn boundary_types(&mut self, ty: Id, way: &Way) -> Vec<String> {
        if self.is_raw_bool(ty, way) {
            let Way::Parts(parts) = way else {
                unreachable!();
            };
            let [part] = parts.as_slice() else {
                unreachable!();
            };
            return vec![format!("i8 {}", part.attribute).trim_end().to_string()];
        }
        types(way)
    }

    fn boundary_result_text(&mut self, ty: Id, way: &Way) -> String {
        if self.is_raw_bool(ty, way) {
            let Way::Parts(parts) = way else {
                unreachable!();
            };
            let [part] = parts.as_slice() else {
                unreachable!();
            };
            return format!("{} i8", part.attribute).trim_start().to_string();
        }
        result_text(way)
    }

    fn imported_result_text(&mut self, symbol: &str, ty: Id, way: &Way) -> String {
        if !symbol.starts_with("mir2llvm_") && self.is_raw_bool(ty, way) {
            let Way::Parts(parts) = way else {
                unreachable!();
            };
            let [part] = parts.as_slice() else {
                unreachable!();
            };
            return format!("{} i8", part.attribute).trim_start().to_string();
        }
        result_text(way)
    }

    // ---- We call C

    /// The body of a function that a crate only declares: it calls C's, in the place of the program's model.
    pub fn import_text(
        &mut self,
        mut code: Code<'t>,
        path: &str,
        symbol: &str,
        parameters: &[Id],
        result: Id,
    ) -> Result<Code<'t>> {
        let source = self.unit.exports.import(path);
        let source = source.ok_or("its interface lacks it")?;
        if self.unit.exports.binding.is_some_and(|binding| binding.jni)
            && path.starts_with("jni_raw::")
        {
            return self.jni_import(code, path, symbol, parameters, result);
        }
        // C's function is one of its arguments, and doesn't get itself.
        let is_called = symbol == CALLED;
        if is_called {
            let first = source.parameters.first().map(|it| &it.ty);
            let is_function = first.is_some_and(|it| {
                let is_opaque = |path| self.unit.exports.exposure(path) == Exposure::Opaque;
                matches!(it, interface::Type::Reference { target, .. } if plain(target).is_some_and(is_opaque))
            });
            if source.receiver.is_some() || !is_function {
                return Err(format!(
                    "the first argument of {path} has to be a `&` of an opaque type, as C's function is there"
                ));
            }
        }
        let boundary = self.boundary(source, parameters, result, usize::from(is_called), true)?;
        if boundary.parameters.iter().any(|it| it.lent.is_some()) {
            return Err(
                "C only borrows what it calls ours with, and not the other way around".into(),
            );
        }
        let signature = self.signature(parameters, result)?;
        let form = self.form(result)?;
        let (mut declared, mut given) = (Vec::new(), Vec::new());
        let returned = match (&boundary.convention.result, signature.is_result_in_memory) {
            (_, true) => "%a0".to_string(),
            (Way::Address(_), false) => room(&mut code, &form.layout, 0, 1),
            (Way::Parts(_), false) => String::new(),
        };
        if let Way::Address(attributes) = &boundary.convention.result {
            declared.push(format!("ptr {attributes}"));
            given.push(format!("ptr {attributes} {returned}"));
        }
        let mut next = usize::from(signature.is_result_in_memory);
        let callee = match is_called {
            true => format!("%a{next}"),
            false => format!("@{symbol}"),
        };
        next += usize::from(is_called);
        let mut ways = boundary.convention.parameters.iter();
        let external_bool = !symbol.starts_with("mir2llvm_");
        // Where C may have written a value.
        let mut written = Vec::new();
        for it in boundary.parameters.iter().skip(usize::from(is_called)) {
            let form = self.form(it.ty)?;
            let count = form.registers().map_or(1, |it| it.len());
            let registers: Vec<_> = (next..next + count).map(|it| format!("%a{it}")).collect();
            next += count;
            if let Some(target) = it.target {
                written.push(Written::Reference {
                    ty: target,
                    at: registers[0].clone(),
                    nullable: it.nullable,
                    output: it.output,
                });
            }
            if it.slice.is_some()
                && matches!(self.types.get(it.ty), Type::Named(path, _) if path == MUT_SLICE)
            {
                let [address, len] = registers.as_slice() else {
                    return Err("a mutable slice has another C representation".into());
                };
                written.push(Written::Slice {
                    element: self.slice_of(it.ty).ok_or("slice has no element")?,
                    address: address.clone(),
                    len: len.clone(),
                });
            }
            for (index, way) in ways.by_ref().take(it.values.len()).enumerate() {
                let values = match it.slice {
                    Some(_) => vec![registers[index].clone()],
                    None => theirs(&mut code, &form, way, &registers),
                };
                let values = if external_bool && self.is_raw_bool(it.ty, way) {
                    values
                        .into_iter()
                        .map(|value| code.value(format_args!("zext i1 {value} to i8")))
                        .collect()
                } else {
                    values
                };
                for (ty, value) in (if external_bool {
                    self.boundary_types(it.ty, way)
                } else {
                    types(way)
                })
                .into_iter()
                .zip(values)
                {
                    given.push(format!("{ty} {value}"));
                    declared.push(ty);
                }
            }
        }
        let way = &boundary.convention.result;
        let call = format!(
            "call {} {callee}({}) nounwind",
            self.imported_result_text(symbol, result, way),
            given.join(", ")
        );
        let referent = self.target_of(&source.result)?;
        let nullable = self.is_nullable(&source.result)?;
        let record_reference =
            |code: &mut Code, target: Id, at: &str, written: &mut Vec<Written>| {
                let pointer = value::at(code, at, 0);
                let align = form.layout.align.min(8);
                let at = code.value(format_args!("load ptr, ptr {pointer}, align {align}"));
                written.push(Written::Reference {
                    ty: target,
                    at,
                    nullable,
                    output: false,
                });
            };
        match way {
            Way::Parts(parts) if !parts.is_empty() => {
                let ty = if !symbol.starts_with("mir2llvm_") && self.is_raw_bool(result, way) {
                    "i8".to_string()
                } else {
                    whole_type(parts)
                };
                let value = code.value(format_args!("{call}"));
                let values = value::split(&mut code, &ty, parts.len(), value);
                if !symbol.starts_with("mir2llvm_") && self.is_raw_bool(result, way) {
                    let invalid = code.value(format_args!("icmp ugt i8 {}, 1", values[0]));
                    aborts_if(&mut code, &invalid);
                }
                if let Some(element) = self.maybe_slice(result) {
                    let raw = room(&mut code, &form.layout, end(parts), 8);
                    put(&mut code, parts, &values, &raw);
                    let address = value::at(&mut code, &raw, 0);
                    let address = code.value(format_args!("load ptr, ptr {address}, align 8"));
                    let len = value::at(&mut code, &raw, 8);
                    let len = code.value(format_args!("load i64, ptr {len}, align 8"));
                    let missing = is_missing(&mut code, &address, &len);
                    aborts_if(&mut code, &missing);
                    self.check_entering_slice(&mut code, element, &address, &len)?;
                }
                if signature.is_result_in_memory {
                    put(&mut code, parts, &values, &returned);
                    if self.needs_written_check(result)? {
                        written.push(Written::Value {
                            ty: result,
                            at: returned.clone(),
                        });
                    }
                    if let Some(target) = referent {
                        record_reference(&mut code, target, &returned, &mut written);
                    }
                    self.check_written(&mut code, written)?;
                    code.line(format_args!("ret void"));
                } else {
                    let values =
                        if !symbol.starts_with("mir2llvm_") && self.is_raw_bool(result, way) {
                            vec![code.value(format_args!("trunc i8 {} to i1", values[0]))]
                        } else {
                            values
                        };
                    // Before `ours` makes a bit of a `bool`, which would hide any other byte.
                    if !self.is_raw_bool(result, way) && self.needs_written_check(result)? {
                        let raw = room(&mut code, &form.layout, end(parts), 8);
                        put(&mut code, parts, &values, &raw);
                        self.check_entering(&mut code, result, &raw)?;
                    }
                    if let Some(target) = referent {
                        let raw = room(&mut code, &form.layout, end(parts), 8);
                        put(&mut code, parts, &values, &raw);
                        record_reference(&mut code, target, &raw, &mut written);
                    }
                    let typed = ours(&mut code, &form, way, &values);
                    self.check_written(&mut code, written)?;
                    value::returns(&mut code, &typed);
                }
            }
            _ => {
                code.line(format_args!("{call}"));
                if let Way::Address(_) = way
                    && let Some(element) = self.maybe_slice(result)
                {
                    let address = code.value(format_args!("load ptr, ptr {returned}, align 8"));
                    let len_at = value::at(&mut code, &returned, 8);
                    let len = code.value(format_args!("load i64, ptr {len_at}, align 8"));
                    let missing = is_missing(&mut code, &address, &len);
                    aborts_if(&mut code, &missing);
                    self.check_entering_slice(&mut code, element, &address, &len)?;
                }
                if matches!(way, Way::Address(_)) && self.needs_written_check(result)? {
                    written.push(Written::Value {
                        ty: result,
                        at: returned.clone(),
                    });
                }
                if let Some(target) = referent {
                    record_reference(&mut code, target, &returned, &mut written);
                }
                self.check_written(&mut code, written)?;
                let typed = match (way, signature.is_result_in_memory) {
                    (Way::Address(_), false) => value::passed(&mut code, &form, &returned),
                    _ => Vec::new(),
                };
                value::returns(&mut code, &typed);
            }
        }
        if !is_called {
            let result_text = self.imported_result_text(symbol, result, way);
            self.declare_import(symbol, &result_text, &declared)?;
        }
        Ok(code)
    }

    fn check_written(&mut self, code: &mut Code, written: Vec<Written>) -> Result<()> {
        for it in written {
            match it {
                Written::Value { ty, at } => self.check_entering(code, ty, &at)?,
                Written::Slice {
                    element,
                    address,
                    len,
                } => {
                    self.check_entering_slice(code, element, &address, &len)?;
                }
                Written::Reference {
                    ty,
                    at,
                    nullable,
                    output,
                } => {
                    if output {
                        self.check_entering_output(code, ty, &at, nullable)?;
                    } else {
                        self.check_entering_pointer(code, ty, &at, nullable)?;
                    }
                }
            }
        }
        Ok(())
    }
}

const OPTION: &str = "core::option::Option";
const RESULT: &str = "core::result::Result";
const BOX: &str = "alloc::boxed::Box";
const PHANTOM: &str = "core::marker::PhantomData";
const MAYBE_UNINIT: &str = "core::mem::maybe_uninit::MaybeUninit";
/// A struct of one `MaybeUninit`.
const SLOT: &str = "core::slot::Slot";
const NON_NULL: &str = "core::ptr::NonNull";

/// C's struct of a borrow.
fn borrow() -> Value {
    Value {
        size: 32,
        align: 8,
        scalars: vec![(0, POINTER), (8, U64), (16, POINTER), (24, U64)],
        is_aggregate: true,
    }
}

/// The path of a type without type arguments.
fn plain(ty: &interface::Type) -> Option<&str> {
    match ty {
        interface::Type::Named {
            path, arguments, ..
        } if arguments.is_empty() => Some(path),
        _ => None,
    }
}

/// What an `Option` may have.
fn option_of(ty: &interface::Type) -> Option<&interface::Type> {
    match ty {
        interface::Type::Named {
            path, arguments, ..
        } if path == OPTION => arguments.first(),
        _ => None,
    }
}

/// `Option<&T>` and `Result<&T, ZstErr>` both use a nullable pointer at the
/// native C boundary. The error arm of the latter is zero-sized, so its only
/// boundary information is the same null niche as `Option`.
fn nullable_of(ty: &interface::Type) -> Option<&interface::Type> {
    match ty {
        interface::Type::Named {
            path, arguments, ..
        } if [OPTION, RESULT].contains(&path.as_str()) => arguments.first(),
        _ => None,
    }
}

/// Whether a unique reference points at caller-owned storage that may be
/// uninitialized until the callee writes it.
fn is_output(ty: &interface::Type) -> bool {
    let interface::Type::Reference {
        access: Access::Unique,
        target,
        ..
    } = ty
    else {
        return false;
    };
    match &**target {
        interface::Type::MaybeUninit(_) => true,
        interface::Type::Named { path, .. } => [MAYBE_UNINIT, SLOT].contains(&path.as_str()),
        _ => false,
    }
}

/// What a function writes to memory of its caller's, by what the parameter leads to, and whether that is in an `Option`.
fn room_for(target: &interface::Type) -> Option<(&str, bool)> {
    let place = match target {
        interface::Type::MaybeUninit(it) => it,
        interface::Type::Named {
            path, arguments, ..
        } if [MAYBE_UNINIT, SLOT].contains(&path.as_str()) => arguments.first()?,
        // C has null there already.
        _ => option_of(target).and(Some(target))?,
    };
    match option_of(place) {
        Some(it) => Some((plain(it)?, true)),
        None => Some((plain(place)?, false)),
    }
}

/// Whether C has the same registers for a value as our own calls.
fn is_same(form: &Form, parts: &[Part]) -> bool {
    let own: Vec<(u64, String)> = match (&form.leaves, &form.words) {
        (Some(leaves), _) => leaves
            .iter()
            .map(|it| (it.offset, it.scalar.text()))
            .collect(),
        (None, Some(words)) => words.clone(),
        (None, None) => return false,
    };
    let c = parts.iter().map(|it| (it.offset, &it.ty));
    own.iter().map(|it| (it.0, &it.1)).eq(c)
}

/// What C passed, as our own call takes it, with the types.
pub(crate) fn ours(code: &mut Code, form: &Form, way: &Way, registers: &[String]) -> Vec<String> {
    match (way, registers) {
        (Way::Parts(parts), _) if is_same(form, parts) => parts
            .iter()
            .zip(registers)
            .map(|(part, it)| format!("{} {it}", part.ty))
            .collect(),
        (Way::Parts(parts), _) => {
            let room = room(code, &form.layout, end(parts), 8);
            put(code, parts, registers, &room);
            value::passed(code, form, &room)
        }
        // The memory is only the callee's.
        (Way::Address(_), [address, ..]) => value::passed(code, form, address),
        (Way::Address(_), []) => Vec::new(),
    }
}

/// What our own call passed, as C takes it, without the types.
fn theirs(code: &mut Code, form: &Form, way: &Way, registers: &[String]) -> Vec<String> {
    match way {
        Way::Parts(parts) if is_same(form, parts) => registers.to_vec(),
        Way::Parts(parts) => {
            let from = memory(code, form, registers, end(parts), 8, true);
            let load = |it: &Part| {
                let from = at(code, &from, it.offset);
                code.value(format_args!("load {}, ptr {from}, align 8", it.ty))
            };
            parts.iter().map(load).collect()
        }
        // C may write to what it gets, so it needs a copy, which LLVM makes only for `byval`. The stack has nothing with a smaller
        // alignment.
        Way::Address(attributes) => {
            let is_copied = !attributes.is_empty();
            vec![memory(code, form, registers, 0, 8, is_copied)]
        }
    }
}

/// The types of the parameters that a value takes, with what LLVM has to know of each.
fn types(way: &Way) -> Vec<String> {
    let text = |ty: &str, attribute: &str| format!("{ty} {attribute}").trim_end().to_string();
    match way {
        Way::Address(attributes) => vec![text("ptr", attributes)],
        Way::Parts(parts) => parts.iter().map(|it| text(&it.ty, it.attribute)).collect(),
    }
}

/// The type of what a call gives in registers.
pub(crate) fn whole_type(parts: &[Part]) -> String {
    match parts {
        [] => "void".into(),
        [only] => only.ty.clone(),
        _ => {
            let types: Vec<&str> = parts.iter().map(|it| it.ty.as_str()).collect();
            format!("{{ {} }}", types.join(", "))
        }
    }
}

pub(crate) fn result_text(way: &Way) -> String {
    match way {
        Way::Address(_) => "void".into(),
        Way::Parts(parts) => {
            let attribute = parts.first().map_or("", |it| it.attribute);
            format!("{attribute} {}", whole_type(parts))
                .trim_start()
                .into()
        }
    }
}

/// Where the last part ends.
fn end(parts: &[Part]) -> u64 {
    parts.last().map_or(0, |it| it.offset + it.bytes)
}

/// New memory for a value, with at least this size and alignment.
fn room(code: &mut Code, layout: &Layout, bytes: u64, align: u64) -> String {
    let size = layout.size.max(bytes);
    code.alloca(&format!("[{size} x i8]"), layout.align.max(align))
}

/// Where a value is that ours has in these registers, or at the address in the only one.
fn located(code: &mut Code, form: &Form, registers: &[String]) -> String {
    if form.registers().is_none() {
        return registers[0].clone();
    }
    let at = room(code, &form.layout, 0, 1);
    value::put(code, form, registers, &at);
    at
}

/// Where a value is that our own call passes, with at least this many bytes there, and this alignment. Our caller may use it again, so
/// it is only the caller's own if it `is_read` there and nothing more.
fn memory(
    code: &mut Code,
    form: &Form,
    registers: &[String],
    bytes: u64,
    align: u64,
    is_read: bool,
) -> String {
    let layout = &form.layout;
    if form.registers().is_some() {
        let room = room(code, layout, bytes, align);
        value::put(code, form, registers, &room);
        return room;
    }
    let own = registers.first().cloned().unwrap_or_default();
    if is_read && bytes <= layout.size && align <= layout.align {
        return own;
    }
    let room = room(code, layout, bytes, align);
    value::copy(code, layout, &room, &own, false);
    room
}

/// Puts what C passed in registers into memory that `room` made for it.
fn put(code: &mut Code, parts: &[Part], registers: &[String], to: &str) {
    for (part, value) in parts.iter().zip(registers) {
        let to = at(code, to, part.offset);
        code.line(format_args!("store {} {value}, ptr {to}, align 8", part.ty));
    }
}
