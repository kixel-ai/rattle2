//! Symbolic execution of the small, acyclic language of boundary wrappers.
//! Each end of the call has a signature derived from MIR. Give each argument
//! and the call result independent bytes, then compare both projections of
//! every value. A wrapper must call exactly once or take a specified abort.
mod abi;
use self::abi::{Arg, Contract, Mode, Part, Pass};
use super::{Module, Report, Symbol};
use crate::llvm::{self, Cast, Compare, Function, Instruction as I, Integer, Operand as O, Ty};
use crate::term::{T, Terms};
use crate::walk::{Obligation, Step, Stop, failed};
use rattle_ir::{
    interface,
    types::{Id, Type},
};
use std::collections::{BTreeMap, HashMap, HashSet};

/// What a wrapper has to call.
#[derive(Clone, Copy)]
enum Callee<'a> {
    Named(&'a str),
    /// C's function, which the first parameter leads to. It doesn't get itself.
    Parameter,
}

impl Arg {
    fn pass(&self, outer: bool) -> &Pass {
        if outer { &self.outer } else { &self.inner }
    }
}

impl Contract {
    fn parameters(&self, outer: bool) -> Vec<Part> {
        let result = self.result.pass(outer);
        let mut params = if result.parts.is_none() {
            result.registers()
        } else {
            vec![]
        };
        for arg in &self.params {
            params.extend(arg.pass(outer).registers());
        }
        params
    }
    fn signature(
        &self,
        outer: bool,
        params: &[llvm::Parameter],
        result: &Ty,
        attributes: &[llvm::Attribute],
    ) -> Step<()> {
        let expected = self.parameters(outer);
        if self.result.pass(outer).result() != (result.clone(), attributes.to_vec()) {
            return failed("boundary result type or scalar extension differs from MIR");
        }
        if params.len() != expected.len() {
            return failed("boundary parameter count differs from MIR");
        }
        for (n, (p, e)) in params.iter().zip(expected).enumerate() {
            if p.ty != e.ty || p.attributes != e.attributes || p.noalias {
                return failed(format!(
                    "wrong scalar extension, byval/sret size, alignment or type at parameter {n}: expected {e:?}, got {p:?}"
                ));
            }
        }
        Ok(())
    }
}

impl<'p> Module<'p> {
    pub(crate) fn check_c(
        &mut self,
        binding: &'p mir2llvm::Binding,
        interface: &'p interface::Interface,
    ) -> Vec<Report> {
        self.binding = Some((binding, interface));
        let mut done = HashSet::new();
        let mut reports = vec![];
        for (path, name) in &binding.exports {
            let outcome = (|| {
                let signature = interface
                    .functions
                    .get(path)
                    .ok_or("missing C export interface")?;
                let contract = self.c_contract(path, &[], signature, 0)?;
                self.wrapper(path, name, None, contract)
            })();
            self.reports(
                &mut reports,
                name.clone(),
                format!("the C export {path}"),
                outcome,
            );
            done.insert(name.clone());
        }
        self.finish(reports, done)
    }

    pub(crate) fn check_web(
        &mut self,
        description: &mir2llvm::web::Description,
        drops: &BTreeMap<String, String>,
        plain: &[String],
    ) -> Vec<Report> {
        let mut reports = vec![];
        let mut done = HashSet::new();
        self.plain_exports(plain, &mut reports, &mut done);
        for f in &description.functions {
            let name = format!("web {}", f.path);
            let lent: Vec<_> = f.parameters.iter().map(|p| p.lent.is_some()).collect();
            let outcome = self
                .web_contract(&f.path, &lent)
                .and_then(|contract| self.wrapper(&f.path, &name, Some(&f.export), contract));
            self.reports(
                &mut reports,
                name.clone(),
                format!("the web export {}", f.path),
                outcome,
            );
            done.insert(name);
        }
        for (path, export) in drops {
            let name = format!("drop {path}");
            let outcome = self
                .web_contract(path, &[false])
                .and_then(|contract| self.wrapper(path, &name, Some(export), contract));
            self.reports(
                &mut reports,
                name.clone(),
                format!("the web drop {path}"),
                outcome,
            );
            done.insert(name);
        }
        self.finish(reports, done)
    }

    fn wrapper(
        &mut self,
        path: &str,
        name: &str,
        export: Option<&str>,
        contract: Contract,
    ) -> Step<()> {
        let code = self.code(name)?;
        if code.is_fast || code.is_internal || code.export_name.as_deref() != export {
            return failed("wrong wrapper visibility or export name");
        }
        let target = self
            .llvm
            .functions
            .iter()
            .find(|it| it.is_fast && it.is_internal && it.path.as_deref() == Some(path))
            .ok_or_else(|| Stop::Failed(format!("no fastcc target for {path}")))?;
        contract.signature(
            false,
            &target.parameters,
            &target.result,
            &target.attributes,
        )?;
        self.execute(code, &contract, Callee::Named(&target.name), true)?;
        self.bind(&Symbol::Function(path.into(), vec![]), &target.name)
    }

    pub(super) fn import(
        &mut self,
        code: &Function,
        path: &str,
        args: &[Id],
        signature: &interface::Signature,
        external: &str,
    ) -> Step<()> {
        if external == llvm::CALLED {
            return self.callback(code, path, args, signature);
        }
        let contract = self.c_contract(path, args, signature, 0)?;
        let declaration = self
            .llvm
            .declarations
            .get(external)
            .ok_or("missing C declaration")?;
        contract.signature(
            true,
            &declaration.parameters,
            &declaration.result,
            &declaration.result_attributes,
        )?;
        self.execute(code, &contract, Callee::Named(external), false)
    }

    /// Calls C's function by its address. No declaration says what that takes, so the call itself is held to MIR's contract.
    fn callback(
        &mut self,
        code: &Function,
        path: &str,
        args: &[Id],
        signature: &interface::Signature,
    ) -> Step<()> {
        let (binding, _) = self.binding.ok_or("missing C binding")?;
        let is_function = signature.receiver.is_none()
            && signature.parameters.first().is_some_and(|it| {
                matches!(&it.ty, interface::Type::Reference { target, .. }
                    if matches!(&**target, interface::Type::Named { path, arguments, .. }
                        if arguments.is_empty() && binding.opaque.contains(path)))
            });
        if !is_function {
            return failed("a C callback has no address of an opaque function");
        }
        let contract = self.c_contract(path, args, signature, 1)?;
        self.execute(code, &contract, Callee::Parameter, false)
    }
}

// An address of private storage cannot be fabricated by an integer or leak
// into an ordinary value. The third field records an optional null arm.
#[derive(Clone, Debug, PartialEq)]
enum Value {
    Bits(Vec<T>),
    /// Read from storage that nobody set all of, as C's register has a struct's padding. Only `agrees` takes one.
    Partial(Vec<Option<T>>),
    Address(usize, usize, Option<T>),
    Tuple(Vec<Option<Value>>),
}

impl Value {
    fn bytes(&self) -> Step<&[T]> {
        match self {
            Self::Bits(bytes) => Ok(bytes),
            _ => failed("expected value bytes, found a private address or tuple"),
        }
    }
    fn address(&self) -> Step<(usize, usize)> {
        match self {
            Self::Address(root, at, None) => Ok((*root, *at)),
            _ => failed("untracked or optional pointer used for memory"),
        }
    }
    fn term(&self, terms: &mut Terms) -> Step<T> {
        let bytes = self.bytes()?;
        if bytes.is_empty() || bytes.len() > 16 {
            return Err("boundary comparison wider than 128 bits".into());
        }
        Ok(terms.concat(bytes))
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Owner {
    Input,
    Output,
    Local,
    Consumed,
}

#[derive(Clone)]
struct Object {
    owner: Owner,
    align: u64,
    bytes: Vec<Option<T>>,
}

impl Object {
    fn region(&self, at: usize, size: usize, align: u64) -> Step<std::ops::Range<usize>> {
        if self.owner == Owner::Consumed
            || !align.is_power_of_two()
            || self.align < align
            || !(at as u64).is_multiple_of(align)
            || at > self.bytes.len()
            || size > self.bytes.len() - at
        {
            return failed("invalid boundary memory offset, alignment or lifetime");
        }
        Ok(at..at + size)
    }
    fn read(&self, at: usize, size: usize, align: u64) -> Step<Value> {
        let bytes = &self.bytes[self.region(at, size, align)?];
        if size > 0 && bytes.iter().all(Option::is_none) {
            return failed("read of undefined boundary bytes");
        }
        let all: Option<Vec<T>> = bytes.iter().copied().collect();
        Ok(all.map_or_else(|| Value::Partial(bytes.to_vec()), Value::Bits))
    }
    fn load(&self, at: usize, size: usize, align: u64) -> Step<Vec<T>> {
        let region = self.region(at, size, align)?;
        self.bytes[region]
            .iter()
            .copied()
            .collect::<Option<_>>()
            .ok_or_else(|| Stop::Failed("read of undefined boundary bytes".into()))
    }
}

#[derive(Clone, Default)]
struct State {
    referents: HashMap<Vec<T>, Value>,
    /// What a branch has to say of C's address before anything looks there.
    present: HashMap<Vec<T>, T>,
    registers: HashMap<usize, Value>,
    memory: Vec<Object>,
    path: Vec<T>,
    visited: HashSet<usize>,
    called: bool,
    max_size: u64,
}

fn bits(terms: &mut Terms, term: T) -> Vec<T> {
    if terms.width(term) == 1 {
        return vec![term];
    }
    (0..terms.width(term))
        .step_by(8)
        .map(|i| terms.extract(term, i, 8))
        .collect()
}

fn read(bytes: &[T], at: u64, size: u64) -> Step<&[T]> {
    bytes
        .get(at as usize..(at + size) as usize)
        .ok_or_else(|| Stop::Failed("another field offset or width".into()))
}

impl State {
    fn allocate(&mut self, owner: Owner, align: u64, bytes: Vec<Option<T>>) -> Value {
        let root = self.memory.len();
        self.memory.push(Object {
            owner,
            align,
            bytes,
        });
        Value::Address(root, 0, None)
    }
    fn reg(&self, op: &O) -> Step<Value> {
        if let O::Register(r) = op
            && let Some(v) = self.registers.get(r)
        {
            return Ok(v.clone());
        }
        failed(format!("untracked boundary operand {op:?}"))
    }
    fn operand(&self, m: &mut Module, ty: &Ty, op: &O) -> Step<Value> {
        match op {
            O::Number(n) => {
                let term = m.terms.constant(*n, ty.lane_bits(m.llvm.target)?);
                Ok(Value::Bits(bits(&mut m.terms, term)))
            }
            _ => self.reg(op),
        }
    }
    fn typed(&self, m: &mut Module, (ty, op): &llvm::Typed) -> Step<Value> {
        self.operand(m, ty, op)
    }
    fn put(&mut self, register: Option<usize>, value: Value) -> Step<()> {
        let reg = register.ok_or("missing boundary SSA result")?;
        if self.registers.insert(reg, value).is_some() {
            return failed("duplicate boundary SSA result");
        }
        Ok(())
    }

    fn address_of(&self, op: &O) -> Step<(usize, usize)> {
        let value = self.reg(op)?;
        match &value {
            Value::Bits(bytes) => {
                if (self.present.get(bytes)).is_some_and(|it| !self.path.contains(it)) {
                    return failed("C's room is used without a check for null");
                }
                self.referents
                    .get(bytes)
                    .ok_or("untracked boundary address")?
                    .address()
            }
            _ => value.address(),
        }
    }

    fn step(&mut self, m: &mut Module, line: &llvm::Line) -> Step<()> {
        let result = line.result;
        match &line.does {
            I::Alloca(size, align, None) if *size <= self.max_size && align.is_power_of_two() => {
                let value = self.allocate(Owner::Local, *align, vec![None; *size as usize]);
                self.put(result, value)
            }
            I::Step(1, base, (_, offset)) => {
                let (root, at) = self.address_of(base)?;
                let O::Number(offset) = offset else {
                    return failed("dynamic wrapper pointer offset");
                };
                let at = at
                    .checked_add(*offset as usize)
                    .ok_or("wrapper pointer offset overflow")?;
                if at > self.memory[root].bytes.len() {
                    return failed("wrapper pointer offset out of bounds");
                }
                self.put(result, Value::Address(root, at, None))
            }
            I::Load {
                ty,
                from,
                align,
                order,
                range,
                nonnull,
            } => {
                if order.is_some() || *nonnull {
                    return failed("metadata or atomic boundary load");
                }
                let (root, at) = self.address_of(from)?;
                let size = llvm::stored_bytes(ty, m.llvm.target)? as usize;
                let value = self.memory[root].read(
                    at,
                    size,
                    align.unwrap_or(llvm::own_align(ty, m.llvm.target)?),
                )?;
                if let Some((first, end)) = *range {
                    let own = value.term(&mut m.terms)?;
                    let width = m.terms.width(own);
                    let first = m.terms.constant(first, width);
                    let end = m.terms.constant(end, width);
                    let is_low = m.terms.less(false, own, first);
                    let is_high = m.terms.less(false, own, end);
                    let is_from = m.terms.not(is_low);
                    let goal = m.terms.and(is_from, is_high);
                    m.prove_path(self, goal, "a boundary load is outside of its `!range`");
                }
                self.put(result, value)
            }
            I::Store {
                value: (ty, from),
                to,
                align,
                order,
            } => {
                if order.is_some() {
                    return failed("atomic boundary store");
                }
                let (root, at) = self.address_of(to)?;
                let value = self.operand(m, ty, from)?;
                let bytes = value.bytes()?;
                if bytes.len() as u64 != llvm::stored_bytes(ty, m.llvm.target)? || result.is_some()
                {
                    return failed("wrong boundary store width");
                }
                let object = &mut self.memory[root];
                if !matches!(object.owner, Owner::Local | Owner::Output)
                    || object.owner == Owner::Output && !self.called
                {
                    return failed("boundary store writes input or output before the call");
                }
                let region = object.region(
                    at,
                    bytes.len(),
                    align.unwrap_or(llvm::own_align(ty, m.llvm.target)?),
                )?;
                for (slot, byte) in object.bytes[region].iter_mut().zip(bytes) {
                    *slot = Some(*byte);
                }
                Ok(())
            }
            I::Binary(Integer::And, flags, Ty::Int(1), a, b)
                if *flags == llvm::Flags::default() =>
            {
                let a = self.operand(m, &Ty::Int(1), a)?.term(&mut m.terms)?;
                let b = self.operand(m, &Ty::Int(1), b)?.term(&mut m.terms)?;
                self.put(result, Value::Bits(vec![m.terms.and(a, b)]))
            }
            I::Compare(op @ (Compare::Eq | Compare::Ne), ty, a, b) => {
                let a = self.operand(m, ty, a)?.term(&mut m.terms)?;
                let b = self.operand(m, ty, b)?.term(&mut m.terms)?;
                let mut test = m.terms.equal(a, b);
                if *op == Compare::Ne {
                    test = m.terms.not(test);
                }
                self.put(result, Value::Bits(vec![test]))
            }
            I::Select((Ty::Int(1), test), (yes_ty, yes), (no_ty, no)) => {
                if yes_ty != no_ty {
                    return failed("select has different boundary types");
                }
                let test = self.operand(m, &Ty::Int(1), test)?.term(&mut m.terms)?;
                let yes = self.operand(m, yes_ty, yes)?;
                let no = self.operand(m, no_ty, no)?;
                let value = match (yes, no) {
                    (Value::Bits(y), Value::Address(root, at, None))
                        if yes_ty == &Ty::Pointer && m.terms.concat(&y) == m.terms.zero() =>
                    {
                        Value::Address(root, at, Some(test))
                    }
                    (Value::Bits(y), Value::Bits(n)) if y.len() == n.len() => {
                        let y = m.terms.concat(&y);
                        let n = m.terms.concat(&n);
                        let picked = m.terms.pick(test, y, n);
                        Value::Bits(bits(&mut m.terms, picked))
                    }
                    _ => return failed("select changes a boundary address"),
                };
                self.put(result, value)
            }
            I::Cast(cast, flags, (from_ty, from), to_ty) if *flags == llvm::Flags::default() => {
                let value = self.operand(m, from_ty, from)?;
                let term = value.term(&mut m.terms)?;
                let width = to_ty.lane_bits(m.llvm.target)?;
                let converted = match cast {
                    Cast::Trunc if width == 1 && m.terms.width(term) == 8 => {
                        m.terms.extract(term, 0, width)
                    }
                    Cast::ZExt if width == 8 && m.terms.width(term) == 1 => {
                        m.terms.zero_extend(term, width)
                    }
                    Cast::IntToPtr if *to_ty == Ty::Pointer => {
                        return failed("fabricated boundary pointer");
                    }
                    _ => return failed("unsupported boundary cast"),
                };
                self.put(result, Value::Bits(bits(&mut m.terms, converted)))
            }
            I::ExtractValue(value, index) => {
                let Value::Tuple(values) = self.operand(m, &Ty::Struct(vec![]), value)? else {
                    return failed("extractvalue from a scalar");
                };
                self.put(
                    result,
                    values
                        .get(*index)
                        .cloned()
                        .flatten()
                        .ok_or("extractvalue of undef")?,
                )
            }
            I::InsertValue(ty @ Ty::Struct(fields), aggregate, value, index) => {
                if fields.get(*index) != Some(&value.0) {
                    return failed("wrong insertvalue field");
                }
                let mut values = match if *aggregate == O::Undef {
                    Value::Tuple(vec![None; fields.len()])
                } else {
                    self.operand(m, ty, aggregate)?
                } {
                    Value::Tuple(values) => values,
                    _ => return failed("insertvalue into a scalar"),
                };
                if *index >= values.len() {
                    return failed("insertvalue index out of bounds");
                }
                values[*index] = Some(self.typed(m, value)?);
                self.put(result, Value::Tuple(values))
            }
            I::Call {
                result: Ty::Void,
                callee: O::Global(name, 0),
                arguments,
                result_attributes,
                is_fast: false,
            } if result_attributes.is_empty()
                && name == "llvm.memcpy.p0.p0.i64"
                && result.is_none() =>
            {
                if arguments.len() != 4 {
                    return failed("malformed boundary memcpy");
                }
                let (dst, src) = (
                    self.typed(m, &arguments[0].value)?,
                    self.typed(m, &arguments[1].value)?,
                );
                let (Value::Address(dr, da, None), Value::Address(sr, sa, None)) = (dst, src)
                else {
                    return failed("memcpy has an optional or non-address operand");
                };
                let O::Number(size) = arguments[2].value.1 else {
                    return failed("dynamic boundary memcpy length");
                };
                let O::Number(false_value) = arguments[3].value.1 else {
                    return failed("malformed boundary memcpy volatile flag");
                };
                if false_value != 0 {
                    return failed("volatile boundary memcpy");
                }
                if da != 0
                    || sa != 0
                    || size != self.memory[sr].bytes.len() as u128
                    || self.memory[sr].owner != Owner::Input
                    || self.memory[dr].owner != Owner::Local
                    || self.called
                    || arguments[0].value.0 != Ty::Pointer
                    || arguments[1].value.0 != Ty::Pointer
                    || arguments[2].value.0 != Ty::Int(64)
                    || arguments[3].value.0 != Ty::Int(1)
                {
                    return failed("invalid boundary memcpy");
                }
                let bytes = self.memory[sr].load(sa, size as usize, arguments[1].align)?;
                let object = &mut self.memory[dr];
                let region = object.region(da, bytes.len(), arguments[0].align)?;
                for (slot, byte) in object.bytes[region].iter_mut().zip(bytes) {
                    *slot = Some(byte);
                }
                Ok(())
            }
            _ => failed(format!("unsupported boundary instruction {}", line.text)),
        }
    }
}

/// C's room for a borrow.
struct Room {
    address: Vec<T>,
    null: T,
    present: T,
    written: Vec<T>,
    cleared: Vec<T>,
}

impl Module<'_> {
    /// C gets no length and no epoch of a borrow that is none.
    fn clear_none(&mut self, borrow: &mut [T]) -> Step<()> {
        let address = self.zero_at(borrow, 0)?;
        let node = self.zero_at(borrow, 16)?;
        let none = self.terms.and(address, node);
        let zero = self.terms.constant(0, 8);
        for offset in [8, 24] {
            for it in &mut borrow[offset..offset + 8] {
                *it = self.terms.pick(none, zero, *it);
            }
        }
        Ok(())
    }

    fn zero_at(&mut self, bytes: &[T], at: u64) -> Step<T> {
        let value = self.terms.concat(read(bytes, at, 8)?);
        let zero = self.terms.zero();
        Ok(self.terms.equal(value, zero))
    }

    /// This is the domain of incoming C bytes. Only the fields of the
    /// selected variant constrain an enum. Options of addresses use a niche.
    fn valid_tags(&mut self, id: Id, bytes: &[T]) -> Step<T> {
        let (binding, _) = self.binding.ok_or("missing C binding")?;
        let mut valid = self.terms.bit(true);
        let (path, args) = match self.types.get(id).clone() {
            Type::Array(element, n) => {
                let size = self.shape(element)?.size;
                if size > 0 {
                    for i in 0..n {
                        let one = self.valid_tags(element, read(bytes, i * size, size)?)?;
                        valid = self.terms.and(valid, one);
                    }
                }
                return Ok(valid);
            }
            Type::Named(path, args) => (path, args),
            _ => return Ok(valid),
        };
        if binding.borrows.contains(&path)
            || binding.pointers.contains(&path)
            || binding.values.contains_key(&path)
            || binding.handles.contains(&path)
            || binding.opaque.contains(&path)
            || matches!(
                path.as_str(),
                interface::OPTION
                    | interface::RESULT
                    | "alloc::boxed::Box"
                    | "core::marker::PhantomData"
                    | "core::mem::maybe_uninit::MaybeUninit"
            )
        {
            return Ok(valid);
        }
        let shape = self.shape(id)?;
        let tag = if shape.tag.1 > 0 {
            Some(self.terms.concat(read(bytes, shape.tag.0, shape.tag.1)?))
        } else {
            None
        };
        let mut any = self.terms.bit(false);
        for (n, fields) in self.types.variants(&path, &args)?.iter().enumerate() {
            let mut arm = if let Some(tag) = tag {
                let value = shape.tags[n].ok_or("unsupported C enum niche")?;
                let constant = self.terms.constant(value, 8 * shape.tag.1 as u32);
                self.terms.equal(tag, constant)
            } else {
                valid
            };
            for (&field, &at) in fields.iter().zip(&shape.offsets[n]) {
                let size = self.shape(field)?.size;
                let inside = self.valid_tags(field, read(bytes, at, size)?)?;
                arm = self.terms.and(arm, inside);
            }
            any = self.terms.or(any, arm);
        }
        Ok(any)
    }

    fn fresh_bytes(&mut self, arg: &Arg) -> Step<Vec<T>> {
        let mut size = arg.outer.size.max(arg.inner.size);
        for part in arg.outer.parts.iter().flatten() {
            size = size.max(part.at + llvm::stored_bytes(&part.ty, self.llvm.target)?);
        }
        let mut bytes: Vec<_> = (0..size).map(|_| self.terms.variable(8)).collect();
        // A `bool` has a whole byte in memory. C's `_Bool` is 0 or 1, as MIR's is.
        for p in arg.inner.parts.iter().flatten() {
            if p.ty == Ty::Int(1) {
                let value = self.terms.variable(1);
                bytes[p.at as usize] = self.terms.zero_extend(value, 8);
            }
        }
        Ok(bytes)
    }

    fn registers_for(&mut self, pass: &Pass, bytes: &[T]) -> Step<Vec<Value>> {
        pass.parts
            .as_ref()
            .ok_or("an indirect register value")?
            .iter()
            .map(|part| {
                let len = llvm::stored_bytes(&part.ty, self.llvm.target)?;
                let bytes = read(bytes, part.at, len)?;
                if part.ty == Ty::Int(1) && bytes.len() == 1 && self.terms.width(bytes[0]) == 8 {
                    Ok(Value::Bits(vec![self.terms.extract(bytes[0], 0, 1)]))
                } else {
                    Ok(Value::Bits(bytes.to_vec()))
                }
            })
            .collect()
    }

    /// Whether these are the bytes from `at` on. One may only be undefined where MIR's own value carries nothing.
    fn agrees(&self, actual: &Value, expected: &[T], at: u64, inner: &Pass) -> Step<bool> {
        let bytes = match actual {
            Value::Bits(bytes) => return Ok(bytes == expected),
            Value::Partial(bytes) => bytes,
            _ => return Ok(false),
        };
        if bytes.len() != expected.len() {
            return Ok(false);
        }
        for (offset, (own, other)) in (at..).zip(bytes.iter().zip(expected)) {
            let is_same = match own {
                Some(own) => own == other,
                None => !inner.carries(offset, self.llvm.target)?,
            };
            if !is_same {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// The same for each register of `pass`.
    fn agree(&mut self, actual: &[Value], expected: &[T], pass: &Pass, inner: &Pass) -> Step<bool> {
        let registers = self.registers_for(pass, expected)?;
        let parts = pass.parts.as_deref().unwrap_or_default();
        if actual.len() != registers.len() {
            return Ok(false);
        }
        for ((own, other), part) in actual.iter().zip(&registers).zip(parts) {
            if !self.agrees(own, other.bytes()?, part.at, inner)? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    fn prove_path(&mut self, state: &State, goal: T, reason: &str) {
        if self.terms.is_true(goal) {
            return;
        }
        let question = crate::smt::question(&self.terms, &state.path, goal);
        let names = question
            .unknowns
            .iter()
            .map(|&it| self.describe(it))
            .collect();
        self.obligations.push(Obligation {
            question,
            names,
            place: None,
            why: reason.into(),
        });
    }

    fn execute(
        &mut self,
        code: &Function,
        contract: &Contract,
        callee: Callee,
        export: bool,
    ) -> Step<()> {
        let mut parameters = code.parameters.clone();
        let callee = match callee {
            Callee::Named(name) => O::Global(name.into(), 0),
            Callee::Parameter => {
                let at = usize::from(contract.result.pass(export).parts.is_none());
                if parameters.get(at).is_none_or(|it| {
                    it.ty != Ty::Pointer || !it.attributes.is_empty() || it.noalias
                }) {
                    return failed("a C callback has no plain address where its function is");
                }
                // It has no value in the state, so that nothing but the call can use it.
                O::Register(parameters.remove(at).register)
            }
        };
        contract.signature(export, &parameters, &code.result, &code.attributes)?;
        let max_size = contract
            .params
            .iter()
            .chain([&contract.result])
            .map(|arg| arg.outer.size.max(arg.inner.size).next_multiple_of(8))
            .max()
            .unwrap_or_default();
        let mut state = State {
            max_size,
            ..State::default()
        };
        let mut input = vec![];
        let mut written = vec![];
        let mut valid = self.terms.bit(true);
        let mut params = parameters.iter();
        let result = &contract.result;
        let output = result.pass(export);
        if output.parts.is_none() {
            let out = state.allocate(
                Owner::Output,
                output.align,
                vec![None; output.size as usize],
            );
            state.put(params.next().map(|p| p.register), out)?;
        }
        for arg in &contract.params {
            let mut bytes = self.fresh_bytes(arg)?;
            let pass = arg.pass(export);
            let incoming = if pass.parts.is_some() {
                self.registers_for(pass, &bytes)?
            } else {
                vec![
                    state.allocate(
                        Owner::Input,
                        pass.align,
                        bytes[..pass.size as usize]
                            .iter()
                            .copied()
                            .map(Some)
                            .collect(),
                    ),
                ]
            };
            for value in incoming {
                state.put(params.next().map(|p| p.register), value)?;
            }
            if export && self.binding.is_some() {
                let one = match arg.mode {
                    Mode::Slice(align) => {
                        let null = self.zero_at(&bytes, 0)?;
                        let empty = self.zero_at(&bytes, 8)?;
                        let address = self.terms.concat(&bytes[..8]);
                        let aligned = self.terms.number(align)?;
                        let expected = self.terms.pick(null, aligned, address);
                        bytes[..8].copy_from_slice(&bits(&mut self.terms, expected));
                        let present = self.terms.not(null);
                        self.terms.or(present, empty)
                    }
                    Mode::Borrow | Mode::LentBorrow => {
                        let null = self.zero_at(&bytes, 0)?;
                        let empty = self.zero_at(&bytes, 8)?;
                        let missing = self.zero_at(&bytes, 16)?;
                        let no_address = self.terms.and(null, missing);
                        let present = self.terms.not(no_address);
                        self.terms.or(present, empty)
                    }
                    Mode::Value => self.valid_tags(arg.id, &bytes)?,
                    Mode::LentPointer(_) | Mode::Room => self.terms.bit(true),
                    Mode::Reference(id) => {
                        let shape = self.shape(id)?;
                        let contents: Vec<_> =
                            (0..shape.size).map(|_| self.terms.variable(8)).collect();
                        let valid = self.valid_tags(id, &contents)?;
                        let ptr = state.allocate(
                            Owner::Input,
                            shape.align,
                            contents.into_iter().map(Some).collect(),
                        );
                        state.referents.insert(bytes.clone(), ptr);
                        valid
                    }
                };
                valid = self.terms.and(valid, one);
            } else if !export && let Mode::Reference(id) = arg.mode {
                // C may write there, so a wrapper only reads what it has after the call.
                let shape = self.shape(id)?;
                let ptr =
                    state.allocate(Owner::Input, shape.align, vec![None; shape.size as usize]);
                written.push((ptr.address()?.0, id));
                state.referents.insert(bytes.clone(), ptr);
            }
            input.push(bytes);
        }
        let mut answers = vec![];
        let returned = self.fresh_bytes(result)?;
        let mut expected = returned.clone();
        if export && result.mode == Mode::Borrow {
            self.clear_none(&mut expected)?;
        }
        // What the call writes to each room, and what C has to find there. The rooms are apart, as `snek/std.h` asks of C.
        let mut rooms = vec![];
        for (arg, address) in contract.params.iter().zip(&input) {
            if !export || arg.mode != Mode::Room {
                continue;
            }
            let written: Vec<_> = (0..32).map(|_| self.terms.variable(8)).collect();
            let mut cleared = written.clone();
            self.clear_none(&mut cleared)?;
            let null = self.zero_at(address, 0)?;
            let present = self.terms.not(null);
            rooms.push(Room {
                address: address.clone(),
                null,
                present,
                written,
                cleared,
            });
        }
        if !export {
            valid = self.valid_tags(result.id, &returned)?;
            for (root, id) in written {
                let size = state.memory[root].bytes.len();
                let contents: Vec<_> = (0..size).map(|_| self.terms.variable(8)).collect();
                let one = self.valid_tags(id, &contents)?;
                valid = self.terms.and(valid, one);
                answers.push((root, contents));
            }
        }
        let label = |name: &str| {
            code.labels
                .get(name)
                .copied()
                .ok_or_else(|| Stop::Failed(format!("unknown wrapper block {name}")))
        };
        let mut open = vec![(0, state)];
        let mut seen = HashSet::new();
        let mut returns = 0;
        let mut calls = 0;
        while let Some((block, mut state)) = open.pop() {
            if !state.visited.insert(block) {
                return failed("a boundary wrapper loops");
            }
            seen.insert(block);
            let lines = code.blocks.get(block).ok_or("missing wrapper entry")?;
            let (end, body) = lines.split_last().ok_or("empty wrapper block")?;
            if end.does == I::Unreachable {
                if !matches!(body,[llvm::Line{result:None,does:I::Call{is_fast:false,result:Ty::Void,callee:O::Global(name,0),arguments,result_attributes},..}] if name=="mir2llvm_abort" && arguments.is_empty() && result_attributes.is_empty())
                    || state.called == export
                {
                    return failed("unexpected effect or missing abort on invalid boundary input");
                }
                let invalid = self.terms.not(valid);
                self.prove_path(
                    &state,
                    invalid,
                    "abort on a valid slice, borrow or enum tag",
                );
                continue;
            }
            for line in body {
                match &line.does {
                    I::Call {
                        is_fast,
                        result: ty,
                        result_attributes,
                        callee: own,
                        arguments,
                    } if *own == callee && *is_fast == export && !state.called => {
                        let target = result.pass(!export);
                        let parts = contract.parameters(!export);
                        if target.result() != (ty.clone(), result_attributes.clone())
                            || parts.len() != arguments.len()
                            || parts
                                .iter()
                                .zip(arguments)
                                .any(|(p, a)| p.ty != a.value.0 || p.attributes != a.attributes)
                        {
                            return failed("boundary call signature differs from MIR");
                        }
                        if export {
                            self.prove_path(&state,valid,"null and nonzero-length guard, borrow or enum check bypassed before the call");
                        }
                        let mut given = arguments
                            .iter()
                            .map(|a| state.typed(self, &a.value))
                            .collect::<Step<Vec<_>>>()?
                            .into_iter();
                        let dest = if target.parts.is_none() {
                            Some(given.next().ok_or("missing output")?.address()?)
                        } else {
                            None
                        };
                        for (arg, bytes) in contract.params.iter().zip(&input) {
                            self.check_parameter(&mut state, arg, bytes, &mut given, export)?;
                        }
                        if let Some((root, at)) = dest {
                            let object = &mut state.memory[root];
                            if !matches!(object.owner, Owner::Output | Owner::Local)
                                || at != 0
                                || output.parts.is_none() && root != 0
                            {
                                return failed("call writes to another output buffer");
                            }
                            let range = object.region(0, target.size as usize, target.align)?;
                            for (to, &byte) in object.bytes[range].iter_mut().zip(&returned) {
                                *to = Some(byte);
                            }
                        } else {
                            let values = self.registers_for(target, &returned)?;
                            if let Some(value) = pack(values) {
                                state.put(line.result, value)?;
                            }
                        }
                        for (root, contents) in &answers {
                            state.memory[*root].bytes =
                                contents.iter().copied().map(Some).collect();
                        }
                        for room in &rooms {
                            let bytes = room.written.iter().copied().map(Some).collect();
                            let at = state.allocate(Owner::Output, 8, bytes);
                            state.referents.insert(room.address.clone(), at);
                            state.present.insert(room.address.clone(), room.present);
                        }
                        state.called = true;
                        calls += 1;
                    }
                    I::Call { callee: own, .. } if *own == callee => {
                        return failed("wrong calling convention or second boundary call");
                    }
                    _ => state.step(self, line)?,
                }
            }
            match &end.does {
                I::Return(value) if state.called => {
                    for room in &rooms {
                        if state.path.contains(&room.null) {
                            continue;
                        }
                        let (root, _) = state.referents[&room.address].address()?;
                        if !state.path.contains(&room.present)
                            || state.memory[root].load(0, 32, 8)? != room.cleared
                        {
                            return failed(
                                "an absent borrow in C's room keeps a length or an epoch",
                            );
                        }
                    }
                    if !export {
                        self.prove_path(
                            &state,
                            valid,
                            "invalid imported enum tag reaches the caller",
                        );
                    }
                    if output.parts.is_none() {
                        if value.is_some() {
                            return failed("indirect wrapper returns a register");
                        }
                        let size = output.size as usize;
                        let bytes = state.memory[0].read(0, size, output.align)?;
                        if !self.agrees(&bytes, &expected[..size], 0, &result.inner)? {
                            return failed("another field offset or byte in the output buffer");
                        }
                    } else {
                        if value.as_ref().is_some_and(|(ty, _)| *ty != code.result) {
                            return failed("wrong return type");
                        }
                        let actual = value.as_ref().map(|v| state.typed(self, v)).transpose()?;
                        let actual: Option<Vec<Value>> = match actual {
                            Some(Value::Tuple(values)) => values.into_iter().collect(),
                            it => Some(it.into_iter().collect()),
                        };
                        let actual = actual.ok_or("return of undef")?;
                        if !self.agree(&actual, &expected, output, &result.inner)? {
                            return failed("wrapper returns another value or register part");
                        }
                    }
                    returns += 1;
                }
                I::Jump(next) => open.push((label(next)?, state)),
                I::Branch(test, yes, no) => {
                    let test = state
                        .operand(self, &Ty::Int(1), test)?
                        .term(&mut self.terms)?;
                    let mut other = state.clone();
                    state.path.push(test);
                    other.path.push(self.terms.not(test));
                    open.extend([(label(yes)?, state), (label(no)?, other)]);
                }
                I::Switch(value, default, cases) => {
                    let tag = state.typed(self, value)?.term(&mut self.terms)?;
                    let mut other = state.clone();
                    for (number, to) in cases {
                        let mut arm = state.clone();
                        let n = self.terms.constant(*number, self.terms.width(tag));
                        let equal = self.terms.equal(tag, n);
                        arm.path.push(equal);
                        other.path.push(self.terms.not(equal));
                        open.push((label(to)?, arm));
                    }
                    open.push((label(default)?, other));
                }
                _ => return failed("wrapper does not return after its call"),
            }
        }
        if returns == 0 || calls == 0 || seen.len() != code.blocks.len() {
            return failed("incomplete wrapper control flow");
        }
        Ok(())
    }

    fn check_parameter(
        &mut self,
        state: &mut State,
        arg: &Arg,
        bytes: &[T],
        given: &mut impl Iterator<Item = Value>,
        export: bool,
    ) -> Step<()> {
        let pass = arg.pass(!export);
        if pass.parts.is_none()
            || export && matches!(arg.mode, Mode::LentBorrow | Mode::LentPointer(_))
        {
            let Some(Value::Address(root, 0, optional)) = given.next() else {
                return failed("wrong address for a boundary value");
            };
            let (len, align, owner, condition) = match arg.mode {
                Mode::LentPointer(maybe) => (
                    8,
                    8,
                    Owner::Local,
                    maybe.then(|| self.zero_at(bytes, 0)).transpose()?,
                ),
                Mode::LentBorrow => (32, 8, Owner::Input, None),
                _ => {
                    let own = if arg.pass(export).parts.is_none()
                        && (export || !pass.attributes.is_empty())
                    {
                        Owner::Input
                    } else {
                        Owner::Local
                    };
                    (pass.size as usize, pass.align, own, None)
                }
            };
            let object = &state.memory[root];
            if object.owner != owner
                || optional != condition
                || !self.agrees(&object.read(0, len, align)?, &bytes[..len], 0, &arg.inner)?
            {
                return failed("wrong bytes or null selection for an indirect or lent value");
            }
            state.memory[root].owner = Owner::Consumed;
        } else {
            let count = pass.parts.as_ref().map_or(0, Vec::len);
            let own: Vec<Value> = given.take(count).collect();
            if !self.agree(&own, bytes, pass, &arg.inner)? {
                return failed("another field offset or source byte in boundary call");
            }
        }
        Ok(())
    }
}

fn pack(mut values: Vec<Value>) -> Option<Value> {
    match values.len() {
        0 => None,
        1 => values.pop(),
        _ => Some(Value::Tuple(values.into_iter().map(Some).collect())),
    }
}
