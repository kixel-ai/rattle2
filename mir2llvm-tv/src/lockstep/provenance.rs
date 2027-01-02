//! The bytes of a renewed pointer describe its address only. Preserve the
//! separate permission to dereference it across joins and loop iterations,
//! keeping MIR pointer bases and LLVM origins paired by identity.

use crate::rope::{Provenance, Rope};
use crate::term::{T, Terms};
use crate::walk::{LoopWrites, Part, Slot, State, Step, Value, Walk};
use rattle_ir::types::{Id, Type};
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::rc::Rc;

fn slots(state: &State, objects: &HashSet<usize>, slots: &mut BTreeSet<Slot>) -> Step<()> {
    for &index in objects {
        let bytes = &state.objects[index].bytes;
        if bytes.has_pointer_cycle() {
            return Err("renewing a repeated array with pointer provenance".into());
        }
        slots.extend(bytes.pointers().map(|(at, len, ..)| (index, at, len)));
    }
    Ok(())
}

// A different variant can have a smaller field here. Missing bytes
// cannot supply any provenance. The renewed slot itself must be whole.
fn incoming(terms: &mut Terms, bytes: &Rope) -> Step<(T, Option<Provenance>)> {
    let (address, holes) = bytes.whole(terms)?;
    let provenance = if holes.is_empty() {
        bytes.provenance(terms, address)
    } else {
        None
    };
    Ok((address, provenance))
}

fn mir_incoming(
    terms: &mut Terms,
    state: &State,
    local: usize,
    mir_at: u64,
    len: u64,
) -> Step<Option<Provenance>> {
    match &state.locals[local] {
        Some(Value::Pointer(_, p)) if mir_at == 0 => Ok(*p),
        Some(Value::Bytes(bytes)) => {
            let part = bytes.part(terms, mir_at, len)?;
            Ok(incoming(terms, &part)?.1)
        }
        _ => Ok(None),
    }
}

fn restore(
    terms: &mut Terms,
    state: &mut State,
    (index, at, len): Slot,
    address: T,
    provenance: Option<Provenance>,
) -> Step<()> {
    let bytes = Rc::make_mut(&mut state.objects[index].bytes);
    if bytes.part(terms, at, len)?.is_hole() {
        return Ok(());
    }
    let mut pointer = Rope::new();
    pointer.push_pointer(terms, address, provenance);
    Ok(bytes.write(terms, at, &pointer)?)
}

fn restore_opaque(
    terms: &mut Terms,
    state: &mut State,
    (index, at, len): Slot,
    address: T,
    provenance: Option<Provenance>,
) -> Step<()> {
    let bytes = Rc::make_mut(&mut state.objects[index].bytes);
    if bytes.part(terms, at, len)?.is_hole() {
        return Ok(());
    }
    let mut word = Rope::new();
    word.push_opaque(terms, address, provenance);
    Ok(bytes.write(terms, at, &word)?)
}

fn restore_mir(
    terms: &mut Terms,
    state: &mut State,
    local: usize,
    mir_at: u64,
    len: u64,
    address: T,
    provenance: Option<Provenance>,
) -> Step<()> {
    match &mut state.locals[local] {
        Some(Value::Pointer(it, p)) if mir_at == 0 => {
            debug_assert_eq!(*it, address);
            *p = provenance;
            Ok(())
        }
        Some(Value::Bytes(bytes)) => {
            if bytes.part(terms, mir_at, len)?.is_hole() {
                return Ok(());
            }
            let mut pointer = Rope::new();
            pointer.push_pointer(terms, address, provenance);
            Ok(bytes.write(terms, mir_at, &pointer)?)
        }
        _ => Ok(()),
    }
}

/// All slots and guards must choose the *same* predecessor, even when
/// multiple ways have indistinguishable facts. The last way is the default.
struct Choice {
    take: T,
    holds: T,
}

impl Walk<'_, '_> {
    /// Collect byte ranges of initialized scalar fields and enum tags across
    /// all variants of an aggregate, leaving padding and `MaybeUninit` free.
    /// Per-arm hole checks skip bytes that an inactive variant did not set.
    fn aggregate_leaves(&mut self, ty: Id, offset: u64, out: &mut Vec<(u64, u64)>) -> Step<()> {
        if let Some(scalar) = self.m.scalar(ty) {
            out.push((offset, scalar.bytes));
            return Ok(());
        }
        match self.m.types.get(ty).clone() {
            Type::Array(element, count) if count <= 4 => {
                let size = self.shape(element)?.size;
                if size != 0 {
                    for index in 0..count {
                        self.aggregate_leaves(element, offset + index * size, out)?;
                    }
                }
            }
            Type::Named(path, arguments) => {
                let shape = self.shape(ty)?;
                let (at, len) = shape.tag;
                if len != 0 {
                    out.push((offset + at, len));
                }
                let variants = self.m.types.variants(&path, &arguments)?;
                for (fields, offsets) in variants.iter().zip(&shape.offsets) {
                    for (&field, &field_at) in fields.iter().zip(offsets) {
                        self.aggregate_leaves(field, offset + field_at, out)?;
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn paired_slot(
        &mut self,
        pairs: &[(usize, Vec<usize>)],
        (index, at, _): Slot,
    ) -> Step<Option<(usize, u64)>> {
        let Some((local, part)) = pairs
            .iter()
            .find_map(|(local, pair)| pair.iter().position(|&it| it == index).map(|i| (*local, i)))
        else {
            return Ok(None);
        };
        let ty = self.types[local];
        let start = at
            + match self.parts_of(ty)?[part] {
                Part::Leaf(leaf) => leaf.offset,
                Part::Whole(_) => 0,
            };
        Ok(Some((local, start)))
    }

    fn object_slot(
        &mut self,
        pairs: &[(usize, Vec<usize>)],
        local: usize,
        mir_at: u64,
        len: u64,
    ) -> Step<Option<Slot>> {
        let Some((_, pair)) = pairs.iter().find(|(it, _)| *it == local) else {
            return Ok(None);
        };
        let parts = self.parts_of(self.types[local])?;
        for (part, &index) in parts.iter().zip(pair) {
            let (start, size) = match part {
                Part::Leaf(leaf) => (leaf.offset, leaf.bytes()),
                Part::Whole(size) => (0, *size),
            };
            if start <= mir_at && mir_at + len <= start + size {
                return Ok(Some((index, mir_at - start, len)));
            }
        }
        Ok(None)
    }

    pub(super) fn join_pointers(
        &mut self,
        state: &mut State,
        ways: &[State],
        objects: &HashSet<usize>,
        locals: &BTreeSet<usize>,
        pairs: &[(usize, Vec<usize>)],
    ) -> Step<()> {
        let mut tracked_objects = BTreeSet::new();
        let mut opaque_objects = BTreeSet::new();
        for way in ways {
            slots(way, objects, &mut tracked_objects)?;
            for &index in objects {
                opaque_objects.extend(
                    way.objects[index]
                        .bytes
                        .opaque_slots()
                        .map(|(at, len)| (index, at, len)),
                );
            }
        }
        let mut candidate_locals: BTreeSet<usize> = locals.clone();
        candidate_locals.extend(pairs.iter().map(|(local, _)| *local));
        let word = self.m.llvm.target.pointer_bytes();
        let mut tracked_locals: BTreeMap<usize, BTreeSet<(u64, u64)>> = BTreeMap::new();
        for &local in &candidate_locals {
            for way in ways {
                match &way.locals[local] {
                    Some(Value::Pointer(..)) => {
                        tracked_locals.entry(local).or_default().insert((0, word));
                    }
                    Some(Value::Bytes(bytes)) => {
                        if bytes.has_pointer_cycle() {
                            return Err("renewing a repeated array with pointer provenance".into());
                        }
                        for (at, len, ..) in bytes.pointers() {
                            tracked_locals.entry(local).or_default().insert((at, len));
                        }
                    }
                    _ => {}
                }
            }
            // Include every type-declared pointer offset of renewed locals so
            // opaque slices, selected slices, and integer-punned LLVM slots are
            // always joined on both sides instead of falling through.
            if state.locals[local].is_some() {
                for at in self.m.pointer_offsets(self.types[local])? {
                    tracked_locals.entry(local).or_default().insert((at, word));
                }
            }
        }
        // Keep LLVM object slots and paired MIR local slots in lockstep.
        let initial_objects: Vec<Slot> = tracked_objects.iter().copied().collect();
        for slot in initial_objects {
            if let Some((local, mir_at)) = self.paired_slot(pairs, slot)? {
                tracked_locals
                    .entry(local)
                    .or_default()
                    .insert((mir_at, slot.2));
            }
        }
        for (&local, mir_slots) in &tracked_locals {
            for &(mir_at, len) in mir_slots {
                if let Some(slot) = self.object_slot(pairs, local, mir_at, len)? {
                    tracked_objects.insert(slot);
                }
            }
        }
        opaque_objects.retain(|slot| !tracked_objects.contains(slot));
        // Keep outer-loop `Validity::Never` tracking across joins iff at least one arm
        // still carries the unmodified outer-header tag; clear it once every arm overwrote it.
        let renewed_never: Vec<Slot> = state
            .never_slots
            .keys()
            .copied()
            .filter(|slot| objects.contains(&slot.0))
            .collect();
        for slot in renewed_never {
            let Some(payload) = self.payload(pairs, slot)? else {
                state.never_slots.remove(&slot);
                continue;
            };
            let terms = &mut self.m.terms;
            let mut still_never = false;
            for way in ways {
                if let Some(&outer_active) = way.never_slots.get(&slot)
                    && payload.active(terms, way)? == Some(outer_active)
                {
                    still_never = true;
                    break;
                }
            }
            if still_never && let Some(active) = payload.active(terms, state)? {
                state.never_slots.insert(slot, active);
            } else {
                state.never_slots.remove(&slot);
            }
        }
        // Learning must propagate metadata too. The body can copy a joined
        // pointer into another slot before the back edge.
        if tracked_objects.is_empty() && opaque_objects.is_empty() && tracked_locals.is_empty() {
            return Ok(());
        }
        // Relate enum discriminants and initialized scalar leaves (such as a
        // slice's sibling length) to the selected predecessor, never padding or holes.
        let mut fields = Vec::new();
        for &local in &candidate_locals {
            if let Some(Value::Bytes(bytes)) = state.locals[local].clone() {
                let mut leaves = Vec::new();
                self.aggregate_leaves(self.types[local], 0, &mut leaves)?;
                leaves.sort_unstable();
                leaves.dedup();
                let terms = &mut self.m.terms;
                for (at, len) in leaves {
                    let (value, holes) = bytes.part(terms, at, len)?.whole(terms)?;
                    if holes.is_empty() {
                        fields.push((local, at, len, value));
                    }
                }
            }
        }
        let terms = &mut self.m.terms;
        let mut choices = Vec::new();
        for (i, way) in ways.iter().enumerate() {
            let take = if i + 1 == ways.len() {
                terms.bit(true)
            } else {
                terms.variable(1)
            };
            let mut holds = terms.bit(true);
            for &fact in &way.facts {
                if !state.known.contains(&fact) {
                    holds = terms.and(holds, fact);
                }
            }
            for &local in &candidate_locals {
                let pair = match (&state.locals[local], &way.locals[local]) {
                    (Some(Value::Scalar(new)), Some(Value::Scalar(old)))
                    | (Some(Value::Pointer(new, _)), Some(Value::Pointer(old, _))) => {
                        Some((*new, *old))
                    }
                    _ => None,
                };
                if let Some((new, old)) = pair {
                    let same = terms.equal(new, old);
                    holds = terms.and(holds, same);
                }
            }
            for &(local, at, len, new) in &fields {
                if let Some(Value::Bytes(bytes)) = &way.locals[local] {
                    let part = bytes.part(terms, at, len)?;
                    if !part.is_hole() {
                        let (old, holes) = part.whole(terms)?;
                        if holes.is_empty() {
                            let same = terms.equal(new, old);
                            holds = terms.and(holds, same);
                        }
                    }
                }
            }
            choices.push(Choice { take, holds });
        }
        for slot @ (index, at, len) in tracked_objects {
            let (new, _) = state.objects[index].bytes.pointer_at(terms, at, len)?;
            let mut provenance = None;
            for (way, choice) in ways.iter().zip(&mut choices).rev() {
                let bytes = way.objects[index].bytes.part(terms, at, len)?;
                let (old, incoming) = incoming(terms, &bytes)?;
                if !bytes.is_hole() {
                    let same = terms.equal(new, old);
                    choice.holds = terms.and(choice.holds, same);
                }
                provenance = Provenance::pick(terms, choice.take, incoming, provenance);
            }
            restore(terms, state, slot, new, provenance)?;
        }
        for slot @ (index, at, len) in opaque_objects {
            let (new, _) = state.objects[index].bytes.pointer_at(terms, at, len)?;
            let mut provenance = None;
            for (way, choice) in ways.iter().zip(&mut choices).rev() {
                let bytes = way.objects[index].bytes.part(terms, at, len)?;
                let (old, incoming) = incoming(terms, &bytes)?;
                if !bytes.is_hole() {
                    let same = terms.equal(new, old);
                    choice.holds = terms.and(choice.holds, same);
                }
                provenance = Provenance::pick(terms, choice.take, incoming, provenance);
            }
            restore_opaque(terms, state, slot, new, provenance)?;
        }
        for (local, mir_slots) in tracked_locals {
            match state.locals[local].clone() {
                Some(Value::Pointer(new, _)) => {
                    let mut provenance = None;
                    for (way, choice) in ways.iter().zip(&mut choices).rev() {
                        let incoming = match &way.locals[local] {
                            Some(Value::Pointer(old, p)) => {
                                let same = terms.equal(new, *old);
                                choice.holds = terms.and(choice.holds, same);
                                *p
                            }
                            _ => None,
                        };
                        provenance = Provenance::pick(terms, choice.take, incoming, provenance);
                    }
                    state.locals[local] = Some(Value::Pointer(new, provenance));
                }
                Some(Value::Bytes(new_bytes)) => {
                    for (at, len) in mir_slots {
                        let (new, _) = new_bytes.pointer_at(terms, at, len)?;
                        let mut provenance = None;
                        for (way, choice) in ways.iter().zip(&mut choices).rev() {
                            let incoming = match &way.locals[local] {
                                Some(Value::Bytes(bytes)) => {
                                    let part = bytes.part(terms, at, len)?;
                                    let (old, p) = incoming(terms, &part)?;
                                    if !part.is_hole() {
                                        let same = terms.equal(new, old);
                                        choice.holds = terms.and(choice.holds, same);
                                    }
                                    p
                                }
                                _ => None,
                            };
                            provenance = Provenance::pick(terms, choice.take, incoming, provenance);
                        }
                        restore_mir(terms, state, local, at, len, new, provenance)?;
                    }
                }
                _ => {}
            }
        }
        let mut relation = terms.bit(false);
        for choice in choices.into_iter().rev() {
            relation = terms.pick(choice.take, choice.holds, relation);
        }
        self.given(state, relation)
    }
}

#[derive(Clone, Copy, Default)]
enum Validity {
    #[default]
    Always,
    Nonzero,
    Never,
}

/// Recursive predicate for whether a pointer slot within an aggregate is active.
/// Covers arbitrary nesting of structs, arrays, `MaybeUninit`, explicitly tagged
/// enums, and niche (`untagged`) enums.
#[derive(Clone)]
enum PayloadCond {
    Always,
    Never,
    Switch {
        tag: (u64, u64),
        /// `(tag_value, inner)` for tagged/guest variants that hold a pointer at this slot.
        tagged: Vec<(u128, PayloadCond)>,
        /// `(all_guest_tags, inner)` for a niche enum's untagged host variant.
        host: Option<(Vec<u128>, Box<PayloadCond>)>,
    },
}

impl PayloadCond {
    /// Returns `Ok(None)` if an active tag byte is a hole (uninitialized),
    /// short-circuiting inner enum tags when an outer guard is already `false`.
    fn eval(&self, terms: &mut Terms, bytes: &Rope) -> Step<Option<T>> {
        match self {
            PayloadCond::Always => Ok(Some(terms.bit(true))),
            PayloadCond::Never => Ok(Some(terms.bit(false))),
            PayloadCond::Switch {
                tag: (at, len),
                tagged,
                host,
            } => {
                let (tag, holes) = bytes.part(terms, *at, *len)?.whole(terms)?;
                if !holes.is_empty() {
                    return Ok(None);
                }
                let mut active = terms.bit(false);
                for (number, inner) in tagged {
                    let value = terms.constant(*number, terms.width(tag));
                    let matches = terms.equal(tag, value);
                    if !terms.is_false(matches) {
                        let Some(inner_active) = inner.eval(terms, bytes)? else {
                            return Ok(None);
                        };
                        let branch = terms.and(matches, inner_active);
                        active = terms.or(active, branch);
                    }
                }
                if let Some((guests, inner)) = host {
                    let mut is_host = terms.bit(true);
                    for &guest in guests {
                        let value = terms.constant(guest, terms.width(tag));
                        let same = terms.equal(tag, value);
                        let other = terms.not(same);
                        is_host = terms.and(is_host, other);
                    }
                    if !terms.is_false(is_host) {
                        let Some(inner_active) = inner.eval(terms, bytes)? else {
                            return Ok(None);
                        };
                        let branch = terms.and(is_host, inner_active);
                        active = terms.or(active, branch);
                    }
                }
                Ok(Some(active))
            }
        }
    }
}

/// An enum payload only needs permission on variants containing a pointer in the slot.
/// Re-evaluate the tag in each incoming state, including the back edge.
#[derive(Clone)]
struct Payload {
    local: usize,
    cond: PayloadCond,
}

impl Payload {
    /// Returns `Ok(None)` when the local is unset or an active tag byte is a hole.
    fn active(&self, terms: &mut Terms, state: &State) -> Step<Option<T>> {
        let Some(Value::Bytes(bytes)) = &state.locals[self.local] else {
            return Ok(None);
        };
        self.cond.eval(terms, bytes)
    }
}

#[derive(Clone, Default)]
struct Invariant {
    payload: Option<Payload>,
    validity: Validity,
    /// Fixed origin for unpaired LLVM-only slots; paired slots use their
    /// renewed header address as base and match LLVM against MIR by identity.
    base: Option<T>,
    paired: Option<(usize, u64)>,
}

impl Invariant {
    fn at(&self, terms: &mut Terms, state: &State, address: T) -> Step<Option<Provenance>> {
        let mut valid = match self.validity {
            Validity::Always => terms.bit(true),
            Validity::Nonzero => {
                let zero = terms.constant(0, terms.width(address));
                let null = terms.equal(address, zero);
                terms.not(null)
            }
            Validity::Never => return Ok(None),
        };
        if let Some(payload) = &self.payload
            && let Some(active) = payload.active(terms, state)?
        {
            valid = terms.and(valid, active);
        }
        Ok(Some(Provenance {
            origin: self.base.unwrap_or(address),
            valid,
        }))
    }
}

#[derive(Clone)]
pub(super) struct Header {
    objects: HashSet<usize>,
    pairs: Vec<(usize, Vec<usize>)>,
    pointers: BTreeMap<Slot, Invariant>,
}

impl Walk<'_, '_> {
    fn variant_payload_cond(
        &mut self,
        ty: Id,
        variant: usize,
        base: u64,
        start: u64,
    ) -> Step<PayloadCond> {
        let count = self.shape(ty)?.offsets[variant].len();
        for field in 0..count {
            let (field_ty, offset) = self.field(ty, variant, field)?;
            let field_base = base + offset;
            let field_size = self.shape(field_ty)?.size;
            if field_base <= start && start < field_base + field_size {
                return self.find_payload_cond(field_ty, field_base, start);
            }
        }
        Ok(PayloadCond::Never)
    }

    /// Build the exact active-variant predicate for a pointer slot at `start`,
    /// descending through structs, arrays, `MaybeUninit`, tagged enums, and niche enums.
    fn find_payload_cond(&mut self, ty: Id, base: u64, start: u64) -> Step<PayloadCond> {
        match self.m.types.get(ty).clone() {
            Type::RawPointer | Type::NonNull => {
                return Ok(if base == start {
                    PayloadCond::Always
                } else {
                    PayloadCond::Never
                });
            }
            Type::MaybeUninit(inner) => return self.find_payload_cond(inner, base, start),
            Type::Array(element, count) => {
                let size = self.shape(element)?.size;
                if size > 0 && start >= base {
                    let index = (start - base) / size;
                    if index < count {
                        return self.find_payload_cond(element, base + index * size, start);
                    }
                }
                return Ok(PayloadCond::Never);
            }
            Type::Named(..) => {}
            _ => return Ok(PayloadCond::Never),
        }
        let shape = self.shape(ty)?;
        if shape.tag.1 == 0 {
            let Some(only) = shape.untagged else {
                return Ok(PayloadCond::Never);
            };
            return self.variant_payload_cond(ty, only, base, start);
        }
        let tag = (base + shape.tag.0, shape.tag.1);
        let tagged_variants: Vec<(usize, u128)> = shape.tagged().collect();
        let all_guests: Vec<u128> = tagged_variants.iter().map(|&(_, n)| n).collect();
        let mut tagged = Vec::new();
        for (variant, number) in tagged_variants {
            let inner = self.variant_payload_cond(ty, variant, base, start)?;
            if !matches!(inner, PayloadCond::Never) {
                tagged.push((number, inner));
            }
        }
        let host = if let Some(host_variant) = shape.untagged {
            let inner = self.variant_payload_cond(ty, host_variant, base, start)?;
            if !matches!(inner, PayloadCond::Never) {
                Some((all_guests, Box::new(inner)))
            } else {
                None
            }
        } else {
            None
        };
        if tagged.is_empty() && host.is_none() {
            return Ok(PayloadCond::Never);
        }
        Ok(PayloadCond::Switch { tag, tagged, host })
    }

    fn payload(
        &mut self,
        pairs: &[(usize, Vec<usize>)],
        (index, at, len): Slot,
    ) -> Step<Option<Payload>> {
        let Some((local, start)) = self.paired_slot(pairs, (index, at, len))? else {
            return Ok(None);
        };
        let word = self.m.llvm.target.pointer_bytes();
        if len != word {
            return Ok(None);
        }
        let cond = self.find_payload_cond(self.types[local], 0, start)?;
        Ok(match cond {
            PayloadCond::Switch { .. } => Some(Payload { local, cond }),
            PayloadCond::Always | PayloadCond::Never => None,
        })
    }

    pub(super) fn loop_pointers(
        &mut self,
        state: &mut State,
        entry: &State,
        objects: HashSet<usize>,
        written: &LoopWrites,
        pairs: &[(usize, Vec<usize>)],
    ) -> Step<Header> {
        let mut header = Header {
            objects,
            pairs: pairs.to_vec(),
            pointers: BTreeMap::new(),
        };
        let mut tracked = BTreeSet::new();
        slots(entry, &header.objects, &mut tracked)?;
        tracked.extend(
            written
                .pointers
                .iter()
                .filter(|slot| header.objects.contains(&slot.0)),
        );
        // Also track every type-declared pointer slot of renewed paired locals so
        // integer-punned (`Piece::Term`), `memset` (`Piece::Fill`), and opaque-slice
        // (`Piece::Slice`/`Piece::Opaque`) slots are always checked on entry and back edges.
        let word = self.m.llvm.target.pointer_bytes();
        for &(local, _) in pairs {
            if state.locals[local].is_some() {
                for at in self.m.pointer_offsets(self.types[local])? {
                    if let Some(slot) = self.object_slot(pairs, local, at, word)? {
                        tracked.insert(slot);
                    }
                }
            }
        }
        for slot @ (index, at, len) in tracked {
            let paired = self.paired_slot(pairs, slot)?;
            let payload = self.payload(pairs, slot)?;
            let terms = &mut self.m.terms;
            let bytes = entry.objects[index].bytes.part(terms, at, len)?;
            let (old, llvm_incoming) = incoming(terms, &bytes)?;
            // For a paired slot, stale LLVM bytes left behind by a smaller inactive
            // enum variant cannot supply provenance when MIR's slot is a hole/non-pointer.
            let incoming = match paired {
                Some((local, mir_at)) => {
                    match (
                        mir_incoming(terms, entry, local, mir_at, len)?,
                        llvm_incoming,
                    ) {
                        (Some(mp), Some(lp)) => Some(Provenance {
                            origin: lp.origin,
                            valid: terms.and(mp.valid, lp.valid),
                        }),
                        _ => None,
                    }
                }
                None => llvm_incoming,
            };
            // Give scratch slots no header permission. If learning missed
            // a use, verification will reject the read through that pointer.
            // When entry carries no provenance, promote an enum-guarded slot to
            // Always/Nonzero unless its tag is a hole, syntactically active, or
            // still carries an enclosing loop header's `Validity::Never` tag;
            // `check_pointers("on entry")` discharges inactive joined tags from `state.facts`.
            let entry_tag = match &payload {
                Some(payload) => payload.active(terms, entry)?,
                None => None,
            };
            let entry_never =
                entry_tag.is_some_and(|cond| entry.never_slots.get(&slot) == Some(&cond));
            let validity = match incoming {
                _ if !self.is_learning && !written.is_carried(slot) => Validity::Never,
                None if entry_tag.is_some_and(|cond| !terms.is_true(cond)) && !entry_never => {
                    if written.nullable.contains(&slot) {
                        Validity::Nonzero
                    } else {
                        Validity::Always
                    }
                }
                None if terms.known(old) != Some(0) => Validity::Never,
                Some(p) if terms.is_true(p.valid) && !written.nullable.contains(&slot) => {
                    Validity::Always
                }
                _ => Validity::Nonzero,
            };
            let base = if paired.is_some() {
                None
            } else {
                incoming.map(|p| p.origin)
            };
            let invariant = Invariant {
                validity,
                base,
                payload,
                paired,
            };
            let (new, _) = state.objects[index].bytes.pointer_at(terms, at, len)?;
            let provenance = invariant.at(terms, state, new)?;
            restore(terms, state, slot, new, provenance)?;
            if let Some((local, mir_at)) = paired {
                restore_mir(terms, state, local, mir_at, len, new, provenance)?;
            }
            if matches!(validity, Validity::Never)
                && let Some(payload) = &invariant.payload
                && let Some(active) = payload.active(terms, state)?
            {
                state.never_slots.insert(slot, active);
            } else {
                state.never_slots.remove(&slot);
            }
            header.pointers.insert(slot, invariant);
        }
        self.check_pointers(entry, &header, "on entry")?;
        Ok(header)
    }

    pub(super) fn note_loop_back_edge(
        &mut self,
        state: &State,
        label: &str,
        header: &Header,
    ) -> Step<()> {
        let mut new_pointers = Vec::new();
        let mut new_nullable = Vec::new();
        {
            let Some(written) = self.notes.loops.get(label) else {
                return Err("a loop has no record".into());
            };
            for &index in &written.objects {
                let Some(object) = state.objects.get(index) else {
                    continue;
                };
                for (at, len, ..) in object.bytes.pointers() {
                    new_pointers.push((index, at, len));
                }
            }
        }
        // Inspect every tracked header pointer slot even when the back edge
        // wrote non-pointer bytes (e.g. a null pointer stored as `i64 0`).
        // For enum-guarded slots, downgrade to `Nonzero` when the pointer variant
        // is syntactically active and the stored pointer is not unconditionally
        // valid (including `select(cond, valid_ptr, null)`), or when an explicit
        // null without provenance is written while the variant can be active;
        // joined inactive variants (whose tags exclude the pointer variant via
        // `state.facts`) stay `Always` + `payload`.
        for (&slot @ (index, at, len), invariant) in &header.pointers {
            let Some(object) = state.objects.get(index) else {
                continue;
            };
            let terms = &mut self.m.terms;
            let bytes = object.bytes.part(terms, at, len)?;
            let (address, p) = incoming(terms, &bytes)?;
            let mark = match &invariant.payload {
                Some(payload) => match payload.active(terms, state)? {
                    Some(cond) if terms.is_false(cond) => false,
                    Some(cond) if terms.is_true(cond) => p.is_none_or(|p| !terms.is_true(p.valid)),
                    _ => terms.known(address) == Some(0) && p.is_none(),
                },
                None => p.is_none_or(|p| !terms.is_true(p.valid)),
            };
            if mark {
                new_nullable.push(slot);
            }
        }
        let written = self
            .notes
            .loops
            .get_mut(label)
            .ok_or("a loop has no record")?;
        written.pointers.extend(new_pointers);
        written.nullable.extend(new_nullable);
        Ok(())
    }

    pub(super) fn check_pointers(
        &mut self,
        state: &State,
        header: &Header,
        where_: &str,
    ) -> Step<()> {
        if self.is_learning {
            return Ok(());
        }
        let mut tracked = BTreeSet::new();
        slots(state, &header.objects, &mut tracked)?;
        tracked.extend(header.pointers.keys());
        for slot @ (index, at, len) in tracked {
            let invariant = match header.pointers.get(&slot) {
                Some(it) => it.clone(),
                None => Invariant {
                    paired: self.paired_slot(&header.pairs, slot)?,
                    ..Invariant::default()
                },
            };
            let terms = &mut self.m.terms;
            let bytes = state.objects[index].bytes.part(terms, at, len)?;
            let (address, llvm_incoming) = incoming(terms, &bytes)?;
            let Some(required) = invariant.at(terms, state, address)? else {
                continue;
            };
            let has_origin = if let Some((local, mir_at)) = invariant.paired {
                let mir_incoming = mir_incoming(terms, state, local, mir_at, len)?;
                match (mir_incoming, llvm_incoming) {
                    (Some(mp), Some(lp)) => {
                        let same = terms.origin_matches(mp.origin, lp.origin);
                        let valid = terms.and(mp.valid, lp.valid);
                        terms.and(valid, same)
                    }
                    _ => terms.bit(false),
                }
            } else {
                match llvm_incoming {
                    Some(lp) => {
                        let same = terms.origin_matches(required.origin, lp.origin);
                        terms.and(lp.valid, same)
                    }
                    None => terms.bit(false),
                }
            };
            let not_required = terms.not(required.valid);
            let goal = terms.or(not_required, has_origin);
            self.must(state, goal, &|| {
                format!("a loop loses pointer provenance {where_} in object {index} at byte {at}")
            });
        }
        Ok(())
    }
}
