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
    /// Collect byte ranges of initialized scalar fields and enum tags inside
    /// an aggregate, leaving padding, `MaybeUninit`, and enum payloads free.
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
            _ => {
                if let Some(fields) = self.m.fields(ty)? {
                    let shape = self.shape(ty)?;
                    for (field, &at) in fields.into_iter().zip(&shape.offsets[0]) {
                        self.aggregate_leaves(field, offset + at, out)?;
                    }
                } else {
                    let (at, len) = self.shape(ty)?.tag;
                    if len != 0 {
                        out.push((offset + at, len));
                    }
                }
            }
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

    pub(super) fn join_pointers(
        &mut self,
        state: &mut State,
        ways: &[State],
        objects: &HashSet<usize>,
        locals: &BTreeSet<usize>,
        pairs: &[(usize, Vec<usize>)],
    ) -> Step<()> {
        let mut tracked_objects = BTreeSet::new();
        for way in ways {
            slots(way, objects, &mut tracked_objects)?;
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
        }
        // Learning must propagate metadata too. The body can copy a joined
        // pointer into another slot before the back edge.
        if tracked_objects.is_empty() && tracked_locals.is_empty() {
            return Ok(());
        }
        // Relate enum discriminants and initialized scalar leaves (such as a
        // slice's sibling length) to the selected predecessor, never padding or holes.
        let mut fields = Vec::new();
        for &local in locals {
            if let Some(Value::Bytes(bytes)) = state.locals[local].clone() {
                let mut leaves = Vec::new();
                self.aggregate_leaves(self.types[local], 0, &mut leaves)?;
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
            for &local in locals {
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

/// An enum payload only needs permission on variants containing a pointer in the slot.
/// Re-evaluate the tag in each incoming state, including the back edge.
#[derive(Clone)]
struct Payload {
    local: usize,
    tag: (u64, u64),
    variants: Vec<u128>,
}

impl Payload {
    fn active(&self, terms: &mut Terms, state: &State) -> Step<T> {
        let Some(Value::Bytes(bytes)) = &state.locals[self.local] else {
            return Err("a loop loses its enum payload".into());
        };
        let (at, len) = self.tag;
        let (tag, holes) = bytes.part(terms, at, len)?.whole(terms)?;
        if !holes.is_empty() {
            return Err("a loop loses its enum tag".into());
        }
        let mut active = terms.bit(false);
        for &number in &self.variants {
            let value = terms.constant(number, terms.width(tag));
            let matches = terms.equal(tag, value);
            active = terms.or(active, matches);
        }
        Ok(active)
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
        if let Some(payload) = &self.payload {
            let active = payload.active(terms, state)?;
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
    fn payload(
        &mut self,
        pairs: &[(usize, Vec<usize>)],
        (index, at, len): Slot,
    ) -> Step<Option<Payload>> {
        let Some((local, start)) = self.paired_slot(pairs, (index, at, len))? else {
            return Ok(None);
        };
        let ty = self.types[local];
        let shape = self.shape(ty)?;
        if shape.untagged.is_some() || shape.tags.len() < 2 {
            return Ok(None);
        }
        let word = self.m.llvm.target.pointer_bytes();
        let mut variants = Vec::new();
        if len == word {
            for (variant, number) in shape.tagged() {
                for field in 0..shape.offsets[variant].len() {
                    let (field_ty, offset) = self.field(ty, variant, field)?;
                    if start >= offset && self.m.has_pointer_at(field_ty, start - offset)? {
                        variants.push(number);
                        break;
                    }
                }
            }
        }
        Ok(Some(Payload {
            local,
            tag: shape.tag,
            variants,
        }))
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
        for slot @ (index, at, len) in tracked {
            let paired = self.paired_slot(pairs, slot)?;
            let payload = self.payload(pairs, slot)?;
            let terms = &mut self.m.terms;
            let bytes = entry.objects[index].bytes.part(terms, at, len)?;
            let (old, incoming) = incoming(terms, &bytes)?;
            // Give scratch slots no header permission. If learning missed
            // a use, verification will reject the read through that pointer.
            let validity = match incoming {
                _ if !self.is_learning && !written.carried.contains(&index) => Validity::Never,
                None if payload
                    .as_ref()
                    .is_some_and(|p| entry.locals[p.local].is_some()) =>
                {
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
            header.pointers.insert(slot, invariant);
        }
        self.check_pointers(entry, &header, "on entry")?;
        Ok(header)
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
