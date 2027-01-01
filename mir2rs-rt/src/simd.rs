//! Vectors in the registers of the target. `mir2rs` copies this file into each crate.
//!
//! Most functions also take what they do in one lane, which is their whole meaning. If the target has an instruction for
//! that, it does the same to a register of lanes at once. Otherwise LLVM gets a loop over the lanes. Moves of lanes are
//! copies of each lane or byte here, since LLVM finds the best instructions for these by itself, but only between values
//! that are in registers.
//!
//! There are registers on x86-64, with SSE2 through AVX2, on 64-bit ARM with NEON, and on wasm32 with `simd128`. Each function
//! takes the [`Set`] to use. A build has the one of the compiler's `target-feature`s, [`BUILD`]. One for any x86-64 also has
//! [`Avx2`], for which `mir2rs` writes a second copy of some functions, and `choice` says whether the CPU can run that.
//! `--cfg mir2rs_scalar` leaves only the loops.

use Kind::*;
pub use arch::*;
use core::mem::MaybeUninit;

/// What a lane holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    I8,
    U8,
    I16,
    U16,
    I32,
    U32,
    I64,
    U64,
    F32,
    F64,
}

/// A number that a register can hold.
pub trait Lane: Copy {
    const KIND: Kind;
    const ZERO: Self;
    /// Its top bit, and no other.
    const TOP: Self;
    /// One less than its width, which a float has no use for.
    const LAST_BIT: Self;
}

macro_rules! lanes {
    ($($ty:ident $kind:ident $top:expr;)+) => {$(
        impl Lane for $ty {
            const KIND: Kind = $kind;
            const ZERO: Self = 0 as $ty;
            const TOP: Self = $top;
            const LAST_BIT: Self = (8 * size_of::<$ty>() - 1) as $ty;
        }
    )+};
}
lanes! {
    i8 I8 i8::MIN;
    u8 U8 1 << 7;
    i16 I16 i16::MIN;
    u16 U16 1 << 15;
    i32 I32 i32::MIN;
    u32 U32 1 << 31;
    i64 I64 i64::MIN;
    u64 U64 1 << 63;
    f32 F32 -0.0;
    f64 F64 -0.0;
}
#[cfg(target_pointer_width = "64")]
lanes! { isize I64 isize::MIN; usize U64 1 << 63; }
#[cfg(target_pointer_width = "32")]
lanes! { isize I32 isize::MIN; usize U32 1 << 31; }

/// An operator on two lanes of one type. On integers it wraps unless it says otherwise.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    Add,
    Sub,
    Mul,
    Div,
    SaturatingAdd,
    SaturatingSub,
    Min,
    Max,
    And,
    Or,
    Xor,
    /// This and the other comparisons give all ones, or zero.
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

/// Which registers a function uses. A value of it says that the CPU has them, so only `unsafe` code can make one that the
/// build doesn't promise.
pub trait Set: Copy {
    type Narrow: Register;
    /// The same if there are no wider ones.
    type Wide: Register;

    /// Double the lane width across a whole wide register in one step, where available.
    #[inline(always)]
    fn widen(self, _kind: Kind, _a: Self::Narrow) -> Option<Self::Wide> {
        None
    }
}

/// A register of a set, as the bytes that memory would have.
pub trait Register: Copy {
    /// Whether there is one. If not, it has no instructions at all.
    const EXISTS: bool;
    const BYTES: usize;

    /// # Safety
    /// This many bytes have to be readable.
    unsafe fn load(from: *const u8) -> Self;

    /// # Safety
    /// This many bytes have to be writable.
    unsafe fn store(self, to: *mut u8);

    /// Whether `kept` does anything, for which Rust has to have `asm!` for this target.
    const KEEPS: bool;

    /// The same bytes, about which LLVM knows only that a register holds them.
    fn kept(self) -> Self;

    /// None if there is no instruction for it. Of the comparisons of integers, only `Eq` and `Gt` may have one. A NaN has no
    /// order, so no comparison of floats follows from another, and each has its own.
    fn zip(op: Op, kind: Kind, a: Self, b: Self) -> Option<Self>;

    /// Clears just the sign of a float, including a NaN.
    fn float_abs(kind: Kind, a: Self) -> Option<Self>;

    /// Between f32 and a 32-bit integer. Rounds to nearest going to float, saturates going back.
    fn convert(from: Kind, to: Kind, a: Self) -> Option<Self>;

    /// Moves the bits of each lane by one amount, which is less than its width.
    fn shift(is_left: bool, kind: Kind, a: Self, amount: u32) -> Option<Self>;

    /// Moves the bits of each lane by the amount in the other's, which is less than its width.
    fn shift_each(is_left: bool, kind: Kind, a: Self, amounts: Self) -> Option<Self>;

    /// The top bit of each lane, with the first one lowest.
    fn top_bits(kind: Kind, a: Self) -> Option<u64>;

    /// Lanes of twice the size from the first half of these, which are integers of this kind.
    fn widen(kind: Kind, a: Self) -> Option<Self>;

    /// The low halves of the lanes of both, which are integers of this kind.
    fn narrow(kind: Kind, a: Self, b: Self) -> Option<Self>;

    /// The lanes of both, which are `i16`, each as the nearest `u8`.
    fn pack_u8(a: Self, b: Self) -> Option<Self>;

    /// The mean of each two bytes, rounded up.
    fn avg_u8(a: Self, b: Self) -> Option<Self>;

    /// The byte of the table at each index, or 0 if it is past the end.
    fn look_up(table: Self, indices: Self) -> Option<Self>;

    /// This many bytes of the one and of the other in turn, from their first halves or their second ones. Only NEON has it,
    /// since LLVM finds the others' instructions by itself.
    #[inline(always)]
    fn interleave(_unit: usize, _is_high: bool, _a: Self, _b: Self) -> Option<Self> {
        None
    }
}

// ---- What each target has

#[cfg(all(target_arch = "x86_64", target_feature = "sse2", not(mir2rs_scalar)))]
mod arch {
    use super::{Kind, Kind::*, Op, Op::*, Register, Set};
    use core::arch::x86_64::*;

    /// What every x86-64 has.
    #[derive(Clone, Copy)]
    pub struct Sse2(());

    impl Set for Sse2 {
        type Narrow = narrow::Sse2;
        type Wide = narrow::Sse2;
    }

    /// AVX2, and FMA unless the build has only AVX2. `mul_add` is the one that needs FMA, and is a call without it.
    #[derive(Clone, Copy)]
    pub struct Avx2(());

    impl Avx2 {
        /// # Safety
        /// The CPU has to have AVX2 wherever the value is used. For any speed, the function that uses it needs it as a
        /// `target_feature` too.
        pub const unsafe fn new() -> Self {
            Avx2(())
        }
    }

    impl Set for Avx2 {
        type Narrow = narrow::Avx2;
        type Wide = wide::Avx2;

        #[inline(always)]
        fn widen(self, kind: Kind, a: Self::Narrow) -> Option<Self::Wide> {
            // SAFETY: a value of this set promises AVX2.
            Some(wide::Avx2(unsafe {
                match kind {
                    U8 => _mm256_cvtepu8_epi16(a.0),
                    I8 => _mm256_cvtepi8_epi16(a.0),
                    U16 => _mm256_cvtepu16_epi32(a.0),
                    I16 => _mm256_cvtepi16_epi32(a.0),
                    _ => return None,
                }
            }))
        }
    }

    /// The set that the build promises.
    #[cfg(not(target_feature = "avx2"))]
    pub const BUILD: Sse2 = Sse2(());
    #[cfg(target_feature = "avx2")]
    pub const BUILD: Avx2 = Avx2(());

    /// One table for both widths. AVX2 includes SSSE3 and SSE4.1. A narrower build can also
    /// promise either feature at compile time, without another runtime check.
    macro_rules! register {
        ($Register:ident($Bits:ident), $bytes:literal, $has_avx2:literal) => {
            #[derive(Clone, Copy)]
            pub struct $Register(pub(super) $Bits);

            // SAFETY of each block: whoever uses a register has a value of its set, which says that the CPU has it. What
            // needs AVX2 runs only in a register of `Avx2`.
            impl Register for $Register {
                const EXISTS: bool = true;
                const BYTES: usize = $bytes;
                // Miri has no `asm!`.
                const KEEPS: bool = !cfg!(miri);

                #[inline(always)]
                unsafe fn load(from: *const u8) -> Self {
                    // SAFETY: as above, and the caller promises the bytes.
                    Self(unsafe { load(from.cast()) })
                }

                #[inline(always)]
                unsafe fn store(self, to: *mut u8) {
                    // SAFETY: as above, and the caller promises the bytes.
                    unsafe { store(to.cast(), self.0) }
                }

                #[inline(always)]
                fn kept(self) -> Self {
                    // SAFETY: as above.
                    Self(unsafe { hidden(self.0) })
                }

                #[inline(always)]
                fn zip(op: Op, kind: Kind, a: Self, b: Self) -> Option<Self> {
                    let (a, b) = (a.0, b.0);
                    let sse41 = $has_avx2 || cfg!(target_feature = "sse4.1");
                    // SAFETY: as above.
                    Some(Self(unsafe {
                        match (op, kind) {
                            (Add, I8 | U8) => add8(a, b),
                            (Add, I16 | U16) => add16(a, b),
                            (Add, I32 | U32) => add32(a, b),
                            (Add, I64 | U64) => add64(a, b),
                            (Add, F32) => of_f32(add_f32(as_f32(a), as_f32(b))),
                            (Add, F64) => of_f64(add_f64(as_f64(a), as_f64(b))),
                            (Sub, I8 | U8) => sub8(a, b),
                            (Sub, I16 | U16) => sub16(a, b),
                            (Sub, I32 | U32) => sub32(a, b),
                            (Sub, I64 | U64) => sub64(a, b),
                            (Sub, F32) => of_f32(sub_f32(as_f32(a), as_f32(b))),
                            (Sub, F64) => of_f64(sub_f64(as_f64(a), as_f64(b))),
                            (Mul, I16 | U16) => mul16(a, b),
                            (Mul, I32 | U32) if sse41 => mul32(a, b),
                            (Mul, F32) => of_f32(mul_f32(as_f32(a), as_f32(b))),
                            (Mul, F64) => of_f64(mul_f64(as_f64(a), as_f64(b))),
                            (Div, F32) => of_f32(div_f32(as_f32(a), as_f32(b))),
                            (Div, F64) => of_f64(div_f64(as_f64(a), as_f64(b))),
                            (SaturatingAdd, I8) => adds_i8(a, b),
                            (SaturatingAdd, U8) => adds_u8(a, b),
                            (SaturatingAdd, I16) => adds_i16(a, b),
                            (SaturatingAdd, U16) => adds_u16(a, b),
                            (SaturatingSub, I8) => subs_i8(a, b),
                            (SaturatingSub, U8) => subs_u8(a, b),
                            (SaturatingSub, I16) => subs_i16(a, b),
                            (SaturatingSub, U16) => subs_u16(a, b),
                            (Min, U8) => min_u8(a, b),
                            (Min, I16) => min_i16(a, b),
                            (Min, I8) if sse41 => min_i8(a, b),
                            (Min, U16) if sse41 => min_u16(a, b),
                            (Min, I32) if sse41 => min_i32(a, b),
                            (Min, U32) if sse41 => min_u32(a, b),
                            (Max, U8) => max_u8(a, b),
                            (Max, I16) => max_i16(a, b),
                            (Max, I8) if sse41 => max_i8(a, b),
                            (Max, U16) if sse41 => max_u16(a, b),
                            (Max, I32) if sse41 => max_i32(a, b),
                            (Max, U32) if sse41 => max_u32(a, b),
                            (And, _) => and(a, b),
                            (Or, _) => or(a, b),
                            (Xor, _) => xor(a, b),
                            (Eq, I8 | U8) => eq8(a, b),
                            (Eq, I16 | U16) => eq16(a, b),
                            (Eq, I32 | U32) => eq32(a, b),
                            (Eq, I64 | U64) if sse41 => eq64(a, b),
                            (Gt, I8) => gt8(a, b),
                            (Gt, I16) => gt16(a, b),
                            (Gt, I32) => gt32(a, b),
                            (Gt, I64) if $has_avx2 => gt64(a, b),
                            (Eq, F32) => of_f32(eq_f32(as_f32(a), as_f32(b))),
                            (Eq, F64) => of_f64(eq_f64(as_f64(a), as_f64(b))),
                            (Ne, F32) => of_f32(ne_f32(as_f32(a), as_f32(b))),
                            (Ne, F64) => of_f64(ne_f64(as_f64(a), as_f64(b))),
                            (Lt, F32) => of_f32(lt_f32(as_f32(a), as_f32(b))),
                            (Lt, F64) => of_f64(lt_f64(as_f64(a), as_f64(b))),
                            (Le, F32) => of_f32(le_f32(as_f32(a), as_f32(b))),
                            (Le, F64) => of_f64(le_f64(as_f64(a), as_f64(b))),
                            (Gt, F32) => of_f32(gt_f32(as_f32(a), as_f32(b))),
                            (Gt, F64) => of_f64(gt_f64(as_f64(a), as_f64(b))),
                            (Ge, F32) => of_f32(ge_f32(as_f32(a), as_f32(b))),
                            (Ge, F64) => of_f64(ge_f64(as_f64(a), as_f64(b))),
                            _ => return None,
                        }
                    }))
                }

                #[inline(always)]
                fn float_abs(kind: Kind, a: Self) -> Option<Self> {
                    // SAFETY: as above.
                    Some(Self(unsafe {
                        match kind {
                            F32 => and(a.0, splat32(i32::MAX)),
                            F64 => and(a.0, splat64(i64::MAX)),
                            _ => return None,
                        }
                    }))
                }

                #[inline(always)]
                fn convert(from: Kind, to: Kind, a: Self) -> Option<Self> {
                    let a = a.0;
                    // SAFETY: as above.
                    Some(Self(unsafe {
                        match (from, to) {
                            (I32, F32) => of_f32(float(a)),
                            (U32, F32) => {
                                // Each half fits exactly. Only the addition rounds, including just above 2^31.
                                let hi = float(srl32(a, _mm_cvtsi32_si128(16)));
                                let lo = float(and(a, splat32(0xffff)));
                                of_f32(add_f32(mul_f32(hi, splat_f32(65536.0)), lo))
                            }
                            (F32, I32) => {
                                // cvtt gives MIN on either overflow. Invert it on positive overflow and clear NaNs.
                                let x = as_f32(a);
                                let high = of_f32(ge_f32(x, splat_f32(2147483648.0)));
                                and(xor(trunc(x), high), of_f32(eq_f32(x, x)))
                            }
                            (F32, U32) => {
                                // Clear negatives and NaNs. Above 2^31 subtract that bit exactly, then restore it
                                // on the integer side. At 2^32 and above every bit must be set.
                                let x = as_f32(and(a, of_f32(gt_f32(as_f32(a), splat_f32(0.0)))));
                                let bias = splat_f32(2147483648.0);
                                let high = of_f32(ge_f32(x, bias));
                                let low = trunc(sub_f32(x, as_f32(and(high, of_f32(bias)))));
                                let value = xor(low, and(high, splat32(i32::MIN)));
                                or(value, of_f32(ge_f32(x, splat_f32(4294967296.0))))
                            }
                            _ => return None,
                        }
                    }))
                }

                #[inline(always)]
                fn shift(is_left: bool, kind: Kind, a: Self, amount: u32) -> Option<Self> {
                    let a = a.0;
                    // SAFETY: as above.
                    Some(Self(unsafe {
                        let amount = _mm_cvtsi32_si128(amount as i32);
                        match (is_left, kind) {
                            (true, I16 | U16) => sll16(a, amount),
                            (true, I32 | U32) => sll32(a, amount),
                            (true, I64 | U64) => sll64(a, amount),
                            (false, U16) => srl16(a, amount),
                            (false, U32) => srl32(a, amount),
                            (false, U64) => srl64(a, amount),
                            (false, I16) => sra16(a, amount),
                            (false, I32) => sra32(a, amount),
                            _ => return None,
                        }
                    }))
                }

                #[inline(always)]
                fn shift_each(is_left: bool, kind: Kind, a: Self, amounts: Self) -> Option<Self> {
                    if !$has_avx2 {
                        return None;
                    }
                    let (a, amounts) = (a.0, amounts.0);
                    // SAFETY: as above.
                    Some(Self(unsafe {
                        match (is_left, kind) {
                            (true, I32 | U32) => sllv32(a, amounts),
                            (true, I64 | U64) => sllv64(a, amounts),
                            (false, U32) => srlv32(a, amounts),
                            (false, U64) => srlv64(a, amounts),
                            (false, I32) => srav32(a, amounts),
                            _ => return None,
                        }
                    }))
                }

                #[inline(always)]
                fn top_bits(kind: Kind, a: Self) -> Option<u64> {
                    let a = a.0;
                    // SAFETY: as above.
                    Some(unsafe {
                        match kind {
                            I8 | U8 => mask8(a) as u32 as u64,
                            // Makes bytes of them, in each half of the register by itself.
                            I16 | U16 => {
                                let bits = mask8(pack16(a, a)) as u32;
                                (bits & 0xff | (bits >> 8) & 0xff00) as u64
                            }
                            I32 | U32 => mask32(as_f32(a)) as u64,
                            I64 | U64 => mask64(as_f64(a)) as u64,
                            _ => return None,
                        }
                    })
                }

                /// AVX2 has lanes of 16 bytes that these don't leave, so LLVM's own way is better there.
                #[inline(always)]
                fn widen(kind: Kind, a: Self) -> Option<Self> {
                    if $bytes != 16 {
                        return None;
                    }
                    let a = a.0;
                    // SAFETY: as above.
                    Some(Self(unsafe {
                        let zero = splat8(0);
                        match kind {
                            U8 => low8(a, zero),
                            U16 => low16(a, zero),
                            U32 => low32(a, zero),
                            // With its copy in the upper half, each moves down with its sign.
                            I8 => sra16(low8(a, a), _mm_cvtsi32_si128(8)),
                            I16 => sra32(low16(a, a), _mm_cvtsi32_si128(16)),
                            I32 => low32(a, gt32(zero, a)),
                            _ => return None,
                        }
                    }))
                }

                /// The packs saturate, so they only get what fits.
                #[inline(always)]
                fn narrow(kind: Kind, a: Self, b: Self) -> Option<Self> {
                    if $bytes != 16 {
                        return None;
                    }
                    let (a, b) = (a.0, b.0);
                    // SAFETY: as above.
                    Some(Self(unsafe {
                        match kind {
                            I16 | U16 => {
                                let low = sra16(splat8(-1), _mm_cvtsi32_si128(8));
                                let low = srl16(low, _mm_cvtsi32_si128(8));
                                packus16(and(a, low), and(b, low))
                            }
                            I32 | U32 => {
                                let half = _mm_cvtsi32_si128(16);
                                pack32(sra32(sll32(a, half), half), sra32(sll32(b, half), half))
                            }
                            I64 | U64 => of_f32(evens(as_f32(a), as_f32(b))),
                            _ => return None,
                        }
                    }))
                }

                #[inline(always)]
                fn pack_u8(a: Self, b: Self) -> Option<Self> {
                    // SAFETY: as above.
                    Some(Self(unsafe { in_order(packus16(a.0, b.0)) }))
                }

                #[inline(always)]
                fn avg_u8(a: Self, b: Self) -> Option<Self> {
                    // SAFETY: as above.
                    Some(Self(unsafe { avg8(a.0, b.0) }))
                }

                /// An index above 15 has to have its top bit, and then the instruction gives 0.
                #[inline(always)]
                fn look_up(table: Self, indices: Self) -> Option<Self> {
                    if $bytes != 16 || !($has_avx2 || cfg!(target_feature = "ssse3")) {
                        return None;
                    }
                    // SAFETY: as above.
                    Some(Self(unsafe {
                        shuffle8(table.0, adds_u8(indices.0, splat8(0x70)))
                    }))
                }
            }
        };
    }

    pub mod narrow {
        use super::*;
        use core::arch::x86_64::{
            _mm_add_epi8 as add8, _mm_add_epi16 as add16, _mm_add_epi32 as add32,
            _mm_add_epi64 as add64, _mm_add_pd as add_f64, _mm_add_ps as add_f32,
            _mm_adds_epi8 as adds_i8, _mm_adds_epi16 as adds_i16, _mm_adds_epu8 as adds_u8,
            _mm_adds_epu16 as adds_u16, _mm_and_si128 as and, _mm_avg_epu8 as avg8,
            _mm_castpd_si128 as of_f64, _mm_castps_si128 as of_f32, _mm_castsi128_pd as as_f64,
            _mm_castsi128_ps as as_f32, _mm_cmpeq_epi8 as eq8, _mm_cmpeq_epi16 as eq16,
            _mm_cmpeq_epi32 as eq32, _mm_cmpeq_epi64 as eq64, _mm_cmpeq_pd as eq_f64,
            _mm_cmpeq_ps as eq_f32, _mm_cmpge_pd as ge_f64, _mm_cmpge_ps as ge_f32,
            _mm_cmpgt_epi8 as gt8, _mm_cmpgt_epi16 as gt16, _mm_cmpgt_epi32 as gt32,
            _mm_cmpgt_epi64 as gt64, _mm_cmpgt_pd as gt_f64, _mm_cmpgt_ps as gt_f32,
            _mm_cmple_pd as le_f64, _mm_cmple_ps as le_f32, _mm_cmplt_pd as lt_f64,
            _mm_cmplt_ps as lt_f32, _mm_cmpneq_pd as ne_f64, _mm_cmpneq_ps as ne_f32,
            _mm_cvtepi32_ps as float, _mm_cvttps_epi32 as trunc, _mm_div_pd as div_f64,
            _mm_div_ps as div_f32, _mm_loadu_si128 as load, _mm_max_epi8 as max_i8,
            _mm_max_epi16 as max_i16, _mm_max_epi32 as max_i32, _mm_max_epu8 as max_u8,
            _mm_max_epu16 as max_u16, _mm_max_epu32 as max_u32, _mm_min_epi8 as min_i8,
            _mm_min_epi16 as min_i16, _mm_min_epi32 as min_i32, _mm_min_epu8 as min_u8,
            _mm_min_epu16 as min_u16, _mm_min_epu32 as min_u32, _mm_movemask_epi8 as mask8,
            _mm_movemask_pd as mask64, _mm_movemask_ps as mask32, _mm_mul_pd as mul_f64,
            _mm_mul_ps as mul_f32, _mm_mullo_epi16 as mul16, _mm_mullo_epi32 as mul32,
            _mm_or_si128 as or, _mm_packs_epi16 as pack16, _mm_packs_epi32 as pack32,
            _mm_packus_epi16 as packus16, _mm_set1_epi8 as splat8, _mm_set1_epi32 as splat32,
            _mm_set1_epi64x as splat64, _mm_set1_ps as splat_f32, _mm_shuffle_epi8 as shuffle8,
            _mm_sll_epi16 as sll16, _mm_sll_epi32 as sll32, _mm_sll_epi64 as sll64,
            _mm_sllv_epi32 as sllv32, _mm_sllv_epi64 as sllv64, _mm_sra_epi16 as sra16,
            _mm_sra_epi32 as sra32, _mm_srav_epi32 as srav32, _mm_srl_epi16 as srl16,
            _mm_srl_epi32 as srl32, _mm_srl_epi64 as srl64, _mm_srlv_epi32 as srlv32,
            _mm_srlv_epi64 as srlv64, _mm_storeu_si128 as store, _mm_sub_epi8 as sub8,
            _mm_sub_epi16 as sub16, _mm_sub_epi32 as sub32, _mm_sub_epi64 as sub64,
            _mm_sub_pd as sub_f64, _mm_sub_ps as sub_f32, _mm_subs_epi8 as subs_i8,
            _mm_subs_epi16 as subs_i16, _mm_subs_epu8 as subs_u8, _mm_subs_epu16 as subs_u16,
            _mm_unpacklo_epi8 as low8, _mm_unpacklo_epi16 as low16, _mm_unpacklo_epi32 as low32,
            _mm_xor_si128 as xor,
        };
        /// The even lanes of both.
        #[target_feature(enable = "sse2")]
        #[inline]
        fn evens(a: __m128, b: __m128) -> __m128 {
            _mm_shuffle_ps::<0b10_00_10_00>(a, b)
        }

        /// What a pack gives, whose lanes are in order already.
        #[target_feature(enable = "sse2")]
        #[inline]
        fn in_order(packed: __m128i) -> __m128i {
            packed
        }

        /// The same, which LLVM doesn't know.
        #[target_feature(enable = "sse2")]
        #[inline]
        #[cfg_attr(miri, expect(unused_mut, reason = "only `asm!` changes it"))]
        fn hidden(mut it: __m128i) -> __m128i {
            // SAFETY: there is no instruction, only a comment.
            #[cfg(not(miri))]
            unsafe {
                core::arch::asm!("/* {0} */", inout(xmm_reg) it, options(pure, nomem, nostack, preserves_flags));
            }
            it
        }

        register!(Sse2(__m128i), 16, false);
        register!(Avx2(__m128i), 16, true);
    }

    pub mod wide {
        use super::*;
        use core::arch::x86_64::{
            _mm256_add_epi8 as add8, _mm256_add_epi16 as add16, _mm256_add_epi32 as add32,
            _mm256_add_epi64 as add64, _mm256_add_pd as add_f64, _mm256_add_ps as add_f32,
            _mm256_adds_epi8 as adds_i8, _mm256_adds_epi16 as adds_i16,
            _mm256_adds_epu8 as adds_u8, _mm256_adds_epu16 as adds_u16, _mm256_and_si256 as and,
            _mm256_avg_epu8 as avg8, _mm256_castpd_si256 as of_f64, _mm256_castps_si256 as of_f32,
            _mm256_castsi256_pd as as_f64, _mm256_castsi256_ps as as_f32, _mm256_cmpeq_epi8 as eq8,
            _mm256_cmpeq_epi16 as eq16, _mm256_cmpeq_epi32 as eq32, _mm256_cmpeq_epi64 as eq64,
            _mm256_cmpgt_epi8 as gt8, _mm256_cmpgt_epi16 as gt16, _mm256_cmpgt_epi32 as gt32,
            _mm256_cmpgt_epi64 as gt64, _mm256_cvtepi32_ps as float, _mm256_cvttps_epi32 as trunc,
            _mm256_div_pd as div_f64, _mm256_div_ps as div_f32, _mm256_loadu_si256 as load,
            _mm256_max_epi8 as max_i8, _mm256_max_epi16 as max_i16, _mm256_max_epi32 as max_i32,
            _mm256_max_epu8 as max_u8, _mm256_max_epu16 as max_u16, _mm256_max_epu32 as max_u32,
            _mm256_min_epi8 as min_i8, _mm256_min_epi16 as min_i16, _mm256_min_epi32 as min_i32,
            _mm256_min_epu8 as min_u8, _mm256_min_epu16 as min_u16, _mm256_min_epu32 as min_u32,
            _mm256_movemask_epi8 as mask8, _mm256_movemask_pd as mask64,
            _mm256_movemask_ps as mask32, _mm256_mul_pd as mul_f64, _mm256_mul_ps as mul_f32,
            _mm256_mullo_epi16 as mul16, _mm256_mullo_epi32 as mul32, _mm256_or_si256 as or,
            _mm256_packs_epi16 as pack16, _mm256_packs_epi32 as pack32,
            _mm256_packus_epi16 as packus16, _mm256_set1_epi8 as splat8,
            _mm256_set1_epi32 as splat32, _mm256_set1_epi64x as splat64,
            _mm256_set1_ps as splat_f32, _mm256_shuffle_epi8 as shuffle8,
            _mm256_sll_epi16 as sll16, _mm256_sll_epi32 as sll32, _mm256_sll_epi64 as sll64,
            _mm256_sllv_epi32 as sllv32, _mm256_sllv_epi64 as sllv64, _mm256_sra_epi16 as sra16,
            _mm256_sra_epi32 as sra32, _mm256_srav_epi32 as srav32, _mm256_srl_epi16 as srl16,
            _mm256_srl_epi32 as srl32, _mm256_srl_epi64 as srl64, _mm256_srlv_epi32 as srlv32,
            _mm256_srlv_epi64 as srlv64, _mm256_storeu_si256 as store, _mm256_sub_epi8 as sub8,
            _mm256_sub_epi16 as sub16, _mm256_sub_epi32 as sub32, _mm256_sub_epi64 as sub64,
            _mm256_sub_pd as sub_f64, _mm256_sub_ps as sub_f32, _mm256_subs_epi8 as subs_i8,
            _mm256_subs_epi16 as subs_i16, _mm256_subs_epu8 as subs_u8,
            _mm256_subs_epu16 as subs_u16, _mm256_unpacklo_epi8 as low8,
            _mm256_unpacklo_epi16 as low16, _mm256_unpacklo_epi32 as low32,
            _mm256_xor_si256 as xor,
        };
        /// Each comparison of floats, of which only `ne` holds for a NaN.
        macro_rules! compare {
            ($($name:ident $instruction:ident $Lanes:ident $predicate:ident;)+) => {$(
                #[target_feature(enable = "avx")]
                #[inline]
                fn $name(a: $Lanes, b: $Lanes) -> $Lanes {
                    $instruction::<$predicate>(a, b)
                }
            )+};
        }
        compare! {
            eq_f32 _mm256_cmp_ps __m256 _CMP_EQ_OQ;
            ne_f32 _mm256_cmp_ps __m256 _CMP_NEQ_UQ;
            lt_f32 _mm256_cmp_ps __m256 _CMP_LT_OQ;
            le_f32 _mm256_cmp_ps __m256 _CMP_LE_OQ;
            gt_f32 _mm256_cmp_ps __m256 _CMP_GT_OQ;
            ge_f32 _mm256_cmp_ps __m256 _CMP_GE_OQ;
            eq_f64 _mm256_cmp_pd __m256d _CMP_EQ_OQ;
            ne_f64 _mm256_cmp_pd __m256d _CMP_NEQ_UQ;
            lt_f64 _mm256_cmp_pd __m256d _CMP_LT_OQ;
            le_f64 _mm256_cmp_pd __m256d _CMP_LE_OQ;
            gt_f64 _mm256_cmp_pd __m256d _CMP_GT_OQ;
            ge_f64 _mm256_cmp_pd __m256d _CMP_GE_OQ;
        }

        /// As the other's, in each half.
        #[target_feature(enable = "avx2")]
        #[inline]
        fn evens(a: __m256, b: __m256) -> __m256 {
            _mm256_shuffle_ps::<0b10_00_10_00>(a, b)
        }

        /// What a pack gives, which is in each half of the register by itself, with its lanes in order.
        #[target_feature(enable = "avx2")]
        #[inline]
        fn in_order(packed: __m256i) -> __m256i {
            _mm256_permute4x64_epi64::<0b11_01_10_00>(packed)
        }

        /// The same, which LLVM doesn't know.
        #[target_feature(enable = "avx")]
        #[inline]
        #[cfg_attr(miri, expect(unused_mut, reason = "only `asm!` changes it"))]
        fn hidden(mut it: __m256i) -> __m256i {
            // SAFETY: there is no instruction, only a comment.
            #[cfg(not(miri))]
            unsafe {
                core::arch::asm!("/* {0} */", inout(ymm_reg) it, options(pure, nomem, nostack, preserves_flags));
            }
            it
        }

        register!(Avx2(__m256i), 32, true);
    }
}

#[cfg(all(
    target_arch = "aarch64",
    target_endian = "little",
    target_feature = "neon",
    not(mir2rs_scalar)
))]
mod arch {
    use super::{Kind, Kind::*, Op, Op::*, Register, Set};
    use core::arch::aarch64::*;
    use core::mem::transmute;

    #[derive(Clone, Copy)]
    pub struct Neon(());

    impl Set for Neon {
        type Narrow = uint8x16_t;
        type Wide = uint8x16_t;
    }

    /// The set that the build promises.
    pub const BUILD: Neon = Neon(());

    /// Runs an instruction on registers that hold other lanes: these, and what it gives if that differs.
    macro_rules! on {
        ($instruction:ident($($value:expr),+): $lanes:ty) => {
            on!($instruction($($value),+): $lanes => $lanes)
        };
        ($instruction:ident($($value:expr),+): $lanes:ty => $result:ty) => {
            transmute::<$result, uint8x16_t>($instruction($(transmute::<uint8x16_t, $lanes>($value)),+))
        };
    }

    // SAFETY of each block: the target has NEON, by the `cfg`, and a register's bits are a value of each type of register.
    impl Register for uint8x16_t {
        const EXISTS: bool = true;
        const BYTES: usize = 16;
        // Miri has no `asm!`.
        const KEEPS: bool = !cfg!(miri);

        #[inline(always)]
        unsafe fn load(from: *const u8) -> Self {
            // SAFETY: as above, and the caller promises the bytes.
            unsafe { vld1q_u8(from) }
        }

        #[inline(always)]
        unsafe fn store(self, to: *mut u8) {
            // SAFETY: as above, and the caller promises the bytes.
            unsafe { vst1q_u8(to, self) }
        }

        #[inline(always)]
        #[cfg_attr(miri, expect(unused_mut, reason = "only `asm!` changes it"))]
        fn kept(mut self) -> Self {
            // SAFETY: there is no instruction, only a comment.
            #[cfg(not(miri))]
            unsafe {
                core::arch::asm!("/* {0:v} */", inout(vreg) self, options(pure, nomem, nostack, preserves_flags));
            }
            self
        }

        #[inline(always)]
        fn float_abs(kind: Kind, a: Self) -> Option<Self> {
            // SAFETY: as above.
            Some(unsafe {
                match kind {
                    F32 => on!(vabsq_f32(a): float32x4_t),
                    F64 => on!(vabsq_f64(a): float64x2_t),
                    _ => return None,
                }
            })
        }

        #[inline(always)]
        fn convert(from: Kind, to: Kind, a: Self) -> Option<Self> {
            // SAFETY: as above.
            Some(unsafe {
                match (from, to) {
                    (I32, F32) => on!(vcvtq_f32_s32(a): int32x4_t => float32x4_t),
                    (U32, F32) => on!(vcvtq_f32_u32(a): uint32x4_t => float32x4_t),
                    // Miri lacks LLVM's vector fptosi.sat and fptoui.sat intrinsics.
                    (F32, I32 | U32) if cfg!(miri) => return None,
                    (F32, I32) => on!(vcvtq_s32_f32(a): float32x4_t => int32x4_t),
                    (F32, U32) => on!(vcvtq_u32_f32(a): float32x4_t => uint32x4_t),
                    _ => return None,
                }
            })
        }

        #[inline(always)]
        fn zip(op: Op, kind: Kind, a: Self, b: Self) -> Option<Self> {
            // SAFETY: as above.
            Some(unsafe {
                match (op, kind) {
                    (Add, I8 | U8) => vaddq_u8(a, b),
                    (Add, I16 | U16) => on!(vaddq_u16(a, b): uint16x8_t),
                    (Add, I32 | U32) => on!(vaddq_u32(a, b): uint32x4_t),
                    (Add, I64 | U64) => on!(vaddq_u64(a, b): uint64x2_t),
                    (Add, F32) => on!(vaddq_f32(a, b): float32x4_t),
                    (Add, F64) => on!(vaddq_f64(a, b): float64x2_t),
                    (Sub, I8 | U8) => vsubq_u8(a, b),
                    (Sub, I16 | U16) => on!(vsubq_u16(a, b): uint16x8_t),
                    (Sub, I32 | U32) => on!(vsubq_u32(a, b): uint32x4_t),
                    (Sub, I64 | U64) => on!(vsubq_u64(a, b): uint64x2_t),
                    (Sub, F32) => on!(vsubq_f32(a, b): float32x4_t),
                    (Sub, F64) => on!(vsubq_f64(a, b): float64x2_t),
                    (Mul, I8 | U8) => vmulq_u8(a, b),
                    (Mul, I16 | U16) => on!(vmulq_u16(a, b): uint16x8_t),
                    (Mul, I32 | U32) => on!(vmulq_u32(a, b): uint32x4_t),
                    (Mul, F32) => on!(vmulq_f32(a, b): float32x4_t),
                    (Mul, F64) => on!(vmulq_f64(a, b): float64x2_t),
                    (Div, F32) => on!(vdivq_f32(a, b): float32x4_t),
                    (Div, F64) => on!(vdivq_f64(a, b): float64x2_t),
                    (SaturatingAdd, I8) => on!(vqaddq_s8(a, b): int8x16_t),
                    (SaturatingAdd, U8) => vqaddq_u8(a, b),
                    (SaturatingAdd, I16) => on!(vqaddq_s16(a, b): int16x8_t),
                    (SaturatingAdd, U16) => on!(vqaddq_u16(a, b): uint16x8_t),
                    (SaturatingAdd, I32) => on!(vqaddq_s32(a, b): int32x4_t),
                    (SaturatingAdd, U32) => on!(vqaddq_u32(a, b): uint32x4_t),
                    (SaturatingAdd, I64) => on!(vqaddq_s64(a, b): int64x2_t),
                    (SaturatingAdd, U64) => on!(vqaddq_u64(a, b): uint64x2_t),
                    (SaturatingSub, I8) => on!(vqsubq_s8(a, b): int8x16_t),
                    (SaturatingSub, U8) => vqsubq_u8(a, b),
                    (SaturatingSub, I16) => on!(vqsubq_s16(a, b): int16x8_t),
                    (SaturatingSub, U16) => on!(vqsubq_u16(a, b): uint16x8_t),
                    (SaturatingSub, I32) => on!(vqsubq_s32(a, b): int32x4_t),
                    (SaturatingSub, U32) => on!(vqsubq_u32(a, b): uint32x4_t),
                    (SaturatingSub, I64) => on!(vqsubq_s64(a, b): int64x2_t),
                    (SaturatingSub, U64) => on!(vqsubq_u64(a, b): uint64x2_t),
                    (Min, I8) => on!(vminq_s8(a, b): int8x16_t),
                    (Min, U8) => vminq_u8(a, b),
                    (Min, I16) => on!(vminq_s16(a, b): int16x8_t),
                    (Min, U16) => on!(vminq_u16(a, b): uint16x8_t),
                    (Min, I32) => on!(vminq_s32(a, b): int32x4_t),
                    (Min, U32) => on!(vminq_u32(a, b): uint32x4_t),
                    (Max, I8) => on!(vmaxq_s8(a, b): int8x16_t),
                    (Max, U8) => vmaxq_u8(a, b),
                    (Max, I16) => on!(vmaxq_s16(a, b): int16x8_t),
                    (Max, U16) => on!(vmaxq_u16(a, b): uint16x8_t),
                    (Max, I32) => on!(vmaxq_s32(a, b): int32x4_t),
                    (Max, U32) => on!(vmaxq_u32(a, b): uint32x4_t),
                    (And, _) => vandq_u8(a, b),
                    (Or, _) => vorrq_u8(a, b),
                    (Xor, _) => veorq_u8(a, b),
                    (Eq, I8 | U8) => vceqq_u8(a, b),
                    (Eq, I16 | U16) => on!(vceqq_u16(a, b): uint16x8_t),
                    (Eq, I32 | U32) => on!(vceqq_u32(a, b): uint32x4_t),
                    (Eq, I64 | U64) => on!(vceqq_u64(a, b): uint64x2_t),
                    (Gt, I8) => vcgtq_s8(vreinterpretq_s8_u8(a), vreinterpretq_s8_u8(b)),
                    (Gt, U8) => vcgtq_u8(a, b),
                    (Gt, I16) => on!(vcgtq_s16(a, b): int16x8_t => uint16x8_t),
                    (Gt, U16) => on!(vcgtq_u16(a, b): uint16x8_t),
                    (Gt, I32) => on!(vcgtq_s32(a, b): int32x4_t => uint32x4_t),
                    (Gt, U32) => on!(vcgtq_u32(a, b): uint32x4_t),
                    (Gt, I64) => on!(vcgtq_s64(a, b): int64x2_t => uint64x2_t),
                    (Gt, U64) => on!(vcgtq_u64(a, b): uint64x2_t),
                    (Eq, F32) => on!(vceqq_f32(a, b): float32x4_t => uint32x4_t),
                    (Eq, F64) => on!(vceqq_f64(a, b): float64x2_t => uint64x2_t),
                    (Ne, F32) => vmvnq_u8(on!(vceqq_f32(a, b): float32x4_t => uint32x4_t)),
                    (Ne, F64) => vmvnq_u8(on!(vceqq_f64(a, b): float64x2_t => uint64x2_t)),
                    (Lt, F32) => on!(vcltq_f32(a, b): float32x4_t => uint32x4_t),
                    (Lt, F64) => on!(vcltq_f64(a, b): float64x2_t => uint64x2_t),
                    (Le, F32) => on!(vcleq_f32(a, b): float32x4_t => uint32x4_t),
                    (Le, F64) => on!(vcleq_f64(a, b): float64x2_t => uint64x2_t),
                    (Gt, F32) => on!(vcgtq_f32(a, b): float32x4_t => uint32x4_t),
                    (Gt, F64) => on!(vcgtq_f64(a, b): float64x2_t => uint64x2_t),
                    (Ge, F32) => on!(vcgeq_f32(a, b): float32x4_t => uint32x4_t),
                    (Ge, F64) => on!(vcgeq_f64(a, b): float64x2_t => uint64x2_t),
                    _ => return None,
                }
            })
        }

        #[inline(always)]
        fn shift(is_left: bool, kind: Kind, a: Self, amount: u32) -> Option<Self> {
            // SAFETY: as above.
            let amounts = unsafe {
                match kind {
                    I8 | U8 => vdupq_n_u8(amount as u8),
                    I16 | U16 => vreinterpretq_u8_u16(vdupq_n_u16(amount as u16)),
                    I32 | U32 => vreinterpretq_u8_u32(vdupq_n_u32(amount)),
                    _ => vreinterpretq_u8_u64(vdupq_n_u64(amount as u64)),
                }
            };
            Self::shift_each(is_left, kind, a, amounts)
        }

        /// To the left, or by less than nothing to the right.
        #[inline(always)]
        fn shift_each(is_left: bool, kind: Kind, a: Self, amounts: Self) -> Option<Self> {
            if cfg!(miri) {
                // Miri cannot interpret the `vshlq_*` LLVM intrinsics.
                return None;
            }
            // SAFETY: as above.
            Some(unsafe {
                match kind {
                    I8 | U8 => {
                        let by = vreinterpretq_s8_u8(amounts);
                        let by = if is_left { by } else { vnegq_s8(by) };
                        match kind {
                            I8 => vreinterpretq_u8_s8(vshlq_s8(vreinterpretq_s8_u8(a), by)),
                            _ => vshlq_u8(a, by),
                        }
                    }
                    I16 | U16 => {
                        let by = vreinterpretq_s16_u8(amounts);
                        let by = if is_left { by } else { vnegq_s16(by) };
                        match kind {
                            I16 => vreinterpretq_u8_s16(vshlq_s16(vreinterpretq_s16_u8(a), by)),
                            _ => vreinterpretq_u8_u16(vshlq_u16(vreinterpretq_u16_u8(a), by)),
                        }
                    }
                    I32 | U32 => {
                        let by = vreinterpretq_s32_u8(amounts);
                        let by = if is_left { by } else { vnegq_s32(by) };
                        match kind {
                            I32 => vreinterpretq_u8_s32(vshlq_s32(vreinterpretq_s32_u8(a), by)),
                            _ => vreinterpretq_u8_u32(vshlq_u32(vreinterpretq_u32_u8(a), by)),
                        }
                    }
                    I64 | U64 => {
                        let by = vreinterpretq_s64_u8(amounts);
                        let by = if is_left { by } else { vnegq_s64(by) };
                        match kind {
                            I64 => vreinterpretq_u8_s64(vshlq_s64(vreinterpretq_s64_u8(a), by)),
                            _ => vreinterpretq_u8_u64(vshlq_u64(vreinterpretq_u64_u8(a), by)),
                        }
                    }
                    F32 | F64 => return None,
                }
            })
        }

        /// There is no such instruction, but one that adds the lanes, each of which has a bit of its own here.
        #[inline(always)]
        fn top_bits(kind: Kind, a: Self) -> Option<u64> {
            const EACH_8: [u8; 16] = [1, 2, 4, 8, 16, 32, 64, 128, 1, 2, 4, 8, 16, 32, 64, 128];
            const EACH_16: [u16; 8] = [1, 2, 4, 8, 16, 32, 64, 128];
            const EACH_32: [u32; 4] = [1, 2, 4, 8];
            const EACH_64: [u64; 2] = [1, 2];
            // SAFETY: as above.
            Some(unsafe {
                match kind {
                    I8 | U8 => {
                        let bits = vandq_u8(
                            vcltzq_s8(vreinterpretq_s8_u8(a)),
                            transmute::<[u8; 16], uint8x16_t>(EACH_8),
                        );
                        // Each adds neighbors, until those of a half are in one byte.
                        let pairs = vpaddq_u8(bits, bits);
                        let fours = vpaddq_u8(pairs, pairs);
                        let halves = vpaddq_u8(fours, fours);
                        vgetq_lane_u16::<0>(vreinterpretq_u16_u8(halves)) as u64
                    }
                    I16 | U16 => vaddvq_u16(vandq_u16(
                        vcltzq_s16(vreinterpretq_s16_u8(a)),
                        transmute::<[u16; 8], uint16x8_t>(EACH_16),
                    )) as u64,
                    I32 | U32 => vaddvq_u32(vandq_u32(
                        vcltzq_s32(vreinterpretq_s32_u8(a)),
                        transmute::<[u32; 4], uint32x4_t>(EACH_32),
                    )) as u64,
                    I64 | U64 => vaddvq_u64(vandq_u64(
                        vcltzq_s64(vreinterpretq_s64_u8(a)),
                        transmute::<[u64; 2], uint64x2_t>(EACH_64),
                    )),
                    F32 | F64 => return None,
                }
            })
        }

        #[inline(always)]
        fn widen(kind: Kind, a: Self) -> Option<Self> {
            // SAFETY: as above.
            Some(unsafe {
                match kind {
                    I8 => vreinterpretq_u8_s16(vmovl_s8(vget_low_s8(vreinterpretq_s8_u8(a)))),
                    U8 => vreinterpretq_u8_u16(vmovl_u8(vget_low_u8(a))),
                    I16 => vreinterpretq_u8_s32(vmovl_s16(vget_low_s16(vreinterpretq_s16_u8(a)))),
                    U16 => vreinterpretq_u8_u32(vmovl_u16(vget_low_u16(vreinterpretq_u16_u8(a)))),
                    I32 => vreinterpretq_u8_s64(vmovl_s32(vget_low_s32(vreinterpretq_s32_u8(a)))),
                    U32 => vreinterpretq_u8_u64(vmovl_u32(vget_low_u32(vreinterpretq_u32_u8(a)))),
                    _ => return None,
                }
            })
        }

        /// The first of each two parts of the lanes is the low one.
        #[inline(always)]
        fn narrow(kind: Kind, a: Self, b: Self) -> Option<Self> {
            // SAFETY: as above.
            Some(unsafe {
                match kind {
                    // LLVM makes one `uzp1` of these, or merges each with a shift before it, which it can't with `vuzp1q_u8`.
                    I16 | U16 => vcombine_u8(
                        vmovn_u16(vreinterpretq_u16_u8(a)),
                        vmovn_u16(vreinterpretq_u16_u8(b)),
                    ),
                    I32 | U32 => on!(vuzp1q_u16(a, b): uint16x8_t),
                    I64 | U64 => on!(vuzp1q_u32(a, b): uint32x4_t),
                    _ => return None,
                }
            })
        }

        #[inline(always)]
        fn pack_u8(a: Self, b: Self) -> Option<Self> {
            if cfg!(miri) {
                // Miri cannot interpret the `vqmovun_s16` LLVM intrinsic.
                return None;
            }
            // SAFETY: as above.
            Some(unsafe {
                vcombine_u8(
                    vqmovun_s16(vreinterpretq_s16_u8(a)),
                    vqmovun_s16(vreinterpretq_s16_u8(b)),
                )
            })
        }

        /// LLVM makes one instruction of both halves, and leaves out the second if nothing uses it. For `vrhaddq_u8` it would
        /// clear that half of each operand first.
        #[inline(always)]
        fn avg_u8(a: Self, b: Self) -> Option<Self> {
            if cfg!(miri) {
                // Miri cannot interpret the `vrhadd_u8` LLVM intrinsic.
                return None;
            }
            // SAFETY: as above.
            Some(unsafe {
                vcombine_u8(
                    vrhadd_u8(vget_low_u8(a), vget_low_u8(b)),
                    vrhadd_u8(vget_high_u8(a), vget_high_u8(b)),
                )
            })
        }

        #[inline(always)]
        fn look_up(table: Self, indices: Self) -> Option<Self> {
            // SAFETY: as above.
            Some(unsafe { vqtbl1q_u8(table, indices) })
        }

        #[inline(always)]
        fn interleave(unit: usize, is_high: bool, a: Self, b: Self) -> Option<Self> {
            // SAFETY: as above.
            Some(unsafe {
                match (unit, is_high) {
                    (1, false) => vzip1q_u8(a, b),
                    (1, true) => vzip2q_u8(a, b),
                    (2, false) => on!(vzip1q_u16(a, b): uint16x8_t),
                    (2, true) => on!(vzip2q_u16(a, b): uint16x8_t),
                    (4, false) => on!(vzip1q_u32(a, b): uint32x4_t),
                    (4, true) => on!(vzip2q_u32(a, b): uint32x4_t),
                    (8, false) => on!(vzip1q_u64(a, b): uint64x2_t),
                    (8, true) => on!(vzip2q_u64(a, b): uint64x2_t),
                    _ => return None,
                }
            })
        }
    }
}

#[cfg(all(target_arch = "wasm32", target_feature = "simd128", not(mir2rs_scalar)))]
mod arch {
    use super::{Kind, Kind::*, Op, Op::*, Register, Set};
    use core::arch::wasm32::*;

    #[derive(Clone, Copy)]
    pub struct Simd128(());

    impl Set for Simd128 {
        type Narrow = v128;
        type Wide = v128;
    }

    /// The set that the build promises.
    pub const BUILD: Simd128 = Simd128(());

    impl Register for v128 {
        const EXISTS: bool = true;
        const BYTES: usize = 16;
        const KEEPS: bool = true;

        #[inline(always)]
        unsafe fn load(from: *const u8) -> Self {
            // SAFETY: the caller promises the bytes.
            unsafe { v128_load(from.cast()) }
        }

        #[inline(always)]
        unsafe fn store(self, to: *mut u8) {
            // SAFETY: the caller promises the bytes.
            unsafe { v128_store(to.cast(), self) }
        }

        /// Rust has no `asm!` for wasm yet. This is each byte's mean with itself, which LLVM doesn't see through so far.
        #[inline(always)]
        fn kept(self) -> Self {
            u8x16_avgr(self, self)
        }

        #[inline(always)]
        fn float_abs(kind: Kind, a: Self) -> Option<Self> {
            Some(match kind {
                F32 => f32x4_abs(a),
                F64 => f64x2_abs(a),
                _ => return None,
            })
        }

        #[inline(always)]
        fn convert(from: Kind, to: Kind, a: Self) -> Option<Self> {
            Some(match (from, to) {
                (I32, F32) => f32x4_convert_i32x4(a),
                (U32, F32) => f32x4_convert_u32x4(a),
                (F32, I32) => i32x4_trunc_sat_f32x4(a),
                (F32, U32) => u32x4_trunc_sat_f32x4(a),
                _ => return None,
            })
        }

        #[inline(always)]
        fn zip(op: Op, kind: Kind, a: Self, b: Self) -> Option<Self> {
            Some(match (op, kind) {
                (Add, I8 | U8) => i8x16_add(a, b),
                (Add, I16 | U16) => i16x8_add(a, b),
                (Add, I32 | U32) => i32x4_add(a, b),
                (Add, I64 | U64) => i64x2_add(a, b),
                (Add, F32) => f32x4_add(a, b),
                (Add, F64) => f64x2_add(a, b),
                (Sub, I8 | U8) => i8x16_sub(a, b),
                (Sub, I16 | U16) => i16x8_sub(a, b),
                (Sub, I32 | U32) => i32x4_sub(a, b),
                (Sub, I64 | U64) => i64x2_sub(a, b),
                (Sub, F32) => f32x4_sub(a, b),
                (Sub, F64) => f64x2_sub(a, b),
                // LLVM makes a multiplication by powers of two into shifts, and wasm can't shift each lane by its own
                // amount, so it would do that one lane at a time.
                (Mul, I16 | U16) => i16x8_mul(a, b.kept()),
                (Mul, I32 | U32) => i32x4_mul(a, b.kept()),
                (Mul, I64 | U64) => i64x2_mul(a, b.kept()),
                (Mul, F32) => f32x4_mul(a, b),
                (Mul, F64) => f64x2_mul(a, b),
                (Div, F32) => f32x4_div(a, b),
                (Div, F64) => f64x2_div(a, b),
                (SaturatingAdd, I8) => i8x16_add_sat(a, b),
                (SaturatingAdd, U8) => u8x16_add_sat(a, b),
                (SaturatingAdd, I16) => i16x8_add_sat(a, b),
                (SaturatingAdd, U16) => u16x8_add_sat(a, b),
                (SaturatingSub, I8) => i8x16_sub_sat(a, b),
                (SaturatingSub, U8) => u8x16_sub_sat(a, b),
                (SaturatingSub, I16) => i16x8_sub_sat(a, b),
                (SaturatingSub, U16) => u16x8_sub_sat(a, b),
                (Min, I8) => i8x16_min(a, b),
                (Min, U8) => u8x16_min(a, b),
                (Min, I16) => i16x8_min(a, b),
                (Min, U16) => u16x8_min(a, b),
                (Min, I32) => i32x4_min(a, b),
                (Min, U32) => u32x4_min(a, b),
                (Max, I8) => i8x16_max(a, b),
                (Max, U8) => u8x16_max(a, b),
                (Max, I16) => i16x8_max(a, b),
                (Max, U16) => u16x8_max(a, b),
                (Max, I32) => i32x4_max(a, b),
                (Max, U32) => u32x4_max(a, b),
                (And, _) => v128_and(a, b),
                (Or, _) => v128_or(a, b),
                (Xor, _) => v128_xor(a, b),
                (Eq, I8 | U8) => i8x16_eq(a, b),
                (Eq, I16 | U16) => i16x8_eq(a, b),
                (Eq, I32 | U32) => i32x4_eq(a, b),
                (Eq, I64 | U64) => i64x2_eq(a, b),
                (Gt, I8) => i8x16_gt(a, b),
                (Gt, U8) => u8x16_gt(a, b),
                (Gt, I16) => i16x8_gt(a, b),
                (Gt, U16) => u16x8_gt(a, b),
                (Gt, I32) => i32x4_gt(a, b),
                (Gt, U32) => u32x4_gt(a, b),
                (Gt, I64) => i64x2_gt(a, b),
                (Eq, F32) => f32x4_eq(a, b),
                (Eq, F64) => f64x2_eq(a, b),
                (Ne, F32) => f32x4_ne(a, b),
                (Ne, F64) => f64x2_ne(a, b),
                (Lt, F32) => f32x4_lt(a, b),
                (Lt, F64) => f64x2_lt(a, b),
                (Le, F32) => f32x4_le(a, b),
                (Le, F64) => f64x2_le(a, b),
                (Gt, F32) => f32x4_gt(a, b),
                (Gt, F64) => f64x2_gt(a, b),
                (Ge, F32) => f32x4_ge(a, b),
                (Ge, F64) => f64x2_ge(a, b),
                _ => return None,
            })
        }

        #[inline(always)]
        fn shift(is_left: bool, kind: Kind, a: Self, amount: u32) -> Option<Self> {
            Some(match (is_left, kind) {
                (true, I8 | U8) => i8x16_shl(a, amount),
                (true, I16 | U16) => i16x8_shl(a, amount),
                (true, I32 | U32) => i32x4_shl(a, amount),
                (true, I64 | U64) => i64x2_shl(a, amount),
                (false, I8) => i8x16_shr(a, amount),
                (false, U8) => u8x16_shr(a, amount),
                (false, I16) => i16x8_shr(a, amount),
                (false, U16) => u16x8_shr(a, amount),
                (false, I32) => i32x4_shr(a, amount),
                (false, U32) => u32x4_shr(a, amount),
                (false, I64) => i64x2_shr(a, amount),
                (false, U64) => u64x2_shr(a, amount),
                (_, F32 | F64) => return None,
            })
        }

        /// wasm has none, and the loop over the lanes is right for the others. Of one for these, LLVM 23 makes an `lshr` that it then
        /// gets wrong (<https://github.com/kixel-ai/snek/issues/873>). So this moves all lanes by each power of two, and keeps that
        /// where the lane's amount has it.
        #[inline(always)]
        fn shift_each(is_left: bool, kind: Kind, a: Self, amounts: Self) -> Option<Self> {
            let (steps, signed) = match (is_left, kind) {
                (false, U8) => (3, I8),
                (false, U16) => (4, I16),
                _ => return None,
            };
            let last = (1 << steps) - 1;
            let mut moved = a;
            for bit in 0..steps {
                let top = Self::shift(true, kind, amounts, last - bit)?;
                let is_set = Self::shift(false, signed, top, last)?;
                let further = Self::shift(false, kind, moved, 1 << bit)?;
                moved = v128_bitselect(further, moved, is_set);
            }
            Some(moved)
        }

        #[inline(always)]
        fn top_bits(kind: Kind, a: Self) -> Option<u64> {
            Some(match kind {
                I8 | U8 => i8x16_bitmask(a) as u64,
                I16 | U16 => i16x8_bitmask(a) as u64,
                I32 | U32 => i32x4_bitmask(a) as u64,
                I64 | U64 => i64x2_bitmask(a) as u64,
                F32 | F64 => return None,
            })
        }

        #[inline(always)]
        fn widen(kind: Kind, a: Self) -> Option<Self> {
            Some(match kind {
                I8 => i16x8_extend_low_i8x16(a),
                U8 => u16x8_extend_low_u8x16(a),
                I16 => i32x4_extend_low_i16x8(a),
                U16 => u32x4_extend_low_u16x8(a),
                I32 => i64x2_extend_low_i32x4(a),
                U32 => u64x2_extend_low_u32x4(a),
                _ => return None,
            })
        }

        /// The first of each two parts of the lanes is the low one.
        #[inline(always)]
        fn narrow(kind: Kind, a: Self, b: Self) -> Option<Self> {
            Some(match kind {
                I16 | U16 => {
                    i8x16_shuffle::<0, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24, 26, 28, 30>(a, b)
                }
                I32 | U32 => i16x8_shuffle::<0, 2, 4, 6, 8, 10, 12, 14>(a, b),
                I64 | U64 => i32x4_shuffle::<0, 2, 4, 6>(a, b),
                _ => return None,
            })
        }

        #[inline(always)]
        fn pack_u8(a: Self, b: Self) -> Option<Self> {
            Some(u8x16_narrow_i16x8(a, b))
        }

        #[inline(always)]
        fn avg_u8(a: Self, b: Self) -> Option<Self> {
            Some(u8x16_avgr(a, b))
        }

        #[inline(always)]
        fn look_up(table: Self, indices: Self) -> Option<Self> {
            Some(i8x16_swizzle(table, indices))
        }
    }
}

#[cfg(any(
    mir2rs_scalar,
    not(any(
        all(target_arch = "x86_64", target_feature = "sse2"),
        all(
            target_arch = "aarch64",
            target_endian = "little",
            target_feature = "neon"
        ),
        all(target_arch = "wasm32", target_feature = "simd128"),
    )),
))]
mod arch {
    use super::{Kind, Op, Register, Set};

    /// Has no instructions, so only the loops are left.
    #[derive(Clone, Copy)]
    pub struct Loops(());

    impl Set for Loops {
        type Narrow = Bytes;
        type Wide = Bytes;
    }

    /// The set that the build promises.
    pub const BUILD: Loops = Loops(());

    #[derive(Clone, Copy)]
    pub struct Bytes([u8; 16]);

    impl Register for Bytes {
        const EXISTS: bool = false;
        const BYTES: usize = 16;
        const KEEPS: bool = false;

        #[inline(always)]
        unsafe fn load(from: *const u8) -> Self {
            // SAFETY: the caller promises the bytes.
            Bytes(unsafe { from.cast::<[u8; 16]>().read_unaligned() })
        }

        #[inline(always)]
        unsafe fn store(self, to: *mut u8) {
            // SAFETY: the caller promises the bytes.
            unsafe { to.cast::<[u8; 16]>().write_unaligned(self.0) }
        }

        #[inline(always)]
        fn kept(self) -> Self {
            self
        }

        #[inline(always)]
        fn zip(_: Op, _: Kind, _: Self, _: Self) -> Option<Self> {
            None
        }

        #[inline(always)]
        fn float_abs(_: Kind, _: Self) -> Option<Self> {
            None
        }

        #[inline(always)]
        fn convert(_: Kind, _: Kind, _: Self) -> Option<Self> {
            None
        }

        #[inline(always)]
        fn shift(_: bool, _: Kind, _: Self, _: u32) -> Option<Self> {
            None
        }

        #[inline(always)]
        fn shift_each(_: bool, _: Kind, _: Self, _: Self) -> Option<Self> {
            None
        }

        #[inline(always)]
        fn top_bits(_: Kind, _: Self) -> Option<u64> {
            None
        }

        #[inline(always)]
        fn widen(_: Kind, _: Self) -> Option<Self> {
            None
        }

        #[inline(always)]
        fn narrow(_: Kind, _: Self, _: Self) -> Option<Self> {
            None
        }

        #[inline(always)]
        fn pack_u8(_: Self, _: Self) -> Option<Self> {
            None
        }

        #[inline(always)]
        fn avg_u8(_: Self, _: Self) -> Option<Self> {
            None
        }

        #[inline(always)]
        fn look_up(_: Self, _: Self) -> Option<Self> {
            None
        }
    }
}

// ---- Vectors as arrays of lanes

/// The register at this byte of a vector. Zeros follow a vector that ends within it.
#[inline(always)]
fn load<R: Register, T: Lane, const N: usize>(vector: &[T; N], at: usize) -> R {
    const { assert!(R::BYTES <= 32) };
    let from = (&raw const *vector).cast::<u8>();
    let size = size_of::<[T; N]>();
    // SAFETY: each reads only bytes of the vector, all of which a number has, or of `part`, which is as large as the
    // largest register.
    unsafe {
        if at + R::BYTES <= size {
            return R::load(from.add(at));
        }
        let mut part = [0u8; 32];
        core::ptr::copy_nonoverlapping(from.add(at), part.as_mut_ptr(), size - at);
        R::load(part.as_ptr())
    }
}

/// Writes the register at this byte of a vector, but for what is past its end. The byte has to be one of the vector's.
#[inline(always)]
unsafe fn store<R: Register, V>(value: R, vector: &mut MaybeUninit<V>, at: usize) {
    const { assert!(R::BYTES <= 32) };
    let (to, size) = (vector.as_mut_ptr().cast::<u8>(), size_of::<V>());
    // SAFETY: each writes only bytes of the vector, or of `part`, which is as large as the largest register.
    unsafe {
        if at + R::BYTES <= size {
            value.store(to.add(at));
        } else {
            let mut part = [0u8; 32];
            value.store(part.as_mut_ptr());
            core::ptr::copy_nonoverlapping(part.as_ptr(), to.add(at), size - at);
        }
    }
}

/// Makes a vector from an expression for each of its registers, by their first byte. None if one is, for which it can
/// leave its label. It is a macro since a closure has no `#[inline(always)]`. LLVM would see one that works for every
/// operator, and in a long function it would call that instead.
macro_rules! build {
    ($R:ty, $label:lifetime: |$at:ident| $register:expr) => {
        'vector: {
            let mut vector = MaybeUninit::uninit();
            let mut $at = 0;
            while $at < size_of_val(&vector) {
                #[allow(unused_labels, reason = "most give their value at the end")]
                let value: Option<$R> = $label: { $register };
                let Some(value) = value else {
                    break 'vector None;
                };
                // SAFETY: the loop ends after the last byte.
                unsafe { store(value, &mut vector, $at) };
                $at += <$R>::BYTES;
            }
            // SAFETY: the loop wrote all of its bytes, and the lanes of its type can have any.
            Some(unsafe { vector.assume_init() })
        }
    };
}

/// Calls a function of the set's wide registers if a vector of this size fills one, and then of its narrow ones.
macro_rules! in_registers {
    ($S:ident, $size:expr, $function:ident::<$($generic:ident),+>($($argument:expr),+)) => {{
        let mut result = None;
        if $S::Wide::BYTES > $S::Narrow::BYTES && $size >= $S::Wide::BYTES {
            result = $function::<$S::Wide, $($generic),+>($($argument),+);
        }
        if result.is_none() {
            result = $function::<$S::Narrow, $($generic),+>($($argument),+);
        }
        result
    }};
}

#[inline(always)]
fn zip_registers<S: Set, T: Lane, U: Lane, const N: usize>(
    op: Op,
    a: &[T; N],
    b: &[T; N],
) -> Option<[U; N]> {
    in_registers!(S, size_of::<[T; N]>(), zip_in::<T, U, N>(op, a, b))
}

#[inline(always)]
fn zip_in<R: Register, T: Lane, U: Lane, const N: usize>(
    op: Op,
    a: &[T; N],
    b: &[T; N],
) -> Option<[U; N]> {
    if is_float(T::KIND) && matches!(op, Op::Min | Op::Max) {
        let better = if op == Op::Min { Op::Gt } else { Op::Lt };
        return build!(R, 'at: |at| extreme(better, T::KIND, load(a, at), load(b, at)));
    }
    build!(R, 'at: |at| R::zip(op, T::KIND, load(a, at), load(b, at)))
}

/// Just as in rt::float32 and rt::float64. Keep the first zero on ties and the second NaN if both are.
#[inline(always)]
fn extreme<R: Register>(better: Op, kind: Kind, a: R, b: R) -> Option<R> {
    let nan = R::zip(Op::Ne, kind, a, a)?;
    let take_b = R::zip(Op::Or, kind, nan, R::zip(better, kind, a, b)?)?;
    blend(kind, take_b, b, a)
}

/// An all-ones mask takes a, a zero mask takes b.
#[inline(always)]
fn blend<R: Register>(kind: Kind, mask: R, a: R, b: R) -> Option<R> {
    let differ = R::zip(Op::Xor, kind, a, b)?;
    let changed = R::zip(Op::And, kind, differ, mask)?;
    R::zip(Op::Xor, kind, changed, b)
}

/// The lanes that hold numbers with a sign of this one's width.
const fn signed(kind: Kind) -> Kind {
    match kind {
        U8 => I8,
        U16 => I16,
        U32 => I32,
        U64 => I64,
        it => it,
    }
}

/// `Gt`, also for numbers without a sign where only those with one have an instruction.
#[inline(always)]
fn greater<S: Set, T: Lane, U: Lane, const N: usize>(a: &[T; N], b: &[T; N]) -> Option<[U; N]> {
    let found = zip_registers::<S, T, U, N>(Op::Gt, a, b);
    if found.is_some() || signed(T::KIND) == T::KIND {
        return found;
    }
    in_registers!(S, size_of::<[T; N]>(), greater_in::<T, U, N>(a, b))
}

#[inline(always)]
fn greater_in<R: Register, T: Lane, U: Lane, const N: usize>(
    a: &[T; N],
    b: &[T; N],
) -> Option<[U; N]> {
    build!(R, 'at: |at| {
        let top: R = load(&[T::TOP; N], at);
        let (Some(a), Some(b)) = (
            R::zip(Op::Xor, T::KIND, load(a, at), top),
            R::zip(Op::Xor, T::KIND, load(b, at), top),
        ) else {
            break 'at None;
        };
        R::zip(Op::Gt, signed(T::KIND), a, b)
    })
}

#[inline(always)]
fn inverted<S: Set, U: Lane, const N: usize>(a: [U; N]) -> Option<[U; N]> {
    in_registers!(S, size_of::<[U; N]>(), inverted_in::<U, N>(&a))
}

#[inline(always)]
fn inverted_in<R: Register, U: Lane, const N: usize>(a: &[U; N]) -> Option<[U; N]> {
    build!(R, 'at: |at| {
        // SAFETY: the array is as large as the largest register.
        let ones: R = unsafe { R::load([0xffu8; 32].as_ptr()) };
        R::zip(Op::Xor, U::KIND, load(a, at), ones)
    })
}

/// Applies an operator to each pair of lanes.
#[inline(always)]
pub fn zip<S: Set, T: Lane, U: Lane, const N: usize>(
    _: S,
    op: Op,
    a: [T; N],
    b: [T; N],
    in_lane: impl Fn(T, T) -> U,
) -> [U; N] {
    let found = match op {
        _ if size_of::<T>() != size_of::<U>() => None,
        // Each comparison has its own instruction, since "not greater" would hold for a NaN.
        _ if is_float(T::KIND) => zip_registers::<S, T, U, N>(op, &a, &b),
        Op::Ne => zip_registers::<S, T, U, N>(Op::Eq, &a, &b).and_then(inverted::<S, U, N>),
        Op::Gt => greater::<S, T, U, N>(&a, &b),
        Op::Lt => greater::<S, T, U, N>(&b, &a),
        Op::Le => greater::<S, T, U, N>(&a, &b).and_then(inverted::<S, U, N>),
        Op::Ge => greater::<S, T, U, N>(&b, &a).and_then(inverted::<S, U, N>),
        _ => zip_registers::<S, T, U, N>(op, &a, &b),
    };
    match found {
        Some(it) => it,
        None => core::array::from_fn(|i| in_lane(a[i], b[i])),
    }
}

/// Moves the bits of each lane by the amount in the other's, modulo a lane's width.
#[inline(always)]
pub fn shift<S: Set, T: Lane, const N: usize>(
    _: S,
    is_left: bool,
    a: [T; N],
    amounts: [T; N],
    count: impl Fn(T) -> u32,
    in_lane: impl Fn(T, T) -> T,
) -> [T; N] {
    let (size, bits) = (size_of::<[T; N]>(), 8 * size_of::<T>() as u32);
    // Most amounts are one number in every lane, and then LLVM decides this at compile time.
    let first = count(amounts[0]) % bits;
    let found = if amounts.iter().all(|it| count(*it) % bits == first) {
        in_registers!(S, size, shift_in::<T, N>(is_left, &a, first))
    } else {
        in_registers!(S, size, shift_each_in::<T, N>(is_left, &a, &amounts))
    };
    match found {
        Some(it) => it,
        None => core::array::from_fn(|i| in_lane(a[i], amounts[i])),
    }
}

/// Moves every lane by the same amount, modulo the lane's width.
#[inline(always)]
pub fn shift_scalar<S: Set, T: Lane, const N: usize>(
    _: S,
    is_left: bool,
    a: [T; N],
    amount: u32,
    in_lane: impl Fn(T) -> T,
) -> [T; N] {
    let (size, bits) = (size_of::<[T; N]>(), 8 * size_of::<T>() as u32);
    let amount = amount % bits;
    match in_registers!(S, size, shift_in::<T, N>(is_left, &a, amount)) {
        Some(it) => it,
        None => core::array::from_fn(|i| in_lane(a[i])),
    }
}

#[inline(always)]
fn shift_in<R: Register, T: Lane, const N: usize>(
    is_left: bool,
    a: &[T; N],
    amount: u32,
) -> Option<[T; N]> {
    build!(R, 'at: |at| R::shift(is_left, T::KIND, load(a, at), amount))
}

#[inline(always)]
fn shift_each_in<R: Register, T: Lane, const N: usize>(
    is_left: bool,
    a: &[T; N],
    amounts: &[T; N],
) -> Option<[T; N]> {
    build!(R, 'at: |at| {
        let last = load(&[T::LAST_BIT; N], at);
        let Some(amounts) = R::zip(Op::And, T::KIND, load(amounts, at), last) else {
            break 'at None;
        };
        R::shift_each(is_left, T::KIND, load(a, at), amounts)
    })
}

/// Without their signs, though the least number stays as it is.
#[inline(always)]
pub fn abs<S: Set, T: Lane, const N: usize>(_: S, a: [T; N], in_lane: impl Fn(T) -> T) -> [T; N] {
    let found = if is_float(T::KIND) {
        in_registers!(S, size_of_val(&a), abs_in::<T, N>(&a))
    } else {
        zip_registers::<S, T, T, N>(Op::Sub, &[T::ZERO; N], &a)
            .and_then(|negative| zip_registers::<S, T, T, N>(Op::Max, &a, &negative))
    };
    match found {
        Some(it) => it,
        None => core::array::from_fn(|i| in_lane(a[i])),
    }
}

#[inline(always)]
fn abs_in<R: Register, T: Lane, const N: usize>(a: &[T; N]) -> Option<[T; N]> {
    build!(R, 'at: |at| R::float_abs(T::KIND, load(a, at)))
}

/// The same bits in equal-sized lanes. All bit patterns are valid in both.
#[inline(always)]
pub fn bits<S: Set, T: Lane, U: Lane, const N: usize>(
    _: S,
    a: [T; N],
    in_lane: impl Fn(T) -> U,
) -> [U; N] {
    if S::Narrow::EXISTS {
        // SAFETY: the lanes are numbers and transmute checks the sizes at compile time.
        unsafe { crate::rt::transmute(a) }
    } else {
        a.map(in_lane)
    }
}

/// The integer part must fit. Only optimized 64-bit builds can rely on the proof and skip the lane checks.
#[inline(always)]
pub fn float_to_int<S: Set, T: Lane, U: Lane, const N: usize>(
    set: S,
    a: [T; N],
    in_lane: impl Fn(T) -> U,
) -> [U; N] {
    if cfg!(all(target_pointer_width = "64", not(debug_assertions))) {
        cast(set, a, in_lane)
    } else {
        core::array::from_fn(|i| in_lane(a[i]))
    }
}

/// Truncates or extends integers, rounds to floats, and saturates from floats.
#[inline(always)]
pub fn cast<S: Set, T: Lane, U: Lane, const N: usize>(
    set: S,
    a: [T; N],
    in_lane: impl Fn(T) -> U,
) -> [U; N] {
    // Known before any loop is unrolled. LLVM would otherwise split the vectors into the lanes that the other way writes.
    if const { !S::Narrow::EXISTS } {
        return core::array::from_fn(|i| in_lane(a[i]));
    }
    if const { is_float(T::KIND) || is_float(U::KIND) } {
        let found = match (T::KIND, U::KIND) {
            (I8 | U8 | I16 | U16, F32) => {
                // Unsigned bytes and halfwords fit i32 as well.
                extended::<S, T, i32, N>(set, &a).and_then(|words| {
                    in_registers!(S, size_of_val(&words), convert_in::<i32, U, N>(&words))
                })
            }
            (I32 | U32, F32) | (F32, I32 | U32) => {
                in_registers!(S, size_of_val(&a), convert_in::<T, U, N>(&a))
            }
            _ => None,
        };
        return found.unwrap_or_else(|| core::array::from_fn(|i| in_lane(a[i])));
    }
    let found = if size_of::<U>() < size_of::<T>() {
        build!(S::Narrow, 'at: |at| narrowed(&a, at / size_of::<U>(), size_of::<U>()))
    } else {
        extended(set, &a)
    };
    // Every register can cast integers. Lanes here would split the vectors too.
    match found {
        Some(it) => it,
        None => std::process::abort(),
    }
}

#[inline(always)]
fn convert_in<R: Register, T: Lane, U: Lane, const N: usize>(a: &[T; N]) -> Option<[U; N]> {
    build!(R, 'at: |at| R::convert(T::KIND, U::KIND, load(a, at)))
}

#[inline(always)]
fn extended<S: Set, T: Lane, U: Lane, const N: usize>(set: S, a: &[T; N]) -> Option<[U; N]> {
    if S::Wide::BYTES > S::Narrow::BYTES
        && size_of::<[U; N]>() >= S::Wide::BYTES
        && size_of::<U>() == 2 * size_of::<T>()
        && let Some(it) = build!(S::Wide, 'at: |at| set.widen(T::KIND, load(a, at / 2)))
    {
        return Some(it);
    }
    let found = build!(S::Narrow, 'at: |at| widened(a, at / size_of::<U>(), size_of::<U>()));
    // LLVM would store the halves of a wide register one by one.
    if S::Wide::BYTES > S::Narrow::BYTES {
        found.map(|it| kept(set, it))
    } else {
        found
    }
}

const fn is_float(kind: Kind) -> bool {
    matches!(kind, F32 | F64)
}

/// An integer of this kind's sign, with twice its size.
const fn double(kind: Kind) -> Kind {
    match kind {
        I8 => I16,
        U8 => U16,
        I16 => I32,
        U16 => U32,
        I32 => I64,
        _ => U64,
    }
}

/// An integer of half this kind's size.
const fn half(kind: Kind) -> Kind {
    match kind {
        I64 | U64 => U32,
        I32 | U32 => U16,
        _ => U8,
    }
}

/// A register of lanes from the one with this number, each extended to `size` bytes.
#[inline(always)]
fn widened<R: Register, T: Lane, const N: usize>(
    a: &[T; N],
    first: usize,
    size: usize,
) -> Option<R> {
    let at = first * size_of::<T>();
    // Each step widens one half of a register, so all that come from the same half share it.
    let mut lanes: R = load(a, at / 16 * 16);
    let mut within = at % 16;
    // NEON's lookup gives 0 past the end of its table. The steps from bytes to 64 bits are seven instructions for every four
    // registers, and some CPUs run only two such at once.
    if cfg!(all(target_arch = "aarch64", target_endian = "little")) && T::KIND == U8 && size == 8 {
        let mut indices = [0xffu8; 16];
        (indices[0], indices[8]) = (within as u8, within as u8 + 1);
        return R::look_up(lanes, load(&indices, 0));
    }
    let (mut kind, mut own) = (T::KIND, size_of::<T>());
    while own < size {
        if within >= 8 {
            lanes = moved_down::<R, 8>(lanes);
        }
        lanes = R::widen(kind, lanes)?;
        within = within % 8 * 2;
        (kind, own) = (double(kind), own * 2);
    }
    Some(lanes)
}

/// A register of lanes from the one with this number, each cut to `size` bytes.
#[inline(always)]
fn narrowed<R: Register, T: Lane, const N: usize>(
    a: &[T; N],
    first: usize,
    size: usize,
) -> Option<R> {
    // Only narrow registers cast.
    const { assert!(R::BYTES == 16) };
    let zero: R = load(&[0u8; 16], 0);
    let (mut parts, mut count) = ([zero; 8], size_of::<T>() / size);
    for (i, part) in parts.iter_mut().enumerate().take(count) {
        let at = first * size_of::<T>() + 16 * i;
        if at < size_of::<[T; N]>() {
            *part = load(a, at);
        }
    }
    let mut kind = T::KIND;
    while count > 1 {
        count /= 2;
        for i in 0..count {
            parts[i] = R::narrow(kind, parts[2 * i], parts[2 * i + 1])?;
        }
        kind = half(kind);
    }
    Some(parts[0])
}

/// Each lane as the nearest `u8`.
#[inline(always)]
pub fn pack_u8<S: Set, const N: usize>(_: S, a: [i16; N]) -> [u8; N] {
    match in_registers!(S, N, pack_in::<N>(&a)) {
        Some(it) => it,
        None => a.map(|it| it.clamp(0, 255) as u8),
    }
}

#[inline(always)]
fn pack_in<R: Register, const N: usize>(a: &[i16; N]) -> Option<[u8; N]> {
    build!(R, 'at: |at| {
        let second = 2 * at + R::BYTES;
        let second = if second < size_of::<[i16; N]>() {
            load(a, second)
        } else {
            load(&[0u8; 32], 0)
        };
        R::pack_u8(load(a, 2 * at), second)
    })
}

/// The mean of each two lanes, rounded up.
#[inline(always)]
pub fn avg_u8<S: Set, const N: usize>(_: S, a: [u8; N], b: [u8; N]) -> [u8; N] {
    match in_registers!(S, N, avg_in::<N>(&a, &b)) {
        Some(it) => it,
        None => core::array::from_fn(|i| ((a[i] as u16 + b[i] as u16 + 1) >> 1) as u8),
    }
}

#[inline(always)]
fn avg_in<R: Register, const N: usize>(a: &[u8; N], b: &[u8; N]) -> Option<[u8; N]> {
    build!(R, 'at: |at| R::avg_u8(load(a, at), load(b, at)))
}

/// Whether this set has any instructions.
#[inline(always)]
pub const fn has_registers<S: Set>(_: S) -> bool {
    S::Narrow::EXISTS
}

/// Each lane of `a` where the mask has its top bit, and of `b` elsewhere.
#[inline(always)]
pub fn select<S: Set, M: Lane, T: Lane, const N: usize>(
    _: S,
    mask: [M; N],
    a: [T; N],
    b: [T; N],
    is_set: impl Fn(M) -> bool,
) -> [T; N] {
    let found = if size_of::<M>() == size_of::<T>() {
        in_registers!(S, size_of::<[T; N]>(), select_in::<M, T, N>(&mask, &a, &b))
    } else {
        None
    };
    match found {
        Some(it) => it,
        None => core::array::from_fn(|i| if is_set(mask[i]) { a[i] } else { b[i] }),
    }
}

#[inline(always)]
fn select_in<R: Register, M: Lane, T: Lane, const N: usize>(
    mask: &[M; N],
    a: &[T; N],
    b: &[T; N],
) -> Option<[T; N]> {
    build!(R, 'at: |at| {
        let zero: R = load(&[M::ZERO; N], at);
        let (a, b): (R, R) = (load(a, at), load(b, at));
        let Some(mask) = R::zip(Op::Gt, signed(M::KIND), zero, load(mask, at)) else {
            break 'at None;
        };
        blend(T::KIND, mask, a, b)
    })
}

/// Each lane of `a` whose bit is set, with the first one lowest, and of `b` elsewhere.
#[inline(always)]
pub fn select_by_bits<T: Lane, const N: usize>(bits: u64, a: [T; N], b: [T; N]) -> [T; N] {
    core::array::from_fn(|i| if bits >> i & 1 == 1 { a[i] } else { b[i] })
}

/// Combines the lanes by an operator for which their order doesn't matter, and then `start`.
#[inline(always)]
pub fn fold<S: Set, T: Lane, const N: usize>(
    _: S,
    op: Op,
    start: T,
    a: [T; N],
    in_lane: impl Fn(T, T) -> T,
) -> T {
    match folded::<S::Narrow, T, N>(op, &a) {
        Some(it) => in_lane(start, it),
        None => a.iter().fold(start, |so_far, it| in_lane(so_far, *it)),
    }
}

#[inline(always)]
fn folded<R: Register, T: Lane, const N: usize>(op: Op, a: &[T; N]) -> Option<T> {
    let size = size_of::<[T; N]>();
    // Zeros after the end of a vector would be lanes too.
    if !size.is_multiple_of(16) {
        return None;
    }
    let mut all: R = load(a, 0);
    let mut at = 16;
    while at < size {
        all = R::zip(op, T::KIND, all, load(a, at))?;
        at += 16;
    }
    // Each step leaves half as many bytes, until those of one lane.
    all = halved::<R, 8>(op, T::KIND, all)?;
    if size_of::<T>() < 8 {
        all = halved::<R, 4>(op, T::KIND, all)?;
    }
    if size_of::<T>() < 4 {
        all = halved::<R, 2>(op, T::KIND, all)?;
    }
    if size_of::<T>() < 2 {
        all = halved::<R, 1>(op, T::KIND, all)?;
    }
    let mut lanes = [T::ZERO; 16];
    // SAFETY: the array has at least a byte for each of its 16 lanes.
    unsafe { all.store(lanes.as_mut_ptr().cast()) };
    Some(lanes[0])
}

/// Combines the first bytes with as many that follow them.
#[inline(always)]
fn halved<R: Register, const LEFT: usize>(op: Op, kind: Kind, all: R) -> Option<R> {
    R::zip(op, kind, all, moved_down::<R, LEFT>(all))
}

/// The register's bytes from this one on, and then those before it.
#[inline(always)]
fn moved_down<R: Register, const FROM: usize>(all: R) -> R {
    const { assert!(R::BYTES == 16) };
    let mut bytes = [0u8; 16];
    // SAFETY: the arrays are as large as the registers.
    unsafe {
        all.store(bytes.as_mut_ptr());
        let moved: [u8; 16] = core::array::from_fn(|i| bytes[(i + FROM) % 16]);
        R::load(moved.as_ptr())
    }
}

/// The byte of the table at each index, or 0 if it is past the end.
#[inline(always)]
pub fn look_up<S: Set, T: Lane, const LENGTH: usize, const N: usize>(
    _: S,
    table: [T; LENGTH],
    indices: [T; N],
    index: impl Fn(T) -> usize,
) -> [T; N] {
    if (LENGTH, N) == (16, 16)
        && T::KIND == U8
        && let Some(it) = build!(S::Narrow, 'at: |at| S::Narrow::look_up(
            load(&table, at),
            load(&indices, at)
        ))
    {
        return it;
    }
    core::array::from_fn(|i| table.get(index(indices[i])).copied().unwrap_or(T::ZERO))
}

/// The lanes that `otherwise` gives. Each register of them has some lanes of two others in turn: how many at a time, whether
/// from their second halves, and which two, counting through `a` and `b`. From a list of lanes, LLVM also makes moves for
/// NEON that change nothing.
#[inline(always)]
pub fn interleaved<
    S: Set,
    T: Lane,
    const A: usize,
    const B: usize,
    const N: usize,
    const REGISTERS: usize,
>(
    _: S,
    a: &[T; A],
    b: &[T; B],
    registers: [(usize, bool, usize, usize); REGISTERS],
    otherwise: impl Fn() -> [T; N],
) -> [T; N] {
    let from = |register: usize| {
        let at = register * S::Narrow::BYTES;
        match at.checked_sub(size_of::<[T; A]>()) {
            Some(at) => load(b, at),
            None => load(a, at),
        }
    };
    build!(S::Narrow, 'at: |at| {
        let (unit, is_high, first, second) = registers[at / S::Narrow::BYTES];
        S::Narrow::interleave(unit * size_of::<T>(), is_high, from(first), from(second))
    })
    .unwrap_or_else(otherwise)
}

/// The same lanes, which stay in registers here if they fill more than a narrow one. LLVM sees each move of lanes by
/// itself. It makes one shuffle of several, and of four registers there is no good one, or stores a wide register as the
/// halves that it came from, for which a CPU has to wait when it next loads the whole.
#[inline(always)]
pub fn kept<S: Set, T: Lane, const N: usize>(_: S, lanes: [T; N]) -> [T; N] {
    // Known before any inlining, as in `cast`.
    if const {
        !S::Narrow::KEEPS
            || size_of::<[T; N]>() <= S::Narrow::BYTES
            || !size_of::<[T; N]>().is_multiple_of(S::Narrow::BYTES)
    } {
        return lanes;
    }
    // Every register can be kept, and the lanes are the same if not.
    in_registers!(S, size_of::<[T; N]>(), kept_in::<T, N>(&lanes)).unwrap_or(lanes)
}

#[inline(always)]
fn kept_in<R: Register, T: Lane, const N: usize>(lanes: &[T; N]) -> Option<[T; N]> {
    build!(R, 'at: |at| Some(load::<R, T, N>(lanes, at).kept()))
}

/// The same lanes, to store. On wasm, LLVM would store some vectors lane by lane. Elsewhere it doesn't, and wouldn't unroll
/// a loop that has the `asm!` of `kept`.
#[inline(always)]
pub fn whole<S: Set, T: Lane, const N: usize>(set: S, lanes: [T; N]) -> [T; N] {
    if cfg!(target_family = "wasm") {
        return kept(set, lanes);
    }
    lanes
}

/// A bit for each lane, with the first one lowest.
#[inline(always)]
pub fn bitmask<S: Set, T: Lane, const N: usize>(
    _: S,
    lanes: [T; N],
    is_set: impl Fn(T) -> bool,
) -> u64 {
    in_registers!(S, size_of::<[T; N]>(), bits_in::<T, N>(&lanes)).unwrap_or_else(|| {
        let mut bits = 0;
        for (lane, it) in lanes.into_iter().enumerate() {
            bits |= (is_set(it) as u64) << lane;
        }
        bits
    })
}

#[inline(always)]
fn bits_in<R: Register, T: Lane, const N: usize>(lanes: &[T; N]) -> Option<u64> {
    let (size, mut bits, mut at) = (size_of::<[T; N]>(), 0, 0);
    // NEON needs seven instructions for it. In a general register, a multiplication moves the top bits of eight bytes
    // next to each other.
    if cfg!(all(target_arch = "aarch64", target_endian = "little"))
        && R::EXISTS
        && size_of::<T>() == 1
        && N <= 8
    {
        const {
            assert!(!cfg!(all(target_arch = "aarch64", target_endian = "little")) || R::BYTES == 16)
        };
        let mut bytes = [0; 16];
        // SAFETY: it is as large as this register.
        unsafe { load::<R, T, N>(lanes, 0).store(bytes.as_mut_ptr()) };
        let half = u128::from_le_bytes(bytes) as u64;
        return Some((half & 0x8080_8080_8080_8080).wrapping_mul(0x0002_0408_1020_4081) >> 56);
    }
    while at < size {
        bits |= R::top_bits(T::KIND, load(lanes, at))? << (at / size_of::<T>());
        at += R::BYTES;
    }
    Some(bits)
}

// ---- Two sets in one build

/// Which of both a call takes.
#[cfg(all(
    target_arch = "x86_64",
    target_feature = "sse2",
    not(all(target_feature = "avx2", target_feature = "fma")),
    not(mir2rs_scalar)
))]
pub mod choice {
    use core::sync::atomic::{AtomicU8, Ordering::Relaxed};

    pub(crate) const UNKNOWN: u8 = 0;
    pub(crate) const BUILD: u8 = 1;
    const AVX2: u8 = 2;

    /// Only the initial state is UNKNOWN. The choice publishes no other data.
    static CHOSEN: AtomicU8 = AtomicU8::new(UNKNOWN);

    /// Whether to run the copies for AVX2 and FMA, which need both. One load, but for the first call.
    #[inline(always)]
    pub fn has_avx2() -> bool {
        match CHOSEN.load(Relaxed) {
            UNKNOWN => look(),
            it => it == AVX2,
        }
    }

    fn detect() -> bool {
        // It also asks whether the system keeps the wide registers of each thread.
        std::is_x86_feature_detected!("avx2") && std::is_x86_feature_detected!("fma")
    }

    #[cold]
    #[inline(never)]
    fn look() -> bool {
        install(&CHOSEN, detect())
    }

    pub(crate) fn install(chosen: &AtomicU8, has_both: bool) -> bool {
        // Another thread may have forced BUILD since we read UNKNOWN.
        let detected = if has_both { AVX2 } else { BUILD };
        match chosen.compare_exchange(UNKNOWN, detected, Relaxed, Relaxed) {
            Ok(_) => has_both,
            Err(current) => current == AVX2,
        }
    }

    #[cfg(any(test, mir2rs_test_sets))]
    pub(crate) fn set_allowed(chosen: &AtomicU8, is_allowed: bool) {
        let use_avx2 = is_allowed && detect();
        chosen.store(if use_avx2 { AVX2 } else { BUILD }, Relaxed);
    }

    #[cfg(any(test, mir2rs_test_sets))]
    pub fn allow(is_allowed: bool) -> bool {
        set_allowed(&CHOSEN, is_allowed);
        has_avx2()
    }
}

/// Has this crate run only the build's own set, or again what the CPU has, for the tests to run both. Says whether it runs
/// the copies for AVX2.
#[cfg(any(test, mir2rs_test_sets))]
pub fn allow_avx2(is_allowed: bool) -> bool {
    #[cfg(all(
        target_arch = "x86_64",
        target_feature = "sse2",
        not(all(target_feature = "avx2", target_feature = "fma")),
        not(mir2rs_scalar)
    ))]
    return choice::allow(is_allowed);
    #[cfg(not(all(
        target_arch = "x86_64",
        target_feature = "sse2",
        not(all(target_feature = "avx2", target_feature = "fma")),
        not(mir2rs_scalar)
    )))]
    {
        // There is nothing to pick from.
        let _ = is_allowed;
        false
    }
}
