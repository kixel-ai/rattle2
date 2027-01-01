//! Byte positions at each end of a call. Classification is from MIR layout,
//! the source interface and the target, never inferred from the LLVM call.
use super::*;
use crate::llvm::{Attribute as A, Target};
use rattle_ir::interface::{self, Type as Written};

#[derive(Clone, Debug)]
pub(super) struct Part {
    pub at: u64,
    pub ty: Ty,
    pub attributes: Vec<A>,
}

impl Part {
    pub(super) fn new(at: u64, ty: Ty) -> Self {
        Self {
            at,
            ty,
            attributes: vec![],
        }
    }
    fn scalar(target: Target, ty: Ty, signed: bool) -> Self {
        let mut own = Self::new(0, ty);
        if target.extends(&own.ty) {
            own.attributes
                .push(if signed { A::SignExt } else { A::ZeroExt });
        }
        own
    }
}

#[derive(Clone, Debug)]
pub(super) struct Pass {
    pub size: u64,
    pub align: u64,
    /// None means one pointer to a complete memory object.
    pub parts: Option<Vec<Part>>,
    pub attributes: Vec<A>,
}

impl Pass {
    /// Whether a byte of the value is in what this passes. No register has a struct's padding.
    pub fn carries(&self, at: u64, target: Target) -> Step<bool> {
        let Some(parts) = &self.parts else {
            return Ok(true);
        };
        for part in parts {
            if (part.at..part.at + llvm::stored_bytes(&part.ty, target)?).contains(&at) {
                return Ok(true);
            }
        }
        Ok(false)
    }

    pub fn registers(&self) -> Vec<Part> {
        self.parts.clone().unwrap_or_else(|| {
            vec![Part {
                at: 0,
                ty: Ty::Pointer,
                attributes: self.attributes.clone(),
            }]
        })
    }

    pub fn result(&self) -> (Ty, Vec<A>) {
        match self.parts.as_deref() {
            None | Some([]) => (Ty::Void, vec![]),
            Some([one]) => (one.ty.clone(), one.attributes.clone()),
            Some(many) => (
                Ty::Struct(many.iter().map(|p| p.ty.clone()).collect()),
                vec![],
            ),
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Mode {
    Value,
    Slice(u64),
    Borrow,
    LentBorrow,
    LentPointer(bool),
    Reference(Id, bool),
    /// The address of an opaque type of C's, of which nothing but null is known. Only an `Option` may be null.
    Opaque(bool),
    /// The address of C's room for a borrow, which the call writes unless it is null. Only an `Option` may be null.
    Room(bool),
}

pub(super) struct Arg {
    pub id: Id,
    pub mode: Mode,
    pub outer: Pass,
    pub inner: Pass,
}

pub(super) struct Contract {
    pub jni: Option<Jni>,
    pub params: Vec<Arg>,
    pub result: Arg,
}

#[derive(Clone, Copy)]
pub(super) enum WebPassing {
    Plain,
    Lent,
    Optional,
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Jni {
    Contract,
    Address,
    /// The result and non-scalar values live in buffers addressed by jlongs.
    Entry,
}

impl Module<'_> {
    fn internal_pass(&mut self, id: Id) -> Step<Pass> {
        let form = self.form(id)?;
        let parts = if let Some(leaves) = &form.leaves {
            Some(
                leaves
                    .iter()
                    .map(|leaf| Part::new(leaf.offset, leaf.register()))
                    .collect(),
            )
        } else {
            form.words.as_ref().map(|words| {
                words
                    .iter()
                    .map(|(at, _, ty)| Part::new(*at, ty.clone()))
                    .collect()
            })
        };
        Ok(Pass {
            size: form.shape.size,
            align: form.shape.align,
            parts,
            attributes: vec![],
        })
    }

    pub(super) fn web_contract(&mut self, path: &str, passing: &[WebPassing]) -> Step<Contract> {
        let (params, result) = self.types_of(path, &[])?;
        if params.len() != passing.len() {
            return failed("web parameter count differs from MIR");
        }
        let mut arg = |id, pair, optional, is_result| -> Step<Arg> {
            let mut inner = self.internal_pass(id)?;
            let mut parts = if pair {
                Some(vec![Part::new(0, Ty::Pointer), Part::new(4, Ty::Int(32))])
            } else if self.types.get(id) == &Type::Unit && is_result && inner.size == 0 {
                Some(vec![])
            } else {
                self.by_value(id)
                    .map(|(ty, ext)| vec![Part::scalar(Target::Wasm32, ty, ext == Some("signext"))])
            };
            if optional {
                let shape = self.shape(id)?;
                let form = self.form(id)?;
                if shape.size != 4
                    || shape.align != 4
                    || shape.tag != (0, 4)
                    || shape.tags != [Some(0), None]
                    || shape.untagged != Some(1)
                    || shape.offsets != [vec![], vec![0]]
                    || form.registers() != Some(vec![Ty::Pointer])
                {
                    return failed("optional handle has other wasm32 niche layout or registers");
                }
                parts = Some(vec![Part::new(0, Ty::Pointer)]);
                inner.parts = Some(vec![Part::new(0, Ty::Pointer)]);
            }
            Ok(Arg {
                id,
                mode: Mode::Value,
                outer: Pass {
                    parts,
                    ..inner.clone()
                },
                inner,
            })
        };
        Ok(Contract {
            jni: None,
            params: params
                .into_iter()
                .zip(passing)
                .map(|(id, kind)| {
                    let pair = matches!(kind, WebPassing::Lent);
                    let optional = matches!(kind, WebPassing::Optional);
                    arg(id, pair, optional, false)
                })
                .collect::<Step<_>>()?,
            result: arg(result, false, false, true)?,
        })
    }

    pub(super) fn c_contract(
        &mut self,
        path: &str,
        generics: &[Id],
        signature: &interface::Signature,
        // The leading parameters that aren't C's.
        skipped: usize,
        // Whether both sides are LLVM of ours, where a `bool` stays one bit.
        is_own: bool,
    ) -> Step<Contract> {
        let (params, result) = self.types_of(path, generics)?;
        let written = signature
            .receiver
            .iter()
            .chain(signature.parameters.iter().map(|p| &p.ty));
        if written.clone().count() != params.len() {
            return failed("C interface parameter count differs from MIR");
        }
        let mut written = written.skip(skipped);
        let mut free = [6usize, 8];
        let result = self.c_arg(result, &signature.result, true, is_own, &mut free)?;
        if result.outer.parts.is_none() {
            free[0] -= 1;
        }
        let params = params
            .into_iter()
            .skip(skipped)
            .map(|id| {
                self.c_arg(
                    id,
                    written.next().ok_or("missing C parameter")?,
                    false,
                    is_own,
                    &mut free,
                )
            })
            .collect::<Step<_>>()?;
        Ok(Contract {
            jni: None,
            params,
            result,
        })
    }

    pub(super) fn jni_contract(
        &mut self,
        path: &str,
        name: &str,
        signature: &interface::Signature,
    ) -> Step<Contract> {
        let (params, result) = self.types_of(path, &[])?;
        if self.terms.word() != 64
            || !name.starts_with("Java_")
            || signature.receiver.is_some()
            || signature.parameters.len() != params.len()
        {
            return failed("invalid JNI entry name, target or interface");
        }
        let jni = if name.ends_with("_Native_contract") {
            if !params.is_empty()
                || !matches!(self.types.get(result), Type::Int(i) if i.bits() == 64)
            {
                return failed("JNI contract must return a 64-bit integer and take no arguments");
            }
            Jni::Contract
        } else if name.ends_with("_address") {
            self.address_signature(&params, result)?;
            Jni::Address
        } else {
            Jni::Entry
        };
        let mut arg = |id, written: &Written, is_result| -> Step<Arg> {
            let inner = self.internal_pass(id)?;
            let base = self.transparent(id)?;
            let mode = self.mode(id, base, written, is_result, true)?;
            let mut outer = inner.clone();
            let long = |at| Part::new(at, Ty::Int(64));
            outer.parts = match (jni, is_result) {
                (Jni::Contract | Jni::Address, true) => Some(vec![long(0)]),
                (Jni::Address, false) => Some(vec![Part::new(0, Ty::Pointer)]),
                (_, true) => None,
                (_, false) => match (mode, self.types.get(id)) {
                    (Mode::Slice(_), _) => Some(vec![long(0), long(8)]),
                    (Mode::Value, Type::Int(i)) if i.bits() > 64 => {
                        return failed("JNI integer wider than jlong");
                    }
                    (Mode::Value, Type::Float(_) | Type::MaybeNan(_)) => {
                        return failed("JNI float");
                    }
                    (
                        Mode::Value,
                        Type::Bool | Type::Int(_) | Type::Usize | Type::Isize | Type::RawPointer,
                    )
                    | (Mode::Reference(..) | Mode::Room(_) | Mode::Opaque(_), _) => {
                        Some(vec![long(0)])
                    }
                    _ => None,
                },
            };
            Ok(Arg {
                id,
                mode,
                outer,
                inner,
            })
        };
        let params = params
            .into_iter()
            .zip(&signature.parameters)
            .map(|(id, p)| arg(id, &p.ty, false))
            .collect::<Step<_>>()?;
        Ok(Contract {
            jni: Some(jni),
            params,
            result: arg(result, &signature.result, true)?,
        })
    }

    pub(super) fn address_signature(&self, params: &[Id], result: Id) -> Step<()> {
        if self.terms.word() != 64
            || params.len() != 2
            || params
                .iter()
                .chain([&result])
                .any(|&id| *self.types.get(id) != Type::RawPointer)
        {
            return failed("JNI address requires two raw pointers and a pointer result");
        }
        Ok(())
    }

    pub(super) fn transparent(&mut self, mut id: Id) -> Step<Id> {
        let (_, interface) = self.binding.ok_or("no Binding")?;
        while let Type::Named(path, args) = self.types.get(id).clone() {
            if !interface
                .types
                .get(&path)
                .is_some_and(|shape| shape.reprs == ["transparent"])
            {
                break;
            }
            let mut field = None;
            for it in self.types.variants(&path, &args)?.into_iter().flatten() {
                if self.shape(it)?.size > 0 && field.replace(it).is_some() {
                    return failed("two fields in a transparent struct");
                }
            }
            id = field.ok_or("no transparent field")?;
        }
        Ok(id)
    }

    fn reference_target(&mut self, ty: &Written) -> Step<Id> {
        use rattle_ir::syntax::Int;
        let target = match ty {
            Written::Unit => Type::Unit,
            Written::Named {
                path, arguments, ..
            } if matches!(
                path.as_str(),
                "core::mem::maybe_uninit::MaybeUninit" | "core::slot::Slot"
            ) && arguments.len() == 1 =>
            {
                Type::MaybeUninit(self.reference_target(&arguments[0])?)
            }
            Written::Named {
                path, arguments, ..
            } if path == interface::OPTION && arguments.len() == 1 => {
                Type::Named(path.clone(), vec![self.reference_target(&arguments[0])?])
            }
            Written::Named {
                path, arguments, ..
            } if arguments.is_empty() && self.types.program.definitions.contains_key(path) => {
                Type::Named(path.clone(), vec![])
            }
            Written::MaybeUninit(inner) => Type::MaybeUninit(self.reference_target(inner)?),
            Written::Pointer { .. } => Type::RawPointer,
            Written::Scalar(name) if name == "bool" => Type::Bool,
            Written::Scalar(name) if name == "usize" => Type::Usize,
            Written::Scalar(name) if name == "isize" => Type::Isize,
            Written::Scalar(name) => Type::Int(
                [
                    Int::U8,
                    Int::U16,
                    Int::U32,
                    Int::U64,
                    Int::I8,
                    Int::I16,
                    Int::I32,
                    Int::I64,
                ]
                .into_iter()
                .find(|it| it.rust() == name)
                .ok_or("unsupported C scalar reference")?,
            ),
            _ => return Err(format!("unsupported C reference target {ty:?}").into()),
        };
        Ok(self.types.intern(target))
    }

    fn mode(&mut self, id: Id, base: Id, written: &Written, result: bool, jni: bool) -> Step<Mode> {
        let (binding, _) = self.binding.ok_or("no Binding")?;
        let mut mode = Mode::Value;
        let is_room = !result && self.is_room_for_borrow(written);
        let (maybe, written) = match written {
            Written::Named {
                path, arguments, ..
            } if path == interface::OPTION => (true, arguments.first().ok_or("empty Option")?),
            Written::Named {
                path, arguments, ..
            } if path == interface::RESULT => {
                let inner = arguments.first().ok_or("empty Result")?;
                let nullable = if matches!(inner, Written::Reference { .. }) {
                    let error = arguments.get(1).ok_or("Result without an error")?;
                    let error = self.reference_target(error)?;
                    self.shape(error)?.size == 0
                } else {
                    false
                };
                (nullable, if nullable { inner } else { written })
            }
            _ => (false, written),
        };
        if !is_room && let Written::Reference { target, access, .. } = written {
            mode = match &**target {
                Written::Named { path, .. }
                    if !result && !jni && binding.borrows.contains(path) && !maybe =>
                {
                    Mode::LentBorrow
                }
                Written::Named { path, .. }
                    if !result
                        && !jni
                        && binding.pointers.contains(path)
                        && *access == interface::Access::Shared =>
                {
                    Mode::LentPointer(maybe)
                }
                Written::Named { path, .. } if binding.opaque.contains(path) => Mode::Opaque(maybe),
                ty => Mode::Reference(self.reference_target(ty)?, maybe),
            };
        }
        if matches!(self.types.get(id),Type::Named(path,_) if binding.borrows.contains(path))
            || matches!(self.types.get(base),Type::Named(path,_) if binding.borrows.contains(path))
        {
            mode = Mode::Borrow;
        }
        if is_room {
            mode = Mode::Room(maybe);
        }
        if let Type::Named(path, args) = self.types.get(id).clone()
            && matches!(path.as_str(), interface::SLICE | interface::MUT_SLICE)
        {
            mode = Mode::Slice(
                self.shape(*args.first().ok_or("slice without element")?)?
                    .align,
            );
        }
        Ok(mode)
    }

    fn c_arg(
        &mut self,
        id: Id,
        written: &Written,
        result: bool,
        is_own: bool,
        free: &mut [usize; 2],
    ) -> Step<Arg> {
        let (binding, _) = self.binding.ok_or("no Binding")?;
        let inner = self.internal_pass(id)?;
        let mut outer = inner.clone();
        let base = self.transparent(id)?;
        let target = self.llvm.target;
        let mode = self.mode(id, base, written, result, false)?;
        if matches!(mode, Mode::Borrow | Mode::LentBorrow) {
            outer.size = 32;
            outer.align = 8;
        }
        let size = outer.size;
        let mut fields = Vec::new();
        let mut parts = if size == 0 {
            Some(vec![])
        } else if matches!(mode, Mode::Slice(_)) {
            Some(vec![Part::new(0, Ty::Pointer), Part::new(8, Ty::Int(64))])
        } else if mode == Mode::LentBorrow {
            None
        } else if let Some(s) = self.scalar(base) {
            Some(vec![Part::scalar(target, s.register(), s.is_signed())])
        } else if let Type::Named(path, args) = self.types.get(base).clone() {
            let shape = self.shape(base)?;
            let pointer = matches!(
                path.as_str(),
                interface::OPTION | interface::RESULT | "alloc::boxed::Box"
            ) || binding.pointers.contains(&path);
            if pointer && size == 8 {
                Some(vec![Part::new(0, Ty::Pointer)])
            } else if shape.tag.1 == size
                && !pointer
                && !matches!(mode, Mode::Borrow | Mode::LentBorrow)
            {
                let signed = self.types.program.definitions[&path]
                    .repr
                    .tag
                    .is_some_and(|t| t.is_signed());
                Some(vec![Part::scalar(target, Ty::Int(8 * size as u32), signed)])
            } else {
                if size <= 32 && !matches!(mode, Mode::Borrow | Mode::LentBorrow) {
                    if path==interface::OPTION && args.first().is_some_and(|&it|matches!(self.types.get(it),Type::Named(path,_) if matches!(path.as_str(),interface::SLICE|interface::MUT_SLICE))){
                        fields.extend([(0,Ty::Pointer),(8,Ty::Int(64))]);
                    } else { self.c_fields(base,0,&mut fields)?; }
                }
                aggregate(target, size, &fields, result, *free)?
            }
        } else {
            return Err(format!("no C convention for {}", self.types.name(id)).into());
        };
        // Raw C bools occupy a byte. The fastcc MIR side keeps its one-bit
        // register, so the boundary contract must describe the widened outer
        // part independently of the inner pass.
        if !is_own
            && self.types.get(base) == &Type::Bool
            && let Some([part]) = parts.as_deref_mut()
            && part.ty == Ty::Int(1)
        {
            part.ty = Ty::Int(8);
        }
        outer.parts = parts;
        if outer.parts.is_none() {
            if result {
                outer.attributes = vec![A::SRet(size), A::Align(outer.align)];
            } else if target.is_sysv() {
                outer.attributes = vec![A::ByVal(size), A::Align(8)];
                outer.align = 8;
            }
        } else if !result {
            for p in outer.registers() {
                let index = usize::from(matches!(p.ty, Ty::Float | Ty::Double | Ty::Vector(..)));
                free[index] = free[index].saturating_sub(1);
            }
        }
        Ok(Arg {
            id,
            mode,
            outer,
            inner,
        })
    }

    /// Whether the source has `&mut` of a `Slot` or a `MaybeUninit` of a borrow here, or an `Option` of that.
    fn is_room_for_borrow(&self, written: &Written) -> bool {
        let argument = |it: &Written, paths: &[&str]| match it {
            Written::Named {
                path, arguments, ..
            } if paths.contains(&path.as_str()) => arguments.first().cloned(),
            _ => None,
        };
        let inner = argument(written, &[interface::OPTION]);
        let Written::Reference {
            target,
            access: interface::Access::Unique,
            ..
        } = inner.as_ref().unwrap_or(written)
        else {
            return false;
        };
        let place = match target.as_ref() {
            Written::MaybeUninit(it) => Some(it.as_ref().clone()),
            it => argument(
                it,
                &["core::mem::maybe_uninit::MaybeUninit", "core::slot::Slot"],
            ),
        };
        let binding = self.binding.map(|it| it.0);
        matches!((place, binding), (Some(Written::Named { path, .. }), Some(binding)) if binding.borrows.contains(&path))
    }

    fn c_fields(&mut self, id: Id, at: u64, fields: &mut Vec<(u64, Ty)>) -> Step<()> {
        let (binding, _) = self.binding.ok_or("no Binding")?;
        let shape = self.shape(id)?;
        if shape.size == 0 {
            return Ok(());
        }
        if let Some(s) = self.scalar(id) {
            fields.push((at, s.register()));
            return Ok(());
        }
        match self.types.get(id).clone() {
            Type::Named(path, args) => {
                if let Some(array) = binding.values.get(&path) {
                    let (width, count) = array
                        .strip_prefix("[u")
                        .and_then(|s| s.strip_suffix(']'))
                        .and_then(|s| s.split_once(';'))
                        .ok_or("invalid c.values array")?;
                    let bits = width.trim().parse::<u32>().map_err(|e| e.to_string())?;
                    let count = count.trim().parse::<u64>().map_err(|e| e.to_string())?;
                    if !matches!(bits, 8 | 16 | 32 | 64)
                        || count.checked_mul(u64::from(bits / 8)) != Some(shape.size)
                    {
                        return failed("c.values size differs from MIR");
                    }
                    for i in 0..count {
                        fields.push((at + i * u64::from(bits / 8), Ty::Int(bits)));
                    }
                } else if matches!(
                    path.as_str(),
                    interface::OPTION | interface::RESULT | "alloc::boxed::Box"
                ) || binding.pointers.contains(&path)
                {
                    fields.push((at, Ty::Pointer));
                } else {
                    if shape.tag.1 != 0 {
                        fields.push((at + shape.tag.0, Ty::Int(shape.tag.1 as u32 * 8)));
                    }
                    for (variant, offsets) in self
                        .types
                        .variants(&path, &args)?
                        .iter()
                        .zip(&shape.offsets)
                    {
                        for (&field, &offset) in variant.iter().zip(offsets) {
                            self.c_fields(field, at + offset, fields)?;
                        }
                    }
                }
            }
            Type::Array(element, n) => {
                let size = self.shape(element)?.size;
                for i in 0..n {
                    self.c_fields(element, at + i * size, fields)?;
                }
            }
            Type::MaybeUninit(element) => self.c_fields(element, at, fields)?,
            _ => return Err(format!("no C field rule for {}", self.types.name(id)).into()),
        }
        Ok(())
    }
}

fn aggregate(
    target: Target,
    size: u64,
    fields: &[(u64, Ty)],
    result: bool,
    free: [usize; 2],
) -> Step<Option<Vec<Part>>> {
    let integer = |at, bytes: u64| Part::new(at, Ty::Int(8 * bytes as u32));
    let pointer = |at| {
        fields.contains(&(at, Ty::Pointer))
            && fields
                .iter()
                .all(|(off, t)| *off != at || *t == Ty::Pointer)
    };
    if target == Target::WindowsX64 {
        return Ok(matches!(size, 1 | 2 | 4 | 8).then(|| vec![integer(0, size)]));
    }
    if target.is_arm() {
        if let Some((_, ty @ (Ty::Float | Ty::Double))) = fields.first() {
            let width = llvm::stored_bytes(ty, target)?;
            let n = size / width;
            if n <= 4
                && n * width == size
                && n as usize == fields.len()
                && (0..n).all(|i| fields.contains(&(i * width, ty.clone())))
            {
                let mut p = Part::new(0, Ty::Array(n, Box::new(ty.clone())));
                if !result && matches!(target, Target::LinuxArm64 | Target::AndroidArm64) {
                    p.attributes.push(A::AlignStack(8));
                }
                return Ok(Some(vec![p]));
            }
        }
        return Ok(match size {
            1..=8 if result => Some(vec![integer(0, size)]),
            1..=8 => Some(vec![Part::new(
                0,
                if pointer(0) { Ty::Pointer } else { Ty::Int(64) },
            )]),
            9..=16 => Some(vec![Part::new(
                0,
                Ty::Array(
                    2,
                    Box::new(if !result && pointer(0) && pointer(8) {
                        Ty::Pointer
                    } else {
                        Ty::Int(64)
                    }),
                ),
            )]),
            _ => None,
        });
    }
    if !target.is_sysv() {
        return Err("a C Binding on wasm32".into());
    }
    if size > 16 {
        return Ok(None);
    }
    let mut needed = [0usize; 2];
    let mut parts = vec![];
    for at in (0..size).step_by(8) {
        let group: Vec<_> = fields
            .iter()
            .filter(|(off, _)| (at..at + 8).contains(off))
            .collect();
        if group.is_empty() {
            return Err("a C aggregate with an empty eightbyte".into());
        }
        if group
            .iter()
            .all(|(_, ty)| matches!(ty, Ty::Float | Ty::Double))
        {
            needed[1] += 1;
            let ty = if group.iter().any(|(_, t)| *t == Ty::Double) {
                Ty::Double
            } else if group.iter().any(|(off, _)| *off == at + 4) {
                Ty::Vector(2, Box::new(Ty::Float))
            } else {
                Ty::Float
            };
            parts.push(Part::new(at, ty));
        } else {
            needed[0] += 1;
            parts.push(if pointer(at) {
                Part::new(at, Ty::Pointer)
            } else {
                integer(at, 8.min(size - at))
            });
        }
    }
    if !result && (needed[0] > free[0] || needed[1] > free[1]) {
        return Ok((size <= 8 && free[0] == 0).then(|| vec![integer(0, size)]));
    }
    Ok(Some(parts))
}
