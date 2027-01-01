//! Symbolic execution of the small language of boundary wrappers. Its one loop is over the elements of a slice, by induction.
//! Each end of the call has a signature derived from MIR. Give each argument
//! and the call result independent bytes, then compare both projections of
//! every value. A wrapper must call exactly once or take a specified abort.
mod abi;
use self::abi::{Arg, Contract, Jni, Mode, Part, Pass, WebPassing};
use super::{Module, Report, Symbol};
use crate::llvm::{self, Cast, Compare, Function, Instruction as I, Integer, Operand as O, Ty};
use crate::term::{Op, T, Terms};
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
        if outer && let Some(jni) = self.jni {
            let mut params = vec![Part::new(0, Ty::Pointer); 2]; // JNIEnv*, jclass
            match jni {
                Jni::Contract => {}
                Jni::Address => params.push(Part::new(0, Ty::Pointer)),
                Jni::Entry => {
                    params.push(Part::new(0, Ty::Int(64))); // out
                    for arg in &self.params {
                        match &arg.outer.parts {
                            Some(parts) => params.extend_from_slice(parts),
                            None => params.push(Part::new(0, Ty::Int(64))),
                        }
                    }
                }
            }
            return params;
        }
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
                let contract = if binding.jni {
                    self.jni_contract(path, name, signature)?
                } else {
                    self.c_contract(path, &[], signature, 0, false)?
                };
                self.wrapper(path, name, None, contract)
            })();
            self.reports(
                &mut reports,
                name.clone(),
                format!(
                    "the {} export {path}",
                    if binding.jni { "JNI" } else { "C" }
                ),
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
            let passing: Vec<_> = f
                .parameters
                .iter()
                .map(|p| match (p.lent.is_some(), p.optional) {
                    (true, false) => WebPassing::Lent,
                    (false, true) => WebPassing::Optional,
                    (false, false) => WebPassing::Plain,
                    (true, true) => unreachable!("web parameter cannot be both lent and optional"),
                })
                .collect();
            let outcome = self
                .web_contract(&f.path, &passing)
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
                .web_contract(path, &[WebPassing::Plain])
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
        if self.binding.is_some_and(|(b, _)| b.jni)
            && path == interface::declared("jni_raw::address")
            && external == "GetDirectBufferAddress"
        {
            let (params, result) = self.types_of(path, args)?;
            self.address_signature(&params, result)?;
            let contract = self.c_contract(path, args, signature, 0, false)?;
            contract.signature(false, &code.parameters, &code.result, &code.attributes)?;
            return self.jni_import(code);
        }
        if external == llvm::CALLED {
            return self.callback(code, path, args, signature);
        }
        let contract =
            self.c_contract(path, args, signature, 0, external.starts_with("mir2llvm_"))?;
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

    /// JNI's NIO linkage contract. Only the function obtained by dereferencing
    /// env and loading slot 230 may produce the answer, including a null one.
    fn jni_import(&mut self, code: &Function) -> Step<()> {
        let [block] = code.blocks.as_slice() else {
            return failed("unexpected control flow in GetDirectBufferAddress");
        };
        let [table, slot, function, call, ret] = block.as_slice() else {
            return failed("unexpected effects in GetDirectBufferAddress");
        };
        let mut state = State {
            jni: true,
            ..State::default()
        };
        state.put(Some(code.parameters[0].register), Value::Jni(JniPtr::Env))?;
        state.put(
            Some(code.parameters[1].register),
            Value::Jni(JniPtr::Buffer),
        )?;
        for line in [table, slot, function] {
            state.step(self, line)?;
        }
        let I::Call {
            is_fast: false,
            nounwind: true,
            result: Ty::Pointer,
            result_attributes,
            callee,
            arguments,
        } = &call.does
        else {
            return failed("expected a nounwind JNI pointer call");
        };
        if !result_attributes.is_empty()
            || state.reg(callee)? != Value::Jni(JniPtr::Function)
            || arguments.len() != 2
        {
            return failed("wrong GetDirectBufferAddress function or signature");
        }
        for (arg, expected) in arguments.iter().zip([JniPtr::Env, JniPtr::Buffer]) {
            if arg.value.0 != Ty::Pointer
                || !arg.attributes.is_empty()
                || state.reg(&arg.value.1)? != Value::Jni(expected)
            {
                return failed("wrong GetDirectBufferAddress argument");
            }
        }
        state.put(call.result, Value::Jni(JniPtr::Answer))?;
        if !matches!(&ret.does, I::Return(Some((Ty::Pointer, value))) if state.reg(value)? == Value::Jni(JniPtr::Answer))
        {
            return failed("wrong GetDirectBufferAddress result");
        }
        Ok(())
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
        let contract = self.c_contract(path, args, signature, 1, false)?;
        self.execute(code, &contract, Callee::Parameter, false)
    }
}

/// Opaque pointer identities in the one declaration-free JNI import.
#[derive(Clone, Debug, PartialEq)]
enum JniPtr {
    Env,
    Buffer,
    Table,
    Slot,
    Function,
    Answer,
}

// An address of private storage cannot be fabricated by an integer or leak
// into an ordinary value. The third field records an optional null arm.
#[derive(Clone, Debug, PartialEq)]
enum Value {
    Bits(Vec<T>),
    Pointer(Vec<T>),
    Jni(JniPtr),
    /// Read from storage that nobody set all of, as C's register has a struct's padding. Only `agrees` takes one.
    Partial(Vec<Option<T>>),
    Address(usize, usize, Option<T>),
    Tuple(Vec<Option<Value>>),
}

impl Value {
    fn scalar(ty: &Ty, bytes: Vec<T>) -> Self {
        if *ty == Ty::Pointer {
            Self::Pointer(bytes)
        } else {
            Self::Bits(bytes)
        }
    }

    fn bytes(&self) -> Step<&[T]> {
        match self {
            Self::Bits(bytes) | Self::Pointer(bytes) => Ok(bytes),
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
        match self {
            Self::Address(_, _, optional) => {
                let one = terms.constant(1, terms.word());
                let zero = terms.zero();
                Ok(optional.map_or(one, |test| terms.pick(test, zero, one)))
            }
            Self::Bits(bytes) | Self::Pointer(bytes) => {
                if bytes.is_empty() || bytes.len() > 16 {
                    return Err("boundary comparison wider than 128 bits".into());
                }
                Ok(terms.concat(bytes))
            }
            Self::Partial(_) | Self::Tuple(_) | Self::Jni(_) => {
                failed("expected scalar or address in boundary comparison")
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Owner {
    Input,
    Output,
    Local,
    Consumed,
}

#[derive(Clone, PartialEq)]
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
    // A JNI binding can also import ordinary C functions.
    jni: bool,
    referents: HashMap<Vec<T>, Value>,
    /// What a branch has to say of C's address before anything looks there.
    present: HashMap<Vec<T>, T>,
    registers: HashMap<usize, Value>,
    memory: Vec<Object>,
    path: Vec<T>,
    visited: HashSet<usize>,
    called: bool,
    max_size: u64,
    scan: Option<Scan>,
}

/// The elements of a slice of C's, of which the wrapper has to check each.
struct Elements {
    /// What the call gets for the address.
    address: Vec<T>,
    len: T,
    empty: T,
    usable: T,
    id: Id,
    size: u64,
    align: u64,
    /// Whether all of them are valid.
    all: T,
}

/// The loop over the elements of a slice, by induction: one turn for an index that may be any below the length. A turn may only lead to
/// the next index or, at the length, out of the loop, and only if its own element is valid. So all are, once the loop ends.
#[derive(Clone)]
struct Scan {
    header: usize,
    /// Which of the slices.
    slice: usize,
    /// The local that has the index.
    root: usize,
    index: T,
    /// Whether the element at the index is valid.
    valid: T,
    /// The memory as the turn began. Only the index may change.
    memory: Vec<Object>,
    called: bool,
}

/// Each block that a loop starts at, with the blocks from which it goes back there.
fn loops(code: &Function) -> Step<HashMap<usize, HashSet<usize>>> {
    let label = |name: &String| code.labels.get(name).copied();
    let next = |block: usize| -> Vec<usize> {
        let last = code.blocks.get(block).and_then(|it| it.last());
        match last.map(|it| &it.does) {
            Some(I::Jump(to)) => label(to).into_iter().collect(),
            Some(I::Branch(_, yes, no)) => [yes, no].into_iter().filter_map(label).collect(),
            Some(I::Switch(_, default, cases)) => {
                let cases = cases.iter().map(|it| &it.1);
                cases.chain([default]).filter_map(label).collect()
            }
            _ => vec![],
        }
    };
    let reach = |from: usize| {
        let (mut seen, mut open) = (HashSet::new(), next(from));
        while let Some(block) = open.pop() {
            if seen.insert(block) {
                open.extend(next(block));
            }
        }
        seen
    };
    let reached: Vec<_> = (0..code.blocks.len()).map(reach).collect();
    let mut found: HashMap<usize, HashSet<usize>> = HashMap::new();
    for (block, own) in reached.iter().enumerate() {
        if !own.contains(&block) {
            continue;
        }
        let body: HashSet<_> = own
            .iter()
            .copied()
            .filter(|&it| reached[it].contains(&block))
            .collect();
        let is_entered =
            (0..code.blocks.len()).any(|it| !body.contains(&it) && next(it).contains(&block));
        if is_entered && found.insert(block, body).is_some() {
            return failed("a boundary loop with two starts");
        }
    }
    Ok(found)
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
                Ok(Value::scalar(ty, bits(&mut m.terms, term)))
            }
            _ => {
                let value = self.reg(op)?;
                if self.jni {
                    match (&value, ty) {
                        (Value::Pointer(_) | Value::Address(..), Ty::Pointer) => {}
                        (Value::Bits(bytes), Ty::Int(width))
                            if bytes.iter().map(|&it| m.terms.width(it)).sum::<u32>() == *width => {
                        }
                        (Value::Tuple(_), Ty::Struct(_)) => {}
                        _ => return failed("wrong JNI operand type or width"),
                    }
                }
                Ok(value)
            }
        }
    }
    fn typed(&self, m: &mut Module, (ty, op): &llvm::Typed) -> Step<Value> {
        self.operand(m, ty, op)
    }

    fn term(&self, m: &mut Module, ty: &Ty, value: &Value) -> Step<T> {
        if *ty == Ty::Pointer
            && let Value::Address(root, at, optional) = value
        {
            let object = self.memory.get(*root).ok_or("unknown boundary address")?;
            let align = object.align.max(1);
            let base = (*root as u64 + 1)
                .checked_mul(align)
                .and_then(|it| it.checked_add(*at as u64))
                .ok_or("boundary address overflow")?;
            let raw = m.terms.constant(u128::from(base), m.terms.word());
            return Ok(optional.map_or(raw, |test| {
                let zero = m.terms.zero();
                m.terms.pick(test, zero, raw)
            }));
        }
        value.term(&mut m.terms)
    }

    fn put(&mut self, register: Option<usize>, value: Value) -> Step<()> {
        let reg = register.ok_or("missing boundary SSA result")?;
        if self.registers.insert(reg, value).is_some() {
            return failed("duplicate boundary SSA result");
        }
        Ok(())
    }

    fn resolve(&mut self, m: &mut Module, value: Value) -> Step<Value> {
        let Value::Pointer(bytes) = value else {
            return Ok(value);
        };
        if let Some(&required) = self.present.get(&bytes) {
            if self.jni {
                m.prove_path(
                    self,
                    required,
                    "JNI storage used before a null or alignment check",
                );
            } else {
                m.prove_path(self, required, "C's room is used without a check for null");
            }
        }
        self.referents
            .get(&bytes)
            .cloned()
            .ok_or_else(|| Stop::Failed("untracked boundary address".into()))
    }

    fn address_of(&mut self, m: &mut Module, op: &O) -> Step<(usize, usize)> {
        self.resolve(m, self.reg(op)?)?.address()
    }

    fn step(&mut self, m: &mut Module, line: &llvm::Line) -> Step<()> {
        let result = line.result;
        let jni = self.jni && m.binding.is_some_and(|(b, _)| b.jni);
        match &line.does {
            I::Alloca(size, align, None) if *size <= self.max_size && align.is_power_of_two() => {
                let value = self.allocate(Owner::Local, *align, vec![None; *size as usize]);
                self.put(result, value)
            }
            I::Step(width, base, (Ty::Int(64), O::Number(230)))
                if jni
                    && *width == m.llvm.target.pointer_bytes()
                    && self.reg(base)? == Value::Jni(JniPtr::Table) =>
            {
                self.put(result, Value::Jni(JniPtr::Slot))
            }
            I::Step(1, base, (_, offset)) => {
                let (root, at) = self.address_of(m, base)?;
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
                if order.is_some() || *nonnull && (!jni || *ty != Ty::Pointer) {
                    return failed("metadata or atomic boundary load");
                }
                if jni && let Value::Jni(pointer) = self.reg(from)? {
                    if *ty != Ty::Pointer
                        || *align != Some(m.llvm.target.pointer_bytes())
                        || range.is_some()
                        || *nonnull
                    {
                        return failed("wrong JNI function table load");
                    }
                    let next = match pointer {
                        JniPtr::Env => JniPtr::Table,
                        JniPtr::Slot => JniPtr::Function,
                        _ => return failed("wrong JNI function table dereference"),
                    };
                    return self.put(result, Value::Jni(next));
                }
                let (root, at) = self.address_of(m, from)?;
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
                    // `!range(first, end)` is a half-open modular interval.
                    // Subtracting the lower bound before comparing keeps the
                    // wrapped interval (where `end < first`) intact.
                    let distance = m.terms.sub(own, first);
                    let width = m.terms.sub(end, first);
                    let goal = m.terms.less(false, distance, width);
                    m.prove_path(self, goal, "a boundary load is outside of its `!range`");
                }
                if *nonnull {
                    let null = m.zero_at(value.bytes()?, 0)?;
                    let present = m.terms.not(null);
                    m.prove_path(self, present, "JNI load violates !nonnull");
                }
                let value = match value {
                    Value::Bits(bytes) => Value::scalar(ty, bytes),
                    other => other,
                };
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
                let (root, at) = self.address_of(m, to)?;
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
            I::Binary(
                op @ (Integer::And | Integer::Or | Integer::Xor | Integer::Add),
                flags,
                ty,
                a,
                b,
            ) if *flags == llvm::Flags::default() && matches!(ty, Ty::Int(_)) => {
                let left = self.operand(m, ty, a)?;
                let right = self.operand(m, ty, b)?;
                let left = left.term(&mut m.terms)?;
                let right = right.term(&mut m.terms)?;
                let value = match op {
                    Integer::And => m.terms.and(left, right),
                    Integer::Or => m.terms.or(left, right),
                    Integer::Xor => m.terms.binary(Op::Xor, left, right),
                    Integer::Add => m.terms.add(left, right),
                    _ => return failed("unsupported boundary arithmetic"),
                };
                self.put(result, Value::Bits(bits(&mut m.terms, value)))
            }
            I::Compare(op, ty, a, b) => {
                let a = self.operand(m, ty, a)?;
                let b = self.operand(m, ty, b)?;
                let a = a.term(&mut m.terms)?;
                let b = b.term(&mut m.terms)?;
                if m.terms.width(a) != m.terms.width(b) {
                    return failed(format!(
                        "boundary comparison width mismatch for {}: {} and {}",
                        line.text,
                        m.terms.width(a),
                        m.terms.width(b)
                    ));
                }
                let test = match op {
                    Compare::Eq => m.terms.equal(a, b),
                    Compare::Ne => {
                        let equal = m.terms.equal(a, b);
                        m.terms.not(equal)
                    }
                    Compare::Ugt => m.terms.less(false, b, a),
                    _ => return failed("unsupported boundary comparison"),
                };
                self.put(result, Value::Bits(vec![test]))
            }
            I::Select((Ty::Int(1), test), (yes_ty, yes), (no_ty, no)) => {
                if yes_ty != no_ty {
                    return failed("select has different boundary types");
                }
                let test_value = self.operand(m, &Ty::Int(1), test)?;
                let test = test_value.term(&mut m.terms)?;
                let yes = self.operand(m, yes_ty, yes)?;
                let no = self.operand(m, no_ty, no)?;
                let value = match (yes, no) {
                    (Value::Pointer(y), Value::Address(root, at, None))
                        if yes_ty == &Ty::Pointer && m.terms.concat(&y) == m.terms.zero() =>
                    {
                        Value::Address(root, at, Some(test))
                    }
                    (Value::Bits(y), Value::Bits(n)) | (Value::Pointer(y), Value::Pointer(n))
                        if y.len() == n.len() =>
                    {
                        let y = m.terms.concat(&y);
                        let n = m.terms.concat(&n);
                        let picked = m.terms.pick(test, y, n);
                        Value::scalar(yes_ty, bits(&mut m.terms, picked))
                    }
                    _ => return failed("select changes a boundary address"),
                };
                self.put(result, value)
            }
            I::Cast(cast, flags, (from_ty, from), to_ty) if *flags == llvm::Flags::default() => {
                let value = self.operand(m, from_ty, from)?;
                let term = self.term(m, from_ty, &value)?;
                let width = to_ty.lane_bits(m.llvm.target)?;
                let converted = match cast {
                    Cast::IntToPtr if jni && *from_ty == Ty::Int(64) && *to_ty == Ty::Pointer => {
                        term
                    }
                    Cast::Trunc
                        if jni
                            && *from_ty == Ty::Int(64)
                            && matches!(to_ty, Ty::Int(1 | 8 | 16 | 32)) =>
                    {
                        if width == 1 {
                            let valid = m.jni_bool(term);
                            m.prove_path(
                                self,
                                valid,
                                "JNI boolean truncated before its range check",
                            );
                        }
                        m.terms.extract(term, 0, width)
                    }
                    Cast::Trunc if width == 1 && m.terms.width(term) == 8 => {
                        m.terms.extract(term, 0, width)
                    }
                    Cast::ZExt if width == 8 && m.terms.width(term) == 1 => {
                        m.terms.zero_extend(term, width)
                    }
                    Cast::PtrToInt
                        if *from_ty == Ty::Pointer
                            && *to_ty == m.llvm.target.word()
                            && (!jni || matches!(value, Value::Pointer(_))) =>
                    {
                        term
                    }
                    _ => return failed("unsupported boundary cast"),
                };
                self.put(result, Value::scalar(to_ty, bits(&mut m.terms, converted)))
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
                ..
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

/// How many blocks to look at on all ways through a wrapper. Each enum within another multiplies the ways, and a wrapper that has more
/// than this would take the solvers minutes.
const STEPS: usize = 4096;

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

    fn valid_address(&mut self, bytes: &[T], align: u64, maybe: bool) -> Step<T> {
        let address = self.terms.concat(read(bytes, 0, 8)?);
        let aligned = self.terms.is_aligned(address, align);
        if maybe {
            return Ok(aligned);
        }
        let null = self.zero_at(bytes, 0)?;
        let present = self.terms.not(null);
        Ok(self.terms.and(present, aligned))
    }

    /// The address calculation in a boundary slice scan is only valid while
    /// `len * element_size` fits in the target's signed address range.
    fn valid_slice_length(&mut self, len: T, size: u64) -> Step<T> {
        let bits = self.llvm.target.pointer_bits();
        let max = (1_u128 << (bits - 1)) - 1;
        let cap = if size == 0 {
            max
        } else {
            max / u128::from(size)
        };
        let cap = self.terms.constant(cap, self.terms.width(len));
        Ok(self.terms.at_most(false, len, cap))
    }

    /// A jlong and the contents of its buffer are independent. Keep the
    /// address symbolic until a dereference, even on paths that must abort.
    fn jni_buffer(&mut self, state: &mut State, storage: Value, valid: &mut T) -> Step<Value> {
        let (root, _) = storage.address()?;
        let address: Vec<_> = (0..8).map(|_| self.terms.variable(8)).collect();
        let usable = self.valid_address(&address, state.memory[root].align, false)?;
        *valid = self.terms.and(*valid, usable);
        state.present.insert(address.clone(), usable);
        state.referents.insert(address.clone(), storage);
        Ok(Value::Bits(address))
    }

    fn valid_borrow(&mut self, bytes: &[T]) -> Step<T> {
        let null = self.zero_at(bytes, 0)?;
        let empty = self.zero_at(bytes, 8)?;
        let missing = self.zero_at(bytes, 16)?;
        let no_address = self.terms.and(null, missing);
        let present = self.terms.not(no_address);
        Ok(self.terms.or(present, empty))
    }

    fn jni_bool(&mut self, raw: T) -> T {
        let two = self.terms.constant(2, 64);
        self.terms.less(false, raw, two)
    }

    /// The type of a slice's elements.
    fn element(&self, id: Id) -> Option<Id> {
        match self.types.get(id) {
            Type::Named(path, args)
                if matches!(path.as_str(), interface::SLICE | interface::MUT_SLICE) =>
            {
                args.first().copied()
            }
            _ => None,
        }
    }

    /// How far MIR's type of an address that is never null says that it is aligned. Only a `Box` keeps what it leads to.
    fn pointee(&mut self, id: Id) -> Step<Option<u64>> {
        let (binding, _) = self.binding.ok_or("missing C binding")?;
        let id = match self.types.get(id) {
            Type::Named(path, _) if binding.pointers.contains(path) => return Ok(Some(1)),
            Type::Named(..) => self.transparent(id)?,
            _ => id,
        };
        Ok(match self.types.get(id).clone() {
            Type::NonNull => Some(1),
            Type::Named(path, _) if binding.pointers.contains(&path) => Some(1),
            Type::Named(path, args) if path == "alloc::boxed::Box" => {
                let &inner = args.first().ok_or("a Box of nothing")?;
                match self.types.get(inner) {
                    Type::Named(path, _) if binding.opaque.contains(path) => Some(1),
                    _ => Some(self.shape(inner)?.align),
                }
            }
            _ => None,
        })
    }

    /// Starts the loop over a slice's elements. Its first three instructions say which index and which element a turn is about.
    fn begin_scan(
        &mut self,
        state: &mut State,
        header: usize,
        lines: &[llvm::Line],
        slices: &[Elements],
    ) -> Step<()> {
        let [first, second, third, ..] = lines else {
            return failed("a boundary wrapper loops over no slice");
        };
        let I::Load {
            ty: Ty::Int(64),
            from,
            align: Some(8),
            order: None,
            range: None,
            nonnull: false,
        } = &first.does
        else {
            return failed("a boundary loop loads no index");
        };
        let I::Binary(Integer::Mul, flags, Ty::Int(64), O::Register(index), O::Number(size)) =
            &second.does
        else {
            return failed("a boundary loop has no offset of an element");
        };
        let I::Step(1, base, (Ty::Int(64), O::Register(offset))) = &third.does else {
            return failed("a boundary loop has no address of an element");
        };
        if first.result != Some(*index)
            || second.result != Some(*offset)
            || *flags != llvm::Flags::default()
        {
            return failed("a boundary loop is about another index or offset");
        }
        let (root, at) = state.address_of(self, from)?;
        let start = state.memory[root].load(at, 8, 8)?;
        let start = self.terms.concat(&start);
        if at != 0 || state.memory[root].owner != Owner::Local || self.terms.known(start) != Some(0)
        {
            return failed("a boundary loop does not start at the first element");
        }
        let Value::Pointer(base) = state.reg(base)? else {
            return failed("a boundary loop is over none of C's slices");
        };
        let slice = slices
            .iter()
            .position(|it| it.address == base)
            .ok_or("a boundary loop is over none of C's slices")?;
        let own = &slices[slice];
        if u128::from(own.size) != *size || own.size == 0 {
            return failed("a boundary loop has another stride than its slice");
        }
        let some = self.terms.not(own.empty);
        let goal = self.terms.and(own.usable, some);
        self.prove_path(
            state,
            goal,
            "a boundary loop reads a slice that C may not have there",
        );
        let index = self.terms.variable(64);
        let below = self.terms.less(false, index, own.len);
        let element: Vec<_> = (0..own.size).map(|_| self.terms.variable(8)).collect();
        let valid = self.valid_tags(own.id, &element)?;
        let broken = self.terms.not(own.all);
        let is_one = self.terms.or(broken, valid);
        state.path.extend([below, is_one]);
        state.memory[root].bytes = bits(&mut self.terms, index).into_iter().map(Some).collect();
        let bytes = element.into_iter().map(Some).collect();
        let address = state.allocate(Owner::Input, own.align, bytes);
        let offset = self.terms.times(index, *size);
        let offset = Value::Bits(bits(&mut self.terms, offset));
        let value = Value::Bits(bits(&mut self.terms, index));
        state.put(first.result, value)?;
        state.put(second.result, offset)?;
        state.put(third.result, address)?;
        state.scan = Some(Scan {
            header,
            slice,
            root,
            index,
            valid,
            memory: state.memory.clone(),
            called: state.called,
        });
        Ok(())
    }

    /// Ends a turn of such a loop, which goes on with the next element or leaves after the last.
    fn end_turn(&mut self, state: &mut State, slices: &[Elements], leaves: bool) -> Step<()> {
        let scan = state.scan.take().ok_or("no boundary loop")?;
        let len = slices[scan.slice].len;
        let next = state.memory[scan.root].load(0, 8, 8)?;
        let next = self.terms.concat(&next);
        let same = scan.memory.len() == state.memory.len()
            && (scan.memory.iter().zip(&state.memory).enumerate())
                .all(|(n, (old, new))| n == scan.root || old == new);
        if !same || scan.called != state.called {
            return failed("a boundary loop has another effect than its index");
        }
        self.prove_path(
            state,
            scan.valid,
            "a boundary loop goes on after an invalid element",
        );
        let one = self.terms.constant(1, 64);
        let expected = self.terms.add(scan.index, one);
        let is_next = self.terms.equal(next, expected);
        self.prove_path(state, is_next, "a boundary loop skips an element");
        if leaves {
            let is_end = self.terms.equal(next, len);
            self.prove_path(
                state,
                is_end,
                "a boundary loop ends before the last element",
            );
            state.path.push(slices[scan.slice].all);
        } else {
            let is_below = self.terms.less(false, next, len);
            self.prove_path(
                state,
                is_below,
                "a boundary loop goes on after the last element",
            );
        }
        Ok(())
    }

    /// This is the domain of incoming C bytes. Only the fields of the
    /// selected variant constrain an enum. Options of addresses use a niche.
    fn valid_tags(&mut self, id: Id, bytes: &[T]) -> Step<T> {
        let (binding, _) = self.binding.ok_or("missing C binding")?;
        let mut valid = self.terms.bit(true);
        if matches!(self.types.get(id), Type::Bool) {
            let byte = *bytes.first().ok_or("missing bool boundary byte")?;
            if self.terms.width(byte) == 1 {
                return Ok(valid);
            }
            let two = self.terms.constant(2, 8);
            return Ok(self.terms.less(false, byte, two));
        }
        let (path, args) = match self.types.get(id).clone() {
            Type::NonNull => return self.valid_address(bytes, 1, false),
            Type::Named(path, _) if binding.pointers.contains(&path) => {
                return self.valid_address(bytes, 1, false);
            }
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
        if let Some(align) = self.pointee(id)? {
            return self.valid_address(bytes, align, false);
        }
        if matches!(path.as_str(), interface::OPTION | interface::RESULT)
            && let Some(&inner) = args.first()
        {
            if let Some(align) = self.pointee(inner)? {
                return self.valid_address(bytes, align, true);
            }
            if path == interface::OPTION && self.element(inner).is_some() {
                return self.valid_tags(inner, bytes);
            }
        }
        if let Some(element) = self.element(id) {
            let shape = self.shape(element)?;
            let own: Vec<_> = (0..shape.size).map(|_| self.terms.variable(8)).collect();
            let one = self.valid_tags(element, &own)?;
            if !self.terms.is_true(one) {
                return Err(
                    "a slice of C's whose elements need a check, outside of a parameter".into(),
                );
            }
            let empty = self.zero_at(bytes, 8)?;
            let len = self.terms.concat(read(bytes, 8, 8)?);
            let bounded = self.valid_slice_length(len, shape.size)?;
            let usable = self.valid_address(bytes, shape.align, false)?;
            let usable = self.terms.and(usable, bounded);
            return Ok(self.terms.or(usable, empty));
        }
        if binding.borrows.contains(&path)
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

    fn fresh_bytes(&mut self, arg: &Arg, from_mir: bool) -> Step<Vec<T>> {
        let mut size = arg.outer.size.max(arg.inner.size);
        for part in arg.outer.parts.iter().flatten() {
            size = size.max(part.at + llvm::stored_bytes(&part.ty, self.llvm.target)?);
        }
        let mut bytes: Vec<_> = (0..size).map(|_| self.terms.variable(8)).collect();
        // A `bool` of ours is 0 or 1. C's own byte may be anything until the wrapper checks it.
        let is_own = (arg.outer.parts.iter().flatten()).any(|part| part.ty == Ty::Int(1));
        if from_mir || is_own {
            for part in arg.inner.parts.iter().flatten() {
                if part.ty == Ty::Int(1) {
                    let value = self.terms.variable(1);
                    bytes[part.at as usize] = self.terms.zero_extend(value, 8);
                }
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
                    Ok(Value::scalar(&part.ty, bytes.to_vec()))
                }
            })
            .collect()
    }

    /// Whether these are the bytes from `at` on. One may only be undefined where MIR's own value carries nothing.
    fn agrees(&self, actual: &Value, expected: &[T], at: u64, inner: &Pass) -> Step<bool> {
        let bytes = match actual {
            Value::Bits(bytes) | Value::Pointer(bytes) => return Ok(bytes == expected),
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
        // Keep every branch condition, even for a constant goal. A guard
        // on an already valid address may make the abort path unreachable.
        let implication = state.path.iter().fold(goal, |answer, &fact| {
            let absent = self.terms.not(fact);
            self.terms.or(absent, answer)
        });
        if self.terms.is_true(implication) {
            return;
        }
        let question = crate::smt::question(&self.terms, &[], implication);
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
        if let Some(jni) = contract.jni {
            // Only the address entry forwards env. No entry forwards class.
            parameters.remove(1);
            if jni != Jni::Address {
                parameters.remove(0);
            }
        }
        let max_size = contract
            .params
            .iter()
            .chain([&contract.result])
            .map(|arg| arg.outer.size.max(arg.inner.size).next_multiple_of(8))
            .max()
            .unwrap_or_default();
        let mut state = State {
            max_size,
            jni: contract.jni.is_some(),
            ..State::default()
        };
        let mut input = vec![];
        let mut slices = vec![];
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
            let out = if state.jni {
                self.jni_buffer(&mut state, out, &mut valid)?
            } else {
                out
            };
            state.put(params.next().map(|p| p.register), out)?;
        }
        for arg in &contract.params {
            let mut bytes = self.fresh_bytes(arg, !export)?;
            let pass = arg.pass(export);
            let incoming = if pass.parts.is_some() {
                self.registers_for(pass, &bytes)?
            } else {
                let storage = state.allocate(
                    Owner::Input,
                    pass.align,
                    bytes[..pass.size as usize]
                        .iter()
                        .copied()
                        .map(Some)
                        .collect(),
                );
                vec![if state.jni {
                    self.jni_buffer(&mut state, storage, &mut valid)?
                } else {
                    storage
                }]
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
                        let aligned = self.terms.is_aligned(address, align);
                        let replacement = self.terms.number(align)?;
                        let expected = self.terms.pick(null, replacement, address);
                        bytes[..8].copy_from_slice(&bits(&mut self.terms, expected));
                        let present = self.terms.not(null);
                        let id = self.element(arg.id).ok_or("slice without element")?;
                        let size = self.shape(id)?.size;
                        let len = self.terms.concat(&bytes[8..16]);
                        let bounded = self.valid_slice_length(len, size)?;
                        let usable = self.terms.and(present, aligned);
                        let usable = self.terms.and(usable, bounded);
                        let one = self.terms.or(usable, empty);
                        let element: Vec<_> = (0..size).map(|_| self.terms.variable(8)).collect();
                        let is_valid = self.valid_tags(id, &element)?;
                        if self.terms.is_true(is_valid) {
                            one
                        } else {
                            let all = self.terms.variable(1);
                            slices.push(Elements {
                                address: bits(&mut self.terms, expected),
                                len: self.terms.concat(&bytes[8..16]),
                                empty,
                                usable,
                                id,
                                size,
                                align,
                                all,
                            });
                            let elements = self.terms.or(empty, all);
                            self.terms.and(one, elements)
                        }
                    }
                    Mode::Borrow | Mode::LentBorrow => self.valid_borrow(&bytes)?,
                    Mode::Value if state.jni && *self.types.get(arg.id) == Type::Bool => {
                        let raw = self.terms.concat(&bytes);
                        self.jni_bool(raw)
                    }
                    Mode::Value => self.valid_tags(arg.id, &bytes)?,
                    Mode::LentPointer(maybe) | Mode::Opaque(maybe) => {
                        self.valid_address(&bytes, 1, maybe)?
                    }
                    Mode::Room(maybe) => self.valid_address(&bytes, 8, maybe)?,
                    Mode::Reference(id, maybe) => {
                        let shape = self.shape(id)?;
                        let contents: Vec<_> =
                            (0..shape.size).map(|_| self.terms.variable(8)).collect();
                        let valid = if state.jni
                            && !maybe
                            && matches!(self.types.get(id), Type::Named(path, _) if self.binding.is_some_and(|(b, _)| b.borrows.contains(path)))
                        {
                            self.valid_borrow(&contents)?
                        } else {
                            self.valid_tags(id, &contents)?
                        };
                        let address = self.valid_address(&bytes, shape.align, maybe)?;
                        let null = self.zero_at(&bytes, 0)?;
                        // An output slot may be uninitialized. Its previous bytes
                        // cannot be used to validate the input or read by the wrapper.
                        if !state.jni || !matches!(self.types.get(id), Type::MaybeUninit(_)) {
                            let ptr = state.allocate(
                                Owner::Input,
                                shape.align,
                                contents.into_iter().map(Some).collect(),
                            );
                            if state.jni {
                                let usable = self.valid_address(&bytes, shape.align, false)?;
                                state.present.insert(bytes.clone(), usable);
                            }
                            state.referents.insert(bytes.clone(), ptr);
                        }
                        let checked = self.terms.or(null, valid);
                        self.terms.and(address, checked)
                    }
                };
                valid = self.terms.and(valid, one);
            } else if !export && let Mode::Reference(id, maybe) = arg.mode {
                // C may write there, so a wrapper only reads what it has after the call.
                let shape = self.shape(id)?;
                let ptr =
                    state.allocate(Owner::Input, shape.align, vec![None; shape.size as usize]);
                written.push((ptr.address()?.0, id, self.zero_at(&bytes, 0)?));
                state.referents.insert(bytes.clone(), ptr);
                // MIR's own reference is valid, and C cannot change its address.
                state
                    .path
                    .push(self.valid_address(&bytes, shape.align, maybe)?);
            } else if !export
                && let Mode::Slice(align) = arg.mode
                && matches!(
                    self.types.get(arg.id),
                    Type::Named(path, _) if path == interface::MUT_SLICE
                )
            {
                // C may write every element of a mutable slice. Model the
                // post-call bytes independently and require the scan to
                // validate them before MIR can read them.
                let id = self.element(arg.id).ok_or("slice without element")?;
                let size = self.shape(id)?.size;
                let len = self.terms.concat(&bytes[8..16]);
                let empty = self.zero_at(&bytes, 8)?;
                let null = self.zero_at(&bytes, 0)?;
                let present = self.terms.not(null);
                let address_term = self.terms.concat(&bytes[..8]);
                let aligned = self.terms.is_aligned(address_term, align);
                let replacement = self.terms.number(align)?;
                let expected = self.terms.pick(null, replacement, address_term);
                let address = bits(&mut self.terms, expected);
                let bounded = self.valid_slice_length(len, size)?;
                let usable = self.terms.and(present, aligned);
                let usable = self.terms.and(usable, bounded);
                // The slice passed into C is already a valid MIR value. C
                // cannot change its address or length registers, so retain
                // that pre-call fact while modeling independently written
                // elements below.
                let base = self.terms.or(empty, usable);
                state.path.push(base);
                let element: Vec<_> = (0..size).map(|_| self.terms.variable(8)).collect();
                let is_valid = self.valid_tags(id, &element)?;
                let one = if self.terms.is_true(is_valid) {
                    self.terms.or(usable, empty)
                } else {
                    let all = self.terms.variable(1);
                    slices.push(Elements {
                        address,
                        len,
                        empty,
                        usable,
                        id,
                        size,
                        align,
                        all,
                    });
                    let usable = self.terms.and(usable, all);
                    self.terms.or(empty, usable)
                };
                valid = self.terms.and(valid, one);
            } else if !export
                && let Some((align, maybe)) = match arg.mode {
                    Mode::Room(maybe) => Some((8, maybe)),
                    Mode::Opaque(maybe) => Some((1, maybe)),
                    _ => None,
                }
            {
                state.path.push(self.valid_address(&bytes, align, maybe)?);
            }
            input.push(bytes);
        }
        let mut answers = vec![];
        let returned = self.fresh_bytes(result, export)?;
        let mut expected = returned.clone();
        if export && result.mode == Mode::Borrow {
            self.clear_none(&mut expected)?;
        }
        // What the call writes to each room, and what C has to find there. The rooms are apart, as `snek/std.h` asks of C.
        let mut rooms = vec![];
        for (arg, address) in contract.params.iter().zip(&input) {
            if !export || !matches!(arg.mode, Mode::Room(_)) {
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
            if let Mode::Reference(id, maybe) = result.mode
                && self.element(id).is_none()
            {
                let shape = self.shape(id)?;
                let contents: Vec<_> = (0..shape.size).map(|_| self.terms.variable(8)).collect();
                let null = self.zero_at(&returned, 0)?;
                let address = self.valid_address(&returned, shape.align, maybe)?;
                let valid_contents = self.valid_tags(id, &contents)?;
                let checked = if maybe {
                    self.terms.or(null, valid_contents)
                } else {
                    valid_contents
                };
                let one = self.terms.and(address, checked);
                valid = self.terms.and(valid, one);
                let ptr = state.allocate(
                    Owner::Input,
                    shape.align,
                    contents.iter().copied().map(Some).collect(),
                );
                let (root, _) = ptr.address()?;
                state.referents.insert(returned[..8].to_vec(), ptr);
                let usable = self.valid_address(&returned, shape.align, false)?;
                state.present.insert(returned[..8].to_vec(), usable);
                answers.push((root, contents));
            } else {
                let result_valid = self.valid_tags(result.id, &returned)?;
                valid = self.terms.and(valid, result_valid);
            }
            for (root, id, null) in written {
                let size = state.memory[root].bytes.len();
                let contents: Vec<_> = (0..size).map(|_| self.terms.variable(8)).collect();
                let one = self.valid_tags(id, &contents)?;
                let one = self.terms.or(null, one);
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
        let loops = loops(code)?;
        let mut steps = 0;
        while let Some((block, mut state)) = open.pop() {
            steps += 1;
            if steps > STEPS {
                self.obligations.clear();
                return Err("a wrapper with too many ways through its checks".into());
            }
            let lines = code.blocks.get(block).ok_or("missing wrapper entry")?;
            if let Some(header) = state.scan.as_ref().map(|it| it.header) {
                if header == block {
                    self.end_turn(&mut state, &slices, false)?;
                    continue;
                }
                // An abort in a turn has the path of its invalid element.
                let aborts = lines.last().is_some_and(|it| it.does == I::Unreachable);
                if !loops[&header].contains(&block) && !aborts {
                    self.end_turn(&mut state, &slices, true)?;
                }
            }
            if !state.visited.insert(block) {
                return failed("a boundary wrapper loops");
            }
            seen.insert(block);
            let mut skipped = 0;
            if loops.contains_key(&block) {
                if state.scan.is_some() {
                    return failed("a boundary loop in another");
                }
                self.begin_scan(&mut state, block, lines, &slices)?;
                skipped = 3;
            }
            let lines = &lines[skipped..];
            let (end, body) = lines.split_last().ok_or("empty wrapper block")?;
            if end.does == I::Unreachable {
                if !matches!(body,[llvm::Line{result:None,does:I::Call{is_fast:false,result:Ty::Void,callee:O::Global(name,0),arguments,result_attributes,..},..}] if name=="mir2llvm_abort" && arguments.is_empty() && result_attributes.is_empty())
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
                        ..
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
                            let dest = given.next().ok_or("missing output")?;
                            let dest = if state.jni {
                                state.resolve(self, dest)?
                            } else {
                                dest
                            };
                            Some(dest.address()?)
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
                    let test_value = state.operand(self, &Ty::Int(1), test)?;
                    let test = test_value.term(&mut self.terms)?;
                    let mut other = state.clone();
                    state.path.push(test);
                    other.path.push(self.terms.not(test));
                    open.extend([(label(yes)?, state), (label(no)?, other)]);
                }
                I::Switch(value, default, cases) => {
                    let tag_value = state.typed(self, value)?;
                    let tag = tag_value.term(&mut self.terms)?;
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
            let value = given.next().ok_or("missing boundary value")?;
            let value = if state.jni {
                state.resolve(self, value)?
            } else {
                value
            };
            let Value::Address(root, 0, optional) = value else {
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
