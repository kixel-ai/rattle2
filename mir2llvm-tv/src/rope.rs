//! Runs of bytes, as the pieces that they were written in. A value of 4 KiB that was copied is one piece here.

use crate::term::{Node, Space, T, Terms};
use std::rc::Rc;

/// The most bytes that one term has.
pub const MOST: u64 = 16;

/// A pointer is based on this origin only on paths where `valid` holds.
/// In particular, changing its address never changes either term.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Provenance {
    pub origin: T,
    pub valid: T,
}

impl Provenance {
    pub fn new(terms: &mut Terms, origin: T) -> Self {
        Self {
            origin,
            valid: terms.bit(true),
        }
    }

    pub fn pick(terms: &mut Terms, condition: T, a: Option<Self>, b: Option<Self>) -> Option<Self> {
        let (origin, valid) = match (a, b) {
            (Some(a), Some(b)) => (
                terms.pick(condition, a.origin, b.origin),
                terms.pick(condition, a.valid, b.valid),
            ),
            (Some(a), None) => (a.origin, terms.and(condition, a.valid)),
            (None, Some(b)) => {
                let opposite = terms.not(condition);
                (b.origin, terms.and(opposite, b.valid))
            }
            (None, None) => return None,
        };
        Some(Self { origin, valid })
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Piece {
    Term(T),
    /// A spilled pointer with explicit provenance metadata. Never collapsed
    /// into plain `Term` bytes so joins and loops always see it.
    Pointer(T, Option<Provenance>),
    /// Opaque memory bytes selected between arms, keeping slice provenance
    /// without marking untyped integer bytes as explicit pointer slots.
    Opaque(T, Option<Provenance>),
    /// Bytes of a space, from an address and an offset. Only `opaque = true`
    /// (memory loads, parameters, call results) may supply pointer provenance;
    /// renewed join/loop placeholders use `opaque = false` so untracked slots
    /// fail closed with `None` provenance.
    Slice(Space, T, i64, bool),
    /// This byte in each.
    Fill(T),
    /// These bytes over and over.
    Cycle(Rc<Rope>),
    /// MIR says nothing of these bytes, or LLVM never wrote them.
    Hole,
    /// A register whose bits don't fill its bytes, as LLVM stores one. Only a load of the same type gives it back.
    Narrow(T),
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Rope {
    pieces: Vec<(u64, Piece)>,
}

impl Rope {
    pub fn new() -> Rope {
        Rope::default()
    }

    pub fn hole(len: u64) -> Rope {
        let mut rope = Rope::new();
        rope.push(len, Piece::Hole);
        rope
    }

    pub fn slice(space: Space, address: T, offset: i64, len: u64) -> Rope {
        let mut rope = Rope::new();
        rope.push(len, Piece::Slice(space, address, offset, true));
        rope
    }

    /// Unknown bytes for a renewed join/loop placeholder: never grants default pointer provenance.
    pub fn raw_slice(space: Space, address: T, offset: i64, len: u64) -> Rope {
        let mut rope = Rope::new();
        rope.push(len, Piece::Slice(space, address, offset, false));
        rope
    }

    pub fn term(terms: &Terms, it: T) -> Rope {
        let mut rope = Rope::new();
        rope.push_term(terms, it);
        rope
    }

    pub fn len(&self) -> u64 {
        self.pieces.iter().map(|it| it.0).sum()
    }

    pub fn is_empty(&self) -> bool {
        self.pieces.is_empty()
    }

    pub fn pieces(&self) -> &[(u64, Piece)] {
        &self.pieces
    }

    pub fn is_hole(&self) -> bool {
        self.pieces.iter().all(|it| it.1 == Piece::Hole)
    }

    pub fn push(&mut self, len: u64, piece: Piece) {
        if len == 0 {
            return;
        }
        if let Some(last) = self.pieces.last_mut() {
            let is_one = match (&last.1, &piece) {
                (Piece::Hole, Piece::Hole) => true,
                (Piece::Slice(a, at, from, op1), Piece::Slice(b, other, to, op2)) => {
                    a == b && at == other && from + last.0 as i64 == *to && op1 == op2
                }
                (Piece::Fill(a), Piece::Fill(b)) => a == b,
                _ => false,
            };
            if is_one {
                last.0 += len;
                return;
            }
        }
        self.pieces.push((len, piece));
    }

    /// Adds non-pointer register bytes. Never promotes integer loads into `Piece::Slice`.
    pub fn push_term(&mut self, terms: &Terms, it: T) {
        let parts = match terms.node(it) {
            Node::Concat(parts) if parts.iter().all(|&it| terms.width(it).is_multiple_of(8)) => {
                &parts[..]
            }
            _ => &[it],
        };
        for &part in parts {
            let len = u64::from(terms.width(part) / 8);
            self.push(len, Piece::Term(part));
        }
    }

    fn push_pairing_term(&mut self, terms: &Terms, it: T) {
        let parts = match terms.node(it) {
            Node::Concat(parts) if parts.iter().all(|&it| terms.width(it).is_multiple_of(8)) => {
                &parts[..]
            }
            _ => &[it],
        };
        for &part in parts {
            let len = u64::from(terms.width(part) / 8);
            match terms.node(part) {
                Node::Load(space, address, offset) => {
                    self.push(len, Piece::Slice(*space, *address, *offset, true))
                }
                _ => self.push(len, Piece::Term(part)),
            }
        }
    }

    pub fn append(&mut self, more: &Rope) {
        for (len, piece) in &more.pieces {
            self.push(*len, piece.clone());
        }
    }

    /// Normalize pointers and loaded terms for matching locals to LLVM allocas.
    /// Use this representation only to score candidate pairs, never for a load.
    pub fn for_pairing(&self, terms: &Terms) -> Rope {
        let mut bytes = Rope::new();
        for (len, piece) in &self.pieces {
            match piece {
                Piece::Pointer(address, _) | Piece::Opaque(address, _) | Piece::Term(address) => {
                    bytes.push_pairing_term(terms, *address)
                }
                Piece::Slice(space, address, offset, _) => {
                    bytes.push(*len, Piece::Slice(*space, *address, *offset, true));
                }
                Piece::Cycle(unit) => {
                    bytes.push(*len, Piece::Cycle(Rc::new(unit.for_pairing(terms))));
                }
                _ => bytes.push(*len, piece.clone()),
            }
        }
        bytes
    }

    /// Explicit pointers that need provenance tracking across joins and loops.
    pub fn pointers(&self) -> impl Iterator<Item = (u64, u64, T, Option<Provenance>)> {
        let mut at = 0;
        self.pieces.iter().filter_map(move |&(len, ref piece)| {
            let start = at;
            at += len;
            match piece {
                Piece::Pointer(address, provenance) => Some((start, len, *address, *provenance)),
                _ => None,
            }
        })
    }

    /// Selected opaque memory words that carry conditional provenance across joins.
    pub fn opaque_slots(&self) -> impl Iterator<Item = (u64, u64)> {
        let mut at = 0;
        self.pieces.iter().filter_map(move |&(len, ref piece)| {
            let start = at;
            at += len;
            matches!(piece, Piece::Opaque(..)).then_some((start, len))
        })
    }

    pub fn push_opaque(&mut self, terms: &Terms, address: T, provenance: Option<Provenance>) {
        self.push(
            u64::from(terms.width(address) / 8),
            Piece::Opaque(address, provenance),
        );
    }

    pub fn has_pointer_cycle(&self) -> bool {
        self.pieces
            .iter()
            .any(|(_, piece)| matches!(piece, Piece::Cycle(unit) if unit.has_pointers()))
    }

    fn has_pointers(&self) -> bool {
        self.pointers().next().is_some() || self.has_pointer_cycle()
    }

    fn is_opaque_slice(&self) -> bool {
        matches!(
            self.pieces(),
            [(_, Piece::Slice(.., true) | Piece::Opaque(..))]
        )
    }

    pub fn provenance(&self, terms: &mut Terms, address: T) -> Option<Provenance> {
        match self.pieces() {
            [(_, Piece::Pointer(_, origin) | Piece::Opaque(_, origin))] => *origin,
            [(_, Piece::Slice(.., true))] => Some(Provenance::new(terms, address)),
            _ => None,
        }
    }

    pub fn pointer_at(
        &self,
        terms: &mut Terms,
        at: u64,
        len: u64,
    ) -> Result<(T, Option<Provenance>), String> {
        let bytes = self.part(terms, at, len)?;
        let (address, holes) = bytes.whole(terms)?;
        if !holes.is_empty() {
            if bytes.is_hole() {
                return Ok((address, None));
            }
            return Err("joining a partially initialized pointer".into());
        }
        Ok((address, bytes.provenance(terms, address)))
    }

    pub fn push_pointer(&mut self, terms: &Terms, address: T, provenance: Option<Provenance>) {
        self.push(
            u64::from(terms.width(address) / 8),
            Piece::Pointer(address, provenance),
        );
    }

    /// The bytes from `start` on.
    pub fn part(&self, terms: &mut Terms, start: u64, len: u64) -> Result<Rope, String> {
        let end = start + len;
        if end > self.len() {
            return Err(format!("{len} bytes at {start} of only {}", self.len()));
        }
        let mut found = Rope::new();
        let mut at = 0;
        for (own, piece) in &self.pieces {
            let (from, to) = (start.max(at), end.min(at + own));
            if from < to {
                found.cut(terms, *own, piece, from - at, to - from)?;
            }
            at += own;
        }
        Ok(found)
    }

    fn cut(
        &mut self,
        terms: &mut Terms,
        own: u64,
        piece: &Piece,
        from: u64,
        len: u64,
    ) -> Result<(), String> {
        match piece {
            _ if len == own => self.push(len, piece.clone()),
            Piece::Term(it) | Piece::Opaque(it, _) => {
                let it = terms.extract(*it, 8 * from as u32, 8 * len as u32);
                self.push_term(terms, it);
            }
            Piece::Pointer(it, _) => {
                let it = terms.extract(*it, 8 * from as u32, 8 * len as u32);
                self.push(len, Piece::Pointer(it, None));
            }
            Piece::Slice(space, address, offset, opaque) => self.push(
                len,
                Piece::Slice(*space, *address, offset + from as i64, *opaque),
            ),
            Piece::Fill(_) | Piece::Hole => self.push(len, piece.clone()),
            Piece::Cycle(unit) => {
                let size = unit.len();
                let (mut at, end) = (from, from + len);
                while at < end {
                    let inside = at % size;
                    if inside == 0 && end - at >= size {
                        let whole = (end - at) / size * size;
                        if whole == size {
                            self.append(unit);
                        } else {
                            self.push(whole, piece.clone());
                        }
                        at += whole;
                    } else {
                        let count = (size - inside).min(end - at);
                        self.append(&unit.part(terms, inside, count)?);
                        at += count;
                    }
                }
            }
            Piece::Narrow(_) => return Err("a part of a register that has no bytes".into()),
        }
        Ok(())
    }

    pub fn write(&mut self, terms: &mut Terms, start: u64, new: &Rope) -> Result<(), String> {
        let (own, len) = (self.len(), new.len());
        if start + len > own {
            return Err(format!("{len} bytes at {start} of only {own}"));
        }
        // What is overwritten may end in the middle of a register without bytes, whose rest then has none.
        let mut whole = self.before(terms, start)?;
        whole.append(new);
        let after = self.after(terms, start + len)?;
        whole.append(&after);
        *self = whole;
        Ok(())
    }

    fn before(&self, terms: &mut Terms, end: u64) -> Result<Rope, String> {
        self.outside(terms, 0, end)
    }

    fn after(&self, terms: &mut Terms, start: u64) -> Result<Rope, String> {
        self.outside(terms, start, self.len())
    }

    fn outside(&self, terms: &mut Terms, start: u64, end: u64) -> Result<Rope, String> {
        let mut found = Rope::new();
        let mut at = 0;
        for (own, piece) in &self.pieces {
            let (from, to) = (start.max(at), end.min(at + own));
            if from < to {
                match piece {
                    Piece::Narrow(_) if to - from < *own => found.push(to - from, Piece::Hole),
                    _ => found.cut(terms, *own, piece, from - at, to - from)?,
                }
            }
            at += own;
        }
        Ok(found)
    }

    /// The bytes as one term, and which of them are holes. Each of those is a new variable, as LLVM may take any number there.
    pub fn whole(&self, terms: &mut Terms) -> Result<(T, Vec<T>), String> {
        if self.len() > MOST || self.is_empty() {
            return Err(format!("{} bytes in one register", self.len()));
        }
        let (mut parts, mut holes) = (Vec::new(), Vec::new());
        for (len, piece) in &self.pieces {
            match piece {
                Piece::Term(it) | Piece::Pointer(it, _) | Piece::Opaque(it, _) => parts.push(*it),
                Piece::Slice(space, address, offset, _) => {
                    parts.push(terms.load(*space, *address, *offset, *len))
                }
                Piece::Fill(byte) => parts.extend((0..*len).map(|_| *byte)),
                Piece::Cycle(unit) => {
                    for _ in 0..len / unit.len() {
                        let (own, more) = unit.whole(terms)?;
                        parts.push(own);
                        holes.extend(more);
                    }
                }
                Piece::Hole => {
                    let any = terms.variable(8 * *len as u32);
                    parts.push(any);
                    holes.push(any);
                }
                Piece::Narrow(_) => return Err("the bytes of a register that has none".into()),
            }
        }
        Ok((terms.concat(&parts), holes))
    }

    /// The first where a condition holds, and the second elsewhere. Both programs cut the two in the same places.
    pub fn pick(terms: &mut Terms, condition: T, a: &Rope, b: &Rope) -> Result<Rope, String> {
        if a == b || terms.is_true(condition) {
            return Ok(a.clone());
        }
        if terms.is_false(condition) {
            return Ok(b.clone());
        }
        let len = a.len();
        if len != b.len() {
            return Err("two values of different sizes".into());
        }
        let mut cuts = vec![0];
        for rope in [a, b] {
            let mut at = 0;
            for (own, _) in &rope.pieces {
                at += own;
                cuts.push(at);
            }
        }
        cuts.sort_unstable();
        cuts.dedup();
        let word = u64::from(terms.word() / 8);
        let mut found = Rope::new();
        for ends in cuts.windows(2) {
            let mut at = ends[0];
            while at < ends[1] {
                let mut count = ends[1] - at;
                let (mut own, mut other) = (a.part(terms, at, count)?, b.part(terms, at, count)?);
                if own != other && count > word {
                    count = word;
                    (own, other) = (a.part(terms, at, count)?, b.part(terms, at, count)?);
                }
                if own == other {
                    found.append(&own);
                } else if own.is_hole() || other.is_hole() {
                    return Err("one of two values has a hole where the other has none".into());
                } else {
                    let (x, y) = (own.whole(terms)?.0, other.whole(terms)?.0);
                    let it = terms.pick(condition, x, y);
                    if own.has_pointers() || other.has_pointers() {
                        let a = own.provenance(terms, x);
                        let b = other.provenance(terms, y);
                        let provenance = Provenance::pick(terms, condition, a, b);
                        found.push_pointer(terms, it, provenance);
                    } else if count == word && (own.is_opaque_slice() || other.is_opaque_slice()) {
                        let a = own.provenance(terms, x);
                        let b = other.provenance(terms, y);
                        let provenance = Provenance::pick(terms, condition, a, b);
                        found.push(word, Piece::Opaque(it, provenance));
                    } else {
                        found.push_term(terms, it);
                    }
                }
                at += count;
            }
        }
        Ok(found)
    }

    /// `count` of these, one after the other.
    pub fn repeat(self, terms: &mut Terms, count: u64) -> Rope {
        let len = self.len();
        let mut rope = Rope::new();
        if len == 0 || count == 0 {
            return rope;
        }
        // Bytes that are all alike are a fill, whoever writes them.
        if self.is_hole() {
            return Rope::hole(len * count);
        }
        if let [(_, piece)] = &self.pieces[..] {
            let byte = match piece {
                Piece::Fill(byte) => Some(*byte),
                Piece::Term(it) => {
                    let first = terms.extract(*it, 0, 8);
                    let is_even = (0..len as u32).all(|at| terms.extract(*it, 8 * at, 8) == first);
                    is_even.then_some(first)
                }
                _ => None,
            };
            if let Some(byte) = byte {
                rope.push(len * count, Piece::Fill(byte));
                return rope;
            }
        }
        if count <= 16 {
            for _ in 0..count {
                rope.append(&self);
            }
            return rope;
        }
        rope.push(len * count, Piece::Cycle(Rc::new(self)));
        rope
    }
}
