//! What MIR calls an intrinsic: pairs of results, pointers, atomics, and the few things that the system does.

use crate::body::Body;
use crate::code::{BOOL, Kind, POINTER, Scalar, U32, U64};
use crate::value::{self, Value};
use rattle_ir::syntax::*;
use rattle_ir::types::{Id, Result, Type};

/// The most copies of an element that are written one by one.
const MOST_COPIES: u64 = 16;

/// Rattle's weakest order acquires and releases.
fn ordering(order: Order, weakest: &'static str) -> &'static str {
    match order {
        Order::AcquireRelease => weakest,
        Order::SeqCst => "seq_cst",
    }
}

impl Body<'_, '_> {
    pub fn intrinsic(
        &mut self,
        intrinsic: &Intrinsic,
        types: &[Ty],
        operands: &[Operand],
    ) -> Result<(Value, Id)> {
        let mut values = Vec::new();
        let mut found = Vec::new();
        for operand in operands {
            let (value, ty) = self.operand(operand)?;
            values.push(value);
            found.push(ty);
        }
        let mut named = Vec::new();
        for &ty in types {
            named.push(self.resolve(ty)?);
        }
        let wrong = || format!("the intrinsic {intrinsic:?} has other operands");
        match (intrinsic, &values[..], &named[..]) {
            (Intrinsic::Select, [condition, a, b], &[ty]) => {
                self.same(found[1], ty)?;
                self.same(found[2], ty)?;
                let condition = register(condition).ok_or_else(wrong)?;
                return Ok((self.select(condition, ty, a, b)?, ty));
            }
            (Intrinsic::Repeat, [value], &[ty]) => {
                return Ok((self.repeat(ty, value, found[0])?, ty));
            }
            (Intrinsic::BlackBox, [value], _) => {
                let ty = found[0];
                let layout = self.emitter.layout(ty)?;
                let room = self.fresh(&layout);
                self.store(ty, &room, value, false)?;
                self.code.line(format_args!(
                    "call void asm sideeffect \"\", \"r,~{{memory}}\"(ptr {room})"
                ));
                return Ok((self.load(ty, &room, false)?, ty));
            }
            (Intrinsic::Transmute, [value], &[from, to]) => {
                self.same(found[0], from)?;
                return Ok((self.transmute(value, from, to)?, to));
            }
            _ => {}
        }

        // Every other takes only scalars.
        let mut registers = Vec::new();
        let mut scalars = Vec::new();
        for (value, &ty) in values.iter().zip(&found) {
            registers.push(register(value).ok_or_else(wrong)?);
            scalars.push(self.scalar(ty)?);
        }
        let unit = self.unit();
        let usize = self.emitter.types.known.usize;
        let isize = self.emitter.types.known.isize;
        let pointer = self.emitter.types.known.pointer;
        let is_integer = |it: &Scalar| matches!(it.kind, Kind::Int { .. });
        let word = self.code.word();
        let own_word = word.text();
        self.refuses_on_wasm(intrinsic)?;
        let nothing = Ok((Value::unit(), unit));
        let value = match (intrinsic, &registers[..], &scalars[..]) {
            (
                Intrinsic::OverflowingAdd | Intrinsic::OverflowingSub | Intrinsic::OverflowingMul,
                [a, b, carry @ ..],
                [it, other, ..],
            ) if carry.len() < 2
                && it == other
                && is_integer(it)
                // A carry is one `bool`, and not one for each lane.
                && (carry.is_empty() || it.lanes.is_none()) =>
            {
                let name = match intrinsic {
                    Intrinsic::OverflowingAdd => "add",
                    Intrinsic::OverflowingSub => "sub",
                    _ if carry.is_empty() => "mul",
                    _ => return Err(wrong()),
                };
                let mut result = self.code.overflowing(name, *it, a, b)?;
                if let Some(carry) = carry.first() {
                    if scalars[2] != BOOL {
                        return Err(wrong());
                    }
                    let carry = self
                        .code
                        .value(format_args!("zext i1 {carry} to {}", it.text()));
                    let [low, overflows] = self.code.overflowing(name, *it, &result[0], &carry)?;
                    // If both steps overflow then a signed number is back in range. An unsigned one overflows once at most.
                    let both = self
                        .code
                        .value(format_args!("xor i1 {}, {overflows}", result[1]));
                    result = [low, both];
                }
                return self.pair(&named, result);
            }
            (Intrinsic::WideningMul, [a, b, more @ ..], [it, ..])
                if matches!(more.len(), 0 | 2) && scalars.iter().all(|own| own == it) =>
            {
                let result = self.code.widening(*it, a, b, more)?;
                return self.pair(&named, result);
            }
            (Intrinsic::WideningCarrylessMul, [a, b], [it, ..])
                if is_integer(it) && it.lanes.is_none() && found[0] == found[1] =>
            {
                let &[pair] = named.as_slice() else {
                    return Err(wrong());
                };
                if !self.emitter.is_struct(pair)? {
                    return Err(wrong());
                }
                let parts = self.emitter.parts(pair, 0)?;
                let (low, _) = parts.get(0).ok_or_else(wrong)?;
                let types = self.emitter.types;
                if !types.get(low).is_unsigned_of(types.get(found[0]))
                    || parts.get(1).map(|it| it.0) != Some(found[0])
                    || parts.len() != 2
                {
                    return Err(wrong());
                }
                let result = self.code.carryless(*it, a, b, true);
                return self.pair(&named, result);
            }
            (
                Intrinsic::FunnelShl | Intrinsic::FunnelShr,
                [high, low, amount],
                [it, other, own],
            ) if it == other
                && is_integer(it)
                && is_integer(own)
                && it.lanes == own.lanes =>
            {
                let is_left = *intrinsic == Intrinsic::FunnelShl;
                let value = self.code.funnel(is_left, *it, [high, low], (amount, *own));
                (value, found[0])
            }
            // Only a hint.
            (Intrinsic::Prefetch, [_], [POINTER]) => return nothing,
            (Intrinsic::SpinLoop, [], _) => {
                let hint = match self.code.options.target().is_arm() {
                    true => "llvm.aarch64.isb(i32 15)",
                    false => "llvm.x86.sse2.pause()",
                };
                self.code.line(format_args!("call void @{hint}"));
                return nothing;
            }
            (Intrinsic::Offset, [at, bytes], [POINTER, _]) if found[1] == isize => (
                self.code
                    .value(format_args!("getelementptr i8, ptr {at}, {own_word} {bytes}")),
                pointer,
            ),
            (Intrinsic::Distance, [to, from], [POINTER, POINTER]) => {
                let (to, from) = (self.code.address(to), self.code.address(from));
                (self.code.value(format_args!("sub {own_word} {to}, {from}")), isize)
            }
            (Intrinsic::Addr, [at], [POINTER]) => (self.code.address(at), usize),
            (Intrinsic::WithAddr, [at, address], [POINTER, _]) if found[1] == usize => {
                let own = self.code.address(at);
                let distance = self.code.value(format_args!("sub {own_word} {address}, {own}"));
                (
                    self.code
                        .value(format_args!("getelementptr i8, ptr {at}, {own_word} {distance}")),
                    pointer,
                )
            }
            (Intrinsic::ExposeProvenance, [at], [POINTER]) => (
                self.code.value(format_args!("ptrtoint ptr {at} to {own_word}")),
                usize,
            ),
            (Intrinsic::WithExposedProvenance, [address], _) if found[0] == usize => (
                self.code
                    .value(format_args!("inttoptr {own_word} {address} to ptr")),
                pointer,
            ),
            (
                Intrinsic::AtomicLoad(_)
                | Intrinsic::AtomicStore(_)
                | Intrinsic::Swap(_)
                | Intrinsic::CompareExchange(_)
                | Intrinsic::Fetch(..),
                [at, given @ ..],
                [POINTER, ..],
            ) => {
                let &[ty] = &named[..] else {
                    return Err(wrong());
                };
                // An address changes by a `usize`, and stays one of the same memory.
                let is_address = *self.emitter.types.get(ty) == Type::RawPointer;
                let operand = match intrinsic {
                    Intrinsic::Fetch(..) if is_address => usize,
                    _ => ty,
                };
                for &own in &found[1..] {
                    self.same(own, operand)?;
                }
                return match self.atomic(intrinsic, ty, at, given)? {
                    Some(value) => Ok((Value::one(value), ty)),
                    None => nothing,
                };
            }
            (Intrinsic::Fence, [], _) => {
                self.code.line(format_args!("fence seq_cst"));
                return nothing;
            }
            (Intrinsic::Wait, [word, expected, more @ ..], [POINTER, U32, ..])
                if more.len() < 2 =>
            {
                let (time, has_time) = match more {
                    [time] if scalars[2] == U64 => (*time, true),
                    [] => ("0", false),
                    _ => return Err(wrong()),
                };
                self.code.line(format_args!(
                    "call void @mir2llvm_wait(ptr {word}, i32 {expected}, i64 {time}, i1 zeroext {has_time})"
                ));
                return nothing;
            }
            (Intrinsic::Wake, [word, more @ ..], [POINTER, own @ ..]) => {
                let count = match (more, own) {
                    ([count], [U32]) => *count,
                    ([], []) => "-1",
                    _ => return Err(wrong()),
                };
                self.code.line(format_args!(
                    "call void @mir2llvm_wake(ptr {word}, i32 {count})"
                ));
                return nothing;
            }
            (Intrinsic::MapPages, [size], [U64]) if self.emitter.is_hosted() => (
                self.code.value(format_args!("call ptr @mir2llvm_map_pages(i64 {size})")),
                pointer,
            ),
            (Intrinsic::UnmapPages, [start, size], [POINTER, U64]) if self.emitter.is_hosted() => {
                self.code.line(format_args!("call void @mir2llvm_unmap_pages(ptr {start}, i64 {size})"));
                return nothing;
            }
            (Intrinsic::RemapPages, [start, size, new_size], [POINTER, U64, U64]) if self.emitter.is_hosted() => (
                self.code.value(format_args!("call ptr @mir2llvm_remap_pages(ptr {start}, i64 {size}, i64 {new_size})")),
                pointer,
            ),
            (Intrinsic::Spawn, [entry, argument, stack_size], [POINTER, POINTER, U64]) if self.emitter.is_hosted() => (
                self.code.value(format_args!("call zeroext i1 @mir2llvm_spawn(ptr {entry}, ptr {argument}, i64 {stack_size})")),
                self.emitter.types.known.bool,
            ),
            (Intrinsic::SystemCall(name), registers, scalars)
                if self.emitter.is_hosted() => {
                (self.hosted_system_call(name, registers, scalars)?, isize)
            }
            (Intrinsic::Spawn, ..) => return Err("no translation for `intrinsic spawn`".into()),
            (Intrinsic::MapPages, ..) => return Err("no translation for `intrinsic map_pages`".into()),
            (Intrinsic::RemapPages, ..) => return Err("no translation for `intrinsic remap_pages`".into()),
            (Intrinsic::UnmapPages, ..) => return Err("no translation for `intrinsic unmap_pages`".into()),
            (Intrinsic::SystemCall(name), [file, bytes, size], [own, POINTER, U64])
                if name == "write" && is_integer(own) =>
            {
                let file = self.code.resize(*own, U32, file);
                (self.write(&file, bytes, size), isize)
            }
            // The message of a panic.
            (Intrinsic::SystemCall(name), [bytes, size], [POINTER, own])
                if name == "report" && *own == word =>
            {
                match self.code.options.target().is_wasm() {
                    // Nothing there shows it, and the module traps right after it.
                    true => ("0".to_string(), isize),
                    false => (self.write("2", bytes, size), isize),
                }
            }
            (Intrinsic::SystemCall(name), ..) => {
                return Err(format!("no translation for the system call `{name}`"));
            }
            _ => return Err(wrong()),
        };
        Ok((Value::one(value.0), value.1))
    }

    /// Refuses what a module of WebAssembly's with one thread and no system doesn't have.
    fn refuses_on_wasm(&self, intrinsic: &Intrinsic) -> Result<()> {
        if !self.code.options.target().is_wasm() {
            return Ok(());
        }
        let what = match intrinsic {
            Intrinsic::Wait => "`intrinsic wait`, as no other thread wakes this one".into(),
            Intrinsic::Wake => "`intrinsic wake`, as there is no other thread".into(),
            Intrinsic::SpinLoop => "`intrinsic spin_loop`, as there is no other thread".into(),
            Intrinsic::Spawn => "`intrinsic spawn`, as there are no threads".into(),
            Intrinsic::MapPages | Intrinsic::RemapPages | Intrinsic::UnmapPages => {
                format!("{intrinsic:?}, as there is no system")
            }
            Intrinsic::SystemCall(name) if name != "report" => {
                format!("the system call `{name}`, as there is no system")
            }
            _ => return Ok(()),
        };
        Err(format!("no translation on wasm32 for {what}"))
    }

    fn write(&mut self, file: &str, bytes: &str, size: &str) -> String {
        self.code.value(format_args!(
            "call i64 @mir2llvm_write(i32 {file}, ptr {bytes}, i64 {size})"
        ))
    }

    /// A struct of two fields.
    fn pair(&mut self, types: &[Id], values: [String; 2]) -> Result<(Value, Id)> {
        let &[ty] = types else {
            return Err("an operator with two results doesn't say their type".into());
        };
        if !self.emitter.is_struct(ty)? {
            return Err("an operator's two results aren't in a struct".into());
        }
        Ok((self.build(ty, 0, &values.map(Value::one))?, ty))
    }

    /// `select_unpredictable`. The hint is only about speed: LLVM may still make a branch of it, or of what the result is used for. So it
    /// doesn't make a comparison of secrets take the same time for all of them.
    fn select(&mut self, condition: &str, ty: Id, a: &Value, b: &Value) -> Result<Value> {
        let form = self.emitter.form(ty)?;
        // MIR has it for what no branch can predict.
        const HINT: &str = ", !unpredictable !0";
        if let (Value::Leaves(a), Value::Leaves(b), Some(leaves)) = (a, b, &form.leaves) {
            let mut values = Vec::new();
            for ((a, b), leaf) in a.iter().zip(b).zip(leaves) {
                let ty = leaf.scalar.text();
                values.push(self.code.value(format_args!(
                    "select i1 {condition}, {ty} {a}, {ty} {b}{HINT}"
                )));
            }
            return Ok(Value::Leaves(values));
        }
        let (a, b) = (self.address_of(ty, a)?, self.address_of(ty, b)?);
        let from = self.code.value(format_args!(
            "select i1 {condition}, ptr {a}, ptr {b}{HINT}"
        ));
        self.load(ty, &from, false)
    }

    /// An array of one value.
    fn repeat(&mut self, ty: Id, value: &Value, found: Id) -> Result<Value> {
        let Type::Array(element, count) = *self.emitter.types.get(ty) else {
            return Err("only an array repeats a value".into());
        };
        self.same(found, element)?;
        let form = self.emitter.form(ty)?;
        if form.leaves.is_some() {
            let Value::Leaves(one) = value else {
                return Ok(Value::unit());
            };
            // With no size there are no leaves, however many elements there are.
            let count = if one.is_empty() { 0 } else { count };
            let all = (0..count).flat_map(|_| one.clone());
            return Ok(Value::Leaves(all.collect()));
        }
        let to = self.target(ty)?;
        let result = Value::Memory {
            pointer: to.clone(),
            is_fixed: true,
        };
        let total = form.layout.size;
        let own = self.emitter.form(element)?;
        let is_zero = |it: &String| matches!(it.as_str(), "0" | "null" | "false");
        let byte = match (value, own.leaves.as_deref()) {
            (Value::Any, _) => return Ok(result),
            (Value::Leaves(values), Some([only]))
                if values[0] != "undef"
                    && only.scalar.stored().bits() == 8
                    && only.scalar.lanes.is_none() =>
            {
                Some(value::to_stored(&mut self.code, only.scalar, &values[0]))
            }
            (Value::Leaves(values), _) if values.iter().all(is_zero) => Some("0".to_string()),
            _ => None,
        };
        if let Some(byte) = byte {
            let align = form.layout.align;
            let word = self.code.word().text();
            self.code.line(format_args!(
                "call void @llvm.memset.p0.{word}(ptr align {align} {to}, i8 {byte}, {word} {total}, i1 false)"
            ));
            return Ok(result);
        }
        let size = own.layout.size;
        if count <= MOST_COPIES {
            for index in 0..count {
                let at = value::at(&mut self.code, &to, index * size);
                self.store(element, &at, value, false)?;
            }
            return Ok(result);
        }
        let (around, end) = (self.label("copy"), self.label("copied"));
        let before = self.code.block.clone();
        let (index, next) = (self.code.number(), self.code.number());
        self.code.goes_to(&around);
        self.code.starts(around.clone());
        self.code.line(format_args!(
            "%v{index} = phi i64 [ 0, %{before} ], [ %v{next}, %{around} ]"
        ));
        let at = self
            .code
            .value(format_args!("getelementptr i8, ptr {to}, i64 %v{index}"));
        self.store(element, &at, value, false)?;
        self.code
            .line(format_args!("%v{next} = add i64 %v{index}, {size}"));
        let is_done = self
            .code
            .value(format_args!("icmp eq i64 %v{next}, {total}"));
        self.code.line(format_args!(
            "br i1 {is_done}, label %{end}, label %{around}"
        ));
        self.code.starts(end);
        Ok(result)
    }

    /// The same bytes as another type. They go through memory, which LLVM removes.
    fn transmute(&mut self, value: &Value, from: Id, to: Id) -> Result<Value> {
        let (own, other) = (self.emitter.form(from)?, self.emitter.form(to)?);
        if own.layout.size != other.layout.size {
            // Rattle panics too. The library has such code for lane counts that a vector doesn't have, and never runs it.
            self.code.line(format_args!("call void @mir2llvm_abort()"));
            let any = |it: &Vec<_>| Value::Leaves(vec!["undef".into(); it.len()]);
            return Ok(other.leaves.as_ref().map_or(Value::Any, any));
        }
        let same_type = from == to
            || self.emitter.types.get(from) == self.emitter.types.get(to)
            || self.emitter.types.name(from) == self.emitter.types.name(to);
        if self.code.options.is_guarded() && !same_type {
            self.emitter.reject_enum_restrictions(to)?;
            let mut checks = Vec::new();
            self.emitter.checks(to, 0, &mut checks)?;
            self.guard(from, value, &checks)?;
        }
        if let (Value::Leaves(_), Some([a]), Some([b])) =
            (value, own.leaves.as_deref(), other.leaves.as_deref())
            && a.scalar == b.scalar
        {
            return Ok(value.clone());
        }
        let pointer = match value {
            Value::Memory { pointer, .. } if own.layout.align >= other.layout.align => {
                pointer.clone()
            }
            _ => {
                let mut layout = (*own.layout).clone();
                layout.align = layout.align.max(other.layout.align);
                let room = self.fresh(&layout);
                self.store(from, &room, value, false)?;
                room
            }
        };
        self.load(to, &pointer, false)
    }

    fn atomic(
        &mut self,
        intrinsic: &Intrinsic,
        ty: Id,
        at: &str,
        given: &[&str],
    ) -> Result<Option<String>> {
        let scalar = self.scalar(ty)?;
        let name = self.emitter.types.name(ty);
        let is_plain = matches!(scalar.kind, Kind::Bool | Kind::Int { .. } | Kind::Pointer);
        if !is_plain || scalar.lanes.is_some() || scalar.bits() > 64 {
            return Err(format!("no translation for an atomic {name}"));
        }
        // A generic function's own MIR doesn't give the size. A pointer has the target's width.
        let stored = scalar.stored();
        let bytes = stored.bytes(self.code.width());
        if self.code.options.target().is_wasm() && bytes > 4 {
            return Err(format!(
                "no translation on wasm32 for an atomic {name}, which has 64 bits"
            ));
        }
        let own = stored.text();
        let mut values = Vec::new();
        for value in given {
            values.push(value::to_stored(&mut self.code, scalar, value));
        }
        let result = match (intrinsic, &values[..]) {
            (Intrinsic::AtomicLoad(order), []) => {
                let order = ordering(*order, "acquire");
                self.code.value(format_args!(
                    "load atomic {own}, ptr {at} {order}, align {bytes}"
                ))
            }
            (Intrinsic::AtomicStore(order), [value]) => {
                let order = ordering(*order, "release");
                self.code.line(format_args!(
                    "store atomic {own} {value}, ptr {at} {order}, align {bytes}"
                ));
                return Ok(None);
            }
            (Intrinsic::Swap(order), [value]) => {
                let order = ordering(*order, "acq_rel");
                self.code.value(format_args!(
                    "atomicrmw xchg ptr {at}, {own} {value} {order}"
                ))
            }
            (Intrinsic::CompareExchange(order), [old, new]) => {
                let (success, failure) = (ordering(*order, "acq_rel"), ordering(*order, "acquire"));
                let both = self.code.value(format_args!(
                    "cmpxchg ptr {at}, {own} {old}, {own} {new} {success} {failure}"
                ));
                self.code
                    .value(format_args!("extractvalue {{ {own}, i1 }} {both}, 0"))
            }
            (Intrinsic::Fetch(op, order), [value]) => {
                // LLVM has these only for numbers, as an address is while it changes.
                let number = match self.emitter.types.get(ty) {
                    Type::RawPointer => self.code.word(),
                    _ => scalar,
                };
                let sign = match number.kind {
                    Kind::Int { is_signed, .. } => Some(is_signed),
                    _ => None,
                };
                let how = match (op, number.kind, sign) {
                    (Binary::Add(Mode::Wrapping), _, Some(_)) => "add",
                    (Binary::Sub(Mode::Wrapping), _, Some(_)) => "sub",
                    (Binary::BitNand, _, Some(_)) => "nand",
                    (Binary::Min, _, Some(true)) => "min",
                    (Binary::Max, _, Some(true)) => "max",
                    (Binary::Min, _, Some(false)) => "umin",
                    (Binary::Max, _, Some(false)) => "umax",
                    (Binary::BitAnd, Kind::Bool | Kind::Int { .. }, _) => "and",
                    (Binary::BitOr, Kind::Bool | Kind::Int { .. }, _) => "or",
                    (Binary::BitXor, Kind::Bool | Kind::Int { .. }, _) => "xor",
                    _ => return Err(format!("no translation for an atomic `{op:?}` on {name}")),
                };
                let order = ordering(*order, "acq_rel");
                let own = number.stored().text();
                let old = self.code.value(format_args!(
                    "atomicrmw {how} ptr {at}, {own} {value} {order}"
                ));
                match number == scalar {
                    true => old,
                    false => self.code.value(format_args!("inttoptr {own} {old} to ptr")),
                }
            }
            _ => return Err(format!("{intrinsic:?} has other operands")),
        };
        Ok(Some(value::from_stored(&mut self.code, scalar, result)))
    }
}

/// The one register of a scalar.
fn register(value: &Value) -> Option<&str> {
    match value {
        Value::Leaves(values) if values.len() == 1 => values.first().map(String::as_str),
        _ => None,
    }
}
