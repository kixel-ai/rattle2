//! What MIR's expressions give, by `logic/semantics` in Rattle. Each rule under which one faults is a fact from there on, as Rattle's
//! proof has the program never fault.

use crate::form::{Kind, Leaf, Scalar};
use crate::layout::Shape;
use crate::llvm::Cast as LlvmCast;
use crate::module::Symbol;
use crate::rope::{Piece, Provenance, Rope};
use crate::term::{Arithmetic, Count, Float, Node, Op, T, mask};
use crate::walk::{State, Step, Stop, Value, Walk};
use rattle_ir::syntax::*;
use rattle_ir::types::{Held, Id, Type, lookup};
use std::rc::Rc;

/// A place in memory.
pub struct Address {
    pub pointer: T,
    pub provenance: Option<Provenance>,
    pub ty: Id,
    pub is_unaligned: bool,
}

/// A strict operator in one lane of a vector, at 32 bits.
pub struct Strict {
    /// Where it has a result.
    holds: T,
    /// How many branches LLVM has for that.
    tests: usize,
    what: String,
}

/// A witness, or the address of a table for one.
pub enum Witness {
    Known(Id),
    Table(T, Option<Provenance>, Option<usize>),
}

impl Walk<'_, '_> {
    pub fn resolve(&mut self, ty: Ty) -> Step<Id> {
        Ok(self.m.types.resolve(ty, &self.environment)?)
    }

    pub fn shape(&mut self, ty: Id) -> Step<Rc<Shape>> {
        Ok(self.m.shape(ty)?)
    }

    fn scalar(&self, ty: Id) -> Step<Scalar> {
        let it = self.m.scalar(ty);
        it.ok_or_else(|| format!("no rule for an operator on a {}", self.m.types.name(ty)).into())
    }

    // ---- Values and their bytes

    /// The bytes of a value of this type.
    pub fn encode(&mut self, ty: Id, value: &Value) -> Step<Rope> {
        let mut rope = Rope::new();
        match value {
            Value::Bytes(it) => return Ok(it.clone()),
            Value::Scalar(it) => {
                let scalar = self.scalar(ty)?;
                self.push(&mut rope, scalar, *it);
            }
            Value::Pointer(it, provenance) => {
                rope.push_pointer(&self.m.terms, *it, *provenance);
            }
            Value::Lanes(lanes) => {
                let (scalar, ..) = self.m.lanes(ty).ok_or("a vector of another type")?;
                for &lane in lanes {
                    self.push(&mut rope, scalar, lane);
                }
            }
        }
        Ok(rope)
    }

    fn push(&mut self, rope: &mut Rope, scalar: Scalar, it: T) {
        let whole = self.m.terms.zero_extend(it, 8 * scalar.bytes as u32);
        rope.push_term(&self.m.terms, whole);
    }

    /// The value that these bytes of memory are, which MIR faults on if they are none of the type.
    pub fn decode(&mut self, state: &mut State, ty: Id, bytes: Rope) -> Step<Value> {
        let form = self.m.form(ty)?;
        if !form.shape.inhabited {
            return Err(Stop::Dead);
        }
        if let Some(scalar) = self.m.scalar(ty) {
            let it = self.scalar_of(state, scalar, &bytes)?;
            return Ok(if scalar.is_pointer() {
                let provenance = bytes.provenance(&mut self.m.terms, it);
                Value::Pointer(it, provenance)
            } else {
                Value::Scalar(it)
            });
        }
        if let Some((scalar, _, count)) = self.m.lanes(ty) {
            let mut lanes = Vec::new();
            for at in 0..count {
                let own = bytes.part(&mut self.m.terms, at * scalar.bytes, scalar.bytes)?;
                lanes.push(self.scalar_of(state, scalar, &own)?);
            }
            return Ok(Value::Lanes(lanes));
        }
        let Some(leaves) = &form.leaves else {
            return Ok(Value::Bytes(bytes));
        };
        // LLVM has each part of it in a register, and so nothing between them.
        let mut whole = Rope::hole(form.shape.size);
        for leaf in leaves {
            let own = bytes.part(&mut self.m.terms, leaf.offset, leaf.bytes())?;
            let own = match leaf.is_any {
                true => own,
                false => self.leaf(state, leaf, &own)?,
            };
            whole.write(&mut self.m.terms, leaf.offset, &own)?;
        }
        Ok(Value::Bytes(whole))
    }

    /// The bytes of a part, as those of its numbers.
    fn leaf(&mut self, state: &mut State, leaf: &Leaf, bytes: &Rope) -> Step<Rope> {
        let mut rope = Rope::new();
        for at in 0..leaf.lanes.unwrap_or(1) {
            let size = leaf.scalar.bytes;
            let own = bytes.part(&mut self.m.terms, at * size, size)?;
            let it = self.scalar_of(state, leaf.scalar, &own)?;
            if leaf.scalar.is_pointer() {
                let provenance = own.provenance(&mut self.m.terms, it);
                rope.push_pointer(&self.m.terms, it, provenance);
            } else {
                self.push(&mut rope, leaf.scalar, it);
            }
        }
        Ok(rope)
    }

    fn scalar_of(&mut self, state: &mut State, scalar: Scalar, bytes: &Rope) -> Step<T> {
        let (it, holes) = bytes.whole(&mut self.m.terms)?;
        if !holes.is_empty() {
            return Err("MIR reads bytes that have no value".into());
        }
        self.mark(state, it);
        match scalar.kind {
            Kind::Bool => {
                let two = self.m.terms.constant(2, 8);
                let is_valid = self.m.terms.less(false, it, two);
                self.given(state, is_valid)?;
                Ok(self.m.terms.extract(it, 0, 1))
            }
            Kind::NonNull => {
                self.given_not_zero(state, it)?;
                Ok(it)
            }
            _ => Ok(it),
        }
    }

    pub fn given_not_zero(&mut self, state: &mut State, it: T) -> Step<()> {
        let zero = self.m.terms.constant(0, self.m.terms.width(it));
        let is_zero = self.m.terms.equal(it, zero);
        self.given_not(state, is_zero)
    }

    fn given_not(&mut self, state: &mut State, it: T) -> Step<()> {
        let fact = self.m.terms.not(it);
        self.given(state, fact)
    }

    /// Goes on from a strict operator, which has a result only where `holds`. Rattle proves for 64 bits that this is always so. With
    /// fewer nothing is taken from that proof: LLVM has to test it, and to trap where it doesn't hold.
    ///
    /// `tests` is how many branches `mir2llvm` writes for that. It only says where they end, so a wrong number fails a goal.
    fn strict(
        &mut self,
        state: &mut State,
        holds: T,
        tests: usize,
        what: &dyn Fn() -> String,
    ) -> Step<()> {
        if self.m.terms.word() == 64 {
            return self.given(state, holds);
        }
        match &mut self.lanes {
            // LLVM tests all lanes at once.
            Some(all) => all.push(Strict {
                holds,
                tests,
                what: what(),
            }),
            None => self.traps_unless(state, holds, tests, what)?,
        }
        Ok(())
    }

    /// Does an operator in each lane of a vector.
    fn each_lane(&mut self, state: &mut State, rvalue: &Rvalue, count: u64) -> Step<Vec<T>> {
        let before = self.lanes.replace(Vec::new());
        let lanes: Step<Vec<T>> = (0..count)
            .map(|lane| self.operator(state, rvalue, Some(lane)))
            .collect();
        let all = std::mem::replace(&mut self.lanes, before);
        let lanes = lanes?;
        let all = all.unwrap_or_default();
        if let Some(first) = all.first() {
            let mut holds = first.holds;
            for it in &all[1..] {
                holds = self.m.terms.and(holds, it.holds);
            }
            self.traps_unless(state, holds, first.tests, &|| first.what.clone())?;
        }
        Ok(lanes)
    }

    /// A value that nothing is known of, as a call gives one. The name is for a counterexample.
    pub fn any_value(&mut self, state: &mut State, ty: Id, name: String) -> Step<Value> {
        let space = self.m.terms.space();
        self.m.values.insert(space, name);
        let start = self.m.terms.zero();
        let size = self.shape(ty)?.size;
        self.decode(state, ty, Rope::slice(space, start, 0, size))
    }

    /// A renewed value at a join or loop header: carries no default pointer provenance
    /// until `join_pointers` or `loop_pointers` explicitly establishes it.
    pub fn any_renewed_value(&mut self, state: &mut State, ty: Id, name: String) -> Step<Value> {
        let space = self.m.terms.space();
        self.m.values.insert(space, name);
        let start = self.m.terms.zero();
        let size = self.shape(ty)?.size;
        self.decode(state, ty, Rope::raw_slice(space, start, 0, size))
    }

    // ---- Operands

    pub fn value(&mut self, state: &State, operand: &Operand) -> Step<(Value, Id)> {
        match *operand {
            Operand::Copy(local) => {
                let ty = *self.types.get(local).ok_or("no such local")?;
                match state.locals.get(local) {
                    Some(Some(it)) => Ok((it.clone(), ty)),
                    // MIR faults there.
                    _ => Err(Stop::Dead),
                }
            }
            Operand::Constant(bits, ty) => {
                let ty = self.resolve(ty)?;
                Ok((self.constant(bits, ty)?, ty))
            }
        }
    }

    fn constant(&mut self, bits: u128, ty: Id) -> Step<Value> {
        let wrong = format!("{bits} isn't a {}", self.m.types.name(ty));
        if let Some(scalar) = self.m.scalar(ty) {
            let bits = self.m.narrow(bits, ty)?;
            let it = self.m.terms.constant(bits, scalar.width());
            return Ok(if scalar.is_pointer() {
                Value::Pointer(it, None)
            } else {
                Value::Scalar(it)
            });
        }
        match self.m.types.get(ty) {
            Type::Unit | Type::MaybeUninit(_) if bits == 0 => {
                let size = self.shape(ty)?.size;
                Ok(Value::Bytes(Rope::hole(size)))
            }
            _ => Err(wrong.into()),
        }
    }

    pub fn operand_bytes(&mut self, state: &State, operand: &Operand) -> Step<(Rope, Id)> {
        let (value, ty) = self.value(state, operand)?;
        Ok((self.encode(ty, &value)?, ty))
    }

    /// An operand that is a number. With a lane it is that one of a vector.
    pub fn one(&mut self, state: &State, operand: &Operand, lane: Option<u64>) -> Step<(T, Id)> {
        let (value, ty) = self.value(state, operand)?;
        match (value, lane) {
            (Value::Scalar(it) | Value::Pointer(it, _), _) => Ok((it, ty)),
            (Value::Lanes(all), Some(lane)) => {
                let (_, own, _) = self.m.lanes(ty).ok_or("a vector of another type")?;
                let it = all.get(lane as usize).ok_or("a vector has fewer lanes")?;
                Ok((*it, own))
            }
            _ => Err(format!("no rule for an operator on a {}", self.m.types.name(ty)).into()),
        }
    }

    pub fn word(&mut self, state: &State, operand: &Operand) -> Step<T> {
        Ok(self.one(state, operand, None)?.0)
    }

    pub fn pointer(&mut self, state: &State, operand: &Operand) -> Step<(T, Option<Provenance>)> {
        let (value, ty) = self.value(state, operand)?;
        match value {
            Value::Pointer(it, provenance) => Ok((it, provenance)),
            _ => Err(format!("expected a pointer, got {}", self.m.types.name(ty)).into()),
        }
    }

    pub fn generic(&mut self, state: &State, generic: &Generic) -> Step<Witness> {
        Ok(match generic {
            Generic::Known(term) => Witness::Known(lookup(&self.environment, *term)?),
            Generic::Table(it) => {
                let (ptr, prov) = self.pointer(state, it)?;
                Witness::Table(ptr, prov, None)
            }
            Generic::TablePart(it, part) => {
                let (ptr, prov) = self.pointer(state, it)?;
                Witness::Table(ptr, prov, Some(*part))
            }
        })
    }

    pub fn known(&self, generics: &[Generic]) -> Step<Vec<Id>> {
        let mut all = Vec::new();
        for it in generics {
            match it {
                Generic::Known(term) => all.push(lookup(&self.environment, *term)?),
                _ => return Err("a table is a generic argument".into()),
            }
        }
        Ok(all)
    }

    // ---- Expressions

    pub fn rvalue(&mut self, state: &mut State, rvalue: &Rvalue) -> Step<Value> {
        Ok(match rvalue {
            Rvalue::Operand(it) => self.value(state, it)?.0,
            Rvalue::Unary(..)
            | Rvalue::Binary(..)
            | Rvalue::MulAdd(..)
            | Rvalue::Cast(..)
            | Rvalue::ChooseBits(..) => Value::Scalar(self.operator(state, rvalue, None)?),
            Rvalue::Construct(ty, variant, operands) => {
                let ty = self.resolve(*ty)?;
                let mut fields = Vec::new();
                for it in operands {
                    fields.push(self.operand_bytes(state, it)?.0);
                }
                self.construct(state, ty, *variant, &fields)?
            }
            Rvalue::Extract(it, variant, index) => {
                let (value, ty) = self.value(state, it)?;
                self.extract(state, &value, ty, *variant, *index)?
            }
            Rvalue::VariantOf(it) => {
                let (bytes, ty) = self.operand_bytes(state, it)?;
                Value::Scalar(self.variant(state, ty, |walk, at, size| {
                    Ok(bytes.part(&mut walk.m.terms, at, size)?)
                })?)
            }
            Rvalue::VariantAt(place) => {
                let place = self.place(state, place)?;
                let space = state.space;
                let mut read = None;
                let it = self.variant(state, place.ty, |walk, at, size| {
                    let pointer = walk.m.terms.plus(place.pointer, at as i64);
                    let (base, offset) = walk.m.terms.split_address(pointer);
                    read = Some((pointer, size));
                    Ok(Rope::slice(space, base, offset, size))
                })?;
                if let Some((pointer, size)) = read {
                    self.touches(state, None, pointer, place.provenance, size)?;
                    // A tag among a struct's valid numbers may be aligned to less than its size.
                    let shape = self.shape(place.ty)?;
                    let is_aligned = shape.align >= size && shape.tag.0.is_multiple_of(size);
                    if !place.is_unaligned && is_aligned && size <= 8 {
                        self.given_aligned(state, pointer, size)?;
                    }
                }
                Value::Scalar(it)
            }
            Rvalue::Load(place) => {
                let place = self.place(state, place)?;
                self.load(state, &place)?
            }
            Rvalue::AddressOf(place) => {
                let place = self.place(state, place)?;
                Value::Pointer(place.pointer, place.provenance)
            }
            Rvalue::SizeOf(ty) => {
                let ty = self.resolve(*ty)?;
                let size = self.shape(ty)?.size;
                Value::Scalar(self.m.terms.number(size)?)
            }
            Rvalue::AlignOf(ty) => {
                let ty = self.resolve(*ty)?;
                let align = self.shape(ty)?.align;
                Value::Scalar(self.m.terms.number(align)?)
            }
            Rvalue::SizeFrom(generic) => Value::Scalar(self.measure(state, generic, true)?),
            Rvalue::AlignFrom(generic) => Value::Scalar(self.measure(state, generic, false)?),
            Rvalue::ConstValue(term) => {
                let number = lookup(&self.environment, *term)?;
                let number = self.m.types.number(number)?;
                Value::Scalar(self.m.terms.number(number)?)
            }
            Rvalue::IsSame(a, b) => {
                self.m.compares_tables = true;
                let mut numbers = Vec::new();
                for it in [a, b] {
                    let (table, prov) = match self.generic(state, it)? {
                        Witness::Known(witness) => {
                            let table = self.table(witness)?;
                            let prov = Some(Provenance::new(&mut self.m.terms, table));
                            (table, prov)
                        }
                        Witness::Table(it, prov, None) => (it, prov),
                        Witness::Table(..) => return Err("`is_same` on a table's part".into()),
                    };
                    numbers.push(self.table_field(state, table, prov, 0, 4)?);
                }
                Value::Scalar(self.m.terms.equal(numbers[0], numbers[1]))
            }
            Rvalue::TablePointer(term) => {
                let witness = lookup(&self.environment, *term)?;
                let it = self.table(witness)?;
                let prov = Some(Provenance::new(&mut self.m.terms, it));
                Value::Pointer(it, prov)
            }
            Rvalue::StaticPointer(path) => {
                let it = self.statics(state, path)?.0;
                let prov = Some(Provenance::new(&mut self.m.terms, it));
                Value::Pointer(it, prov)
            }
            Rvalue::ThreadLocalPointer(path) => {
                let item = self.m.types.program.thread_locals.get(path);
                let item = item.ok_or_else(|| format!("no thread local {path}"))?;
                let mut environment = Vec::new();
                self.m.types.add_terms(&item.terms, &mut environment, 0);
                let ty = self.m.types.resolve(item.ty, &environment)?;
                let shape = self.shape(ty)?;
                let it = self.symbol(Symbol::ThreadLocal(path.clone()));
                self.given_aligned(state, it, shape.align)?;
                let prov = Some(Provenance::new(&mut self.m.terms, it));
                Value::Pointer(it, prov)
            }
            Rvalue::FunctionPointer(_) | Rvalue::Intrinsic(..) => {
                return Err("an expression that is a statement".into());
            }
        })
    }

    fn table(&mut self, witness: Id) -> Step<T> {
        Ok(self.symbol(Symbol::Table(witness)))
    }

    /// The number at an offset of a table, which never changes.
    pub fn table_field(
        &mut self,
        state: &mut State,
        table: T,
        provenance: Option<Provenance>,
        at: i64,
        size: u64,
    ) -> Step<T> {
        let space = self.m.tables_space();
        let word = self.m.llvm.target.pointer_bytes();
        self.touches(state, Some(space), table, provenance, 3 * word)?;
        self.given_aligned(state, table, word)?;
        let (base, offset) = self.m.terms.split_address(table);
        let it = self.m.terms.load(space, base, offset + at, size);
        self.mark(state, it);
        Ok(it)
    }

    fn measure(&mut self, state: &mut State, generic: &Generic, is_size: bool) -> Step<T> {
        Ok(match self.generic(state, generic)? {
            Witness::Known(ty) => {
                let shape = self.shape(ty)?;
                let it = if is_size { shape.size } else { shape.align };
                self.m.terms.number(it)?
            }
            // A witness's first part is its own type.
            Witness::Table(it, prov, Some(0)) => {
                let word = self.m.llvm.target.pointer_bytes();
                let at = if is_size { word } else { 2 * word };
                self.table_field(state, it, prov, at as i64, word)?
            }
            Witness::Table(..) => return Err("the size of another part of a table".into()),
        })
    }

    /// The address of a static, which always has its memory, and its type.
    pub fn statics(&mut self, state: &mut State, path: &str) -> Step<(T, Id)> {
        let (ty, shape) = self.m.static_type(path)?;
        let it = self.symbol(Symbol::Static(path.into()));
        self.given_aligned(state, it, shape.align)?;
        Ok((it, ty))
    }

    pub fn load(&mut self, state: &mut State, place: &Address) -> Step<Value> {
        let shape = self.shape(place.ty)?;
        self.accesses(state, place, &shape)?;
        let (base, offset) = self.m.terms.split_address(place.pointer);
        let bytes = Rope::slice(state.space, base, offset, shape.size);
        self.decode(state, place.ty, bytes)
    }

    /// What MIR asks of a place that it reads or writes.
    pub fn accesses(&mut self, state: &mut State, place: &Address, shape: &Shape) -> Step<()> {
        if !place.is_unaligned {
            self.given_aligned(state, place.pointer, shape.align)?;
        }
        self.touches(state, None, place.pointer, place.provenance, shape.size)
    }

    /// Loads a constant of a known witness.
    pub fn read_constant(
        &mut self,
        state: &mut State,
        witness: Id,
        trait_name: &str,
        index: usize,
    ) -> Step<Value> {
        match self.m.types.constant(witness, trait_name, index)? {
            Held::Number(it) => Ok(Value::Scalar(self.m.terms.number(it)?)),
            Held::Static(path) => {
                let (pointer, ty) = self.statics(state, &path)?;
                let provenance = Some(Provenance::new(&mut self.m.terms, pointer));
                let place = Address {
                    pointer,
                    provenance,
                    ty,
                    is_unaligned: false,
                };
                self.load(state, &place)
            }
        }
    }

    // ---- Structs, enums, arrays and vectors

    /// A field's type and where it is.
    pub fn field(&mut self, ty: Id, variant: usize, index: usize) -> Step<(Id, u64)> {
        let wrong = || Stop::Refused(format!("no field {variant}.{index}"));
        match self.m.types.get(ty).clone() {
            Type::Array(element, count) | Type::Simd(element, count) if variant == 0 => {
                if index as u64 >= count {
                    return Err(wrong());
                }
                Ok((element, self.shape(element)?.size * index as u64))
            }
            Type::Named(path, arguments) => {
                let variants = self.m.types.variants(&path, &arguments)?;
                let shape = self.shape(ty)?;
                let own = variants.get(variant).and_then(|it| it.get(index));
                let at = shape.offsets.get(variant).and_then(|it| it.get(index));
                Ok((*own.ok_or_else(wrong)?, *at.ok_or_else(wrong)?))
            }
            _ => Err(wrong()),
        }
    }

    pub fn construct(
        &mut self,
        state: &mut State,
        ty: Id,
        variant: usize,
        fields: &[Rope],
    ) -> Step<Value> {
        let shape = self.shape(ty)?;
        let mut whole = Rope::hole(shape.size);
        for (index, field) in fields.iter().enumerate() {
            let (own, at) = self.field(ty, variant, index)?;
            if !self.shape(own)?.inhabited {
                return Err(Stop::Dead);
            }
            whole.write(&mut self.m.terms, at, field)?;
        }
        if let Some(own) = shape.tags.get(variant) {
            match own {
                Some(tag) => {
                    let (at, size) = shape.tag;
                    let tag = self.m.terms.constant(*tag, 8 * size as u32);
                    let tag = Rope::term(&self.m.terms, tag);
                    whole.write(&mut self.m.terms, at, &tag)?;
                }
                None if shape.untagged == Some(variant) => {}
                None => return Err(format!("variant {variant} has no tag").into()),
            }
        }
        if self.m.terms.word() == 32 && shape.valid.is_some() {
            self.guard_valid(state, ty, &whole)?;
        }
        if self.m.scalar(ty).is_some() || self.m.lanes(ty).is_some() {
            return self.decode(state, ty, whole);
        }
        Ok(Value::Bytes(whole))
    }

    pub fn extract(
        &mut self,
        state: &mut State,
        value: &Value,
        ty: Id,
        variant: usize,
        index: usize,
    ) -> Step<Value> {
        if let Value::Lanes(lanes) = value {
            let it = lanes.get(index).ok_or("a vector has fewer lanes")?;
            return Ok(Value::Scalar(*it));
        }
        let (field, at) = self.field(ty, variant, index)?;
        let whole = self.encode(ty, value)?;
        // MIR faults if it is another variant.
        if self.shape(ty)?.tagged().next().is_some() {
            let own = self.variant(state, ty, |walk, at, size| {
                Ok(whole.part(&mut walk.m.terms, at, size)?)
            })?;
            let variant = self.m.terms.constant(variant as u128, 32);
            let is_it = self.m.terms.equal(own, variant);
            self.given(state, is_it)?;
        }
        let size = self.shape(field)?.size;
        let bytes = whole.part(&mut self.m.terms, at, size)?;
        self.decode(state, field, bytes)
    }

    /// The number of the variant whose tag `read` gives.
    fn variant(
        &mut self,
        state: &mut State,
        ty: Id,
        read: impl FnOnce(&mut Self, u64, u64) -> Step<Rope>,
    ) -> Step<T> {
        let shape = self.shape(ty)?;
        if !shape.inhabited {
            return Err(Stop::Dead);
        }
        let mut tagged: Vec<(usize, u128)> = shape.tagged().collect();
        if tagged.is_empty() {
            let only = shape.untagged.ok_or("a type without variants")?;
            return Ok(self.m.terms.constant(only as u128, 32));
        }
        let (at, size) = shape.tag;
        let bytes = read(self, at, size)?;
        let (tag, holes) = bytes.whole(&mut self.m.terms)?;
        if !holes.is_empty() {
            return Err("MIR reads a tag that has no value".into());
        }
        self.mark(state, tag);
        let width = self.m.terms.width(tag);
        if shape.untagged.is_none() {
            // Any other tag is none of a value.
            tagged.sort_by_key(|it| it.1);
            let (least, most) = (tagged[0].1, tagged[tagged.len() - 1].1);
            let first = self.m.terms.constant(least, width);
            let distance = self.m.terms.sub(tag, first);
            let end = most - least + 1;
            if end < 1 << width {
                let end = self.m.terms.constant(end, width);
                let is_inside = self.m.terms.less(false, distance, end);
                self.given(state, is_inside)?;
            }
            if most - least + 1 != tagged.len() as u128 {
                let mut any = self.m.terms.bit(false);
                for &(_, it) in &tagged {
                    let it = self.m.terms.constant(it, width);
                    let is_it = self.m.terms.equal(tag, it);
                    any = self.m.terms.or(any, is_it);
                }
                self.given(state, any)?;
            }
            // Mostly the numbers go up with the variants.
            let up = |(at, it): (usize, &(usize, u128))| {
                it.0 == tagged[0].0 + at && it.1 == least + at as u128
            };
            if tagged.iter().enumerate().all(up) {
                let number = match width {
                    ..=32 => self.m.terms.zero_extend(distance, 32),
                    _ => self.m.terms.extract(distance, 0, 32),
                };
                let first = self.m.terms.constant(tagged[0].0 as u128, 32);
                return Ok(self.m.terms.add(number, first));
            }
        }
        let last = shape.untagged.unwrap_or(tagged[tagged.len() - 1].0);
        let mut found = self.m.terms.constant(last as u128, 32);
        for &(variant, own) in tagged.iter().rev() {
            let own = self.m.terms.constant(own, width);
            let is_it = self.m.terms.equal(tag, own);
            let variant = self.m.terms.constant(variant as u128, 32);
            found = self.m.terms.pick(is_it, variant, found);
        }
        Ok(found)
    }

    // ---- Places

    pub fn place(&mut self, state: &mut State, place: &Place) -> Step<Address> {
        let (pointer, provenance) = self.pointer(state, &place.pointer)?;
        let mut at = Address {
            pointer,
            provenance,
            ty: self.resolve(place.ty)?,
            is_unaligned: false,
        };
        for projection in &place.projections {
            match projection {
                Projection::Unaligned => at.is_unaligned = true,
                Projection::Field(variant, index) => {
                    let (field, more) = self.field(at.ty, *variant, *index)?;
                    at.pointer = self.m.terms.plus(at.pointer, more as i64);
                    at.ty = field;
                }
                Projection::Further(count) => {
                    let count = self.word(state, count)?;
                    self.moves(&mut at, count)?;
                }
                Projection::Element(index) => {
                    let index = self.word(state, index)?;
                    let (Type::Array(element, count) | Type::Simd(element, count)) =
                        *self.m.types.get(at.ty)
                    else {
                        return Err("an element of no array".into());
                    };
                    let count = self.m.terms.number(count)?;
                    let is_inside = self.m.terms.less(false, index, count);
                    self.given(state, is_inside)?;
                    at.ty = element;
                    self.moves(&mut at, index)?;
                }
            }
        }
        Ok(at)
    }

    fn moves(&mut self, at: &mut Address, count: T) -> Step<()> {
        let size = self.shape(at.ty)?.size;
        let more = self.m.terms.times(count, size.into());
        at.pointer = self.m.terms.add(at.pointer, more);
        Ok(())
    }

    // ---- Operators

    /// An operator on numbers, or on one lane of vectors.
    pub fn operator(&mut self, state: &mut State, rvalue: &Rvalue, lane: Option<u64>) -> Step<T> {
        match rvalue {
            Rvalue::Operand(it) => Ok(self.one(state, it, lane)?.0),
            Rvalue::Unary(op, ty, it) => {
                let ty = self.resolve(*ty)?;
                let scalar = self.scalar(ty)?;
                let a = self.one(state, it, lane)?.0;
                self.unary(state, *op, scalar, a)
            }
            Rvalue::Binary(op, ty, a, b) => {
                let ty = self.resolve(*ty)?;
                let left = self.scalar(ty)?;
                let a = self.one(state, a, lane)?.0;
                let (b, right) = self.one(state, b, lane)?;
                let right = self.scalar(right)?;
                self.binary(state, *op, left, right, a, b)
            }
            Rvalue::MulAdd(ty, operands) => {
                let ty = self.resolve(*ty)?;
                let scalar = self.scalar(ty)?;
                if !scalar.is_float() {
                    return Err("`mul_add` on an integer".into());
                }
                let mut all = Vec::new();
                for it in operands {
                    all.push(self.one(state, it, lane)?.0);
                }
                Ok(self.m.terms.float(Float::MulAdd, all, scalar.width()))
            }
            Rvalue::Cast(cast, from, to, it) => {
                let (from, to) = (self.resolve(*from)?, self.resolve(*to)?);
                let (from, to) = (self.scalar(from)?, self.scalar(to)?);
                let a = self.one(state, it, lane)?.0;
                self.mir_cast(state, *cast, from, to, a)
            }
            // MIR lets any NaN take the place of the one without bits, and so the one that is there.
            Rvalue::ChooseBits(_, it) => Ok(self.one(state, it, lane)?.0),
            _ => Err("no rule for an operator in each lane".into()),
        }
    }

    fn nan(&mut self, width: u32) -> T {
        let bits = if width == 32 {
            0x7FC0_0000
        } else {
            0x7FF8 << 48
        };
        self.m.terms.constant(bits, width)
    }

    fn unary(&mut self, state: &mut State, op: Unary, scalar: Scalar, a: T) -> Step<T> {
        let width = scalar.width();
        let is_signed = scalar.is_signed();
        let zero = self.m.terms.constant(0, width);
        let refused = || Err(format!("no rule for `{op:?}` on a {scalar:?}").into());
        Ok(match (scalar.kind, op) {
            (Kind::Bool | Kind::Unsigned | Kind::Signed, Unary::Not) => self.m.terms.not(a),
            (Kind::Signed, Unary::Neg) => {
                let overflows = self.m.terms.overflows(Arithmetic::Sub, true, zero, a);
                let fits = self.m.terms.not(overflows);
                self.strict(state, fits, 1, &|| format!("`{op:?}`"))?;
                self.m.terms.sub(zero, a)
            }
            (Kind::Signed, Unary::Abs(mode)) => {
                let (least, last) = self.m.terms.ends(true, width);
                let is_least = self.m.terms.equal(a, least);
                match mode {
                    Mode::Strict => {
                        let fits = self.m.terms.not(is_least);
                        self.strict(state, fits, 1, &|| format!("`{op:?}`"))?;
                        self.m.terms.absolute(a)
                    }
                    Mode::Wrapping => self.m.terms.absolute(a),
                    Mode::Saturating => {
                        let it = self.m.terms.absolute(a);
                        self.m.terms.pick(is_least, last, it)
                    }
                    Mode::AnyNan => return refused(),
                }
            }
            (Kind::Unsigned | Kind::Signed, Unary::LeadingZeros) => {
                self.m.terms.count(Count::Leading, a)
            }
            (Kind::Unsigned | Kind::Signed, Unary::TrailingZeros) => {
                self.m.terms.count(Count::Trailing, a)
            }
            (Kind::Unsigned | Kind::Signed, Unary::CountOnes) => self.m.terms.count(Count::Ones, a),
            (Kind::Unsigned | Kind::Signed, Unary::SwapBytes) => self.m.terms.swap_bytes(a),
            (Kind::Unsigned | Kind::Signed, Unary::ReverseBits) => self.m.terms.reverse_bits(a),
            (Kind::Float(_), Unary::Neg) => {
                let sign = self.m.terms.constant(1 << (width - 1), width);
                self.m.terms.binary(Op::Xor, a, sign)
            }
            (Kind::Float(_), Unary::Abs(Mode::Strict)) => {
                let rest = self.m.terms.constant(mask(width - 1), width);
                self.m.terms.and(a, rest)
            }
            (Kind::Float(_), Unary::IsNan) => self.m.terms.float(Float::IsNan, vec![a], 1),
            (Kind::Float(_), Unary::Canonical) => {
                let is_nan = self.m.terms.float(Float::IsNan, vec![a], 1);
                let nan = self.nan(width);
                self.m.terms.pick(is_nan, nan, a)
            }
            (Kind::Float(_), Unary::Sqrt) => self.m.terms.float(Float::Sqrt, vec![a], width),
            (Kind::Float(format), Unary::ToWhole(Rounding::TiesAway))
                if self.m.llvm.target == crate::llvm::Target::Wasm32 =>
            {
                // wasm32 has truncation but no round-away instruction. Check the
                // decomposition into float operations, under the usual assumption
                // about their results. The fractional part is exact. For infinity
                // and NaN the ordered comparison is false, and -0 keeps its sign.
                let (half, one) = match format {
                    Format::F32 => (u128::from(0.5f32.to_bits()), u128::from(1f32.to_bits())),
                    Format::F64 => (u128::from(0.5f64.to_bits()), u128::from(1f64.to_bits())),
                };
                let terms = &mut self.m.terms;
                let whole = terms.intern(Node::Unknown("to zero", vec![a]), width);
                let fraction = terms.float(Float::Sub, vec![a, whole], width);
                let magnitude = terms.constant(mask(width - 1), width);
                let fraction = terms.and(fraction, magnitude);
                let half = terms.constant(half, width);
                let away = terms.float(Float::LessOrEqual, vec![half, fraction], 1);
                let one = terms.constant(one, width);
                let unit = terms.copy_sign(one, a);
                let next = terms.float(Float::Add, vec![whole, unit], width);
                terms.pick(away, next, whole)
            }
            (Kind::Float(_), Unary::ToWhole(way)) => {
                let what = match way {
                    Rounding::TowardZero => "to zero",
                    Rounding::TowardNegative => "down",
                    Rounding::TowardPositive => "up",
                    Rounding::TiesAway => "ties away",
                    Rounding::TiesEven => "ties even",
                };
                self.m.terms.intern(Node::Unknown(what, vec![a]), width)
            }
            _ if is_signed => return refused(),
            _ => return refused(),
        })
    }

    fn mir_compare(&mut self, op: Binary, scalar: Scalar, a: T, b: T) -> Option<T> {
        let is_signed = scalar.is_signed();
        let is_float = scalar.is_float();
        let terms = &mut self.m.terms;
        Some(match op {
            Binary::Eq | Binary::Ne => {
                let same = match is_float {
                    true => terms.float(Float::Equal, vec![a, b], 1),
                    false => terms.equal(a, b),
                };
                if op == Binary::Eq {
                    same
                } else {
                    terms.not(same)
                }
            }
            Binary::Lt | Binary::Gt => {
                let (a, b) = if op == Binary::Lt { (a, b) } else { (b, a) };
                match is_float {
                    true => terms.float(Float::Less, vec![a, b], 1),
                    false => terms.less(is_signed, a, b),
                }
            }
            Binary::Le | Binary::Ge => {
                let (a, b) = if op == Binary::Le { (a, b) } else { (b, a) };
                match is_float {
                    true => terms.float(Float::LessOrEqual, vec![a, b], 1),
                    false => terms.at_most(is_signed, a, b),
                }
            }
            _ => return None,
        })
    }

    pub fn binary(
        &mut self,
        state: &mut State,
        op: Binary,
        left: Scalar,
        right: Scalar,
        a: T,
        b: T,
    ) -> Step<T> {
        if let Some(it) = self.mir_compare(op, left, a, b) {
            return Ok(it);
        }
        match (left.kind, op) {
            (Kind::Float(_), _) => self.mir_float_binary(op, left, a, b),
            (Kind::Bool | Kind::Unsigned | Kind::Signed, Binary::BitAnd) => {
                Ok(self.m.terms.and(a, b))
            }
            (Kind::Bool | Kind::Unsigned | Kind::Signed, Binary::BitOr) => {
                Ok(self.m.terms.or(a, b))
            }
            (Kind::Bool | Kind::Unsigned | Kind::Signed, Binary::BitXor) => {
                Ok(self.m.terms.binary(Op::Xor, a, b))
            }
            (Kind::Bool | Kind::Unsigned | Kind::Signed, Binary::BitNand) => {
                let both = self.m.terms.and(a, b);
                Ok(self.m.terms.not(both))
            }
            (Kind::Unsigned | Kind::Signed | Kind::Pointer | Kind::NonNull, Binary::ThreeWay) => {
                if matches!(left.kind, Kind::Pointer | Kind::NonNull) {
                    self.pointer_cast(state, LlvmCast::PtrToAddr, a)?;
                    self.pointer_cast(state, LlvmCast::PtrToAddr, b)?;
                }
                Ok(self.m.terms.three_way(left.is_signed(), a, b))
            }
            (Kind::Unsigned | Kind::Signed, _) => {
                self.mir_integer_binary(state, op, left, right, a, b)
            }
            _ => Err(format!("no rule for `{op:?}` on a {left:?}").into()),
        }
    }

    fn mir_integer_binary(
        &mut self,
        state: &mut State,
        op: Binary,
        left: Scalar,
        right: Scalar,
        a: T,
        b: T,
    ) -> Step<T> {
        let (width, is_signed) = (left.width(), left.is_signed());
        let refused = || Err(format!("no rule for `{op:?}` on a {left:?}").into());
        let arithmetic = match op {
            Binary::Add(mode) => Some((Arithmetic::Add, mode)),
            Binary::Sub(mode) => Some((Arithmetic::Sub, mode)),
            Binary::Mul(mode) => Some((Arithmetic::Mul, mode)),
            _ => None,
        };
        if let Some((how, mode)) = arithmetic {
            match mode {
                Mode::Strict => {
                    let overflows = self.m.terms.overflows(how, is_signed, a, b);
                    let fits = self.m.terms.not(overflows);
                    self.strict(state, fits, 1, &|| format!("`{op:?}`"))?;
                }
                Mode::Wrapping => {}
                Mode::Saturating => return Ok(self.m.terms.saturating(how, is_signed, a, b)),
                Mode::AnyNan => return refused(),
            }
            return Ok(match how {
                Arithmetic::Add => self.m.terms.add(a, b),
                Arithmetic::Sub => self.m.terms.sub(a, b),
                Arithmetic::Mul => self.m.terms.binary(Op::Mul, a, b),
            });
        }
        Ok(match op {
            Binary::Div(mode) | Binary::Rem(mode) => {
                let is_rem = matches!(op, Binary::Rem(_));
                let zero = self.m.terms.constant(0, width);
                let is_zero = self.m.terms.equal(b, zero);
                let mut holds = self.m.terms.not(is_zero);
                let mut tests = 1;
                if mode == Mode::Strict && is_signed {
                    let fits = self.m.terms.quotient_fits(a, b);
                    holds = self.m.terms.and(holds, fits);
                    tests = 2;
                }
                // `mir2llvm` tests it in each mode.
                self.strict(state, holds, tests, &|| format!("`{op:?}`"))?;
                let how = match (is_rem, is_signed) {
                    (false, false) => Op::UDiv,
                    (false, true) => Op::SDiv,
                    (true, false) => Op::URem,
                    (true, true) => Op::SRem,
                };
                match mode {
                    Mode::AnyNan => return refused(),
                    _ if !is_signed || mode == Mode::Strict => self.m.terms.binary(how, a, b),
                    // Only a quotient by -1 can be out of range, and that is the opposite.
                    _ => {
                        let zero = self.m.terms.constant(0, width);
                        let one = self.m.terms.constant(1, width);
                        let last = self.m.terms.constant(mask(width), width);
                        let is_last = self.m.terms.equal(b, last);
                        let safe = self.m.terms.pick(is_last, one, b);
                        let it = self.m.terms.binary(how, a, safe);
                        if is_rem {
                            return Ok(it);
                        }
                        let mut opposite = self.m.terms.sub(zero, a);
                        if mode == Mode::Saturating {
                            let (least, most) = self.m.terms.ends(true, width);
                            let is_least = self.m.terms.equal(a, least);
                            opposite = self.m.terms.pick(is_least, most, opposite);
                        }
                        self.m.terms.pick(is_last, opposite, it)
                    }
                }
            }
            Binary::BitDeposit | Binary::BitExtract => {
                let deposit = op == Binary::BitDeposit;
                match width == 128 && self.m.llvm.effective_features.contains("bmi2") {
                    true => self.m.terms.move_halves(a, b, deposit),
                    false => self.m.terms.move_bits(a, b, deposit),
                }
            }
            Binary::CarrylessMul => self.m.terms.carryless(a, b)[0],
            Binary::Min | Binary::Max => self.m.terms.better(op == Binary::Min, is_signed, a, b),
            Binary::Shl(mode) | Binary::Shr(mode) => {
                let amount = self.amount(right, width, b);
                match mode {
                    Mode::Strict => {
                        let end = self.m.terms.constant(width.into(), self.m.terms.width(b));
                        let is_inside = self.m.terms.less(false, b, end);
                        // It is the same number at the other width, so this says no more.
                        let end = self.m.terms.constant(width.into(), width);
                        let is_same = self.m.terms.less(false, amount, end);
                        let holds = self.m.terms.and(is_inside, is_same);
                        // `mir2llvm` tests a wider amount before it cuts that, and once more after.
                        let tests = 1 + usize::from(right.width() > width);
                        self.strict(state, holds, tests, &|| format!("`{op:?}`"))?;
                        self.shift(op, is_signed, a, amount)
                    }
                    Mode::Wrapping => {
                        let last = self.m.terms.constant((width - 1).into(), width);
                        let amount = self.m.terms.and(amount, last);
                        self.shift(op, is_signed, a, amount)
                    }
                    _ => return refused(),
                }
            }
            Binary::RotateLeft | Binary::RotateRight => {
                let amount = self.amount(right, width, b);
                self.m.terms.funnel(op == Binary::RotateLeft, a, a, amount)
            }
            _ => return refused(),
        })
    }

    fn shift(&mut self, op: Binary, is_signed: bool, a: T, amount: T) -> T {
        let how = match (op, is_signed) {
            (Binary::Shl(_), _) => Op::Shl,
            (_, true) => Op::AShr,
            (_, false) => Op::LShr,
        };
        self.m.terms.binary(how, a, amount)
    }

    /// An amount at the width of what is shifted. That is a power of two, so the low bits are the number modulo it.
    pub fn amount(&mut self, own: Scalar, width: u32, it: T) -> T {
        self.resize(it, own.is_signed(), width)
    }

    pub fn resize(&mut self, it: T, is_signed: bool, width: u32) -> T {
        match (self.m.terms.width(it), is_signed) {
            (own, _) if own >= width => self.m.terms.extract(it, 0, width),
            (_, true) => self.m.terms.sign_extend(it, width),
            (_, false) => self.m.terms.zero_extend(it, width),
        }
    }

    fn mir_float_binary(&mut self, op: Binary, scalar: Scalar, a: T, b: T) -> Step<T> {
        let how = match op {
            Binary::Add(Mode::Strict | Mode::AnyNan) => Float::Add,
            Binary::Sub(Mode::Strict | Mode::AnyNan) => Float::Sub,
            Binary::Mul(Mode::Strict | Mode::AnyNan) => Float::Mul,
            Binary::Div(Mode::Strict | Mode::AnyNan) => Float::Div,
            Binary::Rem(Mode::Strict | Mode::AnyNan) => Float::Rem,
            // The first of two that are equal, and a number before a NaN.
            Binary::Min | Binary::Max => {
                let is_nan = self.m.terms.float(Float::IsNan, vec![a], 1);
                let pair = if op == Binary::Min {
                    vec![b, a]
                } else {
                    vec![a, b]
                };
                let is_better = self.m.terms.float(Float::Less, pair, 1);
                let takes_second = self.m.terms.or(is_nan, is_better);
                return Ok(self.m.terms.pick(takes_second, b, a));
            }
            // A NaN wins, and -0 is below +0. Rattle leaves the bits of that NaN open, and `mir2llvm` always gives the canonical
            // one, so this asks for that.
            Binary::Minimum | Binary::Maximum => {
                let a_nan = self.m.terms.float(Float::IsNan, vec![a], 1);
                let b_nan = self.m.terms.float(Float::IsNan, vec![b], 1);
                let is_nan = self.m.terms.or(a_nan, b_nan);
                let equal = self.m.terms.float(Float::Equal, vec![a, b], 1);
                let a_sign = self.m.terms.extract(a, scalar.width() - 1, 1);
                let tie = if op == Binary::Minimum {
                    a_sign
                } else {
                    self.m.terms.not(a_sign)
                };
                let pair = if op == Binary::Minimum {
                    vec![a, b]
                } else {
                    vec![b, a]
                };
                let ordered = self.m.terms.float(Float::Less, pair, 1);
                let tie = self.m.terms.and(equal, tie);
                let takes_a = self.m.terms.or(ordered, tie);
                let finite = self.m.terms.pick(takes_a, a, b);
                let nan = self.nan(scalar.width());
                return Ok(self.m.terms.pick(is_nan, nan, finite));
            }
            Binary::CopySign => return Ok(self.m.terms.copy_sign(a, b)),
            _ => return Err(format!("no rule for `{op:?}` on a float").into()),
        };
        Ok(self.m.terms.float(how, vec![a, b], scalar.width()))
    }

    fn mir_cast(
        &mut self,
        state: &mut State,
        cast: Cast,
        from: Scalar,
        to: Scalar,
        a: T,
    ) -> Step<T> {
        let (own, width) = (from.width(), to.width());
        let is_integer = |it: Scalar| matches!(it.kind, Kind::Unsigned | Kind::Signed);
        Ok(match cast {
            Cast::Exact | Cast::Truncating if from.kind == Kind::Bool && is_integer(to) => {
                self.m.terms.zero_extend(a, width)
            }
            Cast::Truncating if is_integer(from) && is_integer(to) => {
                self.resize(a, from.is_signed(), width)
            }
            Cast::Exact if is_integer(from) && is_integer(to) => {
                let sign = self.m.terms.extract(a, own - 1, 1);
                // The number has to be one of both types.
                let mut holds = self.m.terms.bit(true);
                let mut fits = |walk: &mut Self, is_signed: bool| {
                    let it = walk.m.terms.fits(a, is_signed, width);
                    holds = walk.m.terms.and(holds, it);
                };
                // `mir2llvm` tests whether it is the same back at its own type, and mostly also a sign.
                let mut tests = 1;
                match (from.is_signed(), to.is_signed()) {
                    (false, false) if own > width => fits(self, false),
                    (true, true) if own > width => fits(self, true),
                    (true, false) => {
                        if own > width {
                            fits(self, false);
                        }
                        let is_positive = self.m.terms.not(sign);
                        holds = self.m.terms.and(holds, is_positive);
                        tests = 2;
                    }
                    (false, true) if own >= width => {
                        if own > width {
                            fits(self, true);
                            fits(self, false);
                        }
                        let top = self.m.terms.extract(a, width - 1, 1);
                        let is_positive = self.m.terms.not(top);
                        holds = self.m.terms.and(holds, is_positive);
                        tests = 2;
                    }
                    _ => {}
                }
                self.strict(state, holds, tests, &|| {
                    format!("the cast `{cast:?}` from {from:?} to {to:?}")
                })?;
                self.resize(a, from.is_signed(), width)
            }
            Cast::Exact | Cast::Truncating if from.is_float() && is_integer(to) => {
                let op = match to.is_signed() {
                    true => Float::ToSigned,
                    false => Float::ToUnsigned,
                };
                let fits = self.m.terms.fits_float(a, to.is_signed(), width);
                self.strict(state, fits, 2, &|| {
                    format!("the cast `{cast:?}` from {from:?} to {to:?}")
                })?;
                self.m.terms.float(op, vec![a], width)
            }
            Cast::Saturating if is_integer(from) && is_integer(to) => self.clamp(from, to, a),
            Cast::Saturating if from.is_float() && is_integer(to) => {
                let what = if to.is_signed() {
                    "to signed"
                } else {
                    "to unsigned"
                };
                self.m.terms.intern(Node::Unknown(what, vec![a]), width)
            }
            Cast::Exact | Cast::Rounding if is_integer(from) && to.is_float() => {
                let op = if from.is_signed() {
                    Float::OfSigned
                } else {
                    Float::OfUnsigned
                };
                self.m.terms.float(op, vec![a], width)
            }
            Cast::Exact | Cast::Rounding if from.is_float() && to.is_float() => {
                match own == width {
                    true => a,
                    false => self.m.terms.float(Float::Convert, vec![a], width),
                }
            }
            Cast::Bits if own == width && from.is_float() != to.is_float() => a,
            _ => {
                return Err(
                    format!("no rule for the cast `{cast:?}` from {from:?} to {to:?}").into(),
                );
            }
        })
    }

    /// The nearest number that the other type has.
    fn clamp(&mut self, from: Scalar, to: Scalar, a: T) -> T {
        let (own, width) = (from.width(), to.width());
        let ends = |it: Scalar| match it.is_signed() {
            true => (-(1i128 << (it.width().min(127) - 1)), mask(it.width()) >> 1),
            false => (0, mask(it.width())),
        };
        let ((first, last), (to_first, to_last)) = (ends(from), ends(to));
        let mut it = a;
        if last > to_last {
            let last = self.m.terms.constant(to_last, own);
            it = self.m.terms.better(true, from.is_signed(), it, last);
        }
        if first < to_first {
            let first = self.m.terms.constant(to_first as u128, own);
            it = self.m.terms.better(false, from.is_signed(), it, first);
        }
        self.resize(it, from.is_signed(), width)
    }

    // ---- Vectors

    pub fn vector(&mut self, state: &mut State, vector: &Vector, ty: Id) -> Step<Value> {
        let lanes = |walk: &mut Self, state: &State, it: &Operand| -> Step<Vec<T>> {
            match walk.value(state, it)?.0 {
                Value::Lanes(it) => Ok(it),
                _ => Err("an operand isn't a vector".into()),
            }
        };
        let own = self.m.lanes(ty);
        let count = own.map(|it| it.2);
        let vector_only = || Stop::Refused("a vector operation's result isn't a vector".into());
        Ok(match vector {
            Vector::EachLane(rvalue) => {
                Value::Lanes(self.each_lane(state, rvalue, count.ok_or_else(vector_only)?)?)
            }
            Vector::AllOnesIf(rvalue) => {
                let (scalar, _, count) = own.ok_or_else(vector_only)?;
                let mut all = Vec::new();
                for it in self.each_lane(state, rvalue, count)? {
                    all.push(self.m.terms.sign_extend(it, scalar.width()));
                }
                Value::Lanes(all)
            }
            Vector::FromArray(it) => {
                let (bytes, _) = self.operand_bytes(state, it)?;
                self.decode(state, ty, bytes)?
            }
            Vector::ToArray(it) => {
                let (bytes, _) = self.operand_bytes(state, it)?;
                Value::Bytes(bytes)
            }
            Vector::ToBitmask(it) => {
                let mut bits = Vec::new();
                for lane in lanes(self, state, it)? {
                    let last = self.m.terms.width(lane) - 1;
                    bits.push(self.m.terms.extract(lane, last, 1));
                }
                let bits = self.m.terms.concat(&bits);
                Value::Scalar(self.m.terms.zero_extend(bits, 64))
            }
            Vector::Select(mask, chosen, a, b) => {
                let (a, b) = (lanes(self, state, a)?, lanes(self, state, b)?);
                let mut flags = Vec::new();
                match mask {
                    Mask::TopBits => {
                        for lane in lanes(self, state, chosen)? {
                            let last = self.m.terms.width(lane) - 1;
                            flags.push(self.m.terms.extract(lane, last, 1));
                        }
                    }
                    Mask::SetBits => {
                        let bits = self.word(state, chosen)?;
                        for lane in 0..a.len() as u32 {
                            flags.push(self.m.terms.extract(bits, lane, 1));
                        }
                    }
                }
                let each = flags.into_iter().zip(a).zip(b);
                Value::Lanes(
                    each.map(|((it, a), b)| self.m.terms.pick(it, a, b))
                        .collect(),
                )
            }
            Vector::Fold(op, start, it) => {
                let (_, ty) = self.value(state, it)?;
                let (scalar, ..) = self.m.lanes(ty).ok_or("folding no vector")?;
                let mut found = self.word(state, start)?;
                for lane in lanes(self, state, it)? {
                    found = self.binary(state, *op, scalar, scalar, found, lane)?;
                }
                Value::Scalar(found)
            }
            Vector::Shuffle(a, b, indices) => {
                let mut all = lanes(self, state, a)?;
                all.extend(lanes(self, state, b)?);
                let picked: Option<Vec<T>> =
                    indices.iter().map(|&it| all.get(it).copied()).collect();
                Value::Lanes(picked.ok_or("a shuffle has no such lane")?)
            }
            Vector::Swizzle(table, indices) => {
                let table = lanes(self, state, table)?;
                let mut found = Vec::new();
                for index in lanes(self, state, indices)? {
                    let width = self.m.terms.width(index);
                    let it = self
                        .m
                        .terms
                        .look_up(&table, index)
                        .ok_or("a vector without lanes")?;
                    let zero = self.m.terms.constant(0, self.m.terms.width(it));
                    found.push(match table.len() as u128 > mask(width) {
                        true => it,
                        false => {
                            let end = self.m.terms.constant(table.len() as u128, width);
                            let is_inside = self.m.terms.less(false, index, end);
                            self.m.terms.pick(is_inside, it, zero)
                        }
                    });
                }
                Value::Lanes(found)
            }
            Vector::Sha256Rounds(input, sums) => {
                let mut words = self.sha_words::<8>(state, input)?;
                for sum in self.sha_words::<4>(state, sums)? {
                    words = self.m.terms.sha_round(words, sum);
                }
                Value::Lanes(words.into())
            }
            Vector::Sha256Schedule(input) => {
                let mut words = self.sha_words::<16>(state, input)?.to_vec();
                for index in 0..4 {
                    let start = self.m.terms.schedule_start(words[index], words[index + 1]);
                    let partial = self.m.terms.add(start, words[index + 9]);
                    words.push(self.m.terms.schedule_end(partial, words[index + 14]));
                }
                Value::Lanes(words.split_off(16))
            }
        })
    }

    fn sha_words<const N: usize>(&mut self, state: &State, operand: &Operand) -> Step<[T; N]> {
        let (value, ty) = self.value(state, operand)?;
        if let Value::Lanes(words) = value
            && let Some((_, lane, _)) = self.m.lanes(ty)
            && self.m.types.get(lane) == &Type::Int(Int::U32)
            && let Ok(words) = words.try_into()
        {
            return Ok(words);
        }
        Err(format!("SHA-256 expects {N} u32 lanes").into())
    }

    // ---- What MIR calls an intrinsic, where nothing else can see it

    /// `None` if something else can.
    pub fn pure_intrinsic(
        &mut self,
        state: &mut State,
        intrinsic: &Intrinsic,
        types: &[Ty],
        operands: &[Operand],
    ) -> Step<Option<Value>> {
        let mut types_ = Vec::new();
        for &ty in types {
            types_.push(self.resolve(ty)?);
        }
        let unit = || Some(Value::Bytes(Rope::new()));
        let word = |it: T| Some(Value::Scalar(it));
        Ok(match (intrinsic, operands) {
            (Intrinsic::Select, [condition, a, b]) => {
                let condition = self.word(state, condition)?;
                let (a, ty) = self.value(state, a)?;
                let (b, _) = self.value(state, b)?;
                Some(match (a, b) {
                    (Value::Scalar(a), Value::Scalar(b)) => {
                        Value::Scalar(self.m.terms.pick(condition, a, b))
                    }
                    (Value::Pointer(a, x), Value::Pointer(b, y)) => {
                        let address = self.m.terms.pick(condition, a, b);
                        let prov = Provenance::pick(&mut self.m.terms, condition, x, y);
                        Value::Pointer(address, prov)
                    }
                    (Value::Lanes(a), Value::Lanes(b)) => {
                        let each = a.into_iter().zip(b);
                        let each = each.map(|(a, b)| self.m.terms.pick(condition, a, b));
                        Value::Lanes(each.collect())
                    }
                    (a, b) => {
                        let (a, b) = (self.encode(ty, &a)?, self.encode(ty, &b)?);
                        Value::Bytes(Rope::pick(&mut self.m.terms, condition, &a, &b)?)
                    }
                })
            }
            (Intrinsic::Repeat, [it]) => {
                let (bytes, _) = self.operand_bytes(state, it)?;
                let ty = *types_.first().ok_or("`repeat` without a type")?;
                let Type::Array(_, count) = *self.m.types.get(ty) else {
                    return Err("`repeat` of no array".into());
                };
                Some(Value::Bytes(bytes.repeat(&mut self.m.terms, count)))
            }
            (Intrinsic::BlackBox, [it]) => Some(self.value(state, it)?.0),
            (Intrinsic::Transmute, [it]) => {
                let &[from, to] = &types_[..] else {
                    return Err("`transmute` without two types".into());
                };
                let (bytes, _) = self.operand_bytes(state, it)?;
                if self.shape(from)?.size != self.shape(to)?.size {
                    // The proof that nothing gets there is for 64 bits alone.
                    if self.m.terms.word() == 32 {
                        self.stops(state, "mir2llvm_abort", "a `transmute` between two sizes")?;
                    }
                    return Err(Stop::Dead);
                }
                let same_type = from == to
                    || self.m.types.get(from) == self.m.types.get(to)
                    || self.m.types.name(from) == self.m.types.name(to);
                if self.m.terms.word() == 32 && !same_type {
                    self.reject_enum_restrictions(to)?;
                    self.restricted_parts(state, to, &bytes)?;
                }
                let bytes = if same_type {
                    bytes
                } else {
                    self.strip_non_pointer_slices(from, to, bytes)?
                };
                Some(self.decode(state, to, bytes)?)
            }
            (Intrinsic::Prefetch, [_]) | (Intrinsic::SpinLoop, []) => unit(),
            (
                Intrinsic::OverflowingAdd | Intrinsic::OverflowingSub | Intrinsic::OverflowingMul,
                [a, b, carry @ ..],
            ) => {
                let (a, ty) = self.one(state, a, None)?;
                let b = self.word(state, b)?;
                let scalar = self.scalar(ty)?;
                let how = match intrinsic {
                    Intrinsic::OverflowingAdd => Arithmetic::Add,
                    Intrinsic::OverflowingSub => Arithmetic::Sub,
                    _ => Arithmetic::Mul,
                };
                let is_signed = scalar.is_signed();
                let step = |walk: &mut Self, a: T, b: T| {
                    let low = match how {
                        Arithmetic::Add => walk.m.terms.add(a, b),
                        Arithmetic::Sub => walk.m.terms.sub(a, b),
                        Arithmetic::Mul => walk.m.terms.binary(Op::Mul, a, b),
                    };
                    (low, walk.m.terms.overflows(how, is_signed, a, b))
                };
                let (mut low, mut overflows) = step(self, a, b);
                match (carry, how) {
                    ([], _) => {}
                    ([carry], Arithmetic::Add | Arithmetic::Sub) => {
                        // Two steps that are both out of range are back in it, as a signed number. An unsigned one never has both.
                        let carry = self.word(state, carry)?;
                        let carry = self.m.terms.zero_extend(carry, scalar.width());
                        let (next, more) = step(self, low, carry);
                        low = next;
                        overflows = self.m.terms.binary(Op::Xor, overflows, more);
                    }
                    _ => return Err("an operator with a carry that has no rule".into()),
                }
                Some(self.pair(state, &types_, [low, overflows])?)
            }
            (Intrinsic::WideningCarrylessMul, [a, b]) => {
                let (a, b) = (self.word(state, a)?, self.word(state, b)?);
                let halves = self.m.terms.carryless(a, b);
                Some(self.pair(state, &types_, halves)?)
            }
            (Intrinsic::WideningMul, [a, b, more @ ..]) if matches!(more.len(), 0 | 2) => {
                let (a, ty) = self.one(state, a, None)?;
                let b = self.word(state, b)?;
                let scalar = self.scalar(ty)?;
                let width = scalar.width();
                if width > 64 {
                    return Err("a product of 256 bits".into());
                }
                let is_signed = scalar.is_signed();
                let [a, b] = [a, b].map(|it| self.resize(it, is_signed, 2 * width));
                let mut sum = self.m.terms.binary(Op::Mul, a, b);
                for it in more {
                    let it = self.word(state, it)?;
                    let it = self.resize(it, is_signed, 2 * width);
                    sum = self.m.terms.add(sum, it);
                }
                let low = self.m.terms.extract(sum, 0, width);
                let high = self.m.terms.extract(sum, width, width);
                Some(self.pair(state, &types_, [low, high])?)
            }
            (Intrinsic::FunnelShl | Intrinsic::FunnelShr, [high, low, amount]) => {
                let (high, ty) = self.one(state, high, None)?;
                let low = self.word(state, low)?;
                let (amount, own) = self.one(state, amount, None)?;
                let (width, own) = (self.scalar(ty)?.width(), self.scalar(own)?);
                let end = self.m.terms.constant(width.into(), own.width());
                let is_inside = self.m.terms.less(false, amount, end);
                self.strict(state, is_inside, 1, &|| format!("`{intrinsic:?}`"))?;
                let amount = self.amount(own, width, amount);
                let is_left = *intrinsic == Intrinsic::FunnelShl;
                word(self.m.terms.funnel(is_left, high, low, amount))
            }
            (Intrinsic::Offset, [at, bytes]) => {
                let (at, prov) = self.pointer(state, at)?;
                let bytes = self.word(state, bytes)?;
                Some(Value::Pointer(self.m.terms.add(at, bytes), prov))
            }
            (Intrinsic::Distance, [to, from]) => {
                let (to, from) = (self.word(state, to)?, self.word(state, from)?);
                self.pointer_cast(state, LlvmCast::PtrToAddr, to)?;
                self.pointer_cast(state, LlvmCast::PtrToAddr, from)?;
                word(self.m.terms.sub(to, from))
            }
            (Intrinsic::Addr, [it]) => {
                let (value, _) = self.pointer(state, it)?;
                self.pointer_cast(state, LlvmCast::PtrToAddr, value)?;
                word(value)
            }
            (Intrinsic::ExposeProvenance, [it]) => {
                let (value, prov) = self.pointer(state, it)?;
                self.pointer_cast(state, LlvmCast::PtrToInt, value)?;
                if let Some(origin) = prov {
                    let entry = state
                        .mir_exposed_origins
                        .entry(value)
                        .or_insert(Some(origin));
                    if *entry != Some(origin) {
                        *entry = None;
                    }
                }
                word(value)
            }
            (Intrinsic::WithExposedProvenance, [it]) => {
                let value = self.word(state, it)?;
                self.pointer_cast(state, LlvmCast::IntToPtr, value)?;
                let prov = state.mir_exposed_origins.get(&value).copied().flatten();
                Some(Value::Pointer(value, prov))
            }
            (Intrinsic::WithAddr, [base, address]) => {
                let (base, prov) = self.pointer(state, base)?;
                let address = self.word(state, address)?;
                self.with_addr(state, base, address)?;
                Some(Value::Pointer(address, prov))
            }
            _ => None,
        })
    }

    /// Prevent non-pointer `Piece::Slice` loads (e.g., `load *(_0: [u8; 8])`) from
    /// gaining provenance across `transmute` into a pointer-bearing type.
    fn strip_non_pointer_slices(&mut self, from: Id, to: Id, mut bytes: Rope) -> Step<Rope> {
        let to_pointers = self.m.pointer_offsets(to)?;
        if to_pointers.is_empty() {
            return Ok(bytes);
        }
        let word = self.m.llvm.target.pointer_bytes();
        for at in to_pointers {
            if self.m.has_pointer_at(from, at)? {
                continue;
            }
            let part = bytes.part(&mut self.m.terms, at, word)?;
            if matches!(
                part.pieces(),
                [(_, Piece::Slice(.., true) | Piece::Opaque(..))]
            ) {
                let (it, holes) = part.whole(&mut self.m.terms)?;
                if holes.is_empty() {
                    let term = Rope::term(&self.m.terms, it);
                    bytes.write(&mut self.m.terms, at, &term)?;
                }
            }
        }
        Ok(bytes)
    }

    /// A struct of two fields.
    fn pair(&mut self, state: &mut State, types: &[Id], values: [T; 2]) -> Step<Value> {
        let &[ty] = types else {
            return Err("an operator with two results doesn't say their type".into());
        };
        let mut fields = Vec::new();
        for (index, it) in values.into_iter().enumerate() {
            let (own, _) = self.field(ty, 0, index)?;
            fields.push(self.encode(own, &Value::Scalar(it))?);
        }
        self.construct(state, ty, 0, &fields)
    }
}
