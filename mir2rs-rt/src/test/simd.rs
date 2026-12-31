//! Each operation on a register gives what its loop over the lanes gives.

use crate::simd::{self, Lane, Op, Set, has_registers};
use std::array::from_fn;
use std::cell::Cell;
use std::fmt::Debug;
use std::hint::black_box;

/// Numbers without a pattern, by xorshift.
struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
}

/// A lane's type, for the tests.
trait Sample: Lane + PartialEq + Debug {
    /// It keeps the low bits.
    fn of(bits: u64) -> Self;
    fn has_top_bit(self) -> bool;

    /// Half of these are near an end of the type's range, or a number of bits to shift by.
    fn sample(random: &mut Random) -> Self {
        let bits = random.next();
        let width = 8 * size_of::<Self>() as u32;
        Self::of(match bits >> 60 {
            0..4 => (bits >> 8) % 3,
            4..6 => ((bits >> 8) % 3).wrapping_sub(1),
            6..8 => (1u64 << (width - 1))
                .wrapping_add((bits >> 8) % 3)
                .wrapping_sub(1),
            _ => bits,
        })
    }

    fn vector<const N: usize>(random: &mut Random) -> [Self; N] {
        core::array::from_fn(|_| Self::sample(random))
    }
}

macro_rules! samples {
    ($($ty:ident)+) => {$(
        impl Sample for $ty {
            fn of(bits: u64) -> Self {
                bits as $ty
            }
            fn has_top_bit(self) -> bool {
                self.leading_zeros() == 0
            }
        }
    )+};
}
samples!(i8 u8 i16 u16 i32 u32 i64 u64);

const ROUNDS: usize = if cfg!(miri) { 3 } else { 300 };

/// Runs this with each set of registers that the build has and this CPU can run.
macro_rules! each_set {
    (|$set:ident| $test:block) => {{
        {
            let $set = simd::BUILD;
            $test
        }
        #[cfg(all(
            target_arch = "x86_64",
            not(target_feature = "avx2"),
            not(mir2rs_scalar)
        ))]
        if std::is_x86_feature_detected!("avx2") {
            // SAFETY: the CPU has it.
            let $set = unsafe { simd::Avx2::new() };
            $test
        }
    }};
}

/// Runs the test for one lane, for eight and 32, which fill one register or several, or half of one if they are bytes, and
/// for 17, of which the last fills none. Each is compiled at `opt-level = 3` for each type, operator and set, so another
/// length here costs all builds of these tests. A test of code for one length has that itself.
macro_rules! each_length {
    ($test:ident$(::<$($ty:ty),+>)?($($argument:expr),*)) => {{
        $test::<_, $($($ty,)+)? 1>($($argument),*);
        $test::<_, $($($ty,)+)? 8>($($argument),*);
        $test::<_, $($($ty,)+)? 17>($($argument),*);
        $test::<_, $($($ty,)+)? 32>($($argument),*);
    }};
}

/// Compares `found` with a loop. It isn't generic in the set or the operator, so these share it.
fn agree<T: Sample, U: Lane + PartialEq + Debug, const N: usize>(
    op: Op,
    in_lane: fn(T, T) -> U,
    found: &dyn Fn([T; N], [T; N]) -> [U; N],
) {
    let mut random = Random(0x9e37_79b9_7f4a_7c15);
    for _ in 0..ROUNDS {
        let (a, b) = (T::vector::<N>(&mut random), T::vector::<N>(&mut random));
        let expected: [U; N] = core::array::from_fn(|i| in_lane(a[i], b[i]));
        assert_eq!(
            found(a, b),
            expected,
            "{op:?} of {:?}: {a:?}, {b:?}",
            T::KIND
        );
    }
}

/// An operator on lanes of the first type, which gives some of the second. It is a constant here, as in a generated crate. As a
/// variable, each length of each type would compile all operators.
macro_rules! zip {
    ($set:ident, $from:ident $to:ident, $op:ident, $in_lane:expr) => {
        zip!($set, $from $to, $op, $in_lane, 1 8 17 32)
    };
    ($set:ident, $from:ident $to:ident, $op:ident, $in_lane:expr, $($length:literal)+) => {
        $(agree::<$from, $to, $length>(Op::$op, $in_lane, &|a, b| {
            simd::zip($set, Op::$op, a, b, $in_lane)
        });)+
    };
}

macro_rules! integers {
    ($test:ident: $($ty:ident $unsigned:ident)+) => {
        $($test!($ty $unsigned);)+
    };
}

#[test]
fn operators() {
    each_set!(|set| {
        macro_rules! check {
            ($ty:ident $_:ident) => {
                zip!(set, $ty $ty, Add, |a, b| a.wrapping_add(b));
                zip!(set, $ty $ty, Sub, |a, b| a.wrapping_sub(b));
                zip!(set, $ty $ty, Mul, |a, b| a.wrapping_mul(b));
                zip!(set, $ty $ty, SaturatingAdd, |a, b| a.saturating_add(b));
                zip!(set, $ty $ty, SaturatingSub, |a, b| a.saturating_sub(b));
                zip!(set, $ty $ty, Min, |a, b| Ord::min(a, b));
                zip!(set, $ty $ty, Max, |a, b| Ord::max(a, b));
                zip!(set, $ty $ty, And, |a, b| a & b);
                zip!(set, $ty $ty, Or, |a, b| a | b);
                zip!(set, $ty $ty, Xor, |a, b| a ^ b);
            };
        }
        integers!(check: i8 u8 u8 u8 i16 u16 u16 u16 i32 u32 u32 u32 i64 u64 u64 u64);
    });
}

#[test]
fn comparisons() {
    each_set!(|set| {
        macro_rules! check {
            ($ty:ident $unsigned:ident) => {
                zip!(set, $ty $unsigned, Eq, |a, b| if a == b { !0 } else { 0 });
                zip!(set, $ty $unsigned, Ne, |a, b| if a != b { !0 } else { 0 });
                zip!(set, $ty $unsigned, Lt, |a, b| if a < b { !0 } else { 0 });
                zip!(set, $ty $unsigned, Le, |a, b| if a <= b { !0 } else { 0 });
                zip!(set, $ty $unsigned, Gt, |a, b| if a > b { !0 } else { 0 });
                zip!(set, $ty $unsigned, Ge, |a, b| if a >= b { !0 } else { 0 });
            };
        }
        integers!(check: i8 u8 u8 u8 i16 u16 u16 u16 i32 u32 u32 u32 i64 u64 u64 u64);
        // Lanes of another size.
        zip!(set, u8 u32, Lt, |a, b| if a < b { !0 } else { 0 });
    });
}

#[test]
fn operators_on_floats() {
    each_set!(|set| {
        macro_rules! check {
        ($ty:ident $bits:ident $($op:ident $operator:tt)+) => {{
            fn check<S: Set, const N: usize>(set: S) {
                let mut random = Random(7);
                for _ in 0..ROUNDS {
                    // Infinities and tiny numbers are among them. A NaN's bits may be any.
                    let mut sample = || -> [$ty; N] {
                        core::array::from_fn(|_| $ty::from_bits($bits::sample(&mut random)))
                    };
                    let (a, b) = (sample(), sample());
                    let bits = |it: $ty| if it.is_nan() { None } else { Some(it.to_bits()) };
                    $(
                        let found = simd::zip(set, Op::$op, a, b, |a, b| a $operator b).map(bits);
                        let expected: [_; N] = core::array::from_fn(|i| bits(a[i] $operator b[i]));
                        assert_eq!(found, expected, "{a:?} {} {b:?}", stringify!($operator));
                    )+
                }
            }
            check::<_, 1>(set);
            check::<_, 2>(set);
            check::<_, 3>(set);
            check::<_, 4>(set);
            check::<_, 8>(set);
            check::<_, 16>(set);
        }};
    }
        check!(f32 u32 Add + Sub - Mul * Div /);
        check!(f64 u64 Add + Sub - Mul * Div /);
    });
}

/// Every pair of these numbers in every lane, next to pairs that compare otherwise, so a mask has both answers. A loop
/// over the lanes gives what is right, and has to be what gives it only where there is no instruction.
#[test]
fn comparisons_and_selection_of_floats() {
    each_set!(|set| {
        macro_rules! check {
            ($ty:ident $bits:ident $module:ident $quiet:literal $signaling:literal: $($op:ident $operator:tt)+) => {{
                fn check<S: Set, const N: usize>(set: S) {
                    let edges = [
                        $ty::from_bits($quiet),
                        $ty::from_bits($quiet | $bits::TOP),
                        $ty::from_bits($signaling),
                        $ty::from_bits($signaling | $bits::TOP),
                        $ty::INFINITY,
                        $ty::NEG_INFINITY,
                        0.0,
                        -0.0,
                        // The least and the greatest subnormal, and what follows.
                        $ty::from_bits(1),
                        -$ty::from_bits(1),
                        $ty::MIN_POSITIVE.next_down(),
                        $ty::MIN_POSITIVE,
                        1.0,
                        $ty::next_up(1.0),
                        -1.0,
                        $ty::MAX,
                    ];
                    let count = edges.len();
                    for (first, second) in (0..count * count).map(|it| (it / count, it % count)) {
                        // Hidden, for the CPU to compare them and not LLVM.
                        let a: [$ty; N] = black_box(from_fn(|i| edges[(first + i) % count]));
                        let b: [$ty; N] = black_box(from_fn(|i| edges[(second + 2 * i) % count]));
                        let looped = Cell::new(false);
                        if second == 0 {
                            let found = simd::abs(set, a, |x| {
                                looped.set(true);
                                x.abs()
                            });
                            assert_eq!(found.map($ty::to_bits), a.map(|x| x.to_bits() & !$bits::TOP));
                            assert_eq!(looped.replace(false), !has_registers(set), "abs");
                            let words = simd::bits(set, a, |x| {
                                looped.set(true);
                                x.to_bits()
                            });
                            assert_eq!(words, a.map($ty::to_bits));
                            assert_eq!(looped.replace(false), !has_registers(set), "to_bits");
                            let back = simd::bits(set, words, |x| {
                                looped.set(true);
                                $ty::from_bits(x)
                            });
                            assert_eq!(back.map($ty::to_bits), words);
                            assert_eq!(looped.replace(false), !has_registers(set), "from_bits");
                        }
                        use crate::rt::$module::{min, max};
                        for (op, scalar) in [(Op::Min, min as fn($ty, $ty) -> $ty), (Op::Max, max)] {
                            let found = simd::zip(set, op, a, b, |x, y| {
                                looped.set(true);
                                scalar(x, y)
                            });
                            let expected = from_fn(|i| scalar(a[i], b[i]).to_bits());
                            assert_eq!(found.map($ty::to_bits), expected, "{a:?} {op:?} {b:?}");
                            assert_eq!(looped.replace(false), !has_registers(set), "{op:?}");
                        }
                        $(
                            let looped = Cell::new(false);
                            let found = simd::zip(set, Op::$op, a, b, |a, b| -> $bits {
                                looped.set(true);
                                if a $operator b { !0 } else { 0 }
                            });
                            let expected = from_fn(|i| if a[i] $operator b[i] { !0 } else { 0 });
                            assert_eq!(found, expected, "{a:?} {} {b:?}", stringify!($operator));
                            assert_eq!(looped.get(), !has_registers(set), "{}", stringify!($op));
                        )+
                    }
                }
                check::<_, 1>(set);
                check::<_, 2>(set);
                check::<_, 3>(set);
                check::<_, 4>(set);
                check::<_, 8>(set);
                check::<_, 17>(set);
                if !cfg!(miri) {
                    check::<_, 16>(set);
                    check::<_, 32>(set);
                    check::<_, 64>(set);
                }
            }};
        }
        check!(f32 u32 float32 0x7fc0_1234 0x7f80_0001: Eq == Ne != Lt < Le <= Gt > Ge >=);
        check!(f64 u64 float64 0x7ff8_0000_0000_1234 0x7ff0_0000_0000_0001: Eq == Ne != Lt < Le <= Gt > Ge >=);
    });
}

fn shift<S: Set, T: Sample, const N: usize>(
    set: S,
    is_left: bool,
    count: fn(T) -> u32,
    in_lane: fn(T, T) -> T,
) {
    let mut random = Random(11);
    for _ in 0..ROUNDS {
        let (a, each) = (T::vector::<N>(&mut random), T::vector::<N>(&mut random));
        for amounts in [each, [each[0]; N]] {
            let expected: [T; N] = core::array::from_fn(|i| in_lane(a[i], amounts[i]));
            let found = simd::shift(set, is_left, a, amounts, count, in_lane);
            assert_eq!(
                found,
                expected,
                "{is_left} {:?}: {a:?} {amounts:?}",
                T::KIND
            );
        }
    }
}

fn shift_scalar<S: Set, T: Sample, const N: usize>(
    set: S,
    is_left: bool,
    count: fn(T) -> u32,
    in_lane: fn(T, u32) -> T,
) {
    let mut random = Random(17);
    for _ in 0..ROUNDS {
        let a = T::vector::<N>(&mut random);
        for amount in [0, 1, 7, 8, 15, 16, 31, 32, 63, 64, u32::MAX] {
            let amount = amount.wrapping_add(count(T::sample(&mut random)));
            let expected: [T; N] = core::array::from_fn(|i| in_lane(a[i], amount));
            let found = simd::shift_scalar(set, is_left, a, amount, |a| in_lane(a, amount));
            assert_eq!(found, expected, "{is_left} {:?}: {a:?} {amount}", T::KIND);
        }
    }
}

#[test]
fn shifts() {
    each_set!(|set| {
        macro_rules! check {
            ($ty:ident $_:ident) => {
                each_length!(shift::<$ty>(
                    set,
                    true,
                    |b| b as u32,
                    |a, b| a.wrapping_shl(b as u32)
                ));
                each_length!(shift::<$ty>(
                    set,
                    false,
                    |b| b as u32,
                    |a, b| a.wrapping_shr(b as u32)
                ));
            };
        }
        integers!(check: i8 u8 u8 u8 i16 u16 u16 u16 i32 u32 u32 u32 i64 u64 u64 u64);
    });
}

#[test]
fn scalar_shifts() {
    each_set!(|set| {
        macro_rules! check {
            ($ty:ident $_:ident) => {
                each_length!(shift_scalar::<$ty>(
                    set,
                    true,
                    |b| b as u32,
                    |a, b| a.wrapping_shl(b)
                ));
                each_length!(shift_scalar::<$ty>(
                    set,
                    false,
                    |b| b as u32,
                    |a, b| a.wrapping_shr(b)
                ));
            };
        }
        integers!(check: i8 u8 u8 u8 i16 u16 u16 u16 i32 u32 u32 u32 i64 u64 u64 u64);
    });
}

fn cast<S: Set, T: Sample, U: Sample, const N: usize>(set: S, in_lane: fn(T) -> U) {
    let mut random = Random(13);
    for _ in 0..ROUNDS {
        let a = T::vector::<N>(&mut random);
        assert_eq!(simd::cast(set, a, in_lane), a.map(in_lane), "{a:?}");
    }
}

#[test]
fn casts() {
    each_set!(|set| {
        macro_rules! check {
            ($($from:ident $to:ident)+) => {
                $(each_length!(cast::<$from, $to>(set, |a| a as $to));)+
            };
        }
        // Every step to twice the size, by the sign and by zeros, and all three at once.
        check!(i8 i16 u8 u16 i16 i32 u16 u32 i32 i64 u32 u64 i8 i64 u8 u64);
        // The sign is that of the lanes it takes, whatever it gives.
        check!(i8 u32 u8 i32 i16 u64 u16 i64);
        // Every step to half the size, and more at once.
        check!(i16 u8 u16 i8 i32 i16 u32 u16 i64 u32 u64 i32 i32 u8 u64 i16 i64 i8);
        // The same size.
        check!(i8 u8 u16 i16 i32 u32 u64 i64 u8 u8 i64 i64);
    });
}

/// Integers at either side of a rounding tie and floats at either side of a saturation boundary.
#[test]
fn casts_of_floats() {
    fn check<S: Set, const N: usize>(set: S) {
        let words = [
            0,
            1,
            127,
            128,
            255,
            32767,
            32768,
            65535,
            0x100_0001,
            0x100_0003,
            0x7fff_ffff,
            0x8000_0000,
            0x8000_007f,
            0x8000_0080,
            0x8000_0081,
            0x8000_0180,
            0xffff_ff7f,
            0xffff_ff80,
            u32::MAX,
        ];
        let high = 2147483648.0f32;
        let end = 2.0 * high;
        let floats = [
            f32::NEG_INFINITY,
            (-high).next_down(),
            -high,
            (-high).next_up(),
            -1.75,
            -1.0,
            -0.99,
            -f32::from_bits(1),
            -0.0,
            0.0,
            f32::from_bits(1),
            1.75,
            high.next_down(),
            high,
            high.next_up(),
            end.next_down(),
            end,
            end.next_up(),
            f32::INFINITY,
            f32::NAN,
            f32::from_bits(0xff80_0001),
        ];
        let mut random = Random(19);
        let looped = Cell::new(false);
        for j in 0..words.len() + ROUNDS {
            let a: [u32; N] = black_box(from_fn(|i| {
                if j < words.len() {
                    words[(i + j) % words.len()]
                } else {
                    random.next() as u32
                }
            }));
            macro_rules! integer {
                ($ty:ty) => {{
                    let input = a.map(|x| x as $ty);
                    let found = simd::cast(set, input, |x| {
                        looped.set(true);
                        x as f32
                    });
                    assert_eq!(
                        found.map(f32::to_bits),
                        input.map(|x| (x as f32).to_bits()),
                        "{input:?}"
                    );
                    assert_eq!(looped.replace(false), !has_registers(set), stringify!($ty));
                }};
            }
            integer!(i8);
            integer!(u8);
            integer!(i16);
            integer!(u16);
            integer!(i32);
            integer!(u32);
        }
        for j in 0..floats.len() + ROUNDS {
            let a: [f32; N] = black_box(from_fn(|i| {
                if j < floats.len() {
                    floats[(i + j) % floats.len()]
                } else {
                    f32::from_bits(random.next() as u32)
                }
            }));
            macro_rules! saturate {
                ($ty:ty) => {{
                    let found = simd::cast(set, a, |x| {
                        looped.set(true);
                        x as $ty
                    });
                    assert_eq!(found, a.map(|x| x as $ty), "{a:?}");
                    let scalar = !has_registers(set) || cfg!(all(miri, target_arch = "aarch64"));
                    assert_eq!(looped.replace(false), scalar, stringify!($ty));
                }};
            }
            saturate!(i32);
            saturate!(u32);
        }
        // Unsupported widths still call the scalar oracle.
        assert_eq!(
            simd::cast(set, [f64::INFINITY; N], |x| x as u32),
            [u32::MAX; N]
        );
        assert_eq!(
            simd::cast(set, [f32::INFINITY; N], |x| x as i16),
            [i16::MAX; N]
        );
    }
    each_set!(|set| {
        each_length!(check(set));
        check::<_, 2>(set);
        check::<_, 4>(set);
        check::<_, 16>(set);
        check::<_, 64>(set);
    });
}

fn pack<S: Set, const N: usize>(set: S) {
    const ENDS: [i16; 11] = [i16::MIN, -256, -1, 0, 1, 127, 128, 254, 255, 256, i16::MAX];
    let mut random = Random(41);
    for start in 0..ENDS.len() {
        let ends = core::array::from_fn(|i| ENDS[(start + i) % ENDS.len()]);
        let any = i16::vector::<N>(&mut random);
        for a in [ends, any, any.map(|it| it >> 6)] {
            let expected = a.map(|it| u8::try_from(it.max(0)).unwrap_or(u8::MAX));
            assert_eq!(simd::pack_u8(set, a), expected, "{a:?}");
        }
    }
}

/// The nearest byte of each, in the order of the lanes, also where a pack has two halves.
#[test]
fn packs_of_bytes() {
    each_set!(|set| {
        each_length!(pack(set));
        pack::<_, 4>(set);
        pack::<_, 16>(set);
        pack::<_, 64>(set);
    });
}

fn average<S: Set, const N: usize>(set: S) {
    // Each pair of bytes.
    for first in (0..=u8::MAX).step_by(if cfg!(miri) { 51 } else { 1 }) {
        for start in (0..256).step_by(N) {
            let (a, b) = ([first; N], core::array::from_fn(|i| (start + i) as u8));
            let expected = b.map(|b| (first as u32 + b as u32).div_ceil(2) as u8);
            assert_eq!(simd::avg_u8(set, a, b), expected, "{a:?} {b:?}");
            assert_eq!(simd::avg_u8(set, b, a), expected, "{b:?} {a:?}");
            if cfg!(miri) {
                break;
            }
        }
    }
}

#[test]
fn averages_of_bytes() {
    each_set!(|set| {
        each_length!(average(set));
        average::<_, 4>(set);
        average::<_, 16>(set);
        average::<_, 64>(set);
    });
}

/// So the tests of those are of `isize` and `usize` too.
#[test]
fn a_size_is_the_integer_of_its_width() {
    #[cfg(target_pointer_width = "64")]
    type Signed = i64;
    #[cfg(target_pointer_width = "64")]
    type Unsigned = u64;
    #[cfg(target_pointer_width = "32")]
    type Signed = i32;
    #[cfg(target_pointer_width = "32")]
    type Unsigned = u32;
    fn is<T: Lane, U: Lane + PartialEq>(same: fn(T) -> U) -> bool {
        T::KIND == U::KIND
            && [T::ZERO, T::TOP, T::LAST_BIT].map(same) == [U::ZERO, U::TOP, U::LAST_BIT]
    }
    assert!(is::<isize, Signed>(|it| it as _));
    assert!(is::<usize, Unsigned>(|it| it as _));
}

fn masks<S: Set, M: Sample, T: Sample, const N: usize>(set: S) {
    let mut random = Random(17);
    for _ in 0..ROUNDS {
        let mask = M::vector::<N>(&mut random);
        let (a, b) = (T::vector::<N>(&mut random), T::vector::<N>(&mut random));
        let expected: [T; N] =
            core::array::from_fn(|i| if mask[i].has_top_bit() { a[i] } else { b[i] });
        assert_eq!(
            simd::select(set, mask, a, b, M::has_top_bit),
            expected,
            "{mask:?}"
        );
        let bits = simd::bitmask(set, mask, M::has_top_bit);
        for (i, it) in mask.into_iter().enumerate() {
            assert_eq!(bits >> i & 1 == 1, it.has_top_bit(), "{mask:?}");
        }
        assert_eq!(
            bits.checked_shr(N as u32).unwrap_or(0),
            0,
            "bits of no lane"
        );
        assert_eq!(simd::select_by_bits(bits, a, b), expected, "{mask:?}");
    }
}

#[test]
fn selections_and_bitmasks() {
    each_set!(|set| {
        macro_rules! check {
            ($ty:ident $unsigned:ident) => {
                each_length!(masks::<$ty, $unsigned>(set));
                each_length!(masks::<$unsigned, $ty>(set));
                each_length!(masks::<$unsigned, u16>(set));
            };
        }
        integers!(check: i8 u8 i16 u16 i32 u32 i64 u64);
        // As many lanes as a mask has bits.
        masks::<_, i8, u8, 64>(set);
    });
}

fn fold<S: Set, T: Sample, const N: usize>(set: S, op: Op, in_lane: fn(T, T) -> T) {
    let mut random = Random(19);
    for _ in 0..ROUNDS {
        let (start, a) = (T::sample(&mut random), T::vector::<N>(&mut random));
        let expected = a.into_iter().fold(start, in_lane);
        assert_eq!(
            simd::fold(set, op, start, a, in_lane),
            expected,
            "{op:?} {a:?}"
        );
    }
}

#[test]
fn folds() {
    each_set!(|set| {
        macro_rules! check {
            ($ty:ident $_:ident) => {
                each_length!(fold::<$ty>(set, Op::Add, |a, b| a.wrapping_add(b)));
                each_length!(fold::<$ty>(set, Op::Mul, |a, b| a.wrapping_mul(b)));
                each_length!(fold::<$ty>(set, Op::Min, |a, b| Ord::min(a, b)));
                each_length!(fold::<$ty>(set, Op::Max, |a, b| Ord::max(a, b)));
                each_length!(fold::<$ty>(set, Op::And, |a, b| a & b));
                each_length!(fold::<$ty>(set, Op::Or, |a, b| a | b));
                each_length!(fold::<$ty>(set, Op::Xor, |a, b| a ^ b));
            };
        }
        integers!(check: i8 u8 u8 u8 i16 u16 u16 u16 i32 u32 u32 u32 i64 u64 u64 u64);
    });
}

fn absolute<S: Set, T: Sample, const N: usize>(set: S, in_lane: fn(T) -> T) {
    let mut random = Random(23);
    for _ in 0..ROUNDS {
        let a = T::vector::<N>(&mut random);
        assert_eq!(simd::abs(set, a, in_lane), a.map(in_lane), "{a:?}");
    }
}

#[test]
fn absolute_values() {
    each_set!(|set| {
        each_length!(absolute::<i8>(set, |a| a.wrapping_abs()));
        each_length!(absolute::<i16>(set, |a| a.wrapping_abs()));
        each_length!(absolute::<i32>(set, |a| a.wrapping_abs()));
        each_length!(absolute::<i64>(set, |a| a.wrapping_abs()));
    });
}

fn look_up<S: Set, const N: usize>(set: S) {
    let mut random = Random(29);
    for _ in 0..ROUNDS {
        let table = u8::vector::<N>(&mut random);
        // Most of them are in the table, and the ones past its end are of each kind.
        let indices: [u8; N] = core::array::from_fn(|_| {
            let bits = random.next();
            if bits >> 62 == 0 {
                (bits >> 8) as u8
            } else {
                (bits >> 8) as u8 % (N as u8 + 1)
            }
        });
        let expected = indices.map(|it| table.get(it as usize).copied().unwrap_or(0));
        let found = simd::look_up(set, table, indices, |it| it as usize);
        assert_eq!(found, expected, "{table:?} {indices:?}");
    }
}

#[test]
fn look_ups() {
    each_set!(|set| {
        each_length!(look_up(set));
        // The only length that has an instruction.
        look_up::<_, 16>(set);
    });
}

fn kept<S: Set, T: Sample, const N: usize>(set: S) {
    let mut random = Random(31);
    for _ in 0..ROUNDS {
        let a = T::vector::<N>(&mut random);
        assert_eq!(simd::kept(set, a), a);
        assert_eq!(simd::whole(set, a), a);
    }
}

#[test]
fn kept_lanes() {
    each_set!(|set| {
        each_length!(kept::<u8>(set));
        each_length!(kept::<i16>(set));
        each_length!(kept::<u32>(set));
        each_length!(kept::<u64>(set));
    });
}

/// `N` lanes are two registers.
fn interleaved<S: Set, T: Sample, const N: usize>(set: S) {
    let mut random = Random(37);
    let (a, b) = (T::vector::<N>(&mut random), T::vector::<N>(&mut random));
    let (lanes, both) = (N / 2, [a, b].concat());
    for unit in (0..lanes.ilog2()).map(|it| 1 << it) {
        for (is_high, first, second) in [false, true]
            .into_iter()
            .flat_map(|it| (0..16).map(move |pair| (it, pair / 4, pair % 4)))
        {
            // The second register is the same with its sources the other way around.
            let registers = [
                (unit, is_high, first, second),
                (unit, is_high, second, first),
            ];
            let expected: [T; N] = core::array::from_fn(|at| {
                let (first, second) = [(first, second), (second, first)][at / lanes];
                let (at, start) = (at % lanes, if is_high { lanes / 2 } else { 0 });
                let from = [first, second][at / unit % 2];
                both[from * lanes + start + at / unit / 2 * unit + at % unit]
            });
            let is_used = Cell::new(false);
            let found = simd::interleaved(set, &a, &b, registers, || {
                is_used.set(true);
                expected
            });
            assert_eq!(found, expected, "{registers:?}");
            let has_it = cfg!(target_arch = "aarch64") && has_registers(set);
            assert_eq!(is_used.get(), !has_it);
        }
    }
}

#[test]
fn interleaved_lanes() {
    each_set!(|set| {
        interleaved::<_, u8, 32>(set);
        interleaved::<_, i16, 16>(set);
        interleaved::<_, u32, 8>(set);
        interleaved::<_, i64, 4>(set);
    });
}

/// The rest of these tests would pass with only the loops too.
#[test]
fn registers_are_used_where_the_target_has_them() {
    each_set!(|set| {
        let has_some = cfg!(any(
            target_arch = "x86_64",
            all(
                target_arch = "aarch64",
                target_endian = "little",
                target_feature = "neon"
            ),
            target_feature = "simd128"
        )) && !cfg!(mir2rs_scalar);
        assert_eq!(has_registers(set), has_some);

        let looped = Cell::new(false);
        let note = |a: i16, _: i16| {
            looped.set(true);
            a
        };
        let shift_looped = Cell::new(false);
        let a = [1i16; 8];
        simd::zip(set, Op::Add, a, a, note);
        simd::zip(set, Op::Sub, a, a, note);
        simd::zip(set, Op::Max, a, a, note);
        simd::zip(set, Op::Gt, a, a, note);
        simd::shift(
            set,
            true,
            a,
            a,
            |_| 1,
            |a, _| {
                shift_looped.set(true);
                a
            },
        );
        simd::shift_scalar(set, true, a, 1, |a| {
            shift_looped.set(true);
            a
        });
        let has_shift = has_some && !cfg!(all(miri, target_arch = "aarch64"));
        assert_eq!(shift_looped.get(), !has_shift);
        simd::abs(set, a, |a| note(a, a));
        simd::cast(set, [1u8; 8], |_| note(1, 1));
        simd::select(set, a, a, a, |_| note(1, 1) == 1);
        simd::bitmask(set, a, |_| note(1, 1) == 1);
        assert_eq!(looped.get(), !has_some);

        let checked = cfg!(any(debug_assertions, not(target_pointer_width = "64")));
        looped.set(false);
        let a = black_box([-1.75, -0.0, 0.75, 2147483520.0f32]);
        let found = simd::float_to_int(set, a, |x| {
            looped.set(true);
            x as i32
        });
        assert_eq!(found, a.map(|x| x as i32));
        assert_eq!(
            looped.get(),
            checked || !has_some || cfg!(all(miri, target_arch = "aarch64"))
        );
    });
}

/// The random comparisons also pass if an instruction silently falls back to the loop.
#[cfg(all(target_arch = "x86_64", not(mir2rs_scalar)))]
#[test]
fn optional_x86_instructions_use_the_promised_registers() {
    fn check<S: Set>(set: S) {
        use simd::Register;
        let avx2 = S::Wide::BYTES == 32;
        let ssse3 = avx2 || cfg!(target_feature = "ssse3");
        let sse41 = avx2 || cfg!(target_feature = "sse4.1");
        let looped = Cell::new(false);
        simd::look_up(set, [0u8; 16], [16; 16], |_| {
            looped.set(true);
            16
        });
        assert_eq!(looped.replace(false), !ssse3);

        macro_rules! check {
            ($ty:ty, $($op:ident),+) => {{
                let lanes = [0 as $ty; 16 / size_of::<$ty>()];
                $(
                    simd::zip(set, Op::$op, lanes, lanes, |a, _| {
                        looped.set(true);
                        a
                    });
                    assert_eq!(looped.replace(false), !sse41, stringify!($ty $op));
                )+
            }};
        }
        check!(i8, Min, Max);
        check!(u16, Min, Max);
        check!(i32, Mul, Min, Max);
        check!(u32, Mul, Min, Max);
        check!(i64, Eq);
        check!(u64, Eq);
    }
    each_set!(|set| { check(set) });
}

// Only tests that change the process-wide choice need to take this lock.
static SETS: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[test]
fn a_copy_for_avx2_runs_only_where_the_cpu_has_all_that_it_was_compiled_for() {
    let _sets = SETS.lock().unwrap();
    #[cfg(all(
        target_arch = "x86_64",
        not(all(target_feature = "avx2", target_feature = "fma")),
        not(mir2rs_scalar)
    ))]
    let has_both = std::is_x86_feature_detected!("avx2") && std::is_x86_feature_detected!("fma");
    #[cfg(not(all(
        target_arch = "x86_64",
        not(all(target_feature = "avx2", target_feature = "fma")),
        not(mir2rs_scalar)
    )))]
    let has_both = false;
    assert_eq!(simd::allow_avx2(true), has_both);
    assert!(!simd::allow_avx2(false));
    assert_eq!(simd::allow_avx2(true), has_both);
}

#[cfg(all(
    target_arch = "x86_64",
    target_feature = "sse2",
    not(all(target_feature = "avx2", target_feature = "fma")),
    not(mir2rs_scalar)
))]
mod dispatch {
    use super::{ROUNDS, SETS, simd};
    use simd::choice;
    use std::sync::Barrier;
    use std::sync::atomic::{AtomicU8, Ordering::Relaxed};

    #[test]
    fn a_paused_cpu_probe_cannot_clobber_a_build_override() {
        // Pause after detecting both features. Keep the synthetic result off the real CPU's dispatch path.
        let chosen = AtomicU8::new(choice::UNKNOWN);
        let pause = Barrier::new(2);
        let late = std::thread::scope(|scope| {
            let probe = scope.spawn(|| {
                let initial = chosen.load(Relaxed);
                pause.wait();
                pause.wait();
                assert_eq!(initial, choice::UNKNOWN);
                choice::install(&chosen, true)
            });
            pause.wait();
            choice::set_allowed(&chosen, false);
            pause.wait();
            probe.join().unwrap()
        });
        assert!(!late);
        assert_eq!(chosen.load(Relaxed), choice::BUILD);
    }

    #[test]
    fn parallel_readers_follow_each_avx2_override() {
        let _sets = SETS.lock().unwrap();
        let has_both =
            std::is_x86_feature_detected!("avx2") && std::is_x86_feature_detected!("fma");
        let phase = Barrier::new(3);
        let transitions = || (0..ROUNDS).flat_map(|_| [false, true]);
        std::thread::scope(|scope| {
            for _ in 0..2 {
                scope.spawn(|| {
                    let mut correct = true;
                    for allowed in transitions() {
                        phase.wait();
                        correct &= choice::has_avx2() == (allowed && has_both);
                        phase.wait();
                    }
                    // Finish every phase before asserting so a failure can't strand a peer.
                    assert!(correct);
                });
            }
            let mut correct = true;
            for allowed in transitions() {
                correct &= simd::allow_avx2(allowed) == (allowed && has_both);
                phase.wait();
                phase.wait();
            }
            assert!(correct);
        });
    }
}
