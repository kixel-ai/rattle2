//! The numbers that an integer can be, and those that each operator then gives.

use rattle_ir::plant;
use rattle_ir::syntax::{Binary, Cast, Int, Mode, Unary};

/// The last integer that JavaScript's numbers hold with all before it.
pub const SAFE: i128 = (1 << 53) - 1;

/// The most slots that any block has. Each takes a byte or more, and no process can address more than this. Where a length
/// first shows, the output looks whether it keeps to this, so nothing here has to be right about engines.
pub const LENGTH: i128 = 1 << 48;

/// From here on nothing is known, so a range that ends here has no end.
const FAR: i128 = 1 << 120;

/// Where a range that keeps growing stops next.
const STEPS: [i128; 9] = [
    0,
    0xff,
    0xffff,
    0x7fff_ffff,
    0xffff_ffff,
    LENGTH,
    SAFE,
    u64::MAX as i128,
    FAR,
];

/// From the least number to the greatest.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Range {
    pub least: i128,
    pub greatest: i128,
}

impl Range {
    pub const ANY: Range = Range {
        least: -FAR,
        greatest: FAR,
    };
    /// That of a value which nothing has set yet. Rattle proved that nothing looks at one.
    pub const NONE: Range = Range {
        least: FAR,
        greatest: -FAR,
    };
    pub const BOOL: Range = Range {
        least: 0,
        greatest: 1,
    };
    /// What the output has checked of a length.
    pub const LENGTHS: Range = Range {
        least: 0,
        greatest: LENGTH,
    };

    pub fn new(least: i128, greatest: i128) -> Range {
        Range {
            least: least.clamp(-FAR, FAR),
            greatest: greatest.clamp(-FAR, FAR),
        }
    }

    pub fn one(value: i128) -> Range {
        Range::new(value, value)
    }

    /// All numbers of a type.
    pub fn of(int: Int) -> Range {
        match (int.is_signed(), int.bits()) {
            (true, 128) => Range::ANY,
            (false, 128) => Range::new(0, FAR),
            (true, bits) => Range::new(-(1 << (bits - 1)), (1 << (bits - 1)) - 1),
            (false, bits) => Range::new(0, (1 << bits) - 1),
        }
    }

    pub fn is_none(self) -> bool {
        self.least > self.greatest
    }

    pub fn is_in(self, other: Range) -> bool {
        self.is_none() || (other.least <= self.least && self.greatest <= other.greatest)
    }

    /// Whether it is always one that JavaScript's numbers hold.
    pub fn is_plain(self) -> bool {
        self.is_in(Range::new(-SAFE, plant!(SAFE, "js-past-safe" => SAFE + 1)))
    }

    /// Whether all that JavaScript's operators on 32 bits do to it is to maybe take it for a negative number.
    pub fn is_word(self) -> bool {
        self.is_in(Range::of(Int::U32))
    }

    pub fn join(self, other: Range) -> Range {
        Range {
            least: self.least.min(other.least),
            greatest: self.greatest.max(other.greatest),
        }
    }

    /// What is in both. Two that share nothing are of code that never runs, about which any answer is right.
    pub fn meet(self, other: Range) -> Range {
        let both = Range {
            least: self.least.max(other.least),
            greatest: self.greatest.min(other.greatest),
        };
        match both.is_none() {
            true => self,
            false => both,
        }
    }

    /// A range with all of this one and the other, of which there are only a few, so that no loop goes on forever.
    pub fn widen(self, other: Range) -> Range {
        if other.is_in(self) || self.is_none() {
            return self.join(other);
        }
        let up = |value: i128| STEPS.into_iter().find(|&it| it >= value).unwrap_or(FAR);
        Range {
            least: match other.least < self.least {
                true => -up(-other.least),
                false => self.least,
            },
            greatest: match other.greatest > self.greatest {
                true => up(other.greatest),
                false => self.greatest,
            },
        }
    }

    fn has_end(self) -> bool {
        self.least > -FAR && self.greatest < FAR
    }

    /// How far from 0 it goes.
    fn magnitude(self) -> i128 {
        self.least.abs().max(self.greatest.abs())
    }

    pub fn plus(self, other: Range) -> Range {
        // What has no end has none with anything added, however far the other goes to the other side.
        Range::new(
            match self.least.min(other.least) {
                it if it <= -FAR => -FAR,
                _ => self.least + other.least,
            },
            match self.greatest.max(other.greatest) {
                it if it >= FAR => FAR,
                _ => self.greatest + other.greatest,
            },
        )
    }

    pub fn minus(self, other: Range) -> Range {
        self.plus(Range::new(-other.greatest, -other.least))
    }

    fn times(self, other: Range) -> Range {
        let ends = [
            self.least.saturating_mul(other.least),
            self.least.saturating_mul(other.greatest),
            self.greatest.saturating_mul(other.least),
            self.greatest.saturating_mul(other.greatest),
        ];
        let [mut least, mut greatest] = [ends[0]; 2];
        for it in ends {
            least = least.min(it);
            greatest = greatest.max(it);
        }
        Range::new(least, greatest)
    }
}

/// The result of a sum, a difference or a product before it has to fit a type, or `None` for another operator.
pub fn exact(op: Binary, a: Range, b: Range) -> Option<(Range, Mode)> {
    Some(match op {
        Binary::Add(mode) => (a.plus(b), mode),
        Binary::Sub(mode) => (a.minus(b), mode),
        Binary::Mul(mode) => (a.times(b), mode),
        _ => return None,
    })
}

/// Whether an exact result of this range never wraps.
pub fn has_room(exact: Range, int: Int) -> bool {
    exact.has_end() && exact.is_in(Range::of(int))
}

/// How far a shift goes, unless that may be the width or more, of which MIR takes the low bits.
fn shift_by(mode: Mode, bits: u32, by: Range) -> Option<(u32, u32)> {
    let own = Range::new(0, i128::from(bits) - 1);
    // Rattle proved that a strict one is less than the width.
    let by = match mode {
        Mode::Strict => by.meet(own),
        _ => by,
    };
    let is_known = !by.is_none() && by.is_in(own);
    is_known.then_some((by.least as u32, by.greatest as u32))
}

/// What an operator on two integers of this type gives.
pub fn binary(op: Binary, int: Int, a: Range, b: Range) -> Range {
    let own = Range::of(int);
    if a.is_none() || b.is_none() {
        return own;
    }
    if let Some((exact, mode)) = exact(op, a, b) {
        return match mode {
            Mode::Strict => own.meet(exact),
            Mode::Saturating => Range::new(
                exact.least.clamp(own.least, own.greatest),
                exact.greatest.clamp(own.least, own.greatest),
            ),
            _ if has_room(exact, int) => exact,
            _ => own,
        };
    }
    let has_sign = a.least < 0 || b.least < 0;
    match op {
        // A divisor is at least 1, or the program doesn't get here.
        Binary::Div(_) if !has_sign => Range {
            least: match b.has_end() {
                true => a.least / b.greatest.max(1),
                false => 0,
            },
            greatest: match a.has_end() {
                true => a.greatest / b.least.max(1),
                false => FAR,
            },
        },
        Binary::Div(_) => own.meet(Range::new(-a.magnitude(), a.magnitude())),
        Binary::Rem(_) => {
            let most = match b.magnitude() {
                FAR => a.magnitude(),
                it => a.magnitude().min((it - 1).max(0)),
            };
            Range::new(
                if a.least < 0 { -most } else { 0 },
                if a.greatest > 0 { most } else { 0 },
            )
        }
        Binary::Min => Range::new(a.least.min(b.least), a.greatest.min(b.greatest)),
        Binary::Max => Range::new(a.least.max(b.least), a.greatest.max(b.greatest)),
        // No bit is in the result but those of each number, and one that isn't negative has no more above its own.
        Binary::BitAnd if a.least >= 0 && b.least >= 0 => Range::new(0, a.greatest.min(b.greatest)),
        Binary::BitAnd if a.least >= 0 => Range::new(0, a.greatest),
        Binary::BitAnd if b.least >= 0 => Range::new(0, b.greatest),
        Binary::BitOr | Binary::BitXor if !has_sign && a.has_end() && b.has_end() => {
            let most = a.greatest.max(b.greatest);
            Range::new(0, (1 << (i128::BITS - most.leading_zeros())) - 1)
        }
        Binary::ThreeWay => Range::new(-1, 1),
        Binary::Eq | Binary::Ne | Binary::Lt | Binary::Le | Binary::Gt | Binary::Ge => Range::BOOL,
        _ => own,
    }
}

/// What a shift gives. The bits that leave a number at its top are lost, however Rattle proved it.
pub fn shift(op: Binary, int: Int, a: Range, by: Range) -> Range {
    let own = Range::of(int);
    let (is_left, mode) = match op {
        Binary::Shl(mode) => (true, mode),
        Binary::Shr(mode) => (false, mode),
        _ => return own,
    };
    if a.is_none() {
        return own;
    }
    let Some((least, most)) = shift_by(mode, int.bits(), by) else {
        return own;
    };
    if is_left {
        let exact = a.times(Range::new(power(least), power(most)));
        return match has_room(exact, int) {
            true => exact,
            false => own,
        };
    }
    // One of 128 bits can be past the end of any range.
    let top = |shift: u32| match int.is_signed() {
        true => (i128::MAX >> shift).min(FAR),
        false => i128::try_from(u128::MAX >> shift).map_or(FAR, |it| it.min(FAR)),
    };
    let greatest = match a.greatest {
        FAR => top(least),
        it if it < 0 => it >> most,
        it => it >> least,
    };
    let lowest = match a.least {
        it if it <= -FAR => -top(least) - 1,
        it if it < 0 => it >> least,
        it => it >> most,
    };
    Range::new(lowest, greatest)
}

fn power(of: u32) -> i128 {
    1i128.checked_shl(of).filter(|&it| it > 0).unwrap_or(FAR)
}

pub fn unary(op: Unary, int: Int, a: Range) -> Range {
    let own = Range::of(int);
    if a.is_none() {
        return own;
    }
    match op {
        Unary::LeadingZeros | Unary::TrailingZeros | Unary::CountOnes => {
            Range::new(0, int.bits().into())
        }
        Unary::Neg => own.meet(Range::new(-a.greatest, -a.least)),
        // Only the least number of all has no opposite.
        Unary::Abs(mode) if mode != Mode::Wrapping || a.least > own.least => {
            let least = match a.least <= 0 && a.greatest >= 0 {
                true => 0,
                false => a.least.abs().min(a.greatest.abs()),
            };
            own.meet(Range::new(least, a.magnitude()))
        }
        Unary::Not if int.is_signed() && a.has_end() => Range::new(-a.greatest - 1, -a.least - 1),
        _ => own,
    }
}

/// What a cast of an integer gives.
pub fn cast(kind: Cast, to: Int, a: Range) -> Range {
    let own = Range::of(to);
    match kind {
        _ if a.is_none() => own,
        // Rattle proved that it never changes the number.
        Cast::Exact => own.meet(a),
        Cast::Truncating if a.has_end() && a.is_in(own) => a,
        Cast::Saturating => Range::new(
            a.least.clamp(own.least, own.greatest),
            a.greatest.clamp(own.least, own.greatest),
        ),
        _ => own,
    }
}

#[cfg(test)]
mod test;
