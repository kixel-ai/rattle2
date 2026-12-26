//! What LLVM's instructions do, by its language reference. Those that nothing else can see run here, until one that can be seen comes.

// Whatever a module has, running it gives an error and never a panic.
#![cfg_attr(not(test), deny(clippy::indexing_slicing))]

use crate::llvm::{
    Argument, Cast, Compare, CompareFloats, Floating, Instruction, Integer, Line, Operand, Ty,
    own_align, stored_bytes,
};
use crate::rope::{Piece, Rope};
use crate::term::{Arithmetic, Count, Float, Op, T};
use crate::walk::{Private, Reg, State, Step, Stop, Walk, failed};

/// The functions that only write what their arguments say.
const WRITERS: [&str; 3] = [
    "llvm.memcpy.p0.p0.i64",
    "llvm.memmove.p0.p0.i64",
    "llvm.memset.p0.i64",
];

/// The first arguments of a call, which can have more.
fn first_of<'a, A, const N: usize>(name: &str, all: &'a [A]) -> Step<&'a [A; N]> {
    all.first_chunk().ok_or_else(|| {
        let found = all.len();
        Stop::Refused(format!("`{name}` has {found} arguments, and not {N}"))
    })
}

/// Something that LLVM writes to the memory that both programs have.
pub struct Write {
    pub to: T,
    pub bytes: Rope,
}

impl<'p> Walk<'_, 'p> {
    // ---- Operands

    pub fn operand(&mut self, state: &State, ty: &Ty, it: &Operand) -> Step<Reg> {
        Ok(match it {
            Operand::Register(index) => {
                let it = self.registers.get(*index).cloned().flatten();
                let it =
                    it.ok_or_else(|| Stop::Failed("LLVM uses a register before it is set".into()))?;
                self.resolved(state, it)
            }
            Operand::Global(name, offset) => {
                let it = self.m.named(name)?;
                Reg::Term(self.m.terms.plus(it, *offset))
            }
            Operand::Number(value) => match ty.lanes() {
                None => Reg::Term(self.m.terms.constant(*value, ty.lane_bits()?)),
                Some(_) => return Err("a number for a vector".into()),
            },
            Operand::Undef => Reg::Undef,
            Operand::Poison => match ty.lanes() {
                Some(count) => Reg::Lanes(vec![Reg::Poison; count as usize]),
                None => Reg::Poison,
            },
            Operand::Splat(value) => {
                let Ty::Vector(count, lane) = ty else {
                    return Err("a splat that isn't a vector".into());
                };
                let one = self.operand(state, lane, value)?;
                Reg::Lanes(vec![one; *count as usize])
            }
        })
    }

    /// An address in an object that MIR has too is a number.
    fn resolved(&mut self, state: &State, it: Reg) -> Reg {
        let Reg::Private(Private::At(index, offset)) = &it else {
            return it;
        };
        match state.objects.get(*index).and_then(|it| it.bound) {
            Some(address) => Reg::Term(self.m.terms.plus(address, *offset)),
            None => it,
        }
    }

    /// A number that LLVM computes with, so it has to have a value.
    pub fn number(&mut self, state: &mut State, ty: &Ty, it: &Operand) -> Step<T> {
        let it = self.operand(state, ty, it)?;
        self.as_number(state, &it)
    }

    fn as_number(&mut self, state: &mut State, it: &Reg) -> Step<T> {
        match it {
            Reg::Term(it) => {
                self.is_set(state, *it)?;
                if let Some(&is_fine) = self.poison.get(it) {
                    self.must(state, is_fine, &|| "a lane's index is in the vector".into());
                }
                Ok(*it)
            }
            Reg::Undef | Reg::Poison if self.is_learning => Ok(self.m.terms.bit(false)),
            Reg::Undef | Reg::Poison => failed("LLVM computes with a value that isn't there"),
            Reg::Private(_) => Err("computing with the address of an `alloca`".into()),
            Reg::Lanes(_) | Reg::Struct(_) => Err("computing with several values".into()),
        }
    }

    fn lanes_of(&mut self, state: &mut State, ty: &Ty, it: &Operand) -> Step<Vec<T>> {
        match self.operand(state, ty, it)? {
            Reg::Lanes(all) => all.iter().map(|it| self.as_number(state, it)).collect(),
            it => Ok(vec![self.as_number(state, &it)?]),
        }
    }

    fn give(&mut self, line: &Line, it: Reg) -> Step<()> {
        let index = line.result.ok_or("a result without a register")?;
        self.set_register(index, it)
    }

    fn set_register(&mut self, index: usize, it: Reg) -> Step<()> {
        let own = self.registers.get_mut(index);
        *own.ok_or("a register that the function doesn't have")? = Some(it);
        Ok(())
    }

    /// Does something in each lane, or once for a number.
    fn each(
        &mut self,
        state: &mut State,
        ty: &Ty,
        operands: &[&Operand],
        does: impl Fn(&mut Self, &mut State, &[T]) -> Step<T>,
    ) -> Step<Reg> {
        let mut all = Vec::new();
        for it in operands {
            all.push(self.lanes_of(state, ty, it)?);
        }
        let mut lanes = Vec::new();
        for at in 0..ty.lanes().unwrap_or(1) as usize {
            let own: Option<Vec<T>> = all.iter().map(|it| it.get(at).copied()).collect();
            let own = own.ok_or("a vector has fewer lanes")?;
            lanes.push(Reg::Term(does(self, state, &own)?));
        }
        Ok(match ty.lanes() {
            Some(_) => Reg::Lanes(lanes),
            None => lanes.swap_remove(0),
        })
    }

    /// The same, for as many operands as there are.
    fn each_of<const N: usize>(
        &mut self,
        state: &mut State,
        ty: &Ty,
        operands: [&Operand; N],
        does: impl Fn(&mut Self, &mut State, [T; N]) -> Step<T>,
    ) -> Step<Reg> {
        self.each(state, ty, &operands, |walk, state, it| {
            does(walk, state, *first_of("an operator", it)?)
        })
    }

    // ---- Control

    /// The instruction that this state is at, which is where a failure from here on is.
    pub fn line(&mut self, state: &State) -> Step<&'p Line> {
        self.m.here.at = Some(state.at);
        let block = self.code.blocks.get(state.at.0);
        let line = block.and_then(|it| it.get(state.at.1));
        line.ok_or_else(|| Stop::Failed("LLVM's block has no end".into()))
    }

    pub fn goes_to(&mut self, state: &mut State, label: &str) -> Step<()> {
        let block = self.code.labels.get(label);
        state.at = (*block.ok_or_else(|| format!("no block {label}"))?, 0);
        Ok(())
    }

    /// Runs what nothing else can see. What comes next can be seen, and it hasn't run yet.
    pub fn next(&mut self, state: &mut State) -> Step<&'p Line> {
        loop {
            let line = self.line(state)?;
            if !self.silent(state, line)? {
                if let Some(write) = self.idle_write(state, line)? {
                    state.idle.remove(write);
                    state.at.1 += 1;
                    self.changes(state);
                    continue;
                }
                state.idle.clear();
                return Ok(line);
            }
        }
    }

    /// Whether this is LLVM's write of bytes that MIR says nothing of.
    fn idle_write(&mut self, state: &mut State, line: &Line) -> Step<Option<usize>> {
        if state.idle.is_empty() {
            return Ok(None);
        }
        let is_write = match &line.does {
            Instruction::Store { order: None, .. } => true,
            Instruction::Call {
                callee: Operand::Global(name, 0),
                ..
            } => name.starts_with("llvm.memcpy") || name.starts_with("llvm.memset"),
            _ => false,
        };
        if !is_write {
            return Ok(None);
        }
        let Ok(write) = self.write(state, line) else {
            return Ok(None);
        };
        let size = write.bytes.len();
        if !write.bytes.is_hole() {
            return Ok(None);
        }
        for (index, (address, room)) in state.idle.clone().into_iter().enumerate() {
            let offset = self.m.terms.sub(write.to, address);
            if let Some(offset) = self.m.terms.known(offset)
                && offset + u128::from(size) <= u128::from(room)
            {
                return Ok(Some(index));
            }
        }
        Ok(None)
    }

    /// What a store or a copy writes to the shared memory.
    pub fn write(&mut self, state: &mut State, line: &Line) -> Step<Write> {
        match &line.does {
            Instruction::Store {
                value: (ty, value),
                to,
                align,
                order: None,
            } => {
                let to = self.number(state, &Ty::Pointer, to)?;
                let it = self.operand(state, ty, value)?;
                let bytes = self.bytes_of(ty, &it)?;
                if bytes
                    .pieces()
                    .iter()
                    .any(|it| matches!(it.1, Piece::Narrow(_)))
                {
                    return Err("writing bits that fill no byte".into());
                }
                let align = align.map_or_else(|| own_align(ty), Ok)?;
                self.reaches(state, to, bytes.len(), align, true)?;
                Ok(Write { to, bytes })
            }
            Instruction::Call {
                callee: Operand::Global(name, 0),
                arguments,
                is_fast: false,
                ..
            } if WRITERS.contains(&name.as_str()) => {
                let [target, from, size] = first_of(name, arguments)?;
                let to = self.number(state, &Ty::Pointer, &target.value.1)?;
                let size = self.number(state, &Ty::Int(64), &size.value.1)?;
                let Some(size) = self.m.terms.known(size).map(|it| it as u64) else {
                    return failed(
                        "LLVM writes an unknown number of bytes where MIR writes a value",
                    );
                };
                let bytes = if name.starts_with("llvm.memset") {
                    self.filled(state, from, size)?
                } else {
                    self.copied(state, from, size)?
                };
                if name.starts_with("llvm.memcpy")
                    && let Reg::Term(from) = self.operand(state, &Ty::Pointer, &from.value.1)?
                {
                    let is_fine = self.are_apart(from, to, size);
                    self.must(state, is_fine, &|| {
                        "`memcpy` between places that don't overlap".into()
                    });
                }
                self.reaches(state, to, size, target.align, true)?;
                Ok(Write { to, bytes })
            }
            _ => failed("LLVM doesn't write where MIR does"),
        }
    }

    /// Whether two places of this size share no byte. For LLVM's `memcpy` MIR never needs them to be one.
    fn are_apart(&mut self, a: T, b: T, size: u64) -> T {
        let size = self.m.terms.number(size);
        let [after, before] = [(a, b), (b, a)].map(|(a, b)| {
            let distance = self.m.terms.sub(a, b);
            self.m.terms.at_most(false, size, distance)
        });
        self.m.terms.and(after, before)
    }

    fn filled(&mut self, state: &mut State, with: &Argument, size: u64) -> Step<Rope> {
        let (ty, byte) = &with.value;
        let byte = self.number(state, ty, byte)?;
        let mut rope = Rope::new();
        rope.push(size, Piece::Fill(byte));
        Ok(rope)
    }

    /// The bytes that a copy reads.
    fn copied(&mut self, state: &mut State, from: &Argument, size: u64) -> Step<Rope> {
        match self.operand(state, &Ty::Pointer, &from.value.1)? {
            Reg::Private(it) => self.read_private(state, &it, size, from.align),
            Reg::Term(it) => {
                self.is_set(state, it)?;
                self.read(state, it, size, from.align)
            }
            _ => failed("LLVM copies from no address"),
        }
    }

    fn read(&mut self, state: &mut State, from: T, size: u64, align: u64) -> Step<Rope> {
        if state.is_writing {
            return Err("reading memory between two writes of one value".into());
        }
        let space = self.reaches(state, from, size, align, false)?;
        let (base, offset) = self.m.terms.split_address(from);
        Ok(Rope::slice(
            space.unwrap_or(state.space),
            base,
            offset,
            size,
        ))
    }

    /// Checks that there are these bytes, and the address's alignment.
    pub fn reaches(
        &mut self,
        state: &State,
        address: T,
        size: u64,
        align: u64,
        is_write: bool,
    ) -> Step<Option<crate::term::Space>> {
        let is_aligned = self.m.terms.is_aligned(address, align);
        self.must(state, is_aligned, &|| {
            format!("an address is aligned to {align}")
        });
        if size == 0 {
            return Ok(None);
        }
        self.accessed(state, address, size, is_write);
        self.may_touch(state, address, size, is_write)
    }

    // ---- What nothing else sees

    /// Runs an instruction and goes on, or gives `false` if something else can see it.
    fn silent(&mut self, state: &mut State, line: &'p Line) -> Step<bool> {
        match &line.does {
            Instruction::Alloca(size, align, narrow) => {
                let index = state.objects.len();
                state.objects.push(crate::walk::Object {
                    owner: crate::walk::Owner::Own,
                    size: *size,
                    align: *align,
                    bytes: Rope::hole(*size).into(),
                    bound: None,
                    narrow: *narrow,
                });
                self.give(line, Reg::Private(Private::At(index, 0)))?;
            }
            Instruction::Load {
                ty,
                from,
                align,
                order: None,
                range,
                nonnull,
            } => {
                let size = stored_bytes(ty)?;
                let align = align.map_or_else(|| own_align(ty), Ok)?;
                let bytes = match self.operand(state, &Ty::Pointer, from)? {
                    Reg::Private(it) => self.read_private(state, &it, size, align)?,
                    Reg::Term(it) => {
                        self.is_set(state, it)?;
                        self.read(state, it, size, align)?
                    }
                    _ => return failed("LLVM loads from no address"),
                };
                let it = self.register_of(ty, &bytes)?;
                if range.is_some() || *nonnull {
                    let it = self.as_number(state, &it)?;
                    self.is_in_range(state, it, *range, *nonnull);
                }
                self.give(line, it)?;
            }
            Instruction::Store {
                value: (ty, value),
                to,
                align,
                order: None,
            } => {
                let Reg::Private(to) = self.operand(state, &Ty::Pointer, to)? else {
                    return Ok(false);
                };
                let it = self.operand(state, ty, value)?;
                let bytes = self.bytes_of(ty, &it)?;
                let align = align.map_or_else(|| own_align(ty), Ok)?;
                self.write_private(state, &to, bytes, align)?;
            }
            Instruction::Step(size, from, index) => {
                let index = self.number(state, &Ty::Int(64), index)?;
                let it = match self.operand(state, &Ty::Pointer, from)? {
                    Reg::Private(it) => {
                        let index = self.m.terms.known(index);
                        let index = index.ok_or("an unknown place in an `alloca`")?;
                        Reg::Private(moved(it, (index as u64 as i64).wrapping_mul(*size as i64)))
                    }
                    Reg::Term(from) => {
                        let more = self.m.terms.times(index, (*size).into());
                        Reg::Term(self.m.terms.add(from, more))
                    }
                    Reg::Undef => Reg::Undef,
                    _ => return Err("a step from no address".into()),
                };
                self.give(line, it)?;
            }
            Instruction::Binary(op, flags, ty, a, b) => {
                let it = self.each_of(state, ty, [a, b], |walk, state, it| {
                    Ok(walk.integer_binary(state, *op, *flags, it[0], it[1]))
                })?;
                self.give(line, it)?;
            }
            Instruction::BinaryFloats(op, ty, a, b) => {
                let it = self.each_of(state, ty, [a, b], |walk, _, it| {
                    Ok(walk.float_binary(*op, it[0], it[1]))
                })?;
                self.give(line, it)?;
            }
            Instruction::Compare(how, ty, a, b) => {
                let it = self.each_of(state, ty, [a, b], |walk, _, it| {
                    Ok(walk.compare(*how, it[0], it[1]))
                })?;
                self.give(line, it)?;
            }
            Instruction::CompareFloats(how, ty, a, b) => {
                let it = self.each_of(state, ty, [a, b], |walk, _, it| {
                    Ok(walk.compare_floats(*how, it[0], it[1]))
                })?;
                self.give(line, it)?;
            }
            Instruction::Negate(ty, a) => {
                let it = self.each_of(state, ty, [a], |walk, _, it| {
                    let width = walk.m.terms.width(it[0]);
                    let sign = walk.m.terms.constant(1 << (width - 1), width);
                    Ok(walk.m.terms.binary(Op::Xor, it[0], sign))
                })?;
                self.give(line, it)?;
            }
            Instruction::Cast(how, flags, (from, a), to) => {
                let it = self.cast(state, *how, *flags, from, a, to)?;
                self.give(line, it)?;
            }
            Instruction::Select((how, condition), (ty, a), (_, b)) => {
                let it = self.select(state, how, condition, ty, a, b)?;
                self.give(line, it)?;
            }
            Instruction::ExtractValue(from, index) => {
                let Reg::Struct(all) = self.operand(state, &Ty::Void, from)? else {
                    return Err("a part of no struct".into());
                };
                let it = all.get(*index).cloned().ok_or("a struct has fewer parts")?;
                self.give(line, it)?;
            }
            Instruction::InsertValue(ty, whole, (own, part), index) => {
                let Ty::Struct(types) = ty else {
                    return Err("a part of no struct".into());
                };
                let mut all = match self.operand(state, ty, whole)? {
                    Reg::Struct(all) => all,
                    Reg::Undef => vec![Reg::Undef; types.len()],
                    _ => return Err("a part of no struct".into()),
                };
                let it = self.operand(state, own, part)?;
                *all.get_mut(*index).ok_or("a struct has fewer parts")? = it;
                self.give(line, Reg::Struct(all))?;
            }
            Instruction::ExtractElement(ty, whole, index) => {
                let index = self.number_of(state, index)?;
                let Reg::Lanes(all) = self.operand(state, ty, whole)? else {
                    return Err("a lane of no vector".into());
                };
                let it = match self.m.terms.known(index) {
                    Some(index) => all
                        .get(index as usize)
                        .cloned()
                        .ok_or("a vector has fewer lanes")?,
                    None => {
                        // Past the end it is poison, which only an arm of a `select` may be that isn't taken.
                        let mut lanes = Vec::new();
                        for it in &all {
                            lanes.push(self.as_number(state, it)?);
                        }
                        let count = self
                            .m
                            .terms
                            .constant(lanes.len() as u128, self.m.terms.width(index));
                        let is_inside = self.m.terms.less(false, index, count);
                        let it = self
                            .m
                            .terms
                            .look_up(&lanes, index)
                            .ok_or("a vector without lanes")?;
                        self.poison.insert(it, is_inside);
                        Reg::Term(it)
                    }
                };
                self.give(line, it)?;
            }
            Instruction::InsertElement(ty, whole, (own, part), index) => {
                let index = self.number_of(state, index)?;
                let index = self
                    .m
                    .terms
                    .known(index)
                    .ok_or("a lane at an unknown index")?;
                let count = ty.lanes().ok_or("a lane of no vector")?;
                let mut all = match self.operand(state, ty, whole)? {
                    Reg::Lanes(all) => all,
                    Reg::Undef => vec![Reg::Undef; count as usize],
                    _ => return Err("a lane of no vector".into()),
                };
                let it = self.operand(state, own, part)?;
                *all.get_mut(index as usize)
                    .ok_or("a vector has fewer lanes")? = it;
                self.give(line, Reg::Lanes(all))?;
            }
            Instruction::Shuffle(ty, a, b, picked) => {
                let count = ty.lanes().ok_or("a shuffle of no vector")? as usize;
                let mut all = Vec::new();
                for it in [a, b] {
                    match self.operand(state, ty, it)? {
                        Reg::Lanes(own) => all.extend(own),
                        Reg::Undef => all.extend(vec![Reg::Undef; count]),
                        _ => return Err("a shuffle of no vector".into()),
                    }
                }
                let lanes: Option<Vec<Reg>> = picked
                    .iter()
                    .map(|&it| all.get(it as usize).cloned())
                    .collect();
                self.give(line, Reg::Lanes(lanes.ok_or("a shuffle has no such lane")?))?;
            }
            // Its text is empty, so it changes nothing. That is only hidden from the optimizer.
            Instruction::Hide(_) => {}
            Instruction::Call {
                callee: Operand::Global(name, 0),
                arguments,
                result,
                is_fast: false,
            } if name.starts_with("llvm.")
                || name == "memcmp"
                || name == "mir2llvm_compare_bytes" =>
            {
                if !self.known_call(state, line, name, arguments, result)? {
                    return Ok(false);
                }
            }
            Instruction::Jump(label) => {
                let index = *self.code.labels.get(label).ok_or("a jump to no block")?;
                let block = self.code.blocks.get(index).ok_or("a jump to no block")?;
                // Only a loop that fills an array goes back to its own block.
                let is_fill = matches!(
                    block.first().map(|it| &it.does),
                    Some(Instruction::Phi(_, ways)) if ways.iter().any(|it| it.1 == *label)
                );
                if !is_fill {
                    return Ok(false);
                }
                self.fill(state, index, label)?;
                return Ok(true);
            }
            Instruction::Phi(..) => {
                return Err("a `phi` outside of a loop that fills an array".into());
            }
            _ => return Ok(false),
        }
        state.at.1 += 1;
        Ok(true)
    }

    /// A constant of its own type.
    fn number_of(&mut self, state: &mut State, it: &Operand) -> Step<T> {
        self.number(state, &Ty::Int(64), it)
    }

    fn is_in_range(&mut self, state: &State, it: T, range: Option<(u128, u128)>, nonnull: bool) {
        let width = self.m.terms.width(it);
        if let Some((first, end)) = range {
            let [first, end] = [first, end].map(|it| self.m.terms.constant(it, width));
            let distance = self.m.terms.sub(it, first);
            let most = self.m.terms.sub(end, first);
            let is_inside = self.m.terms.less(false, distance, most);
            self.must(state, is_inside, &|| {
                "`!range` has the number that is loaded".into()
            });
        }
        if nonnull {
            let zero = self.m.terms.constant(0, width);
            let is_null = self.m.terms.equal(it, zero);
            let goal = self.m.terms.not(is_null);
            self.must(state, goal, &|| {
                "`!nonnull` is on an address that isn't null".into()
            });
        }
    }

    // ---- Operators

    fn integer_binary(
        &mut self,
        state: &State,
        name: Integer,
        flags: crate::llvm::Flags,
        a: T,
        b: T,
    ) -> T {
        let width = self.m.terms.width(a);
        let how = match name {
            Integer::Add => Some(Arithmetic::Add),
            Integer::Sub => Some(Arithmetic::Sub),
            Integer::Mul => Some(Arithmetic::Mul),
            _ => None,
        };
        if let Some(how) = how {
            for (is_on, is_signed) in [(flags.nuw, false), (flags.nsw, true)] {
                if is_on {
                    let overflows = self.m.terms.overflows(how, is_signed, a, b);
                    let fits = self.m.terms.not(overflows);
                    let flag = if is_signed { "nsw" } else { "nuw" };
                    self.must(state, fits, &|| {
                        format!("`{flag}` is on a `{name}` that fits")
                    });
                }
            }
        }
        let op = match name {
            Integer::Add => return self.m.terms.add(a, b),
            Integer::Sub => return self.m.terms.sub(a, b),
            Integer::Mul => Op::Mul,
            Integer::UDiv => Op::UDiv,
            Integer::SDiv => Op::SDiv,
            Integer::URem => Op::URem,
            Integer::SRem => Op::SRem,
            Integer::And => Op::And,
            Integer::Or => Op::Or,
            Integer::Xor => Op::Xor,
            Integer::Shl => Op::Shl,
            Integer::LShr => Op::LShr,
            Integer::AShr => Op::AShr,
        };
        if matches!(op, Op::UDiv | Op::SDiv | Op::URem | Op::SRem) {
            let zero = self.m.terms.constant(0, width);
            let is_zero = self.m.terms.equal(b, zero);
            let goal = self.m.terms.not(is_zero);
            self.must(state, goal, &|| format!("`{name}` isn't by zero"));
            if matches!(op, Op::SDiv | Op::SRem) {
                let goal = self.m.terms.quotient_fits(a, b);
                self.must(state, goal, &|| format!("the quotient of `{name}` fits"));
            }
        }
        if matches!(op, Op::Shl | Op::LShr | Op::AShr) {
            let end = self.m.terms.constant(width.into(), width);
            let goal = self.m.terms.less(false, b, end);
            self.must(state, goal, &|| format!("`{name}` is by less than {width}"));
        }
        if flags.exact {
            let rest = match op {
                Op::UDiv => self.m.terms.binary(Op::URem, a, b),
                Op::SDiv => self.m.terms.binary(Op::SRem, a, b),
                _ => {
                    let back = self.m.terms.binary(op, a, b);
                    let back = self.m.terms.binary(Op::Shl, back, b);
                    self.m.terms.sub(back, a)
                }
            };
            let zero = self.m.terms.constant(0, width);
            let goal = self.m.terms.equal(rest, zero);
            self.must(state, goal, &|| {
                format!("`exact` is on a `{name}` without a rest")
            });
        }
        self.m.terms.binary(op, a, b)
    }

    fn compare(&mut self, how: Compare, a: T, b: T) -> T {
        let terms = &mut self.m.terms;
        match how {
            Compare::Eq => terms.equal(a, b),
            Compare::Ne => {
                let same = terms.equal(a, b);
                terms.not(same)
            }
            Compare::Ult => terms.less(false, a, b),
            Compare::Slt => terms.less(true, a, b),
            Compare::Ule => terms.at_most(false, a, b),
            Compare::Sle => terms.at_most(true, a, b),
            Compare::Ugt => terms.less(false, b, a),
            Compare::Sgt => terms.less(true, b, a),
            Compare::Uge => terms.at_most(false, b, a),
            Compare::Sge => terms.at_most(true, b, a),
        }
    }

    fn compare_floats(&mut self, how: CompareFloats, a: T, b: T) -> T {
        let terms = &mut self.m.terms;
        match how {
            CompareFloats::Equal => terms.float(Float::Equal, vec![a, b], 1),
            CompareFloats::NotEqual => {
                let same = terms.float(Float::Equal, vec![a, b], 1);
                terms.not(same)
            }
            CompareFloats::Less => terms.float(Float::Less, vec![a, b], 1),
            CompareFloats::LessOrEqual => terms.float(Float::LessOrEqual, vec![a, b], 1),
            CompareFloats::Greater => terms.float(Float::Less, vec![b, a], 1),
            CompareFloats::GreaterOrEqual => terms.float(Float::LessOrEqual, vec![b, a], 1),
            CompareFloats::AnyNan => {
                let first = terms.float(Float::IsNan, vec![a], 1);
                let second = terms.float(Float::IsNan, vec![b], 1);
                terms.or(first, second)
            }
        }
    }

    /// The bits of a NaN are the processor's choice, and MIR says nothing of them, so it chose the same.
    fn float_binary(&mut self, op: Floating, a: T, b: T) -> T {
        let op = match op {
            Floating::Add => Float::Add,
            Floating::Sub => Float::Sub,
            Floating::Mul => Float::Mul,
            Floating::Div => Float::Div,
            // C's `fmod`, as MIR's is.
            Floating::Rem => Float::Rem,
        };
        let width = self.m.terms.width(a);
        self.m.terms.float(op, vec![a, b], width)
    }

    fn cast(
        &mut self,
        state: &mut State,
        how: Cast,
        flags: crate::llvm::Flags,
        from: &Ty,
        a: &Operand,
        to: &Ty,
    ) -> Step<Reg> {
        if how == Cast::Bitcast && from.lanes() != to.lanes() {
            let bits = self.lanes_of(state, from, a)?;
            let whole = self.m.terms.concat(&bits);
            let bits = to.lane_bits()?;
            return Ok(match to.lanes() {
                None => Reg::Term(whole),
                Some(count) => {
                    let lane = |at| Reg::Term(self.m.terms.extract(whole, at * bits, bits));
                    Reg::Lanes((0..count).map(lane).collect())
                }
            });
        }
        if matches!(
            how,
            Cast::Bitcast | Cast::PtrToInt | Cast::PtrToAddr | Cast::IntToPtr
        ) {
            // They keep all bits, also those that have no value.
            return match from.lane_bits()? == to.lane_bits()? {
                true => self.operand(state, from, a),
                false => Err(format!("`{how}` to another size").into()),
            };
        }
        let width = to.lane_bits()?;
        self.each_of(state, from, [a], |walk, state, it| {
            let a = it[0];
            let own = walk.m.terms.width(a);
            Ok(match how {
                Cast::ZExt => {
                    if flags.nneg {
                        let sign = walk.m.terms.extract(a, own - 1, 1);
                        let goal = walk.m.terms.not(sign);
                        walk.must(state, goal, &|| {
                            "`nneg` is on a number that isn't negative".into()
                        });
                    }
                    walk.m.terms.zero_extend(a, width)
                }
                Cast::SExt => walk.m.terms.sign_extend(a, width),
                Cast::Trunc => {
                    let low = walk.m.terms.extract(a, 0, width);
                    for (is_on, is_signed) in [(flags.nuw, false), (flags.nsw, true)] {
                        if is_on {
                            let goal = walk.m.terms.fits(a, is_signed, width);
                            let flag = if is_signed { "nsw" } else { "nuw" };
                            walk.must(state, goal, &|| {
                                format!("`{flag}` is on a `trunc` that fits")
                            });
                        }
                    }
                    low
                }
                Cast::SiToFp => walk.m.terms.float(Float::OfSigned, vec![a], width),
                Cast::UiToFp => walk.m.terms.float(Float::OfUnsigned, vec![a], width),
                Cast::FpExt | Cast::FpTrunc => walk.m.terms.float(Float::Convert, vec![a], width),
                Cast::FpToSi | Cast::FpToUi => {
                    let (op, fits) = match how {
                        Cast::FpToSi => (Float::ToSigned, Float::FitsSigned),
                        _ => (Float::ToUnsigned, Float::FitsUnsigned),
                    };
                    let goal = walk.m.fits_float(fits, a, width);
                    walk.must(state, goal, &|| format!("`{how}` is of a number that fits"));
                    walk.m.terms.float(op, vec![a], width)
                }
                Cast::Bitcast | Cast::PtrToInt | Cast::PtrToAddr | Cast::IntToPtr => {
                    return Err(format!("`{how}` of a lane").into());
                }
            })
        })
    }

    fn select(
        &mut self,
        state: &mut State,
        how: &Ty,
        condition: &Operand,
        ty: &Ty,
        a: &Operand,
        b: &Operand,
    ) -> Step<Reg> {
        let conditions = self.lanes_of(state, how, condition)?;
        let (a, b) = (self.operand(state, ty, a)?, self.operand(state, ty, b)?);
        if how.lanes().is_none() {
            let [condition] = first_of("select", &conditions)?;
            return self.pick(state, *condition, a, b);
        }
        let (Reg::Lanes(a), Reg::Lanes(b)) = (a, b) else {
            return Err("picking lanes of no vector".into());
        };
        let mut lanes = Vec::new();
        for ((condition, a), b) in conditions.into_iter().zip(a).zip(b) {
            lanes.push(self.pick(state, condition, a, b)?);
        }
        Ok(Reg::Lanes(lanes))
    }

    fn pick(&mut self, state: &mut State, condition: T, a: Reg, b: Reg) -> Step<Reg> {
        if a == b || self.m.terms.is_true(condition) {
            return Ok(a);
        }
        if self.m.terms.is_false(condition) {
            return Ok(b);
        }
        Ok(match (a, b) {
            (Reg::Term(a), Reg::Term(b)) => {
                // One that may be poison is only taken where it isn't.
                let opposite = self.m.terms.not(condition);
                for (it, taken) in [(a, condition), (b, opposite)] {
                    if let Some(is_fine) = self.poison.get(&it).copied() {
                        let mut within = state.clone();
                        if self.given(&mut within, taken).is_ok() {
                            self.must(&within, is_fine, &|| {
                                "a lane's index is in the vector".into()
                            });
                        }
                    }
                }
                Reg::Term(self.m.terms.pick(condition, a, b))
            }
            (Reg::Private(a), Reg::Private(b)) => {
                Reg::Private(Private::Pick(condition, a.into(), b.into()))
            }
            (Reg::Lanes(a), Reg::Lanes(b)) => {
                let mut lanes = Vec::new();
                for (a, b) in a.into_iter().zip(b) {
                    lanes.push(self.pick(state, condition, a, b)?);
                }
                Reg::Lanes(lanes)
            }
            (Reg::Undef, Reg::Term(it)) | (Reg::Term(it), Reg::Undef) => {
                // The one without a value may be any.
                let width = self.m.terms.width(it);
                let any = self.m.terms.variable(width);
                self.raw.insert(any);
                Reg::Term(any)
            }
            _ => return Err("picking between two kinds of values".into()),
        })
    }

    // ---- LLVM's own functions

    /// Runs one that nothing else sees, or gives `false`.
    fn known_call(
        &mut self,
        state: &mut State,
        line: &Line,
        full: &str,
        arguments: &[Argument],
        result: &Ty,
    ) -> Step<bool> {
        let name = full.strip_prefix("llvm.").unwrap_or(full);
        let first = name.split('.').next().unwrap_or(name);
        match first {
            "memcpy" | "memmove" | "memset" => {
                let [to_argument, from, size, is_volatile] = first_of(full, arguments)?;
                if self.number(state, &Ty::Int(1), &is_volatile.value.1)? != self.m.terms.bit(false)
                {
                    return Err("a volatile copy".into());
                }
                let Reg::Private(to) = self.operand(state, &Ty::Pointer, &to_argument.value.1)?
                else {
                    return Ok(false);
                };
                let size = self.number(state, &Ty::Int(64), &size.value.1)?;
                let size = self
                    .m
                    .terms
                    .known(size)
                    .ok_or("an unknown number of bytes in an `alloca`")?
                    as u64;
                let bytes = match first {
                    "memset" => self.filled(state, from, size)?,
                    _ => self.copied(state, from, size)?,
                };
                if first == "memcpy"
                    && let Reg::Private(from) = self.operand(state, &Ty::Pointer, &from.value.1)?
                    && may_overlap(&from, &to, size)
                {
                    return failed("`memcpy` between places that overlap");
                }
                self.write_private(state, &to, bytes, to_argument.align)?;
                return Ok(true);
            }
            "lifetime" => return Ok(false),
            // It only says that a loop waits.
            "x86" if name == "x86.sse2.pause" => return Ok(true),
            "assume" => {
                let [it] = first_of(full, arguments)?;
                let it = self.number(state, &Ty::Int(1), &it.value.1)?;
                self.must(state, it, &|| "`llvm.assume` of what holds".into());
                return Ok(true);
            }
            "threadlocal" => {
                let [it] = first_of(full, arguments)?;
                let it = self.operand(state, &Ty::Pointer, &it.value.1)?;
                self.give(line, it)?;
                return Ok(true);
            }
            "memcmp" | "mir2llvm_compare_bytes" => {
                let mut given = Vec::new();
                for it in arguments {
                    given.push(self.number(state, &it.value.0, &it.value.1)?);
                }
                let &[one, other, count] = first_of(full, &given)?;
                // C's own takes no null pointer, also for no bytes. We never call it for none.
                if first == "memcmp" {
                    for (it, what) in [
                        (one, "`memcmp`'s first pointer isn't null"),
                        (other, "`memcmp`'s second pointer isn't null"),
                        (count, "`memcmp` has bytes to compare"),
                    ] {
                        let zero = self.m.terms.number(0);
                        let is_zero = self.m.terms.equal(it, zero);
                        let goal = self.m.terms.not(is_zero);
                        self.must(state, goal, &|| what.into());
                    }
                }
                self.reads_run(state, one, count)?;
                self.reads_run(state, other, count)?;
                let mut all = vec![self.m.in_space(state.space)];
                all.extend(given);
                let it = self
                    .m
                    .terms
                    .intern(crate::term::Node::Unknown("memcmp", all), 32);
                self.give(line, Reg::Term(it))?;
                return Ok(true);
            }
            _ => {}
        }
        // Every other computes, and mostly in each lane.
        let [one] = first_of(full, arguments)?;
        let (ty, one) = (&one.value.0, &one.value.1);
        let operands: Vec<&Operand> = arguments.iter().map(|it| &it.value.1).collect();
        if let Some(op) = name.strip_prefix("vector.reduce.") {
            let lanes = self.lanes_of(state, ty, one)?;
            let op = op.split('.').next().unwrap_or(op);
            let mut all = lanes.iter().copied();
            let mut found = all.next().ok_or("a vector without lanes")?;
            for lane in all {
                found = match op {
                    "add" => self.m.terms.add(found, lane),
                    "mul" => self.m.terms.binary(Op::Mul, found, lane),
                    "and" => self.m.terms.and(found, lane),
                    "or" => self.m.terms.or(found, lane),
                    "xor" => self.m.terms.binary(Op::Xor, found, lane),
                    "smin" | "smax" | "umin" | "umax" => {
                        self.m
                            .terms
                            .better(op.ends_with("min"), op.starts_with('s'), found, lane)
                    }
                    _ => return Err(format!("no rule for `{full}`").into()),
                };
            }
            self.give(line, Reg::Term(found))?;
            return Ok(true);
        }
        if name.starts_with("x86.ssse3.pshuf.b.128") {
            let [_, indices] = *first_of(full, &operands)?;
            let table = self.lanes_of(state, ty, one)?;
            let mut lanes = Vec::new();
            for index in self.lanes_of(state, ty, indices)? {
                let low = self.m.terms.extract(index, 0, 4);
                let found = self
                    .m
                    .terms
                    .look_up(&table, low)
                    .ok_or("a vector without lanes")?;
                let is_off = self.m.terms.extract(index, 7, 1);
                let zero = self.m.terms.constant(0, 8);
                lanes.push(Reg::Term(self.m.terms.pick(is_off, zero, found)));
            }
            self.give(line, Reg::Lanes(lanes))?;
            return Ok(true);
        }
        if let Some((sign, how)) = overflowing(name) {
            let [_, other] = *first_of(full, &operands)?;
            let a = self.number(state, ty, one)?;
            let b = self.number(state, ty, other)?;
            let low = match how {
                Arithmetic::Add => self.m.terms.add(a, b),
                Arithmetic::Sub => self.m.terms.sub(a, b),
                Arithmetic::Mul => self.m.terms.binary(Op::Mul, a, b),
            };
            let overflows = self.m.terms.overflows(how, sign, a, b);
            self.give(
                line,
                Reg::Struct(vec![Reg::Term(low), Reg::Term(overflows)]),
            )?;
            return Ok(true);
        }
        // The last operand of these is a flag, and of one type.
        let (own, flag) = match first {
            "abs" | "ctlz" | "cttz" => {
                let [_, flag] = *first_of(full, &operands)?;
                let it = self.number(state, &Ty::Int(1), flag)?;
                (vec![one], Some(self.m.terms.known(it) == Some(1)))
            }
            _ => (operands, None),
        };
        let width = result.lane_bits()?;
        let it = self.each(state, ty, &own, |walk, state, it| {
            let [one] = *first_of(full, it)?;
            let own = walk.m.terms.width(one);
            Ok(match (first, it) {
                ("umin" | "umax" | "smin" | "smax", &[a, b]) => {
                    walk.m
                        .terms
                        .better(first.ends_with("min"), first.starts_with('s'), a, b)
                }
                ("uadd" | "sadd" | "usub" | "ssub", &[a, b]) if name.contains(".sat.") => {
                    let how = if first.ends_with("add") {
                        Arithmetic::Add
                    } else {
                        Arithmetic::Sub
                    };
                    walk.m.terms.saturating(how, first.starts_with('s'), a, b)
                }
                ("ucmp" | "scmp", &[a, b]) if width == 8 => {
                    walk.m.terms.three_way(first == "scmp", a, b)
                }
                ("fshl" | "fshr", &[a, b, c]) if width.is_power_of_two() => {
                    walk.m.terms.funnel(first == "fshl", a, b, c)
                }
                ("bswap", &[a]) => walk.m.terms.swap_bytes(a),
                ("bitreverse", &[a]) => walk.m.terms.reverse_bits(a),
                ("ctpop", &[a]) => walk.m.terms.count(Count::Ones, a),
                ("ctlz" | "cttz", &[a]) if flag == Some(false) => {
                    let what = if first == "ctlz" {
                        Count::Leading
                    } else {
                        Count::Trailing
                    };
                    walk.m.terms.count(what, a)
                }
                ("abs", &[a]) => {
                    if flag == Some(true) {
                        let (least, _) = walk.m.terms.ends(true, own);
                        let is_least = walk.m.terms.equal(a, least);
                        let goal = walk.m.terms.not(is_least);
                        walk.must(state, goal, &|| "`abs` isn't of the least number".into());
                    }
                    walk.m.terms.absolute(a)
                }
                ("fabs", &[a]) => {
                    let rest = walk.m.terms.constant(crate::term::mask(own - 1), own);
                    walk.m.terms.and(a, rest)
                }
                ("fma", &[a, b, c]) => walk.m.terms.float(Float::MulAdd, vec![a, b, c], width),
                ("sqrt", &[a]) => walk.m.terms.float(Float::Sqrt, vec![a], width),
                ("copysign", &[a, b]) => walk.m.terms.copy_sign(a, b),
                ("trunc" | "floor" | "ceil" | "round" | "roundeven", &[a]) => {
                    let what = walk.m.rounding(first).ok_or("no rule for a rounding")?;
                    walk.m
                        .terms
                        .intern(crate::term::Node::Unknown(what, vec![a]), width)
                }
                ("fptoui" | "fptosi", &[a]) if name.contains(".sat.") => {
                    let what = if first == "fptoui" {
                        "to unsigned"
                    } else {
                        "to signed"
                    };
                    walk.m
                        .terms
                        .intern(crate::term::Node::Unknown(what, vec![a]), width)
                }
                _ => return Err(format!("no rule for `{full}`").into()),
            })
        })?;
        self.give(line, it)?;
        Ok(true)
    }

    /// `memcmp` reads runs whose length is a number of the program's.
    fn reads_run(&mut self, state: &State, address: T, size: T) -> Step<()> {
        let is_known = state
            .regions
            .iter()
            .any(|it| it.address == address && it.size == size);
        if is_known || self.is_learning {
            return Ok(());
        }
        let mut goal = self.m.terms.bit(false);
        for it in state.regions.clone() {
            let same = self.m.terms.equal(address, it.address);
            let fits = self.m.terms.at_most(false, size, it.size);
            let both = self.m.terms.and(same, fits);
            goal = self.m.terms.or(goal, both);
        }
        self.must(state, goal, &|| {
            "LLVM compares bytes that MIR doesn't".into()
        });
        Ok(())
    }

    // ---- A loop that fills an array

    /// `mir2llvm` writes an array of one value as a loop, whose shape is always this. It only writes to an `alloca`, so MIR sees one
    /// value.
    fn fill(&mut self, state: &mut State, index: usize, own: &str) -> Step<()> {
        let wrong = || Stop::Refused("a loop of another shape than one that fills an array".into());
        let block = self.code.blocks.get(index).ok_or_else(wrong)?;
        let [phi, step, middle @ .., add, test, branch] = &block[..] else {
            return Err(wrong());
        };
        let from = self.code.labels.iter().find(|it| *it.1 == state.at.0);
        let from = from.ok_or_else(wrong)?.0;
        let (Instruction::Phi(Ty::Int(64), ways), Some(round)) = (&phi.does, phi.result) else {
            return Err(wrong());
        };
        let next = add.result.ok_or_else(wrong)?;
        let is_even = matches!(&ways[..], [(Operand::Number(0), first), (Operand::Register(it), second)]
            if first == from && second == own && *it == next);
        let Instruction::Step(1, base, Operand::Register(by)) = &step.does else {
            return Err(wrong());
        };
        let (
            Instruction::Binary(
                op,
                flags,
                Ty::Int(64),
                Operand::Register(old),
                Operand::Number(size),
            ),
            Instruction::Compare(how, Ty::Int(64), Operand::Register(new), Operand::Number(total)),
            Instruction::Branch(Operand::Register(done), end, again),
        ) = (&add.does, &test.does, &branch.does)
        else {
            return Err(wrong());
        };
        let is_shape = is_even
            && *op == Integer::Add
            && *flags == Default::default()
            && *how == Compare::Eq
            && *by == round
            && *old == round
            && *new == next
            && test.result == Some(*done)
            && again == own;
        let (size, total) = (*size as u64, *total as u64);
        if !is_shape || size == 0 || total == 0 || total % size != 0 {
            return Err(wrong());
        }
        let Reg::Private(Private::At(target, offset)) = self.operand(state, &Ty::Pointer, base)?
        else {
            return Err("a loop that fills memory that MIR has".into());
        };
        // One round writes to an object of its own, and nothing may read the target.
        let scratch = state.objects.len();
        let align = self
            .object(state, target)?
            .align
            .min(1 << size.trailing_zeros())
            .min(1 << offset.trailing_zeros().min(63));
        let own = state.objects.get_mut(target).ok_or_else(wrong)?;
        let owner = std::mem::replace(&mut own.owner, crate::walk::Owner::Result);
        state.objects.push(crate::walk::Object {
            owner: crate::walk::Owner::Own,
            size,
            align,
            bytes: Rope::hole(size).into(),
            bound: None,
            narrow: None,
        });
        // The index is only for the address.
        self.set_register(round, Reg::Poison)?;
        let at = step.result.ok_or_else(wrong)?;
        self.set_register(at, Reg::Private(Private::At(scratch, 0)))?;
        let before = self.filling.replace(scratch);
        // After the `phi` and the step.
        state.at = (index, 2);
        for at in 0..middle.len() {
            let line = self.line(state)?;
            if !self.silent(state, line)? || state.at != (index, 3 + at) {
                return Err(wrong());
            }
        }
        self.filling = before;
        let one = state.objects.pop().ok_or_else(wrong)?;
        state.objects.get_mut(target).ok_or_else(wrong)?.owner = owner;
        let all = (*one.bytes).clone().repeat(&mut self.m.terms, total / size);
        self.write_private(state, &Private::At(target, offset), all, 1)?;
        self.goes_to(state, end)
    }
}

fn overflowing(name: &str) -> Option<(bool, Arithmetic)> {
    let (first, rest) = name.split_once(".with.overflow.")?;
    rest.starts_with('i').then_some(())?;
    let how = match first.get(1..)? {
        "add" => Arithmetic::Add,
        "sub" => Arithmetic::Sub,
        "mul" => Arithmetic::Mul,
        _ => return None,
    };
    Some((first.starts_with('s'), how))
}

fn moved(it: Private, more: i64) -> Private {
    match it {
        Private::At(index, offset) => Private::At(index, offset.wrapping_add(more)),
        Private::Pick(condition, a, b) => {
            Private::Pick(condition, moved(*a, more).into(), moved(*b, more).into())
        }
    }
}

fn may_overlap(a: &Private, b: &Private, size: u64) -> bool {
    match (a, b) {
        (Private::At(a, from), Private::At(b, to)) => a == b && from.abs_diff(*to) < size,
        (Private::Pick(_, first, second), it) | (it, Private::Pick(_, first, second)) => {
            may_overlap(first, it, size) || may_overlap(second, it, size)
        }
    }
}
