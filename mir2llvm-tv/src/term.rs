//! Terms of bit-vectors, which both programs compute with. Equal ones have equal numbers, so most checks need no solver.
//!
//! Whatever rewrites a term here is trusted as a solver is. So there are few rules, and `tests/terms.rs` has both solvers check each on
//! random terms.

use std::collections::HashMap;

/// A term's number.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct T(pub u32);

/// Bytes that a term can read: a version of the memory that both programs share, or what a call gave.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Space(pub u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Arithmetic {
    Add,
    Sub,
    Mul,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Op {
    Mul,
    UDiv,
    SDiv,
    URem,
    SRem,
    And,
    Or,
    Xor,
    Shl,
    LShr,
    AShr,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Count {
    Leading,
    Trailing,
    Ones,
}

/// An operator on floats, whose operands and result are the floats' bits.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Float {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    MulAdd,
    Sqrt,
    /// These give one bit.
    Equal,
    Less,
    LessOrEqual,
    IsNan,
    /// From an integer, to the nearest.
    OfUnsigned,
    OfSigned,
    /// To the other format.
    Convert,
    /// To an integer without the fraction. It is only said of a number that fits.
    ToUnsigned,
    ToSigned,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Node {
    Constant(u128),
    /// Any number, by its own number.
    Variable(u32),
    /// The address of something that a program names, as the module numbers it.
    Address(u32),
    /// An unknown function of these, such as the order of two runs of bytes.
    Unknown(&'static str, Vec<T>),
    /// Bytes of a space, the first lowest. A space of its own is at the address 0.
    Load(Space, T, i64),
    /// Each term times its factor, and a constant.
    Sum(Vec<(T, u128)>, u128),
    Binary(Op, T, T),
    /// Whether the exact result doesn't fit, as signed numbers or unsigned ones.
    Overflows(Arithmetic, bool, T, T),
    /// From this bit on.
    Extract(T, u32),
    /// The first is lowest.
    Concat(Vec<T>),
    SignExtend(T),
    If(T, T, T),
    Equal(T, T),
    Less(bool, T, T),
    Count(Count, T),
    Float(Float, Vec<T>),
}

pub fn mask(width: u32) -> u128 {
    match width {
        128.. => u128::MAX,
        _ => (1 << width) - 1,
    }
}

/// A constant with the sign that it has at this width.
pub fn signed(value: u128, width: u32) -> i128 {
    let left = 128 - width;
    ((value << left) as i128) >> left
}

pub struct Terms {
    /// The bits of an address, and of a `usize`.
    word: u32,
    nodes: Vec<(Node, u32)>,
    ids: HashMap<(Node, u32), T>,
    origin_matches: HashMap<(T, T, bool), T>,
    variables: u32,
    spaces: u32,
}

impl Terms {
    pub fn new(word: u32) -> Terms {
        Terms {
            word,
            nodes: Vec::new(),
            ids: HashMap::new(),
            origin_matches: HashMap::new(),
            variables: 0,
            spaces: 0,
        }
    }

    /// The bits of an address, and of a `usize`.
    pub fn word(&self) -> u32 {
        self.word
    }

    pub fn node(&self, it: T) -> &Node {
        &self.nodes[it.0 as usize].0
    }

    pub fn width(&self, it: T) -> u32 {
        self.nodes[it.0 as usize].1
    }

    pub fn intern(&mut self, node: Node, width: u32) -> T {
        debug_assert!((1..=128).contains(&width), "{node:?} has {width} bits");
        let key = (node, width);
        if let Some(&it) = self.ids.get(&key) {
            return it;
        }
        let it = T(self.nodes.len() as u32);
        self.nodes.push(key.clone());
        self.ids.insert(key, it);
        it
    }

    pub fn space(&mut self) -> Space {
        self.spaces += 1;
        Space(self.spaces)
    }

    // ---- Leaves

    pub fn constant(&mut self, value: u128, width: u32) -> T {
        self.intern(Node::Constant(value & mask(width)), width)
    }

    pub fn bit(&mut self, value: bool) -> T {
        self.constant(value.into(), 1)
    }

    /// A `usize`. One that it can't be is refused, and never cut.
    pub fn number(&mut self, value: u64) -> Result<T, String> {
        let value = u128::from(value);
        match value <= mask(self.word) {
            true => Ok(self.constant(value, self.word)),
            false => Err(format!(
                "{value} doesn't fit in a `usize` of {} bits",
                self.word
            )),
        }
    }

    /// The null pointer, or a `usize` of 0.
    pub fn zero(&mut self) -> T {
        self.constant(0, self.word)
    }

    /// Any address, or any `usize`.
    pub fn any_word(&mut self) -> T {
        self.variable(self.word)
    }

    pub fn variable(&mut self, width: u32) -> T {
        self.variables += 1;
        self.intern(Node::Variable(self.variables), width)
    }

    pub fn known(&self, it: T) -> Option<u128> {
        match self.node(it) {
            Node::Constant(value) => Some(*value),
            _ => None,
        }
    }

    pub fn is_true(&self, it: T) -> bool {
        self.known(it) == Some(1)
    }

    pub fn is_false(&self, it: T) -> bool {
        self.known(it) == Some(0)
    }

    /// This many bytes at an address and an offset from it.
    pub fn load(&mut self, space: Space, address: T, offset: i64, bytes: u64) -> T {
        self.intern(Node::Load(space, address, offset), 8 * bytes as u32)
    }

    // ---- Sums

    fn parts(&self, it: T) -> (Vec<(T, u128)>, u128) {
        match self.node(it) {
            Node::Constant(value) => (Vec::new(), *value),
            Node::Sum(parts, constant) => (parts.clone(), *constant),
            _ => (vec![(it, 1)], 0),
        }
    }

    fn sum(&mut self, mut parts: Vec<(T, u128)>, constant: u128, width: u32) -> T {
        parts.sort_by_key(|it| it.0);
        let mut merged: Vec<(T, u128)> = Vec::new();
        for (term, factor) in parts {
            match merged.last_mut() {
                Some(last) if last.0 == term => last.1 = last.1.wrapping_add(factor),
                _ => merged.push((term, factor)),
            }
        }
        for it in &mut merged {
            it.1 &= mask(width);
        }
        merged.retain(|it| it.1 != 0);
        let constant = constant & mask(width);
        match merged[..] {
            [] => self.constant(constant, width),
            [(only, 1)] if constant == 0 => only,
            _ => self.intern(Node::Sum(merged, constant), width),
        }
    }

    pub fn add(&mut self, a: T, b: T) -> T {
        self.add_times(a, b, 1)
    }

    pub fn sub(&mut self, a: T, b: T) -> T {
        self.add_times(a, b, u128::MAX)
    }

    pub fn times(&mut self, a: T, factor: u128) -> T {
        let zero = self.constant(0, self.width(a));
        self.add_times(zero, a, factor)
    }

    pub fn plus(&mut self, a: T, more: i64) -> T {
        let more = self.constant(i128::from(more) as u128, self.width(a));
        self.add(a, more)
    }

    fn add_times(&mut self, a: T, b: T, factor: u128) -> T {
        let width = self.width(a);
        debug_assert_eq!(width, self.width(b));
        let (mut parts, mut constant) = self.parts(a);
        let (more, other) = self.parts(b);
        parts.extend(more.iter().map(|it| (it.0, it.1.wrapping_mul(factor))));
        constant = constant.wrapping_add(other.wrapping_mul(factor));
        self.sum(parts, constant, width)
    }

    /// An address without the constant that it ends with, and that.
    pub fn split_address(&mut self, address: T) -> (T, i64) {
        let width = self.width(address);
        let (parts, constant) = self.parts(address);
        (self.sum(parts, 0, width), signed(constant, width) as i64)
    }

    /// Match origins by term identity, never by equality of address bits.
    /// If either side is a selection, only the selected arm needs to match.
    pub fn origin_matches(&mut self, address: T, origin: T, additive: bool) -> T {
        if address == origin {
            return self.bit(true);
        }
        let key = (address, origin, additive);
        if let Some(&matches) = self.origin_matches.get(&key) {
            return matches;
        }
        let matches = self.match_origin(address, origin, additive);
        self.origin_matches.insert(key, matches);
        matches
    }

    fn match_origin(&mut self, address: T, origin: T, additive: bool) -> T {
        if let Node::If(condition, a, b) = *self.node(origin) {
            let yes = self.origin_matches(address, a, additive);
            let no = self.origin_matches(address, b, additive);
            return self.pick(condition, yes, no);
        }
        match self.node(address).clone() {
            Node::If(condition, a, b) => {
                let yes = self.origin_matches(a, origin, additive);
                let no = self.origin_matches(b, origin, additive);
                self.pick(condition, yes, no)
            }
            Node::Sum(parts, _) if additive => {
                let mut any = self.bit(false);
                for (part, _) in parts {
                    let has = self.origin_matches(part, origin, true);
                    any = self.or(any, has);
                }
                any
            }
            _ => self.bit(false),
        }
    }

    // ---- Bits

    pub fn extract(&mut self, a: T, low: u32, width: u32) -> T {
        let own = self.width(a);
        debug_assert!(low + width <= own, "{width} bits at {low} of {own}");
        if width == own {
            return a;
        }
        match self.node(a).clone() {
            Node::Constant(value) => self.constant(value >> low, width),
            Node::Extract(inner, first) => self.extract(inner, first + low, width),
            Node::Concat(parts) => {
                let mut found = Vec::new();
                let mut at = 0;
                for part in parts {
                    let end = at + self.width(part);
                    let (from, to) = (low.max(at), (low + width).min(end));
                    if from < to {
                        found.push(self.extract(part, from - at, to - from));
                    }
                    at = end;
                }
                self.concat(&found)
            }
            Node::Load(space, address, offset)
                if low.is_multiple_of(8) && width.is_multiple_of(8) =>
            {
                self.load(
                    space,
                    address,
                    offset + i64::from(low / 8),
                    (width / 8).into(),
                )
            }
            // The low bits of a sum are those of the sum of its low bits.
            Node::Sum(parts, constant) if low == 0 => {
                let parts = parts
                    .into_iter()
                    .filter(|it| it.1 & mask(width) != 0)
                    .collect::<Vec<_>>();
                let mut own = Vec::new();
                for (term, factor) in parts {
                    let term = self.extract(term, 0, width);
                    let (more, other) = self.parts(term);
                    own.extend(more.iter().map(|it| (it.0, it.1.wrapping_mul(factor))));
                    let other = self.constant(other.wrapping_mul(factor), width);
                    own.push((other, 1));
                }
                let mut constant = constant;
                own.retain(|it| match self.known(it.0) {
                    Some(value) => {
                        constant = constant.wrapping_add(value);
                        false
                    }
                    None => true,
                });
                self.sum(own, constant, width)
            }
            Node::SignExtend(inner) if low + width <= self.width(inner) => {
                self.extract(inner, low, width)
            }
            Node::Binary(op @ (Op::And | Op::Or | Op::Xor), left, right) => {
                let left = self.extract(left, low, width);
                let right = self.extract(right, low, width);
                self.binary(op, left, right)
            }
            Node::If(condition, yes, no)
                if self.known(yes).is_some() || self.known(no).is_some() =>
            {
                let yes = self.extract(yes, low, width);
                let no = self.extract(no, low, width);
                self.pick(condition, yes, no)
            }
            _ => self.intern(Node::Extract(a, low), width),
        }
    }

    /// The first is lowest.
    pub fn concat(&mut self, parts: &[T]) -> T {
        let mut flat: Vec<T> = Vec::new();
        for &part in parts {
            match self.node(part).clone() {
                Node::Concat(inner) => {
                    for it in inner {
                        self.join(&mut flat, it);
                    }
                }
                _ => self.join(&mut flat, part),
            }
        }
        if let [only] = flat[..] {
            return only;
        }
        let width = flat.iter().map(|&it| self.width(it)).sum();
        self.intern(Node::Concat(flat), width)
    }

    /// Adds a part above the others, as one with the last if both are of one thing.
    fn join(&mut self, parts: &mut Vec<T>, next: T) {
        let Some(&last) = parts.last() else {
            parts.push(next);
            return;
        };
        let (low, high) = (self.width(last), self.width(next));
        let whole = match (self.node(last).clone(), self.node(next).clone()) {
            (Node::Constant(a), Node::Constant(b)) => Some(self.constant(a | b << low, low + high)),
            (Node::Extract(a, from), Node::Extract(b, to)) if a == b && from + low == to => {
                Some(self.extract(a, from, low + high))
            }
            (Node::Load(space, a, from), Node::Load(other, b, to))
                if space == other && a == b && from + i64::from(low / 8) == to =>
            {
                Some(self.load(space, a, from, ((low + high) / 8).into()))
            }
            _ => None,
        };
        match whole {
            Some(whole) => {
                parts.pop();
                // Extracting may give another concatenation, which is flat.
                match self.node(whole).clone() {
                    Node::Concat(inner) => parts.extend(inner),
                    _ => parts.push(whole),
                }
            }
            None => parts.push(next),
        }
    }

    pub fn zero_extend(&mut self, a: T, width: u32) -> T {
        match width - self.width(a) {
            0 => a,
            more => {
                let zeros = self.constant(0, more);
                self.concat(&[a, zeros])
            }
        }
    }

    pub fn sign_extend(&mut self, a: T, width: u32) -> T {
        let own = self.width(a);
        if own == width {
            return a;
        }
        match *self.node(a) {
            Node::Constant(value) => self.constant(signed(value, own) as u128, width),
            Node::SignExtend(inner) => self.intern(Node::SignExtend(inner), width),
            _ if self.zeros_above(a) > 0 => self.zero_extend(a, width),
            _ => self.intern(Node::SignExtend(a), width),
        }
    }

    /// How many of the top bits are surely 0.
    fn zeros_above(&self, a: T) -> u32 {
        let width = self.width(a);
        match self.node(a) {
            Node::Constant(value) => value.leading_zeros() - (128 - width),
            Node::Concat(parts) => {
                let mut zeros = 0;
                for &part in parts.iter().rev() {
                    let own = self.zeros_above(part);
                    zeros += own;
                    if own < self.width(part) {
                        break;
                    }
                }
                zeros
            }
            _ => 0,
        }
    }

    // ---- Bits as answers

    pub fn not(&mut self, a: T) -> T {
        let one = self.constant(mask(self.width(a)), self.width(a));
        self.binary(Op::Xor, a, one)
    }

    pub fn and(&mut self, a: T, b: T) -> T {
        self.binary(Op::And, a, b)
    }

    pub fn or(&mut self, a: T, b: T) -> T {
        self.binary(Op::Or, a, b)
    }

    pub fn pick(&mut self, condition: T, yes: T, no: T) -> T {
        debug_assert_eq!(self.width(yes), self.width(no));
        if yes == no || self.is_true(condition) {
            return yes;
        }
        if self.is_false(condition) {
            return no;
        }
        if self.width(yes) == 1 {
            match (self.known(yes), self.known(no)) {
                (Some(1), Some(0)) => return condition,
                (Some(0), Some(1)) => return self.not(condition),
                _ => {}
            }
        }
        if let Node::Binary(Op::Xor, inner, one) = *self.node(condition)
            && self.is_true(one)
        {
            return self.pick(inner, no, yes);
        }
        self.intern(Node::If(condition, yes, no), self.width(yes))
    }

    pub fn equal(&mut self, a: T, b: T) -> T {
        debug_assert_eq!(self.width(a), self.width(b));
        if a == b {
            return self.bit(true);
        }
        if let (Some(_), Some(_)) = (self.known(a), self.known(b)) {
            return self.bit(false);
        }
        let (a, b) = if self.known(a).is_some() || self.known(b).is_none() && b < a {
            (b, a)
        } else {
            (a, b)
        };
        // A number whose high bits are cut off is the same if those are 0.
        for (short, whole) in [(a, b), (b, a)] {
            if let Node::Concat(parts) = self.node(short)
                && let [low, zeros] = parts[..]
                && self.known(zeros) == Some(0)
            {
                let (at, more) = (self.width(low), self.width(zeros));
                if self.known(whole).is_none() && self.extract(whole, 0, at) == low {
                    let above = self.extract(whole, at, more);
                    return self.equal(above, zeros);
                }
            }
        }
        if let Some(value) = self.known(b) {
            if self.width(a) == 1 {
                return if value == 1 { a } else { self.not(a) };
            }
            match self.node(a).clone() {
                Node::Concat(parts) => {
                    let mut all = self.bit(true);
                    let mut at = 0;
                    for part in parts {
                        let own = self.constant(value >> at, self.width(part));
                        let same = self.equal(part, own);
                        all = self.and(all, same);
                        at += self.width(part);
                    }
                    return all;
                }
                Node::Sum(parts, constant) if constant != 0 => {
                    let width = self.width(a);
                    let rest = self.sum(parts, 0, width);
                    let other = self.constant(value.wrapping_sub(constant), width);
                    return self.equal(rest, other);
                }
                Node::If(condition, yes, no)
                    if self.known(yes).is_some() || self.known(no).is_some() =>
                {
                    let yes = self.equal(yes, b);
                    let no = self.equal(no, b);
                    return self.pick(condition, yes, no);
                }
                _ => {}
            }
        }
        self.intern(Node::Equal(a, b), 1)
    }

    pub fn less(&mut self, is_signed: bool, a: T, b: T) -> T {
        let width = self.width(a);
        debug_assert_eq!(width, self.width(b));
        if a == b {
            return self.bit(false);
        }
        match (self.known(a), self.known(b)) {
            (Some(a), Some(b)) => {
                return self.bit(match is_signed {
                    true => signed(a, width) < signed(b, width),
                    false => a < b,
                });
            }
            (_, Some(0)) if !is_signed => return self.bit(false),
            (_, Some(1)) if !is_signed => {
                let zero = self.constant(0, width);
                return self.equal(a, zero);
            }
            (Some(0), _) if !is_signed => {
                let is_zero = self.equal(b, a);
                return self.not(is_zero);
            }
            (_, Some(0)) => return self.extract(a, width - 1, 1),
            _ => {}
        }
        // What both have as zeros above changes nothing.
        let zeros = self.zeros_above(a).min(self.zeros_above(b));
        if zeros > 0 && zeros < width {
            let a = self.extract(a, 0, width - zeros);
            let b = self.extract(b, 0, width - zeros);
            return self.less(false, a, b);
        }
        self.intern(Node::Less(is_signed, a, b), 1)
    }

    pub fn at_most(&mut self, is_signed: bool, a: T, b: T) -> T {
        // The same question has one term.
        if let Some(last) = self.known(b)
            && !is_signed
            && last < mask(self.width(b))
        {
            let end = self.constant(last + 1, self.width(b));
            return self.less(false, a, end);
        }
        let above = self.less(is_signed, b, a);
        self.not(above)
    }

    pub fn overflows(&mut self, how: Arithmetic, is_signed: bool, a: T, b: T) -> T {
        let width = self.width(a);
        let (x, y) = (self.known(a), self.known(b));
        if let (Some(x), Some(y)) = (x, y)
            && width <= 64
        {
            let (x, y) = match is_signed {
                true => (signed(x, width), signed(y, width)),
                false => (x as i128, y as i128),
            };
            let exact = match how {
                Arithmetic::Add => x + y,
                Arithmetic::Sub => x - y,
                Arithmetic::Mul => match x.checked_mul(y) {
                    Some(it) => it,
                    None => return self.bit(true),
                },
            };
            let fits = match is_signed {
                true => signed(exact as u128 & mask(width), width) == exact,
                false => exact >= 0 && exact as u128 <= mask(width),
            };
            return self.bit(!fits);
        }
        match how {
            Arithmetic::Sub if !is_signed => return self.less(false, a, b),
            Arithmetic::Add | Arithmetic::Sub if y == Some(0) => return self.bit(false),
            Arithmetic::Add if x == Some(0) => return self.bit(false),
            _ => {}
        }
        let (a, b) = match how {
            Arithmetic::Sub => (a, b),
            _ => (a.min(b), a.max(b)),
        };
        self.intern(Node::Overflows(how, is_signed, a, b), 1)
    }

    // ---- Operators

    pub fn binary(&mut self, op: Op, a: T, b: T) -> T {
        let width = self.width(a);
        debug_assert_eq!(width, self.width(b), "{op:?}");
        let (x, y) = (self.known(a), self.known(b));
        if let (Some(x), Some(y)) = (x, y)
            && let Some(value) = compute(op, x, y, width)
        {
            return self.constant(value, width);
        }
        match (op, x, y) {
            (Op::Mul, _, Some(factor)) => return self.times(a, factor),
            (Op::Mul, Some(factor), _) => return self.times(b, factor),
            (Op::And | Op::Or, ..) if a == b => return a,
            (Op::Xor, ..) if a == b => return self.constant(0, width),
            (Op::And | Op::Or | Op::Xor, Some(_), _) => return self.binary(op, b, a),
            (Op::And, _, Some(0)) => return b,
            (Op::Or | Op::Xor | Op::Shl | Op::LShr | Op::AShr, _, Some(0)) => return a,
            (Op::And, _, Some(value)) if value == mask(width) => return a,
            (Op::Or, _, Some(value)) if value == mask(width) => return b,
            (Op::And, _, Some(value)) if (value + 1).is_power_of_two() => {
                let low = self.extract(a, 0, value.count_ones());
                return self.zero_extend(low, width);
            }
            (Op::Xor, _, Some(value)) => {
                if let Node::Binary(Op::Xor, inner, other) = *self.node(a)
                    && let Some(other) = self.known(other)
                {
                    let both = self.constant(value ^ other, width);
                    return self.binary(op, inner, both);
                }
            }
            (Op::UDiv | Op::SDiv, _, Some(1)) => return a,
            (Op::URem, _, Some(1)) => return self.constant(0, width),
            (Op::URem, _, Some(value)) if value.is_power_of_two() => {
                let low = self.extract(a, 0, value.trailing_zeros());
                return self.zero_extend(low, width);
            }
            (Op::UDiv, _, Some(value)) if value.is_power_of_two() => {
                let shift = value.trailing_zeros();
                let high = self.extract(a, shift, width - shift);
                return self.zero_extend(high, width);
            }
            (Op::Shl, _, Some(shift)) if shift < width.into() => {
                let shift = shift as u32;
                let low = self.extract(a, 0, width - shift);
                let zeros = self.constant(0, shift);
                return self.concat(&[zeros, low]);
            }
            (Op::LShr, _, Some(shift)) if shift < width.into() => {
                let shift = shift as u32;
                let high = self.extract(a, shift, width - shift);
                return self.zero_extend(high, width);
            }
            _ => {}
        }
        let is_even = matches!(op, Op::Mul | Op::And | Op::Or | Op::Xor);
        let (a, b) = if is_even && x.is_none() && y.is_none() && b < a {
            (b, a)
        } else {
            (a, b)
        };
        self.intern(Node::Binary(op, a, b), width)
    }

    pub fn swap_bytes(&mut self, a: T) -> T {
        let bytes: Vec<T> = (0..self.width(a) / 8)
            .rev()
            .map(|it| self.extract(a, 8 * it, 8))
            .collect();
        self.concat(&bytes)
    }

    pub fn reverse_bits(&mut self, a: T) -> T {
        let bits: Vec<T> = (0..self.width(a))
            .rev()
            .map(|it| self.extract(a, it, 1))
            .collect();
        self.concat(&bits)
    }

    pub fn count(&mut self, what: Count, a: T) -> T {
        let width = self.width(a);
        match self.known(a) {
            Some(value) => {
                let count = match what {
                    Count::Leading => value.leading_zeros() - (128 - width),
                    Count::Trailing => value.trailing_zeros().min(width),
                    Count::Ones => value.count_ones(),
                };
                self.constant(count.into(), width)
            }
            None => self.intern(Node::Count(what, a), width),
        }
    }

    pub fn float(&mut self, op: Float, operands: Vec<T>, width: u32) -> T {
        self.intern(Node::Float(op, operands), width)
    }

    // ---- What both languages have an operator for

    /// The smaller of two numbers, or the larger.
    pub fn better(&mut self, is_min: bool, is_signed: bool, a: T, b: T) -> T {
        let (a, b) = (a.min(b), a.max(b));
        // One that is as far as it goes the other way never wins.
        let (least, most) = self.ends(is_signed, self.width(a));
        let last = if is_min { most } else { least };
        if a == last || b == last {
            return if a == last { b } else { a };
        }
        let is_first = match is_min {
            true => self.less(is_signed, a, b),
            false => self.less(is_signed, b, a),
        };
        self.pick(is_first, a, b)
    }

    /// The least number and the greatest one.
    pub fn ends(&mut self, is_signed: bool, width: u32) -> (T, T) {
        let (first, last) = match is_signed {
            true => (1 << (width - 1), mask(width) >> 1),
            false => (0, mask(width)),
        };
        (self.constant(first, width), self.constant(last, width))
    }

    /// A sum or a difference that stops at the ends of the range.
    pub fn saturating(&mut self, how: Arithmetic, is_signed: bool, a: T, b: T) -> T {
        let result = match how {
            Arithmetic::Add => self.add(a, b),
            Arithmetic::Sub => self.sub(a, b),
            Arithmetic::Mul => self.binary(Op::Mul, a, b),
        };
        let overflows = self.overflows(how, is_signed, a, b);
        let (first, last) = self.ends(is_signed, self.width(a));
        let sign = match how {
            Arithmetic::Mul => self.binary(Op::Xor, a, b),
            _ => a,
        };
        let limit = match (is_signed, how) {
            (false, Arithmetic::Sub) => first,
            (false, _) => last,
            (true, _) => {
                let zero = self.constant(0, self.width(a));
                let is_below = self.less(true, sign, zero);
                self.pick(is_below, first, last)
            }
        };
        self.pick(overflows, limit, result)
    }

    /// Shifts both numbers as one of twice the width, and gives the high half after a shift to the left, or the low one. The amount
    /// is modulo the width, which is a power of two.
    pub fn funnel(&mut self, is_left: bool, high: T, low: T, amount: T) -> T {
        let width = self.width(high);
        let last = self.constant((width - 1).into(), width);
        let amount = self.and(amount, last);
        if let Some(amount) = self.known(amount) {
            let amount = amount as u32;
            let from = match (is_left, amount) {
                (true, 0) => return high,
                (false, 0) => return low,
                (true, _) => width - amount,
                (false, _) => amount,
            };
            let below = self.extract(low, from, width - from);
            let above = self.extract(high, 0, from);
            return self.concat(&[below, above]);
        }
        let one = self.constant(1, width);
        let rest = self.sub(last, amount);
        let (a, b) = match is_left {
            true => {
                let low = self.binary(Op::LShr, low, one);
                (
                    self.binary(Op::Shl, high, amount),
                    self.binary(Op::LShr, low, rest),
                )
            }
            false => {
                let high = self.binary(Op::Shl, high, one);
                (
                    self.binary(Op::LShr, low, amount),
                    self.binary(Op::Shl, high, rest),
                )
            }
        };
        self.or(a, b)
    }

    /// -1, 0 or 1 in a byte.
    pub fn three_way(&mut self, is_signed: bool, a: T, b: T) -> T {
        let [below, same, above] = [255, 0, 1].map(|it| self.constant(it, 8));
        let is_same = self.equal(a, b);
        let rest = self.pick(is_same, same, above);
        let is_below = self.less(is_signed, a, b);
        self.pick(is_below, below, rest)
    }

    /// The lane at an index. Past the end it gives the last one, and nobody may ask for that.
    pub fn look_up(&mut self, lanes: &[T], index: T) -> Option<T> {
        let (&last, first) = lanes.split_last()?;
        let mut found = last;
        for (at, &lane) in first.iter().enumerate().rev() {
            let at = self.constant(at as u128, self.width(index));
            let is_it = self.equal(index, at);
            found = self.pick(is_it, lane, found);
        }
        Some(found)
    }

    /// Whether a signed division doesn't overflow, as the least number by -1 does.
    pub fn quotient_fits(&mut self, a: T, b: T) -> T {
        let width = self.width(a);
        let (least, _) = self.ends(true, width);
        let last = self.constant(mask(width), width);
        let is_least = self.equal(a, least);
        let is_last = self.equal(b, last);
        let both = self.and(is_least, is_last);
        self.not(both)
    }

    /// Whether the low bits alone have the same number, as signed ones or unsigned.
    pub fn fits(&mut self, a: T, is_signed: bool, width: u32) -> T {
        let own = self.width(a);
        if is_signed {
            let low = self.extract(a, 0, width);
            let back = self.sign_extend(low, own);
            return self.equal(back, a);
        }
        let above = self.extract(a, width, own - width);
        let zero = self.constant(0, own - width);
        self.equal(above, zero)
    }

    /// Whether a float without its fraction is a number of this type. A NaN is less than nothing, and at most nothing.
    ///
    /// Each end is a power of two or 0, which both formats have just as it is, but for 2^128 as an `f32`. There infinity does as well.
    pub fn fits_float(&mut self, a: T, is_signed: bool, width: u32) -> T {
        let own = self.width(a);
        let bits = |it: f64| match own {
            32 => u128::from((it as f32).to_bits()),
            _ => u128::from(it.to_bits()),
        };
        let (first, end) = match is_signed {
            true => (-2f64.powi(width as i32 - 1), 2f64.powi(width as i32 - 1)),
            false => (0.0, 2f64.powi(width as i32)),
        };
        let (first, end) = (
            self.constant(bits(first), own),
            self.constant(bits(end), own),
        );
        let whole = self.intern(Node::Unknown("to zero", vec![a]), own);
        let is_least = self.float(Float::LessOrEqual, vec![first, whole], 1);
        let is_below = self.float(Float::Less, vec![whole, end], 1);
        self.and(is_least, is_below)
    }

    /// The least number stays itself.
    pub fn absolute(&mut self, a: T) -> T {
        let zero = self.constant(0, self.width(a));
        let is_below = self.less(true, a, zero);
        let opposite = self.sub(zero, a);
        self.pick(is_below, opposite, a)
    }

    pub fn copy_sign(&mut self, a: T, b: T) -> T {
        let last = self.width(a) - 1;
        let rest = self.extract(a, 0, last);
        let sign = self.extract(b, last, 1);
        self.concat(&[rest, sign])
    }

    /// Whether the low bits of an address are 0, which makes it aligned to this many bytes.
    pub fn is_aligned(&mut self, address: T, align: u64) -> T {
        match align {
            0 | 1 => self.bit(true),
            _ => {
                let bits = align.trailing_zeros();
                let low = self.extract(address, 0, bits);
                let zero = self.constant(0, bits);
                self.equal(low, zero)
            }
        }
    }
}

/// `None` where LLVM and SMT-LIB don't agree.
fn compute(op: Op, x: u128, y: u128, width: u32) -> Option<u128> {
    let (a, b) = (signed(x, width), signed(y, width));
    let shift = u32::try_from(y).ok().filter(|&it| it < width);
    Some(match op {
        Op::Mul => x.wrapping_mul(y),
        Op::UDiv => x.checked_div(y)?,
        Op::URem => x.checked_rem(y)?,
        Op::SDiv => a.checked_div(b)? as u128,
        Op::SRem => a.checked_rem(b)? as u128,
        Op::And => x & y,
        Op::Or => x | y,
        Op::Xor => x ^ y,
        Op::Shl => x << shift?,
        Op::LShr => x >> shift?,
        Op::AShr => (a >> shift?) as u128,
    })
}
