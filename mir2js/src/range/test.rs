use super::*;
use rattle_ir::syntax::Mode::{Saturating, Strict, Wrapping};

struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let it = (self.0 ^ (self.0 >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        let it = (it ^ (it >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        it ^ (it >> 31)
    }

    /// Near a power of 2, or of any size.
    fn number(&mut self) -> u128 {
        let near = (1u128 << (self.next() % 128)).wrapping_add((self.next() % 5).into());
        let any =
            ((u128::from(self.next()) << 64) | u128::from(self.next())) >> (self.next() % 128);
        let it = if self.next().is_multiple_of(2) {
            near.wrapping_sub(2)
        } else {
            any
        };
        if self.next().is_multiple_of(3) {
            it.wrapping_neg()
        } else {
            it
        }
    }
}

/// The range of an integer that may be past all that one has.
fn wide(value: impl TryInto<i128>) -> i128 {
    value.try_into().unwrap_or(i128::MAX)
}

/// Each operator of Rust on random numbers of a type, which have to be in what the range of each operand gives.
macro_rules! check {
    ($random:ident, $T:ident, $int:expr, $($signed:tt)?) => {{
        for _ in 0..4_000 {
            // Two numbers of each operand, of which the range has more.
            let [mut a, mut b, mut c, mut d] = [0; 4].map(|_: i32| $random.number() as $T);
            if a > b { (a, b) = (b, a) }
            if c > d { (c, d) = (d, c) }
            let (x, y) = (Range::new(wide(a), wide(b)), Range::new(wide(c), wide(d)));
            let small = ($random.next() % 200) as u32;
            let by = Range::new(small.into(), (small + 9).into());
            let sees = |what: &str, value: i128, range: Range| {
                assert!(
                    Range::one(value).is_in(range),
                    "{} {what} of {a}..={b} and {c}..={d} (or {small}) has {value}, not in {range:?}",
                    stringify!($T)
                );
            };
            let see = |op: Binary, value: $T| {
                sees(&format!("{op:?}"), wide(value), binary(op, $int, x, y));
            };
            for (l, r) in [(a, c), (a, d), (b, c), (b, d)] {
                see(Binary::Add(Wrapping), l.wrapping_add(r));
                see(Binary::Sub(Wrapping), l.wrapping_sub(r));
                see(Binary::Mul(Wrapping), l.wrapping_mul(r));
                see(Binary::Add(Saturating), l.saturating_add(r));
                see(Binary::Sub(Saturating), l.saturating_sub(r));
                see(Binary::Mul(Saturating), l.saturating_mul(r));
                if let Some(it) = l.checked_add(r) { see(Binary::Add(Strict), it) }
                if let Some(it) = l.checked_sub(r) { see(Binary::Sub(Strict), it) }
                if let Some(it) = l.checked_mul(r) { see(Binary::Mul(Strict), it) }
                if r != 0 {
                    see(Binary::Div(Wrapping), l.wrapping_div(r));
                    see(Binary::Div(Saturating), l.saturating_div(r));
                    see(Binary::Rem(Wrapping), l.wrapping_rem(r));
                }
                if let Some(it) = l.checked_div(r) { see(Binary::Div(Strict), it) }
                see(Binary::Min, l.min(r));
                see(Binary::Max, l.max(r));
                see(Binary::BitAnd, l & r);
                see(Binary::BitOr, l | r);
                see(Binary::BitXor, l ^ r);
                see(Binary::BitNand, !(l & r));
                for n in [small, small + 4, small + 9] {
                    let seen = |op, value: $T| {
                        sees(&format!("{op:?} by {n}"), wide(value), shift(op, $int, x, by));
                    };
                    seen(Binary::Shl(Wrapping), l.wrapping_shl(n));
                    seen(Binary::Shr(Wrapping), l.wrapping_shr(n));
                    if n < $T::BITS {
                        seen(Binary::Shl(Strict), l << n);
                        seen(Binary::Shr(Strict), l >> n);
                    }
                }
            }
            for it in [a, b] {
                let see = |op: Unary, value: i128| {
                    sees(&format!("{op:?}"), value, unary(op, $int, x));
                };
                see(Unary::Not, wide(!it));
                see(Unary::LeadingZeros, it.leading_zeros().into());
                see(Unary::TrailingZeros, it.trailing_zeros().into());
                see(Unary::CountOnes, it.count_ones().into());
                see(Unary::SwapBytes, wide(it.swap_bytes()));
                $(
                    let $signed = ();
                    see(Unary::Abs(Wrapping), wide(it.wrapping_abs()));
                    see(Unary::Abs(Saturating), wide(it.saturating_abs()));
                    if let Some(it) = it.checked_abs() { see(Unary::Abs(Strict), wide(it)) }
                    if let Some(it) = it.checked_neg() { see(Unary::Neg, wide(it)) }
                )?
                macro_rules! casts {
                    ($to:ident, $as:expr) => {
                        sees("truncating", wide(it as $to), cast(Cast::Truncating, $as, x));
                        if let Ok(it) = $to::try_from(it) {
                            sees("exact", wide(it), cast(Cast::Exact, $as, x));
                            sees("saturating", wide(it), cast(Cast::Saturating, $as, x));
                        }
                    };
                }
                casts!(u8, Int::U8);
                casts!(i16, Int::I16);
                casts!(u32, Int::U32);
                casts!(u64, Int::U64);
                casts!(i64, Int::I64);
                casts!(u128, Int::U128);
                casts!(i128, Int::I128);
            }
        }
    }};
}

#[test]
#[expect(irrefutable_let_patterns, reason = "some casts always fit")]
fn a_range_has_what_rust_gives() {
    let mut random = Random(1);
    check!(random, u8, Int::U8,);
    check!(random, u16, Int::U16,);
    check!(random, u32, Int::U32,);
    check!(random, u64, Int::U64,);
    check!(random, u128, Int::U128,);
    check!(random, i8, Int::I8, _signed);
    check!(random, i16, Int::I16, _signed);
    check!(random, i32, Int::I32, _signed);
    check!(random, i64, Int::I64, _signed);
    check!(random, i128, Int::I128, _signed);
}

#[test]
fn a_range_that_grows_stops() {
    let mut range = Range::one(0);
    let mut steps = 0;
    while range != Range::ANY {
        let next = Range::new(range.least - 1, range.greatest + 1);
        range = range.widen(next);
        assert!(next.is_in(range));
        steps += 1;
        assert!(steps <= STEPS.len());
    }
}

#[test]
fn only_some_sums_have_room() {
    let length = Range::LENGTHS;
    let sum = |a, b| binary(Binary::Add(Strict), Int::U64, a, b);
    assert!(sum(length, length).is_plain());
    assert!(!sum(length, Range::new(0, SAFE)).is_plain());
    assert!(!sum(Range::of(Int::U64), Range::one(0)).is_plain());
    assert_eq!(length.widen(Range::new(0, LENGTH + 1)), Range::new(0, SAFE));
}
