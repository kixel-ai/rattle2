//! The bytes of a renewed pointer describe its address only. Preserve the
//! separate permission to dereference it across joins and loop iterations.

use crate::rope::{Provenance, Rope};
use crate::term::{T, Terms};
use crate::walk::{LoopWrites, Part, Slot, State, Step, Value, Walk};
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

/// All slots and guards must choose the *same* predecessor, even when
/// multiple ways have indistinguishable facts. The last way is the default.
struct Choice {
    take: T,
    holds: T,
}

impl Walk<'_, '_> {
    pub(super) fn join_pointers(
        &mut self,
        state: &mut State,
        ways: &[State],
        objects: &HashSet<usize>,
        locals: &BTreeSet<usize>,
    ) -> Step<()> {
        let mut tracked = BTreeSet::new();
        for way in ways {
            slots(way, objects, &mut tracked)?;
        }
        // Learning must propagate metadata too. The body can copy a joined
        // pointer into another slot before the back edge.
        if tracked.is_empty() {
            return Ok(());
        }
        // A discriminant can guard a pointer payload just as a separate
        // boolean local can. Relate only the tag, never padding or holes.
        let mut tags = Vec::new();
        for &local in locals {
            if let Some(Value::Bytes(bytes)) = &state.locals[local] {
                let (at, len) = self.shape(self.types[local])?.tag;
                if len != 0 {
                    let terms = &mut self.m.terms;
                    let (tag, holes) = bytes.part(terms, at, len)?.whole(terms)?;
                    if holes.is_empty() {
                        tags.push((local, at, len, tag));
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
                if let (Some(Value::Scalar(new)), Some(Value::Scalar(old))) =
                    (&state.locals[local], &way.locals[local])
                {
                    let same = terms.equal(*new, *old);
                    holds = terms.and(holds, same);
                }
            }
            for &(local, at, len, new) in &tags {
                if let Some(Value::Bytes(bytes)) = &way.locals[local] {
                    let (old, holes) = bytes.part(terms, at, len)?.whole(terms)?;
                    if holes.is_empty() {
                        let same = terms.equal(new, old);
                        holds = terms.and(holds, same);
                    }
                }
            }
            choices.push(Choice { take, holds });
        }
        for slot @ (index, at, len) in tracked {
            let (new, _) = state.objects[index].bytes.pointer_at(terms, at, len)?;
            let mut provenance = None;
            for (way, choice) in ways.iter().zip(&mut choices).rev() {
                let bytes = way.objects[index].bytes.part(terms, at, len)?;
                let (old, mut incoming) = incoming(terms, &bytes)?;
                let same = terms.equal(new, old);
                choice.holds = terms.and(choice.holds, same);
                // Rename a pointer based on its own MIR region together with
                // that region. An unrelated base must remain distinct.
                if let Some(p) = &mut incoming {
                    let own = terms.origin_matches(old, p.origin, true);
                    p.origin = terms.pick(own, new, p.origin);
                }
                provenance = Provenance::pick(terms, choice.take, incoming, provenance);
            }
            restore(terms, state, slot, new, provenance)?;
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

/// An enum payload only needs permission on variants containing the slot.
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
    /// None means the pointer's own address, including for plain bytes.
    base: Option<T>,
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
    pointers: BTreeMap<Slot, Invariant>,
}

impl Walk<'_, '_> {
    fn payload(
        &mut self,
        pairs: &[(usize, Vec<usize>)],
        (index, at, len): Slot,
    ) -> Step<Option<Payload>> {
        let Some((local, part)) = pairs
            .iter()
            .find_map(|(local, pair)| pair.iter().position(|&it| it == index).map(|i| (*local, i)))
        else {
            return Ok(None);
        };
        let ty = self.types[local];
        let shape = self.shape(ty)?;
        if shape.untagged.is_some() || shape.tags.len() < 2 {
            return Ok(None);
        }
        let start = at
            + match self.parts_of(ty)?[part] {
                Part::Leaf(leaf) => leaf.offset,
                Part::Whole(_) => 0,
            };
        let mut variants = Vec::new();
        for (variant, number) in shape.tagged() {
            for field in 0..shape.offsets[variant].len() {
                let (ty, offset) = self.field(ty, variant, field)?;
                if offset <= start && start + len <= offset + self.shape(ty)?.size {
                    variants.push(number);
                    break;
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
                    Validity::Always
                }
                None if terms.known(old) != Some(0) => Validity::Never,
                Some(p) if terms.is_true(p.valid) && !written.nullable.contains(&slot) => {
                    Validity::Always
                }
                _ => Validity::Nonzero,
            };
            // A select of a pointer and null can be self-based exactly
            // where it is valid. Check that implication below on entry too.
            let base = incoming.map(|p| p.origin).filter(|&origin| {
                let own = terms.origin_matches(old, origin, true);
                terms.is_false(own)
            });
            let invariant = Invariant {
                validity,
                base,
                payload,
            };
            let (new, _) = state.objects[index].bytes.pointer_at(terms, at, len)?;
            let provenance = invariant.at(terms, state, new)?;
            restore(terms, state, slot, new, provenance)?;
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
        // Include explicit pointers first seen on the back edge. All other
        // slots have the implicit invariant of plain, self-origin bytes.
        let mut tracked = BTreeSet::new();
        slots(state, &header.objects, &mut tracked)?;
        tracked.extend(header.pointers.keys());
        for slot @ (index, at, len) in tracked {
            let plain = Invariant::default();
            let invariant = header.pointers.get(&slot).unwrap_or(&plain);
            let terms = &mut self.m.terms;
            let bytes = state.objects[index].bytes.part(terms, at, len)?;
            let (address, incoming) = incoming(terms, &bytes)?;
            let Some(required) = invariant.at(terms, state, address)? else {
                continue;
            };
            let has_origin = match incoming {
                Some(p) => {
                    // An advancing cursor can change its offset while retaining
                    // its base. A fixed foreign base must match exactly.
                    let same =
                        terms.origin_matches(required.origin, p.origin, invariant.base.is_none());
                    terms.and(p.valid, same)
                }
                None => terms.bit(false),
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
