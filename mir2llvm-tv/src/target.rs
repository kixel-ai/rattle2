//! What LLVM's instructions do, by its language reference. Those that nothing else can see run here, until one that can be seen comes.

use crate::llvm::{
    Argument, Cast, Compare, CompareFloats, Floating, Instruction, Integer, Line, Operand, Ty,
    own_align, stored_bytes,
};
use crate::rope::{Piece, Provenance, Rope};
use crate::term::{Arithmetic, Count, Float, Op, T, signed};
use crate::walk::{Private, Reg, State, Step, Stop, Walk, failed};

/// The functions that only write what their arguments say, before the type of the size.
const WRITERS: [&str; 3] = ["llvm.memcpy.p0.p0", "llvm.memmove.p0.p0", "llvm.memset.p0"];

/// Something that LLVM writes to the memory that both programs have.
pub struct Write {
    pub to: T,
    pub bytes: Rope,
}

impl<'p> Walk<'_, 'p> {
    /// LLVM's name for a copy or a fill whose size is a `usize`.
    pub fn writer(&self, name: &str) -> String {
        format!("{name}.i{}", self.m.terms.word())
    }

    // ---- Operands

    pub fn operand(&mut self, state: &State, ty: &Ty, it: &Operand) -> Step<Reg> {
        Ok(match it {
            Operand::Register(index) => {
                let it = self.registers.get(*index).cloned().flatten();
                let it =
                    it.ok_or_else(|| Stop::Failed("LLVM uses a register before it is set".into()))?;
                let it = self.resolved(state, it);
                if matches!(
                    (&it, ty),
                    (Reg::Term(_), Ty::Pointer) | (Reg::Pointer(..), Ty::Int(_))
                ) {
                    return failed("a pointer and an integer were interchanged");
                }
                it
            }
            Operand::Global(name, offset) => {
                let it = self.m.named(name)?;
                Reg::Pointer(
                    self.m.terms.plus(it, *offset),
                    Some(Provenance::new(&mut self.m.terms, it)),
                )
            }
            Operand::Number(value) if *ty == Ty::Pointer => {
                Reg::Pointer(self.m.terms.constant(*value, self.m.terms.word()), None)
            }
            Operand::Number(value) => match ty.lanes() {
                None => Reg::Term(
                    self.m
                        .terms
                        .constant(*value, ty.lane_bits(self.m.llvm.target)?),
                ),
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
            Some(address) => Reg::Pointer(
                self.m.terms.plus(address, *offset),
                Some(Provenance::new(&mut self.m.terms, address)),
            ),
            None => it,
        }
    }

    fn scalar_bits(&self, ty: &Ty) -> u32 {
        match ty {
            Ty::Int(bits) => *bits,
            Ty::Float => 32,
            Ty::Double => 64,
            Ty::Pointer => self.m.terms.word(),
            Ty::Vector(_, lane) => self.scalar_bits(lane),
            _ => 1,
        }
    }

    /// A number that LLVM computes with, so it has to have a value.
    pub fn number(&mut self, state: &mut State, ty: &Ty, it: &Operand) -> Step<T> {
        let it = self.operand(state, ty, it)?;
        self.as_number(state, ty, &it)
    }

    fn as_number(&mut self, state: &mut State, ty: &Ty, it: &Reg) -> Step<T> {
        match it {
            Reg::Term(it) | Reg::Pointer(it, _) => {
                self.is_set(state, *it)?;
                Ok(*it)
            }
            Reg::Lane(it, is_fine) => {
                self.must(state, *is_fine, &|| {
                    "a lane's index is in the vector".into()
                });
                self.is_set(state, *it)?;
                Ok(*it)
            }
            Reg::Undef | Reg::Poison if self.is_learning => {
                Ok(self.m.terms.constant(0, self.scalar_bits(ty)))
            }
            Reg::Undef | Reg::Poison => failed("LLVM computes with a value that isn't there"),
            Reg::Private(_) => Err("computing with the address of an `alloca`".into()),
            Reg::Lanes(_) | Reg::Struct(_) => Err("computing with several values".into()),
        }
    }

    fn lanes_of(&mut self, state: &mut State, ty: &Ty, it: &Operand) -> Step<Vec<T>> {
        match self.operand(state, ty, it)? {
            Reg::Lanes(all) => all.iter().map(|it| self.as_number(state, ty, it)).collect(),
            it => Ok(vec![self.as_number(state, ty, &it)?]),
        }
    }

    fn give(&mut self, line: &Line, it: Reg) -> Step<()> {
        let index = line.result.ok_or("a result without a register")?;
        self.registers[index] = Some(it);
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

    /// A valid address alone cannot authorize a memory access. The learning
    /// pass may not have paired the pointer's spill slot yet.
    pub fn dereference(
        &mut self,
        state: &State,
        provenance: Option<Provenance>,
        verb: &str,
    ) -> Step<Option<T>> {
        let why = || format!("LLVM {verb} through a pointer without provenance");
        match provenance {
            Some(p) => {
                self.must(state, p.valid, &why);
                Ok(Some(p.origin))
            }
            None if self.is_learning => Ok(None),
            None => failed(why()),
        }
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
                let destination = self.operand(state, &Ty::Pointer, to)?;
                let Reg::Pointer(to, provenance) = destination else {
                    return failed("LLVM stores to no address");
                };
                let origin = self.dereference(state, provenance, "stores")?;
                let it = self.operand(state, ty, value)?;
                let bytes = self.bytes_of(ty, &it)?;
                if bytes
                    .pieces()
                    .iter()
                    .any(|it| matches!(it.1, Piece::Narrow(_)))
                {
                    return Err("writing bits that fill no byte".into());
                }
                let align = align.map_or_else(|| own_align(ty, self.m.llvm.target), Ok)?;
                self.reaches(state, to, bytes.len(), align, true, origin)?;
                Ok(Write { to, bytes })
            }
            Instruction::Call {
                callee: Operand::Global(name, 0),
                arguments,
                is_fast: false,
                ..
            } if WRITERS.iter().any(|it| self.writer(it) == *name) => {
                let destination = self.operand(state, &Ty::Pointer, &arguments[0].value.1)?;
                let Reg::Pointer(to, provenance) = destination else {
                    return failed("LLVM writes to no address");
                };
                let origin = self.dereference(state, provenance, "writes")?;
                let size = arguments.get(2).ok_or("a call that writes no bytes")?;
                let size = self.number(state, &size.value.0, &size.value.1)?;
                let Some(size) = self.m.terms.known(size).map(|it| it as u64) else {
                    return failed(
                        "LLVM writes an unknown number of bytes where MIR writes a value",
                    );
                };
                let bytes = if name.starts_with("llvm.memset") {
                    self.filled(state, arguments, size)?
                } else {
                    self.copied(state, &arguments[1], size)?
                };
                if name.starts_with("llvm.memcpy")
                    && let Reg::Pointer(from, Some(_)) =
                        self.operand(state, &Ty::Pointer, &arguments[1].value.1)?
                {
                    let is_fine = self.are_apart(from, to, size)?;
                    self.must(state, is_fine, &|| {
                        "`memcpy` between places that don't overlap".into()
                    });
                }
                self.reaches(state, to, size, arguments[0].align, true, origin)?;
                Ok(Write { to, bytes })
            }
            _ => failed("LLVM doesn't write where MIR does"),
        }
    }

    /// Whether two places of this size share no byte. For LLVM's `memcpy` MIR never needs them to be one.
    fn are_apart(&mut self, a: T, b: T, size: u64) -> Step<T> {
        let size = self.m.terms.number(size)?;
        let [after, before] = [(a, b), (b, a)].map(|(a, b)| {
            let distance = self.m.terms.sub(a, b);
            self.m.terms.at_most(false, size, distance)
        });
        Ok(self.m.terms.and(after, before))
    }

    fn filled(&mut self, state: &mut State, arguments: &[Argument], size: u64) -> Step<Rope> {
        let (ty, byte) = &arguments[1].value;
        let byte = self.number(state, ty, byte)?;
        let mut rope = Rope::new();
        rope.push(size, Piece::Fill(byte));
        Ok(rope)
    }

    /// The bytes that a copy reads.
    fn copied(&mut self, state: &mut State, from: &Argument, size: u64) -> Step<Rope> {
        match self.operand(state, &Ty::Pointer, &from.value.1)? {
            Reg::Private(it) => self.read_private(state, &it, size, from.align),
            Reg::Pointer(it, provenance) => {
                let origin = self.dereference(state, provenance, "copies")?;
                self.is_set(state, it)?;
                self.read(state, it, size, from.align, origin)
            }
            _ => failed("LLVM copies from no address"),
        }
    }

    fn read(
        &mut self,
        state: &mut State,
        from: T,
        size: u64,
        align: u64,
        origin: Option<T>,
    ) -> Step<Rope> {
        if state.is_writing {
            return Err("reading memory between two writes of one value".into());
        }
        let space = self.reaches(state, from, size, align, false, origin)?;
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
        origin: Option<T>,
    ) -> Step<Option<crate::term::Space>> {
        let is_aligned = self.m.terms.is_aligned(address, align);
        self.must(state, is_aligned, &|| {
            format!("an address is aligned to {align}")
        });
        if size == 0 {
            return Ok(None);
        }
        self.accessed(state, address, size, is_write)?;
        self.may_touch(state, address, size, is_write, origin)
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
                let size = stored_bytes(ty, self.m.llvm.target)?;
                let align = align.map_or_else(|| own_align(ty, self.m.llvm.target), Ok)?;
                let bytes = match self.operand(state, &Ty::Pointer, from)? {
                    Reg::Private(it) => self.read_private(state, &it, size, align)?,
                    Reg::Pointer(it, provenance) => {
                        let origin = self.dereference(state, provenance, "loads")?;
                        self.is_set(state, it)?;
                        self.read(state, it, size, align, origin)?
                    }
                    _ => return failed("LLVM loads from no address"),
                };
                let it = self.register_of(ty, &bytes)?;
                if range.is_some() || *nonnull {
                    let it = self.as_number(state, ty, &it)?;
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
                let destination = self.operand(state, &Ty::Pointer, to)?;
                let Reg::Private(to) = destination else {
                    if !self.is_learning && matches!(destination, Reg::Pointer(_, None)) {
                        return failed("LLVM stores through a pointer without provenance");
                    }
                    return Ok(false);
                };
                let it = self.operand(state, ty, value)?;
                let bytes = self.bytes_of(ty, &it)?;
                let align = align.map_or_else(|| own_align(ty, self.m.llvm.target), Ok)?;
                self.write_private(state, &to, bytes, align)?;
            }
            Instruction::Step(size, from, (ty, index)) => {
                let index = self.number(state, ty, index)?;
                // LLVM cuts an index to the width of an address, or extends its sign.
                let index = self.resize(index, true, self.m.terms.word());
                let more = self.m.terms.times(index, (*size).into());
                let it = match self.operand(state, &Ty::Pointer, from)? {
                    Reg::Private(it) => {
                        let more = self.m.terms.known(more);
                        let more = more.ok_or("an unknown place in an `alloca`")?;
                        Reg::Private(moved(it, signed(more, self.m.terms.word()) as i64))
                    }
                    Reg::Pointer(from, provenance) => {
                        Reg::Pointer(self.m.terms.add(from, more), provenance)
                    }
                    Reg::Undef => Reg::Undef,
                    _ => return Err("a step from no address".into()),
                };
                self.give(line, it)?;
            }
            Instruction::Binary(op, flags, ty, a, b) => {
                let it = self.each(state, ty, &[a, b], |walk, state, it| {
                    Ok(walk.integer_binary(state, *op, *flags, it[0], it[1]))
                })?;
                self.give(line, it)?;
            }
            Instruction::BinaryFloats(op, ty, a, b) => {
                let it = self.each(state, ty, &[a, b], |walk, _, it| {
                    Ok(walk.float_binary(*op, it[0], it[1]))
                })?;
                self.give(line, it)?;
            }
            Instruction::Compare(how, ty, a, b) => {
                let it = self.each(state, ty, &[a, b], |walk, _, it| {
                    Ok(walk.compare(*how, it[0], it[1]))
                })?;
                self.give(line, it)?;
            }
            Instruction::CompareFloats(how, ty, a, b) => {
                let it = self.each(state, ty, &[a, b], |walk, _, it| {
                    Ok(walk.compare_floats(*how, it[0], it[1]))
                })?;
                self.give(line, it)?;
            }
            Instruction::Negate(ty, a) => {
                let it = self.each(state, ty, &[a], |walk, _, it| {
                    let width = walk.m.terms.width(it[0]);
                    let sign = walk.m.terms.constant(1 << (width - 1), width);
                    Ok(walk.m.terms.binary(Op::Xor, it[0], sign))
                })?;
                self.give(line, it)?;
            }
            // Pointer conversions are paired with the MIR operation that
            // authorizes them. A spare inttoptr cannot create a pointer.
            Instruction::Cast(Cast::PtrToInt | Cast::PtrToAddr | Cast::IntToPtr, ..) => {
                return Ok(false);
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
            Instruction::ExtractElement(ty, whole, (own, index)) => {
                let index = self.number(state, own, index)?;
                let Reg::Lanes(all) = self.operand(state, ty, whole)? else {
                    return Err("a lane of no vector".into());
                };
                let known = self.m.terms.known(index);
                let it = match known.and_then(|it| all.get(usize::try_from(it).ok()?)) {
                    Some(it) => it.clone(),
                    None => {
                        // Past the end it is poison, which only an arm of a `select` may be that isn't taken.
                        let mut lanes = Vec::new();
                        for it in &all {
                            lanes.push(self.as_number(state, ty, it)?);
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
                        Reg::Lane(it, is_inside)
                    }
                };
                self.give(line, it)?;
            }
            Instruction::InsertElement(ty, whole, (own, part), (of, index)) => {
                let index = self.number(state, of, index)?;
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
            // It never returns, so MIR has to stop there too.
            Instruction::Call {
                callee: Operand::Global(name, 0),
                ..
            } if name == "llvm.trap" => return Ok(false),
            // Its text is empty, so it changes nothing. That is only hidden from the optimizer.
            Instruction::Hide(_) => {}
            Instruction::Call {
                callee: Operand::Global(name, 0),
                arguments,
                result,
                is_fast: false,
                ..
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
                let block = &self.code.blocks[index];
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

    /// Consume exactly the pointer cast requested by MIR. This is an event
    /// even if its result is unused: only ptrtoint exposes the pointer.
    pub fn pointer_cast(&mut self, state: &mut State, how: Cast, expected: T) -> Step<Reg> {
        let line = self.next(state)?;
        let word = self.m.llvm.target.word();
        let (input, output) = if how == Cast::IntToPtr {
            (&word, &Ty::Pointer)
        } else {
            (&Ty::Pointer, &word)
        };
        let Instruction::Cast(op, _, (from, value), to) = &line.does else {
            return failed(format!(
                "missing provenance operation `{how}` before {}",
                line.text
            ));
        };
        if (*op, from, to) != (how, input, output) {
            return failed(format!(
                "expected `{how}` for pointer provenance, found {}",
                line.text
            ));
        }
        let operand = self.operand(state, from, value)?;
        let bits = self.as_number(state, from, &operand)?;
        self.same(state, expected, bits, &|| {
            format!("the result of `{how}` has another address")
        })?;
        let result = match how {
            Cast::IntToPtr => {
                let origin = state.exposed_origins.get(&bits).copied().flatten();
                Reg::Pointer(bits, origin)
            }
            Cast::PtrToInt => {
                if let Reg::Pointer(_, Some(origin)) = operand {
                    let entry = state.exposed_origins.entry(bits).or_insert(Some(origin));
                    if *entry != Some(origin) {
                        *entry = None;
                    }
                }
                Reg::Term(bits)
            }
            Cast::PtrToAddr => Reg::Term(bits),
            _ => return Err("not a pointer cast".into()),
        };
        self.give(line, result)?;
        state.at.1 += 1;
        Ok(operand)
    }

    /// WithAddr computes an offset from the original pointer and steps
    /// from that same pointer. Check the base before arithmetic cancels it.
    pub fn with_addr(&mut self, state: &mut State, base: T, address: T) -> Step<()> {
        let pointer = self.pointer_cast(state, Cast::PtrToAddr, base)?;
        let subtract = self.line(state)?;
        let Instruction::Binary(Integer::Sub, ..) = &subtract.does else {
            return failed("WithAddr needs a pointer difference");
        };
        self.silent(state, subtract)?;
        let step = self.line(state)?;
        let Instruction::Step(1, from, _) = &step.does else {
            return failed("WithAddr needs getelementptr to preserve provenance");
        };
        if self.operand(state, &Ty::Pointer, from)? != pointer {
            return failed("WithAddr changed the base pointer provenance");
        }
        self.silent(state, step)?;
        let result = step.result.ok_or("WithAddr without a result")?;
        let bits = self.number(state, &Ty::Pointer, &Operand::Register(result))?;
        self.same(state, address, bits, &|| "the result of WithAddr".into())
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
        if from.lane_type() == &Ty::Pointer || to.lane_type() == &Ty::Pointer {
            return Err(format!("no rule for `{how}` with pointers").into());
        }
        if how == Cast::Bitcast && from.lanes() != to.lanes() {
            let bits = self.lanes_of(state, from, a)?;
            let whole = self.m.terms.concat(&bits);
            let bits = to.lane_bits(self.m.llvm.target)?;
            return Ok(match to.lanes() {
                None => Reg::Term(whole),
                Some(count) => {
                    let lane = |at| Reg::Term(self.m.terms.extract(whole, at * bits, bits));
                    Reg::Lanes((0..count).map(lane).collect())
                }
            });
        }
        if how == Cast::Bitcast {
            if from.lane_bits(self.m.llvm.target)? != to.lane_bits(self.m.llvm.target)? {
                return Err("bitcast to another size".into());
            }
            return self.operand(state, from, a);
        }
        let width = to.lane_bits(self.m.llvm.target)?;
        self.each(state, from, &[a], |walk, state, it| {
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
                    let is_signed = how == Cast::FpToSi;
                    let op = match is_signed {
                        true => Float::ToSigned,
                        false => Float::ToUnsigned,
                    };
                    let goal = walk.m.terms.fits_float(a, is_signed, width);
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
            return self.pick(state, conditions[0], a, b);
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
        // One that may be poison is only taken where it isn't.
        let opposite = self.m.terms.not(condition);
        let a = self.taken(state, condition, a);
        let b = self.taken(state, opposite, b);
        Ok(match (a, b) {
            (Reg::Term(a), Reg::Term(b)) => Reg::Term(self.m.terms.pick(condition, a, b)),
            (Reg::Pointer(a, x), Reg::Pointer(b, y)) => {
                let address = self.m.terms.pick(condition, a, b);
                let origin = Provenance::pick(&mut self.m.terms, condition, x, y);
                Reg::Pointer(address, origin)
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

    /// An arm of a `select`, which has to be fine only where the `select` takes it.
    fn taken(&mut self, state: &State, condition: T, it: Reg) -> Reg {
        let Reg::Lane(it, is_fine) = it else {
            return it;
        };
        let mut within = state.clone();
        if self.given(&mut within, condition).is_ok() {
            self.must(&within, is_fine, &|| {
                "a lane's index is in the vector".into()
            });
        }
        Reg::Term(it)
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
        // The parser has already checked this for every call. Keep the walk's
        // local error useful when a synthetic instruction is constructed.
        self.m.llvm.check_intrinsic(full)?;
        let name = full.strip_prefix("llvm.").unwrap_or(full);
        let first = name.split('.').next().unwrap_or(name);
        match first {
            "memcpy" | "memmove" | "memset" => {
                if self.number(state, &Ty::Int(1), &arguments[3].value.1)?
                    != self.m.terms.bit(false)
                {
                    return Err("a volatile copy".into());
                }
                let Reg::Private(to) = self.operand(state, &Ty::Pointer, &arguments[0].value.1)?
                else {
                    return Ok(false);
                };
                let (ty, size) = &arguments[2].value;
                let size = self.number(state, ty, size)?;
                let size = self
                    .m
                    .terms
                    .known(size)
                    .ok_or("an unknown number of bytes in an `alloca`")?
                    as u64;
                let bytes = match first {
                    "memset" => self.filled(state, arguments, size)?,
                    _ => self.copied(state, &arguments[1], size)?,
                };
                if first == "memcpy"
                    && let Reg::Private(from) =
                        self.operand(state, &Ty::Pointer, &arguments[1].value.1)?
                    && may_overlap(&from, &to, size)
                {
                    return failed("`memcpy` between places that overlap");
                }
                self.write_private(state, &to, bytes, arguments[0].align)?;
                return Ok(true);
            }
            "lifetime" => return Ok(false),
            // It only says that a loop waits.
            "x86" if name == "x86.sse2.pause" => return Ok(true),
            "aarch64"
                if full == "llvm.aarch64.isb"
                    && self.m.llvm.target.is_arm()
                    && *result == Ty::Void
                    && matches!(
                        arguments,
                        [Argument {
                            value: (Ty::Int(32), crate::llvm::Operand::Number(15)),
                            ..
                        }]
                    ) =>
            {
                return Ok(true);
            }
            "assume" => {
                let it = self.number(state, &Ty::Int(1), &arguments[0].value.1)?;
                self.must(state, it, &|| "`llvm.assume` of what holds".into());
                return Ok(true);
            }
            "threadlocal" => {
                let it = self.operand(state, &Ty::Pointer, &arguments[0].value.1)?;
                self.give(line, it)?;
                return Ok(true);
            }
            "memcmp" | "mir2llvm_compare_bytes" => {
                let [left, right, count] = arguments else {
                    return failed("a comparison without two pointers and a length");
                };
                let size = self.number(state, &count.value.0, &count.value.1)?;
                let a = self.run_pointer(state, left, size, None)?;
                let b = self.run_pointer(state, right, size, None)?;
                let all = vec![self.m.in_space(state.space), a, b, size];
                // C's own takes no null pointer, also for no bytes. We never call it for none.
                if first == "memcmp" {
                    for (it, what) in [
                        (all[1], "`memcmp`'s first pointer isn't null"),
                        (all[2], "`memcmp`'s second pointer isn't null"),
                        (all[3], "`memcmp` has bytes to compare"),
                    ] {
                        let zero = self.m.terms.zero();
                        let is_zero = self.m.terms.equal(it, zero);
                        let goal = self.m.terms.not(is_zero);
                        self.must(state, goal, &|| what.into());
                    }
                }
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
        let ty = &arguments
            .first()
            .ok_or_else(|| format!("no rule for `{full}`"))?
            .value
            .0;
        let operands: Vec<&Operand> = arguments.iter().map(|it| &it.value.1).collect();
        if let Some(op) = name.strip_prefix("vector.reduce.") {
            let lanes = self.lanes_of(state, ty, operands[0])?;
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
        if (name.starts_with("minimum.") || name.starts_with("maximum."))
            && (name.ends_with("f32") || name.ends_with("f64"))
        {
            let [a, b] = operands.as_slice() else {
                return Err(format!("wrong operands for {full}").into());
            };
            let a = self.lanes_of(state, ty, a)?;
            let b = self.lanes_of(state, ty, b)?;
            if a.len() != b.len() {
                return Err(format!("wrong lane count for {full}").into());
            }
            let width = result.lane_bits(self.m.llvm.target)?;
            let is_min = name.starts_with("minimum");
            let terms = &mut self.m.terms;
            let all = a
                .into_iter()
                .zip(b)
                .map(|(a, b)| {
                    let a_nan = terms.float(crate::term::Float::IsNan, vec![a], 1);
                    let b_nan = terms.float(crate::term::Float::IsNan, vec![b], 1);
                    let is_nan = terms.or(a_nan, b_nan);
                    let equal = terms.float(crate::term::Float::Equal, vec![a, b], 1);
                    let a_sign = terms.extract(a, width - 1, 1);
                    let tie = if is_min { a_sign } else { terms.not(a_sign) };
                    let ordered = terms.float(
                        crate::term::Float::Less,
                        if is_min { vec![a, b] } else { vec![b, a] },
                        1,
                    );
                    let tie = terms.and(equal, tie);
                    let takes_a = terms.or(ordered, tie);
                    let finite = terms.pick(takes_a, a, b);
                    // An operand's NaN, and not the canonical one: whoever needs that has to ask for it.
                    let nan = terms.pick(a_nan, a, b);
                    terms.pick(is_nan, nan, finite)
                })
                .collect::<Vec<_>>();
            self.give(
                line,
                match result.lanes() {
                    Some(_) => Reg::Lanes(all.into_iter().map(Reg::Term).collect()),
                    None => Reg::Term(all.into_iter().next().ok_or("no float lanes")?),
                },
            )?;
            return Ok(true);
        }
        if full.starts_with("llvm.")
            && matches!(
                name,
                "x86.bmi.pdep.32" | "x86.bmi.pdep.64" | "x86.bmi.pext.32" | "x86.bmi.pext.64"
            )
        {
            let [a, b] = operands.as_slice() else {
                return Err("wrong BMI2 operands".into());
            };
            let a = self.number(state, ty, a)?;
            let b = self.number(state, ty, b)?;
            let value = self.m.terms.move_bits(a, b, name.contains("pdep"));
            self.give(line, Reg::Term(value))?;
            return Ok(true);
        }
        if full.starts_with("llvm.") && matches!(name, "x86.pclmulqdq" | "aarch64.neon.pmull64") {
            let (a, b) = match (name, operands.as_slice()) {
                ("x86.pclmulqdq", [a, b, which]) => {
                    let which = self.number(state, &Ty::Int(8), which)?;
                    let which = self
                        .m
                        .terms
                        .known(which)
                        .ok_or("pclmulqdq without a constant selector")?;
                    let a = self.lanes_of(state, ty, a)?;
                    let b = self.lanes_of(state, ty, b)?;
                    (
                        *a.get((which & 1) as usize).ok_or("wrong pclmulqdq lane")?,
                        *b.get(((which >> 4) & 1) as usize)
                            .ok_or("wrong pclmulqdq lane")?,
                    )
                }
                ("aarch64.neon.pmull64", [a, b]) => {
                    (self.number(state, ty, a)?, self.number(state, ty, b)?)
                }
                _ => return Err("wrong carryless product operands".into()),
            };
            let halves = self.m.terms.carryless(a, b);
            let value = self.m.terms.concat(&halves);
            let width = result.lane_bits(self.m.llvm.target)?;
            let lanes = (0..result.lanes().ok_or("a carryless product without lanes")?)
                .map(|i| Reg::Term(self.m.terms.extract(value, i * width, width)))
                .collect();
            self.give(line, Reg::Lanes(lanes))?;
            return Ok(true);
        }
        if full.starts_with("llvm.")
            && (name.starts_with("x86.sha256") || name.starts_with("aarch64.crypto.sha256"))
        {
            let mut args = Vec::new();
            for operand in operands {
                let words: [T; 4] = self
                    .lanes_of(state, ty, operand)?
                    .try_into()
                    .map_err(|_| "wrong SHA-256 lane count")?;
                args.push(words);
            }
            let terms = &mut self.m.terms;
            let words = match (name, args.as_slice()) {
                ("x86.sha256rnds2", [[h, g, d, c], [f, e, b, a], sums]) => {
                    let mut state = [*a, *b, *c, *d, *e, *f, *g, *h];
                    for &sum in &sums[..2] {
                        state = terms.sha_round(state, sum)
                    }
                    [state[5], state[4], state[1], state[0]]
                }
                ("aarch64.crypto.sha256h" | "aarch64.crypto.sha256h2", [first, second, sums]) => {
                    let high = name.ends_with("h2");
                    let ([a, b, c, d], [e, f, g, h]) = if high {
                        (*second, *first)
                    } else {
                        (*first, *second)
                    };
                    let mut state = [a, b, c, d, e, f, g, h];
                    for &sum in sums {
                        state = terms.sha_round(state, sum)
                    }
                    let offset = if high { 4 } else { 0 };
                    std::array::from_fn(|i| state[offset + i])
                }
                ("x86.sha256msg1" | "aarch64.crypto.sha256su0", [a, b]) => {
                    let next = [a[1], a[2], a[3], b[0]];
                    std::array::from_fn(|i| terms.schedule_start(a[i], next[i]))
                }
                ("x86.sha256msg2", [partial, last]) => terms.finish_schedule(*partial, *last),
                ("aarch64.crypto.sha256su1", [start, middle, last]) => {
                    let w7 = [middle[1], middle[2], middle[3], last[0]];
                    let partial = std::array::from_fn(|i| terms.add(start[i], w7[i]));
                    terms.finish_schedule(partial, *last)
                }
                _ => return Err(format!("no rule for {name} with these operands").into()),
            };
            self.give(line, Reg::Lanes(words.into_iter().map(Reg::Term).collect()))?;
            return Ok(true);
        }
        if matches!(
            full,
            "llvm.x86.ssse3.pshuf.b.128"
                | "llvm.aarch64.neon.tbl1.v8i8"
                | "llvm.aarch64.neon.tbl1.v16i8"
                | "llvm.wasm.swizzle"
        ) {
            // `check_intrinsic` has already checked the target and its features.
            let pshuf = full == "llvm.x86.ssse3.pshuf.b.128";
            let count = if full == "llvm.aarch64.neon.tbl1.v8i8" {
                8
            } else {
                16
            };
            let bytes = |n| Ty::Vector(n, Box::new(Ty::Int(8)));
            let [table, indices] = arguments else {
                return Err(format!("wrong operands for {full}").into());
            };
            if table.value.0 != bytes(16)
                || indices.value.0 != bytes(count)
                || *result != bytes(count)
            {
                return Err(format!("unsupported signature for {full}").into());
            }
            let table = self.lanes_of(state, ty, &table.value.1)?;
            let indices = self.lanes_of(state, result, &indices.value.1)?;
            if table.len() != 16 || indices.len() != count as usize {
                return Err(format!("wrong number of lanes for {full}").into());
            }
            let terms = &mut self.m.terms;
            let zero = terms.constant(0, 8);
            let end = terms.constant(16, 8);
            let mut lanes = Vec::new();
            for index in indices {
                // PSHUFB ignores bits 4..6. TBL and wasm use the full unsigned byte.
                let at = if pshuf {
                    terms.extract(index, 0, 4)
                } else {
                    index
                };
                let found = terms.look_up(&table, at).ok_or("a vector without lanes")?;
                let byte = if pshuf {
                    let off = terms.extract(index, 7, 1);
                    terms.pick(off, zero, found)
                } else {
                    let inside = terms.less(false, index, end);
                    terms.pick(inside, found, zero)
                };
                lanes.push(Reg::Term(byte));
            }
            self.give(line, Reg::Lanes(lanes))?;
            return Ok(true);
        }
        if let Some((sign, how)) = overflowing(name) {
            let a = self.lanes_of(state, ty, operands[0])?;
            let b = self.lanes_of(state, ty, operands[1])?;
            let (mut low, mut flags) = (Vec::new(), Vec::new());
            for (a, b) in a.into_iter().zip(b) {
                low.push(Reg::Term(match how {
                    Arithmetic::Add => self.m.terms.add(a, b),
                    Arithmetic::Sub => self.m.terms.sub(a, b),
                    Arithmetic::Mul => self.m.terms.binary(Op::Mul, a, b),
                }));
                flags.push(Reg::Term(self.m.terms.overflows(how, sign, a, b)));
            }
            let parts = [low, flags].map(|mut it| match ty.lanes() {
                Some(_) => Reg::Lanes(it),
                None => it.swap_remove(0),
            });
            self.give(line, Reg::Struct(parts.into()))?;
            return Ok(true);
        }
        // The last operand of these is a flag, and of one type.
        let flag = match first {
            "abs" | "ctlz" | "cttz" => {
                let it = self.number(state, &Ty::Int(1), operands[1])?;
                Some(self.m.terms.known(it) == Some(1))
            }
            _ => None,
        };
        let own = if flag.is_some() {
            &operands[..1]
        } else {
            &operands[..]
        };
        let width = result.lane_bits(self.m.llvm.target)?;
        let it = self.each(state, ty, own, |walk, state, it| {
            let own = walk.m.terms.width(it[0]);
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

    /// A bulk operation may have a dynamic length. An empty run needs
    /// no provenance. For a comparison find a matching MIR read, while
    /// a copy or fill has a specific MIR operand for each run.
    pub(super) fn run_pointer(
        &mut self,
        state: &mut State,
        argument: &Argument,
        size: T,
        expected: Option<Option<Provenance>>,
    ) -> Step<T> {
        let Reg::Pointer(address, provenance) =
            self.operand(state, &Ty::Pointer, &argument.value.1)?
        else {
            return failed("a run of bytes without a pointer");
        };
        self.is_set(state, address)?;
        if self.is_learning {
            return Ok(address);
        }
        let terms = &mut self.m.terms;
        let zero = terms.zero();
        let empty = terms.equal(size, zero);
        let goal = if let Some(p) = provenance {
            let allowed = if let Some(own) = expected {
                match own {
                    Some(mir) => {
                        let same = terms.origin_matches(mir.origin, p.origin);
                        terms.and(mir.valid, same)
                    }
                    None => terms.bit(false),
                }
            } else {
                let mut any = terms.bit(false);
                for region in state.regions.iter().rev() {
                    let Some(mir) = region.provenance else {
                        continue;
                    };
                    let same = terms.equal(address, region.address);
                    let fits = terms.at_most(false, size, region.size);
                    let both = terms.and(same, fits);
                    let matches = terms.origin_matches(mir.origin, p.origin);
                    let valid = terms.and(mir.valid, matches);
                    let allowed = terms.and(both, valid);
                    any = terms.or(any, allowed);
                    if terms.is_true(any) {
                        break;
                    }
                }
                any
            };
            let valid = terms.and(p.valid, allowed);
            terms.or(empty, valid)
        } else {
            empty
        };
        self.must(state, goal, &|| {
            "LLVM accesses bytes through a pointer without matching provenance".into()
        });
        Ok(address)
    }

    // ---- A loop that fills an array

    /// `mir2llvm` writes an array of one value as a loop, whose shape is always this. It only writes to an `alloca`, so MIR sees one
    /// value.
    fn fill(&mut self, state: &mut State, index: usize, own: &str) -> Step<()> {
        let wrong = || Stop::Refused("a loop of another shape than one that fills an array".into());
        let [phi, step, middle @ .., add, test, branch] = &self.code.blocks[index][..] else {
            return Err(wrong());
        };
        let from = self.code.labels.iter().find(|it| *it.1 == state.at.0);
        let from = from.ok_or_else(wrong)?.0;
        let (Instruction::Phi(Ty::Int(bits), ways), Some(round)) = (&phi.does, phi.result) else {
            return Err(wrong());
        };
        let next = add.result.ok_or_else(wrong)?;
        let is_even = matches!(&ways[..], [(Operand::Number(0), first), (Operand::Register(it), second)]
            if first == from && second == own && *it == next);
        let Instruction::Step(1, base, (Ty::Int(step_bits), Operand::Register(by))) = &step.does
        else {
            return Err(wrong());
        };
        let (
            Instruction::Binary(
                op,
                flags,
                Ty::Int(add_bits),
                Operand::Register(old),
                Operand::Number(size),
            ),
            Instruction::Compare(
                how,
                Ty::Int(test_bits),
                Operand::Register(new),
                Operand::Number(total),
            ),
            Instruction::Branch(Operand::Register(done), end, again),
        ) = (&add.does, &test.does, &branch.does)
        else {
            return Err(wrong());
        };
        // The reader takes a step by a word or by 64 bits, so the index never wraps before the end of an object.
        let is_shape = is_even
            && [add_bits, test_bits, step_bits]
                .iter()
                .all(|it| *it == bits)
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
        let owner = std::mem::replace(&mut state.objects[target].owner, crate::walk::Owner::Result);
        state.objects.push(crate::walk::Object {
            owner: crate::walk::Owner::Own,
            size,
            align,
            bytes: Rope::hole(size).into(),
            bound: None,
            narrow: None,
        });
        // The index is only for the address.
        self.registers[round] = Some(Reg::Poison);
        let at = step.result.ok_or_else(wrong)?;
        self.registers[at] = Some(Reg::Private(Private::At(scratch, 0)));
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
        state.objects[target].owner = owner;
        let all = (*one.bytes).clone().repeat(&mut self.m.terms, total / size);
        self.write_private(state, &Private::At(target, offset), all, 1)?;
        self.goes_to(state, end)
    }
}

fn overflowing(name: &str) -> Option<(bool, Arithmetic)> {
    let (first, rest) = name.split_once(".with.overflow.")?;
    rest.starts_with(['i', 'v']).then_some(())?;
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
