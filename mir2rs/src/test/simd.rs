//! Each operation on a register gives what its loop over the lanes gives.

use crate::simd::{self, Lane, Op, Set, has_registers};
use std::cell::Cell;
use std::fmt::Debug;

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
samples!(i8 u8 i16 u16 i32 u32 i64 u64 isize usize);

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

/// Runs the test for each number of lanes, some of which fill no register.
macro_rules! each_length {
    ($test:ident$(::<$($ty:ty),+>)?($($argument:expr),*)) => {{
        $test::<_, $($($ty,)+)? 1>($($argument),*);
        $test::<_, $($($ty,)+)? 2>($($argument),*);
        $test::<_, $($($ty,)+)? 3>($($argument),*);
        $test::<_, $($($ty,)+)? 4>($($argument),*);
        $test::<_, $($($ty,)+)? 8>($($argument),*);
        $test::<_, $($($ty,)+)? 16>($($argument),*);
        $test::<_, $($($ty,)+)? 17>($($argument),*);
        $test::<_, $($($ty,)+)? 32>($($argument),*);
        $test::<_, $($($ty,)+)? 64>($($argument),*);
    }};
}

#[track_caller]
fn zip<S: Set, T: Sample, U: Lane + PartialEq + Debug, const N: usize>(
    set: S,
    op: Op,
    in_lane: fn(T, T) -> U,
) {
    let mut random = Random(0x9e37_79b9_7f4a_7c15);
    for _ in 0..ROUNDS {
        let (a, b) = (T::vector::<N>(&mut random), T::vector::<N>(&mut random));
        let expected: [U; N] = core::array::from_fn(|i| in_lane(a[i], b[i]));
        let found = simd::zip(set, op, a, b, in_lane);
        assert_eq!(found, expected, "{op:?} of {:?}: {a:?}, {b:?}", T::KIND);
    }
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
                each_length!(zip::<$ty, $ty>(set, Op::Add, |a, b| a.wrapping_add(b)));
                each_length!(zip::<$ty, $ty>(set, Op::Sub, |a, b| a.wrapping_sub(b)));
                each_length!(zip::<$ty, $ty>(set, Op::Mul, |a, b| a.wrapping_mul(b)));
                each_length!(zip::<$ty, $ty>(set, Op::SaturatingAdd, |a, b| a.saturating_add(b)));
                each_length!(zip::<$ty, $ty>(set, Op::SaturatingSub, |a, b| a.saturating_sub(b)));
                each_length!(zip::<$ty, $ty>(set, Op::Min, |a, b| Ord::min(a, b)));
                each_length!(zip::<$ty, $ty>(set, Op::Max, |a, b| Ord::max(a, b)));
                each_length!(zip::<$ty, $ty>(set, Op::And, |a, b| a & b));
                each_length!(zip::<$ty, $ty>(set, Op::Or, |a, b| a | b));
                each_length!(zip::<$ty, $ty>(set, Op::Xor, |a, b| a ^ b));
            };
        }
        integers!(check: i8 u8 u8 u8 i16 u16 u16 u16 i32 u32 u32 u32 i64 u64 u64 u64 isize usize usize usize);
    });
}

#[test]
fn comparisons() {
    each_set!(|set| {
        macro_rules! check {
            ($ty:ident $unsigned:ident) => {
                each_length!(zip::<$ty, $unsigned>(set, Op::Eq, |a, b| if a == b {
                    !0
                } else {
                    0
                }));
                each_length!(zip::<$ty, $unsigned>(set, Op::Ne, |a, b| if a != b {
                    !0
                } else {
                    0
                }));
                each_length!(zip::<$ty, $unsigned>(set, Op::Lt, |a, b| if a < b {
                    !0
                } else {
                    0
                }));
                each_length!(zip::<$ty, $unsigned>(set, Op::Le, |a, b| if a <= b {
                    !0
                } else {
                    0
                }));
                each_length!(zip::<$ty, $unsigned>(set, Op::Gt, |a, b| if a > b {
                    !0
                } else {
                    0
                }));
                each_length!(zip::<$ty, $unsigned>(set, Op::Ge, |a, b| if a >= b {
                    !0
                } else {
                    0
                }));
            };
        }
        integers!(check: i8 u8 u8 u8 i16 u16 u16 u16 i32 u32 u32 u32 i64 u64 u64 u64 isize usize usize usize);
        // Lanes of another size.
        each_length!(zip::<u8, u32>(set, Op::Lt, |a, b| if a < b {
            !0
        } else {
            0
        }));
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
        integers!(check: i8 u8 u8 u8 i16 u16 u16 u16 i32 u32 u32 u32 i64 u64 u64 u64 isize usize usize usize);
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
        ($from:ident $_:ident) => {
            check!($from: i8 u8 i16 u16 i32 u32 i64 u64 isize usize);
        };
        ($from:ident: $($to:ident)+) => {
            $(each_length!(cast::<$from, $to>(set, |a| a as $to));)+
        };
    }
        integers!(check: i8 u8 u8 u8 i16 u16 u16 u16 i32 u32 u32 u32 i64 u64 u64 u64 isize usize usize usize);
    });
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
        integers!(check: i8 u8 i16 u16 i32 u32 i64 u64 isize usize);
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
        integers!(check: i8 u8 u8 u8 i16 u16 u16 u16 i32 u32 u32 u32 i64 u64 u64 u64 isize usize usize usize);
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
        each_length!(absolute::<isize>(set, |a| a.wrapping_abs()));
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
            target_arch = "aarch64",
            target_feature = "simd128"
        )) && !cfg!(mir2rs_scalar);
        assert_eq!(has_registers(set), has_some);

        let looped = Cell::new(false);
        let note = |a: i16, _: i16| {
            looped.set(true);
            a
        };
        let a = [1i16; 8];
        simd::zip(set, Op::Add, a, a, note);
        simd::zip(set, Op::Sub, a, a, note);
        simd::zip(set, Op::Max, a, a, note);
        simd::zip(set, Op::Gt, a, a, note);
        simd::shift(set, true, a, a, |_| 1, note);
        simd::abs(set, a, |a| note(a, a));
        simd::cast(set, [1u8; 8], |_| note(1, 1));
        simd::select(set, a, a, a, |_| note(1, 1) == 1);
        simd::bitmask(set, a, |_| note(1, 1) == 1);
        assert_eq!(looped.get(), !has_some);
    });
}

#[test]
fn a_copy_for_avx2_runs_only_where_the_cpu_has_all_that_it_was_compiled_for() {
    #[cfg(all(
        target_arch = "x86_64",
        not(target_feature = "avx2"),
        not(mir2rs_scalar)
    ))]
    let has_both = std::is_x86_feature_detected!("avx2") && std::is_x86_feature_detected!("fma");
    #[cfg(not(all(
        target_arch = "x86_64",
        not(target_feature = "avx2"),
        not(mir2rs_scalar)
    )))]
    let has_both = false;
    assert_eq!(simd::allow_avx2(true), has_both);
    assert!(!simd::allow_avx2(false));
    assert_eq!(simd::allow_avx2(true), has_both);
}
