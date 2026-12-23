// Written by mir2rs. Don't edit it.
#![allow(clippy::all, dead_code, non_camel_case_types, non_snake_case, non_upper_case_globals, unsafe_op_in_unsafe_fn)]
#![allow(mismatched_lifetime_syntaxes, unreachable_code, unused_assignments, unused_braces, unused_comparisons, unused_imports, unused_labels, unused_mut, unused_parens, unused_unsafe, unused_variables)]
#![allow(clippy::undocumented_unsafe_blocks)]

use crate::rt;

#[cfg(not(all(target_endian = "little", any(target_pointer_width = "64", target_arch = "wasm32", target_arch = "arm"))))]
compile_error!("mir2rs translates for little-endian targets with 64 bits, and for wasm32 and arm");

const _: () = { rt::check_layout::<u64>(8, 8); rt::check_layout::<f64>(8, 8); };

/// `core::time::Duration`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T1_Duration {
    pub f0: u64,
    pub f1: u32,
}
const _: () = { rt::check_layout::<T1_Duration>(16, 8); assert!(core::mem::offset_of!(T1_Duration, f0) == 0); assert!(core::mem::offset_of!(T1_Duration, f1) == 8); };

/// `facade::Time`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T0_Time {
    pub f0: T1_Duration,
}
const _: () = { rt::check_layout::<T0_Time>(16, 8); assert!(core::mem::offset_of!(T0_Time, f0) == 0); };

/// `kio::clock::Instant`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T4_Instant {
    pub f0: u64,
}
const _: () = { rt::check_layout::<T4_Instant>(8, 8); assert!(core::mem::offset_of!(T4_Instant, f0) == 0); };

/// `core::num::nonzero::InnerU16`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T7_InnerU16 {
    pub f0: u16,
}
const _: () = { rt::check_layout::<T7_InnerU16>(2, 2); assert!(core::mem::offset_of!(T7_InnerU16, f0) == 0); };

/// `core::num::nonzero::NonZero<u16, impl core::num::nonzero::impl-Integer-for-u16>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T6_NonZero {
    pub f0: T7_InnerU16,
}
const _: () = { rt::check_layout::<T6_NonZero>(2, 2); assert!(core::mem::offset_of!(T6_NonZero, f0) == 0); };

/// `core::option::Option<core::num::nonzero::NonZero<u16, impl core::num::nonzero::impl-Integer-for-u16>>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T5_Option(rt::Blob<{ 2 }, { 1 }, false>);
const _: () = { rt::check_layout::<T5_Option>(2, 2); };

impl T5_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 2, 0, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T6_NonZero) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T5_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 2, is_aligned) { 0 => 0, _ => 1 }
    }
}

/// `kongest::rate::Packet`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T3_Packet {
    pub f0: u64,
    pub f1: T4_Instant,
    pub f2: T4_Instant,
    pub f3: u64,
    pub f4: u32,
    pub f5: bool,
    pub f6: T5_Option,
}
const _: () = { rt::check_layout::<T3_Packet>(40, 8); assert!(core::mem::offset_of!(T3_Packet, f0) == 0); assert!(core::mem::offset_of!(T3_Packet, f1) == 8); assert!(core::mem::offset_of!(T3_Packet, f2) == 16); assert!(core::mem::offset_of!(T3_Packet, f3) == 24); assert!(core::mem::offset_of!(T3_Packet, f4) == 32); assert!(core::mem::offset_of!(T3_Packet, f5) == 36); assert!(core::mem::offset_of!(T3_Packet, f6) == 38); };

/// `facade::Packet`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T2_Packet {
    pub f0: T3_Packet,
}
const _: () = { rt::check_layout::<T2_Packet>(40, 8); assert!(core::mem::offset_of!(T2_Packet, f0) == 0); };

/// `core::option::Option<kio::clock::Instant>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T10_Option(rt::Blob<{ 8 }, { 2 }, false>);
const _: () = { rt::check_layout::<T10_Option>(16, 8); };

impl T10_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 8, 0, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T4_Instant) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 1, true);
        it
    }

}

impl rt::Enum for T10_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 8, false) { 0 => 0, 1 => 1, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } }
    }
}

/// `kongest::rate::Delivery`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T9_Delivery {
    pub f0: u64,
    pub f1: T10_Option,
    pub f2: T10_Option,
    pub f3: u64,
    pub f4: u64,
}
const _: () = { rt::check_layout::<T9_Delivery>(56, 8); assert!(core::mem::offset_of!(T9_Delivery, f0) == 0); assert!(core::mem::offset_of!(T9_Delivery, f1) == 8); assert!(core::mem::offset_of!(T9_Delivery, f2) == 24); assert!(core::mem::offset_of!(T9_Delivery, f3) == 40); assert!(core::mem::offset_of!(T9_Delivery, f4) == 48); };

/// `facade::Delivery`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T8_Delivery {
    pub f0: T9_Delivery,
}
const _: () = { rt::check_layout::<T8_Delivery>(56, 8); assert!(core::mem::offset_of!(T8_Delivery, f0) == 0); };

/// `core::option::Option<u64>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T11_Option(rt::Blob<{ 8 }, { 2 }, false>);
const _: () = { rt::check_layout::<T11_Option>(16, 8); };

impl T11_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 8, 0, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: u64) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 1, true);
        it
    }

}

impl rt::Enum for T11_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 8, false) { 0 => 0, 1 => 1, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } }
    }
}

/// `alloc::vec::Header<kongest::Lost>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T14_Header {
    pub f0: *mut u8,
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T14_Header>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T14_Header, f0) == 0); assert!(core::mem::offset_of!(T14_Header, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T14_Header, f2) == rt::pick(8, 16)); };

/// `alloc::alloc::Global`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T15_Global {
}
const _: () = { rt::check_layout::<T15_Global>(0, 1); };

/// `alloc::vec::Vec<kongest::Lost, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T13_Vec {
    pub f0: T14_Header,
    pub f1: T15_Global,
}
const _: () = { rt::check_layout::<T13_Vec>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T13_Vec, f0) == 0); assert!(core::mem::offset_of!(T13_Vec, f1) == rt::pick(12, 24)); };

/// `facade::Losses`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T12_Losses {
    pub f0: T13_Vec,
}
const _: () = { rt::check_layout::<T12_Losses>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T12_Losses, f0) == 0); };

/// `facade::Metrics`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T16_Metrics {
    pub f0: T11_Option,
    pub f1: T11_Option,
    pub f2: T11_Option,
    pub f3: T11_Option,
}
const _: () = { rt::check_layout::<T16_Metrics>(64, 8); assert!(core::mem::offset_of!(T16_Metrics, f0) == 0); assert!(core::mem::offset_of!(T16_Metrics, f1) == 16); assert!(core::mem::offset_of!(T16_Metrics, f2) == 32); assert!(core::mem::offset_of!(T16_Metrics, f3) == 48); };

/// `kongest::Init`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T18_Init {
    pub f0: T4_Instant,
    pub f1: u16,
    pub f2: T1_Duration,
    pub f3: u64,
}
const _: () = { rt::check_layout::<T18_Init>(40, 8); assert!(core::mem::offset_of!(T18_Init, f0) == 0); assert!(core::mem::offset_of!(T18_Init, f1) == 8); assert!(core::mem::offset_of!(T18_Init, f2) == 16); assert!(core::mem::offset_of!(T18_Init, f3) == 32); };

/// `facade::Path`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T17_Path {
    pub f0: T18_Init,
}
const _: () = { rt::check_layout::<T17_Path>(40, 8); assert!(core::mem::offset_of!(T17_Path, f0) == 0); };

/// `kongest::pacer::WindowInputs`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T23_WindowInputs {
    pub f0: u64,
    pub f1: u16,
}
const _: () = { rt::check_layout::<T23_WindowInputs>(16, 8); assert!(core::mem::offset_of!(T23_WindowInputs, f0) == 0); assert!(core::mem::offset_of!(T23_WindowInputs, f1) == 8); };

/// `core::option::Option<kongest::pacer::WindowInputs>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T22_Option(rt::Blob<{ 8 }, { 3 }, false>);
const _: () = { rt::check_layout::<T22_Option>(24, 8); };

impl T22_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 8, 0, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T23_WindowInputs) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 1, true);
        it
    }

}

impl rt::Enum for T22_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 8, false) { 0 => 0, 1 => 1, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } }
    }
}

/// `kongest::pacer::Speed`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T26_Speed {
    pub a0: [rt::Aligned16<()>; 0],
    pub f0: u128,
    pub a1: [rt::Aligned16<()>; 0],
    pub f1: u128,
}
const _: () = { rt::check_layout::<T26_Speed>(32, 16); assert!(core::mem::offset_of!(T26_Speed, f0) == 0); assert!(core::mem::offset_of!(T26_Speed, f1) == 16); };

/// `core::option::Option<kongest::pacer::Speed>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T25_Option(rt::Blob<{ 16 }, { 3 }, false>);
const _: () = { rt::check_layout::<T25_Option>(48, 16); };

impl T25_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 8, 0, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T26_Speed) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 16, f0); rt::put_tag(start, 0, 8, 1, true);
        it
    }

}

impl rt::Enum for T25_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 8, false) { 0 => 0, 1 => 1, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } }
    }
}

/// `kongest::pacer::Refill`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T24_Refill {
    pub f0: T4_Instant,
    pub f1: T25_Option,
    pub f2: u64,
}
const _: () = { rt::check_layout::<T24_Refill>(80, 16); assert!(core::mem::offset_of!(T24_Refill, f0) == 0); assert!(core::mem::offset_of!(T24_Refill, f1) == 16); assert!(core::mem::offset_of!(T24_Refill, f2) == 64); };

/// `kongest::pacer::Pacer`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T21_Pacer {
    pub f0: u64,
    pub f1: T22_Option,
    pub f2: u64,
    pub f3: u64,
    pub f4: T24_Refill,
}
const _: () = { rt::check_layout::<T21_Pacer>(128, 16); assert!(core::mem::offset_of!(T21_Pacer, f0) == 0); assert!(core::mem::offset_of!(T21_Pacer, f1) == 8); assert!(core::mem::offset_of!(T21_Pacer, f2) == 32); assert!(core::mem::offset_of!(T21_Pacer, f3) == 40); assert!(core::mem::offset_of!(T21_Pacer, f4) == 48); };

/// `kongest::float::Gain`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T27_Gain {
    pub f0: f64,
}
const _: () = { rt::check_layout::<T27_Gain>(8, 8); assert!(core::mem::offset_of!(T27_Gain, f0) == 0); };

/// `rand_pcg::Pcg32`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T28_Pcg32 {
    pub f0: u64,
    pub f1: u64,
}
const _: () = { rt::check_layout::<T28_Pcg32>(16, 8); assert!(core::mem::offset_of!(T28_Pcg32, f0) == 0); assert!(core::mem::offset_of!(T28_Pcg32, f1) == 8); };

/// `kongest::bbr3::ProbeBwSubstate`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T30_ProbeBwSubstate(rt::Blob<{ 1 }, { 1 }, false>);
const _: () = { rt::check_layout::<T30_ProbeBwSubstate>(1, 1); };

impl T30_ProbeBwSubstate {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 0, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 1, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v2() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 2, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v3() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 3, true);
        it
    }

}

impl rt::Enum for T30_ProbeBwSubstate {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 1, is_aligned) { 0 => 0, 1 => 1, 2 => 2, 3 => 3, _ => rt::unreachable() }
    }
}

/// `kongest::bbr3::BbrState`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T29_BbrState(rt::Blob<{ 1 }, { 1 }, false>);
const _: () = { rt::check_layout::<T29_BbrState>(1, 1); };

impl T29_BbrState {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 4, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 5, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v2(f0: T30_ProbeBwSubstate) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

    #[inline(always)]
    pub const unsafe fn v3() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 7, true);
        it
    }

}

impl rt::Enum for T29_BbrState {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 1, is_aligned) { 4 => 0, 5 => 1, 7 => 3, _ => 2 }
    }
}

/// `core::option::Option<kongest::bbr3::BbrState>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T31_Option(rt::Blob<{ 1 }, { 1 }, false>);
const _: () = { rt::check_layout::<T31_Option>(1, 1); };

impl T31_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 255, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T29_BbrState) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T31_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 1, is_aligned) { 255 => 0, _ => 1 }
    }
}

/// `kongest::float::Bandwidth`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T32_Bandwidth {
    pub f0: f64,
}
const _: () = { rt::check_layout::<T32_Bandwidth>(8, 8); assert!(core::mem::offset_of!(T32_Bandwidth, f0) == 0); };

/// `kongest::float::Cap`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T33_Cap {
    pub f0: f64,
}
const _: () = { rt::check_layout::<T33_Cap>(8, 8); assert!(core::mem::offset_of!(T33_Cap, f0) == 0); };

/// `kongest::bbr3::CycleMax`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T34_CycleMax {
    pub f0: [T32_Bandwidth; 2],
    pub f1: u64,
}
const _: () = { rt::check_layout::<T34_CycleMax>(24, 8); assert!(core::mem::offset_of!(T34_CycleMax, f0) == 0); assert!(core::mem::offset_of!(T34_CycleMax, f1) == 16); };

/// `kongest::bbr3::max_filter::MaxSample`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T36_MaxSample {
    pub f0: u64,
    pub f1: T11_Option,
}
const _: () = { rt::check_layout::<T36_MaxSample>(24, 8); assert!(core::mem::offset_of!(T36_MaxSample, f0) == 0); assert!(core::mem::offset_of!(T36_MaxSample, f1) == 8); };

/// `kongest::bbr3::max_filter::MaxFilter`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T35_MaxFilter {
    pub f0: u64,
    pub f1: [T36_MaxSample; 3],
}
const _: () = { rt::check_layout::<T35_MaxFilter>(80, 8); assert!(core::mem::offset_of!(T35_MaxFilter, f0) == 0); assert!(core::mem::offset_of!(T35_MaxFilter, f1) == 8); };

/// `core::option::Option<core::time::Duration>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T37_Option(rt::Blob<{ 8 }, { 3 }, false>);
const _: () = { rt::check_layout::<T37_Option>(24, 8); };

impl T37_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 8, 0, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T1_Duration) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 1, true);
        it
    }

}

impl rt::Enum for T37_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 8, false) { 0 => 0, 1 => 1, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } }
    }
}

/// `kongest::rate::Sample`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T39_Sample {
    pub f0: T32_Bandwidth,
    pub f2: u64,
    pub f3: u64,
    pub f4: T1_Duration,
    pub f5: u64,
    pub f6: u64,
    pub f1: bool,
}
const _: () = { rt::check_layout::<T39_Sample>(64, 8); assert!(core::mem::offset_of!(T39_Sample, f0) == 0); assert!(core::mem::offset_of!(T39_Sample, f2) == 8); assert!(core::mem::offset_of!(T39_Sample, f3) == 16); assert!(core::mem::offset_of!(T39_Sample, f4) == 24); assert!(core::mem::offset_of!(T39_Sample, f5) == 40); assert!(core::mem::offset_of!(T39_Sample, f6) == 48); assert!(core::mem::offset_of!(T39_Sample, f1) == 56); };

/// `core::option::Option<kongest::rate::Sample>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T38_Option(rt::Blob<{ 8 }, { 8 }, false>);
const _: () = { rt::check_layout::<T38_Option>(64, 8); };

impl T38_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 56, 1, 2, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T39_Sample) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T38_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 56, 1, is_aligned) { 2 => 0, _ => 1 }
    }
}

/// `kongest::Acked`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T42_Acked {
    pub f0: T4_Instant,
    pub f1: u16,
    pub f2: T3_Packet,
    pub f3: T37_Option,
}
const _: () = { rt::check_layout::<T42_Acked>(80, 8); assert!(core::mem::offset_of!(T42_Acked, f0) == 0); assert!(core::mem::offset_of!(T42_Acked, f1) == 8); assert!(core::mem::offset_of!(T42_Acked, f2) == 16); assert!(core::mem::offset_of!(T42_Acked, f3) == 56); };

/// `core::option::Option<kongest::Acked>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T41_Option(rt::Blob<{ 8 }, { 10 }, false>);
const _: () = { rt::check_layout::<T41_Option>(80, 8); };

impl T41_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 56, 8, 2, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T42_Acked) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T41_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 56, 8, false) { 2 => 0, _ => 1 } } else { match rt::tag(start, 56, 8, is_aligned) { 2 => 0, _ => 1 } }
    }
}

/// `kongest::bbr3::Newly`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T40_Newly {
    pub f0: u64,
    pub f1: T10_Option,
    pub f2: T41_Option,
}
const _: () = { rt::check_layout::<T40_Newly>(104, 8); assert!(core::mem::offset_of!(T40_Newly, f0) == 0); assert!(core::mem::offset_of!(T40_Newly, f1) == 8); assert!(core::mem::offset_of!(T40_Newly, f2) == 24); };

/// `kongest::bbr3::LossMarks`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T44_LossMarks {
    pub f0: T4_Instant,
    pub f1: bool,
    pub f2: bool,
}
const _: () = { rt::check_layout::<T44_LossMarks>(16, 8); assert!(core::mem::offset_of!(T44_LossMarks, f0) == 0); assert!(core::mem::offset_of!(T44_LossMarks, f1) == 8); assert!(core::mem::offset_of!(T44_LossMarks, f2) == 9); };

/// `core::option::Option<kongest::bbr3::LossMarks>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T43_Option(rt::Blob<{ 8 }, { 2 }, false>);
const _: () = { rt::check_layout::<T43_Option>(16, 8); };

impl T43_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 9, 1, 2, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T44_LossMarks) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T43_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 9, 1, is_aligned) { 2 => 0, _ => 1 }
    }
}

/// `kongest::bbr3::delay::Group`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T48_Group {
    pub f0: T4_Instant,
    pub f1: T4_Instant,
    pub f2: T1_Duration,
    pub f3: T1_Duration,
    pub f4: T4_Instant,
}
const _: () = { rt::check_layout::<T48_Group>(56, 8); assert!(core::mem::offset_of!(T48_Group, f0) == 0); assert!(core::mem::offset_of!(T48_Group, f1) == 8); assert!(core::mem::offset_of!(T48_Group, f2) == 16); assert!(core::mem::offset_of!(T48_Group, f3) == 32); assert!(core::mem::offset_of!(T48_Group, f4) == 48); };

/// `core::option::Option<kongest::bbr3::delay::Group>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T47_Option(rt::Blob<{ 8 }, { 8 }, false>);
const _: () = { rt::check_layout::<T47_Option>(64, 8); };

impl T47_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 8, 0, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T48_Group) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 1, true);
        it
    }

}

impl rt::Enum for T47_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 8, false) { 0 => 0, 1 => 1, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } }
    }
}

/// `kongest::bbr3::delay::Millis`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T50_Millis {
    pub f0: f64,
}
const _: () = { rt::check_layout::<T50_Millis>(8, 8); assert!(core::mem::offset_of!(T50_Millis, f0) == 0); };

/// `core::option::Option<kongest::bbr3::delay::Millis>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T49_Option(rt::Blob<{ 8 }, { 2 }, false>);
const _: () = { rt::check_layout::<T49_Option>(16, 8); };

impl T49_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 8, 0, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T50_Millis) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 1, true);
        it
    }

}

impl rt::Enum for T49_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 8, false) { 0 => 0, 1 => 1, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } }
    }
}

/// `kongest::bbr3::delay::Drift`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T51_Drift {
    pub f0: f64,
}
const _: () = { rt::check_layout::<T51_Drift>(8, 8); assert!(core::mem::offset_of!(T51_Drift, f0) == 0); };

/// `alloc::vec::block::Slots<kongest::bbr3::delay::Point>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T53_Slots {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T53_Slots>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T53_Slots, f0) == 0); assert!(core::mem::offset_of!(T53_Slots, f1) == rt::pick(4, 8)); };

/// `std::collections::vec_deque::VecDeque<kongest::bbr3::delay::Point>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T52_VecDeque {
    pub f0: T53_Slots,
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T52_VecDeque>(rt::pick(16, 32), rt::pick(4, 8)); assert!(core::mem::offset_of!(T52_VecDeque, f0) == 0); assert!(core::mem::offset_of!(T52_VecDeque, f1) == rt::pick(8, 16)); assert!(core::mem::offset_of!(T52_VecDeque, f2) == rt::pick(12, 24)); };

/// `core::option::Option<kongest::bbr3::delay::Drift>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T54_Option(rt::Blob<{ 8 }, { 2 }, false>);
const _: () = { rt::check_layout::<T54_Option>(16, 8); };

impl T54_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 8, 0, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T51_Drift) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 1, true);
        it
    }

}

impl rt::Enum for T54_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 8, false) { 0 => 0, 1 => 1, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } }
    }
}

/// `kongest::bbr3::delay::Usage`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T55_Usage(rt::Blob<{ 1 }, { 1 }, false>);
const _: () = { rt::check_layout::<T55_Usage>(1, 1); };

impl T55_Usage {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 0, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 1, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v2() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 2, true);
        it
    }

}

impl rt::Enum for T55_Usage {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 1, is_aligned) { 0 => 0, 1 => 1, 2 => 2, _ => rt::unreachable() }
    }
}

/// `alloc::vec::Header<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T57_Header {
    pub f0: *mut u8,
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T57_Header>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T57_Header, f0) == 0); assert!(core::mem::offset_of!(T57_Header, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T57_Header, f2) == rt::pick(8, 16)); };

/// `alloc::vec::Vec<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T56_Vec {
    pub f0: T57_Header,
    pub f1: T15_Global,
}
const _: () = { rt::check_layout::<T56_Vec>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T56_Vec, f0) == 0); assert!(core::mem::offset_of!(T56_Vec, f1) == rt::pick(12, 24)); };

/// `kongest::bbr3::delay::Detector`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T46_Detector {
    pub f0: T47_Option,
    pub f1: T47_Option,
    pub f4: T49_Option,
    pub f7: T52_VecDeque,
    pub f9: T54_Option,
    pub f12: T49_Option,
    pub f15: T56_Vec,
    pub f5: T51_Drift,
    pub f6: T51_Drift,
    pub f8: f64,
    pub f11: f64,
    pub f2: u32,
    pub f3: u32,
    pub f10: u32,
    pub f13: T55_Usage,
    pub f14: bool,
}
const _: () = { rt::check_layout::<T46_Detector>(rt::pick(256, 280), 8); assert!(core::mem::offset_of!(T46_Detector, f0) == 0); assert!(core::mem::offset_of!(T46_Detector, f1) == 64); assert!(core::mem::offset_of!(T46_Detector, f4) == 128); assert!(core::mem::offset_of!(T46_Detector, f7) == 144); assert!(core::mem::offset_of!(T46_Detector, f9) == rt::pick(160, 176)); assert!(core::mem::offset_of!(T46_Detector, f12) == rt::pick(176, 192)); assert!(core::mem::offset_of!(T46_Detector, f15) == rt::pick(192, 208)); assert!(core::mem::offset_of!(T46_Detector, f5) == rt::pick(208, 232)); assert!(core::mem::offset_of!(T46_Detector, f6) == rt::pick(216, 240)); assert!(core::mem::offset_of!(T46_Detector, f8) == rt::pick(224, 248)); assert!(core::mem::offset_of!(T46_Detector, f11) == rt::pick(232, 256)); assert!(core::mem::offset_of!(T46_Detector, f2) == rt::pick(240, 264)); assert!(core::mem::offset_of!(T46_Detector, f3) == rt::pick(244, 268)); assert!(core::mem::offset_of!(T46_Detector, f10) == rt::pick(248, 272)); assert!(core::mem::offset_of!(T46_Detector, f13) == rt::pick(252, 276)); assert!(core::mem::offset_of!(T46_Detector, f14) == rt::pick(253, 277)); };

/// `core::option::Option<kongest::bbr3::delay::Detector>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T45_Option(rt::Blob<{ 8 }, { rt::pick(32, 35) }, true>);
const _: () = { rt::check_layout::<T45_Option>(rt::pick(256, 280), 8); };

impl T45_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 8, 2, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T46_Detector) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T45_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 8, false) { 2 => 0, _ => 1 } } else { match rt::tag(start, 0, 8, is_aligned) { 2 => 0, _ => 1 } }
    }
}

/// `kongest::bbr3::StepDownPhase`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T60_StepDownPhase(rt::Blob<{ 8 }, { 4 }, false>);
const _: () = { rt::check_layout::<T60_StepDownPhase>(32, 8); };

impl T60_StepDownPhase {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 8, 0, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T1_Duration, f1: T33_Cap) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 16, f0); rt::put(start, 8, f1); rt::put_tag(start, 0, 8, 1, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v2(f0: T1_Duration, f1: T33_Cap) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 16, f0); rt::put(start, 8, f1); rt::put_tag(start, 0, 8, 2, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v3() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 8, 3, true);
        it
    }

}

impl rt::Enum for T60_StepDownPhase {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 8, false) { 0 => 0, 1 => 1, 2 => 2, 3 => 3, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, 1 => 1, 2 => 2, 3 => 3, _ => rt::unreachable() } }
    }
}

/// `generated_5515cc7a453fbe40<kio::clock::Instant, core::time::Duration>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T63_generated_5515cc7a453fbe40 {
    pub f0: T4_Instant,
    pub f1: T1_Duration,
}
const _: () = { rt::check_layout::<T63_generated_5515cc7a453fbe40>(24, 8); assert!(core::mem::offset_of!(T63_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T63_generated_5515cc7a453fbe40, f1) == 8); };

/// `core::option::Option<generated_5515cc7a453fbe40<kio::clock::Instant, core::time::Duration>>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T62_Option(rt::Blob<{ 8 }, { 4 }, false>);
const _: () = { rt::check_layout::<T62_Option>(32, 8); };

impl T62_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 8, 0, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T63_generated_5515cc7a453fbe40) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 1, true);
        it
    }

}

impl rt::Enum for T62_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 8, false) { 0 => 0, 1 => 1, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } }
    }
}

/// `kongest::bbr3::StepDownRound`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T61_StepDownRound {
    pub f0: T37_Option,
    pub f1: T32_Bandwidth,
    pub f2: bool,
    pub f3: bool,
    pub f4: bool,
    pub f5: T62_Option,
}
const _: () = { rt::check_layout::<T61_StepDownRound>(72, 8); assert!(core::mem::offset_of!(T61_StepDownRound, f0) == 0); assert!(core::mem::offset_of!(T61_StepDownRound, f1) == 24); assert!(core::mem::offset_of!(T61_StepDownRound, f2) == 32); assert!(core::mem::offset_of!(T61_StepDownRound, f3) == 33); assert!(core::mem::offset_of!(T61_StepDownRound, f4) == 34); assert!(core::mem::offset_of!(T61_StepDownRound, f5) == 40); };

/// `kongest::bbr3::RttStepDown`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T59_RttStepDown {
    pub f0: T60_StepDownPhase,
    pub f1: T61_StepDownRound,
}
const _: () = { rt::check_layout::<T59_RttStepDown>(104, 8); assert!(core::mem::offset_of!(T59_RttStepDown, f0) == 0); assert!(core::mem::offset_of!(T59_RttStepDown, f1) == 32); };

/// `core::option::Option<kongest::bbr3::RttStepDown>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T58_Option(rt::Blob<{ 8 }, { 13 }, false>);
const _: () = { rt::check_layout::<T58_Option>(104, 8); };

impl T58_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 32, 8, 2, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T59_RttStepDown) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T58_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 32, 8, false) { 2 => 0, _ => 1 } } else { match rt::tag(start, 32, 8, is_aligned) { 2 => 0, _ => 1 } }
    }
}

/// `kongest::bbr3::Bbr3`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T20_Bbr3 {
    pub f8: T21_Pacer,
    pub f19: T28_Pcg32,
    pub f23: T31_Option,
    pub f46: T10_Option,
    pub f47: T10_Option,
    pub f49: T35_MaxFilter,
    pub f56: T10_Option,
    pub f63: T37_Option,
    pub f64: T37_Option,
    pub f65: T38_Option,
    pub f66: T38_Option,
    pub f67: T40_Newly,
    pub f71: T10_Option,
    pub f75: T10_Option,
    pub f83: T43_Option,
    pub f87: T10_Option,
    pub f92: T10_Option,
    pub f99: T45_Option,
    pub f102: T58_Option,
    pub f33: T1_Duration,
    pub f58: T1_Duration,
    pub f59: T1_Duration,
    pub f60: T1_Duration,
    pub f69: T1_Duration,
    pub f98: T1_Duration,
    pub f0: u64,
    pub f1: u64,
    pub f2: u64,
    pub f3: u64,
    pub f6: u64,
    pub f7: f64,
    pub f9: u64,
    pub f10: T27_Gain,
    pub f11: T27_Gain,
    pub f12: T27_Gain,
    pub f13: T27_Gain,
    pub f14: T27_Gain,
    pub f15: T27_Gain,
    pub f16: T27_Gain,
    pub f17: T27_Gain,
    pub f18: T27_Gain,
    pub f20: T27_Gain,
    pub f21: T27_Gain,
    pub f24: u64,
    pub f26: u64,
    pub f28: u64,
    pub f29: T32_Bandwidth,
    pub f30: T33_Cap,
    pub f31: T33_Cap,
    pub f32: T32_Bandwidth,
    pub f34: u64,
    pub f35: u64,
    pub f36: u64,
    pub f37: u64,
    pub f38: u64,
    pub f39: u64,
    pub f40: u64,
    pub f41: u64,
    pub f42: T32_Bandwidth,
    pub f43: u64,
    pub f44: T34_CycleMax,
    pub f45: T34_CycleMax,
    pub f48: u64,
    pub f53: T32_Bandwidth,
    pub f54: u64,
    pub f55: u64,
    pub f61: u64,
    pub f68: u64,
    pub f73: u64,
    pub f74: u64,
    pub f82: u64,
    pub f86: u64,
    pub f88: u64,
    pub f91: u64,
    pub f94: u64,
    pub f96: u64,
    pub f97: u64,
    pub f100: T33_Cap,
    pub f101: u64,
    pub f72: u32,
    pub f22: T29_BbrState,
    pub f4: bool,
    pub f5: bool,
    pub f25: bool,
    pub f27: bool,
    pub f50: bool,
    pub f51: bool,
    pub f52: bool,
    pub f57: bool,
    pub f62: bool,
    pub f70: bool,
    pub f76: bool,
    pub f77: bool,
    pub f78: bool,
    pub f79: bool,
    pub f80: bool,
    pub f81: bool,
    pub f84: bool,
    pub f85: bool,
    pub f89: bool,
    pub f90: bool,
    pub f93: bool,
    pub f95: bool,
}
const _: () = { rt::check_layout::<T20_Bbr3>(rt::pick(1600, 1616), 16); assert!(core::mem::offset_of!(T20_Bbr3, f8) == 0); assert!(core::mem::offset_of!(T20_Bbr3, f19) == 128); assert!(core::mem::offset_of!(T20_Bbr3, f23) == 144); assert!(core::mem::offset_of!(T20_Bbr3, f46) == 152); assert!(core::mem::offset_of!(T20_Bbr3, f47) == 168); assert!(core::mem::offset_of!(T20_Bbr3, f49) == 184); assert!(core::mem::offset_of!(T20_Bbr3, f56) == 264); assert!(core::mem::offset_of!(T20_Bbr3, f63) == 280); assert!(core::mem::offset_of!(T20_Bbr3, f64) == 304); assert!(core::mem::offset_of!(T20_Bbr3, f65) == 328); assert!(core::mem::offset_of!(T20_Bbr3, f66) == 392); assert!(core::mem::offset_of!(T20_Bbr3, f67) == 456); assert!(core::mem::offset_of!(T20_Bbr3, f71) == 560); assert!(core::mem::offset_of!(T20_Bbr3, f75) == 576); assert!(core::mem::offset_of!(T20_Bbr3, f83) == 592); assert!(core::mem::offset_of!(T20_Bbr3, f87) == 608); assert!(core::mem::offset_of!(T20_Bbr3, f92) == 624); assert!(core::mem::offset_of!(T20_Bbr3, f99) == 640); assert!(core::mem::offset_of!(T20_Bbr3, f102) == rt::pick(896, 920)); assert!(core::mem::offset_of!(T20_Bbr3, f33) == rt::pick(1000, 1024)); assert!(core::mem::offset_of!(T20_Bbr3, f58) == rt::pick(1016, 1040)); assert!(core::mem::offset_of!(T20_Bbr3, f59) == rt::pick(1032, 1056)); assert!(core::mem::offset_of!(T20_Bbr3, f60) == rt::pick(1048, 1072)); assert!(core::mem::offset_of!(T20_Bbr3, f69) == rt::pick(1064, 1088)); assert!(core::mem::offset_of!(T20_Bbr3, f98) == rt::pick(1080, 1104)); assert!(core::mem::offset_of!(T20_Bbr3, f0) == rt::pick(1096, 1120)); assert!(core::mem::offset_of!(T20_Bbr3, f1) == rt::pick(1104, 1128)); assert!(core::mem::offset_of!(T20_Bbr3, f2) == rt::pick(1112, 1136)); assert!(core::mem::offset_of!(T20_Bbr3, f3) == rt::pick(1120, 1144)); assert!(core::mem::offset_of!(T20_Bbr3, f6) == rt::pick(1128, 1152)); assert!(core::mem::offset_of!(T20_Bbr3, f7) == rt::pick(1136, 1160)); assert!(core::mem::offset_of!(T20_Bbr3, f9) == rt::pick(1144, 1168)); assert!(core::mem::offset_of!(T20_Bbr3, f10) == rt::pick(1152, 1176)); assert!(core::mem::offset_of!(T20_Bbr3, f11) == rt::pick(1160, 1184)); assert!(core::mem::offset_of!(T20_Bbr3, f12) == rt::pick(1168, 1192)); assert!(core::mem::offset_of!(T20_Bbr3, f13) == rt::pick(1176, 1200)); assert!(core::mem::offset_of!(T20_Bbr3, f14) == rt::pick(1184, 1208)); assert!(core::mem::offset_of!(T20_Bbr3, f15) == rt::pick(1192, 1216)); assert!(core::mem::offset_of!(T20_Bbr3, f16) == rt::pick(1200, 1224)); assert!(core::mem::offset_of!(T20_Bbr3, f17) == rt::pick(1208, 1232)); assert!(core::mem::offset_of!(T20_Bbr3, f18) == rt::pick(1216, 1240)); assert!(core::mem::offset_of!(T20_Bbr3, f20) == rt::pick(1224, 1248)); assert!(core::mem::offset_of!(T20_Bbr3, f21) == rt::pick(1232, 1256)); assert!(core::mem::offset_of!(T20_Bbr3, f24) == rt::pick(1240, 1264)); assert!(core::mem::offset_of!(T20_Bbr3, f26) == rt::pick(1248, 1272)); assert!(core::mem::offset_of!(T20_Bbr3, f28) == rt::pick(1256, 1280)); assert!(core::mem::offset_of!(T20_Bbr3, f29) == rt::pick(1264, 1288)); assert!(core::mem::offset_of!(T20_Bbr3, f30) == rt::pick(1272, 1296)); assert!(core::mem::offset_of!(T20_Bbr3, f31) == rt::pick(1280, 1304)); assert!(core::mem::offset_of!(T20_Bbr3, f32) == rt::pick(1288, 1312)); assert!(core::mem::offset_of!(T20_Bbr3, f34) == rt::pick(1296, 1320)); assert!(core::mem::offset_of!(T20_Bbr3, f35) == rt::pick(1304, 1328)); assert!(core::mem::offset_of!(T20_Bbr3, f36) == rt::pick(1312, 1336)); assert!(core::mem::offset_of!(T20_Bbr3, f37) == rt::pick(1320, 1344)); assert!(core::mem::offset_of!(T20_Bbr3, f38) == rt::pick(1328, 1352)); assert!(core::mem::offset_of!(T20_Bbr3, f39) == rt::pick(1336, 1360)); assert!(core::mem::offset_of!(T20_Bbr3, f40) == rt::pick(1344, 1368)); assert!(core::mem::offset_of!(T20_Bbr3, f41) == rt::pick(1352, 1376)); assert!(core::mem::offset_of!(T20_Bbr3, f42) == rt::pick(1360, 1384)); assert!(core::mem::offset_of!(T20_Bbr3, f43) == rt::pick(1368, 1392)); assert!(core::mem::offset_of!(T20_Bbr3, f44) == rt::pick(1376, 1400)); assert!(core::mem::offset_of!(T20_Bbr3, f45) == rt::pick(1400, 1424)); assert!(core::mem::offset_of!(T20_Bbr3, f48) == rt::pick(1424, 1448)); assert!(core::mem::offset_of!(T20_Bbr3, f53) == rt::pick(1432, 1456)); assert!(core::mem::offset_of!(T20_Bbr3, f54) == rt::pick(1440, 1464)); assert!(core::mem::offset_of!(T20_Bbr3, f55) == rt::pick(1448, 1472)); assert!(core::mem::offset_of!(T20_Bbr3, f61) == rt::pick(1456, 1480)); assert!(core::mem::offset_of!(T20_Bbr3, f68) == rt::pick(1464, 1488)); assert!(core::mem::offset_of!(T20_Bbr3, f73) == rt::pick(1472, 1496)); assert!(core::mem::offset_of!(T20_Bbr3, f74) == rt::pick(1480, 1504)); assert!(core::mem::offset_of!(T20_Bbr3, f82) == rt::pick(1488, 1512)); assert!(core::mem::offset_of!(T20_Bbr3, f86) == rt::pick(1496, 1520)); assert!(core::mem::offset_of!(T20_Bbr3, f88) == rt::pick(1504, 1528)); assert!(core::mem::offset_of!(T20_Bbr3, f91) == rt::pick(1512, 1536)); assert!(core::mem::offset_of!(T20_Bbr3, f94) == rt::pick(1520, 1544)); assert!(core::mem::offset_of!(T20_Bbr3, f96) == rt::pick(1528, 1552)); assert!(core::mem::offset_of!(T20_Bbr3, f97) == rt::pick(1536, 1560)); assert!(core::mem::offset_of!(T20_Bbr3, f100) == rt::pick(1544, 1568)); assert!(core::mem::offset_of!(T20_Bbr3, f101) == rt::pick(1552, 1576)); assert!(core::mem::offset_of!(T20_Bbr3, f72) == rt::pick(1560, 1584)); assert!(core::mem::offset_of!(T20_Bbr3, f22) == rt::pick(1564, 1588)); assert!(core::mem::offset_of!(T20_Bbr3, f4) == rt::pick(1565, 1589)); assert!(core::mem::offset_of!(T20_Bbr3, f5) == rt::pick(1566, 1590)); assert!(core::mem::offset_of!(T20_Bbr3, f25) == rt::pick(1567, 1591)); assert!(core::mem::offset_of!(T20_Bbr3, f27) == rt::pick(1568, 1592)); assert!(core::mem::offset_of!(T20_Bbr3, f50) == rt::pick(1569, 1593)); assert!(core::mem::offset_of!(T20_Bbr3, f51) == rt::pick(1570, 1594)); assert!(core::mem::offset_of!(T20_Bbr3, f52) == rt::pick(1571, 1595)); assert!(core::mem::offset_of!(T20_Bbr3, f57) == rt::pick(1572, 1596)); assert!(core::mem::offset_of!(T20_Bbr3, f62) == rt::pick(1573, 1597)); assert!(core::mem::offset_of!(T20_Bbr3, f70) == rt::pick(1574, 1598)); assert!(core::mem::offset_of!(T20_Bbr3, f76) == rt::pick(1575, 1599)); assert!(core::mem::offset_of!(T20_Bbr3, f77) == rt::pick(1576, 1600)); assert!(core::mem::offset_of!(T20_Bbr3, f78) == rt::pick(1577, 1601)); assert!(core::mem::offset_of!(T20_Bbr3, f79) == rt::pick(1578, 1602)); assert!(core::mem::offset_of!(T20_Bbr3, f80) == rt::pick(1579, 1603)); assert!(core::mem::offset_of!(T20_Bbr3, f81) == rt::pick(1580, 1604)); assert!(core::mem::offset_of!(T20_Bbr3, f84) == rt::pick(1581, 1605)); assert!(core::mem::offset_of!(T20_Bbr3, f85) == rt::pick(1582, 1606)); assert!(core::mem::offset_of!(T20_Bbr3, f89) == rt::pick(1583, 1607)); assert!(core::mem::offset_of!(T20_Bbr3, f90) == rt::pick(1584, 1608)); assert!(core::mem::offset_of!(T20_Bbr3, f93) == rt::pick(1585, 1609)); assert!(core::mem::offset_of!(T20_Bbr3, f95) == rt::pick(1586, 1610)); };

/// `facade::Bbr3`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T19_Bbr3 {
    pub f0: T20_Bbr3,
}
const _: () = { rt::check_layout::<T19_Bbr3>(rt::pick(1600, 1616), 16); assert!(core::mem::offset_of!(T19_Bbr3, f0) == 0); };

/// `core::option::Option<facade::Time>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T64_Option(rt::Blob<{ 8 }, { 3 }, false>);
const _: () = { rt::check_layout::<T64_Option>(24, 8); };

impl T64_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 8, 0, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T0_Time) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 1, true);
        it
    }

}

impl rt::Enum for T64_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 8, false) { 0 => 0, 1 => 1, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } }
    }
}

/// `kongest::cubic::State`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T67_State {
    pub f0: f64,
    pub f1: f64,
    pub f2: u64,
    pub f3: u64,
    pub f4: u64,
    pub f5: T10_Option,
}
const _: () = { rt::check_layout::<T67_State>(56, 8); assert!(core::mem::offset_of!(T67_State, f0) == 0); assert!(core::mem::offset_of!(T67_State, f1) == 8); assert!(core::mem::offset_of!(T67_State, f2) == 16); assert!(core::mem::offset_of!(T67_State, f3) == 24); assert!(core::mem::offset_of!(T67_State, f4) == 32); assert!(core::mem::offset_of!(T67_State, f5) == 40); };

/// `core::option::Option<kongest::cubic::State>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T68_Option(rt::Blob<{ 8 }, { 7 }, false>);
const _: () = { rt::check_layout::<T68_Option>(56, 8); };

impl T68_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 40, 8, 2, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T67_State) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T68_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 40, 8, false) { 2 => 0, _ => 1 } } else { match rt::tag(start, 40, 8, is_aligned) { 2 => 0, _ => 1 } }
    }
}

/// `kongest::cubic::Cubic`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T66_Cubic {
    pub f0: u64,
    pub f1: T67_State,
    pub f2: T68_Option,
    pub f3: T1_Duration,
    pub f4: T21_Pacer,
}
const _: () = { rt::check_layout::<T66_Cubic>(272, 16); assert!(core::mem::offset_of!(T66_Cubic, f0) == 0); assert!(core::mem::offset_of!(T66_Cubic, f1) == 8); assert!(core::mem::offset_of!(T66_Cubic, f2) == 64); assert!(core::mem::offset_of!(T66_Cubic, f3) == 120); assert!(core::mem::offset_of!(T66_Cubic, f4) == 144); };

/// `facade::Cubic`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T65_Cubic {
    pub f0: T66_Cubic,
}
const _: () = { rt::check_layout::<T65_Cubic>(272, 16); assert!(core::mem::offset_of!(T65_Cubic, f0) == 0); };

/// `kongest::pacer::payload::Reservation`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T72_Reservation {
    pub a1: [rt::Aligned16<()>; 0],
    pub f1: u128,
    pub f0: u64,
}
const _: () = { rt::check_layout::<T72_Reservation>(32, 16); assert!(core::mem::offset_of!(T72_Reservation, f1) == 0); assert!(core::mem::offset_of!(T72_Reservation, f0) == 16); };

/// `core::option::Option<kongest::pacer::payload::Reservation>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T71_Option(rt::Blob<{ 16 }, { 3 }, false>);
const _: () = { rt::check_layout::<T71_Option>(48, 16); };

impl T71_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 8, 0, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T72_Reservation) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 16, f0); rt::put_tag(start, 0, 8, 1, true);
        it
    }

}

impl rt::Enum for T71_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 8, false) { 0 => 0, 1 => 1, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } }
    }
}

/// `kongest::pacer::payload::Pacer`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T70_Pacer {
    pub f0: u64,
    pub f1: u64,
    pub f2: T71_Option,
    pub f3: T71_Option,
    pub f4: T4_Instant,
    pub a5: [rt::Aligned16<()>; 0],
    pub f5: u128,
}
const _: () = { rt::check_layout::<T70_Pacer>(144, 16); assert!(core::mem::offset_of!(T70_Pacer, f0) == 0); assert!(core::mem::offset_of!(T70_Pacer, f1) == 8); assert!(core::mem::offset_of!(T70_Pacer, f2) == 16); assert!(core::mem::offset_of!(T70_Pacer, f3) == 64); assert!(core::mem::offset_of!(T70_Pacer, f4) == 112); assert!(core::mem::offset_of!(T70_Pacer, f5) == 128); };

/// `facade::Pacer`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T69_Pacer {
    pub f0: T70_Pacer,
}
const _: () = { rt::check_layout::<T69_Pacer>(144, 16); assert!(core::mem::offset_of!(T69_Pacer, f0) == 0); };

/// `kongest::Sent`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T73_Sent {
    pub f0: T4_Instant,
    pub f1: u16,
    pub f2: u64,
}
const _: () = { rt::check_layout::<T73_Sent>(24, 8); assert!(core::mem::offset_of!(T73_Sent, f0) == 0); assert!(core::mem::offset_of!(T73_Sent, f1) == 8); assert!(core::mem::offset_of!(T73_Sent, f2) == 16); };

/// `core::slice::RefSlice<kongest::Acked>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T75_RefSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T75_RefSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T75_RefSlice, f0) == 0); assert!(core::mem::offset_of!(T75_RefSlice, f1) == rt::pick(4, 8)); };

/// `kongest::Ack`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T74_Ack {
    pub f0: T4_Instant,
    pub f1: T75_RefSlice,
    pub f2: u64,
    pub f3: bool,
    pub f4: T1_Duration,
}
const _: () = { rt::check_layout::<T74_Ack>(rt::pick(48, 56), 8); assert!(core::mem::offset_of!(T74_Ack, f0) == 0); assert!(core::mem::offset_of!(T74_Ack, f1) == 8); assert!(core::mem::offset_of!(T74_Ack, f2) == rt::pick(16, 24)); assert!(core::mem::offset_of!(T74_Ack, f3) == rt::pick(24, 32)); assert!(core::mem::offset_of!(T74_Ack, f4) == rt::pick(32, 40)); };

/// `core::slice::RefSlice<kongest::Lost>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T77_RefSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T77_RefSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T77_RefSlice, f0) == 0); assert!(core::mem::offset_of!(T77_RefSlice, f1) == rt::pick(4, 8)); };

/// `kongest::Loss`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T76_Loss {
    pub f0: T4_Instant,
    pub f1: T77_RefSlice,
    pub f2: u64,
    pub f3: bool,
}
const _: () = { rt::check_layout::<T76_Loss>(rt::pick(32, 40), 8); assert!(core::mem::offset_of!(T76_Loss, f0) == 0); assert!(core::mem::offset_of!(T76_Loss, f1) == 8); assert!(core::mem::offset_of!(T76_Loss, f2) == rt::pick(16, 24)); assert!(core::mem::offset_of!(T76_Loss, f3) == rt::pick(24, 32)); };

/// `kongest::Lost`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T78_Lost {
    pub f0: T4_Instant,
    pub f1: u16,
    pub f2: T3_Packet,
}
const _: () = { rt::check_layout::<T78_Lost>(56, 8); assert!(core::mem::offset_of!(T78_Lost, f0) == 0); assert!(core::mem::offset_of!(T78_Lost, f1) == 8); assert!(core::mem::offset_of!(T78_Lost, f2) == 16); };

/// `kongest::bbr3::Config`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T79_Config {
    pub f0: u64,
    pub f1: bool,
    pub f2: bool,
}
const _: () = { rt::check_layout::<T79_Config>(16, 8); assert!(core::mem::offset_of!(T79_Config, f0) == 0); assert!(core::mem::offset_of!(T79_Config, f1) == 8); assert!(core::mem::offset_of!(T79_Config, f2) == 9); };

/// `std::sync::arc::Arc<kongest::bbr3::Config>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T80_Arc {
    pub f0: *mut u8,
}
const _: () = { rt::check_layout::<T80_Arc>(rt::pick(4, 8), rt::pick(4, 8)); assert!(core::mem::offset_of!(T80_Arc, f0) == 0); };

/// `facade::impl-Bbr3::on_acked::closure-1`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T81_closure_1 {
}
const _: () = { rt::check_layout::<T81_closure_1>(0, 1); };

/// `kongest::Ce`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T82_Ce {
    pub f0: T4_Instant,
    pub f1: T4_Instant,
}
const _: () = { rt::check_layout::<T82_Ce>(16, 8); assert!(core::mem::offset_of!(T82_Ce, f0) == 0); assert!(core::mem::offset_of!(T82_Ce, f1) == 8); };

/// `kongest::Metrics`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T83_Metrics {
    pub f0: u64,
    pub f1: T11_Option,
    pub f2: T11_Option,
    pub f3: T11_Option,
    pub f4: T11_Option,
}
const _: () = { rt::check_layout::<T83_Metrics>(72, 8); assert!(core::mem::offset_of!(T83_Metrics, f0) == 0); assert!(core::mem::offset_of!(T83_Metrics, f1) == 8); assert!(core::mem::offset_of!(T83_Metrics, f2) == 24); assert!(core::mem::offset_of!(T83_Metrics, f3) == 40); assert!(core::mem::offset_of!(T83_Metrics, f4) == 56); };

/// `kongest::cubic::Config`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T84_Config {
    pub f0: u64,
}
const _: () = { rt::check_layout::<T84_Config>(8, 8); assert!(core::mem::offset_of!(T84_Config, f0) == 0); };

/// `std::sync::arc::Arc<kongest::cubic::Config>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T85_Arc {
    pub f0: *mut u8,
}
const _: () = { rt::check_layout::<T85_Arc>(rt::pick(4, 8), rt::pick(4, 8)); assert!(core::mem::offset_of!(T85_Arc, f0) == 0); };

/// `core::slice::RefSlice<u8>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T86_RefSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T86_RefSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T86_RefSlice, f0) == 0); assert!(core::mem::offset_of!(T86_RefSlice, f1) == rt::pick(4, 8)); };

/// `core::str::RefStr`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T87_RefStr {
    pub f0: T86_RefSlice,
}
const _: () = { rt::check_layout::<T87_RefStr>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T87_RefStr, f0) == 0); };

/// `core::panicking::Location`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T88_Location(rt::Blob<{ 8 }, { 2 }, true>);
const _: () = { rt::check_layout::<T88_Location>(16, 8); };

impl T88_Location {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put_tag(start, 0, 4, 0, true); } else { rt::put_tag(start, 0, 8, 0, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: *mut u8, f1: u64) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put(start, 4, f0); rt::put(start, 8, f1); rt::put_tag(start, 0, 4, 1, true); } else { rt::put(start, 0, f0); rt::put(start, 8, f1); }
        it
    }

}

impl rt::Enum for T88_Location {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, _ => 1 } }
    }
}

/// `generated_7f443bcd057b90f4`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T89_generated_7f443bcd057b90f4(rt::Blob<{ 1 }, { 0 }, false>);
const _: () = { rt::check_layout::<T89_generated_7f443bcd057b90f4>(0, 1); };

impl T89_generated_7f443bcd057b90f4 {
}

impl rt::Enum for T89_generated_7f443bcd057b90f4 {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        rt::unreachable()
    }
}

/// `core::slice::iter::Iter<kongest::Acked>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T90_Iter {
    pub f0: T75_RefSlice,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T90_Iter>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T90_Iter, f0) == 0); assert!(core::mem::offset_of!(T90_Iter, f1) == rt::pick(8, 16)); };

/// `core::option::Option<non_null>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T91_Option(rt::Blob<{ rt::pick(4, 8) }, { 1 }, true>);
const _: () = { rt::check_layout::<T91_Option>(rt::pick(4, 8), rt::pick(4, 8)); };

impl T91_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put_tag(start, 0, 4, 0, true); } else { rt::put_tag(start, 0, 8, 0, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: *mut u8) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T91_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, _ => 1 } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, _ => 1 } }
    }
}

/// `core::slice::iter::Iter<kongest::Lost>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T92_Iter {
    pub f0: T77_RefSlice,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T92_Iter>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T92_Iter, f0) == 0); assert!(core::mem::offset_of!(T92_Iter, f1) == rt::pick(8, 16)); };

/// `facade::at::closure-1`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T93_closure_1 {
}
const _: () = { rt::check_layout::<T93_closure_1>(0, 1); };

/// `generated_f8fa5e1c5000811a<facade::Time>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T94_generated_f8fa5e1c5000811a {
    pub f0: T0_Time,
}
const _: () = { rt::check_layout::<T94_generated_f8fa5e1c5000811a>(16, 8); assert!(core::mem::offset_of!(T94_generated_f8fa5e1c5000811a, f0) == 0); };

/// `kongest::bbr3::impl-Bbr3::finish_ack::closure-1<non_null, non_null, non_null>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T95_closure_1 {
    pub f0: *mut u8,
    pub f1: *mut u8,
    pub f2: *mut u8,
}
const _: () = { rt::check_layout::<T95_closure_1>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T95_closure_1, f0) == 0); assert!(core::mem::offset_of!(T95_closure_1, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T95_closure_1, f2) == rt::pick(8, 16)); };

/// `kongest::bbr3::impl-Bbr3::finish_ack::closure-2`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T96_closure_2 {
}
const _: () = { rt::check_layout::<T96_closure_2>(0, 1); };

/// `kongest::bbr3::impl-Bbr3::finish_ack::closure-3`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T97_closure_3 {
}
const _: () = { rt::check_layout::<T97_closure_3>(0, 1); };

/// `kongest::bbr3::impl-Controller-for-Bbr3::on_spurious_loss::closure-1<non_null>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T98_closure_1 {
    pub f0: *mut u8,
}
const _: () = { rt::check_layout::<T98_closure_1>(rt::pick(4, 8), rt::pick(4, 8)); assert!(core::mem::offset_of!(T98_closure_1, f0) == 0); };

/// `kongest::pacer::Rate`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T99_Rate {
    pub f0: u64,
    pub f1: T11_Option,
}
const _: () = { rt::check_layout::<T99_Rate>(24, 8); assert!(core::mem::offset_of!(T99_Rate, f0) == 0); assert!(core::mem::offset_of!(T99_Rate, f1) == 8); };

/// `core::option::Option<u128>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T100_Option(rt::Blob<{ 16 }, { 2 }, false>);
const _: () = { rt::check_layout::<T100_Option>(32, 16); };

impl T100_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 8, 0, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: u128) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 16, f0); rt::put_tag(start, 0, 8, 1, true);
        it
    }

}

impl rt::Enum for T100_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 8, false) { 0 => 0, 1 => 1, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } }
    }
}

/// `kongest::pacer::payload::impl-Pacer::ready_at::closure-1<non_null>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T101_closure_1 {
    pub f0: *mut u8,
}
const _: () = { rt::check_layout::<T101_closure_1>(rt::pick(4, 8), rt::pick(4, 8)); assert!(core::mem::offset_of!(T101_closure_1, f0) == 0); };

/// `kongest::pacer::payload::impl-Pacer::ready_at::closure-2`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T102_closure_2 {
}
const _: () = { rt::check_layout::<T102_closure_2>(0, 1); };

/// `core::str::parse::IntErrorKind`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T105_IntErrorKind(rt::Blob<{ 1 }, { 1 }, false>);
const _: () = { rt::check_layout::<T105_IntErrorKind>(1, 1); };

impl T105_IntErrorKind {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 0, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 1, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v2() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 2, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v3() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 3, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v4() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 4, true);
        it
    }

}

impl rt::Enum for T105_IntErrorKind {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 1, is_aligned) { 0 => 0, 1 => 1, 2 => 2, 3 => 3, 4 => 4, _ => rt::unreachable() }
    }
}

/// `core::num::TryFromIntError`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T104_TryFromIntError {
    pub f0: T105_IntErrorKind,
}
const _: () = { rt::check_layout::<T104_TryFromIntError>(1, 1); assert!(core::mem::offset_of!(T104_TryFromIntError, f0) == 0); };

/// `core::result::Result<u64, core::num::TryFromIntError>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T103_Result(rt::Blob<{ 8 }, { 2 }, false>);
const _: () = { rt::check_layout::<T103_Result>(16, 8); };

impl T103_Result {
    #[inline(always)]
    pub const unsafe fn v0(f0: u64) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 8, f0); rt::put_tag(start, 0, 1, 0, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T104_TryFromIntError) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 1, f0); rt::put_tag(start, 0, 1, 1, true);
        it
    }

}

impl rt::Enum for T103_Result {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 1, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() }
    }
}

/// `core::cmp::Ordering`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T107_Ordering(rt::Blob<{ 1 }, { 1 }, false>);
const _: () = { rt::check_layout::<T107_Ordering>(1, 1); };

impl T107_Ordering {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 255, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 0, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v2() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 1, true);
        it
    }

}

impl rt::Enum for T107_Ordering {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 1, is_aligned) { 255 => 0, 0 => 1, 1 => 2, _ => rt::unreachable() }
    }
}

/// `core::option::Option<core::cmp::Ordering>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T106_Option(rt::Blob<{ 1 }, { 1 }, false>);
const _: () = { rt::check_layout::<T106_Option>(1, 1); };

impl T106_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 254, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T107_Ordering) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T106_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 1, is_aligned) { 254 => 0, _ => 1 }
    }
}

/// `core::panicking::LocationText`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T108_LocationText {
    pub f1: usize,
    pub f0: [u8; 277],
}
const _: () = { rt::check_layout::<T108_LocationText>(rt::pick(284, 288), rt::pick(4, 8)); assert!(core::mem::offset_of!(T108_LocationText, f1) == 0); assert!(core::mem::offset_of!(T108_LocationText, f0) == rt::pick(4, 8)); };

/// `generated_f8fa5e1c5000811a<kio::clock::Instant>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T109_generated_f8fa5e1c5000811a {
    pub f0: T4_Instant,
}
const _: () = { rt::check_layout::<T109_generated_f8fa5e1c5000811a>(8, 8); assert!(core::mem::offset_of!(T109_generated_f8fa5e1c5000811a, f0) == 0); };

/// `std::sync::arc::ArcInner<kongest::bbr3::Config>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T110_ArcInner {
    pub f0: usize,
    pub f1: usize,
    pub f2: T79_Config,
}
const _: () = { rt::check_layout::<T110_ArcInner>(rt::pick(24, 32), 8); assert!(core::mem::offset_of!(T110_ArcInner, f0) == 0); assert!(core::mem::offset_of!(T110_ArcInner, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T110_ArcInner, f2) == rt::pick(8, 16)); };

/// `generated_5515cc7a453fbe40<u64, u32>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T111_generated_5515cc7a453fbe40 {
    pub f0: u64,
    pub f1: u32,
}
const _: () = { rt::check_layout::<T111_generated_5515cc7a453fbe40>(16, 8); assert!(core::mem::offset_of!(T111_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T111_generated_5515cc7a453fbe40, f1) == 8); };

/// `std::sync::arc::counts::Observer<kongest::bbr3::Config>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T112_Observer {
    pub f0: *mut u8,
}
const _: () = { rt::check_layout::<T112_Observer>(rt::pick(4, 8), rt::pick(4, 8)); assert!(core::mem::offset_of!(T112_Observer, f0) == 0); };

/// `generated_5515cc7a453fbe40<u64, u64>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T113_generated_5515cc7a453fbe40 {
    pub f0: u64,
    pub f1: u64,
}
const _: () = { rt::check_layout::<T113_generated_5515cc7a453fbe40>(16, 8); assert!(core::mem::offset_of!(T113_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T113_generated_5515cc7a453fbe40, f1) == 8); };

/// `generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T114_generated_5515cc7a453fbe40 {
    pub f0: T1_Duration,
    pub f1: T4_Instant,
}
const _: () = { rt::check_layout::<T114_generated_5515cc7a453fbe40>(24, 8); assert!(core::mem::offset_of!(T114_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T114_generated_5515cc7a453fbe40, f1) == 16); };

/// `kongest::bbr3::delay::impl-Detector::on_ack::closure-1`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T115_closure_1 {
}
const _: () = { rt::check_layout::<T115_closure_1>(0, 1); };

/// `core::slice::RefSlice<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T117_RefSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T117_RefSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T117_RefSlice, f0) == 0); assert!(core::mem::offset_of!(T117_RefSlice, f1) == rt::pick(4, 8)); };

/// `core::slice::iter::Iter<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T116_Iter {
    pub f0: T117_RefSlice,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T116_Iter>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T116_Iter, f0) == 0); assert!(core::mem::offset_of!(T116_Iter, f1) == rt::pick(8, 16)); };

/// `core::slice::MutSlice<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T118_MutSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T118_MutSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T118_MutSlice, f0) == 0); assert!(core::mem::offset_of!(T118_MutSlice, f1) == rt::pick(4, 8)); };

/// `generated_f8fa5e1c5000811a<kongest::Acked>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T119_generated_f8fa5e1c5000811a {
    pub f0: T42_Acked,
}
const _: () = { rt::check_layout::<T119_generated_f8fa5e1c5000811a>(80, 8); assert!(core::mem::offset_of!(T119_generated_f8fa5e1c5000811a, f0) == 0); };

/// `kongest::bbr3::impl-Bbr3::check_recovery_done::closure-1<non_null>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T120_closure_1 {
    pub f0: *mut u8,
}
const _: () = { rt::check_layout::<T120_closure_1>(rt::pick(4, 8), rt::pick(4, 8)); assert!(core::mem::offset_of!(T120_closure_1, f0) == 0); };

/// `generated_f8fa5e1c5000811a<non_null>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T121_generated_f8fa5e1c5000811a {
    pub f0: *mut u8,
}
const _: () = { rt::check_layout::<T121_generated_f8fa5e1c5000811a>(rt::pick(4, 8), rt::pick(4, 8)); assert!(core::mem::offset_of!(T121_generated_f8fa5e1c5000811a, f0) == 0); };

/// `kongest::bbr3::impl-Bbr3::update_rtt_step_down::closure-1<non_null>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T122_closure_1 {
    pub f0: *mut u8,
}
const _: () = { rt::check_layout::<T122_closure_1>(rt::pick(4, 8), rt::pick(4, 8)); assert!(core::mem::offset_of!(T122_closure_1, f0) == 0); };

/// `generated_f8fa5e1c5000811a<core::time::Duration>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T123_generated_f8fa5e1c5000811a {
    pub f0: T1_Duration,
}
const _: () = { rt::check_layout::<T123_generated_f8fa5e1c5000811a>(16, 8); assert!(core::mem::offset_of!(T123_generated_f8fa5e1c5000811a, f0) == 0); };

/// `std::sync::arc::ArcInner<kongest::cubic::Config>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T124_ArcInner {
    pub f0: usize,
    pub f1: usize,
    pub f2: T84_Config,
}
const _: () = { rt::check_layout::<T124_ArcInner>(rt::pick(16, 24), 8); assert!(core::mem::offset_of!(T124_ArcInner, f0) == 0); assert!(core::mem::offset_of!(T124_ArcInner, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T124_ArcInner, f2) == rt::pick(8, 16)); };

/// `std::sync::arc::counts::Observer<kongest::cubic::Config>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T125_Observer {
    pub f0: *mut u8,
}
const _: () = { rt::check_layout::<T125_Observer>(rt::pick(4, 8), rt::pick(4, 8)); assert!(core::mem::offset_of!(T125_Observer, f0) == 0); };

/// `generated_5515cc7a453fbe40<u32, u32>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T126_generated_5515cc7a453fbe40 {
    pub f0: u32,
    pub f1: u32,
}
const _: () = { rt::check_layout::<T126_generated_5515cc7a453fbe40>(8, 4); assert!(core::mem::offset_of!(T126_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T126_generated_5515cc7a453fbe40, f1) == 4); };

/// `generated_5515cc7a453fbe40<[u8; 277], usize>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T127_generated_5515cc7a453fbe40 {
    pub f0: [u8; 277],
    pub f1: usize,
}
const _: () = { rt::check_layout::<T127_generated_5515cc7a453fbe40>(rt::pick(284, 288), rt::pick(4, 8)); assert!(core::mem::offset_of!(T127_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T127_generated_5515cc7a453fbe40, f1) == 280); };

/// `core::slice::MutSlice<u8>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T128_MutSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T128_MutSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T128_MutSlice, f0) == 0); assert!(core::mem::offset_of!(T128_MutSlice, f1) == rt::pick(4, 8)); };

/// `generated_5515cc7a453fbe40<core::slice::RefSlice<u8>, core::slice::RefSlice<u8>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T129_generated_5515cc7a453fbe40 {
    pub f0: T86_RefSlice,
    pub f1: T86_RefSlice,
}
const _: () = { rt::check_layout::<T129_generated_5515cc7a453fbe40>(rt::pick(16, 32), rt::pick(4, 8)); assert!(core::mem::offset_of!(T129_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T129_generated_5515cc7a453fbe40, f1) == rt::pick(8, 16)); };

/// `core::alloc::allocator::AllocError`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T131_AllocError {
}
const _: () = { rt::check_layout::<T131_AllocError>(0, 1); };

/// `core::result::Result<raw_pointer, core::alloc::allocator::AllocError>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T130_Result(rt::Blob<{ rt::pick(4, 8) }, { 2 }, true>);
const _: () = { rt::check_layout::<T130_Result>(rt::pick(8, 16), rt::pick(4, 8)); };

impl T130_Result {
    #[inline(always)]
    pub const unsafe fn v0(f0: *mut u8) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put(start, 4, f0); rt::put_tag(start, 0, 4, 0, true); } else { rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 0, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T131_AllocError) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put(start, 4, f0); rt::put_tag(start, 0, 4, 1, true); } else { rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 1, true); }
        it
    }

}

impl rt::Enum for T130_Result {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } }
    }
}

/// `core::marker::PhantomData<core::time::Duration>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T132_PhantomData {
}
const _: () = { rt::check_layout::<T132_PhantomData>(0, 1); };

/// `core::marker::PhantomData<raw_pointer>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T135_PhantomData {
}
const _: () = { rt::check_layout::<T135_PhantomData>(0, 1); };

/// `core::cell::keyed_cell::Seen<core::slice::MutSlice<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T134_Seen {
    pub f0: T135_PhantomData,
}
const _: () = { rt::check_layout::<T134_Seen>(0, 1); assert!(core::mem::offset_of!(T134_Seen, f0) == 0); };

/// `core::slice::sort::order::ByKey<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, kongest::bbr3::delay::impl-Detector::on_ack::closure-1, core::time::Duration>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T133_ByKey {
    pub f0: T115_closure_1,
    pub f1: T134_Seen,
    pub f2: T132_PhantomData,
}
const _: () = { rt::check_layout::<T133_ByKey>(0, 1); assert!(core::mem::offset_of!(T133_ByKey, f0) == 0); assert!(core::mem::offset_of!(T133_ByKey, f1) == 0); assert!(core::mem::offset_of!(T133_ByKey, f2) == 0); };

/// `generated_5515cc7a453fbe40<kongest::bbr3::delay::Millis, kongest::bbr3::delay::Millis>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T137_generated_5515cc7a453fbe40 {
    pub f0: T50_Millis,
    pub f1: T50_Millis,
}
const _: () = { rt::check_layout::<T137_generated_5515cc7a453fbe40>(16, 8); assert!(core::mem::offset_of!(T137_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T137_generated_5515cc7a453fbe40, f1) == 8); };

/// `core::option::Option<generated_5515cc7a453fbe40<kongest::bbr3::delay::Millis, kongest::bbr3::delay::Millis>>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T136_Option(rt::Blob<{ 8 }, { 3 }, false>);
const _: () = { rt::check_layout::<T136_Option>(24, 8); };

impl T136_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 8, 0, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T137_generated_5515cc7a453fbe40) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 1, true);
        it
    }

}

impl rt::Enum for T136_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 8, false) { 0 => 0, 1 => 1, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } }
    }
}

/// `kongest::bbr3::impl-Bbr3::update_min_rtt::closure-1<non_null, non_null>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T138_closure_1 {
    pub f0: *mut u8,
    pub f1: *mut u8,
}
const _: () = { rt::check_layout::<T138_closure_1>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T138_closure_1, f0) == 0); assert!(core::mem::offset_of!(T138_closure_1, f1) == rt::pick(4, 8)); };

/// `kongest::bbr3::impl-Bbr3::check_probe_rtt::closure-1`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T139_closure_1 {
}
const _: () = { rt::check_layout::<T139_closure_1>(0, 1); };

/// `generated_5515cc7a453fbe40<kongest::float::Bandwidth, core::time::Duration>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T140_generated_5515cc7a453fbe40 {
    pub f0: T32_Bandwidth,
    pub f1: T1_Duration,
}
const _: () = { rt::check_layout::<T140_generated_5515cc7a453fbe40>(24, 8); assert!(core::mem::offset_of!(T140_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T140_generated_5515cc7a453fbe40, f1) == 8); };

/// `kongest::bbr3::impl-Bbr3::enter_recovery::closure-1<non_null>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T141_closure_1 {
    pub f0: *mut u8,
}
const _: () = { rt::check_layout::<T141_closure_1>(rt::pick(4, 8), rt::pick(4, 8)); assert!(core::mem::offset_of!(T141_closure_1, f0) == 0); };

/// `generated_5515cc7a453fbe40<u128, bool>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T142_generated_5515cc7a453fbe40 {
    pub a0: [rt::Aligned16<()>; 0],
    pub f0: u128,
    pub f1: bool,
}
const _: () = { rt::check_layout::<T142_generated_5515cc7a453fbe40>(32, 16); assert!(core::mem::offset_of!(T142_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T142_generated_5515cc7a453fbe40, f1) == 16); };

/// `generated_2ddfb47c19085556<[u8; 256], usize, usize>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T143_generated_2ddfb47c19085556 {
    pub f0: [u8; 256],
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T143_generated_2ddfb47c19085556>(rt::pick(264, 272), rt::pick(4, 8)); assert!(core::mem::offset_of!(T143_generated_2ddfb47c19085556, f0) == 0); assert!(core::mem::offset_of!(T143_generated_2ddfb47c19085556, f1) == 256); assert!(core::mem::offset_of!(T143_generated_2ddfb47c19085556, f2) == rt::pick(260, 264)); };

/// `generated_5515cc7a453fbe40<[u8; 11], usize>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T144_generated_5515cc7a453fbe40 {
    pub f0: [u8; 11],
    pub f1: usize,
}
const _: () = { rt::check_layout::<T144_generated_5515cc7a453fbe40>(rt::pick(16, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T144_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T144_generated_5515cc7a453fbe40, f1) == rt::pick(12, 16)); };

/// `generated_5515cc7a453fbe40<u16, u16>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T145_generated_5515cc7a453fbe40 {
    pub f0: u16,
    pub f1: u16,
}
const _: () = { rt::check_layout::<T145_generated_5515cc7a453fbe40>(4, 2); assert!(core::mem::offset_of!(T145_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T145_generated_5515cc7a453fbe40, f1) == 2); };

/// `core::array::traits::defaults::closure-1<kongest::float::Bandwidth, 2, impl kongest::float::impl-Default-for-Bandwidth>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T146_closure_1 {
}
const _: () = { rt::check_layout::<T146_closure_1>(0, 1); };

/// `core::slot::Slot<kongest::bbr3::delay::Point>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T147_Slot {
    pub f0: rt::Blob<{ 8 }, { 2 }, false>,
}
const _: () = { rt::check_layout::<T147_Slot>(16, 8); assert!(core::mem::offset_of!(T147_Slot, f0) == 0); };

/// `alloc::vec::Header<kongest::bbr3::delay::Point>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T149_Header {
    pub f0: *mut u8,
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T149_Header>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T149_Header, f0) == 0); assert!(core::mem::offset_of!(T149_Header, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T149_Header, f2) == rt::pick(8, 16)); };

/// `alloc::vec::Vec<kongest::bbr3::delay::Point, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T148_Vec {
    pub f0: T149_Header,
    pub f1: T15_Global,
}
const _: () = { rt::check_layout::<T148_Vec>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T148_Vec, f0) == 0); assert!(core::mem::offset_of!(T148_Vec, f1) == rt::pick(12, 24)); };

/// `core::slice::RefSlice<kongest::bbr3::delay::Point>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T150_RefSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T150_RefSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T150_RefSlice, f0) == 0); assert!(core::mem::offset_of!(T150_RefSlice, f1) == rt::pick(4, 8)); };

/// `generated_5515cc7a453fbe40<core::slice::RefSlice<kongest::bbr3::delay::Point>, core::slice::RefSlice<kongest::bbr3::delay::Point>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T151_generated_5515cc7a453fbe40 {
    pub f0: T150_RefSlice,
    pub f1: T150_RefSlice,
}
const _: () = { rt::check_layout::<T151_generated_5515cc7a453fbe40>(rt::pick(16, 32), rt::pick(4, 8)); assert!(core::mem::offset_of!(T151_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T151_generated_5515cc7a453fbe40, f1) == rt::pick(8, 16)); };

/// `alloc::vec::block::Slots<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T152_Slots {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T152_Slots>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T152_Slots, f0) == 0); assert!(core::mem::offset_of!(T152_Slots, f1) == rt::pick(4, 8)); };

/// `core::slice::MutSlice<core::slot::Slot<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T153_MutSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T153_MutSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T153_MutSlice, f0) == 0); assert!(core::mem::offset_of!(T153_MutSlice, f1) == rt::pick(4, 8)); };

/// `kongest::bbr3::delay::Point`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T154_Point {
    pub f0: f64,
    pub f1: f64,
}
const _: () = { rt::check_layout::<T154_Point>(16, 8); assert!(core::mem::offset_of!(T154_Point, f0) == 0); assert!(core::mem::offset_of!(T154_Point, f1) == 8); };

/// `core::option::Option<kongest::bbr3::delay::Point>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T155_Option(rt::Blob<{ 8 }, { 3 }, false>);
const _: () = { rt::check_layout::<T155_Option>(24, 8); };

impl T155_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 8, 0, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T154_Point) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 1, true);
        it
    }

}

impl rt::Enum for T155_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 8, false) { 0 => 0, 1 => 1, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } }
    }
}

/// `core::option::Option<f64>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T156_Option(rt::Blob<{ 8 }, { 2 }, false>);
const _: () = { rt::check_layout::<T156_Option>(16, 8); };

impl T156_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 8, 0, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: f64) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 1, true);
        it
    }

}

impl rt::Enum for T156_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 8, false) { 0 => 0, 1 => 1, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } }
    }
}

/// `kongest::bbr3::impl-Bbr3::maybe_fill_probe_bw_up::closure-1<non_null, non_null>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T157_closure_1 {
    pub f0: *mut u8,
    pub f1: *mut u8,
}
const _: () = { rt::check_layout::<T157_closure_1>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T157_closure_1, f0) == 0); assert!(core::mem::offset_of!(T157_closure_1, f1) == rt::pick(4, 8)); };

/// `generated_f8fa5e1c5000811a<kongest::rate::Sample>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T158_generated_f8fa5e1c5000811a {
    pub f0: T39_Sample,
}
const _: () = { rt::check_layout::<T158_generated_f8fa5e1c5000811a>(64, 8); assert!(core::mem::offset_of!(T158_generated_f8fa5e1c5000811a, f0) == 0); };

/// `alloc::alloc::Ledger`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T159_Ledger {
    pub f0: u8,
}
const _: () = { rt::check_layout::<T159_Ledger>(1, 1); assert!(core::mem::offset_of!(T159_Ledger, f0) == 0); };

/// `core::array::Counting<core::array::traits::defaults::closure-1<kongest::float::Bandwidth, 2, impl kongest::float::impl-Default-for-Bandwidth>, 2>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T160_Counting {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T160_Counting>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T160_Counting, f0) == 0); assert!(core::mem::offset_of!(T160_Counting, f1) == rt::pick(4, 8)); };

/// `core::slice::RefSlice<core::slot::Slot<kongest::bbr3::delay::Point>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T161_RefSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T161_RefSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T161_RefSlice, f0) == 0); assert!(core::mem::offset_of!(T161_RefSlice, f1) == rt::pick(4, 8)); };

/// `alloc::vec::editing::impl-Vec-T-A::extend_from_slice::closure-1<kongest::bbr3::delay::Point, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl kongest::bbr3::delay::Point::impl-Clone, core::slice::RefSlice<kongest::bbr3::delay::Point>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T162_closure_1 {
    pub f0: T150_RefSlice,
}
const _: () = { rt::check_layout::<T162_closure_1>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T162_closure_1, f0) == 0); };

/// `core::result::Result<non_null, core::alloc::allocator::AllocError>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T163_Result(rt::Blob<{ rt::pick(4, 8) }, { 1 }, true>);
const _: () = { rt::check_layout::<T163_Result>(rt::pick(4, 8), rt::pick(4, 8)); };

impl T163_Result {
    #[inline(always)]
    pub const unsafe fn v0(f0: *mut u8) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T131_AllocError) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put(start, 0, f0); rt::put_tag(start, 0, 4, 0, true); } else { rt::put(start, 0, f0); rt::put_tag(start, 0, 8, 0, true); }
        it
    }

}

impl rt::Enum for T163_Result {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 4, is_aligned) { 0 => 1, _ => 0 } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 1, _ => 0 } }
    }
}

/// `alloc::vec::editing::impl-Vec-T-A::extend_from_slice::closure-1<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::tuple::impl-Clone-for-A-B<core::time::Duration, kio::clock::Instant, impl core::time::Duration::impl-Clone, impl kio::clock::Instant::impl-Clone>, core::slice::RefSlice<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T164_closure_1 {
    pub f0: T117_RefSlice,
}
const _: () = { rt::check_layout::<T164_closure_1>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T164_closure_1, f0) == 0); };

/// `core::slot::Slot<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T165_Slot {
    pub f0: rt::Blob<{ 8 }, { 3 }, false>,
}
const _: () = { rt::check_layout::<T165_Slot>(24, 8); assert!(core::mem::offset_of!(T165_Slot, f0) == 0); };

/// `generated_5515cc7a453fbe40<f64, f64>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T166_generated_5515cc7a453fbe40 {
    pub f0: f64,
    pub f1: f64,
}
const _: () = { rt::check_layout::<T166_generated_5515cc7a453fbe40>(16, 8); assert!(core::mem::offset_of!(T166_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T166_generated_5515cc7a453fbe40, f1) == 8); };

/// `core::slice::iter::Iter<kongest::bbr3::delay::Point>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T168_Iter {
    pub f0: T150_RefSlice,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T168_Iter>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T168_Iter, f0) == 0); assert!(core::mem::offset_of!(T168_Iter, f1) == rt::pick(8, 16)); };

/// `std::collections::vec_deque::iter::Iter<kongest::bbr3::delay::Point>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T167_Iter {
    pub f0: T168_Iter,
    pub f1: T168_Iter,
}
const _: () = { rt::check_layout::<T167_Iter>(rt::pick(24, 48), rt::pick(4, 8)); assert!(core::mem::offset_of!(T167_Iter, f0) == 0); assert!(core::mem::offset_of!(T167_Iter, f1) == rt::pick(12, 24)); };

/// `kongest::bbr3::impl-Bbr3::is_inflight_too_high::closure-1`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T169_closure_1 {
}
const _: () = { rt::check_layout::<T169_closure_1>(0, 1); };

/// `generated_2ddfb47c19085556<u64, u32, u32>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T170_generated_2ddfb47c19085556 {
    pub f0: u64,
    pub f1: u32,
    pub f2: u32,
}
const _: () = { rt::check_layout::<T170_generated_2ddfb47c19085556>(16, 8); assert!(core::mem::offset_of!(T170_generated_2ddfb47c19085556, f0) == 0); assert!(core::mem::offset_of!(T170_generated_2ddfb47c19085556, f1) == 8); assert!(core::mem::offset_of!(T170_generated_2ddfb47c19085556, f2) == 12); };

/// `generated_5515cc7a453fbe40<u64, f64>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T171_generated_5515cc7a453fbe40 {
    pub f0: u64,
    pub f1: f64,
}
const _: () = { rt::check_layout::<T171_generated_5515cc7a453fbe40>(16, 8); assert!(core::mem::offset_of!(T171_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T171_generated_5515cc7a453fbe40, f1) == 8); };

/// `core::num::elementary::nearest::roots::Root`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T172_Root(rt::Blob<{ 8 }, { 3 }, false>);
const _: () = { rt::check_layout::<T172_Root>(24, 8); };

impl T172_Root {
    #[inline(always)]
    pub const unsafe fn v0(f0: u64) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 0, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: u64, f1: u64) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 8, f0); rt::put(start, 16, f1); rt::put_tag(start, 0, 8, 1, true);
        it
    }

}

impl rt::Enum for T172_Root {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 8, false) { 0 => 0, 1 => 1, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } }
    }
}

/// `core::slice::MutSlice<core::slot::Slot<kongest::bbr3::delay::Point>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T173_MutSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T173_MutSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T173_MutSlice, f0) == 0); assert!(core::mem::offset_of!(T173_MutSlice, f1) == rt::pick(4, 8)); };

/// `generated_5515cc7a453fbe40<kongest::float::Bandwidth, core::array::Counting<core::array::traits::defaults::closure-1<kongest::float::Bandwidth, 2, impl kongest::float::impl-Default-for-Bandwidth>, 2>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T174_generated_5515cc7a453fbe40 {
    pub f0: T32_Bandwidth,
    pub f1: T160_Counting,
}
const _: () = { rt::check_layout::<T174_generated_5515cc7a453fbe40>(rt::pick(16, 24), 8); assert!(core::mem::offset_of!(T174_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T174_generated_5515cc7a453fbe40, f1) == 8); };

/// `generated_5515cc7a453fbe40<core::slice::RefSlice<core::slot::Slot<kongest::bbr3::delay::Point>>, core::slice::RefSlice<core::slot::Slot<kongest::bbr3::delay::Point>>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T175_generated_5515cc7a453fbe40 {
    pub f0: T161_RefSlice,
    pub f1: T161_RefSlice,
}
const _: () = { rt::check_layout::<T175_generated_5515cc7a453fbe40>(rt::pick(16, 32), rt::pick(4, 8)); assert!(core::mem::offset_of!(T175_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T175_generated_5515cc7a453fbe40, f1) == rt::pick(8, 16)); };

/// `core::slice::RefSlice<core::slot::Slot<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T176_RefSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T176_RefSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T176_RefSlice, f0) == 0); assert!(core::mem::offset_of!(T176_RefSlice, f1) == rt::pick(4, 8)); };

/// `generated_5515cc7a453fbe40<core::slice::MutSlice<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>, core::slice::MutSlice<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T177_generated_5515cc7a453fbe40 {
    pub f0: T118_MutSlice,
    pub f1: T118_MutSlice,
}
const _: () = { rt::check_layout::<T177_generated_5515cc7a453fbe40>(rt::pick(16, 32), rt::pick(4, 8)); assert!(core::mem::offset_of!(T177_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T177_generated_5515cc7a453fbe40, f1) == rt::pick(8, 16)); };

/// `generated_f8fa5e1c5000811a<usize>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T178_generated_f8fa5e1c5000811a {
    pub f0: usize,
}
const _: () = { rt::check_layout::<T178_generated_f8fa5e1c5000811a>(rt::pick(4, 8), rt::pick(4, 8)); assert!(core::mem::offset_of!(T178_generated_f8fa5e1c5000811a, f0) == 0); };

/// `core::slice::MutSlice<kongest::bbr3::delay::Point>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T179_MutSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T179_MutSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T179_MutSlice, f0) == 0); assert!(core::mem::offset_of!(T179_MutSlice, f1) == rt::pick(4, 8)); };

/// `generated_f8fa5e1c5000811a<alloc::vec::Vec<kongest::bbr3::delay::Point, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T180_generated_f8fa5e1c5000811a {
    pub f0: T148_Vec,
}
const _: () = { rt::check_layout::<T180_generated_f8fa5e1c5000811a>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T180_generated_f8fa5e1c5000811a, f0) == 0); };

/// `generated_f8fa5e1c5000811a<alloc::vec::Vec<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T181_generated_f8fa5e1c5000811a {
    pub f0: T56_Vec,
}
const _: () = { rt::check_layout::<T181_generated_f8fa5e1c5000811a>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T181_generated_f8fa5e1c5000811a, f0) == 0); };

/// `core::slice::sort::stable::partition::closure-1<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, core::slice::sort::order::ByKey<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, kongest::bbr3::delay::impl-Detector::on_ack::closure-1, core::time::Duration>, impl core::slice::sort::order::impl-Order-T-for-ByKey-a-T-F-K<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, core::time::Duration, kongest::bbr3::delay::impl-Detector::on_ack::closure-1, impl core::time::Duration::impl-Ord, impl core::ops::impl-Drop-for-T<core::time::Duration>, impl kongest::bbr3::delay::impl-Detector::on_ack::closure-1::FnMut>, core::slice::MutSlice<core::slot::Slot<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>>, non_null, usize>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T182_closure_1 {
    pub f0: T153_MutSlice,
    pub f1: *mut u8,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T182_closure_1>(rt::pick(16, 32), rt::pick(4, 8)); assert!(core::mem::offset_of!(T182_closure_1, f0) == 0); assert!(core::mem::offset_of!(T182_closure_1, f1) == rt::pick(8, 16)); assert!(core::mem::offset_of!(T182_closure_1, f2) == rt::pick(12, 24)); };

/// `core::slice::sort::merge::merge::closure-1<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, core::slice::sort::order::ByKey<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, kongest::bbr3::delay::impl-Detector::on_ack::closure-1, core::time::Duration>, impl core::slice::sort::order::impl-Order-T-for-ByKey-a-T-F-K<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, core::time::Duration, kongest::bbr3::delay::impl-Detector::on_ack::closure-1, impl core::time::Duration::impl-Ord, impl core::ops::impl-Drop-for-T<core::time::Duration>, impl kongest::bbr3::delay::impl-Detector::on_ack::closure-1::FnMut>, core::slice::MutSlice<core::slot::Slot<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>>, non_null, usize>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T183_closure_1 {
    pub f0: T153_MutSlice,
    pub f1: *mut u8,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T183_closure_1>(rt::pick(16, 32), rt::pick(4, 8)); assert!(core::mem::offset_of!(T183_closure_1, f0) == 0); assert!(core::mem::offset_of!(T183_closure_1, f1) == rt::pick(8, 16)); assert!(core::mem::offset_of!(T183_closure_1, f2) == rt::pick(12, 24)); };

/// `core::option::Option<usize>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T184_Option(rt::Blob<{ rt::pick(4, 8) }, { 2 }, false>);
const _: () = { rt::check_layout::<T184_Option>(rt::pick(8, 16), rt::pick(4, 8)); };

impl T184_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put_tag(start, 0, 4, 0, true); } else { rt::put_tag(start, 0, 8, 0, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: usize) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put(start, 4, f0); rt::put_tag(start, 0, 4, 1, true); } else { rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 1, true); }
        it
    }

}

impl rt::Enum for T184_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } }
    }
}

/// `generated_5515cc7a453fbe40<generated_5515cc7a453fbe40<core::slice::RefSlice<kongest::bbr3::delay::Point>, core::slice::RefSlice<kongest::bbr3::delay::Point>>, usize>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T185_generated_5515cc7a453fbe40 {
    pub f0: T151_generated_5515cc7a453fbe40,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T185_generated_5515cc7a453fbe40>(rt::pick(20, 40), rt::pick(4, 8)); assert!(core::mem::offset_of!(T185_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T185_generated_5515cc7a453fbe40, f1) == rt::pick(16, 32)); };

/// `generated_5515cc7a453fbe40<maybe_nan_f64, maybe_nan_f64>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T186_generated_5515cc7a453fbe40 {
    pub f0: f64,
    pub f1: f64,
}
const _: () = { rt::check_layout::<T186_generated_5515cc7a453fbe40>(16, 8); assert!(core::mem::offset_of!(T186_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T186_generated_5515cc7a453fbe40, f1) == 8); };

/// `core::slice::sort::insertion::insert_last::closure-1<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, core::slice::sort::order::ByKey<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, kongest::bbr3::delay::impl-Detector::on_ack::closure-1, core::time::Duration>, impl core::slice::sort::order::impl-Order-T-for-ByKey-a-T-F-K<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, core::time::Duration, kongest::bbr3::delay::impl-Detector::on_ack::closure-1, impl core::time::Duration::impl-Ord, impl core::ops::impl-Drop-for-T<core::time::Duration>, impl kongest::bbr3::delay::impl-Detector::on_ack::closure-1::FnMut>, non_null>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T187_closure_1 {
    pub f0: *mut u8,
}
const _: () = { rt::check_layout::<T187_closure_1>(rt::pick(4, 8), rt::pick(4, 8)); assert!(core::mem::offset_of!(T187_closure_1, f0) == 0); };

/// `generated_5515cc7a453fbe40<core::time::Duration, core::time::Duration>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T188_generated_5515cc7a453fbe40 {
    pub f0: T1_Duration,
    pub f1: T1_Duration,
}
const _: () = { rt::check_layout::<T188_generated_5515cc7a453fbe40>(32, 8); assert!(core::mem::offset_of!(T188_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T188_generated_5515cc7a453fbe40, f1) == 16); };

/// `generated_2ddfb47c19085556<usize, usize, usize>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T189_generated_2ddfb47c19085556 {
    pub f0: usize,
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T189_generated_2ddfb47c19085556>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T189_generated_2ddfb47c19085556, f0) == 0); assert!(core::mem::offset_of!(T189_generated_2ddfb47c19085556, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T189_generated_2ddfb47c19085556, f2) == rt::pick(8, 16)); };

/// `generated_f8fa5e1c5000811a<core::slice::MutSlice<core::slot::Slot<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T190_generated_f8fa5e1c5000811a {
    pub f0: T153_MutSlice,
}
const _: () = { rt::check_layout::<T190_generated_f8fa5e1c5000811a>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T190_generated_f8fa5e1c5000811a, f0) == 0); };

/// `generated_5515cc7a453fbe40<generated_5515cc7a453fbe40<u64, u64>, generated_5515cc7a453fbe40<u64, u64>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T191_generated_5515cc7a453fbe40 {
    pub f0: T113_generated_5515cc7a453fbe40,
    pub f1: T113_generated_5515cc7a453fbe40,
}
const _: () = { rt::check_layout::<T191_generated_5515cc7a453fbe40>(32, 8); assert!(core::mem::offset_of!(T191_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T191_generated_5515cc7a453fbe40, f1) == 16); };

/// `alloc::vec::Header<core::slot::Slot<kongest::bbr3::delay::Point>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T193_Header {
    pub f0: *mut u8,
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T193_Header>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T193_Header, f0) == 0); assert!(core::mem::offset_of!(T193_Header, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T193_Header, f2) == rt::pick(8, 16)); };

/// `alloc::vec::Vec<core::slot::Slot<kongest::bbr3::delay::Point>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T192_Vec {
    pub f0: T193_Header,
    pub f1: T15_Global,
}
const _: () = { rt::check_layout::<T192_Vec>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T192_Vec, f0) == 0); assert!(core::mem::offset_of!(T192_Vec, f1) == rt::pick(12, 24)); };

/// `generated_5515cc7a453fbe40<core::slice::MutSlice<core::slot::Slot<kongest::bbr3::delay::Point>>, core::slice::MutSlice<core::slot::Slot<kongest::bbr3::delay::Point>>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T194_generated_5515cc7a453fbe40 {
    pub f0: T173_MutSlice,
    pub f1: T173_MutSlice,
}
const _: () = { rt::check_layout::<T194_generated_5515cc7a453fbe40>(rt::pick(16, 32), rt::pick(4, 8)); assert!(core::mem::offset_of!(T194_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T194_generated_5515cc7a453fbe40, f1) == rt::pick(8, 16)); };

/// `alloc::vec::Header<core::slot::Slot<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T196_Header {
    pub f0: *mut u8,
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T196_Header>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T196_Header, f0) == 0); assert!(core::mem::offset_of!(T196_Header, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T196_Header, f2) == rt::pick(8, 16)); };

/// `alloc::vec::Vec<core::slot::Slot<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T195_Vec {
    pub f0: T196_Header,
    pub f1: T15_Global,
}
const _: () = { rt::check_layout::<T195_Vec>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T195_Vec, f0) == 0); assert!(core::mem::offset_of!(T195_Vec, f1) == rt::pick(12, 24)); };

/// `generated_5515cc7a453fbe40<core::slice::MutSlice<core::slot::Slot<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>>, core::slice::MutSlice<core::slot::Slot<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T197_generated_5515cc7a453fbe40 {
    pub f0: T153_MutSlice,
    pub f1: T153_MutSlice,
}
const _: () = { rt::check_layout::<T197_generated_5515cc7a453fbe40>(rt::pick(16, 32), rt::pick(4, 8)); assert!(core::mem::offset_of!(T197_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T197_generated_5515cc7a453fbe40, f1) == rt::pick(8, 16)); };

/// `generated_5515cc7a453fbe40<core::slice::MutSlice<core::slot::Slot<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>>, non_null>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T198_generated_5515cc7a453fbe40 {
    pub f0: T153_MutSlice,
    pub f1: *mut u8,
}
const _: () = { rt::check_layout::<T198_generated_5515cc7a453fbe40>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T198_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T198_generated_5515cc7a453fbe40, f1) == rt::pick(8, 16)); };

/// `generated_5515cc7a453fbe40<usize, usize>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T199_generated_5515cc7a453fbe40 {
    pub f0: usize,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T199_generated_5515cc7a453fbe40>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T199_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T199_generated_5515cc7a453fbe40, f1) == rt::pick(4, 8)); };

/// `generated_5515cc7a453fbe40<u128, u128>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T200_generated_5515cc7a453fbe40 {
    pub a0: [rt::Aligned16<()>; 0],
    pub f0: u128,
    pub a1: [rt::Aligned16<()>; 0],
    pub f1: u128,
}
const _: () = { rt::check_layout::<T200_generated_5515cc7a453fbe40>(32, 16); assert!(core::mem::offset_of!(T200_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T200_generated_5515cc7a453fbe40, f1) == 16); };

/// `facade::impl-Time::new`
pub unsafe fn f0_new(mut _0: u64, mut _1: u32) -> T0_Time {
    let mut _2: T0_Time;
    let mut _3: T1_Duration;
    let mut _4: u32;
    _4 = f71_min(_1, 999999999u32);
    _3 = f72_new(_0, _4);
    _2 = T0_Time { f0: _3 };
    return _2;
}

/// `facade::impl-Packet::new`
pub unsafe fn f1_new(mut _0: u64, mut _1: u64, mut _2: u64, mut _3: u64, mut _4: u32, mut _5: bool) -> T2_Packet {
    let mut _6: T2_Packet;
    let mut _7: T3_Packet;
    let mut _8: T4_Instant;
    let mut _9: T4_Instant;
    let mut _10: T5_Option;
    _8 = f73_from_nanos(_1);
    _9 = f73_from_nanos(_2);
    _10 = T5_Option::v0();
    _7 = T3_Packet { f0: _0, f1: _8, f2: _9, f3: _3, f4: _4, f5: _5, f6: _10 };
    _6 = T2_Packet { f0: _7 };
    return _6;
}

/// `facade::impl-Packet::delivered`
pub unsafe fn f2_delivered(mut _0: T2_Packet) -> u64 {
    let mut _1: *mut u8;
    let mut _2: u64;
    {
        let mut storage = core::mem::MaybeUninit::<T2_Packet>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<T2_Packet>().write(_0);
        _2 = _1.cast::<u64>().read();
        return _2;
    }
    rt::unreachable()
}

/// `facade::impl-Packet::delivered_time`
pub unsafe fn f3_delivered_time(mut _0: T2_Packet) -> u64 {
    let mut _1: *mut u8;
    let mut _2: u64;
    let mut _3: T4_Instant;
    {
        let mut storage = core::mem::MaybeUninit::<T2_Packet>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<T2_Packet>().write(_0);
        _3 = _1.wrapping_add(8).cast::<T4_Instant>().read();
        _2 = f74_to_nanos(_3);
        return _2;
    }
    rt::unreachable()
}

/// `facade::impl-Packet::first_send_time`
pub unsafe fn f4_first_send_time(mut _0: T2_Packet) -> u64 {
    let mut _1: *mut u8;
    let mut _2: u64;
    let mut _3: T4_Instant;
    {
        let mut storage = core::mem::MaybeUninit::<T2_Packet>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<T2_Packet>().write(_0);
        _3 = _1.wrapping_add(16).cast::<T4_Instant>().read();
        _2 = f74_to_nanos(_3);
        return _2;
    }
    rt::unreachable()
}

/// `facade::impl-Packet::lost`
pub unsafe fn f5_lost(mut _0: T2_Packet) -> u64 {
    let mut _1: *mut u8;
    let mut _2: u64;
    {
        let mut storage = core::mem::MaybeUninit::<T2_Packet>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<T2_Packet>().write(_0);
        _2 = _1.wrapping_add(24).cast::<u64>().read();
        return _2;
    }
    rt::unreachable()
}

/// `facade::impl-Packet::tx_in_flight`
pub unsafe fn f6_tx_in_flight(mut _0: T2_Packet) -> u32 {
    let mut _1: *mut u8;
    let mut _2: u32;
    {
        let mut storage = core::mem::MaybeUninit::<T2_Packet>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<T2_Packet>().write(_0);
        _2 = _1.wrapping_add(32).cast::<u32>().read();
        return _2;
    }
    rt::unreachable()
}

/// `facade::impl-Packet::is_app_limited`
pub unsafe fn f7_is_app_limited(mut _0: T2_Packet) -> bool {
    let mut _1: *mut u8;
    let mut _2: bool;
    {
        let mut storage = core::mem::MaybeUninit::<T2_Packet>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<T2_Packet>().write(_0);
        _2 = _1.wrapping_add(36).cast::<bool>().read();
        return _2;
    }
    rt::unreachable()
}

/// `facade::impl-Delivery::new`
pub unsafe fn f8_new() -> T8_Delivery {
    let mut _0: T8_Delivery;
    let mut _1: T9_Delivery;
    _1 = f75_default();
    _0 = T8_Delivery { f0: _1 };
    return _0;
}

/// `facade::impl-Delivery::duplicate`
pub unsafe fn f9_duplicate(mut _0: *mut u8) -> T8_Delivery {
    let mut _1: T8_Delivery;
    let mut _2: T9_Delivery;
    let mut _3: *mut u8;
    _3 = _0;
    _2 = f76_clone(_3);
    _1 = T8_Delivery { f0: _2 };
    return _1;
}

/// `facade::impl-Delivery::on_sent`
pub unsafe fn f10_on_sent(mut _0: *mut u8, mut _1: u64, mut _2: u16, mut _3: u64) -> T2_Packet {
    let mut _4: T2_Packet;
    let mut _5: T3_Packet;
    let mut _7: *mut u8;
    let mut _8: T73_Sent;
    let mut _9: T4_Instant;
    _9 = f73_from_nanos(_1);
    _8 = f77_new(_9, _2, _3);
    _7 = _0;
    _5 = f78_on_sent(_7, _8);
    _4 = T2_Packet { f0: _5 };
    return _4;
}

/// `facade::impl-Delivery::on_acked`
pub unsafe fn f11_on_acked(mut _0: *mut u8, mut _1: u64, mut _2: u64, mut _3: u16) -> () {
    let mut _4: T42_Acked;
    let mut _5: T4_Instant;
    let mut _6: T3_Packet;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: T4_Instant;
    let mut _12: T75_RefSlice;
    let mut _13: *mut u8;
    let mut _14: *mut u8;
    let mut _15: *mut u8;
    let mut _16: T1_Duration;
    let mut _17: ();
    let mut _18: [T42_Acked; 1];
    let mut _19: T74_Ack;
    let mut _22: usize;
    _5 = f73_from_nanos(_2);
    _6 = f79_default();
    _4 = f80_new(_5, _3, _6);
    {
        let mut storage = core::mem::MaybeUninit::<T74_Ack>::uninit();
        _10 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<[T42_Acked; 1]>::uninit();
            _15 = (&raw mut storage).cast::<u8>();
            _11 = f73_from_nanos(_1);
            _18 = [_4];
            _15.cast::<[T42_Acked; 1]>().write(_18);
            _14 = _15;
            _13 = _14;
            _22 = 1usize;
            _12 = T75_RefSlice { f0: _13, f1: _22 };
            _16 = f81_ZERO();
            _19 = f82_new(_11, _12, 0u64, _16);
            _10.cast::<T74_Ack>().write(_19);
            _9 = _10;
            _8 = _0;
            _17 = f83_on_ack(_8, _9);
        }
    }
    return ();
}

/// `facade::impl-Delivery::on_lost`
pub unsafe fn f12_on_lost(mut _0: *mut u8, mut _1: u16) -> () {
    let mut _2: T78_Lost;
    let mut _3: T4_Instant;
    let mut _4: T3_Packet;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: T4_Instant;
    let mut _10: T77_RefSlice;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: *mut u8;
    let mut _14: ();
    let mut _15: [T78_Lost; 1];
    let mut _16: T76_Loss;
    let mut _19: usize;
    _3 = f84_ZERO();
    _4 = f79_default();
    _2 = f85_new(_3, _1, _4);
    {
        let mut storage = core::mem::MaybeUninit::<T76_Loss>::uninit();
        _8 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<[T78_Lost; 1]>::uninit();
            _13 = (&raw mut storage).cast::<u8>();
            _9 = f84_ZERO();
            _15 = [_2];
            _13.cast::<[T78_Lost; 1]>().write(_15);
            _12 = _13;
            _11 = _12;
            _19 = 1usize;
            _10 = T77_RefSlice { f0: _11, f1: _19 };
            _16 = f86_new(_9, _10, 0u64);
            _8.cast::<T76_Loss>().write(_16);
            _7 = _8;
            _6 = _0;
            _14 = f87_on_loss(_6, _7);
        }
    }
    return ();
}

/// `facade::impl-Delivery::mark_app_limited`
pub unsafe fn f13_mark_app_limited(mut _0: *mut u8, mut _1: u64) -> () {
    let mut _2: *mut u8;
    let mut _3: ();
    _2 = _0;
    _3 = f88_mark_app_limited(_2, _1);
    return ();
}

/// `facade::impl-Delivery::delivered`
pub unsafe fn f14_delivered(mut _0: *mut u8) -> u64 {
    let mut _1: u64;
    let mut _2: *mut u8;
    _2 = _0;
    _1 = f89_delivered(_2);
    return _1;
}

/// `facade::impl-Delivery::delivered_time`
pub unsafe fn f15_delivered_time(mut _0: *mut u8) -> T11_Option {
    let mut _1: T11_Option;
    let mut _2: T10_Option;
    let mut _3: *mut u8;
    _3 = _0;
    _2 = f90_delivered_time(_3);
    _1 = f91_at(_2);
    return _1;
}

/// `facade::impl-Delivery::first_send_time`
pub unsafe fn f16_first_send_time(mut _0: *mut u8) -> T11_Option {
    let mut _1: T11_Option;
    let mut _2: T10_Option;
    let mut _3: *mut u8;
    _3 = _0;
    _2 = f92_first_send_time(_3);
    _1 = f91_at(_2);
    return _1;
}

/// `facade::impl-Delivery::lost`
pub unsafe fn f17_lost(mut _0: *mut u8) -> u64 {
    let mut _1: u64;
    let mut _2: *mut u8;
    _2 = _0;
    _1 = f93_lost(_2);
    return _1;
}

/// `facade::impl-Delivery::is_app_limited`
pub unsafe fn f18_is_app_limited(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _2: *mut u8;
    _2 = _0;
    _1 = f94_is_app_limited(_2);
    return _1;
}

/// `facade::impl-Losses::new`
pub unsafe fn f19_new() -> T12_Losses {
    let mut _0: T12_Losses;
    let mut _1: T13_Vec;
    _1 = f95_new();
    _0 = T12_Losses { f0: _1 };
    return _0;
}

/// `facade::impl-Losses::push`
pub unsafe fn f20_push(mut _0: *mut u8, mut _1: u64, mut _2: u16, mut _3: T2_Packet) -> () {
    let mut _5: *mut u8;
    let mut _6: T78_Lost;
    let mut _7: T4_Instant;
    let mut _8: ();
    let mut _9: T3_Packet;
    _7 = f73_from_nanos(_1);
    _9 = _3.f0;
    _6 = f85_new(_7, _2, _9);
    _5 = _0;
    _8 = f96_push(_5, _6);
    return ();
}

/// `facade::impl-Metrics::ssthresh`
pub unsafe fn f21_ssthresh(mut _0: T16_Metrics) -> T11_Option {
    let mut _1: T11_Option;
    _1 = _0.f0;
    return _1;
}

/// `facade::impl-Metrics::pacing_rate`
pub unsafe fn f22_pacing_rate(mut _0: T16_Metrics) -> T11_Option {
    let mut _1: T11_Option;
    _1 = _0.f1;
    return _1;
}

/// `facade::impl-Metrics::bandwidth_estimate`
pub unsafe fn f23_bandwidth_estimate(mut _0: T16_Metrics) -> T11_Option {
    let mut _1: T11_Option;
    _1 = _0.f2;
    return _1;
}

/// `facade::impl-Metrics::probe_inflight`
pub unsafe fn f24_probe_inflight(mut _0: T16_Metrics) -> T11_Option {
    let mut _1: T11_Option;
    _1 = _0.f3;
    return _1;
}

/// `facade::impl-Path::new`
pub unsafe fn f25_new(mut _0: u64, mut _1: u16, mut _2: T0_Time, mut _3: u64) -> T17_Path {
    let mut _4: T17_Path;
    let mut _5: *mut u8;
    let mut _6: T4_Instant;
    let mut _7: T1_Duration;
    let mut _8: T18_Init;
    let mut _9: T18_Init;
    {
        let mut storage = core::mem::MaybeUninit::<T18_Init>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _6 = f73_from_nanos(_0);
        _7 = _2.f0;
        _8 = f97_new(_6, _1, _7);
        _5.cast::<T18_Init>().write(_8);
        _5.wrapping_add(32).cast::<u64>().write(_3);
        _9 = _5.cast::<T18_Init>().read();
        _4 = T17_Path { f0: _9 };
    }
    return _4;
}

/// `facade::impl-Bbr3::new`
pub unsafe fn f26_new(mut _0: u64, mut _1: bool, mut _2: bool, mut _3: T17_Path) -> T19_Bbr3 {
    let mut _4: T19_Bbr3;
    let mut _5: *mut u8;
    let mut _6: T79_Config;
    let mut _7: T79_Config;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: *mut u8;
    let mut _12: T20_Bbr3;
    let mut _13: T80_Arc;
    let mut _14: T79_Config;
    let mut _15: T18_Init;
    {
        let mut storage = core::mem::MaybeUninit::<T79_Config>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        if _1 {
            _6 = f98_kbr();
            _5.cast::<T79_Config>().write(_6);
        } else {
            _7 = f99_default();
            _5.cast::<T79_Config>().write(_7);
        }
        _9 = _5;
        _8 = f100_initial_window(_9, _0);
        _11 = _5;
        _10 = f101_delay_bound(_11, _2);
        _14 = _5.cast::<T79_Config>().read();
        _13 = f102_new(_14);
        _15 = _3.f0;
        _12 = f103_new(_13, _15);
        _4 = T19_Bbr3 { f0: _12 };
    }
    return _4;
}

/// `facade::impl-Bbr3::duplicate`
pub unsafe fn f27_duplicate(mut _0: *mut u8) -> T19_Bbr3 {
    let mut _1: T19_Bbr3;
    let mut _2: T20_Bbr3;
    let mut _3: *mut u8;
    _3 = _0;
    _2 = f104_clone(_3);
    _1 = T19_Bbr3 { f0: _2 };
    return _1;
}

/// `facade::impl-Bbr3::on_sent`
pub unsafe fn f28_on_sent(mut _0: *mut u8, mut _1: u64, mut _2: u16, mut _3: u64, mut _4: bool) -> () {
    let mut _5: *mut u8;
    let mut _6: T3_Packet;
    let mut _7: u64;
    let mut _8: T4_Instant;
    let mut _9: T4_Instant;
    let mut _10: u64;
    let mut _11: u32;
    let mut _12: T5_Option;
    let mut _13: T3_Packet;
    let mut _15: *mut u8;
    let mut _16: T73_Sent;
    let mut _17: T4_Instant;
    let mut _18: *mut u8;
    let mut _19: ();
    {
        let mut storage = core::mem::MaybeUninit::<T3_Packet>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _6 = f79_default();
        _7 = _6.f0;
        _8 = _6.f1;
        _9 = _6.f2;
        _10 = _6.f3;
        _11 = _6.f4;
        _12 = _6.f6;
        _13 = T3_Packet { f0: _7, f1: _8, f2: _9, f3: _10, f4: _11, f5: _4, f6: _12 };
        _5.cast::<T3_Packet>().write(_13);
        _17 = f73_from_nanos(_1);
        _16 = f77_new(_17, _2, _3);
        _18 = _5;
        _15 = _0;
        _19 = f105_on_sent(_15, _16, _18);
    }
    return ();
}

/// `facade::impl-Bbr3::on_acked`
pub unsafe fn f29_on_acked(mut _0: *mut u8, mut _1: u64, mut _2: u16, mut _3: T2_Packet, mut _4: T64_Option) -> () {
    let mut _5: *mut u8;
    let mut _6: T4_Instant;
    let mut _7: T3_Packet;
    let mut _8: T42_Acked;
    let mut _9: T37_Option;
    let mut _10: T64_Option;
    let mut _11: T81_closure_1;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _14: T42_Acked;
    {
        let mut storage = core::mem::MaybeUninit::<T42_Acked>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _6 = f73_from_nanos(_1);
        _7 = _3.f0;
        _8 = f80_new(_6, _2, _7);
        _5.cast::<T42_Acked>().write(_8);
        _10 = _4;
        _11 = T81_closure_1 {  };
        _9 = f106_map(_10, _11);
        _5.wrapping_add(56).cast::<T37_Option>().write(_9);
        _12 = _0;
        _14 = _5.cast::<T42_Acked>().read();
        _13 = f107_on_acked(_12, _14);
    }
    return ();
}

/// `facade::impl-Bbr3::on_ack`
pub unsafe fn f30_on_ack(mut _0: *mut u8, mut _1: u64, mut _2: u64, mut _3: bool, mut _4: *mut u8) -> () {
    let mut _6: *mut u8;
    let mut _7: T4_Instant;
    let mut _8: *mut u8;
    let mut _9: ();
    _7 = f73_from_nanos(_1);
    _8 = _4;
    _6 = _0;
    _9 = f108_finish_ack(_6, _7, _2, _3, _8);
    return ();
}

/// `facade::impl-Bbr3::on_loss`
pub unsafe fn f31_on_loss(mut _0: *mut u8, mut _1: u64, mut _2: *mut u8, mut _3: u64, mut _4: bool, mut _5: *mut u8) -> () {
    let mut _7: *mut u8;
    let mut _8: T76_Loss;
    let mut _9: *mut u8;
    let mut _10: ();
    _8 = f109_loss(_2, _1, _3, _4);
    _9 = _5;
    _7 = _0;
    _10 = f110_on_loss(_7, _8, _9);
    return ();
}

/// `facade::impl-Bbr3::on_ce`
pub unsafe fn f32_on_ce(mut _0: *mut u8, mut _1: u64, mut _2: u64) -> () {
    let mut _4: *mut u8;
    let mut _5: T82_Ce;
    let mut _6: T4_Instant;
    let mut _7: T4_Instant;
    let mut _8: ();
    _6 = f73_from_nanos(_1);
    _7 = f73_from_nanos(_2);
    _5 = f111_new(_6, _7);
    _4 = _0;
    _8 = f112_on_ce(_4, _5);
    return ();
}

/// `facade::impl-Bbr3::on_spurious_loss`
pub unsafe fn f33_on_spurious_loss(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: ();
    _1 = _0;
    _2 = f113_on_spurious_loss(_1);
    return ();
}

/// `facade::impl-Bbr3::on_cwnd_limited`
pub unsafe fn f34_on_cwnd_limited(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: ();
    _1 = _0;
    _2 = f114_on_cwnd_limited(_1);
    return ();
}

/// `facade::impl-Bbr3::on_app_limited`
pub unsafe fn f35_on_app_limited(mut _0: *mut u8, mut _1: u64, mut _2: *mut u8) -> () {
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: ();
    _5 = _2;
    _4 = _0;
    _6 = f115_on_app_limited(_4, _1, _5);
    return ();
}

/// `facade::impl-Bbr3::on_probe_filled`
pub unsafe fn f36_on_probe_filled(mut _0: *mut u8, mut _1: u64, mut _2: *mut u8) -> () {
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: ();
    _5 = _2;
    _4 = _0;
    _6 = f116_on_probe_filled(_4, _1, _5);
    return ();
}

/// `facade::impl-Bbr3::on_mtu_update`
pub unsafe fn f37_on_mtu_update(mut _0: *mut u8, mut _1: u16) -> () {
    let mut _2: *mut u8;
    let mut _3: ();
    _2 = _0;
    _3 = f117_on_mtu_update(_2, _1);
    return ();
}

/// `facade::impl-Bbr3::on_ack_frequency_update`
pub unsafe fn f38_on_ack_frequency_update(mut _0: *mut u8, mut _1: u64, mut _2: T0_Time) -> () {
    let mut _4: *mut u8;
    let mut _5: T1_Duration;
    let mut _6: ();
    _5 = _2.f0;
    _4 = _0;
    _6 = f118_on_ack_frequency_update(_4, _1, _5);
    return ();
}

/// `facade::impl-Bbr3::needs_dense_acks`
pub unsafe fn f39_needs_dense_acks(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _2: *mut u8;
    _2 = _0;
    _1 = f119_needs_dense_acks(_2);
    return _1;
}

/// `facade::impl-Bbr3::window`
pub unsafe fn f40_window(mut _0: *mut u8) -> u64 {
    let mut _1: u64;
    let mut _2: *mut u8;
    _2 = _0;
    _1 = f120_window(_2);
    return _1;
}

/// `facade::impl-Bbr3::pace`
pub unsafe fn f41_pace(mut _0: *mut u8, mut _1: u64, mut _2: u64) -> T11_Option {
    let mut _3: T11_Option;
    let mut _4: T10_Option;
    let mut _6: *mut u8;
    let mut _7: T4_Instant;
    _7 = f73_from_nanos(_1);
    _6 = _0;
    _4 = f121_pace(_6, _7, _2);
    _3 = f91_at(_4);
    return _3;
}

/// `facade::impl-Bbr3::burst`
pub unsafe fn f42_burst(mut _0: *mut u8) -> T11_Option {
    let mut _1: T11_Option;
    let mut _2: *mut u8;
    _2 = _0;
    _1 = f122_burst(_2);
    return _1;
}

/// `facade::impl-Bbr3::metrics`
pub unsafe fn f43_metrics(mut _0: *mut u8) -> T16_Metrics {
    let mut _1: T16_Metrics;
    let mut _2: T83_Metrics;
    let mut _3: *mut u8;
    _3 = _0;
    _2 = f123_metrics(_3);
    _1 = f124_of(_2);
    return _1;
}

/// `facade::impl-Cubic::new`
pub unsafe fn f44_new(mut _0: u64, mut _1: T17_Path) -> T65_Cubic {
    let mut _2: T65_Cubic;
    let mut _3: *mut u8;
    let mut _4: T84_Config;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: T66_Cubic;
    let mut _8: T85_Arc;
    let mut _9: T84_Config;
    let mut _10: T18_Init;
    {
        let mut storage = core::mem::MaybeUninit::<T84_Config>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        _4 = f125_default();
        _3.cast::<T84_Config>().write(_4);
        _6 = _3;
        _5 = f126_initial_window(_6, _0);
        _9 = _3.cast::<T84_Config>().read();
        _8 = f127_new(_9);
        _10 = _1.f0;
        _7 = f128_new(_8, _10);
        _2 = T65_Cubic { f0: _7 };
    }
    return _2;
}

/// `facade::impl-Cubic::duplicate`
pub unsafe fn f45_duplicate(mut _0: *mut u8) -> T65_Cubic {
    let mut _1: T65_Cubic;
    let mut _2: T66_Cubic;
    let mut _3: *mut u8;
    _3 = _0;
    _2 = f129_clone(_3);
    _1 = T65_Cubic { f0: _2 };
    return _1;
}

/// `facade::impl-Cubic::on_sent`
pub unsafe fn f46_on_sent(mut _0: *mut u8, mut _1: u64, mut _2: u16, mut _3: u64) -> () {
    let mut _4: *mut u8;
    let mut _5: T3_Packet;
    let mut _7: *mut u8;
    let mut _8: T73_Sent;
    let mut _9: T4_Instant;
    let mut _10: *mut u8;
    let mut _11: ();
    {
        let mut storage = core::mem::MaybeUninit::<T3_Packet>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _5 = f79_default();
        _4.cast::<T3_Packet>().write(_5);
        _9 = f73_from_nanos(_1);
        _8 = f77_new(_9, _2, _3);
        _10 = _4;
        _7 = _0;
        _11 = f130_on_sent(_7, _8, _10);
    }
    return ();
}

/// `facade::impl-Cubic::on_ack`
pub unsafe fn f47_on_ack(mut _0: *mut u8, mut _1: T0_Time) -> () {
    let mut _3: *mut u8;
    let mut _4: T1_Duration;
    let mut _5: ();
    _4 = _1.f0;
    _3 = _0;
    _5 = f131_on_rtt(_3, _4);
    return ();
}

/// `facade::impl-Cubic::on_acked`
pub unsafe fn f48_on_acked(mut _0: *mut u8, mut _1: u64, mut _2: u64, mut _3: u16, mut _4: bool) -> () {
    let mut _6: *mut u8;
    let mut _7: T4_Instant;
    let mut _8: T4_Instant;
    let mut _9: u64;
    let mut _10: ();
    _7 = f73_from_nanos(_1);
    _8 = f73_from_nanos(_2);
    _9 = f132_into(_3);
    _6 = _0;
    _10 = f133_on_acked(_6, _7, _8, _9, _4);
    return ();
}

/// `facade::impl-Cubic::on_loss`
pub unsafe fn f49_on_loss(mut _0: *mut u8, mut _1: u64, mut _2: *mut u8, mut _3: bool) -> () {
    let mut _5: *mut u8;
    let mut _6: T76_Loss;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: ();
    let mut _10: T9_Delivery;
    let mut _11: *mut u8;
    let mut _15: ();
    {
        let mut storage = core::mem::MaybeUninit::<T9_Delivery>::uninit();
        _8 = (&raw mut storage).cast::<u8>();
        _6 = f109_loss(_2, _1, 0u64, _3);
        _10 = f75_default();
        _8.cast::<T9_Delivery>().write(_10);
        _7 = _8;
        _5 = _0;
        _9 = f134_on_loss(_5, _6, _7);
        _11 = _8;
        _15 = f135_drop(_11);
    }
    return ();
}

/// `facade::impl-Cubic::on_ce`
pub unsafe fn f50_on_ce(mut _0: *mut u8, mut _1: u64, mut _2: u64) -> () {
    let mut _4: *mut u8;
    let mut _5: T82_Ce;
    let mut _6: T4_Instant;
    let mut _7: T4_Instant;
    let mut _8: ();
    _6 = f73_from_nanos(_1);
    _7 = f73_from_nanos(_2);
    _5 = f111_new(_6, _7);
    _4 = _0;
    _8 = f136_on_ce(_4, _5);
    return ();
}

/// `facade::impl-Cubic::on_spurious_loss`
pub unsafe fn f51_on_spurious_loss(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: ();
    _1 = _0;
    _2 = f137_on_spurious_loss(_1);
    return ();
}

/// `facade::impl-Cubic::on_mtu_update`
pub unsafe fn f52_on_mtu_update(mut _0: *mut u8, mut _1: u16) -> () {
    let mut _2: *mut u8;
    let mut _3: ();
    _2 = _0;
    _3 = f138_on_mtu_update(_2, _1);
    return ();
}

/// `facade::impl-Cubic::needs_dense_acks`
pub unsafe fn f53_needs_dense_acks(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _2: *mut u8;
    _2 = _0;
    _1 = f139_needs_dense_acks(_2);
    return _1;
}

/// `facade::impl-Cubic::window`
pub unsafe fn f54_window(mut _0: *mut u8) -> u64 {
    let mut _1: u64;
    let mut _2: *mut u8;
    _2 = _0;
    _1 = f140_window(_2);
    return _1;
}

/// `facade::impl-Cubic::pace`
pub unsafe fn f55_pace(mut _0: *mut u8, mut _1: u64, mut _2: u64) -> T11_Option {
    let mut _3: T11_Option;
    let mut _4: T10_Option;
    let mut _6: *mut u8;
    let mut _7: T4_Instant;
    _7 = f73_from_nanos(_1);
    _6 = _0;
    _4 = f141_pace(_6, _7, _2);
    _3 = f91_at(_4);
    return _3;
}

/// `facade::impl-Cubic::metrics`
pub unsafe fn f56_metrics(mut _0: *mut u8) -> T16_Metrics {
    let mut _1: T16_Metrics;
    let mut _2: T83_Metrics;
    let mut _3: *mut u8;
    _3 = _0;
    _2 = f142_metrics(_3);
    _1 = f124_of(_2);
    return _1;
}

/// `facade::impl-Pacer::new`
pub unsafe fn f57_new(mut _0: u64, mut _1: T0_Time, mut _2: u64) -> T69_Pacer {
    let mut _3: T69_Pacer;
    let mut _4: T70_Pacer;
    let mut _5: T1_Duration;
    let mut _6: T4_Instant;
    _5 = _1.f0;
    _6 = f73_from_nanos(_2);
    _4 = f143_new(_0, _5, _6);
    _3 = T69_Pacer { f0: _4 };
    return _3;
}

/// `facade::impl-Pacer::duplicate`
pub unsafe fn f58_duplicate(mut _0: *mut u8) -> T69_Pacer {
    let mut _1: T69_Pacer;
    let mut _2: T70_Pacer;
    let mut _3: *mut u8;
    _3 = _0;
    _2 = f144_clone(_3);
    _1 = T69_Pacer { f0: _2 };
    return _1;
}

/// `facade::impl-Pacer::set`
pub unsafe fn f59_set(mut _0: *mut u8, mut _1: u64, mut _2: T0_Time, mut _3: u64) -> () {
    let mut _5: *mut u8;
    let mut _6: T1_Duration;
    let mut _7: T4_Instant;
    let mut _8: ();
    _6 = _2.f0;
    _7 = f73_from_nanos(_3);
    _5 = _0;
    _8 = f145_set(_5, _1, _6, _7);
    return ();
}

/// `facade::impl-Pacer::available`
pub unsafe fn f60_available(mut _0: *mut u8, mut _1: u64) -> u64 {
    let mut _2: u64;
    let mut _4: *mut u8;
    let mut _5: T4_Instant;
    _5 = f73_from_nanos(_1);
    _4 = _0;
    _2 = f146_available(_4, _5);
    return _2;
}

/// `facade::impl-Pacer::capacity`
pub unsafe fn f61_capacity(mut _0: *mut u8) -> u64 {
    let mut _1: u64;
    let mut _2: *mut u8;
    _2 = _0;
    _1 = f147_capacity(_2);
    return _1;
}

/// `facade::impl-Pacer::preempt`
pub unsafe fn f62_preempt(mut _0: *mut u8, mut _1: u64) -> () {
    let mut _3: *mut u8;
    let mut _4: T4_Instant;
    let mut _5: ();
    _4 = f73_from_nanos(_1);
    _3 = _0;
    _5 = f148_preempt(_3, _4);
    return ();
}

/// `facade::impl-Pacer::cancel_wait`
pub unsafe fn f63_cancel_wait(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: ();
    _1 = _0;
    _2 = f149_cancel_wait(_1);
    return ();
}

/// `facade::impl-Pacer::take`
pub unsafe fn f64_take(mut _0: *mut u8, mut _1: u64, mut _2: u64) -> bool {
    let mut _3: bool;
    let mut _5: *mut u8;
    let mut _6: T4_Instant;
    _6 = f73_from_nanos(_2);
    _5 = _0;
    _3 = f150_take(_5, _1, _6);
    return _3;
}

/// `facade::impl-Pacer::ready_at`
pub unsafe fn f65_ready_at(mut _0: *mut u8, mut _1: u64, mut _2: u64) -> T11_Option {
    let mut _3: T11_Option;
    let mut _4: T10_Option;
    let mut _6: *mut u8;
    let mut _7: T4_Instant;
    _7 = f73_from_nanos(_2);
    _6 = _0;
    _4 = f151_ready_at(_6, _1, _7);
    _3 = f91_at(_4);
    return _3;
}

/// `facade::Delivery::impl-Drop::drop`
#[inline]
pub unsafe fn f66_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f135_drop(_1);
    return ();
}

/// `facade::Losses::impl-Drop::drop`
#[inline]
pub unsafe fn f67_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f152_drop(_1);
    return ();
}

/// `facade::Bbr3::impl-Drop::drop`
#[inline]
pub unsafe fn f68_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f153_drop(_1);
    return ();
}

/// `facade::Cubic::impl-Drop::drop`
#[inline]
pub unsafe fn f69_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f154_drop(_1);
    return ();
}

/// `facade::Pacer::impl-Drop::drop`
#[inline]
pub unsafe fn f70_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f155_drop(_1);
    return ();
}

/// `core::cmp::Ord::min<u32, impl core::cmp::scalars::impl-Ord-for-u32, impl core::ops::impl-Drop-for-T<u32>>`
pub unsafe fn f71_min(mut _0: u32, mut _1: u32) -> u32 {
    let mut _2: u32;
    _2 = f156_min(_0, _1);
    return _2;
}

/// `core::time::impl-Duration::new`
#[inline]
pub unsafe fn f72_new(mut _0: u64, mut _1: u32) -> T1_Duration {
    let mut _2: T1_Duration;
    let mut _3: T1_Duration;
    let mut _4: T37_Option;
    let mut _5: u64;
    let mut _6: T87_RefStr;
    let mut _7: *mut u8;
    let mut _8: T86_RefSlice;
    let mut _9: T89_generated_7f443bcd057b90f4;
    let mut _10: T88_Location;
    let mut _13: usize;
    let mut _14: u32;
    'b0: {
        'b1: {
            _5 = _1 as u64;
            _4 = f157_carried(_0, _5);
            _14 = rt::Enum::variant_of(&_4);
            match _14 as u32 {
                1 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _3 = rt::field::<_, T1_Duration>(&_4, 1, 8);
            break 'b0;
        }
        _7 = S0_string_0.get();
        _13 = 22usize;
        _8 = T86_RefSlice { f0: _7, f1: _13 };
        _6 = T87_RefStr { f0: _8 };
        _10 = T88_Location::v0();
        _9 = f158_abort(_6, _10);
        rt::unreachable();
    }
    _2 = _3;
    return _2;
}

/// `kio::clock::impl-Instant::from_nanos`
pub unsafe fn f73_from_nanos(mut _0: u64) -> T4_Instant {
    let mut _1: T4_Instant;
    _1 = T4_Instant { f0: _0 };
    return _1;
}

/// `kio::clock::impl-Instant::to_nanos`
pub unsafe fn f74_to_nanos(mut _0: T4_Instant) -> u64 {
    let mut _1: u64;
    _1 = _0.f0;
    return _1;
}

/// `kongest::rate::Delivery::impl-Default::default`
#[inline]
pub unsafe fn f75_default() -> T9_Delivery {
    let mut _0: T9_Delivery;
    let mut _1: u64;
    let mut _2: T10_Option;
    let mut _3: T10_Option;
    let mut _4: u64;
    let mut _5: u64;
    _1 = f159_default();
    _2 = f160_default();
    _3 = f160_default();
    _4 = f159_default();
    _5 = f159_default();
    _0 = T9_Delivery { f0: _1, f1: _2, f2: _3, f3: _4, f4: _5 };
    return _0;
}

/// `kongest::rate::Delivery::impl-Clone::clone`
#[inline]
pub unsafe fn f76_clone(mut _0: *mut u8) -> T9_Delivery {
    let mut _1: *mut u8;
    let mut _2: u64;
    let mut _3: *mut u8;
    let mut _4: T10_Option;
    let mut _5: *mut u8;
    let mut _6: T10_Option;
    let mut _7: *mut u8;
    let mut _8: u64;
    let mut _9: *mut u8;
    let mut _10: u64;
    let mut _11: T9_Delivery;
    _1 = _0;
    _2 = f161_clone(_1);
    _3 = _0.wrapping_add(8);
    _4 = f162_clone(_3);
    _5 = _0.wrapping_add(24);
    _6 = f162_clone(_5);
    _7 = _0.wrapping_add(40);
    _8 = f161_clone(_7);
    _9 = _0.wrapping_add(48);
    _10 = f161_clone(_9);
    _11 = T9_Delivery { f0: _2, f1: _4, f2: _6, f3: _8, f4: _10 };
    return _11;
}

/// `kongest::impl-Sent::new`
pub unsafe fn f77_new(mut _0: T4_Instant, mut _1: u16, mut _2: u64) -> T73_Sent {
    let mut _3: T73_Sent;
    _3 = T73_Sent { f0: _0, f1: _1, f2: _2 };
    return _3;
}

/// `kongest::rate::impl-Delivery::on_sent`
pub unsafe fn f78_on_sent(mut _0: *mut u8, mut _1: T73_Sent) -> T3_Packet {
    let mut _2: T3_Packet;
    let mut _3: bool;
    let mut _4: u64;
    let mut _5: u64;
    let mut _6: u16;
    let mut _7: T10_Option;
    let mut _8: T4_Instant;
    let mut _9: T10_Option;
    let mut _10: T4_Instant;
    let mut _11: u64;
    let mut _12: T4_Instant;
    let mut _13: T10_Option;
    let mut _14: T4_Instant;
    let mut _15: T10_Option;
    let mut _16: u64;
    let mut _17: u32;
    let mut _18: u64;
    let mut _19: u64;
    let mut _20: u64;
    let mut _21: bool;
    let mut _22: T5_Option;
    let mut _23: T4_Instant;
    let mut _24: T4_Instant;
    let mut _25: u64;
    _4 = _1.f2;
    _6 = _1.f1;
    _5 = f163_from(_6);
    _3 = _4 <= _5;
    if _3 {
        _8 = _1.f0;
        _7 = T10_Option::v1(_8);
        _0.wrapping_add(24).cast::<T10_Option>().write(_7);
        _10 = _1.f0;
        _9 = T10_Option::v1(_10);
        _0.wrapping_add(8).cast::<T10_Option>().write(_9);
    }
    _11 = _0.cast::<u64>().read();
    _13 = _0.wrapping_add(8).cast::<T10_Option>().read();
    _23 = _1.f0;
    _12 = f164_unwrap_or(_13, _23);
    _15 = _0.wrapping_add(24).cast::<T10_Option>().read();
    _24 = _1.f0;
    _14 = f164_unwrap_or(_15, _24);
    _16 = _0.wrapping_add(48).cast::<u64>().read();
    _19 = _1.f2;
    _20 = 4294967295u32 as u64;
    _18 = f165_min(_19, _20);
    _17 = rt::exact!(_18, u64, u32);
    _25 = _0.wrapping_add(40).cast::<u64>().read();
    _21 = _25 != 0u64;
    _22 = T5_Option::v0();
    _2 = T3_Packet { f0: _11, f1: _12, f2: _14, f3: _16, f4: _17, f5: _21, f6: _22 };
    return _2;
}

/// `kongest::rate::impl-Default-for-Packet::default`
pub unsafe fn f79_default() -> T3_Packet {
    let mut _0: T3_Packet;
    let mut _1: T4_Instant;
    let mut _2: T4_Instant;
    let mut _3: T5_Option;
    _1 = f84_ZERO();
    _2 = f84_ZERO();
    _3 = T5_Option::v0();
    _0 = T3_Packet { f0: 0u64, f1: _1, f2: _2, f3: 0u64, f4: 0u32, f5: false, f6: _3 };
    return _0;
}

/// `kongest::impl-Acked::new`
pub unsafe fn f80_new(mut _0: T4_Instant, mut _1: u16, mut _2: T3_Packet) -> T42_Acked {
    let mut _3: T42_Acked;
    let mut _4: T4_Instant;
    let mut _5: T3_Packet;
    let mut _6: T37_Option;
    _4 = _0;
    _5 = _2;
    _6 = T37_Option::v0();
    _3 = T42_Acked { f0: _4, f1: _1, f2: _5, f3: _6 };
    return _3;
}

/// `core::time::impl-Duration::ZERO`
#[inline]
pub unsafe fn f81_ZERO() -> T1_Duration {
    let mut _0: T1_Duration;
    _0 = T1_Duration { f0: 0u64, f1: 0u32 };
    return _0;
}

/// `kongest::impl-Ack-a::new`
pub unsafe fn f82_new(mut _0: T4_Instant, mut _1: T75_RefSlice, mut _2: u64, mut _3: T1_Duration) -> T74_Ack {
    let mut _4: T74_Ack;
    let mut _5: T74_Ack;
    let mut _6: T4_Instant;
    let mut _7: T75_RefSlice;
    let mut _8: *mut u8;
    let mut _10: usize;
    _6 = _0;
    _10 = _1.f1;
    _8 = _1.f0;
    _7 = T75_RefSlice { f0: _8, f1: _10 };
    _5 = T74_Ack { f0: _6, f1: _7, f2: _2, f3: false, f4: _3 };
    _4 = _5;
    return _4;
}

/// `kongest::rate::impl-Delivery::on_ack`
pub unsafe fn f83_on_ack(mut _0: *mut u8, mut _1: *mut u8) -> () {
    let mut _2: T90_Iter;
    let mut _3: T75_RefSlice;
    let mut _4: *mut u8;
    let mut _5: T91_Option;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: u64;
    let mut _9: u64;
    let mut _10: u64;
    let mut _11: u16;
    let mut _12: T10_Option;
    let mut _13: T4_Instant;
    let mut _14: bool;
    let mut _15: bool;
    let mut _16: u64;
    let mut _17: u64;
    let mut _18: u64;
    let mut _19: T91_Option;
    let mut _20: *mut u8;
    let mut _21: T10_Option;
    let mut _22: T4_Instant;
    let mut _23: *mut u8;
    let mut _26: u32;
    let mut _27: ();
    _3 = _1.wrapping_add(8).cast::<T75_RefSlice>().read();
    _2 = f166_into_iter(_3);
    'b0: {
        'b1: {
            {
                let mut storage = core::mem::MaybeUninit::<T90_Iter>::uninit();
                _4 = (&raw mut storage).cast::<u8>();
                _4.cast::<T90_Iter>().write(_2);
                'b2: {
                    'l3: loop {
                        _6 = _4;
                        _5 = f167_next(_6);
                        _26 = rt::Enum::variant_of(&_5);
                        match _26 as u32 {
                            1 => {
                                _7 = rt::field::<_, *mut u8>(&_5, 1, 0);
                                _9 = _0.cast::<u64>().read();
                                _11 = _7.wrapping_add(8).cast::<u16>().read();
                                _10 = f163_from(_11);
                                _8 = f168_saturating_add(_9, _10);
                                _0.cast::<u64>().write(_8);
                                _13 = _1.cast::<T4_Instant>().read();
                                _12 = T10_Option::v1(_13);
                                _0.wrapping_add(8).cast::<T10_Option>().write(_12);
                            }
                            0 => {
                                break 'b2;
                            }
                            _ => {
                                rt::unreachable();
                            }
                        }
                    }
                }
                _23 = _4;
                _27 = f169_drop(_23);
            }
            break 'b0;
        }
    }
    'b4: {
        'b5: {
            _16 = _0.wrapping_add(40).cast::<u64>().read();
            _14 = _16 != 0u64;
            if _14 {
            } else {
                break 'b5;
            }
            _17 = _0.cast::<u64>().read();
            _18 = _0.wrapping_add(40).cast::<u64>().read();
            _15 = _17 > _18;
            if _15 {
            } else {
                break 'b5;
            }
            _0.wrapping_add(40).cast::<u64>().write(0u64);
            break 'b4;
        }
    }
    'b6: {
        'b7: {
            _19 = f170_newest(_1);
            _26 = rt::Enum::variant_of(&_19);
            match _26 as u32 {
                1 => {
                }
                _ => {
                    break 'b7;
                }
            }
            _20 = rt::field::<_, *mut u8>(&_19, 1, 0);
            _22 = _20.cast::<T4_Instant>().read();
            _21 = T10_Option::v1(_22);
            _0.wrapping_add(24).cast::<T10_Option>().write(_21);
            break 'b6;
        }
    }
    return ();
}

/// `kio::clock::impl-Instant::ZERO`
#[inline]
pub unsafe fn f84_ZERO() -> T4_Instant {
    let mut _0: T4_Instant;
    _0 = T4_Instant { f0: 0u64 };
    return _0;
}

/// `kongest::impl-Lost::new`
pub unsafe fn f85_new(mut _0: T4_Instant, mut _1: u16, mut _2: T3_Packet) -> T78_Lost {
    let mut _3: T78_Lost;
    _3 = T78_Lost { f0: _0, f1: _1, f2: _2 };
    return _3;
}

/// `kongest::impl-Loss-a::new`
pub unsafe fn f86_new(mut _0: T4_Instant, mut _1: T77_RefSlice, mut _2: u64) -> T76_Loss {
    let mut _3: T76_Loss;
    let mut _4: T76_Loss;
    let mut _5: T4_Instant;
    let mut _6: T77_RefSlice;
    let mut _7: *mut u8;
    let mut _9: usize;
    _5 = _0;
    _9 = _1.f1;
    _7 = _1.f0;
    _6 = T77_RefSlice { f0: _7, f1: _9 };
    _4 = T76_Loss { f0: _5, f1: _6, f2: _2, f3: false };
    _3 = _4;
    return _3;
}

/// `kongest::rate::impl-Delivery::on_loss`
pub unsafe fn f87_on_loss(mut _0: *mut u8, mut _1: *mut u8) -> () {
    let mut _2: T92_Iter;
    let mut _3: T77_RefSlice;
    let mut _4: *mut u8;
    let mut _5: T91_Option;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: u64;
    let mut _9: u64;
    let mut _10: u64;
    let mut _11: u16;
    let mut _12: *mut u8;
    let mut _15: u32;
    let mut _16: ();
    _3 = _1.wrapping_add(8).cast::<T77_RefSlice>().read();
    _2 = f171_into_iter(_3);
    'b0: {
        'b1: {
            {
                let mut storage = core::mem::MaybeUninit::<T92_Iter>::uninit();
                _4 = (&raw mut storage).cast::<u8>();
                _4.cast::<T92_Iter>().write(_2);
                'b2: {
                    'l3: loop {
                        _6 = _4;
                        _5 = f172_next(_6);
                        _15 = rt::Enum::variant_of(&_5);
                        match _15 as u32 {
                            1 => {
                                _7 = rt::field::<_, *mut u8>(&_5, 1, 0);
                                _9 = _0.wrapping_add(48).cast::<u64>().read();
                                _11 = _7.wrapping_add(8).cast::<u16>().read();
                                _10 = f163_from(_11);
                                _8 = f168_saturating_add(_9, _10);
                                _0.wrapping_add(48).cast::<u64>().write(_8);
                            }
                            0 => {
                                break 'b2;
                            }
                            _ => {
                                rt::unreachable();
                            }
                        }
                    }
                }
                _12 = _4;
                _16 = f173_drop(_12);
            }
            break 'b0;
        }
    }
    return ();
}

/// `kongest::rate::impl-Delivery::mark_app_limited`
pub unsafe fn f88_mark_app_limited(mut _0: *mut u8, mut _1: u64) -> () {
    let mut _2: u64;
    let mut _3: u64;
    let mut _4: u64;
    _4 = _0.cast::<u64>().read();
    _3 = f168_saturating_add(_4, _1);
    _2 = f174_max(_3, 1u64);
    _0.wrapping_add(40).cast::<u64>().write(_2);
    return ();
}

/// `kongest::rate::impl-Delivery::delivered`
pub unsafe fn f89_delivered(mut _0: *mut u8) -> u64 {
    let mut _1: u64;
    _1 = _0.cast::<u64>().read();
    return _1;
}

/// `kongest::rate::impl-Delivery::delivered_time`
pub unsafe fn f90_delivered_time(mut _0: *mut u8) -> T10_Option {
    let mut _1: T10_Option;
    _1 = _0.wrapping_add(8).cast::<T10_Option>().read();
    return _1;
}

/// `facade::at`
pub unsafe fn f91_at(mut _0: T10_Option) -> T11_Option {
    let mut _1: T11_Option;
    let mut _2: T10_Option;
    let mut _3: T93_closure_1;
    _2 = _0;
    _3 = T93_closure_1 {  };
    _1 = f175_map(_2, _3);
    return _1;
}

/// `kongest::rate::impl-Delivery::first_send_time`
pub unsafe fn f92_first_send_time(mut _0: *mut u8) -> T10_Option {
    let mut _1: T10_Option;
    _1 = _0.wrapping_add(24).cast::<T10_Option>().read();
    return _1;
}

/// `kongest::rate::impl-Delivery::lost`
pub unsafe fn f93_lost(mut _0: *mut u8) -> u64 {
    let mut _1: u64;
    _1 = _0.wrapping_add(48).cast::<u64>().read();
    return _1;
}

/// `kongest::rate::impl-Delivery::is_app_limited`
pub unsafe fn f94_is_app_limited(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _2: u64;
    _2 = _0.wrapping_add(40).cast::<u64>().read();
    _1 = _2 != 0u64;
    return _1;
}

/// `alloc::vec::impl-Vec-T::new<kongest::Lost>`
#[inline]
pub unsafe fn f95_new() -> T13_Vec {
    let mut _0: T13_Vec;
    let mut _1: usize;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T14_Header;
    let mut _6: T15_Global;
    _1 = f176_dangling_address();
    _4 = core::ptr::without_provenance_mut::<u8>(0usize);
    _3 = _4.with_addr(_1);
    _2 = _3;
    _5 = T14_Header { f0: _2, f1: 0usize, f2: 0usize };
    _6 = T15_Global {  };
    _0 = T13_Vec { f0: _5, f1: _6 };
    return _0;
}

/// `alloc::vec::impl-Vec-T-A::push<kongest::Lost, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f96_push(mut _0: *mut u8, mut _1: T78_Lost) -> () {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: bool;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: *mut u8;
    let mut _14: ();
    let mut _15: usize;
    _3 = _0;
    _2 = _3;
    _4 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _6 = _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
    _5 = _4 == _6;
    if _5 {
        _8 = size_of::<T78_Lost>();
        _7 = f177_doubled(_4, _8);
        _10 = _0.wrapping_add(rt::pick(12, 24));
        _11 = rt::non_null(_2.cast::<*mut u8>().read());
        _9 = f178_grow_to(_10, _11, _4, _7);
        _2.cast::<*mut u8>().write(_9);
        _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().write(_7);
    }
    _13 = rt::non_null(_2.cast::<*mut u8>().read());
    _12 = f179_slot(_13, _4);
    _12.cast::<T78_Lost>().write(_1);
    _14 = ();
    _15 = rt::Int::add(_4, 1usize);
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_15);
    return ();
}

/// `kongest::impl-Init::new`
pub unsafe fn f97_new(mut _0: T4_Instant, mut _1: u16, mut _2: T1_Duration) -> T18_Init {
    let mut _3: T18_Init;
    _3 = T18_Init { f0: _0, f1: _1, f2: _2, f3: 0u64 };
    return _3;
}

/// `kongest::bbr3::impl-Config::kbr`
pub unsafe fn f98_kbr() -> T79_Config {
    let mut _0: T79_Config;
    let mut _1: T79_Config;
    let mut _2: u64;
    let mut _3: bool;
    _1 = f99_default();
    _2 = _1.f0;
    _3 = _1.f1;
    _0 = T79_Config { f0: _2, f1: _3, f2: true };
    return _0;
}

/// `kongest::bbr3::impl-Default-for-Config::default`
pub unsafe fn f99_default() -> T79_Config {
    let mut _0: T79_Config;
    _0 = T79_Config { f0: 12000u64, f1: false, f2: false };
    return _0;
}

/// `kongest::bbr3::impl-Config::initial_window`
pub unsafe fn f100_initial_window(mut _0: *mut u8, mut _1: u64) -> *mut u8 {
    let mut _2: *mut u8;
    _0.cast::<u64>().write(_1);
    _2 = _0;
    return _2;
}

/// `kongest::bbr3::impl-Config::delay_bound`
pub unsafe fn f101_delay_bound(mut _0: *mut u8, mut _1: bool) -> *mut u8 {
    let mut _2: *mut u8;
    _0.wrapping_add(8).cast::<bool>().write(_1);
    _2 = _0;
    return _2;
}

/// `std::sync::arc::impl-Arc-T::new<kongest::bbr3::Config>`
pub unsafe fn f102_new(mut _0: T79_Config) -> T80_Arc {
    let mut _1: T80_Arc;
    let mut _2: *mut u8;
    _2 = f180_with_one_owner(_0);
    _1 = T80_Arc { f0: _2 };
    return _1;
}

/// `kongest::bbr3::impl-Bbr3::new`
pub unsafe fn f103_new(mut _0: T80_Arc, mut _1: T18_Init) -> T20_Bbr3 {
    let mut _2: *mut u8;
    let mut _3: T20_Bbr3;
    let mut _4: T28_Pcg32;
    let mut _5: u64;
    let mut _6: u64;
    let mut _7: u64;
    let mut _8: f64;
    let mut _9: f64;
    let mut _10: u64;
    let mut _11: u64;
    let mut _12: u16;
    let mut _13: u16;
    let mut _14: u64;
    let mut _15: *mut u8;
    let mut _16: *mut u8;
    let mut _17: f64;
    let mut _18: f64;
    let mut _19: T27_Gain;
    let mut _20: T21_Pacer;
    let mut _21: T1_Duration;
    let mut _22: u16;
    let mut _23: T27_Gain;
    let mut _24: T27_Gain;
    let mut _25: T27_Gain;
    let mut _26: T27_Gain;
    let mut _27: T27_Gain;
    let mut _28: T27_Gain;
    let mut _29: T27_Gain;
    let mut _30: T27_Gain;
    let mut _31: T27_Gain;
    let mut _32: T28_Pcg32;
    let mut _33: T27_Gain;
    let mut _34: T29_BbrState;
    let mut _35: T31_Option;
    let mut _36: T32_Bandwidth;
    let mut _37: T33_Cap;
    let mut _38: T33_Cap;
    let mut _39: T32_Bandwidth;
    let mut _40: T1_Duration;
    let mut _41: T32_Bandwidth;
    let mut _42: T34_CycleMax;
    let mut _43: T34_CycleMax;
    let mut _44: T10_Option;
    let mut _45: T10_Option;
    let mut _46: T35_MaxFilter;
    let mut _47: u64;
    let mut _48: T32_Bandwidth;
    let mut _49: T10_Option;
    let mut _50: T1_Duration;
    let mut _51: T1_Duration;
    let mut _52: T27_Gain;
    let mut _53: T1_Duration;
    let mut _54: T37_Option;
    let mut _55: T37_Option;
    let mut _56: T38_Option;
    let mut _57: T38_Option;
    let mut _58: T40_Newly;
    let mut _59: T1_Duration;
    let mut _60: T10_Option;
    let mut _61: T10_Option;
    let mut _62: T10_Option;
    let mut _63: u64;
    let mut _64: *mut u8;
    let mut _65: usize;
    let mut _66: T43_Option;
    let mut _67: T10_Option;
    let mut _68: T1_Duration;
    let mut _69: T45_Option;
    let mut _70: bool;
    let mut _71: T33_Cap;
    let mut _72: T58_Option;
    let mut _73: bool;
    let mut _74: T4_Instant;
    let mut _75: [u64; 2];
    let mut _76: *mut u8;
    let mut _77: *mut u8;
    let mut _78: T46_Detector;
    let mut _79: *mut u8;
    let mut _80: *mut u8;
    let mut _81: T59_RttStepDown;
    let mut _82: *mut u8;
    let mut _86: ();
    let mut _88: *mut u8;
    {
        let mut storage = core::mem::MaybeUninit::<T80_Arc>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<T80_Arc>().write(_0);
        _10 = _1.f3;
        _4 = f181_seed_from_u64(_10);
        _13 = _1.f1;
        _12 = f182_max(1200u16, _13);
        _11 = _12 as u64;
        _5 = f165_min(_11, 65527u64);
        _6 = rt::Int::mul(4u64, _5);
        _16 = _2;
        _15 = f183_deref(_16);
        _14 = _15.cast::<u64>().read();
        _7 = f174_max(_14, _6);
        _17 = f184_to_f64(_7);
        _8 = _17 / f64::from_bits(0x3f50624dd2f1a9fc);
        _19 = f185_STARTUP_PACING_GAIN();
        _18 = f186_get(_19);
        _9 = _18 * _8;
        {
            let mut storage = core::mem::MaybeUninit::<[u64; 2]>::uninit();
            _64 = (&raw mut storage).cast::<u8>();
            _21 = _1.f2;
            _22 = _1.f1;
            _74 = _1.f0;
            _20 = f187_new(_21, _7, _22, _74);
            _23 = f185_STARTUP_PACING_GAIN();
            _24 = f185_STARTUP_PACING_GAIN();
            _25 = f188_DEFAULT_PACING_GAIN();
            _26 = f189_PROBE_BW_DOWN_PACING_GAIN();
            _27 = f190_PROBE_BW_UP_PACING_GAIN();
            _28 = f191_DRAIN_PACING_GAIN();
            _29 = f192_PACING_MARGIN_PERCENT();
            _30 = f193_DEFAULT_CWND_GAIN();
            _31 = f193_DEFAULT_CWND_GAIN();
            _32 = _4;
            _33 = f194_PROBE_BW_UP_CWND_GAIN();
            _34 = T29_BbrState::v0();
            _35 = T31_Option::v0();
            _36 = f195_ZERO();
            _37 = f196_NONE();
            _38 = f196_NONE();
            _39 = f195_ZERO();
            _40 = f197_from_secs(18446744073709551615u64);
            _41 = f195_ZERO();
            _42 = f198_default();
            _43 = f198_default();
            _44 = T10_Option::v0();
            _45 = T10_Option::v0();
            _47 = 10usize as u64;
            _46 = f199_new(_47);
            _48 = f195_ZERO();
            _49 = T10_Option::v0();
            _50 = f200_MIN_RTT_FILTER_LEN();
            _51 = f197_from_secs(18446744073709551615u64);
            _52 = f201_PROBE_RTT_CWND_GAIN();
            _53 = f202_from_millis(200u64);
            _54 = T37_Option::v0();
            _55 = T37_Option::v0();
            _56 = T38_Option::v0();
            _57 = T38_Option::v0();
            _58 = f203_default();
            _59 = f81_ZERO();
            _60 = T10_Option::v0();
            _61 = T10_Option::v0();
            _62 = T10_Option::v0();
            _75 = f204_RENO_ROUNDS_BOUNDS();
            _64.cast::<[u64; 2]>().write(_75);
            _65 = 0usize;
            _88 = _64.cast::<u64>().wrapping_add(_65).cast::<u8>();
            _63 = _88.cast::<u64>().read();
            _66 = T43_Option::v0();
            _67 = T10_Option::v0();
            _68 = f202_from_millis(25u64);
            _77 = _2;
            _76 = f183_deref(_77);
            _70 = _76.wrapping_add(8).cast::<bool>().read();
            if _70 {
                _78 = f205_default();
                _69 = T45_Option::v1(_78);
            } else {
                _69 = T45_Option::v0();
            }
            _71 = f196_NONE();
            _80 = _2;
            _79 = f183_deref(_80);
            _73 = _79.wrapping_add(9).cast::<bool>().read();
            if _73 {
                _81 = f206_default();
                _72 = T58_Option::v1(_81);
            } else {
                _72 = T58_Option::v0();
            }
            _3 = T20_Bbr3 { f0: _5, f1: _7, f2: 0u64, f3: 0u64, f4: false, f5: false, f6: _7, f7: _9, f8: _20, f9: _5, f10: _23, f11: _25, f12: _26, f13: _27, f14: _24, f15: _28, f16: _29, f17: _30, f18: _31, f19: _32, f20: _33, f21: _52, f22: _34, f23: _35, f24: 0u64, f25: true, f26: 0u64, f27: false, f28: _6, f29: _36, f30: _37, f31: _38, f32: _39, f33: _40, f34: 0u64, f35: 0u64, f36: 0u64, f37: 0u64, f38: 18446744073709551615u64, f39: 18446744073709551615u64, f40: 18446744073709551615u64, f41: 18446744073709551615u64, f42: _41, f43: 0u64, f44: _42, f45: _43, f46: _44, f47: _45, f48: 0u64, f49: _46, f50: false, f51: false, f52: false, f53: _48, f54: 0u64, f55: 0u64, f56: _49, f57: false, f58: _50, f59: _51, f60: _53, f61: 18446744073709551615u64, f62: false, f63: _54, f64: _55, f65: _56, f66: _57, f67: _58, f68: 0u64, f69: _59, f70: false, f71: _60, f72: 0u32, f73: 0u64, f74: 0u64, f75: _61, f76: false, f77: false, f78: false, f79: false, f80: false, f81: false, f82: 0u64, f83: _66, f84: false, f85: false, f86: 0u64, f87: _62, f88: 0u64, f89: false, f90: false, f91: _63, f92: _67, f93: false, f94: 0u64, f95: false, f96: 0u64, f97: 1u64, f98: _68, f99: _69, f100: _71, f101: 0u64, f102: _72 };
        }
        _82 = _2;
        _86 = f207_drop(_82);
        return _3;
    }
    rt::unreachable()
}

/// `kongest::bbr3::Bbr3::impl-Clone::clone`
#[inline]
pub unsafe fn f104_clone(mut _0: *mut u8) -> T20_Bbr3 {
    let mut _1: *mut u8;
    let mut _2: u64;
    let mut _3: *mut u8;
    let mut _4: u64;
    let mut _5: *mut u8;
    let mut _6: u64;
    let mut _7: *mut u8;
    let mut _8: u64;
    let mut _9: *mut u8;
    let mut _10: bool;
    let mut _11: *mut u8;
    let mut _12: bool;
    let mut _13: *mut u8;
    let mut _14: u64;
    let mut _15: *mut u8;
    let mut _16: f64;
    let mut _17: *mut u8;
    let mut _18: T21_Pacer;
    let mut _19: *mut u8;
    let mut _20: u64;
    let mut _21: *mut u8;
    let mut _22: T27_Gain;
    let mut _23: *mut u8;
    let mut _24: T27_Gain;
    let mut _25: *mut u8;
    let mut _26: T27_Gain;
    let mut _27: *mut u8;
    let mut _28: T27_Gain;
    let mut _29: *mut u8;
    let mut _30: T27_Gain;
    let mut _31: *mut u8;
    let mut _32: T27_Gain;
    let mut _33: *mut u8;
    let mut _34: T27_Gain;
    let mut _35: *mut u8;
    let mut _36: T27_Gain;
    let mut _37: *mut u8;
    let mut _38: T27_Gain;
    let mut _39: *mut u8;
    let mut _40: T28_Pcg32;
    let mut _41: *mut u8;
    let mut _42: T27_Gain;
    let mut _43: *mut u8;
    let mut _44: T27_Gain;
    let mut _45: *mut u8;
    let mut _46: T29_BbrState;
    let mut _47: *mut u8;
    let mut _48: T31_Option;
    let mut _49: *mut u8;
    let mut _50: u64;
    let mut _51: *mut u8;
    let mut _52: bool;
    let mut _53: *mut u8;
    let mut _54: u64;
    let mut _55: *mut u8;
    let mut _56: bool;
    let mut _57: *mut u8;
    let mut _58: u64;
    let mut _59: *mut u8;
    let mut _60: T32_Bandwidth;
    let mut _61: *mut u8;
    let mut _62: T33_Cap;
    let mut _63: *mut u8;
    let mut _64: T33_Cap;
    let mut _65: *mut u8;
    let mut _66: T32_Bandwidth;
    let mut _67: *mut u8;
    let mut _68: T1_Duration;
    let mut _69: *mut u8;
    let mut _70: u64;
    let mut _71: *mut u8;
    let mut _72: u64;
    let mut _73: *mut u8;
    let mut _74: u64;
    let mut _75: *mut u8;
    let mut _76: u64;
    let mut _77: *mut u8;
    let mut _78: u64;
    let mut _79: *mut u8;
    let mut _80: u64;
    let mut _81: *mut u8;
    let mut _82: u64;
    let mut _83: *mut u8;
    let mut _84: u64;
    let mut _85: *mut u8;
    let mut _86: T32_Bandwidth;
    let mut _87: *mut u8;
    let mut _88: u64;
    let mut _89: *mut u8;
    let mut _90: T34_CycleMax;
    let mut _91: *mut u8;
    let mut _92: T34_CycleMax;
    let mut _93: *mut u8;
    let mut _94: T10_Option;
    let mut _95: *mut u8;
    let mut _96: T10_Option;
    let mut _97: *mut u8;
    let mut _98: u64;
    let mut _99: *mut u8;
    let mut _100: T35_MaxFilter;
    let mut _101: *mut u8;
    let mut _102: bool;
    let mut _103: *mut u8;
    let mut _104: bool;
    let mut _105: *mut u8;
    let mut _106: bool;
    let mut _107: *mut u8;
    let mut _108: T32_Bandwidth;
    let mut _109: *mut u8;
    let mut _110: u64;
    let mut _111: *mut u8;
    let mut _112: u64;
    let mut _113: *mut u8;
    let mut _114: T10_Option;
    let mut _115: *mut u8;
    let mut _116: bool;
    let mut _117: *mut u8;
    let mut _118: T1_Duration;
    let mut _119: *mut u8;
    let mut _120: T1_Duration;
    let mut _121: *mut u8;
    let mut _122: T1_Duration;
    let mut _123: *mut u8;
    let mut _124: u64;
    let mut _125: *mut u8;
    let mut _126: bool;
    let mut _127: *mut u8;
    let mut _128: T37_Option;
    let mut _129: *mut u8;
    let mut _130: T37_Option;
    let mut _131: *mut u8;
    let mut _132: T38_Option;
    let mut _133: *mut u8;
    let mut _134: T38_Option;
    let mut _135: *mut u8;
    let mut _136: T40_Newly;
    let mut _137: *mut u8;
    let mut _138: u64;
    let mut _139: *mut u8;
    let mut _140: T1_Duration;
    let mut _141: *mut u8;
    let mut _142: bool;
    let mut _143: *mut u8;
    let mut _144: T10_Option;
    let mut _145: *mut u8;
    let mut _146: u32;
    let mut _147: *mut u8;
    let mut _148: u64;
    let mut _149: *mut u8;
    let mut _150: u64;
    let mut _151: *mut u8;
    let mut _152: T10_Option;
    let mut _153: *mut u8;
    let mut _154: bool;
    let mut _155: *mut u8;
    let mut _156: bool;
    let mut _157: *mut u8;
    let mut _158: bool;
    let mut _159: *mut u8;
    let mut _160: bool;
    let mut _161: *mut u8;
    let mut _162: bool;
    let mut _163: *mut u8;
    let mut _164: bool;
    let mut _165: *mut u8;
    let mut _166: u64;
    let mut _167: *mut u8;
    let mut _168: T43_Option;
    let mut _169: *mut u8;
    let mut _170: bool;
    let mut _171: *mut u8;
    let mut _172: bool;
    let mut _173: *mut u8;
    let mut _174: u64;
    let mut _175: *mut u8;
    let mut _176: T10_Option;
    let mut _177: *mut u8;
    let mut _178: u64;
    let mut _179: *mut u8;
    let mut _180: bool;
    let mut _181: *mut u8;
    let mut _182: bool;
    let mut _183: *mut u8;
    let mut _184: u64;
    let mut _185: *mut u8;
    let mut _186: T10_Option;
    let mut _187: *mut u8;
    let mut _188: bool;
    let mut _189: *mut u8;
    let mut _190: u64;
    let mut _191: *mut u8;
    let mut _192: bool;
    let mut _193: *mut u8;
    let mut _194: u64;
    let mut _195: *mut u8;
    let mut _196: u64;
    let mut _197: *mut u8;
    let mut _198: T1_Duration;
    let mut _199: *mut u8;
    let mut _200: T45_Option;
    let mut _201: *mut u8;
    let mut _202: T33_Cap;
    let mut _203: *mut u8;
    let mut _204: u64;
    let mut _205: *mut u8;
    let mut _206: T58_Option;
    let mut _207: T20_Bbr3;
    _1 = _0.wrapping_add(rt::pick(1096, 1120));
    _2 = f161_clone(_1);
    _3 = _0.wrapping_add(rt::pick(1104, 1128));
    _4 = f161_clone(_3);
    _5 = _0.wrapping_add(rt::pick(1112, 1136));
    _6 = f161_clone(_5);
    _7 = _0.wrapping_add(rt::pick(1120, 1144));
    _8 = f161_clone(_7);
    _9 = _0.wrapping_add(rt::pick(1565, 1589));
    _10 = f208_clone(_9);
    _11 = _0.wrapping_add(rt::pick(1566, 1590));
    _12 = f208_clone(_11);
    _13 = _0.wrapping_add(rt::pick(1128, 1152));
    _14 = f161_clone(_13);
    _15 = _0.wrapping_add(rt::pick(1136, 1160));
    _16 = f209_clone(_15);
    _17 = _0;
    _18 = f210_clone(_17);
    _19 = _0.wrapping_add(rt::pick(1144, 1168));
    _20 = f161_clone(_19);
    _21 = _0.wrapping_add(rt::pick(1152, 1176));
    _22 = f211_clone(_21);
    _23 = _0.wrapping_add(rt::pick(1160, 1184));
    _24 = f211_clone(_23);
    _25 = _0.wrapping_add(rt::pick(1168, 1192));
    _26 = f211_clone(_25);
    _27 = _0.wrapping_add(rt::pick(1176, 1200));
    _28 = f211_clone(_27);
    _29 = _0.wrapping_add(rt::pick(1184, 1208));
    _30 = f211_clone(_29);
    _31 = _0.wrapping_add(rt::pick(1192, 1216));
    _32 = f211_clone(_31);
    _33 = _0.wrapping_add(rt::pick(1200, 1224));
    _34 = f211_clone(_33);
    _35 = _0.wrapping_add(rt::pick(1208, 1232));
    _36 = f211_clone(_35);
    _37 = _0.wrapping_add(rt::pick(1216, 1240));
    _38 = f211_clone(_37);
    _39 = _0.wrapping_add(128);
    _40 = f212_clone(_39);
    _41 = _0.wrapping_add(rt::pick(1224, 1248));
    _42 = f211_clone(_41);
    _43 = _0.wrapping_add(rt::pick(1232, 1256));
    _44 = f211_clone(_43);
    _45 = _0.wrapping_add(rt::pick(1564, 1588));
    _46 = f213_clone(_45);
    _47 = _0.wrapping_add(144);
    _48 = f214_clone(_47);
    _49 = _0.wrapping_add(rt::pick(1240, 1264));
    _50 = f161_clone(_49);
    _51 = _0.wrapping_add(rt::pick(1567, 1591));
    _52 = f208_clone(_51);
    _53 = _0.wrapping_add(rt::pick(1248, 1272));
    _54 = f161_clone(_53);
    _55 = _0.wrapping_add(rt::pick(1568, 1592));
    _56 = f208_clone(_55);
    _57 = _0.wrapping_add(rt::pick(1256, 1280));
    _58 = f161_clone(_57);
    _59 = _0.wrapping_add(rt::pick(1264, 1288));
    _60 = f215_clone(_59);
    _61 = _0.wrapping_add(rt::pick(1272, 1296));
    _62 = f216_clone(_61);
    _63 = _0.wrapping_add(rt::pick(1280, 1304));
    _64 = f216_clone(_63);
    _65 = _0.wrapping_add(rt::pick(1288, 1312));
    _66 = f215_clone(_65);
    _67 = _0.wrapping_add(rt::pick(1000, 1024));
    _68 = f217_clone(_67);
    _69 = _0.wrapping_add(rt::pick(1296, 1320));
    _70 = f161_clone(_69);
    _71 = _0.wrapping_add(rt::pick(1304, 1328));
    _72 = f161_clone(_71);
    _73 = _0.wrapping_add(rt::pick(1312, 1336));
    _74 = f161_clone(_73);
    _75 = _0.wrapping_add(rt::pick(1320, 1344));
    _76 = f161_clone(_75);
    _77 = _0.wrapping_add(rt::pick(1328, 1352));
    _78 = f161_clone(_77);
    _79 = _0.wrapping_add(rt::pick(1336, 1360));
    _80 = f161_clone(_79);
    _81 = _0.wrapping_add(rt::pick(1344, 1368));
    _82 = f161_clone(_81);
    _83 = _0.wrapping_add(rt::pick(1352, 1376));
    _84 = f161_clone(_83);
    _85 = _0.wrapping_add(rt::pick(1360, 1384));
    _86 = f215_clone(_85);
    _87 = _0.wrapping_add(rt::pick(1368, 1392));
    _88 = f161_clone(_87);
    _89 = _0.wrapping_add(rt::pick(1376, 1400));
    _90 = f218_clone(_89);
    _91 = _0.wrapping_add(rt::pick(1400, 1424));
    _92 = f218_clone(_91);
    _93 = _0.wrapping_add(152);
    _94 = f162_clone(_93);
    _95 = _0.wrapping_add(168);
    _96 = f162_clone(_95);
    _97 = _0.wrapping_add(rt::pick(1424, 1448));
    _98 = f161_clone(_97);
    _99 = _0.wrapping_add(184);
    _100 = f219_clone(_99);
    _101 = _0.wrapping_add(rt::pick(1569, 1593));
    _102 = f208_clone(_101);
    _103 = _0.wrapping_add(rt::pick(1570, 1594));
    _104 = f208_clone(_103);
    _105 = _0.wrapping_add(rt::pick(1571, 1595));
    _106 = f208_clone(_105);
    _107 = _0.wrapping_add(rt::pick(1432, 1456));
    _108 = f215_clone(_107);
    _109 = _0.wrapping_add(rt::pick(1440, 1464));
    _110 = f161_clone(_109);
    _111 = _0.wrapping_add(rt::pick(1448, 1472));
    _112 = f161_clone(_111);
    _113 = _0.wrapping_add(264);
    _114 = f162_clone(_113);
    _115 = _0.wrapping_add(rt::pick(1572, 1596));
    _116 = f208_clone(_115);
    _117 = _0.wrapping_add(rt::pick(1016, 1040));
    _118 = f217_clone(_117);
    _119 = _0.wrapping_add(rt::pick(1032, 1056));
    _120 = f217_clone(_119);
    _121 = _0.wrapping_add(rt::pick(1048, 1072));
    _122 = f217_clone(_121);
    _123 = _0.wrapping_add(rt::pick(1456, 1480));
    _124 = f161_clone(_123);
    _125 = _0.wrapping_add(rt::pick(1573, 1597));
    _126 = f208_clone(_125);
    _127 = _0.wrapping_add(280);
    _128 = f220_clone(_127);
    _129 = _0.wrapping_add(304);
    _130 = f220_clone(_129);
    _131 = _0.wrapping_add(328);
    _132 = f221_clone(_131);
    _133 = _0.wrapping_add(392);
    _134 = f221_clone(_133);
    _135 = _0.wrapping_add(456);
    _136 = f222_clone(_135);
    _137 = _0.wrapping_add(rt::pick(1464, 1488));
    _138 = f161_clone(_137);
    _139 = _0.wrapping_add(rt::pick(1064, 1088));
    _140 = f217_clone(_139);
    _141 = _0.wrapping_add(rt::pick(1574, 1598));
    _142 = f208_clone(_141);
    _143 = _0.wrapping_add(560);
    _144 = f162_clone(_143);
    _145 = _0.wrapping_add(rt::pick(1560, 1584));
    _146 = f223_clone(_145);
    _147 = _0.wrapping_add(rt::pick(1472, 1496));
    _148 = f161_clone(_147);
    _149 = _0.wrapping_add(rt::pick(1480, 1504));
    _150 = f161_clone(_149);
    _151 = _0.wrapping_add(576);
    _152 = f162_clone(_151);
    _153 = _0.wrapping_add(rt::pick(1575, 1599));
    _154 = f208_clone(_153);
    _155 = _0.wrapping_add(rt::pick(1576, 1600));
    _156 = f208_clone(_155);
    _157 = _0.wrapping_add(rt::pick(1577, 1601));
    _158 = f208_clone(_157);
    _159 = _0.wrapping_add(rt::pick(1578, 1602));
    _160 = f208_clone(_159);
    _161 = _0.wrapping_add(rt::pick(1579, 1603));
    _162 = f208_clone(_161);
    _163 = _0.wrapping_add(rt::pick(1580, 1604));
    _164 = f208_clone(_163);
    _165 = _0.wrapping_add(rt::pick(1488, 1512));
    _166 = f161_clone(_165);
    _167 = _0.wrapping_add(592);
    _168 = f224_clone(_167);
    _169 = _0.wrapping_add(rt::pick(1581, 1605));
    _170 = f208_clone(_169);
    _171 = _0.wrapping_add(rt::pick(1582, 1606));
    _172 = f208_clone(_171);
    _173 = _0.wrapping_add(rt::pick(1496, 1520));
    _174 = f161_clone(_173);
    _175 = _0.wrapping_add(608);
    _176 = f162_clone(_175);
    _177 = _0.wrapping_add(rt::pick(1504, 1528));
    _178 = f161_clone(_177);
    _179 = _0.wrapping_add(rt::pick(1583, 1607));
    _180 = f208_clone(_179);
    _181 = _0.wrapping_add(rt::pick(1584, 1608));
    _182 = f208_clone(_181);
    _183 = _0.wrapping_add(rt::pick(1512, 1536));
    _184 = f161_clone(_183);
    _185 = _0.wrapping_add(624);
    _186 = f162_clone(_185);
    _187 = _0.wrapping_add(rt::pick(1585, 1609));
    _188 = f208_clone(_187);
    _189 = _0.wrapping_add(rt::pick(1520, 1544));
    _190 = f161_clone(_189);
    _191 = _0.wrapping_add(rt::pick(1586, 1610));
    _192 = f208_clone(_191);
    _193 = _0.wrapping_add(rt::pick(1528, 1552));
    _194 = f161_clone(_193);
    _195 = _0.wrapping_add(rt::pick(1536, 1560));
    _196 = f161_clone(_195);
    _197 = _0.wrapping_add(rt::pick(1080, 1104));
    _198 = f217_clone(_197);
    _199 = _0.wrapping_add(640);
    _200 = f225_clone(_199);
    _201 = _0.wrapping_add(rt::pick(1544, 1568));
    _202 = f216_clone(_201);
    _203 = _0.wrapping_add(rt::pick(1552, 1576));
    _204 = f161_clone(_203);
    _205 = _0.wrapping_add(rt::pick(896, 920));
    _206 = f226_clone(_205);
    _207 = T20_Bbr3 { f0: _2, f1: _4, f2: _6, f3: _8, f4: _10, f5: _12, f6: _14, f7: _16, f8: _18, f9: _20, f10: _22, f11: _24, f12: _26, f13: _28, f14: _30, f15: _32, f16: _34, f17: _36, f18: _38, f19: _40, f20: _42, f21: _44, f22: _46, f23: _48, f24: _50, f25: _52, f26: _54, f27: _56, f28: _58, f29: _60, f30: _62, f31: _64, f32: _66, f33: _68, f34: _70, f35: _72, f36: _74, f37: _76, f38: _78, f39: _80, f40: _82, f41: _84, f42: _86, f43: _88, f44: _90, f45: _92, f46: _94, f47: _96, f48: _98, f49: _100, f50: _102, f51: _104, f52: _106, f53: _108, f54: _110, f55: _112, f56: _114, f57: _116, f58: _118, f59: _120, f60: _122, f61: _124, f62: _126, f63: _128, f64: _130, f65: _132, f66: _134, f67: _136, f68: _138, f69: _140, f70: _142, f71: _144, f72: _146, f73: _148, f74: _150, f75: _152, f76: _154, f77: _156, f78: _158, f79: _160, f80: _162, f81: _164, f82: _166, f83: _168, f84: _170, f85: _172, f86: _174, f87: _176, f88: _178, f89: _180, f90: _182, f91: _184, f92: _186, f93: _188, f94: _190, f95: _192, f96: _194, f97: _196, f98: _198, f99: _200, f100: _202, f101: _204, f102: _206 };
    return _207;
}

/// `kongest::bbr3::impl-Controller-for-Bbr3::on_sent`
pub unsafe fn f105_on_sent(mut _0: *mut u8, mut _1: T73_Sent, mut _2: *mut u8) -> () {
    let mut _3: u64;
    let mut _4: u64;
    let mut _5: u64;
    let mut _6: u16;
    let mut _8: *mut u8;
    let mut _9: T4_Instant;
    let mut _10: bool;
    let mut _11: ();
    let mut _12: u64;
    let mut _14: *mut u8;
    let mut _15: u16;
    let mut _16: ();
    _4 = _1.f2;
    _6 = _1.f1;
    _5 = f132_into(_6);
    _3 = f227_saturating_sub(_4, _5);
    _0.wrapping_add(rt::pick(1120, 1144)).cast::<u64>().write(_3);
    _9 = _1.f0;
    _10 = _2.wrapping_add(36).cast::<bool>().read();
    _8 = _0;
    _11 = f228_handle_restart_from_idle(_8, _9, _10);
    _12 = _1.f2;
    _0.wrapping_add(rt::pick(1120, 1144)).cast::<u64>().write(_12);
    _15 = _1.f1;
    _14 = _0;
    _16 = f229_on_transmit(_14, _15);
    return ();
}

/// `core::option::impl-Option-T-3::map<facade::Time, core::time::Duration, facade::impl-Bbr3::on_acked::closure-1, impl facade::impl-Bbr3::on_acked::closure-1::FnOnce, impl core::ops::impl-Drop-for-T<facade::impl-Bbr3::on_acked::closure-1>>`
#[inline]
pub unsafe fn f106_map(mut _0: T64_Option, mut _1: T81_closure_1) -> T37_Option {
    let mut _2: *mut u8;
    let mut _3: T37_Option;
    let mut _4: T0_Time;
    let mut _5: T1_Duration;
    let mut _6: T81_closure_1;
    let mut _7: T94_generated_f8fa5e1c5000811a;
    let mut _8: bool;
    let mut _9: *mut u8;
    let mut _12: u32;
    let mut _13: ();
    {
        let mut storage = core::mem::MaybeUninit::<T81_closure_1>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _8 = false;
        _2.cast::<T81_closure_1>().write(_1);
        _8 = true;
        _12 = rt::Enum::variant_of(&_0);
        match _12 as u32 {
            1 => {
                _4 = rt::field::<_, T0_Time>(&_0, 1, 8);
                _6 = _2.cast::<T81_closure_1>().read();
                _8 = false;
                _7 = T94_generated_f8fa5e1c5000811a { f0: _4 };
                _5 = f230_call_once(_6, _7);
                _3 = T37_Option::v1(_5);
            }
            0 => {
                _3 = T37_Option::v0();
            }
            _ => {
                rt::unreachable();
            }
        }
        if _8 {
            _9 = _2;
            _13 = f231_drop(_9);
        }
        _8 = false;
        return _3;
    }
    rt::unreachable()
}

/// `kongest::bbr3::impl-Bbr3::on_acked`
pub unsafe fn f107_on_acked(mut _0: *mut u8, mut _1: T42_Acked) -> () {
    let mut _2: *mut u8;
    let mut _3: u64;
    let mut _4: u64;
    let mut _5: u64;
    let mut _6: u16;
    let mut _7: T10_Option;
    let mut _8: T4_Instant;
    let mut _9: T4_Instant;
    let mut _10: T4_Instant;
    let mut _11: T4_Instant;
    let mut _12: T4_Instant;
    let mut _13: *mut u8;
    let mut _14: *mut u8;
    let mut _16: *mut u8;
    let mut _17: *mut u8;
    let mut _18: ();
    let mut _19: T41_Option;
    let mut _20: T42_Acked;
    let mut _24: u32;
    {
        let mut storage = core::mem::MaybeUninit::<T42_Acked>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<T42_Acked>().write(_1);
        _4 = _0.wrapping_add(456).cast::<u64>().read();
        _6 = _2.wrapping_add(8).cast::<u16>().read();
        _5 = f163_from(_6);
        _3 = f168_saturating_add(_4, _5);
        _0.wrapping_add(456).cast::<u64>().write(_3);
        _24 = <T10_Option as rt::Enum>::variant(_0.wrapping_add(464), true);
        match _24 as u32 {
            1 => {
                _8 = _0.wrapping_add(472).cast::<T4_Instant>().read();
                _10 = _8;
                _11 = _2.cast::<T4_Instant>().read();
                _9 = f232_max(_10, _11);
                _7 = T10_Option::v1(_9);
            }
            0 => {
                _12 = _2.cast::<T4_Instant>().read();
                _7 = T10_Option::v1(_12);
            }
            _ => {
                rt::unreachable();
            }
        }
        _0.wrapping_add(464).cast::<T10_Option>().write(_7);
        'b0: {
            'b1: {
                _13 = _0.wrapping_add(640);
                _24 = <T45_Option as rt::Enum>::variant(_13, true);
                match _24 as u32 {
                    1 => {
                    }
                    _ => {
                        break 'b1;
                    }
                }
                _14 = _13;
                _17 = _2;
                _16 = _14;
                _18 = f233_on_acked(_16, _17);
                break 'b0;
            }
        }
        _20 = _2.cast::<T42_Acked>().read();
        _19 = T41_Option::v1(_20);
        _0.wrapping_add(480).cast::<T41_Option>().write(_19);
        return ();
    }
    rt::unreachable()
}

/// `kongest::bbr3::impl-Bbr3::finish_ack`
pub unsafe fn f108_finish_ack(mut _0: *mut u8, mut _1: T4_Instant, mut _2: u64, mut _3: bool, mut _4: *mut u8) -> () {
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: T29_BbrState;
    let mut _8: *mut u8;
    let mut _9: T40_Newly;
    let mut _10: *mut u8;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _14: T4_Instant;
    let mut _15: *mut u8;
    let mut _16: ();
    let mut _17: T38_Option;
    let mut _18: T41_Option;
    let mut _19: T95_closure_1;
    let mut _20: *mut u8;
    let mut _21: *mut u8;
    let mut _22: *mut u8;
    let mut _23: u64;
    let mut _24: *mut u8;
    let mut _25: T43_Option;
    let mut _26: *mut u8;
    let mut _27: *mut u8;
    let mut _28: bool;
    let mut _29: T44_LossMarks;
    let mut _30: *mut u8;
    let mut _31: *mut u8;
    let mut _32: u64;
    let mut _33: bool;
    let mut _34: bool;
    let mut _35: T39_Sample;
    let mut _36: T38_Option;
    let mut _38: *mut u8;
    let mut _39: u64;
    let mut _40: u64;
    let mut _41: T4_Instant;
    let mut _42: *mut u8;
    let mut _43: ();
    let mut _44: T4_Instant;
    let mut _45: *mut u8;
    let mut _46: ();
    let mut _47: bool;
    let mut _48: *mut u8;
    let mut _49: *mut u8;
    let mut _50: ();
    let mut _51: bool;
    let mut _52: T91_Option;
    let mut _53: *mut u8;
    let mut _54: T96_closure_2;
    let mut _55: T58_Option;
    let mut _56: *mut u8;
    let mut _57: T59_RttStepDown;
    let mut _59: *mut u8;
    let mut _60: T60_StepDownPhase;
    let mut _61: ();
    let mut _62: bool;
    let mut _63: T91_Option;
    let mut _64: *mut u8;
    let mut _65: T97_closure_3;
    let mut _66: *mut u8;
    let mut _67: ();
    let mut _68: T4_Instant;
    let mut _69: *mut u8;
    let mut _70: ();
    let mut _71: T4_Instant;
    let mut _73: *mut u8;
    let mut _74: u64;
    let mut _75: ();
    let mut _79: u32;
    {
        let mut storage = core::mem::MaybeUninit::<T4_Instant>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _5.cast::<T4_Instant>().write(_1);
        {
            let mut storage = core::mem::MaybeUninit::<T40_Newly>::uninit();
            _6 = (&raw mut storage).cast::<u8>();
            _8 = _0.wrapping_add(456);
            _9 = f234_take(_8);
            _6.cast::<T40_Newly>().write(_9);
            'b0: {
                'b1: {
                    _10 = _0.wrapping_add(640);
                    _79 = <T45_Option as rt::Enum>::variant(_10, true);
                    match _79 as u32 {
                        1 => {
                        }
                        _ => {
                            break 'b1;
                        }
                    }
                    _11 = _10;
                    _12 = _11;
                    _14 = _5.cast::<T4_Instant>().read();
                    _13 = f235_on_ack(_12, _14);
                    break 'b0;
                }
            }
            _0.wrapping_add(rt::pick(1120, 1144)).cast::<u64>().write(_2);
            if _3 {
                _15 = _4;
                _16 = f88_mark_app_limited(_15, _2);
                _0.wrapping_add(rt::pick(1573, 1597)).cast::<bool>().write(true);
            }
            _18 = _6.wrapping_add(24).cast::<T41_Option>().read();
            _20 = _4;
            _21 = _5;
            _22 = _0.wrapping_add(rt::pick(1000, 1024));
            _19 = T95_closure_1 { f0: _20, f1: _21, f2: _22 };
            _17 = f236_map(_18, _19);
            _0.wrapping_add(392).cast::<T38_Option>().write(_17);
            _24 = _4;
            _23 = f89_delivered(_24);
            _0.wrapping_add(rt::pick(1112, 1136)).cast::<u64>().write(_23);
            'b2: {
                'b3: {
                    {
                        let mut storage = core::mem::MaybeUninit::<T44_LossMarks>::uninit();
                        _27 = (&raw mut storage).cast::<u8>();
                        _26 = _0.wrapping_add(592);
                        _25 = f237_take(_26);
                        _79 = rt::Enum::variant_of(&_25);
                        match _79 as u32 {
                            1 => {
                            }
                            _ => {
                                break 'b3;
                            }
                        }
                        _29 = rt::field::<_, T44_LossMarks>(&_25, 1, 0);
                        _27.cast::<T44_LossMarks>().write(_29);
                        _30 = _27;
                        _31 = _5;
                        _28 = f238_eq(_30, _31);
                        if _28 {
                        } else {
                            break 'b3;
                        }
                        _32 = _0.wrapping_add(rt::pick(1112, 1136)).cast::<u64>().read();
                        _33 = _27.wrapping_add(8).cast::<bool>().read();
                        if _33 {
                            _0.wrapping_add(rt::pick(1248, 1272)).cast::<u64>().write(_32);
                        }
                        _34 = _27.wrapping_add(9).cast::<bool>().read();
                        if _34 {
                            _0.wrapping_add(rt::pick(1488, 1512)).cast::<u64>().write(_32);
                        }
                    }
                    break 'b2;
                }
            }
            _7 = _0.wrapping_add(rt::pick(1564, 1588)).cast::<T29_BbrState>().read();
            'b4: {
                'b5: {
                    _79 = <T38_Option as rt::Enum>::variant(_0.wrapping_add(392), true);
                    match _79 as u32 {
                        1 => {
                        }
                        _ => {
                            break 'b5;
                        }
                    }
                    _35 = _0.wrapping_add(392).cast::<T39_Sample>().read();
                    _36 = T38_Option::v1(_35);
                    _0.wrapping_add(328).cast::<T38_Option>().write(_36);
                    _39 = _35.f3;
                    _40 = _6.cast::<u64>().read();
                    _41 = _5.cast::<T4_Instant>().read();
                    _42 = _4;
                    _38 = _0;
                    _43 = f239_update_model_and_state(_38, _39, _40, _3, _41, _42);
                    break 'b4;
                }
            }
            'b6: {
                'b7: {
                    _79 = <T10_Option as rt::Enum>::variant(_6.wrapping_add(8), true);
                    match _79 as u32 {
                        1 => {
                        }
                        _ => {
                            break 'b7;
                        }
                    }
                    _44 = _6.wrapping_add(16).cast::<T4_Instant>().read();
                    _45 = _0;
                    _46 = f240_check_recovery_done(_45, _44);
                    break 'b6;
                }
            }
            _48 = _0.wrapping_add(392);
            _47 = f241_is_none(_48);
            if _47 {
                return ();
            }
            _49 = _0;
            _50 = f242_raise_bw_delay(_49);
            _53 = _0.wrapping_add(640);
            _52 = f243_as_ref(_53);
            _54 = T96_closure_2 {  };
            _51 = f244_is_some_and(_52, _54);
            if _51 {
                'b8: {
                    'b9: {
                        _56 = _0.wrapping_add(rt::pick(896, 920));
                        _55 = f245_take(_56);
                        _79 = rt::Enum::variant_of(&_55);
                        match _79 as u32 {
                            1 => {
                            }
                            _ => {
                                break 'b9;
                            }
                        }
                        _57 = rt::field::<_, T59_RttStepDown>(&_55, 1, 0);
                        _60 = _57.f0;
                        _59 = _0;
                        _61 = f246_lift_bw_delay(_59, _60);
                        break 'b8;
                    }
                }
                _64 = _0.wrapping_add(640);
                _63 = f247_as_mut(_64);
                _65 = T97_closure_3 {  };
                _62 = f248_is_some_and(_63, _65);
                if _62 {
                    _66 = _0;
                    _68 = _5.cast::<T4_Instant>().read();
                    _67 = f249_bound_queue_growth(_66, _68);
                }
            } else {
                _69 = _0;
                _71 = _5.cast::<T4_Instant>().read();
                _70 = f250_update_rtt_step_down(_69, _7, _71);
            }
            _74 = _6.cast::<u64>().read();
            _73 = _0;
            _75 = f251_update_control_parameters(_73, _74);
        }
        return ();
    }
    rt::unreachable()
}

/// `facade::impl-Losses::loss`
pub unsafe fn f109_loss(mut _0: *mut u8, mut _1: u64, mut _2: u64, mut _3: bool) -> T76_Loss {
    let mut _4: T76_Loss;
    let mut _5: *mut u8;
    let mut _6: T4_Instant;
    let mut _7: T77_RefSlice;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: T76_Loss;
    {
        let mut storage = core::mem::MaybeUninit::<T76_Loss>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _6 = f73_from_nanos(_1);
        _8 = _0;
        _9 = _8;
        _7 = f252_deref(_9);
        _10 = f86_new(_6, _7, _2);
        _5.cast::<T76_Loss>().write(_10);
        _5.wrapping_add(rt::pick(24, 32)).cast::<bool>().write(_3);
        _4 = _5.cast::<T76_Loss>().read();
    }
    return _4;
}

/// `kongest::bbr3::impl-Controller-for-Bbr3::on_loss`
pub unsafe fn f110_on_loss(mut _0: *mut u8, mut _1: T76_Loss, mut _2: *mut u8) -> () {
    let mut _3: u64;
    let mut _4: u64;
    let mut _5: u64;
    let mut _6: T43_Option;
    let mut _7: T44_LossMarks;
    let mut _8: T4_Instant;
    let mut _9: T92_Iter;
    let mut _10: T77_RefSlice;
    let mut _11: *mut u8;
    let mut _12: T91_Option;
    let mut _13: *mut u8;
    let mut _14: *mut u8;
    let mut _15: u64;
    let mut _16: u64;
    let mut _17: u64;
    let mut _18: u16;
    let mut _19: u64;
    let mut _20: T92_Iter;
    let mut _21: T77_RefSlice;
    let mut _22: *mut u8;
    let mut _23: T91_Option;
    let mut _24: *mut u8;
    let mut _25: *mut u8;
    let mut _26: u64;
    let mut _27: u64;
    let mut _28: u64;
    let mut _29: u16;
    let mut _31: *mut u8;
    let mut _32: T4_Instant;
    let mut _33: u64;
    let mut _34: ();
    let mut _35: *mut u8;
    let mut _36: ();
    let mut _37: bool;
    let mut _38: bool;
    let mut _39: bool;
    let mut _40: bool;
    let mut _41: bool;
    let mut _42: *mut u8;
    let mut _43: u64;
    let mut _44: u64;
    let mut _45: u64;
    let mut _46: u64;
    let mut _47: u64;
    let mut _48: *mut u8;
    let mut _51: u32;
    let mut _52: ();
    _5 = _1.f2;
    _0.wrapping_add(rt::pick(1120, 1144)).cast::<u64>().write(_5);
    _8 = _1.f0;
    _7 = T44_LossMarks { f0: _8, f1: false, f2: false };
    _6 = T43_Option::v1(_7);
    _0.wrapping_add(592).cast::<T43_Option>().write(_6);
    _3 = 0u64;
    _10 = _1.f1;
    _9 = f171_into_iter(_10);
    'b0: {
        'b1: {
            {
                let mut storage = core::mem::MaybeUninit::<T92_Iter>::uninit();
                _11 = (&raw mut storage).cast::<u8>();
                _11.cast::<T92_Iter>().write(_9);
                'b2: {
                    'l3: loop {
                        _13 = _11;
                        _12 = f172_next(_13);
                        _51 = rt::Enum::variant_of(&_12);
                        match _51 as u32 {
                            1 => {
                                _14 = rt::field::<_, *mut u8>(&_12, 1, 0);
                                _16 = _3;
                                _18 = _14.wrapping_add(8).cast::<u16>().read();
                                _17 = f163_from(_18);
                                _15 = f168_saturating_add(_16, _17);
                                _3 = _15;
                            }
                            0 => {
                                break 'b2;
                            }
                            _ => {
                                rt::unreachable();
                            }
                        }
                    }
                }
                _48 = _11;
                _52 = f173_drop(_48);
            }
            break 'b0;
        }
    }
    _19 = f93_lost(_2);
    _4 = f227_saturating_sub(_19, _3);
    _21 = _1.f1;
    _20 = f171_into_iter(_21);
    'b4: {
        'b5: {
            {
                let mut storage = core::mem::MaybeUninit::<T92_Iter>::uninit();
                _22 = (&raw mut storage).cast::<u8>();
                _22.cast::<T92_Iter>().write(_20);
                'b6: {
                    'l7: loop {
                        _24 = _22;
                        _23 = f172_next(_24);
                        _51 = rt::Enum::variant_of(&_23);
                        match _51 as u32 {
                            1 => {
                                _25 = rt::field::<_, *mut u8>(&_23, 1, 0);
                                _27 = _4;
                                _29 = _25.wrapping_add(8).cast::<u16>().read();
                                _28 = f163_from(_29);
                                _26 = f168_saturating_add(_27, _28);
                                _4 = _26;
                                _32 = _1.f0;
                                _33 = _4;
                                _31 = _0;
                                _34 = f253_process_lost_packet(_31, _25, _32, _33);
                            }
                            0 => {
                                break 'b6;
                            }
                            _ => {
                                rt::unreachable();
                            }
                        }
                    }
                }
                _48 = _22;
                _52 = f173_drop(_48);
            }
            break 'b4;
        }
    }
    _35 = _0;
    _36 = f251_update_control_parameters(_35, 0u64);
    _37 = _1.f3;
    if _37 {
        'b8: {
            'b9: {
                _42 = _0;
                _41 = f254_is_probing_bw(_42);
                _38 = !_41;
                if _38 {
                } else {
                    break 'b9;
                }
                _39 = _0.wrapping_add(rt::pick(1581, 1605)).cast::<bool>().read();
                if _39 {
                } else {
                    break 'b9;
                }
                _43 = _0.wrapping_add(rt::pick(1344, 1368)).cast::<u64>().read();
                _40 = _43 == 18446744073709551615u64;
                if _40 {
                } else {
                    break 'b9;
                }
                _45 = _0.wrapping_add(rt::pick(1128, 1152)).cast::<u64>().read();
                _46 = _0.wrapping_add(rt::pick(1520, 1544)).cast::<u64>().read();
                _44 = f174_max(_45, _46);
                _0.wrapping_add(rt::pick(1344, 1368)).cast::<u64>().write(_44);
                break 'b8;
            }
        }
        _47 = _0.wrapping_add(rt::pick(1256, 1280)).cast::<u64>().read();
        _0.wrapping_add(rt::pick(1128, 1152)).cast::<u64>().write(_47);
    }
    return ();
}

/// `kongest::impl-Ce::new`
pub unsafe fn f111_new(mut _0: T4_Instant, mut _1: T4_Instant) -> T82_Ce {
    let mut _2: T82_Ce;
    _2 = T82_Ce { f0: _0, f1: _1 };
    return _2;
}

/// `kongest::bbr3::impl-Controller-for-Bbr3::on_ce`
pub unsafe fn f112_on_ce(mut _0: *mut u8, mut _1: T82_Ce) -> () {
    let mut _3: *mut u8;
    let mut _4: T4_Instant;
    let mut _5: T4_Instant;
    let mut _6: ();
    _4 = _1.f0;
    _5 = _1.f1;
    _3 = _0;
    _6 = f255_handle_ce(_3, _4, _5);
    return ();
}

/// `kongest::bbr3::impl-Controller-for-Bbr3::on_spurious_loss`
pub unsafe fn f113_on_spurious_loss(mut _0: *mut u8) -> () {
    let mut _1: bool;
    let mut _2: *mut u8;
    let mut _3: ();
    let mut _4: *mut u8;
    let mut _5: ();
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: T37_Option;
    let mut _9: T37_Option;
    let mut _10: T98_closure_1;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _14: bool;
    let mut _15: bool;
    let mut _16: bool;
    let mut _17: bool;
    let mut _18: bool;
    let mut _19: *mut u8;
    let mut _20: *mut u8;
    let mut _21: *mut u8;
    let mut _22: T33_Cap;
    let mut _23: T33_Cap;
    let mut _24: T33_Cap;
    let mut _25: u64;
    let mut _26: u64;
    let mut _27: u64;
    let mut _28: u64;
    let mut _29: u64;
    let mut _30: u64;
    let mut _31: *mut u8;
    let mut _32: *mut u8;
    let mut _33: T31_Option;
    let mut _37: bool;
    let mut _38: bool;
    let mut _39: *mut u8;
    let mut _40: *mut u8;
    let mut _41: *mut u8;
    let mut _42: bool;
    let mut _43: bool;
    let mut _44: *mut u8;
    let mut _45: *mut u8;
    let mut _46: *mut u8;
    let mut _47: *mut u8;
    let mut _48: ();
    let mut _52: bool;
    let mut _53: bool;
    let mut _54: T29_BbrState;
    let mut _55: bool;
    let mut _56: *mut u8;
    let mut _57: *mut u8;
    let mut _58: bool;
    let mut _59: *mut u8;
    let mut _60: *mut u8;
    let mut _61: *mut u8;
    let mut _62: *mut u8;
    let mut _63: ();
    let mut _67: u32;
    _1 = _0.wrapping_add(rt::pick(1584, 1608)).cast::<bool>().read();
    if _1 {
        return ();
    }
    _2 = _0;
    _3 = f256_restore_cwnd(_2);
    _4 = _0;
    _5 = f257_bound_cwnd_for_probe_rtt(_4);
    _0.wrapping_add(rt::pick(1581, 1605)).cast::<bool>().write(false);
    _0.wrapping_add(rt::pick(1496, 1520)).cast::<u64>().write(0u64);
    'b0: {
        'b1: {
            _6 = _0.wrapping_add(rt::pick(896, 920));
            _67 = <T58_Option as rt::Enum>::variant(_6, true);
            match _67 as u32 {
                1 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _7 = _6;
            _7.wrapping_add(64).cast::<bool>().write(false);
            break 'b0;
        }
    }
    _9 = _0.wrapping_add(304).cast::<T37_Option>().read();
    _11 = _0.wrapping_add(280);
    _10 = T98_closure_1 { f0: _11 };
    _8 = f258_map(_9, _10);
    _0.wrapping_add(280).cast::<T37_Option>().write(_8);
    _12 = _0;
    _13 = f259_reset_full_bw(_12);
    _14 = _0.wrapping_add(rt::pick(1578, 1602)).cast::<bool>().read();
    _0.wrapping_add(rt::pick(1577, 1601)).cast::<bool>().write(_14);
    'b2: {
        'b3: {
            _16 = _0.wrapping_add(rt::pick(1580, 1604)).cast::<bool>().read();
            if _16 {
            } else {
                break 'b3;
            }
            _19 = _0.wrapping_add(rt::pick(1564, 1588));
            _21 = S1_promoted_0.get();
            _20 = _21;
            _17 = f260_eq(_19, _20);
            if _17 {
            } else {
                break 'b3;
            }
            _18 = _0.wrapping_add(rt::pick(1575, 1599)).cast::<bool>().read();
            if _18 {
            } else {
                break 'b3;
            }
            _15 = true;
            break 'b2;
        }
        _15 = false;
    }
    _0.wrapping_add(rt::pick(1579, 1603)).cast::<bool>().write(_15);
    _23 = _0.wrapping_add(rt::pick(1272, 1296)).cast::<T33_Cap>().read();
    _24 = _0.wrapping_add(rt::pick(1280, 1304)).cast::<T33_Cap>().read();
    _22 = f261_max(_23, _24);
    _0.wrapping_add(rt::pick(1272, 1296)).cast::<T33_Cap>().write(_22);
    _26 = _0.wrapping_add(rt::pick(1344, 1368)).cast::<u64>().read();
    _27 = _0.wrapping_add(rt::pick(1352, 1376)).cast::<u64>().read();
    _25 = f262_max(_26, _27);
    _0.wrapping_add(rt::pick(1344, 1368)).cast::<u64>().write(_25);
    _29 = _0.wrapping_add(rt::pick(1328, 1352)).cast::<u64>().read();
    _30 = _0.wrapping_add(rt::pick(1336, 1360)).cast::<u64>().read();
    _28 = f262_max(_29, _30);
    _0.wrapping_add(rt::pick(1328, 1352)).cast::<u64>().write(_28);
    {
        let mut storage = core::mem::MaybeUninit::<T31_Option>::uninit();
        _31 = (&raw mut storage).cast::<u8>();
        _32 = _0.wrapping_add(144);
        _33 = f263_take(_32);
        _31.cast::<T31_Option>().write(_33);
        'b4: {
            'b5: {
                _67 = <T31_Option as rt::Enum>::variant(_31, true);
                match _67 as u32 {
                    1 => {
                    }
                    _ => {
                        break 'b5;
                    }
                }
                _67 = <T29_BbrState as rt::Enum>::variant(_31, true);
                match _67 as u32 {
                    0 => {
                    }
                    _ => {
                        break 'b5;
                    }
                }
                _39 = _0.wrapping_add(rt::pick(1564, 1588));
                _41 = S2_promoted_1.get();
                _40 = _41;
                _38 = f260_eq(_39, _40);
                _37 = !_38;
                if _37 {
                } else {
                    break 'b5;
                }
                _0.wrapping_add(rt::pick(1569, 1593)).cast::<bool>().write(false);
                _44 = _0.wrapping_add(rt::pick(1564, 1588));
                _46 = S3_promoted_2.get();
                _45 = _46;
                _43 = f260_eq(_44, _45);
                _42 = !_43;
                if _42 {
                    _47 = _0;
                    _48 = f264_enter_startup(_47);
                }
                break 'b4;
            }
            'b6: {
                _67 = <T31_Option as rt::Enum>::variant(_31, true);
                match _67 as u32 {
                    1 => {
                    }
                    _ => {
                        break 'b6;
                    }
                }
                _67 = <T29_BbrState as rt::Enum>::variant(_31, true);
                match _67 as u32 {
                    2 => {
                    }
                    _ => {
                        break 'b6;
                    }
                }
                _67 = <T30_ProbeBwSubstate as rt::Enum>::variant(_31, true);
                match _67 as u32 {
                    3 => {
                    }
                    _ => {
                        break 'b6;
                    }
                }
                _56 = _0.wrapping_add(rt::pick(1564, 1588));
                _57 = _31;
                _55 = f260_eq(_56, _57);
                _52 = !_55;
                if _52 {
                } else {
                    break 'b6;
                }
                _59 = _0.wrapping_add(rt::pick(1564, 1588));
                _61 = S4_promoted_3.get();
                _60 = _61;
                _58 = f260_eq(_59, _60);
                _53 = !_58;
                if _53 {
                } else {
                    break 'b6;
                }
                _54 = _31.cast::<T29_BbrState>().read();
                _62 = _0;
                _63 = f265_start_probe_bw_refill(_62);
                break 'b4;
            }
            'b7: {
                break 'b4;
            }
        }
    }
    return ();
}

/// `kongest::bbr3::impl-Controller-for-Bbr3::on_cwnd_limited`
pub unsafe fn f114_on_cwnd_limited(mut _0: *mut u8) -> () {
    _0.wrapping_add(rt::pick(1566, 1590)).cast::<bool>().write(true);
    return ();
}

/// `kongest::bbr3::impl-Controller-for-Bbr3::on_app_limited`
pub unsafe fn f115_on_app_limited(mut _0: *mut u8, mut _1: u64, mut _2: *mut u8) -> () {
    let mut _3: bool;
    let mut _4: u64;
    let mut _5: *mut u8;
    let mut _6: ();
    _4 = _0.wrapping_add(rt::pick(1128, 1152)).cast::<u64>().read();
    _3 = _1 >= _4;
    if _3 {
        return ();
    }
    _5 = _2;
    _6 = f88_mark_app_limited(_5, _1);
    _0.wrapping_add(rt::pick(1573, 1597)).cast::<bool>().write(true);
    return ();
}

/// `kongest::bbr3::impl-Controller-for-Bbr3::on_probe_filled`
pub unsafe fn f116_on_probe_filled(mut _0: *mut u8, mut _1: u64, mut _2: *mut u8) -> () {
    let mut _3: bool;
    let mut _4: bool;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: u64;
    let mut _9: *mut u8;
    let mut _10: ();
    'b0: {
        'b1: {
            _5 = _0.wrapping_add(rt::pick(1564, 1588));
            _7 = S5_promoted_0.get();
            _6 = _7;
            _3 = f260_eq(_5, _6);
            if _3 {
            } else {
                break 'b1;
            }
            _8 = _0.wrapping_add(rt::pick(1128, 1152)).cast::<u64>().read();
            _4 = _1 < _8;
            if _4 {
            } else {
                break 'b1;
            }
            _9 = _2;
            _10 = f88_mark_app_limited(_9, _1);
            break 'b0;
        }
    }
    return ();
}

/// `kongest::bbr3::impl-Controller-for-Bbr3::on_mtu_update`
pub unsafe fn f117_on_mtu_update(mut _0: *mut u8, mut _1: u16) -> () {
    let mut _2: u64;
    let mut _3: u64;
    let mut _4: u16;
    let mut _5: u64;
    let mut _6: u64;
    let mut _7: *mut u8;
    let mut _8: ();
    let mut _9: *mut u8;
    let mut _10: ();
    _4 = f182_max(1200u16, _1);
    _3 = _4 as u64;
    _2 = f165_min(_3, 65527u64);
    _0.wrapping_add(rt::pick(1096, 1120)).cast::<u64>().write(_2);
    _6 = _0.wrapping_add(rt::pick(1096, 1120)).cast::<u64>().read();
    _5 = rt::Int::mul(4u64, _6);
    _0.wrapping_add(rt::pick(1256, 1280)).cast::<u64>().write(_5);
    _7 = _0;
    _8 = f266_set_send_quantum(_7);
    _9 = _0;
    _10 = f267_set_cwnd(_9, 0u64);
    return ();
}

/// `kongest::bbr3::impl-Controller-for-Bbr3::on_ack_frequency_update`
pub unsafe fn f118_on_ack_frequency_update(mut _0: *mut u8, mut _1: u64, mut _2: T1_Duration) -> () {
    let mut _3: T1_Duration;
    _0.wrapping_add(rt::pick(1536, 1560)).cast::<u64>().write(_1);
    _3 = _2;
    _0.wrapping_add(rt::pick(1080, 1104)).cast::<T1_Duration>().write(_3);
    return ();
}

/// `kongest::bbr3::impl-Controller-for-Bbr3::needs_dense_acks`
pub unsafe fn f119_needs_dense_acks(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: bool;
    let mut _5: bool;
    let mut _6: bool;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: u64;
    'b0: {
        'b1: {
            _7 = _0.wrapping_add(rt::pick(1564, 1588));
            _9 = S6_promoted_0.get();
            _8 = _9;
            _2 = f260_eq(_7, _8);
            if _2 {
            } else {
                break 'b1;
            }
            'b2: {
                'b3: {
                    'b4: {
                        'b5: {
                            'b6: {
                                'b7: {
                                    _10 = _0.wrapping_add(rt::pick(1448, 1472)).cast::<u64>().read();
                                    _3 = _10 < 3u64;
                                    if _3 {
                                    } else {
                                        break 'b7;
                                    }
                                    break 'b6;
                                }
                                _4 = _0.wrapping_add(rt::pick(1565, 1589)).cast::<bool>().read();
                                if _4 {
                                } else {
                                    break 'b5;
                                }
                            }
                            break 'b4;
                        }
                        _5 = _0.wrapping_add(rt::pick(1566, 1590)).cast::<bool>().read();
                        if _5 {
                        } else {
                            break 'b3;
                        }
                    }
                    break 'b2;
                }
                _6 = f268_growing_window(_0);
                if _6 {
                } else {
                    break 'b1;
                }
            }
            _1 = true;
            break 'b0;
        }
        _1 = false;
    }
    return _1;
}

/// `kongest::bbr3::impl-Controller-for-Bbr3::window`
pub unsafe fn f120_window(mut _0: *mut u8) -> u64 {
    let mut _1: u64;
    _1 = _0.wrapping_add(rt::pick(1128, 1152)).cast::<u64>().read();
    return _1;
}

/// `kongest::bbr3::impl-Controller-for-Bbr3::pace`
pub unsafe fn f121_pace(mut _0: *mut u8, mut _1: T4_Instant, mut _2: u64) -> T10_Option {
    let mut _3: T10_Option;
    let mut _4: T99_Rate;
    let mut _5: u64;
    let mut _6: T11_Option;
    let mut _7: u64;
    let mut _8: f64;
    let mut _9: f64;
    let mut _11: *mut u8;
    let mut _12: T1_Duration;
    let mut _13: u16;
    let mut _14: T4_Instant;
    let mut _15: T99_Rate;
    let mut _16: u64;
    _5 = _0.wrapping_add(rt::pick(1128, 1152)).cast::<u64>().read();
    _9 = _0.wrapping_add(rt::pick(1136, 1160)).cast::<f64>().read();
    _8 = f269_round(_9);
    _7 = f270_to_u64(_8);
    _6 = T11_Option::v1(_7);
    _4 = T99_Rate { f0: _5, f1: _6 };
    _12 = f81_ZERO();
    _16 = _0.wrapping_add(rt::pick(1096, 1120)).cast::<u64>().read();
    _13 = rt::exact!(_16, u64, u16);
    _14 = _1;
    _15 = _4;
    _11 = _0;
    _3 = f271_delay(_11, _12, _2, _13, _14, _15);
    return _3;
}

/// `kongest::bbr3::impl-Controller-for-Bbr3::burst`
pub unsafe fn f122_burst(mut _0: *mut u8) -> T11_Option {
    let mut _1: T11_Option;
    let mut _2: u64;
    _2 = _0.wrapping_add(rt::pick(1144, 1168)).cast::<u64>().read();
    _1 = T11_Option::v1(_2);
    return _1;
}

/// `kongest::bbr3::impl-Controller-for-Bbr3::metrics`
pub unsafe fn f123_metrics(mut _0: *mut u8) -> T83_Metrics {
    let mut _1: T83_Metrics;
    let mut _2: T32_Bandwidth;
    let mut _3: T32_Bandwidth;
    let mut _4: T32_Bandwidth;
    let mut _5: T32_Bandwidth;
    let mut _6: T33_Cap;
    let mut _7: T32_Bandwidth;
    let mut _8: T33_Cap;
    let mut _9: T33_Cap;
    let mut _10: u64;
    let mut _11: T11_Option;
    let mut _12: T11_Option;
    let mut _13: u64;
    let mut _14: f64;
    let mut _15: T11_Option;
    let mut _16: bool;
    let mut _17: T11_Option;
    let mut _18: f64;
    let mut _19: u64;
    let mut _20: f64;
    let mut _21: T32_Bandwidth;
    _5 = _0.wrapping_add(rt::pick(1264, 1288)).cast::<T32_Bandwidth>().read();
    _7 = f272_aged_bw(_0);
    _6 = f273_cap(_7);
    _4 = f274_min(_5, _6);
    _8 = _0.wrapping_add(rt::pick(1272, 1296)).cast::<T33_Cap>().read();
    _3 = f274_min(_4, _8);
    _9 = _0.wrapping_add(rt::pick(1544, 1568)).cast::<T33_Cap>().read();
    _2 = f274_min(_3, _9);
    _10 = f120_window(_0);
    _11 = T11_Option::v0();
    _18 = _0.wrapping_add(rt::pick(1136, 1160)).cast::<f64>().read();
    _14 = f269_round(_18);
    _13 = f270_to_u64(_14);
    _12 = T11_Option::v1(_13);
    _16 = f275_is_zero(_2);
    if _16 {
        _15 = T11_Option::v0();
    } else {
        _21 = f276_round(_2);
        _20 = f277_get(_21);
        _19 = f270_to_u64(_20);
        _15 = T11_Option::v1(_19);
    }
    _17 = f278_probe_inflight(_0);
    _1 = T83_Metrics { f0: _10, f1: _11, f2: _12, f3: _15, f4: _17 };
    return _1;
}

/// `facade::impl-Metrics::of`
pub unsafe fn f124_of(mut _0: T83_Metrics) -> T16_Metrics {
    let mut _1: T16_Metrics;
    let mut _2: T11_Option;
    let mut _3: T11_Option;
    let mut _4: T11_Option;
    let mut _5: T11_Option;
    _2 = _0.f1;
    _3 = _0.f2;
    _4 = _0.f3;
    _5 = _0.f4;
    _1 = T16_Metrics { f0: _2, f1: _3, f2: _4, f3: _5 };
    return _1;
}

/// `kongest::cubic::impl-Default-for-Config::default`
pub unsafe fn f125_default() -> T84_Config {
    let mut _0: T84_Config;
    _0 = T84_Config { f0: 12000u64 };
    return _0;
}

/// `kongest::cubic::impl-Config::initial_window`
pub unsafe fn f126_initial_window(mut _0: *mut u8, mut _1: u64) -> *mut u8 {
    let mut _2: *mut u8;
    _0.cast::<u64>().write(_1);
    _2 = _0;
    return _2;
}

/// `std::sync::arc::impl-Arc-T::new<kongest::cubic::Config>`
pub unsafe fn f127_new(mut _0: T84_Config) -> T85_Arc {
    let mut _1: T85_Arc;
    let mut _2: *mut u8;
    _2 = f279_with_one_owner(_0);
    _1 = T85_Arc { f0: _2 };
    return _1;
}

/// `kongest::cubic::impl-Cubic::new`
pub unsafe fn f128_new(mut _0: T85_Arc, mut _1: T18_Init) -> T66_Cubic {
    let mut _2: *mut u8;
    let mut _3: T66_Cubic;
    let mut _4: u64;
    let mut _5: u64;
    let mut _6: u64;
    let mut _7: u16;
    let mut _8: u64;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: u64;
    let mut _12: T67_State;
    let mut _13: T10_Option;
    let mut _14: T68_Option;
    let mut _15: T1_Duration;
    let mut _16: T21_Pacer;
    let mut _17: T1_Duration;
    let mut _18: u16;
    let mut _19: T4_Instant;
    let mut _20: *mut u8;
    let mut _24: ();
    {
        let mut storage = core::mem::MaybeUninit::<T85_Arc>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<T85_Arc>().write(_0);
        _7 = _1.f1;
        _6 = _7 as u64;
        _4 = f262_max(_6, 1u64);
        _10 = _2;
        _9 = f280_deref(_10);
        _8 = _9.cast::<u64>().read();
        _11 = rt::Int::mul(2u64, _4);
        _5 = f174_max(_8, _11);
        _13 = T10_Option::v0();
        _12 = T67_State { f0: f64::from_bits(0x0), f1: f64::from_bits(0x0), f2: 0u64, f3: _5, f4: 18446744073709551615u64, f5: _13 };
        _14 = T68_Option::v0();
        _15 = _1.f2;
        _17 = _1.f2;
        _18 = _1.f1;
        _19 = _1.f0;
        _16 = f187_new(_17, _5, _18, _19);
        _3 = T66_Cubic { f0: _4, f1: _12, f2: _14, f3: _15, f4: _16 };
        _20 = _2;
        _24 = f281_drop(_20);
        return _3;
    }
    rt::unreachable()
}

/// `kongest::cubic::Cubic::impl-Clone::clone`
#[inline]
pub unsafe fn f129_clone(mut _0: *mut u8) -> T66_Cubic {
    let mut _1: *mut u8;
    let mut _2: u64;
    let mut _3: *mut u8;
    let mut _4: T67_State;
    let mut _5: *mut u8;
    let mut _6: T68_Option;
    let mut _7: *mut u8;
    let mut _8: T1_Duration;
    let mut _9: *mut u8;
    let mut _10: T21_Pacer;
    let mut _11: T66_Cubic;
    _1 = _0;
    _2 = f161_clone(_1);
    _3 = _0.wrapping_add(8);
    _4 = f282_clone(_3);
    _5 = _0.wrapping_add(64);
    _6 = f283_clone(_5);
    _7 = _0.wrapping_add(120);
    _8 = f217_clone(_7);
    _9 = _0.wrapping_add(144);
    _10 = f210_clone(_9);
    _11 = T66_Cubic { f0: _2, f1: _4, f2: _6, f3: _8, f4: _10 };
    return _11;
}

/// `kongest::cubic::impl-Controller-for-Cubic::on_sent`
pub unsafe fn f130_on_sent(mut _0: *mut u8, mut _1: T73_Sent, mut _2: *mut u8) -> () {
    let mut _4: *mut u8;
    let mut _5: u16;
    let mut _6: ();
    _5 = _1.f1;
    _4 = _0.wrapping_add(144);
    _6 = f229_on_transmit(_4, _5);
    return ();
}

/// `kongest::cubic::impl-Cubic::on_rtt`
pub unsafe fn f131_on_rtt(mut _0: *mut u8, mut _1: T1_Duration) -> () {
    let mut _2: T1_Duration;
    _2 = _1;
    _0.wrapping_add(120).cast::<T1_Duration>().write(_2);
    return ();
}

/// `core::convert::impl-Into-U-for-T::into<u16, u64, impl core::convert::impl-From-u16-for-u64>`
#[inline]
pub unsafe fn f132_into(mut _0: u16) -> u64 {
    let mut _1: u64;
    _1 = f163_from(_0);
    return _1;
}

/// `kongest::cubic::impl-Cubic::on_acked`
pub unsafe fn f133_on_acked(mut _0: *mut u8, mut _1: T4_Instant, mut _2: T4_Instant, mut _3: u64, mut _4: bool) -> () {
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: T1_Duration;
    let mut _8: bool;
    let mut _9: *mut u8;
    let mut _10: bool;
    let mut _11: u64;
    let mut _12: u64;
    let mut _13: u64;
    let mut _14: u64;
    let mut _15: T4_Instant;
    let mut _16: T1_Duration;
    let mut _17: f64;
    let mut _18: f64;
    let mut _19: u64;
    let mut _20: T4_Instant;
    let mut _21: T4_Instant;
    let mut _22: T4_Instant;
    let mut _23: T10_Option;
    let mut _24: T4_Instant;
    let mut _25: f64;
    let mut _26: u64;
    let mut _27: *mut u8;
    let mut _28: *mut u8;
    let mut _29: T1_Duration;
    let mut _30: T1_Duration;
    let mut _31: u64;
    let mut _32: bool;
    let mut _33: *mut u8;
    let mut _34: *mut u8;
    let mut _35: T1_Duration;
    let mut _36: T1_Duration;
    let mut _37: u64;
    let mut _38: bool;
    let mut _39: u64;
    let mut _40: u64;
    let mut _41: u64;
    let mut _42: bool;
    let mut _43: u64;
    let mut _44: u64;
    let mut _45: f64;
    let mut _46: f64;
    let mut _47: f64;
    let mut _48: f64;
    let mut _49: f64;
    let mut _50: f64;
    let mut _51: u64;
    let mut _52: u64;
    let mut _53: u64;
    let mut _54: u64;
    let mut _55: u64;
    let mut _56: u64;
    let mut _57: u64;
    let mut _58: u64;
    let mut _59: u64;
    let mut _60: bool;
    let mut _61: u64;
    let mut _62: u64;
    let mut _63: u64;
    let mut _64: u64;
    let mut _65: u64;
    let mut _66: u64;
    let mut _67: u64;
    let mut _68: u64;
    let mut _72: u32;
    {
        let mut storage = core::mem::MaybeUninit::<T4_Instant>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _5.cast::<T4_Instant>().write(_1);
        {
            let mut storage = core::mem::MaybeUninit::<T1_Duration>::uninit();
            _6 = (&raw mut storage).cast::<u8>();
            _7 = _0.wrapping_add(120).cast::<T1_Duration>().read();
            _6.cast::<T1_Duration>().write(_7);
            'b0: {
                'b1: {
                    'b2: {
                        'b3: {
                            if _4 {
                            } else {
                                break 'b3;
                            }
                            break 'b2;
                        }
                        _9 = _0.wrapping_add(8);
                        _8 = f284_in_recovery(_9, _2);
                        if _8 {
                        } else {
                            break 'b1;
                        }
                    }
                    return ();
                }
            }
            _11 = _0.wrapping_add(32).cast::<u64>().read();
            _12 = _0.wrapping_add(40).cast::<u64>().read();
            _10 = _11 < _12;
            if _10 {
                _14 = _0.wrapping_add(32).cast::<u64>().read();
                _13 = f168_saturating_add(_14, _3);
                _0.wrapping_add(32).cast::<u64>().write(_13);
            } else {
                _72 = <T10_Option as rt::Enum>::variant(_0.wrapping_add(48), true);
                match _72 as u32 {
                    1 => {
                        _20 = _0.wrapping_add(56).cast::<T4_Instant>().read();
                        _21 = _20;
                        _15 = _21;
                    }
                    0 => {
                        _22 = _5.cast::<T4_Instant>().read();
                        _15 = _22;
                        _24 = _5.cast::<T4_Instant>().read();
                        _23 = T10_Option::v1(_24);
                        _0.wrapping_add(48).cast::<T10_Option>().write(_23);
                        _26 = _0.wrapping_add(32).cast::<u64>().read();
                        _25 = f184_to_f64(_26);
                        _0.wrapping_add(16).cast::<f64>().write(_25);
                        _0.wrapping_add(8).cast::<f64>().write(f64::from_bits(0x0));
                    }
                    _ => {
                        rt::unreachable();
                    }
                }
                _27 = _5;
                _16 = f285_saturating_duration_since(_27, _15);
                _28 = _0.wrapping_add(8);
                _30 = _6.cast::<T1_Duration>().read();
                _29 = f286_saturating_add(_16, _30);
                _31 = _0.cast::<u64>().read();
                _17 = f287_w_cubic(_28, _29, _31);
                _33 = _6;
                _32 = f288_is_zero(_33);
                if _32 {
                    _18 = _17;
                } else {
                    _34 = _0.wrapping_add(8);
                    _35 = _16;
                    _36 = _6.cast::<T1_Duration>().read();
                    _37 = _0.cast::<u64>().read();
                    _18 = f289_w_est(_34, _35, _36, _37);
                }
                _19 = _0.wrapping_add(32).cast::<u64>().read();
                _38 = _17 < _18;
                if _38 {
                    _40 = _19;
                    _41 = f270_to_u64(_18);
                    _39 = f290_max(_40, _41);
                    _19 = _39;
                } else {
                    _43 = _19;
                    _44 = f270_to_u64(_17);
                    _42 = _43 < _44;
                    if _42 {
                        _48 = f184_to_f64(_19);
                        _47 = _17 - _48;
                        _49 = f184_to_f64(_19);
                        _46 = _47 / _49;
                        _51 = _0.cast::<u64>().read();
                        _50 = f184_to_f64(_51);
                        _45 = _46 * _50;
                        _53 = _19;
                        _54 = f270_to_u64(_45);
                        _52 = f168_saturating_add(_53, _54);
                        _19 = _52;
                    }
                }
                _56 = _0.wrapping_add(24).cast::<u64>().read();
                _58 = _19;
                _59 = _0.wrapping_add(32).cast::<u64>().read();
                _57 = rt::Int::sub(_58, _59);
                _55 = f168_saturating_add(_56, _57);
                _0.wrapping_add(24).cast::<u64>().write(_55);
                _61 = _0.wrapping_add(24).cast::<u64>().read();
                _62 = _0.cast::<u64>().read();
                _60 = _61 >= _62;
                if _60 {
                    _64 = _0.wrapping_add(32).cast::<u64>().read();
                    _65 = _0.cast::<u64>().read();
                    _63 = f168_saturating_add(_64, _65);
                    _0.wrapping_add(32).cast::<u64>().write(_63);
                    _66 = _0.cast::<u64>().read();
                    _67 = _0.wrapping_add(24).cast::<u64>().read();
                    _68 = rt::Int::sub(_67, _66);
                    _0.wrapping_add(24).cast::<u64>().write(_68);
                }
            }
        }
        return ();
    }
    rt::unreachable()
}

/// `kongest::cubic::impl-Controller-for-Cubic::on_loss`
pub unsafe fn f134_on_loss(mut _0: *mut u8, mut _1: T76_Loss, mut _2: *mut u8) -> () {
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: T77_RefSlice;
    let mut _6: bool;
    let mut _7: T78_Lost;
    let mut _8: usize;
    let mut _10: *mut u8;
    let mut _11: T4_Instant;
    let mut _12: T4_Instant;
    let mut _13: bool;
    let mut _14: ();
    let mut _15: *mut u8;
    let mut _17: usize;
    let mut _21: *mut u8;
    {
        let mut storage = core::mem::MaybeUninit::<T76_Loss>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        _3.cast::<T76_Loss>().write(_1);
        _5 = _3.wrapping_add(8).cast::<T77_RefSlice>().read();
        _4 = f291_len(_5);
        _6 = _4 > 0usize;
        if _6 {
            _8 = rt::Int::sub(_4, 1usize);
            _17 = _3.wrapping_add(rt::pick(12, 16)).cast::<usize>().read();
            _15 = rt::non_null(_3.wrapping_add(8).cast::<*mut u8>().read());
            _17 = rt::Int::sub(_17, _8);
            _17 = rt::Int::sub(_17, 1usize);
            _21 = _15.cast::<T78_Lost>().wrapping_add(_8).cast::<u8>();
            _7 = _21.cast::<T78_Lost>().read();
            _11 = _3.cast::<T4_Instant>().read();
            _12 = _7.f0;
            _13 = _3.wrapping_add(rt::pick(24, 32)).cast::<bool>().read();
            _10 = _0;
            _14 = f292_on_congestion(_10, _11, _12, _13, false);
        }
        return ();
    }
    rt::unreachable()
}

/// `kongest::rate::Delivery::impl-Drop::drop`
#[inline]
pub unsafe fn f135_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `kongest::cubic::impl-Controller-for-Cubic::on_ce`
pub unsafe fn f136_on_ce(mut _0: *mut u8, mut _1: T82_Ce) -> () {
    let mut _3: *mut u8;
    let mut _4: T4_Instant;
    let mut _5: T4_Instant;
    let mut _6: ();
    _4 = _1.f0;
    _5 = _1.f1;
    _3 = _0;
    _6 = f292_on_congestion(_3, _4, _5, false, true);
    return ();
}

/// `kongest::cubic::impl-Controller-for-Cubic::on_spurious_loss`
pub unsafe fn f137_on_spurious_loss(mut _0: *mut u8) -> () {
    let mut _1: T68_Option;
    let mut _2: *mut u8;
    let mut _3: T67_State;
    let mut _4: bool;
    let mut _5: u64;
    let mut _6: u64;
    let mut _7: T67_State;
    let mut _11: u32;
    'b0: {
        'b1: {
            _2 = _0.wrapping_add(64);
            _1 = f293_take(_2);
            _11 = rt::Enum::variant_of(&_1);
            match _11 as u32 {
                1 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _3 = rt::field::<_, T67_State>(&_1, 1, 0);
            _5 = _0.wrapping_add(32).cast::<u64>().read();
            _6 = _3.f3;
            _4 = _5 < _6;
            if _4 {
            } else {
                break 'b1;
            }
            _7 = _3;
            _0.wrapping_add(8).cast::<T67_State>().write(_7);
            break 'b0;
        }
    }
    return ();
}

/// `kongest::cubic::impl-Controller-for-Cubic::on_mtu_update`
pub unsafe fn f138_on_mtu_update(mut _0: *mut u8, mut _1: u16) -> () {
    let mut _2: u64;
    let mut _3: u64;
    let mut _4: u64;
    let mut _5: u64;
    let mut _6: u64;
    let mut _7: *mut u8;
    _3 = _1 as u64;
    _2 = f262_max(_3, 1u64);
    _0.cast::<u64>().write(_2);
    _5 = _0.wrapping_add(32).cast::<u64>().read();
    _7 = _0;
    _6 = f294_minimum_window(_7);
    _4 = f174_max(_5, _6);
    _0.wrapping_add(32).cast::<u64>().write(_4);
    return ();
}

/// `kongest::cubic::impl-Controller-for-Cubic::needs_dense_acks`
pub unsafe fn f139_needs_dense_acks(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _2: u64;
    _2 = _0.wrapping_add(40).cast::<u64>().read();
    _1 = _2 == 18446744073709551615u64;
    return _1;
}

/// `kongest::cubic::impl-Controller-for-Cubic::window`
pub unsafe fn f140_window(mut _0: *mut u8) -> u64 {
    let mut _1: u64;
    _1 = _0.wrapping_add(32).cast::<u64>().read();
    return _1;
}

/// `kongest::cubic::impl-Controller-for-Cubic::pace`
pub unsafe fn f141_pace(mut _0: *mut u8, mut _1: T4_Instant, mut _2: u64) -> T10_Option {
    let mut _3: T10_Option;
    let mut _4: T99_Rate;
    let mut _5: u64;
    let mut _6: T11_Option;
    let mut _8: *mut u8;
    let mut _9: T1_Duration;
    let mut _10: u16;
    let mut _11: T4_Instant;
    let mut _12: T99_Rate;
    let mut _13: u64;
    _5 = _0.wrapping_add(32).cast::<u64>().read();
    _6 = T11_Option::v0();
    _4 = T99_Rate { f0: _5, f1: _6 };
    _9 = _0.wrapping_add(120).cast::<T1_Duration>().read();
    _13 = _0.cast::<u64>().read();
    _10 = rt::exact!(_13, u64, u16);
    _11 = _1;
    _12 = _4;
    _8 = _0.wrapping_add(144);
    _3 = f271_delay(_8, _9, _2, _10, _11, _12);
    return _3;
}

/// `kongest::cubic::impl-Controller-for-Cubic::metrics`
pub unsafe fn f142_metrics(mut _0: *mut u8) -> T83_Metrics {
    let mut _1: T83_Metrics;
    let mut _2: u64;
    let mut _3: T11_Option;
    let mut _4: T11_Option;
    let mut _5: T11_Option;
    let mut _6: T11_Option;
    let mut _7: u64;
    _2 = f140_window(_0);
    _7 = _0.wrapping_add(40).cast::<u64>().read();
    _3 = T11_Option::v1(_7);
    _4 = T11_Option::v0();
    _5 = T11_Option::v0();
    _6 = T11_Option::v0();
    _1 = T83_Metrics { f0: _2, f1: _3, f2: _4, f3: _5, f4: _6 };
    return _1;
}

/// `kongest::pacer::payload::impl-Pacer::new`
pub unsafe fn f143_new(mut _0: u64, mut _1: T1_Duration, mut _2: T4_Instant) -> T70_Pacer {
    let mut _3: T70_Pacer;
    let mut _4: u64;
    let mut _5: T71_Option;
    let mut _6: T71_Option;
    let mut _7: T4_Instant;
    let mut _8: u128;
    let mut _9: u128;
    _4 = f295_capacity(_0, _1);
    _5 = T71_Option::v0();
    _6 = T71_Option::v0();
    _7 = _2;
    _9 = f296_from(_4);
    _8 = rt::Int::mul(_9, 8000000000u128);
    _3 = T70_Pacer { f0: _0, f1: _4, f2: _5, f3: _6, f4: _7, a5: [], f5: _8 };
    return _3;
}

/// `kongest::pacer::payload::Pacer::impl-Clone::clone`
#[inline]
pub unsafe fn f144_clone(mut _0: *mut u8) -> T70_Pacer {
    let mut _1: *mut u8;
    let mut _2: u64;
    let mut _3: *mut u8;
    let mut _4: u64;
    let mut _5: *mut u8;
    let mut _6: T71_Option;
    let mut _7: *mut u8;
    let mut _8: T71_Option;
    let mut _9: *mut u8;
    let mut _10: T4_Instant;
    let mut _11: *mut u8;
    let mut _12: u128;
    let mut _13: T70_Pacer;
    _1 = _0;
    _2 = f161_clone(_1);
    _3 = _0.wrapping_add(8);
    _4 = f161_clone(_3);
    _5 = _0.wrapping_add(16);
    _6 = f297_clone(_5);
    _7 = _0.wrapping_add(64);
    _8 = f297_clone(_7);
    _9 = _0.wrapping_add(112);
    _10 = f298_clone(_9);
    _11 = _0.wrapping_add(128);
    _12 = f299_clone(_11);
    _13 = T70_Pacer { f0: _2, f1: _4, f2: _6, f3: _8, f4: _10, a5: [], f5: _12 };
    return _13;
}

/// `kongest::pacer::payload::impl-Pacer::set`
pub unsafe fn f145_set(mut _0: *mut u8, mut _1: u64, mut _2: T1_Duration, mut _3: T4_Instant) -> () {
    let mut _4: *mut u8;
    let mut _5: ();
    let mut _6: u64;
    let mut _7: u128;
    let mut _8: u128;
    let mut _9: u128;
    let mut _10: u128;
    let mut _11: u64;
    let mut _12: T71_Option;
    let mut _13: T71_Option;
    _4 = _0;
    _5 = f300_refill(_4, _3);
    _0.cast::<u64>().write(_1);
    _6 = f295_capacity(_1, _2);
    _0.wrapping_add(8).cast::<u64>().write(_6);
    _8 = _0.wrapping_add(128).cast::<u128>().read();
    _11 = _0.wrapping_add(8).cast::<u64>().read();
    _10 = f296_from(_11);
    _9 = rt::Int::mul(_10, 8000000000u128);
    _7 = f301_min(_8, _9);
    _0.wrapping_add(128).cast::<u128>().write(_7);
    _12 = T71_Option::v0();
    _0.wrapping_add(64).cast::<T71_Option>().write(_12);
    _13 = T71_Option::v0();
    _0.wrapping_add(16).cast::<T71_Option>().write(_13);
    return ();
}

/// `kongest::pacer::payload::impl-Pacer::available`
pub unsafe fn f146_available(mut _0: *mut u8, mut _1: T4_Instant) -> u64 {
    let mut _2: u64;
    let mut _3: *mut u8;
    let mut _4: ();
    let mut _5: u128;
    let mut _6: u128;
    _3 = _0;
    _4 = f300_refill(_3, _1);
    _6 = _0.wrapping_add(128).cast::<u128>().read();
    _5 = rt::Int::div(_6, 8000000000u128);
    _2 = rt::exact!(_5, u128, u64);
    return _2;
}

/// `kongest::pacer::payload::impl-Pacer::capacity`
pub unsafe fn f147_capacity(mut _0: *mut u8) -> u64 {
    let mut _1: u64;
    _1 = _0.wrapping_add(8).cast::<u64>().read();
    return _1;
}

/// `kongest::pacer::payload::impl-Pacer::preempt`
pub unsafe fn f148_preempt(mut _0: *mut u8, mut _1: T4_Instant) -> () {
    let mut _2: *mut u8;
    let mut _3: ();
    let mut _4: bool;
    let mut _5: *mut u8;
    let mut _6: T71_Option;
    let mut _7: *mut u8;
    _2 = _0;
    _3 = f300_refill(_2, _1);
    _5 = _0.wrapping_add(64);
    _4 = f302_is_none(_5);
    if _4 {
        _7 = _0.wrapping_add(16);
        _6 = f303_take(_7);
        _0.wrapping_add(64).cast::<T71_Option>().write(_6);
    }
    return ();
}

/// `kongest::pacer::payload::impl-Pacer::cancel_wait`
pub unsafe fn f149_cancel_wait(mut _0: *mut u8) -> () {
    let mut _1: T71_Option;
    let mut _2: *mut u8;
    _2 = _0.wrapping_add(64);
    _1 = f303_take(_2);
    _0.wrapping_add(16).cast::<T71_Option>().write(_1);
    return ();
}

/// `kongest::pacer::payload::impl-Pacer::take`
pub unsafe fn f150_take(mut _0: *mut u8, mut _1: u64, mut _2: T4_Instant) -> bool {
    let mut _3: bool;
    let mut _4: u128;
    let mut _5: *mut u8;
    let mut _6: ();
    let mut _7: u128;
    let mut _8: bool;
    let mut _9: u64;
    let mut _10: u128;
    let mut _11: T100_Option;
    let mut _12: u128;
    let mut _13: *mut u8;
    let mut _14: *mut u8;
    let mut _15: bool;
    let mut _16: bool;
    let mut _17: u64;
    let mut _18: u128;
    let mut _19: u128;
    let mut _20: u128;
    let mut _21: T71_Option;
    let mut _25: u32;
    _5 = _0;
    _6 = f300_refill(_5, _2);
    _7 = f296_from(_1);
    _4 = rt::Int::mul(_7, 8000000000u128);
    _9 = _0.wrapping_add(8).cast::<u64>().read();
    _8 = _1 <= _9;
    if _8 {
        'b0: {
            'b1: {
                _12 = _0.wrapping_add(128).cast::<u128>().read();
                _11 = f304_checked_sub(_12, _4);
                _25 = rt::Enum::variant_of(&_11);
                match _25 as u32 {
                    1 => {
                    }
                    _ => {
                        break 'b1;
                    }
                }
                _10 = rt::field::<_, u128>(&_11, 1, 16);
                break 'b0;
            }
            return false;
        }
        _0.wrapping_add(128).cast::<u128>().write(_10);
    } else {
        'b2: {
            'b3: {
                _14 = _0.wrapping_add(16);
                _25 = <T71_Option as rt::Enum>::variant(_14, true);
                match _25 as u32 {
                    1 => {
                    }
                    _ => {
                        break 'b3;
                    }
                }
                _13 = _14.wrapping_add(16);
                break 'b2;
            }
            return false;
        }
        'b4: {
            'b5: {
                'b6: {
                    'b7: {
                        _17 = _13.wrapping_add(16).cast::<u64>().read();
                        _15 = _17 != _1;
                        if _15 {
                        } else {
                            break 'b7;
                        }
                        break 'b6;
                    }
                    _19 = _0.wrapping_add(128).cast::<u128>().read();
                    _20 = _13.cast::<u128>().read();
                    _18 = rt::Int::add(_19, _20);
                    _16 = _18 < _4;
                    if _16 {
                    } else {
                        break 'b5;
                    }
                }
                return false;
            }
        }
        _0.wrapping_add(128).cast::<u128>().write(0u128);
        _21 = T71_Option::v0();
        _0.wrapping_add(16).cast::<T71_Option>().write(_21);
    }
    _3 = true;
    return _3;
}

/// `kongest::pacer::payload::impl-Pacer::ready_at`
pub unsafe fn f151_ready_at(mut _0: *mut u8, mut _1: u64, mut _2: T4_Instant) -> T10_Option {
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T10_Option;
    let mut _6: u128;
    let mut _7: u128;
    let mut _8: u128;
    let mut _9: T4_Instant;
    let mut _10: *mut u8;
    let mut _11: ();
    let mut _12: T4_Instant;
    let mut _13: bool;
    let mut _14: T91_Option;
    let mut _15: *mut u8;
    let mut _16: T101_closure_1;
    let mut _17: *mut u8;
    let mut _18: T71_Option;
    let mut _19: T91_Option;
    let mut _20: *mut u8;
    let mut _21: T102_closure_2;
    let mut _22: u128;
    let mut _23: u128;
    let mut _24: u128;
    let mut _25: u64;
    let mut _26: u128;
    let mut _27: bool;
    let mut _28: T10_Option;
    let mut _29: T4_Instant;
    let mut _30: bool;
    let mut _31: u64;
    let mut _32: T10_Option;
    let mut _33: u128;
    let mut _34: u64;
    let mut _35: T10_Option;
    let mut _36: *mut u8;
    let mut _37: T1_Duration;
    let mut _38: u64;
    let mut _39: T11_Option;
    let mut _40: T103_Result;
    let mut _41: u64;
    let mut _42: T10_Option;
    let mut _43: T4_Instant;
    let mut _44: T10_Option;
    let mut _45: bool;
    let mut _46: u64;
    let mut _47: u64;
    let mut _48: T71_Option;
    let mut _49: T72_Reservation;
    let mut _50: u64;
    let mut _54: u32;
    {
        let mut storage = core::mem::MaybeUninit::<u64>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T4_Instant>::uninit();
            _4 = (&raw mut storage).cast::<u8>();
            _3.cast::<u64>().write(_1);
            _4.cast::<T4_Instant>().write(_2);
            _10 = _0;
            _12 = _4.cast::<T4_Instant>().read();
            _11 = f300_refill(_10, _12);
            _15 = _0.wrapping_add(16);
            _14 = f305_as_ref(_15);
            _17 = _3;
            _16 = T101_closure_1 { f0: _17 };
            _13 = f306_is_some_and(_14, _16);
            if _13 {
                _18 = T71_Option::v0();
                _0.wrapping_add(16).cast::<T71_Option>().write(_18);
            }
            _20 = _0.wrapping_add(16);
            _19 = f305_as_ref(_20);
            _21 = T102_closure_2 {  };
            _6 = f307_map_or(_19, 0u128, _21);
            _25 = _3.cast::<u64>().read();
            _23 = f296_from(_25);
            _22 = rt::Int::mul(_23, 8000000000u128);
            _26 = _0.wrapping_add(128).cast::<u128>().read();
            _24 = rt::Int::add(_26, _6);
            _7 = f308_saturating_sub(_22, _24);
            _27 = _7 == 0u128;
            if _27 {
                _29 = _4.cast::<T4_Instant>().read();
                _28 = T10_Option::v1(_29);
                return _28;
            }
            _31 = _0.cast::<u64>().read();
            _30 = _31 == 0u64;
            if _30 {
                _32 = T10_Option::v0();
                return _32;
            }
            _34 = _0.cast::<u64>().read();
            _33 = f296_from(_34);
            _8 = f309_div_ceil(_7, _33);
            _36 = _4;
            _40 = f310_try_from(_8);
            _39 = f311_ok(_40);
            _54 = rt::Enum::variant_of(&_39);
            match _54 as u32 {
                1 => {
                    _41 = rt::field::<_, u64>(&_39, 1, 8);
                    _38 = _41;
                }
                0 => {
                    _42 = T10_Option::v0();
                    return _42;
                }
                _ => {
                    rt::unreachable();
                }
            }
            _37 = f312_from_nanos(_38);
            _35 = f313_checked_add(_36, _37);
            _54 = rt::Enum::variant_of(&_35);
            match _54 as u32 {
                1 => {
                    _43 = rt::field::<_, T4_Instant>(&_35, 1, 8);
                    _9 = _43;
                }
                0 => {
                    _44 = T10_Option::v0();
                    return _44;
                }
                _ => {
                    rt::unreachable();
                }
            }
            _46 = _3.cast::<u64>().read();
            _47 = _0.wrapping_add(8).cast::<u64>().read();
            _45 = _46 > _47;
            if _45 {
                _50 = _3.cast::<u64>().read();
                _49 = T72_Reservation { f0: _50, a1: [], f1: _6 };
                _48 = T71_Option::v1(_49);
                _0.wrapping_add(16).cast::<T71_Option>().write(_48);
            }
            _5 = T10_Option::v1(_9);
            return _5;
        }
    }
    rt::unreachable()
}

/// `alloc::vec::impl-Drop-for-Vec-T-A::drop<kongest::Lost, alloc::alloc::Global, impl core::ops::impl-Drop-for-T<kongest::Lost>, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<alloc::alloc::Global>>`
pub unsafe fn f152_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: T14_Header;
    let mut _3: *mut u8;
    let mut _4: ();
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: T15_Global;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: ();
    let mut _11: usize;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _14: T15_Global;
    let mut _15: *mut u8;
    let mut _19: ();
    _1 = _0;
    _3 = _1;
    _4 = f314_truncate(_3, 0usize);
    _2 = _1.cast::<T14_Header>().read();
    {
        let mut storage = core::mem::MaybeUninit::<T15_Global>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _6 = _1.wrapping_add(rt::pick(12, 24));
        _7 = _6.cast::<T15_Global>().read();
        _5.cast::<T15_Global>().write(_7);
        _8 = _5;
        _9 = _2.f0;
        _11 = _2.f1;
        _10 = f315_deallocate_in(_8, _9, _11);
        _12 = _1.wrapping_add(rt::pick(12, 24));
        _14 = _5.cast::<T15_Global>().read();
        _12.cast::<T15_Global>().write(_14);
        _13 = ();
    }
    _15 = _0.wrapping_add(rt::pick(12, 24));
    _19 = f316_drop(_15);
    return ();
}

/// `kongest::bbr3::Bbr3::impl-Drop::drop`
#[inline]
pub unsafe fn f153_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0.wrapping_add(640);
    _5 = f317_drop(_1);
    return ();
}

/// `kongest::cubic::Cubic::impl-Drop::drop`
#[inline]
pub unsafe fn f154_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `kongest::pacer::payload::Pacer::impl-Drop::drop`
#[inline]
pub unsafe fn f155_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `core::cmp::min<u32, impl core::cmp::scalars::impl-Ord-for-u32, impl core::ops::impl-Drop-for-T<u32>>`
pub unsafe fn f156_min(mut _0: u32, mut _1: u32) -> u32 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: u32;
    let mut _5: bool;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: T106_Option;
    let mut _10: bool;
    let mut _11: bool;
    let mut _12: *mut u8;
    let mut _15: u32;
    let mut _16: ();
    {
        let mut storage = core::mem::MaybeUninit::<u32>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<u32>::uninit();
            _3 = (&raw mut storage).cast::<u8>();
            _10 = false;
            _11 = false;
            _2.cast::<u32>().write(_0);
            _11 = true;
            _3.cast::<u32>().write(_1);
            _10 = true;
            {
                let mut storage = core::mem::MaybeUninit::<T106_Option>::uninit();
                _6 = (&raw mut storage).cast::<u8>();
                _7 = _3;
                _8 = _2;
                _9 = f318_partial_cmp(_7, _8);
                _6.cast::<T106_Option>().write(_9);
                'b0: {
                    'b1: {
                        _15 = <T106_Option as rt::Enum>::variant(_6, true);
                        match _15 as u32 {
                            1 => {
                            }
                            _ => {
                                break 'b1;
                            }
                        }
                        _15 = <T107_Ordering as rt::Enum>::variant(_6, true);
                        match _15 as u32 {
                            0 => {
                            }
                            _ => {
                                break 'b1;
                            }
                        }
                        _5 = true;
                        break 'b0;
                    }
                    'b2: {
                        _5 = false;
                        break 'b0;
                    }
                }
            }
            if _5 {
                _4 = _3.cast::<u32>().read();
                _10 = false;
            } else {
                _4 = _2.cast::<u32>().read();
                _11 = false;
            }
            if _10 {
                _12 = _3;
                _16 = f319_drop(_12);
            }
            _10 = false;
            if _11 {
                _12 = _2;
                _16 = f319_drop(_12);
            }
            _11 = false;
            return _4;
        }
    }
    rt::unreachable()
}

/// `core::time::impl-Duration::carried`
#[inline]
pub unsafe fn f157_carried(mut _0: u64, mut _1: u64) -> T37_Option {
    let mut _2: T37_Option;
    let mut _3: u64;
    let mut _4: bool;
    let mut _5: u64;
    let mut _6: T37_Option;
    let mut _7: T1_Duration;
    let mut _8: u64;
    let mut _9: u32;
    let mut _10: u64;
    _3 = rt::Int::div(_1, 1000000000u64);
    _5 = !_0;
    _4 = _3 > _5;
    if _4 {
        _6 = T37_Option::v0();
        return _6;
    }
    _8 = rt::Int::add(_0, _3);
    _10 = rt::Int::rem(_1, 1000000000u64);
    _9 = rt::exact!(_10, u64, u32);
    _7 = T1_Duration { f0: _8, f1: _9 };
    _2 = T37_Option::v1(_7);
    return _2;
}

/// `core::time::impl-Duration::new::string-0`
pub static S0_string_0: rt::Static<[u8; 22]> = rt::Static::new(unsafe { *b"overflow in a Duration" });

/// `core::panicking::abort`
#[inline(never)]
pub unsafe fn f158_abort(mut _0: T87_RefStr, mut _1: T88_Location) -> T89_generated_7f443bcd057b90f4 {
    let mut _2: T89_generated_7f443bcd057b90f4;
    let mut _3: T87_RefStr;
    let mut _4: T86_RefSlice;
    let mut _5: T86_RefSlice;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: T88_Location;
    let mut _11: T108_LocationText;
    let mut _12: *mut u8;
    let mut _14: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T108_LocationText>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T88_Location>::uninit();
            _9 = (&raw mut storage).cast::<u8>();
            _3 = _0;
            _10 = f320_aborting_caller(_1);
            _9.cast::<T88_Location>().write(_10);
            _8 = _9;
            _11 = f321_text(_8);
            _7.cast::<T108_LocationText>().write(_11);
            _6 = _7;
            _5 = f322_as_bytes(_6);
            _14 = _5.f1;
            _12 = _5.f0;
            _4 = T86_RefSlice { f0: _12, f1: _14 };
            _2 = f323_abort_at(_3, _4);
        }
    }
    return _2;
}

/// `core::default::impl-Default-for-u64::default`
#[inline]
pub unsafe fn f159_default() -> u64 {
    let mut _0: u64;
    _0 = 0u64;
    return _0;
}

/// `core::option::impl-Default-for-Option-T::default<kio::clock::Instant>`
#[inline]
pub unsafe fn f160_default() -> T10_Option {
    let mut _0: T10_Option;
    _0 = T10_Option::v0();
    return _0;
}

/// `core::clone::impl-Clone-for-T::clone<u64>`
#[inline]
pub unsafe fn f161_clone(mut _0: *mut u8) -> u64 {
    let mut _1: u64;
    _1 = _0.cast::<u64>().read();
    return _1;
}

/// `core::option::Option::impl-Clone::clone<kio::clock::Instant, impl kio::clock::Instant::impl-Clone>`
#[inline]
pub unsafe fn f162_clone(mut _0: *mut u8) -> T10_Option {
    let mut _1: T10_Option;
    let mut _2: *mut u8;
    let mut _3: T4_Instant;
    let mut _4: T10_Option;
    let mut _8: u32;
    _8 = <T10_Option as rt::Enum>::variant(_0, true);
    match _8 as u32 {
        0 => {
            _1 = T10_Option::v0();
            return _1;
        }
        1 => {
            _2 = _0.wrapping_add(8);
            _3 = f298_clone(_2);
            _4 = T10_Option::v1(_3);
            return _4;
        }
        _ => {
            rt::unreachable();
        }
    }
    rt::unreachable()
}

/// `core::convert::impl-From-u16-for-u64::from`
#[inline]
pub unsafe fn f163_from(mut _0: u16) -> u64 {
    let mut _1: u64;
    _1 = _0 as u64;
    return _1;
}

/// `core::option::impl-Option-T-2::unwrap_or<kio::clock::Instant, impl core::ops::impl-Drop-for-T<kio::clock::Instant>>`
#[inline]
pub unsafe fn f164_unwrap_or(mut _0: T10_Option, mut _1: T4_Instant) -> T4_Instant {
    let mut _2: *mut u8;
    let mut _3: T4_Instant;
    let mut _4: T4_Instant;
    let mut _5: ();
    let mut _6: bool;
    let mut _7: *mut u8;
    let mut _10: u32;
    let mut _11: ();
    {
        let mut storage = core::mem::MaybeUninit::<T10_Option>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _6 = false;
        _2.cast::<T10_Option>().write(_0);
        _6 = true;
        _10 = <T10_Option as rt::Enum>::variant(_2, true);
        match _10 as u32 {
            1 => {
                _6 = false;
                _4 = _2.wrapping_add(8).cast::<T4_Instant>().read();
                _5 = f324_drop(_1);
                _3 = _4;
            }
            0 => {
                _3 = _1;
            }
            _ => {
                rt::unreachable();
            }
        }
        if _6 {
            _7 = _2;
            _11 = f325_drop(_7);
        }
        _6 = false;
        return _3;
    }
    rt::unreachable()
}

/// `core::cmp::Ord::min<u64, impl core::cmp::scalars::impl-Ord-for-u64, impl core::ops::impl-Drop-for-T<u64>>`
pub unsafe fn f165_min(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64;
    _2 = f326_min(_0, _1);
    return _2;
}

/// `core::slice::iter::impl-IntoIterator-for-a-T::into_iter<kongest::Acked>`
pub unsafe fn f166_into_iter(mut _0: T75_RefSlice) -> T90_Iter {
    let mut _1: T90_Iter;
    _1 = f327_iter(_0);
    return _1;
}

/// `core::slice::iter::impl-Iterator-for-Iter-a-T::next<kongest::Acked>`
pub unsafe fn f167_next(mut _0: *mut u8) -> T91_Option {
    let mut _1: T91_Option;
    let mut _2: T75_RefSlice;
    let mut _3: usize;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: T91_Option;
    let mut _7: usize;
    let mut _8: *mut u8;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _12: usize;
    let mut _16: *mut u8;
    _2 = _0.cast::<T75_RefSlice>().read();
    _3 = _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _5 = _2.f1;
    _4 = _3 >= _5;
    if _4 {
        _6 = T91_Option::v0();
        return _6;
    }
    _7 = rt::Int::add(_3, 1usize);
    _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_7);
    _9 = _3;
    _12 = _2.f1;
    _10 = _2.f0;
    _12 = rt::Int::sub(_12, _9);
    _12 = rt::Int::sub(_12, 1usize);
    _16 = _10.cast::<T42_Acked>().wrapping_add(_9).cast::<u8>();
    _8 = _16;
    _1 = T91_Option::v1(_8);
    return _1;
}

/// `core::num::unsigned::arithmetic::impl-u64::saturating_add`
#[inline]
pub unsafe fn f168_saturating_add(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64;
    _2 = _0.saturating_add(_1);
    return _2;
}

/// `core::slice::iter::Iter::impl-Drop::drop<kongest::Acked>`
#[inline]
pub unsafe fn f169_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `kongest::rate::newest`
pub unsafe fn f170_newest(mut _0: *mut u8) -> T91_Option {
    let mut _1: T91_Option;
    let mut _2: usize;
    let mut _3: usize;
    let mut _4: T75_RefSlice;
    let mut _5: usize;
    let mut _6: *mut u8;
    let mut _7: usize;
    let mut _8: *mut u8;
    let mut _10: usize;
    let mut _14: *mut u8;
    _4 = _0.wrapping_add(8).cast::<T75_RefSlice>().read();
    _2 = f328_len(_4);
    _3 = _2;
    match _3 as u64 {
        0 => {
            _1 = T91_Option::v0();
        }
        _ => {
            _5 = _2;
            _7 = rt::Int::sub(_5, 1usize);
            _10 = _0.wrapping_add(rt::pick(12, 16)).cast::<usize>().read();
            _8 = rt::non_null(_0.wrapping_add(8).cast::<*mut u8>().read());
            _10 = rt::Int::sub(_10, _7);
            _10 = rt::Int::sub(_10, 1usize);
            _14 = _8.cast::<T42_Acked>().wrapping_add(_7).cast::<u8>();
            _6 = _14;
            _1 = T91_Option::v1(_6);
        }
    }
    return _1;
}

/// `core::slice::iter::impl-IntoIterator-for-a-T::into_iter<kongest::Lost>`
pub unsafe fn f171_into_iter(mut _0: T77_RefSlice) -> T92_Iter {
    let mut _1: T92_Iter;
    _1 = f329_iter(_0);
    return _1;
}

/// `core::slice::iter::impl-Iterator-for-Iter-a-T::next<kongest::Lost>`
pub unsafe fn f172_next(mut _0: *mut u8) -> T91_Option {
    let mut _1: T91_Option;
    let mut _2: T77_RefSlice;
    let mut _3: usize;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: T91_Option;
    let mut _7: usize;
    let mut _8: *mut u8;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _12: usize;
    let mut _16: *mut u8;
    _2 = _0.cast::<T77_RefSlice>().read();
    _3 = _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _5 = _2.f1;
    _4 = _3 >= _5;
    if _4 {
        _6 = T91_Option::v0();
        return _6;
    }
    _7 = rt::Int::add(_3, 1usize);
    _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_7);
    _9 = _3;
    _12 = _2.f1;
    _10 = _2.f0;
    _12 = rt::Int::sub(_12, _9);
    _12 = rt::Int::sub(_12, 1usize);
    _16 = _10.cast::<T78_Lost>().wrapping_add(_9).cast::<u8>();
    _8 = _16;
    _1 = T91_Option::v1(_8);
    return _1;
}

/// `core::slice::iter::Iter::impl-Drop::drop<kongest::Lost>`
#[inline]
pub unsafe fn f173_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `core::cmp::impl-u64::max`
#[inline]
pub unsafe fn f174_max(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64;
    _2 = Ord::max(_0, _1);
    return _2;
}

/// `core::option::impl-Option-T-3::map<kio::clock::Instant, u64, facade::at::closure-1, impl facade::at::closure-1::FnOnce, impl core::ops::impl-Drop-for-T<facade::at::closure-1>>`
#[inline]
pub unsafe fn f175_map(mut _0: T10_Option, mut _1: T93_closure_1) -> T11_Option {
    let mut _2: *mut u8;
    let mut _3: T11_Option;
    let mut _4: T4_Instant;
    let mut _5: u64;
    let mut _6: T93_closure_1;
    let mut _7: T109_generated_f8fa5e1c5000811a;
    let mut _8: bool;
    let mut _9: *mut u8;
    let mut _12: u32;
    let mut _13: ();
    {
        let mut storage = core::mem::MaybeUninit::<T93_closure_1>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _8 = false;
        _2.cast::<T93_closure_1>().write(_1);
        _8 = true;
        _12 = rt::Enum::variant_of(&_0);
        match _12 as u32 {
            1 => {
                _4 = rt::field::<_, T4_Instant>(&_0, 1, 8);
                _6 = _2.cast::<T93_closure_1>().read();
                _8 = false;
                _7 = T109_generated_f8fa5e1c5000811a { f0: _4 };
                _5 = f330_call_once(_6, _7);
                _3 = T11_Option::v1(_5);
            }
            0 => {
                _3 = T11_Option::v0();
            }
            _ => {
                rt::unreachable();
            }
        }
        if _8 {
            _9 = _2;
            _13 = f331_drop(_9);
        }
        _8 = false;
        return _3;
    }
    rt::unreachable()
}

/// `alloc::vec::buffer::dangling_address<kongest::Lost>`
#[inline]
pub unsafe fn f176_dangling_address() -> usize {
    let mut _0: usize;
    let mut _1: usize;
    let mut _2: bool;
    _1 = align_of::<T78_Lost>();
    _2 = _1 < 16usize;
    if _2 {
        _0 = 16usize;
    } else {
        _0 = _1;
    }
    return _0;
}

/// `alloc::vec::buffer::doubled`
#[inline]
pub unsafe fn f177_doubled(mut _0: usize, mut _1: usize) -> usize {
    let mut _2: usize;
    let mut _3: usize;
    let mut _4: usize;
    _3 = rt::Int::mul(2usize, _0);
    _4 = f332_least_capacity(_1);
    _2 = f333_max(_3, _4);
    return _2;
}

/// `alloc::vec::buffer::grow_to<kongest::Lost, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f178_grow_to(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> *mut u8 {
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: T15_Global;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _14: T15_Global;
    _5 = size_of::<T78_Lost>();
    _6 = align_of::<T78_Lost>();
    {
        let mut storage = core::mem::MaybeUninit::<T15_Global>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        _9 = _0;
        _10 = _9.cast::<T15_Global>().read();
        _7.cast::<T15_Global>().write(_10);
        _11 = _7;
        _12 = _1;
        _8 = f334_resize_or_abort(_11, _12, _2, _3, _5, _6);
        _14 = _7.cast::<T15_Global>().read();
        _0.cast::<T15_Global>().write(_14);
        _13 = ();
        _4 = _8;
    }
    return _4;
}

/// `alloc::vec::slot<kongest::Lost>`
#[inline]
pub unsafe fn f179_slot(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T78_Lost>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _2 = _3.with_addr(_4);
    return _2;
}

/// `std::sync::arc::with_one_owner<kongest::bbr3::Config>`
pub unsafe fn f180_with_one_owner(mut _0: T79_Config) -> *mut u8 {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: T110_ArcInner;
    let mut _5: ();
    _2 = f335_allocate_one();
    _3 = _2;
    _4 = T110_ArcInner { f0: 1usize, f1: 1usize, f2: _0 };
    _3.cast::<T110_ArcInner>().write(_4);
    _5 = ();
    _1 = _2;
    return _1;
}

/// `rand_pcg::impl-Pcg32::seed_from_u64`
pub unsafe fn f181_seed_from_u64(mut _0: u64) -> T28_Pcg32 {
    let mut _1: T28_Pcg32;
    let mut _2: u64;
    let mut _3: u32;
    let mut _4: u64;
    let mut _5: u32;
    let mut _6: u64;
    let mut _7: u32;
    let mut _8: u32;
    let mut _9: u64;
    let mut _10: *mut u8;
    let mut _11: T111_generated_5515cc7a453fbe40;
    let mut _12: T111_generated_5515cc7a453fbe40;
    let mut _13: T111_generated_5515cc7a453fbe40;
    let mut _14: T111_generated_5515cc7a453fbe40;
    let mut _15: u64;
    let mut _16: u64;
    let mut _17: u64;
    let mut _18: T28_Pcg32;
    let mut _19: *mut u8;
    let mut _20: ();
    {
        let mut storage = core::mem::MaybeUninit::<T28_Pcg32>::uninit();
        _10 = (&raw mut storage).cast::<u8>();
        _11 = f336_seed_word(_0);
        _2 = _11.f0;
        _3 = _11.f1;
        _12 = f336_seed_word(_2);
        _4 = _12.f0;
        _5 = _12.f1;
        _13 = f336_seed_word(_4);
        _6 = _13.f0;
        _7 = _13.f1;
        _14 = f336_seed_word(_6);
        _8 = _14.f1;
        _15 = f337_joined(_7, _8);
        _9 = _15 | 1u64;
        _17 = f337_joined(_3, _5);
        _16 = f338_wrapping_add(_17, _9);
        _18 = T28_Pcg32 { f0: _16, f1: _9 };
        _10.cast::<T28_Pcg32>().write(_18);
        _19 = _10;
        _20 = f339_step(_19);
        _1 = _10.cast::<T28_Pcg32>().read();
    }
    return _1;
}

/// `core::cmp::Ord::max<u16, impl core::cmp::scalars::impl-Ord-for-u16, impl core::ops::impl-Drop-for-T<u16>>`
pub unsafe fn f182_max(mut _0: u16, mut _1: u16) -> u16 {
    let mut _2: u16;
    _2 = f340_max(_0, _1);
    return _2;
}

/// `std::sync::arc::impl-Deref-for-Arc-T::deref<kongest::bbr3::Config>`
pub unsafe fn f183_deref(mut _0: *mut u8) -> *mut u8 {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    _3 = rt::non_null(_0.cast::<*mut u8>().read());
    _2 = _3;
    _1 = _2.wrapping_add(rt::pick(8, 16));
    return _1;
}

/// `kongest::float::to_f64`
pub unsafe fn f184_to_f64(mut _0: u64) -> f64 {
    let mut _1: f64;
    let mut _2: f64;
    let mut _3: u64;
    _2 = f341_cast(_0);
    _3 = f342_to_bits(_2);
    _1 = f343_from_bits(_3);
    return _1;
}

/// `kongest::bbr3::STARTUP_PACING_GAIN`
#[inline]
pub unsafe fn f185_STARTUP_PACING_GAIN() -> T27_Gain {
    let mut _0: T27_Gain;
    let mut _1: *mut u8;
    _1 = S7_constant_value.get();
    _0 = _1.cast::<T27_Gain>().read();
    return _0;
}

/// `kongest::float::impl-Gain::get`
pub unsafe fn f186_get(mut _0: T27_Gain) -> f64 {
    let mut _1: f64;
    _1 = _0.f0;
    return _1;
}

/// `kongest::pacer::impl-Pacer::new`
pub unsafe fn f187_new(mut _0: T1_Duration, mut _1: u64, mut _2: u16, mut _3: T4_Instant) -> T21_Pacer {
    let mut _4: T21_Pacer;
    let mut _5: u64;
    let mut _6: T22_Option;
    let mut _7: T23_WindowInputs;
    let mut _8: T24_Refill;
    let mut _9: T4_Instant;
    let mut _10: T25_Option;
    _5 = f344_optimal_capacity(_0, _1, _2);
    _7 = T23_WindowInputs { f0: _1, f1: _2 };
    _6 = T22_Option::v1(_7);
    _9 = _3;
    _10 = T25_Option::v0();
    _8 = T24_Refill { f0: _9, f1: _10, f2: 0u64 };
    _4 = T21_Pacer { f0: _5, f1: _6, f2: _5, f3: 0u64, f4: _8 };
    return _4;
}

/// `kongest::bbr3::DEFAULT_PACING_GAIN`
#[inline]
pub unsafe fn f188_DEFAULT_PACING_GAIN() -> T27_Gain {
    let mut _0: T27_Gain;
    let mut _1: *mut u8;
    _1 = S8_constant_value.get();
    _0 = _1.cast::<T27_Gain>().read();
    return _0;
}

/// `kongest::bbr3::PROBE_BW_DOWN_PACING_GAIN`
#[inline]
pub unsafe fn f189_PROBE_BW_DOWN_PACING_GAIN() -> T27_Gain {
    let mut _0: T27_Gain;
    let mut _1: *mut u8;
    _1 = S9_constant_value.get();
    _0 = _1.cast::<T27_Gain>().read();
    return _0;
}

/// `kongest::bbr3::PROBE_BW_UP_PACING_GAIN`
#[inline]
pub unsafe fn f190_PROBE_BW_UP_PACING_GAIN() -> T27_Gain {
    let mut _0: T27_Gain;
    let mut _1: *mut u8;
    _1 = S10_constant_value.get();
    _0 = _1.cast::<T27_Gain>().read();
    return _0;
}

/// `kongest::bbr3::DRAIN_PACING_GAIN`
#[inline]
pub unsafe fn f191_DRAIN_PACING_GAIN() -> T27_Gain {
    let mut _0: T27_Gain;
    let mut _1: *mut u8;
    _1 = S11_constant_value.get();
    _0 = _1.cast::<T27_Gain>().read();
    return _0;
}

/// `kongest::bbr3::PACING_MARGIN_PERCENT`
#[inline]
pub unsafe fn f192_PACING_MARGIN_PERCENT() -> T27_Gain {
    let mut _0: T27_Gain;
    let mut _1: *mut u8;
    _1 = S12_constant_value.get();
    _0 = _1.cast::<T27_Gain>().read();
    return _0;
}

/// `kongest::bbr3::DEFAULT_CWND_GAIN`
#[inline]
pub unsafe fn f193_DEFAULT_CWND_GAIN() -> T27_Gain {
    let mut _0: T27_Gain;
    let mut _1: *mut u8;
    _1 = S13_constant_value.get();
    _0 = _1.cast::<T27_Gain>().read();
    return _0;
}

/// `kongest::bbr3::PROBE_BW_UP_CWND_GAIN`
#[inline]
pub unsafe fn f194_PROBE_BW_UP_CWND_GAIN() -> T27_Gain {
    let mut _0: T27_Gain;
    let mut _1: *mut u8;
    _1 = S14_constant_value.get();
    _0 = _1.cast::<T27_Gain>().read();
    return _0;
}

/// `kongest::float::impl-Bandwidth::ZERO`
#[inline]
pub unsafe fn f195_ZERO() -> T32_Bandwidth {
    let mut _0: T32_Bandwidth;
    _0 = T32_Bandwidth { f0: f64::from_bits(0x0) };
    return _0;
}

/// `kongest::float::impl-Cap::NONE`
#[inline]
pub unsafe fn f196_NONE() -> T33_Cap {
    let mut _0: T33_Cap;
    _0 = T33_Cap { f0: f64::from_bits(0x7ff0000000000000) };
    return _0;
}

/// `core::time::impl-Duration::from_secs`
#[inline]
pub unsafe fn f197_from_secs(mut _0: u64) -> T1_Duration {
    let mut _1: T1_Duration;
    _1 = T1_Duration { f0: _0, f1: 0u32 };
    return _1;
}

/// `kongest::bbr3::CycleMax::impl-Default::default`
#[inline]
pub unsafe fn f198_default() -> T34_CycleMax {
    let mut _0: T34_CycleMax;
    let mut _1: [T32_Bandwidth; 2];
    let mut _2: u64;
    _1 = f345_default();
    _2 = f159_default();
    _0 = T34_CycleMax { f0: _1, f1: _2 };
    return _0;
}

/// `kongest::bbr3::max_filter::impl-MaxFilter::new`
pub unsafe fn f199_new(mut _0: u64) -> T35_MaxFilter {
    let mut _1: T35_MaxFilter;
    let mut _2: [T36_MaxSample; 3];
    let mut _3: T36_MaxSample;
    _3 = f346_default();
    _2 = [_3; 3];
    _1 = T35_MaxFilter { f0: _0, f1: _2 };
    return _1;
}

/// `kongest::bbr3::MIN_RTT_FILTER_LEN`
#[inline]
pub unsafe fn f200_MIN_RTT_FILTER_LEN() -> T1_Duration {
    let mut _0: T1_Duration;
    let mut _1: *mut u8;
    _1 = S15_constant_value.get();
    _0 = _1.cast::<T1_Duration>().read();
    return _0;
}

/// `kongest::bbr3::PROBE_RTT_CWND_GAIN`
#[inline]
pub unsafe fn f201_PROBE_RTT_CWND_GAIN() -> T27_Gain {
    let mut _0: T27_Gain;
    let mut _1: *mut u8;
    _1 = S16_constant_value.get();
    _0 = _1.cast::<T27_Gain>().read();
    return _0;
}

/// `core::time::impl-Duration::from_millis`
#[inline]
pub unsafe fn f202_from_millis(mut _0: u64) -> T1_Duration {
    let mut _1: T1_Duration;
    let mut _2: u64;
    let mut _3: u32;
    let mut _4: u32;
    let mut _5: u64;
    _2 = rt::Int::div(_0, 1000u64);
    _5 = rt::Int::rem(_0, 1000u64);
    _4 = rt::exact!(_5, u64, u32);
    _3 = rt::Int::mul(_4, 1000000u32);
    _1 = T1_Duration { f0: _2, f1: _3 };
    return _1;
}

/// `kongest::bbr3::Newly::impl-Default::default`
#[inline]
pub unsafe fn f203_default() -> T40_Newly {
    let mut _0: T40_Newly;
    let mut _1: u64;
    let mut _2: T10_Option;
    let mut _3: T41_Option;
    _1 = f159_default();
    _2 = f160_default();
    _3 = f347_default();
    _0 = T40_Newly { f0: _1, f1: _2, f2: _3 };
    return _0;
}

/// `kongest::bbr3::RENO_ROUNDS_BOUNDS`
#[inline]
pub unsafe fn f204_RENO_ROUNDS_BOUNDS() -> [u64; 2] {
    let mut _0: [u64; 2];
    _0 = [62u64, 63u64];
    return _0;
}

/// `kongest::bbr3::delay::impl-Default-for-Detector::default`
pub unsafe fn f205_default() -> T46_Detector {
    let mut _0: T46_Detector;
    let mut _1: T47_Option;
    let mut _2: T47_Option;
    let mut _3: T49_Option;
    let mut _4: T51_Drift;
    let mut _5: T51_Drift;
    let mut _6: T52_VecDeque;
    let mut _7: usize;
    let mut _8: T54_Option;
    let mut _9: T49_Option;
    let mut _10: T55_Usage;
    let mut _11: T56_Vec;
    _1 = T47_Option::v0();
    _2 = T47_Option::v0();
    _3 = T49_Option::v0();
    _4 = f348_ZERO();
    _5 = f348_ZERO();
    _7 = rt::Int::add(20usize, 1usize);
    _6 = f349_with_capacity(_7);
    _8 = T54_Option::v0();
    _9 = T49_Option::v0();
    _10 = T55_Usage::v0();
    _11 = f350_new();
    _0 = T46_Detector { f0: _1, f1: _2, f2: 0u32, f3: 0u32, f4: _3, f5: _4, f6: _5, f7: _6, f8: f64::from_bits(0x0), f9: _8, f10: 0u32, f11: f64::from_bits(0x4029000000000000), f12: _9, f13: _10, f14: false, f15: _11 };
    return _0;
}

/// `kongest::bbr3::RttStepDown::impl-Default::default`
#[inline]
pub unsafe fn f206_default() -> T59_RttStepDown {
    let mut _0: T59_RttStepDown;
    let mut _1: T60_StepDownPhase;
    let mut _2: T61_StepDownRound;
    _1 = f351_default();
    _2 = f352_default();
    _0 = T59_RttStepDown { f0: _1, f1: _2 };
    return _0;
}

/// `std::sync::arc::impl-Drop-for-Arc-T::drop<kongest::bbr3::Config, impl kongest::bbr3::Config::impl-Drop>`
pub unsafe fn f207_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: *mut u8;
    let mut _7: usize;
    let mut _8: *mut u8;
    let mut _9: ();
    let mut _10: T112_Observer;
    let mut _11: ();
    let mut _12: *mut u8;
    _1 = _0;
    _2 = rt::non_null(_1.cast::<*mut u8>().read());
    _3 = _2;
    _6 = _3;
    _7 = !0usize;
    _5 = core::sync::atomic::AtomicUsize::from_ptr(_6.cast()).fetch_add(_7, core::sync::atomic::Ordering::SeqCst);
    _4 = _5 == 1usize;
    if _4 {
        _8 = _3.wrapping_add(rt::pick(8, 16));
        _12 = _8;
        _9 = f353_drop(_12);
        _10 = T112_Observer { f0: _2 };
        _11 = f354_release(_10);
    }
    return ();
}

/// `core::clone::impl-Clone-for-T::clone<bool>`
#[inline]
pub unsafe fn f208_clone(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    _1 = _0.cast::<bool>().read();
    return _1;
}

/// `core::clone::impl-Clone-for-T::clone<f64>`
#[inline]
pub unsafe fn f209_clone(mut _0: *mut u8) -> f64 {
    let mut _1: f64;
    _1 = _0.cast::<f64>().read();
    return _1;
}

/// `kongest::pacer::Pacer::impl-Clone::clone`
#[inline]
pub unsafe fn f210_clone(mut _0: *mut u8) -> T21_Pacer {
    let mut _1: *mut u8;
    let mut _2: u64;
    let mut _3: *mut u8;
    let mut _4: T22_Option;
    let mut _5: *mut u8;
    let mut _6: u64;
    let mut _7: *mut u8;
    let mut _8: u64;
    let mut _9: *mut u8;
    let mut _10: T24_Refill;
    let mut _11: T21_Pacer;
    _1 = _0;
    _2 = f161_clone(_1);
    _3 = _0.wrapping_add(8);
    _4 = f355_clone(_3);
    _5 = _0.wrapping_add(32);
    _6 = f161_clone(_5);
    _7 = _0.wrapping_add(40);
    _8 = f161_clone(_7);
    _9 = _0.wrapping_add(48);
    _10 = f356_clone(_9);
    _11 = T21_Pacer { f0: _2, f1: _4, f2: _6, f3: _8, f4: _10 };
    return _11;
}

/// `kongest::float::Gain::impl-Clone::clone`
#[inline]
pub unsafe fn f211_clone(mut _0: *mut u8) -> T27_Gain {
    let mut _1: T27_Gain;
    _1 = _0.cast::<T27_Gain>().read();
    return _1;
}

/// `rand_pcg::Pcg32::impl-Clone::clone`
#[inline]
pub unsafe fn f212_clone(mut _0: *mut u8) -> T28_Pcg32 {
    let mut _1: T28_Pcg32;
    _1 = _0.cast::<T28_Pcg32>().read();
    return _1;
}

/// `kongest::bbr3::BbrState::impl-Clone::clone`
#[inline]
pub unsafe fn f213_clone(mut _0: *mut u8) -> T29_BbrState {
    let mut _1: T29_BbrState;
    _1 = _0.cast::<T29_BbrState>().read();
    return _1;
}

/// `core::option::Option::impl-Clone::clone<kongest::bbr3::BbrState, impl kongest::bbr3::BbrState::impl-Clone>`
#[inline]
pub unsafe fn f214_clone(mut _0: *mut u8) -> T31_Option {
    let mut _1: T31_Option;
    let mut _2: *mut u8;
    let mut _3: T29_BbrState;
    let mut _4: T31_Option;
    let mut _8: u32;
    _8 = <T31_Option as rt::Enum>::variant(_0, true);
    match _8 as u32 {
        0 => {
            _1 = T31_Option::v0();
            return _1;
        }
        1 => {
            _2 = _0;
            _3 = f213_clone(_2);
            _4 = T31_Option::v1(_3);
            return _4;
        }
        _ => {
            rt::unreachable();
        }
    }
    rt::unreachable()
}

/// `kongest::float::Bandwidth::impl-Clone::clone`
#[inline]
pub unsafe fn f215_clone(mut _0: *mut u8) -> T32_Bandwidth {
    let mut _1: T32_Bandwidth;
    _1 = _0.cast::<T32_Bandwidth>().read();
    return _1;
}

/// `kongest::float::Cap::impl-Clone::clone`
#[inline]
pub unsafe fn f216_clone(mut _0: *mut u8) -> T33_Cap {
    let mut _1: T33_Cap;
    _1 = _0.cast::<T33_Cap>().read();
    return _1;
}

/// `core::time::Duration::impl-Clone::clone`
#[inline]
pub unsafe fn f217_clone(mut _0: *mut u8) -> T1_Duration {
    let mut _1: T1_Duration;
    _1 = _0.cast::<T1_Duration>().read();
    return _1;
}

/// `kongest::bbr3::CycleMax::impl-Clone::clone`
#[inline]
pub unsafe fn f218_clone(mut _0: *mut u8) -> T34_CycleMax {
    let mut _1: *mut u8;
    let mut _2: [T32_Bandwidth; 2];
    let mut _3: *mut u8;
    let mut _4: u64;
    let mut _5: T34_CycleMax;
    _1 = _0;
    _2 = f357_clone(_1);
    _3 = _0.wrapping_add(16);
    _4 = f161_clone(_3);
    _5 = T34_CycleMax { f0: _2, f1: _4 };
    return _5;
}

/// `kongest::bbr3::max_filter::MaxFilter::impl-Clone::clone`
#[inline]
pub unsafe fn f219_clone(mut _0: *mut u8) -> T35_MaxFilter {
    let mut _1: T35_MaxFilter;
    _1 = _0.cast::<T35_MaxFilter>().read();
    return _1;
}

/// `core::option::Option::impl-Clone::clone<core::time::Duration, impl core::time::Duration::impl-Clone>`
#[inline]
pub unsafe fn f220_clone(mut _0: *mut u8) -> T37_Option {
    let mut _1: T37_Option;
    let mut _2: *mut u8;
    let mut _3: T1_Duration;
    let mut _4: T37_Option;
    let mut _8: u32;
    _8 = <T37_Option as rt::Enum>::variant(_0, true);
    match _8 as u32 {
        0 => {
            _1 = T37_Option::v0();
            return _1;
        }
        1 => {
            _2 = _0.wrapping_add(8);
            _3 = f217_clone(_2);
            _4 = T37_Option::v1(_3);
            return _4;
        }
        _ => {
            rt::unreachable();
        }
    }
    rt::unreachable()
}

/// `core::option::Option::impl-Clone::clone<kongest::rate::Sample, impl kongest::rate::Sample::impl-Clone>`
#[inline]
pub unsafe fn f221_clone(mut _0: *mut u8) -> T38_Option {
    let mut _1: T38_Option;
    let mut _2: *mut u8;
    let mut _3: T39_Sample;
    let mut _4: T38_Option;
    let mut _8: u32;
    _8 = <T38_Option as rt::Enum>::variant(_0, true);
    match _8 as u32 {
        0 => {
            _1 = T38_Option::v0();
            return _1;
        }
        1 => {
            _2 = _0;
            _3 = f358_clone(_2);
            _4 = T38_Option::v1(_3);
            return _4;
        }
        _ => {
            rt::unreachable();
        }
    }
    rt::unreachable()
}

/// `kongest::bbr3::Newly::impl-Clone::clone`
#[inline]
pub unsafe fn f222_clone(mut _0: *mut u8) -> T40_Newly {
    let mut _1: T40_Newly;
    _1 = _0.cast::<T40_Newly>().read();
    return _1;
}

/// `core::clone::impl-Clone-for-T::clone<u32>`
#[inline]
pub unsafe fn f223_clone(mut _0: *mut u8) -> u32 {
    let mut _1: u32;
    _1 = _0.cast::<u32>().read();
    return _1;
}

/// `core::option::Option::impl-Clone::clone<kongest::bbr3::LossMarks, impl kongest::bbr3::LossMarks::impl-Clone>`
#[inline]
pub unsafe fn f224_clone(mut _0: *mut u8) -> T43_Option {
    let mut _1: T43_Option;
    let mut _2: *mut u8;
    let mut _3: T44_LossMarks;
    let mut _4: T43_Option;
    let mut _8: u32;
    _8 = <T43_Option as rt::Enum>::variant(_0, true);
    match _8 as u32 {
        0 => {
            _1 = T43_Option::v0();
            return _1;
        }
        1 => {
            _2 = _0;
            _3 = f359_clone(_2);
            _4 = T43_Option::v1(_3);
            return _4;
        }
        _ => {
            rt::unreachable();
        }
    }
    rt::unreachable()
}

/// `core::option::Option::impl-Clone::clone<kongest::bbr3::delay::Detector, impl kongest::bbr3::delay::Detector::impl-Clone>`
#[inline]
pub unsafe fn f225_clone(mut _0: *mut u8) -> T45_Option {
    let mut _1: T45_Option;
    let mut _2: *mut u8;
    let mut _3: T46_Detector;
    let mut _4: T45_Option;
    let mut _8: u32;
    _8 = <T45_Option as rt::Enum>::variant(_0, true);
    match _8 as u32 {
        0 => {
            _1 = T45_Option::v0();
            return _1;
        }
        1 => {
            _2 = _0;
            _3 = f360_clone(_2);
            _4 = T45_Option::v1(_3);
            return _4;
        }
        _ => {
            rt::unreachable();
        }
    }
    rt::unreachable()
}

/// `core::option::Option::impl-Clone::clone<kongest::bbr3::RttStepDown, impl kongest::bbr3::RttStepDown::impl-Clone>`
#[inline]
pub unsafe fn f226_clone(mut _0: *mut u8) -> T58_Option {
    let mut _1: T58_Option;
    let mut _2: *mut u8;
    let mut _3: T59_RttStepDown;
    let mut _4: T58_Option;
    let mut _8: u32;
    _8 = <T58_Option as rt::Enum>::variant(_0, true);
    match _8 as u32 {
        0 => {
            _1 = T58_Option::v0();
            return _1;
        }
        1 => {
            _2 = _0;
            _3 = f361_clone(_2);
            _4 = T58_Option::v1(_3);
            return _4;
        }
        _ => {
            rt::unreachable();
        }
    }
    rt::unreachable()
}

/// `core::num::unsigned::arithmetic::impl-u64::saturating_sub`
#[inline]
pub unsafe fn f227_saturating_sub(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64;
    _2 = _0.saturating_sub(_1);
    return _2;
}

/// `kongest::bbr3::impl-Bbr3::handle_restart_from_idle`
pub unsafe fn f228_handle_restart_from_idle(mut _0: *mut u8, mut _1: T4_Instant, mut _2: bool) -> () {
    let mut _3: bool;
    let mut _4: u64;
    let mut _5: T10_Option;
    let mut _7: *mut u8;
    let mut _8: T27_Gain;
    let mut _9: ();
    let mut _12: bool;
    let mut _13: *mut u8;
    let mut _14: ();
    let mut _18: u32;
    'b0: {
        'b1: {
            _4 = _0.wrapping_add(rt::pick(1120, 1144)).cast::<u64>().read();
            _3 = _4 == 0u64;
            if _3 {
            } else {
                break 'b1;
            }
            if _2 {
            } else {
                break 'b1;
            }
            _0.wrapping_add(rt::pick(1568, 1592)).cast::<bool>().write(true);
            _0.wrapping_add(rt::pick(1424, 1448)).cast::<u64>().write(0u64);
            _5 = T10_Option::v1(_1);
            _0.wrapping_add(168).cast::<T10_Option>().write(_5);
            'b2: {
                _18 = <T29_BbrState as rt::Enum>::variant(_0.wrapping_add(rt::pick(1564, 1588)), true);
                match _18 as u32 {
                    2 => {
                        'b3: {
                            _8 = f362_ONE();
                            _7 = _0;
                            _9 = f363_set_pacing_rate_with_gain(_7, _8);
                            break 'b2;
                        }
                    }
                    3 => {
                        'b4: {
                            _12 = _0.wrapping_add(rt::pick(1585, 1609)).cast::<bool>().read();
                            if _12 {
                            } else {
                                break 'b4;
                            }
                            _13 = _0;
                            _14 = f364_check_probe_rtt_done(_13, _1);
                            break 'b2;
                        }
                    }
                    _ => {
                    }
                }
                'b5: {
                    break 'b2;
                }
            }
            break 'b0;
        }
    }
    return ();
}

/// `kongest::pacer::impl-Pacer::on_transmit`
pub unsafe fn f229_on_transmit(mut _0: *mut u8, mut _1: u16) -> () {
    let mut _2: u64;
    let mut _3: u64;
    let mut _4: T113_generated_5515cc7a453fbe40;
    let mut _5: u64;
    let mut _6: u64;
    let mut _7: u64;
    _5 = _0.cast::<u64>().read();
    _6 = _0.wrapping_add(32).cast::<u64>().read();
    _7 = _0.wrapping_add(40).cast::<u64>().read();
    _4 = f365_spend(_5, _6, _7, _1);
    _2 = _4.f0;
    _3 = _4.f1;
    _0.wrapping_add(32).cast::<u64>().write(_2);
    _0.wrapping_add(40).cast::<u64>().write(_3);
    return ();
}

/// `facade::impl-Bbr3::on_acked::closure-1::FnOnce::call_once`
pub unsafe fn f230_call_once(mut _0: T81_closure_1, mut _1: T94_generated_f8fa5e1c5000811a) -> T1_Duration {
    let mut _2: T0_Time;
    let mut _3: T1_Duration;
    _2 = _1.f0;
    _3 = _2.f0;
    return _3;
}

/// `core::ops::impl-Drop-for-T::drop<facade::impl-Bbr3::on_acked::closure-1>`
#[inline]
pub unsafe fn f231_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `core::cmp::Ord::max<kio::clock::Instant, impl kio::clock::Instant::impl-Ord, impl core::ops::impl-Drop-for-T<kio::clock::Instant>>`
pub unsafe fn f232_max(mut _0: T4_Instant, mut _1: T4_Instant) -> T4_Instant {
    let mut _2: T4_Instant;
    _2 = f366_max(_0, _1);
    return _2;
}

/// `kongest::bbr3::delay::impl-Detector::on_acked`
pub unsafe fn f233_on_acked(mut _0: *mut u8, mut _1: *mut u8) -> () {
    let mut _2: T1_Duration;
    let mut _4: *mut u8;
    let mut _5: T114_generated_5515cc7a453fbe40;
    let mut _6: T1_Duration;
    let mut _7: ();
    let mut _8: T4_Instant;
    let mut _12: u32;
    'b0: {
        'b1: {
            _12 = <T37_Option as rt::Enum>::variant(_1.wrapping_add(56), true);
            match _12 as u32 {
                1 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _2 = _1.wrapping_add(64).cast::<T1_Duration>().read();
            _6 = _2;
            _8 = _1.cast::<T4_Instant>().read();
            _5 = T114_generated_5515cc7a453fbe40 { f0: _6, f1: _8 };
            _4 = _0.wrapping_add(rt::pick(192, 208));
            _7 = f367_push(_4, _5);
            break 'b0;
        }
    }
    return ();
}

/// `core::mem::take<kongest::bbr3::Newly, impl kongest::bbr3::Newly::impl-Default>`
pub unsafe fn f234_take(mut _0: *mut u8) -> T40_Newly {
    let mut _1: T40_Newly;
    let mut _3: *mut u8;
    let mut _4: T40_Newly;
    _4 = f203_default();
    _3 = _0;
    _1 = f368_replace(_3, _4);
    return _1;
}

/// `kongest::bbr3::delay::impl-Detector::on_ack`
pub unsafe fn f235_on_ack(mut _0: *mut u8, mut _1: T4_Instant) -> () {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: T56_Vec;
    let mut _5: T118_MutSlice;
    let mut _6: *mut u8;
    let mut _7: T115_closure_1;
    let mut _8: ();
    let mut _9: T116_Iter;
    let mut _10: *mut u8;
    let mut _11: *mut u8;
    let mut _12: T91_Option;
    let mut _13: *mut u8;
    let mut _14: T1_Duration;
    let mut _15: T4_Instant;
    let mut _16: *mut u8;
    let mut _17: ();
    let mut _18: *mut u8;
    let mut _19: ();
    let mut _20: T56_Vec;
    let mut _21: *mut u8;
    let mut _24: u32;
    let mut _25: ();
    {
        let mut storage = core::mem::MaybeUninit::<T56_Vec>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _3 = _0.wrapping_add(rt::pick(192, 208));
        _4 = f369_take(_3);
        _2.cast::<T56_Vec>().write(_4);
        _6 = _2;
        _5 = f370_deref_mut(_6);
        _7 = T115_closure_1 {  };
        _8 = f371_sort_by_key(_5, _7);
        _10 = _2;
        _9 = f372_into_iter(_10);
        'b0: {
            'b1: {
                {
                    let mut storage = core::mem::MaybeUninit::<T116_Iter>::uninit();
                    _11 = (&raw mut storage).cast::<u8>();
                    _11.cast::<T116_Iter>().write(_9);
                    'b2: {
                        'l3: loop {
                            _13 = _11;
                            _12 = f373_next(_13);
                            _24 = rt::Enum::variant_of(&_12);
                            match _24 as u32 {
                                1 => {
                                    _21 = rt::field::<_, *mut u8>(&_12, 1, 0);
                                    _14 = _21.cast::<T1_Duration>().read();
                                    _21 = rt::field::<_, *mut u8>(&_12, 1, 0);
                                    _15 = _21.wrapping_add(16).cast::<T4_Instant>().read();
                                    _16 = _0;
                                    _17 = f374_on_packet(_16, _15, _14, _1);
                                }
                                0 => {
                                    break 'b2;
                                }
                                _ => {
                                    rt::unreachable();
                                }
                            }
                        }
                    }
                    _21 = _11;
                    _25 = f375_drop(_21);
                }
                break 'b0;
            }
        }
        _18 = _2;
        _19 = f376_clear(_18);
        _20 = _2.cast::<T56_Vec>().read();
        _21 = _0.wrapping_add(rt::pick(192, 208));
        _25 = f377_drop(_21);
        _21.cast::<T56_Vec>().write(_20);
    }
    return ();
}

/// `core::option::impl-Option-T-3::map<kongest::Acked, kongest::rate::Sample, kongest::bbr3::impl-Bbr3::finish_ack::closure-1<non_null, non_null, non_null>, impl kongest::bbr3::impl-Bbr3::finish_ack::closure-1::FnOnce, impl core::ops::impl-Drop-for-T<kongest::bbr3::impl-Bbr3::finish_ack::closure-1<non_null, non_null, non_null>>>`
#[inline]
pub unsafe fn f236_map(mut _0: T41_Option, mut _1: T95_closure_1) -> T38_Option {
    let mut _2: *mut u8;
    let mut _3: T38_Option;
    let mut _4: T42_Acked;
    let mut _5: T39_Sample;
    let mut _6: T95_closure_1;
    let mut _7: T119_generated_f8fa5e1c5000811a;
    let mut _8: bool;
    let mut _9: *mut u8;
    let mut _12: u32;
    let mut _13: ();
    {
        let mut storage = core::mem::MaybeUninit::<T95_closure_1>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _8 = false;
        _2.cast::<T95_closure_1>().write(_1);
        _8 = true;
        _12 = rt::Enum::variant_of(&_0);
        match _12 as u32 {
            1 => {
                _4 = rt::field::<_, T42_Acked>(&_0, 1, 0);
                _6 = _2.cast::<T95_closure_1>().read();
                _8 = false;
                _7 = T119_generated_f8fa5e1c5000811a { f0: _4 };
                _5 = f378_call_once(_6, _7);
                _3 = T38_Option::v1(_5);
            }
            0 => {
                _3 = T38_Option::v0();
            }
            _ => {
                rt::unreachable();
            }
        }
        if _8 {
            _9 = _2;
            _13 = f379_drop(_9);
        }
        _8 = false;
        return _3;
    }
    rt::unreachable()
}

/// `core::option::impl-Option-T::take<kongest::bbr3::LossMarks>`
#[inline]
pub unsafe fn f237_take(mut _0: *mut u8) -> T43_Option {
    let mut _1: T43_Option;
    let mut _3: *mut u8;
    let mut _4: T43_Option;
    _4 = T43_Option::v0();
    _3 = _0;
    _1 = f380_replace(_3, _4);
    return _1;
}

/// `kio::clock::Instant::impl-PartialEq::eq`
#[inline]
pub unsafe fn f238_eq(mut _0: *mut u8, mut _1: *mut u8) -> bool {
    let mut _3: bool;
    let mut _4: u64;
    let mut _5: u64;
    _4 = _0.cast::<u64>().read();
    _5 = _1.cast::<u64>().read();
    _3 = _4 == _5;
    if _3 {
    } else {
        return false;
    }
    return true;
}

/// `kongest::bbr3::impl-Bbr3::update_model_and_state`
pub unsafe fn f239_update_model_and_state(mut _0: *mut u8, mut _1: u64, mut _2: u64, mut _3: bool, mut _4: T4_Instant, mut _5: *mut u8) -> () {
    let mut _6: *mut u8;
    let mut _7: ();
    let mut _8: *mut u8;
    let mut _9: ();
    let mut _10: *mut u8;
    let mut _11: ();
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _14: *mut u8;
    let mut _15: ();
    let mut _16: *mut u8;
    let mut _17: ();
    let mut _18: *mut u8;
    let mut _19: ();
    let mut _20: *mut u8;
    let mut _21: ();
    let mut _23: *mut u8;
    let mut _24: T4_Instant;
    let mut _25: *mut u8;
    let mut _26: ();
    let mut _27: *mut u8;
    let mut _28: ();
    let mut _29: *mut u8;
    let mut _30: ();
    _6 = _0;
    _7 = f381_update_latest_delivery_signals(_6);
    _8 = _0;
    _9 = f382_update_congestion_signals(_8, _1, _3, _4);
    _10 = _0;
    _11 = f383_update_ack_aggregation(_10, _2, _4);
    _12 = _0;
    _13 = f384_check_full_bw_reached(_12);
    _14 = _0;
    _15 = f385_check_startup_done(_14);
    _16 = _0;
    _17 = f386_check_drain_done(_16, _4);
    _18 = _0;
    _19 = f387_update_probe_bw_cycle_phase(_18, _2, _4);
    _20 = _0;
    _21 = f388_update_min_rtt(_20, _4);
    _24 = _4;
    _25 = _5;
    _23 = _0;
    _26 = f389_check_probe_rtt(_23, _24, _25);
    _27 = _0;
    _28 = f390_advance_latest_delivery_signals(_27);
    _29 = _0;
    _30 = f391_bound_bw_for_model(_29);
    return ();
}

/// `kongest::bbr3::impl-Bbr3::check_recovery_done`
pub unsafe fn f240_check_recovery_done(mut _0: *mut u8, mut _1: T4_Instant) -> () {
    let mut _2: *mut u8;
    let mut _3: bool;
    let mut _4: bool;
    let mut _5: T10_Option;
    let mut _6: T120_closure_1;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: ();
    {
        let mut storage = core::mem::MaybeUninit::<T4_Instant>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<T4_Instant>().write(_1);
        'b0: {
            'b1: {
                _3 = _0.wrapping_add(rt::pick(1583, 1607)).cast::<bool>().read();
                if _3 {
                } else {
                    break 'b1;
                }
                _5 = _0.wrapping_add(608).cast::<T10_Option>().read();
                _7 = _2;
                _6 = T120_closure_1 { f0: _7 };
                _4 = f392_is_some_and(_5, _6);
                if _4 {
                } else {
                    break 'b1;
                }
                _8 = _0;
                _9 = f256_restore_cwnd(_8);
                _0.wrapping_add(rt::pick(1583, 1607)).cast::<bool>().write(false);
                break 'b0;
            }
        }
        return ();
    }
    rt::unreachable()
}

/// `core::option::impl-Option-T::is_none<kongest::rate::Sample>`
#[inline]
pub unsafe fn f241_is_none(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _5: u32;
    _5 = <T38_Option as rt::Enum>::variant(_0, true);
    match _5 as u32 {
        1 => {
            _1 = false;
        }
        0 => {
            _1 = true;
        }
        _ => {
            rt::unreachable();
        }
    }
    return _1;
}

/// `kongest::bbr3::impl-Bbr3::raise_bw_delay`
pub unsafe fn f242_raise_bw_delay(mut _0: *mut u8) -> () {
    let mut _1: T39_Sample;
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: f64;
    let mut _5: f64;
    let mut _6: T32_Bandwidth;
    let mut _7: T33_Cap;
    let mut _8: T33_Cap;
    let mut _9: T32_Bandwidth;
    let mut _10: *mut u8;
    let mut _11: ();
    let mut _15: u32;
    'b0: {
        'b1: {
            _15 = <T38_Option as rt::Enum>::variant(_0.wrapping_add(328), true);
            match _15 as u32 {
                1 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _1 = _0.wrapping_add(328).cast::<T39_Sample>().read();
            break 'b0;
        }
        return ();
    }
    'b2: {
        'b3: {
            'b4: {
                'b5: {
                    _15 = <T29_BbrState as rt::Enum>::variant(_0.wrapping_add(rt::pick(1564, 1588)), true);
                    match _15 as u32 {
                        0 => {
                        }
                        _ => {
                            break 'b5;
                        }
                    }
                    break 'b4;
                }
                'b6: {
                    _15 = <T29_BbrState as rt::Enum>::variant(_0.wrapping_add(rt::pick(1564, 1588)), true);
                    match _15 as u32 {
                        2 => {
                        }
                        _ => {
                            break 'b3;
                        }
                    }
                    _15 = <T30_ProbeBwSubstate as rt::Enum>::variant(_0.wrapping_add(rt::pick(1564, 1588)), true);
                    match _15 as u32 {
                        3 => {
                        }
                        _ => {
                            break 'b3;
                        }
                    }
                    break 'b4;
                }
            }
            _2 = true;
            break 'b2;
        }
        'b7: {
            _2 = false;
            break 'b2;
        }
    }
    'b8: {
        'b9: {
            if _2 {
            } else {
                break 'b9;
            }
            _6 = _1.f0;
            _4 = f277_get(_6);
            _7 = _0.wrapping_add(rt::pick(1544, 1568)).cast::<T33_Cap>().read();
            _5 = f393_get(_7);
            _3 = _4 > _5;
            if _3 {
            } else {
                break 'b9;
            }
            _9 = _1.f0;
            _8 = f273_cap(_9);
            _0.wrapping_add(rt::pick(1544, 1568)).cast::<T33_Cap>().write(_8);
            _10 = _0;
            _11 = f391_bound_bw_for_model(_10);
            break 'b8;
        }
    }
    return ();
}

/// `core::option::impl-Option-T::as_ref<kongest::bbr3::delay::Detector>`
#[inline]
pub unsafe fn f243_as_ref(mut _0: *mut u8) -> T91_Option {
    let mut _1: T91_Option;
    let mut _2: *mut u8;
    let mut _3: T91_Option;
    let mut _7: u32;
    'b0: {
        'b1: {
            _7 = <T45_Option as rt::Enum>::variant(_0, true);
            match _7 as u32 {
                1 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _2 = _0;
            break 'b0;
        }
        _3 = T91_Option::v0();
        return _3;
    }
    _1 = T91_Option::v1(_2);
    return _1;
}

/// `core::option::impl-Option-T-3::is_some_and<non_null, kongest::bbr3::impl-Bbr3::finish_ack::closure-2, impl kongest::bbr3::impl-Bbr3::finish_ack::closure-2::FnOnce, impl core::ops::impl-Drop-for-T<kongest::bbr3::impl-Bbr3::finish_ack::closure-2>>`
#[inline]
pub unsafe fn f244_is_some_and(mut _0: T91_Option, mut _1: T96_closure_2) -> bool {
    let mut _2: *mut u8;
    let mut _3: bool;
    let mut _4: *mut u8;
    let mut _5: T96_closure_2;
    let mut _6: T121_generated_f8fa5e1c5000811a;
    let mut _7: bool;
    let mut _8: *mut u8;
    let mut _11: u32;
    let mut _12: ();
    {
        let mut storage = core::mem::MaybeUninit::<T96_closure_2>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _7 = false;
        _2.cast::<T96_closure_2>().write(_1);
        _7 = true;
        _11 = rt::Enum::variant_of(&_0);
        match _11 as u32 {
            1 => {
                _4 = rt::field::<_, *mut u8>(&_0, 1, 0);
                _5 = _2.cast::<T96_closure_2>().read();
                _7 = false;
                _6 = T121_generated_f8fa5e1c5000811a { f0: _4 };
                _3 = f394_call_once(_5, _6);
            }
            0 => {
                _3 = false;
            }
            _ => {
                rt::unreachable();
            }
        }
        if _7 {
            _8 = _2;
            _12 = f395_drop(_8);
        }
        _7 = false;
        return _3;
    }
    rt::unreachable()
}

/// `core::option::impl-Option-T::take<kongest::bbr3::RttStepDown>`
#[inline]
pub unsafe fn f245_take(mut _0: *mut u8) -> T58_Option {
    let mut _1: T58_Option;
    let mut _3: *mut u8;
    let mut _4: T58_Option;
    _4 = T58_Option::v0();
    _3 = _0;
    _1 = f396_replace(_3, _4);
    return _1;
}

/// `kongest::bbr3::impl-Bbr3::lift_bw_delay`
pub unsafe fn f246_lift_bw_delay(mut _0: *mut u8, mut _1: T60_StepDownPhase) -> () {
    let mut _2: T33_Cap;
    let mut _3: T33_Cap;
    let mut _4: T33_Cap;
    let mut _5: *mut u8;
    let mut _6: ();
    let mut _10: u32;
    'b0: {
        'b1: {
            'b2: {
                _10 = rt::Enum::variant_of(&_1);
                match _10 as u32 {
                    1 => {
                        _2 = rt::field::<_, T33_Cap>(&_1, 1, 8);
                        break 'b2;
                    }
                    2 => {
                        _2 = rt::field::<_, T33_Cap>(&_1, 2, 8);
                        break 'b2;
                    }
                    _ => {
                        break 'b1;
                    }
                }
            }
            _4 = _0.wrapping_add(rt::pick(1544, 1568)).cast::<T33_Cap>().read();
            _3 = f261_max(_4, _2);
            _0.wrapping_add(rt::pick(1544, 1568)).cast::<T33_Cap>().write(_3);
            _5 = _0;
            _6 = f391_bound_bw_for_model(_5);
            break 'b0;
        }
    }
    return ();
}

/// `core::option::impl-Option-T::as_mut<kongest::bbr3::delay::Detector>`
#[inline]
pub unsafe fn f247_as_mut(mut _0: *mut u8) -> T91_Option {
    let mut _1: T91_Option;
    let mut _2: *mut u8;
    let mut _3: T91_Option;
    let mut _4: *mut u8;
    let mut _8: u32;
    'b0: {
        'b1: {
            _8 = <T45_Option as rt::Enum>::variant(_0, true);
            match _8 as u32 {
                1 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _2 = _0;
            break 'b0;
        }
        _3 = T91_Option::v0();
        return _3;
    }
    _4 = _2;
    _1 = T91_Option::v1(_4);
    return _1;
}

/// `core::option::impl-Option-T-3::is_some_and<non_null, kongest::bbr3::impl-Bbr3::finish_ack::closure-3, impl kongest::bbr3::impl-Bbr3::finish_ack::closure-3::FnOnce, impl core::ops::impl-Drop-for-T<kongest::bbr3::impl-Bbr3::finish_ack::closure-3>>`
#[inline]
pub unsafe fn f248_is_some_and(mut _0: T91_Option, mut _1: T97_closure_3) -> bool {
    let mut _2: *mut u8;
    let mut _3: bool;
    let mut _4: *mut u8;
    let mut _5: T97_closure_3;
    let mut _6: T121_generated_f8fa5e1c5000811a;
    let mut _7: bool;
    let mut _8: *mut u8;
    let mut _11: u32;
    let mut _12: ();
    {
        let mut storage = core::mem::MaybeUninit::<T97_closure_3>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _7 = false;
        _2.cast::<T97_closure_3>().write(_1);
        _7 = true;
        _11 = rt::Enum::variant_of(&_0);
        match _11 as u32 {
            1 => {
                _4 = rt::field::<_, *mut u8>(&_0, 1, 0);
                _5 = _2.cast::<T97_closure_3>().read();
                _7 = false;
                _6 = T121_generated_f8fa5e1c5000811a { f0: _4 };
                _3 = f397_call_once(_5, _6);
            }
            0 => {
                _3 = false;
            }
            _ => {
                rt::unreachable();
            }
        }
        if _7 {
            _8 = _2;
            _12 = f398_drop(_8);
        }
        _7 = false;
        return _3;
    }
    rt::unreachable()
}

/// `kongest::bbr3::impl-Bbr3::bound_queue_growth`
pub unsafe fn f249_bound_queue_growth(mut _0: *mut u8, mut _1: T4_Instant) -> () {
    let mut _2: T39_Sample;
    let mut _3: T32_Bandwidth;
    let mut _4: bool;
    let mut _5: u64;
    let mut _6: u64;
    let mut _7: T32_Bandwidth;
    let mut _8: T32_Bandwidth;
    let mut _9: bool;
    let mut _10: T33_Cap;
    let mut _11: T33_Cap;
    let mut _12: T33_Cap;
    let mut _13: *mut u8;
    let mut _14: ();
    let mut _15: T33_Cap;
    let mut _16: T33_Cap;
    let mut _17: T33_Cap;
    let mut _18: T32_Bandwidth;
    let mut _19: T32_Bandwidth;
    let mut _20: *mut u8;
    let mut _21: ();
    let mut _22: u64;
    let mut _26: u32;
    'b0: {
        'b1: {
            _26 = <T38_Option as rt::Enum>::variant(_0.wrapping_add(328), true);
            match _26 as u32 {
                1 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _2 = _0.wrapping_add(328).cast::<T39_Sample>().read();
            break 'b0;
        }
        return ();
    }
    _5 = _2.f3;
    _6 = _0.wrapping_add(rt::pick(1552, 1576)).cast::<u64>().read();
    _4 = _5 < _6;
    if _4 {
        return ();
    }
    _7 = _0.wrapping_add(rt::pick(1360, 1384)).cast::<T32_Bandwidth>().read();
    _8 = _2.f0;
    _3 = f399_max(_7, _8);
    _9 = f275_is_zero(_3);
    if _9 {
        return ();
    }
    'b2: {
        'b3: {
            _26 = <T29_BbrState as rt::Enum>::variant(_0.wrapping_add(rt::pick(1564, 1588)), true);
            match _26 as u32 {
                2 => {
                    _26 = <T30_ProbeBwSubstate as rt::Enum>::variant(_0.wrapping_add(rt::pick(1564, 1588)), true);
                    match _26 as u32 {
                        3 => {
                            _11 = _0.wrapping_add(rt::pick(1544, 1568)).cast::<T33_Cap>().read();
                            _12 = f273_cap(_3);
                            _10 = f400_min(_11, _12);
                            _0.wrapping_add(rt::pick(1544, 1568)).cast::<T33_Cap>().write(_10);
                            _13 = _0;
                            _14 = f401_start_probe_bw_down(_13, _1);
                            break 'b2;
                        }
                        _ => {
                            _16 = _0.wrapping_add(rt::pick(1544, 1568)).cast::<T33_Cap>().read();
                            _19 = _3;
                            _18 = f402_part(_19, f64::from_bits(0x3feb333333333333));
                            _17 = f273_cap(_18);
                            _15 = f400_min(_16, _17);
                            _0.wrapping_add(rt::pick(1544, 1568)).cast::<T33_Cap>().write(_15);
                            break 'b2;
                        }
                    }
                }
                0 => {
                    break 'b3;
                }
                1 => {
                    break 'b3;
                }
                3 => {
                    break 'b3;
                }
                _ => {
                    rt::unreachable();
                }
            }
        }
        return ();
    }
    _20 = _0;
    _21 = f391_bound_bw_for_model(_20);
    _22 = _0.wrapping_add(rt::pick(1112, 1136)).cast::<u64>().read();
    _0.wrapping_add(rt::pick(1552, 1576)).cast::<u64>().write(_22);
    return ();
}

/// `kongest::bbr3::impl-Bbr3::update_rtt_step_down`
pub unsafe fn f250_update_rtt_step_down(mut _0: *mut u8, mut _1: T29_BbrState, mut _2: T4_Instant) -> () {
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: f64;
    let mut _7: f64;
    let mut _8: T59_RttStepDown;
    let mut _9: T39_Sample;
    let mut _10: bool;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: *mut u8;
    let mut _14: T1_Duration;
    let mut _15: bool;
    let mut _16: bool;
    let mut _17: *mut u8;
    let mut _18: T37_Option;
    let mut _19: T1_Duration;
    let mut _20: T37_Option;
    let mut _21: T1_Duration;
    let mut _22: T122_closure_1;
    let mut _23: *mut u8;
    let mut _24: T32_Bandwidth;
    let mut _25: T32_Bandwidth;
    let mut _26: T32_Bandwidth;
    let mut _27: bool;
    let mut _28: bool;
    let mut _29: bool;
    let mut _30: bool;
    let mut _31: bool;
    let mut _32: bool;
    let mut _33: *mut u8;
    let mut _35: *mut u8;
    let mut _36: T63_generated_5515cc7a453fbe40;
    let mut _37: T4_Instant;
    let mut _38: T1_Duration;
    let mut _39: T1_Duration;
    let mut _40: bool;
    let mut _41: bool;
    let mut _42: bool;
    let mut _43: f64;
    let mut _44: T1_Duration;
    let mut _46: *mut u8;
    let mut _47: T60_StepDownPhase;
    let mut _48: ();
    let mut _49: T60_StepDownPhase;
    let mut _50: bool;
    let mut _51: T61_StepDownRound;
    let mut _52: *mut u8;
    let mut _53: T60_StepDownPhase;
    let mut _55: *mut u8;
    let mut _56: T60_StepDownPhase;
    let mut _57: T61_StepDownRound;
    let mut _58: T4_Instant;
    let mut _59: T39_Sample;
    let mut _60: T58_Option;
    let mut _61: T59_RttStepDown;
    let mut _65: u32;
    {
        let mut storage = core::mem::MaybeUninit::<T29_BbrState>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        _3.cast::<T29_BbrState>().write(_1);
        {
            let mut storage = core::mem::MaybeUninit::<T59_RttStepDown>::uninit();
            _4 = (&raw mut storage).cast::<u8>();
            {
                let mut storage = core::mem::MaybeUninit::<T39_Sample>::uninit();
                _5 = (&raw mut storage).cast::<u8>();
                'b0: {
                    'b1: {
                        _65 = <T58_Option as rt::Enum>::variant(_0.wrapping_add(rt::pick(896, 920)), true);
                        match _65 as u32 {
                            1 => {
                            }
                            _ => {
                                break 'b1;
                            }
                        }
                        _8 = _0.wrapping_add(rt::pick(896, 920)).cast::<T59_RttStepDown>().read();
                        _4.cast::<T59_RttStepDown>().write(_8);
                        break 'b0;
                    }
                    return ();
                }
                'b2: {
                    'b3: {
                        _65 = <T38_Option as rt::Enum>::variant(_0.wrapping_add(328), true);
                        match _65 as u32 {
                            1 => {
                            }
                            _ => {
                                break 'b3;
                            }
                        }
                        _9 = _0.wrapping_add(328).cast::<T39_Sample>().read();
                        _5.cast::<T39_Sample>().write(_9);
                        break 'b2;
                    }
                    return ();
                }
                {
                    let mut storage = core::mem::MaybeUninit::<T1_Duration>::uninit();
                    _13 = (&raw mut storage).cast::<u8>();
                    _11 = _0.wrapping_add(rt::pick(1000, 1024));
                    _14 = f197_from_secs(18446744073709551615u64);
                    _13.cast::<T1_Duration>().write(_14);
                    _12 = _13;
                    _10 = f403_eq(_11, _12);
                }
                if _10 {
                    return ();
                }
                _17 = _5.wrapping_add(24);
                _16 = f288_is_zero(_17);
                _15 = !_16;
                if _15 {
                    _20 = _4.wrapping_add(32).cast::<T37_Option>().read();
                    _21 = _5.wrapping_add(24).cast::<T1_Duration>().read();
                    _23 = _5.wrapping_add(24);
                    _22 = T122_closure_1 { f0: _23 };
                    _19 = f404_map_or(_20, _21, _22);
                    _18 = T37_Option::v1(_19);
                    _4.wrapping_add(32).cast::<T37_Option>().write(_18);
                }
                _25 = _4.wrapping_add(56).cast::<T32_Bandwidth>().read();
                _26 = _5.cast::<T32_Bandwidth>().read();
                _24 = f399_max(_25, _26);
                _4.wrapping_add(56).cast::<T32_Bandwidth>().write(_24);
                'b4: {
                    'b5: {
                        'b6: {
                            _65 = <T29_BbrState as rt::Enum>::variant(_3, true);
                            match _65 as u32 {
                                0 => {
                                    break 'b6;
                                }
                                2 => {
                                    _65 = <T30_ProbeBwSubstate as rt::Enum>::variant(_3, true);
                                    match _65 as u32 {
                                        3 => {
                                            break 'b6;
                                        }
                                        _ => {
                                            _27 = true;
                                            break 'b4;
                                        }
                                    }
                                }
                                1 => {
                                    break 'b5;
                                }
                                3 => {
                                    break 'b5;
                                }
                                _ => {
                                    rt::unreachable();
                                }
                            }
                        }
                        _27 = _5.wrapping_add(56).cast::<bool>().read();
                        break 'b4;
                    }
                    _27 = false;
                    break 'b4;
                }
                _28 = _4.wrapping_add(65).cast::<bool>().read();
                _29 = _28 & _27;
                _4.wrapping_add(65).cast::<bool>().write(_29);
                _30 = _5.wrapping_add(56).cast::<bool>().read();
                _31 = _4.wrapping_add(66).cast::<bool>().read();
                _32 = _31 | _30;
                _4.wrapping_add(66).cast::<bool>().write(_32);
                _37 = _2;
                _38 = _5.wrapping_add(24).cast::<T1_Duration>().read();
                _36 = T63_generated_5515cc7a453fbe40 { f0: _37, f1: _38 };
                _35 = _4.wrapping_add(72);
                _33 = f405_get_or_insert(_35, _36);
                _39 = _0.wrapping_add(rt::pick(1000, 1024)).cast::<T1_Duration>().read();
                _6 = f406_seconds(_39);
                _7 = _6 * f64::from_bits(0x3ff8000000000000);
                'b7: {
                    'b8: {
                        _65 = <T29_BbrState as rt::Enum>::variant(_0.wrapping_add(rt::pick(1564, 1588)), true);
                        match _65 as u32 {
                            2 => {
                                _40 = true;
                            }
                            _ => {
                                _40 = false;
                            }
                        }
                        if _40 {
                        } else {
                            break 'b8;
                        }
                        _41 = _4.wrapping_add(64).cast::<bool>().read();
                        if _41 {
                        } else {
                            break 'b8;
                        }
                        _44 = _5.wrapping_add(24).cast::<T1_Duration>().read();
                        _43 = f406_seconds(_44);
                        _42 = _43 > _7;
                        if _42 {
                        } else {
                            break 'b8;
                        }
                        _47 = _4.cast::<T60_StepDownPhase>().read();
                        _46 = _0;
                        _48 = f246_lift_bw_delay(_46, _47);
                        _49 = T60_StepDownPhase::v3();
                        _4.cast::<T60_StepDownPhase>().write(_49);
                        break 'b7;
                    }
                }
                _50 = _0.wrapping_add(rt::pick(1567, 1591)).cast::<bool>().read();
                if _50 {
                    _52 = _4.wrapping_add(32);
                    _51 = f407_take(_52);
                    _56 = _4.cast::<T60_StepDownPhase>().read();
                    _57 = _51;
                    _58 = _2;
                    _59 = _5.cast::<T39_Sample>().read();
                    _55 = _0;
                    _53 = f408_step_down_round(_55, _56, _57, _58, _59);
                    _4.cast::<T60_StepDownPhase>().write(_53);
                }
                _61 = _4.cast::<T59_RttStepDown>().read();
                _60 = T58_Option::v1(_61);
                _0.wrapping_add(rt::pick(896, 920)).cast::<T58_Option>().write(_60);
            }
        }
        return ();
    }
    rt::unreachable()
}

/// `kongest::bbr3::impl-Bbr3::update_control_parameters`
pub unsafe fn f251_update_control_parameters(mut _0: *mut u8, mut _1: u64) -> () {
    let mut _2: *mut u8;
    let mut _3: ();
    let mut _4: *mut u8;
    let mut _5: ();
    let mut _6: *mut u8;
    let mut _7: ();
    _2 = _0;
    _3 = f409_set_pacing_rate(_2);
    _4 = _0;
    _5 = f266_set_send_quantum(_4);
    _6 = _0;
    _7 = f267_set_cwnd(_6, _1);
    return ();
}

/// `alloc::vec::impl-DerefSlice-for-Vec-T-A::deref<kongest::Lost, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f252_deref(mut _0: *mut u8) -> T77_RefSlice {
    let mut _1: T77_RefSlice;
    let mut _2: T77_RefSlice;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T77_RefSlice;
    let mut _6: T77_RefSlice;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _12: usize;
    _4 = _0;
    _3 = _4;
    _8 = rt::non_null(_3.cast::<*mut u8>().read());
    _7 = _8;
    _9 = _3.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _6 = f410_from_raw_parts(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T77_RefSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T77_RefSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T77_RefSlice { f0: _10, f1: _12 };
    return _1;
}

/// `kongest::bbr3::impl-Bbr3::process_lost_packet`
pub unsafe fn f253_process_lost_packet(mut _0: *mut u8, mut _1: *mut u8, mut _2: T4_Instant, mut _3: u64) -> () {
    let mut _4: *mut u8;
    let mut _6: *mut u8;
    let mut _7: T4_Instant;
    let mut _8: T4_Instant;
    let mut _9: ();
    let mut _10: *mut u8;
    let mut _11: ();
    let mut _12: bool;
    let mut _13: bool;
    let mut _14: T3_Packet;
    let mut _15: u64;
    let mut _16: u64;
    let mut _17: T39_Sample;
    let mut _18: bool;
    let mut _19: T39_Sample;
    let mut _20: u64;
    let mut _21: T39_Sample;
    let mut _22: u64;
    let mut _23: u16;
    let mut _25: *mut u8;
    let mut _26: T4_Instant;
    let mut _27: T38_Option;
    let mut _28: ();
    let mut _29: T39_Sample;
    {
        let mut storage = core::mem::MaybeUninit::<T39_Sample>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _7 = _2;
        _8 = _1.cast::<T4_Instant>().read();
        _6 = _0;
        _9 = f411_enter_recovery(_6, _7, _8);
        _10 = _0;
        _11 = f412_note_loss(_10);
        _13 = _0.wrapping_add(rt::pick(1576, 1600)).cast::<bool>().read();
        _12 = !_13;
        if _12 {
            return ();
        }
        _14 = _1.wrapping_add(16).cast::<T3_Packet>().read();
        _16 = _1.wrapping_add(40).cast::<u64>().read();
        _15 = f227_saturating_sub(_3, _16);
        _17 = f413_lost(_14, _15);
        _4.cast::<T39_Sample>().write(_17);
        _19 = _4.cast::<T39_Sample>().read();
        _18 = f414_inflight_too_high(_19);
        if _18 {
            _21 = _4.cast::<T39_Sample>().read();
            _23 = _1.wrapping_add(8).cast::<u16>().read();
            _22 = f132_into(_23);
            _20 = f415_inflight_at_loss(_21, _22);
            _4.wrapping_add(40).cast::<u64>().write(_20);
            _26 = _2;
            _29 = _4.cast::<T39_Sample>().read();
            _27 = T38_Option::v1(_29);
            _25 = _0;
            _28 = f416_handle_inflight_too_high(_25, _26, _27);
        }
    }
    return ();
}

/// `kongest::bbr3::impl-Bbr3::is_probing_bw`
pub unsafe fn f254_is_probing_bw(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _5: u32;
    'b0: {
        'b1: {
            'b2: {
                'b3: {
                    _5 = <T29_BbrState as rt::Enum>::variant(_0.wrapping_add(rt::pick(1564, 1588)), true);
                    match _5 as u32 {
                        0 => {
                        }
                        _ => {
                            break 'b3;
                        }
                    }
                    break 'b2;
                }
                'b4: {
                    _5 = <T29_BbrState as rt::Enum>::variant(_0.wrapping_add(rt::pick(1564, 1588)), true);
                    match _5 as u32 {
                        2 => {
                        }
                        _ => {
                            break 'b1;
                        }
                    }
                    'b5: {
                        'b6: {
                            _5 = <T30_ProbeBwSubstate as rt::Enum>::variant(_0.wrapping_add(rt::pick(1564, 1588)), true);
                            match _5 as u32 {
                                2 => {
                                }
                                _ => {
                                    break 'b6;
                                }
                            }
                            break 'b5;
                        }
                        'b7: {
                            _5 = <T30_ProbeBwSubstate as rt::Enum>::variant(_0.wrapping_add(rt::pick(1564, 1588)), true);
                            match _5 as u32 {
                                3 => {
                                }
                                _ => {
                                    break 'b1;
                                }
                            }
                            break 'b5;
                        }
                    }
                    break 'b2;
                }
            }
            _1 = true;
            break 'b0;
        }
        'b8: {
            _1 = false;
            break 'b0;
        }
    }
    return _1;
}

/// `kongest::bbr3::impl-Bbr3::handle_ce`
pub unsafe fn f255_handle_ce(mut _0: *mut u8, mut _1: T4_Instant, mut _2: T4_Instant) -> () {
    let mut _3: *mut u8;
    let mut _4: ();
    let mut _5: bool;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: ();
    let mut _9: u64;
    let mut _10: u64;
    let mut _12: *mut u8;
    let mut _13: T32_Bandwidth;
    let mut _14: T27_Gain;
    let mut _15: u64;
    let mut _16: *mut u8;
    let mut _17: ();
    let mut _20: bool;
    let mut _22: *mut u8;
    let mut _23: T4_Instant;
    let mut _24: T38_Option;
    let mut _25: ();
    let mut _26: *mut u8;
    let mut _27: ();
    let mut _31: u32;
    _3 = _0;
    _4 = f411_enter_recovery(_3, _1, _2);
    _6 = _0.wrapping_add(rt::pick(1584, 1608));
    _5 = f417_replace(_6, true);
    if _5 {
        return ();
    }
    _7 = _0;
    _8 = f418_start_congestion_round(_7);
    _0.wrapping_add(rt::pick(1582, 1606)).cast::<bool>().write(true);
    'b0: {
        'b1: {
            _31 = <T29_BbrState as rt::Enum>::variant(_0.wrapping_add(rt::pick(1564, 1588)), true);
            match _31 as u32 {
                0 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _13 = _0.wrapping_add(rt::pick(1264, 1288)).cast::<T32_Bandwidth>().read();
            _14 = f362_ONE();
            _12 = _0;
            _10 = f419_get_inflight(_12, _13, _14);
            _15 = _0.wrapping_add(rt::pick(1368, 1392)).cast::<u64>().read();
            _9 = f262_max(_10, _15);
            _0.wrapping_add(rt::pick(1328, 1352)).cast::<u64>().write(_9);
            _0.wrapping_add(rt::pick(1569, 1593)).cast::<bool>().write(true);
            _0.wrapping_add(rt::pick(1571, 1595)).cast::<bool>().write(true);
            _16 = _0;
            _17 = f420_enter_drain(_16);
            break 'b0;
        }
        'b2: {
            _20 = _0.wrapping_add(rt::pick(1576, 1600)).cast::<bool>().read();
            if _20 {
            } else {
                break 'b2;
            }
            _23 = _1;
            _24 = _0.wrapping_add(392).cast::<T38_Option>().read();
            _22 = _0;
            _25 = f416_handle_inflight_too_high(_22, _23, _24);
            break 'b0;
        }
        'b3: {
            break 'b0;
        }
    }
    _26 = _0;
    _27 = f251_update_control_parameters(_26, 0u64);
    return ();
}

/// `kongest::bbr3::impl-Bbr3::restore_cwnd`
pub unsafe fn f256_restore_cwnd(mut _0: *mut u8) -> () {
    let mut _1: u64;
    let mut _2: u64;
    let mut _3: u64;
    _2 = _0.wrapping_add(rt::pick(1128, 1152)).cast::<u64>().read();
    _3 = _0.wrapping_add(rt::pick(1520, 1544)).cast::<u64>().read();
    _1 = f262_max(_2, _3);
    _0.wrapping_add(rt::pick(1128, 1152)).cast::<u64>().write(_1);
    return ();
}

/// `kongest::bbr3::impl-Bbr3::bound_cwnd_for_probe_rtt`
pub unsafe fn f257_bound_cwnd_for_probe_rtt(mut _0: *mut u8) -> () {
    let mut _1: bool;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: u64;
    let mut _6: u64;
    let mut _7: u64;
    let mut _8: *mut u8;
    _2 = _0.wrapping_add(rt::pick(1564, 1588));
    _4 = S17_promoted_0.get();
    _3 = _4;
    _1 = f260_eq(_2, _3);
    if _1 {
        _6 = _0.wrapping_add(rt::pick(1128, 1152)).cast::<u64>().read();
        _8 = _0;
        _7 = f421_probe_rtt_cwnd(_8);
        _5 = f165_min(_6, _7);
        _0.wrapping_add(rt::pick(1128, 1152)).cast::<u64>().write(_5);
    }
    return ();
}

/// `core::option::impl-Option-T-3::map<core::time::Duration, core::time::Duration, kongest::bbr3::impl-Controller-for-Bbr3::on_spurious_loss::closure-1<non_null>, impl kongest::bbr3::impl-Controller-for-Bbr3::on_spurious_loss::closure-1::FnOnce, impl core::ops::impl-Drop-for-T<kongest::bbr3::impl-Controller-for-Bbr3::on_spurious_loss::closure-1<non_null>>>`
#[inline]
pub unsafe fn f258_map(mut _0: T37_Option, mut _1: T98_closure_1) -> T37_Option {
    let mut _2: *mut u8;
    let mut _3: T37_Option;
    let mut _4: T1_Duration;
    let mut _5: T1_Duration;
    let mut _6: T98_closure_1;
    let mut _7: T123_generated_f8fa5e1c5000811a;
    let mut _8: bool;
    let mut _9: *mut u8;
    let mut _12: u32;
    let mut _13: ();
    {
        let mut storage = core::mem::MaybeUninit::<T98_closure_1>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _8 = false;
        _2.cast::<T98_closure_1>().write(_1);
        _8 = true;
        _12 = rt::Enum::variant_of(&_0);
        match _12 as u32 {
            1 => {
                _4 = rt::field::<_, T1_Duration>(&_0, 1, 8);
                _6 = _2.cast::<T98_closure_1>().read();
                _8 = false;
                _7 = T123_generated_f8fa5e1c5000811a { f0: _4 };
                _5 = f422_call_once(_6, _7);
                _3 = T37_Option::v1(_5);
            }
            0 => {
                _3 = T37_Option::v0();
            }
            _ => {
                rt::unreachable();
            }
        }
        if _8 {
            _9 = _2;
            _13 = f423_drop(_9);
        }
        _8 = false;
        return _3;
    }
    rt::unreachable()
}

/// `kongest::bbr3::impl-Bbr3::reset_full_bw`
pub unsafe fn f259_reset_full_bw(mut _0: *mut u8) -> () {
    let mut _1: T32_Bandwidth;
    _1 = f195_ZERO();
    _0.wrapping_add(rt::pick(1432, 1456)).cast::<T32_Bandwidth>().write(_1);
    _0.wrapping_add(rt::pick(1440, 1464)).cast::<u64>().write(0u64);
    _0.wrapping_add(rt::pick(1571, 1595)).cast::<bool>().write(false);
    return ();
}

/// `kongest::bbr3::impl-Controller-for-Bbr3::on_spurious_loss::promoted-0`
pub static S1_promoted_0: rt::Static<T29_BbrState> = rt::Static::new(unsafe { T29_BbrState::v2(T30_ProbeBwSubstate::v0()) });

/// `kongest::bbr3::BbrState::impl-PartialEq::eq`
#[inline]
pub unsafe fn f260_eq(mut _0: *mut u8, mut _1: *mut u8) -> bool {
    let mut _2: bool;
    let mut _3: u32;
    let mut _4: u32;
    let mut _5: bool;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _11: u32;
    _3 = <T29_BbrState as rt::Enum>::variant(_0, true);
    _4 = <T29_BbrState as rt::Enum>::variant(_1, true);
    _5 = _3 == _4;
    if _5 {
    } else {
        return false;
    }
    _11 = <T29_BbrState as rt::Enum>::variant(_0, true);
    match _11 as u32 {
        2 => {
            _6 = _0;
            _7 = _1;
            _2 = f424_eq(_6, _7);
            if _2 {
            } else {
                return false;
            }
            return true;
        }
        _ => {
            return true;
        }
    }
    rt::unreachable()
}

/// `kongest::float::impl-Cap::max`
pub unsafe fn f261_max(mut _0: T33_Cap, mut _1: T33_Cap) -> T33_Cap {
    let mut _2: T33_Cap;
    let mut _3: f64;
    let mut _4: f64;
    let mut _5: f64;
    _4 = _0.f0;
    _5 = _1.f0;
    _3 = f425_max(_4, _5);
    _2 = T33_Cap { f0: _3 };
    return _2;
}

/// `core::cmp::Ord::max<u64, impl core::cmp::scalars::impl-Ord-for-u64, impl core::ops::impl-Drop-for-T<u64>>`
pub unsafe fn f262_max(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64;
    _2 = f290_max(_0, _1);
    return _2;
}

/// `core::option::impl-Option-T::take<kongest::bbr3::BbrState>`
#[inline]
pub unsafe fn f263_take(mut _0: *mut u8) -> T31_Option {
    let mut _1: T31_Option;
    let mut _3: *mut u8;
    let mut _4: T31_Option;
    _4 = T31_Option::v0();
    _3 = _0;
    _1 = f426_replace(_3, _4);
    return _1;
}

/// `kongest::bbr3::impl-Controller-for-Bbr3::on_spurious_loss::promoted-1`
pub static S2_promoted_1: rt::Static<T29_BbrState> = rt::Static::new(unsafe { T29_BbrState::v0() });

/// `kongest::bbr3::impl-Controller-for-Bbr3::on_spurious_loss::promoted-2`
pub static S3_promoted_2: rt::Static<T29_BbrState> = rt::Static::new(unsafe { T29_BbrState::v3() });

/// `kongest::bbr3::impl-Bbr3::enter_startup`
pub unsafe fn f264_enter_startup(mut _0: *mut u8) -> () {
    let mut _1: T29_BbrState;
    let mut _2: T27_Gain;
    let mut _3: T27_Gain;
    _1 = T29_BbrState::v0();
    _0.wrapping_add(rt::pick(1564, 1588)).cast::<T29_BbrState>().write(_1);
    _2 = _0.wrapping_add(rt::pick(1184, 1208)).cast::<T27_Gain>().read();
    _0.wrapping_add(rt::pick(1152, 1176)).cast::<T27_Gain>().write(_2);
    _3 = _0.wrapping_add(rt::pick(1216, 1240)).cast::<T27_Gain>().read();
    _0.wrapping_add(rt::pick(1208, 1232)).cast::<T27_Gain>().write(_3);
    return ();
}

/// `kongest::bbr3::impl-Controller-for-Bbr3::on_spurious_loss::promoted-3`
pub static S4_promoted_3: rt::Static<T29_BbrState> = rt::Static::new(unsafe { T29_BbrState::v3() });

/// `kongest::bbr3::impl-Bbr3::start_probe_bw_refill`
pub unsafe fn f265_start_probe_bw_refill(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: ();
    let mut _3: *mut u8;
    let mut _4: ();
    let mut _5: T27_Gain;
    let mut _6: T27_Gain;
    let mut _7: T29_BbrState;
    let mut _8: T30_ProbeBwSubstate;
    _1 = _0;
    _2 = f427_reset_short_term_model(_1);
    _0.wrapping_add(rt::pick(1560, 1584)).cast::<u32>().write(0u32);
    _0.wrapping_add(rt::pick(1472, 1496)).cast::<u64>().write(0u64);
    _0.wrapping_add(rt::pick(1579, 1603)).cast::<bool>().write(false);
    _0.wrapping_add(rt::pick(1575, 1599)).cast::<bool>().write(false);
    _3 = _0;
    _4 = f428_start_round(_3);
    _5 = _0.wrapping_add(rt::pick(1216, 1240)).cast::<T27_Gain>().read();
    _0.wrapping_add(rt::pick(1208, 1232)).cast::<T27_Gain>().write(_5);
    _6 = _0.wrapping_add(rt::pick(1160, 1184)).cast::<T27_Gain>().read();
    _0.wrapping_add(rt::pick(1152, 1176)).cast::<T27_Gain>().write(_6);
    _8 = T30_ProbeBwSubstate::v2();
    _7 = T29_BbrState::v2(_8);
    _0.wrapping_add(rt::pick(1564, 1588)).cast::<T29_BbrState>().write(_7);
    return ();
}

/// `kongest::bbr3::impl-Controller-for-Bbr3::on_probe_filled::promoted-0`
pub static S5_promoted_0: rt::Static<T29_BbrState> = rt::Static::new(unsafe { T29_BbrState::v0() });

/// `kongest::bbr3::impl-Bbr3::set_send_quantum`
pub unsafe fn f266_set_send_quantum(mut _0: *mut u8) -> () {
    let mut _1: u64;
    let mut _2: *mut u8;
    let mut _3: f64;
    _2 = _0;
    _3 = _0.wrapping_add(rt::pick(1136, 1160)).cast::<f64>().read();
    _1 = f429_send_quantum_at(_2, _3);
    _0.wrapping_add(rt::pick(1144, 1168)).cast::<u64>().write(_1);
    return ();
}

/// `kongest::bbr3::impl-Bbr3::set_cwnd`
pub unsafe fn f267_set_cwnd(mut _0: *mut u8, mut _1: u64) -> () {
    let mut _2: *mut u8;
    let mut _3: ();
    let mut _4: bool;
    let mut _5: u64;
    let mut _6: u64;
    let mut _7: u64;
    let mut _8: u64;
    let mut _9: bool;
    let mut _10: *mut u8;
    let mut _11: u64;
    let mut _12: u64;
    let mut _13: u64;
    let mut _14: u64;
    let mut _15: u64;
    let mut _16: *mut u8;
    let mut _17: ();
    let mut _18: *mut u8;
    let mut _19: ();
    _2 = _0;
    _3 = f430_update_max_inflight(_2);
    _4 = _0.wrapping_add(rt::pick(1569, 1593)).cast::<bool>().read();
    if _4 {
        _7 = _0.wrapping_add(rt::pick(1128, 1152)).cast::<u64>().read();
        _6 = f168_saturating_add(_7, _1);
        _8 = _0.wrapping_add(rt::pick(1320, 1344)).cast::<u64>().read();
        _5 = f165_min(_6, _8);
        _0.wrapping_add(rt::pick(1128, 1152)).cast::<u64>().write(_5);
    } else {
        _10 = _0;
        _9 = f268_growing_window(_10);
        if _9 {
            _12 = _0.wrapping_add(rt::pick(1128, 1152)).cast::<u64>().read();
            _11 = f168_saturating_add(_12, _1);
            _0.wrapping_add(rt::pick(1128, 1152)).cast::<u64>().write(_11);
        }
    }
    _14 = _0.wrapping_add(rt::pick(1128, 1152)).cast::<u64>().read();
    _15 = _0.wrapping_add(rt::pick(1256, 1280)).cast::<u64>().read();
    _13 = f262_max(_14, _15);
    _0.wrapping_add(rt::pick(1128, 1152)).cast::<u64>().write(_13);
    _16 = _0;
    _17 = f257_bound_cwnd_for_probe_rtt(_16);
    _18 = _0;
    _19 = f431_bound_cwnd_for_model(_18);
    return ();
}

/// `kongest::bbr3::impl-Controller-for-Bbr3::needs_dense_acks::promoted-0`
pub static S6_promoted_0: rt::Static<T29_BbrState> = rt::Static::new(unsafe { T29_BbrState::v0() });

/// `kongest::bbr3::impl-Bbr3::growing_window`
pub unsafe fn f268_growing_window(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: u64;
    let mut _5: u64;
    let mut _6: u64;
    let mut _7: u64;
    'b0: {
        'b1: {
            'b2: {
                'b3: {
                    _4 = _0.wrapping_add(rt::pick(1128, 1152)).cast::<u64>().read();
                    _5 = _0.wrapping_add(rt::pick(1320, 1344)).cast::<u64>().read();
                    _2 = _4 < _5;
                    if _2 {
                    } else {
                        break 'b3;
                    }
                    break 'b2;
                }
                _6 = _0.wrapping_add(rt::pick(1112, 1136)).cast::<u64>().read();
                _7 = _0.wrapping_add(rt::pick(1104, 1128)).cast::<u64>().read();
                _3 = _6 < _7;
                if _3 {
                } else {
                    break 'b1;
                }
            }
            _1 = true;
            break 'b0;
        }
        _1 = false;
    }
    return _1;
}

/// `core::num::floats::impl-f64::round`
#[inline]
pub unsafe fn f269_round(mut _0: f64) -> f64 {
    let mut _1: f64;
    let mut _2: f64;
    let mut _3: f64;
    _3 = f432_or_nan(_0);
    _2 = _3.round();
    _1 = _2;
    return _1;
}

/// `kongest::float::to_u64`
pub unsafe fn f270_to_u64(mut _0: f64) -> u64 {
    let mut _1: u64;
    _1 = f433_cast(_0);
    return _1;
}

/// `kongest::pacer::impl-Pacer::delay`
pub unsafe fn f271_delay(mut _0: *mut u8, mut _1: T1_Duration, mut _2: u64, mut _3: u16, mut _4: T4_Instant, mut _5: T99_Rate) -> T10_Option {
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: T10_Option;
    let mut _9: u64;
    let mut _10: T23_WindowInputs;
    let mut _11: T26_Speed;
    let mut _12: u64;
    let mut _13: u64;
    let mut _14: T10_Option;
    let mut _15: *mut u8;
    let mut _16: bool;
    let mut _17: bool;
    let mut _18: *mut u8;
    let mut _19: *mut u8;
    let mut _20: *mut u8;
    let mut _21: T22_Option;
    let mut _22: u64;
    let mut _23: T1_Duration;
    let mut _24: u64;
    let mut _25: u64;
    let mut _26: u64;
    let mut _27: u64;
    let mut _28: u64;
    let mut _29: u64;
    let mut _30: T22_Option;
    let mut _31: bool;
    let mut _32: u64;
    let mut _33: T10_Option;
    let mut _34: bool;
    let mut _35: u128;
    let mut _36: *mut u8;
    let mut _37: T10_Option;
    let mut _38: u128;
    let mut _39: u128;
    let mut _40: u128;
    let mut _41: u128;
    let mut _42: *mut u8;
    let mut _43: *mut u8;
    let mut _44: ();
    let mut _45: u64;
    let mut _46: bool;
    let mut _47: bool;
    let mut _48: u64;
    let mut _49: u64;
    let mut _50: T10_Option;
    let mut _51: T4_Instant;
    let mut _52: *mut u8;
    let mut _56: u32;
    {
        let mut storage = core::mem::MaybeUninit::<T1_Duration>::uninit();
        _6 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T99_Rate>::uninit();
            _7 = (&raw mut storage).cast::<u8>();
            _6.cast::<T1_Duration>().write(_1);
            _7.cast::<T99_Rate>().write(_5);
            _9 = _7.cast::<u64>().read();
            'b0: {
                'b1: {
                    _56 = <T11_Option as rt::Enum>::variant(_7.wrapping_add(8), true);
                    match _56 as u32 {
                        1 => {
                        }
                        _ => {
                            break 'b1;
                        }
                    }
                    _13 = _7.wrapping_add(16).cast::<u64>().read();
                    _15 = _0;
                    _14 = f434_delay_at_rate(_15, _13, _2, _3, _4);
                    return _14;
                }
            }
            _10 = T23_WindowInputs { f0: _9, f1: _3 };
            {
                let mut storage = core::mem::MaybeUninit::<T22_Option>::uninit();
                _20 = (&raw mut storage).cast::<u8>();
                _18 = _0.wrapping_add(8);
                _21 = T22_Option::v1(_10);
                _20.cast::<T22_Option>().write(_21);
                _19 = _20;
                _17 = f435_eq(_18, _19);
                _16 = !_17;
            }
            if _16 {
                _23 = _6.cast::<T1_Duration>().read();
                _22 = f344_optimal_capacity(_23, _9, _3);
                _0.cast::<u64>().write(_22);
                _25 = _0.cast::<u64>().read();
                _26 = _0.wrapping_add(32).cast::<u64>().read();
                _24 = f436_min(_25, _26);
                _0.wrapping_add(32).cast::<u64>().write(_24);
                _28 = _0.cast::<u64>().read();
                _29 = _0.wrapping_add(40).cast::<u64>().read();
                _27 = f436_min(_28, _29);
                _0.wrapping_add(40).cast::<u64>().write(_27);
                _30 = T22_Option::v1(_10);
                _0.wrapping_add(8).cast::<T22_Option>().write(_30);
            }
            _32 = f437_from(4294967295u32);
            _31 = _9 > _32;
            if _31 {
                _33 = T10_Option::v0();
                return _33;
            }
            _36 = _6;
            _35 = f438_as_nanos(_36);
            _34 = _35 == 0u128;
            if _34 {
                _37 = T10_Option::v0();
                return _37;
            }
            _39 = f296_from(_9);
            _38 = rt::Int::mul(5u128, _39);
            _42 = _6;
            _41 = f438_as_nanos(_42);
            _40 = f439_saturating_mul(_41, 4u128);
            _11 = T26_Speed { a0: [], f0: _38, a1: [], f1: _40 };
            _43 = _0;
            _44 = f440_earn(_43, _4, _11);
            _45 = _0.cast::<u64>().read();
            _12 = f165_min(_2, _45);
            'b2: {
                'b3: {
                    _48 = _0.wrapping_add(40).cast::<u64>().read();
                    _46 = _48 == 0u64;
                    if _46 {
                    } else {
                        break 'b3;
                    }
                    _49 = _0.wrapping_add(32).cast::<u64>().read();
                    _47 = _49 >= _12;
                    if _47 {
                    } else {
                        break 'b3;
                    }
                    _50 = T10_Option::v0();
                    return _50;
                }
            }
            _52 = _0;
            _51 = f441_release(_52, _12, _11);
            _8 = T10_Option::v1(_51);
            return _8;
        }
    }
    rt::unreachable()
}

/// `kongest::bbr3::impl-Bbr3::aged_bw`
pub unsafe fn f272_aged_bw(mut _0: *mut u8) -> T32_Bandwidth {
    let mut _1: T32_Bandwidth;
    let mut _2: *mut u8;
    _2 = _0.wrapping_add(rt::pick(1400, 1424));
    _1 = f442_max(_2);
    return _1;
}

/// `kongest::float::impl-Bandwidth::cap`
pub unsafe fn f273_cap(mut _0: T32_Bandwidth) -> T33_Cap {
    let mut _1: T33_Cap;
    let mut _2: f64;
    _2 = _0.f0;
    _1 = T33_Cap { f0: _2 };
    return _1;
}

/// `kongest::float::impl-Bandwidth::min`
pub unsafe fn f274_min(mut _0: T32_Bandwidth, mut _1: T33_Cap) -> T32_Bandwidth {
    let mut _2: T32_Bandwidth;
    let mut _3: f64;
    let mut _4: f64;
    let mut _5: f64;
    _4 = _0.f0;
    _5 = _1.f0;
    _3 = f443_min(_4, _5);
    _2 = T32_Bandwidth { f0: _3 };
    return _2;
}

/// `kongest::float::impl-Bandwidth::is_zero`
pub unsafe fn f275_is_zero(mut _0: T32_Bandwidth) -> bool {
    let mut _1: bool;
    let mut _2: f64;
    _2 = _0.f0;
    _1 = _2 == f64::from_bits(0x0);
    return _1;
}

/// `kongest::float::impl-Bandwidth::round`
pub unsafe fn f276_round(mut _0: T32_Bandwidth) -> T32_Bandwidth {
    let mut _1: T32_Bandwidth;
    let mut _2: f64;
    let mut _3: f64;
    _3 = _0.f0;
    _2 = f269_round(_3);
    _1 = T32_Bandwidth { f0: _2 };
    return _1;
}

/// `kongest::float::impl-Bandwidth::get`
pub unsafe fn f277_get(mut _0: T32_Bandwidth) -> f64 {
    let mut _1: f64;
    _1 = _0.f0;
    return _1;
}

/// `kongest::bbr3::impl-Bbr3::probe_inflight`
pub unsafe fn f278_probe_inflight(mut _0: *mut u8) -> T11_Option {
    let mut _1: T11_Option;
    let mut _2: bool;
    let mut _3: T32_Bandwidth;
    let mut _4: f64;
    let mut _5: u64;
    let mut _6: T32_Bandwidth;
    let mut _7: f64;
    let mut _8: u64;
    let mut _9: u64;
    let mut _10: u64;
    let mut _11: u64;
    let mut _12: bool;
    let mut _13: bool;
    let mut _14: bool;
    let mut _15: *mut u8;
    let mut _16: *mut u8;
    let mut _17: *mut u8;
    let mut _18: T1_Duration;
    let mut _19: *mut u8;
    let mut _20: T11_Option;
    let mut _21: T32_Bandwidth;
    let mut _22: T33_Cap;
    let mut _23: T32_Bandwidth;
    let mut _24: T32_Bandwidth;
    let mut _25: T1_Duration;
    let mut _26: f64;
    let mut _27: f64;
    let mut _28: T27_Gain;
    let mut _29: T32_Bandwidth;
    let mut _30: T33_Cap;
    let mut _31: T32_Bandwidth;
    let mut _32: T32_Bandwidth;
    let mut _33: T32_Bandwidth;
    let mut _34: f64;
    let mut _35: f64;
    let mut _36: u64;
    let mut _37: u64;
    let mut _41: u32;
    'b0: {
        _41 = <T29_BbrState as rt::Enum>::variant(_0.wrapping_add(rt::pick(1564, 1588)), true);
        match _41 as u32 {
            0 => {
                'b1: {
                    _11 = _0.wrapping_add(rt::pick(1448, 1472)).cast::<u64>().read();
                    _2 = _11 >= 3u64;
                    break 'b0;
                }
            }
            2 => {
                'b2: {
                    _41 = <T30_ProbeBwSubstate as rt::Enum>::variant(_0.wrapping_add(rt::pick(1564, 1588)), true);
                    match _41 as u32 {
                        3 => {
                        }
                        _ => {
                            break 'b2;
                        }
                    }
                    _2 = _0.wrapping_add(rt::pick(1574, 1598)).cast::<bool>().read();
                    break 'b0;
                }
            }
            _ => {
            }
        }
        'b3: {
            _2 = false;
            break 'b0;
        }
    }
    'b4: {
        'b5: {
            'b6: {
                'b7: {
                    'b8: {
                        'b9: {
                            _12 = !_2;
                            if _12 {
                            } else {
                                break 'b9;
                            }
                            break 'b8;
                        }
                        {
                            let mut storage = core::mem::MaybeUninit::<T1_Duration>::uninit();
                            _17 = (&raw mut storage).cast::<u8>();
                            _15 = _0.wrapping_add(rt::pick(1000, 1024));
                            _18 = f197_from_secs(18446744073709551615u64);
                            _17.cast::<T1_Duration>().write(_18);
                            _16 = _17;
                            _13 = f403_eq(_15, _16);
                        }
                        if _13 {
                        } else {
                            break 'b7;
                        }
                    }
                    break 'b6;
                }
                _19 = _0.wrapping_add(280);
                _14 = f444_is_some(_19);
                if _14 {
                } else {
                    break 'b5;
                }
            }
            _20 = T11_Option::v0();
            return _20;
        }
    }
    _21 = _0.wrapping_add(rt::pick(1288, 1312)).cast::<T32_Bandwidth>().read();
    _23 = f272_aged_bw(_0);
    _22 = f273_cap(_23);
    _3 = f274_min(_21, _22);
    _24 = _3;
    _25 = _0.wrapping_add(rt::pick(1000, 1024)).cast::<T1_Duration>().read();
    _4 = f445_during(_24, _25);
    _28 = _0.wrapping_add(rt::pick(1176, 1200)).cast::<T27_Gain>().read();
    _27 = f186_get(_28);
    _26 = _27 * _4;
    _5 = f270_to_u64(_26);
    _29 = _0.wrapping_add(rt::pick(1264, 1288)).cast::<T32_Bandwidth>().read();
    _31 = f272_aged_bw(_0);
    _30 = f273_cap(_31);
    _6 = f274_min(_29, _30);
    _32 = _0.wrapping_add(rt::pick(1288, 1312)).cast::<T32_Bandwidth>().read();
    _33 = f272_aged_bw(_0);
    _7 = f446_share_under(_32, _33);
    _35 = _0.wrapping_add(rt::pick(1136, 1160)).cast::<f64>().read();
    _34 = _35 * _7;
    _8 = f429_send_quantum_at(_0, _34);
    _9 = f447_offload_budget_at(_0, _8, _6);
    _10 = f262_max(_5, _9);
    _37 = _0.wrapping_add(rt::pick(1256, 1280)).cast::<u64>().read();
    _36 = f262_max(_10, _37);
    _1 = T11_Option::v1(_36);
    return _1;
}

/// `std::sync::arc::with_one_owner<kongest::cubic::Config>`
pub unsafe fn f279_with_one_owner(mut _0: T84_Config) -> *mut u8 {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: T124_ArcInner;
    let mut _5: ();
    _2 = f448_allocate_one();
    _3 = _2;
    _4 = T124_ArcInner { f0: 1usize, f1: 1usize, f2: _0 };
    _3.cast::<T124_ArcInner>().write(_4);
    _5 = ();
    _1 = _2;
    return _1;
}

/// `std::sync::arc::impl-Deref-for-Arc-T::deref<kongest::cubic::Config>`
pub unsafe fn f280_deref(mut _0: *mut u8) -> *mut u8 {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    _3 = rt::non_null(_0.cast::<*mut u8>().read());
    _2 = _3;
    _1 = _2.wrapping_add(rt::pick(8, 16));
    return _1;
}

/// `std::sync::arc::impl-Drop-for-Arc-T::drop<kongest::cubic::Config, impl kongest::cubic::Config::impl-Drop>`
pub unsafe fn f281_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: *mut u8;
    let mut _7: usize;
    let mut _8: *mut u8;
    let mut _9: ();
    let mut _10: T125_Observer;
    let mut _11: ();
    let mut _12: *mut u8;
    _1 = _0;
    _2 = rt::non_null(_1.cast::<*mut u8>().read());
    _3 = _2;
    _6 = _3;
    _7 = !0usize;
    _5 = core::sync::atomic::AtomicUsize::from_ptr(_6.cast()).fetch_add(_7, core::sync::atomic::Ordering::SeqCst);
    _4 = _5 == 1usize;
    if _4 {
        _8 = _3.wrapping_add(rt::pick(8, 16));
        _12 = _8;
        _9 = f449_drop(_12);
        _10 = T125_Observer { f0: _2 };
        _11 = f450_release(_10);
    }
    return ();
}

/// `kongest::cubic::State::impl-Clone::clone`
#[inline]
pub unsafe fn f282_clone(mut _0: *mut u8) -> T67_State {
    let mut _1: *mut u8;
    let mut _2: f64;
    let mut _3: *mut u8;
    let mut _4: f64;
    let mut _5: *mut u8;
    let mut _6: u64;
    let mut _7: *mut u8;
    let mut _8: u64;
    let mut _9: *mut u8;
    let mut _10: u64;
    let mut _11: *mut u8;
    let mut _12: T10_Option;
    let mut _13: T67_State;
    _1 = _0;
    _2 = f209_clone(_1);
    _3 = _0.wrapping_add(8);
    _4 = f209_clone(_3);
    _5 = _0.wrapping_add(16);
    _6 = f161_clone(_5);
    _7 = _0.wrapping_add(24);
    _8 = f161_clone(_7);
    _9 = _0.wrapping_add(32);
    _10 = f161_clone(_9);
    _11 = _0.wrapping_add(40);
    _12 = f162_clone(_11);
    _13 = T67_State { f0: _2, f1: _4, f2: _6, f3: _8, f4: _10, f5: _12 };
    return _13;
}

/// `core::option::Option::impl-Clone::clone<kongest::cubic::State, impl kongest::cubic::State::impl-Clone>`
#[inline]
pub unsafe fn f283_clone(mut _0: *mut u8) -> T68_Option {
    let mut _1: T68_Option;
    let mut _2: *mut u8;
    let mut _3: T67_State;
    let mut _4: T68_Option;
    let mut _8: u32;
    _8 = <T68_Option as rt::Enum>::variant(_0, true);
    match _8 as u32 {
        0 => {
            _1 = T68_Option::v0();
            return _1;
        }
        1 => {
            _2 = _0;
            _3 = f282_clone(_2);
            _4 = T68_Option::v1(_3);
            return _4;
        }
        _ => {
            rt::unreachable();
        }
    }
    rt::unreachable()
}

/// `kongest::cubic::impl-State::in_recovery`
pub unsafe fn f284_in_recovery(mut _0: *mut u8, mut _1: T4_Instant) -> bool {
    let mut _2: *mut u8;
    let mut _3: bool;
    let mut _4: *mut u8;
    let mut _5: T4_Instant;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: T106_Option;
    let mut _13: u32;
    {
        let mut storage = core::mem::MaybeUninit::<T4_Instant>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<T4_Instant>().write(_1);
        _13 = <T10_Option as rt::Enum>::variant(_0.wrapping_add(40), true);
        match _13 as u32 {
            1 => {
                {
                    let mut storage = core::mem::MaybeUninit::<T4_Instant>::uninit();
                    _4 = (&raw mut storage).cast::<u8>();
                    _5 = _0.wrapping_add(48).cast::<T4_Instant>().read();
                    _4.cast::<T4_Instant>().write(_5);
                    {
                        let mut storage = core::mem::MaybeUninit::<T106_Option>::uninit();
                        _6 = (&raw mut storage).cast::<u8>();
                        _7 = _2;
                        _8 = _4;
                        _9 = f451_partial_cmp(_7, _8);
                        _6.cast::<T106_Option>().write(_9);
                        'b0: {
                            _13 = <T106_Option as rt::Enum>::variant(_6, true);
                            match _13 as u32 {
                                1 => {
                                    _13 = <T107_Ordering as rt::Enum>::variant(_6, true);
                                    match _13 as u32 {
                                        0 => {
                                            'b1: {
                                                _3 = true;
                                                break 'b0;
                                            }
                                        }
                                        1 => {
                                            'b2: {
                                                _3 = true;
                                                break 'b0;
                                            }
                                        }
                                        _ => {
                                        }
                                    }
                                }
                                _ => {
                                }
                            }
                            'b3: {
                                _3 = false;
                                break 'b0;
                            }
                        }
                    }
                }
            }
            0 => {
                _3 = false;
            }
            _ => {
                rt::unreachable();
            }
        }
        return _3;
    }
    rt::unreachable()
}

/// `kio::clock::impl-Instant::saturating_duration_since`
pub unsafe fn f285_saturating_duration_since(mut _0: *mut u8, mut _1: T4_Instant) -> T1_Duration {
    let mut _2: T1_Duration;
    let mut _3: u64;
    let mut _4: u64;
    let mut _5: u64;
    _4 = _0.cast::<u64>().read();
    _5 = _1.f0;
    _3 = f227_saturating_sub(_4, _5);
    _2 = f312_from_nanos(_3);
    return _2;
}

/// `core::time::impl-Duration::saturating_add`
#[inline]
pub unsafe fn f286_saturating_add(mut _0: T1_Duration, mut _1: T1_Duration) -> T1_Duration {
    let mut _2: T1_Duration;
    let mut _3: T1_Duration;
    let mut _4: T37_Option;
    let mut _5: T1_Duration;
    let mut _9: u32;
    'b0: {
        'b1: {
            _4 = f452_checked_add(_0, _1);
            _9 = rt::Enum::variant_of(&_4);
            match _9 as u32 {
                1 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _3 = rt::field::<_, T1_Duration>(&_4, 1, 8);
            break 'b0;
        }
        _5 = f453_MAX();
        return _5;
    }
    _2 = _3;
    return _2;
}

/// `kongest::cubic::impl-State::w_cubic`
pub unsafe fn f287_w_cubic(mut _0: *mut u8, mut _1: T1_Duration, mut _2: u64) -> f64 {
    let mut _3: f64;
    let mut _4: f64;
    let mut _5: f64;
    let mut _6: f64;
    let mut _7: f64;
    let mut _8: f64;
    let mut _9: f64;
    let mut _10: f64;
    let mut _11: f64;
    let mut _12: f64;
    let mut _13: f64;
    let mut _14: f64;
    _6 = _0.wrapping_add(8).cast::<f64>().read();
    _7 = f184_to_f64(_2);
    _4 = _6 / _7;
    _8 = f406_seconds(_1);
    _9 = _0.cast::<f64>().read();
    _5 = _8 - _9;
    _13 = _5 * _5;
    _12 = _13 * _5;
    _11 = f64::from_bits(0x3fd999999999999a) * _12;
    _10 = _11 + _4;
    _14 = f184_to_f64(_2);
    _3 = _10 * _14;
    return _3;
}

/// `core::time::impl-Duration::is_zero`
#[inline]
pub unsafe fn f288_is_zero(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: u64;
    let mut _5: u32;
    'b0: {
        'b1: {
            _4 = _0.cast::<u64>().read();
            _2 = _4 == 0u64;
            if _2 {
            } else {
                break 'b1;
            }
            _5 = _0.wrapping_add(8).cast::<u32>().read();
            _3 = _5 == 0u32;
            if _3 {
            } else {
                break 'b1;
            }
            _1 = true;
            break 'b0;
        }
        _1 = false;
    }
    return _1;
}

/// `kongest::cubic::impl-State::w_est`
pub unsafe fn f289_w_est(mut _0: *mut u8, mut _1: T1_Duration, mut _2: T1_Duration, mut _3: u64) -> f64 {
    let mut _4: f64;
    let mut _5: f64;
    let mut _6: f64;
    let mut _7: f64;
    let mut _8: f64;
    let mut _9: f64;
    let mut _10: f64;
    let mut _11: f64;
    let mut _12: f64;
    let mut _13: f64;
    let mut _14: f64;
    let mut _15: f64;
    let mut _16: f64;
    let mut _17: f64;
    let mut _18: f64;
    _6 = _0.wrapping_add(8).cast::<f64>().read();
    _7 = f184_to_f64(_3);
    _5 = _6 / _7;
    _9 = _5 * f64::from_bits(0x3fe6666666666666);
    _14 = f64::from_bits(0x3ff0000000000000) - f64::from_bits(0x3fe6666666666666);
    _13 = f64::from_bits(0x4008000000000000) * _14;
    _15 = f64::from_bits(0x3ff0000000000000) + f64::from_bits(0x3fe6666666666666);
    _12 = _13 / _15;
    _16 = f406_seconds(_1);
    _11 = _12 * _16;
    _17 = f406_seconds(_2);
    _10 = _11 / _17;
    _8 = _9 + _10;
    _18 = f184_to_f64(_3);
    _4 = _8 * _18;
    return _4;
}

/// `core::cmp::max<u64, impl core::cmp::scalars::impl-Ord-for-u64, impl core::ops::impl-Drop-for-T<u64>>`
pub unsafe fn f290_max(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: u64;
    let mut _5: bool;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: T106_Option;
    let mut _10: bool;
    let mut _11: bool;
    let mut _12: *mut u8;
    let mut _15: u32;
    let mut _16: ();
    {
        let mut storage = core::mem::MaybeUninit::<u64>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<u64>::uninit();
            _3 = (&raw mut storage).cast::<u8>();
            _10 = false;
            _11 = false;
            _2.cast::<u64>().write(_0);
            _11 = true;
            _3.cast::<u64>().write(_1);
            _10 = true;
            {
                let mut storage = core::mem::MaybeUninit::<T106_Option>::uninit();
                _6 = (&raw mut storage).cast::<u8>();
                _7 = _3;
                _8 = _2;
                _9 = f454_partial_cmp(_7, _8);
                _6.cast::<T106_Option>().write(_9);
                'b0: {
                    'b1: {
                        _15 = <T106_Option as rt::Enum>::variant(_6, true);
                        match _15 as u32 {
                            1 => {
                            }
                            _ => {
                                break 'b1;
                            }
                        }
                        _15 = <T107_Ordering as rt::Enum>::variant(_6, true);
                        match _15 as u32 {
                            0 => {
                            }
                            _ => {
                                break 'b1;
                            }
                        }
                        _5 = true;
                        break 'b0;
                    }
                    'b2: {
                        _5 = false;
                        break 'b0;
                    }
                }
            }
            if _5 {
                _4 = _2.cast::<u64>().read();
                _11 = false;
            } else {
                _4 = _3.cast::<u64>().read();
                _10 = false;
            }
            if _10 {
                _12 = _3;
                _16 = f455_drop(_12);
            }
            _10 = false;
            if _11 {
                _12 = _2;
                _16 = f455_drop(_12);
            }
            _11 = false;
            return _4;
        }
    }
    rt::unreachable()
}

/// `core::slice::impl-RefSlice-a-T-3::len<kongest::Lost>`
#[inline]
pub unsafe fn f291_len(mut _0: T77_RefSlice) -> usize {
    let mut _1: usize;
    _1 = _0.f1;
    return _1;
}

/// `kongest::cubic::impl-Cubic::on_congestion`
pub unsafe fn f292_on_congestion(mut _0: *mut u8, mut _1: T4_Instant, mut _2: T4_Instant, mut _3: bool, mut _4: bool) -> () {
    let mut _5: f64;
    let mut _6: bool;
    let mut _7: *mut u8;
    let mut _8: bool;
    let mut _9: T68_Option;
    let mut _10: T67_State;
    let mut _11: *mut u8;
    let mut _12: T10_Option;
    let mut _13: u64;
    let mut _14: bool;
    let mut _15: f64;
    let mut _16: f64;
    let mut _17: f64;
    let mut _18: f64;
    let mut _19: u64;
    let mut _20: u64;
    let mut _21: f64;
    let mut _22: u64;
    let mut _23: *mut u8;
    let mut _24: u64;
    let mut _25: f64;
    let mut _26: *mut u8;
    let mut _27: u64;
    let mut _28: u64;
    let mut _29: f64;
    let mut _30: f64;
    let mut _31: u64;
    let mut _32: T10_Option;
    let mut _33: f64;
    let mut _34: u64;
    let mut _35: u64;
    let mut _36: *mut u8;
    _7 = _0.wrapping_add(8);
    _6 = f284_in_recovery(_7, _2);
    if _6 {
        return ();
    }
    _8 = !_4;
    if _8 {
        _11 = _0.wrapping_add(8);
        _10 = f282_clone(_11);
        _9 = T68_Option::v1(_10);
        _0.wrapping_add(64).cast::<T68_Option>().write(_9);
    }
    _12 = T10_Option::v1(_1);
    _0.wrapping_add(48).cast::<T10_Option>().write(_12);
    _13 = _0.wrapping_add(32).cast::<u64>().read();
    _5 = f184_to_f64(_13);
    _15 = _0.wrapping_add(16).cast::<f64>().read();
    _14 = _5 < _15;
    if _14 {
        _18 = f64::from_bits(0x3ff0000000000000) + f64::from_bits(0x3fe6666666666666);
        _17 = _5 * _18;
        _16 = _17 / f64::from_bits(0x4000000000000000);
        _0.wrapping_add(16).cast::<f64>().write(_16);
    } else {
        _0.wrapping_add(16).cast::<f64>().write(_5);
    }
    _21 = _5 * f64::from_bits(0x3fe6666666666666);
    _20 = f270_to_u64(_21);
    _23 = _0;
    _22 = f294_minimum_window(_23);
    _19 = f290_max(_20, _22);
    _0.wrapping_add(40).cast::<u64>().write(_19);
    _24 = _0.wrapping_add(40).cast::<u64>().read();
    _0.wrapping_add(32).cast::<u64>().write(_24);
    _26 = _0.wrapping_add(8);
    _27 = _0.cast::<u64>().read();
    _25 = f456_cubic_k(_26, _27);
    _0.wrapping_add(8).cast::<f64>().write(_25);
    _31 = _0.wrapping_add(24).cast::<u64>().read();
    _30 = f184_to_f64(_31);
    _29 = _30 * f64::from_bits(0x3fe6666666666666);
    _28 = f270_to_u64(_29);
    _0.wrapping_add(24).cast::<u64>().write(_28);
    if _3 {
        _32 = T10_Option::v0();
        _0.wrapping_add(48).cast::<T10_Option>().write(_32);
        _34 = _0.wrapping_add(32).cast::<u64>().read();
        _33 = f184_to_f64(_34);
        _0.wrapping_add(16).cast::<f64>().write(_33);
        _0.wrapping_add(24).cast::<u64>().write(0u64);
        _36 = _0;
        _35 = f294_minimum_window(_36);
        _0.wrapping_add(32).cast::<u64>().write(_35);
    }
    return ();
}

/// `core::option::impl-Option-T::take<kongest::cubic::State>`
#[inline]
pub unsafe fn f293_take(mut _0: *mut u8) -> T68_Option {
    let mut _1: T68_Option;
    let mut _3: *mut u8;
    let mut _4: T68_Option;
    _4 = T68_Option::v0();
    _3 = _0;
    _1 = f457_replace(_3, _4);
    return _1;
}

/// `kongest::cubic::impl-Cubic::minimum_window`
pub unsafe fn f294_minimum_window(mut _0: *mut u8) -> u64 {
    let mut _1: u64;
    let mut _2: u64;
    _2 = _0.cast::<u64>().read();
    _1 = rt::Int::mul(2u64, _2);
    return _1;
}

/// `kongest::pacer::payload::capacity`
pub unsafe fn f295_capacity(mut _0: u64, mut _1: T1_Duration) -> u64 {
    let mut _2: *mut u8;
    let mut _3: u64;
    let mut _4: u128;
    let mut _5: u128;
    let mut _6: u128;
    let mut _7: u128;
    let mut _8: *mut u8;
    let mut _9: bool;
    let mut _10: u128;
    {
        let mut storage = core::mem::MaybeUninit::<T1_Duration>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<T1_Duration>().write(_1);
        _6 = f296_from(_0);
        _8 = _2;
        _7 = f438_as_nanos(_8);
        _5 = f439_saturating_mul(_6, _7);
        _4 = rt::Int::div(_5, 8000000000u128);
        _10 = 18446744073709551615u64 as u128;
        _9 = _4 > _10;
        if _9 {
            _3 = 18446744073709551615u64;
        } else {
            _3 = rt::exact!(_4, u128, u64);
        }
        return _3;
    }
    rt::unreachable()
}

/// `core::convert::impl-From-u64-for-u128::from`
#[inline]
pub unsafe fn f296_from(mut _0: u64) -> u128 {
    let mut _1: u128;
    _1 = _0 as u128;
    return _1;
}

/// `core::option::Option::impl-Clone::clone<kongest::pacer::payload::Reservation, impl kongest::pacer::payload::Reservation::impl-Clone>`
#[inline]
pub unsafe fn f297_clone(mut _0: *mut u8) -> T71_Option {
    let mut _1: T71_Option;
    let mut _2: *mut u8;
    let mut _3: T72_Reservation;
    let mut _4: T71_Option;
    let mut _8: u32;
    _8 = <T71_Option as rt::Enum>::variant(_0, true);
    match _8 as u32 {
        0 => {
            _1 = T71_Option::v0();
            return _1;
        }
        1 => {
            _2 = _0.wrapping_add(16);
            _3 = f458_clone(_2);
            _4 = T71_Option::v1(_3);
            return _4;
        }
        _ => {
            rt::unreachable();
        }
    }
    rt::unreachable()
}

/// `kio::clock::Instant::impl-Clone::clone`
#[inline]
pub unsafe fn f298_clone(mut _0: *mut u8) -> T4_Instant {
    let mut _1: T4_Instant;
    _1 = _0.cast::<T4_Instant>().read();
    return _1;
}

/// `core::clone::impl-Clone-for-T::clone<u128>`
#[inline]
pub unsafe fn f299_clone(mut _0: *mut u8) -> u128 {
    let mut _1: u128;
    _1 = _0.cast::<u128>().read();
    return _1;
}

/// `kongest::pacer::payload::impl-Pacer::refill`
pub unsafe fn f300_refill(mut _0: *mut u8, mut _1: T4_Instant) -> () {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: u128;
    let mut _5: u128;
    let mut _6: *mut u8;
    let mut _7: T4_Instant;
    let mut _8: T1_Duration;
    let mut _9: T4_Instant;
    let mut _10: T4_Instant;
    let mut _11: T4_Instant;
    let mut _12: u128;
    let mut _13: u128;
    let mut _14: *mut u8;
    let mut _15: u64;
    let mut _16: u128;
    let mut _17: u128;
    let mut _18: u128;
    let mut _19: u64;
    let mut _20: u128;
    let mut _21: u128;
    let mut _22: u128;
    let mut _23: *mut u8;
    let mut _24: *mut u8;
    let mut _25: u128;
    let mut _26: u128;
    let mut _27: u64;
    let mut _28: u64;
    let mut _29: u64;
    let mut _30: u128;
    let mut _31: u128;
    let mut _32: u128;
    let mut _33: u128;
    let mut _34: u128;
    let mut _35: u128;
    let mut _39: u32;
    {
        let mut storage = core::mem::MaybeUninit::<T4_Instant>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<T4_Instant>().write(_1);
        {
            let mut storage = core::mem::MaybeUninit::<T1_Duration>::uninit();
            _3 = (&raw mut storage).cast::<u8>();
            _6 = _2;
            _7 = _0.wrapping_add(112).cast::<T4_Instant>().read();
            _8 = f285_saturating_duration_since(_6, _7);
            _3.cast::<T1_Duration>().write(_8);
            _10 = _0.wrapping_add(112).cast::<T4_Instant>().read();
            _11 = _2.cast::<T4_Instant>().read();
            _9 = f232_max(_10, _11);
            _0.wrapping_add(112).cast::<T4_Instant>().write(_9);
            _15 = _0.cast::<u64>().read();
            _12 = f296_from(_15);
            _14 = _3;
            _13 = f438_as_nanos(_14);
            _4 = rt::Int::mul(_12, _13);
            _19 = _0.wrapping_add(8).cast::<u64>().read();
            _18 = f296_from(_19);
            _17 = rt::Int::mul(_18, 8000000000u128);
            _20 = _0.wrapping_add(128).cast::<u128>().read();
            _16 = rt::Int::sub(_17, _20);
            _5 = f301_min(_4, _16);
            _21 = _0.wrapping_add(128).cast::<u128>().read();
            _22 = rt::Int::add(_21, _5);
            _0.wrapping_add(128).cast::<u128>().write(_22);
            'b0: {
                'b1: {
                    _23 = _0.wrapping_add(16);
                    _39 = <T71_Option as rt::Enum>::variant(_23, true);
                    match _39 as u32 {
                        1 => {
                        }
                        _ => {
                            break 'b1;
                        }
                    }
                    _24 = _23.wrapping_add(16);
                    _28 = _24.wrapping_add(16).cast::<u64>().read();
                    _29 = _0.wrapping_add(8).cast::<u64>().read();
                    _27 = rt::Int::sub(_28, _29);
                    _26 = f296_from(_27);
                    _25 = rt::Int::mul(_26, 8000000000u128);
                    _31 = rt::Int::sub(_4, _5);
                    _33 = _24.cast::<u128>().read();
                    _32 = rt::Int::sub(_25, _33);
                    _30 = f301_min(_31, _32);
                    _34 = _24.cast::<u128>().read();
                    _35 = rt::Int::add(_34, _30);
                    _24.cast::<u128>().write(_35);
                    break 'b0;
                }
            }
        }
        return ();
    }
    rt::unreachable()
}

/// `core::cmp::impl-u128::min`
#[inline]
pub unsafe fn f301_min(mut _0: u128, mut _1: u128) -> u128 {
    let mut _2: u128;
    _2 = Ord::min(_0, _1);
    return _2;
}

/// `core::option::impl-Option-T::is_none<kongest::pacer::payload::Reservation>`
#[inline]
pub unsafe fn f302_is_none(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _5: u32;
    _5 = <T71_Option as rt::Enum>::variant(_0, true);
    match _5 as u32 {
        1 => {
            _1 = false;
        }
        0 => {
            _1 = true;
        }
        _ => {
            rt::unreachable();
        }
    }
    return _1;
}

/// `core::option::impl-Option-T::take<kongest::pacer::payload::Reservation>`
#[inline]
pub unsafe fn f303_take(mut _0: *mut u8) -> T71_Option {
    let mut _1: T71_Option;
    let mut _3: *mut u8;
    let mut _4: T71_Option;
    _4 = T71_Option::v0();
    _3 = _0;
    _1 = f459_replace(_3, _4);
    return _1;
}

/// `core::num::unsigned::arithmetic::impl-u128::checked_sub`
#[inline]
pub unsafe fn f304_checked_sub(mut _0: u128, mut _1: u128) -> T100_Option {
    let mut _2: T100_Option;
    let mut _3: bool;
    let mut _4: u128;
    _3 = _0 < _1;
    if _3 {
        _2 = T100_Option::v0();
    } else {
        _4 = rt::Int::sub(_0, _1);
        _2 = T100_Option::v1(_4);
    }
    return _2;
}

/// `core::option::impl-Option-T::as_ref<kongest::pacer::payload::Reservation>`
#[inline]
pub unsafe fn f305_as_ref(mut _0: *mut u8) -> T91_Option {
    let mut _1: T91_Option;
    let mut _2: *mut u8;
    let mut _3: T91_Option;
    let mut _7: u32;
    'b0: {
        'b1: {
            _7 = <T71_Option as rt::Enum>::variant(_0, true);
            match _7 as u32 {
                1 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _2 = _0.wrapping_add(16);
            break 'b0;
        }
        _3 = T91_Option::v0();
        return _3;
    }
    _1 = T91_Option::v1(_2);
    return _1;
}

/// `core::option::impl-Option-T-3::is_some_and<non_null, kongest::pacer::payload::impl-Pacer::ready_at::closure-1<non_null>, impl kongest::pacer::payload::impl-Pacer::ready_at::closure-1::FnOnce, impl core::ops::impl-Drop-for-T<kongest::pacer::payload::impl-Pacer::ready_at::closure-1<non_null>>>`
#[inline]
pub unsafe fn f306_is_some_and(mut _0: T91_Option, mut _1: T101_closure_1) -> bool {
    let mut _2: *mut u8;
    let mut _3: bool;
    let mut _4: *mut u8;
    let mut _5: T101_closure_1;
    let mut _6: T121_generated_f8fa5e1c5000811a;
    let mut _7: bool;
    let mut _8: *mut u8;
    let mut _11: u32;
    let mut _12: ();
    {
        let mut storage = core::mem::MaybeUninit::<T101_closure_1>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _7 = false;
        _2.cast::<T101_closure_1>().write(_1);
        _7 = true;
        _11 = rt::Enum::variant_of(&_0);
        match _11 as u32 {
            1 => {
                _4 = rt::field::<_, *mut u8>(&_0, 1, 0);
                _5 = _2.cast::<T101_closure_1>().read();
                _7 = false;
                _6 = T121_generated_f8fa5e1c5000811a { f0: _4 };
                _3 = f460_call_once(_5, _6);
            }
            0 => {
                _3 = false;
            }
            _ => {
                rt::unreachable();
            }
        }
        if _7 {
            _8 = _2;
            _12 = f461_drop(_8);
        }
        _7 = false;
        return _3;
    }
    rt::unreachable()
}

/// `core::option::impl-Option-T-3::map_or<non_null, u128, kongest::pacer::payload::impl-Pacer::ready_at::closure-2, impl core::ops::impl-Drop-for-T<u128>, impl kongest::pacer::payload::impl-Pacer::ready_at::closure-2::FnOnce, impl core::ops::impl-Drop-for-T<kongest::pacer::payload::impl-Pacer::ready_at::closure-2>>`
#[inline]
pub unsafe fn f307_map_or(mut _0: T91_Option, mut _1: u128, mut _2: T102_closure_2) -> u128 {
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: u128;
    let mut _6: *mut u8;
    let mut _7: T102_closure_2;
    let mut _8: T121_generated_f8fa5e1c5000811a;
    let mut _9: bool;
    let mut _10: bool;
    let mut _11: *mut u8;
    let mut _14: u32;
    let mut _15: ();
    {
        let mut storage = core::mem::MaybeUninit::<rt::Aligned16<u128>>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T102_closure_2>::uninit();
            _4 = (&raw mut storage).cast::<u8>();
            _9 = false;
            _10 = false;
            _3.cast::<u128>().write(_1);
            _10 = true;
            _4.cast::<T102_closure_2>().write(_2);
            _9 = true;
            _14 = rt::Enum::variant_of(&_0);
            match _14 as u32 {
                1 => {
                    _6 = rt::field::<_, *mut u8>(&_0, 1, 0);
                    _7 = _4.cast::<T102_closure_2>().read();
                    _9 = false;
                    _8 = T121_generated_f8fa5e1c5000811a { f0: _6 };
                    _5 = f462_call_once(_7, _8);
                }
                0 => {
                    _5 = _3.cast::<u128>().read();
                    _10 = false;
                }
                _ => {
                    rt::unreachable();
                }
            }
            if _9 {
                _11 = _4;
                _15 = f463_drop(_11);
            }
            _9 = false;
            if _10 {
                _11 = _3;
                _15 = f464_drop(_11);
            }
            _10 = false;
            return _5;
        }
    }
    rt::unreachable()
}

/// `core::num::unsigned::arithmetic::impl-u128::saturating_sub`
#[inline]
pub unsafe fn f308_saturating_sub(mut _0: u128, mut _1: u128) -> u128 {
    let mut _2: u128;
    let mut _3: bool;
    _3 = _0 < _1;
    if _3 {
        _2 = 0u128;
    } else {
        _2 = rt::Int::sub(_0, _1);
    }
    return _2;
}

/// `core::num::unsigned::dividing::impl-u128::div_ceil`
#[inline]
pub unsafe fn f309_div_ceil(mut _0: u128, mut _1: u128) -> u128 {
    let mut _2: u128;
    let mut _3: u128;
    let mut _4: bool;
    let mut _5: u128;
    _3 = f465_div_euclid(_0, _1);
    _5 = rt::Int::mul(_3, _1);
    _4 = _5 == _0;
    if _4 {
        _2 = _3;
    } else {
        _2 = rt::Int::add(_3, 1u128);
    }
    return _2;
}

/// `core::convert::fallible::impl-TryFrom-u128-for-u64::try_from`
#[inline]
pub unsafe fn f310_try_from(mut _0: u128) -> T103_Result {
    let mut _1: T103_Result;
    let mut _2: u64;
    let mut _3: bool;
    let mut _4: bool;
    let mut _5: u128;
    let mut _6: T104_TryFromIntError;
    _2 = _0 as u64;
    _5 = _2 as u128;
    _4 = _5 == _0;
    _3 = _4 & true;
    if _3 {
        _1 = T103_Result::v0(_2);
    } else {
        _6 = f466_overflow(_0);
        _1 = T103_Result::v1(_6);
    }
    return _1;
}

/// `core::result::impl-Result-T-E::ok<u64, core::num::TryFromIntError, impl core::ops::impl-Drop-for-T<core::num::TryFromIntError>>`
#[inline]
pub unsafe fn f311_ok(mut _0: T103_Result) -> T11_Option {
    let mut _1: *mut u8;
    let mut _2: T11_Option;
    let mut _3: u64;
    let mut _4: bool;
    let mut _5: *mut u8;
    let mut _8: u32;
    let mut _9: ();
    {
        let mut storage = core::mem::MaybeUninit::<T103_Result>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _4 = false;
        _1.cast::<T103_Result>().write(_0);
        _8 = <T103_Result as rt::Enum>::variant(_1, true);
        match _8 as u32 {
            0 => {
                _3 = _1.wrapping_add(8).cast::<u64>().read();
                _2 = T11_Option::v1(_3);
            }
            1 => {
                _4 = true;
                _2 = T11_Option::v0();
            }
            _ => {
                rt::unreachable();
            }
        }
        if _4 {
            _5 = _1.wrapping_add(1);
            _9 = f467_drop(_5);
        }
        _4 = false;
        return _2;
    }
    rt::unreachable()
}

/// `core::time::impl-Duration::from_nanos`
#[inline]
pub unsafe fn f312_from_nanos(mut _0: u64) -> T1_Duration {
    let mut _1: T1_Duration;
    let mut _2: u64;
    let mut _3: u32;
    let mut _4: u64;
    _2 = rt::Int::div(_0, 1000000000u64);
    _4 = rt::Int::rem(_0, 1000000000u64);
    _3 = rt::exact!(_4, u64, u32);
    _1 = T1_Duration { f0: _2, f1: _3 };
    return _1;
}

/// `kio::clock::impl-Instant::checked_add`
pub unsafe fn f313_checked_add(mut _0: *mut u8, mut _1: T1_Duration) -> T10_Option {
    let mut _2: *mut u8;
    let mut _3: T10_Option;
    let mut _4: u128;
    let mut _5: *mut u8;
    let mut _6: bool;
    let mut _7: u128;
    let mut _8: u64;
    let mut _9: u64;
    let mut _10: T10_Option;
    let mut _11: T4_Instant;
    let mut _12: u64;
    let mut _13: u64;
    let mut _14: u64;
    {
        let mut storage = core::mem::MaybeUninit::<T1_Duration>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<T1_Duration>().write(_1);
        _5 = _2;
        _4 = f438_as_nanos(_5);
        _9 = _0.cast::<u64>().read();
        _8 = rt::Int::sub(18446744073709551615u64, _9);
        _7 = _8 as u128;
        _6 = _4 > _7;
        if _6 {
            _10 = T10_Option::v0();
            return _10;
        }
        _13 = _0.cast::<u64>().read();
        _14 = rt::exact!(_4, u128, u64);
        _12 = rt::Int::add(_13, _14);
        _11 = T4_Instant { f0: _12 };
        _3 = T10_Option::v1(_11);
        return _3;
    }
    rt::unreachable()
}

/// `alloc::vec::impl-Vec-T-A-2::truncate<kongest::Lost, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<kongest::Lost>>`
pub unsafe fn f314_truncate(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: *mut u8;
    let mut _3: bool;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: bool;
    let mut _9: bool;
    let mut _10: bool;
    let mut _11: bool;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _14: *mut u8;
    _7 = _0;
    _2 = _7;
    _3 = f468_drops_nothing();
    _9 = _1 == 0usize;
    _8 = _3 & _9;
    if _8 {
        _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_1);
        return ();
    }
    _4 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _10 = _4 <= _1;
    if _10 {
        return ();
    }
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_1);
    if _3 {
        return ();
    }
    _5 = rt::non_null(_2.cast::<*mut u8>().read());
    _6 = _1;
    'b0: {
        'l1: loop {
            _11 = _6 != _4;
            if _11 {
                _12 = f179_slot(_5, _6);
                _14 = _12;
                _13 = f469_drop(_14);
                _6 = rt::Int::add(_6, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `alloc::vec::buffer::deallocate_in<kongest::Lost, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f315_deallocate_in(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
    let mut _3: usize;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: *mut u8;
    let mut _7: usize;
    let mut _8: ();
    _4 = _2 == 0usize;
    if _4 {
        return ();
    }
    _5 = size_of::<T78_Lost>();
    _3 = rt::Int::mul(_2, _5);
    _6 = _1;
    _7 = align_of::<T78_Lost>();
    _8 = f470_deallocate(_0, _6, _3, _7);
    return ();
}

/// `core::ops::impl-Drop-for-T::drop<alloc::alloc::Global>`
#[inline]
pub unsafe fn f316_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `core::option::Option::impl-Drop::drop<kongest::bbr3::delay::Detector, impl kongest::bbr3::delay::Detector::impl-Drop>`
#[inline]
pub unsafe fn f317_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _4: u32;
    let mut _5: ();
    _4 = <T45_Option as rt::Enum>::variant(_0, true);
    match _4 as u32 {
        0 => {
            return ();
        }
        1 => {
            _1 = _0;
            _5 = f471_drop(_1);
            return ();
        }
        _ => {
            rt::unreachable();
        }
    }
    rt::unreachable()
}

/// `core::cmp::scalars::impl-PartialOrd-for-u32::partial_cmp`
#[inline]
pub unsafe fn f318_partial_cmp(mut _0: *mut u8, mut _1: *mut u8) -> T106_Option {
    let mut _2: T106_Option;
    let mut _3: u32;
    let mut _4: u32;
    let mut _5: T126_generated_5515cc7a453fbe40;
    let mut _6: u32;
    let mut _7: u32;
    let mut _8: bool;
    let mut _9: T107_Ordering;
    let mut _10: bool;
    let mut _11: T107_Ordering;
    let mut _12: T107_Ordering;
    _6 = _0.cast::<u32>().read();
    _7 = _1.cast::<u32>().read();
    _5 = T126_generated_5515cc7a453fbe40 { f0: _6, f1: _7 };
    _3 = _5.f0;
    _4 = _5.f1;
    _8 = _3 < _4;
    if _8 {
        _9 = T107_Ordering::v0();
        _2 = T106_Option::v1(_9);
    } else {
        _10 = _4 < _3;
        if _10 {
            _11 = T107_Ordering::v2();
            _2 = T106_Option::v1(_11);
        } else {
            _12 = T107_Ordering::v1();
            _2 = T106_Option::v1(_12);
        }
    }
    return _2;
}

/// `core::ops::impl-Drop-for-T::drop<u32>`
#[inline]
pub unsafe fn f319_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `core::panicking::aborting_caller`
#[inline]
pub unsafe fn f320_aborting_caller(mut _0: T88_Location) -> T88_Location {
    let mut _1: T88_Location;
    _1 = _0;
    return _1;
}

/// `core::panicking::impl-Location::text`
pub unsafe fn f321_text(mut _0: *mut u8) -> T108_LocationText {
    let mut _1: T108_LocationText;
    let mut _2: *mut u8;
    let mut _3: usize;
    let mut _4: T127_generated_5515cc7a453fbe40;
    let mut _5: [u8; 277];
    let mut _6: [u8; 277];
    let mut _7: *mut u8;
    let mut _8: u64;
    let mut _9: *mut u8;
    let mut _10: T86_RefSlice;
    let mut _11: T86_RefSlice;
    let mut _12: [u8; 256];
    let mut _13: *mut u8;
    let mut _14: *mut u8;
    let mut _15: T129_generated_5515cc7a453fbe40;
    let mut _16: T86_RefSlice;
    let mut _17: T129_generated_5515cc7a453fbe40;
    let mut _18: usize;
    let mut _19: usize;
    let mut _20: u8;
    let mut _21: usize;
    let mut _22: T128_MutSlice;
    let mut _23: *mut u8;
    let mut _24: *mut u8;
    let mut _25: usize;
    let mut _26: T86_RefSlice;
    let mut _27: usize;
    let mut _28: T128_MutSlice;
    let mut _29: *mut u8;
    let mut _30: *mut u8;
    let mut _31: usize;
    let mut _32: u64;
    let mut _33: u64;
    let mut _34: usize;
    let mut _35: T128_MutSlice;
    let mut _36: *mut u8;
    let mut _37: *mut u8;
    let mut _38: usize;
    let mut _39: u64;
    let mut _40: u64;
    let mut _41: [u8; 277];
    let mut _42: *mut u8;
    let mut _44: usize;
    let mut _45: u32;
    let mut _48: *mut u8;
    {
        let mut storage = core::mem::MaybeUninit::<[u8; 277]>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _5 = [0u8; 277];
        _4 = T127_generated_5515cc7a453fbe40 { f0: _5, f1: 0usize };
        _6 = _4.f0;
        _2.cast::<[u8; 277]>().write(_6);
        _3 = _4.f1;
        'b0: {
            'b1: {
                _45 = <T88_Location as rt::Enum>::variant(_0, true);
                match _45 as u32 {
                    1 => {
                    }
                    _ => {
                        break 'b1;
                    }
                }
                _7 = rt::non_null(_0.wrapping_add(rt::pick(4, 0)).cast::<*mut u8>().read());
                _8 = _0.wrapping_add(8).cast::<u64>().read();
                {
                    let mut storage = core::mem::MaybeUninit::<[u8; 256]>::uninit();
                    _9 = (&raw mut storage).cast::<u8>();
                    _12 = f472_bytes_of(_7);
                    _9.cast::<[u8; 256]>().write(_12);
                    _14 = _9;
                    _13 = _14;
                    _44 = 256usize;
                    _10 = T86_RefSlice { f0: _13, f1: _44 };
                    _17 = f473_split_at(_10, 1usize);
                    _16 = _17.f1;
                    _19 = 0usize;
                    _48 = _9.wrapping_add(_19);
                    _20 = _48.read();
                    _18 = _20 as usize;
                    _15 = f473_split_at(_16, _18);
                    _11 = _15.f0;
                    _24 = _2;
                    _23 = _24;
                    _44 = 277usize;
                    _22 = T128_MutSlice { f0: _23, f1: _44 };
                    _25 = _3;
                    _44 = _11.f1;
                    _42 = _11.f0;
                    _26 = T86_RefSlice { f0: _42, f1: _44 };
                    _21 = f474_append(_22, _25, _26);
                    _3 = _21;
                    _30 = _2;
                    _29 = _30;
                    _44 = 277usize;
                    _28 = T128_MutSlice { f0: _29, f1: _44 };
                    _31 = _3;
                    _33 = rt::Int::shr(_8, 32i32 as u64);
                    _32 = rt::Int::add(_33, 1u64);
                    _27 = f475_append_number(_28, _31, _32);
                    _3 = _27;
                    _37 = _2;
                    _36 = _37;
                    _44 = 277usize;
                    _35 = T128_MutSlice { f0: _36, f1: _44 };
                    _38 = _3;
                    _40 = _8 & 4294967295u64;
                    _39 = rt::Int::add(_40, 1u64);
                    _34 = f475_append_number(_35, _38, _39);
                    _3 = _34;
                }
                break 'b0;
            }
        }
        _41 = _2.cast::<[u8; 277]>().read();
        _1 = T108_LocationText { f0: _41, f1: _3 };
    }
    return _1;
}

/// `core::panicking::impl-LocationText::as_bytes`
pub unsafe fn f322_as_bytes(mut _0: *mut u8) -> T86_RefSlice {
    let mut _1: T86_RefSlice;
    let mut _2: T86_RefSlice;
    let mut _3: T86_RefSlice;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: T86_RefSlice;
    let mut _7: bool;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: T86_RefSlice;
    let mut _11: *mut u8;
    let mut _12: T86_RefSlice;
    let mut _13: usize;
    let mut _14: T129_generated_5515cc7a453fbe40;
    let mut _15: T86_RefSlice;
    let mut _16: *mut u8;
    let mut _18: usize;
    _5 = _0.wrapping_add(rt::pick(4, 8));
    _4 = _5;
    _18 = 277usize;
    _3 = T86_RefSlice { f0: _4, f1: _18 };
    _8 = _0.cast::<usize>().read();
    _9 = f476_len(_3);
    _7 = _8 <= _9;
    if _7 {
        {
            let mut storage = core::mem::MaybeUninit::<T129_generated_5515cc7a453fbe40>::uninit();
            _11 = (&raw mut storage).cast::<u8>();
            _12 = _3;
            _13 = _0.cast::<usize>().read();
            _14 = f473_split_at(_12, _13);
            _11.cast::<T129_generated_5515cc7a453fbe40>().write(_14);
            _18 = _11.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
            _16 = rt::non_null(_11.cast::<*mut u8>().read());
            _10 = T86_RefSlice { f0: _16, f1: _18 };
        }
        _18 = _10.f1;
        _16 = _10.f0;
        _6 = T86_RefSlice { f0: _16, f1: _18 };
    } else {
        _18 = _3.f1;
        _16 = _3.f0;
        _15 = T86_RefSlice { f0: _16, f1: _18 };
        _18 = _15.f1;
        _16 = _15.f0;
        _6 = T86_RefSlice { f0: _16, f1: _18 };
    }
    _18 = _6.f1;
    _16 = _6.f0;
    _2 = T86_RefSlice { f0: _16, f1: _18 };
    _18 = _2.f1;
    _16 = _2.f0;
    _1 = T86_RefSlice { f0: _16, f1: _18 };
    return _1;
}

/// `core::panicking::abort_at`
#[inline(never)]
pub unsafe fn f323_abort_at(mut _0: T87_RefStr, mut _1: T86_RefSlice) -> T89_generated_7f443bcd057b90f4 {
    let mut _2: T89_generated_7f443bcd057b90f4;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: T86_RefSlice;
    let mut _6: [u8; 1024];
    let mut _7: T128_MutSlice;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: T86_RefSlice;
    let mut _11: T86_RefSlice;
    let mut _12: T87_RefStr;
    let mut _13: *mut u8;
    let mut _14: T86_RefSlice;
    let mut _15: bool;
    let mut _16: usize;
    let mut _17: usize;
    let mut _18: T128_MutSlice;
    let mut _19: *mut u8;
    let mut _20: *mut u8;
    let mut _21: usize;
    let mut _22: T86_RefSlice;
    let mut _23: T86_RefSlice;
    let mut _24: T87_RefStr;
    let mut _25: *mut u8;
    let mut _26: T86_RefSlice;
    let mut _27: usize;
    let mut _28: T128_MutSlice;
    let mut _29: *mut u8;
    let mut _30: *mut u8;
    let mut _31: usize;
    let mut _32: T86_RefSlice;
    let mut _33: T86_RefSlice;
    let mut _34: T87_RefStr;
    let mut _35: *mut u8;
    let mut _36: T86_RefSlice;
    let mut _37: usize;
    let mut _38: T128_MutSlice;
    let mut _39: *mut u8;
    let mut _40: *mut u8;
    let mut _41: usize;
    let mut _42: T86_RefSlice;
    let mut _43: usize;
    let mut _44: T128_MutSlice;
    let mut _45: *mut u8;
    let mut _46: *mut u8;
    let mut _47: usize;
    let mut _48: T86_RefSlice;
    let mut _49: T86_RefSlice;
    let mut _50: T87_RefStr;
    let mut _51: *mut u8;
    let mut _52: T86_RefSlice;
    let mut _53: usize;
    let mut _54: T128_MutSlice;
    let mut _55: *mut u8;
    let mut _56: *mut u8;
    let mut _57: usize;
    let mut _58: T86_RefSlice;
    let mut _59: T86_RefSlice;
    let mut _60: usize;
    let mut _61: T128_MutSlice;
    let mut _62: *mut u8;
    let mut _63: *mut u8;
    let mut _64: usize;
    let mut _65: T86_RefSlice;
    let mut _66: T86_RefSlice;
    let mut _67: T87_RefStr;
    let mut _68: *mut u8;
    let mut _69: T86_RefSlice;
    let mut _70: *mut u8;
    let mut _71: *mut u8;
    let mut _72: bool;
    let mut _73: bool;
    let mut _74: usize;
    let mut _75: usize;
    let mut _76: T86_RefSlice;
    let mut _77: *mut u8;
    let mut _78: T89_generated_7f443bcd057b90f4;
    let mut _79: T129_generated_5515cc7a453fbe40;
    let mut _80: *mut u8;
    let mut _82: usize;
    {
        let mut storage = core::mem::MaybeUninit::<[u8; 1024]>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        _6 = [0u8; 1024];
        _3.cast::<[u8; 1024]>().write(_6);
        _9 = _3;
        _8 = _9;
        _82 = 1024usize;
        _7 = T128_MutSlice { f0: _8, f1: _82 };
        _13 = S18_string_0.get();
        _82 = 8usize;
        _14 = T86_RefSlice { f0: _13, f1: _82 };
        _12 = T87_RefStr { f0: _14 };
        _11 = f477_as_bytes(_12);
        _82 = _11.f1;
        _80 = _11.f0;
        _10 = T86_RefSlice { f0: _80, f1: _82 };
        _4 = f474_append(_7, 0usize, _10);
        _16 = f476_len(_1);
        _15 = _16 == 0usize;
        if _15 {
            _20 = _3;
            _19 = _20;
            _82 = 1024usize;
            _18 = T128_MutSlice { f0: _19, f1: _82 };
            _21 = _4;
            _25 = S19_string_1.get();
            _82 = 2usize;
            _26 = T86_RefSlice { f0: _25, f1: _82 };
            _24 = T87_RefStr { f0: _26 };
            _23 = f477_as_bytes(_24);
            _82 = _23.f1;
            _80 = _23.f0;
            _22 = T86_RefSlice { f0: _80, f1: _82 };
            _17 = f474_append(_18, _21, _22);
            _4 = _17;
        } else {
            _30 = _3;
            _29 = _30;
            _82 = 1024usize;
            _28 = T128_MutSlice { f0: _29, f1: _82 };
            _31 = _4;
            _35 = S20_string_2.get();
            _82 = 4usize;
            _36 = T86_RefSlice { f0: _35, f1: _82 };
            _34 = T87_RefStr { f0: _36 };
            _33 = f477_as_bytes(_34);
            _82 = _33.f1;
            _80 = _33.f0;
            _32 = T86_RefSlice { f0: _80, f1: _82 };
            _27 = f474_append(_28, _31, _32);
            _4 = _27;
            _40 = _3;
            _39 = _40;
            _82 = 1024usize;
            _38 = T128_MutSlice { f0: _39, f1: _82 };
            _41 = _4;
            _82 = _1.f1;
            _80 = _1.f0;
            _42 = T86_RefSlice { f0: _80, f1: _82 };
            _37 = f474_append(_38, _41, _42);
            _4 = _37;
            _46 = _3;
            _45 = _46;
            _82 = 1024usize;
            _44 = T128_MutSlice { f0: _45, f1: _82 };
            _47 = _4;
            _51 = S21_string_3.get();
            _82 = 2usize;
            _52 = T86_RefSlice { f0: _51, f1: _82 };
            _50 = T87_RefStr { f0: _52 };
            _49 = f477_as_bytes(_50);
            _82 = _49.f1;
            _80 = _49.f0;
            _48 = T86_RefSlice { f0: _80, f1: _82 };
            _43 = f474_append(_44, _47, _48);
            _4 = _43;
        }
        _56 = _3;
        _55 = _56;
        _82 = 1024usize;
        _54 = T128_MutSlice { f0: _55, f1: _82 };
        _57 = _4;
        _59 = f477_as_bytes(_0);
        _82 = _59.f1;
        _80 = _59.f0;
        _58 = T86_RefSlice { f0: _80, f1: _82 };
        _53 = f474_append(_54, _57, _58);
        _4 = _53;
        _63 = _3;
        _62 = _63;
        _82 = 1024usize;
        _61 = T128_MutSlice { f0: _62, f1: _82 };
        _64 = _4;
        _68 = S22_string_4.get();
        _82 = 1usize;
        _69 = T86_RefSlice { f0: _68, f1: _82 };
        _67 = T87_RefStr { f0: _69 };
        _66 = f477_as_bytes(_67);
        _82 = _66.f1;
        _80 = _66.f0;
        _65 = T86_RefSlice { f0: _80, f1: _82 };
        _60 = f474_append(_61, _64, _65);
        _4 = _60;
        _71 = _3;
        _70 = _71;
        _82 = 1024usize;
        _5 = T86_RefSlice { f0: _70, f1: _82 };
        'b0: {
            'b1: {
                _72 = 0usize < _4;
                if _72 {
                } else {
                    break 'b1;
                }
                _74 = _4;
                _75 = f476_len(_5);
                _73 = _74 <= _75;
                if _73 {
                } else {
                    break 'b1;
                }
                {
                    let mut storage = core::mem::MaybeUninit::<T129_generated_5515cc7a453fbe40>::uninit();
                    _77 = (&raw mut storage).cast::<u8>();
                    _79 = f473_split_at(_5, _4);
                    _77.cast::<T129_generated_5515cc7a453fbe40>().write(_79);
                    _82 = _77.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
                    _80 = rt::non_null(_77.cast::<*mut u8>().read());
                    _76 = T86_RefSlice { f0: _80, f1: _82 };
                    _78 = f478_report(_76);
                }
                rt::unreachable();
            }
        }
        _2 = f479_abort();
    }
    return _2;
}

/// `core::mem::drop<kio::clock::Instant, impl core::ops::impl-Drop-for-T<kio::clock::Instant>>`
#[inline]
pub unsafe fn f324_drop(mut _0: T4_Instant) -> () {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _6: ();
    {
        let mut storage = core::mem::MaybeUninit::<T4_Instant>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<T4_Instant>().write(_0);
        _2 = _1;
        _6 = f480_drop(_2);
        return ();
    }
    rt::unreachable()
}

/// `core::option::Option::impl-Drop::drop<kio::clock::Instant, impl core::ops::impl-Drop-for-T<kio::clock::Instant>>`
#[inline]
pub unsafe fn f325_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _4: u32;
    let mut _5: ();
    _4 = <T10_Option as rt::Enum>::variant(_0, true);
    match _4 as u32 {
        0 => {
            return ();
        }
        1 => {
            _1 = _0.wrapping_add(8);
            _5 = f480_drop(_1);
            return ();
        }
        _ => {
            rt::unreachable();
        }
    }
    rt::unreachable()
}

/// `core::cmp::min<u64, impl core::cmp::scalars::impl-Ord-for-u64, impl core::ops::impl-Drop-for-T<u64>>`
pub unsafe fn f326_min(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: u64;
    let mut _5: bool;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: T106_Option;
    let mut _10: bool;
    let mut _11: bool;
    let mut _12: *mut u8;
    let mut _15: u32;
    let mut _16: ();
    {
        let mut storage = core::mem::MaybeUninit::<u64>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<u64>::uninit();
            _3 = (&raw mut storage).cast::<u8>();
            _10 = false;
            _11 = false;
            _2.cast::<u64>().write(_0);
            _11 = true;
            _3.cast::<u64>().write(_1);
            _10 = true;
            {
                let mut storage = core::mem::MaybeUninit::<T106_Option>::uninit();
                _6 = (&raw mut storage).cast::<u8>();
                _7 = _3;
                _8 = _2;
                _9 = f454_partial_cmp(_7, _8);
                _6.cast::<T106_Option>().write(_9);
                'b0: {
                    'b1: {
                        _15 = <T106_Option as rt::Enum>::variant(_6, true);
                        match _15 as u32 {
                            1 => {
                            }
                            _ => {
                                break 'b1;
                            }
                        }
                        _15 = <T107_Ordering as rt::Enum>::variant(_6, true);
                        match _15 as u32 {
                            0 => {
                            }
                            _ => {
                                break 'b1;
                            }
                        }
                        _5 = true;
                        break 'b0;
                    }
                    'b2: {
                        _5 = false;
                        break 'b0;
                    }
                }
            }
            if _5 {
                _4 = _3.cast::<u64>().read();
                _10 = false;
            } else {
                _4 = _2.cast::<u64>().read();
                _11 = false;
            }
            if _10 {
                _12 = _3;
                _16 = f455_drop(_12);
            }
            _10 = false;
            if _11 {
                _12 = _2;
                _16 = f455_drop(_12);
            }
            _11 = false;
            return _4;
        }
    }
    rt::unreachable()
}

/// `core::slice::iter::impl-RefSlice-a-T::iter<kongest::Acked>`
pub unsafe fn f327_iter(mut _0: T75_RefSlice) -> T90_Iter {
    let mut _1: T90_Iter;
    let mut _2: T75_RefSlice;
    let mut _3: *mut u8;
    let mut _5: usize;
    _5 = _0.f1;
    _3 = _0.f0;
    _2 = T75_RefSlice { f0: _3, f1: _5 };
    _1 = T90_Iter { f0: _2, f1: 0usize };
    return _1;
}

/// `core::slice::impl-RefSlice-a-T-3::len<kongest::Acked>`
#[inline]
pub unsafe fn f328_len(mut _0: T75_RefSlice) -> usize {
    let mut _1: usize;
    _1 = _0.f1;
    return _1;
}

/// `core::slice::iter::impl-RefSlice-a-T::iter<kongest::Lost>`
pub unsafe fn f329_iter(mut _0: T77_RefSlice) -> T92_Iter {
    let mut _1: T92_Iter;
    let mut _2: T77_RefSlice;
    let mut _3: *mut u8;
    let mut _5: usize;
    _5 = _0.f1;
    _3 = _0.f0;
    _2 = T77_RefSlice { f0: _3, f1: _5 };
    _1 = T92_Iter { f0: _2, f1: 0usize };
    return _1;
}

/// `facade::at::closure-1::FnOnce::call_once`
pub unsafe fn f330_call_once(mut _0: T93_closure_1, mut _1: T109_generated_f8fa5e1c5000811a) -> u64 {
    let mut _2: T4_Instant;
    let mut _3: u64;
    _2 = _1.f0;
    _3 = f74_to_nanos(_2);
    return _3;
}

/// `core::ops::impl-Drop-for-T::drop<facade::at::closure-1>`
#[inline]
pub unsafe fn f331_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `alloc::vec::buffer::least_capacity`
#[inline]
pub unsafe fn f332_least_capacity(mut _0: usize) -> usize {
    let mut _1: usize;
    let mut _2: bool;
    let mut _3: bool;
    _2 = _0 == 1usize;
    if _2 {
        _1 = 8usize;
    } else {
        _3 = _0 <= 1024usize;
        if _3 {
            _1 = 4usize;
        } else {
            _1 = 1usize;
        }
    }
    return _1;
}

/// `core::cmp::impl-usize::max`
#[inline]
pub unsafe fn f333_max(mut _0: usize, mut _1: usize) -> usize {
    let mut _2: usize;
    _2 = Ord::max(_0, _1);
    return _2;
}

/// `alloc::vec::buffer::resize_or_abort<alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline(never)]
pub unsafe fn f334_resize_or_abort(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize, mut _4: usize, mut _5: usize) -> *mut u8 {
    let mut _6: *mut u8;
    let mut _7: T130_Result;
    let mut _8: *mut u8;
    let mut _9: T89_generated_7f443bcd057b90f4;
    let mut _13: u32;
    _7 = f481_resize(_0, _1, _2, _3, _4, _5);
    _13 = rt::Enum::variant_of(&_7);
    match _13 as u32 {
        0 => {
            _8 = rt::field::<_, *mut u8>(&_7, 0, rt::pick(4, 8));
            _6 = _8;
        }
        1 => {
            _9 = f482_out_of_memory();
            rt::unreachable();
        }
        _ => {
            rt::unreachable();
        }
    }
    return _6;
}

/// `alloc::alloc::allocate_one<std::sync::arc::ArcInner<kongest::bbr3::Config>>`
pub unsafe fn f335_allocate_one() -> *mut u8 {
    let mut _0: *mut u8;
    let mut _1: *mut u8;
    let mut _2: usize;
    let mut _3: usize;
    _2 = size_of::<T110_ArcInner>();
    _3 = align_of::<T110_ArcInner>();
    _1 = f483_allocate_bytes(_2, _3);
    _0 = _1;
    return _0;
}

/// `rand_pcg::seed_word`
pub unsafe fn f336_seed_word(mut _0: u64) -> T111_generated_5515cc7a453fbe40 {
    let mut _1: T111_generated_5515cc7a453fbe40;
    let mut _2: u64;
    let mut _3: u64;
    let mut _4: u32;
    _3 = f484_wrapping_mul(_0, 6364136223846793005u64);
    _2 = f338_wrapping_add(_3, 11634580027462260723u64);
    _4 = f485_permuted(_2);
    _1 = T111_generated_5515cc7a453fbe40 { f0: _2, f1: _4 };
    return _1;
}

/// `rand_pcg::joined`
pub unsafe fn f337_joined(mut _0: u32, mut _1: u32) -> u64 {
    let mut _2: u64;
    let mut _3: u64;
    let mut _4: u64;
    let mut _5: u64;
    _3 = _0 as u64;
    _5 = _1 as u64;
    _4 = rt::Int::shl(_5, 32i32 as u64);
    _2 = _3 | _4;
    return _2;
}

/// `core::num::unsigned::arithmetic::impl-u64::wrapping_add`
#[inline]
pub unsafe fn f338_wrapping_add(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64;
    _2 = _0.wrapping_add(_1);
    return _2;
}

/// `rand_pcg::impl-Pcg32::step`
pub unsafe fn f339_step(mut _0: *mut u8) -> () {
    let mut _1: u64;
    let mut _2: u64;
    let mut _3: u64;
    let mut _4: u64;
    _3 = _0.cast::<u64>().read();
    _2 = f484_wrapping_mul(_3, 6364136223846793005u64);
    _4 = _0.wrapping_add(8).cast::<u64>().read();
    _1 = f338_wrapping_add(_2, _4);
    _0.cast::<u64>().write(_1);
    return ();
}

/// `core::cmp::max<u16, impl core::cmp::scalars::impl-Ord-for-u16, impl core::ops::impl-Drop-for-T<u16>>`
pub unsafe fn f340_max(mut _0: u16, mut _1: u16) -> u16 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: u16;
    let mut _5: bool;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: T106_Option;
    let mut _10: bool;
    let mut _11: bool;
    let mut _12: *mut u8;
    let mut _15: u32;
    let mut _16: ();
    {
        let mut storage = core::mem::MaybeUninit::<u16>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<u16>::uninit();
            _3 = (&raw mut storage).cast::<u8>();
            _10 = false;
            _11 = false;
            _2.cast::<u16>().write(_0);
            _11 = true;
            _3.cast::<u16>().write(_1);
            _10 = true;
            {
                let mut storage = core::mem::MaybeUninit::<T106_Option>::uninit();
                _6 = (&raw mut storage).cast::<u8>();
                _7 = _3;
                _8 = _2;
                _9 = f486_partial_cmp(_7, _8);
                _6.cast::<T106_Option>().write(_9);
                'b0: {
                    'b1: {
                        _15 = <T106_Option as rt::Enum>::variant(_6, true);
                        match _15 as u32 {
                            1 => {
                            }
                            _ => {
                                break 'b1;
                            }
                        }
                        _15 = <T107_Ordering as rt::Enum>::variant(_6, true);
                        match _15 as u32 {
                            0 => {
                            }
                            _ => {
                                break 'b1;
                            }
                        }
                        _5 = true;
                        break 'b0;
                    }
                    'b2: {
                        _5 = false;
                        break 'b0;
                    }
                }
            }
            if _5 {
                _4 = _2.cast::<u16>().read();
                _11 = false;
            } else {
                _4 = _3.cast::<u16>().read();
                _10 = false;
            }
            if _10 {
                _12 = _3;
                _16 = f487_drop(_12);
            }
            _10 = false;
            if _11 {
                _12 = _2;
                _16 = f487_drop(_12);
            }
            _11 = false;
            return _4;
        }
    }
    rt::unreachable()
}

/// `core::num::maybe_nan::impl-FloatCast-MaybeNan-f64-for-u64::cast`
#[inline]
pub unsafe fn f341_cast(mut _0: u64) -> f64 {
    let mut _1: f64;
    _1 = _0 as f64;
    return _1;
}

/// `core::num::impl-MaybeNan-f64::to_bits`
#[inline]
pub unsafe fn f342_to_bits(mut _0: f64) -> u64 {
    let mut _1: u64;
    let mut _2: f64;
    _2 = _0;
    _1 = _2.to_bits();
    return _1;
}

/// `core::num::impl-f64::from_bits`
#[inline]
pub unsafe fn f343_from_bits(mut _0: u64) -> f64 {
    let mut _1: f64;
    _1 = f64::from_bits(_0);
    return _1;
}

/// `kongest::bbr3::STARTUP_PACING_GAIN::constant-value`
pub static S7_constant_value: rt::Static<T27_Gain> = rt::Static::new(unsafe { T27_Gain { f0: f64::from_bits(0x40062f1a9fbe76c9) } });

/// `kongest::pacer::optimal_capacity`
pub unsafe fn f344_optimal_capacity(mut _0: T1_Duration, mut _1: u64, mut _2: u16) -> u64 {
    let mut _3: *mut u8;
    let mut _4: u64;
    let mut _5: u128;
    let mut _6: u64;
    let mut _7: u128;
    let mut _8: *mut u8;
    let mut _9: u128;
    let mut _10: u128;
    let mut _11: u128;
    {
        let mut storage = core::mem::MaybeUninit::<T1_Duration>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        _3.cast::<T1_Duration>().write(_0);
        _8 = _3;
        _7 = f438_as_nanos(_8);
        _5 = f488_max(_7, 1u128);
        _11 = _1 as u128;
        _10 = rt::Int::mul(_11, 1000000000u128);
        _9 = rt::Int::div(_10, _5);
        _6 = f489_saturate(_9);
        _4 = f490_rate_capacity(_6, _2);
        return _4;
    }
    rt::unreachable()
}

/// `kongest::bbr3::DEFAULT_PACING_GAIN::constant-value`
pub static S8_constant_value: rt::Static<T27_Gain> = rt::Static::new(unsafe { T27_Gain { f0: f64::from_bits(0x3ff0000000000000) } });

/// `kongest::bbr3::PROBE_BW_DOWN_PACING_GAIN::constant-value`
pub static S9_constant_value: rt::Static<T27_Gain> = rt::Static::new(unsafe { T27_Gain { f0: f64::from_bits(0x3feccccccccccccd) } });

/// `kongest::bbr3::PROBE_BW_UP_PACING_GAIN::constant-value`
pub static S10_constant_value: rt::Static<T27_Gain> = rt::Static::new(unsafe { T27_Gain { f0: f64::from_bits(0x3ff4000000000000) } });

/// `kongest::bbr3::DRAIN_PACING_GAIN::constant-value`
pub static S11_constant_value: rt::Static<T27_Gain> = rt::Static::new(unsafe { T27_Gain { f0: f64::from_bits(0x3fe0000000000000) } });

/// `kongest::bbr3::PACING_MARGIN_PERCENT::constant-value`
pub static S12_constant_value: rt::Static<T27_Gain> = rt::Static::new(unsafe { T27_Gain { f0: f64::from_bits(0x3ff0000000000000) } });

/// `kongest::bbr3::DEFAULT_CWND_GAIN::constant-value`
pub static S13_constant_value: rt::Static<T27_Gain> = rt::Static::new(unsafe { T27_Gain { f0: f64::from_bits(0x4000000000000000) } });

/// `kongest::bbr3::PROBE_BW_UP_CWND_GAIN::constant-value`
pub static S14_constant_value: rt::Static<T27_Gain> = rt::Static::new(unsafe { T27_Gain { f0: f64::from_bits(0x4002000000000000) } });

/// `core::array::traits::impl-Default-for-T-2::default<kongest::float::Bandwidth, impl kongest::float::impl-Default-for-Bandwidth>`
pub unsafe fn f345_default() -> [T32_Bandwidth; 2] {
    let mut _0: [T32_Bandwidth; 2];
    _0 = f491_defaults();
    return _0;
}

/// `kongest::bbr3::max_filter::MaxSample::impl-Default::default`
#[inline]
pub unsafe fn f346_default() -> T36_MaxSample {
    let mut _0: T36_MaxSample;
    let mut _1: u64;
    let mut _2: T11_Option;
    _1 = f159_default();
    _2 = f492_default();
    _0 = T36_MaxSample { f0: _1, f1: _2 };
    return _0;
}

/// `kongest::bbr3::MIN_RTT_FILTER_LEN::constant-value`
pub static S15_constant_value: rt::Static<T1_Duration> = rt::Static::new(unsafe { T1_Duration { f0: 10u64, f1: 0u32 } });

/// `kongest::bbr3::PROBE_RTT_CWND_GAIN::constant-value`
pub static S16_constant_value: rt::Static<T27_Gain> = rt::Static::new(unsafe { T27_Gain { f0: f64::from_bits(0x3fe0000000000000) } });

/// `core::option::impl-Default-for-Option-T::default<kongest::Acked>`
#[inline]
pub unsafe fn f347_default() -> T41_Option {
    let mut _0: T41_Option;
    _0 = T41_Option::v0();
    return _0;
}

/// `kongest::bbr3::delay::impl-Drift::ZERO`
#[inline]
pub unsafe fn f348_ZERO() -> T51_Drift {
    let mut _0: T51_Drift;
    _0 = T51_Drift { f0: f64::from_bits(0x0) };
    return _0;
}

/// `std::collections::vec_deque::impl-VecDeque-T::with_capacity<kongest::bbr3::delay::Point>`
pub unsafe fn f349_with_capacity(mut _0: usize) -> T52_VecDeque {
    let mut _1: T52_VecDeque;
    let mut _2: T53_Slots;
    _2 = f493_with_capacity(_0);
    _1 = T52_VecDeque { f0: _2, f1: 0usize, f2: 0usize };
    return _1;
}

/// `alloc::vec::impl-Vec-T::new<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>`
#[inline]
pub unsafe fn f350_new() -> T56_Vec {
    let mut _0: T56_Vec;
    let mut _1: usize;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T57_Header;
    let mut _6: T15_Global;
    _1 = f494_dangling_address();
    _4 = core::ptr::without_provenance_mut::<u8>(0usize);
    _3 = _4.with_addr(_1);
    _2 = _3;
    _5 = T57_Header { f0: _2, f1: 0usize, f2: 0usize };
    _6 = T15_Global {  };
    _0 = T56_Vec { f0: _5, f1: _6 };
    return _0;
}

/// `kongest::bbr3::StepDownPhase::impl-Default::default`
#[inline]
pub unsafe fn f351_default() -> T60_StepDownPhase {
    let mut _0: T60_StepDownPhase;
    _0 = T60_StepDownPhase::v0();
    return _0;
}

/// `kongest::bbr3::impl-Default-for-StepDownRound::default`
pub unsafe fn f352_default() -> T61_StepDownRound {
    let mut _0: T61_StepDownRound;
    let mut _1: T37_Option;
    let mut _2: T32_Bandwidth;
    let mut _3: T62_Option;
    _1 = T37_Option::v0();
    _2 = f195_ZERO();
    _3 = T62_Option::v0();
    _0 = T61_StepDownRound { f0: _1, f1: _2, f2: false, f3: true, f4: false, f5: _3 };
    return _0;
}

/// `kongest::bbr3::Config::impl-Drop::drop`
#[inline]
pub unsafe fn f353_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `std::sync::arc::counts::impl-Observer-T::release<kongest::bbr3::Config>`
#[inline(never)]
pub unsafe fn f354_release(mut _0: T112_Observer) -> () {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _3: ();
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: *mut u8;
    let mut _7: ();
    let mut _8: bool;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _11: usize;
    let mut _12: ();
    _1 = _0.f0;
    _3 = ();
    _2 = _1;
    _6 = _2.wrapping_add(rt::pick(4, 8));
    _5 = core::sync::atomic::AtomicUsize::from_ptr(_6.cast()).load(core::sync::atomic::Ordering::SeqCst);
    _4 = _5 == 1usize;
    if _4 {
        _7 = f495_deallocate_one(_1);
        return ();
    }
    _10 = _2.wrapping_add(rt::pick(4, 8));
    _11 = !0usize;
    _9 = core::sync::atomic::AtomicUsize::from_ptr(_10.cast()).fetch_add(_11, core::sync::atomic::Ordering::SeqCst);
    _8 = _9 == 1usize;
    if _8 {
        _12 = f495_deallocate_one(_1);
    }
    return ();
}

/// `core::option::Option::impl-Clone::clone<kongest::pacer::WindowInputs, impl kongest::pacer::WindowInputs::impl-Clone>`
#[inline]
pub unsafe fn f355_clone(mut _0: *mut u8) -> T22_Option {
    let mut _1: T22_Option;
    let mut _2: *mut u8;
    let mut _3: T23_WindowInputs;
    let mut _4: T22_Option;
    let mut _8: u32;
    _8 = <T22_Option as rt::Enum>::variant(_0, true);
    match _8 as u32 {
        0 => {
            _1 = T22_Option::v0();
            return _1;
        }
        1 => {
            _2 = _0.wrapping_add(8);
            _3 = f496_clone(_2);
            _4 = T22_Option::v1(_3);
            return _4;
        }
        _ => {
            rt::unreachable();
        }
    }
    rt::unreachable()
}

/// `kongest::pacer::Refill::impl-Clone::clone`
#[inline]
pub unsafe fn f356_clone(mut _0: *mut u8) -> T24_Refill {
    let mut _1: T24_Refill;
    _1 = _0.cast::<T24_Refill>().read();
    return _1;
}

/// `core::clone::impl-Clone-for-T::clone<[kongest::float::Bandwidth; 2]>`
#[inline]
pub unsafe fn f357_clone(mut _0: *mut u8) -> [T32_Bandwidth; 2] {
    let mut _1: [T32_Bandwidth; 2];
    _1 = _0.cast::<[T32_Bandwidth; 2]>().read();
    return _1;
}

/// `kongest::rate::Sample::impl-Clone::clone`
#[inline]
pub unsafe fn f358_clone(mut _0: *mut u8) -> T39_Sample {
    let mut _1: T39_Sample;
    _1 = _0.cast::<T39_Sample>().read();
    return _1;
}

/// `kongest::bbr3::LossMarks::impl-Clone::clone`
#[inline]
pub unsafe fn f359_clone(mut _0: *mut u8) -> T44_LossMarks {
    let mut _1: T44_LossMarks;
    _1 = _0.cast::<T44_LossMarks>().read();
    return _1;
}

/// `kongest::bbr3::delay::Detector::impl-Clone::clone`
#[inline]
pub unsafe fn f360_clone(mut _0: *mut u8) -> T46_Detector {
    let mut _1: *mut u8;
    let mut _2: T47_Option;
    let mut _3: *mut u8;
    let mut _4: T47_Option;
    let mut _5: *mut u8;
    let mut _6: u32;
    let mut _7: *mut u8;
    let mut _8: u32;
    let mut _9: *mut u8;
    let mut _10: T49_Option;
    let mut _11: *mut u8;
    let mut _12: T51_Drift;
    let mut _13: *mut u8;
    let mut _14: T51_Drift;
    let mut _15: *mut u8;
    let mut _16: T52_VecDeque;
    let mut _17: *mut u8;
    let mut _18: f64;
    let mut _19: *mut u8;
    let mut _20: T54_Option;
    let mut _21: *mut u8;
    let mut _22: u32;
    let mut _23: *mut u8;
    let mut _24: f64;
    let mut _25: *mut u8;
    let mut _26: T49_Option;
    let mut _27: *mut u8;
    let mut _28: T55_Usage;
    let mut _29: *mut u8;
    let mut _30: bool;
    let mut _31: *mut u8;
    let mut _32: T56_Vec;
    let mut _33: T46_Detector;
    _1 = _0;
    _2 = f497_clone(_1);
    _3 = _0.wrapping_add(64);
    _4 = f497_clone(_3);
    _5 = _0.wrapping_add(rt::pick(240, 264));
    _6 = f223_clone(_5);
    _7 = _0.wrapping_add(rt::pick(244, 268));
    _8 = f223_clone(_7);
    _9 = _0.wrapping_add(128);
    _10 = f498_clone(_9);
    _11 = _0.wrapping_add(rt::pick(208, 232));
    _12 = f499_clone(_11);
    _13 = _0.wrapping_add(rt::pick(216, 240));
    _14 = f499_clone(_13);
    _15 = _0.wrapping_add(144);
    _16 = f500_clone(_15);
    _17 = _0.wrapping_add(rt::pick(224, 248));
    _18 = f209_clone(_17);
    _19 = _0.wrapping_add(rt::pick(160, 176));
    _20 = f501_clone(_19);
    _21 = _0.wrapping_add(rt::pick(248, 272));
    _22 = f223_clone(_21);
    _23 = _0.wrapping_add(rt::pick(232, 256));
    _24 = f209_clone(_23);
    _25 = _0.wrapping_add(rt::pick(176, 192));
    _26 = f498_clone(_25);
    _27 = _0.wrapping_add(rt::pick(252, 276));
    _28 = f502_clone(_27);
    _29 = _0.wrapping_add(rt::pick(253, 277));
    _30 = f208_clone(_29);
    _31 = _0.wrapping_add(rt::pick(192, 208));
    _32 = f503_clone(_31);
    _33 = T46_Detector { f0: _2, f1: _4, f2: _6, f3: _8, f4: _10, f5: _12, f6: _14, f7: _16, f8: _18, f9: _20, f10: _22, f11: _24, f12: _26, f13: _28, f14: _30, f15: _32 };
    return _33;
}

/// `kongest::bbr3::RttStepDown::impl-Clone::clone`
#[inline]
pub unsafe fn f361_clone(mut _0: *mut u8) -> T59_RttStepDown {
    let mut _1: T59_RttStepDown;
    _1 = _0.cast::<T59_RttStepDown>().read();
    return _1;
}

/// `kongest::float::impl-Gain::ONE`
#[inline]
pub unsafe fn f362_ONE() -> T27_Gain {
    let mut _0: T27_Gain;
    _0 = T27_Gain { f0: f64::from_bits(0x3ff0000000000000) };
    return _0;
}

/// `kongest::bbr3::impl-Bbr3::set_pacing_rate_with_gain`
pub unsafe fn f363_set_pacing_rate_with_gain(mut _0: *mut u8, mut _1: T27_Gain) -> () {
    let mut _2: f64;
    let mut _3: bool;
    let mut _4: bool;
    let mut _5: bool;
    let mut _6: bool;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: T1_Duration;
    let mut _11: *mut u8;
    let mut _12: ();
    let mut _13: f64;
    let mut _14: f64;
    let mut _15: f64;
    let mut _16: f64;
    let mut _17: f64;
    let mut _18: f64;
    let mut _19: T32_Bandwidth;
    let mut _20: T27_Gain;
    let mut _21: bool;
    let mut _22: bool;
    let mut _23: bool;
    let mut _24: bool;
    let mut _25: T32_Bandwidth;
    let mut _26: f64;
    'b0: {
        'b1: {
            _5 = _0.wrapping_add(rt::pick(1570, 1594)).cast::<bool>().read();
            _3 = !_5;
            if _3 {
            } else {
                break 'b1;
            }
            {
                let mut storage = core::mem::MaybeUninit::<T1_Duration>::uninit();
                _9 = (&raw mut storage).cast::<u8>();
                _7 = _0.wrapping_add(rt::pick(1000, 1024));
                _10 = f197_from_secs(18446744073709551615u64);
                _9.cast::<T1_Duration>().write(_10);
                _8 = _9;
                _6 = f403_eq(_7, _8);
                _4 = !_6;
            }
            if _4 {
            } else {
                break 'b1;
            }
            _11 = _0;
            _12 = f504_init_pacing_rate_from_rtt(_11);
            break 'b0;
        }
    }
    _15 = f186_get(_1);
    _19 = _0.wrapping_add(rt::pick(1288, 1312)).cast::<T32_Bandwidth>().read();
    _16 = f277_get(_19);
    _14 = _15 * _16;
    _20 = _0.wrapping_add(rt::pick(1200, 1224)).cast::<T27_Gain>().read();
    _18 = f186_get(_20);
    _17 = f64::from_bits(0x4059000000000000) - _18;
    _13 = _14 * _17;
    _2 = _13 / f64::from_bits(0x4059000000000000);
    'b2: {
        'b3: {
            'b4: {
                'b5: {
                    _21 = _0.wrapping_add(rt::pick(1569, 1593)).cast::<bool>().read();
                    if _21 {
                    } else {
                        break 'b5;
                    }
                    _25 = _0.wrapping_add(rt::pick(1288, 1312)).cast::<T32_Bandwidth>().read();
                    _24 = f275_is_zero(_25);
                    _22 = !_24;
                    if _22 {
                    } else {
                        break 'b5;
                    }
                    break 'b4;
                }
                _26 = _0.wrapping_add(rt::pick(1136, 1160)).cast::<f64>().read();
                _23 = _2 > _26;
                if _23 {
                } else {
                    break 'b3;
                }
            }
            _0.wrapping_add(rt::pick(1136, 1160)).cast::<f64>().write(_2);
            break 'b2;
        }
    }
    return ();
}

/// `kongest::bbr3::impl-Bbr3::check_probe_rtt_done`
pub unsafe fn f364_check_probe_rtt_done(mut _0: *mut u8, mut _1: T4_Instant) -> () {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: bool;
    let mut _5: T4_Instant;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: T106_Option;
    let mut _10: *mut u8;
    let mut _11: ();
    let mut _12: T4_Instant;
    let mut _13: *mut u8;
    let mut _14: ();
    let mut _15: *mut u8;
    let mut _16: ();
    let mut _17: T4_Instant;
    let mut _21: u32;
    {
        let mut storage = core::mem::MaybeUninit::<T4_Instant>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<T4_Instant>().write(_1);
        'b0: {
            'b1: {
                {
                    let mut storage = core::mem::MaybeUninit::<T4_Instant>::uninit();
                    _3 = (&raw mut storage).cast::<u8>();
                    _21 = <T10_Option as rt::Enum>::variant(_0.wrapping_add(624), true);
                    match _21 as u32 {
                        1 => {
                        }
                        _ => {
                            break 'b1;
                        }
                    }
                    _5 = _0.wrapping_add(632).cast::<T4_Instant>().read();
                    _3.cast::<T4_Instant>().write(_5);
                    {
                        let mut storage = core::mem::MaybeUninit::<T106_Option>::uninit();
                        _6 = (&raw mut storage).cast::<u8>();
                        _7 = _2;
                        _8 = _3;
                        _9 = f451_partial_cmp(_7, _8);
                        _6.cast::<T106_Option>().write(_9);
                        'b2: {
                            'b3: {
                                _21 = <T106_Option as rt::Enum>::variant(_6, true);
                                match _21 as u32 {
                                    1 => {
                                    }
                                    _ => {
                                        break 'b3;
                                    }
                                }
                                _21 = <T107_Ordering as rt::Enum>::variant(_6, true);
                                match _21 as u32 {
                                    2 => {
                                    }
                                    _ => {
                                        break 'b3;
                                    }
                                }
                                _4 = true;
                                break 'b2;
                            }
                            'b4: {
                                _4 = false;
                                break 'b2;
                            }
                        }
                    }
                    if _4 {
                    } else {
                        break 'b1;
                    }
                    _10 = _0;
                    _12 = _2.cast::<T4_Instant>().read();
                    _11 = f505_set_min_rtt_stamp(_10, _12);
                    _13 = _0;
                    _14 = f256_restore_cwnd(_13);
                    _15 = _0;
                    _17 = _2.cast::<T4_Instant>().read();
                    _16 = f506_exit_probe_rtt(_15, _17);
                }
                break 'b0;
            }
        }
        return ();
    }
    rt::unreachable()
}

/// `kongest::pacer::bucket::spend`
pub unsafe fn f365_spend(mut _0: u64, mut _1: u64, mut _2: u64, mut _3: u16) -> T113_generated_5515cc7a453fbe40 {
    let mut _4: T113_generated_5515cc7a453fbe40;
    let mut _5: u64;
    let mut _6: u64;
    let mut _7: u64;
    let mut _8: u64;
    let mut _9: u64;
    let mut _10: u64;
    let mut _11: u64;
    _5 = _3 as u64;
    _6 = f436_min(_5, _1);
    _7 = rt::Int::sub(_1, _6);
    _10 = rt::Int::add(_2, _5);
    _9 = rt::Int::sub(_10, _6);
    _11 = f174_max(_0, _5);
    _8 = f436_min(_9, _11);
    _4 = T113_generated_5515cc7a453fbe40 { f0: _7, f1: _8 };
    return _4;
}

/// `core::cmp::max<kio::clock::Instant, impl kio::clock::Instant::impl-Ord, impl core::ops::impl-Drop-for-T<kio::clock::Instant>>`
pub unsafe fn f366_max(mut _0: T4_Instant, mut _1: T4_Instant) -> T4_Instant {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: T4_Instant;
    let mut _5: bool;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: T106_Option;
    let mut _10: bool;
    let mut _11: bool;
    let mut _12: *mut u8;
    let mut _15: u32;
    let mut _16: ();
    {
        let mut storage = core::mem::MaybeUninit::<T4_Instant>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T4_Instant>::uninit();
            _3 = (&raw mut storage).cast::<u8>();
            _10 = false;
            _11 = false;
            _2.cast::<T4_Instant>().write(_0);
            _11 = true;
            _3.cast::<T4_Instant>().write(_1);
            _10 = true;
            {
                let mut storage = core::mem::MaybeUninit::<T106_Option>::uninit();
                _6 = (&raw mut storage).cast::<u8>();
                _7 = _3;
                _8 = _2;
                _9 = f451_partial_cmp(_7, _8);
                _6.cast::<T106_Option>().write(_9);
                'b0: {
                    'b1: {
                        _15 = <T106_Option as rt::Enum>::variant(_6, true);
                        match _15 as u32 {
                            1 => {
                            }
                            _ => {
                                break 'b1;
                            }
                        }
                        _15 = <T107_Ordering as rt::Enum>::variant(_6, true);
                        match _15 as u32 {
                            0 => {
                            }
                            _ => {
                                break 'b1;
                            }
                        }
                        _5 = true;
                        break 'b0;
                    }
                    'b2: {
                        _5 = false;
                        break 'b0;
                    }
                }
            }
            if _5 {
                _4 = _2.cast::<T4_Instant>().read();
                _11 = false;
            } else {
                _4 = _3.cast::<T4_Instant>().read();
                _10 = false;
            }
            if _10 {
                _12 = _3;
                _16 = f480_drop(_12);
            }
            _10 = false;
            if _11 {
                _12 = _2;
                _16 = f480_drop(_12);
            }
            _11 = false;
            return _4;
        }
    }
    rt::unreachable()
}

/// `alloc::vec::impl-Vec-T-A::push<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f367_push(mut _0: *mut u8, mut _1: T114_generated_5515cc7a453fbe40) -> () {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: bool;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: *mut u8;
    let mut _14: ();
    let mut _15: usize;
    _3 = _0;
    _2 = _3;
    _4 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _6 = _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
    _5 = _4 == _6;
    if _5 {
        _8 = size_of::<T114_generated_5515cc7a453fbe40>();
        _7 = f177_doubled(_4, _8);
        _10 = _0.wrapping_add(rt::pick(12, 24));
        _11 = rt::non_null(_2.cast::<*mut u8>().read());
        _9 = f507_grow_to(_10, _11, _4, _7);
        _2.cast::<*mut u8>().write(_9);
        _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().write(_7);
    }
    _13 = rt::non_null(_2.cast::<*mut u8>().read());
    _12 = f508_slot(_13, _4);
    _12.cast::<T114_generated_5515cc7a453fbe40>().write(_1);
    _14 = ();
    _15 = rt::Int::add(_4, 1usize);
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_15);
    return ();
}

/// `core::mem::replace<kongest::bbr3::Newly>`
#[inline]
pub unsafe fn f368_replace(mut _0: *mut u8, mut _1: T40_Newly) -> T40_Newly {
    let mut _2: T40_Newly;
    let mut _3: *mut u8;
    let mut _4: T40_Newly;
    let mut _5: *mut u8;
    let mut _6: ();
    _3 = _0;
    _5 = _3;
    _4 = _5.cast::<T40_Newly>().read();
    _3.cast::<T40_Newly>().write(_1);
    _6 = ();
    _2 = _4;
    return _2;
}

/// `core::mem::take<alloc::vec::Vec<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>, impl alloc::vec::impl-Default-for-Vec-T<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>>`
pub unsafe fn f369_take(mut _0: *mut u8) -> T56_Vec {
    let mut _1: T56_Vec;
    let mut _3: *mut u8;
    let mut _4: T56_Vec;
    _4 = f509_default();
    _3 = _0;
    _1 = f510_replace(_3, _4);
    return _1;
}

/// `alloc::vec::impl-DerefSliceMut-for-Vec-T-A::deref_mut<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f370_deref_mut(mut _0: *mut u8) -> T118_MutSlice {
    let mut _1: T118_MutSlice;
    let mut _2: T118_MutSlice;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T118_MutSlice;
    let mut _6: T118_MutSlice;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _12: usize;
    _4 = _0;
    _3 = _4;
    _8 = rt::non_null(_3.cast::<*mut u8>().read());
    _7 = _8;
    _9 = _3.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _6 = f511_from_raw_parts_mut(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T118_MutSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T118_MutSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T118_MutSlice { f0: _10, f1: _12 };
    return _1;
}

/// `std::slice::sort::Sort::sort_by_key<core::slice::MutSlice<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>, impl std::slice::sort::impl-Sort-a-for-a-mut-T<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>, core::time::Duration, kongest::bbr3::delay::impl-Detector::on_ack::closure-1, impl core::time::Duration::impl-Ord, impl core::ops::impl-Drop-for-T<core::time::Duration>, impl kongest::bbr3::delay::impl-Detector::on_ack::closure-1::FnMut, impl core::ops::impl-Drop-for-T<kongest::bbr3::delay::impl-Detector::on_ack::closure-1>>`
pub unsafe fn f371_sort_by_key(mut _0: T118_MutSlice, mut _1: T115_closure_1) -> () {
    let mut _2: *mut u8;
    let mut _3: T134_Seen;
    let mut _4: T118_MutSlice;
    let mut _5: *mut u8;
    let mut _7: T118_MutSlice;
    let mut _8: T133_ByKey;
    let mut _9: T115_closure_1;
    let mut _10: T134_Seen;
    let mut _11: T132_PhantomData;
    let mut _12: ();
    let mut _13: *mut u8;
    let mut _15: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T118_MutSlice>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _4 = f512_into_items(_0);
        _2.cast::<T118_MutSlice>().write(_4);
        _5 = _2;
        _3 = f513_of(_5);
        _9 = _1;
        _10 = _3;
        _11 = T132_PhantomData {  };
        _8 = T133_ByKey { f0: _9, f1: _10, f2: _11 };
        _15 = _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
        _13 = rt::non_null(_2.cast::<*mut u8>().read());
        _7 = T118_MutSlice { f0: _13, f1: _15 };
        _12 = f514_sort_with_buffer(_7, _8);
    }
    return ();
}

/// `alloc::vec::impl-IntoIterator-for-a-Vec-T::into_iter<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>`
#[inline]
pub unsafe fn f372_into_iter(mut _0: *mut u8) -> T116_Iter {
    let mut _1: T116_Iter;
    let mut _2: T117_RefSlice;
    _2 = f515_deref(_0);
    _1 = f516_iter(_2);
    return _1;
}

/// `core::slice::iter::impl-Iterator-for-Iter-a-T::next<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>`
pub unsafe fn f373_next(mut _0: *mut u8) -> T91_Option {
    let mut _1: T91_Option;
    let mut _2: T117_RefSlice;
    let mut _3: usize;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: T91_Option;
    let mut _7: usize;
    let mut _8: *mut u8;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _12: usize;
    let mut _16: *mut u8;
    _2 = _0.cast::<T117_RefSlice>().read();
    _3 = _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _5 = _2.f1;
    _4 = _3 >= _5;
    if _4 {
        _6 = T91_Option::v0();
        return _6;
    }
    _7 = rt::Int::add(_3, 1usize);
    _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_7);
    _9 = _3;
    _12 = _2.f1;
    _10 = _2.f0;
    _12 = rt::Int::sub(_12, _9);
    _12 = rt::Int::sub(_12, 1usize);
    _16 = _10.cast::<T114_generated_5515cc7a453fbe40>().wrapping_add(_9).cast::<u8>();
    _8 = _16;
    _1 = T91_Option::v1(_8);
    return _1;
}

/// `kongest::bbr3::delay::impl-Detector::on_packet`
pub unsafe fn f374_on_packet(mut _0: *mut u8, mut _1: T4_Instant, mut _2: T1_Duration, mut _3: T4_Instant) -> () {
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: T48_Group;
    let mut _7: T47_Option;
    let mut _8: T48_Group;
    let mut _9: T4_Instant;
    let mut _10: bool;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: *mut u8;
    let mut _14: T106_Option;
    let mut _15: bool;
    let mut _16: *mut u8;
    let mut _17: *mut u8;
    let mut _18: T4_Instant;
    let mut _19: *mut u8;
    let mut _20: *mut u8;
    let mut _22: *mut u8;
    let mut _23: *mut u8;
    let mut _24: *mut u8;
    let mut _25: T50_Millis;
    let mut _26: T50_Millis;
    let mut _27: T48_Group;
    let mut _28: T136_Option;
    let mut _30: *mut u8;
    let mut _31: T50_Millis;
    let mut _32: T50_Millis;
    let mut _33: T50_Millis;
    let mut _34: ();
    let mut _35: T1_Duration;
    let mut _36: bool;
    let mut _37: *mut u8;
    let mut _38: T47_Option;
    let mut _39: T48_Group;
    let mut _40: T4_Instant;
    let mut _41: T47_Option;
    let mut _42: T48_Group;
    let mut _43: T48_Group;
    let mut _44: T4_Instant;
    let mut _45: T4_Instant;
    let mut _46: T4_Instant;
    let mut _47: T4_Instant;
    let mut _48: T1_Duration;
    let mut _49: T4_Instant;
    let mut _50: T47_Option;
    let mut _51: T48_Group;
    let mut _55: u32;
    {
        let mut storage = core::mem::MaybeUninit::<T4_Instant>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _4.cast::<T4_Instant>().write(_1);
        {
            let mut storage = core::mem::MaybeUninit::<T48_Group>::uninit();
            _5 = (&raw mut storage).cast::<u8>();
            'b0: {
                'b1: {
                    _55 = <T47_Option as rt::Enum>::variant(_0, true);
                    match _55 as u32 {
                        1 => {
                        }
                        _ => {
                            break 'b1;
                        }
                    }
                    _6 = _0.wrapping_add(8).cast::<T48_Group>().read();
                    _5.cast::<T48_Group>().write(_6);
                    break 'b0;
                }
                _9 = _4.cast::<T4_Instant>().read();
                _8 = f517_new(_9, _2, _3);
                _7 = T47_Option::v1(_8);
                _0.cast::<T47_Option>().write(_7);
                return ();
            }
            {
                let mut storage = core::mem::MaybeUninit::<T106_Option>::uninit();
                _11 = (&raw mut storage).cast::<u8>();
                _12 = _4;
                _13 = _5;
                _14 = f451_partial_cmp(_12, _13);
                _11.cast::<T106_Option>().write(_14);
                'b2: {
                    'b3: {
                        _55 = <T106_Option as rt::Enum>::variant(_11, true);
                        match _55 as u32 {
                            1 => {
                            }
                            _ => {
                                break 'b3;
                            }
                        }
                        _55 = <T107_Ordering as rt::Enum>::variant(_11, true);
                        match _55 as u32 {
                            0 => {
                            }
                            _ => {
                                break 'b3;
                            }
                        }
                        _10 = true;
                        break 'b2;
                    }
                    'b4: {
                        _10 = false;
                        break 'b2;
                    }
                }
            }
            if _10 {
                return ();
            }
            _16 = _0;
            _17 = _5;
            _18 = _4.cast::<T4_Instant>().read();
            _15 = f518_new_group(_16, _17, _18, _2);
            if _15 {
                'b5: {
                    'b6: {
                        {
                            let mut storage = core::mem::MaybeUninit::<T48_Group>::uninit();
                            _19 = (&raw mut storage).cast::<u8>();
                            {
                                let mut storage = core::mem::MaybeUninit::<T136_Option>::uninit();
                                _20 = (&raw mut storage).cast::<u8>();
                                _55 = <T47_Option as rt::Enum>::variant(_0.wrapping_add(64), true);
                                match _55 as u32 {
                                    1 => {
                                    }
                                    _ => {
                                        break 'b6;
                                    }
                                }
                                _27 = _0.wrapping_add(72).cast::<T48_Group>().read();
                                _19.cast::<T48_Group>().write(_27);
                                _23 = _19;
                                _24 = _5;
                                _22 = _0;
                                _28 = f519_deltas(_22, _23, _24);
                                _20.cast::<T136_Option>().write(_28);
                                _55 = <T136_Option as rt::Enum>::variant(_20, true);
                                match _55 as u32 {
                                    1 => {
                                    }
                                    _ => {
                                        break 'b6;
                                    }
                                }
                                _25 = _20.wrapping_add(8).cast::<T50_Millis>().read();
                                _26 = _20.wrapping_add(16).cast::<T50_Millis>().read();
                                _31 = _25;
                                _32 = _26;
                                _35 = _5.wrapping_add(32).cast::<T1_Duration>().read();
                                _33 = f520_at(_35);
                                _30 = _0;
                                _34 = f521_update_trend(_30, _31, _32, _33);
                            }
                        }
                        break 'b5;
                    }
                }
                _37 = _0;
                _36 = f522_is_none(_37);
                if _36 {
                    _40 = _4.cast::<T4_Instant>().read();
                    _39 = f517_new(_40, _2, _3);
                    _38 = T47_Option::v1(_39);
                    _0.cast::<T47_Option>().write(_38);
                    return ();
                }
                _42 = _5.cast::<T48_Group>().read();
                _41 = T47_Option::v1(_42);
                _0.wrapping_add(64).cast::<T47_Option>().write(_41);
                _44 = _4.cast::<T4_Instant>().read();
                _43 = f517_new(_44, _2, _3);
                _5.cast::<T48_Group>().write(_43);
            } else {
                _46 = _5.wrapping_add(8).cast::<T4_Instant>().read();
                _47 = _4.cast::<T4_Instant>().read();
                _45 = f232_max(_46, _47);
                _5.wrapping_add(8).cast::<T4_Instant>().write(_45);
            }
            _48 = _2;
            _5.wrapping_add(32).cast::<T1_Duration>().write(_48);
            _49 = _3;
            _5.wrapping_add(48).cast::<T4_Instant>().write(_49);
            _51 = _5.cast::<T48_Group>().read();
            _50 = T47_Option::v1(_51);
            _0.cast::<T47_Option>().write(_50);
        }
        return ();
    }
    rt::unreachable()
}

/// `core::slice::iter::Iter::impl-Drop::drop<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>`
#[inline]
pub unsafe fn f375_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `alloc::vec::editing::impl-Vec-T-A::clear<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>>`
#[inline]
pub unsafe fn f376_clear(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: ();
    _1 = _0;
    _2 = f523_truncate(_1, 0usize);
    return ();
}

/// `alloc::vec::impl-Drop-for-Vec-T-A::drop<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, alloc::alloc::Global, impl core::ops::impl-Drop-for-T<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<alloc::alloc::Global>>`
pub unsafe fn f377_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: T57_Header;
    let mut _3: *mut u8;
    let mut _4: ();
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: T15_Global;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: ();
    let mut _11: usize;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _14: T15_Global;
    let mut _15: *mut u8;
    let mut _19: ();
    _1 = _0;
    _3 = _1;
    _4 = f523_truncate(_3, 0usize);
    _2 = _1.cast::<T57_Header>().read();
    {
        let mut storage = core::mem::MaybeUninit::<T15_Global>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _6 = _1.wrapping_add(rt::pick(12, 24));
        _7 = _6.cast::<T15_Global>().read();
        _5.cast::<T15_Global>().write(_7);
        _8 = _5;
        _9 = _2.f0;
        _11 = _2.f1;
        _10 = f524_deallocate_in(_8, _9, _11);
        _12 = _1.wrapping_add(rt::pick(12, 24));
        _14 = _5.cast::<T15_Global>().read();
        _12.cast::<T15_Global>().write(_14);
        _13 = ();
    }
    _15 = _0.wrapping_add(rt::pick(12, 24));
    _19 = f316_drop(_15);
    return ();
}

/// `kongest::bbr3::impl-Bbr3::finish_ack::closure-1::FnOnce::call_once`
pub unsafe fn f378_call_once(mut _0: T95_closure_1, mut _1: T119_generated_f8fa5e1c5000811a) -> T39_Sample {
    let mut _2: *mut u8;
    let mut _3: T39_Sample;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: T4_Instant;
    let mut _7: T42_Acked;
    let mut _8: T1_Duration;
    let mut _9: *mut u8;
    {
        let mut storage = core::mem::MaybeUninit::<T42_Acked>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _7 = _1.f0;
        _2.cast::<T42_Acked>().write(_7);
        _9 = _0.f0;
        _4 = _9;
        _5 = _2;
        _9 = _0.f1;
        _6 = _9.cast::<T4_Instant>().read();
        _9 = _0.f2;
        _8 = _9.cast::<T1_Duration>().read();
        _3 = f525_from_ack(_4, _5, _6, _8);
        return _3;
    }
    rt::unreachable()
}

/// `core::ops::impl-Drop-for-T::drop<kongest::bbr3::impl-Bbr3::finish_ack::closure-1<non_null, non_null, non_null>>`
#[inline]
pub unsafe fn f379_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `core::mem::replace<core::option::Option<kongest::bbr3::LossMarks>>`
#[inline]
pub unsafe fn f380_replace(mut _0: *mut u8, mut _1: T43_Option) -> T43_Option {
    let mut _2: T43_Option;
    let mut _3: *mut u8;
    let mut _4: T43_Option;
    let mut _5: *mut u8;
    let mut _6: ();
    _3 = _0;
    _5 = _3;
    _4 = _5.cast::<T43_Option>().read();
    _3.cast::<T43_Option>().write(_1);
    _6 = ();
    _2 = _4;
    return _2;
}

/// `kongest::bbr3::impl-Bbr3::update_latest_delivery_signals`
pub unsafe fn f381_update_latest_delivery_signals(mut _0: *mut u8) -> () {
    let mut _1: T39_Sample;
    let mut _2: T32_Bandwidth;
    let mut _3: T32_Bandwidth;
    let mut _4: T32_Bandwidth;
    let mut _5: u64;
    let mut _6: u64;
    let mut _7: u64;
    let mut _8: bool;
    let mut _9: u64;
    let mut _10: u64;
    let mut _11: u64;
    let mut _15: u32;
    _0.wrapping_add(rt::pick(1586, 1610)).cast::<bool>().write(false);
    'b0: {
        'b1: {
            _15 = <T38_Option as rt::Enum>::variant(_0.wrapping_add(328), true);
            match _15 as u32 {
                1 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _1 = _0.wrapping_add(328).cast::<T39_Sample>().read();
            _3 = _0.wrapping_add(rt::pick(1360, 1384)).cast::<T32_Bandwidth>().read();
            _4 = _1.f0;
            _2 = f399_max(_3, _4);
            _0.wrapping_add(rt::pick(1360, 1384)).cast::<T32_Bandwidth>().write(_2);
            _6 = _0.wrapping_add(rt::pick(1368, 1392)).cast::<u64>().read();
            _7 = _1.f2;
            _5 = f262_max(_6, _7);
            _0.wrapping_add(rt::pick(1368, 1392)).cast::<u64>().write(_5);
            _9 = _1.f3;
            _10 = _0.wrapping_add(rt::pick(1488, 1512)).cast::<u64>().read();
            _8 = _9 >= _10;
            if _8 {
                _11 = _0.wrapping_add(rt::pick(1112, 1136)).cast::<u64>().read();
                _0.wrapping_add(rt::pick(1488, 1512)).cast::<u64>().write(_11);
                _0.wrapping_add(rt::pick(1586, 1610)).cast::<bool>().write(true);
            }
            break 'b0;
        }
    }
    return ();
}

/// `kongest::bbr3::impl-Bbr3::update_congestion_signals`
pub unsafe fn f382_update_congestion_signals(mut _0: *mut u8, mut _1: u64, mut _2: bool, mut _3: T4_Instant) -> () {
    let mut _4: *mut u8;
    let mut _5: ();
    let mut _6: bool;
    let mut _7: bool;
    let mut _8: *mut u8;
    let mut _9: ();
    _4 = _0;
    _5 = f526_update_max_bw(_4, _1, _2, _3);
    _7 = _0.wrapping_add(rt::pick(1586, 1610)).cast::<bool>().read();
    _6 = !_7;
    if _6 {
        return ();
    }
    _8 = _0;
    _9 = f527_adapt_lower_bounds_from_congestion(_8);
    _0.wrapping_add(rt::pick(1581, 1605)).cast::<bool>().write(false);
    _0.wrapping_add(rt::pick(1582, 1606)).cast::<bool>().write(false);
    return ();
}

/// `kongest::bbr3::impl-Bbr3::update_ack_aggregation`
pub unsafe fn f383_update_ack_aggregation(mut _0: *mut u8, mut _1: u64, mut _2: T4_Instant) -> () {
    let mut _3: *mut u8;
    let mut _4: T1_Duration;
    let mut _5: T32_Bandwidth;
    let mut _6: u64;
    let mut _7: u64;
    let mut _8: T4_Instant;
    let mut _9: T1_Duration;
    let mut _10: *mut u8;
    let mut _11: T1_Duration;
    let mut _12: bool;
    let mut _13: T33_Cap;
    let mut _14: T32_Bandwidth;
    let mut _15: T33_Cap;
    let mut _16: f64;
    let mut _17: bool;
    let mut _18: u64;
    let mut _19: T10_Option;
    let mut _20: T4_Instant;
    let mut _21: u64;
    let mut _22: u64;
    let mut _23: u64;
    let mut _24: u64;
    let mut _25: u64;
    let mut _26: u64;
    let mut _27: bool;
    let mut _29: *mut u8;
    let mut _30: u64;
    let mut _31: u64;
    let mut _32: ();
    let mut _33: u64;
    let mut _34: *mut u8;
    let mut _35: bool;
    let mut _36: u64;
    let mut _37: u64;
    let mut _38: u64;
    let mut _42: u32;
    {
        let mut storage = core::mem::MaybeUninit::<T4_Instant>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        _3.cast::<T4_Instant>().write(_2);
        'b0: {
            'b1: {
                _42 = <T10_Option as rt::Enum>::variant(_0.wrapping_add(168), true);
                match _42 as u32 {
                    1 => {
                    }
                    _ => {
                        break 'b1;
                    }
                }
                _8 = _0.wrapping_add(176).cast::<T4_Instant>().read();
                _10 = _3;
                _9 = f285_saturating_duration_since(_10, _8);
                _4 = _9;
                break 'b0;
            }
            _11 = f197_from_secs(0u64);
            _4 = _11;
        }
        _13 = _0.wrapping_add(rt::pick(1544, 1568)).cast::<T33_Cap>().read();
        _12 = f528_is_some(_13);
        if _12 {
            _14 = _0.wrapping_add(rt::pick(1264, 1288)).cast::<T32_Bandwidth>().read();
            _15 = _0.wrapping_add(rt::pick(1272, 1296)).cast::<T33_Cap>().read();
            _5 = f274_min(_14, _15);
        } else {
            _5 = _0.wrapping_add(rt::pick(1288, 1312)).cast::<T32_Bandwidth>().read();
        }
        _16 = f445_during(_5, _4);
        _6 = f270_to_u64(_16);
        _18 = _0.wrapping_add(rt::pick(1424, 1448)).cast::<u64>().read();
        _17 = _18 <= _6;
        if _17 {
            _0.wrapping_add(rt::pick(1424, 1448)).cast::<u64>().write(0u64);
            _20 = _3.cast::<T4_Instant>().read();
            _19 = T10_Option::v1(_20);
            _0.wrapping_add(168).cast::<T10_Option>().write(_19);
            _6 = 0u64;
        }
        _22 = _0.wrapping_add(rt::pick(1424, 1448)).cast::<u64>().read();
        _21 = f168_saturating_add(_22, _1);
        _0.wrapping_add(rt::pick(1424, 1448)).cast::<u64>().write(_21);
        _23 = _0.wrapping_add(rt::pick(1424, 1448)).cast::<u64>().read();
        _7 = f227_saturating_sub(_23, _6);
        _25 = _7;
        _26 = _0.wrapping_add(rt::pick(1128, 1152)).cast::<u64>().read();
        _24 = f165_min(_25, _26);
        _7 = _24;
        _27 = _0.wrapping_add(rt::pick(1569, 1593)).cast::<bool>().read();
        if _27 {
            _30 = _0.wrapping_add(rt::pick(1240, 1264)).cast::<u64>().read();
            _31 = _7;
            _29 = _0.wrapping_add(184);
            _32 = f529_update_max(_29, _30, _31);
            _34 = _0.wrapping_add(184);
            _33 = f530_get_max(_34);
            _0.wrapping_add(rt::pick(1304, 1328)).cast::<u64>().write(_33);
        } else {
            _35 = _0.wrapping_add(rt::pick(1567, 1591)).cast::<bool>().read();
            if _35 {
                _36 = _7;
                _0.wrapping_add(rt::pick(1304, 1328)).cast::<u64>().write(_36);
            } else {
                _38 = _0.wrapping_add(rt::pick(1304, 1328)).cast::<u64>().read();
                _37 = f262_max(_38, _7);
                _0.wrapping_add(rt::pick(1304, 1328)).cast::<u64>().write(_37);
            }
        }
        return ();
    }
    rt::unreachable()
}

/// `kongest::bbr3::impl-Bbr3::check_full_bw_reached`
pub unsafe fn f384_check_full_bw_reached(mut _0: *mut u8) -> () {
    let mut _1: bool;
    let mut _2: T39_Sample;
    let mut _3: bool;
    let mut _4: bool;
    let mut _5: u64;
    let mut _6: u64;
    let mut _7: bool;
    let mut _8: bool;
    let mut _9: f64;
    let mut _10: f64;
    let mut _11: f64;
    let mut _12: T32_Bandwidth;
    let mut _13: T32_Bandwidth;
    let mut _14: *mut u8;
    let mut _15: ();
    let mut _16: T32_Bandwidth;
    let mut _17: bool;
    let mut _18: bool;
    let mut _19: u64;
    let mut _20: u64;
    let mut _21: bool;
    let mut _22: u64;
    let mut _23: bool;
    let mut _27: u32;
    _1 = _0.wrapping_add(rt::pick(1571, 1595)).cast::<bool>().read();
    if _1 {
        return ();
    }
    'b0: {
        'b1: {
            _27 = <T38_Option as rt::Enum>::variant(_0.wrapping_add(328), true);
            match _27 as u32 {
                1 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _2 = _0.wrapping_add(328).cast::<T39_Sample>().read();
            _3 = _2.f1;
            if _3 {
                _4 = _0.wrapping_add(rt::pick(1567, 1591)).cast::<bool>().read();
                if _4 {
                    _6 = _0.wrapping_add(rt::pick(1448, 1472)).cast::<u64>().read();
                    _5 = f168_saturating_add(_6, 1u64);
                    _0.wrapping_add(rt::pick(1448, 1472)).cast::<u64>().write(_5);
                }
                return ();
            }
            _7 = _0.wrapping_add(rt::pick(1567, 1591)).cast::<bool>().read();
            if _7 {
                _0.wrapping_add(rt::pick(1448, 1472)).cast::<u64>().write(0u64);
            }
            _12 = _2.f0;
            _9 = f277_get(_12);
            _13 = _0.wrapping_add(rt::pick(1432, 1456)).cast::<T32_Bandwidth>().read();
            _11 = f277_get(_13);
            _10 = _11 * f64::from_bits(0x3ff4000000000000);
            _8 = _9 >= _10;
            if _8 {
                _14 = _0;
                _15 = f259_reset_full_bw(_14);
                _16 = _2.f0;
                _0.wrapping_add(rt::pick(1432, 1456)).cast::<T32_Bandwidth>().write(_16);
                return ();
            }
            break 'b0;
        }
    }
    _18 = _0.wrapping_add(rt::pick(1567, 1591)).cast::<bool>().read();
    _17 = !_18;
    if _17 {
        return ();
    }
    _20 = _0.wrapping_add(rt::pick(1440, 1464)).cast::<u64>().read();
    _19 = f168_saturating_add(_20, 1u64);
    _0.wrapping_add(rt::pick(1440, 1464)).cast::<u64>().write(_19);
    _22 = _0.wrapping_add(rt::pick(1440, 1464)).cast::<u64>().read();
    _21 = _22 >= 3u64;
    _0.wrapping_add(rt::pick(1571, 1595)).cast::<bool>().write(_21);
    _23 = _0.wrapping_add(rt::pick(1571, 1595)).cast::<bool>().read();
    if _23 {
        _0.wrapping_add(rt::pick(1569, 1593)).cast::<bool>().write(true);
    }
    return ();
}

/// `kongest::bbr3::impl-Bbr3::check_startup_done`
pub unsafe fn f385_check_startup_done(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: ();
    let mut _3: bool;
    let mut _4: bool;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: ();
    _1 = _0;
    _2 = f531_check_startup_high_loss(_1);
    'b0: {
        'b1: {
            _5 = _0.wrapping_add(rt::pick(1564, 1588));
            _7 = S23_promoted_0.get();
            _6 = _7;
            _3 = f260_eq(_5, _6);
            if _3 {
            } else {
                break 'b1;
            }
            _4 = _0.wrapping_add(rt::pick(1569, 1593)).cast::<bool>().read();
            if _4 {
            } else {
                break 'b1;
            }
            _8 = _0;
            _9 = f420_enter_drain(_8);
            break 'b0;
        }
    }
    return ();
}

/// `kongest::bbr3::impl-Bbr3::check_drain_done`
pub unsafe fn f386_check_drain_done(mut _0: *mut u8, mut _1: T4_Instant) -> () {
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: bool;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: u64;
    let mut _9: u64;
    let mut _11: *mut u8;
    let mut _12: T32_Bandwidth;
    let mut _13: T27_Gain;
    let mut _14: u64;
    let mut _15: u64;
    let mut _16: u64;
    let mut _17: *mut u8;
    let mut _18: ();
    'b0: {
        'b1: {
            _5 = _0.wrapping_add(rt::pick(1564, 1588));
            _7 = S24_promoted_0.get();
            _6 = _7;
            _2 = f260_eq(_5, _6);
            if _2 {
            } else {
                break 'b1;
            }
            'b2: {
                'b3: {
                    _8 = _0.wrapping_add(rt::pick(1120, 1144)).cast::<u64>().read();
                    _12 = _0.wrapping_add(rt::pick(1288, 1312)).cast::<T32_Bandwidth>().read();
                    _13 = f362_ONE();
                    _11 = _0;
                    _9 = f419_get_inflight(_11, _12, _13);
                    _3 = _8 <= _9;
                    if _3 {
                    } else {
                        break 'b3;
                    }
                    break 'b2;
                }
                _14 = _0.wrapping_add(rt::pick(1240, 1264)).cast::<u64>().read();
                _16 = _0.wrapping_add(rt::pick(1528, 1552)).cast::<u64>().read();
                _15 = f168_saturating_add(_16, 3u64);
                _4 = _14 > _15;
                if _4 {
                } else {
                    break 'b1;
                }
            }
            _17 = _0;
            _18 = f532_enter_probe_bw(_17, _1);
            break 'b0;
        }
    }
    return ();
}

/// `kongest::bbr3::impl-Bbr3::update_probe_bw_cycle_phase`
pub unsafe fn f387_update_probe_bw_cycle_phase(mut _0: *mut u8, mut _1: u64, mut _2: T4_Instant) -> () {
    let mut _3: *mut u8;
    let mut _4: bool;
    let mut _5: bool;
    let mut _6: bool;
    let mut _7: *mut u8;
    let mut _8: T29_BbrState;
    let mut _9: bool;
    let mut _10: *mut u8;
    let mut _11: bool;
    let mut _12: *mut u8;
    let mut _13: *mut u8;
    let mut _14: ();
    let mut _17: bool;
    let mut _18: *mut u8;
    let mut _21: bool;
    let mut _22: *mut u8;
    let mut _23: ();
    let mut _26: bool;
    let mut _27: *mut u8;
    let mut _28: *mut u8;
    let mut _29: ();
    let mut _30: *mut u8;
    let mut _31: ();
    let mut _35: u32;
    {
        let mut storage = core::mem::MaybeUninit::<T29_BbrState>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        _5 = _0.wrapping_add(rt::pick(1569, 1593)).cast::<bool>().read();
        _4 = !_5;
        if _4 {
            return ();
        }
        _7 = _0;
        _6 = f533_adapt_long_term_model(_7, _1, _2);
        if _6 {
            return ();
        }
        _8 = _0.wrapping_add(rt::pick(1564, 1588)).cast::<T29_BbrState>().read();
        _3.cast::<T29_BbrState>().write(_8);
        'b0: {
            _35 = <T29_BbrState as rt::Enum>::variant(_3, true);
            match _35 as u32 {
                2 => {
                    _35 = <T30_ProbeBwSubstate as rt::Enum>::variant(_3, true);
                    match _35 as u32 {
                        0 => {
                            'b1: {
                                _10 = _0;
                                _9 = f534_maybe_enter_probe_bw_refill(_10, _2);
                                if _9 {
                                    return ();
                                }
                                _12 = _0;
                                _11 = f535_maybe_update_budget_and_time_to_cruise(_12);
                                if _11 {
                                    _13 = _0;
                                    _14 = f536_start_probe_bw_cruise(_13);
                                }
                                break 'b0;
                            }
                        }
                        1 => {
                            'b2: {
                                _18 = _0;
                                _17 = f534_maybe_enter_probe_bw_refill(_18, _2);
                                if _17 {
                                } else {
                                    break 'b2;
                                }
                                break 'b0;
                            }
                        }
                        _ => {
                        }
                    }
                }
                _ => {
                }
            }
            _35 = <T29_BbrState as rt::Enum>::variant(_3, true);
            match _35 as u32 {
                2 => {
                    _35 = <T30_ProbeBwSubstate as rt::Enum>::variant(_3, true);
                    match _35 as u32 {
                        2 => {
                            'b3: {
                                _21 = _0.wrapping_add(rt::pick(1567, 1591)).cast::<bool>().read();
                                if _21 {
                                } else {
                                    break 'b3;
                                }
                                _0.wrapping_add(rt::pick(1576, 1600)).cast::<bool>().write(true);
                                _22 = _0;
                                _23 = f537_start_probe_bw_up(_22);
                                break 'b0;
                            }
                        }
                        3 => {
                            'b4: {
                                _27 = _0;
                                _26 = f538_maybe_go_down(_27, _1);
                                if _26 {
                                } else {
                                    break 'b4;
                                }
                                _0.wrapping_add(rt::pick(1577, 1601)).cast::<bool>().write(false);
                                _28 = _0;
                                _29 = f401_start_probe_bw_down(_28, _2);
                                break 'b0;
                            }
                        }
                        _ => {
                        }
                    }
                }
                _ => {
                }
            }
            'b5: {
                _35 = <T29_BbrState as rt::Enum>::variant(_3, true);
                match _35 as u32 {
                    2 => {
                    }
                    _ => {
                        break 'b5;
                    }
                }
                _35 = <T30_ProbeBwSubstate as rt::Enum>::variant(_3, true);
                match _35 as u32 {
                    3 => {
                    }
                    _ => {
                        break 'b5;
                    }
                }
                _30 = _0;
                _31 = f539_maybe_fill_probe_bw_up(_30, _2);
                break 'b0;
            }
            'b6: {
                break 'b0;
            }
        }
    }
    return ();
}

/// `kongest::bbr3::impl-Bbr3::update_min_rtt`
pub unsafe fn f388_update_min_rtt(mut _0: *mut u8, mut _1: T4_Instant) -> () {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: bool;
    let mut _5: bool;
    let mut _6: T10_Option;
    let mut _7: T138_closure_1;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: bool;
    let mut _11: u64;
    let mut _13: *mut u8;
    let mut _14: T32_Bandwidth;
    let mut _15: T27_Gain;
    let mut _16: T39_Sample;
    let mut _17: *mut u8;
    let mut _18: *mut u8;
    let mut _19: T1_Duration;
    let mut _20: T1_Duration;
    let mut _21: T1_Duration;
    let mut _22: T1_Duration;
    let mut _23: f64;
    let mut _24: f64;
    let mut _25: f64;
    let mut _26: T1_Duration;
    let mut _27: bool;
    let mut _28: bool;
    let mut _29: bool;
    let mut _30: bool;
    let mut _31: bool;
    let mut _32: *mut u8;
    let mut _33: T1_Duration;
    let mut _34: T1_Duration;
    let mut _35: T1_Duration;
    let mut _36: *mut u8;
    let mut _37: ();
    let mut _38: T4_Instant;
    let mut _39: bool;
    let mut _40: bool;
    let mut _41: *mut u8;
    let mut _42: *mut u8;
    let mut _43: *mut u8;
    let mut _44: T106_Option;
    let mut _45: T1_Duration;
    let mut _46: *mut u8;
    let mut _47: ();
    let mut _48: T4_Instant;
    let mut _49: T1_Duration;
    let mut _50: T1_Duration;
    let mut _51: T1_Duration;
    let mut _55: u32;
    {
        let mut storage = core::mem::MaybeUninit::<T4_Instant>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<T4_Instant>().write(_1);
        {
            let mut storage = core::mem::MaybeUninit::<T39_Sample>::uninit();
            _3 = (&raw mut storage).cast::<u8>();
            _6 = _0.wrapping_add(264).cast::<T10_Option>().read();
            _8 = _2;
            _9 = _0.wrapping_add(rt::pick(1016, 1040));
            _7 = T138_closure_1 { f0: _8, f1: _9 };
            _5 = f540_is_some_and(_6, _7);
            _0.wrapping_add(rt::pick(1572, 1596)).cast::<bool>().write(_5);
            _10 = _0.wrapping_add(rt::pick(1572, 1596)).cast::<bool>().read();
            if _10 {
                _14 = _0.wrapping_add(rt::pick(1288, 1312)).cast::<T32_Bandwidth>().read();
                _15 = _0.wrapping_add(rt::pick(1232, 1256)).cast::<T27_Gain>().read();
                _13 = _0;
                _11 = f541_bdp_multiple(_13, _14, _15);
                _0.wrapping_add(rt::pick(1456, 1480)).cast::<u64>().write(_11);
            }
            'b0: {
                'b1: {
                    _55 = <T38_Option as rt::Enum>::variant(_0.wrapping_add(328), true);
                    match _55 as u32 {
                        1 => {
                        }
                        _ => {
                            break 'b1;
                        }
                    }
                    _16 = _0.wrapping_add(328).cast::<T39_Sample>().read();
                    _3.cast::<T39_Sample>().write(_16);
                    break 'b0;
                }
                return ();
            }
            'b2: {
                'b3: {
                    _17 = _0.wrapping_add(280);
                    _55 = <T37_Option as rt::Enum>::variant(_17, true);
                    match _55 as u32 {
                        1 => {
                        }
                        _ => {
                            break 'b3;
                        }
                    }
                    _18 = _17.wrapping_add(8);
                    _20 = _18.cast::<T1_Duration>().read();
                    _21 = _3.wrapping_add(24).cast::<T1_Duration>().read();
                    _19 = f542_min(_20, _21);
                    _18.cast::<T1_Duration>().write(_19);
                    break 'b2;
                }
            }
            _55 = <T37_Option as rt::Enum>::variant(_0.wrapping_add(280), true);
            match _55 as u32 {
                1 => {
                    _22 = _0.wrapping_add(288).cast::<T1_Duration>().read();
                    _23 = f406_seconds(_22);
                    _26 = _0.wrapping_add(rt::pick(1000, 1024)).cast::<T1_Duration>().read();
                    _25 = f406_seconds(_26);
                    _24 = _25 * f64::from_bits(0x3ff2000000000000);
                    _4 = _23 > _24;
                }
                0 => {
                    _4 = false;
                }
                _ => {
                    rt::unreachable();
                }
            }
            'b4: {
                'b5: {
                    _27 = _0.wrapping_add(rt::pick(1572, 1596)).cast::<bool>().read();
                    if _27 {
                    } else {
                        break 'b5;
                    }
                    _31 = _0.wrapping_add(rt::pick(1568, 1592)).cast::<bool>().read();
                    _28 = !_31;
                    if _28 {
                    } else {
                        break 'b5;
                    }
                    _32 = _0;
                    _29 = f543_skips_probe_rtt(_32);
                    if _29 {
                    } else {
                        break 'b5;
                    }
                    _30 = !_4;
                    if _30 {
                    } else {
                        break 'b5;
                    }
                    _0.wrapping_add(rt::pick(1572, 1596)).cast::<bool>().write(false);
                    _34 = _0.wrapping_add(rt::pick(1032, 1056)).cast::<T1_Duration>().read();
                    _35 = _3.wrapping_add(24).cast::<T1_Duration>().read();
                    _33 = f542_min(_34, _35);
                    _0.wrapping_add(rt::pick(1000, 1024)).cast::<T1_Duration>().write(_33);
                    _36 = _0;
                    _38 = _2.cast::<T4_Instant>().read();
                    _37 = f505_set_min_rtt_stamp(_36, _38);
                    break 'b4;
                }
                'b6: {
                    'b7: {
                        'b8: {
                            'b9: {
                                {
                                    let mut storage = core::mem::MaybeUninit::<T106_Option>::uninit();
                                    _41 = (&raw mut storage).cast::<u8>();
                                    _42 = _3.wrapping_add(24);
                                    _43 = _0.wrapping_add(rt::pick(1000, 1024));
                                    _44 = f544_partial_cmp(_42, _43);
                                    _41.cast::<T106_Option>().write(_44);
                                    'b10: {
                                        'b11: {
                                            _55 = <T106_Option as rt::Enum>::variant(_41, true);
                                            match _55 as u32 {
                                                1 => {
                                                }
                                                _ => {
                                                    break 'b11;
                                                }
                                            }
                                            _55 = <T107_Ordering as rt::Enum>::variant(_41, true);
                                            match _55 as u32 {
                                                0 => {
                                                }
                                                _ => {
                                                    break 'b11;
                                                }
                                            }
                                            _39 = true;
                                            break 'b10;
                                        }
                                        'b12: {
                                            _39 = false;
                                            break 'b10;
                                        }
                                    }
                                }
                                if _39 {
                                } else {
                                    break 'b9;
                                }
                                break 'b8;
                            }
                            _40 = _0.wrapping_add(rt::pick(1572, 1596)).cast::<bool>().read();
                            if _40 {
                            } else {
                                break 'b7;
                            }
                        }
                        _45 = _3.wrapping_add(24).cast::<T1_Duration>().read();
                        _0.wrapping_add(rt::pick(1000, 1024)).cast::<T1_Duration>().write(_45);
                        _46 = _0;
                        _48 = _2.cast::<T4_Instant>().read();
                        _47 = f505_set_min_rtt_stamp(_46, _48);
                        break 'b6;
                    }
                    _50 = _0.wrapping_add(rt::pick(1032, 1056)).cast::<T1_Duration>().read();
                    _51 = _3.wrapping_add(24).cast::<T1_Duration>().read();
                    _49 = f542_min(_50, _51);
                    _0.wrapping_add(rt::pick(1032, 1056)).cast::<T1_Duration>().write(_49);
                }
            }
        }
        return ();
    }
    rt::unreachable()
}

/// `kongest::bbr3::impl-Bbr3::check_probe_rtt`
pub unsafe fn f389_check_probe_rtt(mut _0: *mut u8, mut _1: T4_Instant, mut _2: *mut u8) -> () {
    let mut _3: bool;
    let mut _4: bool;
    let mut _5: bool;
    let mut _6: bool;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: bool;
    let mut _11: bool;
    let mut _12: bool;
    let mut _13: bool;
    let mut _14: T38_Option;
    let mut _15: T139_closure_1;
    let mut _16: *mut u8;
    let mut _17: ();
    let mut _18: *mut u8;
    let mut _19: ();
    let mut _20: *mut u8;
    let mut _21: ();
    let mut _22: T10_Option;
    let mut _23: *mut u8;
    let mut _24: ();
    let mut _25: bool;
    let mut _26: *mut u8;
    let mut _27: *mut u8;
    let mut _28: *mut u8;
    let mut _30: *mut u8;
    let mut _31: T4_Instant;
    let mut _32: *mut u8;
    let mut _33: ();
    let mut _34: T39_Sample;
    let mut _35: bool;
    let mut _36: u64;
    let mut _40: u32;
    'b0: {
        'b1: {
            _7 = _0.wrapping_add(rt::pick(1564, 1588));
            _9 = S25_promoted_0.get();
            _8 = _9;
            _6 = f260_eq(_7, _8);
            _3 = !_6;
            if _3 {
            } else {
                break 'b1;
            }
            _4 = _0.wrapping_add(rt::pick(1572, 1596)).cast::<bool>().read();
            if _4 {
            } else {
                break 'b1;
            }
            _10 = _0.wrapping_add(rt::pick(1568, 1592)).cast::<bool>().read();
            _5 = !_10;
            if _5 {
            } else {
                break 'b1;
            }
            'b2: {
                'b3: {
                    _40 = <T29_BbrState as rt::Enum>::variant(_0.wrapping_add(rt::pick(1564, 1588)), true);
                    match _40 as u32 {
                        2 => {
                        }
                        _ => {
                            break 'b3;
                        }
                    }
                    'b4: {
                        'b5: {
                            _11 = _0.wrapping_add(rt::pick(1576, 1600)).cast::<bool>().read();
                            if _11 {
                            } else {
                                break 'b5;
                            }
                            break 'b4;
                        }
                        _12 = _0.wrapping_add(rt::pick(1575, 1599)).cast::<bool>().read();
                        if _12 {
                        } else {
                            break 'b3;
                        }
                    }
                    _14 = _0.wrapping_add(328).cast::<T38_Option>().read();
                    _15 = T139_closure_1 {  };
                    _13 = f545_is_some_and(_14, _15);
                    if _13 {
                    } else {
                        break 'b3;
                    }
                    _16 = _0;
                    _17 = f546_advance_max_bw_filter(_16, _1);
                    break 'b2;
                }
            }
            _18 = _0;
            _19 = f547_save_cwnd(_18);
            _20 = _0;
            _21 = f548_enter_probe_rtt(_20);
            _22 = T10_Option::v0();
            _0.wrapping_add(624).cast::<T10_Option>().write(_22);
            _0.wrapping_add(rt::pick(1575, 1599)).cast::<bool>().write(true);
            _23 = _0;
            _24 = f428_start_round(_23);
            break 'b0;
        }
    }
    _26 = _0.wrapping_add(rt::pick(1564, 1588));
    _28 = S26_promoted_1.get();
    _27 = _28;
    _25 = f260_eq(_26, _27);
    if _25 {
        _31 = _1;
        _32 = _2;
        _30 = _0;
        _33 = f549_handle_probe_rtt(_30, _31, _32);
    }
    'b6: {
        'b7: {
            _40 = <T38_Option as rt::Enum>::variant(_0.wrapping_add(328), true);
            match _40 as u32 {
                1 => {
                }
                _ => {
                    break 'b7;
                }
            }
            _34 = _0.wrapping_add(328).cast::<T39_Sample>().read();
            _36 = _34.f2;
            _35 = _36 > 0u64;
            if _35 {
            } else {
                break 'b7;
            }
            _0.wrapping_add(rt::pick(1568, 1592)).cast::<bool>().write(false);
            break 'b6;
        }
    }
    return ();
}

/// `kongest::bbr3::impl-Bbr3::advance_latest_delivery_signals`
pub unsafe fn f390_advance_latest_delivery_signals(mut _0: *mut u8) -> () {
    let mut _1: bool;
    let mut _2: T39_Sample;
    let mut _3: T32_Bandwidth;
    let mut _4: u64;
    let mut _8: u32;
    'b0: {
        'b1: {
            _1 = _0.wrapping_add(rt::pick(1586, 1610)).cast::<bool>().read();
            if _1 {
            } else {
                break 'b1;
            }
            _8 = <T38_Option as rt::Enum>::variant(_0.wrapping_add(328), true);
            match _8 as u32 {
                1 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _2 = _0.wrapping_add(328).cast::<T39_Sample>().read();
            _3 = _2.f0;
            _0.wrapping_add(rt::pick(1360, 1384)).cast::<T32_Bandwidth>().write(_3);
            _4 = _2.f2;
            _0.wrapping_add(rt::pick(1368, 1392)).cast::<u64>().write(_4);
            _0.wrapping_add(rt::pick(1496, 1520)).cast::<u64>().write(0u64);
            break 'b0;
        }
    }
    return ();
}

/// `kongest::bbr3::impl-Bbr3::bound_bw_for_model`
pub unsafe fn f391_bound_bw_for_model(mut _0: *mut u8) -> () {
    let mut _1: T32_Bandwidth;
    let mut _2: T32_Bandwidth;
    let mut _3: T32_Bandwidth;
    let mut _4: T33_Cap;
    let mut _5: T33_Cap;
    _3 = _0.wrapping_add(rt::pick(1264, 1288)).cast::<T32_Bandwidth>().read();
    _4 = _0.wrapping_add(rt::pick(1272, 1296)).cast::<T33_Cap>().read();
    _2 = f274_min(_3, _4);
    _5 = _0.wrapping_add(rt::pick(1544, 1568)).cast::<T33_Cap>().read();
    _1 = f274_min(_2, _5);
    _0.wrapping_add(rt::pick(1288, 1312)).cast::<T32_Bandwidth>().write(_1);
    return ();
}

/// `core::option::impl-Option-T-3::is_some_and<kio::clock::Instant, kongest::bbr3::impl-Bbr3::check_recovery_done::closure-1<non_null>, impl kongest::bbr3::impl-Bbr3::check_recovery_done::closure-1::FnOnce, impl core::ops::impl-Drop-for-T<kongest::bbr3::impl-Bbr3::check_recovery_done::closure-1<non_null>>>`
#[inline]
pub unsafe fn f392_is_some_and(mut _0: T10_Option, mut _1: T120_closure_1) -> bool {
    let mut _2: *mut u8;
    let mut _3: bool;
    let mut _4: T4_Instant;
    let mut _5: T120_closure_1;
    let mut _6: T109_generated_f8fa5e1c5000811a;
    let mut _7: bool;
    let mut _8: *mut u8;
    let mut _11: u32;
    let mut _12: ();
    {
        let mut storage = core::mem::MaybeUninit::<T120_closure_1>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _7 = false;
        _2.cast::<T120_closure_1>().write(_1);
        _7 = true;
        _11 = rt::Enum::variant_of(&_0);
        match _11 as u32 {
            1 => {
                _4 = rt::field::<_, T4_Instant>(&_0, 1, 8);
                _5 = _2.cast::<T120_closure_1>().read();
                _7 = false;
                _6 = T109_generated_f8fa5e1c5000811a { f0: _4 };
                _3 = f550_call_once(_5, _6);
            }
            0 => {
                _3 = false;
            }
            _ => {
                rt::unreachable();
            }
        }
        if _7 {
            _8 = _2;
            _12 = f551_drop(_8);
        }
        _7 = false;
        return _3;
    }
    rt::unreachable()
}

/// `kongest::float::impl-Cap::get`
pub unsafe fn f393_get(mut _0: T33_Cap) -> f64 {
    let mut _1: f64;
    _1 = _0.f0;
    return _1;
}

/// `kongest::bbr3::impl-Bbr3::finish_ack::closure-2::FnOnce::call_once`
pub unsafe fn f394_call_once(mut _0: T96_closure_2, mut _1: T121_generated_f8fa5e1c5000811a) -> bool {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: bool;
    {
        let mut storage = core::mem::MaybeUninit::<T96_closure_2>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<T96_closure_2>().write(_0);
        _3 = _2;
        _4 = f552_call(_3, _1);
        return _4;
    }
    rt::unreachable()
}

/// `core::ops::impl-Drop-for-T::drop<kongest::bbr3::impl-Bbr3::finish_ack::closure-2>`
#[inline]
pub unsafe fn f395_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `core::mem::replace<core::option::Option<kongest::bbr3::RttStepDown>>`
#[inline]
pub unsafe fn f396_replace(mut _0: *mut u8, mut _1: T58_Option) -> T58_Option {
    let mut _2: T58_Option;
    let mut _3: *mut u8;
    let mut _4: T58_Option;
    let mut _5: *mut u8;
    let mut _6: ();
    _3 = _0;
    _5 = _3;
    _4 = _5.cast::<T58_Option>().read();
    _3.cast::<T58_Option>().write(_1);
    _6 = ();
    _2 = _4;
    return _2;
}

/// `kongest::bbr3::impl-Bbr3::finish_ack::closure-3::FnOnce::call_once`
pub unsafe fn f397_call_once(mut _0: T97_closure_3, mut _1: T121_generated_f8fa5e1c5000811a) -> bool {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: bool;
    {
        let mut storage = core::mem::MaybeUninit::<T97_closure_3>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<T97_closure_3>().write(_0);
        _3 = _2;
        _4 = f553_call(_3, _1);
        return _4;
    }
    rt::unreachable()
}

/// `core::ops::impl-Drop-for-T::drop<kongest::bbr3::impl-Bbr3::finish_ack::closure-3>`
#[inline]
pub unsafe fn f398_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `kongest::float::impl-Bandwidth::max`
pub unsafe fn f399_max(mut _0: T32_Bandwidth, mut _1: T32_Bandwidth) -> T32_Bandwidth {
    let mut _2: T32_Bandwidth;
    let mut _3: f64;
    let mut _4: f64;
    let mut _5: f64;
    _4 = _0.f0;
    _5 = _1.f0;
    _3 = f425_max(_4, _5);
    _2 = T32_Bandwidth { f0: _3 };
    return _2;
}

/// `kongest::float::impl-Cap::min`
pub unsafe fn f400_min(mut _0: T33_Cap, mut _1: T33_Cap) -> T33_Cap {
    let mut _2: T33_Cap;
    let mut _3: f64;
    let mut _4: f64;
    let mut _5: f64;
    _4 = _0.f0;
    _5 = _1.f0;
    _3 = f443_min(_4, _5);
    _2 = T33_Cap { f0: _3 };
    return _2;
}

/// `kongest::bbr3::impl-Bbr3::start_probe_bw_down`
pub unsafe fn f401_start_probe_bw_down(mut _0: *mut u8, mut _1: T4_Instant) -> () {
    let mut _2: *mut u8;
    let mut _3: ();
    let mut _4: *mut u8;
    let mut _5: ();
    let mut _6: T10_Option;
    let mut _7: *mut u8;
    let mut _8: ();
    let mut _9: T27_Gain;
    let mut _10: T27_Gain;
    let mut _11: T29_BbrState;
    let mut _12: T30_ProbeBwSubstate;
    let mut _13: *mut u8;
    let mut _14: *mut u8;
    let mut _15: bool;
    let mut _16: *mut u8;
    let mut _17: u64;
    let mut _21: u32;
    _2 = _0;
    _3 = f554_reset_congestion_signals(_2);
    _0.wrapping_add(rt::pick(1480, 1504)).cast::<u64>().write(18446744073709551615u64);
    _4 = _0;
    _5 = f555_pick_probe_wait(_4);
    _6 = T10_Option::v1(_1);
    _0.wrapping_add(576).cast::<T10_Option>().write(_6);
    _0.wrapping_add(rt::pick(1575, 1599)).cast::<bool>().write(true);
    _7 = _0;
    _8 = f428_start_round(_7);
    _9 = _0.wrapping_add(rt::pick(1168, 1192)).cast::<T27_Gain>().read();
    _0.wrapping_add(rt::pick(1152, 1176)).cast::<T27_Gain>().write(_9);
    _10 = _0.wrapping_add(rt::pick(1216, 1240)).cast::<T27_Gain>().read();
    _0.wrapping_add(rt::pick(1208, 1232)).cast::<T27_Gain>().write(_10);
    _12 = T30_ProbeBwSubstate::v0();
    _11 = T29_BbrState::v2(_12);
    _0.wrapping_add(rt::pick(1564, 1588)).cast::<T29_BbrState>().write(_11);
    'b0: {
        'b1: {
            _13 = _0.wrapping_add(rt::pick(896, 920));
            _21 = <T58_Option as rt::Enum>::variant(_13, true);
            match _21 as u32 {
                1 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _14 = _13;
            _14.wrapping_add(65).cast::<bool>().write(false);
            break 'b0;
        }
    }
    _16 = _0.wrapping_add(640);
    _15 = f556_is_some(_16);
    if _15 {
        _17 = _0.wrapping_add(rt::pick(1112, 1136)).cast::<u64>().read();
        _0.wrapping_add(rt::pick(1552, 1576)).cast::<u64>().write(_17);
    }
    return ();
}

/// `kongest::float::impl-Bandwidth::part`
pub unsafe fn f402_part(mut _0: T32_Bandwidth, mut _1: f64) -> T32_Bandwidth {
    let mut _2: T32_Bandwidth;
    let mut _3: f64;
    let mut _4: f64;
    _4 = _0.f0;
    _3 = _1 * _4;
    _2 = T32_Bandwidth { f0: _3 };
    return _2;
}

/// `core::time::Duration::impl-PartialEq::eq`
#[inline]
pub unsafe fn f403_eq(mut _0: *mut u8, mut _1: *mut u8) -> bool {
    let mut _3: bool;
    let mut _4: bool;
    let mut _5: u64;
    let mut _6: u64;
    let mut _7: u32;
    let mut _8: u32;
    _5 = _0.cast::<u64>().read();
    _6 = _1.cast::<u64>().read();
    _3 = _5 == _6;
    if _3 {
    } else {
        return false;
    }
    _7 = _0.wrapping_add(8).cast::<u32>().read();
    _8 = _1.wrapping_add(8).cast::<u32>().read();
    _4 = _7 == _8;
    if _4 {
    } else {
        return false;
    }
    return true;
}

/// `core::option::impl-Option-T-3::map_or<core::time::Duration, core::time::Duration, kongest::bbr3::impl-Bbr3::update_rtt_step_down::closure-1<non_null>, impl core::ops::impl-Drop-for-T<core::time::Duration>, impl kongest::bbr3::impl-Bbr3::update_rtt_step_down::closure-1::FnOnce, impl core::ops::impl-Drop-for-T<kongest::bbr3::impl-Bbr3::update_rtt_step_down::closure-1<non_null>>>`
#[inline]
pub unsafe fn f404_map_or(mut _0: T37_Option, mut _1: T1_Duration, mut _2: T122_closure_1) -> T1_Duration {
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T1_Duration;
    let mut _6: T1_Duration;
    let mut _7: T122_closure_1;
    let mut _8: T123_generated_f8fa5e1c5000811a;
    let mut _9: bool;
    let mut _10: bool;
    let mut _11: *mut u8;
    let mut _14: u32;
    let mut _15: ();
    {
        let mut storage = core::mem::MaybeUninit::<T1_Duration>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T122_closure_1>::uninit();
            _4 = (&raw mut storage).cast::<u8>();
            _9 = false;
            _10 = false;
            _3.cast::<T1_Duration>().write(_1);
            _10 = true;
            _4.cast::<T122_closure_1>().write(_2);
            _9 = true;
            _14 = rt::Enum::variant_of(&_0);
            match _14 as u32 {
                1 => {
                    _6 = rt::field::<_, T1_Duration>(&_0, 1, 8);
                    _7 = _4.cast::<T122_closure_1>().read();
                    _9 = false;
                    _8 = T123_generated_f8fa5e1c5000811a { f0: _6 };
                    _5 = f557_call_once(_7, _8);
                }
                0 => {
                    _5 = _3.cast::<T1_Duration>().read();
                    _10 = false;
                }
                _ => {
                    rt::unreachable();
                }
            }
            if _9 {
                _11 = _4;
                _15 = f558_drop(_11);
            }
            _9 = false;
            if _10 {
                _11 = _3;
                _15 = f559_drop(_11);
            }
            _10 = false;
            return _5;
        }
    }
    rt::unreachable()
}

/// `core::option::edit::impl-Option-T::get_or_insert<generated_5515cc7a453fbe40<kio::clock::Instant, core::time::Duration>, impl core::ops::impl-Drop-for-T<generated_5515cc7a453fbe40<kio::clock::Instant, core::time::Duration>>>`
pub unsafe fn f405_get_or_insert(mut _0: *mut u8, mut _1: T63_generated_5515cc7a453fbe40) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: bool;
    let mut _5: *mut u8;
    let mut _6: T62_Option;
    let mut _7: T63_generated_5515cc7a453fbe40;
    let mut _8: T91_Option;
    let mut _9: *mut u8;
    let mut _10: T88_Location;
    let mut _11: bool;
    let mut _12: *mut u8;
    let mut _16: ();
    {
        let mut storage = core::mem::MaybeUninit::<T63_generated_5515cc7a453fbe40>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _11 = false;
        _2.cast::<T63_generated_5515cc7a453fbe40>().write(_1);
        _11 = true;
        _5 = _0;
        _4 = f560_is_none(_5);
        if _4 {
            _7 = _2.cast::<T63_generated_5515cc7a453fbe40>().read();
            _11 = false;
            _6 = T62_Option::v1(_7);
            _12 = _0;
            _16 = f561_drop(_12);
            _12.cast::<T62_Option>().write(_6);
        }
        _9 = _0;
        _8 = f562_as_mut(_9);
        _10 = T88_Location::v0();
        _3 = f563_unwrap(_8, _10);
        if _11 {
            _12 = _2;
            _16 = f564_drop(_12);
        }
        _11 = false;
        return _3;
    }
    rt::unreachable()
}

/// `kongest::float::seconds`
pub unsafe fn f406_seconds(mut _0: T1_Duration) -> f64 {
    let mut _1: *mut u8;
    let mut _2: f64;
    let mut _3: u64;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    {
        let mut storage = core::mem::MaybeUninit::<T1_Duration>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<T1_Duration>().write(_0);
        _4 = _1;
        _3 = f565_as_secs(_4);
        _5 = _1;
        _2 = f566_as_secs_f64(_5);
        return _2;
    }
    rt::unreachable()
}

/// `core::mem::take<kongest::bbr3::StepDownRound, impl kongest::bbr3::impl-Default-for-StepDownRound>`
pub unsafe fn f407_take(mut _0: *mut u8) -> T61_StepDownRound {
    let mut _1: T61_StepDownRound;
    let mut _3: *mut u8;
    let mut _4: T61_StepDownRound;
    _4 = f352_default();
    _3 = _0;
    _1 = f567_replace(_3, _4);
    return _1;
}

/// `kongest::bbr3::impl-Bbr3::step_down_round`
pub unsafe fn f408_step_down_round(mut _0: *mut u8, mut _1: T60_StepDownPhase, mut _2: T61_StepDownRound, mut _3: T4_Instant, mut _4: T39_Sample) -> T60_StepDownPhase {
    let mut _5: *mut u8;
    let mut _6: T60_StepDownPhase;
    let mut _7: f64;
    let mut _8: f64;
    let mut _9: T1_Duration;
    let mut _10: f64;
    let mut _11: T1_Duration;
    let mut _12: T60_StepDownPhase;
    let mut _14: bool;
    let mut _15: *mut u8;
    let mut _16: *mut u8;
    let mut _17: *mut u8;
    let mut _18: T1_Duration;
    let mut _19: T33_Cap;
    let mut _20: bool;
    let mut _21: bool;
    let mut _22: bool;
    let mut _24: bool;
    let mut _25: bool;
    let mut _26: T1_Duration;
    let mut _27: bool;
    let mut _28: bool;
    let mut _29: f64;
    let mut _30: f64;
    let mut _31: *mut u8;
    let mut _32: ();
    let mut _33: bool;
    let mut _34: bool;
    let mut _35: bool;
    let mut _36: T32_Bandwidth;
    let mut _37: T1_Duration;
    let mut _38: T33_Cap;
    let mut _39: bool;
    let mut _40: bool;
    let mut _41: f64;
    let mut _42: *mut u8;
    let mut _43: *mut u8;
    let mut _44: *mut u8;
    let mut _45: T1_Duration;
    let mut _46: *mut u8;
    let mut _47: *mut u8;
    let mut _48: T1_Duration;
    let mut _49: T1_Duration;
    let mut _50: T1_Duration;
    let mut _51: T106_Option;
    let mut _52: bool;
    let mut _53: bool;
    let mut _54: bool;
    let mut _55: T32_Bandwidth;
    let mut _56: f64;
    let mut _57: f64;
    let mut _58: f64;
    let mut _59: T32_Bandwidth;
    let mut _60: T32_Bandwidth;
    let mut _61: bool;
    let mut _62: bool;
    let mut _63: bool;
    let mut _64: *mut u8;
    let mut _65: T4_Instant;
    let mut _66: T1_Duration;
    let mut _67: T1_Duration;
    let mut _68: bool;
    let mut _69: T60_StepDownPhase;
    let mut _70: T140_generated_5515cc7a453fbe40;
    let mut _71: bool;
    let mut _72: T32_Bandwidth;
    let mut _73: T1_Duration;
    let mut _74: T32_Bandwidth;
    let mut _75: T32_Bandwidth;
    let mut _76: bool;
    let mut _77: bool;
    let mut _78: T33_Cap;
    let mut _79: T33_Cap;
    let mut _80: T33_Cap;
    let mut _81: *mut u8;
    let mut _82: ();
    let mut _83: bool;
    let mut _84: *mut u8;
    let mut _85: *mut u8;
    let mut _86: *mut u8;
    let mut _87: T60_StepDownPhase;
    let mut _91: u32;
    {
        let mut storage = core::mem::MaybeUninit::<T61_StepDownRound>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _5.cast::<T61_StepDownRound>().write(_2);
        _11 = _0.wrapping_add(rt::pick(1000, 1024)).cast::<T1_Duration>().read();
        _7 = f406_seconds(_11);
        _8 = _7 * f64::from_bits(0x3ff8000000000000);
        'b0: {
            'b1: {
                _91 = <T37_Option as rt::Enum>::variant(_5, true);
                match _91 as u32 {
                    1 => {
                    }
                    _ => {
                        break 'b1;
                    }
                }
                _9 = _5.wrapping_add(8).cast::<T1_Duration>().read();
                break 'b0;
            }
            _12 = _1;
            return _12;
        }
        _10 = f406_seconds(_9);
        'b2: {
            _91 = rt::Enum::variant_of(&_1);
            match _91 as u32 {
                1 => {
                    'b3: {
                        _15 = _0.wrapping_add(rt::pick(1564, 1588));
                        _17 = S27_promoted_0.get();
                        _16 = _17;
                        _14 = f260_eq(_15, _16);
                        if _14 {
                        } else {
                            break 'b3;
                        }
                        _6 = _1;
                        break 'b2;
                    }
                    _18 = rt::field::<_, T1_Duration>(&_1, 1, 16);
                    _19 = rt::field::<_, T33_Cap>(&_1, 1, 8);
                    _6 = T60_StepDownPhase::v2(_18, _19);
                    break 'b2;
                }
                3 => {
                    'b4: {
                        'b5: {
                            _22 = _5.wrapping_add(32).cast::<bool>().read();
                            _20 = !_22;
                            if _20 {
                            } else {
                                break 'b5;
                            }
                            _21 = _10 <= _8;
                            if _21 {
                            } else {
                                break 'b5;
                            }
                            _6 = f351_default();
                            break 'b4;
                        }
                        _6 = T60_StepDownPhase::v3();
                    }
                    break 'b2;
                }
                2 => {
                    'b6: {
                        _25 = _5.wrapping_add(33).cast::<bool>().read();
                        _24 = !_25;
                        if _24 {
                        } else {
                            break 'b6;
                        }
                        _6 = f351_default();
                        break 'b2;
                    }
                    _26 = rt::field::<_, T1_Duration>(&_1, 2, 16);
                    'b7: {
                        'b8: {
                            'b9: {
                                'b10: {
                                    _30 = f406_seconds(_26);
                                    _29 = _30 * f64::from_bits(0x3feccccccccccccd);
                                    _27 = _10 < _29;
                                    if _27 {
                                    } else {
                                        break 'b10;
                                    }
                                    break 'b9;
                                }
                                _28 = _10 <= _8;
                                if _28 {
                                } else {
                                    break 'b8;
                                }
                            }
                            _6 = f351_default();
                            break 'b7;
                        }
                        _31 = _0;
                        _32 = f246_lift_bw_delay(_31, _1);
                        _6 = T60_StepDownPhase::v3();
                    }
                    break 'b2;
                }
                0 => {
                    'b11: {
                        'b12: {
                            _41 = _7 * f64::from_bits(0x4000000000000000);
                            _39 = _10 > _41;
                            if _39 {
                            } else {
                                break 'b12;
                            }
                            {
                                let mut storage = core::mem::MaybeUninit::<T106_Option>::uninit();
                                _42 = (&raw mut storage).cast::<u8>();
                                {
                                    let mut storage = core::mem::MaybeUninit::<T1_Duration>::uninit();
                                    _44 = (&raw mut storage).cast::<u8>();
                                    {
                                        let mut storage = core::mem::MaybeUninit::<T1_Duration>::uninit();
                                        _47 = (&raw mut storage).cast::<u8>();
                                        _45 = _9;
                                        _48 = _0.wrapping_add(rt::pick(1000, 1024)).cast::<T1_Duration>().read();
                                        _49 = f568_saturating_sub(_45, _48);
                                        _44.cast::<T1_Duration>().write(_49);
                                        _43 = _44;
                                        _50 = f569_STEP_DOWN_MIN_QUEUE();
                                        _47.cast::<T1_Duration>().write(_50);
                                        _46 = _47;
                                        _51 = f544_partial_cmp(_43, _46);
                                        _42.cast::<T106_Option>().write(_51);
                                        'b13: {
                                            'b14: {
                                                _91 = <T106_Option as rt::Enum>::variant(_42, true);
                                                match _91 as u32 {
                                                    1 => {
                                                    }
                                                    _ => {
                                                        break 'b14;
                                                    }
                                                }
                                                _91 = <T107_Ordering as rt::Enum>::variant(_42, true);
                                                match _91 as u32 {
                                                    2 => {
                                                    }
                                                    _ => {
                                                        break 'b14;
                                                    }
                                                }
                                                _40 = true;
                                                break 'b13;
                                            }
                                            'b15: {
                                                _40 = false;
                                                break 'b13;
                                            }
                                        }
                                    }
                                }
                            }
                            if _40 {
                            } else {
                                break 'b12;
                            }
                            _33 = true;
                            break 'b11;
                        }
                        _33 = false;
                    }
                    'b16: {
                        'b17: {
                            _55 = _5.wrapping_add(24).cast::<T32_Bandwidth>().read();
                            _54 = f275_is_zero(_55);
                            _52 = !_54;
                            if _52 {
                            } else {
                                break 'b17;
                            }
                            _59 = _5.wrapping_add(24).cast::<T32_Bandwidth>().read();
                            _56 = f277_get(_59);
                            _60 = _0.wrapping_add(rt::pick(1288, 1312)).cast::<T32_Bandwidth>().read();
                            _58 = f277_get(_60);
                            _57 = f64::from_bits(0x3fe8000000000000) * _58;
                            _53 = _56 < _57;
                            if _53 {
                            } else {
                                break 'b17;
                            }
                            _34 = true;
                            break 'b16;
                        }
                        _34 = false;
                    }
                    'b18: {
                        'b19: {
                            'b20: {
                                'b21: {
                                    _63 = _5.wrapping_add(34).cast::<bool>().read();
                                    _61 = !_63;
                                    if _61 {
                                    } else {
                                        break 'b21;
                                    }
                                    break 'b20;
                                }
                                _64 = _5;
                                _65 = _3;
                                _66 = _4.f4;
                                _67 = _0.wrapping_add(rt::pick(1080, 1104)).cast::<T1_Duration>().read();
                                _62 = f570_outran_path(_64, _65, _66, _67);
                                if _62 {
                                } else {
                                    break 'b19;
                                }
                            }
                            _35 = true;
                            break 'b18;
                        }
                        _35 = false;
                    }
                    'b22: {
                        'b23: {
                            'b24: {
                                _68 = _5.wrapping_add(33).cast::<bool>().read();
                                if _68 {
                                } else {
                                    break 'b24;
                                }
                                if _33 {
                                } else {
                                    break 'b24;
                                }
                                if _34 {
                                } else {
                                    break 'b24;
                                }
                                if _35 {
                                } else {
                                    break 'b24;
                                }
                                break 'b23;
                            }
                            _69 = f351_default();
                            return _69;
                        }
                    }
                    _71 = _5.wrapping_add(34).cast::<bool>().read();
                    if _71 {
                        _72 = _4.f0;
                        _73 = _4.f4;
                        _70 = T140_generated_5515cc7a453fbe40 { f0: _72, f1: _73 };
                    } else {
                        _75 = _5.wrapping_add(24).cast::<T32_Bandwidth>().read();
                        _74 = f402_part(_75, f64::from_bits(0x3feb333333333333));
                        _70 = T140_generated_5515cc7a453fbe40 { f0: _74, f1: _9 };
                    }
                    _36 = _70.f0;
                    _37 = _70.f1;
                    _38 = _0.wrapping_add(rt::pick(1544, 1568)).cast::<T33_Cap>().read();
                    _77 = f275_is_zero(_36);
                    _76 = !_77;
                    if _76 {
                        _79 = _0.wrapping_add(rt::pick(1544, 1568)).cast::<T33_Cap>().read();
                        _80 = f273_cap(_36);
                        _78 = f400_min(_79, _80);
                        _0.wrapping_add(rt::pick(1544, 1568)).cast::<T33_Cap>().write(_78);
                        _81 = _0;
                        _82 = f391_bound_bw_for_model(_81);
                    }
                    _84 = _0.wrapping_add(rt::pick(1564, 1588));
                    _86 = S28_promoted_1.get();
                    _85 = _86;
                    _83 = f260_eq(_84, _85);
                    if _83 {
                        _87 = f351_default();
                        return _87;
                    }
                    _6 = T60_StepDownPhase::v1(_37, _38);
                    break 'b2;
                }
                _ => {
                    rt::unreachable();
                }
            }
        }
        return _6;
    }
    rt::unreachable()
}

/// `kongest::bbr3::impl-Bbr3::set_pacing_rate`
pub unsafe fn f409_set_pacing_rate(mut _0: *mut u8) -> () {
    let mut _2: *mut u8;
    let mut _3: T27_Gain;
    let mut _4: ();
    _3 = _0.wrapping_add(rt::pick(1152, 1176)).cast::<T27_Gain>().read();
    _2 = _0;
    _4 = f363_set_pacing_rate_with_gain(_2, _3);
    return ();
}

/// `core::slice::from_raw_parts<kongest::Lost>`
#[inline]
pub unsafe fn f410_from_raw_parts(mut _0: *mut u8, mut _1: usize) -> T77_RefSlice {
    let mut _2: T77_RefSlice;
    let mut _3: T77_RefSlice;
    let mut _4: T77_RefSlice;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _8: usize;
    _5 = _0;
    _4 = T77_RefSlice { f0: _5, f1: _1 };
    _8 = _4.f1;
    _6 = _4.f0;
    _3 = T77_RefSlice { f0: _6, f1: _8 };
    _8 = _3.f1;
    _6 = _3.f0;
    _2 = T77_RefSlice { f0: _6, f1: _8 };
    return _2;
}

/// `kongest::bbr3::impl-Bbr3::enter_recovery`
pub unsafe fn f411_enter_recovery(mut _0: *mut u8, mut _1: T4_Instant, mut _2: T4_Instant) -> () {
    let mut _3: *mut u8;
    let mut _4: bool;
    let mut _5: T10_Option;
    let mut _6: T141_closure_1;
    let mut _7: *mut u8;
    let mut _8: bool;
    let mut _9: bool;
    let mut _10: u64;
    let mut _11: *mut u8;
    let mut _12: ();
    let mut _13: T10_Option;
    {
        let mut storage = core::mem::MaybeUninit::<T4_Instant>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        _3.cast::<T4_Instant>().write(_2);
        _5 = _0.wrapping_add(608).cast::<T10_Option>().read();
        _7 = _3;
        _6 = T141_closure_1 { f0: _7 };
        _4 = f571_is_some_and(_5, _6);
        if _4 {
            return ();
        }
        _9 = _0.wrapping_add(rt::pick(1583, 1607)).cast::<bool>().read();
        _8 = !_9;
        if _8 {
            _10 = _0.wrapping_add(rt::pick(1240, 1264)).cast::<u64>().read();
            _0.wrapping_add(rt::pick(1504, 1528)).cast::<u64>().write(_10);
        }
        _11 = _0;
        _12 = f572_save_state_upon_loss(_11);
        _13 = T10_Option::v1(_1);
        _0.wrapping_add(608).cast::<T10_Option>().write(_13);
        _0.wrapping_add(rt::pick(1583, 1607)).cast::<bool>().write(true);
        _0.wrapping_add(rt::pick(1584, 1608)).cast::<bool>().write(false);
        return ();
    }
    rt::unreachable()
}

/// `kongest::bbr3::impl-Bbr3::note_loss`
pub unsafe fn f412_note_loss(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: ();
    let mut _3: u64;
    let mut _4: u64;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _10: u32;
    _1 = _0;
    _2 = f418_start_congestion_round(_1);
    _0.wrapping_add(rt::pick(1581, 1605)).cast::<bool>().write(true);
    _4 = _0.wrapping_add(rt::pick(1496, 1520)).cast::<u64>().read();
    _3 = f168_saturating_add(_4, 1u64);
    _0.wrapping_add(rt::pick(1496, 1520)).cast::<u64>().write(_3);
    'b0: {
        'b1: {
            _5 = _0.wrapping_add(rt::pick(896, 920));
            _10 = <T58_Option as rt::Enum>::variant(_5, true);
            match _10 as u32 {
                1 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _6 = _5;
            _6.wrapping_add(64).cast::<bool>().write(true);
            break 'b0;
        }
    }
    return ();
}

/// `kongest::rate::impl-Sample::lost`
pub unsafe fn f413_lost(mut _0: T3_Packet, mut _1: u64) -> T39_Sample {
    let mut _2: T39_Sample;
    let mut _3: T32_Bandwidth;
    let mut _4: bool;
    let mut _5: u64;
    let mut _6: T1_Duration;
    let mut _7: u64;
    let mut _8: u32;
    _3 = f195_ZERO();
    _4 = _0.f5;
    _5 = _0.f0;
    _6 = f81_ZERO();
    _8 = _0.f4;
    _7 = f573_into(_8);
    _2 = T39_Sample { f0: _3, f1: _4, f2: 0u64, f3: _5, f4: _6, f5: _7, f6: _1 };
    return _2;
}

/// `kongest::bbr3::impl-Bbr3::inflight_too_high`
pub unsafe fn f414_inflight_too_high(mut _0: T39_Sample) -> bool {
    let mut _1: bool;
    let mut _2: f64;
    let mut _3: f64;
    let mut _4: f64;
    let mut _5: u64;
    let mut _6: u64;
    _5 = _0.f6;
    _2 = f184_to_f64(_5);
    _6 = _0.f5;
    _4 = f184_to_f64(_6);
    _3 = _4 * f64::from_bits(0x3f947ae147ae147b);
    _1 = _2 > _3;
    return _1;
}

/// `kongest::bbr3::impl-Bbr3::inflight_at_loss`
pub unsafe fn f415_inflight_at_loss(mut _0: T39_Sample, mut _1: u64) -> u64 {
    let mut _2: u64;
    let mut _3: f64;
    let mut _4: f64;
    let mut _5: f64;
    let mut _6: u64;
    let mut _7: u64;
    let mut _8: u64;
    let mut _9: u64;
    let mut _10: f64;
    let mut _11: f64;
    let mut _12: f64;
    let mut _13: f64;
    let mut _14: f64;
    _7 = _0.f5;
    _6 = f227_saturating_sub(_7, _1);
    _3 = f184_to_f64(_6);
    _9 = _0.f6;
    _8 = f227_saturating_sub(_9, _1);
    _4 = f184_to_f64(_8);
    _12 = f64::from_bits(0x3f947ae147ae147b) * _3;
    _11 = _12 - _4;
    _13 = f64::from_bits(0x3ff0000000000000) - f64::from_bits(0x3f947ae147ae147b);
    _10 = _11 / _13;
    _5 = f425_max(_10, f64::from_bits(0x0));
    _14 = _3 + _5;
    _2 = f270_to_u64(_14);
    return _2;
}

/// `kongest::bbr3::impl-Bbr3::handle_inflight_too_high`
pub unsafe fn f416_handle_inflight_too_high(mut _0: *mut u8, mut _1: T4_Instant, mut _2: T38_Option) -> () {
    let mut _3: T39_Sample;
    let mut _4: bool;
    let mut _5: bool;
    let mut _6: u64;
    let mut _7: u64;
    let mut _8: u64;
    let mut _9: f64;
    let mut _10: f64;
    let mut _11: u64;
    let mut _12: *mut u8;
    let mut _13: bool;
    let mut _14: *mut u8;
    let mut _15: *mut u8;
    let mut _16: *mut u8;
    let mut _17: T31_Option;
    let mut _18: T29_BbrState;
    let mut _19: *mut u8;
    let mut _20: ();
    let mut _24: u32;
    _0.wrapping_add(rt::pick(1576, 1600)).cast::<bool>().write(false);
    _0.wrapping_add(rt::pick(1577, 1601)).cast::<bool>().write(true);
    _0.wrapping_add(rt::pick(1579, 1603)).cast::<bool>().write(false);
    'b0: {
        'b1: {
            _24 = rt::Enum::variant_of(&_2);
            match _24 as u32 {
                1 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _3 = rt::field::<_, T39_Sample>(&_2, 1, 0);
            _5 = _3.f1;
            _4 = !_5;
            if _4 {
            } else {
                break 'b1;
            }
            _7 = _3.f5;
            _12 = _0;
            _11 = f574_target_inflight(_12);
            _10 = f184_to_f64(_11);
            _9 = _10 * f64::from_bits(0x3fe6666666666666);
            _8 = f270_to_u64(_9);
            _6 = f262_max(_7, _8);
            _0.wrapping_add(rt::pick(1328, 1352)).cast::<u64>().write(_6);
            break 'b0;
        }
    }
    _14 = _0.wrapping_add(rt::pick(1564, 1588));
    _16 = S29_promoted_0.get();
    _15 = _16;
    _13 = f260_eq(_14, _15);
    if _13 {
        _18 = _0.wrapping_add(rt::pick(1564, 1588)).cast::<T29_BbrState>().read();
        _17 = T31_Option::v1(_18);
        _0.wrapping_add(144).cast::<T31_Option>().write(_17);
        _19 = _0;
        _20 = f401_start_probe_bw_down(_19, _1);
    }
    return ();
}

/// `core::mem::replace<bool>`
#[inline]
pub unsafe fn f417_replace(mut _0: *mut u8, mut _1: bool) -> bool {
    let mut _2: bool;
    let mut _3: *mut u8;
    let mut _4: bool;
    let mut _5: *mut u8;
    let mut _6: ();
    _3 = _0;
    _5 = _3;
    _4 = _5.cast::<bool>().read();
    _3.cast::<bool>().write(_1);
    _6 = ();
    _2 = _4;
    return _2;
}

/// `kongest::bbr3::impl-Bbr3::start_congestion_round`
pub unsafe fn f418_start_congestion_round(mut _0: *mut u8) -> () {
    let mut _1: bool;
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: bool;
    let mut _5: u64;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: T37_Option;
    let mut _9: T1_Duration;
    let mut _13: u32;
    'b0: {
        'b1: {
            _3 = _0.wrapping_add(rt::pick(1581, 1605)).cast::<bool>().read();
            _1 = !_3;
            if _1 {
            } else {
                break 'b1;
            }
            _4 = _0.wrapping_add(rt::pick(1582, 1606)).cast::<bool>().read();
            _2 = !_4;
            if _2 {
            } else {
                break 'b1;
            }
            _5 = _0.wrapping_add(rt::pick(1112, 1136)).cast::<u64>().read();
            _0.wrapping_add(rt::pick(1488, 1512)).cast::<u64>().write(_5);
            'b2: {
                'b3: {
                    _6 = _0.wrapping_add(592);
                    _13 = <T43_Option as rt::Enum>::variant(_6, true);
                    match _13 as u32 {
                        1 => {
                        }
                        _ => {
                            break 'b3;
                        }
                    }
                    _7 = _6;
                    _7.wrapping_add(9).cast::<bool>().write(true);
                    break 'b2;
                }
            }
            break 'b0;
        }
    }
    _9 = f197_from_secs(18446744073709551615u64);
    _8 = T37_Option::v1(_9);
    _0.wrapping_add(280).cast::<T37_Option>().write(_8);
    return ();
}

/// `kongest::bbr3::impl-Bbr3::get_inflight`
pub unsafe fn f419_get_inflight(mut _0: *mut u8, mut _1: T32_Bandwidth, mut _2: T27_Gain) -> u64 {
    let mut _3: u64;
    let mut _4: u64;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    _5 = _0;
    _4 = f541_bdp_multiple(_5, _1, _2);
    _6 = _0;
    _3 = f575_quantization_budget(_6, _4);
    return _3;
}

/// `kongest::bbr3::impl-Bbr3::enter_drain`
pub unsafe fn f420_enter_drain(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: ();
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: bool;
    let mut _6: T39_Sample;
    let mut _7: T33_Cap;
    let mut _8: T60_StepDownPhase;
    let mut _9: T1_Duration;
    let mut _10: T33_Cap;
    let mut _11: T29_BbrState;
    let mut _12: T27_Gain;
    let mut _13: T27_Gain;
    let mut _14: u64;
    let mut _18: u32;
    _1 = _0;
    _2 = f554_reset_congestion_signals(_1);
    'b0: {
        'b1: {
            _3 = _0.wrapping_add(rt::pick(896, 920));
            _18 = <T58_Option as rt::Enum>::variant(_3, true);
            match _18 as u32 {
                1 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _4 = _3;
            _7 = _0.wrapping_add(rt::pick(1544, 1568)).cast::<T33_Cap>().read();
            _5 = f528_is_some(_7);
            if _5 {
            } else {
                break 'b1;
            }
            _18 = <T38_Option as rt::Enum>::variant(_0.wrapping_add(328), true);
            match _18 as u32 {
                1 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _6 = _0.wrapping_add(328).cast::<T39_Sample>().read();
            _9 = _6.f4;
            _10 = f196_NONE();
            _8 = T60_StepDownPhase::v1(_9, _10);
            _4.cast::<T60_StepDownPhase>().write(_8);
            break 'b0;
        }
    }
    _11 = T29_BbrState::v1();
    _0.wrapping_add(rt::pick(1564, 1588)).cast::<T29_BbrState>().write(_11);
    _12 = _0.wrapping_add(rt::pick(1192, 1216)).cast::<T27_Gain>().read();
    _0.wrapping_add(rt::pick(1152, 1176)).cast::<T27_Gain>().write(_12);
    _13 = _0.wrapping_add(rt::pick(1216, 1240)).cast::<T27_Gain>().read();
    _0.wrapping_add(rt::pick(1208, 1232)).cast::<T27_Gain>().write(_13);
    _14 = _0.wrapping_add(rt::pick(1240, 1264)).cast::<u64>().read();
    _0.wrapping_add(rt::pick(1528, 1552)).cast::<u64>().write(_14);
    return ();
}

/// `kongest::bbr3::impl-Bbr3::bound_cwnd_for_probe_rtt::promoted-0`
pub static S17_promoted_0: rt::Static<T29_BbrState> = rt::Static::new(unsafe { T29_BbrState::v3() });

/// `kongest::bbr3::impl-Bbr3::probe_rtt_cwnd`
pub unsafe fn f421_probe_rtt_cwnd(mut _0: *mut u8) -> u64 {
    let mut _1: u64;
    let mut _2: u64;
    let mut _4: *mut u8;
    let mut _5: T32_Bandwidth;
    let mut _6: T27_Gain;
    let mut _7: u64;
    let mut _8: u64;
    let mut _9: u64;
    _5 = _0.wrapping_add(rt::pick(1288, 1312)).cast::<T32_Bandwidth>().read();
    _6 = _0.wrapping_add(rt::pick(1232, 1256)).cast::<T27_Gain>().read();
    _4 = _0;
    _2 = f541_bdp_multiple(_4, _5, _6);
    _8 = _0.wrapping_add(rt::pick(1456, 1480)).cast::<u64>().read();
    _7 = f165_min(_2, _8);
    _9 = _0.wrapping_add(rt::pick(1256, 1280)).cast::<u64>().read();
    _1 = f174_max(_7, _9);
    return _1;
}

/// `kongest::bbr3::impl-Controller-for-Bbr3::on_spurious_loss::closure-1::FnOnce::call_once`
pub unsafe fn f422_call_once(mut _0: T98_closure_1, mut _1: T123_generated_f8fa5e1c5000811a) -> T1_Duration {
    let mut _2: T1_Duration;
    let mut _3: T1_Duration;
    let mut _4: T1_Duration;
    let mut _5: T1_Duration;
    let mut _6: T37_Option;
    let mut _7: *mut u8;
    _2 = _1.f0;
    _4 = _2;
    _7 = _0.f0;
    _6 = _7.cast::<T37_Option>().read();
    _5 = f576_unwrap_or(_6, _2);
    _3 = f542_min(_4, _5);
    return _3;
}

/// `core::ops::impl-Drop-for-T::drop<kongest::bbr3::impl-Controller-for-Bbr3::on_spurious_loss::closure-1<non_null>>`
#[inline]
pub unsafe fn f423_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `kongest::bbr3::ProbeBwSubstate::impl-PartialEq::eq`
#[inline]
pub unsafe fn f424_eq(mut _0: *mut u8, mut _1: *mut u8) -> bool {
    let mut _3: u32;
    let mut _4: u32;
    let mut _5: bool;
    _3 = <T30_ProbeBwSubstate as rt::Enum>::variant(_0, true);
    _4 = <T30_ProbeBwSubstate as rt::Enum>::variant(_1, true);
    _5 = _3 == _4;
    return _5;
}

/// `core::num::floats::impl-f64::max`
#[inline]
pub unsafe fn f425_max(mut _0: f64, mut _1: f64) -> f64 {
    let mut _2: f64;
    let mut _3: bool;
    let mut _4: bool;
    let mut _5: bool;
    _4 = _0 > _1;
    _5 = _1 != _1;
    _3 = _4 | _5;
    if _3 {
        _2 = _0;
    } else {
        _2 = _1;
    }
    return _2;
}

/// `core::mem::replace<core::option::Option<kongest::bbr3::BbrState>>`
#[inline]
pub unsafe fn f426_replace(mut _0: *mut u8, mut _1: T31_Option) -> T31_Option {
    let mut _2: T31_Option;
    let mut _3: *mut u8;
    let mut _4: T31_Option;
    let mut _5: *mut u8;
    let mut _6: ();
    _3 = _0;
    _5 = _3;
    _4 = _5.cast::<T31_Option>().read();
    _3.cast::<T31_Option>().write(_1);
    _6 = ();
    _2 = _4;
    return _2;
}

/// `kongest::bbr3::impl-Bbr3::reset_short_term_model`
pub unsafe fn f427_reset_short_term_model(mut _0: *mut u8) -> () {
    let mut _1: T33_Cap;
    _1 = f196_NONE();
    _0.wrapping_add(rt::pick(1272, 1296)).cast::<T33_Cap>().write(_1);
    _0.wrapping_add(rt::pick(1344, 1368)).cast::<u64>().write(18446744073709551615u64);
    return ();
}

/// `kongest::bbr3::impl-Bbr3::start_round`
pub unsafe fn f428_start_round(mut _0: *mut u8) -> () {
    let mut _1: u64;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _7: u32;
    _1 = _0.wrapping_add(rt::pick(1112, 1136)).cast::<u64>().read();
    _0.wrapping_add(rt::pick(1248, 1272)).cast::<u64>().write(_1);
    'b0: {
        'b1: {
            _2 = _0.wrapping_add(592);
            _7 = <T43_Option as rt::Enum>::variant(_2, true);
            match _7 as u32 {
                1 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _3 = _2;
            _3.wrapping_add(8).cast::<bool>().write(true);
            break 'b0;
        }
    }
    return ();
}

/// `kongest::bbr3::impl-Bbr3::send_quantum_at`
pub unsafe fn f429_send_quantum_at(mut _0: *mut u8, mut _1: f64) -> u64 {
    let mut _2: u64;
    let mut _3: u64;
    let mut _4: u64;
    let mut _5: f64;
    let mut _6: u64;
    _5 = _1 / f64::from_bits(0x408f400000000000);
    _4 = f270_to_u64(_5);
    _3 = f165_min(_4, 65536u64);
    _6 = _0.wrapping_add(rt::pick(1096, 1120)).cast::<u64>().read();
    _2 = f262_max(_3, _6);
    return _2;
}

/// `kongest::bbr3::impl-Bbr3::update_max_inflight`
pub unsafe fn f430_update_max_inflight(mut _0: *mut u8) -> () {
    let mut _1: u64;
    let mut _3: *mut u8;
    let mut _4: T32_Bandwidth;
    let mut _5: T27_Gain;
    let mut _6: u64;
    let mut _7: u64;
    let mut _8: u64;
    let mut _9: u64;
    let mut _10: *mut u8;
    _4 = _0.wrapping_add(rt::pick(1288, 1312)).cast::<T32_Bandwidth>().read();
    _5 = _0.wrapping_add(rt::pick(1208, 1232)).cast::<T27_Gain>().read();
    _3 = _0;
    _1 = f541_bdp_multiple(_3, _4, _5);
    _7 = _1;
    _8 = _0.wrapping_add(rt::pick(1304, 1328)).cast::<u64>().read();
    _6 = f168_saturating_add(_7, _8);
    _1 = _6;
    _10 = _0;
    _9 = f575_quantization_budget(_10, _1);
    _0.wrapping_add(rt::pick(1320, 1344)).cast::<u64>().write(_9);
    return ();
}

/// `kongest::bbr3::impl-Bbr3::bound_cwnd_for_model`
pub unsafe fn f431_bound_cwnd_for_model(mut _0: *mut u8) -> () {
    let mut _1: u64;
    let mut _2: u64;
    let mut _3: *mut u8;
    let mut _4: u64;
    let mut _5: *mut u8;
    let mut _6: u64;
    let mut _7: u64;
    let mut _8: u64;
    let mut _9: u64;
    let mut _10: u64;
    let mut _11: u64;
    let mut _12: u64;
    let mut _13: u64;
    let mut _14: u64;
    let mut _18: u32;
    _1 = 18446744073709551615u64;
    'b0: {
        _18 = <T29_BbrState as rt::Enum>::variant(_0.wrapping_add(rt::pick(1564, 1588)), true);
        match _18 as u32 {
            3 => {
                'b1: {
                    _3 = _0;
                    _2 = f577_inflight_with_headroom(_3);
                    _1 = _2;
                    break 'b0;
                }
            }
            2 => {
                'b2: {
                    _18 = <T30_ProbeBwSubstate as rt::Enum>::variant(_0.wrapping_add(rt::pick(1564, 1588)), true);
                    match _18 as u32 {
                        1 => {
                        }
                        _ => {
                            break 'b2;
                        }
                    }
                    _5 = _0;
                    _4 = f577_inflight_with_headroom(_5);
                    _1 = _4;
                    break 'b0;
                }
                'b3: {
                    _6 = _0.wrapping_add(rt::pick(1328, 1352)).cast::<u64>().read();
                    _1 = _6;
                    break 'b0;
                }
            }
            _ => {
            }
        }
        'b4: {
            break 'b0;
        }
    }
    _8 = _1;
    _9 = _0.wrapping_add(rt::pick(1344, 1368)).cast::<u64>().read();
    _7 = f165_min(_8, _9);
    _1 = _7;
    _11 = _1;
    _12 = _0.wrapping_add(rt::pick(1256, 1280)).cast::<u64>().read();
    _10 = f262_max(_11, _12);
    _1 = _10;
    _14 = _0.wrapping_add(rt::pick(1128, 1152)).cast::<u64>().read();
    _13 = f165_min(_14, _1);
    _0.wrapping_add(rt::pick(1128, 1152)).cast::<u64>().write(_13);
    return ();
}

/// `core::num::floats::impl-f64::or_nan`
#[inline]
pub unsafe fn f432_or_nan(mut _0: f64) -> f64 {
    let mut _1: f64;
    _1 = _0 as f64;
    return _1;
}

/// `core::num::casts::impl-FloatCast-u64-for-f64::cast`
#[inline]
pub unsafe fn f433_cast(mut _0: f64) -> u64 {
    let mut _1: u64;
    _1 = _0 as u64;
    return _1;
}

/// `kongest::pacer::impl-Pacer::delay_at_rate`
pub unsafe fn f434_delay_at_rate(mut _0: *mut u8, mut _1: u64, mut _2: u64, mut _3: u16, mut _4: T4_Instant) -> T10_Option {
    let mut _5: T10_Option;
    let mut _6: u64;
    let mut _7: u64;
    let mut _8: T26_Speed;
    let mut _9: u64;
    let mut _10: bool;
    let mut _11: u64;
    let mut _12: u64;
    let mut _13: u64;
    let mut _14: u64;
    let mut _15: u64;
    let mut _16: u64;
    let mut _17: u64;
    let mut _18: T22_Option;
    let mut _19: u128;
    let mut _20: *mut u8;
    let mut _21: ();
    let mut _22: u64;
    let mut _23: bool;
    let mut _24: bool;
    let mut _25: u64;
    let mut _26: u64;
    let mut _27: T10_Option;
    let mut _28: T4_Instant;
    let mut _29: *mut u8;
    _6 = f174_max(_1, 1u64);
    _7 = f490_rate_capacity(_6, _3);
    _11 = _0.cast::<u64>().read();
    _10 = _7 != _11;
    if _10 {
        _0.cast::<u64>().write(_7);
        _13 = _0.cast::<u64>().read();
        _14 = _0.wrapping_add(32).cast::<u64>().read();
        _12 = f436_min(_13, _14);
        _0.wrapping_add(32).cast::<u64>().write(_12);
        _16 = _0.cast::<u64>().read();
        _17 = _0.wrapping_add(40).cast::<u64>().read();
        _15 = f436_min(_16, _17);
        _0.wrapping_add(40).cast::<u64>().write(_15);
    }
    _18 = T22_Option::v0();
    _0.wrapping_add(8).cast::<T22_Option>().write(_18);
    _19 = f296_from(_6);
    _8 = T26_Speed { a0: [], f0: _19, a1: [], f1: 1000000000u128 };
    _20 = _0;
    _21 = f440_earn(_20, _4, _8);
    _22 = _0.cast::<u64>().read();
    _9 = f165_min(_2, _22);
    'b0: {
        'b1: {
            _25 = _0.wrapping_add(40).cast::<u64>().read();
            _23 = _25 == 0u64;
            if _23 {
            } else {
                break 'b1;
            }
            _26 = _0.wrapping_add(32).cast::<u64>().read();
            _24 = _26 >= _9;
            if _24 {
            } else {
                break 'b1;
            }
            _27 = T10_Option::v0();
            return _27;
        }
    }
    _29 = _0;
    _28 = f441_release(_29, _9, _8);
    _5 = T10_Option::v1(_28);
    return _5;
}

/// `core::option::Option::impl-PartialEq::eq<kongest::pacer::WindowInputs, impl kongest::pacer::WindowInputs::impl-PartialEq>`
#[inline]
pub unsafe fn f435_eq(mut _0: *mut u8, mut _1: *mut u8) -> bool {
    let mut _2: bool;
    let mut _3: u32;
    let mut _4: u32;
    let mut _5: bool;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _11: u32;
    _3 = <T22_Option as rt::Enum>::variant(_0, true);
    _4 = <T22_Option as rt::Enum>::variant(_1, true);
    _5 = _3 == _4;
    if _5 {
    } else {
        return false;
    }
    _11 = <T22_Option as rt::Enum>::variant(_0, true);
    match _11 as u32 {
        1 => {
            _6 = _0.wrapping_add(8);
            _7 = _1.wrapping_add(8);
            _2 = f578_eq(_6, _7);
            if _2 {
            } else {
                return false;
            }
            return true;
        }
        _ => {
            return true;
        }
    }
    rt::unreachable()
}

/// `core::cmp::impl-u64::min`
#[inline]
pub unsafe fn f436_min(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64;
    _2 = Ord::min(_0, _1);
    return _2;
}

/// `core::convert::impl-From-u32-for-u64::from`
#[inline]
pub unsafe fn f437_from(mut _0: u32) -> u64 {
    let mut _1: u64;
    _1 = _0 as u64;
    return _1;
}

/// `core::time::impl-Duration::as_nanos`
#[inline]
pub unsafe fn f438_as_nanos(mut _0: *mut u8) -> u128 {
    let mut _1: u128;
    let mut _2: u128;
    let mut _3: u128;
    let mut _4: u128;
    let mut _5: u32;
    let mut _6: u64;
    _6 = _0.cast::<u64>().read();
    _3 = _6 as u128;
    _2 = rt::Int::mul(_3, 1000000000u128);
    _5 = f579_subsec_nanos(_0);
    _4 = _5 as u128;
    _1 = rt::Int::add(_2, _4);
    return _1;
}

/// `core::num::unsigned::arithmetic::impl-u128::saturating_mul`
#[inline]
pub unsafe fn f439_saturating_mul(mut _0: u128, mut _1: u128) -> u128 {
    let mut _2: u128;
    let mut _3: u128;
    let mut _4: bool;
    let mut _5: T142_generated_5515cc7a453fbe40;
    _5 = f580_overflowing_mul_u128(_0, _1);
    _3 = _5.f0;
    _4 = _5.f1;
    if _4 {
        _2 = !0u128;
    } else {
        _2 = _3;
    }
    return _2;
}

/// `kongest::pacer::impl-Pacer::earn`
pub unsafe fn f440_earn(mut _0: *mut u8, mut _1: T4_Instant, mut _2: T26_Speed) -> () {
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: u64;
    let mut _6: u64;
    let mut _7: T26_Speed;
    let mut _8: T25_Option;
    let mut _9: T1_Duration;
    let mut _10: *mut u8;
    let mut _11: T4_Instant;
    let mut _12: u64;
    let mut _13: u64;
    let mut _14: u64;
    let mut _15: *mut u8;
    let mut _16: ();
    let mut _17: bool;
    let mut _18: bool;
    let mut _19: u64;
    let mut _20: u64;
    let mut _21: bool;
    let mut _22: *mut u8;
    let mut _23: *mut u8;
    let mut _24: *mut u8;
    let mut _25: T25_Option;
    let mut _26: T24_Refill;
    let mut _27: T4_Instant;
    let mut _28: T4_Instant;
    let mut _29: T25_Option;
    let mut _30: T4_Instant;
    {
        let mut storage = core::mem::MaybeUninit::<T4_Instant>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        _3.cast::<T4_Instant>().write(_1);
        _4 = _0.wrapping_add(48);
        _8 = _4.wrapping_add(16).cast::<T25_Option>().read();
        _7 = f581_unwrap_or(_8, _2);
        _10 = _3;
        _11 = _4.cast::<T4_Instant>().read();
        _9 = f285_saturating_duration_since(_10, _11);
        _5 = f582_earned(_7, _9);
        _12 = _4.wrapping_add(64).cast::<u64>().read();
        _6 = f227_saturating_sub(_5, _12);
        _14 = _4.wrapping_add(64).cast::<u64>().read();
        _13 = f174_max(_14, _5);
        _4.wrapping_add(64).cast::<u64>().write(_13);
        _15 = _0;
        _16 = f583_credit(_15, _6);
        'b0: {
            'b1: {
                'b2: {
                    'b3: {
                        _19 = _0.wrapping_add(32).cast::<u64>().read();
                        _20 = _0.cast::<u64>().read();
                        _17 = _19 == _20;
                        if _17 {
                        } else {
                            break 'b3;
                        }
                        break 'b2;
                    }
                    {
                        let mut storage = core::mem::MaybeUninit::<T25_Option>::uninit();
                        _24 = (&raw mut storage).cast::<u8>();
                        _22 = _0.wrapping_add(64);
                        _25 = T25_Option::v1(_2);
                        _24.cast::<T25_Option>().write(_25);
                        _23 = _24;
                        _21 = f584_eq(_22, _23);
                        _18 = !_21;
                    }
                    if _18 {
                    } else {
                        break 'b1;
                    }
                }
                _28 = _3.cast::<T4_Instant>().read();
                _30 = _0.wrapping_add(48).cast::<T4_Instant>().read();
                _27 = f232_max(_28, _30);
                _29 = T25_Option::v1(_2);
                _26 = T24_Refill { f0: _27, f1: _29, f2: 0u64 };
                _0.wrapping_add(48).cast::<T24_Refill>().write(_26);
                break 'b0;
            }
        }
        return ();
    }
    rt::unreachable()
}

/// `kongest::pacer::impl-Pacer::release`
pub unsafe fn f441_release(mut _0: *mut u8, mut _1: u64, mut _2: T26_Speed) -> T4_Instant {
    let mut _3: T4_Instant;
    let mut _4: u64;
    let mut _5: u64;
    let mut _6: u64;
    let mut _7: u64;
    let mut _8: *mut u8;
    let mut _9: T1_Duration;
    let mut _10: T26_Speed;
    let mut _11: u64;
    let mut _12: u64;
    _6 = _0.wrapping_add(32).cast::<u64>().read();
    _5 = f227_saturating_sub(_1, _6);
    _7 = _0.wrapping_add(40).cast::<u64>().read();
    _4 = f168_saturating_add(_5, _7);
    _8 = _0.wrapping_add(48);
    _10 = _2;
    _12 = _0.wrapping_add(112).cast::<u64>().read();
    _11 = f168_saturating_add(_12, _4);
    _9 = f585_until(_10, _11);
    _3 = f586_saturating_add(_8, _9);
    return _3;
}

/// `kongest::bbr3::impl-CycleMax::max`
pub unsafe fn f442_max(mut _0: *mut u8) -> T32_Bandwidth {
    let mut _1: T32_Bandwidth;
    let mut _2: T32_Bandwidth;
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: T32_Bandwidth;
    let mut _12: *mut u8;
    _3 = 0usize;
    _12 = _0.cast::<T32_Bandwidth>().wrapping_add(_3).cast::<u8>();
    _2 = _12.cast::<T32_Bandwidth>().read();
    _4 = 1usize;
    _12 = _0.cast::<T32_Bandwidth>().wrapping_add(_4).cast::<u8>();
    _5 = _12.cast::<T32_Bandwidth>().read();
    _1 = f399_max(_2, _5);
    return _1;
}

/// `core::num::floats::impl-f64::min`
#[inline]
pub unsafe fn f443_min(mut _0: f64, mut _1: f64) -> f64 {
    let mut _2: f64;
    let mut _3: bool;
    let mut _4: bool;
    let mut _5: bool;
    _4 = _0 < _1;
    _5 = _1 != _1;
    _3 = _4 | _5;
    if _3 {
        _2 = _0;
    } else {
        _2 = _1;
    }
    return _2;
}

/// `core::option::impl-Option-T::is_some<core::time::Duration>`
#[inline]
pub unsafe fn f444_is_some(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _5: u32;
    _5 = <T37_Option as rt::Enum>::variant(_0, true);
    match _5 as u32 {
        1 => {
            _1 = true;
        }
        0 => {
            _1 = false;
        }
        _ => {
            rt::unreachable();
        }
    }
    return _1;
}

/// `kongest::float::impl-Bandwidth::during`
pub unsafe fn f445_during(mut _0: T32_Bandwidth, mut _1: T1_Duration) -> f64 {
    let mut _2: f64;
    let mut _3: f64;
    let mut _4: f64;
    _3 = _0.f0;
    _4 = f406_seconds(_1);
    _2 = _3 * _4;
    return _2;
}

/// `kongest::float::impl-Bandwidth::share_under`
pub unsafe fn f446_share_under(mut _0: T32_Bandwidth, mut _1: T32_Bandwidth) -> f64 {
    let mut _2: f64;
    let mut _3: bool;
    let mut _4: f64;
    let mut _5: f64;
    let mut _6: f64;
    let mut _7: f64;
    let mut _8: f64;
    _4 = _0.f0;
    _3 = _4 > f64::from_bits(0x0);
    if _3 {
        _6 = _0.f0;
        _7 = _1.f0;
        _5 = f443_min(_6, _7);
        _8 = _0.f0;
        _2 = _5 / _8;
    } else {
        _2 = f64::from_bits(0x3ff0000000000000);
    }
    return _2;
}

/// `kongest::bbr3::impl-Bbr3::offload_budget_at`
pub unsafe fn f447_offload_budget_at(mut _0: *mut u8, mut _1: u64, mut _2: T32_Bandwidth) -> u64 {
    let mut _3: u64;
    let mut _4: u64;
    let mut _5: u64;
    let mut _6: u64;
    let mut _7: u64;
    let mut _8: u64;
    let mut _9: f64;
    let mut _10: f64;
    let mut _11: T32_Bandwidth;
    let mut _12: T1_Duration;
    _7 = _0.wrapping_add(rt::pick(1536, 1560)).cast::<u64>().read();
    _8 = _0.wrapping_add(rt::pick(1096, 1120)).cast::<u64>().read();
    _4 = f587_saturating_mul(_7, _8);
    _11 = _2;
    _12 = _0.wrapping_add(rt::pick(1080, 1104)).cast::<T1_Duration>().read();
    _10 = f445_during(_11, _12);
    _9 = f269_round(_10);
    _5 = f270_to_u64(_9);
    _6 = f165_min(_4, _5);
    _3 = f168_saturating_add(_1, _6);
    return _3;
}

/// `alloc::alloc::allocate_one<std::sync::arc::ArcInner<kongest::cubic::Config>>`
pub unsafe fn f448_allocate_one() -> *mut u8 {
    let mut _0: *mut u8;
    let mut _1: *mut u8;
    let mut _2: usize;
    let mut _3: usize;
    _2 = size_of::<T124_ArcInner>();
    _3 = align_of::<T124_ArcInner>();
    _1 = f483_allocate_bytes(_2, _3);
    _0 = _1;
    return _0;
}

/// `kongest::cubic::Config::impl-Drop::drop`
#[inline]
pub unsafe fn f449_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `std::sync::arc::counts::impl-Observer-T::release<kongest::cubic::Config>`
#[inline(never)]
pub unsafe fn f450_release(mut _0: T125_Observer) -> () {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _3: ();
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: *mut u8;
    let mut _7: ();
    let mut _8: bool;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _11: usize;
    let mut _12: ();
    _1 = _0.f0;
    _3 = ();
    _2 = _1;
    _6 = _2.wrapping_add(rt::pick(4, 8));
    _5 = core::sync::atomic::AtomicUsize::from_ptr(_6.cast()).load(core::sync::atomic::Ordering::SeqCst);
    _4 = _5 == 1usize;
    if _4 {
        _7 = f588_deallocate_one(_1);
        return ();
    }
    _10 = _2.wrapping_add(rt::pick(4, 8));
    _11 = !0usize;
    _9 = core::sync::atomic::AtomicUsize::from_ptr(_10.cast()).fetch_add(_11, core::sync::atomic::Ordering::SeqCst);
    _8 = _9 == 1usize;
    if _8 {
        _12 = f588_deallocate_one(_1);
    }
    return ();
}

/// `kio::clock::Instant::impl-PartialOrd::partial_cmp`
#[inline]
pub unsafe fn f451_partial_cmp(mut _0: *mut u8, mut _1: *mut u8) -> T106_Option {
    let mut _2: T106_Option;
    let mut _3: bool;
    let mut _4: T107_Ordering;
    let mut _5: bool;
    let mut _6: T107_Ordering;
    let mut _7: T107_Ordering;
    let mut _8: u64;
    let mut _9: u64;
    let mut _10: u64;
    let mut _11: u64;
    _8 = _0.cast::<u64>().read();
    _9 = _1.cast::<u64>().read();
    _3 = _8 < _9;
    if _3 {
        _4 = T107_Ordering::v0();
        _2 = T106_Option::v1(_4);
        return _2;
    }
    _10 = _0.cast::<u64>().read();
    _11 = _1.cast::<u64>().read();
    _5 = _10 > _11;
    if _5 {
        _6 = T107_Ordering::v2();
        _2 = T106_Option::v1(_6);
        return _2;
    }
    _7 = T107_Ordering::v1();
    _2 = T106_Option::v1(_7);
    return _2;
}

/// `core::time::impl-Duration::checked_add`
#[inline]
pub unsafe fn f452_checked_add(mut _0: T1_Duration, mut _1: T1_Duration) -> T37_Option {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: T37_Option;
    let mut _5: bool;
    let mut _6: u64;
    let mut _7: u64;
    let mut _8: u64;
    let mut _9: T37_Option;
    let mut _10: u64;
    let mut _11: u64;
    let mut _12: u64;
    let mut _13: u64;
    let mut _14: u32;
    let mut _15: *mut u8;
    let mut _16: u64;
    let mut _17: u32;
    let mut _18: *mut u8;
    let mut _19: u64;
    {
        let mut storage = core::mem::MaybeUninit::<T1_Duration>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T1_Duration>::uninit();
            _3 = (&raw mut storage).cast::<u8>();
            _2.cast::<T1_Duration>().write(_0);
            _3.cast::<T1_Duration>().write(_1);
            _6 = _3.cast::<u64>().read();
            _8 = _2.cast::<u64>().read();
            _7 = !_8;
            _5 = _6 > _7;
            if _5 {
                _9 = T37_Option::v0();
                return _9;
            }
            _11 = _2.cast::<u64>().read();
            _19 = _3.cast::<u64>().read();
            _10 = rt::Int::add(_11, _19);
            _15 = _2;
            _14 = f579_subsec_nanos(_15);
            _13 = _14 as u64;
            _18 = _3;
            _17 = f579_subsec_nanos(_18);
            _16 = _17 as u64;
            _12 = rt::Int::add(_13, _16);
            _4 = f157_carried(_10, _12);
            return _4;
        }
    }
    rt::unreachable()
}

/// `core::time::impl-Duration::MAX`
#[inline]
pub unsafe fn f453_MAX() -> T1_Duration {
    let mut _0: T1_Duration;
    let mut _1: u32;
    _1 = rt::Int::sub(1000000000u32, 1u32);
    _0 = T1_Duration { f0: 18446744073709551615u64, f1: _1 };
    return _0;
}

/// `core::cmp::scalars::impl-PartialOrd-for-u64::partial_cmp`
#[inline]
pub unsafe fn f454_partial_cmp(mut _0: *mut u8, mut _1: *mut u8) -> T106_Option {
    let mut _2: T106_Option;
    let mut _3: u64;
    let mut _4: u64;
    let mut _5: T113_generated_5515cc7a453fbe40;
    let mut _6: u64;
    let mut _7: u64;
    let mut _8: bool;
    let mut _9: T107_Ordering;
    let mut _10: bool;
    let mut _11: T107_Ordering;
    let mut _12: T107_Ordering;
    _6 = _0.cast::<u64>().read();
    _7 = _1.cast::<u64>().read();
    _5 = T113_generated_5515cc7a453fbe40 { f0: _6, f1: _7 };
    _3 = _5.f0;
    _4 = _5.f1;
    _8 = _3 < _4;
    if _8 {
        _9 = T107_Ordering::v0();
        _2 = T106_Option::v1(_9);
    } else {
        _10 = _4 < _3;
        if _10 {
            _11 = T107_Ordering::v2();
            _2 = T106_Option::v1(_11);
        } else {
            _12 = T107_Ordering::v1();
            _2 = T106_Option::v1(_12);
        }
    }
    return _2;
}

/// `core::ops::impl-Drop-for-T::drop<u64>`
#[inline]
pub unsafe fn f455_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `kongest::cubic::impl-State::cubic_k`
pub unsafe fn f456_cubic_k(mut _0: *mut u8, mut _1: u64) -> f64 {
    let mut _2: f64;
    let mut _3: f64;
    let mut _4: f64;
    let mut _5: f64;
    let mut _6: f64;
    let mut _7: f64;
    let mut _8: f64;
    _4 = _0.wrapping_add(8).cast::<f64>().read();
    _5 = f184_to_f64(_1);
    _3 = _4 / _5;
    _8 = f64::from_bits(0x3ff0000000000000) - f64::from_bits(0x3fe6666666666666);
    _7 = _3 * _8;
    _6 = _7 / f64::from_bits(0x3fd999999999999a);
    _2 = f589_cbrt_nearest(_6);
    return _2;
}

/// `core::mem::replace<core::option::Option<kongest::cubic::State>>`
#[inline]
pub unsafe fn f457_replace(mut _0: *mut u8, mut _1: T68_Option) -> T68_Option {
    let mut _2: T68_Option;
    let mut _3: *mut u8;
    let mut _4: T68_Option;
    let mut _5: *mut u8;
    let mut _6: ();
    _3 = _0;
    _5 = _3;
    _4 = _5.cast::<T68_Option>().read();
    _3.cast::<T68_Option>().write(_1);
    _6 = ();
    _2 = _4;
    return _2;
}

/// `kongest::pacer::payload::Reservation::impl-Clone::clone`
#[inline]
pub unsafe fn f458_clone(mut _0: *mut u8) -> T72_Reservation {
    let mut _1: *mut u8;
    let mut _2: u64;
    let mut _3: *mut u8;
    let mut _4: u128;
    let mut _5: T72_Reservation;
    _1 = _0.wrapping_add(16);
    _2 = f161_clone(_1);
    _3 = _0;
    _4 = f299_clone(_3);
    _5 = T72_Reservation { f0: _2, a1: [], f1: _4 };
    return _5;
}

/// `core::mem::replace<core::option::Option<kongest::pacer::payload::Reservation>>`
#[inline]
pub unsafe fn f459_replace(mut _0: *mut u8, mut _1: T71_Option) -> T71_Option {
    let mut _2: T71_Option;
    let mut _3: *mut u8;
    let mut _4: T71_Option;
    let mut _5: *mut u8;
    let mut _6: ();
    _3 = _0;
    _5 = _3;
    _4 = _5.cast::<T71_Option>().read();
    _3.cast::<T71_Option>().write(_1);
    _6 = ();
    _2 = _4;
    return _2;
}

/// `kongest::pacer::payload::impl-Pacer::ready_at::closure-1::FnOnce::call_once`
pub unsafe fn f460_call_once(mut _0: T101_closure_1, mut _1: T121_generated_f8fa5e1c5000811a) -> bool {
    let mut _2: *mut u8;
    let mut _3: bool;
    let mut _4: u64;
    let mut _5: u64;
    let mut _6: *mut u8;
    _2 = _1.f0;
    _4 = _2.wrapping_add(16).cast::<u64>().read();
    _6 = _0.f0;
    _5 = _6.cast::<u64>().read();
    _3 = _4 != _5;
    return _3;
}

/// `core::ops::impl-Drop-for-T::drop<kongest::pacer::payload::impl-Pacer::ready_at::closure-1<non_null>>`
#[inline]
pub unsafe fn f461_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `kongest::pacer::payload::impl-Pacer::ready_at::closure-2::FnOnce::call_once`
pub unsafe fn f462_call_once(mut _0: T102_closure_2, mut _1: T121_generated_f8fa5e1c5000811a) -> u128 {
    let mut _2: *mut u8;
    let mut _3: u128;
    _2 = _1.f0;
    _3 = _2.cast::<u128>().read();
    return _3;
}

/// `core::ops::impl-Drop-for-T::drop<kongest::pacer::payload::impl-Pacer::ready_at::closure-2>`
#[inline]
pub unsafe fn f463_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `core::ops::impl-Drop-for-T::drop<u128>`
#[inline]
pub unsafe fn f464_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `core::num::unsigned::dividing::impl-u128::div_euclid`
#[inline]
pub unsafe fn f465_div_euclid(mut _0: u128, mut _1: u128) -> u128 {
    let mut _2: u128;
    let mut _3: bool;
    let mut _4: T87_RefStr;
    let mut _5: *mut u8;
    let mut _6: T86_RefSlice;
    let mut _7: T89_generated_7f443bcd057b90f4;
    let mut _8: T88_Location;
    let mut _11: usize;
    _3 = _1 == 0u128;
    if _3 {
        _5 = S30_string_0.get();
        _11 = 25usize;
        _6 = T86_RefSlice { f0: _5, f1: _11 };
        _4 = T87_RefStr { f0: _6 };
        _8 = T88_Location::v0();
        _7 = f158_abort(_4, _8);
        rt::unreachable();
    }
    _2 = f590_over(_0, _1);
    return _2;
}

/// `core::num::overflow::impl-Overflow-for-u128::overflow`
#[inline]
pub unsafe fn f466_overflow(mut _0: u128) -> T104_TryFromIntError {
    let mut _1: T104_TryFromIntError;
    let mut _2: T105_IntErrorKind;
    _2 = T105_IntErrorKind::v2();
    _1 = T104_TryFromIntError { f0: _2 };
    return _1;
}

/// `core::ops::impl-Drop-for-T::drop<core::num::TryFromIntError>`
#[inline]
pub unsafe fn f467_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `core::ops::impl-Drop-for-T::drops_nothing<kongest::Lost>`
#[inline]
pub unsafe fn f468_drops_nothing() -> bool {
    let mut _0: bool;
    _0 = true;
    return _0;
}

/// `core::ops::impl-Drop-for-T::drop<kongest::Lost>`
#[inline]
pub unsafe fn f469_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `alloc::alloc::impl-Allocator-for-Global::deallocate`
#[inline]
pub unsafe fn f470_deallocate(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> () {
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: ();
    _5 = S31_LEDGER.get();
    _4 = _5;
    _6 = f591_give_back(_1, _2, _3);
    return ();
}

/// `kongest::bbr3::delay::Detector::impl-Drop::drop`
#[inline]
pub unsafe fn f471_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0.wrapping_add(144);
    _5 = f592_drop(_1);
    _1 = _0.wrapping_add(rt::pick(192, 208));
    _5 = f377_drop(_1);
    return ();
}

/// `core::panicking::bytes_of`
pub unsafe fn f472_bytes_of(mut _0: *mut u8) -> [u8; 256] {
    let mut _1: [u8; 256];
    let mut _2: *mut u8;
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: T143_generated_2ddfb47c19085556;
    let mut _6: [u8; 256];
    let mut _7: [u8; 256];
    let mut _8: bool;
    let mut _9: usize;
    let mut _10: T128_MutSlice;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: usize;
    let mut _14: T86_RefSlice;
    let mut _15: *mut u8;
    let mut _16: *mut u8;
    let mut _17: *mut u8;
    let mut _18: usize;
    let mut _19: u64;
    let mut _20: [u8; 8];
    let mut _23: usize;
    let mut _27: *mut u8;
    {
        let mut storage = core::mem::MaybeUninit::<[u8; 256]>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _6 = [0u8; 256];
        _5 = T143_generated_2ddfb47c19085556 { f0: _6, f1: 0usize, f2: 0usize };
        _7 = _5.f0;
        _2.cast::<[u8; 256]>().write(_7);
        _3 = _5.f1;
        _4 = _5.f2;
        'b0: {
            'l1: loop {
                _8 = _4 < 32usize;
                if _8 {
                    {
                        let mut storage = core::mem::MaybeUninit::<[u8; 8]>::uninit();
                        _17 = (&raw mut storage).cast::<u8>();
                        _12 = _2;
                        _11 = _12;
                        _23 = 256usize;
                        _10 = T128_MutSlice { f0: _11, f1: _23 };
                        _13 = _3;
                        _18 = _4;
                        _27 = _0.cast::<u64>().wrapping_add(_18).cast::<u8>();
                        _19 = _27.cast::<u64>().read();
                        _20 = f593_to_le_bytes(_19);
                        _17.cast::<[u8; 8]>().write(_20);
                        _16 = _17;
                        _15 = _16;
                        _23 = 8usize;
                        _14 = T86_RefSlice { f0: _15, f1: _23 };
                        _9 = f474_append(_10, _13, _14);
                        _3 = _9;
                    }
                    _4 = rt::Int::add(_4, 1usize);
                } else {
                    break 'b0;
                }
            }
        }
        _1 = _2.cast::<[u8; 256]>().read();
    }
    return _1;
}

/// `core::slice::impl-RefSlice-a-T::split_at<u8>`
#[inline]
pub unsafe fn f473_split_at(mut _0: T86_RefSlice, mut _1: usize) -> T129_generated_5515cc7a453fbe40 {
    let mut _2: T129_generated_5515cc7a453fbe40;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: T86_RefSlice;
    let mut _7: T86_RefSlice;
    let mut _8: T86_RefSlice;
    let mut _9: T86_RefSlice;
    let mut _10: *mut u8;
    let mut _11: usize;
    let mut _12: *mut u8;
    let mut _14: usize;
    _3 = _0.f0;
    _4 = _0.f1;
    _5 = f594_element(_3, _1);
    _7 = T86_RefSlice { f0: _3, f1: _1 };
    _14 = _7.f1;
    _12 = _7.f0;
    _6 = T86_RefSlice { f0: _12, f1: _14 };
    _10 = _5;
    _11 = rt::Int::sub(_4, _1);
    _9 = T86_RefSlice { f0: _10, f1: _11 };
    _14 = _9.f1;
    _12 = _9.f0;
    _8 = T86_RefSlice { f0: _12, f1: _14 };
    _2 = T129_generated_5515cc7a453fbe40 { f0: _6, f1: _8 };
    return _2;
}

/// `core::panicking::append`
pub unsafe fn f474_append(mut _0: T128_MutSlice, mut _1: usize, mut _2: T86_RefSlice) -> usize {
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: bool;
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: usize;
    let mut _11: T86_RefSlice;
    let mut _12: u8;
    let mut _13: usize;
    let mut _14: usize;
    let mut _15: *mut u8;
    let mut _17: usize;
    let mut _21: *mut u8;
    _4 = 0usize;
    'b0: {
        'l1: loop {
            'b2: {
                'b3: {
                    _7 = _4;
                    _8 = f476_len(_2);
                    _5 = _7 < _8;
                    if _5 {
                    } else {
                        break 'b3;
                    }
                    _9 = _1;
                    _17 = _0.f1;
                    _15 = _0.f0;
                    _11 = T86_RefSlice { f0: _15, f1: _17 };
                    _10 = f476_len(_11);
                    _6 = _9 < _10;
                    if _6 {
                    } else {
                        break 'b3;
                    }
                    _13 = _4;
                    _17 = _2.f1;
                    _15 = _2.f0;
                    _17 = rt::Int::sub(_17, _13);
                    _17 = rt::Int::sub(_17, 1usize);
                    _21 = _15.wrapping_add(_13);
                    _12 = _21.read();
                    _14 = _1;
                    _17 = _0.f1;
                    _15 = _0.f0;
                    _17 = rt::Int::sub(_17, _14);
                    _17 = rt::Int::sub(_17, 1usize);
                    _21 = _15.wrapping_add(_14);
                    _21.write(_12);
                    _4 = rt::Int::add(_4, 1usize);
                    _1 = rt::Int::add(_1, 1usize);
                    break 'b2;
                }
                break 'b0;
            }
        }
    }
    _3 = _1;
    return _3;
}

/// `core::panicking::append_number`
pub unsafe fn f475_append_number(mut _0: T128_MutSlice, mut _1: usize, mut _2: u64) -> usize {
    let mut _3: usize;
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: T86_RefSlice;
    let mut _7: T144_generated_5515cc7a453fbe40;
    let mut _8: [u8; 11];
    let mut _9: [u8; 11];
    let mut _10: bool;
    let mut _11: bool;
    let mut _12: bool;
    let mut _13: u8;
    let mut _14: u8;
    let mut _15: u64;
    let mut _16: usize;
    let mut _17: *mut u8;
    let mut _18: *mut u8;
    let mut _20: T128_MutSlice;
    let mut _21: T86_RefSlice;
    let mut _22: *mut u8;
    let mut _23: T86_RefSlice;
    let mut _24: usize;
    let mut _25: T129_generated_5515cc7a453fbe40;
    let mut _26: *mut u8;
    let mut _28: usize;
    let mut _32: *mut u8;
    {
        let mut storage = core::mem::MaybeUninit::<[u8; 11]>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _8 = [58u8; 11];
        _7 = T144_generated_5515cc7a453fbe40 { f0: _8, f1: 11usize };
        _9 = _7.f0;
        _4.cast::<[u8; 11]>().write(_9);
        _5 = _7.f1;
        'b0: {
            'l1: loop {
                'b2: {
                    'b3: {
                        _10 = _5 > 1usize;
                        if _10 {
                        } else {
                            break 'b3;
                        }
                        'b4: {
                            'b5: {
                                _11 = _2 > 0u64;
                                if _11 {
                                } else {
                                    break 'b5;
                                }
                                break 'b4;
                            }
                            _12 = _5 == 11usize;
                            if _12 {
                            } else {
                                break 'b3;
                            }
                        }
                        _5 = rt::Int::sub(_5, 1usize);
                        _15 = rt::Int::rem(_2, 10u64);
                        _14 = rt::exact!(_15, u64, u8);
                        _13 = rt::Int::add(48u8, _14);
                        _16 = _5;
                        _32 = _4.wrapping_add(_16);
                        _32.write(_13);
                        _2 = rt::Int::div(_2, 10u64);
                        break 'b2;
                    }
                    break 'b0;
                }
            }
        }
        _18 = _4;
        _17 = _18;
        _28 = 11usize;
        _6 = T86_RefSlice { f0: _17, f1: _28 };
        {
            let mut storage = core::mem::MaybeUninit::<T129_generated_5515cc7a453fbe40>::uninit();
            _22 = (&raw mut storage).cast::<u8>();
            _23 = _6;
            _24 = rt::Int::sub(_5, 1usize);
            _25 = f473_split_at(_23, _24);
            _22.cast::<T129_generated_5515cc7a453fbe40>().write(_25);
            _28 = _22.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
            _26 = rt::non_null(_22.wrapping_add(rt::pick(8, 16)).cast::<*mut u8>().read());
            _21 = T86_RefSlice { f0: _26, f1: _28 };
            _28 = _0.f1;
            _26 = _0.f0;
            _20 = T128_MutSlice { f0: _26, f1: _28 };
            _3 = f474_append(_20, _1, _21);
        }
    }
    return _3;
}

/// `core::slice::impl-RefSlice-a-T-3::len<u8>`
#[inline]
pub unsafe fn f476_len(mut _0: T86_RefSlice) -> usize {
    let mut _1: usize;
    _1 = _0.f1;
    return _1;
}

/// `core::panicking::abort_at::string-0`
pub static S18_string_0: rt::Static<[u8; 8]> = rt::Static::new(unsafe { *b"panicked" });

/// `core::str::impl-RefStr-a::as_bytes`
#[inline]
pub unsafe fn f477_as_bytes(mut _0: T87_RefStr) -> T86_RefSlice {
    let mut _1: *mut u8;
    let mut _2: T86_RefSlice;
    let mut _3: T86_RefSlice;
    let mut _4: *mut u8;
    let mut _6: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T87_RefStr>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<T87_RefStr>().write(_0);
        _6 = _1.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
        _4 = rt::non_null(_1.cast::<*mut u8>().read());
        _3 = T86_RefSlice { f0: _4, f1: _6 };
        _6 = _3.f1;
        _4 = _3.f0;
        _2 = T86_RefSlice { f0: _4, f1: _6 };
        return _2;
    }
    rt::unreachable()
}

/// `core::panicking::abort_at::string-1`
pub static S19_string_1: rt::Static<[u8; 2]> = rt::Static::new(unsafe { *b": " });

/// `core::panicking::abort_at::string-2`
pub static S20_string_2: rt::Static<[u8; 4]> = rt::Static::new(unsafe { *b" at " });

/// `core::panicking::abort_at::string-3`
pub static S21_string_3: rt::Static<[u8; 2]> = rt::Static::new(unsafe { *b":\n" });

/// `core::panicking::abort_at::string-4`
pub static S22_string_4: rt::Static<[u8; 1]> = rt::Static::new(unsafe { *b"\n" });

/// `core::panicking::report`
pub unsafe fn f478_report(mut _0: T86_RefSlice) -> T89_generated_7f443bcd057b90f4 {
    let mut _1: T89_generated_7f443bcd057b90f4;
    let mut _2: isize;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: usize;
    _4 = _0.f0;
    _3 = _4;
    _5 = _0.f1;
    _2 = rt::write(2, _3, _5);
    rt::abort();
    return _1;
}

/// `core::process::abort`
pub unsafe fn f479_abort() -> T89_generated_7f443bcd057b90f4 {
    let mut _0: T89_generated_7f443bcd057b90f4;
    rt::abort();
    return _0;
}

/// `core::ops::impl-Drop-for-T::drop<kio::clock::Instant>`
#[inline]
pub unsafe fn f480_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `alloc::vec::buffer::resize<alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline(never)]
pub unsafe fn f481_resize(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize, mut _4: usize, mut _5: usize) -> T130_Result {
    let mut _6: T130_Result;
    let mut _7: bool;
    let mut _8: bool;
    let mut _9: bool;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: bool;
    let mut _13: T130_Result;
    let mut _14: T131_AllocError;
    let mut _15: bool;
    let mut _16: bool;
    let mut _17: usize;
    let mut _18: T130_Result;
    let mut _19: T131_AllocError;
    let mut _20: bool;
    let mut _21: T130_Result;
    let mut _22: usize;
    let mut _23: usize;
    let mut _24: usize;
    _8 = _3 > 32768usize;
    _9 = _4 > 32768usize;
    _7 = _8 | _9;
    if _7 {
        _11 = !0usize;
        _10 = rt::Int::shr(_11, 1i32 as u64);
        _12 = _3 > _10;
        if _12 {
            _14 = T131_AllocError {  };
            _13 = T130_Result::v1(_14);
            return _13;
        }
        _15 = _4 != 0usize;
        if _15 {
            _17 = rt::Int::div(_10, _4);
            _16 = _3 > _17;
            if _16 {
                _19 = T131_AllocError {  };
                _18 = T130_Result::v1(_19);
                return _18;
            }
        }
    }
    _20 = _2 == 0usize;
    if _20 {
        _22 = rt::Int::mul(_3, _4);
        _21 = f595_allocate(_0, _22, _5);
        return _21;
    }
    _23 = rt::Int::mul(_2, _4);
    _24 = rt::Int::mul(_3, _4);
    _6 = f596_reallocate(_0, _1, _23, _24, _5);
    return _6;
}

/// `alloc::alloc::out_of_memory`
#[inline(never)]
pub unsafe fn f482_out_of_memory() -> T89_generated_7f443bcd057b90f4 {
    let mut _0: T89_generated_7f443bcd057b90f4;
    rt::abort();
    return _0;
}

/// `alloc::alloc::allocate_bytes`
#[inline]
pub unsafe fn f483_allocate_bytes(mut _0: usize, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T130_Result;
    let mut _6: *mut u8;
    let mut _7: T89_generated_7f443bcd057b90f4;
    let mut _11: u32;
    _4 = S31_LEDGER.get();
    _3 = _4;
    _5 = f597_take(_0, _1);
    _11 = rt::Enum::variant_of(&_5);
    match _11 as u32 {
        0 => {
            _6 = rt::field::<_, *mut u8>(&_5, 0, rt::pick(4, 8));
            _2 = _6;
        }
        1 => {
            _7 = f482_out_of_memory();
            rt::unreachable();
        }
        _ => {
            rt::unreachable();
        }
    }
    return _2;
}

/// `core::num::unsigned::arithmetic::impl-u64::wrapping_mul`
#[inline]
pub unsafe fn f484_wrapping_mul(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64;
    _2 = _0.wrapping_mul(_1);
    return _2;
}

/// `rand_pcg::permuted`
pub unsafe fn f485_permuted(mut _0: u64) -> u32 {
    let mut _1: u32;
    let mut _2: u32;
    let mut _3: u32;
    let mut _4: u64;
    let mut _5: u64;
    let mut _6: u64;
    let mut _7: u64;
    let mut _8: u64;
    let mut _9: u64;
    _4 = rt::Int::shr(_0, 59i32 as u64);
    _2 = rt::exact!(_4, u64, u32);
    _8 = rt::Int::shr(_0, 18i32 as u64);
    _7 = _8 ^ _0;
    _6 = rt::Int::shr(_7, 27i32 as u64);
    _9 = rt::Int::shl(1u64, 32i32 as u64);
    _5 = rt::Int::rem(_6, _9);
    _3 = rt::exact!(_5, u64, u32);
    _1 = f598_rotate_right(_3, _2);
    return _1;
}

/// `core::cmp::scalars::impl-PartialOrd-for-u16::partial_cmp`
#[inline]
pub unsafe fn f486_partial_cmp(mut _0: *mut u8, mut _1: *mut u8) -> T106_Option {
    let mut _2: T106_Option;
    let mut _3: u16;
    let mut _4: u16;
    let mut _5: T145_generated_5515cc7a453fbe40;
    let mut _6: u16;
    let mut _7: u16;
    let mut _8: bool;
    let mut _9: T107_Ordering;
    let mut _10: bool;
    let mut _11: T107_Ordering;
    let mut _12: T107_Ordering;
    _6 = _0.cast::<u16>().read();
    _7 = _1.cast::<u16>().read();
    _5 = T145_generated_5515cc7a453fbe40 { f0: _6, f1: _7 };
    _3 = _5.f0;
    _4 = _5.f1;
    _8 = _3 < _4;
    if _8 {
        _9 = T107_Ordering::v0();
        _2 = T106_Option::v1(_9);
    } else {
        _10 = _4 < _3;
        if _10 {
            _11 = T107_Ordering::v2();
            _2 = T106_Option::v1(_11);
        } else {
            _12 = T107_Ordering::v1();
            _2 = T106_Option::v1(_12);
        }
    }
    return _2;
}

/// `core::ops::impl-Drop-for-T::drop<u16>`
#[inline]
pub unsafe fn f487_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `core::cmp::impl-u128::max`
#[inline]
pub unsafe fn f488_max(mut _0: u128, mut _1: u128) -> u128 {
    let mut _2: u128;
    _2 = Ord::max(_0, _1);
    return _2;
}

/// `kongest::pacer::saturate`
pub unsafe fn f489_saturate(mut _0: u128) -> u64 {
    let mut _1: u64;
    let mut _2: bool;
    let mut _3: u128;
    _3 = 18446744073709551615u64 as u128;
    _2 = _0 > _3;
    if _2 {
        _1 = 18446744073709551615u64;
    } else {
        _1 = rt::exact!(_0, u128, u64);
    }
    return _1;
}

/// `kongest::pacer::rate_capacity`
pub unsafe fn f490_rate_capacity(mut _0: u64, mut _1: u16) -> u64 {
    let mut _2: u64;
    let mut _3: u64;
    let mut _4: u64;
    let mut _5: u64;
    let mut _6: u64;
    let mut _7: u64;
    let mut _8: u64;
    let mut _9: u64;
    let mut _10: u64;
    _3 = f163_from(_1);
    _4 = f599_bytes_in(_0, 2u64);
    _6 = f599_bytes_in(_0, 10u64);
    _5 = f262_max(_6, _3);
    _9 = rt::Int::mul(10u64, _3);
    _8 = f262_max(_4, _9);
    _10 = rt::Int::mul(256u64, _3);
    _7 = f165_min(_8, _10);
    _2 = f165_min(_5, _7);
    return _2;
}

/// `core::array::traits::defaults<kongest::float::Bandwidth, 2, impl kongest::float::impl-Default-for-Bandwidth>`
pub unsafe fn f491_defaults() -> [T32_Bandwidth; 2] {
    let mut _0: [T32_Bandwidth; 2];
    let mut _1: T146_closure_1;
    _1 = T146_closure_1 {  };
    _0 = f600_from_fn(_1);
    return _0;
}

/// `core::option::impl-Default-for-Option-T::default<u64>`
#[inline]
pub unsafe fn f492_default() -> T11_Option {
    let mut _0: T11_Option;
    _0 = T11_Option::v0();
    return _0;
}

/// `alloc::vec::block::impl-Slots-T-2::with_capacity<kongest::bbr3::delay::Point>`
pub unsafe fn f493_with_capacity(mut _0: usize) -> T53_Slots {
    let mut _1: T53_Slots;
    let mut _2: *mut u8;
    let mut _3: usize;
    let mut _4: *mut u8;
    _2 = f601_allocate(_0);
    _3 = size_of::<T147_Slot>();
    _4 = _2;
    _1 = T53_Slots { f0: _4, f1: _0 };
    return _1;
}

/// `alloc::vec::buffer::dangling_address<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>`
#[inline]
pub unsafe fn f494_dangling_address() -> usize {
    let mut _0: usize;
    let mut _1: usize;
    let mut _2: bool;
    _1 = align_of::<T114_generated_5515cc7a453fbe40>();
    _2 = _1 < 16usize;
    if _2 {
        _0 = 16usize;
    } else {
        _0 = _1;
    }
    return _0;
}

/// `alloc::alloc::deallocate_one<std::sync::arc::ArcInner<kongest::bbr3::Config>>`
pub unsafe fn f495_deallocate_one(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: usize;
    let mut _3: usize;
    let mut _4: ();
    _1 = _0;
    _2 = size_of::<T110_ArcInner>();
    _3 = align_of::<T110_ArcInner>();
    _4 = f602_deallocate_bytes(_1, _2, _3);
    return ();
}

/// `kongest::pacer::WindowInputs::impl-Clone::clone`
#[inline]
pub unsafe fn f496_clone(mut _0: *mut u8) -> T23_WindowInputs {
    let mut _1: T23_WindowInputs;
    _1 = _0.cast::<T23_WindowInputs>().read();
    return _1;
}

/// `core::option::Option::impl-Clone::clone<kongest::bbr3::delay::Group, impl kongest::bbr3::delay::Group::impl-Clone>`
#[inline]
pub unsafe fn f497_clone(mut _0: *mut u8) -> T47_Option {
    let mut _1: T47_Option;
    let mut _2: *mut u8;
    let mut _3: T48_Group;
    let mut _4: T47_Option;
    let mut _8: u32;
    _8 = <T47_Option as rt::Enum>::variant(_0, true);
    match _8 as u32 {
        0 => {
            _1 = T47_Option::v0();
            return _1;
        }
        1 => {
            _2 = _0.wrapping_add(8);
            _3 = f603_clone(_2);
            _4 = T47_Option::v1(_3);
            return _4;
        }
        _ => {
            rt::unreachable();
        }
    }
    rt::unreachable()
}

/// `core::option::Option::impl-Clone::clone<kongest::bbr3::delay::Millis, impl kongest::bbr3::delay::Millis::impl-Clone>`
#[inline]
pub unsafe fn f498_clone(mut _0: *mut u8) -> T49_Option {
    let mut _1: T49_Option;
    let mut _2: *mut u8;
    let mut _3: T50_Millis;
    let mut _4: T49_Option;
    let mut _8: u32;
    _8 = <T49_Option as rt::Enum>::variant(_0, true);
    match _8 as u32 {
        0 => {
            _1 = T49_Option::v0();
            return _1;
        }
        1 => {
            _2 = _0.wrapping_add(8);
            _3 = f604_clone(_2);
            _4 = T49_Option::v1(_3);
            return _4;
        }
        _ => {
            rt::unreachable();
        }
    }
    rt::unreachable()
}

/// `kongest::bbr3::delay::Drift::impl-Clone::clone`
#[inline]
pub unsafe fn f499_clone(mut _0: *mut u8) -> T51_Drift {
    let mut _1: T51_Drift;
    _1 = _0.cast::<T51_Drift>().read();
    return _1;
}

/// `std::collections::vec_deque::impl-Clone-for-VecDeque-T::clone<kongest::bbr3::delay::Point, impl kongest::bbr3::delay::Point::impl-Clone>`
pub unsafe fn f500_clone(mut _0: *mut u8) -> T52_VecDeque {
    let mut _1: T52_VecDeque;
    let mut _2: T150_RefSlice;
    let mut _3: T150_RefSlice;
    let mut _4: *mut u8;
    let mut _5: T151_generated_5515cc7a453fbe40;
    let mut _6: usize;
    let mut _7: T148_Vec;
    let mut _9: *mut u8;
    let mut _10: T150_RefSlice;
    let mut _11: ();
    let mut _13: *mut u8;
    let mut _14: T150_RefSlice;
    let mut _15: ();
    let mut _16: T148_Vec;
    let mut _17: *mut u8;
    let mut _19: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T148_Vec>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _5 = f605_as_slices(_0);
        _2 = _5.f0;
        _3 = _5.f1;
        _6 = f606_len(_0);
        _7 = f607_with_capacity(_6);
        _4.cast::<T148_Vec>().write(_7);
        _19 = _2.f1;
        _17 = _2.f0;
        _10 = T150_RefSlice { f0: _17, f1: _19 };
        _9 = _4;
        _11 = f608_extend_from_slice(_9, _10);
        _19 = _3.f1;
        _17 = _3.f0;
        _14 = T150_RefSlice { f0: _17, f1: _19 };
        _13 = _4;
        _15 = f608_extend_from_slice(_13, _14);
        _16 = _4.cast::<T148_Vec>().read();
        _1 = f609_from_vec(_16);
    }
    return _1;
}

/// `core::option::Option::impl-Clone::clone<kongest::bbr3::delay::Drift, impl kongest::bbr3::delay::Drift::impl-Clone>`
#[inline]
pub unsafe fn f501_clone(mut _0: *mut u8) -> T54_Option {
    let mut _1: T54_Option;
    let mut _2: *mut u8;
    let mut _3: T51_Drift;
    let mut _4: T54_Option;
    let mut _8: u32;
    _8 = <T54_Option as rt::Enum>::variant(_0, true);
    match _8 as u32 {
        0 => {
            _1 = T54_Option::v0();
            return _1;
        }
        1 => {
            _2 = _0.wrapping_add(8);
            _3 = f499_clone(_2);
            _4 = T54_Option::v1(_3);
            return _4;
        }
        _ => {
            rt::unreachable();
        }
    }
    rt::unreachable()
}

/// `kongest::bbr3::delay::Usage::impl-Clone::clone`
#[inline]
pub unsafe fn f502_clone(mut _0: *mut u8) -> T55_Usage {
    let mut _1: T55_Usage;
    _1 = _0.cast::<T55_Usage>().read();
    return _1;
}

/// `alloc::vec::impl-Clone-for-Vec-T-A::clone<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, alloc::alloc::Global, impl core::tuple::impl-Clone-for-A-B<core::time::Duration, kio::clock::Instant, impl core::time::Duration::impl-Clone, impl kio::clock::Instant::impl-Clone>, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f503_clone(mut _0: *mut u8) -> T56_Vec {
    let mut _1: T56_Vec;
    let mut _2: *mut u8;
    let mut _3: usize;
    let mut _4: *mut u8;
    let mut _5: T15_Global;
    let mut _6: T56_Vec;
    let mut _8: *mut u8;
    let mut _9: T117_RefSlice;
    let mut _10: T117_RefSlice;
    let mut _11: ();
    let mut _12: *mut u8;
    let mut _14: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T56_Vec>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _3 = f610_len(_0);
        _4 = f611_allocator(_0);
        _5 = _4.cast::<T15_Global>().read();
        _6 = f612_with_capacity_in(_3, _5);
        _2.cast::<T56_Vec>().write(_6);
        _10 = f515_deref(_0);
        _14 = _10.f1;
        _12 = _10.f0;
        _9 = T117_RefSlice { f0: _12, f1: _14 };
        _8 = _2;
        _11 = f613_extend_from_slice(_8, _9);
        _1 = _2.cast::<T56_Vec>().read();
    }
    return _1;
}

/// `kongest::bbr3::impl-Bbr3::init_pacing_rate_from_rtt`
pub unsafe fn f504_init_pacing_rate_from_rtt(mut _0: *mut u8) -> () {
    let mut _1: T1_Duration;
    let mut _2: T1_Duration;
    let mut _3: T1_Duration;
    let mut _4: f64;
    let mut _5: f64;
    let mut _6: f64;
    let mut _7: f64;
    let mut _8: f64;
    let mut _9: T27_Gain;
    let mut _10: u64;
    _0.wrapping_add(rt::pick(1570, 1594)).cast::<bool>().write(true);
    _2 = _0.wrapping_add(rt::pick(1000, 1024)).cast::<T1_Duration>().read();
    _3 = f614_from_micros(1u64);
    _1 = f615_max(_2, _3);
    _9 = _0.wrapping_add(rt::pick(1184, 1208)).cast::<T27_Gain>().read();
    _6 = f186_get(_9);
    _10 = _0.wrapping_add(rt::pick(1104, 1128)).cast::<u64>().read();
    _7 = f184_to_f64(_10);
    _5 = _6 * _7;
    _8 = f406_seconds(_1);
    _4 = _5 / _8;
    _0.wrapping_add(rt::pick(1136, 1160)).cast::<f64>().write(_4);
    return ();
}

/// `kongest::bbr3::impl-Bbr3::set_min_rtt_stamp`
pub unsafe fn f505_set_min_rtt_stamp(mut _0: *mut u8, mut _1: T4_Instant) -> () {
    let mut _2: T10_Option;
    let mut _3: T1_Duration;
    let mut _4: T37_Option;
    let mut _5: T37_Option;
    _2 = T10_Option::v1(_1);
    _0.wrapping_add(264).cast::<T10_Option>().write(_2);
    _3 = f197_from_secs(18446744073709551615u64);
    _0.wrapping_add(rt::pick(1032, 1056)).cast::<T1_Duration>().write(_3);
    _0.wrapping_add(rt::pick(1573, 1597)).cast::<bool>().write(false);
    _4 = T37_Option::v0();
    _0.wrapping_add(280).cast::<T37_Option>().write(_4);
    _5 = T37_Option::v0();
    _0.wrapping_add(304).cast::<T37_Option>().write(_5);
    return ();
}

/// `kongest::bbr3::impl-Bbr3::exit_probe_rtt`
pub unsafe fn f506_exit_probe_rtt(mut _0: *mut u8, mut _1: T4_Instant) -> () {
    let mut _2: *mut u8;
    let mut _3: ();
    let mut _4: bool;
    let mut _5: *mut u8;
    let mut _6: ();
    let mut _7: *mut u8;
    let mut _8: ();
    let mut _9: *mut u8;
    let mut _10: ();
    _2 = _0;
    _3 = f427_reset_short_term_model(_2);
    _4 = _0.wrapping_add(rt::pick(1569, 1593)).cast::<bool>().read();
    if _4 {
        _5 = _0;
        _6 = f401_start_probe_bw_down(_5, _1);
        _7 = _0;
        _8 = f536_start_probe_bw_cruise(_7);
    } else {
        _9 = _0;
        _10 = f264_enter_startup(_9);
    }
    return ();
}

/// `alloc::vec::buffer::grow_to<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f507_grow_to(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> *mut u8 {
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: T15_Global;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _14: T15_Global;
    _5 = size_of::<T114_generated_5515cc7a453fbe40>();
    _6 = align_of::<T114_generated_5515cc7a453fbe40>();
    {
        let mut storage = core::mem::MaybeUninit::<T15_Global>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        _9 = _0;
        _10 = _9.cast::<T15_Global>().read();
        _7.cast::<T15_Global>().write(_10);
        _11 = _7;
        _12 = _1;
        _8 = f334_resize_or_abort(_11, _12, _2, _3, _5, _6);
        _14 = _7.cast::<T15_Global>().read();
        _0.cast::<T15_Global>().write(_14);
        _13 = ();
        _4 = _8;
    }
    return _4;
}

/// `alloc::vec::slot<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>`
#[inline]
pub unsafe fn f508_slot(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T114_generated_5515cc7a453fbe40>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _2 = _3.with_addr(_4);
    return _2;
}

/// `alloc::vec::impl-Default-for-Vec-T::default<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>`
pub unsafe fn f509_default() -> T56_Vec {
    let mut _0: T56_Vec;
    _0 = f350_new();
    return _0;
}

/// `core::mem::replace<alloc::vec::Vec<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>>`
#[inline]
pub unsafe fn f510_replace(mut _0: *mut u8, mut _1: T56_Vec) -> T56_Vec {
    let mut _2: T56_Vec;
    let mut _3: *mut u8;
    let mut _4: T56_Vec;
    let mut _5: *mut u8;
    let mut _6: ();
    _3 = _0;
    _5 = _3;
    _4 = _5.cast::<T56_Vec>().read();
    _3.cast::<T56_Vec>().write(_1);
    _6 = ();
    _2 = _4;
    return _2;
}

/// `core::slice::from_raw_parts_mut<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>`
#[inline]
pub unsafe fn f511_from_raw_parts_mut(mut _0: *mut u8, mut _1: usize) -> T118_MutSlice {
    let mut _2: T118_MutSlice;
    let mut _3: T118_MutSlice;
    let mut _4: usize;
    let mut _5: T118_MutSlice;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _9: usize;
    _4 = size_of::<[T114_generated_5515cc7a453fbe40; 0]>();
    _6 = _0;
    _5 = T118_MutSlice { f0: _6, f1: _1 };
    _9 = _5.f1;
    _7 = _5.f0;
    _3 = T118_MutSlice { f0: _7, f1: _9 };
    _9 = _3.f1;
    _7 = _3.f0;
    _2 = T118_MutSlice { f0: _7, f1: _9 };
    return _2;
}

/// `std::slice::sort::impl-Sort-a-for-a-mut-T::into_items<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>`
pub unsafe fn f512_into_items(mut _0: T118_MutSlice) -> T118_MutSlice {
    let mut _1: T118_MutSlice;
    let mut _2: T118_MutSlice;
    let mut _3: *mut u8;
    let mut _5: usize;
    _5 = _0.f1;
    _3 = _0.f0;
    _2 = T118_MutSlice { f0: _3, f1: _5 };
    _5 = _2.f1;
    _3 = _2.f0;
    _1 = T118_MutSlice { f0: _3, f1: _5 };
    return _1;
}

/// `core::cell::keyed_cell::impl-Seen-T::of<core::slice::MutSlice<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>>`
#[inline]
pub unsafe fn f513_of(mut _0: *mut u8) -> T134_Seen {
    let mut _1: T134_Seen;
    let mut _2: T135_PhantomData;
    _2 = T135_PhantomData {  };
    _1 = T134_Seen { f0: _2 };
    return _1;
}

/// `std::slice::sort::sort_with_buffer<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, core::slice::sort::order::ByKey<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, kongest::bbr3::delay::impl-Detector::on_ack::closure-1, core::time::Duration>, impl core::slice::sort::order::impl-Order-T-for-ByKey-a-T-F-K<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, core::time::Duration, kongest::bbr3::delay::impl-Detector::on_ack::closure-1, impl core::time::Duration::impl-Ord, impl core::ops::impl-Drop-for-T<core::time::Duration>, impl kongest::bbr3::delay::impl-Detector::on_ack::closure-1::FnMut>, impl core::slice::sort::order::impl-Drop-for-ByKey-a-T-F-K<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, kongest::bbr3::delay::impl-Detector::on_ack::closure-1, core::time::Duration, impl core::ops::impl-Drop-for-T<kongest::bbr3::delay::impl-Detector::on_ack::closure-1>>>`
pub unsafe fn f514_sort_with_buffer(mut _0: T118_MutSlice, mut _1: T133_ByKey) -> () {
    let mut _2: *mut u8;
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: T117_RefSlice;
    let mut _6: T152_Slots;
    let mut _8: T118_MutSlice;
    let mut _9: T153_MutSlice;
    let mut _10: *mut u8;
    let mut _11: T153_MutSlice;
    let mut _12: T133_ByKey;
    let mut _13: ();
    let mut _14: *mut u8;
    let mut _16: usize;
    let mut _18: ();
    {
        let mut storage = core::mem::MaybeUninit::<T152_Slots>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _16 = _0.f1;
        _14 = _0.f0;
        _5 = T117_RefSlice { f0: _14, f1: _16 };
        _4 = f616_len(_5);
        _3 = f617_spare_len(_4);
        _6 = f618_with_capacity(_3);
        _2.cast::<T152_Slots>().write(_6);
        _10 = _2;
        _9 = f619_as_mut_slice(_10);
        _16 = _9.f1;
        _14 = _9.f0;
        _11 = T153_MutSlice { f0: _14, f1: _16 };
        _12 = _1;
        _16 = _0.f1;
        _14 = _0.f0;
        _8 = T118_MutSlice { f0: _14, f1: _16 };
        _13 = f620_sort_stably(_8, _11, _12);
        _14 = _2;
        _18 = f621_drop(_14);
    }
    return ();
}

/// `alloc::vec::impl-DerefSlice-for-Vec-T-A::deref<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f515_deref(mut _0: *mut u8) -> T117_RefSlice {
    let mut _1: T117_RefSlice;
    let mut _2: T117_RefSlice;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T117_RefSlice;
    let mut _6: T117_RefSlice;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _12: usize;
    _4 = _0;
    _3 = _4;
    _8 = rt::non_null(_3.cast::<*mut u8>().read());
    _7 = _8;
    _9 = _3.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _6 = f622_from_raw_parts(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T117_RefSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T117_RefSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T117_RefSlice { f0: _10, f1: _12 };
    return _1;
}

/// `core::slice::iter::impl-RefSlice-a-T::iter<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>`
pub unsafe fn f516_iter(mut _0: T117_RefSlice) -> T116_Iter {
    let mut _1: T116_Iter;
    let mut _2: T117_RefSlice;
    let mut _3: *mut u8;
    let mut _5: usize;
    _5 = _0.f1;
    _3 = _0.f0;
    _2 = T117_RefSlice { f0: _3, f1: _5 };
    _1 = T116_Iter { f0: _2, f1: 0usize };
    return _1;
}

/// `kongest::bbr3::delay::impl-Group::new`
pub unsafe fn f517_new(mut _0: T4_Instant, mut _1: T1_Duration, mut _2: T4_Instant) -> T48_Group {
    let mut _3: T48_Group;
    _3 = T48_Group { f0: _0, f1: _0, f2: _1, f3: _1, f4: _2 };
    return _3;
}

/// `kongest::bbr3::delay::impl-Detector::new_group`
pub unsafe fn f518_new_group(mut _0: *mut u8, mut _1: *mut u8, mut _2: T4_Instant, mut _3: T1_Duration) -> bool {
    let mut _4: *mut u8;
    let mut _5: bool;
    let mut _6: bool;
    let mut _7: T4_Instant;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: *mut u8;
    let mut _14: T4_Instant;
    let mut _15: T1_Duration;
    let mut _16: T1_Duration;
    let mut _17: T106_Option;
    let mut _21: u32;
    {
        let mut storage = core::mem::MaybeUninit::<T4_Instant>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _4.cast::<T4_Instant>().write(_2);
        _7 = _4.cast::<T4_Instant>().read();
        _6 = f623_burst(_1, _7, _3);
        if _6 {
            return false;
        }
        {
            let mut storage = core::mem::MaybeUninit::<T106_Option>::uninit();
            _8 = (&raw mut storage).cast::<u8>();
            {
                let mut storage = core::mem::MaybeUninit::<T1_Duration>::uninit();
                _10 = (&raw mut storage).cast::<u8>();
                {
                    let mut storage = core::mem::MaybeUninit::<T1_Duration>::uninit();
                    _13 = (&raw mut storage).cast::<u8>();
                    _11 = _4;
                    _14 = _1.cast::<T4_Instant>().read();
                    _15 = f285_saturating_duration_since(_11, _14);
                    _10.cast::<T1_Duration>().write(_15);
                    _9 = _10;
                    _16 = f624_GROUP_LENGTH();
                    _13.cast::<T1_Duration>().write(_16);
                    _12 = _13;
                    _17 = f544_partial_cmp(_9, _12);
                    _8.cast::<T106_Option>().write(_17);
                    'b0: {
                        'b1: {
                            _21 = <T106_Option as rt::Enum>::variant(_8, true);
                            match _21 as u32 {
                                1 => {
                                }
                                _ => {
                                    break 'b1;
                                }
                            }
                            _21 = <T107_Ordering as rt::Enum>::variant(_8, true);
                            match _21 as u32 {
                                2 => {
                                }
                                _ => {
                                    break 'b1;
                                }
                            }
                            _5 = true;
                            break 'b0;
                        }
                        'b2: {
                            _5 = false;
                            break 'b0;
                        }
                    }
                }
            }
        }
        return _5;
    }
    rt::unreachable()
}

/// `kongest::bbr3::delay::impl-Detector::deltas`
pub unsafe fn f519_deltas(mut _0: *mut u8, mut _1: *mut u8, mut _2: *mut u8) -> T136_Option {
    let mut _3: T136_Option;
    let mut _4: T50_Millis;
    let mut _5: T50_Millis;
    let mut _6: T50_Millis;
    let mut _7: T4_Instant;
    let mut _8: T4_Instant;
    let mut _9: f64;
    let mut _10: f64;
    let mut _11: f64;
    let mut _12: T1_Duration;
    let mut _13: T1_Duration;
    let mut _14: T4_Instant;
    let mut _15: T4_Instant;
    let mut _16: bool;
    let mut _17: f64;
    let mut _18: f64;
    let mut _19: f64;
    let mut _20: T1_Duration;
    let mut _21: f64;
    let mut _22: T46_Detector;
    let mut _23: T136_Option;
    let mut _24: bool;
    let mut _25: f64;
    let mut _26: u32;
    let mut _27: u32;
    let mut _28: bool;
    let mut _29: u32;
    let mut _30: T46_Detector;
    let mut _31: T136_Option;
    let mut _32: T137_generated_5515cc7a453fbe40;
    let mut _33: *mut u8;
    let mut _37: ();
    _7 = _2.wrapping_add(8).cast::<T4_Instant>().read();
    _8 = _1.wrapping_add(8).cast::<T4_Instant>().read();
    _4 = f625_between(_7, _8);
    _12 = _2.wrapping_add(32).cast::<T1_Duration>().read();
    _10 = f626_millis(_12);
    _13 = _1.wrapping_add(32).cast::<T1_Duration>().read();
    _11 = f626_millis(_13);
    _9 = _10 - _11;
    _5 = T50_Millis { f0: _9 };
    _14 = _2.wrapping_add(48).cast::<T4_Instant>().read();
    _15 = _1.wrapping_add(48).cast::<T4_Instant>().read();
    _6 = f625_between(_14, _15);
    _18 = _5.f0;
    _21 = _6.f0;
    _17 = _18 - _21;
    _20 = f627_ARRIVAL_OFFSET_THRESHOLD();
    _19 = f626_millis(_20);
    _16 = _17 >= _19;
    if _16 {
        _22 = f205_default();
        _33 = _0;
        _37 = f471_drop(_33);
        _33.cast::<T46_Detector>().write(_22);
        _23 = T136_Option::v0();
        return _23;
    }
    _25 = _5.f0;
    _24 = _25 < f64::from_bits(0x0);
    if _24 {
        _27 = _0.wrapping_add(rt::pick(240, 264)).cast::<u32>().read();
        _26 = f628_saturating_add(_27, 1u32);
        _0.wrapping_add(rt::pick(240, 264)).cast::<u32>().write(_26);
        _29 = _0.wrapping_add(rt::pick(240, 264)).cast::<u32>().read();
        _28 = _29 >= 3u32;
        if _28 {
            _30 = f205_default();
            _33 = _0;
            _37 = f471_drop(_33);
            _33.cast::<T46_Detector>().write(_30);
        }
        _31 = T136_Option::v0();
        return _31;
    }
    _0.wrapping_add(rt::pick(240, 264)).cast::<u32>().write(0u32);
    _32 = T137_generated_5515cc7a453fbe40 { f0: _4, f1: _5 };
    _3 = T136_Option::v1(_32);
    return _3;
}

/// `kongest::bbr3::delay::impl-Millis::at`
pub unsafe fn f520_at(mut _0: T1_Duration) -> T50_Millis {
    let mut _1: T50_Millis;
    let mut _2: f64;
    _2 = f626_millis(_0);
    _1 = T50_Millis { f0: _2 };
    return _1;
}

/// `kongest::bbr3::delay::impl-Detector::update_trend`
pub unsafe fn f521_update_trend(mut _0: *mut u8, mut _1: T50_Millis, mut _2: T50_Millis, mut _3: T50_Millis) -> () {
    let mut _4: f64;
    let mut _5: T50_Millis;
    let mut _6: f64;
    let mut _7: f64;
    let mut _8: f64;
    let mut _9: u32;
    let mut _10: u32;
    let mut _11: u32;
    let mut _12: *mut u8;
    let mut _13: *mut u8;
    let mut _14: T51_Drift;
    let mut _15: T51_Drift;
    let mut _16: T51_Drift;
    let mut _17: T51_Drift;
    let mut _18: T51_Drift;
    let mut _20: *mut u8;
    let mut _21: T154_Point;
    let mut _22: f64;
    let mut _23: f64;
    let mut _24: ();
    let mut _25: f64;
    let mut _26: f64;
    let mut _27: bool;
    let mut _28: usize;
    let mut _29: *mut u8;
    let mut _30: T155_Option;
    let mut _31: *mut u8;
    let mut _32: bool;
    let mut _33: usize;
    let mut _34: *mut u8;
    let mut _35: f64;
    let mut _36: T156_Option;
    let mut _37: *mut u8;
    let mut _38: *mut u8;
    let mut _39: ();
    _7 = _2.f0;
    _8 = _1.f0;
    _4 = _7 - _8;
    _11 = _0.wrapping_add(rt::pick(244, 268)).cast::<u32>().read();
    _10 = rt::Int::add(_11, 1u32);
    _9 = f629_min(_10, 1000u32);
    _0.wrapping_add(rt::pick(244, 268)).cast::<u32>().write(_9);
    _13 = _0.wrapping_add(128);
    _12 = f630_get_or_insert(_13, _3);
    _5 = _12.cast::<T50_Millis>().read();
    _15 = _0.wrapping_add(rt::pick(208, 232)).cast::<T51_Drift>().read();
    _14 = f631_plus(_15, _4);
    _0.wrapping_add(rt::pick(208, 232)).cast::<T51_Drift>().write(_14);
    _17 = _0.wrapping_add(rt::pick(216, 240)).cast::<T51_Drift>().read();
    _18 = _0.wrapping_add(rt::pick(208, 232)).cast::<T51_Drift>().read();
    _16 = f632_toward(_17, _18);
    _0.wrapping_add(rt::pick(216, 240)).cast::<T51_Drift>().write(_16);
    _23 = _3.f0;
    _25 = _5.f0;
    _22 = _23 - _25;
    _26 = _0.wrapping_add(rt::pick(216, 240)).cast::<f64>().read();
    _21 = T154_Point { f0: _22, f1: _26 };
    _20 = _0.wrapping_add(144);
    _24 = f633_push_back(_20, _21);
    _29 = _0.wrapping_add(144);
    _28 = f606_len(_29);
    _27 = _28 > 20usize;
    if _27 {
        _31 = _0.wrapping_add(144);
        _30 = f634_pop_front(_31);
    }
    _6 = _0.wrapping_add(rt::pick(224, 248)).cast::<f64>().read();
    _34 = _0.wrapping_add(144);
    _33 = f606_len(_34);
    _32 = _33 == 20usize;
    if _32 {
        _37 = _0.wrapping_add(144);
        _36 = f635_slope(_37);
        _35 = f636_unwrap_or(_36, _6);
        _6 = _35;
    }
    _38 = _0;
    _39 = f637_detect(_38, _6, _1, _3);
    return ();
}

/// `core::option::impl-Option-T::is_none<kongest::bbr3::delay::Group>`
#[inline]
pub unsafe fn f522_is_none(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _5: u32;
    _5 = <T47_Option as rt::Enum>::variant(_0, true);
    match _5 as u32 {
        1 => {
            _1 = false;
        }
        0 => {
            _1 = true;
        }
        _ => {
            rt::unreachable();
        }
    }
    return _1;
}

/// `alloc::vec::impl-Vec-T-A-2::truncate<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>>`
pub unsafe fn f523_truncate(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: *mut u8;
    let mut _3: bool;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: bool;
    let mut _9: bool;
    let mut _10: bool;
    let mut _11: bool;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _14: *mut u8;
    _7 = _0;
    _2 = _7;
    _3 = f638_drops_nothing();
    _9 = _1 == 0usize;
    _8 = _3 & _9;
    if _8 {
        _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_1);
        return ();
    }
    _4 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _10 = _4 <= _1;
    if _10 {
        return ();
    }
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_1);
    if _3 {
        return ();
    }
    _5 = rt::non_null(_2.cast::<*mut u8>().read());
    _6 = _1;
    'b0: {
        'l1: loop {
            _11 = _6 != _4;
            if _11 {
                _12 = f508_slot(_5, _6);
                _14 = _12;
                _13 = f639_drop(_14);
                _6 = rt::Int::add(_6, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `alloc::vec::buffer::deallocate_in<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f524_deallocate_in(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
    let mut _3: usize;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: *mut u8;
    let mut _7: usize;
    let mut _8: ();
    _4 = _2 == 0usize;
    if _4 {
        return ();
    }
    _5 = size_of::<T114_generated_5515cc7a453fbe40>();
    _3 = rt::Int::mul(_2, _5);
    _6 = _1;
    _7 = align_of::<T114_generated_5515cc7a453fbe40>();
    _8 = f470_deallocate(_0, _6, _3, _7);
    return ();
}

/// `kongest::rate::impl-Sample::from_ack`
pub unsafe fn f525_from_ack(mut _0: *mut u8, mut _1: *mut u8, mut _2: T4_Instant, mut _3: T1_Duration) -> T39_Sample {
    let mut _4: *mut u8;
    let mut _5: T39_Sample;
    let mut _6: T3_Packet;
    let mut _7: T1_Duration;
    let mut _8: T1_Duration;
    let mut _9: T1_Duration;
    let mut _10: *mut u8;
    let mut _11: u64;
    let mut _12: T32_Bandwidth;
    let mut _13: *mut u8;
    let mut _14: T4_Instant;
    let mut _15: *mut u8;
    let mut _16: T4_Instant;
    let mut _17: *mut u8;
    let mut _18: T4_Instant;
    let mut _19: T1_Duration;
    let mut _20: u64;
    let mut _21: u64;
    let mut _22: bool;
    let mut _23: *mut u8;
    let mut _24: *mut u8;
    let mut _25: *mut u8;
    let mut _26: *mut u8;
    let mut _27: T1_Duration;
    let mut _28: T106_Option;
    let mut _29: T32_Bandwidth;
    let mut _30: T1_Duration;
    let mut _31: T1_Duration;
    let mut _32: T1_Duration;
    let mut _33: T32_Bandwidth;
    let mut _34: bool;
    let mut _35: u64;
    let mut _36: T1_Duration;
    let mut _37: u64;
    let mut _38: u64;
    let mut _39: u64;
    let mut _40: u32;
    let mut _41: u64;
    let mut _45: u32;
    {
        let mut storage = core::mem::MaybeUninit::<T4_Instant>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _4.cast::<T4_Instant>().write(_2);
        {
            let mut storage = core::mem::MaybeUninit::<T1_Duration>::uninit();
            _10 = (&raw mut storage).cast::<u8>();
            _6 = _1.wrapping_add(16).cast::<T3_Packet>().read();
            _13 = _1;
            _14 = _6.f2;
            _7 = f285_saturating_duration_since(_13, _14);
            _15 = _4;
            _16 = _6.f1;
            _8 = f285_saturating_duration_since(_15, _16);
            _17 = _4;
            _18 = _1.cast::<T4_Instant>().read();
            _9 = f285_saturating_duration_since(_17, _18);
            _19 = f615_max(_7, _8);
            _10.cast::<T1_Duration>().write(_19);
            _20 = _0.cast::<u64>().read();
            _21 = _6.f0;
            _11 = f227_saturating_sub(_20, _21);
            _12 = f195_ZERO();
            {
                let mut storage = core::mem::MaybeUninit::<T106_Option>::uninit();
                _23 = (&raw mut storage).cast::<u8>();
                {
                    let mut storage = core::mem::MaybeUninit::<T1_Duration>::uninit();
                    _26 = (&raw mut storage).cast::<u8>();
                    _24 = _10;
                    _27 = f542_min(_3, _9);
                    _26.cast::<T1_Duration>().write(_27);
                    _25 = _26;
                    _28 = f544_partial_cmp(_24, _25);
                    _23.cast::<T106_Option>().write(_28);
                    'b0: {
                        _45 = <T106_Option as rt::Enum>::variant(_23, true);
                        match _45 as u32 {
                            1 => {
                                _45 = <T107_Ordering as rt::Enum>::variant(_23, true);
                                match _45 as u32 {
                                    2 => {
                                        'b1: {
                                            _22 = true;
                                            break 'b0;
                                        }
                                    }
                                    1 => {
                                        'b2: {
                                            _22 = true;
                                            break 'b0;
                                        }
                                    }
                                    _ => {
                                    }
                                }
                            }
                            _ => {
                            }
                        }
                        'b3: {
                            _22 = false;
                            break 'b0;
                        }
                    }
                }
            }
            if _22 {
                _31 = _10.cast::<T1_Duration>().read();
                _32 = f640_MIN_INTERVAL();
                _30 = f615_max(_31, _32);
                _29 = f641_new(_11, _30);
                _12 = _29;
            }
            _33 = _12;
            _34 = _6.f5;
            _35 = _6.f0;
            _36 = _9;
            _40 = _6.f4;
            _37 = f573_into(_40);
            _39 = _0.wrapping_add(48).cast::<u64>().read();
            _41 = _6.f3;
            _38 = f227_saturating_sub(_39, _41);
            _5 = T39_Sample { f0: _33, f1: _34, f2: _11, f3: _35, f4: _36, f5: _37, f6: _38 };
        }
        return _5;
    }
    rt::unreachable()
}

/// `kongest::bbr3::impl-Bbr3::update_max_bw`
pub unsafe fn f526_update_max_bw(mut _0: *mut u8, mut _1: u64, mut _2: bool, mut _3: T4_Instant) -> () {
    let mut _4: *mut u8;
    let mut _5: T39_Sample;
    let mut _6: T32_Bandwidth;
    let mut _7: bool;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: ();
    let mut _11: bool;
    let mut _12: T32_Bandwidth;
    let mut _13: T32_Bandwidth;
    let mut _14: bool;
    let mut _15: bool;
    let mut _16: bool;
    let mut _17: f64;
    let mut _18: f64;
    let mut _19: T32_Bandwidth;
    let mut _20: T32_Bandwidth;
    let mut _21: *mut u8;
    let mut _22: ();
    let mut _23: T32_Bandwidth;
    let mut _24: *mut u8;
    let mut _25: bool;
    let mut _26: bool;
    let mut _27: u64;
    let mut _28: u64;
    let mut _29: *mut u8;
    let mut _30: *mut u8;
    let mut _31: T4_Instant;
    let mut _32: T4_Instant;
    let mut _33: bool;
    let mut _34: *mut u8;
    let mut _35: *mut u8;
    let mut _36: *mut u8;
    let mut _37: *mut u8;
    let mut _38: T10_Option;
    let mut _39: *mut u8;
    let mut _40: T1_Duration;
    let mut _41: T4_Instant;
    let mut _42: T4_Instant;
    let mut _43: T106_Option;
    let mut _44: *mut u8;
    let mut _45: ();
    let mut _46: T10_Option;
    let mut _47: T4_Instant;
    let mut _48: bool;
    let mut _49: bool;
    let mut _50: bool;
    let mut _51: f64;
    let mut _52: f64;
    let mut _53: T32_Bandwidth;
    let mut _54: *mut u8;
    let mut _55: T32_Bandwidth;
    let mut _56: *mut u8;
    let mut _57: ();
    let mut _61: u32;
    {
        let mut storage = core::mem::MaybeUninit::<T4_Instant>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _4.cast::<T4_Instant>().write(_3);
        {
            let mut storage = core::mem::MaybeUninit::<T4_Instant>::uninit();
            _8 = (&raw mut storage).cast::<u8>();
            _9 = _0;
            _10 = f642_update_round(_9, _1);
            'b0: {
                'b1: {
                    _61 = <T38_Option as rt::Enum>::variant(_0.wrapping_add(328), true);
                    match _61 as u32 {
                        1 => {
                        }
                        _ => {
                            break 'b1;
                        }
                    }
                    _5 = _0.wrapping_add(328).cast::<T39_Sample>().read();
                    break 'b0;
                }
                return ();
            }
            _12 = _5.f0;
            _11 = f275_is_zero(_12);
            if _11 {
                return ();
            }
            _13 = _5.f0;
            _6 = f276_round(_13);
            'b2: {
                'b3: {
                    'b4: {
                        'b5: {
                            _16 = _5.f1;
                            _14 = !_16;
                            if _14 {
                            } else {
                                break 'b5;
                            }
                            break 'b4;
                        }
                        _19 = _5.f0;
                        _17 = f277_get(_19);
                        _20 = _0.wrapping_add(rt::pick(1264, 1288)).cast::<T32_Bandwidth>().read();
                        _18 = f277_get(_20);
                        _15 = _17 >= _18;
                        if _15 {
                        } else {
                            break 'b3;
                        }
                    }
                    _21 = _0.wrapping_add(rt::pick(1376, 1400));
                    _22 = f643_update(_21, _6);
                    _24 = _0.wrapping_add(rt::pick(1376, 1400));
                    _23 = f442_max(_24);
                    _0.wrapping_add(rt::pick(1264, 1288)).cast::<T32_Bandwidth>().write(_23);
                    break 'b2;
                }
            }
            'b6: {
                'b7: {
                    if _2 {
                    } else {
                        break 'b7;
                    }
                    _25 = _5.f1;
                    if _25 {
                    } else {
                        break 'b7;
                    }
                    _27 = _5.f2;
                    _28 = _0.wrapping_add(rt::pick(1096, 1120)).cast::<u64>().read();
                    _26 = _27 > _28;
                    if _26 {
                    } else {
                        break 'b7;
                    }
                    _7 = true;
                    break 'b6;
                }
                _7 = false;
            }
            _30 = _0.wrapping_add(152);
            _31 = _4.cast::<T4_Instant>().read();
            _29 = f644_get_or_insert(_30, _31);
            _32 = _29.cast::<T4_Instant>().read();
            _8.cast::<T4_Instant>().write(_32);
            'b8: {
                'b9: {
                    if _7 {
                    } else {
                        break 'b9;
                    }
                    {
                        let mut storage = core::mem::MaybeUninit::<T106_Option>::uninit();
                        _34 = (&raw mut storage).cast::<u8>();
                        {
                            let mut storage = core::mem::MaybeUninit::<T4_Instant>::uninit();
                            _37 = (&raw mut storage).cast::<u8>();
                            _35 = _4;
                            _39 = _8;
                            _40 = f645_APP_LIMITED_CYCLE();
                            _38 = f313_checked_add(_39, _40);
                            _41 = _8.cast::<T4_Instant>().read();
                            _42 = f164_unwrap_or(_38, _41);
                            _37.cast::<T4_Instant>().write(_42);
                            _36 = _37;
                            _43 = f451_partial_cmp(_35, _36);
                            _34.cast::<T106_Option>().write(_43);
                            'b10: {
                                _61 = <T106_Option as rt::Enum>::variant(_34, true);
                                match _61 as u32 {
                                    1 => {
                                        _61 = <T107_Ordering as rt::Enum>::variant(_34, true);
                                        match _61 as u32 {
                                            2 => {
                                                'b11: {
                                                    _33 = true;
                                                    break 'b10;
                                                }
                                            }
                                            1 => {
                                                'b12: {
                                                    _33 = true;
                                                    break 'b10;
                                                }
                                            }
                                            _ => {
                                            }
                                        }
                                    }
                                    _ => {
                                    }
                                }
                                'b13: {
                                    _33 = false;
                                    break 'b10;
                                }
                            }
                        }
                    }
                    if _33 {
                    } else {
                        break 'b9;
                    }
                    _44 = _0.wrapping_add(rt::pick(1400, 1424));
                    _45 = f646_advance(_44);
                    _47 = _4.cast::<T4_Instant>().read();
                    _46 = T10_Option::v1(_47);
                    _0.wrapping_add(152).cast::<T10_Option>().write(_46);
                    break 'b8;
                }
            }
            'b14: {
                'b15: {
                    'b16: {
                        'b17: {
                            'b18: {
                                'b19: {
                                    if _7 {
                                    } else {
                                        break 'b19;
                                    }
                                    break 'b18;
                                }
                                _50 = _5.f1;
                                _48 = !_50;
                                if _48 {
                                } else {
                                    break 'b17;
                                }
                            }
                            break 'b16;
                        }
                        _55 = _5.f0;
                        _51 = f277_get(_55);
                        _54 = _0.wrapping_add(rt::pick(1400, 1424));
                        _53 = f442_max(_54);
                        _52 = f277_get(_53);
                        _49 = _51 >= _52;
                        if _49 {
                        } else {
                            break 'b15;
                        }
                    }
                    _56 = _0.wrapping_add(rt::pick(1400, 1424));
                    _57 = f643_update(_56, _6);
                    break 'b14;
                }
            }
        }
        return ();
    }
    rt::unreachable()
}

/// `kongest::bbr3::impl-Bbr3::adapt_lower_bounds_from_congestion`
pub unsafe fn f527_adapt_lower_bounds_from_congestion(mut _0: *mut u8) -> () {
    let mut _1: bool;
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: bool;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: ();
    let mut _8: *mut u8;
    let mut _9: ();
    'b0: {
        'b1: {
            'b2: {
                'b3: {
                    _1 = _0.wrapping_add(rt::pick(1581, 1605)).cast::<bool>().read();
                    if _1 {
                    } else {
                        break 'b3;
                    }
                    break 'b2;
                }
                _2 = _0.wrapping_add(rt::pick(1582, 1606)).cast::<bool>().read();
                if _2 {
                } else {
                    break 'b1;
                }
            }
            _5 = _0;
            _4 = f254_is_probing_bw(_5);
            _3 = !_4;
            if _3 {
            } else {
                break 'b1;
            }
            _6 = _0;
            _7 = f647_init_lower_bounds(_6);
            _8 = _0;
            _9 = f648_loss_lower_bounds(_8);
            break 'b0;
        }
    }
    return ();
}

/// `kongest::float::impl-Cap::is_some`
pub unsafe fn f528_is_some(mut _0: T33_Cap) -> bool {
    let mut _1: bool;
    let mut _2: f64;
    _2 = _0.f0;
    _1 = f649_is_finite(_2);
    return _1;
}

/// `kongest::bbr3::max_filter::impl-MaxFilter::update_max`
pub unsafe fn f529_update_max(mut _0: *mut u8, mut _1: u64, mut _2: u64) -> () {
    let mut _3: *mut u8;
    let mut _4: T11_Option;
    let mut _5: T36_MaxSample;
    let mut _6: bool;
    let mut _7: bool;
    let mut _8: bool;
    let mut _9: *mut u8;
    let mut _10: usize;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: *mut u8;
    let mut _14: usize;
    let mut _15: T106_Option;
    let mut _16: u64;
    let mut _17: u64;
    let mut _18: usize;
    let mut _19: u64;
    let mut _20: u64;
    let mut _21: [T36_MaxSample; 3];
    let mut _22: T36_MaxSample;
    let mut _23: T36_MaxSample;
    let mut _24: T36_MaxSample;
    let mut _25: bool;
    let mut _26: *mut u8;
    let mut _27: *mut u8;
    let mut _28: *mut u8;
    let mut _29: usize;
    let mut _30: T106_Option;
    let mut _31: [T36_MaxSample; 3];
    let mut _32: T36_MaxSample;
    let mut _33: usize;
    let mut _34: T36_MaxSample;
    let mut _35: T36_MaxSample;
    let mut _36: bool;
    let mut _37: *mut u8;
    let mut _38: *mut u8;
    let mut _39: *mut u8;
    let mut _40: usize;
    let mut _41: T106_Option;
    let mut _42: [T36_MaxSample; 3];
    let mut _43: T36_MaxSample;
    let mut _44: usize;
    let mut _45: T36_MaxSample;
    let mut _46: usize;
    let mut _47: T36_MaxSample;
    let mut _48: *mut u8;
    let mut _49: ();
    let mut _50: T36_MaxSample;
    let mut _54: u32;
    let mut _57: *mut u8;
    {
        let mut storage = core::mem::MaybeUninit::<T36_MaxSample>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        _4 = T11_Option::v1(_2);
        _5 = T36_MaxSample { f0: _1, f1: _4 };
        _3.cast::<T36_MaxSample>().write(_5);
        'b0: {
            'b1: {
                'b2: {
                    'b3: {
                        'b4: {
                            'b5: {
                                _10 = 0usize;
                                _57 = _0.wrapping_add(8).cast::<T36_MaxSample>().wrapping_add(_10).cast::<u8>();
                                _9 = _57.wrapping_add(8);
                                _6 = f650_is_none(_9);
                                if _6 {
                                } else {
                                    break 'b5;
                                }
                                break 'b4;
                            }
                            {
                                let mut storage = core::mem::MaybeUninit::<T106_Option>::uninit();
                                _11 = (&raw mut storage).cast::<u8>();
                                _12 = _3.wrapping_add(8);
                                _14 = 0usize;
                                _57 = _0.wrapping_add(8).cast::<T36_MaxSample>().wrapping_add(_14).cast::<u8>();
                                _13 = _57.wrapping_add(8);
                                _15 = f651_partial_cmp(_12, _13);
                                _11.cast::<T106_Option>().write(_15);
                                'b6: {
                                    _54 = <T106_Option as rt::Enum>::variant(_11, true);
                                    match _54 as u32 {
                                        1 => {
                                            _54 = <T107_Ordering as rt::Enum>::variant(_11, true);
                                            match _54 as u32 {
                                                2 => {
                                                    'b7: {
                                                        _7 = true;
                                                        break 'b6;
                                                    }
                                                }
                                                1 => {
                                                    'b8: {
                                                        _7 = true;
                                                        break 'b6;
                                                    }
                                                }
                                                _ => {
                                                }
                                            }
                                        }
                                        _ => {
                                        }
                                    }
                                    'b9: {
                                        _7 = false;
                                        break 'b6;
                                    }
                                }
                            }
                            if _7 {
                            } else {
                                break 'b3;
                            }
                        }
                        break 'b2;
                    }
                    _17 = _3.cast::<u64>().read();
                    _18 = 2usize;
                    _57 = _0.wrapping_add(8).cast::<T36_MaxSample>().wrapping_add(_18).cast::<u8>();
                    _19 = _57.cast::<u64>().read();
                    _16 = f227_saturating_sub(_17, _19);
                    _20 = _0.cast::<u64>().read();
                    _8 = _16 > _20;
                    if _8 {
                    } else {
                        break 'b1;
                    }
                }
                _22 = _3.cast::<T36_MaxSample>().read();
                _23 = _3.cast::<T36_MaxSample>().read();
                _24 = _3.cast::<T36_MaxSample>().read();
                _21 = [_22, _23, _24];
                _0.wrapping_add(8).cast::<[T36_MaxSample; 3]>().write(_21);
                return ();
            }
        }
        {
            let mut storage = core::mem::MaybeUninit::<T106_Option>::uninit();
            _26 = (&raw mut storage).cast::<u8>();
            _27 = _3.wrapping_add(8);
            _29 = 1usize;
            _57 = _0.wrapping_add(8).cast::<T36_MaxSample>().wrapping_add(_29).cast::<u8>();
            _28 = _57.wrapping_add(8);
            _30 = f651_partial_cmp(_27, _28);
            _26.cast::<T106_Option>().write(_30);
            'b10: {
                _54 = <T106_Option as rt::Enum>::variant(_26, true);
                match _54 as u32 {
                    1 => {
                        _54 = <T107_Ordering as rt::Enum>::variant(_26, true);
                        match _54 as u32 {
                            2 => {
                                'b11: {
                                    _25 = true;
                                    break 'b10;
                                }
                            }
                            1 => {
                                'b12: {
                                    _25 = true;
                                    break 'b10;
                                }
                            }
                            _ => {
                            }
                        }
                    }
                    _ => {
                    }
                }
                'b13: {
                    _25 = false;
                    break 'b10;
                }
            }
        }
        if _25 {
            _33 = 0usize;
            _57 = _0.wrapping_add(8).cast::<T36_MaxSample>().wrapping_add(_33).cast::<u8>();
            _32 = _57.cast::<T36_MaxSample>().read();
            _34 = _3.cast::<T36_MaxSample>().read();
            _35 = _3.cast::<T36_MaxSample>().read();
            _31 = [_32, _34, _35];
            _0.wrapping_add(8).cast::<[T36_MaxSample; 3]>().write(_31);
        } else {
            {
                let mut storage = core::mem::MaybeUninit::<T106_Option>::uninit();
                _37 = (&raw mut storage).cast::<u8>();
                _38 = _3.wrapping_add(8);
                _40 = 2usize;
                _57 = _0.wrapping_add(8).cast::<T36_MaxSample>().wrapping_add(_40).cast::<u8>();
                _39 = _57.wrapping_add(8);
                _41 = f651_partial_cmp(_38, _39);
                _37.cast::<T106_Option>().write(_41);
                'b14: {
                    _54 = <T106_Option as rt::Enum>::variant(_37, true);
                    match _54 as u32 {
                        1 => {
                            _54 = <T107_Ordering as rt::Enum>::variant(_37, true);
                            match _54 as u32 {
                                2 => {
                                    'b15: {
                                        _36 = true;
                                        break 'b14;
                                    }
                                }
                                1 => {
                                    'b16: {
                                        _36 = true;
                                        break 'b14;
                                    }
                                }
                                _ => {
                                }
                            }
                        }
                        _ => {
                        }
                    }
                    'b17: {
                        _36 = false;
                        break 'b14;
                    }
                }
            }
            if _36 {
                _44 = 0usize;
                _57 = _0.wrapping_add(8).cast::<T36_MaxSample>().wrapping_add(_44).cast::<u8>();
                _43 = _57.cast::<T36_MaxSample>().read();
                _46 = 1usize;
                _57 = _0.wrapping_add(8).cast::<T36_MaxSample>().wrapping_add(_46).cast::<u8>();
                _45 = _57.cast::<T36_MaxSample>().read();
                _47 = _3.cast::<T36_MaxSample>().read();
                _42 = [_43, _45, _47];
                _0.wrapping_add(8).cast::<[T36_MaxSample; 3]>().write(_42);
            }
        }
        _48 = _0;
        _50 = _3.cast::<T36_MaxSample>().read();
        _49 = f652_subwin_update(_48, _50);
    }
    return ();
}

/// `kongest::bbr3::max_filter::impl-MaxFilter::get_max`
pub unsafe fn f530_get_max(mut _0: *mut u8) -> u64 {
    let mut _1: u64;
    let mut _2: T11_Option;
    let mut _3: usize;
    let mut _10: *mut u8;
    _3 = 0usize;
    _10 = _0.wrapping_add(8).cast::<T36_MaxSample>().wrapping_add(_3).cast::<u8>();
    _2 = _10.wrapping_add(8).cast::<T11_Option>().read();
    _1 = f653_unwrap_or(_2, 0u64);
    return _1;
}

/// `kongest::bbr3::impl-Bbr3::check_startup_high_loss`
pub unsafe fn f531_check_startup_high_loss(mut _0: *mut u8) -> () {
    let mut _1: bool;
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: bool;
    let mut _5: bool;
    let mut _6: *mut u8;
    let mut _7: u64;
    let mut _8: *mut u8;
    let mut _9: u64;
    let mut _10: u64;
    let mut _11: u64;
    let mut _12: T39_Sample;
    let mut _13: bool;
    let mut _14: u64;
    let mut _15: u64;
    let mut _16: u64;
    let mut _17: T31_Option;
    let mut _18: T29_BbrState;
    let mut _19: u64;
    let mut _23: u32;
    _1 = _0.wrapping_add(rt::pick(1569, 1593)).cast::<bool>().read();
    if _1 {
        return ();
    }
    'b0: {
        'b1: {
            _2 = _0.wrapping_add(rt::pick(1586, 1610)).cast::<bool>().read();
            if _2 {
            } else {
                break 'b1;
            }
            _6 = _0;
            _3 = f654_in_recovery_for_a_full_round(_6);
            if _3 {
            } else {
                break 'b1;
            }
            _7 = _0.wrapping_add(rt::pick(1496, 1520)).cast::<u64>().read();
            _4 = _7 >= 6u64;
            if _4 {
            } else {
                break 'b1;
            }
            _8 = _0;
            _5 = f655_is_inflight_too_high(_8);
            if _5 {
            } else {
                break 'b1;
            }
            _10 = _0.wrapping_add(rt::pick(1296, 1320)).cast::<u64>().read();
            _11 = _0.wrapping_add(rt::pick(1368, 1392)).cast::<u64>().read();
            _9 = f174_max(_10, _11);
            'b2: {
                'b3: {
                    _23 = <T38_Option as rt::Enum>::variant(_0.wrapping_add(328), true);
                    match _23 as u32 {
                        1 => {
                        }
                        _ => {
                            break 'b3;
                        }
                    }
                    _12 = _0.wrapping_add(328).cast::<T39_Sample>().read();
                    _14 = _9;
                    _15 = _12.f2;
                    _13 = _14 < _15;
                    if _13 {
                    } else {
                        break 'b3;
                    }
                    _16 = _12.f2;
                    _9 = _16;
                    break 'b2;
                }
            }
            _18 = T29_BbrState::v0();
            _17 = T31_Option::v1(_18);
            _0.wrapping_add(144).cast::<T31_Option>().write(_17);
            _19 = _9;
            _0.wrapping_add(rt::pick(1328, 1352)).cast::<u64>().write(_19);
            _0.wrapping_add(rt::pick(1569, 1593)).cast::<bool>().write(true);
            _0.wrapping_add(rt::pick(1571, 1595)).cast::<bool>().write(true);
            break 'b0;
        }
    }
    return ();
}

/// `kongest::bbr3::impl-Bbr3::check_startup_done::promoted-0`
pub static S23_promoted_0: rt::Static<T29_BbrState> = rt::Static::new(unsafe { T29_BbrState::v0() });

/// `kongest::bbr3::impl-Bbr3::check_drain_done::promoted-0`
pub static S24_promoted_0: rt::Static<T29_BbrState> = rt::Static::new(unsafe { T29_BbrState::v1() });

/// `kongest::bbr3::impl-Bbr3::enter_probe_bw`
pub unsafe fn f532_enter_probe_bw(mut _0: *mut u8, mut _1: T4_Instant) -> () {
    let mut _2: T27_Gain;
    let mut _3: *mut u8;
    let mut _4: ();
    _2 = _0.wrapping_add(rt::pick(1216, 1240)).cast::<T27_Gain>().read();
    _0.wrapping_add(rt::pick(1208, 1232)).cast::<T27_Gain>().write(_2);
    _3 = _0;
    _4 = f401_start_probe_bw_down(_3, _1);
    return ();
}

/// `kongest::bbr3::impl-Bbr3::adapt_long_term_model`
pub unsafe fn f533_adapt_long_term_model(mut _0: *mut u8, mut _1: u64, mut _2: T4_Instant) -> bool {
    let mut _3: bool;
    let mut _4: bool;
    let mut _5: bool;
    let mut _6: bool;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: T39_Sample;
    let mut _10: bool;
    let mut _11: bool;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _14: *mut u8;
    let mut _15: bool;
    let mut _16: bool;
    let mut _17: *mut u8;
    let mut _18: ();
    let mut _19: bool;
    let mut _20: bool;
    let mut _21: *mut u8;
    let mut _22: bool;
    let mut _23: u64;
    let mut _24: T39_Sample;
    let mut _25: bool;
    let mut _26: u64;
    let mut _27: u64;
    let mut _28: u64;
    let mut _29: bool;
    let mut _30: *mut u8;
    let mut _31: *mut u8;
    let mut _32: *mut u8;
    let mut _33: *mut u8;
    let mut _34: ();
    let mut _38: u32;
    'b0: {
        'b1: {
            _4 = _0.wrapping_add(rt::pick(1575, 1599)).cast::<bool>().read();
            if _4 {
            } else {
                break 'b1;
            }
            _5 = _0.wrapping_add(rt::pick(1567, 1591)).cast::<bool>().read();
            if _5 {
            } else {
                break 'b1;
            }
            'b2: {
                'b3: {
                    _7 = _0.wrapping_add(rt::pick(896, 920));
                    _38 = <T58_Option as rt::Enum>::variant(_7, true);
                    match _38 as u32 {
                        1 => {
                        }
                        _ => {
                            break 'b3;
                        }
                    }
                    _8 = _7;
                    _8.wrapping_add(65).cast::<bool>().write(false);
                    break 'b2;
                }
            }
            _0.wrapping_add(rt::pick(1576, 1600)).cast::<bool>().write(false);
            _0.wrapping_add(rt::pick(1575, 1599)).cast::<bool>().write(false);
            'b4: {
                'b5: {
                    _38 = <T29_BbrState as rt::Enum>::variant(_0.wrapping_add(rt::pick(1564, 1588)), true);
                    match _38 as u32 {
                        2 => {
                        }
                        _ => {
                            break 'b5;
                        }
                    }
                    _38 = <T38_Option as rt::Enum>::variant(_0.wrapping_add(328), true);
                    match _38 as u32 {
                        1 => {
                        }
                        _ => {
                            break 'b5;
                        }
                    }
                    _9 = _0.wrapping_add(328).cast::<T39_Sample>().read();
                    _11 = _9.f1;
                    _10 = !_11;
                    if _10 {
                    } else {
                        break 'b5;
                    }
                    _12 = _0;
                    _13 = f546_advance_max_bw_filter(_12, _2);
                    break 'b4;
                }
            }
            _14 = _0.wrapping_add(rt::pick(1579, 1603));
            _6 = f656_take(_14);
            'b6: {
                'b7: {
                    _38 = <T29_BbrState as rt::Enum>::variant(_0.wrapping_add(rt::pick(1564, 1588)), true);
                    match _38 as u32 {
                        2 => {
                        }
                        _ => {
                            break 'b7;
                        }
                    }
                    if _6 {
                    } else {
                        break 'b7;
                    }
                    _16 = _0.wrapping_add(rt::pick(1577, 1601)).cast::<bool>().read();
                    _15 = !_16;
                    if _15 {
                    } else {
                        break 'b7;
                    }
                    _17 = _0;
                    _18 = f265_start_probe_bw_refill(_17);
                    return true;
                }
            }
            break 'b0;
        }
    }
    _21 = _0;
    _20 = f655_is_inflight_too_high(_21);
    _19 = !_20;
    if _19 {
        _23 = _0.wrapping_add(rt::pick(1328, 1352)).cast::<u64>().read();
        _22 = _23 == 18446744073709551615u64;
        if _22 {
            return false;
        }
        'b8: {
            'b9: {
                _38 = <T38_Option as rt::Enum>::variant(_0.wrapping_add(328), true);
                match _38 as u32 {
                    1 => {
                    }
                    _ => {
                        break 'b9;
                    }
                }
                _24 = _0.wrapping_add(328).cast::<T39_Sample>().read();
                _26 = _24.f5;
                _27 = _0.wrapping_add(rt::pick(1328, 1352)).cast::<u64>().read();
                _25 = _26 > _27;
                if _25 {
                } else {
                    break 'b9;
                }
                _28 = _24.f5;
                _0.wrapping_add(rt::pick(1328, 1352)).cast::<u64>().write(_28);
                break 'b8;
            }
        }
        _30 = _0.wrapping_add(rt::pick(1564, 1588));
        _32 = S32_promoted_0.get();
        _31 = _32;
        _29 = f260_eq(_30, _31);
        if _29 {
            _33 = _0;
            _34 = f657_probe_inflight_long_term_upward(_33, _1);
        }
    }
    _3 = false;
    return _3;
}

/// `kongest::bbr3::impl-Bbr3::maybe_enter_probe_bw_refill`
pub unsafe fn f534_maybe_enter_probe_bw_refill(mut _0: *mut u8, mut _1: T4_Instant) -> bool {
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: bool;
    let mut _6: *mut u8;
    let mut _7: T1_Duration;
    let mut _8: T4_Instant;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: ();
    'b0: {
        'b1: {
            'b2: {
                'b3: {
                    _7 = _0.wrapping_add(rt::pick(1064, 1088)).cast::<T1_Duration>().read();
                    _8 = _1;
                    _6 = _0;
                    _3 = f658_has_elapsed_in_phase(_6, _7, _8);
                    if _3 {
                    } else {
                        break 'b3;
                    }
                    break 'b2;
                }
                _9 = _0;
                _4 = f659_is_reno_coexistence_probe_time(_9);
                if _4 {
                } else {
                    break 'b1;
                }
            }
            _0.wrapping_add(rt::pick(1574, 1598)).cast::<bool>().write(false);
            _10 = _0;
            _11 = f265_start_probe_bw_refill(_10);
            return true;
        }
    }
    _2 = false;
    return _2;
}

/// `kongest::bbr3::impl-Bbr3::maybe_update_budget_and_time_to_cruise`
pub unsafe fn f535_maybe_update_budget_and_time_to_cruise(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _2: bool;
    let mut _3: u64;
    let mut _4: u64;
    let mut _5: *mut u8;
    let mut _6: bool;
    let mut _7: u64;
    let mut _8: u64;
    let mut _10: *mut u8;
    let mut _11: T32_Bandwidth;
    let mut _12: T32_Bandwidth;
    let mut _13: T27_Gain;
    let mut _14: T33_Cap;
    _3 = _0.wrapping_add(rt::pick(1120, 1144)).cast::<u64>().read();
    _5 = _0;
    _4 = f577_inflight_with_headroom(_5);
    _2 = _3 > _4;
    if _2 {
        return false;
    }
    _7 = _0.wrapping_add(rt::pick(1120, 1144)).cast::<u64>().read();
    _12 = _0.wrapping_add(rt::pick(1264, 1288)).cast::<T32_Bandwidth>().read();
    _14 = _0.wrapping_add(rt::pick(1544, 1568)).cast::<T33_Cap>().read();
    _11 = f274_min(_12, _14);
    _13 = f362_ONE();
    _10 = _0;
    _8 = f419_get_inflight(_10, _11, _13);
    _6 = _7 > _8;
    if _6 {
        return false;
    }
    _1 = true;
    return _1;
}

/// `kongest::bbr3::impl-Bbr3::start_probe_bw_cruise`
pub unsafe fn f536_start_probe_bw_cruise(mut _0: *mut u8) -> () {
    let mut _1: T29_BbrState;
    let mut _2: T30_ProbeBwSubstate;
    let mut _3: T27_Gain;
    let mut _4: T27_Gain;
    _2 = T30_ProbeBwSubstate::v1();
    _1 = T29_BbrState::v2(_2);
    _0.wrapping_add(rt::pick(1564, 1588)).cast::<T29_BbrState>().write(_1);
    _3 = _0.wrapping_add(rt::pick(1160, 1184)).cast::<T27_Gain>().read();
    _0.wrapping_add(rt::pick(1152, 1176)).cast::<T27_Gain>().write(_3);
    _4 = _0.wrapping_add(rt::pick(1216, 1240)).cast::<T27_Gain>().read();
    _0.wrapping_add(rt::pick(1208, 1232)).cast::<T27_Gain>().write(_4);
    return ();
}

/// `kongest::bbr3::impl-Bbr3::start_probe_bw_up`
pub unsafe fn f537_start_probe_bw_up(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: ();
    let mut _3: *mut u8;
    let mut _4: ();
    let mut _5: T39_Sample;
    let mut _6: T32_Bandwidth;
    let mut _7: T29_BbrState;
    let mut _8: T30_ProbeBwSubstate;
    let mut _9: T27_Gain;
    let mut _10: T27_Gain;
    let mut _11: *mut u8;
    let mut _12: ();
    let mut _16: u32;
    _1 = _0;
    _2 = f428_start_round(_1);
    _3 = _0;
    _4 = f259_reset_full_bw(_3);
    'b0: {
        'b1: {
            _16 = <T38_Option as rt::Enum>::variant(_0.wrapping_add(328), true);
            match _16 as u32 {
                1 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _5 = _0.wrapping_add(328).cast::<T39_Sample>().read();
            _6 = _5.f0;
            _0.wrapping_add(rt::pick(1432, 1456)).cast::<T32_Bandwidth>().write(_6);
            break 'b0;
        }
    }
    _8 = T30_ProbeBwSubstate::v3();
    _7 = T29_BbrState::v2(_8);
    _0.wrapping_add(rt::pick(1564, 1588)).cast::<T29_BbrState>().write(_7);
    _9 = _0.wrapping_add(rt::pick(1176, 1200)).cast::<T27_Gain>().read();
    _0.wrapping_add(rt::pick(1152, 1176)).cast::<T27_Gain>().write(_9);
    _10 = _0.wrapping_add(rt::pick(1224, 1248)).cast::<T27_Gain>().read();
    _0.wrapping_add(rt::pick(1208, 1232)).cast::<T27_Gain>().write(_10);
    _11 = _0;
    _12 = f660_raise_inflight_long_term_slope(_11);
    return ();
}

/// `kongest::bbr3::impl-Bbr3::maybe_go_down`
pub unsafe fn f538_maybe_go_down(mut _0: *mut u8, mut _1: u64) -> bool {
    let mut _2: bool;
    let mut _3: u64;
    let mut _4: u64;
    let mut _5: bool;
    let mut _6: bool;
    let mut _7: u64;
    let mut _8: bool;
    let mut _9: bool;
    let mut _10: u64;
    let mut _11: u64;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _14: T39_Sample;
    let mut _15: T32_Bandwidth;
    let mut _16: bool;
    let mut _20: u32;
    _4 = _0.wrapping_add(rt::pick(1120, 1144)).cast::<u64>().read();
    _3 = f168_saturating_add(_4, _1);
    'b0: {
        'b1: {
            _5 = _0.wrapping_add(rt::pick(1577, 1601)).cast::<bool>().read();
            if _5 {
            } else {
                break 'b1;
            }
            _7 = _0.wrapping_add(rt::pick(1328, 1352)).cast::<u64>().read();
            _6 = _3 >= _7;
            if _6 {
            } else {
                break 'b1;
            }
            _0.wrapping_add(rt::pick(1579, 1603)).cast::<bool>().write(true);
            return true;
        }
    }
    'b2: {
        'b3: {
            _8 = _0.wrapping_add(rt::pick(1565, 1589)).cast::<bool>().read();
            if _8 {
            } else {
                break 'b3;
            }
            _10 = _0.wrapping_add(rt::pick(1128, 1152)).cast::<u64>().read();
            _11 = _0.wrapping_add(rt::pick(1328, 1352)).cast::<u64>().read();
            _9 = _10 >= _11;
            if _9 {
            } else {
                break 'b3;
            }
            _12 = _0;
            _13 = f259_reset_full_bw(_12);
            'b4: {
                'b5: {
                    _20 = <T38_Option as rt::Enum>::variant(_0.wrapping_add(328), true);
                    match _20 as u32 {
                        1 => {
                        }
                        _ => {
                            break 'b5;
                        }
                    }
                    _14 = _0.wrapping_add(328).cast::<T39_Sample>().read();
                    _15 = _14.f0;
                    _0.wrapping_add(rt::pick(1432, 1456)).cast::<T32_Bandwidth>().write(_15);
                    break 'b4;
                }
            }
            break 'b2;
        }
        _16 = _0.wrapping_add(rt::pick(1571, 1595)).cast::<bool>().read();
        if _16 {
            return true;
        }
    }
    _2 = false;
    return _2;
}

/// `kongest::bbr3::impl-Bbr3::maybe_fill_probe_bw_up`
pub unsafe fn f539_maybe_fill_probe_bw_up(mut _0: *mut u8, mut _1: T4_Instant) -> () {
    let mut _2: *mut u8;
    let mut _3: bool;
    let mut _4: T10_Option;
    let mut _5: T157_closure_1;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: bool;
    let mut _9: bool;
    let mut _10: T10_Option;
    let mut _11: T4_Instant;
    {
        let mut storage = core::mem::MaybeUninit::<T4_Instant>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<T4_Instant>().write(_1);
        _4 = _0.wrapping_add(560).cast::<T10_Option>().read();
        _6 = _2;
        _7 = _0.wrapping_add(rt::pick(1064, 1088));
        _5 = T157_closure_1 { f0: _6, f1: _7 };
        _3 = f661_is_none_or(_4, _5);
        'b0: {
            'b1: {
                _9 = _0.wrapping_add(rt::pick(1574, 1598)).cast::<bool>().read();
                _8 = !_9;
                if _8 {
                } else {
                    break 'b1;
                }
                if _3 {
                } else {
                    break 'b1;
                }
                _0.wrapping_add(rt::pick(1574, 1598)).cast::<bool>().write(true);
                _11 = _2.cast::<T4_Instant>().read();
                _10 = T10_Option::v1(_11);
                _0.wrapping_add(560).cast::<T10_Option>().write(_10);
                break 'b0;
            }
        }
        return ();
    }
    rt::unreachable()
}

/// `core::option::impl-Option-T-3::is_some_and<kio::clock::Instant, kongest::bbr3::impl-Bbr3::update_min_rtt::closure-1<non_null, non_null>, impl kongest::bbr3::impl-Bbr3::update_min_rtt::closure-1::FnOnce, impl core::ops::impl-Drop-for-T<kongest::bbr3::impl-Bbr3::update_min_rtt::closure-1<non_null, non_null>>>`
#[inline]
pub unsafe fn f540_is_some_and(mut _0: T10_Option, mut _1: T138_closure_1) -> bool {
    let mut _2: *mut u8;
    let mut _3: bool;
    let mut _4: T4_Instant;
    let mut _5: T138_closure_1;
    let mut _6: T109_generated_f8fa5e1c5000811a;
    let mut _7: bool;
    let mut _8: *mut u8;
    let mut _11: u32;
    let mut _12: ();
    {
        let mut storage = core::mem::MaybeUninit::<T138_closure_1>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _7 = false;
        _2.cast::<T138_closure_1>().write(_1);
        _7 = true;
        _11 = rt::Enum::variant_of(&_0);
        match _11 as u32 {
            1 => {
                _4 = rt::field::<_, T4_Instant>(&_0, 1, 8);
                _5 = _2.cast::<T138_closure_1>().read();
                _7 = false;
                _6 = T109_generated_f8fa5e1c5000811a { f0: _4 };
                _3 = f662_call_once(_5, _6);
            }
            0 => {
                _3 = false;
            }
            _ => {
                rt::unreachable();
            }
        }
        if _7 {
            _8 = _2;
            _12 = f663_drop(_8);
        }
        _7 = false;
        return _3;
    }
    rt::unreachable()
}

/// `kongest::bbr3::impl-Bbr3::bdp_multiple`
pub unsafe fn f541_bdp_multiple(mut _0: *mut u8, mut _1: T32_Bandwidth, mut _2: T27_Gain) -> u64 {
    let mut _3: u64;
    let mut _4: bool;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: T1_Duration;
    let mut _9: u64;
    let mut _10: u64;
    let mut _11: f64;
    let mut _12: f64;
    let mut _13: T32_Bandwidth;
    let mut _14: T1_Duration;
    let mut _15: f64;
    let mut _16: f64;
    let mut _17: f64;
    let mut _18: u64;
    {
        let mut storage = core::mem::MaybeUninit::<T1_Duration>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        _5 = _0.wrapping_add(rt::pick(1000, 1024));
        _8 = f197_from_secs(18446744073709551615u64);
        _7.cast::<T1_Duration>().write(_8);
        _6 = _7;
        _4 = f403_eq(_5, _6);
    }
    if _4 {
        _9 = _0.wrapping_add(rt::pick(1104, 1128)).cast::<u64>().read();
        return _9;
    }
    _13 = _1;
    _14 = _0.wrapping_add(rt::pick(1000, 1024)).cast::<T1_Duration>().read();
    _12 = f445_during(_13, _14);
    _11 = f269_round(_12);
    _10 = f270_to_u64(_11);
    _0.wrapping_add(rt::pick(1296, 1320)).cast::<u64>().write(_10);
    _16 = f186_get(_2);
    _18 = _0.wrapping_add(rt::pick(1296, 1320)).cast::<u64>().read();
    _17 = f184_to_f64(_18);
    _15 = _16 * _17;
    _3 = f270_to_u64(_15);
    return _3;
}

/// `core::cmp::Ord::min<core::time::Duration, impl core::time::Duration::impl-Ord, impl core::ops::impl-Drop-for-T<core::time::Duration>>`
pub unsafe fn f542_min(mut _0: T1_Duration, mut _1: T1_Duration) -> T1_Duration {
    let mut _2: T1_Duration;
    _2 = f664_min(_0, _1);
    return _2;
}

/// `kongest::bbr3::impl-Bbr3::skips_probe_rtt`
pub unsafe fn f543_skips_probe_rtt(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    _1 = _0.wrapping_add(rt::pick(1573, 1597)).cast::<bool>().read();
    return _1;
}

/// `core::time::Duration::impl-PartialOrd::partial_cmp`
#[inline]
pub unsafe fn f544_partial_cmp(mut _0: *mut u8, mut _1: *mut u8) -> T106_Option {
    let mut _2: T106_Option;
    let mut _3: bool;
    let mut _4: T107_Ordering;
    let mut _5: bool;
    let mut _6: T107_Ordering;
    let mut _7: bool;
    let mut _8: T107_Ordering;
    let mut _9: bool;
    let mut _10: T107_Ordering;
    let mut _11: T107_Ordering;
    let mut _12: u64;
    let mut _13: u64;
    let mut _14: u64;
    let mut _15: u64;
    let mut _16: u32;
    let mut _17: u32;
    let mut _18: u32;
    let mut _19: u32;
    _12 = _0.cast::<u64>().read();
    _13 = _1.cast::<u64>().read();
    _3 = _12 < _13;
    if _3 {
        _4 = T107_Ordering::v0();
        _2 = T106_Option::v1(_4);
        return _2;
    }
    _14 = _0.cast::<u64>().read();
    _15 = _1.cast::<u64>().read();
    _5 = _14 > _15;
    if _5 {
        _6 = T107_Ordering::v2();
        _2 = T106_Option::v1(_6);
        return _2;
    }
    _16 = _0.wrapping_add(8).cast::<u32>().read();
    _17 = _1.wrapping_add(8).cast::<u32>().read();
    _7 = _16 < _17;
    if _7 {
        _8 = T107_Ordering::v0();
        _2 = T106_Option::v1(_8);
        return _2;
    }
    _18 = _0.wrapping_add(8).cast::<u32>().read();
    _19 = _1.wrapping_add(8).cast::<u32>().read();
    _9 = _18 > _19;
    if _9 {
        _10 = T107_Ordering::v2();
        _2 = T106_Option::v1(_10);
        return _2;
    }
    _11 = T107_Ordering::v1();
    _2 = T106_Option::v1(_11);
    return _2;
}

/// `kongest::bbr3::impl-Bbr3::check_probe_rtt::promoted-0`
pub static S25_promoted_0: rt::Static<T29_BbrState> = rt::Static::new(unsafe { T29_BbrState::v3() });

/// `core::option::impl-Option-T-3::is_some_and<kongest::rate::Sample, kongest::bbr3::impl-Bbr3::check_probe_rtt::closure-1, impl kongest::bbr3::impl-Bbr3::check_probe_rtt::closure-1::FnOnce, impl core::ops::impl-Drop-for-T<kongest::bbr3::impl-Bbr3::check_probe_rtt::closure-1>>`
#[inline]
pub unsafe fn f545_is_some_and(mut _0: T38_Option, mut _1: T139_closure_1) -> bool {
    let mut _2: *mut u8;
    let mut _3: bool;
    let mut _4: T39_Sample;
    let mut _5: T139_closure_1;
    let mut _6: T158_generated_f8fa5e1c5000811a;
    let mut _7: bool;
    let mut _8: *mut u8;
    let mut _11: u32;
    let mut _12: ();
    {
        let mut storage = core::mem::MaybeUninit::<T139_closure_1>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _7 = false;
        _2.cast::<T139_closure_1>().write(_1);
        _7 = true;
        _11 = rt::Enum::variant_of(&_0);
        match _11 as u32 {
            1 => {
                _4 = rt::field::<_, T39_Sample>(&_0, 1, 0);
                _5 = _2.cast::<T139_closure_1>().read();
                _7 = false;
                _6 = T158_generated_f8fa5e1c5000811a { f0: _4 };
                _3 = f665_call_once(_5, _6);
            }
            0 => {
                _3 = false;
            }
            _ => {
                rt::unreachable();
            }
        }
        if _7 {
            _8 = _2;
            _12 = f666_drop(_8);
        }
        _7 = false;
        return _3;
    }
    rt::unreachable()
}

/// `kongest::bbr3::impl-Bbr3::advance_max_bw_filter`
pub unsafe fn f546_advance_max_bw_filter(mut _0: *mut u8, mut _1: T4_Instant) -> () {
    let mut _2: *mut u8;
    let mut _3: ();
    let mut _4: T32_Bandwidth;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: ();
    let mut _8: T10_Option;
    _2 = _0.wrapping_add(rt::pick(1376, 1400));
    _3 = f646_advance(_2);
    _5 = _0.wrapping_add(rt::pick(1376, 1400));
    _4 = f442_max(_5);
    _0.wrapping_add(rt::pick(1264, 1288)).cast::<T32_Bandwidth>().write(_4);
    _6 = _0.wrapping_add(rt::pick(1400, 1424));
    _7 = f646_advance(_6);
    _8 = T10_Option::v1(_1);
    _0.wrapping_add(152).cast::<T10_Option>().write(_8);
    return ();
}

/// `kongest::bbr3::impl-Bbr3::save_cwnd`
pub unsafe fn f547_save_cwnd(mut _0: *mut u8) -> () {
    let mut _1: bool;
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: bool;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: u64;
    let mut _9: u64;
    let mut _10: u64;
    let mut _11: u64;
    'b0: {
        'b1: {
            _3 = _0.wrapping_add(rt::pick(1583, 1607)).cast::<bool>().read();
            _1 = !_3;
            if _1 {
            } else {
                break 'b1;
            }
            _5 = _0.wrapping_add(rt::pick(1564, 1588));
            _7 = S33_promoted_0.get();
            _6 = _7;
            _4 = f260_eq(_5, _6);
            _2 = !_4;
            if _2 {
            } else {
                break 'b1;
            }
            _8 = _0.wrapping_add(rt::pick(1128, 1152)).cast::<u64>().read();
            _0.wrapping_add(rt::pick(1520, 1544)).cast::<u64>().write(_8);
            break 'b0;
        }
        _10 = _0.wrapping_add(rt::pick(1520, 1544)).cast::<u64>().read();
        _11 = _0.wrapping_add(rt::pick(1128, 1152)).cast::<u64>().read();
        _9 = f262_max(_10, _11);
        _0.wrapping_add(rt::pick(1520, 1544)).cast::<u64>().write(_9);
    }
    return ();
}

/// `kongest::bbr3::impl-Bbr3::enter_probe_rtt`
pub unsafe fn f548_enter_probe_rtt(mut _0: *mut u8) -> () {
    let mut _1: T29_BbrState;
    let mut _2: T27_Gain;
    let mut _3: T27_Gain;
    _1 = T29_BbrState::v3();
    _0.wrapping_add(rt::pick(1564, 1588)).cast::<T29_BbrState>().write(_1);
    _0.wrapping_add(rt::pick(1579, 1603)).cast::<bool>().write(false);
    _2 = _0.wrapping_add(rt::pick(1160, 1184)).cast::<T27_Gain>().read();
    _0.wrapping_add(rt::pick(1152, 1176)).cast::<T27_Gain>().write(_2);
    _3 = _0.wrapping_add(rt::pick(1232, 1256)).cast::<T27_Gain>().read();
    _0.wrapping_add(rt::pick(1208, 1232)).cast::<T27_Gain>().write(_3);
    return ();
}

/// `kongest::bbr3::impl-Bbr3::check_probe_rtt::promoted-1`
pub static S26_promoted_1: rt::Static<T29_BbrState> = rt::Static::new(unsafe { T29_BbrState::v3() });

/// `kongest::bbr3::impl-Bbr3::handle_probe_rtt`
pub unsafe fn f549_handle_probe_rtt(mut _0: *mut u8, mut _1: T4_Instant, mut _2: *mut u8) -> () {
    let mut _3: *mut u8;
    let mut _5: *mut u8;
    let mut _6: u64;
    let mut _7: ();
    let mut _8: bool;
    let mut _9: bool;
    let mut _10: *mut u8;
    let mut _11: u64;
    let mut _12: u64;
    let mut _13: *mut u8;
    let mut _14: T10_Option;
    let mut _15: T4_Instant;
    let mut _16: T10_Option;
    let mut _17: *mut u8;
    let mut _18: T1_Duration;
    let mut _19: T4_Instant;
    let mut _20: *mut u8;
    let mut _21: ();
    let mut _22: bool;
    let mut _23: *mut u8;
    let mut _24: bool;
    let mut _25: bool;
    let mut _26: *mut u8;
    let mut _27: ();
    let mut _28: T4_Instant;
    {
        let mut storage = core::mem::MaybeUninit::<T4_Instant>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        _3.cast::<T4_Instant>().write(_1);
        _6 = _0.wrapping_add(rt::pick(1120, 1144)).cast::<u64>().read();
        _5 = _2;
        _7 = f88_mark_app_limited(_5, _6);
        'b0: {
            'b1: {
                _10 = _0.wrapping_add(624);
                _8 = f667_is_none(_10);
                if _8 {
                } else {
                    break 'b1;
                }
                _11 = _0.wrapping_add(rt::pick(1120, 1144)).cast::<u64>().read();
                _13 = _0;
                _12 = f421_probe_rtt_cwnd(_13);
                _9 = _11 <= _12;
                if _9 {
                } else {
                    break 'b1;
                }
                _17 = _3;
                _18 = _0.wrapping_add(rt::pick(1048, 1072)).cast::<T1_Duration>().read();
                _16 = f313_checked_add(_17, _18);
                _19 = _3.cast::<T4_Instant>().read();
                _15 = f164_unwrap_or(_16, _19);
                _14 = T10_Option::v1(_15);
                _0.wrapping_add(624).cast::<T10_Option>().write(_14);
                _0.wrapping_add(rt::pick(1585, 1609)).cast::<bool>().write(false);
                _20 = _0;
                _21 = f428_start_round(_20);
                break 'b0;
            }
            _23 = _0.wrapping_add(624);
            _22 = f668_is_some(_23);
            if _22 {
                _24 = _0.wrapping_add(rt::pick(1567, 1591)).cast::<bool>().read();
                if _24 {
                    _0.wrapping_add(rt::pick(1585, 1609)).cast::<bool>().write(true);
                }
                _25 = _0.wrapping_add(rt::pick(1585, 1609)).cast::<bool>().read();
                if _25 {
                    _26 = _0;
                    _28 = _3.cast::<T4_Instant>().read();
                    _27 = f364_check_probe_rtt_done(_26, _28);
                }
            }
        }
        return ();
    }
    rt::unreachable()
}

/// `kongest::bbr3::impl-Bbr3::check_recovery_done::closure-1::FnOnce::call_once`
pub unsafe fn f550_call_once(mut _0: T120_closure_1, mut _1: T109_generated_f8fa5e1c5000811a) -> bool {
    let mut _2: *mut u8;
    let mut _3: bool;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: T4_Instant;
    let mut _8: T106_Option;
    let mut _9: *mut u8;
    let mut _12: u32;
    {
        let mut storage = core::mem::MaybeUninit::<T4_Instant>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T106_Option>::uninit();
            _4 = (&raw mut storage).cast::<u8>();
            _7 = _1.f0;
            _2.cast::<T4_Instant>().write(_7);
            _9 = _0.f0;
            _5 = _9;
            _6 = _2;
            _8 = f451_partial_cmp(_5, _6);
            _4.cast::<T106_Option>().write(_8);
            'b0: {
                'b1: {
                    _12 = <T106_Option as rt::Enum>::variant(_4, true);
                    match _12 as u32 {
                        1 => {
                        }
                        _ => {
                            break 'b1;
                        }
                    }
                    _12 = <T107_Ordering as rt::Enum>::variant(_4, true);
                    match _12 as u32 {
                        2 => {
                        }
                        _ => {
                            break 'b1;
                        }
                    }
                    _3 = true;
                    break 'b0;
                }
                'b2: {
                    _3 = false;
                    break 'b0;
                }
            }
            return _3;
        }
    }
    rt::unreachable()
}

/// `core::ops::impl-Drop-for-T::drop<kongest::bbr3::impl-Bbr3::check_recovery_done::closure-1<non_null>>`
#[inline]
pub unsafe fn f551_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `kongest::bbr3::impl-Bbr3::finish_ack::closure-2::Fn::call`
pub unsafe fn f552_call(mut _0: *mut u8, mut _1: T121_generated_f8fa5e1c5000811a) -> bool {
    let mut _2: *mut u8;
    let mut _3: bool;
    _2 = _1.f0;
    _3 = f669_active(_2);
    return _3;
}

/// `kongest::bbr3::impl-Bbr3::finish_ack::closure-3::Fn::call`
pub unsafe fn f553_call(mut _0: *mut u8, mut _1: T121_generated_f8fa5e1c5000811a) -> bool {
    let mut _2: *mut u8;
    let mut _3: bool;
    _2 = _1.f0;
    _3 = f670_take_signal(_2);
    return _3;
}

/// `kongest::bbr3::impl-Bbr3::reset_congestion_signals`
pub unsafe fn f554_reset_congestion_signals(mut _0: *mut u8) -> () {
    let mut _1: T32_Bandwidth;
    _0.wrapping_add(rt::pick(1581, 1605)).cast::<bool>().write(false);
    _0.wrapping_add(rt::pick(1496, 1520)).cast::<u64>().write(0u64);
    _0.wrapping_add(rt::pick(1582, 1606)).cast::<bool>().write(false);
    _1 = f195_ZERO();
    _0.wrapping_add(rt::pick(1360, 1384)).cast::<T32_Bandwidth>().write(_1);
    _0.wrapping_add(rt::pick(1368, 1392)).cast::<u64>().write(0u64);
    return ();
}

/// `kongest::bbr3::impl-Bbr3::pick_probe_wait`
pub unsafe fn f555_pick_probe_wait(mut _0: *mut u8) -> () {
    let mut _1: u64;
    let mut _2: bool;
    let mut _3: *mut u8;
    let mut _4: T1_Duration;
    let mut _5: u64;
    let mut _6: u64;
    let mut _8: *mut u8;
    let mut _9: u64;
    let mut _10: *mut u8;
    let mut _11: usize;
    let mut _12: bool;
    let mut _13: *mut u8;
    let mut _14: [u64; 2];
    let mut _21: *mut u8;
    _3 = _0.wrapping_add(128);
    _2 = f671_random_half(_3);
    _1 = _2 as u64;
    _0.wrapping_add(rt::pick(1464, 1488)).cast::<u64>().write(_1);
    _8 = _0.wrapping_add(128);
    _6 = f672_random_to(_8, 1000u64);
    _5 = rt::Int::add(2000u64, _6);
    _4 = f202_from_millis(_5);
    _0.wrapping_add(rt::pick(1064, 1088)).cast::<T1_Duration>().write(_4);
    {
        let mut storage = core::mem::MaybeUninit::<[u64; 2]>::uninit();
        _10 = (&raw mut storage).cast::<u8>();
        _14 = f204_RENO_ROUNDS_BOUNDS();
        _10.cast::<[u64; 2]>().write(_14);
        _13 = _0.wrapping_add(128);
        _12 = f671_random_half(_13);
        _11 = _12 as usize;
        _21 = _10.cast::<u64>().wrapping_add(_11).cast::<u8>();
        _9 = _21.cast::<u64>().read();
        _0.wrapping_add(rt::pick(1512, 1536)).cast::<u64>().write(_9);
    }
    return ();
}

/// `core::option::impl-Option-T::is_some<kongest::bbr3::delay::Detector>`
#[inline]
pub unsafe fn f556_is_some(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _5: u32;
    _5 = <T45_Option as rt::Enum>::variant(_0, true);
    match _5 as u32 {
        1 => {
            _1 = true;
        }
        0 => {
            _1 = false;
        }
        _ => {
            rt::unreachable();
        }
    }
    return _1;
}

/// `kongest::bbr3::impl-Bbr3::update_rtt_step_down::closure-1::FnOnce::call_once`
pub unsafe fn f557_call_once(mut _0: T122_closure_1, mut _1: T123_generated_f8fa5e1c5000811a) -> T1_Duration {
    let mut _2: T1_Duration;
    let mut _3: T1_Duration;
    let mut _4: T1_Duration;
    let mut _5: T1_Duration;
    let mut _6: *mut u8;
    _2 = _1.f0;
    _4 = _2;
    _6 = _0.f0;
    _5 = _6.cast::<T1_Duration>().read();
    _3 = f542_min(_4, _5);
    return _3;
}

/// `core::ops::impl-Drop-for-T::drop<kongest::bbr3::impl-Bbr3::update_rtt_step_down::closure-1<non_null>>`
#[inline]
pub unsafe fn f558_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `core::ops::impl-Drop-for-T::drop<core::time::Duration>`
#[inline]
pub unsafe fn f559_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `core::option::impl-Option-T::is_none<generated_5515cc7a453fbe40<kio::clock::Instant, core::time::Duration>>`
#[inline]
pub unsafe fn f560_is_none(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _5: u32;
    _5 = <T62_Option as rt::Enum>::variant(_0, true);
    match _5 as u32 {
        1 => {
            _1 = false;
        }
        0 => {
            _1 = true;
        }
        _ => {
            rt::unreachable();
        }
    }
    return _1;
}

/// `core::option::Option::impl-Drop::drop<generated_5515cc7a453fbe40<kio::clock::Instant, core::time::Duration>, impl core::ops::impl-Drop-for-T<generated_5515cc7a453fbe40<kio::clock::Instant, core::time::Duration>>>`
#[inline]
pub unsafe fn f561_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _4: u32;
    let mut _5: ();
    _4 = <T62_Option as rt::Enum>::variant(_0, true);
    match _4 as u32 {
        0 => {
            return ();
        }
        1 => {
            _1 = _0.wrapping_add(8);
            _5 = f564_drop(_1);
            return ();
        }
        _ => {
            rt::unreachable();
        }
    }
    rt::unreachable()
}

/// `core::option::impl-Option-T::as_mut<generated_5515cc7a453fbe40<kio::clock::Instant, core::time::Duration>>`
#[inline]
pub unsafe fn f562_as_mut(mut _0: *mut u8) -> T91_Option {
    let mut _1: T91_Option;
    let mut _2: *mut u8;
    let mut _3: T91_Option;
    let mut _4: *mut u8;
    let mut _8: u32;
    'b0: {
        'b1: {
            _8 = <T62_Option as rt::Enum>::variant(_0, true);
            match _8 as u32 {
                1 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _2 = _0.wrapping_add(8);
            break 'b0;
        }
        _3 = T91_Option::v0();
        return _3;
    }
    _4 = _2;
    _1 = T91_Option::v1(_4);
    return _1;
}

/// `core::option::impl-Option-T::unwrap<non_null>`
#[inline]
pub unsafe fn f563_unwrap(mut _0: T91_Option, mut _1: T88_Location) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: T87_RefStr;
    let mut _5: *mut u8;
    let mut _6: T86_RefSlice;
    let mut _7: T89_generated_7f443bcd057b90f4;
    let mut _10: usize;
    let mut _11: u32;
    _11 = rt::Enum::variant_of(&_0);
    match _11 as u32 {
        1 => {
            _3 = rt::field::<_, *mut u8>(&_0, 1, 0);
            _2 = _3;
        }
        0 => {
            _5 = S34_string_0.get();
            _10 = 43usize;
            _6 = T86_RefSlice { f0: _5, f1: _10 };
            _4 = T87_RefStr { f0: _6 };
            _7 = f158_abort(_4, _1);
            rt::unreachable();
        }
        _ => {
            rt::unreachable();
        }
    }
    return _2;
}

/// `core::ops::impl-Drop-for-T::drop<generated_5515cc7a453fbe40<kio::clock::Instant, core::time::Duration>>`
#[inline]
pub unsafe fn f564_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `core::time::impl-Duration::as_secs`
#[inline]
pub unsafe fn f565_as_secs(mut _0: *mut u8) -> u64 {
    let mut _1: u64;
    _1 = _0.cast::<u64>().read();
    return _1;
}

/// `core::time::floats::impl-Duration::as_secs_f64`
pub unsafe fn f566_as_secs_f64(mut _0: *mut u8) -> f64 {
    let mut _1: f64;
    let mut _2: f64;
    let mut _3: T1_Duration;
    _3 = _0.cast::<T1_Duration>().read();
    _2 = f673_seconds_f64(_3);
    _1 = _2;
    return _1;
}

/// `core::mem::replace<kongest::bbr3::StepDownRound>`
#[inline]
pub unsafe fn f567_replace(mut _0: *mut u8, mut _1: T61_StepDownRound) -> T61_StepDownRound {
    let mut _2: T61_StepDownRound;
    let mut _3: *mut u8;
    let mut _4: T61_StepDownRound;
    let mut _5: *mut u8;
    let mut _6: ();
    _3 = _0;
    _5 = _3;
    _4 = _5.cast::<T61_StepDownRound>().read();
    _3.cast::<T61_StepDownRound>().write(_1);
    _6 = ();
    _2 = _4;
    return _2;
}

/// `kongest::bbr3::impl-Bbr3::step_down_round::promoted-0`
pub static S27_promoted_0: rt::Static<T29_BbrState> = rt::Static::new(unsafe { T29_BbrState::v1() });

/// `core::time::impl-Duration::saturating_sub`
#[inline]
pub unsafe fn f568_saturating_sub(mut _0: T1_Duration, mut _1: T1_Duration) -> T1_Duration {
    let mut _2: T1_Duration;
    let mut _3: T1_Duration;
    let mut _4: T37_Option;
    let mut _5: T1_Duration;
    let mut _9: u32;
    'b0: {
        'b1: {
            _4 = f674_checked_sub(_0, _1);
            _9 = rt::Enum::variant_of(&_4);
            match _9 as u32 {
                1 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _3 = rt::field::<_, T1_Duration>(&_4, 1, 8);
            break 'b0;
        }
        _5 = f81_ZERO();
        return _5;
    }
    _2 = _3;
    return _2;
}

/// `kongest::bbr3::STEP_DOWN_MIN_QUEUE`
#[inline]
pub unsafe fn f569_STEP_DOWN_MIN_QUEUE() -> T1_Duration {
    let mut _0: T1_Duration;
    let mut _1: *mut u8;
    _1 = S35_constant_value.get();
    _0 = _1.cast::<T1_Duration>().read();
    return _0;
}

/// `kongest::bbr3::impl-StepDownRound::outran_path`
pub unsafe fn f570_outran_path(mut _0: *mut u8, mut _1: T4_Instant, mut _2: T1_Duration, mut _3: T1_Duration) -> bool {
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: bool;
    let mut _7: T4_Instant;
    let mut _8: T1_Duration;
    let mut _9: *mut u8;
    let mut _10: T1_Duration;
    let mut _11: T1_Duration;
    let mut _12: T1_Duration;
    let mut _13: *mut u8;
    let mut _14: T1_Duration;
    let mut _15: bool;
    let mut _16: bool;
    let mut _17: *mut u8;
    let mut _18: *mut u8;
    let mut _19: *mut u8;
    let mut _20: T106_Option;
    let mut _21: f64;
    let mut _22: f64;
    let mut _23: f64;
    let mut _27: u32;
    {
        let mut storage = core::mem::MaybeUninit::<T4_Instant>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T1_Duration>::uninit();
            _5 = (&raw mut storage).cast::<u8>();
            _4.cast::<T4_Instant>().write(_1);
            _5.cast::<T1_Duration>().write(_3);
            {
                let mut storage = core::mem::MaybeUninit::<T1_Duration>::uninit();
                _9 = (&raw mut storage).cast::<u8>();
                'b0: {
                    'b1: {
                        _27 = <T62_Option as rt::Enum>::variant(_0.wrapping_add(40), true);
                        match _27 as u32 {
                            1 => {
                            }
                            _ => {
                                break 'b1;
                            }
                        }
                        _7 = _0.wrapping_add(48).cast::<T4_Instant>().read();
                        _8 = _0.wrapping_add(56).cast::<T1_Duration>().read();
                        break 'b0;
                    }
                    return false;
                }
                _12 = f568_saturating_sub(_2, _8);
                _9.cast::<T1_Duration>().write(_12);
                _13 = _4;
                _10 = f285_saturating_duration_since(_13, _7);
                _14 = _9.cast::<T1_Duration>().read();
                _11 = f568_saturating_sub(_10, _14);
                'b2: {
                    'b3: {
                        {
                            let mut storage = core::mem::MaybeUninit::<T106_Option>::uninit();
                            _17 = (&raw mut storage).cast::<u8>();
                            _18 = _9;
                            _19 = _5;
                            _20 = f544_partial_cmp(_18, _19);
                            _17.cast::<T106_Option>().write(_20);
                            'b4: {
                                'b5: {
                                    _27 = <T106_Option as rt::Enum>::variant(_17, true);
                                    match _27 as u32 {
                                        1 => {
                                        }
                                        _ => {
                                            break 'b5;
                                        }
                                    }
                                    _27 = <T107_Ordering as rt::Enum>::variant(_17, true);
                                    match _27 as u32 {
                                        2 => {
                                        }
                                        _ => {
                                            break 'b5;
                                        }
                                    }
                                    _15 = true;
                                    break 'b4;
                                }
                                'b6: {
                                    _15 = false;
                                    break 'b4;
                                }
                            }
                        }
                        if _15 {
                        } else {
                            break 'b3;
                        }
                        _21 = f406_seconds(_11);
                        _23 = f406_seconds(_10);
                        _22 = f64::from_bits(0x3fe8000000000000) * _23;
                        _16 = _21 < _22;
                        if _16 {
                        } else {
                            break 'b3;
                        }
                        _6 = true;
                        break 'b2;
                    }
                    _6 = false;
                }
            }
            return _6;
        }
    }
    rt::unreachable()
}

/// `kongest::bbr3::impl-Bbr3::step_down_round::promoted-1`
pub static S28_promoted_1: rt::Static<T29_BbrState> = rt::Static::new(unsafe { T29_BbrState::v0() });

/// `core::option::impl-Option-T-3::is_some_and<kio::clock::Instant, kongest::bbr3::impl-Bbr3::enter_recovery::closure-1<non_null>, impl kongest::bbr3::impl-Bbr3::enter_recovery::closure-1::FnOnce, impl core::ops::impl-Drop-for-T<kongest::bbr3::impl-Bbr3::enter_recovery::closure-1<non_null>>>`
#[inline]
pub unsafe fn f571_is_some_and(mut _0: T10_Option, mut _1: T141_closure_1) -> bool {
    let mut _2: *mut u8;
    let mut _3: bool;
    let mut _4: T4_Instant;
    let mut _5: T141_closure_1;
    let mut _6: T109_generated_f8fa5e1c5000811a;
    let mut _7: bool;
    let mut _8: *mut u8;
    let mut _11: u32;
    let mut _12: ();
    {
        let mut storage = core::mem::MaybeUninit::<T141_closure_1>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _7 = false;
        _2.cast::<T141_closure_1>().write(_1);
        _7 = true;
        _11 = rt::Enum::variant_of(&_0);
        match _11 as u32 {
            1 => {
                _4 = rt::field::<_, T4_Instant>(&_0, 1, 8);
                _5 = _2.cast::<T141_closure_1>().read();
                _7 = false;
                _6 = T109_generated_f8fa5e1c5000811a { f0: _4 };
                _3 = f675_call_once(_5, _6);
            }
            0 => {
                _3 = false;
            }
            _ => {
                rt::unreachable();
            }
        }
        if _7 {
            _8 = _2;
            _12 = f676_drop(_8);
        }
        _7 = false;
        return _3;
    }
    rt::unreachable()
}

/// `kongest::bbr3::impl-Bbr3::save_state_upon_loss`
pub unsafe fn f572_save_state_upon_loss(mut _0: *mut u8) -> () {
    let mut _1: u64;
    let mut _2: u64;
    let mut _3: u64;
    let mut _4: T31_Option;
    let mut _5: T37_Option;
    let mut _6: bool;
    let mut _7: bool;
    let mut _8: T33_Cap;
    let mut _9: u64;
    let mut _10: u64;
    let mut _14: u32;
    _14 = <T29_BbrState as rt::Enum>::variant(_0.wrapping_add(rt::pick(1564, 1588)), true);
    match _14 as u32 {
        3 => {
            _2 = _0.wrapping_add(rt::pick(1520, 1544)).cast::<u64>().read();
            _3 = _0.wrapping_add(rt::pick(1128, 1152)).cast::<u64>().read();
            _1 = f262_max(_2, _3);
        }
        _ => {
            _1 = _0.wrapping_add(rt::pick(1128, 1152)).cast::<u64>().read();
        }
    }
    _0.wrapping_add(rt::pick(1520, 1544)).cast::<u64>().write(_1);
    _4 = T31_Option::v0();
    _0.wrapping_add(144).cast::<T31_Option>().write(_4);
    _5 = _0.wrapping_add(280).cast::<T37_Option>().read();
    _0.wrapping_add(304).cast::<T37_Option>().write(_5);
    _6 = _0.wrapping_add(rt::pick(1577, 1601)).cast::<bool>().read();
    _0.wrapping_add(rt::pick(1578, 1602)).cast::<bool>().write(_6);
    _7 = _0.wrapping_add(rt::pick(1579, 1603)).cast::<bool>().read();
    _0.wrapping_add(rt::pick(1580, 1604)).cast::<bool>().write(_7);
    _8 = _0.wrapping_add(rt::pick(1272, 1296)).cast::<T33_Cap>().read();
    _0.wrapping_add(rt::pick(1280, 1304)).cast::<T33_Cap>().write(_8);
    _9 = _0.wrapping_add(rt::pick(1344, 1368)).cast::<u64>().read();
    _0.wrapping_add(rt::pick(1352, 1376)).cast::<u64>().write(_9);
    _10 = _0.wrapping_add(rt::pick(1328, 1352)).cast::<u64>().read();
    _0.wrapping_add(rt::pick(1336, 1360)).cast::<u64>().write(_10);
    return ();
}

/// `core::convert::impl-Into-U-for-T::into<u32, u64, impl core::convert::impl-From-u32-for-u64>`
#[inline]
pub unsafe fn f573_into(mut _0: u32) -> u64 {
    let mut _1: u64;
    _1 = f437_from(_0);
    return _1;
}

/// `kongest::bbr3::impl-Bbr3::target_inflight`
pub unsafe fn f574_target_inflight(mut _0: *mut u8) -> u64 {
    let mut _1: u64;
    let mut _2: u64;
    let mut _3: u64;
    let mut _4: u64;
    let mut _5: u64;
    let mut _6: u64;
    let mut _7: u64;
    _3 = _0.wrapping_add(rt::pick(1296, 1320)).cast::<u64>().read();
    _4 = _0.wrapping_add(rt::pick(1312, 1336)).cast::<u64>().read();
    _2 = f262_max(_3, _4);
    _6 = _0.wrapping_add(rt::pick(1256, 1280)).cast::<u64>().read();
    _5 = f262_max(_2, _6);
    _7 = _0.wrapping_add(rt::pick(1128, 1152)).cast::<u64>().read();
    _1 = f165_min(_5, _7);
    return _1;
}

/// `kongest::bbr3::impl-Bbr3::handle_inflight_too_high::promoted-0`
pub static S29_promoted_0: rt::Static<T29_BbrState> = rt::Static::new(unsafe { T29_BbrState::v2(T30_ProbeBwSubstate::v3()) });

/// `kongest::bbr3::impl-Bbr3::quantization_budget`
pub unsafe fn f575_quantization_budget(mut _0: *mut u8, mut _1: u64) -> u64 {
    let mut _2: u64;
    let mut _3: u64;
    let mut _4: *mut u8;
    let mut _5: ();
    let mut _6: u64;
    let mut _7: u64;
    let mut _8: u64;
    let mut _9: u64;
    let mut _10: bool;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: *mut u8;
    let mut _14: u64;
    let mut _15: u64;
    let mut _16: u64;
    let mut _17: u64;
    _4 = _0;
    _5 = f677_update_offload_budget(_4);
    _6 = _0.wrapping_add(rt::pick(1312, 1336)).cast::<u64>().read();
    _3 = f262_max(_1, _6);
    _8 = _3;
    _9 = _0.wrapping_add(rt::pick(1256, 1280)).cast::<u64>().read();
    _7 = f262_max(_8, _9);
    _3 = _7;
    _11 = _0.wrapping_add(rt::pick(1564, 1588));
    _13 = S36_promoted_0.get();
    _12 = _13;
    _10 = f260_eq(_11, _12);
    if _10 {
        _15 = _3;
        _17 = _0.wrapping_add(rt::pick(1096, 1120)).cast::<u64>().read();
        _16 = rt::Int::mul(2u64, _17);
        _14 = f168_saturating_add(_15, _16);
        _3 = _14;
    }
    _2 = _3;
    return _2;
}

/// `core::option::impl-Option-T-2::unwrap_or<core::time::Duration, impl core::ops::impl-Drop-for-T<core::time::Duration>>`
#[inline]
pub unsafe fn f576_unwrap_or(mut _0: T37_Option, mut _1: T1_Duration) -> T1_Duration {
    let mut _2: *mut u8;
    let mut _3: T1_Duration;
    let mut _4: T1_Duration;
    let mut _5: ();
    let mut _6: bool;
    let mut _7: *mut u8;
    let mut _10: u32;
    let mut _11: ();
    {
        let mut storage = core::mem::MaybeUninit::<T37_Option>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _6 = false;
        _2.cast::<T37_Option>().write(_0);
        _6 = true;
        _10 = <T37_Option as rt::Enum>::variant(_2, true);
        match _10 as u32 {
            1 => {
                _6 = false;
                _4 = _2.wrapping_add(8).cast::<T1_Duration>().read();
                _5 = f678_drop(_1);
                _3 = _4;
            }
            0 => {
                _3 = _1;
            }
            _ => {
                rt::unreachable();
            }
        }
        if _6 {
            _7 = _2;
            _11 = f679_drop(_7);
        }
        _6 = false;
        return _3;
    }
    rt::unreachable()
}

/// `kongest::bbr3::impl-Bbr3::inflight_with_headroom`
pub unsafe fn f577_inflight_with_headroom(mut _0: *mut u8) -> u64 {
    let mut _1: u64;
    let mut _2: u64;
    let mut _3: bool;
    let mut _4: u64;
    let mut _5: u64;
    let mut _6: u64;
    let mut _7: f64;
    let mut _8: f64;
    let mut _9: u64;
    let mut _10: T11_Option;
    let mut _11: u64;
    let mut _12: u64;
    let mut _13: u64;
    let mut _17: u32;
    _4 = _0.wrapping_add(rt::pick(1328, 1352)).cast::<u64>().read();
    _3 = _4 == 18446744073709551615u64;
    if _3 {
        return 18446744073709551615u64;
    }
    _5 = _0.wrapping_add(rt::pick(1096, 1120)).cast::<u64>().read();
    _9 = _0.wrapping_add(rt::pick(1328, 1352)).cast::<u64>().read();
    _8 = f184_to_f64(_9);
    _7 = f64::from_bits(0x3fc3333333333333) * _8;
    _6 = f270_to_u64(_7);
    _2 = f262_max(_5, _6);
    'b0: {
        'b1: {
            _11 = _0.wrapping_add(rt::pick(1328, 1352)).cast::<u64>().read();
            _10 = f680_checked_sub(_11, _2);
            _17 = rt::Enum::variant_of(&_10);
            match _17 as u32 {
                1 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _12 = rt::field::<_, u64>(&_10, 1, 8);
            _13 = _0.wrapping_add(rt::pick(1256, 1280)).cast::<u64>().read();
            _1 = f262_max(_12, _13);
            break 'b0;
        }
        _1 = _0.wrapping_add(rt::pick(1256, 1280)).cast::<u64>().read();
    }
    return _1;
}

/// `kongest::pacer::WindowInputs::impl-PartialEq::eq`
#[inline]
pub unsafe fn f578_eq(mut _0: *mut u8, mut _1: *mut u8) -> bool {
    let mut _3: bool;
    let mut _4: bool;
    let mut _5: u64;
    let mut _6: u64;
    let mut _7: u16;
    let mut _8: u16;
    _5 = _0.cast::<u64>().read();
    _6 = _1.cast::<u64>().read();
    _3 = _5 == _6;
    if _3 {
    } else {
        return false;
    }
    _7 = _0.wrapping_add(8).cast::<u16>().read();
    _8 = _1.wrapping_add(8).cast::<u16>().read();
    _4 = _7 == _8;
    if _4 {
    } else {
        return false;
    }
    return true;
}

/// `core::time::impl-Duration::subsec_nanos`
#[inline]
pub unsafe fn f579_subsec_nanos(mut _0: *mut u8) -> u32 {
    let mut _1: u32;
    _1 = _0.wrapping_add(8).cast::<u32>().read();
    return _1;
}

/// `core::num::long::overflowing_mul_u128`
#[inline]
pub unsafe fn f580_overflowing_mul_u128(mut _0: u128, mut _1: u128) -> T142_generated_5515cc7a453fbe40 {
    let mut _2: T142_generated_5515cc7a453fbe40;
    let mut _3: u64;
    let mut _4: u64;
    let mut _5: u64;
    let mut _6: u64;
    let mut _7: u64;
    let mut _8: u64;
    let mut _9: u64;
    let mut _10: u64;
    let mut _11: u64;
    let mut _12: u64;
    let mut _13: T113_generated_5515cc7a453fbe40;
    let mut _14: u64;
    let mut _15: u128;
    let mut _16: u64;
    let mut _17: T113_generated_5515cc7a453fbe40;
    let mut _18: u64;
    let mut _19: u128;
    let mut _20: u64;
    let mut _21: T113_generated_5515cc7a453fbe40;
    let mut _22: T113_generated_5515cc7a453fbe40;
    let mut _23: T113_generated_5515cc7a453fbe40;
    let mut _24: u128;
    let mut _25: u128;
    let mut _26: u128;
    let mut _27: u128;
    let mut _28: bool;
    let mut _29: bool;
    let mut _30: u64;
    let mut _31: bool;
    let mut _32: bool;
    let mut _33: bool;
    _15 = rt::Int::shr(_0, 64i32 as u64);
    _14 = _15 as u64;
    _16 = _0 as u64;
    _13 = T113_generated_5515cc7a453fbe40 { f0: _14, f1: _16 };
    _3 = _13.f0;
    _4 = _13.f1;
    _19 = rt::Int::shr(_1, 64i32 as u64);
    _18 = _19 as u64;
    _20 = _1 as u64;
    _17 = T113_generated_5515cc7a453fbe40 { f0: _18, f1: _20 };
    _5 = _17.f0;
    _6 = _17.f1;
    _21 = { let pair = { let wide = (_4 as u128).wrapping_mul(_6 as u128).wrapping_add(0u64 as u128).wrapping_add(0u64 as u128); (wide as u64, (wide >> u64::BITS) as u64) }; T113_generated_5515cc7a453fbe40 { f0: pair.0, f1: pair.1 } };
    _7 = _21.f0;
    _8 = _21.f1;
    _22 = { let pair = { let wide = (_3 as u128).wrapping_mul(_6 as u128).wrapping_add(_8 as u128).wrapping_add(0u64 as u128); (wide as u64, (wide >> u64::BITS) as u64) }; T113_generated_5515cc7a453fbe40 { f0: pair.0, f1: pair.1 } };
    _9 = _22.f0;
    _10 = _22.f1;
    _23 = { let pair = { let wide = (_4 as u128).wrapping_mul(_5 as u128).wrapping_add(_9 as u128).wrapping_add(0u64 as u128); (wide as u64, (wide >> u64::BITS) as u64) }; T113_generated_5515cc7a453fbe40 { f0: pair.0, f1: pair.1 } };
    _11 = _23.f0;
    _12 = _23.f1;
    _26 = _11 as u128;
    _25 = rt::Int::shl(_26, 64i32 as u64);
    _27 = _7 as u128;
    _24 = rt::Int::add(_25, _27);
    _30 = _10 | _12;
    _29 = _30 != 0u64;
    _32 = _3 != 0u64;
    _33 = _5 != 0u64;
    _31 = _32 & _33;
    _28 = _29 | _31;
    _2 = T142_generated_5515cc7a453fbe40 { a0: [], f0: _24, f1: _28 };
    return _2;
}

/// `core::option::impl-Option-T-2::unwrap_or<kongest::pacer::Speed, impl core::ops::impl-Drop-for-T<kongest::pacer::Speed>>`
#[inline]
pub unsafe fn f581_unwrap_or(mut _0: T25_Option, mut _1: T26_Speed) -> T26_Speed {
    let mut _2: *mut u8;
    let mut _3: T26_Speed;
    let mut _4: T26_Speed;
    let mut _5: ();
    let mut _6: bool;
    let mut _7: *mut u8;
    let mut _10: u32;
    let mut _11: ();
    {
        let mut storage = core::mem::MaybeUninit::<T25_Option>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _6 = false;
        _2.cast::<T25_Option>().write(_0);
        _6 = true;
        _10 = <T25_Option as rt::Enum>::variant(_2, true);
        match _10 as u32 {
            1 => {
                _6 = false;
                _4 = _2.wrapping_add(16).cast::<T26_Speed>().read();
                _5 = f681_drop(_1);
                _3 = _4;
            }
            0 => {
                _3 = _1;
            }
            _ => {
                rt::unreachable();
            }
        }
        if _6 {
            _7 = _2;
            _11 = f682_drop(_7);
        }
        _6 = false;
        return _3;
    }
    rt::unreachable()
}

/// `kongest::pacer::impl-Speed::earned`
pub unsafe fn f582_earned(mut _0: T26_Speed, mut _1: T1_Duration) -> u64 {
    let mut _2: *mut u8;
    let mut _3: u64;
    let mut _4: u128;
    let mut _5: u128;
    let mut _6: u128;
    let mut _7: *mut u8;
    let mut _8: u128;
    let mut _9: u128;
    {
        let mut storage = core::mem::MaybeUninit::<T1_Duration>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<T1_Duration>().write(_1);
        _7 = _2;
        _6 = f438_as_nanos(_7);
        _8 = _0.f0;
        _5 = f439_saturating_mul(_6, _8);
        _9 = _0.f1;
        _4 = rt::Int::div(_5, _9);
        _3 = f489_saturate(_4);
        return _3;
    }
    rt::unreachable()
}

/// `kongest::pacer::impl-Pacer::credit`
pub unsafe fn f583_credit(mut _0: *mut u8, mut _1: u64) -> () {
    let mut _2: u64;
    let mut _3: u64;
    let mut _4: T113_generated_5515cc7a453fbe40;
    let mut _5: u64;
    let mut _6: u64;
    let mut _7: u64;
    _5 = _0.cast::<u64>().read();
    _6 = _0.wrapping_add(32).cast::<u64>().read();
    _7 = _0.wrapping_add(40).cast::<u64>().read();
    _4 = f683_refill(_5, _6, _7, _1);
    _2 = _4.f0;
    _3 = _4.f1;
    _0.wrapping_add(32).cast::<u64>().write(_2);
    _0.wrapping_add(40).cast::<u64>().write(_3);
    return ();
}

/// `core::option::Option::impl-PartialEq::eq<kongest::pacer::Speed, impl kongest::pacer::Speed::impl-PartialEq>`
#[inline]
pub unsafe fn f584_eq(mut _0: *mut u8, mut _1: *mut u8) -> bool {
    let mut _2: bool;
    let mut _3: u32;
    let mut _4: u32;
    let mut _5: bool;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _11: u32;
    _3 = <T25_Option as rt::Enum>::variant(_0, true);
    _4 = <T25_Option as rt::Enum>::variant(_1, true);
    _5 = _3 == _4;
    if _5 {
    } else {
        return false;
    }
    _11 = <T25_Option as rt::Enum>::variant(_0, true);
    match _11 as u32 {
        1 => {
            _6 = _0.wrapping_add(16);
            _7 = _1.wrapping_add(16);
            _2 = f684_eq(_6, _7);
            if _2 {
            } else {
                return false;
            }
            return true;
        }
        _ => {
            return true;
        }
    }
    rt::unreachable()
}

/// `kongest::pacer::impl-Speed::until`
pub unsafe fn f585_until(mut _0: T26_Speed, mut _1: u64) -> T1_Duration {
    let mut _2: T1_Duration;
    let mut _3: u128;
    let mut _4: u128;
    let mut _5: u128;
    let mut _6: u128;
    let mut _7: u128;
    let mut _8: u64;
    _5 = f296_from(_1);
    _6 = _0.f1;
    _4 = f439_saturating_mul(_5, _6);
    _7 = _0.f0;
    _3 = f309_div_ceil(_4, _7);
    _8 = f489_saturate(_3);
    _2 = f312_from_nanos(_8);
    return _2;
}

/// `kio::clock::impl-Instant::saturating_add`
pub unsafe fn f586_saturating_add(mut _0: *mut u8, mut _1: T1_Duration) -> T4_Instant {
    let mut _2: T4_Instant;
    let mut _3: T10_Option;
    let mut _4: T4_Instant;
    let mut _8: u32;
    _3 = f313_checked_add(_0, _1);
    _8 = rt::Enum::variant_of(&_3);
    match _8 as u32 {
        1 => {
            _4 = rt::field::<_, T4_Instant>(&_3, 1, 8);
            _2 = _4;
        }
        0 => {
            _2 = f685_MAX();
        }
        _ => {
            rt::unreachable();
        }
    }
    return _2;
}

/// `core::num::unsigned::arithmetic::impl-u64::saturating_mul`
#[inline]
pub unsafe fn f587_saturating_mul(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64;
    _2 = _0.saturating_mul(_1);
    return _2;
}

/// `alloc::alloc::deallocate_one<std::sync::arc::ArcInner<kongest::cubic::Config>>`
pub unsafe fn f588_deallocate_one(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: usize;
    let mut _3: usize;
    let mut _4: ();
    _1 = _0;
    _2 = size_of::<T124_ArcInner>();
    _3 = align_of::<T124_ArcInner>();
    _4 = f602_deallocate_bytes(_1, _2, _3);
    return ();
}

/// `core::num::elementary::nearest::impl-f64::cbrt_nearest`
pub unsafe fn f589_cbrt_nearest(mut _0: f64) -> f64 {
    let mut _1: f64;
    _1 = f686_cbrt(_0);
    return _1;
}

/// `core::num::unsigned::dividing::impl-u128::div_euclid::string-0`
pub static S30_string_0: rt::Static<[u8; 25]> = rt::Static::new(unsafe { *b"attempt to divide by zero" });

/// `core::num::unsigned::dividing::impl-u128-2::over`
pub unsafe fn f590_over(mut _0: u128, mut _1: u128) -> u128 {
    let mut _2: u128;
    _2 = rt::Int::div(_0, _1);
    return _2;
}

/// `alloc::alloc::LEDGER`
pub static S31_LEDGER: rt::Static<T159_Ledger> = rt::Static::new(unsafe { T159_Ledger { f0: 0u8 } });

/// `alloc::alloc::give_back`
#[inline]
pub unsafe fn f591_give_back(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> () {
    let mut _3: bool;
    let mut _4: ();
    _3 = _1 == 0usize;
    if _3 {
        return ();
    }
    _4 = f687_extern_deallocate(_0, _1, _2);
    return ();
}

/// `std::collections::vec_deque::impl-Drop-for-VecDeque-T::drop<kongest::bbr3::delay::Point, impl core::ops::impl-Drop-for-T<kongest::bbr3::delay::Point>>`
pub unsafe fn f592_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _3: ();
    let mut _4: *mut u8;
    let mut _8: ();
    _1 = _0;
    _2 = _1;
    _3 = f688_clear(_2);
    _4 = _0;
    _8 = f689_drop(_4);
    return ();
}

/// `core::num::bits::impl-u64-3::to_le_bytes`
#[inline]
pub unsafe fn f593_to_le_bytes(mut _0: u64) -> [u8; 8] {
    let mut _1: [u8; 8];
    let mut _2: *mut u8;
    let mut _3: [u8; 8];
    let mut _4: bool;
    let mut _5: u16;
    let mut _6: *mut u8;
    {
        let mut storage = core::mem::MaybeUninit::<[u8; 8]>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _3 = [0u8; 8];
        _2.cast::<[u8; 8]>().write(_3);
        _6 = _2;
        _5 = f690_store_u64(_6, _0);
        _4 = _5 == 1u16;
        if _4 {
            _1 = _2.cast::<[u8; 8]>().read();
        } else {
            _1 = f691_scatter(_0);
        }
    }
    return _1;
}

/// `core::slice::element<u8>`
#[inline]
pub unsafe fn f594_element(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: *mut u8;
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<u8>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _8 = _3.with_addr(_4);
    _2 = _8;
    return _2;
}

/// `alloc::alloc::impl-Allocator-for-Global::allocate`
#[inline]
pub unsafe fn f595_allocate(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> T130_Result {
    let mut _3: T130_Result;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    _5 = S31_LEDGER.get();
    _4 = _5;
    _3 = f597_take(_1, _2);
    return _3;
}

/// `alloc::alloc::impl-Allocator-for-Global::reallocate`
#[inline]
pub unsafe fn f596_reallocate(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize, mut _4: usize) -> T130_Result {
    let mut _5: T130_Result;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    _7 = S31_LEDGER.get();
    _6 = _7;
    _5 = f692_resize(_1, _2, _3, _4);
    return _5;
}

/// `alloc::alloc::take`
#[inline]
pub unsafe fn f597_take(mut _0: usize, mut _1: usize) -> T130_Result {
    let mut _2: T130_Result;
    let mut _3: bool;
    let mut _4: T130_Result;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    _3 = _0 == 0usize;
    if _3 {
        _6 = core::ptr::without_provenance_mut::<u8>(0usize);
        _5 = _6.with_addr(_1);
        _4 = T130_Result::v0(_5);
        return _4;
    }
    _2 = f693_extern_allocate(_0, _1);
    return _2;
}

/// `core::num::bits::impl-u32-2::rotate_right`
#[inline]
pub unsafe fn f598_rotate_right(mut _0: u32, mut _1: u32) -> u32 {
    let mut _2: u32;
    _2 = _0.rotate_right(_1 as u32 % u32::BITS);
    return _2;
}

/// `kongest::pacer::bytes_in`
pub unsafe fn f599_bytes_in(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64;
    let mut _3: u128;
    let mut _4: u128;
    let mut _5: u128;
    let mut _6: u128;
    _5 = _0 as u128;
    _6 = _1 as u128;
    _4 = rt::Int::mul(_5, _6);
    _3 = rt::Int::div(_4, 1000u128);
    _2 = rt::exact!(_3, u128, u64);
    return _2;
}

/// `core::array::from_fn<kongest::float::Bandwidth, 2, core::array::traits::defaults::closure-1<kongest::float::Bandwidth, 2, impl kongest::float::impl-Default-for-Bandwidth>, impl core::array::traits::defaults::closure-1::FnMut<kongest::float::Bandwidth, 2, impl kongest::float::impl-Default-for-Bandwidth>, impl core::ops::impl-Drop-for-T<core::array::traits::defaults::closure-1<kongest::float::Bandwidth, 2, impl kongest::float::impl-Default-for-Bandwidth>>>`
#[inline]
pub unsafe fn f600_from_fn(mut _0: T146_closure_1) -> [T32_Bandwidth; 2] {
    let mut _1: *mut u8;
    let mut _2: [T32_Bandwidth; 2];
    let mut _3: [(); 2];
    let mut _4: T160_Counting;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _10: ();
    {
        let mut storage = core::mem::MaybeUninit::<T146_closure_1>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<T146_closure_1>().write(_0);
        _3 = [(); 2];
        _5 = _1;
        _4 = T160_Counting { f0: _5, f1: 0usize };
        _2 = f694_step_through(_3, _4);
        _6 = _1;
        _10 = f695_drop(_6);
        return _2;
    }
    rt::unreachable()
}

/// `alloc::alloc::allocate<kongest::bbr3::delay::Point>`
pub unsafe fn f601_allocate(mut _0: usize) -> *mut u8 {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _3: usize;
    let mut _4: usize;
    _3 = f696_checked_size(_0);
    _4 = align_of::<T154_Point>();
    _2 = f483_allocate_bytes(_3, _4);
    _1 = _2;
    return _1;
}

/// `alloc::alloc::deallocate_bytes`
#[inline]
pub unsafe fn f602_deallocate_bytes(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> () {
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: ();
    _4 = S31_LEDGER.get();
    _3 = _4;
    _5 = f591_give_back(_0, _1, _2);
    return ();
}

/// `kongest::bbr3::delay::Group::impl-Clone::clone`
#[inline]
pub unsafe fn f603_clone(mut _0: *mut u8) -> T48_Group {
    let mut _1: T48_Group;
    _1 = _0.cast::<T48_Group>().read();
    return _1;
}

/// `kongest::bbr3::delay::Millis::impl-Clone::clone`
#[inline]
pub unsafe fn f604_clone(mut _0: *mut u8) -> T50_Millis {
    let mut _1: T50_Millis;
    _1 = _0.cast::<T50_Millis>().read();
    return _1;
}

/// `std::collections::vec_deque::impl-VecDeque-T::as_slices<kongest::bbr3::delay::Point>`
#[inline]
pub unsafe fn f605_as_slices(mut _0: *mut u8) -> T151_generated_5515cc7a453fbe40 {
    let mut _1: T151_generated_5515cc7a453fbe40;
    let mut _2: T161_RefSlice;
    let mut _3: T161_RefSlice;
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _9: usize;
    _4 = _0;
    _3 = f697_as_slice(_4);
    _9 = _3.f1;
    _7 = _3.f0;
    _2 = T161_RefSlice { f0: _7, f1: _9 };
    _5 = _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _6 = _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
    _1 = f698_halves(_2, _5, _6);
    return _1;
}

/// `std::collections::vec_deque::impl-VecDeque-T::len<kongest::bbr3::delay::Point>`
#[inline]
pub unsafe fn f606_len(mut _0: *mut u8) -> usize {
    let mut _1: usize;
    _1 = _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
    return _1;
}

/// `alloc::vec::impl-Vec-T::with_capacity<kongest::bbr3::delay::Point>`
#[inline]
pub unsafe fn f607_with_capacity(mut _0: usize) -> T148_Vec {
    let mut _1: T148_Vec;
    let mut _2: T149_Header;
    let mut _3: *mut u8;
    let mut _4: T15_Global;
    _3 = f601_allocate(_0);
    _2 = T149_Header { f0: _3, f1: _0, f2: 0usize };
    _4 = T15_Global {  };
    _1 = T148_Vec { f0: _2, f1: _4 };
    return _1;
}

/// `alloc::vec::editing::impl-Vec-T-A::extend_from_slice<kongest::bbr3::delay::Point, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl kongest::bbr3::delay::Point::impl-Clone>`
pub unsafe fn f608_extend_from_slice(mut _0: *mut u8, mut _1: T150_RefSlice) -> () {
    let mut _2: bool;
    let mut _4: *mut u8;
    let mut _5: T162_closure_1;
    let mut _6: ();
    let mut _8: *mut u8;
    let mut _9: T150_RefSlice;
    let mut _10: ();
    let mut _11: *mut u8;
    let mut _13: usize;
    _2 = f699_clones_in_bulk();
    if _2 {
        _5 = T162_closure_1 { f0: _1 };
        _4 = _0;
        _6 = f700_replace_with(_4, _5);
    } else {
        _13 = _1.f1;
        _11 = _1.f0;
        _9 = T150_RefSlice { f0: _11, f1: _13 };
        _8 = _0;
        _10 = f701_append_clones(_8, _9);
    }
    return ();
}

/// `std::collections::vec_deque::from_vec<kongest::bbr3::delay::Point>`
pub unsafe fn f609_from_vec(mut _0: T148_Vec) -> T52_VecDeque {
    let mut _1: *mut u8;
    let mut _2: T52_VecDeque;
    let mut _3: usize;
    let mut _4: *mut u8;
    let mut _5: T53_Slots;
    let mut _6: T148_Vec;
    {
        let mut storage = core::mem::MaybeUninit::<T148_Vec>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<T148_Vec>().write(_0);
        _4 = _1;
        _3 = f702_len(_4);
        _6 = _1.cast::<T148_Vec>().read();
        _5 = f703_from_vec(_6);
        _2 = T52_VecDeque { f0: _5, f1: 0usize, f2: _3 };
        return _2;
    }
    rt::unreachable()
}

/// `alloc::vec::impl-Vec-T-A-2::len<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f610_len(mut _0: *mut u8) -> usize {
    let mut _1: usize;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    _3 = _0;
    _2 = _3;
    _1 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    return _1;
}

/// `alloc::vec::impl-Vec-T-A::allocator<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f611_allocator(mut _0: *mut u8) -> *mut u8 {
    let mut _1: *mut u8;
    _1 = _0.wrapping_add(rt::pick(12, 24));
    return _1;
}

/// `alloc::vec::impl-Vec-T-A::with_capacity_in<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f612_with_capacity_in(mut _0: usize, mut _1: T15_Global) -> T56_Vec {
    let mut _2: *mut u8;
    let mut _3: T56_Vec;
    let mut _4: T163_Result;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: T57_Header;
    let mut _8: T15_Global;
    let mut _9: T89_generated_7f443bcd057b90f4;
    let mut _13: u32;
    {
        let mut storage = core::mem::MaybeUninit::<T15_Global>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<T15_Global>().write(_1);
        _5 = _2;
        _4 = f704_allocate_in(_5, _0);
        _13 = rt::Enum::variant_of(&_4);
        match _13 as u32 {
            0 => {
                _6 = rt::field::<_, *mut u8>(&_4, 0, 0);
                _7 = T57_Header { f0: _6, f1: _0, f2: 0usize };
                _8 = _2.cast::<T15_Global>().read();
                _3 = T56_Vec { f0: _7, f1: _8 };
            }
            1 => {
                _9 = f482_out_of_memory();
                rt::unreachable();
            }
            _ => {
                rt::unreachable();
            }
        }
        return _3;
    }
    rt::unreachable()
}

/// `alloc::vec::editing::impl-Vec-T-A::extend_from_slice<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::tuple::impl-Clone-for-A-B<core::time::Duration, kio::clock::Instant, impl core::time::Duration::impl-Clone, impl kio::clock::Instant::impl-Clone>>`
pub unsafe fn f613_extend_from_slice(mut _0: *mut u8, mut _1: T117_RefSlice) -> () {
    let mut _2: bool;
    let mut _4: *mut u8;
    let mut _5: T164_closure_1;
    let mut _6: ();
    let mut _8: *mut u8;
    let mut _9: T117_RefSlice;
    let mut _10: ();
    let mut _11: *mut u8;
    let mut _13: usize;
    _2 = f705_clones_in_bulk();
    if _2 {
        _5 = T164_closure_1 { f0: _1 };
        _4 = _0;
        _6 = f706_replace_with(_4, _5);
    } else {
        _13 = _1.f1;
        _11 = _1.f0;
        _9 = T117_RefSlice { f0: _11, f1: _13 };
        _8 = _0;
        _10 = f707_append_clones(_8, _9);
    }
    return ();
}

/// `core::time::impl-Duration::from_micros`
#[inline]
pub unsafe fn f614_from_micros(mut _0: u64) -> T1_Duration {
    let mut _1: T1_Duration;
    let mut _2: u64;
    let mut _3: u32;
    let mut _4: u32;
    let mut _5: u64;
    _2 = rt::Int::div(_0, 1000000u64);
    _5 = rt::Int::rem(_0, 1000000u64);
    _4 = rt::exact!(_5, u64, u32);
    _3 = rt::Int::mul(_4, 1000u32);
    _1 = T1_Duration { f0: _2, f1: _3 };
    return _1;
}

/// `core::cmp::Ord::max<core::time::Duration, impl core::time::Duration::impl-Ord, impl core::ops::impl-Drop-for-T<core::time::Duration>>`
pub unsafe fn f615_max(mut _0: T1_Duration, mut _1: T1_Duration) -> T1_Duration {
    let mut _2: T1_Duration;
    _2 = f708_max(_0, _1);
    return _2;
}

/// `core::slice::impl-RefSlice-a-T-3::len<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>`
#[inline]
pub unsafe fn f616_len(mut _0: T117_RefSlice) -> usize {
    let mut _1: usize;
    _1 = _0.f1;
    return _1;
}

/// `core::slice::sort::stable::spare_len<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>`
pub unsafe fn f617_spare_len(mut _0: usize) -> usize {
    let mut _1: usize;
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    _2 = _0 <= 20usize;
    if _2 {
        return 0usize;
    }
    _4 = f709_size_of();
    _5 = rt::Int::div(8000000usize, _0);
    _3 = _4 <= _5;
    if _3 {
        _1 = _0;
    } else {
        _6 = rt::Int::div(_0, 2usize);
        _1 = rt::Int::sub(_0, _6);
    }
    return _1;
}

/// `alloc::vec::block::impl-Slots-T-2::with_capacity<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>`
pub unsafe fn f618_with_capacity(mut _0: usize) -> T152_Slots {
    let mut _1: T152_Slots;
    let mut _2: *mut u8;
    let mut _3: usize;
    let mut _4: *mut u8;
    _2 = f710_allocate(_0);
    _3 = size_of::<T165_Slot>();
    _4 = _2;
    _1 = T152_Slots { f0: _4, f1: _0 };
    return _1;
}

/// `alloc::vec::block::impl-Slots-T-2::as_mut_slice<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>`
#[inline]
pub unsafe fn f619_as_mut_slice(mut _0: *mut u8) -> T153_MutSlice {
    let mut _1: T153_MutSlice;
    let mut _2: T153_MutSlice;
    let mut _3: usize;
    let mut _4: T153_MutSlice;
    let mut _5: T153_MutSlice;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: usize;
    let mut _9: *mut u8;
    let mut _11: usize;
    _3 = size_of::<[T165_Slot; 0]>();
    _7 = rt::non_null(_0.cast::<*mut u8>().read());
    _6 = _7;
    _8 = _0.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
    _5 = f711_from_raw_parts_mut(_6, _8);
    _11 = _5.f1;
    _9 = _5.f0;
    _4 = T153_MutSlice { f0: _9, f1: _11 };
    _11 = _4.f1;
    _9 = _4.f0;
    _2 = T153_MutSlice { f0: _9, f1: _11 };
    _11 = _2.f1;
    _9 = _2.f0;
    _1 = T153_MutSlice { f0: _9, f1: _11 };
    return _1;
}

/// `core::slice::sort::stable::sort_stably<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, core::slice::sort::order::ByKey<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, kongest::bbr3::delay::impl-Detector::on_ack::closure-1, core::time::Duration>, impl core::slice::sort::order::impl-Order-T-for-ByKey-a-T-F-K<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, core::time::Duration, kongest::bbr3::delay::impl-Detector::on_ack::closure-1, impl core::time::Duration::impl-Ord, impl core::ops::impl-Drop-for-T<core::time::Duration>, impl kongest::bbr3::delay::impl-Detector::on_ack::closure-1::FnMut>, impl core::slice::sort::order::impl-Drop-for-ByKey-a-T-F-K<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, kongest::bbr3::delay::impl-Detector::on_ack::closure-1, core::time::Duration, impl core::ops::impl-Drop-for-T<kongest::bbr3::delay::impl-Detector::on_ack::closure-1>>>`
pub unsafe fn f620_sort_stably(mut _0: T118_MutSlice, mut _1: T153_MutSlice, mut _2: T133_ByKey) -> () {
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: T117_RefSlice;
    let mut _7: T118_MutSlice;
    let mut _9: T153_MutSlice;
    let mut _10: *mut u8;
    let mut _11: ();
    let mut _12: *mut u8;
    let mut _14: usize;
    let mut _16: ();
    {
        let mut storage = core::mem::MaybeUninit::<T133_ByKey>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        _3.cast::<T133_ByKey>().write(_2);
        _14 = _0.f1;
        _12 = _0.f0;
        _5 = T117_RefSlice { f0: _12, f1: _14 };
        _4 = f616_len(_5);
        _10 = _3;
        _14 = _0.f1;
        _12 = _0.f0;
        _7 = T118_MutSlice { f0: _12, f1: _14 };
        _14 = _1.f1;
        _12 = _1.f0;
        _9 = T153_MutSlice { f0: _12, f1: _14 };
        _11 = f712_stable_sort(_7, _4, _9, _4, _10);
        _12 = _3;
        _16 = f713_drop(_12);
        return ();
    }
    rt::unreachable()
}

/// `alloc::vec::block::impl-Drop-for-Slots-T::drop<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>`
pub unsafe fn f621_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _3: ();
    let mut _4: *mut u8;
    let mut _5: usize;
    _1 = _0;
    _4 = rt::non_null(_1.cast::<*mut u8>().read());
    _2 = _4;
    _5 = _1.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
    _3 = f714_deallocate_if_any(_2, _5);
    return ();
}

/// `core::slice::from_raw_parts<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>`
#[inline]
pub unsafe fn f622_from_raw_parts(mut _0: *mut u8, mut _1: usize) -> T117_RefSlice {
    let mut _2: T117_RefSlice;
    let mut _3: T117_RefSlice;
    let mut _4: T117_RefSlice;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _8: usize;
    _5 = _0;
    _4 = T117_RefSlice { f0: _5, f1: _1 };
    _8 = _4.f1;
    _6 = _4.f0;
    _3 = T117_RefSlice { f0: _6, f1: _8 };
    _8 = _3.f1;
    _6 = _3.f0;
    _2 = T117_RefSlice { f0: _6, f1: _8 };
    return _2;
}

/// `kongest::bbr3::delay::impl-Detector::burst`
pub unsafe fn f623_burst(mut _0: *mut u8, mut _1: T4_Instant, mut _2: T1_Duration) -> bool {
    let mut _3: *mut u8;
    let mut _4: bool;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: T4_Instant;
    let mut _9: T1_Duration;
    let mut _10: bool;
    let mut _11: *mut u8;
    let mut _12: T37_Option;
    let mut _13: T1_Duration;
    let mut _14: T1_Duration;
    let mut _15: T1_Duration;
    let mut _16: bool;
    let mut _17: bool;
    let mut _18: bool;
    let mut _19: *mut u8;
    let mut _20: *mut u8;
    let mut _21: *mut u8;
    let mut _22: T106_Option;
    let mut _23: *mut u8;
    let mut _24: *mut u8;
    let mut _25: *mut u8;
    let mut _26: *mut u8;
    let mut _27: T1_Duration;
    let mut _28: T106_Option;
    let mut _29: *mut u8;
    let mut _30: *mut u8;
    let mut _31: *mut u8;
    let mut _32: T1_Duration;
    let mut _33: *mut u8;
    let mut _34: *mut u8;
    let mut _35: T1_Duration;
    let mut _36: T1_Duration;
    let mut _37: T1_Duration;
    let mut _38: T106_Option;
    let mut _42: u32;
    {
        let mut storage = core::mem::MaybeUninit::<T4_Instant>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        _3.cast::<T4_Instant>().write(_1);
        {
            let mut storage = core::mem::MaybeUninit::<T1_Duration>::uninit();
            _5 = (&raw mut storage).cast::<u8>();
            {
                let mut storage = core::mem::MaybeUninit::<T1_Duration>::uninit();
                _6 = (&raw mut storage).cast::<u8>();
                _7 = _3;
                _8 = _0.wrapping_add(8).cast::<T4_Instant>().read();
                _9 = f285_saturating_duration_since(_7, _8);
                _5.cast::<T1_Duration>().write(_9);
                _11 = _5;
                _10 = f288_is_zero(_11);
                if _10 {
                    return true;
                }
                'b0: {
                    'b1: {
                        _13 = _2;
                        _14 = _0.wrapping_add(32).cast::<T1_Duration>().read();
                        _12 = f674_checked_sub(_13, _14);
                        _42 = rt::Enum::variant_of(&_12);
                        match _42 as u32 {
                            1 => {
                            }
                            _ => {
                                break 'b1;
                            }
                        }
                        _15 = rt::field::<_, T1_Duration>(&_12, 1, 8);
                        _6.cast::<T1_Duration>().write(_15);
                        break 'b0;
                    }
                    return false;
                }
                'b2: {
                    'b3: {
                        {
                            let mut storage = core::mem::MaybeUninit::<T106_Option>::uninit();
                            _19 = (&raw mut storage).cast::<u8>();
                            _20 = _6;
                            _21 = _5;
                            _22 = f544_partial_cmp(_20, _21);
                            _19.cast::<T106_Option>().write(_22);
                            'b4: {
                                'b5: {
                                    _42 = <T106_Option as rt::Enum>::variant(_19, true);
                                    match _42 as u32 {
                                        1 => {
                                        }
                                        _ => {
                                            break 'b5;
                                        }
                                    }
                                    _42 = <T107_Ordering as rt::Enum>::variant(_19, true);
                                    match _42 as u32 {
                                        0 => {
                                        }
                                        _ => {
                                            break 'b5;
                                        }
                                    }
                                    _16 = true;
                                    break 'b4;
                                }
                                'b6: {
                                    _16 = false;
                                    break 'b4;
                                }
                            }
                        }
                        if _16 {
                        } else {
                            break 'b3;
                        }
                        {
                            let mut storage = core::mem::MaybeUninit::<T106_Option>::uninit();
                            _23 = (&raw mut storage).cast::<u8>();
                            {
                                let mut storage = core::mem::MaybeUninit::<T1_Duration>::uninit();
                                _26 = (&raw mut storage).cast::<u8>();
                                _24 = _6;
                                _27 = f715_BURST_DELTA();
                                _26.cast::<T1_Duration>().write(_27);
                                _25 = _26;
                                _28 = f544_partial_cmp(_24, _25);
                                _23.cast::<T106_Option>().write(_28);
                                'b7: {
                                    _42 = <T106_Option as rt::Enum>::variant(_23, true);
                                    match _42 as u32 {
                                        1 => {
                                            _42 = <T107_Ordering as rt::Enum>::variant(_23, true);
                                            match _42 as u32 {
                                                0 => {
                                                    'b8: {
                                                        _17 = true;
                                                        break 'b7;
                                                    }
                                                }
                                                1 => {
                                                    'b9: {
                                                        _17 = true;
                                                        break 'b7;
                                                    }
                                                }
                                                _ => {
                                                }
                                            }
                                        }
                                        _ => {
                                        }
                                    }
                                    'b10: {
                                        _17 = false;
                                        break 'b7;
                                    }
                                }
                            }
                        }
                        if _17 {
                        } else {
                            break 'b3;
                        }
                        {
                            let mut storage = core::mem::MaybeUninit::<T106_Option>::uninit();
                            _29 = (&raw mut storage).cast::<u8>();
                            {
                                let mut storage = core::mem::MaybeUninit::<T1_Duration>::uninit();
                                _31 = (&raw mut storage).cast::<u8>();
                                {
                                    let mut storage = core::mem::MaybeUninit::<T1_Duration>::uninit();
                                    _34 = (&raw mut storage).cast::<u8>();
                                    _32 = _2;
                                    _35 = _0.wrapping_add(16).cast::<T1_Duration>().read();
                                    _36 = f568_saturating_sub(_32, _35);
                                    _31.cast::<T1_Duration>().write(_36);
                                    _30 = _31;
                                    _37 = f716_MAX_BURST();
                                    _34.cast::<T1_Duration>().write(_37);
                                    _33 = _34;
                                    _38 = f544_partial_cmp(_30, _33);
                                    _29.cast::<T106_Option>().write(_38);
                                    'b11: {
                                        'b12: {
                                            _42 = <T106_Option as rt::Enum>::variant(_29, true);
                                            match _42 as u32 {
                                                1 => {
                                                }
                                                _ => {
                                                    break 'b12;
                                                }
                                            }
                                            _42 = <T107_Ordering as rt::Enum>::variant(_29, true);
                                            match _42 as u32 {
                                                0 => {
                                                }
                                                _ => {
                                                    break 'b12;
                                                }
                                            }
                                            _18 = true;
                                            break 'b11;
                                        }
                                        'b13: {
                                            _18 = false;
                                            break 'b11;
                                        }
                                    }
                                }
                            }
                        }
                        if _18 {
                        } else {
                            break 'b3;
                        }
                        _4 = true;
                        break 'b2;
                    }
                    _4 = false;
                }
            }
        }
        return _4;
    }
    rt::unreachable()
}

/// `kongest::bbr3::delay::GROUP_LENGTH`
#[inline]
pub unsafe fn f624_GROUP_LENGTH() -> T1_Duration {
    let mut _0: T1_Duration;
    let mut _1: *mut u8;
    _1 = S37_constant_value.get();
    _0 = _1.cast::<T1_Duration>().read();
    return _0;
}

/// `kongest::bbr3::delay::impl-Millis::between`
pub unsafe fn f625_between(mut _0: T4_Instant, mut _1: T4_Instant) -> T50_Millis {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: T50_Millis;
    let mut _5: f64;
    let mut _6: f64;
    let mut _7: T1_Duration;
    let mut _8: *mut u8;
    let mut _9: f64;
    let mut _10: T1_Duration;
    let mut _11: *mut u8;
    let mut _12: T4_Instant;
    let mut _13: T4_Instant;
    {
        let mut storage = core::mem::MaybeUninit::<T4_Instant>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T4_Instant>::uninit();
            _3 = (&raw mut storage).cast::<u8>();
            _2.cast::<T4_Instant>().write(_0);
            _3.cast::<T4_Instant>().write(_1);
            _8 = _2;
            _12 = _3.cast::<T4_Instant>().read();
            _7 = f285_saturating_duration_since(_8, _12);
            _6 = f626_millis(_7);
            _11 = _3;
            _13 = _2.cast::<T4_Instant>().read();
            _10 = f285_saturating_duration_since(_11, _13);
            _9 = f626_millis(_10);
            _5 = _6 - _9;
            _4 = T50_Millis { f0: _5 };
            return _4;
        }
    }
    rt::unreachable()
}

/// `kongest::bbr3::delay::millis`
pub unsafe fn f626_millis(mut _0: T1_Duration) -> f64 {
    let mut _1: f64;
    let mut _2: f64;
    _2 = f406_seconds(_0);
    _1 = _2 * f64::from_bits(0x408f400000000000);
    return _1;
}

/// `kongest::bbr3::delay::ARRIVAL_OFFSET_THRESHOLD`
#[inline]
pub unsafe fn f627_ARRIVAL_OFFSET_THRESHOLD() -> T1_Duration {
    let mut _0: T1_Duration;
    let mut _1: *mut u8;
    _1 = S38_constant_value.get();
    _0 = _1.cast::<T1_Duration>().read();
    return _0;
}

/// `core::num::unsigned::arithmetic::impl-u32::saturating_add`
#[inline]
pub unsafe fn f628_saturating_add(mut _0: u32, mut _1: u32) -> u32 {
    let mut _2: u32;
    _2 = _0.saturating_add(_1);
    return _2;
}

/// `core::cmp::impl-u32::min`
#[inline]
pub unsafe fn f629_min(mut _0: u32, mut _1: u32) -> u32 {
    let mut _2: u32;
    _2 = Ord::min(_0, _1);
    return _2;
}

/// `core::option::edit::impl-Option-T::get_or_insert<kongest::bbr3::delay::Millis, impl core::ops::impl-Drop-for-T<kongest::bbr3::delay::Millis>>`
pub unsafe fn f630_get_or_insert(mut _0: *mut u8, mut _1: T50_Millis) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: bool;
    let mut _5: *mut u8;
    let mut _6: T49_Option;
    let mut _7: T50_Millis;
    let mut _8: T91_Option;
    let mut _9: *mut u8;
    let mut _10: T88_Location;
    let mut _11: bool;
    let mut _12: *mut u8;
    let mut _16: ();
    {
        let mut storage = core::mem::MaybeUninit::<T50_Millis>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _11 = false;
        _2.cast::<T50_Millis>().write(_1);
        _11 = true;
        _5 = _0;
        _4 = f717_is_none(_5);
        if _4 {
            _7 = _2.cast::<T50_Millis>().read();
            _11 = false;
            _6 = T49_Option::v1(_7);
            _12 = _0;
            _16 = f718_drop(_12);
            _12.cast::<T49_Option>().write(_6);
        }
        _9 = _0;
        _8 = f719_as_mut(_9);
        _10 = T88_Location::v0();
        _3 = f563_unwrap(_8, _10);
        if _11 {
            _12 = _2;
            _16 = f720_drop(_12);
        }
        _11 = false;
        return _3;
    }
    rt::unreachable()
}

/// `kongest::bbr3::delay::impl-Drift::plus`
pub unsafe fn f631_plus(mut _0: T51_Drift, mut _1: f64) -> T51_Drift {
    let mut _2: T51_Drift;
    let mut _3: f64;
    let mut _4: f64;
    _4 = _0.f0;
    _3 = _4 + _1;
    _2 = T51_Drift { f0: _3 };
    return _2;
}

/// `kongest::bbr3::delay::impl-Drift::toward`
pub unsafe fn f632_toward(mut _0: T51_Drift, mut _1: T51_Drift) -> T51_Drift {
    let mut _2: T51_Drift;
    let mut _3: f64;
    let mut _4: f64;
    let mut _5: f64;
    let mut _6: f64;
    let mut _7: f64;
    let mut _8: f64;
    _7 = _0.f0;
    _4 = f64::from_bits(0x3feccccccccccccd) * _7;
    _6 = f64::from_bits(0x3ff0000000000000) - f64::from_bits(0x3feccccccccccccd);
    _8 = _1.f0;
    _5 = _6 * _8;
    _3 = _4 + _5;
    _2 = T51_Drift { f0: _3 };
    return _2;
}

/// `std::collections::vec_deque::impl-VecDeque-T::push_back<kongest::bbr3::delay::Point>`
#[inline]
pub unsafe fn f633_push_back(mut _0: *mut u8, mut _1: T154_Point) -> () {
    let mut _2: usize;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: ();
    let mut _7: usize;
    let mut _8: *mut u8;
    let mut _9: usize;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: *mut u8;
    let mut _14: ();
    _3 = _0;
    _4 = _0.wrapping_add(rt::pick(8, 16));
    _5 = _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
    _6 = f721_make_room(_3, _4, _5, 1usize);
    _8 = _0;
    _7 = f722_capacity(_8);
    _9 = _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _10 = _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
    _2 = f723_position(_7, _9, _10);
    _11 = _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
    _12 = rt::Int::add(_11, 1usize);
    _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().write(_12);
    _13 = _0;
    _14 = f724_put(_13, _2, _1);
    return ();
}

/// `std::collections::vec_deque::impl-VecDeque-T::pop_front<kongest::bbr3::delay::Point>`
#[inline]
pub unsafe fn f634_pop_front(mut _0: *mut u8) -> T155_Option {
    let mut _1: T155_Option;
    let mut _2: usize;
    let mut _3: bool;
    let mut _4: usize;
    let mut _5: T155_Option;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: *mut u8;
    let mut _9: usize;
    let mut _10: usize;
    let mut _11: T154_Point;
    let mut _12: *mut u8;
    _4 = _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
    _3 = _4 == 0usize;
    if _3 {
        _5 = T155_Option::v0();
        return _5;
    }
    _2 = _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _8 = _0;
    _7 = f722_capacity(_8);
    _6 = f725_next(_7, _2);
    _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_6);
    _9 = _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
    _10 = rt::Int::sub(_9, 1usize);
    _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().write(_10);
    _12 = _0;
    _11 = f726_take(_12, _2);
    _1 = T155_Option::v1(_11);
    return _1;
}

/// `kongest::bbr3::delay::slope`
pub unsafe fn f635_slope(mut _0: *mut u8) -> T156_Option {
    let mut _1: T156_Option;
    let mut _2: f64;
    let mut _3: f64;
    let mut _4: f64;
    let mut _5: f64;
    let mut _6: f64;
    let mut _7: f64;
    let mut _8: f64;
    let mut _9: u64;
    let mut _10: usize;
    let mut _11: T166_generated_5515cc7a453fbe40;
    let mut _12: T167_Iter;
    let mut _13: *mut u8;
    let mut _14: T91_Option;
    let mut _15: *mut u8;
    let mut _16: *mut u8;
    let mut _17: f64;
    let mut _18: f64;
    let mut _19: T166_generated_5515cc7a453fbe40;
    let mut _20: f64;
    let mut _21: f64;
    let mut _22: T166_generated_5515cc7a453fbe40;
    let mut _23: T167_Iter;
    let mut _24: *mut u8;
    let mut _25: T91_Option;
    let mut _26: *mut u8;
    let mut _27: *mut u8;
    let mut _28: f64;
    let mut _29: f64;
    let mut _30: f64;
    let mut _31: f64;
    let mut _32: f64;
    let mut _33: f64;
    let mut _34: bool;
    let mut _35: f64;
    let mut _36: *mut u8;
    let mut _39: u32;
    let mut _40: ();
    _10 = f606_len(_0);
    _9 = _10 as u64;
    _2 = f184_to_f64(_9);
    _11 = T166_generated_5515cc7a453fbe40 { f0: f64::from_bits(0x0), f1: f64::from_bits(0x0) };
    _3 = _11.f0;
    _4 = _11.f1;
    _12 = f727_into_iter(_0);
    'b0: {
        'b1: {
            {
                let mut storage = core::mem::MaybeUninit::<T167_Iter>::uninit();
                _13 = (&raw mut storage).cast::<u8>();
                _13.cast::<T167_Iter>().write(_12);
                'b2: {
                    'l3: loop {
                        _15 = _13;
                        _14 = f728_next(_15);
                        _39 = rt::Enum::variant_of(&_14);
                        match _39 as u32 {
                            1 => {
                                _16 = rt::field::<_, *mut u8>(&_14, 1, 0);
                                _17 = _16.cast::<f64>().read();
                                _3 = _3 + _17;
                                _18 = _16.wrapping_add(8).cast::<f64>().read();
                                _4 = _4 + _18;
                            }
                            0 => {
                                break 'b2;
                            }
                            _ => {
                                rt::unreachable();
                            }
                        }
                    }
                }
                _36 = _13;
                _40 = f729_drop(_36);
            }
            break 'b0;
        }
    }
    _20 = _3 / _2;
    _21 = _4 / _2;
    _19 = T166_generated_5515cc7a453fbe40 { f0: _20, f1: _21 };
    _5 = _19.f0;
    _6 = _19.f1;
    _22 = T166_generated_5515cc7a453fbe40 { f0: f64::from_bits(0x0), f1: f64::from_bits(0x0) };
    _7 = _22.f0;
    _8 = _22.f1;
    _23 = f727_into_iter(_0);
    'b4: {
        'b5: {
            {
                let mut storage = core::mem::MaybeUninit::<T167_Iter>::uninit();
                _24 = (&raw mut storage).cast::<u8>();
                _24.cast::<T167_Iter>().write(_23);
                'b6: {
                    'l7: loop {
                        _26 = _24;
                        _25 = f728_next(_26);
                        _39 = rt::Enum::variant_of(&_25);
                        match _39 as u32 {
                            1 => {
                                _27 = rt::field::<_, *mut u8>(&_25, 1, 0);
                                _29 = _27.cast::<f64>().read();
                                _28 = _29 - _5;
                                _32 = _27.wrapping_add(8).cast::<f64>().read();
                                _31 = _32 - _6;
                                _30 = _28 * _31;
                                _7 = _7 + _30;
                                _33 = _28 * _28;
                                _8 = _8 + _33;
                            }
                            0 => {
                                break 'b6;
                            }
                            _ => {
                                rt::unreachable();
                            }
                        }
                    }
                }
                _36 = _24;
                _40 = f729_drop(_36);
            }
            break 'b4;
        }
    }
    _34 = _8 != f64::from_bits(0x0);
    if _34 {
        _35 = _7 / _8;
        _1 = T156_Option::v1(_35);
    } else {
        _1 = T156_Option::v0();
    }
    return _1;
}

/// `core::option::impl-Option-T-2::unwrap_or<f64, impl core::ops::impl-Drop-for-T<f64>>`
#[inline]
pub unsafe fn f636_unwrap_or(mut _0: T156_Option, mut _1: f64) -> f64 {
    let mut _2: *mut u8;
    let mut _3: f64;
    let mut _4: f64;
    let mut _5: ();
    let mut _6: bool;
    let mut _7: *mut u8;
    let mut _10: u32;
    let mut _11: ();
    {
        let mut storage = core::mem::MaybeUninit::<T156_Option>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _6 = false;
        _2.cast::<T156_Option>().write(_0);
        _6 = true;
        _10 = <T156_Option as rt::Enum>::variant(_2, true);
        match _10 as u32 {
            1 => {
                _6 = false;
                _4 = _2.wrapping_add(8).cast::<f64>().read();
                _5 = f730_drop(_1);
                _3 = _4;
            }
            0 => {
                _3 = _1;
            }
            _ => {
                rt::unreachable();
            }
        }
        if _6 {
            _7 = _2;
            _11 = f731_drop(_7);
        }
        _6 = false;
        return _3;
    }
    rt::unreachable()
}

/// `kongest::bbr3::delay::impl-Detector::detect`
pub unsafe fn f637_detect(mut _0: *mut u8, mut _1: f64, mut _2: T50_Millis, mut _3: T50_Millis) -> () {
    let mut _4: f64;
    let mut _5: bool;
    let mut _6: u32;
    let mut _7: T55_Usage;
    let mut _8: f64;
    let mut _9: f64;
    let mut _10: u32;
    let mut _11: u32;
    let mut _12: bool;
    let mut _13: f64;
    let mut _14: T51_Drift;
    let mut _15: T51_Drift;
    let mut _16: T51_Drift;
    let mut _17: f64;
    let mut _18: f64;
    let mut _19: f64;
    let mut _20: T54_Option;
    let mut _21: u32;
    let mut _22: u32;
    let mut _23: bool;
    let mut _24: bool;
    let mut _25: bool;
    let mut _26: f64;
    let mut _27: f64;
    let mut _28: T1_Duration;
    let mut _29: u32;
    let mut _30: f64;
    let mut _31: T54_Option;
    let mut _32: T51_Drift;
    let mut _33: T55_Usage;
    let mut _34: bool;
    let mut _35: f64;
    let mut _36: f64;
    let mut _37: T54_Option;
    let mut _38: T55_Usage;
    let mut _39: T54_Option;
    let mut _40: T55_Usage;
    let mut _41: *mut u8;
    let mut _42: ();
    let mut _46: u32;
    _6 = _0.wrapping_add(rt::pick(244, 268)).cast::<u32>().read();
    _5 = _6 < 2u32;
    if _5 {
        _7 = T55_Usage::v0();
        _0.wrapping_add(rt::pick(252, 276)).cast::<T55_Usage>().write(_7);
        return ();
    }
    _11 = _0.wrapping_add(rt::pick(244, 268)).cast::<u32>().read();
    _10 = f629_min(_11, 60u32);
    _9 = f732_from(_10);
    _8 = _9 * _1;
    _4 = _8 * f64::from_bits(0x4010000000000000);
    _13 = _0.wrapping_add(rt::pick(232, 256)).cast::<f64>().read();
    _12 = _4 > _13;
    if _12 {
        _46 = <T54_Option as rt::Enum>::variant(_0.wrapping_add(rt::pick(160, 176)), true);
        match _46 as u32 {
            1 => {
                _15 = _0.wrapping_add(rt::pick(168, 184)).cast::<T51_Drift>().read();
                _16 = _15;
                _17 = _2.f0;
                _14 = f631_plus(_16, _17);
            }
            0 => {
                _19 = _2.f0;
                _18 = _19 / f64::from_bits(0x4000000000000000);
                _14 = T51_Drift { f0: _18 };
            }
            _ => {
                rt::unreachable();
            }
        }
        _20 = T54_Option::v1(_14);
        _0.wrapping_add(rt::pick(160, 176)).cast::<T54_Option>().write(_20);
        _22 = _0.wrapping_add(rt::pick(248, 272)).cast::<u32>().read();
        _21 = f628_saturating_add(_22, 1u32);
        _0.wrapping_add(rt::pick(248, 272)).cast::<u32>().write(_21);
        'b0: {
            'b1: {
                _26 = _14.f0;
                _28 = f733_OVERUSE_TIME();
                _27 = f626_millis(_28);
                _23 = _26 > _27;
                if _23 {
                } else {
                    break 'b1;
                }
                _29 = _0.wrapping_add(rt::pick(248, 272)).cast::<u32>().read();
                _24 = _29 > 1u32;
                if _24 {
                } else {
                    break 'b1;
                }
                _30 = _0.wrapping_add(rt::pick(224, 248)).cast::<f64>().read();
                _25 = _1 >= _30;
                if _25 {
                } else {
                    break 'b1;
                }
                _32 = f348_ZERO();
                _31 = T54_Option::v1(_32);
                _0.wrapping_add(rt::pick(160, 176)).cast::<T54_Option>().write(_31);
                _0.wrapping_add(rt::pick(248, 272)).cast::<u32>().write(0u32);
                _33 = T55_Usage::v1();
                _0.wrapping_add(rt::pick(252, 276)).cast::<T55_Usage>().write(_33);
                _0.wrapping_add(rt::pick(253, 277)).cast::<bool>().write(true);
                break 'b0;
            }
        }
    } else {
        _36 = _0.wrapping_add(rt::pick(232, 256)).cast::<f64>().read();
        _35 = -_36;
        _34 = _4 < _35;
        if _34 {
            _37 = T54_Option::v0();
            _0.wrapping_add(rt::pick(160, 176)).cast::<T54_Option>().write(_37);
            _0.wrapping_add(rt::pick(248, 272)).cast::<u32>().write(0u32);
            _38 = T55_Usage::v2();
            _0.wrapping_add(rt::pick(252, 276)).cast::<T55_Usage>().write(_38);
        } else {
            _39 = T54_Option::v0();
            _0.wrapping_add(rt::pick(160, 176)).cast::<T54_Option>().write(_39);
            _0.wrapping_add(rt::pick(248, 272)).cast::<u32>().write(0u32);
            _40 = T55_Usage::v0();
            _0.wrapping_add(rt::pick(252, 276)).cast::<T55_Usage>().write(_40);
        }
    }
    _0.wrapping_add(rt::pick(224, 248)).cast::<f64>().write(_1);
    _41 = _0;
    _42 = f734_update_threshold(_41, _4, _3);
    return ();
}

/// `core::ops::impl-Drop-for-T::drops_nothing<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>`
#[inline]
pub unsafe fn f638_drops_nothing() -> bool {
    let mut _0: bool;
    _0 = true;
    return _0;
}

/// `core::ops::impl-Drop-for-T::drop<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>`
#[inline]
pub unsafe fn f639_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `kongest::rate::MIN_INTERVAL`
#[inline]
pub unsafe fn f640_MIN_INTERVAL() -> T1_Duration {
    let mut _0: T1_Duration;
    let mut _1: *mut u8;
    _1 = S39_constant_value.get();
    _0 = _1.cast::<T1_Duration>().read();
    return _0;
}

/// `kongest::float::impl-Bandwidth::new`
pub unsafe fn f641_new(mut _0: u64, mut _1: T1_Duration) -> T32_Bandwidth {
    let mut _2: T32_Bandwidth;
    let mut _3: f64;
    let mut _4: f64;
    let mut _5: f64;
    _4 = f184_to_f64(_0);
    _5 = f406_seconds(_1);
    _3 = _4 / _5;
    _2 = T32_Bandwidth { f0: _3 };
    return _2;
}

/// `kongest::bbr3::impl-Bbr3::update_round`
pub unsafe fn f642_update_round(mut _0: *mut u8, mut _1: u64) -> () {
    let mut _2: bool;
    let mut _3: u64;
    let mut _4: *mut u8;
    let mut _5: ();
    let mut _6: bool;
    let mut _7: u64;
    let mut _8: u64;
    let mut _9: u64;
    let mut _10: u64;
    _3 = _0.wrapping_add(rt::pick(1248, 1272)).cast::<u64>().read();
    _2 = _1 >= _3;
    if _2 {
        _4 = _0;
        _5 = f428_start_round(_4);
        _6 = _0.wrapping_add(rt::pick(1566, 1590)).cast::<bool>().read();
        _0.wrapping_add(rt::pick(1565, 1589)).cast::<bool>().write(_6);
        _0.wrapping_add(rt::pick(1566, 1590)).cast::<bool>().write(false);
        _8 = _0.wrapping_add(rt::pick(1240, 1264)).cast::<u64>().read();
        _7 = f168_saturating_add(_8, 1u64);
        _0.wrapping_add(rt::pick(1240, 1264)).cast::<u64>().write(_7);
        _10 = _0.wrapping_add(rt::pick(1464, 1488)).cast::<u64>().read();
        _9 = f168_saturating_add(_10, 1u64);
        _0.wrapping_add(rt::pick(1464, 1488)).cast::<u64>().write(_9);
        _0.wrapping_add(rt::pick(1567, 1591)).cast::<bool>().write(true);
    } else {
        _0.wrapping_add(rt::pick(1567, 1591)).cast::<bool>().write(false);
    }
    return ();
}

/// `kongest::bbr3::impl-CycleMax::update`
pub unsafe fn f643_update(mut _0: *mut u8, mut _1: T32_Bandwidth) -> () {
    let mut _2: *mut u8;
    let mut _3: usize;
    let mut _4: u64;
    let mut _5: u64;
    let mut _6: u64;
    let mut _7: T32_Bandwidth;
    let mut _8: T32_Bandwidth;
    let mut _15: *mut u8;
    _5 = _0.wrapping_add(16).cast::<u64>().read();
    _6 = 2usize as u64;
    _4 = rt::Int::rem(_5, _6);
    _3 = rt::exact!(_4, u64, usize);
    _15 = _0.cast::<T32_Bandwidth>().wrapping_add(_3).cast::<u8>();
    _2 = _15;
    _8 = _2.cast::<T32_Bandwidth>().read();
    _7 = f399_max(_8, _1);
    _2.cast::<T32_Bandwidth>().write(_7);
    return ();
}

/// `core::option::edit::impl-Option-T::get_or_insert<kio::clock::Instant, impl core::ops::impl-Drop-for-T<kio::clock::Instant>>`
pub unsafe fn f644_get_or_insert(mut _0: *mut u8, mut _1: T4_Instant) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: bool;
    let mut _5: *mut u8;
    let mut _6: T10_Option;
    let mut _7: T4_Instant;
    let mut _8: T91_Option;
    let mut _9: *mut u8;
    let mut _10: T88_Location;
    let mut _11: bool;
    let mut _12: *mut u8;
    let mut _16: ();
    {
        let mut storage = core::mem::MaybeUninit::<T4_Instant>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _11 = false;
        _2.cast::<T4_Instant>().write(_1);
        _11 = true;
        _5 = _0;
        _4 = f667_is_none(_5);
        if _4 {
            _7 = _2.cast::<T4_Instant>().read();
            _11 = false;
            _6 = T10_Option::v1(_7);
            _12 = _0;
            _16 = f325_drop(_12);
            _12.cast::<T10_Option>().write(_6);
        }
        _9 = _0;
        _8 = f735_as_mut(_9);
        _10 = T88_Location::v0();
        _3 = f563_unwrap(_8, _10);
        if _11 {
            _12 = _2;
            _16 = f480_drop(_12);
        }
        _11 = false;
        return _3;
    }
    rt::unreachable()
}

/// `kongest::bbr3::APP_LIMITED_CYCLE`
#[inline]
pub unsafe fn f645_APP_LIMITED_CYCLE() -> T1_Duration {
    let mut _0: T1_Duration;
    let mut _1: *mut u8;
    _1 = S40_constant_value.get();
    _0 = _1.cast::<T1_Duration>().read();
    return _0;
}

/// `kongest::bbr3::impl-CycleMax::advance`
pub unsafe fn f646_advance(mut _0: *mut u8) -> () {
    let mut _1: bool;
    let mut _2: usize;
    let mut _3: u64;
    let mut _4: u64;
    let mut _5: u64;
    let mut _6: T32_Bandwidth;
    let mut _7: u64;
    let mut _8: u64;
    let mut _9: T32_Bandwidth;
    let mut _10: usize;
    let mut _11: u64;
    let mut _12: u64;
    let mut _13: u64;
    let mut _20: *mut u8;
    _4 = _0.wrapping_add(16).cast::<u64>().read();
    _5 = 2usize as u64;
    _3 = rt::Int::rem(_4, _5);
    _2 = rt::exact!(_3, u64, usize);
    _20 = _0.cast::<T32_Bandwidth>().wrapping_add(_2).cast::<u8>();
    _6 = _20.cast::<T32_Bandwidth>().read();
    _1 = f275_is_zero(_6);
    if _1 {
        return ();
    }
    _8 = _0.wrapping_add(16).cast::<u64>().read();
    _7 = f168_saturating_add(_8, 1u64);
    _0.wrapping_add(16).cast::<u64>().write(_7);
    _9 = f195_ZERO();
    _12 = _0.wrapping_add(16).cast::<u64>().read();
    _13 = 2usize as u64;
    _11 = rt::Int::rem(_12, _13);
    _10 = rt::exact!(_11, u64, usize);
    _20 = _0.cast::<T32_Bandwidth>().wrapping_add(_10).cast::<u8>();
    _20.cast::<T32_Bandwidth>().write(_9);
    return ();
}

/// `kongest::bbr3::impl-Bbr3::init_lower_bounds`
pub unsafe fn f647_init_lower_bounds(mut _0: *mut u8) -> () {
    let mut _1: bool;
    let mut _2: bool;
    let mut _3: T33_Cap;
    let mut _4: T33_Cap;
    let mut _5: T32_Bandwidth;
    let mut _6: bool;
    let mut _7: u64;
    let mut _8: u64;
    _3 = _0.wrapping_add(rt::pick(1272, 1296)).cast::<T33_Cap>().read();
    _2 = f528_is_some(_3);
    _1 = !_2;
    if _1 {
        _5 = _0.wrapping_add(rt::pick(1264, 1288)).cast::<T32_Bandwidth>().read();
        _4 = f273_cap(_5);
        _0.wrapping_add(rt::pick(1272, 1296)).cast::<T33_Cap>().write(_4);
    }
    _7 = _0.wrapping_add(rt::pick(1344, 1368)).cast::<u64>().read();
    _6 = _7 == 18446744073709551615u64;
    if _6 {
        _8 = _0.wrapping_add(rt::pick(1128, 1152)).cast::<u64>().read();
        _0.wrapping_add(rt::pick(1344, 1368)).cast::<u64>().write(_8);
    }
    return ();
}

/// `kongest::bbr3::impl-Bbr3::loss_lower_bounds`
pub unsafe fn f648_loss_lower_bounds(mut _0: *mut u8) -> () {
    let mut _1: T33_Cap;
    let mut _2: T33_Cap;
    let mut _3: T33_Cap;
    let mut _4: T33_Cap;
    let mut _5: T32_Bandwidth;
    let mut _6: u64;
    let mut _7: u64;
    let mut _8: u64;
    let mut _9: f64;
    let mut _10: f64;
    let mut _11: u64;
    _5 = _0.wrapping_add(rt::pick(1360, 1384)).cast::<T32_Bandwidth>().read();
    _2 = f273_cap(_5);
    _4 = _0.wrapping_add(rt::pick(1272, 1296)).cast::<T33_Cap>().read();
    _3 = f736_part(_4, f64::from_bits(0x3fe6666666666666));
    _1 = f261_max(_2, _3);
    _0.wrapping_add(rt::pick(1272, 1296)).cast::<T33_Cap>().write(_1);
    _7 = _0.wrapping_add(rt::pick(1368, 1392)).cast::<u64>().read();
    _11 = _0.wrapping_add(rt::pick(1344, 1368)).cast::<u64>().read();
    _10 = f184_to_f64(_11);
    _9 = f64::from_bits(0x3fe6666666666666) * _10;
    _8 = f270_to_u64(_9);
    _6 = f262_max(_7, _8);
    _0.wrapping_add(rt::pick(1344, 1368)).cast::<u64>().write(_6);
    return ();
}

/// `core::num::floats::impl-f64::is_finite`
#[inline]
pub unsafe fn f649_is_finite(mut _0: f64) -> bool {
    let mut _1: bool;
    let mut _2: f64;
    _2 = f737_abs(_0);
    _1 = _2 < f64::from_bits(0x7ff0000000000000);
    return _1;
}

/// `core::option::impl-Option-T::is_none<u64>`
#[inline]
pub unsafe fn f650_is_none(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _5: u32;
    _5 = <T11_Option as rt::Enum>::variant(_0, true);
    match _5 as u32 {
        1 => {
            _1 = false;
        }
        0 => {
            _1 = true;
        }
        _ => {
            rt::unreachable();
        }
    }
    return _1;
}

/// `core::option::Option::impl-PartialOrd::partial_cmp<u64, impl core::cmp::scalars::impl-PartialOrd-for-u64>`
#[inline]
pub unsafe fn f651_partial_cmp(mut _0: *mut u8, mut _1: *mut u8) -> T106_Option {
    let mut _2: *mut u8;
    let mut _3: u32;
    let mut _4: u32;
    let mut _5: bool;
    let mut _6: bool;
    let mut _7: T107_Ordering;
    let mut _8: T107_Ordering;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: T107_Ordering;
    let mut _12: T107_Ordering;
    let mut _13: T106_Option;
    let mut _14: T106_Option;
    let mut _15: T106_Option;
    let mut _16: T106_Option;
    let mut _17: T106_Option;
    let mut _18: T106_Option;
    let mut _19: T106_Option;
    let mut _20: T106_Option;
    let mut _21: T106_Option;
    let mut _22: T106_Option;
    let mut _23: T106_Option;
    let mut _27: u32;
    {
        let mut storage = core::mem::MaybeUninit::<T106_Option>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _3 = <T11_Option as rt::Enum>::variant(_0, true);
        _4 = <T11_Option as rt::Enum>::variant(_1, true);
        _5 = _3 == _4;
        if _5 {
        } else {
            _6 = _3 < _4;
            if _6 {
                _7 = T107_Ordering::v0();
                _13 = T106_Option::v1(_7);
                _2.cast::<T106_Option>().write(_13);
                _14 = _2.cast::<T106_Option>().read();
                return _14;
            } else {
                _8 = T107_Ordering::v2();
                _15 = T106_Option::v1(_8);
                _2.cast::<T106_Option>().write(_15);
                _16 = _2.cast::<T106_Option>().read();
                return _16;
            }
        }
        _27 = <T11_Option as rt::Enum>::variant(_0, true);
        match _27 as u32 {
            1 => {
                _9 = _0.wrapping_add(8);
                _10 = _1.wrapping_add(8);
                _17 = f454_partial_cmp(_9, _10);
                _2.cast::<T106_Option>().write(_17);
                _27 = <T106_Option as rt::Enum>::variant(_2, true);
                match _27 as u32 {
                    1 => {
                        _27 = <T107_Ordering as rt::Enum>::variant(_2, true);
                        match _27 as u32 {
                            1 => {
                            }
                            _ => {
                                _18 = _2.cast::<T106_Option>().read();
                                return _18;
                            }
                        }
                    }
                    _ => {
                        _19 = _2.cast::<T106_Option>().read();
                        return _19;
                    }
                }
                _11 = T107_Ordering::v1();
                _20 = T106_Option::v1(_11);
                _2.cast::<T106_Option>().write(_20);
                _21 = _2.cast::<T106_Option>().read();
                return _21;
            }
            _ => {
                _12 = T107_Ordering::v1();
                _22 = T106_Option::v1(_12);
                _2.cast::<T106_Option>().write(_22);
                _23 = _2.cast::<T106_Option>().read();
                return _23;
            }
        }
    }
    rt::unreachable()
}

/// `kongest::bbr3::max_filter::impl-MaxFilter::subwin_update`
pub unsafe fn f652_subwin_update(mut _0: *mut u8, mut _1: T36_MaxSample) -> () {
    let mut _2: u64;
    let mut _3: u64;
    let mut _4: usize;
    let mut _5: u64;
    let mut _6: bool;
    let mut _7: u64;
    let mut _8: [T36_MaxSample; 3];
    let mut _9: T36_MaxSample;
    let mut _10: usize;
    let mut _11: T36_MaxSample;
    let mut _12: usize;
    let mut _13: bool;
    let mut _14: u64;
    let mut _15: u64;
    let mut _16: usize;
    let mut _17: u64;
    let mut _18: u64;
    let mut _19: [T36_MaxSample; 3];
    let mut _20: T36_MaxSample;
    let mut _21: usize;
    let mut _22: T36_MaxSample;
    let mut _23: usize;
    let mut _24: bool;
    let mut _25: bool;
    let mut _26: u64;
    let mut _27: usize;
    let mut _28: usize;
    let mut _29: u64;
    let mut _30: u64;
    let mut _31: u64;
    let mut _32: [T36_MaxSample; 3];
    let mut _33: T36_MaxSample;
    let mut _34: usize;
    let mut _35: bool;
    let mut _36: bool;
    let mut _37: u64;
    let mut _38: usize;
    let mut _39: usize;
    let mut _40: u64;
    let mut _41: u64;
    let mut _42: u64;
    let mut _43: [T36_MaxSample; 3];
    let mut _44: T36_MaxSample;
    let mut _45: usize;
    let mut _46: T36_MaxSample;
    let mut _47: usize;
    let mut _54: *mut u8;
    _3 = _1.f0;
    _4 = 0usize;
    _54 = _0.wrapping_add(8).cast::<T36_MaxSample>().wrapping_add(_4).cast::<u8>();
    _5 = _54.cast::<u64>().read();
    _2 = f227_saturating_sub(_3, _5);
    _7 = _0.cast::<u64>().read();
    _6 = _2 > _7;
    if _6 {
        _10 = 1usize;
        _54 = _0.wrapping_add(8).cast::<T36_MaxSample>().wrapping_add(_10).cast::<u8>();
        _9 = _54.cast::<T36_MaxSample>().read();
        _12 = 2usize;
        _54 = _0.wrapping_add(8).cast::<T36_MaxSample>().wrapping_add(_12).cast::<u8>();
        _11 = _54.cast::<T36_MaxSample>().read();
        _8 = [_9, _11, _1];
        _0.wrapping_add(8).cast::<[T36_MaxSample; 3]>().write(_8);
        _15 = _1.f0;
        _16 = 0usize;
        _54 = _0.wrapping_add(8).cast::<T36_MaxSample>().wrapping_add(_16).cast::<u8>();
        _17 = _54.cast::<u64>().read();
        _14 = f227_saturating_sub(_15, _17);
        _18 = _0.cast::<u64>().read();
        _13 = _14 > _18;
        if _13 {
            _21 = 1usize;
            _54 = _0.wrapping_add(8).cast::<T36_MaxSample>().wrapping_add(_21).cast::<u8>();
            _20 = _54.cast::<T36_MaxSample>().read();
            _23 = 2usize;
            _54 = _0.wrapping_add(8).cast::<T36_MaxSample>().wrapping_add(_23).cast::<u8>();
            _22 = _54.cast::<T36_MaxSample>().read();
            _19 = [_20, _22, _1];
            _0.wrapping_add(8).cast::<[T36_MaxSample; 3]>().write(_19);
        }
    } else {
        'b0: {
            'b1: {
                _27 = 1usize;
                _54 = _0.wrapping_add(8).cast::<T36_MaxSample>().wrapping_add(_27).cast::<u8>();
                _26 = _54.cast::<u64>().read();
                _28 = 0usize;
                _54 = _0.wrapping_add(8).cast::<T36_MaxSample>().wrapping_add(_28).cast::<u8>();
                _29 = _54.cast::<u64>().read();
                _24 = _26 == _29;
                if _24 {
                } else {
                    break 'b1;
                }
                _31 = _0.cast::<u64>().read();
                _30 = rt::Int::div(_31, 4u64);
                _25 = _2 > _30;
                if _25 {
                } else {
                    break 'b1;
                }
                _34 = 0usize;
                _54 = _0.wrapping_add(8).cast::<T36_MaxSample>().wrapping_add(_34).cast::<u8>();
                _33 = _54.cast::<T36_MaxSample>().read();
                _32 = [_33, _1, _1];
                _0.wrapping_add(8).cast::<[T36_MaxSample; 3]>().write(_32);
                break 'b0;
            }
            'b2: {
                'b3: {
                    _38 = 2usize;
                    _54 = _0.wrapping_add(8).cast::<T36_MaxSample>().wrapping_add(_38).cast::<u8>();
                    _37 = _54.cast::<u64>().read();
                    _39 = 1usize;
                    _54 = _0.wrapping_add(8).cast::<T36_MaxSample>().wrapping_add(_39).cast::<u8>();
                    _40 = _54.cast::<u64>().read();
                    _35 = _37 == _40;
                    if _35 {
                    } else {
                        break 'b3;
                    }
                    _42 = _0.cast::<u64>().read();
                    _41 = rt::Int::div(_42, 2u64);
                    _36 = _2 > _41;
                    if _36 {
                    } else {
                        break 'b3;
                    }
                    _45 = 0usize;
                    _54 = _0.wrapping_add(8).cast::<T36_MaxSample>().wrapping_add(_45).cast::<u8>();
                    _44 = _54.cast::<T36_MaxSample>().read();
                    _47 = 1usize;
                    _54 = _0.wrapping_add(8).cast::<T36_MaxSample>().wrapping_add(_47).cast::<u8>();
                    _46 = _54.cast::<T36_MaxSample>().read();
                    _43 = [_44, _46, _1];
                    _0.wrapping_add(8).cast::<[T36_MaxSample; 3]>().write(_43);
                    break 'b2;
                }
            }
        }
    }
    return ();
}

/// `core::option::impl-Option-T-2::unwrap_or<u64, impl core::ops::impl-Drop-for-T<u64>>`
#[inline]
pub unsafe fn f653_unwrap_or(mut _0: T11_Option, mut _1: u64) -> u64 {
    let mut _2: *mut u8;
    let mut _3: u64;
    let mut _4: u64;
    let mut _5: ();
    let mut _6: bool;
    let mut _7: *mut u8;
    let mut _10: u32;
    let mut _11: ();
    {
        let mut storage = core::mem::MaybeUninit::<T11_Option>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _6 = false;
        _2.cast::<T11_Option>().write(_0);
        _6 = true;
        _10 = <T11_Option as rt::Enum>::variant(_2, true);
        match _10 as u32 {
            1 => {
                _6 = false;
                _4 = _2.wrapping_add(8).cast::<u64>().read();
                _5 = f738_drop(_1);
                _3 = _4;
            }
            0 => {
                _3 = _1;
            }
            _ => {
                rt::unreachable();
            }
        }
        if _6 {
            _7 = _2;
            _11 = f739_drop(_7);
        }
        _6 = false;
        return _3;
    }
    rt::unreachable()
}

/// `kongest::bbr3::impl-Bbr3::in_recovery_for_a_full_round`
pub unsafe fn f654_in_recovery_for_a_full_round(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: u64;
    let mut _5: u64;
    'b0: {
        'b1: {
            _2 = _0.wrapping_add(rt::pick(1583, 1607)).cast::<bool>().read();
            if _2 {
            } else {
                break 'b1;
            }
            _4 = _0.wrapping_add(rt::pick(1240, 1264)).cast::<u64>().read();
            _5 = _0.wrapping_add(rt::pick(1504, 1528)).cast::<u64>().read();
            _3 = _4 > _5;
            if _3 {
            } else {
                break 'b1;
            }
            _1 = true;
            break 'b0;
        }
        _1 = false;
    }
    return _1;
}

/// `kongest::bbr3::impl-Bbr3::is_inflight_too_high`
pub unsafe fn f655_is_inflight_too_high(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _2: T38_Option;
    let mut _3: T169_closure_1;
    _2 = _0.wrapping_add(328).cast::<T38_Option>().read();
    _3 = T169_closure_1 {  };
    _1 = f740_is_some_and(_2, _3);
    return _1;
}

/// `core::mem::take<bool, impl core::default::impl-Default-for-bool>`
pub unsafe fn f656_take(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _3: *mut u8;
    let mut _4: bool;
    _4 = f741_default();
    _3 = _0;
    _1 = f417_replace(_3, _4);
    return _1;
}

/// `kongest::bbr3::impl-Bbr3::adapt_long_term_model::promoted-0`
pub static S32_promoted_0: rt::Static<T29_BbrState> = rt::Static::new(unsafe { T29_BbrState::v2(T30_ProbeBwSubstate::v3()) });

/// `kongest::bbr3::impl-Bbr3::probe_inflight_long_term_upward`
pub unsafe fn f657_probe_inflight_long_term_upward(mut _0: *mut u8, mut _1: u64) -> () {
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: bool;
    let mut _5: u64;
    let mut _6: u64;
    let mut _7: u64;
    let mut _8: u64;
    let mut _9: bool;
    let mut _10: bool;
    let mut _11: u64;
    let mut _12: u64;
    let mut _13: u64;
    let mut _14: u64;
    let mut _15: u64;
    let mut _16: u64;
    let mut _17: u64;
    let mut _18: u64;
    let mut _19: u64;
    let mut _20: u64;
    let mut _21: u64;
    let mut _22: u64;
    let mut _23: u64;
    let mut _24: bool;
    let mut _25: *mut u8;
    let mut _26: ();
    'b0: {
        'b1: {
            'b2: {
                'b3: {
                    _4 = _0.wrapping_add(rt::pick(1565, 1589)).cast::<bool>().read();
                    _2 = !_4;
                    if _2 {
                    } else {
                        break 'b3;
                    }
                    break 'b2;
                }
                _5 = _0.wrapping_add(rt::pick(1128, 1152)).cast::<u64>().read();
                _6 = _0.wrapping_add(rt::pick(1328, 1352)).cast::<u64>().read();
                _3 = _5 < _6;
                if _3 {
                } else {
                    break 'b1;
                }
            }
            return ();
        }
    }
    _8 = _0.wrapping_add(rt::pick(1472, 1496)).cast::<u64>().read();
    _7 = f168_saturating_add(_8, _1);
    _0.wrapping_add(rt::pick(1472, 1496)).cast::<u64>().write(_7);
    'b4: {
        'b5: {
            _11 = _0.wrapping_add(rt::pick(1472, 1496)).cast::<u64>().read();
            _12 = _0.wrapping_add(rt::pick(1480, 1504)).cast::<u64>().read();
            _9 = _11 >= _12;
            if _9 {
            } else {
                break 'b5;
            }
            _13 = _0.wrapping_add(rt::pick(1480, 1504)).cast::<u64>().read();
            _10 = _13 > 0u64;
            if _10 {
            } else {
                break 'b5;
            }
            _15 = _0.wrapping_add(rt::pick(1472, 1496)).cast::<u64>().read();
            _16 = _0.wrapping_add(rt::pick(1480, 1504)).cast::<u64>().read();
            _14 = rt::Int::div(_15, _16);
            _17 = _0.wrapping_add(rt::pick(1480, 1504)).cast::<u64>().read();
            _18 = _0.wrapping_add(rt::pick(1472, 1496)).cast::<u64>().read();
            _19 = rt::Int::rem(_18, _17);
            _0.wrapping_add(rt::pick(1472, 1496)).cast::<u64>().write(_19);
            _21 = _0.wrapping_add(rt::pick(1328, 1352)).cast::<u64>().read();
            _23 = _0.wrapping_add(rt::pick(1096, 1120)).cast::<u64>().read();
            _22 = f587_saturating_mul(_14, _23);
            _20 = f168_saturating_add(_21, _22);
            _0.wrapping_add(rt::pick(1328, 1352)).cast::<u64>().write(_20);
            break 'b4;
        }
    }
    _24 = _0.wrapping_add(rt::pick(1567, 1591)).cast::<bool>().read();
    if _24 {
        _25 = _0;
        _26 = f660_raise_inflight_long_term_slope(_25);
    }
    return ();
}

/// `kongest::bbr3::impl-Bbr3::has_elapsed_in_phase`
pub unsafe fn f658_has_elapsed_in_phase(mut _0: *mut u8, mut _1: T1_Duration, mut _2: T4_Instant) -> bool {
    let mut _3: *mut u8;
    let mut _4: bool;
    let mut _5: *mut u8;
    let mut _6: T4_Instant;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: T10_Option;
    let mut _12: *mut u8;
    let mut _13: T4_Instant;
    let mut _14: T4_Instant;
    let mut _15: T106_Option;
    let mut _19: u32;
    {
        let mut storage = core::mem::MaybeUninit::<T4_Instant>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        _3.cast::<T4_Instant>().write(_2);
        'b0: {
            'b1: {
                {
                    let mut storage = core::mem::MaybeUninit::<T4_Instant>::uninit();
                    _5 = (&raw mut storage).cast::<u8>();
                    _19 = <T10_Option as rt::Enum>::variant(_0.wrapping_add(576), true);
                    match _19 as u32 {
                        1 => {
                        }
                        _ => {
                            break 'b1;
                        }
                    }
                    _6 = _0.wrapping_add(584).cast::<T4_Instant>().read();
                    _5.cast::<T4_Instant>().write(_6);
                    {
                        let mut storage = core::mem::MaybeUninit::<T106_Option>::uninit();
                        _7 = (&raw mut storage).cast::<u8>();
                        {
                            let mut storage = core::mem::MaybeUninit::<T4_Instant>::uninit();
                            _10 = (&raw mut storage).cast::<u8>();
                            _8 = _3;
                            _12 = _5;
                            _11 = f313_checked_add(_12, _1);
                            _13 = _5.cast::<T4_Instant>().read();
                            _14 = f164_unwrap_or(_11, _13);
                            _10.cast::<T4_Instant>().write(_14);
                            _9 = _10;
                            _15 = f451_partial_cmp(_8, _9);
                            _7.cast::<T106_Option>().write(_15);
                            'b2: {
                                'b3: {
                                    _19 = <T106_Option as rt::Enum>::variant(_7, true);
                                    match _19 as u32 {
                                        1 => {
                                        }
                                        _ => {
                                            break 'b3;
                                        }
                                    }
                                    _19 = <T107_Ordering as rt::Enum>::variant(_7, true);
                                    match _19 as u32 {
                                        2 => {
                                        }
                                        _ => {
                                            break 'b3;
                                        }
                                    }
                                    _4 = true;
                                    break 'b2;
                                }
                                'b4: {
                                    _4 = false;
                                    break 'b2;
                                }
                            }
                        }
                    }
                }
                break 'b0;
            }
            _4 = true;
        }
        return _4;
    }
    rt::unreachable()
}

/// `kongest::bbr3::impl-Bbr3::is_reno_coexistence_probe_time`
pub unsafe fn f659_is_reno_coexistence_probe_time(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _2: u64;
    let mut _3: u64;
    let mut _4: u64;
    let mut _5: u64;
    let mut _6: u64;
    let mut _7: u64;
    _4 = f574_target_inflight(_0);
    _5 = _0.wrapping_add(rt::pick(1096, 1120)).cast::<u64>().read();
    _2 = f742_div_ceil(_4, _5);
    _6 = _0.wrapping_add(rt::pick(1512, 1536)).cast::<u64>().read();
    _3 = f165_min(_2, _6);
    _7 = _0.wrapping_add(rt::pick(1464, 1488)).cast::<u64>().read();
    _1 = _7 >= _3;
    return _1;
}

/// `kongest::bbr3::impl-Bbr3::raise_inflight_long_term_slope`
pub unsafe fn f660_raise_inflight_long_term_slope(mut _0: *mut u8) -> () {
    let mut _1: u64;
    let mut _2: T11_Option;
    let mut _3: u32;
    let mut _4: u32;
    let mut _5: u32;
    let mut _6: u32;
    let mut _7: u64;
    let mut _8: u64;
    let mut _9: u64;
    let mut _10: u64;
    _3 = _0.wrapping_add(rt::pick(1560, 1584)).cast::<u32>().read();
    _2 = f743_checked_shl(1u64, _3);
    _1 = f653_unwrap_or(_2, 18446744073709551615u64);
    _6 = _0.wrapping_add(rt::pick(1560, 1584)).cast::<u32>().read();
    _5 = rt::Int::add(_6, 1u32);
    _4 = f71_min(_5, 30u32);
    _0.wrapping_add(rt::pick(1560, 1584)).cast::<u32>().write(_4);
    _9 = _0.wrapping_add(rt::pick(1128, 1152)).cast::<u64>().read();
    _8 = rt::Int::div(_9, _1);
    _10 = _0.wrapping_add(rt::pick(1096, 1120)).cast::<u64>().read();
    _7 = f262_max(_8, _10);
    _0.wrapping_add(rt::pick(1480, 1504)).cast::<u64>().write(_7);
    return ();
}

/// `core::option::impl-Option-T-3::is_none_or<kio::clock::Instant, kongest::bbr3::impl-Bbr3::maybe_fill_probe_bw_up::closure-1<non_null, non_null>, impl kongest::bbr3::impl-Bbr3::maybe_fill_probe_bw_up::closure-1::FnOnce, impl core::ops::impl-Drop-for-T<kongest::bbr3::impl-Bbr3::maybe_fill_probe_bw_up::closure-1<non_null, non_null>>>`
#[inline]
pub unsafe fn f661_is_none_or(mut _0: T10_Option, mut _1: T157_closure_1) -> bool {
    let mut _2: *mut u8;
    let mut _3: bool;
    let mut _4: T4_Instant;
    let mut _5: T157_closure_1;
    let mut _6: T109_generated_f8fa5e1c5000811a;
    let mut _7: bool;
    let mut _8: *mut u8;
    let mut _11: u32;
    let mut _12: ();
    {
        let mut storage = core::mem::MaybeUninit::<T157_closure_1>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _7 = false;
        _2.cast::<T157_closure_1>().write(_1);
        _7 = true;
        _11 = rt::Enum::variant_of(&_0);
        match _11 as u32 {
            1 => {
                _4 = rt::field::<_, T4_Instant>(&_0, 1, 8);
                _5 = _2.cast::<T157_closure_1>().read();
                _7 = false;
                _6 = T109_generated_f8fa5e1c5000811a { f0: _4 };
                _3 = f744_call_once(_5, _6);
            }
            0 => {
                _3 = true;
            }
            _ => {
                rt::unreachable();
            }
        }
        if _7 {
            _8 = _2;
            _12 = f745_drop(_8);
        }
        _7 = false;
        return _3;
    }
    rt::unreachable()
}

/// `kongest::bbr3::impl-Bbr3::update_min_rtt::closure-1::FnOnce::call_once`
pub unsafe fn f662_call_once(mut _0: T138_closure_1, mut _1: T109_generated_f8fa5e1c5000811a) -> bool {
    let mut _2: *mut u8;
    let mut _3: bool;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: T10_Option;
    let mut _9: *mut u8;
    let mut _10: T4_Instant;
    let mut _11: T1_Duration;
    let mut _12: T4_Instant;
    let mut _13: T4_Instant;
    let mut _14: T106_Option;
    let mut _15: *mut u8;
    let mut _18: u32;
    {
        let mut storage = core::mem::MaybeUninit::<T4_Instant>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T106_Option>::uninit();
            _4 = (&raw mut storage).cast::<u8>();
            {
                let mut storage = core::mem::MaybeUninit::<T4_Instant>::uninit();
                _7 = (&raw mut storage).cast::<u8>();
                _10 = _1.f0;
                _2.cast::<T4_Instant>().write(_10);
                _15 = _0.f0;
                _5 = _15;
                _9 = _2;
                _15 = _0.f1;
                _11 = _15.cast::<T1_Duration>().read();
                _8 = f313_checked_add(_9, _11);
                _12 = _2.cast::<T4_Instant>().read();
                _13 = f164_unwrap_or(_8, _12);
                _7.cast::<T4_Instant>().write(_13);
                _6 = _7;
                _14 = f451_partial_cmp(_5, _6);
                _4.cast::<T106_Option>().write(_14);
                'b0: {
                    'b1: {
                        _18 = <T106_Option as rt::Enum>::variant(_4, true);
                        match _18 as u32 {
                            1 => {
                            }
                            _ => {
                                break 'b1;
                            }
                        }
                        _18 = <T107_Ordering as rt::Enum>::variant(_4, true);
                        match _18 as u32 {
                            2 => {
                            }
                            _ => {
                                break 'b1;
                            }
                        }
                        _3 = true;
                        break 'b0;
                    }
                    'b2: {
                        _3 = false;
                        break 'b0;
                    }
                }
                return _3;
            }
        }
    }
    rt::unreachable()
}

/// `core::ops::impl-Drop-for-T::drop<kongest::bbr3::impl-Bbr3::update_min_rtt::closure-1<non_null, non_null>>`
#[inline]
pub unsafe fn f663_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `core::cmp::min<core::time::Duration, impl core::time::Duration::impl-Ord, impl core::ops::impl-Drop-for-T<core::time::Duration>>`
pub unsafe fn f664_min(mut _0: T1_Duration, mut _1: T1_Duration) -> T1_Duration {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: T1_Duration;
    let mut _5: bool;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: T106_Option;
    let mut _10: bool;
    let mut _11: bool;
    let mut _12: *mut u8;
    let mut _15: u32;
    let mut _16: ();
    {
        let mut storage = core::mem::MaybeUninit::<T1_Duration>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T1_Duration>::uninit();
            _3 = (&raw mut storage).cast::<u8>();
            _10 = false;
            _11 = false;
            _2.cast::<T1_Duration>().write(_0);
            _11 = true;
            _3.cast::<T1_Duration>().write(_1);
            _10 = true;
            {
                let mut storage = core::mem::MaybeUninit::<T106_Option>::uninit();
                _6 = (&raw mut storage).cast::<u8>();
                _7 = _3;
                _8 = _2;
                _9 = f544_partial_cmp(_7, _8);
                _6.cast::<T106_Option>().write(_9);
                'b0: {
                    'b1: {
                        _15 = <T106_Option as rt::Enum>::variant(_6, true);
                        match _15 as u32 {
                            1 => {
                            }
                            _ => {
                                break 'b1;
                            }
                        }
                        _15 = <T107_Ordering as rt::Enum>::variant(_6, true);
                        match _15 as u32 {
                            0 => {
                            }
                            _ => {
                                break 'b1;
                            }
                        }
                        _5 = true;
                        break 'b0;
                    }
                    'b2: {
                        _5 = false;
                        break 'b0;
                    }
                }
            }
            if _5 {
                _4 = _3.cast::<T1_Duration>().read();
                _10 = false;
            } else {
                _4 = _2.cast::<T1_Duration>().read();
                _11 = false;
            }
            if _10 {
                _12 = _3;
                _16 = f559_drop(_12);
            }
            _10 = false;
            if _11 {
                _12 = _2;
                _16 = f559_drop(_12);
            }
            _11 = false;
            return _4;
        }
    }
    rt::unreachable()
}

/// `kongest::bbr3::impl-Bbr3::check_probe_rtt::closure-1::FnOnce::call_once`
pub unsafe fn f665_call_once(mut _0: T139_closure_1, mut _1: T158_generated_f8fa5e1c5000811a) -> bool {
    let mut _2: T39_Sample;
    let mut _3: bool;
    let mut _4: bool;
    _2 = _1.f0;
    _4 = _2.f1;
    _3 = !_4;
    return _3;
}

/// `core::ops::impl-Drop-for-T::drop<kongest::bbr3::impl-Bbr3::check_probe_rtt::closure-1>`
#[inline]
pub unsafe fn f666_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `kongest::bbr3::impl-Bbr3::save_cwnd::promoted-0`
pub static S33_promoted_0: rt::Static<T29_BbrState> = rt::Static::new(unsafe { T29_BbrState::v3() });

/// `core::option::impl-Option-T::is_none<kio::clock::Instant>`
#[inline]
pub unsafe fn f667_is_none(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _5: u32;
    _5 = <T10_Option as rt::Enum>::variant(_0, true);
    match _5 as u32 {
        1 => {
            _1 = false;
        }
        0 => {
            _1 = true;
        }
        _ => {
            rt::unreachable();
        }
    }
    return _1;
}

/// `core::option::impl-Option-T::is_some<kio::clock::Instant>`
#[inline]
pub unsafe fn f668_is_some(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _5: u32;
    _5 = <T10_Option as rt::Enum>::variant(_0, true);
    match _5 as u32 {
        1 => {
            _1 = true;
        }
        0 => {
            _1 = false;
        }
        _ => {
            rt::unreachable();
        }
    }
    return _1;
}

/// `kongest::bbr3::delay::impl-Detector::active`
pub unsafe fn f669_active(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _2: *mut u8;
    _2 = _0;
    _1 = f746_is_some(_2);
    return _1;
}

/// `kongest::bbr3::delay::impl-Detector::take_signal`
pub unsafe fn f670_take_signal(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _2: *mut u8;
    _2 = _0.wrapping_add(rt::pick(253, 277));
    _1 = f656_take(_2);
    return _1;
}

/// `rand_pcg::impl-Pcg32::random_half`
pub unsafe fn f671_random_half(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _2: u64;
    let mut _3: *mut u8;
    let mut _4: u64;
    _3 = _0;
    _2 = f747_next_u64(_3);
    _4 = rt::Int::shl(1u64, 63i32 as u64);
    _1 = _2 < _4;
    return _1;
}

/// `rand_pcg::impl-Pcg32::random_to`
pub unsafe fn f672_random_to(mut _0: *mut u8, mut _1: u64) -> u64 {
    let mut _2: u64;
    let mut _3: u64;
    let mut _4: u128;
    let mut _5: u64;
    let mut _6: u64;
    let mut _7: bool;
    let mut _8: u64;
    let mut _9: *mut u8;
    let mut _10: u128;
    let mut _11: u64;
    let mut _12: *mut u8;
    let mut _13: u128;
    let mut _14: T113_generated_5515cc7a453fbe40;
    let mut _15: u64;
    let mut _16: u128;
    let mut _17: u64;
    let mut _18: u128;
    let mut _19: u128;
    let mut _20: bool;
    let mut _21: u64;
    let mut _22: u128;
    let mut _23: u128;
    let mut _24: u128;
    let mut _25: u64;
    let mut _26: *mut u8;
    let mut _27: u128;
    let mut _28: bool;
    let mut _29: u128;
    let mut _30: u128;
    let mut _31: u128;
    let mut _32: u64;
    _7 = _1 == 18446744073709551615u64;
    if _7 {
        _9 = _0;
        _8 = f747_next_u64(_9);
        return _8;
    }
    _3 = rt::Int::add(_1, 1u64);
    _12 = _0;
    _11 = f747_next_u64(_12);
    _10 = _11 as u128;
    _13 = _3 as u128;
    _4 = rt::Int::mul(_10, _13);
    _16 = rt::Int::shr(_4, 64i32 as u64);
    _15 = rt::exact!(_16, u128, u64);
    _19 = rt::Int::shl(1u128, 64i32 as u64);
    _18 = rt::Int::rem(_4, _19);
    _17 = rt::exact!(_18, u128, u64);
    _14 = T113_generated_5515cc7a453fbe40 { f0: _15, f1: _17 };
    _5 = _14.f0;
    _6 = _14.f1;
    _21 = f748_wrapping_neg(_3);
    _20 = _6 > _21;
    if _20 {
        _26 = _0;
        _25 = f747_next_u64(_26);
        _24 = _25 as u128;
        _27 = _3 as u128;
        _23 = rt::Int::mul(_24, _27);
        _22 = rt::Int::shr(_23, 64i32 as u64);
        _30 = _6 as u128;
        _29 = rt::Int::add(_30, _22);
        _31 = 18446744073709551615u64 as u128;
        _28 = _29 > _31;
        if _28 {
            _32 = rt::Int::add(_5, 1u64);
            return _32;
        }
    }
    _2 = _5;
    return _2;
}

/// `core::option::impl-Option-T::unwrap::string-0`
pub static S34_string_0: rt::Static<[u8; 43]> = rt::Static::new(unsafe { *b"called `Option::unwrap()` on a `None` value" });

/// `core::time::floats::impl-Duration::seconds_f64`
#[inline]
pub unsafe fn f673_seconds_f64(mut _0: T1_Duration) -> f64 {
    let mut _1: *mut u8;
    let mut _2: f64;
    let mut _3: f64;
    let mut _4: u32;
    let mut _5: *mut u8;
    let mut _6: f64;
    let mut _7: f64;
    let mut _8: u64;
    {
        let mut storage = core::mem::MaybeUninit::<T1_Duration>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<T1_Duration>().write(_0);
        _5 = _1;
        _4 = f579_subsec_nanos(_5);
        _3 = _4 as f64;
        _8 = _1.cast::<u64>().read();
        _6 = _8 as f64;
        _7 = _3 / f64::from_bits(0x41cdcd6500000000);
        _2 = _6 + _7;
        return _2;
    }
    rt::unreachable()
}

/// `core::time::impl-Duration::checked_sub`
pub unsafe fn f674_checked_sub(mut _0: T1_Duration, mut _1: T1_Duration) -> T37_Option {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: T37_Option;
    let mut _5: u64;
    let mut _6: u32;
    let mut _7: u32;
    let mut _8: bool;
    let mut _9: u64;
    let mut _10: u64;
    let mut _11: T37_Option;
    let mut _12: T170_generated_2ddfb47c19085556;
    let mut _13: u64;
    let mut _14: u64;
    let mut _15: u32;
    let mut _16: *mut u8;
    let mut _17: u32;
    let mut _18: *mut u8;
    let mut _19: u64;
    let mut _20: bool;
    let mut _21: T1_Duration;
    let mut _22: u32;
    let mut _23: bool;
    let mut _24: T1_Duration;
    let mut _25: u64;
    let mut _26: u32;
    let mut _27: u32;
    {
        let mut storage = core::mem::MaybeUninit::<T1_Duration>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T1_Duration>::uninit();
            _3 = (&raw mut storage).cast::<u8>();
            _2.cast::<T1_Duration>().write(_0);
            _3.cast::<T1_Duration>().write(_1);
            _9 = _2.cast::<u64>().read();
            _10 = _3.cast::<u64>().read();
            _8 = _9 < _10;
            if _8 {
                _11 = T37_Option::v0();
                return _11;
            }
            _14 = _2.cast::<u64>().read();
            _19 = _3.cast::<u64>().read();
            _13 = rt::Int::sub(_14, _19);
            _16 = _2;
            _15 = f579_subsec_nanos(_16);
            _18 = _3;
            _17 = f579_subsec_nanos(_18);
            _12 = T170_generated_2ddfb47c19085556 { f0: _13, f1: _15, f2: _17 };
            _5 = _12.f0;
            _6 = _12.f1;
            _7 = _12.f2;
            _20 = _6 >= _7;
            if _20 {
                _22 = rt::Int::sub(_6, _7);
                _21 = T1_Duration { f0: _5, f1: _22 };
                _4 = T37_Option::v1(_21);
            } else {
                _23 = _5 > 0u64;
                if _23 {
                    _25 = rt::Int::sub(_5, 1u64);
                    _27 = rt::Int::add(_6, 1000000000u32);
                    _26 = rt::Int::sub(_27, _7);
                    _24 = T1_Duration { f0: _25, f1: _26 };
                    _4 = T37_Option::v1(_24);
                } else {
                    _4 = T37_Option::v0();
                }
            }
            return _4;
        }
    }
    rt::unreachable()
}

/// `kongest::bbr3::STEP_DOWN_MIN_QUEUE::constant-value`
pub static S35_constant_value: rt::Static<T1_Duration> = rt::Static::new(unsafe { T1_Duration { f0: 0u64, f1: 20000000u32 } });

/// `kongest::bbr3::impl-Bbr3::enter_recovery::closure-1::FnOnce::call_once`
pub unsafe fn f675_call_once(mut _0: T141_closure_1, mut _1: T109_generated_f8fa5e1c5000811a) -> bool {
    let mut _2: *mut u8;
    let mut _3: bool;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: T4_Instant;
    let mut _8: T106_Option;
    let mut _9: *mut u8;
    let mut _12: u32;
    {
        let mut storage = core::mem::MaybeUninit::<T4_Instant>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T106_Option>::uninit();
            _4 = (&raw mut storage).cast::<u8>();
            _7 = _1.f0;
            _2.cast::<T4_Instant>().write(_7);
            _9 = _0.f0;
            _5 = _9;
            _6 = _2;
            _8 = f451_partial_cmp(_5, _6);
            _4.cast::<T106_Option>().write(_8);
            'b0: {
                _12 = <T106_Option as rt::Enum>::variant(_4, true);
                match _12 as u32 {
                    1 => {
                        _12 = <T107_Ordering as rt::Enum>::variant(_4, true);
                        match _12 as u32 {
                            0 => {
                                'b1: {
                                    _3 = true;
                                    break 'b0;
                                }
                            }
                            1 => {
                                'b2: {
                                    _3 = true;
                                    break 'b0;
                                }
                            }
                            _ => {
                            }
                        }
                    }
                    _ => {
                    }
                }
                'b3: {
                    _3 = false;
                    break 'b0;
                }
            }
            return _3;
        }
    }
    rt::unreachable()
}

/// `core::ops::impl-Drop-for-T::drop<kongest::bbr3::impl-Bbr3::enter_recovery::closure-1<non_null>>`
#[inline]
pub unsafe fn f676_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `kongest::bbr3::impl-Bbr3::update_offload_budget`
pub unsafe fn f677_update_offload_budget(mut _0: *mut u8) -> () {
    let mut _1: u64;
    let mut _2: *mut u8;
    let mut _3: u64;
    let mut _4: T32_Bandwidth;
    _2 = _0;
    _3 = _0.wrapping_add(rt::pick(1144, 1168)).cast::<u64>().read();
    _4 = _0.wrapping_add(rt::pick(1264, 1288)).cast::<T32_Bandwidth>().read();
    _1 = f447_offload_budget_at(_2, _3, _4);
    _0.wrapping_add(rt::pick(1312, 1336)).cast::<u64>().write(_1);
    return ();
}

/// `kongest::bbr3::impl-Bbr3::quantization_budget::promoted-0`
pub static S36_promoted_0: rt::Static<T29_BbrState> = rt::Static::new(unsafe { T29_BbrState::v2(T30_ProbeBwSubstate::v3()) });

/// `core::mem::drop<core::time::Duration, impl core::ops::impl-Drop-for-T<core::time::Duration>>`
#[inline]
pub unsafe fn f678_drop(mut _0: T1_Duration) -> () {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _6: ();
    {
        let mut storage = core::mem::MaybeUninit::<T1_Duration>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<T1_Duration>().write(_0);
        _2 = _1;
        _6 = f559_drop(_2);
        return ();
    }
    rt::unreachable()
}

/// `core::option::Option::impl-Drop::drop<core::time::Duration, impl core::ops::impl-Drop-for-T<core::time::Duration>>`
#[inline]
pub unsafe fn f679_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _4: u32;
    let mut _5: ();
    _4 = <T37_Option as rt::Enum>::variant(_0, true);
    match _4 as u32 {
        0 => {
            return ();
        }
        1 => {
            _1 = _0.wrapping_add(8);
            _5 = f559_drop(_1);
            return ();
        }
        _ => {
            rt::unreachable();
        }
    }
    rt::unreachable()
}

/// `core::num::unsigned::arithmetic::impl-u64::checked_sub`
#[inline]
pub unsafe fn f680_checked_sub(mut _0: u64, mut _1: u64) -> T11_Option {
    let mut _2: T11_Option;
    let mut _3: bool;
    let mut _4: u64;
    _3 = _0 < _1;
    if _3 {
        _2 = T11_Option::v0();
    } else {
        _4 = rt::Int::sub(_0, _1);
        _2 = T11_Option::v1(_4);
    }
    return _2;
}

/// `core::mem::drop<kongest::pacer::Speed, impl core::ops::impl-Drop-for-T<kongest::pacer::Speed>>`
#[inline]
pub unsafe fn f681_drop(mut _0: T26_Speed) -> () {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _6: ();
    {
        let mut storage = core::mem::MaybeUninit::<T26_Speed>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<T26_Speed>().write(_0);
        _2 = _1;
        _6 = f749_drop(_2);
        return ();
    }
    rt::unreachable()
}

/// `core::option::Option::impl-Drop::drop<kongest::pacer::Speed, impl core::ops::impl-Drop-for-T<kongest::pacer::Speed>>`
#[inline]
pub unsafe fn f682_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _4: u32;
    let mut _5: ();
    _4 = <T25_Option as rt::Enum>::variant(_0, true);
    match _4 as u32 {
        0 => {
            return ();
        }
        1 => {
            _1 = _0.wrapping_add(16);
            _5 = f749_drop(_1);
            return ();
        }
        _ => {
            rt::unreachable();
        }
    }
    rt::unreachable()
}

/// `kongest::pacer::bucket::refill`
pub unsafe fn f683_refill(mut _0: u64, mut _1: u64, mut _2: u64, mut _3: u64) -> T113_generated_5515cc7a453fbe40 {
    let mut _4: T113_generated_5515cc7a453fbe40;
    let mut _5: u64;
    let mut _6: u64;
    let mut _7: u64;
    let mut _8: u64;
    let mut _9: u64;
    _5 = f436_min(_3, _2);
    _8 = rt::Int::sub(_3, _5);
    _7 = f168_saturating_add(_1, _8);
    _6 = f436_min(_7, _0);
    _9 = rt::Int::sub(_2, _5);
    _4 = T113_generated_5515cc7a453fbe40 { f0: _6, f1: _9 };
    return _4;
}

/// `kongest::pacer::Speed::impl-PartialEq::eq`
#[inline]
pub unsafe fn f684_eq(mut _0: *mut u8, mut _1: *mut u8) -> bool {
    let mut _3: bool;
    let mut _4: bool;
    let mut _5: u128;
    let mut _6: u128;
    let mut _7: u128;
    let mut _8: u128;
    _5 = _0.cast::<u128>().read();
    _6 = _1.cast::<u128>().read();
    _3 = _5 == _6;
    if _3 {
    } else {
        return false;
    }
    _7 = _0.wrapping_add(16).cast::<u128>().read();
    _8 = _1.wrapping_add(16).cast::<u128>().read();
    _4 = _7 == _8;
    if _4 {
    } else {
        return false;
    }
    return true;
}

/// `kio::clock::impl-Instant::MAX`
#[inline]
pub unsafe fn f685_MAX() -> T4_Instant {
    let mut _0: T4_Instant;
    _0 = T4_Instant { f0: 18446744073709551615u64 };
    return _0;
}

/// `core::num::elementary::nearest::roots::cbrt`
#[inline]
pub unsafe fn f686_cbrt(mut _0: f64) -> f64 {
    let mut _1: f64;
    let mut _2: u64;
    let mut _3: f64;
    let mut _4: u64;
    let mut _5: f64;
    let mut _6: T171_generated_5515cc7a453fbe40;
    let mut _7: u64;
    let mut _8: f64;
    let mut _9: u64;
    let mut _10: bool;
    let mut _11: bool;
    let mut _12: f64;
    let mut _13: u64;
    let mut _14: T172_Root;
    let mut _15: u64;
    let mut _16: u64;
    let mut _17: bool;
    _7 = f750_to_bits(_0);
    _8 = f751_cbrt(_0);
    _6 = T171_generated_5515cc7a453fbe40 { f0: _7, f1: _8 };
    _2 = _6.f0;
    _3 = _6.f1;
    _9 = rt::Int::rem(_2, 9223372036854775808u64);
    _4 = rt::Int::mul(_9, 2u64);
    'b0: {
        'b1: {
            'b2: {
                'b3: {
                    _10 = _4 == 0u64;
                    if _10 {
                    } else {
                        break 'b3;
                    }
                    break 'b2;
                }
                _11 = _4 >= 18437736874454810624u64;
                if _11 {
                } else {
                    break 'b1;
                }
            }
            _12 = _3;
            return _12;
        }
    }
    _14 = T172_Root::v0(_4);
    _16 = f750_to_bits(_3);
    _15 = rt::Int::rem(_16, 9223372036854775808u64);
    _13 = f752_search(_14, _15);
    _5 = f343_from_bits(_13);
    _17 = _2 >= 9223372036854775808u64;
    if _17 {
        _1 = -_5;
    } else {
        _1 = _5;
    }
    return _1;
}

/// `global::extern-deallocate`
#[inline(always)]
pub unsafe fn f687_extern_deallocate(a: *mut u8, b: usize, c: usize) {
    rt::deallocate(a, b, c)
}

/// `std::collections::vec_deque::impl-VecDeque-T-2::clear<kongest::bbr3::delay::Point, impl core::ops::impl-Drop-for-T<kongest::bbr3::delay::Point>>`
pub unsafe fn f688_clear(mut _0: *mut u8) -> () {
    let mut _1: T173_MutSlice;
    let mut _2: *mut u8;
    let mut _4: T173_MutSlice;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: ();
    let mut _8: *mut u8;
    let mut _10: usize;
    _2 = _0;
    _1 = f753_as_mut_slice(_2);
    _5 = _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _6 = _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
    _10 = _1.f1;
    _8 = _1.f0;
    _4 = T173_MutSlice { f0: _8, f1: _10 };
    _7 = f754_drop_range(_4, _5, 0usize, _6);
    _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(0usize);
    _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().write(0usize);
    return ();
}

/// `alloc::vec::block::impl-Drop-for-Slots-T::drop<kongest::bbr3::delay::Point>`
pub unsafe fn f689_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _3: ();
    let mut _4: *mut u8;
    let mut _5: usize;
    _1 = _0;
    _4 = rt::non_null(_1.cast::<*mut u8>().read());
    _2 = _4;
    _5 = _1.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
    _3 = f755_deallocate_if_any(_2, _5);
    return ();
}

/// `core::slice::loading::store_u64`
#[inline(always)]
pub unsafe fn f690_store_u64(mut _0: *mut u8, mut _1: u64) -> u16 {
    let mut _2: u16;
    let mut _3: *mut u8;
    let mut _4: ();
    let mut _5: [u8; 2];
    _3 = _0;
    _3.cast::<u64>().write_unaligned(_1);
    _4 = ();
    _5 = [1u8, 0u8];
    _2 = rt::transmute::<[u8; 2], u16>(_5);
    return _2;
}

/// `core::num::bits::impl-u64::scatter`
#[inline(never)]
#[cold]
pub unsafe fn f691_scatter(mut _0: u64) -> [u8; 8] {
    let mut _1: [u8; 8];
    let mut _2: u8;
    let mut _3: u8;
    let mut _4: u64;
    let mut _5: u8;
    let mut _6: u64;
    let mut _7: u8;
    let mut _8: u64;
    let mut _9: u8;
    let mut _10: u64;
    let mut _11: u8;
    let mut _12: u64;
    let mut _13: u8;
    let mut _14: u64;
    let mut _15: u8;
    let mut _16: u64;
    _2 = _0 as u8;
    _4 = rt::Int::shr(_0, 8i32 as u64);
    _3 = _4 as u8;
    _6 = rt::Int::shr(_0, 16i32 as u64);
    _5 = _6 as u8;
    _8 = rt::Int::shr(_0, 24i32 as u64);
    _7 = _8 as u8;
    _10 = rt::Int::shr(_0, 32i32 as u64);
    _9 = _10 as u8;
    _12 = rt::Int::shr(_0, 40i32 as u64);
    _11 = _12 as u8;
    _14 = rt::Int::shr(_0, 48i32 as u64);
    _13 = _14 as u8;
    _16 = rt::Int::shr(_0, 56i32 as u64);
    _15 = _16 as u8;
    _1 = [_2, _3, _5, _7, _9, _11, _13, _15];
    return _1;
}

/// `alloc::alloc::resize`
#[inline]
pub unsafe fn f692_resize(mut _0: *mut u8, mut _1: usize, mut _2: usize, mut _3: usize) -> T130_Result {
    let mut _4: T130_Result;
    let mut _5: bool;
    let mut _6: T130_Result;
    _5 = _1 == 0usize;
    if _5 {
        _6 = f597_take(_2, _3);
        return _6;
    }
    _4 = f756_extern_reallocate(_0, _1, _2, _3);
    return _4;
}

/// `global::extern-allocate`
#[inline(always)]
pub unsafe fn f693_extern_allocate(a: usize, b: usize, ) -> T130_Result {
    let block = rt::allocate(a, b, false);
    if block.is_null() { T130_Result::v1(rt::zeroed()) } else { T130_Result::v0(block) }
}

/// `core::array::steps::step_through<(), kongest::float::Bandwidth, 2, core::array::Counting<core::array::traits::defaults::closure-1<kongest::float::Bandwidth, 2, impl kongest::float::impl-Default-for-Bandwidth>, 2>, impl core::array::impl-Step-T-for-Counting-a-F-N<kongest::float::Bandwidth, core::array::traits::defaults::closure-1<kongest::float::Bandwidth, 2, impl kongest::float::impl-Default-for-Bandwidth>, 2, impl core::array::traits::defaults::closure-1::FnMut<kongest::float::Bandwidth, 2, impl kongest::float::impl-Default-for-Bandwidth>>>`
#[inline]
pub unsafe fn f694_step_through(mut _0: [(); 2], mut _1: T160_Counting) -> [T32_Bandwidth; 2] {
    let mut _2: [T32_Bandwidth; 2];
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: usize;
    let mut _12: rt::Blob<{ 1 }, { 0 }, false>;
    let mut _13: rt::Blob<{ 8 }, { 2 }, false>;
    let mut _14: *mut u8;
    let mut _15: *mut u8;
    let mut _16: ();
    let mut _17: bool;
    let mut _18: T32_Bandwidth;
    let mut _19: T160_Counting;
    let mut _20: T174_generated_5515cc7a453fbe40;
    let mut _21: T160_Counting;
    let mut _22: ();
    let mut _23: ();
    let mut _24: T160_Counting;
    let mut _25: *mut u8;
    let mut _26: *mut u8;
    let mut _27: usize;
    let mut _28: usize;
    let mut _29: *mut u8;
    let mut _30: *mut u8;
    let mut _31: usize;
    let mut _32: usize;
    let mut _33: *mut u8;
    let mut _34: ();
    {
        let mut storage = core::mem::MaybeUninit::<rt::Blob<{ 1 }, { 0 }, false>>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<rt::Blob<{ 8 }, { 2 }, false>>::uninit();
            _4 = (&raw mut storage).cast::<u8>();
            _12 = rt::uninit::<rt::Blob<{ 1 }, { 0 }, false>>();
            _3.cast::<rt::Blob<{ 1 }, { 0 }, false>>().write(_12);
            _13 = rt::uninit::<rt::Blob<{ 8 }, { 2 }, false>>();
            _4.cast::<rt::Blob<{ 8 }, { 2 }, false>>().write(_13);
            _14 = _3;
            _5 = _14;
            _15 = _4;
            _6 = _15;
            _5.cast::<[(); 2]>().write(_0);
            _16 = ();
            _7 = size_of::<()>();
            _8 = size_of::<T32_Bandwidth>();
            _9 = _5;
            _10 = _6;
            _11 = 2usize;
            'b0: {
                'l1: loop {
                    _17 = _11 != 0usize;
                    if _17 {
                        _21 = _1;
                        _22 = _9.cast::<()>().read();
                        _20 = f757_step(_21, _22);
                        _18 = _20.f0;
                        _19 = _20.f1;
                        _10.cast::<T32_Bandwidth>().write(_18);
                        _23 = ();
                        _24 = _19;
                        _1 = _24;
                        _26 = _9;
                        _28 = _9.addr();
                        _27 = rt::Int::add(_28, _7);
                        _25 = _26.with_addr(_27);
                        _9 = _25;
                        _30 = _10;
                        _33 = _10;
                        _32 = _33.addr();
                        _31 = rt::Int::add(_32, _8);
                        _29 = _30.with_addr(_31);
                        _10 = _29;
                        _11 = rt::Int::sub(_11, 1usize);
                    } else {
                        break 'b0;
                    }
                }
            }
            _34 = ();
            _2 = _6.cast::<[T32_Bandwidth; 2]>().read();
        }
    }
    return _2;
}

/// `core::ops::impl-Drop-for-T::drop<core::array::traits::defaults::closure-1<kongest::float::Bandwidth, 2, impl kongest::float::impl-Default-for-Bandwidth>>`
#[inline]
pub unsafe fn f695_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `alloc::alloc::checked_size<kongest::bbr3::delay::Point>`
pub unsafe fn f696_checked_size(mut _0: usize) -> usize {
    let mut _1: usize;
    let mut _2: bool;
    let mut _3: usize;
    let mut _4: T89_generated_7f443bcd057b90f4;
    let mut _5: usize;
    _3 = f758_max_count();
    _2 = _0 > _3;
    if _2 {
        _4 = f482_out_of_memory();
        rt::unreachable();
    }
    _5 = size_of::<T154_Point>();
    _1 = rt::Int::mul(_0, _5);
    return _1;
}

/// `alloc::vec::block::impl-Slots-T::as_slice<kongest::bbr3::delay::Point>`
#[inline]
pub unsafe fn f697_as_slice(mut _0: *mut u8) -> T161_RefSlice {
    let mut _1: T161_RefSlice;
    let mut _2: T161_RefSlice;
    let mut _3: T161_RefSlice;
    let mut _4: T161_RefSlice;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: usize;
    let mut _8: *mut u8;
    let mut _10: usize;
    _6 = rt::non_null(_0.cast::<*mut u8>().read());
    _5 = _6;
    _7 = _0.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
    _4 = f759_from_raw_parts(_5, _7);
    _10 = _4.f1;
    _8 = _4.f0;
    _3 = T161_RefSlice { f0: _8, f1: _10 };
    _10 = _3.f1;
    _8 = _3.f0;
    _2 = T161_RefSlice { f0: _8, f1: _10 };
    _10 = _2.f1;
    _8 = _2.f0;
    _1 = T161_RefSlice { f0: _8, f1: _10 };
    return _1;
}

/// `std::collections::vec_deque::ring::halves<kongest::bbr3::delay::Point>`
#[inline]
pub unsafe fn f698_halves(mut _0: T161_RefSlice, mut _1: usize, mut _2: usize) -> T151_generated_5515cc7a453fbe40 {
    let mut _3: T151_generated_5515cc7a453fbe40;
    let mut _4: T161_RefSlice;
    let mut _5: T161_RefSlice;
    let mut _6: usize;
    let mut _7: T150_RefSlice;
    let mut _8: T150_RefSlice;
    let mut _9: T175_generated_5515cc7a453fbe40;
    let mut _10: usize;
    let mut _11: T161_RefSlice;
    let mut _12: *mut u8;
    let mut _13: T175_generated_5515cc7a453fbe40;
    let mut _14: T161_RefSlice;
    let mut _15: *mut u8;
    let mut _16: T161_RefSlice;
    let mut _17: usize;
    let mut _18: T175_generated_5515cc7a453fbe40;
    let mut _19: T150_RefSlice;
    let mut _20: T150_RefSlice;
    let mut _21: *mut u8;
    let mut _23: usize;
    _9 = f760_split_at(_0, _1);
    _4 = _9.f0;
    _5 = _9.f1;
    _10 = f761_len(_5);
    _6 = f762_least(_2, _10);
    {
        let mut storage = core::mem::MaybeUninit::<T175_generated_5515cc7a453fbe40>::uninit();
        _12 = (&raw mut storage).cast::<u8>();
        _13 = f760_split_at(_5, _6);
        _12.cast::<T175_generated_5515cc7a453fbe40>().write(_13);
        _23 = _12.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
        _21 = rt::non_null(_12.cast::<*mut u8>().read());
        _11 = T161_RefSlice { f0: _21, f1: _23 };
        _7 = f763_values(_11);
    }
    {
        let mut storage = core::mem::MaybeUninit::<T175_generated_5515cc7a453fbe40>::uninit();
        _15 = (&raw mut storage).cast::<u8>();
        _16 = _4;
        _17 = rt::Int::sub(_2, _6);
        _18 = f760_split_at(_16, _17);
        _15.cast::<T175_generated_5515cc7a453fbe40>().write(_18);
        _23 = _15.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
        _21 = rt::non_null(_15.cast::<*mut u8>().read());
        _14 = T161_RefSlice { f0: _21, f1: _23 };
        _8 = f763_values(_14);
    }
    _23 = _7.f1;
    _21 = _7.f0;
    _19 = T150_RefSlice { f0: _21, f1: _23 };
    _23 = _8.f1;
    _21 = _8.f0;
    _20 = T150_RefSlice { f0: _21, f1: _23 };
    _3 = T151_generated_5515cc7a453fbe40 { f0: _19, f1: _20 };
    return _3;
}

/// `core::slice::slots::clones_in_bulk<kongest::bbr3::delay::Point, impl kongest::bbr3::delay::Point::impl-Clone>`
#[inline]
pub unsafe fn f699_clones_in_bulk() -> bool {
    let mut _0: bool;
    let mut _1: T173_MutSlice;
    let mut _3: T173_MutSlice;
    let mut _4: T150_RefSlice;
    let mut _5: T150_RefSlice;
    let mut _6: *mut u8;
    let mut _8: usize;
    _1 = f764_empty_mut();
    _5 = f765_empty();
    _8 = _5.f1;
    _6 = _5.f0;
    _4 = T150_RefSlice { f0: _6, f1: _8 };
    _8 = _1.f1;
    _6 = _1.f0;
    _3 = T173_MutSlice { f0: _6, f1: _8 };
    _0 = f766_clone_in_bulk(_3, _4);
    return _0;
}

/// `alloc::vec::gap::replace_with<alloc::vec::Vec<kongest::bbr3::delay::Point, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>, alloc::vec::editing::impl-Vec-T-A::extend_from_slice::closure-1<kongest::bbr3::delay::Point, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl kongest::bbr3::delay::Point::impl-Clone, core::slice::RefSlice<kongest::bbr3::delay::Point>>, impl alloc::vec::editing::impl-Vec-T-A::extend_from_slice::closure-1::FnOnce<kongest::bbr3::delay::Point, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl kongest::bbr3::delay::Point::impl-Clone>>`
#[inline]
pub unsafe fn f700_replace_with(mut _0: *mut u8, mut _1: T162_closure_1) -> () {
    let mut _2: *mut u8;
    let mut _3: T148_Vec;
    let mut _4: T162_closure_1;
    let mut _5: T148_Vec;
    let mut _6: *mut u8;
    let mut _7: ();
    _2 = _0;
    _4 = _1;
    _6 = _2;
    _5 = _6.cast::<T148_Vec>().read();
    _3 = f767_apply(_4, _5);
    _2.cast::<T148_Vec>().write(_3);
    _7 = ();
    return ();
}

/// `alloc::vec::editing::impl-Vec-T-A::append_clones<kongest::bbr3::delay::Point, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl kongest::bbr3::delay::Point::impl-Clone>`
#[inline]
pub unsafe fn f701_append_clones(mut _0: *mut u8, mut _1: T150_RefSlice) -> () {
    let mut _2: usize;
    let mut _4: *mut u8;
    let mut _5: T150_RefSlice;
    let mut _6: ();
    let mut _7: *mut u8;
    let mut _9: usize;
    _2 = f768_len(_1);
    _9 = _1.f1;
    _7 = _1.f0;
    _5 = T150_RefSlice { f0: _7, f1: _9 };
    _4 = _0;
    _6 = f769_clone_into_spare(_4, _5, _2);
    return ();
}

/// `alloc::vec::impl-Vec-T-A-2::len<kongest::bbr3::delay::Point, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f702_len(mut _0: *mut u8) -> usize {
    let mut _1: usize;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    _3 = _0;
    _2 = _3;
    _1 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    return _1;
}

/// `alloc::vec::block::impl-Slots-T::from_vec<kongest::bbr3::delay::Point>`
pub unsafe fn f703_from_vec(mut _0: T148_Vec) -> T53_Slots {
    let mut _1: *mut u8;
    let mut _2: T53_Slots;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: ();
    let mut _6: T148_Vec;
    let mut _7: usize;
    let mut _8: *mut u8;
    {
        let mut storage = core::mem::MaybeUninit::<T148_Vec>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<T148_Vec>().write(_0);
        _3 = rt::non_null(_1.cast::<*mut u8>().read());
        _4 = _1.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
        _6 = _1.cast::<T148_Vec>().read();
        _5 = ();
        _7 = size_of::<T147_Slot>();
        _8 = _3;
        _2 = T53_Slots { f0: _8, f1: _4 };
        return _2;
    }
    rt::unreachable()
}

/// `alloc::vec::buffer::allocate_in<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f704_allocate_in(mut _0: *mut u8, mut _1: usize) -> T163_Result {
    let mut _2: T163_Result;
    let mut _3: bool;
    let mut _4: usize;
    let mut _5: T163_Result;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: bool;
    let mut _10: usize;
    let mut _11: T163_Result;
    let mut _12: T131_AllocError;
    let mut _13: T130_Result;
    let mut _14: usize;
    let mut _15: usize;
    let mut _16: usize;
    let mut _17: *mut u8;
    let mut _18: *mut u8;
    let mut _19: T131_AllocError;
    let mut _23: u32;
    _3 = _1 == 0usize;
    if _3 {
        _4 = f494_dangling_address();
        _8 = core::ptr::without_provenance_mut::<u8>(0usize);
        _7 = _8.with_addr(_4);
        _6 = _7;
        _5 = T163_Result::v0(_6);
        return _5;
    }
    _10 = f770_max_count();
    _9 = _1 > _10;
    if _9 {
        _12 = T131_AllocError {  };
        _11 = T163_Result::v1(_12);
        return _11;
    }
    _15 = size_of::<T114_generated_5515cc7a453fbe40>();
    _14 = rt::Int::mul(_1, _15);
    _16 = align_of::<T114_generated_5515cc7a453fbe40>();
    _13 = f595_allocate(_0, _14, _16);
    _23 = rt::Enum::variant_of(&_13);
    match _23 as u32 {
        0 => {
            _17 = rt::field::<_, *mut u8>(&_13, 0, rt::pick(4, 8));
            _18 = _17;
            _2 = T163_Result::v0(_18);
        }
        1 => {
            _19 = rt::field::<_, T131_AllocError>(&_13, 1, rt::pick(4, 8));
            _2 = T163_Result::v1(_19);
        }
        _ => {
            rt::unreachable();
        }
    }
    return _2;
}

/// `core::slice::slots::clones_in_bulk<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, impl core::tuple::impl-Clone-for-A-B<core::time::Duration, kio::clock::Instant, impl core::time::Duration::impl-Clone, impl kio::clock::Instant::impl-Clone>>`
#[inline]
pub unsafe fn f705_clones_in_bulk() -> bool {
    let mut _0: bool;
    let mut _1: T153_MutSlice;
    let mut _3: T153_MutSlice;
    let mut _4: T117_RefSlice;
    let mut _5: T117_RefSlice;
    let mut _6: *mut u8;
    let mut _8: usize;
    _1 = f771_empty_mut();
    _5 = f772_empty();
    _8 = _5.f1;
    _6 = _5.f0;
    _4 = T117_RefSlice { f0: _6, f1: _8 };
    _8 = _1.f1;
    _6 = _1.f0;
    _3 = T153_MutSlice { f0: _6, f1: _8 };
    _0 = f773_clone_in_bulk(_3, _4);
    return _0;
}

/// `alloc::vec::gap::replace_with<alloc::vec::Vec<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>, alloc::vec::editing::impl-Vec-T-A::extend_from_slice::closure-1<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::tuple::impl-Clone-for-A-B<core::time::Duration, kio::clock::Instant, impl core::time::Duration::impl-Clone, impl kio::clock::Instant::impl-Clone>, core::slice::RefSlice<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>>, impl alloc::vec::editing::impl-Vec-T-A::extend_from_slice::closure-1::FnOnce<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::tuple::impl-Clone-for-A-B<core::time::Duration, kio::clock::Instant, impl core::time::Duration::impl-Clone, impl kio::clock::Instant::impl-Clone>>>`
#[inline]
pub unsafe fn f706_replace_with(mut _0: *mut u8, mut _1: T164_closure_1) -> () {
    let mut _2: *mut u8;
    let mut _3: T56_Vec;
    let mut _4: T164_closure_1;
    let mut _5: T56_Vec;
    let mut _6: *mut u8;
    let mut _7: ();
    _2 = _0;
    _4 = _1;
    _6 = _2;
    _5 = _6.cast::<T56_Vec>().read();
    _3 = f774_apply(_4, _5);
    _2.cast::<T56_Vec>().write(_3);
    _7 = ();
    return ();
}

/// `alloc::vec::editing::impl-Vec-T-A::append_clones<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::tuple::impl-Clone-for-A-B<core::time::Duration, kio::clock::Instant, impl core::time::Duration::impl-Clone, impl kio::clock::Instant::impl-Clone>>`
#[inline]
pub unsafe fn f707_append_clones(mut _0: *mut u8, mut _1: T117_RefSlice) -> () {
    let mut _2: usize;
    let mut _4: *mut u8;
    let mut _5: T117_RefSlice;
    let mut _6: ();
    let mut _7: *mut u8;
    let mut _9: usize;
    _2 = f616_len(_1);
    _9 = _1.f1;
    _7 = _1.f0;
    _5 = T117_RefSlice { f0: _7, f1: _9 };
    _4 = _0;
    _6 = f775_clone_into_spare(_4, _5, _2);
    return ();
}

/// `core::cmp::max<core::time::Duration, impl core::time::Duration::impl-Ord, impl core::ops::impl-Drop-for-T<core::time::Duration>>`
pub unsafe fn f708_max(mut _0: T1_Duration, mut _1: T1_Duration) -> T1_Duration {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: T1_Duration;
    let mut _5: bool;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: T106_Option;
    let mut _10: bool;
    let mut _11: bool;
    let mut _12: *mut u8;
    let mut _15: u32;
    let mut _16: ();
    {
        let mut storage = core::mem::MaybeUninit::<T1_Duration>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T1_Duration>::uninit();
            _3 = (&raw mut storage).cast::<u8>();
            _10 = false;
            _11 = false;
            _2.cast::<T1_Duration>().write(_0);
            _11 = true;
            _3.cast::<T1_Duration>().write(_1);
            _10 = true;
            {
                let mut storage = core::mem::MaybeUninit::<T106_Option>::uninit();
                _6 = (&raw mut storage).cast::<u8>();
                _7 = _3;
                _8 = _2;
                _9 = f544_partial_cmp(_7, _8);
                _6.cast::<T106_Option>().write(_9);
                'b0: {
                    'b1: {
                        _15 = <T106_Option as rt::Enum>::variant(_6, true);
                        match _15 as u32 {
                            1 => {
                            }
                            _ => {
                                break 'b1;
                            }
                        }
                        _15 = <T107_Ordering as rt::Enum>::variant(_6, true);
                        match _15 as u32 {
                            0 => {
                            }
                            _ => {
                                break 'b1;
                            }
                        }
                        _5 = true;
                        break 'b0;
                    }
                    'b2: {
                        _5 = false;
                        break 'b0;
                    }
                }
            }
            if _5 {
                _4 = _2.cast::<T1_Duration>().read();
                _11 = false;
            } else {
                _4 = _3.cast::<T1_Duration>().read();
                _10 = false;
            }
            if _10 {
                _12 = _3;
                _16 = f559_drop(_12);
            }
            _10 = false;
            if _11 {
                _12 = _2;
                _16 = f559_drop(_12);
            }
            _11 = false;
            return _4;
        }
    }
    rt::unreachable()
}

/// `core::mem::size_of<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>`
#[inline]
pub unsafe fn f709_size_of() -> usize {
    let mut _0: usize;
    _0 = size_of::<T114_generated_5515cc7a453fbe40>();
    return _0;
}

/// `alloc::alloc::allocate<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>`
pub unsafe fn f710_allocate(mut _0: usize) -> *mut u8 {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _3: usize;
    let mut _4: usize;
    _3 = f776_checked_size(_0);
    _4 = align_of::<T114_generated_5515cc7a453fbe40>();
    _2 = f483_allocate_bytes(_3, _4);
    _1 = _2;
    return _1;
}

/// `core::slice::from_raw_parts_mut<core::slot::Slot<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>>`
#[inline]
pub unsafe fn f711_from_raw_parts_mut(mut _0: *mut u8, mut _1: usize) -> T153_MutSlice {
    let mut _2: T153_MutSlice;
    let mut _3: T153_MutSlice;
    let mut _4: usize;
    let mut _5: T153_MutSlice;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _9: usize;
    _4 = size_of::<[T165_Slot; 0]>();
    _6 = _0;
    _5 = T153_MutSlice { f0: _6, f1: _1 };
    _9 = _5.f1;
    _7 = _5.f0;
    _3 = T153_MutSlice { f0: _7, f1: _9 };
    _9 = _3.f1;
    _7 = _3.f0;
    _2 = T153_MutSlice { f0: _7, f1: _9 };
    return _2;
}

/// `core::slice::sort::stable::stable_sort<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, core::slice::sort::order::ByKey<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, kongest::bbr3::delay::impl-Detector::on_ack::closure-1, core::time::Duration>, impl core::slice::sort::order::impl-Order-T-for-ByKey-a-T-F-K<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, core::time::Duration, kongest::bbr3::delay::impl-Detector::on_ack::closure-1, impl core::time::Duration::impl-Ord, impl core::ops::impl-Drop-for-T<core::time::Duration>, impl kongest::bbr3::delay::impl-Detector::on_ack::closure-1::FnMut>>`
pub unsafe fn f712_stable_sort(mut _0: T118_MutSlice, mut _1: usize, mut _2: T153_MutSlice, mut _3: usize, mut _4: *mut u8) -> () {
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: T176_RefSlice;
    let mut _9: bool;
    let mut _11: T118_MutSlice;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _15: T118_MutSlice;
    let mut _16: *mut u8;
    let mut _17: bool;
    let mut _18: bool;
    let mut _19: bool;
    let mut _20: bool;
    let mut _21: bool;
    let mut _22: bool;
    let mut _23: usize;
    let mut _24: T118_MutSlice;
    let mut _25: T118_MutSlice;
    let mut _27: T118_MutSlice;
    let mut _29: T153_MutSlice;
    let mut _30: *mut u8;
    let mut _31: T177_generated_5515cc7a453fbe40;
    let mut _32: T118_MutSlice;
    let mut _34: T118_MutSlice;
    let mut _36: T153_MutSlice;
    let mut _37: usize;
    let mut _38: *mut u8;
    let mut _39: ();
    let mut _40: *mut u8;
    let mut _41: T118_MutSlice;
    let mut _43: T118_MutSlice;
    let mut _44: usize;
    let mut _45: usize;
    let mut _47: T153_MutSlice;
    let mut _48: usize;
    let mut _49: *mut u8;
    let mut _50: ();
    let mut _51: T177_generated_5515cc7a453fbe40;
    let mut _52: bool;
    let mut _53: bool;
    let mut _54: usize;
    let mut _55: usize;
    let mut _56: *mut u8;
    let mut _57: T118_MutSlice;
    let mut _59: T118_MutSlice;
    let mut _60: usize;
    let mut _62: T153_MutSlice;
    let mut _63: *mut u8;
    let mut _64: ();
    let mut _65: T177_generated_5515cc7a453fbe40;
    let mut _66: *mut u8;
    let mut _67: T118_MutSlice;
    let mut _69: T118_MutSlice;
    let mut _70: usize;
    let mut _72: T153_MutSlice;
    let mut _73: *mut u8;
    let mut _74: ();
    let mut _75: T177_generated_5515cc7a453fbe40;
    let mut _77: T118_MutSlice;
    let mut _78: usize;
    let mut _80: T153_MutSlice;
    let mut _81: *mut u8;
    let mut _82: ();
    let mut _83: *mut u8;
    let mut _85: usize;
    _85 = _2.f1;
    _83 = _2.f0;
    _8 = T176_RefSlice { f0: _83, f1: _85 };
    _5 = f777_len(_8);
    _9 = _1 <= 20usize;
    if _9 {
        _12 = _4;
        _85 = _0.f1;
        _83 = _0.f0;
        _11 = T118_MutSlice { f0: _83, f1: _85 };
        _13 = f778_insertion_sort(_11, _12);
        return ();
    }
    _16 = _4;
    _85 = _0.f1;
    _83 = _0.f0;
    _15 = T118_MutSlice { f0: _83, f1: _85 };
    _6 = f779_leading_run(_15, _16);
    _17 = _6 == _1;
    if _17 {
        return ();
    }
    _20 = _6 < 32usize;
    _21 = _3 > 0usize;
    _19 = _20 & _21;
    _22 = _1 <= _5;
    _18 = _19 & _22;
    if _18 {
        _30 = _4;
        _85 = _0.f1;
        _83 = _0.f0;
        _27 = T118_MutSlice { f0: _83, f1: _85 };
        _85 = _2.f1;
        _83 = _2.f0;
        _29 = T153_MutSlice { f0: _83, f1: _85 };
        _23 = f780_partition(_27, _29, _30);
        _85 = _0.f1;
        _83 = _0.f0;
        _32 = T118_MutSlice { f0: _83, f1: _85 };
        _31 = f781_split_at_mut(_32, _23);
        _24 = _31.f0;
        _25 = _31.f1;
        _37 = f782_spend(_3);
        _38 = _4;
        _85 = _24.f1;
        _83 = _24.f0;
        _34 = T118_MutSlice { f0: _83, f1: _85 };
        _85 = _2.f1;
        _83 = _2.f0;
        _36 = T153_MutSlice { f0: _83, f1: _85 };
        _39 = f712_stable_sort(_34, _23, _36, _37, _38);
        {
            let mut storage = core::mem::MaybeUninit::<T177_generated_5515cc7a453fbe40>::uninit();
            _40 = (&raw mut storage).cast::<u8>();
            _85 = _25.f1;
            _83 = _25.f0;
            _41 = T118_MutSlice { f0: _83, f1: _85 };
            _51 = f781_split_at_mut(_41, 1usize);
            _40.cast::<T177_generated_5515cc7a453fbe40>().write(_51);
            _45 = rt::Int::sub(_1, _23);
            _44 = rt::Int::sub(_45, 1usize);
            _48 = f782_spend(_3);
            _49 = _4;
            _85 = _40.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
            _83 = rt::non_null(_40.wrapping_add(rt::pick(8, 16)).cast::<*mut u8>().read());
            _43 = T118_MutSlice { f0: _83, f1: _85 };
            _85 = _2.f1;
            _83 = _2.f0;
            _47 = T153_MutSlice { f0: _83, f1: _85 };
            _50 = f712_stable_sort(_43, _44, _47, _48, _49);
        }
        return ();
    }
    _52 = _6 < _5;
    if _52 {
        _7 = _6;
    } else {
        _7 = _5;
    }
    _54 = _7;
    _55 = rt::Int::div(_1, 2usize);
    _53 = _54 < _55;
    if _53 {
        _7 = rt::Int::div(_1, 2usize);
        {
            let mut storage = core::mem::MaybeUninit::<T177_generated_5515cc7a453fbe40>::uninit();
            _56 = (&raw mut storage).cast::<u8>();
            _85 = _0.f1;
            _83 = _0.f0;
            _57 = T118_MutSlice { f0: _83, f1: _85 };
            _65 = f781_split_at_mut(_57, _7);
            _56.cast::<T177_generated_5515cc7a453fbe40>().write(_65);
            _60 = _7;
            _63 = _4;
            _85 = _56.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
            _83 = rt::non_null(_56.cast::<*mut u8>().read());
            _59 = T118_MutSlice { f0: _83, f1: _85 };
            _85 = _2.f1;
            _83 = _2.f0;
            _62 = T153_MutSlice { f0: _83, f1: _85 };
            _64 = f712_stable_sort(_59, _60, _62, _3, _63);
        }
    }
    {
        let mut storage = core::mem::MaybeUninit::<T177_generated_5515cc7a453fbe40>::uninit();
        _66 = (&raw mut storage).cast::<u8>();
        _85 = _0.f1;
        _83 = _0.f0;
        _67 = T118_MutSlice { f0: _83, f1: _85 };
        _75 = f781_split_at_mut(_67, _7);
        _66.cast::<T177_generated_5515cc7a453fbe40>().write(_75);
        _70 = rt::Int::sub(_1, _7);
        _73 = _4;
        _85 = _66.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
        _83 = rt::non_null(_66.wrapping_add(rt::pick(8, 16)).cast::<*mut u8>().read());
        _69 = T118_MutSlice { f0: _83, f1: _85 };
        _85 = _2.f1;
        _83 = _2.f0;
        _72 = T153_MutSlice { f0: _83, f1: _85 };
        _74 = f712_stable_sort(_69, _70, _72, _3, _73);
    }
    _78 = _7;
    _81 = _4;
    _85 = _0.f1;
    _83 = _0.f0;
    _77 = T118_MutSlice { f0: _83, f1: _85 };
    _85 = _2.f1;
    _83 = _2.f0;
    _80 = T153_MutSlice { f0: _83, f1: _85 };
    _82 = f783_merge(_77, _78, _80, _81);
    return ();
}

/// `core::slice::sort::order::impl-Drop-for-ByKey-a-T-F-K::drop<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, kongest::bbr3::delay::impl-Detector::on_ack::closure-1, core::time::Duration, impl core::ops::impl-Drop-for-T<kongest::bbr3::delay::impl-Detector::on_ack::closure-1>>`
pub unsafe fn f713_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f784_drop(_1);
    _1 = _0;
    _5 = f785_drop(_1);
    return ();
}

/// `alloc::vec::block::deallocate_if_any<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>`
#[inline]
pub unsafe fn f714_deallocate_if_any(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: bool;
    let mut _3: ();
    _2 = _1 == 0usize;
    if _2 {
        return ();
    }
    _3 = f786_deallocate(_0, _1);
    return ();
}

/// `kongest::bbr3::delay::BURST_DELTA`
#[inline]
pub unsafe fn f715_BURST_DELTA() -> T1_Duration {
    let mut _0: T1_Duration;
    let mut _1: *mut u8;
    _1 = S41_constant_value.get();
    _0 = _1.cast::<T1_Duration>().read();
    return _0;
}

/// `kongest::bbr3::delay::MAX_BURST`
#[inline]
pub unsafe fn f716_MAX_BURST() -> T1_Duration {
    let mut _0: T1_Duration;
    let mut _1: *mut u8;
    _1 = S42_constant_value.get();
    _0 = _1.cast::<T1_Duration>().read();
    return _0;
}

/// `kongest::bbr3::delay::GROUP_LENGTH::constant-value`
pub static S37_constant_value: rt::Static<T1_Duration> = rt::Static::new(unsafe { T1_Duration { f0: 0u64, f1: 5000000u32 } });

/// `kongest::bbr3::delay::ARRIVAL_OFFSET_THRESHOLD::constant-value`
pub static S38_constant_value: rt::Static<T1_Duration> = rt::Static::new(unsafe { T1_Duration { f0: 3u64, f1: 0u32 } });

/// `core::option::impl-Option-T::is_none<kongest::bbr3::delay::Millis>`
#[inline]
pub unsafe fn f717_is_none(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _5: u32;
    _5 = <T49_Option as rt::Enum>::variant(_0, true);
    match _5 as u32 {
        1 => {
            _1 = false;
        }
        0 => {
            _1 = true;
        }
        _ => {
            rt::unreachable();
        }
    }
    return _1;
}

/// `core::option::Option::impl-Drop::drop<kongest::bbr3::delay::Millis, impl core::ops::impl-Drop-for-T<kongest::bbr3::delay::Millis>>`
#[inline]
pub unsafe fn f718_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _4: u32;
    let mut _5: ();
    _4 = <T49_Option as rt::Enum>::variant(_0, true);
    match _4 as u32 {
        0 => {
            return ();
        }
        1 => {
            _1 = _0.wrapping_add(8);
            _5 = f720_drop(_1);
            return ();
        }
        _ => {
            rt::unreachable();
        }
    }
    rt::unreachable()
}

/// `core::option::impl-Option-T::as_mut<kongest::bbr3::delay::Millis>`
#[inline]
pub unsafe fn f719_as_mut(mut _0: *mut u8) -> T91_Option {
    let mut _1: T91_Option;
    let mut _2: *mut u8;
    let mut _3: T91_Option;
    let mut _4: *mut u8;
    let mut _8: u32;
    'b0: {
        'b1: {
            _8 = <T49_Option as rt::Enum>::variant(_0, true);
            match _8 as u32 {
                1 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _2 = _0.wrapping_add(8);
            break 'b0;
        }
        _3 = T91_Option::v0();
        return _3;
    }
    _4 = _2;
    _1 = T91_Option::v1(_4);
    return _1;
}

/// `core::ops::impl-Drop-for-T::drop<kongest::bbr3::delay::Millis>`
#[inline]
pub unsafe fn f720_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `std::collections::vec_deque::capacity::make_room<kongest::bbr3::delay::Point>`
#[inline]
pub unsafe fn f721_make_room(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> () {
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: T53_Slots;
    let mut _9: T53_Slots;
    let mut _11: *mut u8;
    let mut _12: T53_Slots;
    let mut _13: usize;
    let mut _14: *mut u8;
    let mut _18: ();
    _7 = _0;
    _6 = f722_capacity(_7);
    _5 = rt::Int::sub(_6, _2);
    _4 = _3 > _5;
    if _4 {
        _12 = f787_new();
        _11 = _0;
        _9 = f788_replace(_11, _12);
        _13 = _1.cast::<usize>().read();
        _8 = f789_grown(_9, _13, _2, _3);
        _14 = _0;
        _18 = f689_drop(_14);
        _14.cast::<T53_Slots>().write(_8);
        _1.cast::<usize>().write(0usize);
    }
    return ();
}

/// `alloc::vec::block::impl-Slots-T-2::capacity<kongest::bbr3::delay::Point>`
#[inline]
pub unsafe fn f722_capacity(mut _0: *mut u8) -> usize {
    let mut _1: usize;
    _1 = _0.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
    return _1;
}

/// `std::collections::vec_deque::ring::position`
#[inline]
pub unsafe fn f723_position(mut _0: usize, mut _1: usize, mut _2: usize) -> usize {
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: bool;
    _4 = rt::Int::sub(_0, _1);
    _5 = _2 < _4;
    if _5 {
        _3 = rt::Int::add(_1, _2);
    } else {
        _3 = rt::Int::sub(_2, _4);
    }
    return _3;
}

/// `alloc::vec::block::impl-Slots-T::put<kongest::bbr3::delay::Point>`
#[inline]
pub unsafe fn f724_put(mut _0: *mut u8, mut _1: usize, mut _2: T154_Point) -> () {
    let mut _3: T173_MutSlice;
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: *mut u8;
    let mut _7: ();
    let mut _8: *mut u8;
    let mut _10: usize;
    let mut _14: *mut u8;
    _4 = _0;
    _3 = f753_as_mut_slice(_4);
    _5 = _1;
    _10 = _3.f1;
    _8 = _3.f0;
    _10 = rt::Int::sub(_10, _5);
    _10 = rt::Int::sub(_10, 1usize);
    _14 = _8.cast::<T147_Slot>().wrapping_add(_5).cast::<u8>();
    _6 = _14;
    _7 = f790_put(_6, _2);
    return ();
}

/// `std::collections::vec_deque::ring::next`
#[inline]
pub unsafe fn f725_next(mut _0: usize, mut _1: usize) -> usize {
    let mut _2: usize;
    let mut _3: usize;
    let mut _4: bool;
    _3 = rt::Int::add(_1, 1usize);
    _4 = _3 == _0;
    if _4 {
        _2 = 0usize;
    } else {
        _2 = _3;
    }
    return _2;
}

/// `alloc::vec::block::impl-Slots-T-2::take<kongest::bbr3::delay::Point>`
#[inline]
pub unsafe fn f726_take(mut _0: *mut u8, mut _1: usize) -> T154_Point {
    let mut _2: T154_Point;
    let mut _3: T173_MutSlice;
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _9: usize;
    let mut _13: *mut u8;
    _4 = _0;
    _3 = f753_as_mut_slice(_4);
    _5 = _1;
    _9 = _3.f1;
    _7 = _3.f0;
    _9 = rt::Int::sub(_9, _5);
    _9 = rt::Int::sub(_9, 1usize);
    _13 = _7.cast::<T147_Slot>().wrapping_add(_5).cast::<u8>();
    _6 = _13;
    _2 = f791_take(_6);
    return _2;
}

/// `std::collections::vec_deque::impl-IntoIterator-for-a-VecDeque-T::into_iter<kongest::bbr3::delay::Point>`
pub unsafe fn f727_into_iter(mut _0: *mut u8) -> T167_Iter {
    let mut _1: T167_Iter;
    _1 = f792_iter(_0);
    return _1;
}

/// `std::collections::vec_deque::iter::impl-Iterator-for-Iter-a-T::next<kongest::bbr3::delay::Point>`
#[inline]
pub unsafe fn f728_next(mut _0: *mut u8) -> T91_Option {
    let mut _1: T91_Option;
    let mut _2: T91_Option;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _9: u32;
    _3 = _0;
    _2 = f793_next(_3);
    _9 = rt::Enum::variant_of(&_2);
    match _9 as u32 {
        1 => {
            _4 = rt::field::<_, *mut u8>(&_2, 1, 0);
            _1 = T91_Option::v1(_4);
        }
        0 => {
            _5 = _0.wrapping_add(rt::pick(12, 24));
            _1 = f793_next(_5);
        }
        _ => {
            rt::unreachable();
        }
    }
    return _1;
}

/// `std::collections::vec_deque::iter::Iter::impl-Drop::drop<kongest::bbr3::delay::Point>`
#[inline]
pub unsafe fn f729_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f794_drop(_1);
    _1 = _0.wrapping_add(rt::pick(12, 24));
    _5 = f794_drop(_1);
    return ();
}

/// `core::mem::drop<f64, impl core::ops::impl-Drop-for-T<f64>>`
#[inline]
pub unsafe fn f730_drop(mut _0: f64) -> () {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _6: ();
    {
        let mut storage = core::mem::MaybeUninit::<f64>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<f64>().write(_0);
        _2 = _1;
        _6 = f795_drop(_2);
        return ();
    }
    rt::unreachable()
}

/// `core::option::Option::impl-Drop::drop<f64, impl core::ops::impl-Drop-for-T<f64>>`
#[inline]
pub unsafe fn f731_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _4: u32;
    let mut _5: ();
    _4 = <T156_Option as rt::Enum>::variant(_0, true);
    match _4 as u32 {
        0 => {
            return ();
        }
        1 => {
            _1 = _0.wrapping_add(8);
            _5 = f795_drop(_1);
            return ();
        }
        _ => {
            rt::unreachable();
        }
    }
    rt::unreachable()
}

/// `core::convert::impl-From-u32-for-f64::from`
#[inline]
pub unsafe fn f732_from(mut _0: u32) -> f64 {
    let mut _1: f64;
    _1 = _0 as f64;
    return _1;
}

/// `kongest::bbr3::delay::OVERUSE_TIME`
#[inline]
pub unsafe fn f733_OVERUSE_TIME() -> T1_Duration {
    let mut _0: T1_Duration;
    let mut _1: *mut u8;
    _1 = S43_constant_value.get();
    _0 = _1.cast::<T1_Duration>().read();
    return _0;
}

/// `kongest::bbr3::delay::impl-Detector::update_threshold`
pub unsafe fn f734_update_threshold(mut _0: *mut u8, mut _1: f64, mut _2: T50_Millis) -> () {
    let mut _3: T50_Millis;
    let mut _4: f64;
    let mut _5: f64;
    let mut _6: f64;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: T49_Option;
    let mut _10: bool;
    let mut _11: f64;
    let mut _12: f64;
    let mut _13: f64;
    let mut _14: bool;
    let mut _15: f64;
    let mut _16: f64;
    let mut _17: f64;
    let mut _18: f64;
    let mut _19: f64;
    let mut _20: f64;
    let mut _21: T1_Duration;
    let mut _22: f64;
    let mut _23: f64;
    let mut _24: f64;
    let mut _25: f64;
    let mut _26: f64;
    let mut _27: f64;
    let mut _28: f64;
    let mut _29: f64;
    let mut _30: bool;
    let mut _31: bool;
    _8 = _0.wrapping_add(rt::pick(176, 192));
    _7 = f630_get_or_insert(_8, _2);
    _3 = _7.cast::<T50_Millis>().read();
    _9 = T49_Option::v1(_2);
    _0.wrapping_add(rt::pick(176, 192)).cast::<T49_Option>().write(_9);
    _11 = f737_abs(_1);
    _13 = _0.wrapping_add(rt::pick(232, 256)).cast::<f64>().read();
    _12 = _13 + f64::from_bits(0x402e000000000000);
    _10 = _11 > _12;
    if _10 {
        return ();
    }
    _15 = f737_abs(_1);
    _16 = _0.wrapping_add(rt::pick(232, 256)).cast::<f64>().read();
    _14 = _15 < _16;
    if _14 {
        _4 = f64::from_bits(0x3fa3f7ced916872b);
    } else {
        _4 = f64::from_bits(0x3f81d14e3bcd35a8);
    }
    _19 = _2.f0;
    _22 = _3.f0;
    _18 = _19 - _22;
    _17 = f425_max(_18, f64::from_bits(0x0));
    _21 = f796_THRESHOLD_MAX_STEP();
    _20 = f626_millis(_21);
    _5 = f443_min(_17, _20);
    _23 = _0.wrapping_add(rt::pick(232, 256)).cast::<f64>().read();
    _27 = f737_abs(_1);
    _28 = _0.wrapping_add(rt::pick(232, 256)).cast::<f64>().read();
    _26 = _27 - _28;
    _25 = _4 * _26;
    _24 = _25 * _5;
    _6 = _23 + _24;
    _30 = _6 < f64::from_bits(0x4018000000000000);
    if _30 {
        _29 = f64::from_bits(0x4018000000000000);
    } else {
        _31 = _6 > f64::from_bits(0x4082c00000000000);
        if _31 {
            _29 = f64::from_bits(0x4082c00000000000);
        } else {
            _29 = _6;
        }
    }
    _0.wrapping_add(rt::pick(232, 256)).cast::<f64>().write(_29);
    return ();
}

/// `kongest::rate::MIN_INTERVAL::constant-value`
pub static S39_constant_value: rt::Static<T1_Duration> = rt::Static::new(unsafe { T1_Duration { f0: 0u64, f1: 1000u32 } });

/// `core::option::impl-Option-T::as_mut<kio::clock::Instant>`
#[inline]
pub unsafe fn f735_as_mut(mut _0: *mut u8) -> T91_Option {
    let mut _1: T91_Option;
    let mut _2: *mut u8;
    let mut _3: T91_Option;
    let mut _4: *mut u8;
    let mut _8: u32;
    'b0: {
        'b1: {
            _8 = <T10_Option as rt::Enum>::variant(_0, true);
            match _8 as u32 {
                1 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _2 = _0.wrapping_add(8);
            break 'b0;
        }
        _3 = T91_Option::v0();
        return _3;
    }
    _4 = _2;
    _1 = T91_Option::v1(_4);
    return _1;
}

/// `kongest::bbr3::APP_LIMITED_CYCLE::constant-value`
pub static S40_constant_value: rt::Static<T1_Duration> = rt::Static::new(unsafe { T1_Duration { f0: 3u64, f1: 0u32 } });

/// `kongest::float::impl-Cap::part`
pub unsafe fn f736_part(mut _0: T33_Cap, mut _1: f64) -> T33_Cap {
    let mut _2: T33_Cap;
    let mut _3: f64;
    let mut _4: f64;
    _4 = _0.f0;
    _3 = _1 * _4;
    _2 = T33_Cap { f0: _3 };
    return _2;
}

/// `core::num::impl-f64::abs`
#[inline]
pub unsafe fn f737_abs(mut _0: f64) -> f64 {
    let mut _1: f64;
    _1 = _0.abs();
    return _1;
}

/// `core::mem::drop<u64, impl core::ops::impl-Drop-for-T<u64>>`
#[inline]
pub unsafe fn f738_drop(mut _0: u64) -> () {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _6: ();
    {
        let mut storage = core::mem::MaybeUninit::<u64>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<u64>().write(_0);
        _2 = _1;
        _6 = f455_drop(_2);
        return ();
    }
    rt::unreachable()
}

/// `core::option::Option::impl-Drop::drop<u64, impl core::ops::impl-Drop-for-T<u64>>`
#[inline]
pub unsafe fn f739_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _4: u32;
    let mut _5: ();
    _4 = <T11_Option as rt::Enum>::variant(_0, true);
    match _4 as u32 {
        0 => {
            return ();
        }
        1 => {
            _1 = _0.wrapping_add(8);
            _5 = f455_drop(_1);
            return ();
        }
        _ => {
            rt::unreachable();
        }
    }
    rt::unreachable()
}

/// `core::option::impl-Option-T-3::is_some_and<kongest::rate::Sample, kongest::bbr3::impl-Bbr3::is_inflight_too_high::closure-1, impl kongest::bbr3::impl-Bbr3::is_inflight_too_high::closure-1::FnOnce, impl core::ops::impl-Drop-for-T<kongest::bbr3::impl-Bbr3::is_inflight_too_high::closure-1>>`
#[inline]
pub unsafe fn f740_is_some_and(mut _0: T38_Option, mut _1: T169_closure_1) -> bool {
    let mut _2: *mut u8;
    let mut _3: bool;
    let mut _4: T39_Sample;
    let mut _5: T169_closure_1;
    let mut _6: T158_generated_f8fa5e1c5000811a;
    let mut _7: bool;
    let mut _8: *mut u8;
    let mut _11: u32;
    let mut _12: ();
    {
        let mut storage = core::mem::MaybeUninit::<T169_closure_1>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _7 = false;
        _2.cast::<T169_closure_1>().write(_1);
        _7 = true;
        _11 = rt::Enum::variant_of(&_0);
        match _11 as u32 {
            1 => {
                _4 = rt::field::<_, T39_Sample>(&_0, 1, 0);
                _5 = _2.cast::<T169_closure_1>().read();
                _7 = false;
                _6 = T158_generated_f8fa5e1c5000811a { f0: _4 };
                _3 = f797_call_once(_5, _6);
            }
            0 => {
                _3 = false;
            }
            _ => {
                rt::unreachable();
            }
        }
        if _7 {
            _8 = _2;
            _12 = f798_drop(_8);
        }
        _7 = false;
        return _3;
    }
    rt::unreachable()
}

/// `core::default::impl-Default-for-bool::default`
#[inline]
pub unsafe fn f741_default() -> bool {
    let mut _0: bool;
    _0 = false;
    return _0;
}

/// `core::num::unsigned::dividing::impl-u64::div_ceil`
#[inline]
pub unsafe fn f742_div_ceil(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64;
    let mut _3: u64;
    let mut _4: bool;
    let mut _5: u64;
    _3 = f799_div_euclid(_0, _1);
    _5 = rt::Int::mul(_3, _1);
    _4 = _5 == _0;
    if _4 {
        _2 = _3;
    } else {
        _2 = rt::Int::add(_3, 1u64);
    }
    return _2;
}

/// `core::num::unsigned::shifts::impl-u64::checked_shl`
#[inline]
pub unsafe fn f743_checked_shl(mut _0: u64, mut _1: u32) -> T11_Option {
    let mut _2: T11_Option;
    let mut _3: u32;
    let mut _4: bool;
    let mut _5: u64;
    _3 = 64u32;
    _4 = _1 < _3;
    if _4 {
        _5 = rt::Int::shl(_0, _1 as u64);
        _2 = T11_Option::v1(_5);
    } else {
        _2 = T11_Option::v0();
    }
    return _2;
}

/// `kongest::bbr3::impl-Bbr3::maybe_fill_probe_bw_up::closure-1::FnOnce::call_once`
pub unsafe fn f744_call_once(mut _0: T157_closure_1, mut _1: T109_generated_f8fa5e1c5000811a) -> bool {
    let mut _2: *mut u8;
    let mut _3: bool;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: T10_Option;
    let mut _9: *mut u8;
    let mut _10: T4_Instant;
    let mut _11: T1_Duration;
    let mut _12: T4_Instant;
    let mut _13: T4_Instant;
    let mut _14: T106_Option;
    let mut _15: *mut u8;
    let mut _18: u32;
    {
        let mut storage = core::mem::MaybeUninit::<T4_Instant>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T106_Option>::uninit();
            _4 = (&raw mut storage).cast::<u8>();
            {
                let mut storage = core::mem::MaybeUninit::<T4_Instant>::uninit();
                _7 = (&raw mut storage).cast::<u8>();
                _10 = _1.f0;
                _2.cast::<T4_Instant>().write(_10);
                _15 = _0.f0;
                _5 = _15;
                _9 = _2;
                _15 = _0.f1;
                _11 = _15.cast::<T1_Duration>().read();
                _8 = f313_checked_add(_9, _11);
                _12 = _2.cast::<T4_Instant>().read();
                _13 = f164_unwrap_or(_8, _12);
                _7.cast::<T4_Instant>().write(_13);
                _6 = _7;
                _14 = f451_partial_cmp(_5, _6);
                _4.cast::<T106_Option>().write(_14);
                'b0: {
                    'b1: {
                        _18 = <T106_Option as rt::Enum>::variant(_4, true);
                        match _18 as u32 {
                            1 => {
                            }
                            _ => {
                                break 'b1;
                            }
                        }
                        _18 = <T107_Ordering as rt::Enum>::variant(_4, true);
                        match _18 as u32 {
                            2 => {
                            }
                            _ => {
                                break 'b1;
                            }
                        }
                        _3 = true;
                        break 'b0;
                    }
                    'b2: {
                        _3 = false;
                        break 'b0;
                    }
                }
                return _3;
            }
        }
    }
    rt::unreachable()
}

/// `core::ops::impl-Drop-for-T::drop<kongest::bbr3::impl-Bbr3::maybe_fill_probe_bw_up::closure-1<non_null, non_null>>`
#[inline]
pub unsafe fn f745_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `core::option::impl-Option-T::is_some<kongest::bbr3::delay::Group>`
#[inline]
pub unsafe fn f746_is_some(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _5: u32;
    _5 = <T47_Option as rt::Enum>::variant(_0, true);
    match _5 as u32 {
        1 => {
            _1 = true;
        }
        0 => {
            _1 = false;
        }
        _ => {
            rt::unreachable();
        }
    }
    return _1;
}

/// `rand_pcg::impl-Pcg32::next_u64`
pub unsafe fn f747_next_u64(mut _0: *mut u8) -> u64 {
    let mut _1: u64;
    let mut _2: u32;
    let mut _3: u32;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    _4 = _0;
    _2 = f800_next_u32(_4);
    _5 = _0;
    _3 = f800_next_u32(_5);
    _1 = f337_joined(_2, _3);
    return _1;
}

/// `core::num::unsigned::arithmetic::impl-u64::wrapping_neg`
#[inline]
pub unsafe fn f748_wrapping_neg(mut _0: u64) -> u64 {
    let mut _1: u64;
    _1 = 0u64.wrapping_sub(_0);
    return _1;
}

/// `core::ops::impl-Drop-for-T::drop<kongest::pacer::Speed>`
#[inline]
pub unsafe fn f749_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `core::num::impl-f64::to_bits`
#[inline]
pub unsafe fn f750_to_bits(mut _0: f64) -> u64 {
    let mut _1: u64;
    _1 = _0.to_bits();
    return _1;
}

/// `core::num::elementary::roots::impl-f64::cbrt`
pub unsafe fn f751_cbrt(mut _0: f64) -> f64 {
    let mut _1: f64;
    let mut _2: f64;
    let mut _3: bool;
    let mut _4: bool;
    let mut _5: f64;
    let mut _6: u64;
    let mut _7: bool;
    let mut _8: bool;
    let mut _9: f64;
    let mut _10: u64;
    let mut _11: f64;
    let mut _12: f64;
    _2 = f737_abs(_0);
    'b0: {
        'b1: {
            _3 = _2 >= f64::from_bits(0x10000000000000);
            if _3 {
            } else {
                break 'b1;
            }
            _4 = _2 <= f64::from_bits(0x7fefffffffffffff);
            if _4 {
            } else {
                break 'b1;
            }
            _6 = f750_to_bits(_2);
            _5 = f801_normal_cbrt(_0, _6, 682u64);
            _1 = _5;
            break 'b0;
        }
        'b2: {
            'b3: {
                _7 = _2 > f64::from_bits(0x0);
                if _7 {
                } else {
                    break 'b3;
                }
                _8 = _2 <= f64::from_bits(0x7fefffffffffffff);
                if _8 {
                } else {
                    break 'b3;
                }
                _12 = f802_new(_2);
                _11 = _12 * f64::from_bits(0x4350000000000000);
                _10 = f803_to_bits(_11);
                _9 = f801_normal_cbrt(_0, _10, 664u64);
                _1 = _9;
                break 'b2;
            }
            _1 = _0;
        }
    }
    return _1;
}

/// `core::num::elementary::nearest::roots::search`
#[inline(always)]
pub unsafe fn f752_search(mut _0: T172_Root, mut _1: u64) -> u64 {
    let mut _2: u64;
    let mut _3: u64;
    let mut _4: u64;
    let mut _5: bool;
    let mut _6: bool;
    let mut _7: u64;
    let mut _8: u64;
    let mut _9: bool;
    let mut _10: bool;
    let mut _11: bool;
    let mut _12: T172_Root;
    let mut _13: u64;
    _4 = rt::Int::div(18437736874454810624u64, 2u64);
    _3 = Ord::min(_1, _4);
    'b0: {
        'l1: loop {
            'b2: {
                'b3: {
                    _7 = _3;
                    _8 = rt::Int::div(18437736874454810624u64, 2u64);
                    _5 = _7 < _8;
                    if _5 {
                    } else {
                        break 'b3;
                    }
                    _6 = f804_rounds_above(_0, _3);
                    if _6 {
                    } else {
                        break 'b3;
                    }
                    _3 = rt::Int::add(_3, 1u64);
                    break 'b2;
                }
                break 'b0;
            }
        }
    }
    'b4: {
        'l5: loop {
            'b6: {
                'b7: {
                    _9 = _3 > 0u64;
                    if _9 {
                    } else {
                        break 'b7;
                    }
                    _12 = _0;
                    _13 = rt::Int::sub(_3, 1u64);
                    _11 = f804_rounds_above(_12, _13);
                    _10 = !_11;
                    if _10 {
                    } else {
                        break 'b7;
                    }
                    _3 = rt::Int::sub(_3, 1u64);
                    break 'b6;
                }
                break 'b4;
            }
        }
    }
    _2 = _3;
    return _2;
}

/// `alloc::vec::block::impl-Slots-T-2::as_mut_slice<kongest::bbr3::delay::Point>`
#[inline]
pub unsafe fn f753_as_mut_slice(mut _0: *mut u8) -> T173_MutSlice {
    let mut _1: T173_MutSlice;
    let mut _2: T173_MutSlice;
    let mut _3: usize;
    let mut _4: T173_MutSlice;
    let mut _5: T173_MutSlice;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: usize;
    let mut _9: *mut u8;
    let mut _11: usize;
    _3 = size_of::<[T147_Slot; 0]>();
    _7 = rt::non_null(_0.cast::<*mut u8>().read());
    _6 = _7;
    _8 = _0.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
    _5 = f805_from_raw_parts_mut(_6, _8);
    _11 = _5.f1;
    _9 = _5.f0;
    _4 = T173_MutSlice { f0: _9, f1: _11 };
    _11 = _4.f1;
    _9 = _4.f0;
    _2 = T173_MutSlice { f0: _9, f1: _11 };
    _11 = _2.f1;
    _9 = _2.f0;
    _1 = T173_MutSlice { f0: _9, f1: _11 };
    return _1;
}

/// `std::collections::vec_deque::editing::drop_range<kongest::bbr3::delay::Point, impl core::ops::impl-Drop-for-T<kongest::bbr3::delay::Point>>`
pub unsafe fn f754_drop_range(mut _0: T173_MutSlice, mut _1: usize, mut _2: usize, mut _3: usize) -> () {
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: bool;
    let mut _7: bool;
    let mut _8: T161_RefSlice;
    let mut _9: bool;
    let mut _10: usize;
    let mut _11: *mut u8;
    let mut _12: ();
    let mut _13: *mut u8;
    let mut _15: usize;
    let mut _19: *mut u8;
    _7 = f806_needs_drop();
    _6 = !_7;
    if _6 {
        return ();
    }
    _15 = _0.f1;
    _13 = _0.f0;
    _8 = T161_RefSlice { f0: _13, f1: _15 };
    _4 = f761_len(_8);
    _5 = _2;
    'b0: {
        'l1: loop {
            _9 = _5 < _3;
            if _9 {
                _10 = f723_position(_4, _1, _5);
                _15 = _0.f1;
                _13 = _0.f0;
                _15 = rt::Int::sub(_15, _10);
                _15 = rt::Int::sub(_15, 1usize);
                _19 = _13.cast::<T147_Slot>().wrapping_add(_10).cast::<u8>();
                _11 = _19;
                _12 = f807_clear(_11);
                _5 = rt::Int::add(_5, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `alloc::vec::block::deallocate_if_any<kongest::bbr3::delay::Point>`
#[inline]
pub unsafe fn f755_deallocate_if_any(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: bool;
    let mut _3: ();
    _2 = _1 == 0usize;
    if _2 {
        return ();
    }
    _3 = f808_deallocate(_0, _1);
    return ();
}

/// `global::extern-reallocate`
#[inline(always)]
pub unsafe fn f756_extern_reallocate(a: *mut u8, b: usize, c: usize, d: usize, ) -> T130_Result {
    let block = rt::reallocate(a, b, c, d);
    if block.is_null() { T130_Result::v1(rt::zeroed()) } else { T130_Result::v0(block) }
}

/// `core::array::impl-Step-T-for-Counting-a-F-N::step<kongest::float::Bandwidth, core::array::traits::defaults::closure-1<kongest::float::Bandwidth, 2, impl kongest::float::impl-Default-for-Bandwidth>, 2, impl core::array::traits::defaults::closure-1::FnMut<kongest::float::Bandwidth, 2, impl kongest::float::impl-Default-for-Bandwidth>>`
pub unsafe fn f757_step(mut _0: T160_Counting, mut _1: ()) -> T174_generated_5515cc7a453fbe40 {
    let mut _2: T174_generated_5515cc7a453fbe40;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: T32_Bandwidth;
    let mut _6: *mut u8;
    let mut _7: T178_generated_f8fa5e1c5000811a;
    let mut _8: T160_Counting;
    let mut _9: *mut u8;
    let mut _10: usize;
    let mut _11: usize;
    _3 = _0.f0;
    _4 = _0.f1;
    _6 = _3;
    _7 = T178_generated_f8fa5e1c5000811a { f0: _4 };
    _5 = f809_call_mut(_6, _7);
    _9 = _3;
    _11 = 2usize;
    _10 = f810_following(_4, _11);
    _8 = T160_Counting { f0: _9, f1: _10 };
    _2 = T174_generated_5515cc7a453fbe40 { f0: _5, f1: _8 };
    return _2;
}

/// `alloc::alloc::max_count<kongest::bbr3::delay::Point>`
#[inline]
pub unsafe fn f758_max_count() -> usize {
    let mut _0: usize;
    let mut _1: usize;
    let mut _2: usize;
    let mut _3: usize;
    let mut _4: bool;
    _3 = !0usize;
    _1 = rt::Int::shr(_3, 1i32 as u64);
    _2 = size_of::<T154_Point>();
    _4 = _2 == 0usize;
    if _4 {
        _0 = _1;
    } else {
        _0 = rt::Int::div(_1, _2);
    }
    return _0;
}

/// `core::slice::from_raw_parts<core::slot::Slot<kongest::bbr3::delay::Point>>`
#[inline]
pub unsafe fn f759_from_raw_parts(mut _0: *mut u8, mut _1: usize) -> T161_RefSlice {
    let mut _2: T161_RefSlice;
    let mut _3: T161_RefSlice;
    let mut _4: T161_RefSlice;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _8: usize;
    _5 = _0;
    _4 = T161_RefSlice { f0: _5, f1: _1 };
    _8 = _4.f1;
    _6 = _4.f0;
    _3 = T161_RefSlice { f0: _6, f1: _8 };
    _8 = _3.f1;
    _6 = _3.f0;
    _2 = T161_RefSlice { f0: _6, f1: _8 };
    return _2;
}

/// `core::slice::impl-RefSlice-a-T::split_at<core::slot::Slot<kongest::bbr3::delay::Point>>`
#[inline]
pub unsafe fn f760_split_at(mut _0: T161_RefSlice, mut _1: usize) -> T175_generated_5515cc7a453fbe40 {
    let mut _2: T175_generated_5515cc7a453fbe40;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: T161_RefSlice;
    let mut _7: T161_RefSlice;
    let mut _8: T161_RefSlice;
    let mut _9: T161_RefSlice;
    let mut _10: *mut u8;
    let mut _11: usize;
    let mut _12: *mut u8;
    let mut _14: usize;
    _3 = _0.f0;
    _4 = _0.f1;
    _5 = f811_element(_3, _1);
    _7 = T161_RefSlice { f0: _3, f1: _1 };
    _14 = _7.f1;
    _12 = _7.f0;
    _6 = T161_RefSlice { f0: _12, f1: _14 };
    _10 = _5;
    _11 = rt::Int::sub(_4, _1);
    _9 = T161_RefSlice { f0: _10, f1: _11 };
    _14 = _9.f1;
    _12 = _9.f0;
    _8 = T161_RefSlice { f0: _12, f1: _14 };
    _2 = T175_generated_5515cc7a453fbe40 { f0: _6, f1: _8 };
    return _2;
}

/// `core::slice::impl-RefSlice-a-T-3::len<core::slot::Slot<kongest::bbr3::delay::Point>>`
#[inline]
pub unsafe fn f761_len(mut _0: T161_RefSlice) -> usize {
    let mut _1: usize;
    _1 = _0.f1;
    return _1;
}

/// `std::collections::vec_deque::ring::least`
#[inline]
pub unsafe fn f762_least(mut _0: usize, mut _1: usize) -> usize {
    let mut _2: usize;
    let mut _3: bool;
    _3 = _0 < _1;
    if _3 {
        _2 = _0;
    } else {
        _2 = _1;
    }
    return _2;
}

/// `core::slice::slots::values<kongest::bbr3::delay::Point>`
#[inline]
pub unsafe fn f763_values(mut _0: T161_RefSlice) -> T150_RefSlice {
    let mut _1: T150_RefSlice;
    let mut _2: T150_RefSlice;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: T150_RefSlice;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _10: usize;
    _3 = _0.f0;
    _4 = _0.f1;
    _5 = size_of::<T147_Slot>();
    _7 = _3;
    _6 = T150_RefSlice { f0: _7, f1: _4 };
    _10 = _6.f1;
    _8 = _6.f0;
    _2 = T150_RefSlice { f0: _8, f1: _10 };
    _10 = _2.f1;
    _8 = _2.f0;
    _1 = T150_RefSlice { f0: _8, f1: _10 };
    return _1;
}

/// `core::slice::views::empty_mut<core::slot::Slot<kongest::bbr3::delay::Point>>`
#[inline]
pub unsafe fn f764_empty_mut() -> T173_MutSlice {
    let mut _0: T173_MutSlice;
    let mut _1: T173_MutSlice;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: T173_MutSlice;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _9: usize;
    _3 = core::ptr::without_provenance_mut::<u8>(0usize);
    _4 = align_of::<[T147_Slot; 0]>();
    _2 = _3.with_addr(_4);
    _6 = _2;
    _5 = T173_MutSlice { f0: _6, f1: 0usize };
    _9 = _5.f1;
    _7 = _5.f0;
    _1 = T173_MutSlice { f0: _7, f1: _9 };
    _9 = _1.f1;
    _7 = _1.f0;
    _0 = T173_MutSlice { f0: _7, f1: _9 };
    return _0;
}

/// `core::slice::views::empty<kongest::bbr3::delay::Point>`
#[inline]
pub unsafe fn f765_empty() -> T150_RefSlice {
    let mut _0: T150_RefSlice;
    let mut _1: T150_RefSlice;
    let mut _2: T179_MutSlice;
    let mut _3: *mut u8;
    let mut _5: usize;
    _2 = f812_empty_mut();
    _5 = _2.f1;
    _3 = _2.f0;
    _1 = T150_RefSlice { f0: _3, f1: _5 };
    _5 = _1.f1;
    _3 = _1.f0;
    _0 = T150_RefSlice { f0: _3, f1: _5 };
    return _0;
}

/// `kongest::bbr3::delay::Point::impl-Clone::clone_in_bulk`
#[inline]
pub unsafe fn f766_clone_in_bulk(mut _0: T173_MutSlice, mut _1: T150_RefSlice) -> bool {
    let mut _2: bool;
    _2 = f813_copy_in_bulk(_0, _1);
    return _2;
}

/// `alloc::vec::gap::apply<alloc::vec::Vec<kongest::bbr3::delay::Point, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>, alloc::vec::editing::impl-Vec-T-A::extend_from_slice::closure-1<kongest::bbr3::delay::Point, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl kongest::bbr3::delay::Point::impl-Clone, core::slice::RefSlice<kongest::bbr3::delay::Point>>, impl alloc::vec::editing::impl-Vec-T-A::extend_from_slice::closure-1::FnOnce<kongest::bbr3::delay::Point, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl kongest::bbr3::delay::Point::impl-Clone>>`
#[inline]
pub unsafe fn f767_apply(mut _0: T162_closure_1, mut _1: T148_Vec) -> T148_Vec {
    let mut _2: T148_Vec;
    let mut _3: T162_closure_1;
    let mut _4: T180_generated_f8fa5e1c5000811a;
    _3 = _0;
    _4 = T180_generated_f8fa5e1c5000811a { f0: _1 };
    _2 = f814_call_once(_3, _4);
    return _2;
}

/// `core::slice::impl-RefSlice-a-T-3::len<kongest::bbr3::delay::Point>`
#[inline]
pub unsafe fn f768_len(mut _0: T150_RefSlice) -> usize {
    let mut _1: usize;
    _1 = _0.f1;
    return _1;
}

/// `alloc::vec::impl-Vec-T-A::clone_into_spare<kongest::bbr3::delay::Point, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl kongest::bbr3::delay::Point::impl-Clone>`
pub unsafe fn f769_clone_into_spare(mut _0: *mut u8, mut _1: T150_RefSlice, mut _2: usize) -> () {
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: *mut u8;
    let mut _7: usize;
    let mut _8: *mut u8;
    let mut _9: ();
    let mut _10: bool;
    let mut _11: T154_Point;
    let mut _12: T150_RefSlice;
    let mut _13: *mut u8;
    let mut _14: *mut u8;
    let mut _15: usize;
    let mut _16: ();
    let mut _17: usize;
    let mut _18: *mut u8;
    let mut _20: usize;
    _4 = _0;
    _3 = _4;
    _8 = _0.wrapping_add(rt::pick(12, 24));
    _9 = f815_make_room(_3, _8, _2);
    _5 = _3.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _6 = rt::non_null(_3.cast::<*mut u8>().read());
    _7 = 0usize;
    'b0: {
        'l1: loop {
            _10 = _7 != _2;
            if _10 {
                _20 = _1.f1;
                _18 = _1.f0;
                _12 = T150_RefSlice { f0: _18, f1: _20 };
                _11 = f816_clone_at(_12, _7);
                _14 = _6;
                _15 = rt::Int::add(_5, _7);
                _13 = f817_slot(_14, _15);
                _13.cast::<T154_Point>().write(_11);
                _16 = ();
                _7 = rt::Int::add(_7, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    _17 = rt::Int::add(_5, _2);
    _3.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_17);
    return ();
}

/// `alloc::alloc::max_count<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>`
#[inline]
pub unsafe fn f770_max_count() -> usize {
    let mut _0: usize;
    let mut _1: usize;
    let mut _2: usize;
    let mut _3: usize;
    let mut _4: bool;
    _3 = !0usize;
    _1 = rt::Int::shr(_3, 1i32 as u64);
    _2 = size_of::<T114_generated_5515cc7a453fbe40>();
    _4 = _2 == 0usize;
    if _4 {
        _0 = _1;
    } else {
        _0 = rt::Int::div(_1, _2);
    }
    return _0;
}

/// `core::slice::views::empty_mut<core::slot::Slot<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>>`
#[inline]
pub unsafe fn f771_empty_mut() -> T153_MutSlice {
    let mut _0: T153_MutSlice;
    let mut _1: T153_MutSlice;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: T153_MutSlice;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _9: usize;
    _3 = core::ptr::without_provenance_mut::<u8>(0usize);
    _4 = align_of::<[T165_Slot; 0]>();
    _2 = _3.with_addr(_4);
    _6 = _2;
    _5 = T153_MutSlice { f0: _6, f1: 0usize };
    _9 = _5.f1;
    _7 = _5.f0;
    _1 = T153_MutSlice { f0: _7, f1: _9 };
    _9 = _1.f1;
    _7 = _1.f0;
    _0 = T153_MutSlice { f0: _7, f1: _9 };
    return _0;
}

/// `core::slice::views::empty<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>`
#[inline]
pub unsafe fn f772_empty() -> T117_RefSlice {
    let mut _0: T117_RefSlice;
    let mut _1: T117_RefSlice;
    let mut _2: T118_MutSlice;
    let mut _3: *mut u8;
    let mut _5: usize;
    _2 = f818_empty_mut();
    _5 = _2.f1;
    _3 = _2.f0;
    _1 = T117_RefSlice { f0: _3, f1: _5 };
    _5 = _1.f1;
    _3 = _1.f0;
    _0 = T117_RefSlice { f0: _3, f1: _5 };
    return _0;
}

/// `core::clone::Clone::clone_in_bulk<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, impl core::tuple::impl-Clone-for-A-B<core::time::Duration, kio::clock::Instant, impl core::time::Duration::impl-Clone, impl kio::clock::Instant::impl-Clone>>`
#[inline]
pub unsafe fn f773_clone_in_bulk(mut _0: T153_MutSlice, mut _1: T117_RefSlice) -> bool {
    let mut _2: bool;
    _2 = false;
    return _2;
}

/// `alloc::vec::gap::apply<alloc::vec::Vec<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>, alloc::vec::editing::impl-Vec-T-A::extend_from_slice::closure-1<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::tuple::impl-Clone-for-A-B<core::time::Duration, kio::clock::Instant, impl core::time::Duration::impl-Clone, impl kio::clock::Instant::impl-Clone>, core::slice::RefSlice<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>>, impl alloc::vec::editing::impl-Vec-T-A::extend_from_slice::closure-1::FnOnce<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::tuple::impl-Clone-for-A-B<core::time::Duration, kio::clock::Instant, impl core::time::Duration::impl-Clone, impl kio::clock::Instant::impl-Clone>>>`
#[inline]
pub unsafe fn f774_apply(mut _0: T164_closure_1, mut _1: T56_Vec) -> T56_Vec {
    let mut _2: T56_Vec;
    let mut _3: T164_closure_1;
    let mut _4: T181_generated_f8fa5e1c5000811a;
    _3 = _0;
    _4 = T181_generated_f8fa5e1c5000811a { f0: _1 };
    _2 = f819_call_once(_3, _4);
    return _2;
}

/// `alloc::vec::impl-Vec-T-A::clone_into_spare<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::tuple::impl-Clone-for-A-B<core::time::Duration, kio::clock::Instant, impl core::time::Duration::impl-Clone, impl kio::clock::Instant::impl-Clone>>`
pub unsafe fn f775_clone_into_spare(mut _0: *mut u8, mut _1: T117_RefSlice, mut _2: usize) -> () {
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: *mut u8;
    let mut _7: usize;
    let mut _8: *mut u8;
    let mut _9: ();
    let mut _10: bool;
    let mut _11: T114_generated_5515cc7a453fbe40;
    let mut _12: T117_RefSlice;
    let mut _13: *mut u8;
    let mut _14: *mut u8;
    let mut _15: usize;
    let mut _16: ();
    let mut _17: usize;
    let mut _18: *mut u8;
    let mut _20: usize;
    _4 = _0;
    _3 = _4;
    _8 = _0.wrapping_add(rt::pick(12, 24));
    _9 = f820_make_room(_3, _8, _2);
    _5 = _3.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _6 = rt::non_null(_3.cast::<*mut u8>().read());
    _7 = 0usize;
    'b0: {
        'l1: loop {
            _10 = _7 != _2;
            if _10 {
                _20 = _1.f1;
                _18 = _1.f0;
                _12 = T117_RefSlice { f0: _18, f1: _20 };
                _11 = f821_clone_at(_12, _7);
                _14 = _6;
                _15 = rt::Int::add(_5, _7);
                _13 = f508_slot(_14, _15);
                _13.cast::<T114_generated_5515cc7a453fbe40>().write(_11);
                _16 = ();
                _7 = rt::Int::add(_7, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    _17 = rt::Int::add(_5, _2);
    _3.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_17);
    return ();
}

/// `alloc::alloc::checked_size<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>`
pub unsafe fn f776_checked_size(mut _0: usize) -> usize {
    let mut _1: usize;
    let mut _2: bool;
    let mut _3: usize;
    let mut _4: T89_generated_7f443bcd057b90f4;
    let mut _5: usize;
    _3 = f770_max_count();
    _2 = _0 > _3;
    if _2 {
        _4 = f482_out_of_memory();
        rt::unreachable();
    }
    _5 = size_of::<T114_generated_5515cc7a453fbe40>();
    _1 = rt::Int::mul(_0, _5);
    return _1;
}

/// `core::slice::impl-RefSlice-a-T-3::len<core::slot::Slot<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>>`
#[inline]
pub unsafe fn f777_len(mut _0: T176_RefSlice) -> usize {
    let mut _1: usize;
    _1 = _0.f1;
    return _1;
}

/// `core::slice::sort::insertion::insertion_sort<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, core::slice::sort::order::ByKey<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, kongest::bbr3::delay::impl-Detector::on_ack::closure-1, core::time::Duration>, impl core::slice::sort::order::impl-Order-T-for-ByKey-a-T-F-K<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, core::time::Duration, kongest::bbr3::delay::impl-Detector::on_ack::closure-1, impl core::time::Duration::impl-Ord, impl core::ops::impl-Drop-for-T<core::time::Duration>, impl kongest::bbr3::delay::impl-Detector::on_ack::closure-1::FnMut>>`
pub unsafe fn f778_insertion_sort(mut _0: T118_MutSlice, mut _1: *mut u8) -> () {
    let mut _2: usize;
    let mut _3: usize;
    let mut _4: T117_RefSlice;
    let mut _5: bool;
    let mut _6: *mut u8;
    let mut _7: T118_MutSlice;
    let mut _9: T118_MutSlice;
    let mut _10: *mut u8;
    let mut _11: ();
    let mut _12: T177_generated_5515cc7a453fbe40;
    let mut _13: *mut u8;
    let mut _15: usize;
    _15 = _0.f1;
    _13 = _0.f0;
    _4 = T117_RefSlice { f0: _13, f1: _15 };
    _2 = f616_len(_4);
    _3 = 1usize;
    'b0: {
        'l1: loop {
            _5 = _3 < _2;
            if _5 {
                _3 = rt::Int::add(_3, 1usize);
                {
                    let mut storage = core::mem::MaybeUninit::<T177_generated_5515cc7a453fbe40>::uninit();
                    _6 = (&raw mut storage).cast::<u8>();
                    _15 = _0.f1;
                    _13 = _0.f0;
                    _7 = T118_MutSlice { f0: _13, f1: _15 };
                    _12 = f781_split_at_mut(_7, _3);
                    _6.cast::<T177_generated_5515cc7a453fbe40>().write(_12);
                    _10 = _1;
                    _15 = _6.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
                    _13 = rt::non_null(_6.cast::<*mut u8>().read());
                    _9 = T118_MutSlice { f0: _13, f1: _15 };
                    _11 = f822_insert_last(_9, _10);
                }
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `core::slice::sort::insertion::leading_run<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, core::slice::sort::order::ByKey<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, kongest::bbr3::delay::impl-Detector::on_ack::closure-1, core::time::Duration>, impl core::slice::sort::order::impl-Order-T-for-ByKey-a-T-F-K<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, core::time::Duration, kongest::bbr3::delay::impl-Detector::on_ack::closure-1, impl core::time::Duration::impl-Ord, impl core::ops::impl-Drop-for-T<core::time::Duration>, impl kongest::bbr3::delay::impl-Detector::on_ack::closure-1::FnMut>>`
pub unsafe fn f779_leading_run(mut _0: T118_MutSlice, mut _1: *mut u8) -> usize {
    let mut _2: usize;
    let mut _3: usize;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: T117_RefSlice;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: usize;
    let mut _11: *mut u8;
    let mut _12: usize;
    let mut _13: bool;
    let mut _14: bool;
    let mut _15: bool;
    let mut _17: *mut u8;
    let mut _18: *mut u8;
    let mut _19: usize;
    let mut _20: *mut u8;
    let mut _21: usize;
    let mut _22: *mut u8;
    let mut _23: T118_MutSlice;
    let mut _24: T118_MutSlice;
    let mut _25: ();
    let mut _26: T177_generated_5515cc7a453fbe40;
    let mut _27: *mut u8;
    let mut _29: usize;
    let mut _33: *mut u8;
    _29 = _0.f1;
    _27 = _0.f0;
    _6 = T117_RefSlice { f0: _27, f1: _29 };
    _3 = f616_len(_6);
    _10 = 1usize;
    _29 = _0.f1;
    _27 = _0.f0;
    _29 = rt::Int::sub(_29, _10);
    _29 = rt::Int::sub(_29, 1usize);
    _33 = _27.cast::<T114_generated_5515cc7a453fbe40>().wrapping_add(_10).cast::<u8>();
    _9 = _33;
    _12 = 0usize;
    _29 = _0.f1;
    _27 = _0.f0;
    _29 = rt::Int::sub(_29, _12);
    _29 = rt::Int::sub(_29, 1usize);
    _33 = _27.cast::<T114_generated_5515cc7a453fbe40>().wrapping_add(_12).cast::<u8>();
    _11 = _33;
    _8 = _1;
    _4 = f823_is_less_apart(_8, _9, _11);
    _5 = 2usize;
    'b0: {
        'l1: loop {
            _13 = _5 < _3;
            if _13 {
                _19 = _5;
                _29 = _0.f1;
                _27 = _0.f0;
                _29 = rt::Int::sub(_29, _19);
                _29 = rt::Int::sub(_29, 1usize);
                _33 = _27.cast::<T114_generated_5515cc7a453fbe40>().wrapping_add(_19).cast::<u8>();
                _18 = _33;
                _21 = rt::Int::sub(_5, 1usize);
                _29 = _0.f1;
                _27 = _0.f0;
                _29 = rt::Int::sub(_29, _21);
                _29 = rt::Int::sub(_29, 1usize);
                _33 = _27.cast::<T114_generated_5515cc7a453fbe40>().wrapping_add(_21).cast::<u8>();
                _20 = _33;
                _17 = _1;
                _15 = f824_is_less(_17, _18, _20);
                _14 = _15 != _4;
                if _14 {
                    break 'b0;
                }
                _5 = rt::Int::add(_5, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    if _4 {
        {
            let mut storage = core::mem::MaybeUninit::<T177_generated_5515cc7a453fbe40>::uninit();
            _22 = (&raw mut storage).cast::<u8>();
            _29 = _0.f1;
            _27 = _0.f0;
            _23 = T118_MutSlice { f0: _27, f1: _29 };
            _26 = f781_split_at_mut(_23, _5);
            _22.cast::<T177_generated_5515cc7a453fbe40>().write(_26);
            _29 = _22.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
            _27 = rt::non_null(_22.cast::<*mut u8>().read());
            _24 = T118_MutSlice { f0: _27, f1: _29 };
            _25 = f825_reverse(_24);
        }
    }
    _2 = _5;
    return _2;
}

/// `core::slice::sort::stable::partition<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, core::slice::sort::order::ByKey<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, kongest::bbr3::delay::impl-Detector::on_ack::closure-1, core::time::Duration>, impl core::slice::sort::order::impl-Order-T-for-ByKey-a-T-F-K<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, core::time::Duration, kongest::bbr3::delay::impl-Detector::on_ack::closure-1, impl core::time::Duration::impl-Ord, impl core::ops::impl-Drop-for-T<core::time::Duration>, impl kongest::bbr3::delay::impl-Detector::on_ack::closure-1::FnMut>>`
pub unsafe fn f780_partition(mut _0: T118_MutSlice, mut _1: T153_MutSlice, mut _2: *mut u8) -> usize {
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: T182_closure_1;
    let mut _6: T117_RefSlice;
    let mut _7: usize;
    let mut _8: T117_RefSlice;
    let mut _9: *mut u8;
    let mut _10: T118_MutSlice;
    let mut _11: *mut u8;
    let mut _13: usize;
    _13 = _0.f1;
    _11 = _0.f0;
    _6 = T117_RefSlice { f0: _11, f1: _13 };
    _13 = _0.f1;
    _11 = _0.f0;
    _8 = T117_RefSlice { f0: _11, f1: _13 };
    _7 = f616_len(_8);
    _9 = _2;
    _4 = f826_choose_pivot(_6, 0usize, _7, _9);
    _5 = T182_closure_1 { f0: _1, f1: _2, f2: _4 };
    _13 = _0.f1;
    _11 = _0.f0;
    _10 = T118_MutSlice { f0: _11, f1: _13 };
    _3 = f827_with_slots(_10, _5);
    return _3;
}

/// `core::slice::impl-MutSlice-a-T::split_at_mut<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>`
#[inline]
pub unsafe fn f781_split_at_mut(mut _0: T118_MutSlice, mut _1: usize) -> T177_generated_5515cc7a453fbe40 {
    let mut _2: T177_generated_5515cc7a453fbe40;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: T118_MutSlice;
    let mut _7: T118_MutSlice;
    let mut _8: T118_MutSlice;
    let mut _9: T118_MutSlice;
    let mut _10: *mut u8;
    let mut _11: usize;
    let mut _12: *mut u8;
    let mut _14: usize;
    _3 = _0.f0;
    _4 = _0.f1;
    _5 = f828_element(_3, _1);
    _7 = T118_MutSlice { f0: _3, f1: _1 };
    _14 = _7.f1;
    _12 = _7.f0;
    _6 = T118_MutSlice { f0: _12, f1: _14 };
    _10 = _5;
    _11 = rt::Int::sub(_4, _1);
    _9 = T118_MutSlice { f0: _10, f1: _11 };
    _14 = _9.f1;
    _12 = _9.f0;
    _8 = T118_MutSlice { f0: _12, f1: _14 };
    _2 = T177_generated_5515cc7a453fbe40 { f0: _6, f1: _8 };
    return _2;
}

/// `core::slice::sort::pivot::spend`
#[inline]
pub unsafe fn f782_spend(mut _0: usize) -> usize {
    let mut _1: usize;
    let mut _2: usize;
    _2 = rt::Int::div(_0, 4usize);
    _1 = rt::Int::mul(_2, 3usize);
    return _1;
}

/// `core::slice::sort::merge::merge<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, core::slice::sort::order::ByKey<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, kongest::bbr3::delay::impl-Detector::on_ack::closure-1, core::time::Duration>, impl core::slice::sort::order::impl-Order-T-for-ByKey-a-T-F-K<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, core::time::Duration, kongest::bbr3::delay::impl-Detector::on_ack::closure-1, impl core::time::Duration::impl-Ord, impl core::ops::impl-Drop-for-T<core::time::Duration>, impl kongest::bbr3::delay::impl-Detector::on_ack::closure-1::FnMut>>`
pub unsafe fn f783_merge(mut _0: T118_MutSlice, mut _1: usize, mut _2: T153_MutSlice, mut _3: *mut u8) -> () {
    let mut _4: T183_closure_1;
    let mut _5: T118_MutSlice;
    let mut _6: ();
    let mut _7: *mut u8;
    let mut _9: usize;
    _4 = T183_closure_1 { f0: _2, f1: _3, f2: _1 };
    _9 = _0.f1;
    _7 = _0.f0;
    _5 = T118_MutSlice { f0: _7, f1: _9 };
    _6 = f829_with_slots(_5, _4);
    return ();
}

/// `core::ops::impl-Drop-for-T::drop<kongest::bbr3::delay::impl-Detector::on_ack::closure-1>`
#[inline]
pub unsafe fn f784_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `core::cell::keyed_cell::Seen::impl-Drop::drop<core::slice::MutSlice<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>>`
#[inline]
pub unsafe fn f785_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `alloc::alloc::deallocate<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>`
pub unsafe fn f786_deallocate(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: usize;
    let mut _3: usize;
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: ();
    _3 = size_of::<T114_generated_5515cc7a453fbe40>();
    _2 = rt::Int::mul(_1, _3);
    _4 = _0;
    _5 = align_of::<T114_generated_5515cc7a453fbe40>();
    _6 = f602_deallocate_bytes(_4, _2, _5);
    return ();
}

/// `kongest::bbr3::delay::BURST_DELTA::constant-value`
pub static S41_constant_value: rt::Static<T1_Duration> = rt::Static::new(unsafe { T1_Duration { f0: 0u64, f1: 5000000u32 } });

/// `kongest::bbr3::delay::MAX_BURST::constant-value`
pub static S42_constant_value: rt::Static<T1_Duration> = rt::Static::new(unsafe { T1_Duration { f0: 0u64, f1: 100000000u32 } });

/// `alloc::vec::block::impl-Slots-T-2::new<kongest::bbr3::delay::Point>`
#[inline]
pub unsafe fn f787_new() -> T53_Slots {
    let mut _0: T53_Slots;
    let mut _1: usize;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    _1 = f830_dangling_address();
    _4 = core::ptr::without_provenance_mut::<u8>(0usize);
    _3 = _4.with_addr(_1);
    _2 = _3;
    _0 = T53_Slots { f0: _2, f1: 0usize };
    return _0;
}

/// `core::mem::replace<alloc::vec::block::Slots<kongest::bbr3::delay::Point>>`
#[inline]
pub unsafe fn f788_replace(mut _0: *mut u8, mut _1: T53_Slots) -> T53_Slots {
    let mut _2: T53_Slots;
    let mut _3: *mut u8;
    let mut _4: T53_Slots;
    let mut _5: *mut u8;
    let mut _6: ();
    _3 = _0;
    _5 = _3;
    _4 = _5.cast::<T53_Slots>().read();
    _3.cast::<T53_Slots>().write(_1);
    _6 = ();
    _2 = _4;
    return _2;
}

/// `std::collections::vec_deque::capacity::grown<kongest::bbr3::delay::Point>`
#[inline(never)]
pub unsafe fn f789_grown(mut _0: T53_Slots, mut _1: usize, mut _2: usize, mut _3: usize) -> T53_Slots {
    let mut _4: *mut u8;
    let mut _5: T53_Slots;
    let mut _6: usize;
    let mut _7: T53_Slots;
    let mut _8: T184_Option;
    let mut _9: T89_generated_7f443bcd057b90f4;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: *mut u8;
    let mut _13: usize;
    let mut _14: T53_Slots;
    let mut _15: *mut u8;
    let mut _16: ();
    let mut _20: u32;
    {
        let mut storage = core::mem::MaybeUninit::<T53_Slots>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _4.cast::<T53_Slots>().write(_0);
        'b0: {
            'b1: {
                _8 = f831_checked_add(_2, _3);
                _20 = rt::Enum::variant_of(&_8);
                match _20 as u32 {
                    1 => {
                    }
                    _ => {
                        break 'b1;
                    }
                }
                _6 = rt::field::<_, usize>(&_8, 1, rt::pick(4, 8));
                break 'b0;
            }
            _9 = f482_out_of_memory();
            rt::unreachable();
        }
        _12 = _4;
        _11 = f722_capacity(_12);
        _13 = f832_size_of();
        _10 = f833_next_capacity(_11, _6, _13);
        _7 = f493_with_capacity(_10);
        _14 = _7;
        _15 = _4;
        _16 = f834_move_to(_14, _15, _1, _2);
        _5 = _4.cast::<T53_Slots>().read();
        return _5;
    }
    rt::unreachable()
}

/// `core::slot::impl-Slot-T::put<kongest::bbr3::delay::Point>`
#[inline]
pub unsafe fn f790_put(mut _0: *mut u8, mut _1: T154_Point) -> () {
    let mut _2: *mut u8;
    let mut _3: ();
    _2 = _0;
    _2.cast::<T154_Point>().write(_1);
    _3 = ();
    return ();
}

/// `core::slot::impl-Slot-T-2::take<kongest::bbr3::delay::Point>`
#[inline]
pub unsafe fn f791_take(mut _0: *mut u8) -> T154_Point {
    let mut _1: T154_Point;
    let mut _2: *mut u8;
    _2 = _0;
    _1 = _2.cast::<T154_Point>().read();
    return _1;
}

/// `std::collections::vec_deque::iter::impl-VecDeque-T::iter<kongest::bbr3::delay::Point>`
#[inline]
pub unsafe fn f792_iter(mut _0: *mut u8) -> T167_Iter {
    let mut _1: T167_Iter;
    let mut _2: T150_RefSlice;
    let mut _3: T150_RefSlice;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: T151_generated_5515cc7a453fbe40;
    let mut _7: usize;
    let mut _8: T185_generated_5515cc7a453fbe40;
    let mut _9: T168_Iter;
    let mut _10: T168_Iter;
    {
        let mut storage = core::mem::MaybeUninit::<T185_generated_5515cc7a453fbe40>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _6 = f605_as_slices(_0);
        _7 = f606_len(_0);
        _8 = T185_generated_5515cc7a453fbe40 { f0: _6, f1: _7 };
        _5.cast::<T185_generated_5515cc7a453fbe40>().write(_8);
        _2 = _5.cast::<T150_RefSlice>().read();
        _3 = _5.wrapping_add(rt::pick(8, 16)).cast::<T150_RefSlice>().read();
        _4 = _5.wrapping_add(rt::pick(16, 32)).cast::<usize>().read();
    }
    _9 = f835_iter(_2);
    _10 = f835_iter(_3);
    _1 = T167_Iter { f0: _9, f1: _10 };
    return _1;
}

/// `core::slice::iter::impl-Iterator-for-Iter-a-T::next<kongest::bbr3::delay::Point>`
pub unsafe fn f793_next(mut _0: *mut u8) -> T91_Option {
    let mut _1: T91_Option;
    let mut _2: T150_RefSlice;
    let mut _3: usize;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: T91_Option;
    let mut _7: usize;
    let mut _8: *mut u8;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _12: usize;
    let mut _16: *mut u8;
    _2 = _0.cast::<T150_RefSlice>().read();
    _3 = _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _5 = _2.f1;
    _4 = _3 >= _5;
    if _4 {
        _6 = T91_Option::v0();
        return _6;
    }
    _7 = rt::Int::add(_3, 1usize);
    _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_7);
    _9 = _3;
    _12 = _2.f1;
    _10 = _2.f0;
    _12 = rt::Int::sub(_12, _9);
    _12 = rt::Int::sub(_12, 1usize);
    _16 = _10.cast::<T154_Point>().wrapping_add(_9).cast::<u8>();
    _8 = _16;
    _1 = T91_Option::v1(_8);
    return _1;
}

/// `core::slice::iter::Iter::impl-Drop::drop<kongest::bbr3::delay::Point>`
#[inline]
pub unsafe fn f794_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `core::ops::impl-Drop-for-T::drop<f64>`
#[inline]
pub unsafe fn f795_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `kongest::bbr3::delay::OVERUSE_TIME::constant-value`
pub static S43_constant_value: rt::Static<T1_Duration> = rt::Static::new(unsafe { T1_Duration { f0: 0u64, f1: 10000000u32 } });

/// `kongest::bbr3::delay::THRESHOLD_MAX_STEP`
#[inline]
pub unsafe fn f796_THRESHOLD_MAX_STEP() -> T1_Duration {
    let mut _0: T1_Duration;
    let mut _1: *mut u8;
    _1 = S44_constant_value.get();
    _0 = _1.cast::<T1_Duration>().read();
    return _0;
}

/// `kongest::bbr3::impl-Bbr3::is_inflight_too_high::closure-1::FnOnce::call_once`
pub unsafe fn f797_call_once(mut _0: T169_closure_1, mut _1: T158_generated_f8fa5e1c5000811a) -> bool {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: bool;
    {
        let mut storage = core::mem::MaybeUninit::<T169_closure_1>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<T169_closure_1>().write(_0);
        _3 = _2;
        _4 = f836_call(_3, _1);
        return _4;
    }
    rt::unreachable()
}

/// `core::ops::impl-Drop-for-T::drop<kongest::bbr3::impl-Bbr3::is_inflight_too_high::closure-1>`
#[inline]
pub unsafe fn f798_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `core::num::unsigned::dividing::impl-u64::div_euclid`
#[inline]
pub unsafe fn f799_div_euclid(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64;
    let mut _3: bool;
    let mut _4: T87_RefStr;
    let mut _5: *mut u8;
    let mut _6: T86_RefSlice;
    let mut _7: T89_generated_7f443bcd057b90f4;
    let mut _8: T88_Location;
    let mut _11: usize;
    _3 = _1 == 0u64;
    if _3 {
        _5 = S45_string_0.get();
        _11 = 25usize;
        _6 = T86_RefSlice { f0: _5, f1: _11 };
        _4 = T87_RefStr { f0: _6 };
        _8 = T88_Location::v0();
        _7 = f158_abort(_4, _8);
        rt::unreachable();
    }
    _2 = f837_over(_0, _1);
    return _2;
}

/// `rand_pcg::impl-Pcg32::next_u32`
pub unsafe fn f800_next_u32(mut _0: *mut u8) -> u32 {
    let mut _1: u32;
    let mut _2: u64;
    let mut _3: *mut u8;
    let mut _4: ();
    _2 = _0.cast::<u64>().read();
    _3 = _0;
    _4 = f339_step(_3);
    _1 = f485_permuted(_2);
    return _1;
}

/// `core::num::elementary::roots::normal_cbrt`
#[inline]
pub unsafe fn f801_normal_cbrt(mut _0: f64, mut _1: u64, mut _2: u64) -> f64 {
    let mut _3: f64;
    let mut _4: f64;
    let mut _5: f64;
    let mut _6: f64;
    let mut _7: f64;
    let mut _8: f64;
    let mut _9: f64;
    let mut _10: f64;
    let mut _11: f64;
    let mut _12: T186_generated_5515cc7a453fbe40;
    let mut _13: f64;
    let mut _14: f64;
    let mut _15: f64;
    let mut _16: f64;
    _12 = f838_cube_parts(_1, _2);
    _4 = _12.f0;
    _5 = _12.f1;
    _6 = _5 * _5;
    _7 = f839_mul_add(_5, f64::from_bits(0xbfbc71c71c71d305), f64::from_bits(0x3fd5555555555555));
    _8 = f839_mul_add(_5, f64::from_bits(0xbfa511e8c9ab3e19), f64::from_bits(0x3faf9add3c0dcad8));
    _13 = f839_mul_add(_5, f64::from_bits(0xbf980affd64cea3f), f64::from_bits(0x3f9ee710e8502251));
    _9 = f839_mul_add(_6, f64::from_bits(0x3f9378bf5a63dd75), _13);
    _14 = _6 * _6;
    _15 = f839_mul_add(_6, _8, _7);
    _10 = f839_mul_add(_14, _9, _15);
    _11 = f840_signed(_0, _4);
    _16 = _11 * _5;
    _3 = f839_mul_add(_16, _10, _11);
    return _3;
}

/// `core::num::impl-MaybeNan-f64::new`
#[inline]
pub unsafe fn f802_new(mut _0: f64) -> f64 {
    let mut _1: f64;
    _1 = _0 as f64;
    return _1;
}

/// `core::num::elementary::double::to_bits`
#[inline]
pub unsafe fn f803_to_bits(mut _0: f64) -> u64 {
    let mut _1: u64;
    let mut _2: bool;
    _2 = _0 == _0;
    if _2 {
        _1 = f342_to_bits(_0);
    } else {
        _1 = rt::Int::shl(32760u64, 48i32 as u64);
    }
    return _1;
}

/// `core::num::elementary::nearest::roots::rounds_above`
#[inline(always)]
pub unsafe fn f804_rounds_above(mut _0: T172_Root, mut _1: u64) -> bool {
    let mut _2: bool;
    let mut _3: u64;
    let mut _4: u64;
    let mut _5: u64;
    let mut _6: u64;
    let mut _7: u64;
    let mut _8: u64;
    let mut _12: u32;
    _12 = rt::Enum::variant_of(&_0);
    match _12 as u32 {
        0 => {
            _3 = rt::field::<_, u64>(&_0, 0, 8);
            _2 = f841_exceeds_cube(_3, _1);
        }
        1 => {
            _4 = rt::field::<_, u64>(&_0, 1, 8);
            _5 = rt::field::<_, u64>(&_0, 1, 16);
            _7 = rt::Int::mul(_1, 2u64);
            _6 = rt::Int::add(_7, 1u64);
            _8 = rt::Int::rem(_1, 2u64);
            _2 = f842_exceeds_square(_4, _5, _6, _8);
        }
        _ => {
            rt::unreachable();
        }
    }
    return _2;
}

/// `core::slice::from_raw_parts_mut<core::slot::Slot<kongest::bbr3::delay::Point>>`
#[inline]
pub unsafe fn f805_from_raw_parts_mut(mut _0: *mut u8, mut _1: usize) -> T173_MutSlice {
    let mut _2: T173_MutSlice;
    let mut _3: T173_MutSlice;
    let mut _4: usize;
    let mut _5: T173_MutSlice;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _9: usize;
    _4 = size_of::<[T147_Slot; 0]>();
    _6 = _0;
    _5 = T173_MutSlice { f0: _6, f1: _1 };
    _9 = _5.f1;
    _7 = _5.f0;
    _3 = T173_MutSlice { f0: _7, f1: _9 };
    _9 = _3.f1;
    _7 = _3.f0;
    _2 = T173_MutSlice { f0: _7, f1: _9 };
    return _2;
}

/// `core::mem::needs_drop<kongest::bbr3::delay::Point, impl core::ops::impl-Drop-for-T<kongest::bbr3::delay::Point>>`
#[inline]
pub unsafe fn f806_needs_drop() -> bool {
    let mut _0: bool;
    let mut _1: bool;
    _1 = f843_drops_nothing();
    _0 = !_1;
    return _0;
}

/// `core::slot::impl-Slot-T-2::clear<kongest::bbr3::delay::Point, impl core::ops::impl-Drop-for-T<kongest::bbr3::delay::Point>>`
#[inline]
pub unsafe fn f807_clear(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: ();
    let mut _3: *mut u8;
    _1 = _0;
    _3 = _1;
    _2 = f844_drop(_3);
    return ();
}

/// `alloc::alloc::deallocate<kongest::bbr3::delay::Point>`
pub unsafe fn f808_deallocate(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: usize;
    let mut _3: usize;
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: ();
    _3 = size_of::<T154_Point>();
    _2 = rt::Int::mul(_1, _3);
    _4 = _0;
    _5 = align_of::<T154_Point>();
    _6 = f602_deallocate_bytes(_4, _2, _5);
    return ();
}

/// `core::array::traits::defaults::closure-1::FnMut::call_mut<kongest::float::Bandwidth, 2, impl kongest::float::impl-Default-for-Bandwidth>`
pub unsafe fn f809_call_mut(mut _0: *mut u8, mut _1: T178_generated_f8fa5e1c5000811a) -> T32_Bandwidth {
    let mut _2: T32_Bandwidth;
    _2 = f845_default();
    return _2;
}

/// `core::array::following`
#[inline]
pub unsafe fn f810_following(mut _0: usize, mut _1: usize) -> usize {
    let mut _2: usize;
    _2 = rt::Int::add(_0, 1usize);
    return _2;
}

/// `core::slice::element<core::slot::Slot<kongest::bbr3::delay::Point>>`
#[inline]
pub unsafe fn f811_element(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: *mut u8;
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T147_Slot>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _8 = _3.with_addr(_4);
    _2 = _8;
    return _2;
}

/// `core::slice::views::empty_mut<kongest::bbr3::delay::Point>`
#[inline]
pub unsafe fn f812_empty_mut() -> T179_MutSlice {
    let mut _0: T179_MutSlice;
    let mut _1: T179_MutSlice;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: T179_MutSlice;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _9: usize;
    _3 = core::ptr::without_provenance_mut::<u8>(0usize);
    _4 = align_of::<[T154_Point; 0]>();
    _2 = _3.with_addr(_4);
    _6 = _2;
    _5 = T179_MutSlice { f0: _6, f1: 0usize };
    _9 = _5.f1;
    _7 = _5.f0;
    _1 = T179_MutSlice { f0: _7, f1: _9 };
    _9 = _1.f1;
    _7 = _1.f0;
    _0 = T179_MutSlice { f0: _7, f1: _9 };
    return _0;
}

/// `core::clone::copy_in_bulk<kongest::bbr3::delay::Point>`
#[inline]
pub unsafe fn f813_copy_in_bulk(mut _0: T173_MutSlice, mut _1: T150_RefSlice) -> bool {
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: usize;
    let mut _5: T161_RefSlice;
    let mut _6: usize;
    let mut _7: bool;
    let mut _8: usize;
    let mut _10: T173_MutSlice;
    let mut _11: T150_RefSlice;
    let mut _12: ();
    let mut _13: *mut u8;
    let mut _15: usize;
    _15 = _0.f1;
    _13 = _0.f0;
    _5 = T161_RefSlice { f0: _13, f1: _15 };
    _4 = f761_len(_5);
    _6 = f768_len(_1);
    _3 = _4 != _6;
    if _3 {
        return false;
    }
    _8 = f768_len(_1);
    _7 = _8 == 0usize;
    if _7 {
        return true;
    }
    _15 = _1.f1;
    _13 = _1.f0;
    _11 = T150_RefSlice { f0: _13, f1: _15 };
    _15 = _0.f1;
    _13 = _0.f0;
    _10 = T173_MutSlice { f0: _13, f1: _15 };
    _12 = f846_copy_from(_10, _11);
    _2 = true;
    return _2;
}

/// `alloc::vec::editing::impl-Vec-T-A::extend_from_slice::closure-1::FnOnce::call_once<kongest::bbr3::delay::Point, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl kongest::bbr3::delay::Point::impl-Clone>`
pub unsafe fn f814_call_once(mut _0: T162_closure_1, mut _1: T180_generated_f8fa5e1c5000811a) -> T148_Vec {
    let mut _2: *mut u8;
    let mut _3: T148_Vec;
    let mut _4: T148_Vec;
    let mut _5: T148_Vec;
    let mut _6: T150_RefSlice;
    let mut _7: *mut u8;
    let mut _9: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T162_closure_1>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<T162_closure_1>().write(_0);
        _3 = _1.f0;
        _5 = _3;
        _9 = _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
        _7 = rt::non_null(_2.cast::<*mut u8>().read());
        _6 = T150_RefSlice { f0: _7, f1: _9 };
        _4 = f847_with_clones(_5, _6);
        return _4;
    }
    rt::unreachable()
}

/// `alloc::vec::buffer::make_room<kongest::bbr3::delay::Point, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f815_make_room(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: bool;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    _3 = _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _4 = _0.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
    _6 = rt::Int::sub(_4, _3);
    _5 = _6 < _2;
    if _5 {
        _8 = size_of::<T154_Point>();
        _7 = f848_larger_capacity(_3, _4, _2, _8);
        _10 = rt::non_null(_0.cast::<*mut u8>().read());
        _9 = f849_grow_to(_1, _10, _4, _7);
        _0.cast::<*mut u8>().write(_9);
        _0.wrapping_add(rt::pick(4, 8)).cast::<usize>().write(_7);
    }
    return ();
}

/// `alloc::vec::clone_at<kongest::bbr3::delay::Point, impl kongest::bbr3::delay::Point::impl-Clone>`
#[inline]
pub unsafe fn f816_clone_at(mut _0: T150_RefSlice, mut _1: usize) -> T154_Point {
    let mut _2: T154_Point;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _7: usize;
    let mut _11: *mut u8;
    _4 = _1;
    _7 = _0.f1;
    _5 = _0.f0;
    _7 = rt::Int::sub(_7, _4);
    _7 = rt::Int::sub(_7, 1usize);
    _11 = _5.cast::<T154_Point>().wrapping_add(_4).cast::<u8>();
    _3 = _11;
    _2 = f850_clone(_3);
    return _2;
}

/// `alloc::vec::slot<kongest::bbr3::delay::Point>`
#[inline]
pub unsafe fn f817_slot(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T154_Point>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _2 = _3.with_addr(_4);
    return _2;
}

/// `core::slice::views::empty_mut<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>`
#[inline]
pub unsafe fn f818_empty_mut() -> T118_MutSlice {
    let mut _0: T118_MutSlice;
    let mut _1: T118_MutSlice;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: T118_MutSlice;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _9: usize;
    _3 = core::ptr::without_provenance_mut::<u8>(0usize);
    _4 = align_of::<[T114_generated_5515cc7a453fbe40; 0]>();
    _2 = _3.with_addr(_4);
    _6 = _2;
    _5 = T118_MutSlice { f0: _6, f1: 0usize };
    _9 = _5.f1;
    _7 = _5.f0;
    _1 = T118_MutSlice { f0: _7, f1: _9 };
    _9 = _1.f1;
    _7 = _1.f0;
    _0 = T118_MutSlice { f0: _7, f1: _9 };
    return _0;
}

/// `alloc::vec::editing::impl-Vec-T-A::extend_from_slice::closure-1::FnOnce::call_once<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::tuple::impl-Clone-for-A-B<core::time::Duration, kio::clock::Instant, impl core::time::Duration::impl-Clone, impl kio::clock::Instant::impl-Clone>>`
pub unsafe fn f819_call_once(mut _0: T164_closure_1, mut _1: T181_generated_f8fa5e1c5000811a) -> T56_Vec {
    let mut _2: *mut u8;
    let mut _3: T56_Vec;
    let mut _4: T56_Vec;
    let mut _5: T56_Vec;
    let mut _6: T117_RefSlice;
    let mut _7: *mut u8;
    let mut _9: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T164_closure_1>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<T164_closure_1>().write(_0);
        _3 = _1.f0;
        _5 = _3;
        _9 = _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
        _7 = rt::non_null(_2.cast::<*mut u8>().read());
        _6 = T117_RefSlice { f0: _7, f1: _9 };
        _4 = f851_with_clones(_5, _6);
        return _4;
    }
    rt::unreachable()
}

/// `alloc::vec::buffer::make_room<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f820_make_room(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: bool;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    _3 = _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _4 = _0.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
    _6 = rt::Int::sub(_4, _3);
    _5 = _6 < _2;
    if _5 {
        _8 = size_of::<T114_generated_5515cc7a453fbe40>();
        _7 = f848_larger_capacity(_3, _4, _2, _8);
        _10 = rt::non_null(_0.cast::<*mut u8>().read());
        _9 = f507_grow_to(_1, _10, _4, _7);
        _0.cast::<*mut u8>().write(_9);
        _0.wrapping_add(rt::pick(4, 8)).cast::<usize>().write(_7);
    }
    return ();
}

/// `alloc::vec::clone_at<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, impl core::tuple::impl-Clone-for-A-B<core::time::Duration, kio::clock::Instant, impl core::time::Duration::impl-Clone, impl kio::clock::Instant::impl-Clone>>`
#[inline]
pub unsafe fn f821_clone_at(mut _0: T117_RefSlice, mut _1: usize) -> T114_generated_5515cc7a453fbe40 {
    let mut _2: T114_generated_5515cc7a453fbe40;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _7: usize;
    let mut _11: *mut u8;
    _4 = _1;
    _7 = _0.f1;
    _5 = _0.f0;
    _7 = rt::Int::sub(_7, _4);
    _7 = rt::Int::sub(_7, 1usize);
    _11 = _5.cast::<T114_generated_5515cc7a453fbe40>().wrapping_add(_4).cast::<u8>();
    _3 = _11;
    _2 = f852_clone(_3);
    return _2;
}

/// `core::slice::sort::insertion::insert_last<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, core::slice::sort::order::ByKey<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, kongest::bbr3::delay::impl-Detector::on_ack::closure-1, core::time::Duration>, impl core::slice::sort::order::impl-Order-T-for-ByKey-a-T-F-K<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, core::time::Duration, kongest::bbr3::delay::impl-Detector::on_ack::closure-1, impl core::time::Duration::impl-Ord, impl core::ops::impl-Drop-for-T<core::time::Duration>, impl kongest::bbr3::delay::impl-Detector::on_ack::closure-1::FnMut>>`
#[inline]
pub unsafe fn f822_insert_last(mut _0: T118_MutSlice, mut _1: *mut u8) -> () {
    let mut _2: T187_closure_1;
    let mut _3: T118_MutSlice;
    let mut _4: ();
    let mut _5: *mut u8;
    let mut _7: usize;
    _2 = T187_closure_1 { f0: _1 };
    _7 = _0.f1;
    _5 = _0.f0;
    _3 = T118_MutSlice { f0: _5, f1: _7 };
    _4 = f853_with_slots(_3, _2);
    return ();
}

/// `core::slice::sort::pivot::is_less_apart<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, core::slice::sort::order::ByKey<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, kongest::bbr3::delay::impl-Detector::on_ack::closure-1, core::time::Duration>, impl core::slice::sort::order::impl-Order-T-for-ByKey-a-T-F-K<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, core::time::Duration, kongest::bbr3::delay::impl-Detector::on_ack::closure-1, impl core::time::Duration::impl-Ord, impl core::ops::impl-Drop-for-T<core::time::Duration>, impl kongest::bbr3::delay::impl-Detector::on_ack::closure-1::FnMut>>`
#[inline(never)]
pub unsafe fn f823_is_less_apart(mut _0: *mut u8, mut _1: *mut u8, mut _2: *mut u8) -> bool {
    let mut _3: bool;
    let mut _4: *mut u8;
    _4 = _0;
    _3 = f824_is_less(_4, _1, _2);
    return _3;
}

/// `core::slice::sort::order::impl-Order-T-for-ByKey-a-T-F-K::is_less<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, core::time::Duration, kongest::bbr3::delay::impl-Detector::on_ack::closure-1, impl core::time::Duration::impl-Ord, impl core::ops::impl-Drop-for-T<core::time::Duration>, impl kongest::bbr3::delay::impl-Detector::on_ack::closure-1::FnMut>`
#[inline]
pub unsafe fn f824_is_less(mut _0: *mut u8, mut _1: *mut u8, mut _2: *mut u8) -> bool {
    let mut _3: bool;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: T188_generated_5515cc7a453fbe40;
    let mut _7: T1_Duration;
    let mut _8: *mut u8;
    let mut _9: T121_generated_f8fa5e1c5000811a;
    let mut _10: T1_Duration;
    let mut _11: *mut u8;
    let mut _12: T121_generated_f8fa5e1c5000811a;
    let mut _13: T1_Duration;
    let mut _14: T1_Duration;
    let mut _15: *mut u8;
    let mut _16: *mut u8;
    let mut _17: *mut u8;
    let mut _21: ();
    {
        let mut storage = core::mem::MaybeUninit::<T1_Duration>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T1_Duration>::uninit();
            _5 = (&raw mut storage).cast::<u8>();
            _8 = _0;
            _9 = T121_generated_f8fa5e1c5000811a { f0: _1 };
            _7 = f854_call_mut(_8, _9);
            _11 = _0;
            _12 = T121_generated_f8fa5e1c5000811a { f0: _2 };
            _10 = f854_call_mut(_11, _12);
            _6 = T188_generated_5515cc7a453fbe40 { f0: _7, f1: _10 };
            _13 = _6.f0;
            _4.cast::<T1_Duration>().write(_13);
            _14 = _6.f1;
            _5.cast::<T1_Duration>().write(_14);
            _15 = _4;
            _16 = _5;
            _3 = f855_lt(_15, _16);
            _17 = _5;
            _21 = f559_drop(_17);
            _17 = _4;
            _21 = f559_drop(_17);
        }
    }
    return _3;
}

/// `core::slice::edit::impl-MutSlice-a-T::reverse<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>`
pub unsafe fn f825_reverse(mut _0: T118_MutSlice) -> () {
    let mut _1: usize;
    let mut _2: T117_RefSlice;
    let mut _3: T118_MutSlice;
    let mut _4: ();
    let mut _5: *mut u8;
    let mut _7: usize;
    _7 = _0.f1;
    _5 = _0.f0;
    _2 = T117_RefSlice { f0: _5, f1: _7 };
    _1 = f616_len(_2);
    _7 = _0.f1;
    _5 = _0.f0;
    _3 = T118_MutSlice { f0: _5, f1: _7 };
    _4 = f856_swap_ends(_3, _1);
    return ();
}

/// `core::slice::sort::pivot::choose_pivot<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, core::slice::sort::order::ByKey<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, kongest::bbr3::delay::impl-Detector::on_ack::closure-1, core::time::Duration>, impl core::slice::sort::order::impl-Order-T-for-ByKey-a-T-F-K<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, core::time::Duration, kongest::bbr3::delay::impl-Detector::on_ack::closure-1, impl core::time::Duration::impl-Ord, impl core::ops::impl-Drop-for-T<core::time::Duration>, impl kongest::bbr3::delay::impl-Detector::on_ack::closure-1::FnMut>>`
pub unsafe fn f826_choose_pivot(mut _0: T117_RefSlice, mut _1: usize, mut _2: usize, mut _3: *mut u8) -> usize {
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: bool;
    let mut _10: bool;
    let mut _11: bool;
    let mut _12: usize;
    let mut _13: usize;
    let mut _14: T189_generated_2ddfb47c19085556;
    let mut _15: usize;
    let mut _16: usize;
    let mut _17: usize;
    let mut _18: usize;
    let mut _19: bool;
    let mut _20: usize;
    let mut _21: T117_RefSlice;
    let mut _22: usize;
    let mut _23: usize;
    let mut _24: *mut u8;
    let mut _25: usize;
    let mut _26: T117_RefSlice;
    let mut _27: usize;
    let mut _28: usize;
    let mut _29: *mut u8;
    let mut _30: usize;
    let mut _31: T117_RefSlice;
    let mut _32: usize;
    let mut _33: usize;
    let mut _34: *mut u8;
    let mut _36: *mut u8;
    let mut _37: *mut u8;
    let mut _38: usize;
    let mut _39: *mut u8;
    let mut _40: usize;
    let mut _42: *mut u8;
    let mut _43: *mut u8;
    let mut _44: usize;
    let mut _45: *mut u8;
    let mut _46: usize;
    let mut _48: *mut u8;
    let mut _49: *mut u8;
    let mut _50: usize;
    let mut _51: *mut u8;
    let mut _52: usize;
    let mut _53: bool;
    let mut _54: bool;
    let mut _55: *mut u8;
    let mut _57: usize;
    let mut _61: *mut u8;
    _13 = rt::Int::sub(_2, _1);
    _5 = rt::Int::div(_13, 8usize);
    _16 = rt::Int::mul(4usize, _5);
    _15 = rt::Int::add(_1, _16);
    _18 = rt::Int::mul(7usize, _5);
    _17 = rt::Int::add(_1, _18);
    _14 = T189_generated_2ddfb47c19085556 { f0: _1, f1: _15, f2: _17 };
    _6 = _14.f0;
    _7 = _14.f1;
    _8 = _14.f2;
    _19 = _5 >= 8usize;
    if _19 {
        _57 = _0.f1;
        _55 = _0.f0;
        _21 = T117_RefSlice { f0: _55, f1: _57 };
        _22 = _6;
        _23 = rt::Int::add(_6, _5);
        _24 = _3;
        _20 = f826_choose_pivot(_21, _22, _23, _24);
        _6 = _20;
        _57 = _0.f1;
        _55 = _0.f0;
        _26 = T117_RefSlice { f0: _55, f1: _57 };
        _27 = _7;
        _28 = rt::Int::add(_7, _5);
        _29 = _3;
        _25 = f826_choose_pivot(_26, _27, _28, _29);
        _7 = _25;
        _57 = _0.f1;
        _55 = _0.f0;
        _31 = T117_RefSlice { f0: _55, f1: _57 };
        _32 = _8;
        _33 = rt::Int::add(_8, _5);
        _34 = _3;
        _30 = f826_choose_pivot(_31, _32, _33, _34);
        _8 = _30;
    }
    _38 = _7;
    _57 = _0.f1;
    _55 = _0.f0;
    _57 = rt::Int::sub(_57, _38);
    _57 = rt::Int::sub(_57, 1usize);
    _61 = _55.cast::<T114_generated_5515cc7a453fbe40>().wrapping_add(_38).cast::<u8>();
    _37 = _61;
    _40 = _6;
    _57 = _0.f1;
    _55 = _0.f0;
    _57 = rt::Int::sub(_57, _40);
    _57 = rt::Int::sub(_57, 1usize);
    _61 = _55.cast::<T114_generated_5515cc7a453fbe40>().wrapping_add(_40).cast::<u8>();
    _39 = _61;
    _36 = _3;
    _9 = f823_is_less_apart(_36, _37, _39);
    _44 = _8;
    _57 = _0.f1;
    _55 = _0.f0;
    _57 = rt::Int::sub(_57, _44);
    _57 = rt::Int::sub(_57, 1usize);
    _61 = _55.cast::<T114_generated_5515cc7a453fbe40>().wrapping_add(_44).cast::<u8>();
    _43 = _61;
    _46 = _6;
    _57 = _0.f1;
    _55 = _0.f0;
    _57 = rt::Int::sub(_57, _46);
    _57 = rt::Int::sub(_57, 1usize);
    _61 = _55.cast::<T114_generated_5515cc7a453fbe40>().wrapping_add(_46).cast::<u8>();
    _45 = _61;
    _42 = _3;
    _10 = f823_is_less_apart(_42, _43, _45);
    _50 = _8;
    _57 = _0.f1;
    _55 = _0.f0;
    _57 = rt::Int::sub(_57, _50);
    _57 = rt::Int::sub(_57, 1usize);
    _61 = _55.cast::<T114_generated_5515cc7a453fbe40>().wrapping_add(_50).cast::<u8>();
    _49 = _61;
    _52 = _7;
    _57 = _0.f1;
    _55 = _0.f0;
    _57 = rt::Int::sub(_57, _52);
    _57 = rt::Int::sub(_57, 1usize);
    _61 = _55.cast::<T114_generated_5515cc7a453fbe40>().wrapping_add(_52).cast::<u8>();
    _51 = _61;
    _48 = _3;
    _11 = f823_is_less_apart(_48, _49, _51);
    _53 = _9 == _11;
    if _53 {
        _12 = _7;
    } else {
        _12 = _8;
    }
    _54 = _9 == _10;
    if _54 {
        _4 = _12;
    } else {
        _4 = _6;
    }
    return _4;
}

/// `core::slice::slots::with_slots<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, usize, core::slice::sort::stable::partition::closure-1<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, core::slice::sort::order::ByKey<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, kongest::bbr3::delay::impl-Detector::on_ack::closure-1, core::time::Duration>, impl core::slice::sort::order::impl-Order-T-for-ByKey-a-T-F-K<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, core::time::Duration, kongest::bbr3::delay::impl-Detector::on_ack::closure-1, impl core::time::Duration::impl-Ord, impl core::ops::impl-Drop-for-T<core::time::Duration>, impl kongest::bbr3::delay::impl-Detector::on_ack::closure-1::FnMut>, core::slice::MutSlice<core::slot::Slot<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>>, non_null, usize>, impl core::slice::sort::stable::partition::closure-1::FnOnce<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, core::slice::sort::order::ByKey<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, kongest::bbr3::delay::impl-Detector::on_ack::closure-1, core::time::Duration>, impl core::slice::sort::order::impl-Order-T-for-ByKey-a-T-F-K<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, core::time::Duration, kongest::bbr3::delay::impl-Detector::on_ack::closure-1, impl core::time::Duration::impl-Ord, impl core::ops::impl-Drop-for-T<core::time::Duration>, impl kongest::bbr3::delay::impl-Detector::on_ack::closure-1::FnMut>>>`
#[inline]
pub unsafe fn f827_with_slots(mut _0: T118_MutSlice, mut _1: T182_closure_1) -> usize {
    let mut _2: usize;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: T182_closure_1;
    let mut _7: T153_MutSlice;
    let mut _8: T153_MutSlice;
    let mut _9: *mut u8;
    let mut _10: T190_generated_f8fa5e1c5000811a;
    let mut _11: *mut u8;
    let mut _13: usize;
    _3 = _0.f0;
    _4 = _0.f1;
    _5 = size_of::<[T165_Slot; 0]>();
    _6 = _1;
    _9 = _3;
    _8 = T153_MutSlice { f0: _9, f1: _4 };
    _13 = _8.f1;
    _11 = _8.f0;
    _7 = T153_MutSlice { f0: _11, f1: _13 };
    _10 = T190_generated_f8fa5e1c5000811a { f0: _7 };
    _2 = f857_call_once(_6, _10);
    return _2;
}

/// `core::slice::element<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>`
#[inline]
pub unsafe fn f828_element(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: *mut u8;
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T114_generated_5515cc7a453fbe40>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _8 = _3.with_addr(_4);
    _2 = _8;
    return _2;
}

/// `core::slice::slots::with_slots<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, (), core::slice::sort::merge::merge::closure-1<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, core::slice::sort::order::ByKey<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, kongest::bbr3::delay::impl-Detector::on_ack::closure-1, core::time::Duration>, impl core::slice::sort::order::impl-Order-T-for-ByKey-a-T-F-K<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, core::time::Duration, kongest::bbr3::delay::impl-Detector::on_ack::closure-1, impl core::time::Duration::impl-Ord, impl core::ops::impl-Drop-for-T<core::time::Duration>, impl kongest::bbr3::delay::impl-Detector::on_ack::closure-1::FnMut>, core::slice::MutSlice<core::slot::Slot<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>>, non_null, usize>, impl core::slice::sort::merge::merge::closure-1::FnOnce<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, core::slice::sort::order::ByKey<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, kongest::bbr3::delay::impl-Detector::on_ack::closure-1, core::time::Duration>, impl core::slice::sort::order::impl-Order-T-for-ByKey-a-T-F-K<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, core::time::Duration, kongest::bbr3::delay::impl-Detector::on_ack::closure-1, impl core::time::Duration::impl-Ord, impl core::ops::impl-Drop-for-T<core::time::Duration>, impl kongest::bbr3::delay::impl-Detector::on_ack::closure-1::FnMut>>>`
#[inline]
pub unsafe fn f829_with_slots(mut _0: T118_MutSlice, mut _1: T183_closure_1) -> () {
    let mut _2: ();
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: T183_closure_1;
    let mut _7: T153_MutSlice;
    let mut _8: T153_MutSlice;
    let mut _9: *mut u8;
    let mut _10: T190_generated_f8fa5e1c5000811a;
    let mut _11: *mut u8;
    let mut _13: usize;
    _3 = _0.f0;
    _4 = _0.f1;
    _5 = size_of::<[T165_Slot; 0]>();
    _6 = _1;
    _9 = _3;
    _8 = T153_MutSlice { f0: _9, f1: _4 };
    _13 = _8.f1;
    _11 = _8.f0;
    _7 = T153_MutSlice { f0: _11, f1: _13 };
    _10 = T190_generated_f8fa5e1c5000811a { f0: _7 };
    _2 = f858_call_once(_6, _10);
    return _2;
}

/// `alloc::vec::buffer::dangling_address<kongest::bbr3::delay::Point>`
#[inline]
pub unsafe fn f830_dangling_address() -> usize {
    let mut _0: usize;
    let mut _1: usize;
    let mut _2: bool;
    _1 = align_of::<T154_Point>();
    _2 = _1 < 16usize;
    if _2 {
        _0 = 16usize;
    } else {
        _0 = _1;
    }
    return _0;
}

/// `core::num::unsigned::arithmetic::impl-usize::checked_add`
#[inline]
pub unsafe fn f831_checked_add(mut _0: usize, mut _1: usize) -> T184_Option {
    let mut _2: T184_Option;
    let mut _3: bool;
    let mut _4: usize;
    let mut _5: usize;
    _4 = !_0;
    _3 = _1 > _4;
    if _3 {
        _2 = T184_Option::v0();
    } else {
        _5 = rt::Int::add(_0, _1);
        _2 = T184_Option::v1(_5);
    }
    return _2;
}

/// `core::mem::size_of<kongest::bbr3::delay::Point>`
#[inline]
pub unsafe fn f832_size_of() -> usize {
    let mut _0: usize;
    _0 = size_of::<T154_Point>();
    return _0;
}

/// `std::collections::vec_deque::capacity::next_capacity`
pub unsafe fn f833_next_capacity(mut _0: usize, mut _1: usize, mut _2: usize) -> usize {
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: bool;
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: usize;
    _5 = _2 == 1usize;
    if _5 {
        _4 = 8usize;
    } else {
        _6 = _2 <= 1024usize;
        if _6 {
            _4 = 4usize;
        } else {
            _4 = 1usize;
        }
    }
    _8 = f859_saturating_add(_0, _0);
    _7 = f333_max(_1, _8);
    _3 = f333_max(_7, _4);
    return _3;
}

/// `std::collections::vec_deque::capacity::move_to<kongest::bbr3::delay::Point>`
pub unsafe fn f834_move_to(mut _0: T53_Slots, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> () {
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: T173_MutSlice;
    let mut _7: *mut u8;
    let mut _9: T173_MutSlice;
    let mut _10: T173_MutSlice;
    let mut _11: *mut u8;
    let mut _12: T173_MutSlice;
    let mut _13: T53_Slots;
    let mut _14: *mut u8;
    let mut _16: usize;
    let mut _18: ();
    {
        let mut storage = core::mem::MaybeUninit::<T53_Slots>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _4.cast::<T53_Slots>().write(_0);
        _7 = _4;
        _6 = f753_as_mut_slice(_7);
        _11 = _1;
        _10 = f753_as_mut_slice(_11);
        _16 = _10.f1;
        _14 = _10.f0;
        _12 = T173_MutSlice { f0: _14, f1: _16 };
        _16 = _6.f1;
        _14 = _6.f0;
        _9 = T173_MutSlice { f0: _14, f1: _16 };
        _5 = f860_move_in(_9, 0usize, 0usize, _12, _2, _3);
        _13 = _4.cast::<T53_Slots>().read();
        _14 = _1;
        _18 = f689_drop(_14);
        _14.cast::<T53_Slots>().write(_13);
        return ();
    }
    rt::unreachable()
}

/// `core::slice::iter::impl-RefSlice-a-T::iter<kongest::bbr3::delay::Point>`
pub unsafe fn f835_iter(mut _0: T150_RefSlice) -> T168_Iter {
    let mut _1: T168_Iter;
    let mut _2: T150_RefSlice;
    let mut _3: *mut u8;
    let mut _5: usize;
    _5 = _0.f1;
    _3 = _0.f0;
    _2 = T150_RefSlice { f0: _3, f1: _5 };
    _1 = T168_Iter { f0: _2, f1: 0usize };
    return _1;
}

/// `kongest::bbr3::delay::THRESHOLD_MAX_STEP::constant-value`
pub static S44_constant_value: rt::Static<T1_Duration> = rt::Static::new(unsafe { T1_Duration { f0: 0u64, f1: 100000000u32 } });

/// `kongest::bbr3::impl-Bbr3::is_inflight_too_high::closure-1::Fn::call`
pub unsafe fn f836_call(mut _0: *mut u8, mut _1: T158_generated_f8fa5e1c5000811a) -> bool {
    let mut _2: T39_Sample;
    let mut _3: bool;
    _2 = _1.f0;
    _3 = f414_inflight_too_high(_2);
    return _3;
}

/// `core::num::unsigned::dividing::impl-u64::div_euclid::string-0`
pub static S45_string_0: rt::Static<[u8; 25]> = rt::Static::new(unsafe { *b"attempt to divide by zero" });

/// `core::num::unsigned::dividing::impl-u64-2::over`
#[inline]
pub unsafe fn f837_over(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64;
    _2 = rt::Int::div(_0, _1);
    return _2;
}

/// `core::num::elementary::roots::cube_parts`
#[inline]
pub unsafe fn f838_cube_parts(mut _0: u64, mut _1: u64) -> T186_generated_5515cc7a453fbe40 {
    let mut _2: T186_generated_5515cc7a453fbe40;
    let mut _3: u64;
    let mut _4: f64;
    let mut _5: f64;
    let mut _6: f64;
    let mut _7: T186_generated_5515cc7a453fbe40;
    let mut _8: u64;
    let mut _9: u64;
    let mut _10: u64;
    let mut _11: u64;
    let mut _12: f64;
    let mut _13: f64;
    let mut _14: u64;
    let mut _15: u64;
    let mut _16: u64;
    let mut _17: u64;
    let mut _18: f64;
    _3 = rt::Int::shr(_0, 47i32 as u64);
    _7 = f861_cube_row(_3);
    _4 = _7.f0;
    _5 = _7.f1;
    _10 = rt::Int::shl(1u64, 52i32 as u64);
    _9 = rt::Int::rem(_0, _10);
    _11 = rt::Int::shl(1023u64, 52i32 as u64);
    _8 = rt::Int::add(_9, _11);
    _6 = f862_from_bits(_8);
    _16 = rt::Int::div(_3, 96u64);
    _15 = rt::Int::add(_16, _1);
    _17 = rt::Int::shl(1u64, 52i32 as u64);
    _14 = rt::Int::mul(_15, _17);
    _13 = f862_from_bits(_14);
    _12 = _4 * _13;
    _18 = f839_mul_add(_6, _5, f64::from_bits(0xbff0000000000000));
    _2 = T186_generated_5515cc7a453fbe40 { f0: _12, f1: _18 };
    return _2;
}

/// `core::num::impl-MaybeNan-f64::mul_add`
#[inline]
pub unsafe fn f839_mul_add(mut _0: f64, mut _1: f64, mut _2: f64) -> f64 {
    let mut _3: f64;
    _3 = _0.mul_add(_1, _2);
    return _3;
}

/// `core::num::elementary::common::signed`
#[inline]
pub unsafe fn f840_signed(mut _0: f64, mut _1: f64) -> f64 {
    let mut _2: f64;
    let mut _3: f64;
    let mut _4: f64;
    _4 = f863_copysign(f64::from_bits(0x3ff0000000000000), _0);
    _3 = f802_new(_4);
    _2 = _3 * _1;
    return _2;
}

/// `core::num::elementary::nearest::roots::exceeds_cube`
#[inline(always)]
pub unsafe fn f841_exceeds_cube(mut _0: u64, mut _1: u64) -> bool {
    let mut _2: bool;
    let mut _3: u64;
    let mut _4: u64;
    let mut _5: u64;
    let mut _6: u64;
    let mut _7: *mut u8;
    let mut _8: T113_generated_5515cc7a453fbe40;
    let mut _9: T113_generated_5515cc7a453fbe40;
    let mut _10: u64;
    let mut _11: u64;
    let mut _12: T191_generated_5515cc7a453fbe40;
    let mut _13: bool;
    let mut _14: u64;
    let mut _15: u64;
    let mut _16: u64;
    let mut _17: u64;
    let mut _18: u64;
    let mut _19: u64;
    let mut _20: u64;
    let mut _21: u64;
    let mut _22: u64;
    let mut _23: u64;
    {
        let mut storage = core::mem::MaybeUninit::<T191_generated_5515cc7a453fbe40>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        _8 = f864_digits_and_twos(_0);
        _11 = rt::Int::mul(_1, 2u64);
        _10 = rt::Int::add(_11, 1u64);
        _9 = f864_digits_and_twos(_10);
        _12 = T191_generated_5515cc7a453fbe40 { f0: _8, f1: _9 };
        _7.cast::<T191_generated_5515cc7a453fbe40>().write(_12);
        _3 = _7.cast::<u64>().read();
        _4 = _7.wrapping_add(8).cast::<u64>().read();
        _5 = _7.wrapping_add(16).cast::<u64>().read();
        _6 = _7.wrapping_add(24).cast::<u64>().read();
    }
    _14 = rt::Int::add(_4, 2150u64);
    _16 = rt::Int::mul(3u64, _6);
    _15 = rt::Int::add(_16, 104u64);
    _13 = _14 < _15;
    if _13 {
        return false;
    }
    _18 = f865_high_cube(_5);
    _21 = rt::Int::add(_4, 2150u64);
    _23 = rt::Int::mul(3u64, _6);
    _22 = rt::Int::add(_23, 104u64);
    _20 = rt::Int::sub(_21, _22);
    _19 = Ord::min(_20, 63u64);
    _17 = rt::Int::shr(_18, _19 as u64);
    _2 = _17 < _3;
    return _2;
}

/// `core::num::elementary::nearest::roots::exceeds_square`
#[inline(always)]
pub unsafe fn f842_exceeds_square(mut _0: u64, mut _1: u64, mut _2: u64, mut _3: u64) -> bool {
    let mut _4: bool;
    let mut _5: u64;
    let mut _6: u64;
    let mut _7: u64;
    let mut _8: u64;
    let mut _9: u64;
    let mut _10: u64;
    let mut _11: u128;
    let mut _12: u64;
    let mut _13: *mut u8;
    let mut _14: T113_generated_5515cc7a453fbe40;
    let mut _15: T113_generated_5515cc7a453fbe40;
    let mut _16: T191_generated_5515cc7a453fbe40;
    let mut _17: T113_generated_5515cc7a453fbe40;
    let mut _18: bool;
    let mut _19: bool;
    let mut _20: u64;
    let mut _21: bool;
    let mut _22: u128;
    let mut _23: u128;
    let mut _24: u128;
    let mut _25: u64;
    let mut _26: u64;
    let mut _27: bool;
    let mut _28: u128;
    let mut _29: u128;
    let mut _30: u128;
    {
        let mut storage = core::mem::MaybeUninit::<T191_generated_5515cc7a453fbe40>::uninit();
        _13 = (&raw mut storage).cast::<u8>();
        _14 = f864_digits_and_twos(_0);
        _15 = f864_digits_and_twos(_1);
        _16 = T191_generated_5515cc7a453fbe40 { f0: _14, f1: _15 };
        _13.cast::<T191_generated_5515cc7a453fbe40>().write(_16);
        _5 = _13.cast::<u64>().read();
        _6 = _13.wrapping_add(8).cast::<u64>().read();
        _7 = _13.wrapping_add(16).cast::<u64>().read();
        _8 = _13.wrapping_add(24).cast::<u64>().read();
    }
    _17 = f864_digits_and_twos(_2);
    _9 = _17.f0;
    _10 = _17.f1;
    'b0: {
        'b1: {
            'b2: {
                'b3: {
                    _18 = _10 < _6;
                    if _18 {
                    } else {
                        break 'b3;
                    }
                    break 'b2;
                }
                _20 = rt::Int::add(_6, 1u64);
                _19 = _10 > _20;
                if _19 {
                } else {
                    break 'b1;
                }
            }
            _21 = _10 < _6;
            return _21;
        }
    }
    _23 = f866_product(_7, _7);
    _24 = _3 as u128;
    _22 = rt::Int::add(_23, _24);
    _26 = rt::Int::sub(_6, _8);
    _25 = rt::Int::mul(2u64, _26);
    _11 = f867_halved(_22, _25);
    _27 = _10 > _6;
    if _27 {
        _12 = rt::Int::mul(_9, 2u64);
    } else {
        _12 = _9;
    }
    _28 = f866_product(_12, _12);
    _30 = f866_product(_5, _5);
    _29 = rt::Int::add(_30, _11);
    _4 = _28 < _29;
    return _4;
}

/// `core::ops::impl-Drop-for-T::drops_nothing<kongest::bbr3::delay::Point>`
#[inline]
pub unsafe fn f843_drops_nothing() -> bool {
    let mut _0: bool;
    _0 = true;
    return _0;
}

/// `core::ops::impl-Drop-for-T::drop<kongest::bbr3::delay::Point>`
#[inline]
pub unsafe fn f844_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `kongest::float::impl-Default-for-Bandwidth::default`
pub unsafe fn f845_default() -> T32_Bandwidth {
    let mut _0: T32_Bandwidth;
    _0 = f195_ZERO();
    return _0;
}

/// `core::slice::slots::copy_from<kongest::bbr3::delay::Point>`
#[inline]
pub unsafe fn f846_copy_from(mut _0: T173_MutSlice, mut _1: T150_RefSlice) -> () {
    let mut _2: *mut u8;
    let mut _3: usize;
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: ();
    _5 = size_of::<[T154_Point; 0]>();
    _2 = _0.f0;
    _3 = _0.f1;
    _4 = _1.f0;
    _6 = _2;
    _7 = _4;
    _9 = size_of::<T154_Point>();
    _8 = rt::Int::mul(_3, _9);
    _10 = core::ptr::copy_nonoverlapping::<u8>(_7, _6, _8);
    return ();
}

/// `alloc::vec::editing::with_clones<kongest::bbr3::delay::Point, alloc::alloc::Global, impl kongest::bbr3::delay::Point::impl-Clone, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f847_with_clones(mut _0: T148_Vec, mut _1: T150_RefSlice) -> T148_Vec {
    let mut _2: *mut u8;
    let mut _3: T148_Vec;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: T148_Vec;
    let mut _9: T192_Vec;
    let mut _11: *mut u8;
    let mut _12: usize;
    let mut _13: ();
    let mut _14: bool;
    let mut _15: *mut u8;
    let mut _16: T173_MutSlice;
    let mut _17: *mut u8;
    let mut _18: T173_MutSlice;
    let mut _20: T173_MutSlice;
    let mut _21: T150_RefSlice;
    let mut _22: T194_generated_5515cc7a453fbe40;
    let mut _23: T148_Vec;
    let mut _24: T192_Vec;
    let mut _25: T192_Vec;
    let mut _26: T148_Vec;
    let mut _28: *mut u8;
    let mut _29: T150_RefSlice;
    let mut _30: ();
    let mut _31: *mut u8;
    let mut _33: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T148_Vec>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<T148_Vec>().write(_0);
        {
            let mut storage = core::mem::MaybeUninit::<T192_Vec>::uninit();
            _5 = (&raw mut storage).cast::<u8>();
            {
                let mut storage = core::mem::MaybeUninit::<T148_Vec>::uninit();
                _6 = (&raw mut storage).cast::<u8>();
                _7 = _2;
                _4 = f702_len(_7);
                _8 = _2.cast::<T148_Vec>().read();
                _9 = f868_into_slots(_8);
                _5.cast::<T192_Vec>().write(_9);
                _12 = f768_len(_1);
                _11 = _5;
                _13 = f869_add_slots(_11, _12);
                {
                    let mut storage = core::mem::MaybeUninit::<T194_generated_5515cc7a453fbe40>::uninit();
                    _15 = (&raw mut storage).cast::<u8>();
                    _17 = _5;
                    _16 = f870_deref_mut(_17);
                    _33 = _16.f1;
                    _31 = _16.f0;
                    _18 = T173_MutSlice { f0: _31, f1: _33 };
                    _22 = f871_split_at_mut(_18, _4);
                    _15.cast::<T194_generated_5515cc7a453fbe40>().write(_22);
                    _33 = _1.f1;
                    _31 = _1.f0;
                    _21 = T150_RefSlice { f0: _31, f1: _33 };
                    _33 = _15.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
                    _31 = rt::non_null(_15.wrapping_add(rt::pick(8, 16)).cast::<*mut u8>().read());
                    _20 = T173_MutSlice { f0: _31, f1: _33 };
                    _14 = f872_clone_in_bulk(_20, _21);
                }
                if _14 {
                    _24 = _5.cast::<T192_Vec>().read();
                    _23 = f873_into_values(_24);
                    return _23;
                }
                _25 = _5.cast::<T192_Vec>().read();
                _26 = f874_first_values(_25, _4);
                _6.cast::<T148_Vec>().write(_26);
                _33 = _1.f1;
                _31 = _1.f0;
                _29 = T150_RefSlice { f0: _31, f1: _33 };
                _28 = _6;
                _30 = f701_append_clones(_28, _29);
                _3 = _6.cast::<T148_Vec>().read();
            }
        }
        return _3;
    }
    rt::unreachable()
}

/// `alloc::vec::buffer::larger_capacity`
pub unsafe fn f848_larger_capacity(mut _0: usize, mut _1: usize, mut _2: usize, mut _3: usize) -> usize {
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: T184_Option;
    let mut _7: T89_generated_7f443bcd057b90f4;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: usize;
    let mut _14: u32;
    'b0: {
        'b1: {
            _6 = f831_checked_add(_0, _2);
            _14 = rt::Enum::variant_of(&_6);
            match _14 as u32 {
                1 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _5 = rt::field::<_, usize>(&_6, 1, rt::pick(4, 8));
            break 'b0;
        }
        _7 = f482_out_of_memory();
        rt::unreachable();
    }
    _9 = f859_saturating_add(_1, _1);
    _8 = f333_max(_5, _9);
    _10 = f332_least_capacity(_3);
    _4 = f333_max(_8, _10);
    return _4;
}

/// `alloc::vec::buffer::grow_to<kongest::bbr3::delay::Point, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f849_grow_to(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> *mut u8 {
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: T15_Global;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _14: T15_Global;
    _5 = size_of::<T154_Point>();
    _6 = align_of::<T154_Point>();
    {
        let mut storage = core::mem::MaybeUninit::<T15_Global>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        _9 = _0;
        _10 = _9.cast::<T15_Global>().read();
        _7.cast::<T15_Global>().write(_10);
        _11 = _7;
        _12 = _1;
        _8 = f334_resize_or_abort(_11, _12, _2, _3, _5, _6);
        _14 = _7.cast::<T15_Global>().read();
        _0.cast::<T15_Global>().write(_14);
        _13 = ();
        _4 = _8;
    }
    return _4;
}

/// `kongest::bbr3::delay::Point::impl-Clone::clone`
#[inline]
pub unsafe fn f850_clone(mut _0: *mut u8) -> T154_Point {
    let mut _1: T154_Point;
    _1 = _0.cast::<T154_Point>().read();
    return _1;
}

/// `alloc::vec::editing::with_clones<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, alloc::alloc::Global, impl core::tuple::impl-Clone-for-A-B<core::time::Duration, kio::clock::Instant, impl core::time::Duration::impl-Clone, impl kio::clock::Instant::impl-Clone>, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f851_with_clones(mut _0: T56_Vec, mut _1: T117_RefSlice) -> T56_Vec {
    let mut _2: *mut u8;
    let mut _3: T56_Vec;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: T56_Vec;
    let mut _9: T195_Vec;
    let mut _11: *mut u8;
    let mut _12: usize;
    let mut _13: ();
    let mut _14: bool;
    let mut _15: *mut u8;
    let mut _16: T153_MutSlice;
    let mut _17: *mut u8;
    let mut _18: T153_MutSlice;
    let mut _20: T153_MutSlice;
    let mut _21: T117_RefSlice;
    let mut _22: T197_generated_5515cc7a453fbe40;
    let mut _23: T56_Vec;
    let mut _24: T195_Vec;
    let mut _25: T195_Vec;
    let mut _26: T56_Vec;
    let mut _28: *mut u8;
    let mut _29: T117_RefSlice;
    let mut _30: ();
    let mut _31: *mut u8;
    let mut _33: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T56_Vec>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<T56_Vec>().write(_0);
        {
            let mut storage = core::mem::MaybeUninit::<T195_Vec>::uninit();
            _5 = (&raw mut storage).cast::<u8>();
            {
                let mut storage = core::mem::MaybeUninit::<T56_Vec>::uninit();
                _6 = (&raw mut storage).cast::<u8>();
                _7 = _2;
                _4 = f610_len(_7);
                _8 = _2.cast::<T56_Vec>().read();
                _9 = f875_into_slots(_8);
                _5.cast::<T195_Vec>().write(_9);
                _12 = f616_len(_1);
                _11 = _5;
                _13 = f876_add_slots(_11, _12);
                {
                    let mut storage = core::mem::MaybeUninit::<T197_generated_5515cc7a453fbe40>::uninit();
                    _15 = (&raw mut storage).cast::<u8>();
                    _17 = _5;
                    _16 = f877_deref_mut(_17);
                    _33 = _16.f1;
                    _31 = _16.f0;
                    _18 = T153_MutSlice { f0: _31, f1: _33 };
                    _22 = f878_split_at_mut(_18, _4);
                    _15.cast::<T197_generated_5515cc7a453fbe40>().write(_22);
                    _33 = _1.f1;
                    _31 = _1.f0;
                    _21 = T117_RefSlice { f0: _31, f1: _33 };
                    _33 = _15.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
                    _31 = rt::non_null(_15.wrapping_add(rt::pick(8, 16)).cast::<*mut u8>().read());
                    _20 = T153_MutSlice { f0: _31, f1: _33 };
                    _14 = f879_clone_in_bulk(_20, _21);
                }
                if _14 {
                    _24 = _5.cast::<T195_Vec>().read();
                    _23 = f880_into_values(_24);
                    return _23;
                }
                _25 = _5.cast::<T195_Vec>().read();
                _26 = f881_first_values(_25, _4);
                _6.cast::<T56_Vec>().write(_26);
                _33 = _1.f1;
                _31 = _1.f0;
                _29 = T117_RefSlice { f0: _31, f1: _33 };
                _28 = _6;
                _30 = f707_append_clones(_28, _29);
                _3 = _6.cast::<T56_Vec>().read();
            }
        }
        return _3;
    }
    rt::unreachable()
}

/// `core::tuple::impl-Clone-for-A-B::clone<core::time::Duration, kio::clock::Instant, impl core::time::Duration::impl-Clone, impl kio::clock::Instant::impl-Clone>`
#[inline]
pub unsafe fn f852_clone(mut _0: *mut u8) -> T114_generated_5515cc7a453fbe40 {
    let mut _1: *mut u8;
    let mut _2: T1_Duration;
    let mut _3: *mut u8;
    let mut _4: T4_Instant;
    let mut _5: T114_generated_5515cc7a453fbe40;
    _1 = _0;
    _2 = f217_clone(_1);
    _3 = _0.wrapping_add(16);
    _4 = f298_clone(_3);
    _5 = T114_generated_5515cc7a453fbe40 { f0: _2, f1: _4 };
    return _5;
}

/// `core::slice::slots::with_slots<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, (), core::slice::sort::insertion::insert_last::closure-1<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, core::slice::sort::order::ByKey<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, kongest::bbr3::delay::impl-Detector::on_ack::closure-1, core::time::Duration>, impl core::slice::sort::order::impl-Order-T-for-ByKey-a-T-F-K<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, core::time::Duration, kongest::bbr3::delay::impl-Detector::on_ack::closure-1, impl core::time::Duration::impl-Ord, impl core::ops::impl-Drop-for-T<core::time::Duration>, impl kongest::bbr3::delay::impl-Detector::on_ack::closure-1::FnMut>, non_null>, impl core::slice::sort::insertion::insert_last::closure-1::FnOnce<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, core::slice::sort::order::ByKey<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, kongest::bbr3::delay::impl-Detector::on_ack::closure-1, core::time::Duration>, impl core::slice::sort::order::impl-Order-T-for-ByKey-a-T-F-K<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, core::time::Duration, kongest::bbr3::delay::impl-Detector::on_ack::closure-1, impl core::time::Duration::impl-Ord, impl core::ops::impl-Drop-for-T<core::time::Duration>, impl kongest::bbr3::delay::impl-Detector::on_ack::closure-1::FnMut>>>`
#[inline]
pub unsafe fn f853_with_slots(mut _0: T118_MutSlice, mut _1: T187_closure_1) -> () {
    let mut _2: ();
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: T187_closure_1;
    let mut _7: T153_MutSlice;
    let mut _8: T153_MutSlice;
    let mut _9: *mut u8;
    let mut _10: T190_generated_f8fa5e1c5000811a;
    let mut _11: *mut u8;
    let mut _13: usize;
    _3 = _0.f0;
    _4 = _0.f1;
    _5 = size_of::<[T165_Slot; 0]>();
    _6 = _1;
    _9 = _3;
    _8 = T153_MutSlice { f0: _9, f1: _4 };
    _13 = _8.f1;
    _11 = _8.f0;
    _7 = T153_MutSlice { f0: _11, f1: _13 };
    _10 = T190_generated_f8fa5e1c5000811a { f0: _7 };
    _2 = f882_call_once(_6, _10);
    return _2;
}

/// `kongest::bbr3::delay::impl-Detector::on_ack::closure-1::FnMut::call_mut`
pub unsafe fn f854_call_mut(mut _0: *mut u8, mut _1: T121_generated_f8fa5e1c5000811a) -> T1_Duration {
    let mut _2: T1_Duration;
    let mut _3: T1_Duration;
    let mut _4: *mut u8;
    _4 = _1.f0;
    _2 = _4.cast::<T1_Duration>().read();
    _3 = _2;
    return _3;
}

/// `core::cmp::PartialOrd::lt<core::time::Duration, impl core::time::Duration::impl-PartialOrd>`
#[inline]
pub unsafe fn f855_lt(mut _0: *mut u8, mut _1: *mut u8) -> bool {
    let mut _2: bool;
    let mut _3: *mut u8;
    let mut _4: T106_Option;
    let mut _8: u32;
    {
        let mut storage = core::mem::MaybeUninit::<T106_Option>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        _4 = f544_partial_cmp(_0, _1);
        _3.cast::<T106_Option>().write(_4);
        'b0: {
            'b1: {
                _8 = <T106_Option as rt::Enum>::variant(_3, true);
                match _8 as u32 {
                    1 => {
                    }
                    _ => {
                        break 'b1;
                    }
                }
                _8 = <T107_Ordering as rt::Enum>::variant(_3, true);
                match _8 as u32 {
                    0 => {
                    }
                    _ => {
                        break 'b1;
                    }
                }
                _2 = true;
                break 'b0;
            }
            'b2: {
                _2 = false;
                break 'b0;
            }
        }
    }
    return _2;
}

/// `core::slice::edit::impl-MutSlice-a-T::swap_ends<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>`
#[inline]
pub unsafe fn f856_swap_ends(mut _0: T118_MutSlice, mut _1: usize) -> () {
    let mut _2: usize;
    let mut _3: T118_MutSlice;
    let mut _4: T118_MutSlice;
    let mut _5: usize;
    let mut _6: T177_generated_5515cc7a453fbe40;
    let mut _8: T118_MutSlice;
    let mut _9: usize;
    let mut _10: bool;
    let mut _11: *mut u8;
    let mut _12: usize;
    let mut _13: *mut u8;
    let mut _14: usize;
    let mut _15: usize;
    let mut _16: ();
    let mut _17: *mut u8;
    let mut _19: usize;
    let mut _23: *mut u8;
    _2 = rt::Int::div(_1, 2usize);
    _9 = rt::Int::sub(_1, _2);
    _19 = _0.f1;
    _17 = _0.f0;
    _8 = T118_MutSlice { f0: _17, f1: _19 };
    _6 = f781_split_at_mut(_8, _9);
    _3 = _6.f0;
    _4 = _6.f1;
    _5 = 0usize;
    'b0: {
        'l1: loop {
            _10 = _5 < _2;
            if _10 {
                _12 = _5;
                _19 = _3.f1;
                _17 = _3.f0;
                _19 = rt::Int::sub(_19, _12);
                _19 = rt::Int::sub(_19, 1usize);
                _23 = _17.cast::<T114_generated_5515cc7a453fbe40>().wrapping_add(_12).cast::<u8>();
                _11 = _23;
                _15 = rt::Int::sub(_2, 1usize);
                _14 = rt::Int::sub(_15, _5);
                _19 = _4.f1;
                _17 = _4.f0;
                _19 = rt::Int::sub(_19, _14);
                _19 = rt::Int::sub(_19, 1usize);
                _23 = _17.cast::<T114_generated_5515cc7a453fbe40>().wrapping_add(_14).cast::<u8>();
                _13 = _23;
                _16 = f883_swap(_11, _13);
                _5 = rt::Int::add(_5, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `core::slice::sort::stable::partition::closure-1::FnOnce::call_once<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, core::slice::sort::order::ByKey<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, kongest::bbr3::delay::impl-Detector::on_ack::closure-1, core::time::Duration>, impl core::slice::sort::order::impl-Order-T-for-ByKey-a-T-F-K<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, core::time::Duration, kongest::bbr3::delay::impl-Detector::on_ack::closure-1, impl core::time::Duration::impl-Ord, impl core::ops::impl-Drop-for-T<core::time::Duration>, impl kongest::bbr3::delay::impl-Detector::on_ack::closure-1::FnMut>>`
pub unsafe fn f857_call_once(mut _0: T182_closure_1, mut _1: T190_generated_f8fa5e1c5000811a) -> usize {
    let mut _2: T153_MutSlice;
    let mut _3: usize;
    let mut _4: T153_MutSlice;
    let mut _5: *mut u8;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: usize;
    let mut _11: T198_generated_5515cc7a453fbe40;
    let mut _12: T153_MutSlice;
    let mut _13: *mut u8;
    let mut _14: T176_RefSlice;
    let mut _15: usize;
    let mut _16: *mut u8;
    let mut _17: T114_generated_5515cc7a453fbe40;
    let mut _18: T189_generated_2ddfb47c19085556;
    let mut _19: bool;
    let mut _20: usize;
    let mut _21: bool;
    let mut _22: T114_generated_5515cc7a453fbe40;
    let mut _23: bool;
    let mut _25: *mut u8;
    let mut _26: *mut u8;
    let mut _27: *mut u8;
    let mut _28: *mut u8;
    let mut _29: usize;
    let mut _30: usize;
    let mut _31: *mut u8;
    let mut _32: *mut u8;
    let mut _33: *mut u8;
    let mut _34: usize;
    let mut _35: *mut u8;
    let mut _36: usize;
    let mut _37: *mut u8;
    let mut _38: ();
    let mut _39: usize;
    let mut _40: usize;
    let mut _41: bool;
    let mut _42: bool;
    let mut _43: bool;
    let mut _44: T114_generated_5515cc7a453fbe40;
    let mut _46: *mut u8;
    let mut _47: *mut u8;
    let mut _48: *mut u8;
    let mut _49: usize;
    let mut _50: *mut u8;
    let mut _51: usize;
    let mut _52: *mut u8;
    let mut _53: *mut u8;
    let mut _54: *mut u8;
    let mut _55: usize;
    let mut _56: *mut u8;
    let mut _57: usize;
    let mut _58: *mut u8;
    let mut _59: ();
    let mut _60: usize;
    let mut _61: usize;
    let mut _62: bool;
    let mut _63: usize;
    let mut _64: *mut u8;
    let mut _65: ();
    let mut _66: T114_generated_5515cc7a453fbe40;
    let mut _68: T153_MutSlice;
    let mut _70: T153_MutSlice;
    let mut _71: usize;
    let mut _72: usize;
    let mut _73: ();
    let mut _74: *mut u8;
    let mut _76: usize;
    let mut _80: *mut u8;
    _2 = _1.f0;
    {
        let mut storage = core::mem::MaybeUninit::<T114_generated_5515cc7a453fbe40>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        _12 = _0.f0;
        _13 = _0.f1;
        _11 = T198_generated_5515cc7a453fbe40 { f0: _12, f1: _13 };
        _4 = _11.f0;
        _5 = _11.f1;
        _76 = _2.f1;
        _74 = _2.f0;
        _14 = T176_RefSlice { f0: _74, f1: _76 };
        _6 = f777_len(_14);
        _15 = _0.f2;
        _76 = _2.f1;
        _74 = _2.f0;
        _76 = rt::Int::sub(_76, _15);
        _76 = rt::Int::sub(_76, 1usize);
        _80 = _74.cast::<T165_Slot>().wrapping_add(_15).cast::<u8>();
        _16 = _80;
        _17 = f884_take(_16);
        _7.cast::<T114_generated_5515cc7a453fbe40>().write(_17);
        _18 = T189_generated_2ddfb47c19085556 { f0: 0usize, f1: 0usize, f2: 0usize };
        _8 = _18.f0;
        _9 = _18.f1;
        _10 = _18.f2;
        'b0: {
            'l1: loop {
                _20 = _0.f2;
                _19 = _10 < _20;
                if _19 {
                    _26 = _7;
                    _29 = _10;
                    _76 = _2.f1;
                    _74 = _2.f0;
                    _76 = rt::Int::sub(_76, _29);
                    _76 = rt::Int::sub(_76, 1usize);
                    _80 = _74.cast::<T165_Slot>().wrapping_add(_29).cast::<u8>();
                    _28 = _80;
                    _27 = f885_get(_28);
                    _25 = _5;
                    _23 = f824_is_less(_25, _26, _27);
                    _21 = !_23;
                    _30 = _10;
                    _76 = _2.f1;
                    _74 = _2.f0;
                    _76 = rt::Int::sub(_76, _30);
                    _76 = rt::Int::sub(_76, 1usize);
                    _80 = _74.cast::<T165_Slot>().wrapping_add(_30).cast::<u8>();
                    _31 = _80;
                    _22 = f884_take(_31);
                    _34 = _8;
                    _76 = _2.f1;
                    _74 = _2.f0;
                    _76 = rt::Int::sub(_76, _34);
                    _76 = rt::Int::sub(_76, 1usize);
                    _80 = _74.cast::<T165_Slot>().wrapping_add(_34).cast::<u8>();
                    _33 = _80;
                    _36 = _9;
                    _76 = _4.f1;
                    _74 = _4.f0;
                    _76 = rt::Int::sub(_76, _36);
                    _76 = rt::Int::sub(_76, 1usize);
                    _80 = _74.cast::<T165_Slot>().wrapping_add(_36).cast::<u8>();
                    _35 = _80;
                    _32 = f886_either(_21, _33, _35);
                    _37 = _32;
                    _38 = f887_put(_37, _22);
                    _39 = _21 as usize;
                    _8 = rt::Int::add(_8, _39);
                    _41 = !_21;
                    _40 = _41 as usize;
                    _9 = rt::Int::add(_9, _40);
                    _10 = rt::Int::add(_10, 1usize);
                } else {
                    break 'b0;
                }
            }
        }
        _10 = rt::Int::add(_10, 1usize);
        'b2: {
            'l3: loop {
                _42 = _10 < _6;
                if _42 {
                    _49 = _10;
                    _76 = _2.f1;
                    _74 = _2.f0;
                    _76 = rt::Int::sub(_76, _49);
                    _76 = rt::Int::sub(_76, 1usize);
                    _80 = _74.cast::<T165_Slot>().wrapping_add(_49).cast::<u8>();
                    _48 = _80;
                    _47 = f885_get(_48);
                    _50 = _7;
                    _46 = _5;
                    _43 = f824_is_less(_46, _47, _50);
                    _51 = _10;
                    _76 = _2.f1;
                    _74 = _2.f0;
                    _76 = rt::Int::sub(_76, _51);
                    _76 = rt::Int::sub(_76, 1usize);
                    _80 = _74.cast::<T165_Slot>().wrapping_add(_51).cast::<u8>();
                    _52 = _80;
                    _44 = f884_take(_52);
                    _55 = _8;
                    _76 = _2.f1;
                    _74 = _2.f0;
                    _76 = rt::Int::sub(_76, _55);
                    _76 = rt::Int::sub(_76, 1usize);
                    _80 = _74.cast::<T165_Slot>().wrapping_add(_55).cast::<u8>();
                    _54 = _80;
                    _57 = _9;
                    _76 = _4.f1;
                    _74 = _4.f0;
                    _76 = rt::Int::sub(_76, _57);
                    _76 = rt::Int::sub(_76, 1usize);
                    _80 = _74.cast::<T165_Slot>().wrapping_add(_57).cast::<u8>();
                    _56 = _80;
                    _53 = f886_either(_43, _54, _56);
                    _58 = _53;
                    _59 = f887_put(_58, _44);
                    _60 = _43 as usize;
                    _8 = rt::Int::add(_8, _60);
                    _62 = !_43;
                    _61 = _62 as usize;
                    _9 = rt::Int::add(_9, _61);
                    _10 = rt::Int::add(_10, 1usize);
                } else {
                    break 'b2;
                }
            }
        }
        _63 = _8;
        _76 = _2.f1;
        _74 = _2.f0;
        _76 = rt::Int::sub(_76, _63);
        _76 = rt::Int::sub(_76, 1usize);
        _80 = _74.cast::<T165_Slot>().wrapping_add(_63).cast::<u8>();
        _64 = _80;
        _66 = _7.cast::<T114_generated_5515cc7a453fbe40>().read();
        _65 = f887_put(_64, _66);
        _71 = rt::Int::add(_8, 1usize);
        _72 = _9;
        _76 = _4.f1;
        _74 = _4.f0;
        _68 = T153_MutSlice { f0: _74, f1: _76 };
        _76 = _2.f1;
        _74 = _2.f0;
        _70 = T153_MutSlice { f0: _74, f1: _76 };
        _73 = f888_move_run(_68, 0usize, _70, _71, _72);
        _3 = _8;
    }
    return _3;
}

/// `core::slice::sort::merge::merge::closure-1::FnOnce::call_once<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, core::slice::sort::order::ByKey<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, kongest::bbr3::delay::impl-Detector::on_ack::closure-1, core::time::Duration>, impl core::slice::sort::order::impl-Order-T-for-ByKey-a-T-F-K<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, core::time::Duration, kongest::bbr3::delay::impl-Detector::on_ack::closure-1, impl core::time::Duration::impl-Ord, impl core::ops::impl-Drop-for-T<core::time::Duration>, impl kongest::bbr3::delay::impl-Detector::on_ack::closure-1::FnMut>>`
pub unsafe fn f858_call_once(mut _0: T183_closure_1, mut _1: T190_generated_f8fa5e1c5000811a) -> () {
    let mut _2: T153_MutSlice;
    let mut _3: T153_MutSlice;
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: T198_generated_5515cc7a453fbe40;
    let mut _10: T153_MutSlice;
    let mut _11: *mut u8;
    let mut _12: T176_RefSlice;
    let mut _14: T153_MutSlice;
    let mut _16: T153_MutSlice;
    let mut _17: ();
    let mut _18: usize;
    let mut _19: T189_generated_2ddfb47c19085556;
    let mut _20: usize;
    let mut _21: bool;
    let mut _22: bool;
    let mut _23: bool;
    let mut _24: usize;
    let mut _25: bool;
    let mut _26: T114_generated_5515cc7a453fbe40;
    let mut _28: *mut u8;
    let mut _29: *mut u8;
    let mut _30: *mut u8;
    let mut _31: usize;
    let mut _32: *mut u8;
    let mut _33: *mut u8;
    let mut _34: usize;
    let mut _35: *mut u8;
    let mut _36: *mut u8;
    let mut _37: usize;
    let mut _38: *mut u8;
    let mut _39: usize;
    let mut _40: *mut u8;
    let mut _41: usize;
    let mut _42: *mut u8;
    let mut _43: ();
    let mut _44: usize;
    let mut _45: bool;
    let mut _46: usize;
    let mut _48: T153_MutSlice;
    let mut _49: usize;
    let mut _51: T153_MutSlice;
    let mut _52: usize;
    let mut _53: usize;
    let mut _54: ();
    let mut _55: usize;
    let mut _56: *mut u8;
    let mut _58: usize;
    let mut _62: *mut u8;
    _2 = _1.f0;
    _10 = _0.f0;
    _11 = _0.f1;
    _9 = T198_generated_5515cc7a453fbe40 { f0: _10, f1: _11 };
    _3 = _9.f0;
    _4 = _9.f1;
    _58 = _2.f1;
    _56 = _2.f0;
    _12 = T176_RefSlice { f0: _56, f1: _58 };
    _5 = f777_len(_12);
    _58 = _2.f1;
    _56 = _2.f0;
    _14 = T153_MutSlice { f0: _56, f1: _58 };
    _58 = _3.f1;
    _56 = _3.f0;
    _16 = T153_MutSlice { f0: _56, f1: _58 };
    _18 = _0.f2;
    _17 = f888_move_run(_14, 0usize, _16, 0usize, _18);
    _20 = _0.f2;
    _19 = T189_generated_2ddfb47c19085556 { f0: 0usize, f1: _20, f2: 0usize };
    _6 = _19.f0;
    _7 = _19.f1;
    _8 = _19.f2;
    'b0: {
        'l1: loop {
            _24 = _0.f2;
            _22 = _6 < _24;
            _23 = _7 < _5;
            _21 = _22 & _23;
            if _21 {
                _31 = _7;
                _58 = _2.f1;
                _56 = _2.f0;
                _58 = rt::Int::sub(_58, _31);
                _58 = rt::Int::sub(_58, 1usize);
                _62 = _56.cast::<T165_Slot>().wrapping_add(_31).cast::<u8>();
                _30 = _62;
                _29 = f885_get(_30);
                _34 = _6;
                _58 = _3.f1;
                _56 = _3.f0;
                _58 = rt::Int::sub(_58, _34);
                _58 = rt::Int::sub(_58, 1usize);
                _62 = _56.cast::<T165_Slot>().wrapping_add(_34).cast::<u8>();
                _33 = _62;
                _32 = f885_get(_33);
                _28 = _4;
                _25 = f824_is_less(_28, _29, _32);
                _37 = _7;
                _58 = _2.f1;
                _56 = _2.f0;
                _58 = rt::Int::sub(_58, _37);
                _58 = rt::Int::sub(_58, 1usize);
                _62 = _56.cast::<T165_Slot>().wrapping_add(_37).cast::<u8>();
                _36 = _62;
                _39 = _6;
                _58 = _3.f1;
                _56 = _3.f0;
                _58 = rt::Int::sub(_58, _39);
                _58 = rt::Int::sub(_58, 1usize);
                _62 = _56.cast::<T165_Slot>().wrapping_add(_39).cast::<u8>();
                _38 = _62;
                _35 = f886_either(_25, _36, _38);
                _40 = _35;
                _26 = f884_take(_40);
                _41 = _8;
                _58 = _2.f1;
                _56 = _2.f0;
                _58 = rt::Int::sub(_58, _41);
                _58 = rt::Int::sub(_58, 1usize);
                _62 = _56.cast::<T165_Slot>().wrapping_add(_41).cast::<u8>();
                _42 = _62;
                _43 = f887_put(_42, _26);
                _45 = !_25;
                _44 = _45 as usize;
                _6 = rt::Int::add(_6, _44);
                _46 = _25 as usize;
                _7 = rt::Int::add(_7, _46);
                _8 = rt::Int::add(_8, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    _49 = _6;
    _52 = _8;
    _55 = _0.f2;
    _53 = rt::Int::sub(_55, _6);
    _58 = _3.f1;
    _56 = _3.f0;
    _48 = T153_MutSlice { f0: _56, f1: _58 };
    _58 = _2.f1;
    _56 = _2.f0;
    _51 = T153_MutSlice { f0: _56, f1: _58 };
    _54 = f888_move_run(_48, _49, _51, _52, _53);
    return ();
}

/// `core::num::unsigned::arithmetic::impl-usize::saturating_add`
#[inline]
pub unsafe fn f859_saturating_add(mut _0: usize, mut _1: usize) -> usize {
    let mut _2: usize;
    _2 = _0.saturating_add(_1);
    return _2;
}

/// `std::collections::vec_deque::ring::move_in<kongest::bbr3::delay::Point>`
pub unsafe fn f860_move_in(mut _0: T173_MutSlice, mut _1: usize, mut _2: usize, mut _3: T173_MutSlice, mut _4: usize, mut _5: usize) -> usize {
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: T199_generated_5515cc7a453fbe40;
    let mut _11: usize;
    let mut _12: T161_RefSlice;
    let mut _13: usize;
    let mut _14: T161_RefSlice;
    let mut _15: bool;
    let mut _16: usize;
    let mut _17: usize;
    let mut _18: usize;
    let mut _19: usize;
    let mut _20: usize;
    let mut _21: usize;
    let mut _22: usize;
    let mut _23: usize;
    let mut _25: T173_MutSlice;
    let mut _26: T173_MutSlice;
    let mut _27: ();
    let mut _28: *mut u8;
    let mut _30: usize;
    _30 = _0.f1;
    _28 = _0.f0;
    _12 = T161_RefSlice { f0: _28, f1: _30 };
    _11 = f761_len(_12);
    _30 = _3.f1;
    _28 = _3.f0;
    _14 = T161_RefSlice { f0: _28, f1: _30 };
    _13 = f761_len(_14);
    _10 = T199_generated_5515cc7a453fbe40 { f0: _11, f1: _13 };
    _7 = _10.f0;
    _8 = _10.f1;
    _9 = 0usize;
    'b0: {
        'l1: loop {
            _15 = _9 < _5;
            if _15 {
                _16 = f723_position(_8, _4, _9);
                _19 = rt::Int::add(_2, _9);
                _17 = f723_position(_7, _1, _19);
                _20 = rt::Int::sub(_5, _9);
                _22 = rt::Int::sub(_8, _16);
                _23 = rt::Int::sub(_7, _17);
                _21 = f762_least(_22, _23);
                _18 = f762_least(_20, _21);
                _30 = _3.f1;
                _28 = _3.f0;
                _26 = T173_MutSlice { f0: _28, f1: _30 };
                _30 = _0.f1;
                _28 = _0.f0;
                _25 = T173_MutSlice { f0: _28, f1: _30 };
                _27 = f889_move_piece(_25, _17, _26, _16, _18);
                _9 = rt::Int::add(_9, _18);
            } else {
                break 'b0;
            }
        }
    }
    _6 = rt::Int::add(_2, _5);
    return _6;
}

/// `core::num::elementary::tables::cube::cube_row`
#[inline]
pub unsafe fn f861_cube_row(mut _0: u64) -> T186_generated_5515cc7a453fbe40 {
    let mut _1: T186_generated_5515cc7a453fbe40;
    let mut _2: f64;
    let mut _3: f64;
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: u64;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: usize;
    let mut _11: f64;
    let mut _12: f64;
    let mut _19: *mut u8;
    let mut _20: *mut u8;
    _4 = f890_CUBE_ROOTS();
    _6 = rt::Int::rem(_0, 96u64);
    _5 = rt::exact!(_6, u64, usize);
    _7 = 0usize;
    _8 = 1usize;
    _9 = 0usize;
    _19 = _4.cast::<[f64; 2]>().wrapping_add(_5).cast::<u8>();
    _20 = _19.cast::<f64>().wrapping_add(_9).cast::<u8>();
    _2 = _20.cast::<f64>().read();
    _10 = 1usize;
    _19 = _4.cast::<[f64; 2]>().wrapping_add(_5).cast::<u8>();
    _20 = _19.cast::<f64>().wrapping_add(_10).cast::<u8>();
    _3 = _20.cast::<f64>().read();
    _11 = f802_new(_2);
    _12 = f802_new(_3);
    _1 = T186_generated_5515cc7a453fbe40 { f0: _11, f1: _12 };
    return _1;
}

/// `core::num::elementary::double::from_bits`
#[inline]
pub unsafe fn f862_from_bits(mut _0: u64) -> f64 {
    let mut _1: f64;
    let mut _2: f64;
    _2 = f343_from_bits(_0);
    _1 = f802_new(_2);
    return _1;
}

/// `core::num::floats::impl-f64::copysign`
#[inline]
pub unsafe fn f863_copysign(mut _0: f64, mut _1: f64) -> f64 {
    let mut _2: f64;
    _2 = _0.copysign(_1);
    return _2;
}

/// `core::num::elementary::nearest::marks::digits_and_twos`
pub unsafe fn f864_digits_and_twos(mut _0: u64) -> T113_generated_5515cc7a453fbe40 {
    let mut _1: T113_generated_5515cc7a453fbe40;
    let mut _2: u64;
    let mut _3: u64;
    let mut _4: bool;
    let mut _5: u64;
    let mut _6: u64;
    _2 = rt::Int::div(_0, 9007199254740992u64);
    _4 = _2 > 0u64;
    if _4 {
        _3 = rt::Int::sub(_2, 1u64);
    } else {
        _3 = 0u64;
    }
    _6 = rt::Int::mul(_3, 9007199254740992u64);
    _5 = rt::Int::sub(_0, _6);
    _1 = T113_generated_5515cc7a453fbe40 { f0: _5, f1: _3 };
    return _1;
}

/// `core::num::elementary::nearest::roots::high_cube`
#[inline(always)]
pub unsafe fn f865_high_cube(mut _0: u64) -> u64 {
    let mut _1: u64;
    let mut _2: u128;
    let mut _3: u128;
    let mut _4: u128;
    let mut _5: T200_generated_5515cc7a453fbe40;
    let mut _6: u128;
    let mut _7: u64;
    let mut _8: u128;
    let mut _9: u128;
    let mut _10: u64;
    let mut _11: u128;
    let mut _12: u128;
    let mut _13: u128;
    _2 = f866_product(_0, _0);
    _8 = rt::Int::shr(_2, 64i32 as u64);
    _7 = rt::exact!(_8, u128, u64);
    _6 = f866_product(_7, _0);
    _10 = _2 as u64;
    _9 = f866_product(_10, _0);
    _5 = T200_generated_5515cc7a453fbe40 { a0: [], f0: _6, a1: [], f1: _9 };
    _3 = _5.f0;
    _4 = _5.f1;
    _13 = rt::Int::shr(_4, 64i32 as u64);
    _12 = rt::Int::add(_3, _13);
    _11 = rt::Int::shr(_12, 40i32 as u64);
    _1 = rt::exact!(_11, u128, u64);
    return _1;
}

/// `core::num::elementary::nearest::roots::product`
#[inline(always)]
pub unsafe fn f866_product(mut _0: u64, mut _1: u64) -> u128 {
    let mut _2: u128;
    let mut _3: u128;
    let mut _4: u128;
    _3 = _0 as u128;
    _4 = _1 as u128;
    _2 = rt::Int::mul(_3, _4);
    return _2;
}

/// `core::num::elementary::nearest::roots::halved`
#[inline(always)]
pub unsafe fn f867_halved(mut _0: u128, mut _1: u64) -> u128 {
    let mut _2: u128;
    let mut _3: bool;
    let mut _4: u128;
    let mut _5: u128;
    let mut _6: u64;
    _3 = _0 == 0u128;
    if _3 {
        return 0u128;
    }
    _5 = rt::Int::sub(_0, 1u128);
    _6 = Ord::min(_1, 127u64);
    _4 = rt::Int::shr(_5, _6 as u64);
    _2 = rt::Int::add(_4, 1u128);
    return _2;
}

/// `alloc::vec::slots::impl-Vec-T-A::into_slots<kongest::bbr3::delay::Point, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f868_into_slots(mut _0: T148_Vec) -> T192_Vec {
    let mut _1: *mut u8;
    let mut _2: T192_Vec;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: T15_Global;
    let mut _7: T149_Header;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: ();
    let mut _11: T148_Vec;
    let mut _12: usize;
    let mut _13: T193_Header;
    let mut _14: *mut u8;
    {
        let mut storage = core::mem::MaybeUninit::<T148_Vec>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<T148_Vec>().write(_0);
        _8 = _1;
        _7 = _8.cast::<T149_Header>().read();
        _3 = _7.f0;
        _4 = _7.f1;
        _5 = _7.f2;
        _9 = _1.wrapping_add(rt::pick(12, 24));
        _6 = _9.cast::<T15_Global>().read();
        _11 = _1.cast::<T148_Vec>().read();
        _10 = ();
        _12 = size_of::<T147_Slot>();
        _14 = _3;
        _13 = T193_Header { f0: _14, f1: _4, f2: _5 };
        _2 = T192_Vec { f0: _13, f1: _6 };
        return _2;
    }
    rt::unreachable()
}

/// `alloc::vec::slots::impl-Vec-Slot-T-A::add_slots<kongest::bbr3::delay::Point, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f869_add_slots(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: ();
    let mut _6: usize;
    let mut _7: usize;
    _3 = _0;
    _2 = _3;
    _4 = _0.wrapping_add(rt::pick(12, 24));
    _5 = f891_make_room(_2, _4, _1);
    _6 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _7 = rt::Int::add(_6, _1);
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_7);
    return ();
}

/// `alloc::vec::impl-DerefSliceMut-for-Vec-T-A::deref_mut<core::slot::Slot<kongest::bbr3::delay::Point>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f870_deref_mut(mut _0: *mut u8) -> T173_MutSlice {
    let mut _1: T173_MutSlice;
    let mut _2: T173_MutSlice;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T173_MutSlice;
    let mut _6: T173_MutSlice;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _12: usize;
    _4 = _0;
    _3 = _4;
    _8 = rt::non_null(_3.cast::<*mut u8>().read());
    _7 = _8;
    _9 = _3.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _6 = f805_from_raw_parts_mut(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T173_MutSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T173_MutSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T173_MutSlice { f0: _10, f1: _12 };
    return _1;
}

/// `core::slice::impl-MutSlice-a-T::split_at_mut<core::slot::Slot<kongest::bbr3::delay::Point>>`
#[inline]
pub unsafe fn f871_split_at_mut(mut _0: T173_MutSlice, mut _1: usize) -> T194_generated_5515cc7a453fbe40 {
    let mut _2: T194_generated_5515cc7a453fbe40;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: T173_MutSlice;
    let mut _7: T173_MutSlice;
    let mut _8: T173_MutSlice;
    let mut _9: T173_MutSlice;
    let mut _10: *mut u8;
    let mut _11: usize;
    let mut _12: *mut u8;
    let mut _14: usize;
    _3 = _0.f0;
    _4 = _0.f1;
    _5 = f811_element(_3, _1);
    _7 = T173_MutSlice { f0: _3, f1: _1 };
    _14 = _7.f1;
    _12 = _7.f0;
    _6 = T173_MutSlice { f0: _12, f1: _14 };
    _10 = _5;
    _11 = rt::Int::sub(_4, _1);
    _9 = T173_MutSlice { f0: _10, f1: _11 };
    _14 = _9.f1;
    _12 = _9.f0;
    _8 = T173_MutSlice { f0: _12, f1: _14 };
    _2 = T194_generated_5515cc7a453fbe40 { f0: _6, f1: _8 };
    return _2;
}

/// `core::slice::slots::clone_in_bulk<kongest::bbr3::delay::Point, impl kongest::bbr3::delay::Point::impl-Clone>`
#[inline]
pub unsafe fn f872_clone_in_bulk(mut _0: T173_MutSlice, mut _1: T150_RefSlice) -> bool {
    let mut _2: bool;
    let mut _4: T173_MutSlice;
    let mut _5: T150_RefSlice;
    let mut _6: *mut u8;
    let mut _8: usize;
    _8 = _1.f1;
    _6 = _1.f0;
    _5 = T150_RefSlice { f0: _6, f1: _8 };
    _8 = _0.f1;
    _6 = _0.f0;
    _4 = T173_MutSlice { f0: _6, f1: _8 };
    _2 = f766_clone_in_bulk(_4, _5);
    return _2;
}

/// `alloc::vec::slots::impl-Vec-Slot-T-A::into_values<kongest::bbr3::delay::Point, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f873_into_values(mut _0: T192_Vec) -> T148_Vec {
    let mut _1: *mut u8;
    let mut _2: T148_Vec;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: T15_Global;
    let mut _7: T193_Header;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: ();
    let mut _11: T192_Vec;
    let mut _12: usize;
    let mut _13: T149_Header;
    let mut _14: *mut u8;
    {
        let mut storage = core::mem::MaybeUninit::<T192_Vec>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<T192_Vec>().write(_0);
        _8 = _1;
        _7 = _8.cast::<T193_Header>().read();
        _3 = _7.f0;
        _4 = _7.f1;
        _5 = _7.f2;
        _9 = _1.wrapping_add(rt::pick(12, 24));
        _6 = _9.cast::<T15_Global>().read();
        _11 = _1.cast::<T192_Vec>().read();
        _10 = ();
        _12 = size_of::<T147_Slot>();
        _14 = _3;
        _13 = T149_Header { f0: _14, f1: _4, f2: _5 };
        _2 = T148_Vec { f0: _13, f1: _6 };
        return _2;
    }
    rt::unreachable()
}

/// `alloc::vec::gap::first_values<kongest::bbr3::delay::Point, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f874_first_values(mut _0: T192_Vec, mut _1: usize) -> T148_Vec {
    let mut _2: *mut u8;
    let mut _3: T148_Vec;
    let mut _4: *mut u8;
    let mut _5: ();
    let mut _6: T192_Vec;
    {
        let mut storage = core::mem::MaybeUninit::<T192_Vec>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<T192_Vec>().write(_0);
        _4 = _2;
        _5 = f892_set_slot_count(_4, _1);
        _6 = _2.cast::<T192_Vec>().read();
        _3 = f873_into_values(_6);
        return _3;
    }
    rt::unreachable()
}

/// `alloc::vec::slots::impl-Vec-T-A::into_slots<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f875_into_slots(mut _0: T56_Vec) -> T195_Vec {
    let mut _1: *mut u8;
    let mut _2: T195_Vec;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: T15_Global;
    let mut _7: T57_Header;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: ();
    let mut _11: T56_Vec;
    let mut _12: usize;
    let mut _13: T196_Header;
    let mut _14: *mut u8;
    {
        let mut storage = core::mem::MaybeUninit::<T56_Vec>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<T56_Vec>().write(_0);
        _8 = _1;
        _7 = _8.cast::<T57_Header>().read();
        _3 = _7.f0;
        _4 = _7.f1;
        _5 = _7.f2;
        _9 = _1.wrapping_add(rt::pick(12, 24));
        _6 = _9.cast::<T15_Global>().read();
        _11 = _1.cast::<T56_Vec>().read();
        _10 = ();
        _12 = size_of::<T165_Slot>();
        _14 = _3;
        _13 = T196_Header { f0: _14, f1: _4, f2: _5 };
        _2 = T195_Vec { f0: _13, f1: _6 };
        return _2;
    }
    rt::unreachable()
}

/// `alloc::vec::slots::impl-Vec-Slot-T-A::add_slots<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f876_add_slots(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: ();
    let mut _6: usize;
    let mut _7: usize;
    _3 = _0;
    _2 = _3;
    _4 = _0.wrapping_add(rt::pick(12, 24));
    _5 = f893_make_room(_2, _4, _1);
    _6 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _7 = rt::Int::add(_6, _1);
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_7);
    return ();
}

/// `alloc::vec::impl-DerefSliceMut-for-Vec-T-A::deref_mut<core::slot::Slot<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f877_deref_mut(mut _0: *mut u8) -> T153_MutSlice {
    let mut _1: T153_MutSlice;
    let mut _2: T153_MutSlice;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T153_MutSlice;
    let mut _6: T153_MutSlice;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _12: usize;
    _4 = _0;
    _3 = _4;
    _8 = rt::non_null(_3.cast::<*mut u8>().read());
    _7 = _8;
    _9 = _3.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _6 = f711_from_raw_parts_mut(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T153_MutSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T153_MutSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T153_MutSlice { f0: _10, f1: _12 };
    return _1;
}

/// `core::slice::impl-MutSlice-a-T::split_at_mut<core::slot::Slot<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>>`
#[inline]
pub unsafe fn f878_split_at_mut(mut _0: T153_MutSlice, mut _1: usize) -> T197_generated_5515cc7a453fbe40 {
    let mut _2: T197_generated_5515cc7a453fbe40;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: T153_MutSlice;
    let mut _7: T153_MutSlice;
    let mut _8: T153_MutSlice;
    let mut _9: T153_MutSlice;
    let mut _10: *mut u8;
    let mut _11: usize;
    let mut _12: *mut u8;
    let mut _14: usize;
    _3 = _0.f0;
    _4 = _0.f1;
    _5 = f894_element(_3, _1);
    _7 = T153_MutSlice { f0: _3, f1: _1 };
    _14 = _7.f1;
    _12 = _7.f0;
    _6 = T153_MutSlice { f0: _12, f1: _14 };
    _10 = _5;
    _11 = rt::Int::sub(_4, _1);
    _9 = T153_MutSlice { f0: _10, f1: _11 };
    _14 = _9.f1;
    _12 = _9.f0;
    _8 = T153_MutSlice { f0: _12, f1: _14 };
    _2 = T197_generated_5515cc7a453fbe40 { f0: _6, f1: _8 };
    return _2;
}

/// `core::slice::slots::clone_in_bulk<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, impl core::tuple::impl-Clone-for-A-B<core::time::Duration, kio::clock::Instant, impl core::time::Duration::impl-Clone, impl kio::clock::Instant::impl-Clone>>`
#[inline]
pub unsafe fn f879_clone_in_bulk(mut _0: T153_MutSlice, mut _1: T117_RefSlice) -> bool {
    let mut _2: bool;
    let mut _4: T153_MutSlice;
    let mut _5: T117_RefSlice;
    let mut _6: *mut u8;
    let mut _8: usize;
    _8 = _1.f1;
    _6 = _1.f0;
    _5 = T117_RefSlice { f0: _6, f1: _8 };
    _8 = _0.f1;
    _6 = _0.f0;
    _4 = T153_MutSlice { f0: _6, f1: _8 };
    _2 = f773_clone_in_bulk(_4, _5);
    return _2;
}

/// `alloc::vec::slots::impl-Vec-Slot-T-A::into_values<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f880_into_values(mut _0: T195_Vec) -> T56_Vec {
    let mut _1: *mut u8;
    let mut _2: T56_Vec;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: T15_Global;
    let mut _7: T196_Header;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: ();
    let mut _11: T195_Vec;
    let mut _12: usize;
    let mut _13: T57_Header;
    let mut _14: *mut u8;
    {
        let mut storage = core::mem::MaybeUninit::<T195_Vec>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<T195_Vec>().write(_0);
        _8 = _1;
        _7 = _8.cast::<T196_Header>().read();
        _3 = _7.f0;
        _4 = _7.f1;
        _5 = _7.f2;
        _9 = _1.wrapping_add(rt::pick(12, 24));
        _6 = _9.cast::<T15_Global>().read();
        _11 = _1.cast::<T195_Vec>().read();
        _10 = ();
        _12 = size_of::<T165_Slot>();
        _14 = _3;
        _13 = T57_Header { f0: _14, f1: _4, f2: _5 };
        _2 = T56_Vec { f0: _13, f1: _6 };
        return _2;
    }
    rt::unreachable()
}

/// `alloc::vec::gap::first_values<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f881_first_values(mut _0: T195_Vec, mut _1: usize) -> T56_Vec {
    let mut _2: *mut u8;
    let mut _3: T56_Vec;
    let mut _4: *mut u8;
    let mut _5: ();
    let mut _6: T195_Vec;
    {
        let mut storage = core::mem::MaybeUninit::<T195_Vec>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<T195_Vec>().write(_0);
        _4 = _2;
        _5 = f895_set_slot_count(_4, _1);
        _6 = _2.cast::<T195_Vec>().read();
        _3 = f880_into_values(_6);
        return _3;
    }
    rt::unreachable()
}

/// `core::slice::sort::insertion::insert_last::closure-1::FnOnce::call_once<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, core::slice::sort::order::ByKey<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, kongest::bbr3::delay::impl-Detector::on_ack::closure-1, core::time::Duration>, impl core::slice::sort::order::impl-Order-T-for-ByKey-a-T-F-K<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, core::time::Duration, kongest::bbr3::delay::impl-Detector::on_ack::closure-1, impl core::time::Duration::impl-Ord, impl core::ops::impl-Drop-for-T<core::time::Duration>, impl kongest::bbr3::delay::impl-Detector::on_ack::closure-1::FnMut>>`
#[inline]
pub unsafe fn f882_call_once(mut _0: T187_closure_1, mut _1: T190_generated_f8fa5e1c5000811a) -> () {
    let mut _2: T153_MutSlice;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: usize;
    let mut _7: T176_RefSlice;
    let mut _8: usize;
    let mut _9: *mut u8;
    let mut _10: T114_generated_5515cc7a453fbe40;
    let mut _11: bool;
    let mut _12: usize;
    let mut _13: T114_generated_5515cc7a453fbe40;
    let mut _14: bool;
    let mut _15: bool;
    let mut _17: *mut u8;
    let mut _18: *mut u8;
    let mut _19: *mut u8;
    let mut _20: *mut u8;
    let mut _21: usize;
    let mut _22: usize;
    let mut _23: *mut u8;
    let mut _24: usize;
    let mut _25: *mut u8;
    let mut _26: ();
    let mut _27: usize;
    let mut _28: *mut u8;
    let mut _29: ();
    let mut _30: T114_generated_5515cc7a453fbe40;
    let mut _31: *mut u8;
    let mut _33: usize;
    let mut _37: *mut u8;
    _2 = _1.f0;
    {
        let mut storage = core::mem::MaybeUninit::<T114_generated_5515cc7a453fbe40>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _3 = _0.f0;
        _33 = _2.f1;
        _31 = _2.f0;
        _7 = T176_RefSlice { f0: _31, f1: _33 };
        _6 = f777_len(_7);
        _4 = rt::Int::sub(_6, 1usize);
        _8 = _4;
        _33 = _2.f1;
        _31 = _2.f0;
        _33 = rt::Int::sub(_33, _8);
        _33 = rt::Int::sub(_33, 1usize);
        _37 = _31.cast::<T165_Slot>().wrapping_add(_8).cast::<u8>();
        _9 = _37;
        _10 = f884_take(_9);
        _5.cast::<T114_generated_5515cc7a453fbe40>().write(_10);
        'b0: {
            'l1: loop {
                _11 = _4 > 0usize;
                if _11 {
                    _12 = rt::Int::sub(_4, 1usize);
                    _18 = _5;
                    _21 = _12;
                    _33 = _2.f1;
                    _31 = _2.f0;
                    _33 = rt::Int::sub(_33, _21);
                    _33 = rt::Int::sub(_33, 1usize);
                    _37 = _31.cast::<T165_Slot>().wrapping_add(_21).cast::<u8>();
                    _20 = _37;
                    _19 = f885_get(_20);
                    _17 = _3;
                    _15 = f824_is_less(_17, _18, _19);
                    _14 = !_15;
                    if _14 {
                        break 'b0;
                    }
                    _22 = _12;
                    _33 = _2.f1;
                    _31 = _2.f0;
                    _33 = rt::Int::sub(_33, _22);
                    _33 = rt::Int::sub(_33, 1usize);
                    _37 = _31.cast::<T165_Slot>().wrapping_add(_22).cast::<u8>();
                    _23 = _37;
                    _13 = f884_take(_23);
                    _24 = _4;
                    _33 = _2.f1;
                    _31 = _2.f0;
                    _33 = rt::Int::sub(_33, _24);
                    _33 = rt::Int::sub(_33, 1usize);
                    _37 = _31.cast::<T165_Slot>().wrapping_add(_24).cast::<u8>();
                    _25 = _37;
                    _26 = f887_put(_25, _13);
                    _4 = _12;
                } else {
                    break 'b0;
                }
            }
        }
        _27 = _4;
        _33 = _2.f1;
        _31 = _2.f0;
        _33 = rt::Int::sub(_33, _27);
        _33 = rt::Int::sub(_33, 1usize);
        _37 = _31.cast::<T165_Slot>().wrapping_add(_27).cast::<u8>();
        _28 = _37;
        _30 = _5.cast::<T114_generated_5515cc7a453fbe40>().read();
        _29 = f887_put(_28, _30);
    }
    return ();
}

/// `core::mem::swap<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>`
pub unsafe fn f883_swap(mut _0: *mut u8, mut _1: *mut u8) -> () {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: bool;
    let mut _6: ();
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: ();
    _2 = _0;
    _3 = _1;
    _4 = size_of::<T114_generated_5515cc7a453fbe40>();
    _5 = _4 <= 128usize;
    if _5 {
        _6 = f896_swap_values(_2, _3);
    } else {
        _7 = _2;
        _8 = _3;
        _9 = f897_swap_bytes(_7, _8, _4);
    }
    return ();
}

/// `core::slot::impl-Slot-T-2::take<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>`
#[inline]
pub unsafe fn f884_take(mut _0: *mut u8) -> T114_generated_5515cc7a453fbe40 {
    let mut _1: T114_generated_5515cc7a453fbe40;
    let mut _2: *mut u8;
    _2 = _0;
    _1 = _2.cast::<T114_generated_5515cc7a453fbe40>().read();
    return _1;
}

/// `core::slot::impl-Slot-T::get<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>`
#[inline]
pub unsafe fn f885_get(mut _0: *mut u8) -> *mut u8 {
    let mut _1: *mut u8;
    _1 = _0;
    return _1;
}

/// `core::slice::sort::merge::either<core::slot::Slot<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>>`
#[inline]
pub unsafe fn f886_either(mut _0: bool, mut _1: *mut u8, mut _2: *mut u8) -> *mut u8 {
    let mut _3: *mut u8;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    _6 = _2;
    _5 = _1;
    _3 = core::hint::select_unpredictable(_0, _5, _6);
    return _3;
}

/// `core::slot::impl-Slot-T::put<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>`
#[inline]
pub unsafe fn f887_put(mut _0: *mut u8, mut _1: T114_generated_5515cc7a453fbe40) -> () {
    let mut _2: *mut u8;
    let mut _3: ();
    _2 = _0;
    _2.cast::<T114_generated_5515cc7a453fbe40>().write(_1);
    _3 = ();
    return ();
}

/// `core::slice::sort::merge::move_run<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>`
#[inline]
pub unsafe fn f888_move_run(mut _0: T153_MutSlice, mut _1: usize, mut _2: T153_MutSlice, mut _3: usize, mut _4: usize) -> () {
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: T153_MutSlice;
    let mut _8: T153_MutSlice;
    let mut _10: T153_MutSlice;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: T153_MutSlice;
    let mut _14: T153_MutSlice;
    let mut _15: T153_MutSlice;
    let mut _16: ();
    let mut _17: T197_generated_5515cc7a453fbe40;
    let mut _18: T197_generated_5515cc7a453fbe40;
    let mut _19: T197_generated_5515cc7a453fbe40;
    let mut _20: T197_generated_5515cc7a453fbe40;
    let mut _21: *mut u8;
    let mut _23: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T197_generated_5515cc7a453fbe40>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T197_generated_5515cc7a453fbe40>::uninit();
            _6 = (&raw mut storage).cast::<u8>();
            {
                let mut storage = core::mem::MaybeUninit::<T197_generated_5515cc7a453fbe40>::uninit();
                _11 = (&raw mut storage).cast::<u8>();
                {
                    let mut storage = core::mem::MaybeUninit::<T197_generated_5515cc7a453fbe40>::uninit();
                    _12 = (&raw mut storage).cast::<u8>();
                    _23 = _2.f1;
                    _21 = _2.f0;
                    _7 = T153_MutSlice { f0: _21, f1: _23 };
                    _17 = f878_split_at_mut(_7, _3);
                    _6.cast::<T197_generated_5515cc7a453fbe40>().write(_17);
                    _23 = _6.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
                    _21 = rt::non_null(_6.wrapping_add(rt::pick(8, 16)).cast::<*mut u8>().read());
                    _8 = T153_MutSlice { f0: _21, f1: _23 };
                    _18 = f878_split_at_mut(_8, _4);
                    _5.cast::<T197_generated_5515cc7a453fbe40>().write(_18);
                    _23 = _0.f1;
                    _21 = _0.f0;
                    _13 = T153_MutSlice { f0: _21, f1: _23 };
                    _19 = f878_split_at_mut(_13, _1);
                    _12.cast::<T197_generated_5515cc7a453fbe40>().write(_19);
                    _23 = _12.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
                    _21 = rt::non_null(_12.wrapping_add(rt::pick(8, 16)).cast::<*mut u8>().read());
                    _14 = T153_MutSlice { f0: _21, f1: _23 };
                    _20 = f878_split_at_mut(_14, _4);
                    _11.cast::<T197_generated_5515cc7a453fbe40>().write(_20);
                    _23 = _11.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
                    _21 = rt::non_null(_11.cast::<*mut u8>().read());
                    _15 = T153_MutSlice { f0: _21, f1: _23 };
                    _23 = _5.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
                    _21 = rt::non_null(_5.cast::<*mut u8>().read());
                    _10 = T153_MutSlice { f0: _21, f1: _23 };
                    _16 = f898_move_from(_10, _15);
                }
            }
        }
    }
    return ();
}

/// `std::collections::vec_deque::ring::move_piece<kongest::bbr3::delay::Point>`
#[inline]
pub unsafe fn f889_move_piece(mut _0: T173_MutSlice, mut _1: usize, mut _2: T173_MutSlice, mut _3: usize, mut _4: usize) -> () {
    let mut _5: T173_MutSlice;
    let mut _6: T173_MutSlice;
    let mut _8: T173_MutSlice;
    let mut _9: T173_MutSlice;
    let mut _10: T173_MutSlice;
    let mut _11: T173_MutSlice;
    let mut _12: ();
    let mut _13: *mut u8;
    let mut _15: usize;
    _15 = _0.f1;
    _13 = _0.f0;
    _6 = T173_MutSlice { f0: _13, f1: _15 };
    _5 = f899_part(_6, _1, _4);
    _15 = _2.f1;
    _13 = _2.f0;
    _10 = T173_MutSlice { f0: _13, f1: _15 };
    _9 = f899_part(_10, _3, _4);
    _15 = _9.f1;
    _13 = _9.f0;
    _11 = T173_MutSlice { f0: _13, f1: _15 };
    _15 = _5.f1;
    _13 = _5.f0;
    _8 = T173_MutSlice { f0: _13, f1: _15 };
    _12 = f900_move_from(_8, _11);
    return ();
}

/// `core::num::elementary::tables::cube::CUBE_ROOTS`
#[inline]
pub unsafe fn f890_CUBE_ROOTS() -> *mut u8 {
    let mut _0: *mut u8;
    let mut _1: *mut u8;
    _1 = S46_promoted_0.get();
    _0 = _1;
    return _0;
}

/// `alloc::vec::buffer::make_room<core::slot::Slot<kongest::bbr3::delay::Point>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f891_make_room(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: bool;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    _3 = _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _4 = _0.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
    _6 = rt::Int::sub(_4, _3);
    _5 = _6 < _2;
    if _5 {
        _8 = size_of::<T147_Slot>();
        _7 = f848_larger_capacity(_3, _4, _2, _8);
        _10 = rt::non_null(_0.cast::<*mut u8>().read());
        _9 = f901_grow_to(_1, _10, _4, _7);
        _0.cast::<*mut u8>().write(_9);
        _0.wrapping_add(rt::pick(4, 8)).cast::<usize>().write(_7);
    }
    return ();
}

/// `alloc::vec::slots::impl-Vec-Slot-T-A-2::set_slot_count<kongest::bbr3::delay::Point, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f892_set_slot_count(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: bool;
    _3 = _0;
    _2 = _3;
    _4 = _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
    _6 = _1 < _4;
    if _6 {
        _5 = _1;
    } else {
        _5 = _4;
    }
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_5);
    return ();
}

/// `alloc::vec::buffer::make_room<core::slot::Slot<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f893_make_room(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: bool;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    _3 = _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _4 = _0.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
    _6 = rt::Int::sub(_4, _3);
    _5 = _6 < _2;
    if _5 {
        _8 = size_of::<T165_Slot>();
        _7 = f848_larger_capacity(_3, _4, _2, _8);
        _10 = rt::non_null(_0.cast::<*mut u8>().read());
        _9 = f902_grow_to(_1, _10, _4, _7);
        _0.cast::<*mut u8>().write(_9);
        _0.wrapping_add(rt::pick(4, 8)).cast::<usize>().write(_7);
    }
    return ();
}

/// `core::slice::element<core::slot::Slot<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>>`
#[inline]
pub unsafe fn f894_element(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: *mut u8;
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T165_Slot>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _8 = _3.with_addr(_4);
    _2 = _8;
    return _2;
}

/// `alloc::vec::slots::impl-Vec-Slot-T-A-2::set_slot_count<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f895_set_slot_count(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: bool;
    _3 = _0;
    _2 = _3;
    _4 = _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
    _6 = _1 < _4;
    if _6 {
        _5 = _1;
    } else {
        _5 = _4;
    }
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_5);
    return ();
}

/// `core::mem::swapping::swap_values<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>`
pub unsafe fn f896_swap_values(mut _0: *mut u8, mut _1: *mut u8) -> () {
    let mut _2: T114_generated_5515cc7a453fbe40;
    let mut _3: *mut u8;
    let mut _4: T114_generated_5515cc7a453fbe40;
    let mut _5: *mut u8;
    let mut _6: ();
    let mut _7: ();
    _3 = _0;
    _2 = _3.cast::<T114_generated_5515cc7a453fbe40>().read();
    _5 = _1;
    _4 = _5.cast::<T114_generated_5515cc7a453fbe40>().read();
    _0.cast::<T114_generated_5515cc7a453fbe40>().write(_4);
    _6 = ();
    _1.cast::<T114_generated_5515cc7a453fbe40>().write(_2);
    _7 = ();
    return ();
}

/// `core::mem::swapping::swap_bytes`
pub unsafe fn f897_swap_bytes(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: bool;
    let mut _8: usize;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: rt::Blob<{ 1 }, { 64 }, false>;
    let mut _12: *mut u8;
    let mut _13: *mut u8;
    let mut _14: usize;
    let mut _15: usize;
    let mut _16: *mut u8;
    let mut _17: *mut u8;
    let mut _18: *mut u8;
    let mut _19: usize;
    let mut _20: usize;
    let mut _21: *mut u8;
    let mut _22: *mut u8;
    let mut _23: rt::Blob<{ 1 }, { 64 }, false>;
    let mut _24: *mut u8;
    let mut _25: ();
    let mut _26: ();
    let mut _27: bool;
    let mut _28: usize;
    let mut _29: *mut u8;
    let mut _30: *mut u8;
    let mut _31: rt::Blob<{ 1 }, { 8 }, false>;
    let mut _32: *mut u8;
    let mut _33: *mut u8;
    let mut _34: usize;
    let mut _35: usize;
    let mut _36: *mut u8;
    let mut _37: *mut u8;
    let mut _38: *mut u8;
    let mut _39: usize;
    let mut _40: usize;
    let mut _41: *mut u8;
    let mut _42: *mut u8;
    let mut _43: rt::Blob<{ 1 }, { 8 }, false>;
    let mut _44: *mut u8;
    let mut _45: ();
    let mut _46: ();
    let mut _47: bool;
    let mut _48: usize;
    let mut _49: *mut u8;
    let mut _50: *mut u8;
    let mut _51: rt::Blob<{ 1 }, { 1 }, false>;
    let mut _52: *mut u8;
    let mut _53: *mut u8;
    let mut _54: usize;
    let mut _55: usize;
    let mut _56: *mut u8;
    let mut _57: *mut u8;
    let mut _58: *mut u8;
    let mut _59: usize;
    let mut _60: usize;
    let mut _61: *mut u8;
    let mut _62: *mut u8;
    let mut _63: rt::Blob<{ 1 }, { 1 }, false>;
    let mut _64: *mut u8;
    let mut _65: ();
    let mut _66: ();
    _3 = 0usize;
    _4 = size_of::<rt::Blob<{ 1 }, { 64 }, false>>();
    'b0: {
        'l1: loop {
            _8 = rt::Int::sub(_2, _3);
            _7 = _8 >= _4;
            if _7 {
                _13 = _0;
                _16 = _0;
                _15 = _16.addr();
                _14 = rt::Int::add(_15, _3);
                _12 = _13.with_addr(_14);
                _9 = _12;
                _18 = _1;
                _21 = _1;
                _20 = _21.addr();
                _19 = rt::Int::add(_20, _3);
                _17 = _18.with_addr(_19);
                _10 = _17;
                _22 = _9;
                _11 = _22.cast::<rt::Blob<{ 1 }, { 64 }, false>>().read();
                _24 = _10;
                _23 = _24.cast::<rt::Blob<{ 1 }, { 64 }, false>>().read();
                _9.cast::<rt::Blob<{ 1 }, { 64 }, false>>().write(_23);
                _25 = ();
                _10.cast::<rt::Blob<{ 1 }, { 64 }, false>>().write(_11);
                _26 = ();
                _3 = rt::Int::add(_3, _4);
            } else {
                break 'b0;
            }
        }
    }
    _5 = size_of::<rt::Blob<{ 1 }, { 8 }, false>>();
    'b2: {
        'l3: loop {
            _28 = rt::Int::sub(_2, _3);
            _27 = _28 >= _5;
            if _27 {
                _33 = _0;
                _36 = _0;
                _35 = _36.addr();
                _34 = rt::Int::add(_35, _3);
                _32 = _33.with_addr(_34);
                _29 = _32;
                _38 = _1;
                _41 = _1;
                _40 = _41.addr();
                _39 = rt::Int::add(_40, _3);
                _37 = _38.with_addr(_39);
                _30 = _37;
                _42 = _29;
                _31 = _42.cast::<rt::Blob<{ 1 }, { 8 }, false>>().read();
                _44 = _30;
                _43 = _44.cast::<rt::Blob<{ 1 }, { 8 }, false>>().read();
                _29.cast::<rt::Blob<{ 1 }, { 8 }, false>>().write(_43);
                _45 = ();
                _30.cast::<rt::Blob<{ 1 }, { 8 }, false>>().write(_31);
                _46 = ();
                _3 = rt::Int::add(_3, _5);
            } else {
                break 'b2;
            }
        }
    }
    _6 = size_of::<rt::Blob<{ 1 }, { 1 }, false>>();
    'b4: {
        'l5: loop {
            _48 = rt::Int::sub(_2, _3);
            _47 = _48 >= _6;
            if _47 {
                _53 = _0;
                _56 = _0;
                _55 = _56.addr();
                _54 = rt::Int::add(_55, _3);
                _52 = _53.with_addr(_54);
                _49 = _52;
                _58 = _1;
                _61 = _1;
                _60 = _61.addr();
                _59 = rt::Int::add(_60, _3);
                _57 = _58.with_addr(_59);
                _50 = _57;
                _62 = _49;
                _51 = _62.cast::<rt::Blob<{ 1 }, { 1 }, false>>().read();
                _64 = _50;
                _63 = _64.cast::<rt::Blob<{ 1 }, { 1 }, false>>().read();
                _49.cast::<rt::Blob<{ 1 }, { 1 }, false>>().write(_63);
                _65 = ();
                _50.cast::<rt::Blob<{ 1 }, { 1 }, false>>().write(_51);
                _66 = ();
                _3 = rt::Int::add(_3, _6);
            } else {
                break 'b4;
            }
        }
    }
    return ();
}

/// `core::slice::slots::move_from<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>`
#[inline]
pub unsafe fn f898_move_from(mut _0: T153_MutSlice, mut _1: T153_MutSlice) -> () {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: ();
    _2 = _0.f0;
    _3 = _1.f0;
    _4 = _1.f1;
    _5 = _2;
    _6 = _3;
    _8 = size_of::<T165_Slot>();
    _7 = rt::Int::mul(_4, _8);
    _9 = core::ptr::copy_nonoverlapping::<u8>(_6, _5, _7);
    return ();
}

/// `std::collections::vec_deque::ring::part<kongest::bbr3::delay::Point>`
#[inline]
pub unsafe fn f899_part(mut _0: T173_MutSlice, mut _1: usize, mut _2: usize) -> T173_MutSlice {
    let mut _3: T173_MutSlice;
    let mut _4: T173_MutSlice;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: T173_MutSlice;
    let mut _8: T173_MutSlice;
    let mut _9: T194_generated_5515cc7a453fbe40;
    let mut _10: T194_generated_5515cc7a453fbe40;
    let mut _11: *mut u8;
    let mut _13: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T194_generated_5515cc7a453fbe40>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T194_generated_5515cc7a453fbe40>::uninit();
            _6 = (&raw mut storage).cast::<u8>();
            _13 = _0.f1;
            _11 = _0.f0;
            _7 = T173_MutSlice { f0: _11, f1: _13 };
            _9 = f871_split_at_mut(_7, _1);
            _6.cast::<T194_generated_5515cc7a453fbe40>().write(_9);
            _13 = _6.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
            _11 = rt::non_null(_6.wrapping_add(rt::pick(8, 16)).cast::<*mut u8>().read());
            _8 = T173_MutSlice { f0: _11, f1: _13 };
            _10 = f871_split_at_mut(_8, _2);
            _5.cast::<T194_generated_5515cc7a453fbe40>().write(_10);
            _13 = _5.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
            _11 = rt::non_null(_5.cast::<*mut u8>().read());
            _4 = T173_MutSlice { f0: _11, f1: _13 };
        }
    }
    _13 = _4.f1;
    _11 = _4.f0;
    _3 = T173_MutSlice { f0: _11, f1: _13 };
    return _3;
}

/// `core::slice::slots::move_from<kongest::bbr3::delay::Point>`
#[inline]
pub unsafe fn f900_move_from(mut _0: T173_MutSlice, mut _1: T173_MutSlice) -> () {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: ();
    _2 = _0.f0;
    _3 = _1.f0;
    _4 = _1.f1;
    _5 = _2;
    _6 = _3;
    _8 = size_of::<T147_Slot>();
    _7 = rt::Int::mul(_4, _8);
    _9 = core::ptr::copy_nonoverlapping::<u8>(_6, _5, _7);
    return ();
}

/// `core::num::elementary::tables::cube::CUBE_ROOTS::promoted-0`
pub static S46_promoted_0: rt::Static<[[f64; 2]; 96]> = rt::Static::new(unsafe { [[f64::from_bits(0x3ff01539221d4ca7), f64::from_bits(0x3fef81f81f81f7c2)], [f64::from_bits(0x3ff03f06771a2f11), f64::from_bits(0x3fee9131abf0b284)], [f64::from_bits(0x3ff06800e629d6e6), f64::from_bits(0x3fedae6076b97f63)], [f64::from_bits(0x3ff090328731dfdd), f64::from_bits(0x3fecd856890394f3)], [f64::from_bits(0x3ff0b7a4b1bd6532), f64::from_bits(0x3fec0e070381be3e)], [f64::from_bits(0x3ff0de601024fbf0), f64::from_bits(0x3feb4e81b4e81954)], [f64::from_bits(0x3ff1046cb0597279), f64::from_bits(0x3fea98ef606a5828)], [f64::from_bits(0x3ff129d212a9bb91), f64::from_bits(0x3fe9ec8e95102f81)], [f64::from_bits(0x3ff14e9736cdaf5c), f64::from_bits(0x3fe948b0fcd6e946)], [f64::from_bits(0x3ff172c2a772f51a), f64::from_bits(0x3fe8acb90f6bf35d)], [f64::from_bits(0x3ff1965a84800268), f64::from_bits(0x3fe81818181815b4)], [f64::from_bits(0x3ff1b9648c38c603), f64::from_bits(0x3fe78a4c8178a234)], [f64::from_bits(0x3ff1dbe6236a0c60), f64::from_bits(0x3fe702e05c0b8109)], [f64::from_bits(0x3ff1fde45cbb200d), f64::from_bits(0x3fe681681681667a)], [f64::from_bits(0x3ff21f63ff4090e4), f64::from_bits(0x3fe60581605813ba)], [f64::from_bits(0x3ff240698c6747b4), f64::from_bits(0x3fe58ed230815611)], [f64::from_bits(0x3ff260f9454bb9b1), f64::from_bits(0x3fe51d07eae2f7cb)], [f64::from_bits(0x3ff281172f8e7090), f64::from_bits(0x3fe4afd6a052befb)], [f64::from_bits(0x3ff2a0c719b4b6ff), f64::from_bits(0x3fe446f86562d964)], [f64::from_bits(0x3ff2c00c9f226445), f64::from_bits(0x3fe3e22cbce4a7e9)], [f64::from_bits(0x3ff2deeb2bb7fbe9), f64::from_bits(0x3fe38138138136b8)], [f64::from_bits(0x3ff2fd65ff1efc93), f64::from_bits(0x3fe323e34a2b0e36)], [f64::from_bits(0x3ff31b802fcd176a), f64::from_bits(0x3fe2c9fb4d80cbec)], [f64::from_bits(0x3ff3393cadc50733), f64::from_bits(0x3fe27350b88126bc)], [f64::from_bits(0x3ff3569e451e51af), f64::from_bits(0x3fe21fb78121ebf5)], [f64::from_bits(0x3ff373a7a0554d54), f64::from_bits(0x3fe1cf06ada27fdb)], [f64::from_bits(0x3ff3905b4a6d774e), f64::from_bits(0x3fe18118118116ba)], [f64::from_bits(0x3ff3acbbb0e75722), f64::from_bits(0x3fe135c81135c6f8)], [f64::from_bits(0x3ff3c8cb258fa3c7), f64::from_bits(0x3fe0ecf56be69b37)], [f64::from_bits(0x3ff3e48be02ac175), f64::from_bits(0x3fe0a6810a680f05)], [f64::from_bits(0x3ff4000000000164), f64::from_bits(0x3fe0624dd2f1a691)], [f64::from_bits(0x3ff41b298d478027), f64::from_bits(0x3fe02040810203cc)], [f64::from_bits(0x3ff443604b34da22), f64::from_bits(0x3fef81f81f81f616)], [f64::from_bits(0x3ff4780b2090664b), f64::from_bits(0x3fee9131abf0b398)], [f64::from_bits(0x3ff4abac3ee068e7), f64::from_bits(0x3fedae6076b979c7)], [f64::from_bits(0x3ff4de505da66b97), f64::from_bits(0x3fecd85689039ae2)], [f64::from_bits(0x3ff51003420a5c31), f64::from_bits(0x3fec0e070381c03a)], [f64::from_bits(0x3ff540cfd6fd11df), f64::from_bits(0x3feb4e81b4e81add)], [f64::from_bits(0x3ff570c0426071dd), f64::from_bits(0x3fea98ef606a6218)], [f64::from_bits(0x3ff59fddf7a462b5), f64::from_bits(0x3fe9ec8e9510274e)], [f64::from_bits(0x3ff5ce31c8353a07), f64::from_bits(0x3fe948b0fcd6e956)], [f64::from_bits(0x3ff5fbc3f20966fa), f64::from_bits(0x3fe8acb90f6bf28b)], [f64::from_bits(0x3ff6289c2c8f1b98), f64::from_bits(0x3fe8181818181796)], [f64::from_bits(0x3ff654c1b4316e13), f64::from_bits(0x3fe78a4c8178a3f4)], [f64::from_bits(0x3ff6803b54a34e4a), f64::from_bits(0x3fe702e05c0b815e)], [f64::from_bits(0x3ff6ab0f721826ab), f64::from_bits(0x3fe6816816816723)], [f64::from_bits(0x3ff6d544118c08c7), f64::from_bits(0x3fe60581605815e7)], [f64::from_bits(0x3ff6fedee0388ed1), f64::from_bits(0x3fe58ed2308154a2)], [f64::from_bits(0x3ff727e53a4f651b), f64::from_bits(0x3fe51d07eae2f612)], [f64::from_bits(0x3ff7505c31104280), f64::from_bits(0x3fe4afd6a052bb93)], [f64::from_bits(0x3ff77848904cd5a0), f64::from_bits(0x3fe446f86562d91b)], [f64::from_bits(0x3ff79faee36b2694), f64::from_bits(0x3fe3e22cbce4a58b)], [f64::from_bits(0x3ff7c69379f4605d), f64::from_bits(0x3fe3813813813810)], [f64::from_bits(0x3ff7ecfa6bbca9d2), f64::from_bits(0x3fe323e34a2b01bf)], [f64::from_bits(0x3ff812e79cae7ee5), f64::from_bits(0x3fe2c9fb4d812c3b)], [f64::from_bits(0x3ff8385ec043c7b0), f64::from_bits(0x3fe27350b88125e6)], [f64::from_bits(0x3ff85d635cb41c09), f64::from_bits(0x3fe21fb78121fa89)], [f64::from_bits(0x3ff881f8cde08540), f64::from_bits(0x3fe1cf06ada27e14)], [f64::from_bits(0x3ff8a6224802ba33), f64::from_bits(0x3fe18118118114c8)], [f64::from_bits(0x3ff8c9e2da25e6ea), f64::from_bits(0x3fe135c81135c5f0)], [f64::from_bits(0x3ff8ed3d706e1f1c), f64::from_bits(0x3fe0ecf56be67dea)], [f64::from_bits(0x3ff91034d632b93d), f64::from_bits(0x3fe0a6810a680bf0)], [f64::from_bits(0x3ff932cbb7f0cfb9), f64::from_bits(0x3fe0624dd2f1a8ec)], [f64::from_bits(0x3ff95504a517c00c), f64::from_bits(0x3fe0204081020278)], [f64::from_bits(0x3ff987af34f8bb2b), f64::from_bits(0x3fef81f81f81f7dd)], [f64::from_bits(0x3ff9ca0a8337b475), f64::from_bits(0x3fee9131abf0b28b)], [f64::from_bits(0x3ffa0b1709cc147a), f64::from_bits(0x3fedae6076b97fa8)], [f64::from_bits(0x3ffa4ae4ce641a28), f64::from_bits(0x3fecd85689039a49)], [f64::from_bits(0x3ffa8982a5567049), f64::from_bits(0x3fec0e070381c096)], [f64::from_bits(0x3ffac6fe500ab5ca), f64::from_bits(0x3feb4e81b4e81a3c)], [f64::from_bits(0x3ffb036497a15b4a), f64::from_bits(0x3fea98ef606a6034)], [f64::from_bits(0x3ffb3ec164671778), f64::from_bits(0x3fe9ec8e95103376)], [f64::from_bits(0x3ffb791fd288c496), f64::from_bits(0x3fe948b0fcd6e976)], [f64::from_bits(0x3ffbb28a44693c19), f64::from_bits(0x3fe8acb90f6bf31c)], [f64::from_bits(0x3ffbeb0a72eb6ec2), f64::from_bits(0x3fe81818181816a1)], [f64::from_bits(0x3ffc22a97bf5f6f0), f64::from_bits(0x3fe78a4c8178a3eb)], [f64::from_bits(0x3ffc596fef6afae2), f64::from_bits(0x3fe702e05c0b7e1a)], [f64::from_bits(0x3ffc8f65dac655f0), f64::from_bits(0x3fe6816816816761)], [f64::from_bits(0x3ffcc492d38ce951), f64::from_bits(0x3fe60581605814f4)], [f64::from_bits(0x3ffcf8fe00b193aa), f64::from_bits(0x3fe58ed230815859)], [f64::from_bits(0x3ffd2cae230f873e), f64::from_bits(0x3fe51d07eae2f7a4)], [f64::from_bits(0x3ffd5fa99d1520e2), f64::from_bits(0x3fe4afd6a052bead)], [f64::from_bits(0x3ffd91f679b6e5fa), f64::from_bits(0x3fe446f86562d803)], [f64::from_bits(0x3ffdc39a72bf23e4), f64::from_bits(0x3fe3e22cbce4a73f)], [f64::from_bits(0x3ffdf49af68c15e8), f64::from_bits(0x3fe381381381372a)], [f64::from_bits(0x3ffe24fd2d4c2553), f64::from_bits(0x3fe323e34a2b0db2)], [f64::from_bits(0x3ffe54c5fdc5ecf2), f64::from_bits(0x3fe2c9fb4d812bb4)], [f64::from_bits(0x3ffe83fa11b81e14), f64::from_bits(0x3fe27350b8812695)], [f64::from_bits(0x3ffeb29dd9dbb05e), f64::from_bits(0x3fe21fb78121f94e)], [f64::from_bits(0x3ffee0b59191d477), f64::from_bits(0x3fe1cf06ada27f5e)], [f64::from_bits(0x3fff0e454245e7af), f64::from_bits(0x3fe181181181131b)], [f64::from_bits(0x3fff3b50c68a9e6f), f64::from_bits(0x3fe135c81135c710)], [f64::from_bits(0x3fff67dbccf92341), f64::from_bits(0x3fe0ecf56be69bee)], [f64::from_bits(0x3fff93e9dad7a633), f64::from_bits(0x3fe0a6810a680e33)], [f64::from_bits(0x3fffbf7e4e8cca07), f64::from_bits(0x3fe0624dd2f1a9a0)], [f64::from_bits(0x3fffea9c61e47ce6), f64::from_bits(0x3fe02040810203ec)]] });

/// `alloc::vec::buffer::grow_to<core::slot::Slot<kongest::bbr3::delay::Point>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f901_grow_to(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> *mut u8 {
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: T15_Global;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _14: T15_Global;
    _5 = size_of::<T147_Slot>();
    _6 = align_of::<T147_Slot>();
    {
        let mut storage = core::mem::MaybeUninit::<T15_Global>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        _9 = _0;
        _10 = _9.cast::<T15_Global>().read();
        _7.cast::<T15_Global>().write(_10);
        _11 = _7;
        _12 = _1;
        _8 = f334_resize_or_abort(_11, _12, _2, _3, _5, _6);
        _14 = _7.cast::<T15_Global>().read();
        _0.cast::<T15_Global>().write(_14);
        _13 = ();
        _4 = _8;
    }
    return _4;
}

/// `alloc::vec::buffer::grow_to<core::slot::Slot<generated_5515cc7a453fbe40<core::time::Duration, kio::clock::Instant>>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f902_grow_to(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> *mut u8 {
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: T15_Global;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _14: T15_Global;
    _5 = size_of::<T165_Slot>();
    _6 = align_of::<T165_Slot>();
    {
        let mut storage = core::mem::MaybeUninit::<T15_Global>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        _9 = _0;
        _10 = _9.cast::<T15_Global>().read();
        _7.cast::<T15_Global>().write(_10);
        _11 = _7;
        _12 = _1;
        _8 = f334_resize_or_abort(_11, _12, _2, _3, _5, _6);
        _14 = _7.cast::<T15_Global>().read();
        _0.cast::<T15_Global>().write(_14);
        _13 = ();
        _4 = _8;
    }
    return _4;
}

