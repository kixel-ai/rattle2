//! What the Rust that `mir2rs` writes calls. `mir2rs` copies this file into each crate.
//!
//! A `strict` operator of MIR is undefined where it can't give the exact result, and Rattle proves that this never
//! happens. That proof takes a `usize` to have 64 bits, since `core` and `alloc` have no 32-bit verdict yet. So
//! [`must`] trusts it only there, and a debug build checks it even then. On a 32-bit target it is always checked.

use core::cell::UnsafeCell;
use core::mem::MaybeUninit;
use std::collections::TryReserveError;

// ---- Facts that Rattle proved

/// # Safety
/// On a 64-bit target the condition has to hold. Elsewhere this aborts if it doesn't.
#[inline(always)]
pub const unsafe fn must(condition: bool) {
    #[cfg(target_pointer_width = "64")]
    // SAFETY: the caller promises it.
    unsafe {
        core::hint::assert_unchecked(condition)
    }
    #[cfg(not(target_pointer_width = "64"))]
    if !condition {
        overflow()
    }
}

#[cfg(not(target_pointer_width = "64"))]
#[cold]
#[inline(never)]
const fn overflow() -> ! {
    // Its frame is `extern "C"`, so this can't unwind into the translated code.
    const extern "C" fn stop() -> ! {
        panic!("arithmetic that Rattle proved only for 64-bit targets has overflowed")
    }
    stop()
}

/// # Safety
/// Nothing may reach it on a 64-bit target. Elsewhere this aborts if reached.
#[inline(always)]
pub const unsafe fn unreachable() -> ! {
    #[cfg(target_pointer_width = "64")]
    // SAFETY: the caller promises it.
    unsafe {
        core::hint::unreachable_unchecked()
    }
    #[cfg(not(target_pointer_width = "64"))]
    {
        // As in overflow(), the panic cannot unwind into translated code.
        #[cold]
        #[inline(never)]
        const extern "C" fn stop() -> ! {
            panic!("reached an edge Rattle proved unreachable only for 64-bit targets")
        }
        stop()
    }
}

/// A number that Rattle's `usize` has room for. One that the target's doesn't stops the build.
pub const fn word(number: u64) -> usize {
    assert!(
        number as usize as u64 == number,
        "a number is too large for a 32-bit target"
    );
    number as usize
}

pub const fn signed_word(number: i64) -> isize {
    assert!(
        number as isize as i64 == number,
        "a number is too large for a 32-bit target"
    );
    number as isize
}

/// Picks a layout's number for the size of a pointer.
pub const fn pick(narrow: u64, wide: u64) -> usize {
    if size_of::<usize>() == 4 {
        word(narrow)
    } else {
        wide as usize
    }
}

/// Only layouts with eight-byte scalars can need a third choice.
pub const fn pick_layout(narrow4: u64, narrow8: u64, wide: u64) -> usize {
    if align_of::<u64>() == 4 {
        word(narrow4)
    } else {
        pick(narrow8, wide)
    }
}

pub const fn only_align8(offset: usize) -> usize {
    assert!(
        align_of::<u64>() == 8,
        "a static has another layout with four-byte u64 alignment"
    );
    offset
}

/// An offset that Rattle computed for its own target.
pub const fn only_wide(offset: usize) -> usize {
    assert!(
        size_of::<usize>() == 8,
        "a static has another layout on a 32-bit target"
    );
    offset
}

/// Stops the build if rustc lays out a type in another way than Rattle does.
pub const fn check_layout<T>(size: usize, align: usize) {
    assert!(size_of::<T>() == size, "a type has another size in Rust");
    assert!(
        align_of::<T>() == align,
        "a type has another alignment in Rust"
    );
}

// ---- Arithmetic

pub trait Int: Copy {
    /// # Safety
    /// The result has to fit, as in [`must`]. So it is for the others.
    unsafe fn add(self, other: Self) -> Self;
    /// # Safety
    /// See `add`.
    unsafe fn sub(self, other: Self) -> Self;
    /// # Safety
    /// See `add`.
    unsafe fn mul(self, other: Self) -> Self;
    /// # Safety
    /// See `add`. The divisor can't be zero either.
    unsafe fn div(self, other: Self) -> Self;
    /// # Safety
    /// See `div`.
    unsafe fn rem(self, other: Self) -> Self;
    /// # Safety
    /// See `add`.
    unsafe fn neg(self) -> Self;
    /// # Safety
    /// The amount has to be less than the type's width.
    unsafe fn shl(self, amount: u64) -> Self;
    /// # Safety
    /// See `shl`.
    unsafe fn shr(self, amount: u64) -> Self;
}

macro_rules! ints {
    ($($ty:ident)+) => {$(
        impl Int for $ty {
            #[inline(always)]
            unsafe fn add(self, other: Self) -> Self {
                // SAFETY: the caller promises that it fits.
                #[cfg(target_pointer_width = "64")]
                return unsafe { self.unchecked_add(other) };
                #[cfg(not(target_pointer_width = "64"))]
                self.checked_add(other).unwrap_or_else(|| overflow())
            }

            #[inline(always)]
            unsafe fn sub(self, other: Self) -> Self {
                // SAFETY: the caller promises that it fits.
                #[cfg(target_pointer_width = "64")]
                return unsafe { self.unchecked_sub(other) };
                #[cfg(not(target_pointer_width = "64"))]
                self.checked_sub(other).unwrap_or_else(|| overflow())
            }

            #[inline(always)]
            unsafe fn mul(self, other: Self) -> Self {
                // SAFETY: the caller promises that it fits.
                #[cfg(target_pointer_width = "64")]
                return unsafe { self.unchecked_mul(other) };
                #[cfg(not(target_pointer_width = "64"))]
                self.checked_mul(other).unwrap_or_else(|| overflow())
            }

            #[inline(always)]
            #[allow(unused_comparisons, reason = "only some of the types have a sign")]
            unsafe fn div(self, other: Self) -> Self {
                // SAFETY: the caller promises both.
                unsafe {
                    must(other != 0);
                    must(!($ty::MIN < 0 && self == $ty::MIN && other == !0));
                }
                self / other
            }

            #[inline(always)]
            #[allow(unused_comparisons, reason = "only some of the types have a sign")]
            unsafe fn rem(self, other: Self) -> Self {
                // SAFETY: the caller promises both.
                unsafe {
                    must(other != 0);
                    must(!($ty::MIN < 0 && self == $ty::MIN && other == !0));
                }
                self % other
            }

            #[inline(always)]
            unsafe fn neg(self) -> Self {
                // SAFETY: the caller promises that it fits.
                unsafe { Int::sub(0, self) }
            }

            #[inline(always)]
            unsafe fn shl(self, amount: u64) -> Self {
                // SAFETY: the caller promises it.
                unsafe { must(amount < $ty::BITS as u64) };
                self.wrapping_shl(amount as u32)
            }

            #[inline(always)]
            unsafe fn shr(self, amount: u64) -> Self {
                // SAFETY: the caller promises it.
                unsafe { must(amount < $ty::BITS as u64) };
                self.wrapping_shr(amount as u32)
            }
        }
    )+};
}
ints! { u8 u16 u32 u64 u128 usize i8 i16 i32 i64 i128 isize }

/// Casts an integer that the other type has to hold too, as in [`must`].
macro_rules! exact {
    ($value:expr, $from:ident, $to:ident) => {{
        let value: $from = $value;
        let cast = value as $to;
        $crate::rt::must(cast as $from == value && (cast < (0 as $to)) == (value < (0 as $from)));
        cast
    }};
}
pub(crate) use exact;

/// Casts a float to an integer that has to hold what is left without the fraction, as in [`must`]. A build that trusts that has
/// only the instruction.
macro_rules! float_to_int {
    ($value:expr, $from:ident, $to:ident) => {{
        let value: $from = $value;
        if cfg!(any(debug_assertions, not(target_pointer_width = "64"))) {
            // Half of the first number past the end is a power of two, so it is exact as a float. Twice that is too, or infinite.
            let half = ($to::MAX / 2 + 1) as $from;
            let whole = value.trunc();
            // No NaN is in any range.
            $crate::rt::must(whole >= $to::MIN as $from && whole < half * 2.0);
        }
        value.to_int_unchecked::<$to>()
    }};
}
pub(crate) use float_to_int;

/// Casts an integer, and stops at the ends of the other type's range.
macro_rules! saturate {
    ($value:expr, $from:ident, $to:ident) => {{
        let value: $from = $value;
        match <$to>::try_from(value) {
            Ok(it) => it,
            Err(_) if value < (0 as $from) => $to::MIN,
            Err(_) => $to::MAX,
        }
    }};
}
pub(crate) use saturate;

/// -1, 0 or 1.
#[inline(always)]
pub fn three_way<T: PartialOrd>(left: T, right: T) -> i8 {
    (left > right) as i8 - (left < right) as i8
}

// ---- Bit operations. MIR numbers are bit strings here, including signed operands.

#[inline]
#[allow(
    unknown_lints,
    clippy::manual_isolate_lowest_one,
    reason = "keep Rust 1.91 compatibility"
)]
pub(crate) fn move_bits_scalar<const DEPOSIT: bool>(bits: u128, mut mask: u128) -> u128 {
    let mut result = 0;
    let mut packed = 1;
    while mask != 0 {
        let rest = mask & (mask - 1);
        let place = mask & mask.wrapping_neg();
        let (from, to) = if DEPOSIT {
            (packed, place)
        } else {
            (place, packed)
        };
        if bits & from != 0 {
            result |= to;
        }
        mask = rest;
        packed <<= 1;
    }
    result
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "bmi2")]
fn move_bits_x86<const DEPOSIT: bool>(bits: u128, mask: u128) -> u128 {
    use core::arch::x86_64::{_pdep_u64, _pext_u64};
    let (low, high) = (mask as u64, (mask >> 64) as u64);
    let rank = low.count_ones();
    if DEPOSIT {
        u128::from(_pdep_u64(bits as u64, low))
            | (u128::from(_pdep_u64((bits >> rank) as u64, high)) << 64)
    } else {
        u128::from(_pext_u64(bits as u64, low))
            | (u128::from(_pext_u64((bits >> 64) as u64, high)) << rank)
    }
}

#[inline]
pub fn move_bits<const DEPOSIT: bool>(bits: u128, mask: u128) -> u128 {
    #[cfg(all(target_arch = "x86_64", not(mir2rs_scalar)))]
    if std::is_x86_feature_detected!("bmi2") {
        // SAFETY: BMI2 was detected above.
        return unsafe { move_bits_x86::<DEPOSIT>(bits, mask) };
    }
    move_bits_scalar::<DEPOSIT>(bits, mask)
}

#[inline]
pub(crate) fn product_scalar(a: u64, mut b: u64) -> u128 {
    let mut product = 0;
    while b != 0 {
        product ^= u128::from(a) << b.trailing_zeros();
        b &= b - 1;
    }
    product
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "pclmulqdq")]
fn product_x86(a: u64, b: u64) -> u128 {
    use core::arch::x86_64::{_mm_clmulepi64_si128, _mm_set_epi64x};
    let product = _mm_clmulepi64_si128(_mm_set_epi64x(0, a as i64), _mm_set_epi64x(0, b as i64), 0);
    // SAFETY: both are 128 bits and x86 places the low lane first.
    unsafe { core::mem::transmute(product) }
}

#[cfg(all(target_arch = "aarch64", target_endian = "little"))]
#[target_feature(enable = "aes")]
fn product_arm(a: u64, b: u64) -> u128 {
    core::arch::aarch64::vmull_p64(a, b)
}

#[inline]
fn product(a: u64, b: u64) -> u128 {
    #[cfg(all(target_arch = "x86_64", not(mir2rs_scalar)))]
    if std::is_x86_feature_detected!("pclmulqdq") {
        // SAFETY: PCLMULQDQ was detected above.
        return unsafe { product_x86(a, b) };
    }
    #[cfg(all(target_arch = "aarch64", target_endian = "little", not(mir2rs_scalar)))]
    if std::arch::is_aarch64_feature_detected!("aes")
        && std::arch::is_aarch64_feature_detected!("pmull")
    {
        // SAFETY: Rust groups PMULL under aes. Both were detected above.
        return unsafe { product_arm(a, b) };
    }
    product_scalar(a, b)
}

/// Both inputs are zero-extended from WIDTH bits. Split a 128-bit input into two polynomials.
#[inline]
pub fn carryless<const WIDTH: u32>(a: u128, b: u128) -> (u128, u128) {
    let (a0, b0) = (a as u64, b as u64);
    let low = product(a0, b0);
    if WIDTH < 128 {
        return (low & ((1u128 << WIDTH) - 1), low >> WIDTH);
    }
    let (a1, b1) = ((a >> 64) as u64, (b >> 64) as u64);
    let middle = product(a0, b1) ^ product(a1, b0);
    (low ^ (middle << 64), product(a1, b1) ^ (middle >> 64))
}

// ---- FIPS 180-4 §6.2.2. MIR passes the four sums W[t] + K[t].

#[inline(always)]
fn sha256_round(state: [u32; 8], sum: u32) -> [u32; 8] {
    let [a, b, c, d, e, f, g, h] = state;
    let sigma0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
    let sigma1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
    let choice = (e & f) ^ (!e & g);
    let majority = (a & b) ^ (a & c) ^ (b & c);
    let temp1 = h
        .wrapping_add(sigma1)
        .wrapping_add(choice)
        .wrapping_add(sum);
    let temp2 = sigma0.wrapping_add(majority);
    [
        temp1.wrapping_add(temp2),
        a,
        b,
        c,
        d.wrapping_add(temp1),
        e,
        f,
        g,
    ]
}

#[inline(always)]
pub(crate) fn sha256_rounds_scalar(state: [u32; 8], words: [u32; 4]) -> [u32; 8] {
    words.into_iter().fold(state, sha256_round)
}

#[inline(always)]
pub(crate) fn sha256_schedule_scalar(words: [u32; 16]) -> [u32; 4] {
    let next = |w2: u32, w7: u32, w15: u32, w16: u32| {
        (w2.rotate_right(17) ^ w2.rotate_right(19) ^ (w2 >> 10))
            .wrapping_add(w7)
            .wrapping_add(w15.rotate_right(7) ^ w15.rotate_right(18) ^ (w15 >> 3))
            .wrapping_add(w16)
    };
    let first = next(words[14], words[9], words[1], words[0]);
    let second = next(words[15], words[10], words[2], words[1]);
    [
        first,
        second,
        next(first, words[11], words[3], words[2]),
        next(second, words[12], words[4], words[3]),
    ]
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "sha")]
fn sha256_rounds_x86(state: [u32; 8], words: [u32; 4]) -> [u32; 8] {
    use core::arch::x86_64::{__m128i, _mm_sha256rnds2_epu32, _mm_shuffle_epi32};
    // SHA-NI reads ABEF and CDGH from high to low. Two rounds turn the old ABEF into CDGH.
    let [a, b, c, d, e, f, g, h] = state;
    // SAFETY: each register holds four u32 lanes, least significant first.
    unsafe {
        let abef = core::mem::transmute::<[u32; 4], __m128i>([f, e, b, a]);
        let cdgh = core::mem::transmute::<[u32; 4], __m128i>([h, g, d, c]);
        let sums = core::mem::transmute::<[u32; 4], __m128i>(words);
        let cdgh = _mm_sha256rnds2_epu32(cdgh, abef, sums);
        let abef = _mm_sha256rnds2_epu32(abef, cdgh, _mm_shuffle_epi32(sums, 0x0e));
        let [f, e, b, a]: [u32; 4] = core::mem::transmute(abef);
        let [h, g, d, c]: [u32; 4] = core::mem::transmute(cdgh);
        [a, b, c, d, e, f, g, h]
    }
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "sha")]
fn sha256_schedule_x86(words: [u32; 16]) -> [u32; 4] {
    use core::arch::x86_64::{__m128i, _mm_add_epi32, _mm_sha256msg1_epu32, _mm_sha256msg2_epu32};
    // SAFETY: the four registers hold the sixteen words in order, earliest in the low lane.
    unsafe {
        let [a, b, _, d]: [__m128i; 4] = core::mem::transmute(words);
        let w7 =
            core::mem::transmute::<[u32; 4], __m128i>([words[9], words[10], words[11], words[12]]);
        let partial = _mm_add_epi32(_mm_sha256msg1_epu32(a, b), w7);
        core::mem::transmute(_mm_sha256msg2_epu32(partial, d))
    }
}

#[cfg(all(target_arch = "aarch64", target_endian = "little"))]
#[target_feature(enable = "sha2")]
fn sha256_rounds_arm(state: [u32; 8], words: [u32; 4]) -> [u32; 8] {
    use core::arch::aarch64::{uint32x4_t, vsha256h2q_u32, vsha256hq_u32};
    // SAFETY: each register holds four u32 lanes in array order.
    unsafe {
        let [a, b]: [uint32x4_t; 2] = core::mem::transmute(state);
        let sums = core::mem::transmute::<[u32; 4], uint32x4_t>(words);
        core::mem::transmute([vsha256hq_u32(a, b, sums), vsha256h2q_u32(b, a, sums)])
    }
}

#[cfg(all(target_arch = "aarch64", target_endian = "little"))]
#[target_feature(enable = "sha2")]
fn sha256_schedule_arm(words: [u32; 16]) -> [u32; 4] {
    use core::arch::aarch64::{uint32x4_t, vsha256su0q_u32, vsha256su1q_u32};
    // SAFETY: each register holds four u32 lanes in array order.
    unsafe {
        let [a, b, c, d]: [uint32x4_t; 4] = core::mem::transmute(words);
        core::mem::transmute(vsha256su1q_u32(vsha256su0q_u32(a, b), c, d))
    }
}

#[inline(always)]
pub fn sha256_rounds(state: [u32; 8], words: [u32; 4]) -> [u32; 8] {
    #[cfg(all(target_arch = "x86_64", not(mir2rs_scalar)))]
    if std::is_x86_feature_detected!("sha") {
        // SAFETY: all features required by the callee were detected above.
        return unsafe { sha256_rounds_x86(state, words) };
    }
    #[cfg(all(target_arch = "aarch64", target_endian = "little", not(mir2rs_scalar)))]
    if std::arch::is_aarch64_feature_detected!("sha2") {
        // SAFETY: the feature test above is for this call.
        return unsafe { sha256_rounds_arm(state, words) };
    }
    sha256_rounds_scalar(state, words)
}

#[inline(always)]
pub fn sha256_schedule(words: [u32; 16]) -> [u32; 4] {
    #[cfg(all(target_arch = "x86_64", not(mir2rs_scalar)))]
    if std::is_x86_feature_detected!("sha") {
        // SAFETY: all features required by the callee were detected above.
        return unsafe { sha256_schedule_x86(words) };
    }
    #[cfg(all(target_arch = "aarch64", target_endian = "little", not(mir2rs_scalar)))]
    if std::arch::is_aarch64_feature_detected!("sha2") {
        // SAFETY: the feature test above is for this call.
        return unsafe { sha256_schedule_arm(words) };
    }
    sha256_schedule_scalar(words)
}

macro_rules! floats {
    ($($name:ident $ty:ident $canonical:literal)+) => {$(
        pub mod $name {
            /// The one with the least number, or the one that isn't a NaN.
            #[inline(always)]
            pub fn min(x: $ty, y: $ty) -> $ty {
                if x.is_nan() || y < x { y } else { x }
            }

            #[inline(always)]
            pub fn max(x: $ty, y: $ty) -> $ty {
                if x.is_nan() || x < y { y } else { x }
            }

            /// A NaN if either is, and -0 is less than 0.
            #[inline(always)]
            pub fn minimum(x: $ty, y: $ty) -> $ty {
                extreme(x, y, true)
            }

            #[inline(always)]
            pub fn maximum(x: $ty, y: $ty) -> $ty {
                extreme(x, y, false)
            }

            #[inline(always)]
            fn extreme(x: $ty, y: $ty, wants_least: bool) -> $ty {
                if x.is_nan() || y.is_nan() {
                    return $ty::from_bits($canonical);
                }
                let is_less = x < y || x == y && x.is_sign_negative();
                if is_less == wants_least { x } else { y }
            }

            /// The same number, with one fixed NaN for every NaN.
            #[inline(always)]
            pub fn canonical(x: $ty) -> $ty {
                if x.is_nan() { $ty::from_bits($canonical) } else { x }
            }
        }
    )+};
}
floats! { float32 f32 0x7fc0_0000  float64 f64 0x7ff8_0000_0000_0000 }

// ---- Values

/// # Safety
/// All zeros has to be a value of the type, as it is of each type that `mir2rs` writes.
#[inline(always)]
pub const unsafe fn zeroed<T: Copy>() -> T {
    // SAFETY: the caller promises it.
    unsafe { MaybeUninit::zeroed().assume_init() }
}

/// Bytes that hold nothing yet.
///
/// # Safety
/// The type has to be a [`Blob`], or an enum that is one.
#[inline(always)]
#[expect(
    clippy::uninit_assumed_init,
    reason = "a `Blob` is of `MaybeUninit`, which any bytes are"
)]
pub const unsafe fn uninit<T: Copy>() -> T {
    // SAFETY: the caller promises that any bytes are a value.
    unsafe { MaybeUninit::uninit().assume_init() }
}

/// As if the value were stored, and then loaded at another type of its size.
///
/// # Safety
/// The bytes have to be a value of the other type.
#[inline(always)]
pub const unsafe fn transmute<From: Copy, To: Copy>(value: From) -> To {
    const { assert!(size_of::<From>() == size_of::<To>()) };
    // SAFETY: the sizes are equal, and the caller promises the rest.
    unsafe { (&raw const value).cast::<To>().read_unaligned() }
}

/// A transmute guarded by the layout in MIR. Abort if the sizes differ here.
///
/// # Safety
/// When the sizes match, the bytes have to be a value of `To`.
#[inline(always)]
pub unsafe fn transmute_or_abort<From: Copy, To: Copy>(value: From) -> To {
    if size_of::<From>() != size_of::<To>() {
        abort()
    }
    // SAFETY: the sizes are equal, and the caller promises the rest.
    unsafe { (&raw const value).cast::<To>().read_unaligned() }
}

/// A pointer that Rattle proved isn't null, as in [`must`].
///
/// # Safety
/// See [`must`].
#[inline(always)]
pub unsafe fn non_null(it: *mut u8) -> *mut u8 {
    // SAFETY: the caller promises it.
    unsafe { must(!it.is_null()) };
    it
}

/// The same for one that becomes a value's field, which LLVM would test for null, since that is how `None` is stored. On a
/// 32-bit target [`must`] would only add a test of its own, so this does nothing there.
///
/// # Safety
/// See [`must`].
#[inline(always)]
pub unsafe fn non_null_field(it: *mut u8) -> *mut u8 {
    #[cfg(target_pointer_width = "64")]
    // SAFETY: the caller promises it.
    return unsafe { non_null(it) };
    #[cfg(not(target_pointer_width = "64"))]
    it
}

/// Wrapping arithmetic can give zero on 32 bits even when Rattle excluded it on 64.
#[cfg(target_pointer_width = "32")]
#[inline(always)]
pub fn non_zero(valid: bool) {
    if !valid {
        // SAFETY: this aborts on 32-bit targets.
        unsafe { unreachable() }
    }
}

/// Where a `u128`, or an array of them, lies in memory. Rattle aligns one to 16 bytes on each target, and Rust to 8 on
/// 32-bit ARM. A field has an empty array of these before it, which moves it to where Rattle has it.
#[derive(Clone, Copy)]
#[repr(C, align(16))]
pub struct Aligned16<T>(pub T);

/// Rust gives `u64` four-byte alignment on some 32-bit targets.
#[derive(Clone, Copy)]
#[repr(C, align(8))]
pub struct Aligned8<T>(pub T);

/// An enum's alignment and whether it has a pointer, for the type of its bytes.
pub struct Align<const BYTES: usize, const HAS_POINTER: bool>;

pub trait Unit {
    type Unit: Copy;
}

macro_rules! units {
    ($bytes:literal, $plain:ty, $pointer:ty) => {
        impl Unit for Align<$bytes, false> {
            type Unit = $plain;
        }
        impl Unit for Align<$bytes, true> {
            type Unit = $pointer;
        }
        const _: () = {
            check_layout::<<Align<$bytes, false> as Unit>::Unit>($bytes, $bytes);
            check_layout::<<Align<$bytes, true> as Unit>::Unit>($bytes, $bytes);
        };
    };
}
units!(1, u8, u8);
units!(2, u16, u16);
#[cfg(target_pointer_width = "64")]
units!(4, u32, u32);
#[cfg(target_pointer_width = "64")]
units!(8, u64, *mut u8);
#[cfg(not(target_pointer_width = "64"))]
units!(4, u32, *mut u8);

// Keep pointers visible as pointers even when several fit in one unit. A variant may leave any slot uninitialized.
macro_rules! pointer_unit {
    ($bytes:literal, $plain:ty, $name:ident) => {
        #[derive(Clone, Copy)]
        #[repr(C, align($bytes))]
        pub struct $name([MaybeUninit<*mut u8>; $bytes / size_of::<*mut u8>()]);
        units!($bytes, $plain, $name);
    };
}
#[cfg(not(target_pointer_width = "64"))]
pointer_unit!(8, Aligned8<u64>, PtrUnit8);
pointer_unit!(16, Aligned16<u128>, PtrUnit16);

macro_rules! large_units {
    ($($bytes:literal $plain:ident $pointer:ident)+) => {$(
        #[derive(Clone, Copy)]
        #[repr(align($bytes))]
        pub struct $plain([u8; $bytes]);
        pointer_unit!($bytes, $plain, $pointer);
    )+};
}
large_units! {
    32 Unit32 PtrUnit32
    64 Unit64 PtrUnit64
    128 Unit128 PtrUnit128
    256 Unit256 PtrUnit256
    512 Unit512 PtrUnit512
    1024 Unit1024 PtrUnit1024
    2048 Unit2048 PtrUnit2048
    4096 Unit4096 PtrUnit4096
}

/// Bytes that may be anything, with this alignment. `COUNT` is their number divided by that.
pub type Blob<const ALIGN: usize, const COUNT: usize, const HAS_POINTER: bool> =
    [MaybeUninit<<Align<ALIGN, HAS_POINTER> as Unit>::Unit>; COUNT];

/// A [`Blob`] of two bytes, such as an `Option<u8>`. Rust passes these as two numbers, and an array of two bytes as one,
/// which LLVM then takes apart by shifts wherever it inlined a function.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct TwoBytes(MaybeUninit<u8>, MaybeUninit<u8>);

// These read and write through `*`, since a debug build checks its alignment, and not that of `ptr::read`.

// Stable Rust only allows `as` on a fieldless enum. Give rustc the very same sequence
// of variants and discriminants without their payloads so it also computes implicit
// tags for us. This needs no dummy values of opaque or NonZero payload types.
macro_rules! checked_enum {
    (
        $(#[$attr:meta])* pub enum $name:ident $(<$($life:lifetime),+>)? {
            $($(#[$doc:meta])* $variant:ident $(($($tuple:tt)*))? $({$($fields:tt)*})? $(= $number:expr)?,)+
        }
        $repr:ident { $($case:ident = $expected:expr,)+ }
    ) => {
        $(#[$attr])* pub enum $name $(<$($life),+>)? {
            $($(#[$doc])* $variant $(($($tuple)*))? $({$($fields)*})? $(= $number)?,)+
        }
        const _: () = {
            #[repr($repr)]
            enum Tags { $($variant $(= $number)?,)+ }
            $(assert!(Tags::$case as $repr == $expected as $repr);)+
        };
    };
}
pub(crate) use checked_enum;

pub trait Enum: Copy {
    /// Which variant is at this address.
    ///
    /// # Safety
    /// One has to be, though its fields may be missing. If `is_aligned`, the address has to suit its tag.
    unsafe fn variant(it: *const u8, is_aligned: bool) -> u32;

    /// # Safety
    /// The value has to be one that a constructor made.
    #[inline(always)]
    unsafe fn variant_of(&self) -> u32 {
        // SAFETY: the caller promises it.
        unsafe { Self::variant((&raw const *self).cast(), true) }
    }
}

/// # Safety
/// The value has to be of this variant, which has such a field at this offset, where it is aligned.
#[inline(always)]
pub unsafe fn field<E: Enum, T: Copy>(value: &E, variant: u32, offset: usize) -> T {
    let start = (&raw const *value).cast::<u8>();
    // SAFETY: the caller promises it.
    unsafe {
        if cfg!(debug_assertions) && E::variant(start, true) != variant {
            unreachable();
        }
        *start.add(offset).cast::<T>()
    }
}

/// # Safety
/// The value has to have this many bytes after the offset, where they are aligned.
#[inline(always)]
pub const unsafe fn put<T: Copy>(start: *mut u8, offset: usize, value: T) {
    // SAFETY: the caller promises it.
    unsafe { *start.add(offset).cast::<T>() = value }
}

/// # Safety
/// As for `put`, but the tag may be anywhere unless it `is_aligned`.
#[inline(always)]
pub const unsafe fn put_tag(
    start: *mut u8,
    offset: usize,
    size: usize,
    tag: u64,
    is_aligned: bool,
) {
    // SAFETY: the caller promises it.
    unsafe {
        let at = start.add(offset);
        match (size, is_aligned) {
            (0, _) => {}
            (1, _) => *at = tag as u8,
            (2, true) => *at.cast::<u16>() = tag as u16,
            (4, true) => *at.cast::<u32>() = tag as u32,
            (8, true) => *at.cast::<u64>() = tag,
            (2, false) => at.cast::<u16>().write_unaligned(tag as u16),
            (4, false) => at.cast::<u32>().write_unaligned(tag as u32),
            (8, false) => at.cast::<u64>().write_unaligned(tag),
            _ => unreachable(),
        }
    }
}

/// # Safety
/// These bytes have to be initialized, and at an address that suits an integer if this `is_aligned`.
#[inline(always)]
pub unsafe fn tag(start: *const u8, offset: usize, size: usize, is_aligned: bool) -> u64 {
    // SAFETY: the caller promises it.
    unsafe {
        let at = start.add(offset);
        match (size, is_aligned) {
            (0, _) => 0,
            (1, _) => *at as u64,
            (2, true) => *at.cast::<u16>() as u64,
            (4, true) => *at.cast::<u32>() as u64,
            (8, true) => *at.cast::<u64>(),
            (2, false) => at.cast::<u16>().read_unaligned() as u64,
            (4, false) => at.cast::<u32>().read_unaligned() as u64,
            (8, false) => at.cast::<u64>().read_unaligned(),
            _ => unreachable(),
        }
    }
}

// ---- Memory

/// A static, which any thread may write to if Rattle proved that it can.
#[repr(transparent)]
pub struct Static<T>(UnsafeCell<T>);

// SAFETY: only raw pointers lead to it, and Rattle proved what is done with those.
unsafe impl<T> Sync for Static<T> {}

impl<T> Static<T> {
    pub const fn new(initial: T) -> Self {
        Static(UnsafeCell::new(initial))
    }

    #[inline(always)]
    pub const fn get(&self) -> *mut u8 {
        self.0.get().cast()
    }
}

/// What a `dyn`'s second pointer leads to. The number stands for the type and its impl, and picks the code to run.
#[repr(C)]
pub struct Table {
    pub id: u32,
    pub size: usize,
    pub align: usize,
}

/// The address of this type's table, if it has the number `ID`.
#[inline(always)]
pub const fn table_for<T, const ID: u32>() -> *mut u8 {
    const {
        &Table {
            id: ID,
            size: size_of::<T>(),
            align: align_of::<T>(),
        }
    }
    .as_ptr()
}

impl Table {
    const fn as_ptr(&'static self) -> *mut u8 {
        (&raw const *self).cast_mut().cast()
    }
}

/// # Safety
/// The pointer has to lead to a table.
#[inline(always)]
pub unsafe fn table(pointer: *const u8) -> &'static Table {
    // SAFETY: the caller promises it, and every table is a static.
    unsafe { &*pointer.cast::<Table>() }
}

/// As in C, gives -1, 0 or 1.
///
/// # Safety
/// Both have to be readable for this many bytes.
#[inline(always)]
pub unsafe fn compare_bytes(left: *const u8, right: *const u8, size: usize) -> i8 {
    if size == 0 {
        return 0;
    }
    // SAFETY: the caller promises it, and neither is null as there is something to read.
    unsafe {
        let left = core::slice::from_raw_parts(left, size);
        left.cmp(core::slice::from_raw_parts(right, size)) as i8
    }
}

// In Rattle a pointer of these may be null if there are no bytes. Rust's `write_bytes` doesn't say that it takes one, and only
// newer versions of the other two do.

/// # Safety
/// The first has to be readable, and the second writable, for this many bytes.
#[inline(always)]
pub const unsafe fn copy_bytes(from: *const u8, to: *mut u8, size: usize) {
    if size == 0 {
        return;
    }
    // SAFETY: the caller promises it, and neither is null as there is something to copy.
    unsafe { core::ptr::copy(from, to, size) }
}

/// # Safety
/// As for [`copy_bytes`], and the two mustn't overlap.
#[inline(always)]
pub const unsafe fn copy_bytes_nonoverlapping(from: *const u8, to: *mut u8, size: usize) {
    if size == 0 {
        return;
    }
    // SAFETY: the caller promises it, and neither is null as there is something to copy.
    unsafe { core::ptr::copy_nonoverlapping(from, to, size) }
}

/// # Safety
/// It has to be writable for this many bytes.
#[inline(always)]
pub const unsafe fn fill_bytes(to: *mut u8, byte: u8, size: usize) {
    if size == 0 {
        return;
    }
    // SAFETY: the caller promises it, and it isn't null as there is something to write.
    unsafe { core::ptr::write_bytes(to, byte, size) }
}

/// Rattle's allocator takes a size of 0, and Rust's doesn't. Null is a failure.
#[inline]
pub fn allocate(size: usize, align: usize, is_zeroed: bool) -> *mut u8 {
    if size == 0 {
        return core::ptr::without_provenance_mut(align);
    }
    let Ok(layout) = core::alloc::Layout::from_size_align(size, align) else {
        return core::ptr::null_mut();
    };
    // SAFETY: the size isn't 0.
    unsafe {
        if is_zeroed {
            std::alloc::alloc_zeroed(layout)
        } else {
            std::alloc::alloc(layout)
        }
    }
}

/// # Safety
/// The block has to be from [`allocate`] or [`reallocate`], with this size and alignment.
#[inline]
pub unsafe fn deallocate(block: *mut u8, size: usize, align: usize) {
    if size != 0 {
        // SAFETY: `allocate` took the same layout.
        unsafe {
            let layout = core::alloc::Layout::from_size_align_unchecked(size, align);
            std::alloc::dealloc(block, layout)
        }
    }
}

/// # Safety
/// As for [`deallocate`], unless this returns null.
#[inline]
pub unsafe fn reallocate(block: *mut u8, size: usize, new_size: usize, align: usize) -> *mut u8 {
    // SAFETY: the caller promises it.
    unsafe {
        if size == 0 || new_size == 0 {
            let new = allocate(new_size, align, false);
            if !new.is_null() {
                deallocate(block, size, align);
            }
            return new;
        }
        if core::alloc::Layout::from_size_align(new_size, align).is_err() {
            return core::ptr::null_mut();
        }
        let layout = core::alloc::Layout::from_size_align_unchecked(size, align);
        std::alloc::realloc(block, layout, new_size)
    }
}

/// What a Rust `Vec` is made of: its block, its capacity and its length. Rattle's has the same, and also gives its
/// allocator the size and the alignment of that many elements. As that is [`allocate`], either side can grow or free the
/// block.
#[inline]
pub fn vec_parts<T>(items: Vec<T>) -> (*mut u8, usize, usize) {
    const {
        assert!(
            size_of::<T>() > 0,
            "Rattle counts the room for these differently"
        )
    };
    let mut items = core::mem::ManuallyDrop::new(items);
    (items.as_mut_ptr().cast(), items.capacity(), items.len())
}

/// The parts of a `Vec` that Rust keeps. They are only to read, for as long as the reference is there.
#[inline]
pub fn vec_ref_parts<T>(items: &Vec<T>) -> (*const u8, usize, usize) {
    const {
        assert!(
            size_of::<T>() > 0,
            "Rattle counts the room for these differently"
        )
    };
    (items.as_ptr().cast(), items.capacity(), items.len())
}

/// As [`vec_ref_parts`], for the bytes of a `String`.
#[inline]
pub fn string_ref_parts(text: &String) -> (*const u8, usize, usize) {
    (text.as_ptr(), text.capacity(), text.len())
}

/// # Safety
/// They have to be from [`vec_parts`], or of a `Vec` of Rattle's, whose elements have this type's layout. The result owns
/// the block.
#[inline]
pub unsafe fn vec_from<T>(block: *mut u8, capacity: usize, len: usize) -> Vec<T> {
    const {
        assert!(
            size_of::<T>() > 0,
            "Rattle counts the room for these differently"
        )
    };
    // SAFETY: the caller promises it, and Rust's allocator made the block, if there is one.
    unsafe { Vec::from_raw_parts(block.cast(), len, capacity) }
}

/// A block for this many values, of zeros. It gives up as `Vec` does if there is no room.
#[inline]
fn zeroed_block<T>(len: usize) -> *mut T {
    let Ok(layout) = core::alloc::Layout::array::<T>(len) else {
        panic!("capacity overflow")
    };
    let block = allocate(layout.size(), layout.align(), true);
    if block.is_null() {
        std::alloc::handle_alloc_error(layout)
    }
    block.cast()
}

/// A value of zeros, which is never on the stack, even without optimizations.
///
/// # Safety
/// Zeros have to be a value of this type.
#[inline]
pub unsafe fn zeroed_box<T>() -> Box<T> {
    // SAFETY: the caller promises the value, and the block is new and has the layout of one. Of no bytes, it only has to be aligned.
    unsafe { Box::from_raw(zeroed_block(1)) }
}

/// As [`zeroed_box`], for this many.
///
/// # Safety
/// Zeros have to be a value of this type.
#[inline]
pub unsafe fn zeroed_vec<T>(len: usize) -> Vec<T> {
    // SAFETY: the caller promises the values, and the block is new and has the layout of `len`. Of no bytes, it only has to be aligned.
    unsafe { Vec::from_raw_parts(zeroed_block(len), len, len) }
}

/// A zero-filled box without aborting when its allocation cannot be made.
///
/// # Safety
/// Zeros have to be a value of this type.
#[inline]
pub unsafe fn try_zeroed_box<T>() -> Result<Box<T>, TryReserveError> {
    // SAFETY: the caller promises that zero is valid.
    let one = unsafe { try_zeroed_vec::<T>(1)? };
    // Only an allocation with exactly this layout can be freed by Box. Check before
    // transferring ownership, even if a future Vec over-reserves on an exact request.
    assert!(size_of::<T>() == 0 || one.capacity() == 1);
    let mut one = core::mem::ManuallyDrop::new(one);
    // SAFETY: one initialized T with Box's layout, or a suitably aligned dangling ZST.
    unsafe { Ok(Box::from_raw(one.as_mut_ptr())) }
}

/// As `try_zeroed_box`, for a vector. Layout overflow fails before any write.
///
/// # Safety
/// Zeros have to be a value of this type.
#[inline]
pub unsafe fn try_zeroed_vec<T>(len: usize) -> Result<Vec<T>, TryReserveError> {
    let mut items = Vec::<T>::new();
    items.try_reserve_exact(len)?;
    // SAFETY: the reservation covers len elements and the caller permits zero bits.
    unsafe {
        items.as_mut_ptr().write_bytes(0, len);
        items.set_len(len);
    }
    Ok(items)
}

/// The generated Clone of an exact element never needs another block.
#[inline]
pub fn try_vec_clone<T: Clone>(items: &[T]) -> Result<Vec<T>, TryReserveError> {
    let mut result = Vec::new();
    result.try_reserve_exact(items.len())?;
    result.extend_from_slice(items);
    Ok(result)
}

#[inline]
pub fn try_string(text: &str) -> Result<String, TryReserveError> {
    let mut result = String::new();
    result.try_reserve_exact(text.len())?;
    result.push_str(text);
    Ok(result)
}

/// A list that MIR keeps, whose items Rust has in another way. Each is read where it is, when it is asked for.
pub struct Items<'a, T> {
    start: *const u8,
    len: usize,
    /// How far each item is from the next.
    stride: usize,
    read: unsafe fn(*const u8) -> T,
    lender: core::marker::PhantomData<&'a ()>,
}

impl<T> Clone for Items<'_, T> {
    #[inline]
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for Items<'_, T> {}

impl<T> Items<'_, T> {
    /// # Safety
    /// This many values of MIR's type `M` have to be there for the whole lifetime, and `read` has to take the address of each.
    #[inline]
    pub unsafe fn new<M>(start: *const M, len: usize, read: unsafe fn(*const u8) -> T) -> Self {
        Items {
            start: start.cast(),
            len,
            stride: size_of::<M>(),
            read,
            lender: core::marker::PhantomData,
        }
    }

    /// One of those that are left, by its place among them.
    #[inline]
    pub fn get(&self, index: usize) -> Option<T> {
        // SAFETY: `new` was promised that this many are there.
        (index < self.len).then(|| unsafe { (self.read)(self.start.add(index * self.stride)) })
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Those of an array, whose length MIR's type has.
    #[inline]
    pub fn array<const N: usize>(self) -> [T; N] {
        core::array::from_fn(|index| self.get(index).unwrap_or_else(|| abort()))
    }

    /// Reserve before converting the first element. Vec drops the prefix on failure.
    #[inline]
    pub fn try_collect_vec<U>(
        self,
        copy: impl Fn(T) -> Result<U, TryReserveError>,
    ) -> Result<Vec<U>, TryReserveError> {
        let mut result = Vec::new();
        result.try_reserve_exact(self.len)?;
        for item in self {
            result.push(copy(item)?);
        }
        Ok(result)
    }

    /// Stable fallible array map. Each filled slot owns its value until all succeed.
    #[inline]
    pub fn try_array<U, const N: usize>(
        self,
        copy: impl Fn(T) -> Result<U, TryReserveError>,
    ) -> Result<[U; N], TryReserveError> {
        let mut slots = [const { None }; N];
        for (slot, item) in slots.iter_mut().zip(self) {
            *slot = Some(copy(item)?);
        }
        Ok(slots.map(|item| item.unwrap_or_else(|| abort())))
    }

    /// Goes past some of those that are left.
    #[inline]
    fn skip_some(&mut self, count: usize) {
        let count = count.min(self.len);
        // SAFETY: at most the end of what `new` was promised.
        self.start = unsafe { self.start.add(count * self.stride) };
        self.len -= count;
    }
}

impl<T> Iterator for Items<'_, T> {
    type Item = T;

    #[inline]
    fn next(&mut self) -> Option<T> {
        self.nth(0)
    }

    #[inline]
    fn nth(&mut self, index: usize) -> Option<T> {
        let item = self.get(index);
        self.skip_some(index.saturating_add(1));
        item
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.len, Some(self.len))
    }
}

impl<T> DoubleEndedIterator for Items<'_, T> {
    #[inline]
    fn next_back(&mut self) -> Option<T> {
        let last = self.len.checked_sub(1)?;
        let item = self.get(last);
        self.len = last;
        item
    }
}

impl<T> ExactSizeIterator for Items<'_, T> {}

// ---- The rest of the machine

/// The program gives up, as a panic does in Rattle.
#[cold]
pub fn abort() -> ! {
    std::process::abort()
}

/// Calls Rust that isn't Rattle's. If it panics the program ends here, since MIR has no destructors to unwind through.
#[inline(always)]
pub fn no_unwind<R>(call: impl FnOnce() -> R) -> R {
    struct Abort;
    impl Drop for Abort {
        fn drop(&mut self) {
            abort();
        }
    }
    let guard = Abort;
    let result = call();
    core::mem::forget(guard);
    result
}

/// The old value, whether or not it changed.
#[inline(always)]
pub fn old<T>(outcome: Result<T, T>) -> T {
    match outcome {
        Ok(it) | Err(it) => it,
    }
}

/// A futex. Rattle's locks are proven on top of it, and their MIR is translated like any other. A lock that nobody waits
/// for never gets here, so none of this may be inlined into one.
mod futex {
    use std::time::Duration;

    /// Sleeps until a wake, if the word still has this value. It can also return for no reason. As in Rattle, a timeout
    /// of zero only lets other threads run.
    ///
    /// # Safety
    /// The word has to be a `u32` that threads may share.
    #[cold]
    #[inline(never)]
    pub unsafe extern "C" fn wait(word: *mut u8, expected: u32, timeout: Option<Duration>) {
        if timeout == Some(Duration::ZERO) {
            return std::thread::yield_now();
        }
        // SAFETY: the caller promises it.
        unsafe { super::sleepers::wait(word.cast(), expected, timeout) }
    }

    /// Wakes this many of the word's sleepers, or all if there are fewer. Nothing reads the word, which may be gone.
    #[cold]
    #[inline(never)]
    pub extern "C" fn wake(word: *mut u8, count: u32) {
        super::sleepers::wake(word.cast(), count);
    }
}
pub use futex::{wait, wake};

/// Linux's own futexes, on the machines where our tests have run.
#[cfg(all(
    target_os = "linux",
    target_endian = "little",
    any(
        all(target_arch = "x86_64", target_pointer_width = "64"),
        all(target_arch = "aarch64", target_pointer_width = "64"),
        target_arch = "arm"
    ),
    not(miri)
))]
pub mod sleepers {
    use core::ffi::{c_int, c_long};
    use std::time::Duration;

    #[cfg(target_arch = "x86_64")]
    const FUTEX: c_long = 202;
    #[cfg(all(target_arch = "aarch64", target_endian = "little"))]
    const FUTEX: c_long = 98;
    #[cfg(target_arch = "arm")]
    const FUTEX: c_long = 240;

    /// Only threads of this process share the word.
    const WAIT_PRIVATE: c_long = 128;
    const WAKE_PRIVATE: c_long = 129;

    /// The kernel's `timespec` for this call, whose fields are 32 bits wide on 32-bit ARM whatever the C library has.
    #[repr(C)]
    struct Timespec {
        seconds: c_long,
        nanoseconds: c_long,
    }

    unsafe extern "C" {
        /// From the C library, which `std` links anyway.
        fn syscall(number: c_long, ...) -> c_long;
    }

    /// # Safety
    /// The word has to be a `u32` that threads may share.
    pub unsafe fn wait(word: *mut u32, expected: u32, timeout: Option<Duration>) {
        let timeout = timeout.map(|it| Timespec {
            // A longer one ends early.
            seconds: c_long::try_from(it.as_secs()).unwrap_or(c_long::MAX),
            nanoseconds: it.subsec_nanos() as c_long,
        });
        let timeout: *const Timespec = timeout.as_ref().map_or(core::ptr::null(), |it| it);
        // Each error is a reason to look at the word again: it changed, the time is up, or a signal came.
        // SAFETY: the caller promises the word, and the timeout is null or outlives the call.
        // libc may consume all six arguments as machine words even when the kernel ignores some.
        unsafe {
            syscall(
                FUTEX,
                word,
                WAIT_PRIVATE,
                expected as c_long,
                timeout,
                0 as c_long,
                0 as c_long,
            )
        };
    }

    /// Gives how many it woke.
    pub fn wake(word: *mut u32, count: u32) -> c_long {
        let count = c_int::try_from(count).unwrap_or(c_int::MAX);
        // SAFETY: for a private futex the kernel only compares the address.
        unsafe {
            syscall(
                FUTEX,
                word,
                WAKE_PRIVATE,
                count as c_long,
                0 as c_long,
                0 as c_long,
                0 as c_long,
            )
        }
    }
}

/// Everywhere else `std` has to do. A thread that waits for one address may be woken for another, as the machine allows.
#[cfg(not(all(
    target_os = "linux",
    target_endian = "little",
    any(
        all(target_arch = "x86_64", target_pointer_width = "64"),
        all(target_arch = "aarch64", target_pointer_width = "64"),
        target_arch = "arm"
    ),
    not(miri)
)))]
mod sleepers {
    use core::sync::atomic::{AtomicU32, Ordering};
    use std::sync::{Condvar, Mutex, PoisonError};
    use std::time::Duration;

    struct Bucket {
        sleepers: Mutex<()>,
        wakes: Condvar,
    }

    static BUCKETS: [Bucket; 64] = [const {
        Bucket {
            sleepers: Mutex::new(()),
            wakes: Condvar::new(),
        }
    }; 64];

    fn bucket(word: *const u32) -> &'static Bucket {
        &BUCKETS[(word.addr() / 4).wrapping_mul(0x9e37_79b1) >> 7 & 63]
    }

    /// # Safety
    /// The word has to be a `u32` that threads may share.
    pub unsafe fn wait(word: *mut u32, expected: u32, timeout: Option<Duration>) {
        let bucket = bucket(word);
        let sleepers = bucket.sleepers.lock();
        let sleepers = sleepers.unwrap_or_else(PoisonError::into_inner);
        // A waker changes the word before it takes the lock, so this sees the change or gets the wake.
        // SAFETY: the caller promises it.
        if unsafe { AtomicU32::from_ptr(word) }.load(Ordering::SeqCst) != expected {
            return;
        }
        match timeout {
            Some(timeout) => drop(bucket.wakes.wait_timeout(sleepers, timeout)),
            None => drop(bucket.wakes.wait(sleepers)),
        }
    }

    /// Wakes the whole bucket, since any fewer could all be another word's.
    pub fn wake(word: *mut u32, _count: u32) {
        let bucket = bucket(word);
        drop(bucket.sleepers.lock());
        bucket.wakes.notify_all();
    }
}

/// Writes to standard output or standard error, and gives the count or a negative error, as Linux does.
///
/// # Safety
/// The bytes have to be readable.
pub unsafe extern "C" fn write(file: u32, bytes: *const u8, size: usize) -> isize {
    use std::io::Write;
    const BAD_DESCRIPTOR: isize = -9;
    const IO: isize = -5;
    if size == 0 {
        return 0;
    }
    // SAFETY: the caller promises it.
    let bytes = unsafe { core::slice::from_raw_parts(bytes, size) };
    // Rust buffers its standard output, and an abort would lose that.
    let outcome = match file {
        1 => {
            let mut output = std::io::stdout().lock();
            output.write_all(bytes).and_then(|()| output.flush())
        }
        2 => std::io::stderr().write_all(bytes),
        _ => return BAD_DESCRIPTOR,
    };
    match outcome {
        Ok(()) => size as isize,
        Err(_) => IO,
    }
}
