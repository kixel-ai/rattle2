// Written by mir2rs. Don't edit it.
#![allow(clippy::all, dead_code, non_camel_case_types, non_snake_case, non_upper_case_globals, unsafe_op_in_unsafe_fn)]
#![allow(mismatched_lifetime_syntaxes, unreachable_code, unused_assignments, unused_braces, unused_comparisons, unused_labels, unused_mut, unused_parens, unused_unsafe, unused_variables)]
#![allow(clippy::undocumented_unsafe_blocks)]

use crate::rt;

#[cfg(not(all(target_endian = "little", any(target_pointer_width = "64", target_arch = "wasm32"))))]
compile_error!("mir2rs translates for little-endian targets with 64 bits, and for wasm32");

/// `slab::arena::GroupId`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T0_GroupId {
    pub f1: u64,
    pub f0: u32,
}
const _: () = { rt::check_layout::<T0_GroupId>(16, 8); assert!(core::mem::offset_of!(T0_GroupId, f1) == 0); assert!(core::mem::offset_of!(T0_GroupId, f0) == 8); };

/// `core::slice::RefSlice<u8>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T1_RefSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T1_RefSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T1_RefSlice, f0) == 0); assert!(core::mem::offset_of!(T1_RefSlice, f1) == rt::pick(4, 8)); };

/// `slab::cache::TrackId`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T2_TrackId {
    pub f1: u64,
    pub f0: u32,
}
const _: () = { rt::check_layout::<T2_TrackId>(16, 8); assert!(core::mem::offset_of!(T2_TrackId, f1) == 0); assert!(core::mem::offset_of!(T2_TrackId, f0) == 8); };

/// `core::option::Option<slab::arena::GroupId>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T3_Option(rt::Blob<{ 8 }, { 3 }>);
const _: () = { rt::check_layout::<T3_Option>(24, 8); };

impl T3_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 8, 0);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T0_GroupId) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 1);
        it
    }

}

impl rt::Enum for T3_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        match rt::tag(start, 0, 8) { 0 => 0, 1 => 1, _ => rt::unreachable() }
    }
}

/// `core::option::Option<core::slice::RefSlice<u8>>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T4_Option(rt::Blob<{ rt::pick(4, 8) }, { 2 }>);
const _: () = { rt::check_layout::<T4_Option>(rt::pick(8, 16), rt::pick(4, 8)); };

impl T4_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put_tag(start, 0, 4, 0); } else { rt::put_tag(start, 0, 8, 0); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T1_RefSlice) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T4_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 4) { 0 => 0, _ => 1 } } else { match rt::tag(start, 0, 8) { 0 => 0, _ => 1 } }
    }
}

/// `slab::cache::Frame`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T6_Frame {
    pub f0: u32,
    pub f1: u32,
    pub f2: bool,
}
const _: () = { rt::check_layout::<T6_Frame>(12, 4); assert!(core::mem::offset_of!(T6_Frame, f0) == 0); assert!(core::mem::offset_of!(T6_Frame, f1) == 4); assert!(core::mem::offset_of!(T6_Frame, f2) == 8); };

/// `core::option::Option<slab::cache::Frame>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T5_Option(rt::Blob<{ 4 }, { 3 }>);
const _: () = { rt::check_layout::<T5_Option>(12, 4); };

impl T5_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 8, 1, 2);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T6_Frame) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T5_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        match rt::tag(start, 8, 1) { 2 => 0, _ => 1 }
    }
}

/// `alloc::vec::Header<slab::store::Slab>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T10_Header {
    pub f0: *mut u8,
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T10_Header>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T10_Header, f0) == 0); assert!(core::mem::offset_of!(T10_Header, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T10_Header, f2) == rt::pick(8, 16)); };

/// `alloc::alloc::Global`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T11_Global {
}
const _: () = { rt::check_layout::<T11_Global>(0, 1); };

/// `alloc::vec::Vec<slab::store::Slab, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T9_Vec {
    pub f0: T10_Header,
    pub f1: T11_Global,
}
const _: () = { rt::check_layout::<T9_Vec>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T9_Vec, f0) == 0); assert!(core::mem::offset_of!(T9_Vec, f1) == rt::pick(12, 24)); };

/// `alloc::vec::Header<u32>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T13_Header {
    pub f0: *mut u8,
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T13_Header>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T13_Header, f0) == 0); assert!(core::mem::offset_of!(T13_Header, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T13_Header, f2) == rt::pick(8, 16)); };

/// `alloc::vec::Vec<u32, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T12_Vec {
    pub f0: T13_Header,
    pub f1: T11_Global,
}
const _: () = { rt::check_layout::<T12_Vec>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T12_Vec, f0) == 0); assert!(core::mem::offset_of!(T12_Vec, f1) == rt::pick(12, 24)); };

/// `core::option::Option<u32>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T14_Option(rt::Blob<{ 4 }, { 2 }>);
const _: () = { rt::check_layout::<T14_Option>(8, 4); };

impl T14_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 4, 0);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: u32) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 4, f0); rt::put_tag(start, 0, 4, 1);
        it
    }

}

impl rt::Enum for T14_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        match rt::tag(start, 0, 4) { 0 => 0, 1 => 1, _ => rt::unreachable() }
    }
}

/// `slab::store::StreamSlab`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T8_StreamSlab {
    pub f0: T9_Vec,
    pub f1: T12_Vec,
    pub f2: T14_Option,
    pub f3: T14_Option,
    pub f4: u32,
    pub f5: u32,
}
const _: () = { rt::check_layout::<T8_StreamSlab>(rt::pick(48, 72), rt::pick(4, 8)); assert!(core::mem::offset_of!(T8_StreamSlab, f0) == 0); assert!(core::mem::offset_of!(T8_StreamSlab, f1) == rt::pick(12, 24)); assert!(core::mem::offset_of!(T8_StreamSlab, f2) == rt::pick(24, 48)); assert!(core::mem::offset_of!(T8_StreamSlab, f3) == rt::pick(32, 56)); assert!(core::mem::offset_of!(T8_StreamSlab, f4) == rt::pick(40, 64)); assert!(core::mem::offset_of!(T8_StreamSlab, f5) == rt::pick(44, 68)); };

/// `alloc::vec::Header<slab::arena::Group>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T17_Header {
    pub f0: *mut u8,
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T17_Header>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T17_Header, f0) == 0); assert!(core::mem::offset_of!(T17_Header, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T17_Header, f2) == rt::pick(8, 16)); };

/// `alloc::vec::Vec<slab::arena::Group, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T16_Vec {
    pub f0: T17_Header,
    pub f1: T11_Global,
}
const _: () = { rt::check_layout::<T16_Vec>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T16_Vec, f0) == 0); assert!(core::mem::offset_of!(T16_Vec, f1) == rt::pick(12, 24)); };

/// `slab::policy::Pool`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T18_Pool {
    pub f3: u128,
    pub f0: u64,
    pub f1: u64,
    pub f2: u64,
    pub f4: u64,
    pub f5: u64,
}
const _: () = { rt::check_layout::<T18_Pool>(64, 16); assert!(core::mem::offset_of!(T18_Pool, f3) == 0); assert!(core::mem::offset_of!(T18_Pool, f0) == 16); assert!(core::mem::offset_of!(T18_Pool, f1) == 24); assert!(core::mem::offset_of!(T18_Pool, f2) == 32); assert!(core::mem::offset_of!(T18_Pool, f4) == 40); assert!(core::mem::offset_of!(T18_Pool, f5) == 48); };

/// `slab::arena::Arena`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T15_Arena {
    pub f0: T16_Vec,
    pub f1: T12_Vec,
    pub f2: T18_Pool,
    pub f3: u64,
}
const _: () = { rt::check_layout::<T15_Arena>(rt::pick(112, 128), 16); assert!(core::mem::offset_of!(T15_Arena, f0) == 0); assert!(core::mem::offset_of!(T15_Arena, f1) == rt::pick(12, 24)); assert!(core::mem::offset_of!(T15_Arena, f2) == rt::pick(32, 48)); assert!(core::mem::offset_of!(T15_Arena, f3) == rt::pick(96, 112)); };

/// `alloc::vec::Header<slab::cache::Track>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T20_Header {
    pub f0: *mut u8,
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T20_Header>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T20_Header, f0) == 0); assert!(core::mem::offset_of!(T20_Header, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T20_Header, f2) == rt::pick(8, 16)); };

/// `alloc::vec::Vec<slab::cache::Track, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T19_Vec {
    pub f0: T20_Header,
    pub f1: T11_Global,
}
const _: () = { rt::check_layout::<T19_Vec>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T19_Vec, f0) == 0); assert!(core::mem::offset_of!(T19_Vec, f1) == rt::pick(12, 24)); };

/// `slab::cache::Cache`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T7_Cache {
    pub f0: T8_StreamSlab,
    pub f1: T15_Arena,
    pub f2: T19_Vec,
    pub f3: T12_Vec,
    pub f4: u64,
    pub f5: u32,
}
const _: () = { rt::check_layout::<T7_Cache>(rt::pick(208, 272), 16); assert!(core::mem::offset_of!(T7_Cache, f0) == 0); assert!(core::mem::offset_of!(T7_Cache, f1) == rt::pick(48, 80)); assert!(core::mem::offset_of!(T7_Cache, f2) == rt::pick(160, 208)); assert!(core::mem::offset_of!(T7_Cache, f3) == rt::pick(172, 232)); assert!(core::mem::offset_of!(T7_Cache, f4) == rt::pick(184, 256)); assert!(core::mem::offset_of!(T7_Cache, f5) == rt::pick(192, 264)); };

/// `core::option::Option<slab::cache::TrackId>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T21_Option(rt::Blob<{ 8 }, { 3 }>);
const _: () = { rt::check_layout::<T21_Option>(24, 8); };

impl T21_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 8, 0);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T2_TrackId) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 1);
        it
    }

}

impl rt::Enum for T21_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        match rt::tag(start, 0, 8) { 0 => 0, 1 => 1, _ => rt::unreachable() }
    }
}

/// `slab::store::SliceRef`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T23_SliceRef {
    pub f0: u32,
    pub f1: u32,
    pub f2: u32,
}
const _: () = { rt::check_layout::<T23_SliceRef>(12, 4); assert!(core::mem::offset_of!(T23_SliceRef, f0) == 0); assert!(core::mem::offset_of!(T23_SliceRef, f1) == 4); assert!(core::mem::offset_of!(T23_SliceRef, f2) == 8); };

/// `core::option::Option<slab::store::SliceRef>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T22_Option(rt::Blob<{ 4 }, { 4 }>);
const _: () = { rt::check_layout::<T22_Option>(16, 4); };

impl T22_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 4, 0);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T23_SliceRef) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 4, f0); rt::put_tag(start, 0, 4, 1);
        it
    }

}

impl rt::Enum for T22_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        match rt::tag(start, 0, 4) { 0 => 0, 1 => 1, _ => rt::unreachable() }
    }
}

/// `core::slice::MutSlice<u8>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T25_MutSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T25_MutSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T25_MutSlice, f0) == 0); assert!(core::mem::offset_of!(T25_MutSlice, f1) == rt::pick(4, 8)); };

/// `core::option::Option<core::slice::MutSlice<u8>>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T24_Option(rt::Blob<{ rt::pick(4, 8) }, { 2 }>);
const _: () = { rt::check_layout::<T24_Option>(rt::pick(8, 16), rt::pick(4, 8)); };

impl T24_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put_tag(start, 0, 4, 0); } else { rt::put_tag(start, 0, 8, 0); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T25_MutSlice) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T24_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 4) { 0 => 0, _ => 1 } } else { match rt::tag(start, 0, 8) { 0 => 0, _ => 1 } }
    }
}

/// `core::ops::range::RangeInclusive<u32>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T26_RangeInclusive {
    pub f0: u32,
    pub f1: u32,
    pub f2: bool,
}
const _: () = { rt::check_layout::<T26_RangeInclusive>(12, 4); assert!(core::mem::offset_of!(T26_RangeInclusive, f0) == 0); assert!(core::mem::offset_of!(T26_RangeInclusive, f1) == 4); assert!(core::mem::offset_of!(T26_RangeInclusive, f2) == 8); };

/// `slab::arena::Meta`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T27_Meta {
    pub f4: u64,
    pub f5: u64,
    pub f0: u32,
    pub f3: u32,
    pub f1: bool,
    pub f2: bool,
}
const _: () = { rt::check_layout::<T27_Meta>(32, 8); assert!(core::mem::offset_of!(T27_Meta, f4) == 0); assert!(core::mem::offset_of!(T27_Meta, f5) == 8); assert!(core::mem::offset_of!(T27_Meta, f0) == 16); assert!(core::mem::offset_of!(T27_Meta, f3) == 20); assert!(core::mem::offset_of!(T27_Meta, f1) == 24); assert!(core::mem::offset_of!(T27_Meta, f2) == 25); };

/// `core::option::Option<non_null>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T28_Option(rt::Blob<{ rt::pick(4, 8) }, { 1 }>);
const _: () = { rt::check_layout::<T28_Option>(rt::pick(4, 8), rt::pick(4, 8)); };

impl T28_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put_tag(start, 0, 4, 0); } else { rt::put_tag(start, 0, 8, 0); }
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

impl rt::Enum for T28_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 4) { 0 => 0, _ => 1 } } else { match rt::tag(start, 0, 8) { 0 => 0, _ => 1 } }
    }
}

/// `core::slice::RefSlice<slab::cache::Track>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T29_RefSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T29_RefSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T29_RefSlice, f0) == 0); assert!(core::mem::offset_of!(T29_RefSlice, f1) == rt::pick(4, 8)); };

/// `core::slice::MutSlice<slab::cache::Track>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T30_MutSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T30_MutSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T30_MutSlice, f0) == 0); assert!(core::mem::offset_of!(T30_MutSlice, f1) == rt::pick(4, 8)); };

/// `core::option::Option<slab::arena::Meta>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T31_Option(rt::Blob<{ 8 }, { 4 }>);
const _: () = { rt::check_layout::<T31_Option>(32, 8); };

impl T31_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 25, 1, 2);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T27_Meta) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T31_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        match rt::tag(start, 25, 1) { 2 => 0, _ => 1 }
    }
}

/// `core::slice::RefSlice<slab::store::SliceRef>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T32_RefSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T32_RefSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T32_RefSlice, f0) == 0); assert!(core::mem::offset_of!(T32_RefSlice, f1) == rt::pick(4, 8)); };

/// `alloc::vec::block::Slots<slab::arena::GroupId>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T34_Slots {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T34_Slots>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T34_Slots, f0) == 0); assert!(core::mem::offset_of!(T34_Slots, f1) == rt::pick(4, 8)); };

/// `std::collections::vec_deque::VecDeque<slab::arena::GroupId>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T33_VecDeque {
    pub f0: T34_Slots,
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T33_VecDeque>(rt::pick(16, 32), rt::pick(4, 8)); assert!(core::mem::offset_of!(T33_VecDeque, f0) == 0); assert!(core::mem::offset_of!(T33_VecDeque, f1) == rt::pick(8, 16)); assert!(core::mem::offset_of!(T33_VecDeque, f2) == rt::pick(12, 24)); };

/// `core::str::parse::IntErrorKind`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T37_IntErrorKind(rt::Blob<{ 1 }, { 1 }>);
const _: () = { rt::check_layout::<T37_IntErrorKind>(1, 1); };

impl T37_IntErrorKind {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 0);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 1);
        it
    }

    #[inline(always)]
    pub const unsafe fn v2() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 2);
        it
    }

    #[inline(always)]
    pub const unsafe fn v3() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 3);
        it
    }

    #[inline(always)]
    pub const unsafe fn v4() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 4);
        it
    }

}

impl rt::Enum for T37_IntErrorKind {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        match rt::tag(start, 0, 1) { 0 => 0, 1 => 1, 2 => 2, 3 => 3, 4 => 4, _ => rt::unreachable() }
    }
}

/// `core::num::TryFromIntError`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T36_TryFromIntError {
    pub f0: T37_IntErrorKind,
}
const _: () = { rt::check_layout::<T36_TryFromIntError>(1, 1); assert!(core::mem::offset_of!(T36_TryFromIntError, f0) == 0); };

/// `core::result::Result<u32, core::num::TryFromIntError>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T35_Result(rt::Blob<{ 4 }, { 2 }>);
const _: () = { rt::check_layout::<T35_Result>(8, 4); };

impl T35_Result {
    #[inline(always)]
    pub const unsafe fn v0(f0: u32) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 4, f0); rt::put_tag(start, 0, 1, 0);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T36_TryFromIntError) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 1, f0); rt::put_tag(start, 0, 1, 1);
        it
    }

}

impl rt::Enum for T35_Result {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        match rt::tag(start, 0, 1) { 0 => 0, 1 => 1, _ => rt::unreachable() }
    }
}

/// `core::slice::RefSlice<u32>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T38_RefSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T38_RefSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T38_RefSlice, f0) == 0); assert!(core::mem::offset_of!(T38_RefSlice, f1) == rt::pick(4, 8)); };

/// `slab::cache::Track`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T39_Track {
    pub f0: u64,
    pub f1: bool,
    pub f2: T3_Option,
    pub f3: T33_VecDeque,
    pub f4: usize,
    pub f5: u64,
    pub f6: u64,
}
const _: () = { rt::check_layout::<T39_Track>(rt::pick(80, 96), 8); assert!(core::mem::offset_of!(T39_Track, f0) == 0); assert!(core::mem::offset_of!(T39_Track, f1) == 8); assert!(core::mem::offset_of!(T39_Track, f2) == 16); assert!(core::mem::offset_of!(T39_Track, f3) == 40); assert!(core::mem::offset_of!(T39_Track, f4) == rt::pick(56, 72)); assert!(core::mem::offset_of!(T39_Track, f5) == rt::pick(64, 80)); assert!(core::mem::offset_of!(T39_Track, f6) == rt::pick(72, 88)); };

/// `core::option::Option<u64>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T40_Option(rt::Blob<{ 8 }, { 2 }>);
const _: () = { rt::check_layout::<T40_Option>(16, 8); };

impl T40_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 8, 0);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: u64) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 1);
        it
    }

}

impl rt::Enum for T40_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        match rt::tag(start, 0, 8) { 0 => 0, 1 => 1, _ => rt::unreachable() }
    }
}

/// `slab::cache::Payment`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T41_Payment {
    pub f0: u64,
    pub f1: u64,
}
const _: () = { rt::check_layout::<T41_Payment>(16, 8); assert!(core::mem::offset_of!(T41_Payment, f0) == 0); assert!(core::mem::offset_of!(T41_Payment, f1) == 8); };

/// `core::slice::RefSlice<slab::store::Slab>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T43_RefSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T43_RefSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T43_RefSlice, f0) == 0); assert!(core::mem::offset_of!(T43_RefSlice, f1) == rt::pick(4, 8)); };

/// `core::slice::iter::Iter<slab::store::Slab>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T42_Iter {
    pub f0: T43_RefSlice,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T42_Iter>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T42_Iter, f0) == 0); assert!(core::mem::offset_of!(T42_Iter, f1) == rt::pick(8, 16)); };

/// `slab::store::Lane`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T44_Lane(rt::Blob<{ 1 }, { 1 }>);
const _: () = { rt::check_layout::<T44_Lane>(1, 1); };

impl T44_Lane {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 0);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 1);
        it
    }

}

impl rt::Enum for T44_Lane {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        match rt::tag(start, 0, 1) { 0 => 0, 1 => 1, _ => rt::unreachable() }
    }
}

/// `core::slice::MutSlice<slab::store::Slab>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T45_MutSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T45_MutSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T45_MutSlice, f0) == 0); assert!(core::mem::offset_of!(T45_MutSlice, f1) == rt::pick(4, 8)); };

/// `generated_5515cc7a453fbe40<core::slice::RefSlice<u8>, core::slice::RefSlice<u8>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T46_generated_5515cc7a453fbe40 {
    pub f0: T1_RefSlice,
    pub f1: T1_RefSlice,
}
const _: () = { rt::check_layout::<T46_generated_5515cc7a453fbe40>(rt::pick(16, 32), rt::pick(4, 8)); assert!(core::mem::offset_of!(T46_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T46_generated_5515cc7a453fbe40, f1) == rt::pick(8, 16)); };

/// `alloc::vec::Header<u8>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T49_Header {
    pub f0: *mut u8,
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T49_Header>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T49_Header, f0) == 0); assert!(core::mem::offset_of!(T49_Header, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T49_Header, f2) == rt::pick(8, 16)); };

/// `alloc::vec::Vec<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T48_Vec {
    pub f0: T49_Header,
    pub f1: T11_Global,
}
const _: () = { rt::check_layout::<T48_Vec>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T48_Vec, f0) == 0); assert!(core::mem::offset_of!(T48_Vec, f1) == rt::pick(12, 24)); };

/// `slab::store::Slab`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T47_Slab {
    pub f0: T48_Vec,
    pub f1: usize,
    pub f2: u32,
}
const _: () = { rt::check_layout::<T47_Slab>(rt::pick(20, 40), rt::pick(4, 8)); assert!(core::mem::offset_of!(T47_Slab, f0) == 0); assert!(core::mem::offset_of!(T47_Slab, f1) == rt::pick(12, 24)); assert!(core::mem::offset_of!(T47_Slab, f2) == rt::pick(16, 32)); };

/// `generated_5515cc7a453fbe40<core::slice::MutSlice<u8>, core::slice::MutSlice<u8>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T50_generated_5515cc7a453fbe40 {
    pub f0: T25_MutSlice,
    pub f1: T25_MutSlice,
}
const _: () = { rt::check_layout::<T50_generated_5515cc7a453fbe40>(rt::pick(16, 32), rt::pick(4, 8)); assert!(core::mem::offset_of!(T50_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T50_generated_5515cc7a453fbe40, f1) == rt::pick(8, 16)); };

/// `alloc::vec::Header<slab::cases::Written>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T52_Header {
    pub f0: *mut u8,
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T52_Header>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T52_Header, f0) == 0); assert!(core::mem::offset_of!(T52_Header, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T52_Header, f2) == rt::pick(8, 16)); };

/// `alloc::vec::Vec<slab::cases::Written, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T51_Vec {
    pub f0: T52_Header,
    pub f1: T11_Global,
}
const _: () = { rt::check_layout::<T51_Vec>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T51_Vec, f0) == 0); assert!(core::mem::offset_of!(T51_Vec, f1) == rt::pick(12, 24)); };

/// `alloc::vec::Header<slab::cache::TrackId>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T54_Header {
    pub f0: *mut u8,
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T54_Header>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T54_Header, f0) == 0); assert!(core::mem::offset_of!(T54_Header, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T54_Header, f2) == rt::pick(8, 16)); };

/// `alloc::vec::Vec<slab::cache::TrackId, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T53_Vec {
    pub f0: T54_Header,
    pub f1: T11_Global,
}
const _: () = { rt::check_layout::<T53_Vec>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T53_Vec, f0) == 0); assert!(core::mem::offset_of!(T53_Vec, f1) == rt::pick(12, 24)); };

/// `core::slice::iter::Iter<u8>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T55_Iter {
    pub f0: T1_RefSlice,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T55_Iter>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T55_Iter, f0) == 0); assert!(core::mem::offset_of!(T55_Iter, f1) == rt::pick(8, 16)); };

/// `slab::cases::Written`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T56_Written {
    pub f0: T0_GroupId,
    pub f1: T48_Vec,
    pub f2: u32,
}
const _: () = { rt::check_layout::<T56_Written>(rt::pick(32, 48), 8); assert!(core::mem::offset_of!(T56_Written, f0) == 0); assert!(core::mem::offset_of!(T56_Written, f1) == 16); assert!(core::mem::offset_of!(T56_Written, f2) == rt::pick(28, 40)); };

/// `core::panicking::Location`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T57_Location(rt::Blob<{ 8 }, { 2 }>);
const _: () = { rt::check_layout::<T57_Location>(16, 8); };

impl T57_Location {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put_tag(start, 0, 4, 0); } else { rt::put_tag(start, 0, 8, 0); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: *mut u8, f1: u64) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put(start, 4, f0); rt::put(start, 8, f1); rt::put_tag(start, 0, 4, 1); } else { rt::put(start, 0, f0); rt::put(start, 8, f1); }
        it
    }

}

impl rt::Enum for T57_Location {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 4) { 0 => 0, 1 => 1, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8) { 0 => 0, _ => 1 } }
    }
}

/// `core::slice::RefSlice<slab::cases::Written>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T59_RefSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T59_RefSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T59_RefSlice, f0) == 0); assert!(core::mem::offset_of!(T59_RefSlice, f1) == rt::pick(4, 8)); };

/// `core::slice::iter::Iter<slab::cases::Written>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T58_Iter {
    pub f0: T59_RefSlice,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T58_Iter>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T58_Iter, f0) == 0); assert!(core::mem::offset_of!(T58_Iter, f1) == rt::pick(8, 16)); };

/// `core::slice::RefSlice<slab::cache::TrackId>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T60_RefSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T60_RefSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T60_RefSlice, f0) == 0); assert!(core::mem::offset_of!(T60_RefSlice, f1) == rt::pick(4, 8)); };

/// `core::slice::MutSlice<slab::cases::Written>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T61_MutSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T61_MutSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T61_MutSlice, f0) == 0); assert!(core::mem::offset_of!(T61_MutSlice, f1) == rt::pick(4, 8)); };

/// `core::option::Option<bool>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T62_Option(rt::Blob<{ 1 }, { 1 }>);
const _: () = { rt::check_layout::<T62_Option>(1, 1); };

impl T62_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 2);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: bool) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T62_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        match rt::tag(start, 0, 1) { 2 => 0, _ => 1 }
    }
}

/// `alloc::vec::Header<slab::cases::Held>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T64_Header {
    pub f0: *mut u8,
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T64_Header>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T64_Header, f0) == 0); assert!(core::mem::offset_of!(T64_Header, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T64_Header, f2) == rt::pick(8, 16)); };

/// `alloc::vec::Vec<slab::cases::Held, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T63_Vec {
    pub f0: T64_Header,
    pub f1: T11_Global,
}
const _: () = { rt::check_layout::<T63_Vec>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T63_Vec, f0) == 0); assert!(core::mem::offset_of!(T63_Vec, f1) == rt::pick(12, 24)); };

/// `slab::cases::Held`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T65_Held {
    pub f0: T23_SliceRef,
    pub f1: T48_Vec,
}
const _: () = { rt::check_layout::<T65_Held>(rt::pick(24, 40), rt::pick(4, 8)); assert!(core::mem::offset_of!(T65_Held, f0) == 0); assert!(core::mem::offset_of!(T65_Held, f1) == rt::pick(12, 16)); };

/// `core::slice::RefSlice<slab::cases::Held>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T67_RefSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T67_RefSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T67_RefSlice, f0) == 0); assert!(core::mem::offset_of!(T67_RefSlice, f1) == rt::pick(4, 8)); };

/// `core::slice::iter::Iter<slab::cases::Held>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T66_Iter {
    pub f0: T67_RefSlice,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T66_Iter>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T66_Iter, f0) == 0); assert!(core::mem::offset_of!(T66_Iter, f1) == rt::pick(8, 16)); };

/// `core::slice::MutSlice<slab::cases::Held>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T68_MutSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T68_MutSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T68_MutSlice, f0) == 0); assert!(core::mem::offset_of!(T68_MutSlice, f1) == rt::pick(4, 8)); };

/// `slab::cache::Written`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T69_Written {
    pub f1: u64,
    pub f0: u32,
}
const _: () = { rt::check_layout::<T69_Written>(16, 8); assert!(core::mem::offset_of!(T69_Written, f1) == 0); assert!(core::mem::offset_of!(T69_Written, f0) == 8); };

/// `alloc::vec::Header<slab::store::SliceRef>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T73_Header {
    pub f0: *mut u8,
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T73_Header>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T73_Header, f0) == 0); assert!(core::mem::offset_of!(T73_Header, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T73_Header, f2) == rt::pick(8, 16)); };

/// `alloc::vec::Vec<slab::store::SliceRef, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T72_Vec {
    pub f0: T73_Header,
    pub f1: T11_Global,
}
const _: () = { rt::check_layout::<T72_Vec>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T72_Vec, f0) == 0); assert!(core::mem::offset_of!(T72_Vec, f1) == rt::pick(12, 24)); };

/// `slab::arena::Frames`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T71_Frames {
    pub f0: T72_Vec,
    pub f1: T12_Vec,
}
const _: () = { rt::check_layout::<T71_Frames>(rt::pick(24, 48), rt::pick(4, 8)); assert!(core::mem::offset_of!(T71_Frames, f0) == 0); assert!(core::mem::offset_of!(T71_Frames, f1) == rt::pick(12, 24)); };

/// `slab::arena::Group`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T70_Group {
    pub f0: u64,
    pub f1: bool,
    pub f2: T27_Meta,
    pub f3: T71_Frames,
}
const _: () = { rt::check_layout::<T70_Group>(rt::pick(72, 96), 8); assert!(core::mem::offset_of!(T70_Group, f0) == 0); assert!(core::mem::offset_of!(T70_Group, f1) == 8); assert!(core::mem::offset_of!(T70_Group, f2) == 16); assert!(core::mem::offset_of!(T70_Group, f3) == 48); };

/// `slab::policy::Weight`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T74_Weight {
    pub f0: u64,
    pub f1: u64,
    pub f2: u64,
    pub f3: u64,
}
const _: () = { rt::check_layout::<T74_Weight>(32, 8); assert!(core::mem::offset_of!(T74_Weight, f0) == 0); assert!(core::mem::offset_of!(T74_Weight, f1) == 8); assert!(core::mem::offset_of!(T74_Weight, f2) == 16); assert!(core::mem::offset_of!(T74_Weight, f3) == 24); };

/// `core::slice::MutSlice<slab::arena::Group>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T75_MutSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T75_MutSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T75_MutSlice, f0) == 0); assert!(core::mem::offset_of!(T75_MutSlice, f1) == rt::pick(4, 8)); };

/// `core::slice::RefSlice<slab::arena::Group>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T76_RefSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T76_RefSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T76_RefSlice, f0) == 0); assert!(core::mem::offset_of!(T76_RefSlice, f1) == rt::pick(4, 8)); };

/// `slab::arena::Taken`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T77_Taken {
    pub f0: u64,
    pub f1: T72_Vec,
}
const _: () = { rt::check_layout::<T77_Taken>(rt::pick(24, 32), 8); assert!(core::mem::offset_of!(T77_Taken, f0) == 0); assert!(core::mem::offset_of!(T77_Taken, f1) == 8); };

/// `core::option::Option<slab::arena::Taken>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T78_Option(rt::Blob<{ 8 }, { rt::pick(3, 4) }>);
const _: () = { rt::check_layout::<T78_Option>(rt::pick(24, 32), 8); };

impl T78_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put_tag(start, 8, 4, 0); } else { rt::put_tag(start, 8, 8, 0); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T77_Taken) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T78_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 8, 4) { 0 => 0, _ => 1 } } else { match rt::tag(start, 8, 8) { 0 => 0, _ => 1 } }
    }
}

/// `alloc::vec::editing::impl-Vec-T-A::extend_from_slice::closure-1<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::clone::impl-Clone-for-T<u8>, core::slice::RefSlice<u8>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T79_closure_1 {
    pub f0: T1_RefSlice,
}
const _: () = { rt::check_layout::<T79_closure_1>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T79_closure_1, f0) == 0); };

/// `core::str::RefStr`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T80_RefStr {
    pub f0: T1_RefSlice,
}
const _: () = { rt::check_layout::<T80_RefStr>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T80_RefStr, f0) == 0); };

/// `generated_7f443bcd057b90f4`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T81_generated_7f443bcd057b90f4(rt::Blob<{ 1 }, { 0 }>);
const _: () = { rt::check_layout::<T81_generated_7f443bcd057b90f4>(0, 1); };

impl T81_generated_7f443bcd057b90f4 {
}

impl rt::Enum for T81_generated_7f443bcd057b90f4 {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        rt::unreachable()
    }
}

/// `core::result::Result<u64, core::num::TryFromIntError>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T82_Result(rt::Blob<{ 8 }, { 2 }>);
const _: () = { rt::check_layout::<T82_Result>(16, 8); };

impl T82_Result {
    #[inline(always)]
    pub const unsafe fn v0(f0: u64) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 8, f0); rt::put_tag(start, 0, 1, 0);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T36_TryFromIntError) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 1, f0); rt::put_tag(start, 0, 1, 1);
        it
    }

}

impl rt::Enum for T82_Result {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        match rt::tag(start, 0, 1) { 0 => 0, 1 => 1, _ => rt::unreachable() }
    }
}

/// `core::slot::Slot<slab::arena::GroupId>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T83_Slot {
    pub f0: rt::Blob<{ 8 }, { 2 }>,
}
const _: () = { rt::check_layout::<T83_Slot>(16, 8); assert!(core::mem::offset_of!(T83_Slot, f0) == 0); };

/// `core::slice::MutSlice<core::slot::Slot<slab::arena::GroupId>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T84_MutSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T84_MutSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T84_MutSlice, f0) == 0); assert!(core::mem::offset_of!(T84_MutSlice, f1) == rt::pick(4, 8)); };

/// `core::slice::MutSlice<core::slot::Slot<u8>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T85_MutSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T85_MutSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T85_MutSlice, f0) == 0); assert!(core::mem::offset_of!(T85_MutSlice, f1) == rt::pick(4, 8)); };

/// `core::panicking::LocationText`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T86_LocationText {
    pub f1: usize,
    pub f0: [u8; 277],
}
const _: () = { rt::check_layout::<T86_LocationText>(rt::pick(284, 288), rt::pick(4, 8)); assert!(core::mem::offset_of!(T86_LocationText, f1) == 0); assert!(core::mem::offset_of!(T86_LocationText, f0) == rt::pick(4, 8)); };

/// `core::result::Result<bool, bool>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T87_Result(rt::Blob<{ 1 }, { 2 }>);
const _: () = { rt::check_layout::<T87_Result>(2, 1); };

impl T87_Result {
    #[inline(always)]
    pub const unsafe fn v0(f0: bool) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 1, f0); rt::put_tag(start, 0, 1, 0);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: bool) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 1, f0); rt::put_tag(start, 0, 1, 1);
        it
    }

}

impl rt::Enum for T87_Result {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        match rt::tag(start, 0, 1) { 0 => 0, 1 => 1, _ => rt::unreachable() }
    }
}

/// `core::option::Option<usize>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T88_Option(rt::Blob<{ rt::pick(4, 8) }, { 2 }>);
const _: () = { rt::check_layout::<T88_Option>(rt::pick(8, 16), rt::pick(4, 8)); };

impl T88_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put_tag(start, 0, 4, 0); } else { rt::put_tag(start, 0, 8, 0); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: usize) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put(start, 4, f0); rt::put_tag(start, 0, 4, 1); } else { rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 1); }
        it
    }

}

impl rt::Enum for T88_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 4) { 0 => 0, 1 => 1, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8) { 0 => 0, 1 => 1, _ => rt::unreachable() } }
    }
}

/// `core::alloc::allocator::AllocError`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T90_AllocError {
}
const _: () = { rt::check_layout::<T90_AllocError>(0, 1); };

/// `core::result::Result<raw_pointer, core::alloc::allocator::AllocError>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T89_Result(rt::Blob<{ rt::pick(4, 8) }, { 2 }>);
const _: () = { rt::check_layout::<T89_Result>(rt::pick(8, 16), rt::pick(4, 8)); };

impl T89_Result {
    #[inline(always)]
    pub const unsafe fn v0(f0: *mut u8) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put(start, 4, f0); rt::put_tag(start, 0, 4, 0); } else { rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 0); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T90_AllocError) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put(start, 4, f0); rt::put_tag(start, 0, 4, 1); } else { rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 1); }
        it
    }

}

impl rt::Enum for T89_Result {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 4) { 0 => 0, 1 => 1, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8) { 0 => 0, 1 => 1, _ => rt::unreachable() } }
    }
}

/// `core::slice::RefSlice<core::slot::Slot<slab::arena::GroupId>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T91_RefSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T91_RefSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T91_RefSlice, f0) == 0); assert!(core::mem::offset_of!(T91_RefSlice, f1) == rt::pick(4, 8)); };

/// `core::slot::Slot<u8>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T92_Slot {
    pub f0: rt::Blob<{ 1 }, { 1 }>,
}
const _: () = { rt::check_layout::<T92_Slot>(1, 1); assert!(core::mem::offset_of!(T92_Slot, f0) == 0); };

/// `generated_f8fa5e1c5000811a<alloc::vec::Vec<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T93_generated_f8fa5e1c5000811a {
    pub f0: T48_Vec,
}
const _: () = { rt::check_layout::<T93_generated_f8fa5e1c5000811a>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T93_generated_f8fa5e1c5000811a, f0) == 0); };

/// `generated_5515cc7a453fbe40<[u8; 277], usize>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T94_generated_5515cc7a453fbe40 {
    pub f0: [u8; 277],
    pub f1: usize,
}
const _: () = { rt::check_layout::<T94_generated_5515cc7a453fbe40>(rt::pick(284, 288), rt::pick(4, 8)); assert!(core::mem::offset_of!(T94_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T94_generated_5515cc7a453fbe40, f1) == 280); };

/// `alloc::alloc::Ledger`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T95_Ledger {
    pub f0: u8,
}
const _: () = { rt::check_layout::<T95_Ledger>(1, 1); assert!(core::mem::offset_of!(T95_Ledger, f0) == 0); };

/// `core::slice::RefSlice<core::slot::Slot<u8>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T96_RefSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T96_RefSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T96_RefSlice, f0) == 0); assert!(core::mem::offset_of!(T96_RefSlice, f1) == rt::pick(4, 8)); };

/// `generated_2ddfb47c19085556<[u8; 256], usize, usize>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T97_generated_2ddfb47c19085556 {
    pub f0: [u8; 256],
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T97_generated_2ddfb47c19085556>(rt::pick(264, 272), rt::pick(4, 8)); assert!(core::mem::offset_of!(T97_generated_2ddfb47c19085556, f0) == 0); assert!(core::mem::offset_of!(T97_generated_2ddfb47c19085556, f1) == 256); assert!(core::mem::offset_of!(T97_generated_2ddfb47c19085556, f2) == rt::pick(260, 264)); };

/// `generated_5515cc7a453fbe40<[u8; 11], usize>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T98_generated_5515cc7a453fbe40 {
    pub f0: [u8; 11],
    pub f1: usize,
}
const _: () = { rt::check_layout::<T98_generated_5515cc7a453fbe40>(rt::pick(16, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T98_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T98_generated_5515cc7a453fbe40, f1) == rt::pick(12, 16)); };

/// `generated_5515cc7a453fbe40<usize, usize>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T99_generated_5515cc7a453fbe40 {
    pub f0: usize,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T99_generated_5515cc7a453fbe40>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T99_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T99_generated_5515cc7a453fbe40, f1) == rt::pick(4, 8)); };

/// `alloc::vec::Header<core::slot::Slot<u8>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T101_Header {
    pub f0: *mut u8,
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T101_Header>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T101_Header, f0) == 0); assert!(core::mem::offset_of!(T101_Header, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T101_Header, f2) == rt::pick(8, 16)); };

/// `alloc::vec::Vec<core::slot::Slot<u8>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T100_Vec {
    pub f0: T101_Header,
    pub f1: T11_Global,
}
const _: () = { rt::check_layout::<T100_Vec>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T100_Vec, f0) == 0); assert!(core::mem::offset_of!(T100_Vec, f1) == rt::pick(12, 24)); };

/// `generated_5515cc7a453fbe40<core::slice::MutSlice<core::slot::Slot<u8>>, core::slice::MutSlice<core::slot::Slot<u8>>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T102_generated_5515cc7a453fbe40 {
    pub f0: T85_MutSlice,
    pub f1: T85_MutSlice,
}
const _: () = { rt::check_layout::<T102_generated_5515cc7a453fbe40>(rt::pick(16, 32), rt::pick(4, 8)); assert!(core::mem::offset_of!(T102_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T102_generated_5515cc7a453fbe40, f1) == rt::pick(8, 16)); };

/// `generated_5515cc7a453fbe40<usize, bool>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T103_generated_5515cc7a453fbe40 {
    pub f0: usize,
    pub f1: bool,
}
const _: () = { rt::check_layout::<T103_generated_5515cc7a453fbe40>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T103_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T103_generated_5515cc7a453fbe40, f1) == rt::pick(4, 8)); };

/// `generated_5515cc7a453fbe40<core::slice::MutSlice<core::slot::Slot<slab::arena::GroupId>>, core::slice::MutSlice<core::slot::Slot<slab::arena::GroupId>>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T104_generated_5515cc7a453fbe40 {
    pub f0: T84_MutSlice,
    pub f1: T84_MutSlice,
}
const _: () = { rt::check_layout::<T104_generated_5515cc7a453fbe40>(rt::pick(16, 32), rt::pick(4, 8)); assert!(core::mem::offset_of!(T104_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T104_generated_5515cc7a453fbe40, f1) == rt::pick(8, 16)); };

/// `generated_2ddfb47c19085556<usize, usize, u64>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T105_generated_2ddfb47c19085556 {
    pub f0: usize,
    pub f1: usize,
    pub f2: u64,
}
const _: () = { rt::check_layout::<T105_generated_2ddfb47c19085556>(rt::pick(16, 24), 8); assert!(core::mem::offset_of!(T105_generated_2ddfb47c19085556, f0) == 0); assert!(core::mem::offset_of!(T105_generated_2ddfb47c19085556, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T105_generated_2ddfb47c19085556, f2) == rt::pick(8, 16)); };

/// `slab::cache::impl-Cache::advance`
pub unsafe fn f0_advance(mut _0: *mut u8, mut _1: u64) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: () = rt::zeroed();
    _2 = _0.wrapping_add(rt::pick(48, 80));
    _3 = f40_advance(_2, _1);
    return ();
}

/// `slab::cache::impl-Cache::allocated`
pub unsafe fn f1_allocated(mut _0: *mut u8) -> u64 {
    let mut _1: u64 = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    _2 = _0;
    _1 = f24_allocated(_2);
    return _1;
}

/// `slab::cache::impl-Cache::append`
pub unsafe fn f2_append(mut _0: *mut u8, mut _1: T0_GroupId, mut _2: T1_RefSlice) -> u32 {
    let mut _3: u32 = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: T26_RangeInclusive = rt::zeroed();
    let mut _6: u32 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: T14_Option = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: u32 = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _14: T0_GroupId = rt::zeroed();
    let mut _15: T1_RefSlice = rt::zeroed();
    let mut _16: bool = rt::zeroed();
    let mut _17: u32 = rt::zeroed();
    let mut _18: bool = rt::zeroed();
    let mut _19: bool = rt::zeroed();
    let mut _20: bool = rt::zeroed();
    let mut _21: *mut u8 = rt::zeroed();
    let mut _22: bool = rt::zeroed();
    let mut _23: *mut u8 = rt::zeroed();
    let mut _24: *mut u8 = rt::zeroed();
    let mut _26: usize = rt::zeroed();
    let mut _27: u32 = rt::zeroed();
    let mut _28: () = rt::zeroed();
    _4 = f41_is_empty(_2);
    if _4 {
        return 0u32;
    }
    _7 = _0.wrapping_add(rt::pick(48, 80));
    _6 = f42_slots(_7);
    _5 = f43_new(0u32, _6);
    'b0: {
        'b1: {
            {
                let mut storage = core::mem::MaybeUninit::<T26_RangeInclusive>::uninit();
                _8 = (&raw mut storage).cast::<u8>();
                _8.cast::<T26_RangeInclusive>().write(_5);
                'b2: {
                    'l3: loop {
                        _10 = _8;
                        _9 = f44_next(_10);
                        _27 = rt::Enum::variant_of(&_9);
                        match _27 as u32 {
                            1 => {
                                _14 = _1;
                                _26 = _2.f1;
                                _24 = _2.f0;
                                _15 = T1_RefSlice { f0: _24, f1: _26 };
                                _13 = _0;
                                _11 = f45_try_append(_13, _14, _15);
                                _16 = _11 > 0u32;
                                if _16 {
                                    _17 = _11;
                                    _24 = _8;
                                    _28 = f46_drop(_24);
                                    return _17;
                                }
                                'b4: {
                                    'b5: {
                                        'b6: {
                                            'b7: {
                                                _21 = _0;
                                                _20 = f6_contains(_21, _1);
                                                _18 = !_20;
                                                if _18 {
                                                } else {
                                                    break 'b7;
                                                }
                                                break 'b6;
                                            }
                                            _23 = _0;
                                            _22 = f47_reclaim(_23);
                                            _19 = !_22;
                                            if _19 {
                                            } else {
                                                break 'b5;
                                            }
                                        }
                                        break 'b2;
                                    }
                                }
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
                _24 = _8;
                _28 = f46_drop(_24);
            }
            break 'b0;
        }
    }
    _3 = 0u32;
    return _3;
}

/// `slab::cache::impl-Cache::begin`
pub unsafe fn f3_begin(mut _0: *mut u8, mut _1: T2_TrackId) -> T3_Option {
    let mut _2: T3_Option = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: u32 = rt::zeroed();
    let mut _5: u64 = rt::zeroed();
    let mut _6: u64 = rt::zeroed();
    let mut _7: T0_GroupId = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: T28_Option = rt::zeroed();
    let mut _10: T29_RefSlice = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    let mut _13: u32 = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    let mut _15: T3_Option = rt::zeroed();
    let mut _16: bool = rt::zeroed();
    let mut _17: bool = rt::zeroed();
    let mut _18: bool = rt::zeroed();
    let mut _19: u64 = rt::zeroed();
    let mut _20: u64 = rt::zeroed();
    let mut _21: T3_Option = rt::zeroed();
    let mut _22: *mut u8 = rt::zeroed();
    let mut _23: *mut u8 = rt::zeroed();
    let mut _24: T3_Option = rt::zeroed();
    let mut _26: *mut u8 = rt::zeroed();
    let mut _27: T27_Meta = rt::zeroed();
    let mut _28: T0_GroupId = rt::zeroed();
    let mut _29: T3_Option = rt::zeroed();
    let mut _30: T28_Option = rt::zeroed();
    let mut _31: T30_MutSlice = rt::zeroed();
    let mut _32: *mut u8 = rt::zeroed();
    let mut _33: usize = rt::zeroed();
    let mut _34: *mut u8 = rt::zeroed();
    let mut _35: T3_Option = rt::zeroed();
    let mut _36: T3_Option = rt::zeroed();
    let mut _37: *mut u8 = rt::zeroed();
    let mut _38: T0_GroupId = rt::zeroed();
    let mut _39: *mut u8 = rt::zeroed();
    let mut _40: () = rt::zeroed();
    let mut _41: T31_Option = rt::zeroed();
    let mut _42: *mut u8 = rt::zeroed();
    let mut _43: T27_Meta = rt::zeroed();
    let mut _44: bool = rt::zeroed();
    let mut _46: *mut u8 = rt::zeroed();
    let mut _47: T0_GroupId = rt::zeroed();
    let mut _48: T27_Meta = rt::zeroed();
    let mut _49: u32 = rt::zeroed();
    let mut _50: bool = rt::zeroed();
    let mut _51: u32 = rt::zeroed();
    let mut _52: u64 = rt::zeroed();
    let mut _53: u64 = rt::zeroed();
    let mut _54: *mut u8 = rt::zeroed();
    let mut _55: () = rt::zeroed();
    let mut _56: u64 = rt::zeroed();
    let mut _57: *mut u8 = rt::zeroed();
    let mut _58: *mut u8 = rt::zeroed();
    let mut _59: () = rt::zeroed();
    let mut _63: u32 = rt::zeroed();
    _11 = _0.wrapping_add(rt::pick(160, 208));
    _10 = f48_deref(_11);
    _13 = _1.f0;
    _12 = _13 as usize;
    _9 = f49_get(_10, _12);
    _63 = rt::Enum::variant_of(&_9);
    match _63 as u32 {
        1 => {
            _14 = rt::field::<_, *mut u8>(&_9, 1, 0);
            _3 = _14;
        }
        0 => {
            _15 = T3_Option::v0();
            return _15;
        }
        _ => {
            rt::unreachable();
        }
    }
    'b0: {
        'b1: {
            'b2: {
                'b3: {
                    _18 = _3.wrapping_add(8).cast::<bool>().read();
                    _16 = !_18;
                    if _16 {
                    } else {
                        break 'b3;
                    }
                    break 'b2;
                }
                _19 = _3.cast::<u64>().read();
                _20 = _1.f1;
                _17 = _19 != _20;
                if _17 {
                } else {
                    break 'b1;
                }
            }
            _21 = T3_Option::v0();
            return _21;
        }
    }
    _4 = _1.f0;
    _5 = f50_overhead();
    _23 = _0.wrapping_add(rt::pick(48, 80));
    _22 = f51_pool(_23);
    _6 = f52_stamp(_22, 0u64);
    _27 = T27_Meta { f0: _4, f1: true, f2: false, f3: 0u32, f4: _5, f5: _6 };
    _26 = _0.wrapping_add(rt::pick(48, 80));
    _24 = f53_begin(_26, _27);
    _63 = rt::Enum::variant_of(&_24);
    match _63 as u32 {
        1 => {
            _28 = rt::field::<_, T0_GroupId>(&_24, 1, 8);
            _7 = _28;
        }
        0 => {
            _29 = T3_Option::v0();
            return _29;
        }
        _ => {
            rt::unreachable();
        }
    }
    _32 = _0.wrapping_add(rt::pick(160, 208));
    _31 = f54_deref_mut(_32);
    _33 = _4 as usize;
    _30 = f55_get_mut(_31, _33);
    _63 = rt::Enum::variant_of(&_30);
    match _63 as u32 {
        1 => {
            _34 = rt::field::<_, *mut u8>(&_30, 1, 0);
            _8 = _34;
        }
        0 => {
            _35 = T3_Option::v0();
            return _35;
        }
        _ => {
            rt::unreachable();
        }
    }
    'b4: {
        'b5: {
            _37 = _8.wrapping_add(16);
            _36 = f56_replace(_37, _7);
            _63 = rt::Enum::variant_of(&_36);
            match _63 as u32 {
                1 => {
                }
                _ => {
                    break 'b5;
                }
            }
            _38 = rt::field::<_, T0_GroupId>(&_36, 1, 8);
            _39 = _8.wrapping_add(40);
            _40 = f57_push_back(_39, _38);
            'b6: {
                'b7: {
                    _42 = _0.wrapping_add(rt::pick(48, 80));
                    _41 = f58_meta(_42, _38);
                    _63 = rt::Enum::variant_of(&_41);
                    match _63 as u32 {
                        1 => {
                        }
                        _ => {
                            break 'b7;
                        }
                    }
                    _43 = rt::field::<_, T27_Meta>(&_41, 1, 0);
                    _47 = _38;
                    _49 = _43.f0;
                    _50 = _43.f2;
                    _51 = _43.f3;
                    _52 = _43.f4;
                    _53 = _43.f5;
                    _48 = T27_Meta { f0: _49, f1: false, f2: _50, f3: _51, f4: _52, f5: _53 };
                    _46 = _0.wrapping_add(rt::pick(48, 80));
                    _44 = f59_set(_46, _47, _48);
                    break 'b6;
                }
            }
            break 'b4;
        }
    }
    _54 = _0;
    _55 = f60_forget(_54, _4);
    _57 = _0;
    _56 = f61_wrote(_57, _4, _5);
    _58 = _0;
    _59 = f62_settle(_58, _4);
    _2 = T3_Option::v1(_7);
    return _2;
}

/// `slab::cache::impl-Cache::chunk`
pub unsafe fn f4_chunk(mut _0: *mut u8, mut _1: T0_GroupId, mut _2: u32) -> T4_Option {
    let mut _3: T4_Option = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: T28_Option = rt::zeroed();
    let mut _7: T32_RefSlice = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: T28_Option = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _14: T4_Option = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _16: T4_Option = rt::zeroed();
    let mut _20: u32 = rt::zeroed();
    _4 = _0;
    _10 = _0.wrapping_add(rt::pick(48, 80));
    _9 = f63_frames(_10, _1);
    _20 = rt::Enum::variant_of(&_9);
    match _20 as u32 {
        1 => {
            _13 = rt::field::<_, *mut u8>(&_9, 1, 0);
            _8 = _13;
        }
        0 => {
            _14 = T4_Option::v0();
            return _14;
        }
        _ => {
            rt::unreachable();
        }
    }
    _11 = _8;
    _7 = f64_deref(_11);
    _12 = _2 as usize;
    _6 = f65_get(_7, _12);
    _20 = rt::Enum::variant_of(&_6);
    match _20 as u32 {
        1 => {
            _15 = rt::field::<_, *mut u8>(&_6, 1, 0);
            _5 = _15;
        }
        0 => {
            _16 = T4_Option::v0();
            return _16;
        }
        _ => {
            rt::unreachable();
        }
    }
    _3 = f28_get(_4, _5);
    return _3;
}

/// `slab::cache::impl-Cache::close`
pub unsafe fn f5_close(mut _0: *mut u8, mut _1: T2_TrackId) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: T28_Option = rt::zeroed();
    let mut _5: T30_MutSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: u32 = rt::zeroed();
    let mut _9: bool = rt::zeroed();
    let mut _10: bool = rt::zeroed();
    let mut _11: bool = rt::zeroed();
    let mut _12: u64 = rt::zeroed();
    let mut _13: u64 = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _16: u32 = rt::zeroed();
    let mut _17: () = rt::zeroed();
    let mut _18: T3_Option = rt::zeroed();
    let mut _19: *mut u8 = rt::zeroed();
    let mut _20: T0_GroupId = rt::zeroed();
    let mut _21: *mut u8 = rt::zeroed();
    let mut _22: () = rt::zeroed();
    let mut _23: *mut u8 = rt::zeroed();
    let mut _24: T33_VecDeque = rt::zeroed();
    let mut _25: T33_VecDeque = rt::zeroed();
    let mut _26: T3_Option = rt::zeroed();
    let mut _27: *mut u8 = rt::zeroed();
    let mut _28: *mut u8 = rt::zeroed();
    let mut _29: T0_GroupId = rt::zeroed();
    let mut _30: T31_Option = rt::zeroed();
    let mut _31: *mut u8 = rt::zeroed();
    let mut _32: T27_Meta = rt::zeroed();
    let mut _33: T0_GroupId = rt::zeroed();
    let mut _34: bool = rt::zeroed();
    let mut _36: *mut u8 = rt::zeroed();
    let mut _37: T0_GroupId = rt::zeroed();
    let mut _38: T27_Meta = rt::zeroed();
    let mut _39: u32 = rt::zeroed();
    let mut _40: u32 = rt::zeroed();
    let mut _41: u64 = rt::zeroed();
    let mut _42: u64 = rt::zeroed();
    let mut _43: u64 = rt::zeroed();
    let mut _45: *mut u8 = rt::zeroed();
    let mut _46: u32 = rt::zeroed();
    let mut _47: *mut u8 = rt::zeroed();
    let mut _48: *mut u8 = rt::zeroed();
    let mut _51: u32 = rt::zeroed();
    let mut _52: () = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T33_VecDeque>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        'b0: {
            'b1: {
                _6 = _0.wrapping_add(rt::pick(160, 208));
                _5 = f54_deref_mut(_6);
                _8 = _1.f0;
                _7 = _8 as usize;
                _4 = f55_get_mut(_5, _7);
                _51 = rt::Enum::variant_of(&_4);
                match _51 as u32 {
                    1 => {
                    }
                    _ => {
                        break 'b1;
                    }
                }
                _2 = rt::field::<_, *mut u8>(&_4, 1, 0);
                break 'b0;
            }
            return ();
        }
        'b2: {
            'b3: {
                'b4: {
                    'b5: {
                        _11 = _2.wrapping_add(8).cast::<bool>().read();
                        _9 = !_11;
                        if _9 {
                        } else {
                            break 'b5;
                        }
                        break 'b4;
                    }
                    _12 = _2.cast::<u64>().read();
                    _13 = _1.f1;
                    _10 = _12 != _13;
                    if _10 {
                    } else {
                        break 'b3;
                    }
                }
                return ();
            }
        }
        _2.wrapping_add(8).cast::<bool>().write(false);
        _16 = _1.f0;
        _15 = _0.wrapping_add(rt::pick(172, 232));
        _17 = f66_push(_15, _16);
        'b6: {
            'b7: {
                _19 = _2.wrapping_add(16);
                _18 = f67_take(_19);
                _51 = rt::Enum::variant_of(&_18);
                match _51 as u32 {
                    1 => {
                    }
                    _ => {
                        break 'b7;
                    }
                }
                _20 = rt::field::<_, T0_GroupId>(&_18, 1, 8);
                _21 = _2.wrapping_add(40);
                _22 = f57_push_back(_21, _20);
                break 'b6;
            }
        }
        _23 = _2.wrapping_add(40);
        _24 = f68_new();
        _25 = f69_replace(_23, _24);
        _3.cast::<T33_VecDeque>().write(_25);
        'b8: {
            'l9: loop {
                'b10: {
                    'b11: {
                        {
                            let mut storage = core::mem::MaybeUninit::<T0_GroupId>::uninit();
                            _28 = (&raw mut storage).cast::<u8>();
                            _27 = _3;
                            _26 = f70_pop_front(_27);
                            _51 = rt::Enum::variant_of(&_26);
                            match _51 as u32 {
                                1 => {
                                }
                                _ => {
                                    break 'b11;
                                }
                            }
                            _29 = rt::field::<_, T0_GroupId>(&_26, 1, 8);
                            _28.cast::<T0_GroupId>().write(_29);
                            'b12: {
                                'b13: {
                                    _31 = _0.wrapping_add(rt::pick(48, 80));
                                    _33 = _28.cast::<T0_GroupId>().read();
                                    _30 = f58_meta(_31, _33);
                                    _51 = rt::Enum::variant_of(&_30);
                                    match _51 as u32 {
                                        1 => {
                                        }
                                        _ => {
                                            break 'b13;
                                        }
                                    }
                                    _32 = rt::field::<_, T27_Meta>(&_30, 1, 0);
                                    _37 = _28.cast::<T0_GroupId>().read();
                                    _39 = _32.f0;
                                    _40 = _32.f3;
                                    _41 = _32.f4;
                                    _42 = _32.f5;
                                    _38 = T27_Meta { f0: _39, f1: false, f2: true, f3: _40, f4: _41, f5: _42 };
                                    _36 = _0.wrapping_add(rt::pick(48, 80));
                                    _34 = f59_set(_36, _37, _38);
                                    _47 = _28;
                                    _46 = f71_slot(_47);
                                    _45 = _0;
                                    _43 = f72_evict(_45, _46);
                                    break 'b12;
                                }
                            }
                        }
                        break 'b10;
                    }
                    break 'b8;
                }
            }
        }
        _48 = _3;
        _52 = f73_drop(_48);
    }
    return ();
}

/// `slab::cache::impl-Cache::contains`
pub unsafe fn f6_contains(mut _0: *mut u8, mut _1: T0_GroupId) -> bool {
    let mut _2: bool = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: T31_Option = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T31_Option>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _5 = _0.wrapping_add(rt::pick(48, 80));
        _6 = f58_meta(_5, _1);
        _4.cast::<T31_Option>().write(_6);
        _3 = _4;
        _2 = f74_is_some(_3);
    }
    return _2;
}

/// `slab::cache::impl-Cache::expire`
pub unsafe fn f7_expire(mut _0: *mut u8, mut _1: u64, mut _2: u32) -> u32 {
    let mut _3: u32 = rt::zeroed();
    let mut _4: u32 = rt::zeroed();
    let mut _5: u32 = rt::zeroed();
    let mut _6: u64 = rt::zeroed();
    let mut _7: u32 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: bool = rt::zeroed();
    let mut _10: bool = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    _4 = 0u32;
    _8 = _0.wrapping_add(rt::pick(48, 80));
    _7 = f42_slots(_8);
    _5 = f75_min(_2, _7);
    _6 = f76_saturating_mul(_1, 4u64);
    'b0: {
        'l1: loop {
            _9 = _5 > 0u32;
            if _9 {
                _5 = rt::Int::sub(_5, 1u32);
                _11 = _0;
                _10 = f77_step(_11, _6);
                if _10 {
                    _4 = rt::Int::add(_4, 1u32);
                }
            } else {
                break 'b0;
            }
        }
    }
    _3 = _4;
    return _3;
}

/// `slab::cache::impl-Cache::finish`
pub unsafe fn f8_finish(mut _0: *mut u8, mut _1: T0_GroupId) -> bool {
    let mut _2: bool = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: u32 = rt::zeroed();
    let mut _5: T28_Option = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: T35_Result = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: () = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _14: T0_GroupId = rt::zeroed();
    let mut _15: () = rt::zeroed();
    let mut _19: u32 = rt::zeroed();
    'b0: {
        'b1: {
            _6 = _0.wrapping_add(rt::pick(48, 80));
            _5 = f78_frames_mut(_6, _1);
            _19 = rt::Enum::variant_of(&_5);
            match _19 as u32 {
                1 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _3 = rt::field::<_, *mut u8>(&_5, 1, 0);
            break 'b0;
        }
        return false;
    }
    'b2: {
        'b3: {
            _9 = _3;
            _8 = f79_len(_9);
            _7 = f80_try_from(_8);
            _19 = rt::Enum::variant_of(&_7);
            match _19 as u32 {
                0 => {
                }
                _ => {
                    break 'b3;
                }
            }
            _4 = rt::field::<_, u32>(&_7, 0, 4);
            break 'b2;
        }
        return false;
    }
    _10 = _3.wrapping_add(rt::pick(12, 24));
    _11 = f66_push(_10, _4);
    _14 = _1;
    _13 = _0;
    _15 = f81_grew(_13, _14, 4u64);
    _2 = true;
    return _2;
}

/// `slab::cache::impl-Cache::frame`
pub unsafe fn f9_frame(mut _0: *mut u8, mut _1: T0_GroupId, mut _2: u32) -> T5_Option {
    let mut _3: T5_Option = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: u32 = rt::zeroed();
    let mut _7: u32 = rt::zeroed();
    let mut _8: T28_Option = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: T5_Option = rt::zeroed();
    let mut _12: bool = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _14: T28_Option = rt::zeroed();
    let mut _15: T38_RefSlice = rt::zeroed();
    let mut _16: *mut u8 = rt::zeroed();
    let mut _17: usize = rt::zeroed();
    let mut _18: *mut u8 = rt::zeroed();
    let mut _19: T5_Option = rt::zeroed();
    let mut _20: T28_Option = rt::zeroed();
    let mut _21: T38_RefSlice = rt::zeroed();
    let mut _22: *mut u8 = rt::zeroed();
    let mut _23: *mut u8 = rt::zeroed();
    let mut _24: T5_Option = rt::zeroed();
    let mut _25: T6_Frame = rt::zeroed();
    let mut _26: u32 = rt::zeroed();
    let mut _27: T14_Option = rt::zeroed();
    let mut _28: T35_Result = rt::zeroed();
    let mut _29: usize = rt::zeroed();
    let mut _30: *mut u8 = rt::zeroed();
    let mut _31: u32 = rt::zeroed();
    let mut _32: T5_Option = rt::zeroed();
    let mut _33: bool = rt::zeroed();
    let mut _34: T6_Frame = rt::zeroed();
    let mut _38: u32 = rt::zeroed();
    _9 = _0.wrapping_add(rt::pick(48, 80));
    _8 = f63_frames(_9, _1);
    _38 = rt::Enum::variant_of(&_8);
    match _38 as u32 {
        1 => {
            _10 = rt::field::<_, *mut u8>(&_8, 1, 0);
            _4 = _10;
        }
        0 => {
            _11 = T5_Option::v0();
            return _11;
        }
        _ => {
            rt::unreachable();
        }
    }
    _5 = _2 as usize;
    _12 = _5 == 0usize;
    if _12 {
        _6 = 0u32;
    } else {
        _16 = _4.wrapping_add(rt::pick(12, 24));
        _15 = f82_deref(_16);
        _17 = rt::Int::sub(_5, 1usize);
        _14 = f83_get(_15, _17);
        _38 = rt::Enum::variant_of(&_14);
        match _38 as u32 {
            1 => {
                _18 = rt::field::<_, *mut u8>(&_14, 1, 0);
                _13 = _18;
            }
            0 => {
                _19 = T5_Option::v0();
                return _19;
            }
            _ => {
                rt::unreachable();
            }
        }
        _6 = _13.cast::<u32>().read();
    }
    'b0: {
        'b1: {
            _22 = _4.wrapping_add(rt::pick(12, 24));
            _21 = f82_deref(_22);
            _20 = f83_get(_21, _5);
            _38 = rt::Enum::variant_of(&_20);
            match _38 as u32 {
                1 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _23 = rt::field::<_, *mut u8>(&_20, 1, 0);
            _26 = _23.cast::<u32>().read();
            _25 = T6_Frame { f0: _6, f1: _26, f2: true };
            _24 = T5_Option::v1(_25);
            return _24;
        }
    }
    _30 = _4;
    _29 = f79_len(_30);
    _28 = f80_try_from(_29);
    _27 = f84_ok(_28);
    _38 = rt::Enum::variant_of(&_27);
    match _38 as u32 {
        1 => {
            _31 = rt::field::<_, u32>(&_27, 1, 4);
            _7 = _31;
        }
        0 => {
            _32 = T5_Option::v0();
            return _32;
        }
        _ => {
            rt::unreachable();
        }
    }
    _33 = _7 > _6;
    if _33 {
        _34 = T6_Frame { f0: _6, f1: _7, f2: false };
        _3 = T5_Option::v1(_34);
    } else {
        _3 = T5_Option::v0();
    }
    return _3;
}

/// `slab::cache::impl-Cache::kept`
pub unsafe fn f10_kept(mut _0: *mut u8) -> u64 {
    let mut _1: u64 = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    _3 = _0.wrapping_add(rt::pick(48, 80));
    _2 = f51_pool(_3);
    _1 = f85_kept(_2);
    return _1;
}

/// `slab::cache::impl-Cache::new`
pub unsafe fn f11_new(mut _0: u32, mut _1: u32, mut _2: u64) -> T7_Cache {
    let mut _3: T7_Cache = rt::zeroed();
    let mut _4: T8_StreamSlab = rt::zeroed();
    let mut _5: T15_Arena = rt::zeroed();
    let mut _6: T19_Vec = rt::zeroed();
    let mut _7: T12_Vec = rt::zeroed();
    _4 = f29_new(_0, _1);
    _5 = f86_new(_2);
    _6 = f87_new();
    _7 = f88_new();
    _3 = T7_Cache { f0: _4, f1: _5, f2: _6, f3: _7, f4: 0u64, f5: 0u32 };
    return _3;
}

/// `slab::cache::impl-Cache::open`
pub unsafe fn f12_open(mut _0: *mut u8) -> T21_Option {
    let mut _1: T21_Option = rt::zeroed();
    let mut _2: u64 = rt::zeroed();
    let mut _3: T33_VecDeque = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: u32 = rt::zeroed();
    let mut _6: u64 = rt::zeroed();
    let mut _7: T40_Option = rt::zeroed();
    let mut _8: u64 = rt::zeroed();
    let mut _9: T21_Option = rt::zeroed();
    let mut _10: T3_Option = rt::zeroed();
    let mut _11: T33_VecDeque = rt::zeroed();
    let mut _12: T39_Track = rt::zeroed();
    let mut _13: T14_Option = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    let mut _15: u32 = rt::zeroed();
    let mut _16: T28_Option = rt::zeroed();
    let mut _17: T30_MutSlice = rt::zeroed();
    let mut _18: *mut u8 = rt::zeroed();
    let mut _19: usize = rt::zeroed();
    let mut _20: *mut u8 = rt::zeroed();
    let mut _21: bool = rt::zeroed();
    let mut _22: bool = rt::zeroed();
    let mut _23: T39_Track = rt::zeroed();
    let mut _24: T21_Option = rt::zeroed();
    let mut _25: T2_TrackId = rt::zeroed();
    let mut _26: T14_Option = rt::zeroed();
    let mut _27: T35_Result = rt::zeroed();
    let mut _28: usize = rt::zeroed();
    let mut _29: *mut u8 = rt::zeroed();
    let mut _30: u32 = rt::zeroed();
    let mut _31: T21_Option = rt::zeroed();
    let mut _32: *mut u8 = rt::zeroed();
    let mut _33: () = rt::zeroed();
    let mut _34: T39_Track = rt::zeroed();
    let mut _35: T2_TrackId = rt::zeroed();
    let mut _36: *mut u8 = rt::zeroed();
    let mut _39: u32 = rt::zeroed();
    let mut _40: () = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T39_Track>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _2 = _0.wrapping_add(rt::pick(184, 256)).cast::<u64>().read();
        _7 = f89_checked_add(_2, 1u64);
        _39 = rt::Enum::variant_of(&_7);
        match _39 as u32 {
            1 => {
                _8 = rt::field::<_, u64>(&_7, 1, 8);
                _6 = _8;
            }
            0 => {
                _9 = T21_Option::v0();
                return _9;
            }
            _ => {
                rt::unreachable();
            }
        }
        _0.wrapping_add(rt::pick(184, 256)).cast::<u64>().write(_6);
        _3 = f68_new();
        _10 = T3_Option::v0();
        _11 = _3;
        _12 = T39_Track { f0: _2, f1: true, f2: _10, f3: _11, f4: 16usize, f5: 0u64, f6: 0u64 };
        _4.cast::<T39_Track>().write(_12);
        'b0: {
            'b1: {
                _14 = _0.wrapping_add(rt::pick(172, 232));
                _13 = f90_pop(_14);
                _39 = rt::Enum::variant_of(&_13);
                match _39 as u32 {
                    1 => {
                    }
                    _ => {
                        break 'b1;
                    }
                }
                _15 = rt::field::<_, u32>(&_13, 1, 4);
                'b2: {
                    'b3: {
                        _18 = _0.wrapping_add(rt::pick(160, 208));
                        _17 = f54_deref_mut(_18);
                        _19 = _15 as usize;
                        _16 = f55_get_mut(_17, _19);
                        _39 = rt::Enum::variant_of(&_16);
                        match _39 as u32 {
                            1 => {
                            }
                            _ => {
                                break 'b3;
                            }
                        }
                        _20 = rt::field::<_, *mut u8>(&_16, 1, 0);
                        _22 = _20.wrapping_add(8).cast::<bool>().read();
                        _21 = !_22;
                        if _21 {
                            _23 = _4.cast::<T39_Track>().read();
                            _36 = _20;
                            _40 = f91_drop(_36);
                            _36.cast::<T39_Track>().write(_23);
                            _25 = T2_TrackId { f0: _15, f1: _2 };
                            _24 = T21_Option::v1(_25);
                            return _24;
                        }
                        break 'b2;
                    }
                }
                break 'b0;
            }
        }
        _29 = _0.wrapping_add(rt::pick(160, 208));
        _28 = f92_len(_29);
        _27 = f80_try_from(_28);
        _26 = f84_ok(_27);
        _39 = rt::Enum::variant_of(&_26);
        match _39 as u32 {
            1 => {
                _30 = rt::field::<_, u32>(&_26, 1, 4);
                _5 = _30;
            }
            0 => {
                _31 = T21_Option::v0();
                _36 = _4;
                _40 = f91_drop(_36);
                return _31;
            }
            _ => {
                rt::unreachable();
            }
        }
        _32 = _0.wrapping_add(rt::pick(160, 208));
        _34 = _4.cast::<T39_Track>().read();
        _33 = f93_push(_32, _34);
        _35 = T2_TrackId { f0: _5, f1: _2 };
        _1 = T21_Option::v1(_35);
    }
    return _1;
}

/// `slab::cache::impl-Cache::pin`
pub unsafe fn f13_pin(mut _0: *mut u8, mut _1: T0_GroupId) -> bool {
    let mut _2: bool = rt::zeroed();
    let mut _3: T27_Meta = rt::zeroed();
    let mut _4: u32 = rt::zeroed();
    let mut _5: T31_Option = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: T14_Option = rt::zeroed();
    let mut _8: u32 = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: T0_GroupId = rt::zeroed();
    let mut _12: T27_Meta = rt::zeroed();
    let mut _13: u32 = rt::zeroed();
    let mut _14: bool = rt::zeroed();
    let mut _15: bool = rt::zeroed();
    let mut _16: u64 = rt::zeroed();
    let mut _17: u64 = rt::zeroed();
    let mut _21: u32 = rt::zeroed();
    'b0: {
        'b1: {
            _6 = _0.wrapping_add(rt::pick(48, 80));
            _5 = f58_meta(_6, _1);
            _21 = rt::Enum::variant_of(&_5);
            match _21 as u32 {
                1 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _3 = rt::field::<_, T27_Meta>(&_5, 1, 0);
            break 'b0;
        }
        return false;
    }
    'b2: {
        'b3: {
            _8 = _3.f3;
            _7 = f94_checked_add(_8, 1u32);
            _21 = rt::Enum::variant_of(&_7);
            match _21 as u32 {
                1 => {
                }
                _ => {
                    break 'b3;
                }
            }
            _4 = rt::field::<_, u32>(&_7, 1, 4);
            break 'b2;
        }
        return false;
    }
    _11 = _1;
    _13 = _3.f0;
    _14 = _3.f1;
    _15 = _3.f2;
    _16 = _3.f4;
    _17 = _3.f5;
    _12 = T27_Meta { f0: _13, f1: _14, f2: _15, f3: _4, f4: _16, f5: _17 };
    _10 = _0.wrapping_add(rt::pick(48, 80));
    _2 = f59_set(_10, _11, _12);
    return _2;
}

/// `slab::cache::impl-Cache::push`
pub unsafe fn f14_push(mut _0: *mut u8, mut _1: T0_GroupId, mut _2: T1_RefSlice) -> bool {
    let mut _3: bool = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: bool = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: T26_RangeInclusive = rt::zeroed();
    let mut _9: u32 = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: T14_Option = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _14: bool = rt::zeroed();
    let mut _16: *mut u8 = rt::zeroed();
    let mut _17: T0_GroupId = rt::zeroed();
    let mut _18: T1_RefSlice = rt::zeroed();
    let mut _19: bool = rt::zeroed();
    let mut _20: bool = rt::zeroed();
    let mut _21: bool = rt::zeroed();
    let mut _22: *mut u8 = rt::zeroed();
    let mut _23: bool = rt::zeroed();
    let mut _24: *mut u8 = rt::zeroed();
    let mut _25: *mut u8 = rt::zeroed();
    let mut _27: usize = rt::zeroed();
    let mut _28: u32 = rt::zeroed();
    let mut _29: () = rt::zeroed();
    _6 = _0;
    _7 = f95_len(_2);
    _5 = f96_fits(_6, _7);
    _4 = !_5;
    if _4 {
        return false;
    }
    _10 = _0.wrapping_add(rt::pick(48, 80));
    _9 = f42_slots(_10);
    _8 = f43_new(0u32, _9);
    'b0: {
        'b1: {
            {
                let mut storage = core::mem::MaybeUninit::<T26_RangeInclusive>::uninit();
                _11 = (&raw mut storage).cast::<u8>();
                _11.cast::<T26_RangeInclusive>().write(_8);
                'b2: {
                    'l3: loop {
                        _13 = _11;
                        _12 = f44_next(_13);
                        _28 = rt::Enum::variant_of(&_12);
                        match _28 as u32 {
                            1 => {
                                _17 = _1;
                                _27 = _2.f1;
                                _25 = _2.f0;
                                _18 = T1_RefSlice { f0: _25, f1: _27 };
                                _16 = _0;
                                _14 = f97_try_push(_16, _17, _18);
                                if _14 {
                                    _25 = _11;
                                    _29 = f46_drop(_25);
                                    return true;
                                }
                                'b4: {
                                    'b5: {
                                        'b6: {
                                            'b7: {
                                                _22 = _0;
                                                _21 = f6_contains(_22, _1);
                                                _19 = !_21;
                                                if _19 {
                                                } else {
                                                    break 'b7;
                                                }
                                                break 'b6;
                                            }
                                            _24 = _0;
                                            _23 = f47_reclaim(_24);
                                            _20 = !_23;
                                            if _20 {
                                            } else {
                                                break 'b5;
                                            }
                                        }
                                        break 'b2;
                                    }
                                }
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
                _25 = _11;
                _29 = f46_drop(_25);
            }
            break 'b0;
        }
    }
    _3 = false;
    return _3;
}

/// `slab::cache::impl-Cache::resize`
pub unsafe fn f15_resize(mut _0: *mut u8, mut _1: u64) -> () {
    let mut _2: usize = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: () = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: bool = rt::zeroed();
    let mut _7: bool = rt::zeroed();
    let mut _8: u64 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: u64 = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: u64 = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _14: u64 = rt::zeroed();
    let mut _15: bool = rt::zeroed();
    let mut _16: usize = rt::zeroed();
    let mut _17: usize = rt::zeroed();
    let mut _18: *mut u8 = rt::zeroed();
    let mut _19: u64 = rt::zeroed();
    let mut _20: u64 = rt::zeroed();
    let mut _21: *mut u8 = rt::zeroed();
    let mut _22: bool = rt::zeroed();
    let mut _23: T41_Payment = rt::zeroed();
    let mut _24: *mut u8 = rt::zeroed();
    let mut _25: u64 = rt::zeroed();
    let mut _26: *mut u8 = rt::zeroed();
    let mut _27: () = rt::zeroed();
    _3 = _0.wrapping_add(rt::pick(48, 80));
    _4 = f98_resize(_3, _1);
    _5 = _0.wrapping_add(rt::pick(160, 208));
    _2 = f92_len(_5);
    'b0: {
        'l1: loop {
            'b2: {
                'b3: {
                    _6 = _2 > 0usize;
                    if _6 {
                    } else {
                        break 'b3;
                    }
                    _9 = _0;
                    _8 = f99_owes(_9);
                    _7 = _8 > 0u64;
                    if _7 {
                    } else {
                        break 'b3;
                    }
                    _13 = _0;
                    _12 = f99_owes(_13);
                    _14 = _2 as u64;
                    _10 = f100_div_ceil(_12, _14);
                    _2 = 0usize;
                    _11 = 0usize;
                    'b4: {
                        'l5: loop {
                            _16 = _11;
                            _18 = _0.wrapping_add(rt::pick(160, 208));
                            _17 = f92_len(_18);
                            _15 = _16 < _17;
                            if _15 {
                                _21 = _0;
                                _20 = f99_owes(_21);
                                _19 = f101_min(_20, _10);
                                _24 = _0;
                                _23 = f102_pay(_24, _11, _19, _19, true);
                                _25 = _23.f1;
                                _22 = _25 > 0u64;
                                if _22 {
                                    _2 = rt::Int::add(_2, 1usize);
                                }
                                _11 = rt::Int::add(_11, 1usize);
                            } else {
                                break 'b4;
                            }
                        }
                    }
                    break 'b2;
                }
                break 'b0;
            }
        }
    }
    _26 = _0;
    _27 = f17_trim(_26);
    return ();
}

/// `slab::cache::impl-Cache::touch`
pub unsafe fn f16_touch(mut _0: *mut u8, mut _1: T0_GroupId) -> () {
    let mut _2: T27_Meta = rt::zeroed();
    let mut _3: u64 = rt::zeroed();
    let mut _4: T31_Option = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: u64 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: u64 = rt::zeroed();
    let mut _10: bool = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: T0_GroupId = rt::zeroed();
    let mut _14: T27_Meta = rt::zeroed();
    let mut _15: u32 = rt::zeroed();
    let mut _16: bool = rt::zeroed();
    let mut _17: bool = rt::zeroed();
    let mut _18: u32 = rt::zeroed();
    let mut _19: u64 = rt::zeroed();
    let mut _23: u32 = rt::zeroed();
    'b0: {
        'b1: {
            _5 = _0.wrapping_add(rt::pick(48, 80));
            _4 = f58_meta(_5, _1);
            _23 = rt::Enum::variant_of(&_4);
            match _23 as u32 {
                1 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _2 = rt::field::<_, T27_Meta>(&_4, 1, 0);
            break 'b0;
        }
        return ();
    }
    _8 = _0.wrapping_add(rt::pick(48, 80));
    _7 = f51_pool(_8);
    _6 = f52_stamp(_7, 2u64);
    _9 = _2.f5;
    _3 = f103_max(_6, _9);
    _13 = _1;
    _15 = _2.f0;
    _16 = _2.f1;
    _17 = _2.f2;
    _18 = _2.f3;
    _19 = _2.f4;
    _14 = T27_Meta { f0: _15, f1: _16, f2: _17, f3: _18, f4: _19, f5: _3 };
    _12 = _0.wrapping_add(rt::pick(48, 80));
    _10 = f59_set(_12, _13, _14);
    return ();
}

/// `slab::cache::impl-Cache::trim`
pub unsafe fn f17_trim(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: () = rt::zeroed();
    _1 = _0;
    _2 = f34_trim(_1);
    return ();
}

/// `slab::cache::impl-Cache::unpin`
pub unsafe fn f18_unpin(mut _0: *mut u8, mut _1: T0_GroupId) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: T27_Meta = rt::zeroed();
    let mut _4: T31_Option = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: T0_GroupId = rt::zeroed();
    let mut _7: bool = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: T0_GroupId = rt::zeroed();
    let mut _11: T27_Meta = rt::zeroed();
    let mut _12: u32 = rt::zeroed();
    let mut _13: u32 = rt::zeroed();
    let mut _14: u32 = rt::zeroed();
    let mut _15: bool = rt::zeroed();
    let mut _16: bool = rt::zeroed();
    let mut _17: u64 = rt::zeroed();
    let mut _18: u64 = rt::zeroed();
    let mut _19: bool = rt::zeroed();
    let mut _20: u64 = rt::zeroed();
    let mut _22: *mut u8 = rt::zeroed();
    let mut _23: u32 = rt::zeroed();
    let mut _24: *mut u8 = rt::zeroed();
    let mut _28: u32 = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T0_GroupId>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<T0_GroupId>().write(_1);
        'b0: {
            'b1: {
                _5 = _0.wrapping_add(rt::pick(48, 80));
                _6 = _2.cast::<T0_GroupId>().read();
                _4 = f58_meta(_5, _6);
                _28 = rt::Enum::variant_of(&_4);
                match _28 as u32 {
                    1 => {
                    }
                    _ => {
                        break 'b1;
                    }
                }
                _3 = rt::field::<_, T27_Meta>(&_4, 1, 0);
                break 'b0;
            }
            return ();
        }
        _10 = _2.cast::<T0_GroupId>().read();
        _13 = _3.f3;
        _12 = f104_saturating_sub(_13, 1u32);
        _14 = _3.f0;
        _15 = _3.f1;
        _16 = _3.f2;
        _17 = _3.f4;
        _18 = _3.f5;
        _11 = T27_Meta { f0: _14, f1: _15, f2: _16, f3: _12, f4: _17, f5: _18 };
        _9 = _0.wrapping_add(rt::pick(48, 80));
        _7 = f59_set(_9, _10, _11);
        _19 = _3.f2;
        if _19 {
            _24 = _2;
            _23 = f71_slot(_24);
            _22 = _0;
            _20 = f72_evict(_22, _23);
        }
        return ();
    }
    rt::unreachable()
}

/// `slab::cache::impl-Cache::used`
pub unsafe fn f19_used(mut _0: *mut u8) -> u64 {
    let mut _1: u64 = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    _3 = _0.wrapping_add(rt::pick(48, 80));
    _2 = f51_pool(_3);
    _1 = f105_used(_2);
    return _1;
}

/// `slab::cache::impl-Frame::end`
pub unsafe fn f20_end(mut _0: *mut u8) -> u32 {
    let mut _1: u32 = rt::zeroed();
    _1 = _0.wrapping_add(4).cast::<u32>().read();
    return _1;
}

/// `slab::cache::impl-Frame::first`
pub unsafe fn f21_first(mut _0: *mut u8) -> u32 {
    let mut _1: u32 = rt::zeroed();
    _1 = _0.cast::<u32>().read();
    return _1;
}

/// `slab::cache::impl-Frame::is_finished`
pub unsafe fn f22_is_finished(mut _0: *mut u8) -> bool {
    let mut _1: bool = rt::zeroed();
    _1 = _0.wrapping_add(8).cast::<bool>().read();
    return _1;
}

/// `slab::store::impl-SliceRef::len`
pub unsafe fn f23_len(mut _0: *mut u8) -> u32 {
    let mut _1: u32 = rt::zeroed();
    _1 = _0.wrapping_add(8).cast::<u32>().read();
    return _1;
}

/// `slab::store::impl-StreamSlab::allocated`
pub unsafe fn f24_allocated(mut _0: *mut u8) -> u64 {
    let mut _1: u64 = rt::zeroed();
    let mut _2: u64 = rt::zeroed();
    let mut _3: T42_Iter = rt::zeroed();
    let mut _4: T43_RefSlice = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: T28_Option = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: u64 = rt::zeroed();
    let mut _11: u64 = rt::zeroed();
    let mut _12: u64 = rt::zeroed();
    let mut _13: usize = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _18: u32 = rt::zeroed();
    let mut _19: () = rt::zeroed();
    _2 = 0u64;
    _5 = _0;
    _4 = f106_deref(_5);
    _3 = f107_iter(_4);
    'b0: {
        'b1: {
            {
                let mut storage = core::mem::MaybeUninit::<T42_Iter>::uninit();
                _6 = (&raw mut storage).cast::<u8>();
                _6.cast::<T42_Iter>().write(_3);
                'b2: {
                    'l3: loop {
                        _8 = _6;
                        _7 = f108_next(_8);
                        _18 = rt::Enum::variant_of(&_7);
                        match _18 as u32 {
                            1 => {
                                _9 = rt::field::<_, *mut u8>(&_7, 1, 0);
                                _11 = _2;
                                _14 = _9;
                                _13 = f109_len(_14);
                                _12 = _13 as u64;
                                _10 = f110_saturating_add(_11, _12);
                                _2 = _10;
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
                _15 = _6;
                _19 = f111_drop(_15);
            }
            break 'b0;
        }
    }
    _1 = _2;
    return _1;
}

/// `slab::store::impl-StreamSlab::append`
pub unsafe fn f25_append(mut _0: *mut u8, mut _1: T1_RefSlice) -> T22_Option {
    let mut _2: T22_Option = rt::zeroed();
    let mut _3: u32 = rt::zeroed();
    let mut _4: T14_Option = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: T44_Lane = rt::zeroed();
    let mut _8: u32 = rt::zeroed();
    let mut _9: T22_Option = rt::zeroed();
    let mut _10: T23_SliceRef = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: T1_RefSlice = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    let mut _16: usize = rt::zeroed();
    let mut _17: u32 = rt::zeroed();
    _7 = T44_Lane::v0();
    _6 = _0;
    _4 = f112_writable(_6, _7, 1usize);
    _17 = rt::Enum::variant_of(&_4);
    match _17 as u32 {
        1 => {
            _8 = rt::field::<_, u32>(&_4, 1, 4);
            _3 = _8;
        }
        0 => {
            _9 = T22_Option::v0();
            return _9;
        }
        _ => {
            rt::unreachable();
        }
    }
    _16 = _1.f1;
    _14 = _1.f0;
    _13 = T1_RefSlice { f0: _14, f1: _16 };
    _12 = _0;
    _10 = f113_write(_12, _3, _13);
    _2 = T22_Option::v1(_10);
    return _2;
}

/// `slab::store::impl-StreamSlab::append_whole`
pub unsafe fn f26_append_whole(mut _0: *mut u8, mut _1: T1_RefSlice) -> T22_Option {
    let mut _2: T22_Option = rt::zeroed();
    let mut _3: u32 = rt::zeroed();
    let mut _4: T14_Option = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: T44_Lane = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _9: u32 = rt::zeroed();
    let mut _10: T22_Option = rt::zeroed();
    let mut _11: T23_SliceRef = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _14: T1_RefSlice = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _17: usize = rt::zeroed();
    let mut _18: u32 = rt::zeroed();
    _7 = T44_Lane::v1();
    _8 = f95_len(_1);
    _6 = _0;
    _4 = f112_writable(_6, _7, _8);
    _18 = rt::Enum::variant_of(&_4);
    match _18 as u32 {
        1 => {
            _9 = rt::field::<_, u32>(&_4, 1, 4);
            _3 = _9;
        }
        0 => {
            _10 = T22_Option::v0();
            return _10;
        }
        _ => {
            rt::unreachable();
        }
    }
    _17 = _1.f1;
    _15 = _1.f0;
    _14 = T1_RefSlice { f0: _15, f1: _17 };
    _13 = _0;
    _11 = f113_write(_13, _3, _14);
    _2 = T22_Option::v1(_11);
    return _2;
}

/// `slab::store::impl-StreamSlab::extend`
pub unsafe fn f27_extend(mut _0: *mut u8, mut _1: *mut u8, mut _2: T1_RefSlice) -> u32 {
    let mut _3: u32 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: u32 = rt::zeroed();
    let mut _6: T28_Option = rt::zeroed();
    let mut _7: T45_MutSlice = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: u32 = rt::zeroed();
    let mut _11: bool = rt::zeroed();
    let mut _12: bool = rt::zeroed();
    let mut _13: usize = rt::zeroed();
    let mut _14: usize = rt::zeroed();
    let mut _15: u32 = rt::zeroed();
    let mut _16: usize = rt::zeroed();
    let mut _17: usize = rt::zeroed();
    let mut _18: usize = rt::zeroed();
    let mut _19: usize = rt::zeroed();
    let mut _20: u32 = rt::zeroed();
    let mut _21: u32 = rt::zeroed();
    let mut _23: *mut u8 = rt::zeroed();
    let mut _24: T1_RefSlice = rt::zeroed();
    let mut _25: u32 = rt::zeroed();
    let mut _26: u32 = rt::zeroed();
    let mut _27: *mut u8 = rt::zeroed();
    let mut _29: usize = rt::zeroed();
    let mut _30: u32 = rt::zeroed();
    'b0: {
        'b1: {
            _8 = _0;
            _7 = f114_deref_mut(_8);
            _10 = _1.cast::<u32>().read();
            _9 = _10 as usize;
            _6 = f115_get_mut(_7, _9);
            _30 = rt::Enum::variant_of(&_6);
            match _30 as u32 {
                1 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _4 = rt::field::<_, *mut u8>(&_6, 1, 0);
            break 'b0;
        }
        return 0u32;
    }
    'b2: {
        'b3: {
            'b4: {
                'b5: {
                    _13 = _4.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
                    _15 = _1.wrapping_add(4).cast::<u32>().read();
                    _14 = _15 as usize;
                    _11 = _13 < _14;
                    if _11 {
                    } else {
                        break 'b5;
                    }
                    break 'b4;
                }
                _17 = _4.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
                _20 = _1.wrapping_add(4).cast::<u32>().read();
                _18 = _20 as usize;
                _16 = rt::Int::sub(_17, _18);
                _21 = _1.wrapping_add(8).cast::<u32>().read();
                _19 = _21 as usize;
                _12 = _16 != _19;
                if _12 {
                } else {
                    break 'b3;
                }
            }
            return 0u32;
        }
    }
    _29 = _2.f1;
    _27 = _2.f0;
    _24 = T1_RefSlice { f0: _27, f1: _29 };
    _23 = _4;
    _5 = f116_write(_23, _24);
    _25 = _1.wrapping_add(8).cast::<u32>().read();
    _26 = rt::Int::add(_25, _5);
    _1.wrapping_add(8).cast::<u32>().write(_26);
    _3 = _5;
    return _3;
}

/// `slab::store::impl-StreamSlab::get`
pub unsafe fn f28_get(mut _0: *mut u8, mut _1: *mut u8) -> T4_Option {
    let mut _2: T4_Option = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: T28_Option = rt::zeroed();
    let mut _7: T43_RefSlice = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: u32 = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: T4_Option = rt::zeroed();
    let mut _13: u32 = rt::zeroed();
    let mut _14: u32 = rt::zeroed();
    let mut _15: bool = rt::zeroed();
    let mut _16: bool = rt::zeroed();
    let mut _17: usize = rt::zeroed();
    let mut _18: usize = rt::zeroed();
    let mut _19: usize = rt::zeroed();
    let mut _20: T4_Option = rt::zeroed();
    let mut _21: T1_RefSlice = rt::zeroed();
    let mut _22: *mut u8 = rt::zeroed();
    let mut _23: T1_RefSlice = rt::zeroed();
    let mut _24: T46_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _25: T1_RefSlice = rt::zeroed();
    let mut _26: *mut u8 = rt::zeroed();
    let mut _27: T46_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _28: *mut u8 = rt::zeroed();
    let mut _30: usize = rt::zeroed();
    let mut _31: u32 = rt::zeroed();
    _8 = _0;
    _7 = f106_deref(_8);
    _10 = _1.cast::<u32>().read();
    _9 = _10 as usize;
    _6 = f117_get(_7, _9);
    _31 = rt::Enum::variant_of(&_6);
    match _31 as u32 {
        1 => {
            _11 = rt::field::<_, *mut u8>(&_6, 1, 0);
            _3 = _11;
        }
        0 => {
            _12 = T4_Option::v0();
            return _12;
        }
        _ => {
            rt::unreachable();
        }
    }
    _13 = _1.wrapping_add(4).cast::<u32>().read();
    _4 = _13 as usize;
    _14 = _1.wrapping_add(8).cast::<u32>().read();
    _5 = _14 as usize;
    'b0: {
        'b1: {
            'b2: {
                'b3: {
                    _17 = _3.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
                    _15 = _17 < _4;
                    if _15 {
                    } else {
                        break 'b3;
                    }
                    break 'b2;
                }
                _19 = _3.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
                _18 = rt::Int::sub(_19, _4);
                _16 = _18 < _5;
                if _16 {
                } else {
                    break 'b1;
                }
            }
            _20 = T4_Option::v0();
            return _20;
        }
    }
    {
        let mut storage = core::mem::MaybeUninit::<T46_generated_5515cc7a453fbe40>::uninit();
        _22 = (&raw mut storage).cast::<u8>();
        _26 = _3;
        _25 = f118_as_slice(_26);
        _24 = f119_split_at(_25, _4);
        _23 = _24.f1;
        _27 = f119_split_at(_23, _5);
        _22.cast::<T46_generated_5515cc7a453fbe40>().write(_27);
        _30 = _22.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
        _28 = _22.cast::<*mut u8>().read();
        _21 = T1_RefSlice { f0: _28, f1: _30 };
        _2 = T4_Option::v1(_21);
    }
    return _2;
}

/// `slab::store::impl-StreamSlab::new`
pub unsafe fn f29_new(mut _0: u32, mut _1: u32) -> T8_StreamSlab {
    let mut _2: T8_StreamSlab = rt::zeroed();
    let mut _3: T9_Vec = rt::zeroed();
    let mut _4: T12_Vec = rt::zeroed();
    let mut _5: T14_Option = rt::zeroed();
    let mut _6: T14_Option = rt::zeroed();
    _3 = f120_new();
    _4 = f88_new();
    _5 = T14_Option::v0();
    _6 = T14_Option::v0();
    _2 = T8_StreamSlab { f0: _3, f1: _4, f2: _5, f3: _6, f4: _0, f5: _1 };
    return _2;
}

/// `slab::store::impl-StreamSlab::publish`
pub unsafe fn f30_publish(mut _0: *mut u8, mut _1: u32) -> T22_Option {
    let mut _2: T22_Option = rt::zeroed();
    let mut _3: u32 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: u32 = rt::zeroed();
    let mut _6: u32 = rt::zeroed();
    let mut _7: T22_Option = rt::zeroed();
    let mut _8: T28_Option = rt::zeroed();
    let mut _9: T45_MutSlice = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: T22_Option = rt::zeroed();
    let mut _14: bool = rt::zeroed();
    let mut _15: usize = rt::zeroed();
    let mut _16: *mut u8 = rt::zeroed();
    let mut _17: usize = rt::zeroed();
    let mut _18: T22_Option = rt::zeroed();
    let mut _19: u32 = rt::zeroed();
    let mut _20: T14_Option = rt::zeroed();
    let mut _21: u32 = rt::zeroed();
    let mut _22: u32 = rt::zeroed();
    let mut _23: T22_Option = rt::zeroed();
    let mut _24: usize = rt::zeroed();
    let mut _25: usize = rt::zeroed();
    let mut _26: usize = rt::zeroed();
    let mut _27: usize = rt::zeroed();
    let mut _28: T23_SliceRef = rt::zeroed();
    let mut _32: u32 = rt::zeroed();
    _32 = <T14_Option as rt::Enum>::variant(_0.wrapping_add(rt::pick(24, 48)));
    match _32 as u32 {
        1 => {
            _6 = _0.wrapping_add(rt::pick(28, 52)).cast::<u32>().read();
            _3 = _6;
        }
        0 => {
            _7 = T22_Option::v0();
            return _7;
        }
        _ => {
            rt::unreachable();
        }
    }
    _10 = _0;
    _9 = f114_deref_mut(_10);
    _11 = _3 as usize;
    _8 = f115_get_mut(_9, _11);
    _32 = rt::Enum::variant_of(&_8);
    match _32 as u32 {
        1 => {
            _12 = rt::field::<_, *mut u8>(&_8, 1, 0);
            _4 = _12;
        }
        0 => {
            _13 = T22_Option::v0();
            return _13;
        }
        _ => {
            rt::unreachable();
        }
    }
    _16 = _4;
    _15 = f121_room(_16);
    _17 = _1 as usize;
    _14 = _15 < _17;
    if _14 {
        _18 = T22_Option::v0();
        return _18;
    }
    _21 = _4.wrapping_add(rt::pick(16, 32)).cast::<u32>().read();
    _20 = f94_checked_add(_21, 1u32);
    _32 = rt::Enum::variant_of(&_20);
    match _32 as u32 {
        1 => {
            _22 = rt::field::<_, u32>(&_20, 1, 4);
            _19 = _22;
        }
        0 => {
            _23 = T22_Option::v0();
            return _23;
        }
        _ => {
            rt::unreachable();
        }
    }
    _4.wrapping_add(rt::pick(16, 32)).cast::<u32>().write(_19);
    _24 = _4.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
    _5 = rt::exact!(_24, usize, u32);
    _25 = _1 as usize;
    _26 = _4.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
    _27 = rt::Int::add(_26, _25);
    _4.wrapping_add(rt::pick(12, 24)).cast::<usize>().write(_27);
    _28 = T23_SliceRef { f0: _3, f1: _5, f2: _1 };
    _2 = T22_Option::v1(_28);
    return _2;
}

/// `slab::store::impl-StreamSlab::release`
pub unsafe fn f31_release(mut _0: *mut u8, mut _1: T23_SliceRef) -> () {
    let mut _2: u32 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: T28_Option = rt::zeroed();
    let mut _5: T45_MutSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: bool = rt::zeroed();
    let mut _9: u32 = rt::zeroed();
    let mut _10: u32 = rt::zeroed();
    let mut _11: u32 = rt::zeroed();
    let mut _12: bool = rt::zeroed();
    let mut _13: bool = rt::zeroed();
    let mut _14: bool = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _16: *mut u8 = rt::zeroed();
    let mut _17: *mut u8 = rt::zeroed();
    let mut _18: T14_Option = rt::zeroed();
    let mut _19: bool = rt::zeroed();
    let mut _20: *mut u8 = rt::zeroed();
    let mut _21: *mut u8 = rt::zeroed();
    let mut _22: *mut u8 = rt::zeroed();
    let mut _23: T14_Option = rt::zeroed();
    let mut _24: *mut u8 = rt::zeroed();
    let mut _25: () = rt::zeroed();
    let mut _29: u32 = rt::zeroed();
    _2 = _1.f0;
    'b0: {
        'b1: {
            _6 = _0;
            _5 = f114_deref_mut(_6);
            _7 = _2 as usize;
            _4 = f115_get_mut(_5, _7);
            _29 = rt::Enum::variant_of(&_4);
            match _29 as u32 {
                1 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _3 = rt::field::<_, *mut u8>(&_4, 1, 0);
            break 'b0;
        }
        return ();
    }
    _9 = _3.wrapping_add(rt::pick(16, 32)).cast::<u32>().read();
    _8 = _9 != 1u32;
    if _8 {
        _11 = _3.wrapping_add(rt::pick(16, 32)).cast::<u32>().read();
        _10 = f104_saturating_sub(_11, 1u32);
        _3.wrapping_add(rt::pick(16, 32)).cast::<u32>().write(_10);
        return ();
    }
    _3.wrapping_add(rt::pick(16, 32)).cast::<u32>().write(0u32);
    _3.wrapping_add(rt::pick(12, 24)).cast::<usize>().write(0usize);
    'b2: {
        'b3: {
            {
                let mut storage = core::mem::MaybeUninit::<T14_Option>::uninit();
                _17 = (&raw mut storage).cast::<u8>();
                _15 = _0.wrapping_add(rt::pick(24, 48));
                _18 = T14_Option::v1(_2);
                _17.cast::<T14_Option>().write(_18);
                _16 = _17;
                _14 = f122_eq(_15, _16);
                _12 = !_14;
            }
            if _12 {
            } else {
                break 'b3;
            }
            {
                let mut storage = core::mem::MaybeUninit::<T14_Option>::uninit();
                _22 = (&raw mut storage).cast::<u8>();
                _20 = _0.wrapping_add(rt::pick(32, 56));
                _23 = T14_Option::v1(_2);
                _22.cast::<T14_Option>().write(_23);
                _21 = _22;
                _19 = f122_eq(_20, _21);
                _13 = !_19;
            }
            if _13 {
            } else {
                break 'b3;
            }
            _24 = _0.wrapping_add(rt::pick(12, 24));
            _25 = f66_push(_24, _2);
            break 'b2;
        }
    }
    return ();
}

/// `slab::store::impl-StreamSlab::slice`
pub unsafe fn f32_slice(mut _0: *mut u8, mut _1: *mut u8, mut _2: u32, mut _3: u32) -> T22_Option {
    let mut _4: T22_Option = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: u32 = rt::zeroed();
    let mut _7: bool = rt::zeroed();
    let mut _8: bool = rt::zeroed();
    let mut _9: u32 = rt::zeroed();
    let mut _10: u32 = rt::zeroed();
    let mut _11: u32 = rt::zeroed();
    let mut _12: T22_Option = rt::zeroed();
    let mut _13: T28_Option = rt::zeroed();
    let mut _14: T45_MutSlice = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _16: usize = rt::zeroed();
    let mut _17: u32 = rt::zeroed();
    let mut _18: *mut u8 = rt::zeroed();
    let mut _19: T22_Option = rt::zeroed();
    let mut _20: T14_Option = rt::zeroed();
    let mut _21: u32 = rt::zeroed();
    let mut _22: u32 = rt::zeroed();
    let mut _23: T22_Option = rt::zeroed();
    let mut _24: u32 = rt::zeroed();
    let mut _25: T14_Option = rt::zeroed();
    let mut _26: u32 = rt::zeroed();
    let mut _27: u32 = rt::zeroed();
    let mut _28: T22_Option = rt::zeroed();
    let mut _29: T23_SliceRef = rt::zeroed();
    let mut _30: u32 = rt::zeroed();
    let mut _34: u32 = rt::zeroed();
    'b0: {
        'b1: {
            'b2: {
                'b3: {
                    _9 = _1.wrapping_add(8).cast::<u32>().read();
                    _7 = _9 < _2;
                    if _7 {
                    } else {
                        break 'b3;
                    }
                    break 'b2;
                }
                _11 = _1.wrapping_add(8).cast::<u32>().read();
                _10 = rt::Int::sub(_11, _2);
                _8 = _10 < _3;
                if _8 {
                } else {
                    break 'b1;
                }
            }
            _12 = T22_Option::v0();
            return _12;
        }
    }
    _15 = _0;
    _14 = f114_deref_mut(_15);
    _17 = _1.cast::<u32>().read();
    _16 = _17 as usize;
    _13 = f115_get_mut(_14, _16);
    _34 = rt::Enum::variant_of(&_13);
    match _34 as u32 {
        1 => {
            _18 = rt::field::<_, *mut u8>(&_13, 1, 0);
            _5 = _18;
        }
        0 => {
            _19 = T22_Option::v0();
            return _19;
        }
        _ => {
            rt::unreachable();
        }
    }
    _21 = _1.wrapping_add(4).cast::<u32>().read();
    _20 = f94_checked_add(_21, _2);
    _34 = rt::Enum::variant_of(&_20);
    match _34 as u32 {
        1 => {
            _22 = rt::field::<_, u32>(&_20, 1, 4);
            _6 = _22;
        }
        0 => {
            _23 = T22_Option::v0();
            return _23;
        }
        _ => {
            rt::unreachable();
        }
    }
    _26 = _5.wrapping_add(rt::pick(16, 32)).cast::<u32>().read();
    _25 = f94_checked_add(_26, 1u32);
    _34 = rt::Enum::variant_of(&_25);
    match _34 as u32 {
        1 => {
            _27 = rt::field::<_, u32>(&_25, 1, 4);
            _24 = _27;
        }
        0 => {
            _28 = T22_Option::v0();
            return _28;
        }
        _ => {
            rt::unreachable();
        }
    }
    _5.wrapping_add(rt::pick(16, 32)).cast::<u32>().write(_24);
    _30 = _1.cast::<u32>().read();
    _29 = T23_SliceRef { f0: _30, f1: _6, f2: _3 };
    _4 = T22_Option::v1(_29);
    return _4;
}

/// `slab::store::impl-StreamSlab::tail`
pub unsafe fn f33_tail(mut _0: *mut u8, mut _1: u32) -> T24_Option {
    let mut _2: T24_Option = rt::zeroed();
    let mut _3: u32 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: T14_Option = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: T44_Lane = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    let mut _11: u32 = rt::zeroed();
    let mut _12: T24_Option = rt::zeroed();
    let mut _13: T45_MutSlice = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    let mut _15: usize = rt::zeroed();
    let mut _16: T25_MutSlice = rt::zeroed();
    let mut _17: *mut u8 = rt::zeroed();
    let mut _18: T25_MutSlice = rt::zeroed();
    let mut _19: *mut u8 = rt::zeroed();
    let mut _20: T25_MutSlice = rt::zeroed();
    let mut _21: T50_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _22: *mut u8 = rt::zeroed();
    let mut _24: usize = rt::zeroed();
    let mut _25: u32 = rt::zeroed();
    let mut _28: *mut u8 = rt::zeroed();
    _9 = T44_Lane::v0();
    _10 = _1 as usize;
    _8 = _0;
    _6 = f112_writable(_8, _9, _10);
    _25 = rt::Enum::variant_of(&_6);
    match _25 as u32 {
        1 => {
            _11 = rt::field::<_, u32>(&_6, 1, 4);
            _3 = _11;
        }
        0 => {
            _12 = T24_Option::v0();
            return _12;
        }
        _ => {
            rt::unreachable();
        }
    }
    _14 = _0;
    _13 = f114_deref_mut(_14);
    _15 = _3 as usize;
    _24 = _13.f1;
    _22 = _13.f0;
    _24 = rt::Int::sub(_24, _15);
    _24 = rt::Int::sub(_24, 1usize);
    _28 = _22.cast::<T47_Slab>().wrapping_add(_15).cast::<u8>();
    _4 = _28;
    _5 = _4.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
    {
        let mut storage = core::mem::MaybeUninit::<T50_generated_5515cc7a453fbe40>::uninit();
        _17 = (&raw mut storage).cast::<u8>();
        _19 = _4;
        _18 = f123_as_mut_slice(_19);
        _24 = _18.f1;
        _22 = _18.f0;
        _20 = T25_MutSlice { f0: _22, f1: _24 };
        _21 = f124_split_at_mut(_20, _5);
        _17.cast::<T50_generated_5515cc7a453fbe40>().write(_21);
        _24 = _17.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
        _22 = _17.wrapping_add(rt::pick(8, 16)).cast::<*mut u8>().read();
        _16 = T25_MutSlice { f0: _22, f1: _24 };
        _2 = T24_Option::v1(_16);
    }
    return _2;
}

/// `slab::store::impl-StreamSlab::trim`
pub unsafe fn f34_trim(mut _0: *mut u8) -> () {
    let mut _1: T14_Option = rt::zeroed();
    let mut _2: T14_Option = rt::zeroed();
    let mut _3: T12_Vec = rt::zeroed();
    let mut _4: u32 = rt::zeroed();
    let mut _5: u32 = rt::zeroed();
    let mut _6: u32 = rt::zeroed();
    let mut _7: T35_Result = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: u32 = rt::zeroed();
    let mut _11: bool = rt::zeroed();
    let mut _12: u32 = rt::zeroed();
    let mut _13: u32 = rt::zeroed();
    let mut _14: T28_Option = rt::zeroed();
    let mut _15: T45_MutSlice = rt::zeroed();
    let mut _16: *mut u8 = rt::zeroed();
    let mut _17: usize = rt::zeroed();
    let mut _18: *mut u8 = rt::zeroed();
    let mut _19: bool = rt::zeroed();
    let mut _20: u32 = rt::zeroed();
    let mut _21: T48_Vec = rt::zeroed();
    let mut _22: *mut u8 = rt::zeroed();
    let mut _23: () = rt::zeroed();
    let mut _24: *mut u8 = rt::zeroed();
    let mut _27: u32 = rt::zeroed();
    let mut _28: () = rt::zeroed();
    _1 = T14_Option::v0();
    _0.wrapping_add(rt::pick(24, 48)).cast::<T14_Option>().write(_1);
    _2 = T14_Option::v0();
    _0.wrapping_add(rt::pick(32, 56)).cast::<T14_Option>().write(_2);
    _3 = f88_new();
    _24 = _0.wrapping_add(rt::pick(12, 24));
    _28 = f125_drop(_24);
    _24.cast::<T12_Vec>().write(_3);
    _4 = 0u32;
    'b0: {
        'b1: {
            _5 = _4;
            _9 = _0;
            _8 = f126_len(_9);
            _7 = f80_try_from(_8);
            _6 = f127_unwrap_or(_7, 4294967295u32);
            'b2: {
                'b3: {
                    _10 = _6;
                    'b4: {
                        'l5: loop {
                            _11 = _5 < _10;
                            if _11 {
                                _12 = _5;
                                _13 = _5.wrapping_add(1u32);
                                _5 = _13;
                                'b6: {
                                    'b7: {
                                        _16 = _0;
                                        _15 = f114_deref_mut(_16);
                                        _17 = _12 as usize;
                                        _14 = f115_get_mut(_15, _17);
                                        _27 = rt::Enum::variant_of(&_14);
                                        match _27 as u32 {
                                            1 => {
                                            }
                                            _ => {
                                                break 'b7;
                                            }
                                        }
                                        _18 = rt::field::<_, *mut u8>(&_14, 1, 0);
                                        _20 = _18.wrapping_add(rt::pick(16, 32)).cast::<u32>().read();
                                        _19 = _20 == 0u32;
                                        if _19 {
                                            _21 = f128_new();
                                            _24 = _18;
                                            _28 = f129_drop(_24);
                                            _24.cast::<T48_Vec>().write(_21);
                                            _18.wrapping_add(rt::pick(12, 24)).cast::<usize>().write(0usize);
                                            _22 = _0.wrapping_add(rt::pick(12, 24));
                                            _23 = f66_push(_22, _12);
                                        }
                                        break 'b6;
                                    }
                                }
                            } else {
                                break 'b4;
                            }
                        }
                    }
                    break 'b2;
                }
            }
            break 'b0;
        }
    }
    return ();
}

/// `slab::cases::cache_cases`
pub unsafe fn f35_cache_cases(mut _0: T1_RefSlice) -> u64 {
    let mut _1: u64 = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: u64 = rt::zeroed();
    let mut _5: u64 = rt::zeroed();
    let mut _6: T1_RefSlice = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: T7_Cache = rt::zeroed();
    let mut _9: T51_Vec = rt::zeroed();
    let mut _10: T53_Vec = rt::zeroed();
    let mut _11: i32 = rt::zeroed();
    let mut _12: i32 = rt::zeroed();
    let mut _13: i32 = rt::zeroed();
    let mut _14: i32 = rt::zeroed();
    let mut _15: bool = rt::zeroed();
    let mut _16: i32 = rt::zeroed();
    let mut _17: i32 = rt::zeroed();
    let mut _18: T21_Option = rt::zeroed();
    let mut _19: *mut u8 = rt::zeroed();
    let mut _20: T2_TrackId = rt::zeroed();
    let mut _21: *mut u8 = rt::zeroed();
    let mut _22: () = rt::zeroed();
    let mut _23: T55_Iter = rt::zeroed();
    let mut _24: *mut u8 = rt::zeroed();
    let mut _25: T28_Option = rt::zeroed();
    let mut _26: *mut u8 = rt::zeroed();
    let mut _27: *mut u8 = rt::zeroed();
    let mut _28: usize = rt::zeroed();
    let mut _29: T1_RefSlice = rt::zeroed();
    let mut _30: u64 = rt::zeroed();
    let mut _31: u8 = rt::zeroed();
    let mut _32: u8 = rt::zeroed();
    let mut _33: T1_RefSlice = rt::zeroed();
    let mut _34: *mut u8 = rt::zeroed();
    let mut _35: T1_RefSlice = rt::zeroed();
    let mut _36: usize = rt::zeroed();
    let mut _37: usize = rt::zeroed();
    let mut _38: T46_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _39: T1_RefSlice = rt::zeroed();
    let mut _40: usize = rt::zeroed();
    let mut _41: u8 = rt::zeroed();
    let mut _42: u8 = rt::zeroed();
    let mut _43: u8 = rt::zeroed();
    let mut _44: T28_Option = rt::zeroed();
    let mut _45: T60_RefSlice = rt::zeroed();
    let mut _46: *mut u8 = rt::zeroed();
    let mut _47: usize = rt::zeroed();
    let mut _48: *mut u8 = rt::zeroed();
    let mut _49: T3_Option = rt::zeroed();
    let mut _51: *mut u8 = rt::zeroed();
    let mut _52: T2_TrackId = rt::zeroed();
    let mut _53: T0_GroupId = rt::zeroed();
    let mut _55: *mut u8 = rt::zeroed();
    let mut _56: T56_Written = rt::zeroed();
    let mut _57: T0_GroupId = rt::zeroed();
    let mut _58: T48_Vec = rt::zeroed();
    let mut _59: () = rt::zeroed();
    let mut _60: T28_Option = rt::zeroed();
    let mut _61: T61_MutSlice = rt::zeroed();
    let mut _62: *mut u8 = rt::zeroed();
    let mut _63: *mut u8 = rt::zeroed();
    let mut _64: u32 = rt::zeroed();
    let mut _66: *mut u8 = rt::zeroed();
    let mut _67: T0_GroupId = rt::zeroed();
    let mut _68: T1_RefSlice = rt::zeroed();
    let mut _70: *mut u8 = rt::zeroed();
    let mut _71: T1_RefSlice = rt::zeroed();
    let mut _72: T1_RefSlice = rt::zeroed();
    let mut _73: T1_RefSlice = rt::zeroed();
    let mut _74: usize = rt::zeroed();
    let mut _75: () = rt::zeroed();
    let mut _76: T28_Option = rt::zeroed();
    let mut _77: T61_MutSlice = rt::zeroed();
    let mut _78: *mut u8 = rt::zeroed();
    let mut _79: *mut u8 = rt::zeroed();
    let mut _80: bool = rt::zeroed();
    let mut _82: *mut u8 = rt::zeroed();
    let mut _83: T0_GroupId = rt::zeroed();
    let mut _84: T1_RefSlice = rt::zeroed();
    let mut _86: *mut u8 = rt::zeroed();
    let mut _87: T1_RefSlice = rt::zeroed();
    let mut _88: () = rt::zeroed();
    let mut _89: T28_Option = rt::zeroed();
    let mut _90: T59_RefSlice = rt::zeroed();
    let mut _91: *mut u8 = rt::zeroed();
    let mut _92: *mut u8 = rt::zeroed();
    let mut _93: bool = rt::zeroed();
    let mut _95: *mut u8 = rt::zeroed();
    let mut _96: T0_GroupId = rt::zeroed();
    let mut _97: T28_Option = rt::zeroed();
    let mut _98: T59_RefSlice = rt::zeroed();
    let mut _99: *mut u8 = rt::zeroed();
    let mut _100: *mut u8 = rt::zeroed();
    let mut _102: *mut u8 = rt::zeroed();
    let mut _103: T0_GroupId = rt::zeroed();
    let mut _104: () = rt::zeroed();
    let mut _105: T28_Option = rt::zeroed();
    let mut _106: T61_MutSlice = rt::zeroed();
    let mut _107: *mut u8 = rt::zeroed();
    let mut _108: *mut u8 = rt::zeroed();
    let mut _109: bool = rt::zeroed();
    let mut _111: *mut u8 = rt::zeroed();
    let mut _112: T0_GroupId = rt::zeroed();
    let mut _113: u32 = rt::zeroed();
    let mut _114: u32 = rt::zeroed();
    let mut _115: T28_Option = rt::zeroed();
    let mut _116: T61_MutSlice = rt::zeroed();
    let mut _117: *mut u8 = rt::zeroed();
    let mut _118: *mut u8 = rt::zeroed();
    let mut _119: bool = rt::zeroed();
    let mut _120: u32 = rt::zeroed();
    let mut _121: u32 = rt::zeroed();
    let mut _122: u32 = rt::zeroed();
    let mut _124: *mut u8 = rt::zeroed();
    let mut _125: T0_GroupId = rt::zeroed();
    let mut _126: () = rt::zeroed();
    let mut _127: u64 = rt::zeroed();
    let mut _128: u64 = rt::zeroed();
    let mut _129: u64 = rt::zeroed();
    let mut _130: *mut u8 = rt::zeroed();
    let mut _131: () = rt::zeroed();
    let mut _132: u32 = rt::zeroed();
    let mut _134: *mut u8 = rt::zeroed();
    let mut _135: u64 = rt::zeroed();
    let mut _136: u32 = rt::zeroed();
    let mut _138: bool = rt::zeroed();
    let mut _139: T28_Option = rt::zeroed();
    let mut _140: T60_RefSlice = rt::zeroed();
    let mut _141: *mut u8 = rt::zeroed();
    let mut _142: usize = rt::zeroed();
    let mut _143: *mut u8 = rt::zeroed();
    let mut _144: T2_TrackId = rt::zeroed();
    let mut _145: bool = rt::zeroed();
    let mut _146: *mut u8 = rt::zeroed();
    let mut _147: () = rt::zeroed();
    let mut _148: *mut u8 = rt::zeroed();
    let mut _149: *mut u8 = rt::zeroed();
    let mut _150: *mut u8 = rt::zeroed();
    let mut _151: T3_Option = rt::zeroed();
    let mut _152: T21_Option = rt::zeroed();
    let mut _153: *mut u8 = rt::zeroed();
    let mut _154: T2_TrackId = rt::zeroed();
    let mut _155: *mut u8 = rt::zeroed();
    let mut _156: () = rt::zeroed();
    let mut _157: T2_TrackId = rt::zeroed();
    let mut _159: *mut u8 = rt::zeroed();
    let mut _160: usize = rt::zeroed();
    let mut _161: T57_Location = rt::zeroed();
    let mut _163: bool = rt::zeroed();
    let mut _164: *mut u8 = rt::zeroed();
    let mut _165: () = rt::zeroed();
    let mut _167: *mut u8 = rt::zeroed();
    let mut _168: u64 = rt::zeroed();
    let mut _169: u64 = rt::zeroed();
    let mut _170: () = rt::zeroed();
    let mut _171: T28_Option = rt::zeroed();
    let mut _172: T59_RefSlice = rt::zeroed();
    let mut _173: *mut u8 = rt::zeroed();
    let mut _174: *mut u8 = rt::zeroed();
    let mut _175: T5_Option = rt::zeroed();
    let mut _176: *mut u8 = rt::zeroed();
    let mut _177: T0_GroupId = rt::zeroed();
    let mut _178: *mut u8 = rt::zeroed();
    let mut _179: T6_Frame = rt::zeroed();
    let mut _180: u64 = rt::zeroed();
    let mut _181: u64 = rt::zeroed();
    let mut _182: u64 = rt::zeroed();
    let mut _183: u32 = rt::zeroed();
    let mut _184: *mut u8 = rt::zeroed();
    let mut _185: u64 = rt::zeroed();
    let mut _186: u32 = rt::zeroed();
    let mut _187: *mut u8 = rt::zeroed();
    let mut _188: u64 = rt::zeroed();
    let mut _189: u64 = rt::zeroed();
    let mut _190: bool = rt::zeroed();
    let mut _191: *mut u8 = rt::zeroed();
    let mut _192: u64 = rt::zeroed();
    let mut _193: u64 = rt::zeroed();
    let mut _194: u64 = rt::zeroed();
    let mut _195: *mut u8 = rt::zeroed();
    let mut _196: u64 = rt::zeroed();
    let mut _197: u64 = rt::zeroed();
    let mut _198: u64 = rt::zeroed();
    let mut _199: u64 = rt::zeroed();
    let mut _200: *mut u8 = rt::zeroed();
    let mut _201: u64 = rt::zeroed();
    let mut _202: *mut u8 = rt::zeroed();
    let mut _203: bool = rt::zeroed();
    let mut _204: usize = rt::zeroed();
    let mut _205: *mut u8 = rt::zeroed();
    let mut _206: *mut u8 = rt::zeroed();
    let mut _207: *mut u8 = rt::zeroed();
    let mut _208: T57_Location = rt::zeroed();
    let mut _209: T56_Written = rt::zeroed();
    let mut _210: T58_Iter = rt::zeroed();
    let mut _211: T59_RefSlice = rt::zeroed();
    let mut _212: *mut u8 = rt::zeroed();
    let mut _213: *mut u8 = rt::zeroed();
    let mut _214: T28_Option = rt::zeroed();
    let mut _215: *mut u8 = rt::zeroed();
    let mut _216: *mut u8 = rt::zeroed();
    let mut _217: u64 = rt::zeroed();
    let mut _218: T62_Option = rt::zeroed();
    let mut _219: *mut u8 = rt::zeroed();
    let mut _220: bool = rt::zeroed();
    let mut _221: bool = rt::zeroed();
    let mut _222: u32 = rt::zeroed();
    let mut _223: u64 = rt::zeroed();
    let mut _224: *mut u8 = rt::zeroed();
    let mut _226: usize = rt::zeroed();
    let mut _227: u32 = rt::zeroed();
    let mut _228: () = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T7_Cache>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T51_Vec>::uninit();
            _3 = (&raw mut storage).cast::<u8>();
            {
                let mut storage = core::mem::MaybeUninit::<T53_Vec>::uninit();
                _7 = (&raw mut storage).cast::<u8>();
                _8 = f11_new(64u32, 8u32, 600u64);
                _2.cast::<T7_Cache>().write(_8);
                _9 = f130_new();
                _3.cast::<T51_Vec>().write(_9);
                _4 = 14695981039346656037u64;
                _5 = 0u64;
                _6 = _0;
                _10 = f131_new();
                _7.cast::<T53_Vec>().write(_10);
                _11 = 0i32;
                'b0: {
                    'b1: {
                        _12 = _11;
                        _13 = 3i32;
                        'b2: {
                            'b3: {
                                _14 = _13;
                                'b4: {
                                    'l5: loop {
                                        _15 = _12 < _14;
                                        if _15 {
                                            _16 = _12;
                                            _17 = _12.wrapping_add(1i32);
                                            _12 = _17;
                                            'b6: {
                                                'b7: {
                                                    _19 = _2;
                                                    _18 = f12_open(_19);
                                                    _227 = rt::Enum::variant_of(&_18);
                                                    match _227 as u32 {
                                                        1 => {
                                                        }
                                                        _ => {
                                                            break 'b7;
                                                        }
                                                    }
                                                    _20 = rt::field::<_, T2_TrackId>(&_18, 1, 8);
                                                    _21 = _7;
                                                    _22 = f132_push(_21, _20);
                                                    break 'b6;
                                                }
                                            }
                                        } else {
                                            break 'b4;
                                        }
                                    }
                                }
                                break 'b2;
                            }
                        }
                        break 'b0;
                    }
                }
                _23 = f133_iter(_0);
                'b8: {
                    'b9: {
                        {
                            let mut storage = core::mem::MaybeUninit::<T55_Iter>::uninit();
                            _24 = (&raw mut storage).cast::<u8>();
                            _24.cast::<T55_Iter>().write(_23);
                            'b10: {
                                'l11: loop {
                                    _26 = _24;
                                    _25 = f134_next(_26);
                                    _227 = rt::Enum::variant_of(&_25);
                                    match _227 as u32 {
                                        1 => {
                                            _27 = rt::field::<_, *mut u8>(&_25, 1, 0);
                                            _32 = _27.read();
                                            _31 = rt::Int::div(_32, 16u8);
                                            _28 = _31 as usize;
                                            {
                                                let mut storage = core::mem::MaybeUninit::<T46_generated_5515cc7a453fbe40>::uninit();
                                                _34 = (&raw mut storage).cast::<u8>();
                                                _35 = _6;
                                                _37 = f95_len(_6);
                                                _36 = f135_min(_37, 1usize);
                                                _38 = f119_split_at(_35, _36);
                                                _34.cast::<T46_generated_5515cc7a453fbe40>().write(_38);
                                                _226 = _34.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
                                                _224 = _34.wrapping_add(rt::pick(8, 16)).cast::<*mut u8>().read();
                                                _33 = T1_RefSlice { f0: _224, f1: _226 };
                                                _6 = _33;
                                            }
                                            _226 = _6.f1;
                                            _224 = _6.f0;
                                            _39 = T1_RefSlice { f0: _224, f1: _226 };
                                            _40 = rt::Int::mul(_28, 5usize);
                                            _29 = f136_payload(_39, _40);
                                            _43 = _27.read();
                                            _41 = rt::Int::rem(_43, 16u8);
                                            'b12: {
                                                _42 = _41;
                                                match _42 as u8 {
                                                    0 | 1 | 2 => {
                                                        'b13: {
                                                            _46 = _7;
                                                            _45 = f137_deref(_46);
                                                            _47 = rt::Int::rem(_28, 4usize);
                                                            _44 = f138_get(_45, _47);
                                                            _227 = rt::Enum::variant_of(&_44);
                                                            match _227 as u32 {
                                                                1 => {
                                                                    _48 = rt::field::<_, *mut u8>(&_44, 1, 0);
                                                                    _52 = _48.cast::<T2_TrackId>().read();
                                                                    _51 = _2;
                                                                    _49 = f3_begin(_51, _52);
                                                                    _227 = rt::Enum::variant_of(&_49);
                                                                    match _227 as u32 {
                                                                        1 => {
                                                                            _53 = rt::field::<_, T0_GroupId>(&_49, 1, 8);
                                                                            _57 = _53;
                                                                            _58 = f128_new();
                                                                            _56 = T56_Written { f0: _57, f1: _58, f2: 0u32 };
                                                                            _55 = _3;
                                                                            _59 = f139_push(_55, _56);
                                                                            _30 = 1u64;
                                                                        }
                                                                        0 => {
                                                                            _30 = 0u64;
                                                                        }
                                                                        _ => {
                                                                            rt::unreachable();
                                                                        }
                                                                    }
                                                                }
                                                                0 => {
                                                                    _30 = 1000u64;
                                                                }
                                                                _ => {
                                                                    rt::unreachable();
                                                                }
                                                            }
                                                            break 'b12;
                                                        }
                                                    }
                                                    3 | 4 | 5 => {
                                                        'b14: {
                                                            _62 = _3;
                                                            _61 = f140_deref_mut(_62);
                                                            _60 = f141_last_mut(_61);
                                                            _227 = rt::Enum::variant_of(&_60);
                                                            match _227 as u32 {
                                                                1 => {
                                                                    _63 = rt::field::<_, *mut u8>(&_60, 1, 0);
                                                                    _67 = _63.cast::<T0_GroupId>().read();
                                                                    _226 = _29.f1;
                                                                    _224 = _29.f0;
                                                                    _68 = T1_RefSlice { f0: _224, f1: _226 };
                                                                    _66 = _2;
                                                                    _64 = f2_append(_66, _67, _68);
                                                                    _226 = _29.f1;
                                                                    _224 = _29.f0;
                                                                    _73 = T1_RefSlice { f0: _224, f1: _226 };
                                                                    _74 = _64 as usize;
                                                                    _72 = f136_payload(_73, _74);
                                                                    _226 = _72.f1;
                                                                    _224 = _72.f0;
                                                                    _71 = T1_RefSlice { f0: _224, f1: _226 };
                                                                    _70 = _63.wrapping_add(16);
                                                                    _75 = f142_extend_from_slice(_70, _71);
                                                                    _30 = _64 as u64;
                                                                }
                                                                0 => {
                                                                    _30 = 1000u64;
                                                                }
                                                                _ => {
                                                                    rt::unreachable();
                                                                }
                                                            }
                                                            break 'b12;
                                                        }
                                                    }
                                                    6 | 7 => {
                                                        'b15: {
                                                            _78 = _3;
                                                            _77 = f140_deref_mut(_78);
                                                            _76 = f143_get_mut(_77, _28);
                                                            _227 = rt::Enum::variant_of(&_76);
                                                            match _227 as u32 {
                                                                1 => {
                                                                    _79 = rt::field::<_, *mut u8>(&_76, 1, 0);
                                                                    _83 = _79.cast::<T0_GroupId>().read();
                                                                    _226 = _29.f1;
                                                                    _224 = _29.f0;
                                                                    _84 = T1_RefSlice { f0: _224, f1: _226 };
                                                                    _82 = _2;
                                                                    _80 = f14_push(_82, _83, _84);
                                                                    if _80 {
                                                                        _226 = _29.f1;
                                                                        _224 = _29.f0;
                                                                        _87 = T1_RefSlice { f0: _224, f1: _226 };
                                                                        _86 = _79.wrapping_add(16);
                                                                        _88 = f142_extend_from_slice(_86, _87);
                                                                    }
                                                                    _30 = _80 as u64;
                                                                }
                                                                0 => {
                                                                    _30 = 1000u64;
                                                                }
                                                                _ => {
                                                                    rt::unreachable();
                                                                }
                                                            }
                                                            break 'b12;
                                                        }
                                                    }
                                                    8 => {
                                                        'b16: {
                                                            _91 = _3;
                                                            _90 = f144_deref(_91);
                                                            _89 = f145_last(_90);
                                                            _227 = rt::Enum::variant_of(&_89);
                                                            match _227 as u32 {
                                                                1 => {
                                                                    _92 = rt::field::<_, *mut u8>(&_89, 1, 0);
                                                                    _96 = _92.cast::<T0_GroupId>().read();
                                                                    _95 = _2;
                                                                    _93 = f8_finish(_95, _96);
                                                                    _30 = _93 as u64;
                                                                }
                                                                0 => {
                                                                    _30 = 1000u64;
                                                                }
                                                                _ => {
                                                                    rt::unreachable();
                                                                }
                                                            }
                                                            break 'b12;
                                                        }
                                                    }
                                                    9 => {
                                                        'b17: {
                                                            _99 = _3;
                                                            _98 = f144_deref(_99);
                                                            _97 = f146_get(_98, _28);
                                                            _227 = rt::Enum::variant_of(&_97);
                                                            match _227 as u32 {
                                                                1 => {
                                                                    _100 = rt::field::<_, *mut u8>(&_97, 1, 0);
                                                                    _103 = _100.cast::<T0_GroupId>().read();
                                                                    _102 = _2;
                                                                    _104 = f16_touch(_102, _103);
                                                                    _30 = 0u64;
                                                                }
                                                                0 => {
                                                                    _30 = 1000u64;
                                                                }
                                                                _ => {
                                                                    rt::unreachable();
                                                                }
                                                            }
                                                            break 'b12;
                                                        }
                                                    }
                                                    10 => {
                                                        'b18: {
                                                            _107 = _3;
                                                            _106 = f140_deref_mut(_107);
                                                            _105 = f143_get_mut(_106, _28);
                                                            _227 = rt::Enum::variant_of(&_105);
                                                            match _227 as u32 {
                                                                1 => {
                                                                    _108 = rt::field::<_, *mut u8>(&_105, 1, 0);
                                                                    _112 = _108.cast::<T0_GroupId>().read();
                                                                    _111 = _2;
                                                                    _109 = f13_pin(_111, _112);
                                                                    if _109 {
                                                                        _114 = _108.wrapping_add(rt::pick(28, 40)).cast::<u32>().read();
                                                                        _113 = f147_saturating_add(_114, 1u32);
                                                                        _108.wrapping_add(rt::pick(28, 40)).cast::<u32>().write(_113);
                                                                    }
                                                                    _30 = _109 as u64;
                                                                }
                                                                0 => {
                                                                    _30 = 1000u64;
                                                                }
                                                                _ => {
                                                                    rt::unreachable();
                                                                }
                                                            }
                                                            break 'b12;
                                                        }
                                                    }
                                                    11 => {
                                                        'b19: {
                                                            _117 = _3;
                                                            _116 = f140_deref_mut(_117);
                                                            _115 = f143_get_mut(_116, _28);
                                                            _227 = rt::Enum::variant_of(&_115);
                                                            match _227 as u32 {
                                                                1 => {
                                                                    _118 = rt::field::<_, *mut u8>(&_115, 1, 0);
                                                                    _120 = _118.wrapping_add(rt::pick(28, 40)).cast::<u32>().read();
                                                                    _119 = _120 > 0u32;
                                                                    if _119 {
                                                                        _121 = _118.wrapping_add(rt::pick(28, 40)).cast::<u32>().read();
                                                                        _122 = rt::Int::sub(_121, 1u32);
                                                                        _118.wrapping_add(rt::pick(28, 40)).cast::<u32>().write(_122);
                                                                        _125 = _118.cast::<T0_GroupId>().read();
                                                                        _124 = _2;
                                                                        _126 = f18_unpin(_124, _125);
                                                                    }
                                                                    _30 = 0u64;
                                                                }
                                                                0 => {
                                                                    _30 = 1000u64;
                                                                }
                                                                _ => {
                                                                    rt::unreachable();
                                                                }
                                                            }
                                                            break 'b12;
                                                        }
                                                    }
                                                    12 => {
                                                        'b20: {
                                                            _128 = _5;
                                                            _129 = _28 as u64;
                                                            _127 = f110_saturating_add(_128, _129);
                                                            _5 = _127;
                                                            _130 = _2;
                                                            _131 = f0_advance(_130, _5);
                                                            _30 = 0u64;
                                                            break 'b12;
                                                        }
                                                    }
                                                    13 => {
                                                        'b21: {
                                                            _135 = _5;
                                                            _136 = rt::exact!(_28, usize, u32);
                                                            _134 = _2;
                                                            _132 = f7_expire(_134, _135, _136);
                                                            _30 = _132 as u64;
                                                            break 'b12;
                                                        }
                                                    }
                                                    14 => {
                                                        'b22: {
                                                            _138 = _28 > 13usize;
                                                            if _138 {
                                                            } else {
                                                                break 'b22;
                                                            }
                                                            _141 = _7;
                                                            _140 = f137_deref(_141);
                                                            _142 = rt::Int::rem(_28, 2usize);
                                                            _139 = f138_get(_140, _142);
                                                            _227 = rt::Enum::variant_of(&_139);
                                                            match _227 as u32 {
                                                                1 => {
                                                                    _143 = rt::field::<_, *mut u8>(&_139, 1, 0);
                                                                    _144 = _143.cast::<T2_TrackId>().read();
                                                                    _146 = _2;
                                                                    _147 = f5_close(_146, _144);
                                                                    {
                                                                        let mut storage = core::mem::MaybeUninit::<T3_Option>::uninit();
                                                                        _149 = (&raw mut storage).cast::<u8>();
                                                                        _150 = _2;
                                                                        _151 = f3_begin(_150, _144);
                                                                        _149.cast::<T3_Option>().write(_151);
                                                                        _148 = _149;
                                                                        _145 = f148_is_none(_148);
                                                                    }
                                                                    'b23: {
                                                                        'b24: {
                                                                            _153 = _2;
                                                                            _152 = f12_open(_153);
                                                                            _227 = rt::Enum::variant_of(&_152);
                                                                            match _227 as u32 {
                                                                                1 => {
                                                                                }
                                                                                _ => {
                                                                                    break 'b24;
                                                                                }
                                                                            }
                                                                            _154 = rt::field::<_, T2_TrackId>(&_152, 1, 8);
                                                                            _155 = _7;
                                                                            _156 = f132_push(_155, _154);
                                                                            _160 = rt::Int::rem(_28, 2usize);
                                                                            _159 = _7;
                                                                            _161 = T57_Location::v0();
                                                                            _157 = f149_swap_remove(_159, _160, _161);
                                                                            break 'b23;
                                                                        }
                                                                    }
                                                                    _30 = _145 as u64;
                                                                }
                                                                0 => {
                                                                    _30 = 1000u64;
                                                                }
                                                                _ => {
                                                                    rt::unreachable();
                                                                }
                                                            }
                                                            break 'b12;
                                                        }
                                                        'b25: {
                                                            _163 = _28 == 13usize;
                                                            if _163 {
                                                            } else {
                                                                break 'b25;
                                                            }
                                                            _164 = _2;
                                                            _165 = f17_trim(_164);
                                                            _30 = 0u64;
                                                            break 'b12;
                                                        }
                                                        'b26: {
                                                            _169 = _28 as u64;
                                                            _168 = rt::Int::mul(_169, 100u64);
                                                            _167 = _2;
                                                            _170 = f15_resize(_167, _168);
                                                            _30 = 0u64;
                                                            break 'b12;
                                                        }
                                                    }
                                                    _ => {
                                                    }
                                                }
                                                'b27: {
                                                    _173 = _3;
                                                    _172 = f144_deref(_173);
                                                    _171 = f146_get(_172, _28);
                                                    _227 = rt::Enum::variant_of(&_171);
                                                    match _227 as u32 {
                                                        1 => {
                                                            _174 = rt::field::<_, *mut u8>(&_171, 1, 0);
                                                            _176 = _2;
                                                            _177 = _174.cast::<T0_GroupId>().read();
                                                            _175 = f9_frame(_176, _177, 1u32);
                                                            _227 = rt::Enum::variant_of(&_175);
                                                            match _227 as u32 {
                                                                1 => {
                                                                    {
                                                                        let mut storage = core::mem::MaybeUninit::<T6_Frame>::uninit();
                                                                        _178 = (&raw mut storage).cast::<u8>();
                                                                        _179 = rt::field::<_, T6_Frame>(&_175, 1, 0);
                                                                        _178.cast::<T6_Frame>().write(_179);
                                                                        _184 = _178;
                                                                        _183 = f21_first(_184);
                                                                        _182 = _183 as u64;
                                                                        _181 = f150_wrapping_mul(_182, 1000u64);
                                                                        _187 = _178;
                                                                        _186 = f20_end(_187);
                                                                        _185 = _186 as u64;
                                                                        _180 = f151_wrapping_add(_181, _185);
                                                                        _188 = f150_wrapping_mul(_180, 2u64);
                                                                        _191 = _178;
                                                                        _190 = f22_is_finished(_191);
                                                                        _189 = _190 as u64;
                                                                        _30 = f151_wrapping_add(_188, _189);
                                                                    }
                                                                }
                                                                0 => {
                                                                    _30 = 1000u64;
                                                                }
                                                                _ => {
                                                                    rt::unreachable();
                                                                }
                                                            }
                                                        }
                                                        0 => {
                                                            _30 = 1001u64;
                                                        }
                                                        _ => {
                                                            rt::unreachable();
                                                        }
                                                    }
                                                    break 'b12;
                                                }
                                            }
                                            _193 = f152_fold(_4, _30);
                                            _195 = _2;
                                            _194 = f19_used(_195);
                                            _192 = f152_fold(_193, _194);
                                            _4 = _192;
                                            _198 = _4;
                                            _200 = _2;
                                            _199 = f10_kept(_200);
                                            _197 = f152_fold(_198, _199);
                                            _202 = _2;
                                            _201 = f1_allocated(_202);
                                            _196 = f152_fold(_197, _201);
                                            _4 = _196;
                                            _205 = _3;
                                            _204 = f153_len(_205);
                                            _203 = _204 > 15usize;
                                            if _203 {
                                                {
                                                    let mut storage = core::mem::MaybeUninit::<T56_Written>::uninit();
                                                    _206 = (&raw mut storage).cast::<u8>();
                                                    _207 = _3;
                                                    _208 = T57_Location::v0();
                                                    _209 = f154_swap_remove(_207, 0usize, _208);
                                                    _206.cast::<T56_Written>().write(_209);
                                                    _224 = _206;
                                                    _228 = f155_drop(_224);
                                                }
                                            }
                                            _212 = _3;
                                            _211 = f144_deref(_212);
                                            _210 = f156_iter(_211);
                                            'b28: {
                                                'b29: {
                                                    {
                                                        let mut storage = core::mem::MaybeUninit::<T58_Iter>::uninit();
                                                        _213 = (&raw mut storage).cast::<u8>();
                                                        _213.cast::<T58_Iter>().write(_210);
                                                        'b30: {
                                                            'l31: loop {
                                                                _215 = _213;
                                                                _214 = f157_next(_215);
                                                                _227 = rt::Enum::variant_of(&_214);
                                                                match _227 as u32 {
                                                                    1 => {
                                                                        _216 = rt::field::<_, *mut u8>(&_214, 1, 0);
                                                                        _219 = _2;
                                                                        _218 = f158_matches(_219, _216);
                                                                        _227 = rt::Enum::variant_of(&_218);
                                                                        match _227 as u32 {
                                                                            1 => {
                                                                                _220 = rt::field::<_, bool>(&_218, 1, 0);
                                                                                if _220 {
                                                                                    _217 = 1u64;
                                                                                } else {
                                                                                    _224 = _213;
                                                                                    _228 = f159_drop(_224);
                                                                                    _224 = _24;
                                                                                    _228 = f160_drop(_224);
                                                                                    _224 = _7;
                                                                                    _228 = f161_drop(_224);
                                                                                    _224 = _3;
                                                                                    _228 = f162_drop(_224);
                                                                                    _224 = _2;
                                                                                    _228 = f37_drop(_224);
                                                                                    return 0u64;
                                                                                }
                                                                            }
                                                                            0 => {
                                                                                _222 = _216.wrapping_add(rt::pick(28, 40)).cast::<u32>().read();
                                                                                _221 = _222 > 0u32;
                                                                                if _221 {
                                                                                    _224 = _213;
                                                                                    _228 = f159_drop(_224);
                                                                                    _224 = _24;
                                                                                    _228 = f160_drop(_224);
                                                                                    _224 = _7;
                                                                                    _228 = f161_drop(_224);
                                                                                    _224 = _3;
                                                                                    _228 = f162_drop(_224);
                                                                                    _224 = _2;
                                                                                    _228 = f37_drop(_224);
                                                                                    return 0u64;
                                                                                }
                                                                                _217 = 2u64;
                                                                            }
                                                                            _ => {
                                                                                rt::unreachable();
                                                                            }
                                                                        }
                                                                        _223 = f152_fold(_4, _217);
                                                                        _4 = _223;
                                                                    }
                                                                    0 => {
                                                                        break 'b30;
                                                                    }
                                                                    _ => {
                                                                        rt::unreachable();
                                                                    }
                                                                }
                                                            }
                                                        }
                                                        _224 = _213;
                                                        _228 = f159_drop(_224);
                                                    }
                                                    break 'b28;
                                                }
                                            }
                                        }
                                        0 => {
                                            break 'b10;
                                        }
                                        _ => {
                                            rt::unreachable();
                                        }
                                    }
                                }
                            }
                            _224 = _24;
                            _228 = f160_drop(_224);
                        }
                        break 'b8;
                    }
                }
                _1 = _4 | 1u64;
                _224 = _7;
                _228 = f161_drop(_224);
                _224 = _3;
                _228 = f162_drop(_224);
                _224 = _2;
                _228 = f37_drop(_224);
            }
        }
    }
    return _1;
}

/// `slab::cases::store_cases`
pub unsafe fn f36_store_cases(mut _0: T1_RefSlice) -> u64 {
    let mut _1: u64 = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: u64 = rt::zeroed();
    let mut _5: T1_RefSlice = rt::zeroed();
    let mut _6: T8_StreamSlab = rt::zeroed();
    let mut _7: T63_Vec = rt::zeroed();
    let mut _8: T55_Iter = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: T28_Option = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: usize = rt::zeroed();
    let mut _14: T1_RefSlice = rt::zeroed();
    let mut _15: u64 = rt::zeroed();
    let mut _16: u8 = rt::zeroed();
    let mut _17: u8 = rt::zeroed();
    let mut _18: T1_RefSlice = rt::zeroed();
    let mut _19: *mut u8 = rt::zeroed();
    let mut _20: T1_RefSlice = rt::zeroed();
    let mut _21: usize = rt::zeroed();
    let mut _22: usize = rt::zeroed();
    let mut _23: T46_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _24: T1_RefSlice = rt::zeroed();
    let mut _25: usize = rt::zeroed();
    let mut _26: u8 = rt::zeroed();
    let mut _27: u8 = rt::zeroed();
    let mut _28: u8 = rt::zeroed();
    let mut _29: T22_Option = rt::zeroed();
    let mut _31: *mut u8 = rt::zeroed();
    let mut _32: T1_RefSlice = rt::zeroed();
    let mut _33: *mut u8 = rt::zeroed();
    let mut _34: T23_SliceRef = rt::zeroed();
    let mut _35: u32 = rt::zeroed();
    let mut _36: *mut u8 = rt::zeroed();
    let mut _38: *mut u8 = rt::zeroed();
    let mut _39: T65_Held = rt::zeroed();
    let mut _40: T23_SliceRef = rt::zeroed();
    let mut _41: T48_Vec = rt::zeroed();
    let mut _42: T1_RefSlice = rt::zeroed();
    let mut _43: T1_RefSlice = rt::zeroed();
    let mut _44: T1_RefSlice = rt::zeroed();
    let mut _45: usize = rt::zeroed();
    let mut _46: () = rt::zeroed();
    let mut _47: T22_Option = rt::zeroed();
    let mut _49: *mut u8 = rt::zeroed();
    let mut _50: T1_RefSlice = rt::zeroed();
    let mut _51: T23_SliceRef = rt::zeroed();
    let mut _53: *mut u8 = rt::zeroed();
    let mut _54: T65_Held = rt::zeroed();
    let mut _55: T23_SliceRef = rt::zeroed();
    let mut _56: T48_Vec = rt::zeroed();
    let mut _57: T1_RefSlice = rt::zeroed();
    let mut _58: () = rt::zeroed();
    let mut _59: T28_Option = rt::zeroed();
    let mut _60: T68_MutSlice = rt::zeroed();
    let mut _61: *mut u8 = rt::zeroed();
    let mut _62: *mut u8 = rt::zeroed();
    let mut _63: u32 = rt::zeroed();
    let mut _65: *mut u8 = rt::zeroed();
    let mut _66: *mut u8 = rt::zeroed();
    let mut _67: T1_RefSlice = rt::zeroed();
    let mut _69: *mut u8 = rt::zeroed();
    let mut _70: T1_RefSlice = rt::zeroed();
    let mut _71: T1_RefSlice = rt::zeroed();
    let mut _72: T1_RefSlice = rt::zeroed();
    let mut _73: usize = rt::zeroed();
    let mut _74: () = rt::zeroed();
    let mut _75: T28_Option = rt::zeroed();
    let mut _76: T67_RefSlice = rt::zeroed();
    let mut _77: *mut u8 = rt::zeroed();
    let mut _78: *mut u8 = rt::zeroed();
    let mut _79: usize = rt::zeroed();
    let mut _80: *mut u8 = rt::zeroed();
    let mut _81: usize = rt::zeroed();
    let mut _82: *mut u8 = rt::zeroed();
    let mut _83: T1_RefSlice = rt::zeroed();
    let mut _84: *mut u8 = rt::zeroed();
    let mut _85: T1_RefSlice = rt::zeroed();
    let mut _86: *mut u8 = rt::zeroed();
    let mut _87: T46_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _88: T48_Vec = rt::zeroed();
    let mut _89: T22_Option = rt::zeroed();
    let mut _91: *mut u8 = rt::zeroed();
    let mut _92: *mut u8 = rt::zeroed();
    let mut _93: u32 = rt::zeroed();
    let mut _94: u32 = rt::zeroed();
    let mut _95: usize = rt::zeroed();
    let mut _96: *mut u8 = rt::zeroed();
    let mut _97: T23_SliceRef = rt::zeroed();
    let mut _99: *mut u8 = rt::zeroed();
    let mut _100: T65_Held = rt::zeroed();
    let mut _101: () = rt::zeroed();
    let mut _102: T48_Vec = rt::zeroed();
    let mut _103: T28_Option = rt::zeroed();
    let mut _104: T67_RefSlice = rt::zeroed();
    let mut _105: *mut u8 = rt::zeroed();
    let mut _106: *mut u8 = rt::zeroed();
    let mut _107: bool = rt::zeroed();
    let mut _108: *mut u8 = rt::zeroed();
    let mut _109: *mut u8 = rt::zeroed();
    let mut _111: *mut u8 = rt::zeroed();
    let mut _112: *mut u8 = rt::zeroed();
    let mut _113: u32 = rt::zeroed();
    let mut _114: *mut u8 = rt::zeroed();
    let mut _115: T22_Option = rt::zeroed();
    let mut _116: T24_Option = rt::zeroed();
    let mut _118: *mut u8 = rt::zeroed();
    let mut _119: u32 = rt::zeroed();
    let mut _120: T25_MutSlice = rt::zeroed();
    let mut _121: usize = rt::zeroed();
    let mut _122: usize = rt::zeroed();
    let mut _123: T1_RefSlice = rt::zeroed();
    let mut _124: usize = rt::zeroed();
    let mut _125: *mut u8 = rt::zeroed();
    let mut _126: T25_MutSlice = rt::zeroed();
    let mut _128: T25_MutSlice = rt::zeroed();
    let mut _129: T1_RefSlice = rt::zeroed();
    let mut _130: *mut u8 = rt::zeroed();
    let mut _131: () = rt::zeroed();
    let mut _132: T50_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _133: T46_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _134: T57_Location = rt::zeroed();
    let mut _135: T22_Option = rt::zeroed();
    let mut _137: *mut u8 = rt::zeroed();
    let mut _138: u32 = rt::zeroed();
    let mut _139: T23_SliceRef = rt::zeroed();
    let mut _141: *mut u8 = rt::zeroed();
    let mut _142: T65_Held = rt::zeroed();
    let mut _143: T23_SliceRef = rt::zeroed();
    let mut _144: T48_Vec = rt::zeroed();
    let mut _145: T1_RefSlice = rt::zeroed();
    let mut _146: T1_RefSlice = rt::zeroed();
    let mut _147: T1_RefSlice = rt::zeroed();
    let mut _148: () = rt::zeroed();
    let mut _150: bool = rt::zeroed();
    let mut _151: *mut u8 = rt::zeroed();
    let mut _152: () = rt::zeroed();
    let mut _153: bool = rt::zeroed();
    let mut _154: usize = rt::zeroed();
    let mut _155: *mut u8 = rt::zeroed();
    let mut _157: *mut u8 = rt::zeroed();
    let mut _158: T23_SliceRef = rt::zeroed();
    let mut _159: *mut u8 = rt::zeroed();
    let mut _160: *mut u8 = rt::zeroed();
    let mut _161: () = rt::zeroed();
    let mut _162: T57_Location = rt::zeroed();
    let mut _163: T65_Held = rt::zeroed();
    let mut _164: bool = rt::zeroed();
    let mut _165: usize = rt::zeroed();
    let mut _166: *mut u8 = rt::zeroed();
    let mut _168: *mut u8 = rt::zeroed();
    let mut _169: T23_SliceRef = rt::zeroed();
    let mut _170: *mut u8 = rt::zeroed();
    let mut _171: *mut u8 = rt::zeroed();
    let mut _172: () = rt::zeroed();
    let mut _173: T57_Location = rt::zeroed();
    let mut _174: T65_Held = rt::zeroed();
    let mut _175: u64 = rt::zeroed();
    let mut _176: u64 = rt::zeroed();
    let mut _177: u64 = rt::zeroed();
    let mut _178: *mut u8 = rt::zeroed();
    let mut _179: T66_Iter = rt::zeroed();
    let mut _180: T67_RefSlice = rt::zeroed();
    let mut _181: *mut u8 = rt::zeroed();
    let mut _182: *mut u8 = rt::zeroed();
    let mut _183: T28_Option = rt::zeroed();
    let mut _184: *mut u8 = rt::zeroed();
    let mut _185: *mut u8 = rt::zeroed();
    let mut _186: T4_Option = rt::zeroed();
    let mut _187: *mut u8 = rt::zeroed();
    let mut _188: *mut u8 = rt::zeroed();
    let mut _189: *mut u8 = rt::zeroed();
    let mut _190: T1_RefSlice = rt::zeroed();
    let mut _191: bool = rt::zeroed();
    let mut _192: bool = rt::zeroed();
    let mut _193: *mut u8 = rt::zeroed();
    let mut _194: *mut u8 = rt::zeroed();
    let mut _195: *mut u8 = rt::zeroed();
    let mut _196: *mut u8 = rt::zeroed();
    let mut _197: T1_RefSlice = rt::zeroed();
    let mut _198: u64 = rt::zeroed();
    let mut _199: u64 = rt::zeroed();
    let mut _200: T1_RefSlice = rt::zeroed();
    let mut _201: bool = rt::zeroed();
    let mut _202: *mut u8 = rt::zeroed();
    let mut _204: usize = rt::zeroed();
    let mut _205: u32 = rt::zeroed();
    let mut _206: () = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T8_StreamSlab>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T63_Vec>::uninit();
            _3 = (&raw mut storage).cast::<u8>();
            _6 = f29_new(64u32, 4u32);
            _2.cast::<T8_StreamSlab>().write(_6);
            _7 = f163_new();
            _3.cast::<T63_Vec>().write(_7);
            _4 = 14695981039346656037u64;
            _5 = _0;
            _8 = f133_iter(_0);
            'b0: {
                'b1: {
                    {
                        let mut storage = core::mem::MaybeUninit::<T55_Iter>::uninit();
                        _9 = (&raw mut storage).cast::<u8>();
                        _9.cast::<T55_Iter>().write(_8);
                        'b2: {
                            'l3: loop {
                                _11 = _9;
                                _10 = f134_next(_11);
                                _205 = rt::Enum::variant_of(&_10);
                                match _205 as u32 {
                                    1 => {
                                        _12 = rt::field::<_, *mut u8>(&_10, 1, 0);
                                        _17 = _12.read();
                                        _16 = rt::Int::div(_17, 8u8);
                                        _13 = _16 as usize;
                                        {
                                            let mut storage = core::mem::MaybeUninit::<T46_generated_5515cc7a453fbe40>::uninit();
                                            _19 = (&raw mut storage).cast::<u8>();
                                            _20 = _5;
                                            _22 = f95_len(_5);
                                            _21 = f135_min(_22, 1usize);
                                            _23 = f119_split_at(_20, _21);
                                            _19.cast::<T46_generated_5515cc7a453fbe40>().write(_23);
                                            _204 = _19.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
                                            _202 = _19.wrapping_add(rt::pick(8, 16)).cast::<*mut u8>().read();
                                            _18 = T1_RefSlice { f0: _202, f1: _204 };
                                            _5 = _18;
                                        }
                                        _204 = _5.f1;
                                        _202 = _5.f0;
                                        _24 = T1_RefSlice { f0: _202, f1: _204 };
                                        _25 = rt::Int::mul(_13, 3usize);
                                        _14 = f136_payload(_24, _25);
                                        _28 = _12.read();
                                        _26 = rt::Int::rem(_28, 8u8);
                                        'b4: {
                                            _27 = _26;
                                            match _27 as u8 {
                                                0 | 1 => {
                                                    'b5: {
                                                        _204 = _14.f1;
                                                        _202 = _14.f0;
                                                        _32 = T1_RefSlice { f0: _202, f1: _204 };
                                                        _31 = _2;
                                                        _29 = f25_append(_31, _32);
                                                        _205 = rt::Enum::variant_of(&_29);
                                                        match _205 as u32 {
                                                            1 => {
                                                                {
                                                                    let mut storage = core::mem::MaybeUninit::<T23_SliceRef>::uninit();
                                                                    _33 = (&raw mut storage).cast::<u8>();
                                                                    _34 = rt::field::<_, T23_SliceRef>(&_29, 1, 4);
                                                                    _33.cast::<T23_SliceRef>().write(_34);
                                                                    _36 = _33;
                                                                    _35 = f23_len(_36);
                                                                    _40 = _33.cast::<T23_SliceRef>().read();
                                                                    _204 = _14.f1;
                                                                    _202 = _14.f0;
                                                                    _44 = T1_RefSlice { f0: _202, f1: _204 };
                                                                    _45 = _35 as usize;
                                                                    _43 = f136_payload(_44, _45);
                                                                    _204 = _43.f1;
                                                                    _202 = _43.f0;
                                                                    _42 = T1_RefSlice { f0: _202, f1: _204 };
                                                                    _41 = f164_copy(_42);
                                                                    _39 = T65_Held { f0: _40, f1: _41 };
                                                                    _38 = _3;
                                                                    _46 = f165_push(_38, _39);
                                                                    _15 = _35 as u64;
                                                                }
                                                            }
                                                            0 => {
                                                                _15 = 1000u64;
                                                            }
                                                            _ => {
                                                                rt::unreachable();
                                                            }
                                                        }
                                                        break 'b4;
                                                    }
                                                }
                                                2 => {
                                                    'b6: {
                                                        _204 = _14.f1;
                                                        _202 = _14.f0;
                                                        _50 = T1_RefSlice { f0: _202, f1: _204 };
                                                        _49 = _2;
                                                        _47 = f26_append_whole(_49, _50);
                                                        _205 = rt::Enum::variant_of(&_47);
                                                        match _205 as u32 {
                                                            1 => {
                                                                _51 = rt::field::<_, T23_SliceRef>(&_47, 1, 4);
                                                                _55 = _51;
                                                                _204 = _14.f1;
                                                                _202 = _14.f0;
                                                                _57 = T1_RefSlice { f0: _202, f1: _204 };
                                                                _56 = f164_copy(_57);
                                                                _54 = T65_Held { f0: _55, f1: _56 };
                                                                _53 = _3;
                                                                _58 = f165_push(_53, _54);
                                                                _15 = 1u64;
                                                            }
                                                            0 => {
                                                                _15 = 1000u64;
                                                            }
                                                            _ => {
                                                                rt::unreachable();
                                                            }
                                                        }
                                                        break 'b4;
                                                    }
                                                }
                                                3 => {
                                                    'b7: {
                                                        _61 = _3;
                                                        _60 = f166_deref_mut(_61);
                                                        _59 = f167_last_mut(_60);
                                                        _205 = rt::Enum::variant_of(&_59);
                                                        match _205 as u32 {
                                                            1 => {
                                                                _62 = rt::field::<_, *mut u8>(&_59, 1, 0);
                                                                _66 = _62;
                                                                _204 = _14.f1;
                                                                _202 = _14.f0;
                                                                _67 = T1_RefSlice { f0: _202, f1: _204 };
                                                                _65 = _2;
                                                                _63 = f27_extend(_65, _66, _67);
                                                                _204 = _14.f1;
                                                                _202 = _14.f0;
                                                                _72 = T1_RefSlice { f0: _202, f1: _204 };
                                                                _73 = _63 as usize;
                                                                _71 = f136_payload(_72, _73);
                                                                _204 = _71.f1;
                                                                _202 = _71.f0;
                                                                _70 = T1_RefSlice { f0: _202, f1: _204 };
                                                                _69 = _62.wrapping_add(rt::pick(12, 16));
                                                                _74 = f142_extend_from_slice(_69, _70);
                                                                _15 = _63 as u64;
                                                            }
                                                            0 => {
                                                                _15 = 1001u64;
                                                            }
                                                            _ => {
                                                                rt::unreachable();
                                                            }
                                                        }
                                                        break 'b4;
                                                    }
                                                }
                                                4 => {
                                                    'b8: {
                                                        _77 = _3;
                                                        _76 = f168_deref(_77);
                                                        _75 = f169_get(_76, _13);
                                                        _205 = rt::Enum::variant_of(&_75);
                                                        match _205 as u32 {
                                                            1 => {
                                                                _78 = rt::field::<_, *mut u8>(&_75, 1, 0);
                                                                {
                                                                    let mut storage = core::mem::MaybeUninit::<T48_Vec>::uninit();
                                                                    _80 = (&raw mut storage).cast::<u8>();
                                                                    _201 = false;
                                                                    _82 = _78.wrapping_add(rt::pick(12, 16));
                                                                    _81 = f109_len(_82);
                                                                    _79 = f135_min(_13, _81);
                                                                    {
                                                                        let mut storage = core::mem::MaybeUninit::<T46_generated_5515cc7a453fbe40>::uninit();
                                                                        _84 = (&raw mut storage).cast::<u8>();
                                                                        _86 = _78.wrapping_add(rt::pick(12, 16));
                                                                        _85 = f118_as_slice(_86);
                                                                        _87 = f119_split_at(_85, _79);
                                                                        _84.cast::<T46_generated_5515cc7a453fbe40>().write(_87);
                                                                        _204 = _84.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
                                                                        _202 = _84.wrapping_add(rt::pick(8, 16)).cast::<*mut u8>().read();
                                                                        _83 = T1_RefSlice { f0: _202, f1: _204 };
                                                                        _88 = f164_copy(_83);
                                                                        _80.cast::<T48_Vec>().write(_88);
                                                                        _201 = true;
                                                                    }
                                                                    _92 = _78;
                                                                    _93 = f170_short(_79);
                                                                    _96 = _80;
                                                                    _95 = f109_len(_96);
                                                                    _94 = f170_short(_95);
                                                                    _91 = _2;
                                                                    _89 = f32_slice(_91, _92, _93, _94);
                                                                    _205 = rt::Enum::variant_of(&_89);
                                                                    match _205 as u32 {
                                                                        1 => {
                                                                            _97 = rt::field::<_, T23_SliceRef>(&_89, 1, 4);
                                                                            _102 = _80.cast::<T48_Vec>().read();
                                                                            _201 = false;
                                                                            _100 = T65_Held { f0: _97, f1: _102 };
                                                                            _99 = _3;
                                                                            _101 = f165_push(_99, _100);
                                                                            _15 = 2u64;
                                                                        }
                                                                        0 => {
                                                                            _15 = 1000u64;
                                                                        }
                                                                        _ => {
                                                                            rt::unreachable();
                                                                        }
                                                                    }
                                                                    if _201 {
                                                                        _202 = _80;
                                                                        _206 = f129_drop(_202);
                                                                    }
                                                                    _201 = false;
                                                                }
                                                            }
                                                            0 => {
                                                                _105 = _3;
                                                                _104 = f168_deref(_105);
                                                                _103 = f171_first(_104);
                                                                _205 = rt::Enum::variant_of(&_103);
                                                                match _205 as u32 {
                                                                    1 => {
                                                                        _106 = rt::field::<_, *mut u8>(&_103, 1, 0);
                                                                        {
                                                                            let mut storage = core::mem::MaybeUninit::<T22_Option>::uninit();
                                                                            _109 = (&raw mut storage).cast::<u8>();
                                                                            _112 = _106;
                                                                            _114 = _106;
                                                                            _113 = f23_len(_114);
                                                                            _111 = _2;
                                                                            _115 = f32_slice(_111, _112, 1u32, _113);
                                                                            _109.cast::<T22_Option>().write(_115);
                                                                            _108 = _109;
                                                                            _107 = f172_is_some(_108);
                                                                            _15 = _107 as u64;
                                                                        }
                                                                    }
                                                                    0 => {
                                                                        _15 = 1001u64;
                                                                    }
                                                                    _ => {
                                                                        rt::unreachable();
                                                                    }
                                                                }
                                                            }
                                                            _ => {
                                                                rt::unreachable();
                                                            }
                                                        }
                                                        break 'b4;
                                                    }
                                                }
                                                5 => {
                                                    'b9: {
                                                        _119 = rt::exact!(_13, usize, u32);
                                                        _118 = _2;
                                                        _116 = f33_tail(_118, _119);
                                                        _205 = rt::Enum::variant_of(&_116);
                                                        match _205 as u32 {
                                                            1 => {
                                                                _120 = rt::field::<_, T25_MutSlice>(&_116, 1, 0);
                                                                _204 = _120.f1;
                                                                _202 = _120.f0;
                                                                _123 = T1_RefSlice { f0: _202, f1: _204 };
                                                                _122 = f95_len(_123);
                                                                _124 = f95_len(_14);
                                                                _121 = f135_min(_122, _124);
                                                                {
                                                                    let mut storage = core::mem::MaybeUninit::<T50_generated_5515cc7a453fbe40>::uninit();
                                                                    _125 = (&raw mut storage).cast::<u8>();
                                                                    {
                                                                        let mut storage = core::mem::MaybeUninit::<T46_generated_5515cc7a453fbe40>::uninit();
                                                                        _130 = (&raw mut storage).cast::<u8>();
                                                                        _204 = _120.f1;
                                                                        _202 = _120.f0;
                                                                        _126 = T25_MutSlice { f0: _202, f1: _204 };
                                                                        _132 = f124_split_at_mut(_126, _121);
                                                                        _125.cast::<T50_generated_5515cc7a453fbe40>().write(_132);
                                                                        _133 = f119_split_at(_14, _121);
                                                                        _130.cast::<T46_generated_5515cc7a453fbe40>().write(_133);
                                                                        _204 = _130.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
                                                                        _202 = _130.cast::<*mut u8>().read();
                                                                        _129 = T1_RefSlice { f0: _202, f1: _204 };
                                                                        _204 = _125.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
                                                                        _202 = _125.cast::<*mut u8>().read();
                                                                        _128 = T25_MutSlice { f0: _202, f1: _204 };
                                                                        _134 = T57_Location::v0();
                                                                        _131 = f173_copy_from_slice(_128, _129, _134);
                                                                    }
                                                                }
                                                                _138 = f170_short(_121);
                                                                _137 = _2;
                                                                _135 = f30_publish(_137, _138);
                                                                _205 = rt::Enum::variant_of(&_135);
                                                                match _205 as u32 {
                                                                    1 => {
                                                                        _139 = rt::field::<_, T23_SliceRef>(&_135, 1, 4);
                                                                        _143 = _139;
                                                                        _204 = _14.f1;
                                                                        _202 = _14.f0;
                                                                        _147 = T1_RefSlice { f0: _202, f1: _204 };
                                                                        _146 = f136_payload(_147, _121);
                                                                        _204 = _146.f1;
                                                                        _202 = _146.f0;
                                                                        _145 = T1_RefSlice { f0: _202, f1: _204 };
                                                                        _144 = f164_copy(_145);
                                                                        _142 = T65_Held { f0: _143, f1: _144 };
                                                                        _141 = _3;
                                                                        _148 = f165_push(_141, _142);
                                                                        _15 = _121 as u64;
                                                                    }
                                                                    0 => {
                                                                        _15 = 1000u64;
                                                                    }
                                                                    _ => {
                                                                        rt::unreachable();
                                                                    }
                                                                }
                                                            }
                                                            0 => {
                                                                _15 = 1001u64;
                                                            }
                                                            _ => {
                                                                rt::unreachable();
                                                            }
                                                        }
                                                        break 'b4;
                                                    }
                                                }
                                                6 => {
                                                    'b10: {
                                                        _150 = _13 == 31usize;
                                                        if _150 {
                                                        } else {
                                                            break 'b10;
                                                        }
                                                        _151 = _2;
                                                        _152 = f34_trim(_151);
                                                        _15 = 0u64;
                                                        break 'b4;
                                                    }
                                                }
                                                _ => {
                                                }
                                            }
                                            'b11: {
                                                _155 = _3;
                                                _154 = f174_len(_155);
                                                _153 = _13 < _154;
                                                if _153 {
                                                    {
                                                        let mut storage = core::mem::MaybeUninit::<T65_Held>::uninit();
                                                        _159 = (&raw mut storage).cast::<u8>();
                                                        _160 = _3;
                                                        _162 = T57_Location::v0();
                                                        _163 = f175_swap_remove(_160, _13, _162);
                                                        _159.cast::<T65_Held>().write(_163);
                                                        _158 = _159.cast::<T23_SliceRef>().read();
                                                        _157 = _2;
                                                        _161 = f31_release(_157, _158);
                                                        _202 = _159.wrapping_add(rt::pick(12, 16));
                                                        _206 = f129_drop(_202);
                                                    }
                                                    _15 = 1u64;
                                                } else {
                                                    _15 = 0u64;
                                                }
                                                break 'b4;
                                            }
                                        }
                                        _166 = _3;
                                        _165 = f174_len(_166);
                                        _164 = _165 > 12usize;
                                        if _164 {
                                            {
                                                let mut storage = core::mem::MaybeUninit::<T65_Held>::uninit();
                                                _170 = (&raw mut storage).cast::<u8>();
                                                _171 = _3;
                                                _173 = T57_Location::v0();
                                                _174 = f175_swap_remove(_171, 0usize, _173);
                                                _170.cast::<T65_Held>().write(_174);
                                                _169 = _170.cast::<T23_SliceRef>().read();
                                                _168 = _2;
                                                _172 = f31_release(_168, _169);
                                                _202 = _170.wrapping_add(rt::pick(12, 16));
                                                _206 = f129_drop(_202);
                                            }
                                        }
                                        _176 = f152_fold(_4, _15);
                                        _178 = _2;
                                        _177 = f24_allocated(_178);
                                        _175 = f152_fold(_176, _177);
                                        _4 = _175;
                                        _181 = _3;
                                        _180 = f168_deref(_181);
                                        _179 = f176_iter(_180);
                                        'b12: {
                                            'b13: {
                                                {
                                                    let mut storage = core::mem::MaybeUninit::<T66_Iter>::uninit();
                                                    _182 = (&raw mut storage).cast::<u8>();
                                                    _182.cast::<T66_Iter>().write(_179);
                                                    'b14: {
                                                        'l15: loop {
                                                            _184 = _182;
                                                            _183 = f177_next(_184);
                                                            _205 = rt::Enum::variant_of(&_183);
                                                            match _205 as u32 {
                                                                1 => {
                                                                    _185 = rt::field::<_, *mut u8>(&_183, 1, 0);
                                                                    _187 = _2;
                                                                    _188 = _185;
                                                                    _186 = f28_get(_187, _188);
                                                                    _205 = rt::Enum::variant_of(&_186);
                                                                    match _205 as u32 {
                                                                        1 => {
                                                                            {
                                                                                let mut storage = core::mem::MaybeUninit::<T1_RefSlice>::uninit();
                                                                                _189 = (&raw mut storage).cast::<u8>();
                                                                                _190 = rt::field::<_, T1_RefSlice>(&_186, 1, 0);
                                                                                _189.cast::<T1_RefSlice>().write(_190);
                                                                                {
                                                                                    let mut storage = core::mem::MaybeUninit::<T1_RefSlice>::uninit();
                                                                                    _195 = (&raw mut storage).cast::<u8>();
                                                                                    _193 = _189;
                                                                                    _196 = _185.wrapping_add(rt::pick(12, 16));
                                                                                    _197 = f118_as_slice(_196);
                                                                                    _195.cast::<T1_RefSlice>().write(_197);
                                                                                    _194 = _195;
                                                                                    _192 = f178_eq(_193, _194);
                                                                                    _191 = !_192;
                                                                                }
                                                                                if _191 {
                                                                                    _202 = _182;
                                                                                    _206 = f179_drop(_202);
                                                                                    _202 = _9;
                                                                                    _206 = f160_drop(_202);
                                                                                    _202 = _3;
                                                                                    _206 = f180_drop(_202);
                                                                                    _202 = _2;
                                                                                    _206 = f39_drop(_202);
                                                                                    return 0u64;
                                                                                }
                                                                                _199 = _4;
                                                                                _204 = _189.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
                                                                                _202 = _189.cast::<*mut u8>().read();
                                                                                _200 = T1_RefSlice { f0: _202, f1: _204 };
                                                                                _198 = f181_fold_all(_199, _200);
                                                                                _4 = _198;
                                                                            }
                                                                        }
                                                                        0 => {
                                                                            _202 = _182;
                                                                            _206 = f179_drop(_202);
                                                                            _202 = _9;
                                                                            _206 = f160_drop(_202);
                                                                            _202 = _3;
                                                                            _206 = f180_drop(_202);
                                                                            _202 = _2;
                                                                            _206 = f39_drop(_202);
                                                                            return 0u64;
                                                                        }
                                                                        _ => {
                                                                            rt::unreachable();
                                                                        }
                                                                    }
                                                                }
                                                                0 => {
                                                                    break 'b14;
                                                                }
                                                                _ => {
                                                                    rt::unreachable();
                                                                }
                                                            }
                                                        }
                                                    }
                                                    _202 = _182;
                                                    _206 = f179_drop(_202);
                                                }
                                                break 'b12;
                                            }
                                        }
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
                        _202 = _9;
                        _206 = f160_drop(_202);
                    }
                    break 'b0;
                }
            }
            _1 = _4 | 1u64;
            _202 = _3;
            _206 = f180_drop(_202);
            _202 = _2;
            _206 = f39_drop(_202);
        }
    }
    return _1;
}

/// `slab::cache::Cache::impl-Drop::drop`
pub unsafe fn f37_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    _1 = _0;
    _5 = f39_drop(_1);
    _1 = _0.wrapping_add(rt::pick(48, 80));
    _5 = f182_drop(_1);
    _1 = _0.wrapping_add(rt::pick(160, 208));
    _5 = f183_drop(_1);
    _1 = _0.wrapping_add(rt::pick(172, 232));
    _5 = f125_drop(_1);
    return ();
}

/// `slab::store::SliceRef::impl-Drop::drop`
pub unsafe fn f38_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `slab::store::StreamSlab::impl-Drop::drop`
pub unsafe fn f39_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    _1 = _0;
    _5 = f184_drop(_1);
    _1 = _0.wrapping_add(rt::pick(12, 24));
    _5 = f125_drop(_1);
    return ();
}

/// `slab::arena::impl-Arena::advance`
pub unsafe fn f40_advance(mut _0: *mut u8, mut _1: u64) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: () = rt::zeroed();
    _2 = _0.wrapping_add(rt::pick(32, 48));
    _3 = f185_advance(_2, _1);
    return ();
}

/// `core::slice::ends::impl-RefSlice-a-T::is_empty<u8>`
pub unsafe fn f41_is_empty(mut _0: T1_RefSlice) -> bool {
    let mut _1: bool = rt::zeroed();
    let mut _2: usize = rt::zeroed();
    _2 = f95_len(_0);
    _1 = _2 == 0usize;
    return _1;
}

/// `slab::arena::impl-Arena::slots`
pub unsafe fn f42_slots(mut _0: *mut u8) -> u32 {
    let mut _1: u32 = rt::zeroed();
    let mut _2: T35_Result = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    _4 = _0;
    _3 = f186_len(_4);
    _2 = f80_try_from(_3);
    _1 = f127_unwrap_or(_2, 4294967295u32);
    return _1;
}

/// `core::ops::range::impl-RangeInclusive-T::new<u32>`
pub unsafe fn f43_new(mut _0: u32, mut _1: u32) -> T26_RangeInclusive {
    let mut _2: T26_RangeInclusive = rt::zeroed();
    _2 = T26_RangeInclusive { f0: _0, f1: _1, f2: false };
    return _2;
}

/// `core::iter::step::impl-Iterator-for-RangeInclusive-T::next<u32, impl core::iter::step::integers::impl-Step-for-u32>`
pub unsafe fn f44_next(mut _0: *mut u8) -> T14_Option {
    let mut _1: T14_Option = rt::zeroed();
    let mut _2: u32 = rt::zeroed();
    let mut _3: u32 = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: T14_Option = rt::zeroed();
    let mut _6: T14_Option = rt::zeroed();
    let mut _7: u32 = rt::zeroed();
    let mut _8: bool = rt::zeroed();
    let mut _9: T14_Option = rt::zeroed();
    let mut _10: u32 = rt::zeroed();
    let mut _11: bool = rt::zeroed();
    let mut _12: T14_Option = rt::zeroed();
    let mut _16: u32 = rt::zeroed();
    _2 = _0.cast::<u32>().read();
    _3 = _0.wrapping_add(4).cast::<u32>().read();
    _4 = f187_is_before(_3, _2);
    if _4 {
        _5 = T14_Option::v0();
        return _5;
    }
    'b0: {
        'b1: {
            _6 = f188_successor(_2, _3);
            _16 = rt::Enum::variant_of(&_6);
            match _16 as u32 {
                1 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _7 = rt::field::<_, u32>(&_6, 1, 4);
            _8 = _0.wrapping_add(8).cast::<bool>().read();
            if _8 {
                _9 = T14_Option::v0();
                return _9;
            }
            _10 = _7;
            _0.cast::<u32>().write(_10);
            break 'b0;
        }
        _11 = _0.wrapping_add(8).cast::<bool>().read();
        if _11 {
            _12 = T14_Option::v0();
            return _12;
        } else {
            _0.wrapping_add(8).cast::<bool>().write(true);
        }
    }
    _1 = T14_Option::v1(_2);
    return _1;
}

/// `slab::cache::impl-Cache::try_append`
pub unsafe fn f45_try_append(mut _0: *mut u8, mut _1: T0_GroupId, mut _2: T1_RefSlice) -> u32 {
    let mut _3: u32 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T69_Written = rt::zeroed();
    let mut _6: T28_Option = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: T1_RefSlice = rt::zeroed();
    let mut _12: bool = rt::zeroed();
    let mut _13: u32 = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _16: T0_GroupId = rt::zeroed();
    let mut _17: u64 = rt::zeroed();
    let mut _18: () = rt::zeroed();
    let mut _19: *mut u8 = rt::zeroed();
    let mut _21: usize = rt::zeroed();
    let mut _22: u32 = rt::zeroed();
    'b0: {
        'b1: {
            _7 = _0.wrapping_add(rt::pick(48, 80));
            _6 = f78_frames_mut(_7, _1);
            _22 = rt::Enum::variant_of(&_6);
            match _22 as u32 {
                1 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _4 = rt::field::<_, *mut u8>(&_6, 1, 0);
            break 'b0;
        }
        return 0u32;
    }
    _8 = _0;
    _21 = _2.f1;
    _19 = _2.f0;
    _11 = T1_RefSlice { f0: _19, f1: _21 };
    _10 = _4;
    _5 = f189_write(_8, _10, _11);
    _13 = _5.f0;
    _12 = _13 > 0u32;
    if _12 {
        _16 = _1;
        _17 = _5.f1;
        _15 = _0;
        _18 = f81_grew(_15, _16, _17);
    }
    _3 = _5.f0;
    return _3;
}

/// `core::ops::range::RangeInclusive::impl-Drop::drop<u32, impl core::ops::impl-Drop-for-T<u32>>`
pub unsafe fn f46_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    _1 = _0;
    _5 = f190_drop(_1);
    _1 = _0.wrapping_add(4);
    _5 = f190_drop(_1);
    return ();
}

/// `slab::cache::impl-Cache::reclaim`
pub unsafe fn f47_reclaim(mut _0: *mut u8) -> bool {
    let mut _1: bool = rt::zeroed();
    let mut _2: u64 = rt::zeroed();
    let mut _3: T40_Option = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: u32 = rt::zeroed();
    let mut _7: u32 = rt::zeroed();
    let mut _8: u32 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: u32 = rt::zeroed();
    let mut _11: bool = rt::zeroed();
    let mut _12: u32 = rt::zeroed();
    let mut _13: u32 = rt::zeroed();
    let mut _14: bool = rt::zeroed();
    let mut _16: *mut u8 = rt::zeroed();
    let mut _17: u64 = rt::zeroed();
    let mut _21: u32 = rt::zeroed();
    'b0: {
        'b1: {
            _5 = _0.wrapping_add(rt::pick(48, 80));
            _4 = f51_pool(_5);
            _3 = f191_average(_4);
            _21 = rt::Enum::variant_of(&_3);
            match _21 as u32 {
                1 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _2 = rt::field::<_, u64>(&_3, 1, 8);
            break 'b0;
        }
        return false;
    }
    _6 = 0u32;
    'b2: {
        'b3: {
            _7 = _6;
            _9 = _0.wrapping_add(rt::pick(48, 80));
            _8 = f42_slots(_9);
            'b4: {
                'b5: {
                    _10 = _8;
                    'b6: {
                        'l7: loop {
                            _11 = _7 < _10;
                            if _11 {
                                _12 = _7;
                                _13 = _7.wrapping_add(1u32);
                                _7 = _13;
                                _17 = f110_saturating_add(_2, 1u64);
                                _16 = _0;
                                _14 = f77_step(_16, _17);
                                if _14 {
                                    return true;
                                }
                            } else {
                                break 'b6;
                            }
                        }
                    }
                    break 'b4;
                }
            }
            break 'b2;
        }
    }
    _1 = false;
    return _1;
}

/// `alloc::vec::impl-DerefSlice-for-Vec-T-A::deref<slab::cache::Track, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f48_deref(mut _0: *mut u8) -> T29_RefSlice {
    let mut _1: T29_RefSlice = rt::zeroed();
    let mut _2: T29_RefSlice = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T29_RefSlice = rt::zeroed();
    let mut _6: T29_RefSlice = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    _4 = _0;
    _3 = _4;
    _8 = _3.cast::<*mut u8>().read();
    _7 = _8;
    _9 = _3.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _6 = f192_from_raw_parts(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T29_RefSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T29_RefSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T29_RefSlice { f0: _10, f1: _12 };
    return _1;
}

/// `core::slice::impl-RefSlice-a-T::get<slab::cache::Track, usize, impl core::slice::index::impl-SliceIndex-a-T-for-usize<slab::cache::Track>>`
pub unsafe fn f49_get(mut _0: T29_RefSlice, mut _1: usize) -> T28_Option {
    let mut _2: T28_Option = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: T29_RefSlice = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    _3 = _1;
    _7 = _0.f1;
    _5 = _0.f0;
    _4 = T29_RefSlice { f0: _5, f1: _7 };
    _2 = f193_get(_3, _4);
    return _2;
}

/// `slab::arena::impl-Arena::overhead`
pub unsafe fn f50_overhead() -> u64 {
    let mut _0: u64 = rt::zeroed();
    _0 = 96u64;
    return _0;
}

/// `slab::arena::impl-Arena::pool`
pub unsafe fn f51_pool(mut _0: *mut u8) -> *mut u8 {
    let mut _1: *mut u8 = rt::zeroed();
    _1 = _0.wrapping_add(rt::pick(32, 48));
    return _1;
}

/// `slab::policy::impl-Pool::stamp`
pub unsafe fn f52_stamp(mut _0: *mut u8, mut _1: u64) -> u64 {
    let mut _2: u64 = rt::zeroed();
    let mut _3: u64 = rt::zeroed();
    let mut _4: u64 = rt::zeroed();
    _4 = _0.wrapping_add(48).cast::<u64>().read();
    _3 = f76_saturating_mul(_4, 4u64);
    _2 = f110_saturating_add(_3, _1);
    return _2;
}

/// `slab::arena::impl-Arena::begin`
pub unsafe fn f53_begin(mut _0: *mut u8, mut _1: T27_Meta) -> T3_Option {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: T3_Option = rt::zeroed();
    let mut _4: u64 = rt::zeroed();
    let mut _5: u64 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: T74_Weight = rt::zeroed();
    let mut _8: u32 = rt::zeroed();
    let mut _9: T40_Option = rt::zeroed();
    let mut _10: u64 = rt::zeroed();
    let mut _11: T3_Option = rt::zeroed();
    let mut _12: T27_Meta = rt::zeroed();
    let mut _13: T71_Frames = rt::zeroed();
    let mut _14: T72_Vec = rt::zeroed();
    let mut _15: T12_Vec = rt::zeroed();
    let mut _16: T70_Group = rt::zeroed();
    let mut _17: T14_Option = rt::zeroed();
    let mut _18: *mut u8 = rt::zeroed();
    let mut _19: u32 = rt::zeroed();
    let mut _20: T28_Option = rt::zeroed();
    let mut _21: T75_MutSlice = rt::zeroed();
    let mut _22: *mut u8 = rt::zeroed();
    let mut _23: usize = rt::zeroed();
    let mut _24: *mut u8 = rt::zeroed();
    let mut _25: bool = rt::zeroed();
    let mut _26: bool = rt::zeroed();
    let mut _27: bool = rt::zeroed();
    let mut _28: *mut u8 = rt::zeroed();
    let mut _29: bool = rt::zeroed();
    let mut _30: bool = rt::zeroed();
    let mut _32: *mut u8 = rt::zeroed();
    let mut _33: T74_Weight = rt::zeroed();
    let mut _34: T74_Weight = rt::zeroed();
    let mut _35: *mut u8 = rt::zeroed();
    let mut _36: T3_Option = rt::zeroed();
    let mut _37: T70_Group = rt::zeroed();
    let mut _38: T3_Option = rt::zeroed();
    let mut _39: T0_GroupId = rt::zeroed();
    let mut _40: T14_Option = rt::zeroed();
    let mut _41: T35_Result = rt::zeroed();
    let mut _42: usize = rt::zeroed();
    let mut _43: *mut u8 = rt::zeroed();
    let mut _44: u32 = rt::zeroed();
    let mut _45: T3_Option = rt::zeroed();
    let mut _46: bool = rt::zeroed();
    let mut _47: bool = rt::zeroed();
    let mut _49: *mut u8 = rt::zeroed();
    let mut _50: T74_Weight = rt::zeroed();
    let mut _51: T74_Weight = rt::zeroed();
    let mut _52: *mut u8 = rt::zeroed();
    let mut _53: T3_Option = rt::zeroed();
    let mut _54: *mut u8 = rt::zeroed();
    let mut _55: () = rt::zeroed();
    let mut _56: T70_Group = rt::zeroed();
    let mut _57: T0_GroupId = rt::zeroed();
    let mut _58: *mut u8 = rt::zeroed();
    let mut _61: u32 = rt::zeroed();
    let mut _62: () = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T27_Meta>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<T27_Meta>().write(_1);
        {
            let mut storage = core::mem::MaybeUninit::<T70_Group>::uninit();
            _6 = (&raw mut storage).cast::<u8>();
            _4 = _0.wrapping_add(rt::pick(96, 112)).cast::<u64>().read();
            _9 = f89_checked_add(_4, 1u64);
            _61 = rt::Enum::variant_of(&_9);
            match _61 as u32 {
                1 => {
                    _10 = rt::field::<_, u64>(&_9, 1, 8);
                    _5 = _10;
                }
                0 => {
                    _11 = T3_Option::v0();
                    return _11;
                }
                _ => {
                    rt::unreachable();
                }
            }
            _12 = _2.cast::<T27_Meta>().read();
            _14 = f194_new();
            _15 = f88_new();
            _13 = T71_Frames { f0: _14, f1: _15 };
            _16 = T70_Group { f0: _4, f1: true, f2: _12, f3: _13 };
            _6.cast::<T70_Group>().write(_16);
            _7 = T74_Weight { f0: 0u64, f1: 0u64, f2: 0u64, f3: 0u64 };
            'b0: {
                'b1: {
                    _18 = _0.wrapping_add(rt::pick(12, 24));
                    _17 = f90_pop(_18);
                    _61 = rt::Enum::variant_of(&_17);
                    match _61 as u32 {
                        1 => {
                        }
                        _ => {
                            break 'b1;
                        }
                    }
                    _19 = rt::field::<_, u32>(&_17, 1, 4);
                    'b2: {
                        'b3: {
                            _22 = _0;
                            _21 = f195_deref_mut(_22);
                            _23 = _19 as usize;
                            _20 = f196_get_mut(_21, _23);
                            _61 = rt::Enum::variant_of(&_20);
                            match _61 as u32 {
                                1 => {
                                }
                                _ => {
                                    break 'b3;
                                }
                            }
                            _24 = rt::field::<_, *mut u8>(&_20, 1, 0);
                            'b4: {
                                'b5: {
                                    _27 = _24.wrapping_add(8).cast::<bool>().read();
                                    _25 = !_27;
                                    if _25 {
                                    } else {
                                        break 'b5;
                                    }
                                    _28 = _24.wrapping_add(48);
                                    _26 = f197_is_empty(_28);
                                    if _26 {
                                    } else {
                                        break 'b5;
                                    }
                                    _33 = _7;
                                    _35 = _2;
                                    _34 = f198_weight(_35);
                                    _32 = _0.wrapping_add(rt::pick(32, 48));
                                    _30 = f199_change(_32, _33, _34);
                                    _29 = !_30;
                                    if _29 {
                                        _36 = T3_Option::v0();
                                        _58 = _6;
                                        _62 = f200_drop(_58);
                                        return _36;
                                    }
                                    _37 = _6.cast::<T70_Group>().read();
                                    _58 = _24;
                                    _62 = f200_drop(_58);
                                    _58.cast::<T70_Group>().write(_37);
                                    _0.wrapping_add(rt::pick(96, 112)).cast::<u64>().write(_5);
                                    _39 = T0_GroupId { f0: _19, f1: _4 };
                                    _38 = T3_Option::v1(_39);
                                    return _38;
                                }
                            }
                            break 'b2;
                        }
                    }
                    break 'b0;
                }
            }
            _43 = _0;
            _42 = f186_len(_43);
            _41 = f80_try_from(_42);
            _40 = f84_ok(_41);
            _61 = rt::Enum::variant_of(&_40);
            match _61 as u32 {
                1 => {
                    _44 = rt::field::<_, u32>(&_40, 1, 4);
                    _8 = _44;
                }
                0 => {
                    _45 = T3_Option::v0();
                    _58 = _6;
                    _62 = f200_drop(_58);
                    return _45;
                }
                _ => {
                    rt::unreachable();
                }
            }
            _50 = _7;
            _52 = _2;
            _51 = f198_weight(_52);
            _49 = _0.wrapping_add(rt::pick(32, 48));
            _47 = f199_change(_49, _50, _51);
            _46 = !_47;
            if _46 {
                _53 = T3_Option::v0();
                _58 = _6;
                _62 = f200_drop(_58);
                return _53;
            }
            _54 = _0;
            _56 = _6.cast::<T70_Group>().read();
            _55 = f201_push(_54, _56);
            _0.wrapping_add(rt::pick(96, 112)).cast::<u64>().write(_5);
            _57 = T0_GroupId { f0: _8, f1: _4 };
            _3 = T3_Option::v1(_57);
        }
        return _3;
    }
    rt::unreachable()
}

/// `alloc::vec::impl-DerefSliceMut-for-Vec-T-A::deref_mut<slab::cache::Track, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f54_deref_mut(mut _0: *mut u8) -> T30_MutSlice {
    let mut _1: T30_MutSlice = rt::zeroed();
    let mut _2: T30_MutSlice = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T30_MutSlice = rt::zeroed();
    let mut _6: T30_MutSlice = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    _4 = _0;
    _3 = _4;
    _8 = _3.cast::<*mut u8>().read();
    _7 = _8;
    _9 = _3.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _6 = f202_from_raw_parts_mut(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T30_MutSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T30_MutSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T30_MutSlice { f0: _10, f1: _12 };
    return _1;
}

/// `core::slice::impl-MutSlice-a-T::get_mut<slab::cache::Track, usize, impl core::slice::index::impl-SliceIndex-a-mut-T-for-usize<slab::cache::Track>>`
pub unsafe fn f55_get_mut(mut _0: T30_MutSlice, mut _1: usize) -> T28_Option {
    let mut _2: T28_Option = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: T30_MutSlice = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    _3 = _1;
    _7 = _0.f1;
    _5 = _0.f0;
    _4 = T30_MutSlice { f0: _5, f1: _7 };
    _2 = f203_get(_3, _4);
    return _2;
}

/// `core::option::impl-Option-T::replace<slab::arena::GroupId>`
pub unsafe fn f56_replace(mut _0: *mut u8, mut _1: T0_GroupId) -> T3_Option {
    let mut _2: T3_Option = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T3_Option = rt::zeroed();
    _5 = T3_Option::v1(_1);
    _4 = _0;
    _2 = f204_replace(_4, _5);
    return _2;
}

/// `std::collections::vec_deque::impl-VecDeque-T::push_back<slab::arena::GroupId>`
pub unsafe fn f57_push_back(mut _0: *mut u8, mut _1: T0_GroupId) -> () {
    let mut _2: usize = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: () = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _14: () = rt::zeroed();
    _3 = _0;
    _4 = _0.wrapping_add(rt::pick(8, 16));
    _5 = _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
    _6 = f205_make_room(_3, _4, _5, 1usize);
    _8 = _0;
    _7 = f206_capacity(_8);
    _9 = _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _10 = _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
    _2 = f207_position(_7, _9, _10);
    _11 = _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
    _12 = rt::Int::add(_11, 1usize);
    _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().write(_12);
    _13 = _0;
    _14 = f208_put(_13, _2, _1);
    return ();
}

/// `slab::arena::impl-Arena::meta`
pub unsafe fn f58_meta(mut _0: *mut u8, mut _1: T0_GroupId) -> T31_Option {
    let mut _2: T31_Option = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: T28_Option = rt::zeroed();
    let mut _5: T76_RefSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: u32 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: T31_Option = rt::zeroed();
    let mut _11: bool = rt::zeroed();
    let mut _12: bool = rt::zeroed();
    let mut _13: u64 = rt::zeroed();
    let mut _14: u64 = rt::zeroed();
    let mut _15: T27_Meta = rt::zeroed();
    let mut _19: u32 = rt::zeroed();
    _6 = _0;
    _5 = f209_deref(_6);
    _8 = _1.f0;
    _7 = _8 as usize;
    _4 = f210_get(_5, _7);
    _19 = rt::Enum::variant_of(&_4);
    match _19 as u32 {
        1 => {
            _9 = rt::field::<_, *mut u8>(&_4, 1, 0);
            _3 = _9;
        }
        0 => {
            _10 = T31_Option::v0();
            return _10;
        }
        _ => {
            rt::unreachable();
        }
    }
    'b0: {
        'b1: {
            _11 = _3.wrapping_add(8).cast::<bool>().read();
            if _11 {
            } else {
                break 'b1;
            }
            _13 = _3.cast::<u64>().read();
            _14 = _1.f1;
            _12 = _13 == _14;
            if _12 {
            } else {
                break 'b1;
            }
            _15 = _3.wrapping_add(16).cast::<T27_Meta>().read();
            _2 = T31_Option::v1(_15);
            break 'b0;
        }
        _2 = T31_Option::v0();
    }
    return _2;
}

/// `slab::arena::impl-Arena::set`
pub unsafe fn f59_set(mut _0: *mut u8, mut _1: T0_GroupId, mut _2: T27_Meta) -> bool {
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: T28_Option = rt::zeroed();
    let mut _7: T75_MutSlice = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: u32 = rt::zeroed();
    let mut _11: bool = rt::zeroed();
    let mut _12: bool = rt::zeroed();
    let mut _13: bool = rt::zeroed();
    let mut _14: u64 = rt::zeroed();
    let mut _15: u64 = rt::zeroed();
    let mut _16: bool = rt::zeroed();
    let mut _17: bool = rt::zeroed();
    let mut _19: *mut u8 = rt::zeroed();
    let mut _20: T74_Weight = rt::zeroed();
    let mut _21: *mut u8 = rt::zeroed();
    let mut _22: T74_Weight = rt::zeroed();
    let mut _23: *mut u8 = rt::zeroed();
    let mut _24: T27_Meta = rt::zeroed();
    let mut _28: u32 = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T27_Meta>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        _3.cast::<T27_Meta>().write(_2);
        'b0: {
            'b1: {
                _8 = _0;
                _7 = f195_deref_mut(_8);
                _10 = _1.f0;
                _9 = _10 as usize;
                _6 = f196_get_mut(_7, _9);
                _28 = rt::Enum::variant_of(&_6);
                match _28 as u32 {
                    1 => {
                    }
                    _ => {
                        break 'b1;
                    }
                }
                _5 = rt::field::<_, *mut u8>(&_6, 1, 0);
                break 'b0;
            }
            return false;
        }
        'b2: {
            'b3: {
                'b4: {
                    'b5: {
                        _13 = _5.wrapping_add(8).cast::<bool>().read();
                        _11 = !_13;
                        if _11 {
                        } else {
                            break 'b5;
                        }
                        break 'b4;
                    }
                    _14 = _5.cast::<u64>().read();
                    _15 = _1.f1;
                    _12 = _14 != _15;
                    if _12 {
                    } else {
                        break 'b3;
                    }
                }
                return false;
            }
        }
        _21 = _5.wrapping_add(16);
        _20 = f198_weight(_21);
        _23 = _3;
        _22 = f198_weight(_23);
        _19 = _0.wrapping_add(rt::pick(32, 48));
        _17 = f199_change(_19, _20, _22);
        _16 = !_17;
        if _16 {
            return false;
        }
        _24 = _3.cast::<T27_Meta>().read();
        _5.wrapping_add(16).cast::<T27_Meta>().write(_24);
        _4 = true;
        return _4;
    }
    rt::unreachable()
}

/// `slab::cache::impl-Cache::forget`
pub unsafe fn f60_forget(mut _0: *mut u8, mut _1: u32) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T28_Option = rt::zeroed();
    let mut _6: T30_MutSlice = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _9: bool = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _14: T33_VecDeque = rt::zeroed();
    let mut _15: T33_VecDeque = rt::zeroed();
    let mut _16: T33_VecDeque = rt::zeroed();
    let mut _17: T3_Option = rt::zeroed();
    let mut _18: *mut u8 = rt::zeroed();
    let mut _19: T0_GroupId = rt::zeroed();
    let mut _20: bool = rt::zeroed();
    let mut _21: *mut u8 = rt::zeroed();
    let mut _22: *mut u8 = rt::zeroed();
    let mut _23: *mut u8 = rt::zeroed();
    let mut _24: T31_Option = rt::zeroed();
    let mut _25: *mut u8 = rt::zeroed();
    let mut _26: () = rt::zeroed();
    let mut _27: T28_Option = rt::zeroed();
    let mut _28: T30_MutSlice = rt::zeroed();
    let mut _29: *mut u8 = rt::zeroed();
    let mut _30: usize = rt::zeroed();
    let mut _31: *mut u8 = rt::zeroed();
    let mut _32: usize = rt::zeroed();
    let mut _33: usize = rt::zeroed();
    let mut _34: usize = rt::zeroed();
    let mut _35: *mut u8 = rt::zeroed();
    let mut _36: T33_VecDeque = rt::zeroed();
    let mut _37: bool = rt::zeroed();
    let mut _38: *mut u8 = rt::zeroed();
    let mut _41: u32 = rt::zeroed();
    let mut _42: () = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T33_VecDeque>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T33_VecDeque>::uninit();
            _4 = (&raw mut storage).cast::<u8>();
            _37 = false;
            'b0: {
                'b1: {
                    _7 = _0.wrapping_add(rt::pick(160, 208));
                    _6 = f54_deref_mut(_7);
                    _8 = _1 as usize;
                    _5 = f55_get_mut(_6, _8);
                    _41 = rt::Enum::variant_of(&_5);
                    match _41 as u32 {
                        1 => {
                        }
                        _ => {
                            break 'b1;
                        }
                    }
                    _2 = rt::field::<_, *mut u8>(&_5, 1, 0);
                    break 'b0;
                }
                return ();
            }
            _11 = _2.wrapping_add(40);
            _10 = f211_len(_11);
            _12 = _2.wrapping_add(rt::pick(56, 72)).cast::<usize>().read();
            _9 = _10 < _12;
            if _9 {
                return ();
            }
            _13 = _2.wrapping_add(40);
            _14 = f68_new();
            _15 = f69_replace(_13, _14);
            _3.cast::<T33_VecDeque>().write(_15);
            _16 = f68_new();
            _4.cast::<T33_VecDeque>().write(_16);
            _37 = true;
            'b2: {
                'l3: loop {
                    'b4: {
                        'b5: {
                            _18 = _3;
                            _17 = f70_pop_front(_18);
                            _41 = rt::Enum::variant_of(&_17);
                            match _41 as u32 {
                                1 => {
                                }
                                _ => {
                                    break 'b5;
                                }
                            }
                            _19 = rt::field::<_, T0_GroupId>(&_17, 1, 8);
                            {
                                let mut storage = core::mem::MaybeUninit::<T31_Option>::uninit();
                                _22 = (&raw mut storage).cast::<u8>();
                                _23 = _0.wrapping_add(rt::pick(48, 80));
                                _24 = f58_meta(_23, _19);
                                _22.cast::<T31_Option>().write(_24);
                                _21 = _22;
                                _20 = f74_is_some(_21);
                            }
                            if _20 {
                                _25 = _4;
                                _26 = f57_push_back(_25, _19);
                            }
                            break 'b4;
                        }
                        break 'b2;
                    }
                }
            }
            'b6: {
                'b7: {
                    _29 = _0.wrapping_add(rt::pick(160, 208));
                    _28 = f54_deref_mut(_29);
                    _30 = _1 as usize;
                    _27 = f55_get_mut(_28, _30);
                    _41 = rt::Enum::variant_of(&_27);
                    match _41 as u32 {
                        1 => {
                        }
                        _ => {
                            break 'b7;
                        }
                    }
                    _31 = rt::field::<_, *mut u8>(&_27, 1, 0);
                    _35 = _4;
                    _34 = f211_len(_35);
                    _33 = f212_saturating_mul(_34, 2usize);
                    _32 = f213_max(_33, 16usize);
                    _31.wrapping_add(rt::pick(56, 72)).cast::<usize>().write(_32);
                    _36 = _4.cast::<T33_VecDeque>().read();
                    _37 = false;
                    _38 = _31.wrapping_add(40);
                    _42 = f73_drop(_38);
                    _38.cast::<T33_VecDeque>().write(_36);
                    break 'b6;
                }
            }
            if _37 {
                _38 = _4;
                _42 = f73_drop(_38);
            }
            _37 = false;
            _38 = _3;
            _42 = f73_drop(_38);
        }
    }
    return ();
}

/// `slab::cache::impl-Cache::wrote`
pub unsafe fn f61_wrote(mut _0: *mut u8, mut _1: u32, mut _2: u64) -> u64 {
    let mut _3: u64 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T28_Option = rt::zeroed();
    let mut _6: T30_MutSlice = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _9: u64 = rt::zeroed();
    let mut _10: u64 = rt::zeroed();
    let mut _14: u32 = rt::zeroed();
    'b0: {
        'b1: {
            _7 = _0.wrapping_add(rt::pick(160, 208));
            _6 = f54_deref_mut(_7);
            _8 = _1 as usize;
            _5 = f55_get_mut(_6, _8);
            _14 = rt::Enum::variant_of(&_5);
            match _14 as u32 {
                1 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _4 = rt::field::<_, *mut u8>(&_5, 1, 0);
            break 'b0;
        }
        return 0u64;
    }
    _10 = _4.wrapping_add(rt::pick(72, 88)).cast::<u64>().read();
    _9 = f110_saturating_add(_10, _2);
    _4.wrapping_add(rt::pick(72, 88)).cast::<u64>().write(_9);
    _3 = _4.wrapping_add(rt::pick(72, 88)).cast::<u64>().read();
    return _3;
}

/// `slab::cache::impl-Cache::settle`
pub unsafe fn f62_settle(mut _0: *mut u8, mut _1: u32) -> () {
    let mut _2: bool = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: u64 = rt::zeroed();
    let mut _5: u64 = rt::zeroed();
    let mut _6: u64 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: T28_Option = rt::zeroed();
    let mut _9: T30_MutSlice = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    let mut _15: u64 = rt::zeroed();
    let mut _16: T41_Payment = rt::zeroed();
    let mut _18: *mut u8 = rt::zeroed();
    let mut _19: usize = rt::zeroed();
    let mut _20: u64 = rt::zeroed();
    let mut _21: T28_Option = rt::zeroed();
    let mut _22: T30_MutSlice = rt::zeroed();
    let mut _23: *mut u8 = rt::zeroed();
    let mut _24: usize = rt::zeroed();
    let mut _25: *mut u8 = rt::zeroed();
    let mut _29: u32 = rt::zeroed();
    _7 = _0;
    _2 = f214_is_stale(_7, _1);
    'b0: {
        'b1: {
            _10 = _0.wrapping_add(rt::pick(160, 208));
            _9 = f54_deref_mut(_10);
            _11 = _1 as usize;
            _8 = f55_get_mut(_9, _11);
            _29 = rt::Enum::variant_of(&_8);
            match _29 as u32 {
                1 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _3 = rt::field::<_, *mut u8>(&_8, 1, 0);
            break 'b0;
        }
        return ();
    }
    _12 = _3.wrapping_add(rt::pick(72, 88));
    _4 = f215_replace(_12, 0u64);
    _14 = _0.wrapping_add(rt::pick(48, 80));
    _13 = f51_pool(_14);
    _15 = _3.wrapping_add(rt::pick(64, 80)).cast::<u64>().read();
    _5 = f216_owed(_13, _15, _4, _2);
    _19 = _1 as usize;
    _20 = f76_saturating_mul(_4, 2u64);
    _18 = _0;
    _16 = f102_pay(_18, _19, _5, _20, false);
    _6 = _16.f0;
    'b2: {
        'b3: {
            _23 = _0.wrapping_add(rt::pick(160, 208));
            _22 = f54_deref_mut(_23);
            _24 = _1 as usize;
            _21 = f55_get_mut(_22, _24);
            _29 = rt::Enum::variant_of(&_21);
            match _29 as u32 {
                1 => {
                }
                _ => {
                    break 'b3;
                }
            }
            _25 = rt::field::<_, *mut u8>(&_21, 1, 0);
            _25.wrapping_add(rt::pick(64, 80)).cast::<u64>().write(_6);
            break 'b2;
        }
    }
    return ();
}

/// `slab::arena::impl-Arena::frames`
pub unsafe fn f63_frames(mut _0: *mut u8, mut _1: T0_GroupId) -> T28_Option {
    let mut _2: T28_Option = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: T28_Option = rt::zeroed();
    let mut _5: T76_RefSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: u32 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: T28_Option = rt::zeroed();
    let mut _11: bool = rt::zeroed();
    let mut _12: bool = rt::zeroed();
    let mut _13: u64 = rt::zeroed();
    let mut _14: u64 = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _19: u32 = rt::zeroed();
    _6 = _0;
    _5 = f209_deref(_6);
    _8 = _1.f0;
    _7 = _8 as usize;
    _4 = f210_get(_5, _7);
    _19 = rt::Enum::variant_of(&_4);
    match _19 as u32 {
        1 => {
            _9 = rt::field::<_, *mut u8>(&_4, 1, 0);
            _3 = _9;
        }
        0 => {
            _10 = T28_Option::v0();
            return _10;
        }
        _ => {
            rt::unreachable();
        }
    }
    'b0: {
        'b1: {
            _11 = _3.wrapping_add(8).cast::<bool>().read();
            if _11 {
            } else {
                break 'b1;
            }
            _13 = _3.cast::<u64>().read();
            _14 = _1.f1;
            _12 = _13 == _14;
            if _12 {
            } else {
                break 'b1;
            }
            _15 = _3.wrapping_add(48);
            _2 = T28_Option::v1(_15);
            break 'b0;
        }
        _2 = T28_Option::v0();
    }
    return _2;
}

/// `alloc::vec::impl-DerefSlice-for-Vec-T-A::deref<slab::store::SliceRef, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f64_deref(mut _0: *mut u8) -> T32_RefSlice {
    let mut _1: T32_RefSlice = rt::zeroed();
    let mut _2: T32_RefSlice = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T32_RefSlice = rt::zeroed();
    let mut _6: T32_RefSlice = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    _4 = _0;
    _3 = _4;
    _8 = _3.cast::<*mut u8>().read();
    _7 = _8;
    _9 = _3.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _6 = f217_from_raw_parts(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T32_RefSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T32_RefSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T32_RefSlice { f0: _10, f1: _12 };
    return _1;
}

/// `core::slice::impl-RefSlice-a-T::get<slab::store::SliceRef, usize, impl core::slice::index::impl-SliceIndex-a-T-for-usize<slab::store::SliceRef>>`
pub unsafe fn f65_get(mut _0: T32_RefSlice, mut _1: usize) -> T28_Option {
    let mut _2: T28_Option = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: T32_RefSlice = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    _3 = _1;
    _7 = _0.f1;
    _5 = _0.f0;
    _4 = T32_RefSlice { f0: _5, f1: _7 };
    _2 = f218_get(_3, _4);
    return _2;
}

/// `alloc::vec::impl-Vec-T-A::push<u32, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f66_push(mut _0: *mut u8, mut _1: u32) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: bool = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _14: () = rt::zeroed();
    let mut _15: usize = rt::zeroed();
    _3 = _0;
    _2 = _3;
    _4 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _6 = _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
    _5 = _4 == _6;
    if _5 {
        _8 = size_of::<u32>();
        _7 = f219_doubled(_4, _8);
        _10 = _0.wrapping_add(rt::pick(12, 24));
        _11 = _2.cast::<*mut u8>().read();
        _9 = f220_grow_to(_10, _11, _4, _7);
        _2.cast::<*mut u8>().write(_9);
        _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().write(_7);
    }
    _13 = _2.cast::<*mut u8>().read();
    _12 = f221_slot(_13, _4);
    _12.cast::<u32>().write(_1);
    _14 = ();
    _15 = rt::Int::add(_4, 1usize);
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_15);
    return ();
}

/// `core::option::impl-Option-T::take<slab::arena::GroupId>`
pub unsafe fn f67_take(mut _0: *mut u8) -> T3_Option {
    let mut _1: T3_Option = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: T3_Option = rt::zeroed();
    _4 = T3_Option::v0();
    _3 = _0;
    _1 = f204_replace(_3, _4);
    return _1;
}

/// `std::collections::vec_deque::impl-VecDeque-T::new<slab::arena::GroupId>`
pub unsafe fn f68_new() -> T33_VecDeque {
    let mut _0: T33_VecDeque = rt::zeroed();
    let mut _1: T34_Slots = rt::zeroed();
    _1 = f222_new();
    _0 = T33_VecDeque { f0: _1, f1: 0usize, f2: 0usize };
    return _0;
}

/// `core::mem::replace<std::collections::vec_deque::VecDeque<slab::arena::GroupId>>`
pub unsafe fn f69_replace(mut _0: *mut u8, mut _1: T33_VecDeque) -> T33_VecDeque {
    let mut _2: T33_VecDeque = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: T33_VecDeque = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: () = rt::zeroed();
    _3 = _0;
    _5 = _3;
    _4 = _5.cast::<T33_VecDeque>().read();
    _3.cast::<T33_VecDeque>().write(_1);
    _6 = ();
    _2 = _4;
    return _2;
}

/// `std::collections::vec_deque::impl-VecDeque-T::pop_front<slab::arena::GroupId>`
pub unsafe fn f70_pop_front(mut _0: *mut u8) -> T3_Option {
    let mut _1: T3_Option = rt::zeroed();
    let mut _2: usize = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T3_Option = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    let mut _11: T0_GroupId = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    _4 = _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
    _3 = _4 == 0usize;
    if _3 {
        _5 = T3_Option::v0();
        return _5;
    }
    _2 = _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _8 = _0;
    _7 = f206_capacity(_8);
    _6 = f223_next(_7, _2);
    _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_6);
    _9 = _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
    _10 = rt::Int::sub(_9, 1usize);
    _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().write(_10);
    _12 = _0;
    _11 = f224_take(_12, _2);
    _1 = T3_Option::v1(_11);
    return _1;
}

/// `slab::arena::impl-GroupId::slot`
pub unsafe fn f71_slot(mut _0: *mut u8) -> u32 {
    let mut _1: u32 = rt::zeroed();
    _1 = _0.wrapping_add(8).cast::<u32>().read();
    return _1;
}

/// `slab::cache::impl-Cache::evict`
pub unsafe fn f72_evict(mut _0: *mut u8, mut _1: u32) -> u64 {
    let mut _2: u64 = rt::zeroed();
    let mut _3: T77_Taken = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T78_Option = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: T72_Vec = rt::zeroed();
    let mut _8: T22_Option = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: T23_SliceRef = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: () = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _16: u32 = rt::zeroed();
    let mut _17: () = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T72_Vec>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        'b0: {
            'b1: {
                _6 = _0.wrapping_add(rt::pick(48, 80));
                _5 = f225_take(_6, _1);
                _16 = rt::Enum::variant_of(&_5);
                match _16 as u32 {
                    1 => {
                    }
                    _ => {
                        break 'b1;
                    }
                }
                _3 = rt::field::<_, T77_Taken>(&_5, 1, 0);
                break 'b0;
            }
            return 0u64;
        }
        _7 = _3.f1;
        _4.cast::<T72_Vec>().write(_7);
        'b2: {
            'l3: loop {
                'b4: {
                    'b5: {
                        _9 = _4;
                        _8 = f226_pop(_9);
                        _16 = rt::Enum::variant_of(&_8);
                        match _16 as u32 {
                            1 => {
                            }
                            _ => {
                                break 'b5;
                            }
                        }
                        _10 = rt::field::<_, T23_SliceRef>(&_8, 1, 4);
                        _11 = _0;
                        _12 = f31_release(_11, _10);
                        break 'b4;
                    }
                    break 'b2;
                }
            }
        }
        _2 = _3.f0;
        _13 = _4;
        _17 = f227_drop(_13);
    }
    return _2;
}

/// `std::collections::vec_deque::impl-Drop-for-VecDeque-T::drop<slab::arena::GroupId, impl core::ops::impl-Drop-for-T<slab::arena::GroupId>>`
pub unsafe fn f73_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: () = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _8: () = rt::zeroed();
    _1 = _0;
    _2 = _1;
    _3 = f228_clear(_2);
    _4 = _0;
    _8 = f229_drop(_4);
    return ();
}

/// `core::option::impl-Option-T::is_some<slab::arena::Meta>`
pub unsafe fn f74_is_some(mut _0: *mut u8) -> bool {
    let mut _1: bool = rt::zeroed();
    let mut _5: u32 = rt::zeroed();
    _5 = <T31_Option as rt::Enum>::variant(_0);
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

/// `core::cmp::impl-u32::min`
pub unsafe fn f75_min(mut _0: u32, mut _1: u32) -> u32 {
    let mut _2: u32 = rt::zeroed();
    _2 = Ord::min(_0, _1);
    return _2;
}

/// `core::num::unsigned::arithmetic::impl-u64::saturating_mul`
pub unsafe fn f76_saturating_mul(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64 = rt::zeroed();
    _2 = _0.saturating_mul(_1);
    return _2;
}

/// `slab::cache::impl-Cache::step`
pub unsafe fn f77_step(mut _0: *mut u8, mut _1: u64) -> bool {
    let mut _2: bool = rt::zeroed();
    let mut _3: u32 = rt::zeroed();
    let mut _4: T27_Meta = rt::zeroed();
    let mut _5: bool = rt::zeroed();
    let mut _6: u32 = rt::zeroed();
    let mut _7: u32 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: u32 = rt::zeroed();
    let mut _10: T31_Option = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: bool = rt::zeroed();
    let mut _13: bool = rt::zeroed();
    let mut _14: u64 = rt::zeroed();
    let mut _15: u64 = rt::zeroed();
    let mut _16: *mut u8 = rt::zeroed();
    let mut _20: u32 = rt::zeroed();
    _6 = _0.wrapping_add(rt::pick(192, 264)).cast::<u32>().read();
    _8 = _0.wrapping_add(rt::pick(48, 80));
    _7 = f42_slots(_8);
    _5 = _6 < _7;
    if _5 {
        _3 = _0.wrapping_add(rt::pick(192, 264)).cast::<u32>().read();
    } else {
        _3 = 0u32;
    }
    _9 = f147_saturating_add(_3, 1u32);
    _0.wrapping_add(rt::pick(192, 264)).cast::<u32>().write(_9);
    'b0: {
        'b1: {
            _11 = _0.wrapping_add(rt::pick(48, 80));
            _10 = f230_at(_11, _3);
            _20 = rt::Enum::variant_of(&_10);
            match _20 as u32 {
                1 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _4 = rt::field::<_, T27_Meta>(&_10, 1, 0);
            break 'b0;
        }
        return false;
    }
    'b2: {
        'b3: {
            _14 = _4.f5;
            _12 = _14 < _1;
            if _12 {
            } else {
                break 'b3;
            }
            _16 = _0;
            _15 = f72_evict(_16, _3);
            _13 = _15 > 0u64;
            if _13 {
            } else {
                break 'b3;
            }
            _2 = true;
            break 'b2;
        }
        _2 = false;
    }
    return _2;
}

/// `slab::arena::impl-Arena::frames_mut`
pub unsafe fn f78_frames_mut(mut _0: *mut u8, mut _1: T0_GroupId) -> T28_Option {
    let mut _2: T28_Option = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: T28_Option = rt::zeroed();
    let mut _5: T75_MutSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: u32 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: T28_Option = rt::zeroed();
    let mut _11: bool = rt::zeroed();
    let mut _12: bool = rt::zeroed();
    let mut _13: u64 = rt::zeroed();
    let mut _14: u64 = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _19: u32 = rt::zeroed();
    _6 = _0;
    _5 = f195_deref_mut(_6);
    _8 = _1.f0;
    _7 = _8 as usize;
    _4 = f196_get_mut(_5, _7);
    _19 = rt::Enum::variant_of(&_4);
    match _19 as u32 {
        1 => {
            _9 = rt::field::<_, *mut u8>(&_4, 1, 0);
            _3 = _9;
        }
        0 => {
            _10 = T28_Option::v0();
            return _10;
        }
        _ => {
            rt::unreachable();
        }
    }
    'b0: {
        'b1: {
            _11 = _3.wrapping_add(8).cast::<bool>().read();
            if _11 {
            } else {
                break 'b1;
            }
            _13 = _3.cast::<u64>().read();
            _14 = _1.f1;
            _12 = _13 == _14;
            if _12 {
            } else {
                break 'b1;
            }
            _15 = _3.wrapping_add(48);
            _2 = T28_Option::v1(_15);
            break 'b0;
        }
        _2 = T28_Option::v0();
    }
    return _2;
}

/// `alloc::vec::impl-Vec-T-A-2::len<slab::store::SliceRef, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f79_len(mut _0: *mut u8) -> usize {
    let mut _1: usize = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    _3 = _0;
    _2 = _3;
    _1 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    return _1;
}

/// `core::convert::fallible::impl-TryFrom-usize-for-u32::try_from`
pub unsafe fn f80_try_from(mut _0: usize) -> T35_Result {
    let mut _1: T35_Result = rt::zeroed();
    let mut _2: u32 = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: T36_TryFromIntError = rt::zeroed();
    _2 = _0 as u32;
    _5 = _2 as usize;
    _4 = _5 == _0;
    _3 = _4 & true;
    if _3 {
        _1 = T35_Result::v0(_2);
    } else {
        _6 = f231_overflow(_0);
        _1 = T35_Result::v1(_6);
    }
    return _1;
}

/// `slab::cache::impl-Cache::grew`
pub unsafe fn f81_grew(mut _0: *mut u8, mut _1: T0_GroupId, mut _2: u64) -> () {
    let mut _3: T27_Meta = rt::zeroed();
    let mut _4: u64 = rt::zeroed();
    let mut _5: T31_Option = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: u64 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: u64 = rt::zeroed();
    let mut _11: bool = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _14: T0_GroupId = rt::zeroed();
    let mut _15: T27_Meta = rt::zeroed();
    let mut _16: u64 = rt::zeroed();
    let mut _17: u64 = rt::zeroed();
    let mut _18: u32 = rt::zeroed();
    let mut _19: bool = rt::zeroed();
    let mut _20: bool = rt::zeroed();
    let mut _21: u32 = rt::zeroed();
    let mut _22: bool = rt::zeroed();
    let mut _23: bool = rt::zeroed();
    let mut _24: bool = rt::zeroed();
    let mut _25: u64 = rt::zeroed();
    let mut _27: *mut u8 = rt::zeroed();
    let mut _28: u32 = rt::zeroed();
    let mut _30: *mut u8 = rt::zeroed();
    let mut _31: u32 = rt::zeroed();
    let mut _32: () = rt::zeroed();
    let mut _36: u32 = rt::zeroed();
    'b0: {
        'b1: {
            _6 = _0.wrapping_add(rt::pick(48, 80));
            _5 = f58_meta(_6, _1);
            _36 = rt::Enum::variant_of(&_5);
            match _36 as u32 {
                1 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _3 = rt::field::<_, T27_Meta>(&_5, 1, 0);
            break 'b0;
        }
        return ();
    }
    _9 = _0.wrapping_add(rt::pick(48, 80));
    _8 = f51_pool(_9);
    _7 = f52_stamp(_8, 1u64);
    _10 = _3.f5;
    _4 = f103_max(_7, _10);
    _14 = _1;
    _17 = _3.f4;
    _16 = f110_saturating_add(_17, _2);
    _18 = _3.f0;
    _19 = _3.f1;
    _20 = _3.f2;
    _21 = _3.f3;
    _15 = T27_Meta { f0: _18, f1: _19, f2: _20, f3: _21, f4: _16, f5: _4 };
    _13 = _0.wrapping_add(rt::pick(48, 80));
    _11 = f59_set(_13, _14, _15);
    'b2: {
        'b3: {
            _24 = _3.f2;
            _22 = !_24;
            if _22 {
            } else {
                break 'b3;
            }
            _28 = _3.f0;
            _27 = _0;
            _25 = f61_wrote(_27, _28, _2);
            _23 = _25 >= 262144u64;
            if _23 {
            } else {
                break 'b3;
            }
            _31 = _3.f0;
            _30 = _0;
            _32 = f62_settle(_30, _31);
            break 'b2;
        }
    }
    return ();
}

/// `alloc::vec::impl-DerefSlice-for-Vec-T-A::deref<u32, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f82_deref(mut _0: *mut u8) -> T38_RefSlice {
    let mut _1: T38_RefSlice = rt::zeroed();
    let mut _2: T38_RefSlice = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T38_RefSlice = rt::zeroed();
    let mut _6: T38_RefSlice = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    _4 = _0;
    _3 = _4;
    _8 = _3.cast::<*mut u8>().read();
    _7 = _8;
    _9 = _3.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _6 = f232_from_raw_parts(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T38_RefSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T38_RefSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T38_RefSlice { f0: _10, f1: _12 };
    return _1;
}

/// `core::slice::impl-RefSlice-a-T::get<u32, usize, impl core::slice::index::impl-SliceIndex-a-T-for-usize<u32>>`
pub unsafe fn f83_get(mut _0: T38_RefSlice, mut _1: usize) -> T28_Option {
    let mut _2: T28_Option = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: T38_RefSlice = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    _3 = _1;
    _7 = _0.f1;
    _5 = _0.f0;
    _4 = T38_RefSlice { f0: _5, f1: _7 };
    _2 = f233_get(_3, _4);
    return _2;
}

/// `core::result::impl-Result-T-E::ok<u32, core::num::TryFromIntError, impl core::ops::impl-Drop-for-T<core::num::TryFromIntError>>`
pub unsafe fn f84_ok(mut _0: T35_Result) -> T14_Option {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: T14_Option = rt::zeroed();
    let mut _3: u32 = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _8: u32 = rt::zeroed();
    let mut _9: () = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T35_Result>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _4 = false;
        _1.cast::<T35_Result>().write(_0);
        _8 = <T35_Result as rt::Enum>::variant(_1);
        match _8 as u32 {
            0 => {
                _3 = _1.wrapping_add(4).cast::<u32>().read();
                _2 = T14_Option::v1(_3);
            }
            1 => {
                _4 = true;
                _2 = T14_Option::v0();
            }
            _ => {
                rt::unreachable();
            }
        }
        if _4 {
            _5 = _1.wrapping_add(1);
            _9 = f234_drop(_5);
        }
        _4 = false;
        return _2;
    }
    rt::unreachable()
}

/// `slab::policy::impl-Pool::kept`
pub unsafe fn f85_kept(mut _0: *mut u8) -> u64 {
    let mut _1: u64 = rt::zeroed();
    _1 = _0.wrapping_add(32).cast::<u64>().read();
    return _1;
}

/// `slab::arena::impl-Arena::new`
pub unsafe fn f86_new(mut _0: u64) -> T15_Arena {
    let mut _1: T15_Arena = rt::zeroed();
    let mut _2: T16_Vec = rt::zeroed();
    let mut _3: T12_Vec = rt::zeroed();
    let mut _4: T18_Pool = rt::zeroed();
    _2 = f235_new();
    _3 = f88_new();
    _4 = f236_new(_0);
    _1 = T15_Arena { f0: _2, f1: _3, f2: _4, f3: 0u64 };
    return _1;
}

/// `alloc::vec::impl-Vec-T::new<slab::cache::Track>`
pub unsafe fn f87_new() -> T19_Vec {
    let mut _0: T19_Vec = rt::zeroed();
    let mut _1: usize = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T20_Header = rt::zeroed();
    let mut _6: T11_Global = rt::zeroed();
    _1 = f237_dangling_address();
    _4 = core::ptr::without_provenance_mut::<u8>(0usize);
    _3 = _4.with_addr(_1);
    _2 = _3;
    _5 = T20_Header { f0: _2, f1: 0usize, f2: 0usize };
    _6 = T11_Global {  };
    _0 = T19_Vec { f0: _5, f1: _6 };
    return _0;
}

/// `alloc::vec::impl-Vec-T::new<u32>`
pub unsafe fn f88_new() -> T12_Vec {
    let mut _0: T12_Vec = rt::zeroed();
    let mut _1: usize = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T13_Header = rt::zeroed();
    let mut _6: T11_Global = rt::zeroed();
    _1 = f238_dangling_address();
    _4 = core::ptr::without_provenance_mut::<u8>(0usize);
    _3 = _4.with_addr(_1);
    _2 = _3;
    _5 = T13_Header { f0: _2, f1: 0usize, f2: 0usize };
    _6 = T11_Global {  };
    _0 = T12_Vec { f0: _5, f1: _6 };
    return _0;
}

/// `core::num::unsigned::arithmetic::impl-u64::checked_add`
pub unsafe fn f89_checked_add(mut _0: u64, mut _1: u64) -> T40_Option {
    let mut _2: T40_Option = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: u64 = rt::zeroed();
    let mut _5: u64 = rt::zeroed();
    _4 = !_0;
    _3 = _1 > _4;
    if _3 {
        _2 = T40_Option::v0();
    } else {
        _5 = rt::Int::add(_0, _1);
        _2 = T40_Option::v1(_5);
    }
    return _2;
}

/// `alloc::vec::editing::impl-Vec-T-A::pop<u32, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f90_pop(mut _0: *mut u8) -> T14_Option {
    let mut _1: T14_Option = rt::zeroed();
    let mut _2: bool = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T14_Option = rt::zeroed();
    let mut _6: u32 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    _4 = _0;
    _3 = f239_len(_4);
    _2 = _3 == 0usize;
    if _2 {
        _5 = T14_Option::v0();
        return _5;
    }
    _7 = _0;
    _6 = f240_remove_last(_7);
    _1 = T14_Option::v1(_6);
    return _1;
}

/// `slab::cache::Track::impl-Drop::drop`
pub unsafe fn f91_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    _1 = _0.wrapping_add(40);
    _5 = f73_drop(_1);
    return ();
}

/// `alloc::vec::impl-Vec-T-A-2::len<slab::cache::Track, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f92_len(mut _0: *mut u8) -> usize {
    let mut _1: usize = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    _3 = _0;
    _2 = _3;
    _1 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    return _1;
}

/// `alloc::vec::impl-Vec-T-A::push<slab::cache::Track, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f93_push(mut _0: *mut u8, mut _1: T39_Track) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: bool = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _14: () = rt::zeroed();
    let mut _15: usize = rt::zeroed();
    _3 = _0;
    _2 = _3;
    _4 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _6 = _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
    _5 = _4 == _6;
    if _5 {
        _8 = size_of::<T39_Track>();
        _7 = f219_doubled(_4, _8);
        _10 = _0.wrapping_add(rt::pick(12, 24));
        _11 = _2.cast::<*mut u8>().read();
        _9 = f241_grow_to(_10, _11, _4, _7);
        _2.cast::<*mut u8>().write(_9);
        _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().write(_7);
    }
    _13 = _2.cast::<*mut u8>().read();
    _12 = f242_slot(_13, _4);
    _12.cast::<T39_Track>().write(_1);
    _14 = ();
    _15 = rt::Int::add(_4, 1usize);
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_15);
    return ();
}

/// `core::num::unsigned::arithmetic::impl-u32::checked_add`
pub unsafe fn f94_checked_add(mut _0: u32, mut _1: u32) -> T14_Option {
    let mut _2: T14_Option = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: u32 = rt::zeroed();
    let mut _5: u32 = rt::zeroed();
    _4 = !_0;
    _3 = _1 > _4;
    if _3 {
        _2 = T14_Option::v0();
    } else {
        _5 = rt::Int::add(_0, _1);
        _2 = T14_Option::v1(_5);
    }
    return _2;
}

/// `core::slice::impl-RefSlice-a-T-3::len<u8>`
pub unsafe fn f95_len(mut _0: T1_RefSlice) -> usize {
    let mut _1: usize = rt::zeroed();
    _1 = _0.f1;
    return _1;
}

/// `slab::store::impl-StreamSlab::fits`
pub unsafe fn f96_fits(mut _0: *mut u8, mut _1: usize) -> bool {
    let mut _2: bool = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: u32 = rt::zeroed();
    _4 = _0.wrapping_add(rt::pick(40, 64)).cast::<u32>().read();
    _3 = _4 as usize;
    _2 = _1 <= _3;
    return _2;
}

/// `slab::cache::impl-Cache::try_push`
pub unsafe fn f97_try_push(mut _0: *mut u8, mut _1: T0_GroupId, mut _2: T1_RefSlice) -> bool {
    let mut _3: bool = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: u64 = rt::zeroed();
    let mut _6: T28_Option = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: T40_Option = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: T1_RefSlice = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _14: () = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _17: usize = rt::zeroed();
    let mut _18: u32 = rt::zeroed();
    'b0: {
        'b1: {
            _7 = _0.wrapping_add(rt::pick(48, 80));
            _6 = f78_frames_mut(_7, _1);
            _18 = rt::Enum::variant_of(&_6);
            match _18 as u32 {
                1 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _4 = rt::field::<_, *mut u8>(&_6, 1, 0);
            break 'b0;
        }
        return false;
    }
    'b2: {
        'b3: {
            _9 = _0;
            _17 = _2.f1;
            _15 = _2.f0;
            _12 = T1_RefSlice { f0: _15, f1: _17 };
            _11 = _4;
            _8 = f243_write_whole(_9, _11, _12);
            _18 = rt::Enum::variant_of(&_8);
            match _18 as u32 {
                1 => {
                }
                _ => {
                    break 'b3;
                }
            }
            _5 = rt::field::<_, u64>(&_8, 1, 8);
            break 'b2;
        }
        return false;
    }
    _13 = _0;
    _14 = f81_grew(_13, _1, _5);
    _3 = true;
    return _3;
}

/// `slab::arena::impl-Arena::resize`
pub unsafe fn f98_resize(mut _0: *mut u8, mut _1: u64) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: () = rt::zeroed();
    _2 = _0.wrapping_add(rt::pick(32, 48));
    _3 = f244_resize(_2, _1);
    return ();
}

/// `slab::cache::impl-Cache::owes`
pub unsafe fn f99_owes(mut _0: *mut u8) -> u64 {
    let mut _1: u64 = rt::zeroed();
    let mut _2: u64 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: u64 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    _4 = _0.wrapping_add(rt::pick(48, 80));
    _3 = f51_pool(_4);
    _2 = f245_excess(_3);
    _7 = _0.wrapping_add(rt::pick(48, 80));
    _6 = f51_pool(_7);
    _5 = f246_reclaimable(_6);
    _1 = f101_min(_2, _5);
    return _1;
}

/// `core::num::unsigned::dividing::impl-u64::div_ceil`
pub unsafe fn f100_div_ceil(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64 = rt::zeroed();
    let mut _3: u64 = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: u64 = rt::zeroed();
    _3 = f247_div_euclid(_0, _1);
    _5 = rt::Int::mul(_3, _1);
    _4 = _5 == _0;
    if _4 {
        _2 = _3;
    } else {
        _2 = rt::Int::add(_3, 1u64);
    }
    return _2;
}

/// `core::cmp::impl-u64::min`
pub unsafe fn f101_min(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64 = rt::zeroed();
    _2 = Ord::min(_0, _1);
    return _2;
}

/// `slab::cache::impl-Cache::pay`
pub unsafe fn f102_pay(mut _0: *mut u8, mut _1: usize, mut _2: u64, mut _3: u64, mut _4: bool) -> T41_Payment {
    let mut _5: T41_Payment = rt::zeroed();
    let mut _6: u64 = rt::zeroed();
    let mut _7: u64 = rt::zeroed();
    let mut _8: u64 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    let mut _13: T40_Option = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _16: T28_Option = rt::zeroed();
    let mut _17: T30_MutSlice = rt::zeroed();
    let mut _18: *mut u8 = rt::zeroed();
    let mut _19: T41_Payment = rt::zeroed();
    let mut _20: *mut u8 = rt::zeroed();
    let mut _21: T33_VecDeque = rt::zeroed();
    let mut _22: T33_VecDeque = rt::zeroed();
    let mut _23: *mut u8 = rt::zeroed();
    let mut _24: bool = rt::zeroed();
    let mut _25: bool = rt::zeroed();
    let mut _26: bool = rt::zeroed();
    let mut _27: bool = rt::zeroed();
    let mut _28: *mut u8 = rt::zeroed();
    let mut _29: *mut u8 = rt::zeroed();
    let mut _30: u64 = rt::zeroed();
    let mut _31: T3_Option = rt::zeroed();
    let mut _32: *mut u8 = rt::zeroed();
    let mut _33: T0_GroupId = rt::zeroed();
    let mut _34: T31_Option = rt::zeroed();
    let mut _35: *mut u8 = rt::zeroed();
    let mut _36: T0_GroupId = rt::zeroed();
    let mut _37: T27_Meta = rt::zeroed();
    let mut _38: bool = rt::zeroed();
    let mut _39: bool = rt::zeroed();
    let mut _40: *mut u8 = rt::zeroed();
    let mut _41: u64 = rt::zeroed();
    let mut _42: *mut u8 = rt::zeroed();
    let mut _43: () = rt::zeroed();
    let mut _44: T0_GroupId = rt::zeroed();
    let mut _45: bool = rt::zeroed();
    let mut _46: bool = rt::zeroed();
    let mut _47: u64 = rt::zeroed();
    let mut _48: *mut u8 = rt::zeroed();
    let mut _49: () = rt::zeroed();
    let mut _50: T0_GroupId = rt::zeroed();
    let mut _52: *mut u8 = rt::zeroed();
    let mut _53: u32 = rt::zeroed();
    let mut _54: *mut u8 = rt::zeroed();
    let mut _55: u64 = rt::zeroed();
    let mut _56: T28_Option = rt::zeroed();
    let mut _57: T30_MutSlice = rt::zeroed();
    let mut _58: *mut u8 = rt::zeroed();
    let mut _59: *mut u8 = rt::zeroed();
    let mut _60: T33_VecDeque = rt::zeroed();
    let mut _61: bool = rt::zeroed();
    let mut _62: *mut u8 = rt::zeroed();
    let mut _65: u32 = rt::zeroed();
    let mut _66: () = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T33_VecDeque>::uninit();
        _10 = (&raw mut storage).cast::<u8>();
        _61 = false;
        _15 = _0.wrapping_add(rt::pick(48, 80));
        _14 = f51_pool(_15);
        _13 = f191_average(_14);
        _6 = f248_unwrap_or(_13, 0u64);
        _7 = _2;
        _8 = 0u64;
        'b0: {
            'b1: {
                _18 = _0.wrapping_add(rt::pick(160, 208));
                _17 = f54_deref_mut(_18);
                _16 = f55_get_mut(_17, _1);
                _65 = rt::Enum::variant_of(&_16);
                match _65 as u32 {
                    1 => {
                    }
                    _ => {
                        break 'b1;
                    }
                }
                _9 = rt::field::<_, *mut u8>(&_16, 1, 0);
                break 'b0;
            }
            _19 = T41_Payment { f0: _7, f1: _8 };
            return _19;
        }
        _20 = _9.wrapping_add(40);
        _21 = f68_new();
        _22 = f69_replace(_20, _21);
        _10.cast::<T33_VecDeque>().write(_22);
        _61 = true;
        _23 = _10;
        _11 = f211_len(_23);
        if _4 {
            _12 = _11;
        } else {
            _12 = 4usize;
        }
        'b2: {
            'l3: loop {
                'b4: {
                    'b5: {
                        _24 = _11 > 0usize;
                        if _24 {
                        } else {
                            break 'b5;
                        }
                        _25 = _7 > 0u64;
                        if _25 {
                        } else {
                            break 'b5;
                        }
                        _26 = _8 < _3;
                        if _26 {
                        } else {
                            break 'b5;
                        }
                        _27 = _12 > 0usize;
                        if _27 {
                        } else {
                            break 'b5;
                        }
                        {
                            let mut storage = core::mem::MaybeUninit::<T0_GroupId>::uninit();
                            _28 = (&raw mut storage).cast::<u8>();
                            {
                                let mut storage = core::mem::MaybeUninit::<T27_Meta>::uninit();
                                _29 = (&raw mut storage).cast::<u8>();
                                _11 = rt::Int::sub(_11, 1usize);
                                'b6: {
                                    'b7: {
                                        _32 = _10;
                                        _31 = f70_pop_front(_32);
                                        _65 = rt::Enum::variant_of(&_31);
                                        match _65 as u32 {
                                            1 => {
                                            }
                                            _ => {
                                                break 'b7;
                                            }
                                        }
                                        _33 = rt::field::<_, T0_GroupId>(&_31, 1, 8);
                                        _28.cast::<T0_GroupId>().write(_33);
                                        break 'b6;
                                    }
                                    break 'b2;
                                }
                                'b8: {
                                    'b9: {
                                        _35 = _0.wrapping_add(rt::pick(48, 80));
                                        _36 = _28.cast::<T0_GroupId>().read();
                                        _34 = f58_meta(_35, _36);
                                        _65 = rt::Enum::variant_of(&_34);
                                        match _65 as u32 {
                                            1 => {
                                            }
                                            _ => {
                                                break 'b9;
                                            }
                                        }
                                        _37 = rt::field::<_, T27_Meta>(&_34, 1, 0);
                                        _29.cast::<T27_Meta>().write(_37);
                                        break 'b8;
                                    }
                                    continue 'l3;
                                }
                                _12 = rt::Int::sub(_12, 1usize);
                                'b10: {
                                    'b11: {
                                        'b12: {
                                            'b13: {
                                                _40 = _29;
                                                _38 = f249_is_kept(_40);
                                                if _38 {
                                                } else {
                                                    break 'b13;
                                                }
                                                break 'b12;
                                            }
                                            _41 = _29.wrapping_add(8).cast::<u64>().read();
                                            _39 = _41 > _6;
                                            if _39 {
                                            } else {
                                                break 'b11;
                                            }
                                        }
                                        _42 = _10;
                                        _44 = _28.cast::<T0_GroupId>().read();
                                        _43 = f57_push_back(_42, _44);
                                        continue 'l3;
                                    }
                                }
                                'b14: {
                                    'b15: {
                                        _47 = _29.cast::<u64>().read();
                                        _45 = _47 > _7;
                                        if _45 {
                                        } else {
                                            break 'b15;
                                        }
                                        _46 = !_4;
                                        if _46 {
                                        } else {
                                            break 'b15;
                                        }
                                        _48 = _10;
                                        _50 = _28.cast::<T0_GroupId>().read();
                                        _49 = f250_push_front(_48, _50);
                                        break 'b2;
                                    }
                                }
                                _54 = _28;
                                _53 = f71_slot(_54);
                                _52 = _0;
                                _30 = f72_evict(_52, _53);
                                _55 = f251_saturating_sub(_7, _30);
                                _7 = _55;
                                _8 = rt::Int::add(_8, _30);
                            }
                        }
                        break 'b4;
                    }
                    break 'b2;
                }
            }
        }
        'b16: {
            'b17: {
                _58 = _0.wrapping_add(rt::pick(160, 208));
                _57 = f54_deref_mut(_58);
                _56 = f55_get_mut(_57, _1);
                _65 = rt::Enum::variant_of(&_56);
                match _65 as u32 {
                    1 => {
                    }
                    _ => {
                        break 'b17;
                    }
                }
                _59 = rt::field::<_, *mut u8>(&_56, 1, 0);
                _60 = _10.cast::<T33_VecDeque>().read();
                _61 = false;
                _62 = _59.wrapping_add(40);
                _66 = f73_drop(_62);
                _62.cast::<T33_VecDeque>().write(_60);
                break 'b16;
            }
        }
        _5 = T41_Payment { f0: _7, f1: _8 };
        if _61 {
            _62 = _10;
            _66 = f73_drop(_62);
        }
        _61 = false;
    }
    return _5;
}

/// `core::cmp::impl-u64::max`
pub unsafe fn f103_max(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64 = rt::zeroed();
    _2 = Ord::max(_0, _1);
    return _2;
}

/// `core::num::unsigned::arithmetic::impl-u32::saturating_sub`
pub unsafe fn f104_saturating_sub(mut _0: u32, mut _1: u32) -> u32 {
    let mut _2: u32 = rt::zeroed();
    _2 = _0.saturating_sub(_1);
    return _2;
}

/// `slab::policy::impl-Pool::used`
pub unsafe fn f105_used(mut _0: *mut u8) -> u64 {
    let mut _1: u64 = rt::zeroed();
    _1 = _0.wrapping_add(24).cast::<u64>().read();
    return _1;
}

/// `alloc::vec::impl-DerefSlice-for-Vec-T-A::deref<slab::store::Slab, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f106_deref(mut _0: *mut u8) -> T43_RefSlice {
    let mut _1: T43_RefSlice = rt::zeroed();
    let mut _2: T43_RefSlice = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T43_RefSlice = rt::zeroed();
    let mut _6: T43_RefSlice = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    _4 = _0;
    _3 = _4;
    _8 = _3.cast::<*mut u8>().read();
    _7 = _8;
    _9 = _3.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _6 = f252_from_raw_parts(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T43_RefSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T43_RefSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T43_RefSlice { f0: _10, f1: _12 };
    return _1;
}

/// `core::slice::iter::impl-RefSlice-a-T::iter<slab::store::Slab>`
pub unsafe fn f107_iter(mut _0: T43_RefSlice) -> T42_Iter {
    let mut _1: T42_Iter = rt::zeroed();
    let mut _2: T43_RefSlice = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    _5 = _0.f1;
    _3 = _0.f0;
    _2 = T43_RefSlice { f0: _3, f1: _5 };
    _1 = T42_Iter { f0: _2, f1: 0usize };
    return _1;
}

/// `core::slice::iter::impl-Iterator-for-Iter-a-T::next<slab::store::Slab>`
pub unsafe fn f108_next(mut _0: *mut u8) -> T28_Option {
    let mut _1: T28_Option = rt::zeroed();
    let mut _2: T43_RefSlice = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: T28_Option = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    let mut _16: *mut u8 = rt::zeroed();
    _2 = _0.cast::<T43_RefSlice>().read();
    _3 = _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _5 = _2.f1;
    _4 = _3 >= _5;
    if _4 {
        _6 = T28_Option::v0();
        return _6;
    }
    _7 = rt::Int::add(_3, 1usize);
    _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_7);
    _9 = _3;
    _12 = _2.f1;
    _10 = _2.f0;
    _12 = rt::Int::sub(_12, _9);
    _12 = rt::Int::sub(_12, 1usize);
    _16 = _10.cast::<T47_Slab>().wrapping_add(_9).cast::<u8>();
    _8 = _16;
    _1 = T28_Option::v1(_8);
    return _1;
}

/// `alloc::vec::impl-Vec-T-A-2::len<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f109_len(mut _0: *mut u8) -> usize {
    let mut _1: usize = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    _3 = _0;
    _2 = _3;
    _1 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    return _1;
}

/// `core::num::unsigned::arithmetic::impl-u64::saturating_add`
pub unsafe fn f110_saturating_add(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64 = rt::zeroed();
    _2 = _0.saturating_add(_1);
    return _2;
}

/// `core::slice::iter::Iter::impl-Drop::drop<slab::store::Slab>`
pub unsafe fn f111_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `slab::store::impl-StreamSlab::writable`
pub unsafe fn f112_writable(mut _0: *mut u8, mut _1: T44_Lane, mut _2: usize) -> T14_Option {
    let mut _3: T14_Option = rt::zeroed();
    let mut _4: T14_Option = rt::zeroed();
    let mut _5: u32 = rt::zeroed();
    let mut _6: T28_Option = rt::zeroed();
    let mut _7: T43_RefSlice = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: bool = rt::zeroed();
    let mut _12: bool = rt::zeroed();
    let mut _13: usize = rt::zeroed();
    let mut _14: u32 = rt::zeroed();
    let mut _15: T14_Option = rt::zeroed();
    let mut _16: *mut u8 = rt::zeroed();
    let mut _20: u32 = rt::zeroed();
    _20 = rt::Enum::variant_of(&_1);
    match _20 as u32 {
        0 => {
            _4 = _0.wrapping_add(rt::pick(24, 48)).cast::<T14_Option>().read();
        }
        1 => {
            _4 = _0.wrapping_add(rt::pick(32, 56)).cast::<T14_Option>().read();
        }
        _ => {
            rt::unreachable();
        }
    }
    'b0: {
        'b1: {
            _20 = rt::Enum::variant_of(&_4);
            match _20 as u32 {
                1 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _5 = rt::field::<_, u32>(&_4, 1, 4);
            'b2: {
                'b3: {
                    _8 = _0;
                    _7 = f106_deref(_8);
                    _9 = _5 as usize;
                    _6 = f117_get(_7, _9);
                    _20 = rt::Enum::variant_of(&_6);
                    match _20 as u32 {
                        1 => {
                        }
                        _ => {
                            break 'b3;
                        }
                    }
                    _10 = rt::field::<_, *mut u8>(&_6, 1, 0);
                    'b4: {
                        'b5: {
                            _13 = f121_room(_10);
                            _11 = _13 >= _2;
                            if _11 {
                            } else {
                                break 'b5;
                            }
                            _14 = _10.wrapping_add(rt::pick(16, 32)).cast::<u32>().read();
                            _12 = _14 < 4294967295u32;
                            if _12 {
                            } else {
                                break 'b5;
                            }
                            _15 = T14_Option::v1(_5);
                            return _15;
                        }
                    }
                    break 'b2;
                }
            }
            break 'b0;
        }
    }
    _16 = _0;
    _3 = f253_open(_16, _1, _2);
    return _3;
}

/// `slab::store::impl-StreamSlab::write`
pub unsafe fn f113_write(mut _0: *mut u8, mut _1: u32, mut _2: T1_RefSlice) -> T23_SliceRef {
    let mut _3: T23_SliceRef = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: u32 = rt::zeroed();
    let mut _6: u32 = rt::zeroed();
    let mut _7: T45_MutSlice = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    let mut _11: u32 = rt::zeroed();
    let mut _12: u32 = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    let mut _15: T1_RefSlice = rt::zeroed();
    let mut _16: *mut u8 = rt::zeroed();
    let mut _18: usize = rt::zeroed();
    let mut _22: *mut u8 = rt::zeroed();
    _8 = _0;
    _7 = f114_deref_mut(_8);
    _9 = _1 as usize;
    _18 = _7.f1;
    _16 = _7.f0;
    _18 = rt::Int::sub(_18, _9);
    _18 = rt::Int::sub(_18, 1usize);
    _22 = _16.cast::<T47_Slab>().wrapping_add(_9).cast::<u8>();
    _4 = _22;
    _10 = _4.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
    _5 = rt::exact!(_10, usize, u32);
    _11 = _4.wrapping_add(rt::pick(16, 32)).cast::<u32>().read();
    _12 = rt::Int::add(_11, 1u32);
    _4.wrapping_add(rt::pick(16, 32)).cast::<u32>().write(_12);
    _18 = _2.f1;
    _16 = _2.f0;
    _15 = T1_RefSlice { f0: _16, f1: _18 };
    _14 = _4;
    _6 = f116_write(_14, _15);
    _3 = T23_SliceRef { f0: _1, f1: _5, f2: _6 };
    return _3;
}

/// `alloc::vec::impl-DerefSliceMut-for-Vec-T-A::deref_mut<slab::store::Slab, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f114_deref_mut(mut _0: *mut u8) -> T45_MutSlice {
    let mut _1: T45_MutSlice = rt::zeroed();
    let mut _2: T45_MutSlice = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T45_MutSlice = rt::zeroed();
    let mut _6: T45_MutSlice = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    _4 = _0;
    _3 = _4;
    _8 = _3.cast::<*mut u8>().read();
    _7 = _8;
    _9 = _3.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _6 = f254_from_raw_parts_mut(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T45_MutSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T45_MutSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T45_MutSlice { f0: _10, f1: _12 };
    return _1;
}

/// `core::slice::impl-MutSlice-a-T::get_mut<slab::store::Slab, usize, impl core::slice::index::impl-SliceIndex-a-mut-T-for-usize<slab::store::Slab>>`
pub unsafe fn f115_get_mut(mut _0: T45_MutSlice, mut _1: usize) -> T28_Option {
    let mut _2: T28_Option = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: T45_MutSlice = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    _3 = _1;
    _7 = _0.f1;
    _5 = _0.f0;
    _4 = T45_MutSlice { f0: _5, f1: _7 };
    _2 = f255_get(_3, _4);
    return _2;
}

/// `slab::store::impl-Slab::write`
pub unsafe fn f116_write(mut _0: *mut u8, mut _1: T1_RefSlice) -> u32 {
    let mut _2: u32 = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: T25_MutSlice = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: T50_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _9: T25_MutSlice = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _12: T25_MutSlice = rt::zeroed();
    let mut _13: usize = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    let mut _15: T25_MutSlice = rt::zeroed();
    let mut _17: T25_MutSlice = rt::zeroed();
    let mut _18: T1_RefSlice = rt::zeroed();
    let mut _19: *mut u8 = rt::zeroed();
    let mut _20: () = rt::zeroed();
    let mut _21: T50_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _22: T46_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _23: T57_Location = rt::zeroed();
    let mut _24: usize = rt::zeroed();
    let mut _25: usize = rt::zeroed();
    let mut _26: *mut u8 = rt::zeroed();
    let mut _28: usize = rt::zeroed();
    _6 = _0;
    _5 = f121_room(_6);
    _7 = f95_len(_1);
    _3 = f135_min(_5, _7);
    _10 = _0;
    _9 = f123_as_mut_slice(_10);
    _13 = _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
    _28 = _9.f1;
    _26 = _9.f0;
    _12 = T25_MutSlice { f0: _26, f1: _28 };
    _8 = f124_split_at_mut(_12, _13);
    _4 = _8.f1;
    {
        let mut storage = core::mem::MaybeUninit::<T50_generated_5515cc7a453fbe40>::uninit();
        _14 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T46_generated_5515cc7a453fbe40>::uninit();
            _19 = (&raw mut storage).cast::<u8>();
            _28 = _4.f1;
            _26 = _4.f0;
            _15 = T25_MutSlice { f0: _26, f1: _28 };
            _21 = f124_split_at_mut(_15, _3);
            _14.cast::<T50_generated_5515cc7a453fbe40>().write(_21);
            _22 = f119_split_at(_1, _3);
            _19.cast::<T46_generated_5515cc7a453fbe40>().write(_22);
            _28 = _19.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
            _26 = _19.cast::<*mut u8>().read();
            _18 = T1_RefSlice { f0: _26, f1: _28 };
            _28 = _14.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
            _26 = _14.cast::<*mut u8>().read();
            _17 = T25_MutSlice { f0: _26, f1: _28 };
            _23 = T57_Location::v0();
            _20 = f173_copy_from_slice(_17, _18, _23);
        }
    }
    _24 = _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
    _25 = rt::Int::add(_24, _3);
    _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().write(_25);
    _2 = rt::exact!(_3, usize, u32);
    return _2;
}

/// `core::slice::impl-RefSlice-a-T::get<slab::store::Slab, usize, impl core::slice::index::impl-SliceIndex-a-T-for-usize<slab::store::Slab>>`
pub unsafe fn f117_get(mut _0: T43_RefSlice, mut _1: usize) -> T28_Option {
    let mut _2: T28_Option = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: T43_RefSlice = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    _3 = _1;
    _7 = _0.f1;
    _5 = _0.f0;
    _4 = T43_RefSlice { f0: _5, f1: _7 };
    _2 = f256_get(_3, _4);
    return _2;
}

/// `alloc::vec::impl-Vec-T-A::as_slice<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f118_as_slice(mut _0: *mut u8) -> T1_RefSlice {
    let mut _1: T1_RefSlice = rt::zeroed();
    let mut _2: T1_RefSlice = rt::zeroed();
    let mut _3: T1_RefSlice = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    _3 = f257_deref(_0);
    _6 = _3.f1;
    _4 = _3.f0;
    _2 = T1_RefSlice { f0: _4, f1: _6 };
    _6 = _2.f1;
    _4 = _2.f0;
    _1 = T1_RefSlice { f0: _4, f1: _6 };
    return _1;
}

/// `core::slice::impl-RefSlice-a-T::split_at<u8>`
pub unsafe fn f119_split_at(mut _0: T1_RefSlice, mut _1: usize) -> T46_generated_5515cc7a453fbe40 {
    let mut _2: T46_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: T1_RefSlice = rt::zeroed();
    let mut _7: T1_RefSlice = rt::zeroed();
    let mut _8: T1_RefSlice = rt::zeroed();
    let mut _9: T1_RefSlice = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _14: usize = rt::zeroed();
    _3 = _0.f0;
    _4 = _0.f1;
    _5 = f258_element(_3, _1);
    _7 = T1_RefSlice { f0: _3, f1: _1 };
    _14 = _7.f1;
    _12 = _7.f0;
    _6 = T1_RefSlice { f0: _12, f1: _14 };
    _10 = _5;
    _11 = rt::Int::sub(_4, _1);
    _9 = T1_RefSlice { f0: _10, f1: _11 };
    _14 = _9.f1;
    _12 = _9.f0;
    _8 = T1_RefSlice { f0: _12, f1: _14 };
    _2 = T46_generated_5515cc7a453fbe40 { f0: _6, f1: _8 };
    return _2;
}

/// `alloc::vec::impl-Vec-T::new<slab::store::Slab>`
pub unsafe fn f120_new() -> T9_Vec {
    let mut _0: T9_Vec = rt::zeroed();
    let mut _1: usize = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T10_Header = rt::zeroed();
    let mut _6: T11_Global = rt::zeroed();
    _1 = f259_dangling_address();
    _4 = core::ptr::without_provenance_mut::<u8>(0usize);
    _3 = _4.with_addr(_1);
    _2 = _3;
    _5 = T10_Header { f0: _2, f1: 0usize, f2: 0usize };
    _6 = T11_Global {  };
    _0 = T9_Vec { f0: _5, f1: _6 };
    return _0;
}

/// `slab::store::impl-Slab::room`
pub unsafe fn f121_room(mut _0: *mut u8) -> usize {
    let mut _1: usize = rt::zeroed();
    let mut _2: usize = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    _3 = _0;
    _2 = f109_len(_3);
    _4 = _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
    _1 = rt::Int::sub(_2, _4);
    return _1;
}

/// `core::option::Option::impl-PartialEq::eq<u32, impl core::cmp::scalars::impl-PartialEq-for-u32>`
pub unsafe fn f122_eq(mut _0: *mut u8, mut _1: *mut u8) -> bool {
    let mut _2: bool = rt::zeroed();
    let mut _3: u32 = rt::zeroed();
    let mut _4: u32 = rt::zeroed();
    let mut _5: bool = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _11: u32 = rt::zeroed();
    _3 = <T14_Option as rt::Enum>::variant(_0);
    _4 = <T14_Option as rt::Enum>::variant(_1);
    _5 = _3 == _4;
    if _5 {
    } else {
        return false;
    }
    _11 = <T14_Option as rt::Enum>::variant(_0);
    match _11 as u32 {
        1 => {
            _6 = _0.wrapping_add(4);
            _7 = _1.wrapping_add(4);
            _2 = f260_eq(_6, _7);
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

/// `alloc::vec::impl-Vec-T-A-2::as_mut_slice<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f123_as_mut_slice(mut _0: *mut u8) -> T25_MutSlice {
    let mut _1: T25_MutSlice = rt::zeroed();
    let mut _2: T25_MutSlice = rt::zeroed();
    let mut _3: T25_MutSlice = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    _4 = _0;
    _3 = f261_deref_mut(_4);
    _7 = _3.f1;
    _5 = _3.f0;
    _2 = T25_MutSlice { f0: _5, f1: _7 };
    _7 = _2.f1;
    _5 = _2.f0;
    _1 = T25_MutSlice { f0: _5, f1: _7 };
    return _1;
}

/// `core::slice::impl-MutSlice-a-T::split_at_mut<u8>`
pub unsafe fn f124_split_at_mut(mut _0: T25_MutSlice, mut _1: usize) -> T50_generated_5515cc7a453fbe40 {
    let mut _2: T50_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: T25_MutSlice = rt::zeroed();
    let mut _7: T25_MutSlice = rt::zeroed();
    let mut _8: T25_MutSlice = rt::zeroed();
    let mut _9: T25_MutSlice = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _14: usize = rt::zeroed();
    _3 = _0.f0;
    _4 = _0.f1;
    _5 = f258_element(_3, _1);
    _7 = T25_MutSlice { f0: _3, f1: _1 };
    _14 = _7.f1;
    _12 = _7.f0;
    _6 = T25_MutSlice { f0: _12, f1: _14 };
    _10 = _5;
    _11 = rt::Int::sub(_4, _1);
    _9 = T25_MutSlice { f0: _10, f1: _11 };
    _14 = _9.f1;
    _12 = _9.f0;
    _8 = T25_MutSlice { f0: _12, f1: _14 };
    _2 = T50_generated_5515cc7a453fbe40 { f0: _6, f1: _8 };
    return _2;
}

/// `alloc::vec::impl-Drop-for-Vec-T-A::drop<u32, alloc::alloc::Global, impl core::ops::impl-Drop-for-T<u32>, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<alloc::alloc::Global>>`
pub unsafe fn f125_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: T13_Header = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: () = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: T11_Global = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: () = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: T11_Global = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _19: () = rt::zeroed();
    _1 = _0;
    _3 = _1;
    _4 = f262_truncate(_3, 0usize);
    _2 = _1.cast::<T13_Header>().read();
    {
        let mut storage = core::mem::MaybeUninit::<T11_Global>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _6 = _1.wrapping_add(rt::pick(12, 24));
        _7 = _6.cast::<T11_Global>().read();
        _5.cast::<T11_Global>().write(_7);
        _8 = _5;
        _9 = _2.f0;
        _11 = _2.f1;
        _10 = f263_deallocate_in(_8, _9, _11);
        _12 = _1.wrapping_add(rt::pick(12, 24));
        _14 = _5.cast::<T11_Global>().read();
        _12.cast::<T11_Global>().write(_14);
        _13 = ();
    }
    _15 = _0.wrapping_add(rt::pick(12, 24));
    _19 = f264_drop(_15);
    return ();
}

/// `alloc::vec::impl-Vec-T-A-2::len<slab::store::Slab, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f126_len(mut _0: *mut u8) -> usize {
    let mut _1: usize = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    _3 = _0;
    _2 = _3;
    _1 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    return _1;
}

/// `core::result::impl-Result-T-E::unwrap_or<u32, core::num::TryFromIntError, impl core::ops::impl-Drop-for-T<u32>, impl core::ops::impl-Drop-for-T<core::num::TryFromIntError>>`
pub unsafe fn f127_unwrap_or(mut _0: T35_Result, mut _1: u32) -> u32 {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: u32 = rt::zeroed();
    let mut _5: u32 = rt::zeroed();
    let mut _6: bool = rt::zeroed();
    let mut _7: bool = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _11: u32 = rt::zeroed();
    let mut _12: () = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T35_Result>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<u32>::uninit();
            _3 = (&raw mut storage).cast::<u8>();
            _6 = false;
            _7 = false;
            _2.cast::<T35_Result>().write(_0);
            _7 = true;
            _3.cast::<u32>().write(_1);
            _6 = true;
            _11 = <T35_Result as rt::Enum>::variant(_2);
            match _11 as u32 {
                0 => {
                    _7 = false;
                    _5 = _2.wrapping_add(4).cast::<u32>().read();
                    _4 = _5;
                }
                1 => {
                    _4 = _3.cast::<u32>().read();
                    _6 = false;
                }
                _ => {
                    rt::unreachable();
                }
            }
            if _6 {
                _8 = _3;
                _12 = f190_drop(_8);
            }
            _6 = false;
            if _7 {
                _8 = _2;
                _12 = f265_drop(_8);
            }
            _7 = false;
            return _4;
        }
    }
    rt::unreachable()
}

/// `alloc::vec::impl-Vec-T::new<u8>`
pub unsafe fn f128_new() -> T48_Vec {
    let mut _0: T48_Vec = rt::zeroed();
    let mut _1: usize = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T49_Header = rt::zeroed();
    let mut _6: T11_Global = rt::zeroed();
    _1 = f266_dangling_address();
    _4 = core::ptr::without_provenance_mut::<u8>(0usize);
    _3 = _4.with_addr(_1);
    _2 = _3;
    _5 = T49_Header { f0: _2, f1: 0usize, f2: 0usize };
    _6 = T11_Global {  };
    _0 = T48_Vec { f0: _5, f1: _6 };
    return _0;
}

/// `alloc::vec::impl-Drop-for-Vec-T-A::drop<u8, alloc::alloc::Global, impl core::ops::impl-Drop-for-T<u8>, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<alloc::alloc::Global>>`
pub unsafe fn f129_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: T49_Header = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: () = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: T11_Global = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: () = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: T11_Global = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _19: () = rt::zeroed();
    _1 = _0;
    _3 = _1;
    _4 = f267_truncate(_3, 0usize);
    _2 = _1.cast::<T49_Header>().read();
    {
        let mut storage = core::mem::MaybeUninit::<T11_Global>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _6 = _1.wrapping_add(rt::pick(12, 24));
        _7 = _6.cast::<T11_Global>().read();
        _5.cast::<T11_Global>().write(_7);
        _8 = _5;
        _9 = _2.f0;
        _11 = _2.f1;
        _10 = f268_deallocate_in(_8, _9, _11);
        _12 = _1.wrapping_add(rt::pick(12, 24));
        _14 = _5.cast::<T11_Global>().read();
        _12.cast::<T11_Global>().write(_14);
        _13 = ();
    }
    _15 = _0.wrapping_add(rt::pick(12, 24));
    _19 = f264_drop(_15);
    return ();
}

/// `alloc::vec::impl-Vec-T::new<slab::cases::Written>`
pub unsafe fn f130_new() -> T51_Vec {
    let mut _0: T51_Vec = rt::zeroed();
    let mut _1: usize = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T52_Header = rt::zeroed();
    let mut _6: T11_Global = rt::zeroed();
    _1 = f269_dangling_address();
    _4 = core::ptr::without_provenance_mut::<u8>(0usize);
    _3 = _4.with_addr(_1);
    _2 = _3;
    _5 = T52_Header { f0: _2, f1: 0usize, f2: 0usize };
    _6 = T11_Global {  };
    _0 = T51_Vec { f0: _5, f1: _6 };
    return _0;
}

/// `alloc::vec::impl-Vec-T::new<slab::cache::TrackId>`
pub unsafe fn f131_new() -> T53_Vec {
    let mut _0: T53_Vec = rt::zeroed();
    let mut _1: usize = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T54_Header = rt::zeroed();
    let mut _6: T11_Global = rt::zeroed();
    _1 = f270_dangling_address();
    _4 = core::ptr::without_provenance_mut::<u8>(0usize);
    _3 = _4.with_addr(_1);
    _2 = _3;
    _5 = T54_Header { f0: _2, f1: 0usize, f2: 0usize };
    _6 = T11_Global {  };
    _0 = T53_Vec { f0: _5, f1: _6 };
    return _0;
}

/// `alloc::vec::impl-Vec-T-A::push<slab::cache::TrackId, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f132_push(mut _0: *mut u8, mut _1: T2_TrackId) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: bool = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _14: () = rt::zeroed();
    let mut _15: usize = rt::zeroed();
    _3 = _0;
    _2 = _3;
    _4 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _6 = _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
    _5 = _4 == _6;
    if _5 {
        _8 = size_of::<T2_TrackId>();
        _7 = f219_doubled(_4, _8);
        _10 = _0.wrapping_add(rt::pick(12, 24));
        _11 = _2.cast::<*mut u8>().read();
        _9 = f271_grow_to(_10, _11, _4, _7);
        _2.cast::<*mut u8>().write(_9);
        _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().write(_7);
    }
    _13 = _2.cast::<*mut u8>().read();
    _12 = f272_slot(_13, _4);
    _12.cast::<T2_TrackId>().write(_1);
    _14 = ();
    _15 = rt::Int::add(_4, 1usize);
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_15);
    return ();
}

/// `core::slice::iter::impl-RefSlice-a-T::iter<u8>`
pub unsafe fn f133_iter(mut _0: T1_RefSlice) -> T55_Iter {
    let mut _1: T55_Iter = rt::zeroed();
    let mut _2: T1_RefSlice = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    _5 = _0.f1;
    _3 = _0.f0;
    _2 = T1_RefSlice { f0: _3, f1: _5 };
    _1 = T55_Iter { f0: _2, f1: 0usize };
    return _1;
}

/// `core::slice::iter::impl-Iterator-for-Iter-a-T::next<u8>`
pub unsafe fn f134_next(mut _0: *mut u8) -> T28_Option {
    let mut _1: T28_Option = rt::zeroed();
    let mut _2: T1_RefSlice = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: T28_Option = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    let mut _16: *mut u8 = rt::zeroed();
    _2 = _0.cast::<T1_RefSlice>().read();
    _3 = _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _5 = _2.f1;
    _4 = _3 >= _5;
    if _4 {
        _6 = T28_Option::v0();
        return _6;
    }
    _7 = rt::Int::add(_3, 1usize);
    _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_7);
    _9 = _3;
    _12 = _2.f1;
    _10 = _2.f0;
    _12 = rt::Int::sub(_12, _9);
    _12 = rt::Int::sub(_12, 1usize);
    _16 = _10.wrapping_add(_9);
    _8 = _16;
    _1 = T28_Option::v1(_8);
    return _1;
}

/// `core::cmp::impl-usize::min`
pub unsafe fn f135_min(mut _0: usize, mut _1: usize) -> usize {
    let mut _2: usize = rt::zeroed();
    _2 = Ord::min(_0, _1);
    return _2;
}

/// `slab::cases::payload`
pub unsafe fn f136_payload(mut _0: T1_RefSlice, mut _1: usize) -> T1_RefSlice {
    let mut _2: T1_RefSlice = rt::zeroed();
    let mut _3: T1_RefSlice = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T1_RefSlice = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: T46_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T46_generated_5515cc7a453fbe40>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _5 = _0;
        _7 = f95_len(_0);
        _6 = f135_min(_1, _7);
        _8 = f119_split_at(_5, _6);
        _4.cast::<T46_generated_5515cc7a453fbe40>().write(_8);
        _11 = _4.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
        _9 = _4.cast::<*mut u8>().read();
        _3 = T1_RefSlice { f0: _9, f1: _11 };
    }
    _11 = _3.f1;
    _9 = _3.f0;
    _2 = T1_RefSlice { f0: _9, f1: _11 };
    return _2;
}

/// `alloc::vec::impl-DerefSlice-for-Vec-T-A::deref<slab::cache::TrackId, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f137_deref(mut _0: *mut u8) -> T60_RefSlice {
    let mut _1: T60_RefSlice = rt::zeroed();
    let mut _2: T60_RefSlice = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T60_RefSlice = rt::zeroed();
    let mut _6: T60_RefSlice = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    _4 = _0;
    _3 = _4;
    _8 = _3.cast::<*mut u8>().read();
    _7 = _8;
    _9 = _3.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _6 = f273_from_raw_parts(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T60_RefSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T60_RefSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T60_RefSlice { f0: _10, f1: _12 };
    return _1;
}

/// `core::slice::impl-RefSlice-a-T::get<slab::cache::TrackId, usize, impl core::slice::index::impl-SliceIndex-a-T-for-usize<slab::cache::TrackId>>`
pub unsafe fn f138_get(mut _0: T60_RefSlice, mut _1: usize) -> T28_Option {
    let mut _2: T28_Option = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: T60_RefSlice = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    _3 = _1;
    _7 = _0.f1;
    _5 = _0.f0;
    _4 = T60_RefSlice { f0: _5, f1: _7 };
    _2 = f274_get(_3, _4);
    return _2;
}

/// `alloc::vec::impl-Vec-T-A::push<slab::cases::Written, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f139_push(mut _0: *mut u8, mut _1: T56_Written) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: bool = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _14: () = rt::zeroed();
    let mut _15: usize = rt::zeroed();
    _3 = _0;
    _2 = _3;
    _4 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _6 = _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
    _5 = _4 == _6;
    if _5 {
        _8 = size_of::<T56_Written>();
        _7 = f219_doubled(_4, _8);
        _10 = _0.wrapping_add(rt::pick(12, 24));
        _11 = _2.cast::<*mut u8>().read();
        _9 = f275_grow_to(_10, _11, _4, _7);
        _2.cast::<*mut u8>().write(_9);
        _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().write(_7);
    }
    _13 = _2.cast::<*mut u8>().read();
    _12 = f276_slot(_13, _4);
    _12.cast::<T56_Written>().write(_1);
    _14 = ();
    _15 = rt::Int::add(_4, 1usize);
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_15);
    return ();
}

/// `alloc::vec::impl-DerefSliceMut-for-Vec-T-A::deref_mut<slab::cases::Written, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f140_deref_mut(mut _0: *mut u8) -> T61_MutSlice {
    let mut _1: T61_MutSlice = rt::zeroed();
    let mut _2: T61_MutSlice = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T61_MutSlice = rt::zeroed();
    let mut _6: T61_MutSlice = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    _4 = _0;
    _3 = _4;
    _8 = _3.cast::<*mut u8>().read();
    _7 = _8;
    _9 = _3.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _6 = f277_from_raw_parts_mut(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T61_MutSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T61_MutSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T61_MutSlice { f0: _10, f1: _12 };
    return _1;
}

/// `core::slice::ends::impl-MutSlice-a-T::last_mut<slab::cases::Written>`
pub unsafe fn f141_last_mut(mut _0: T61_MutSlice) -> T28_Option {
    let mut _1: T28_Option = rt::zeroed();
    let mut _2: usize = rt::zeroed();
    let mut _3: T59_RefSlice = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: T28_Option = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _8: T61_MutSlice = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    _12 = _0.f1;
    _10 = _0.f0;
    _3 = T59_RefSlice { f0: _10, f1: _12 };
    _2 = f278_len(_3);
    _4 = _2 == 0usize;
    if _4 {
        _5 = T28_Option::v0();
        return _5;
    }
    _9 = rt::Int::sub(_2, 1usize);
    _12 = _0.f1;
    _10 = _0.f0;
    _8 = T61_MutSlice { f0: _10, f1: _12 };
    _6 = f279_index_mut(_8, _9);
    _1 = T28_Option::v1(_6);
    return _1;
}

/// `alloc::vec::editing::impl-Vec-T-A::extend_from_slice<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::clone::impl-Clone-for-T<u8>>`
pub unsafe fn f142_extend_from_slice(mut _0: *mut u8, mut _1: T1_RefSlice) -> () {
    let mut _2: bool = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T79_closure_1 = rt::zeroed();
    let mut _6: () = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: T1_RefSlice = rt::zeroed();
    let mut _10: () = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _13: usize = rt::zeroed();
    _2 = f280_clones_in_bulk();
    if _2 {
        _5 = T79_closure_1 { f0: _1 };
        _4 = _0;
        _6 = f281_replace_with(_4, _5);
    } else {
        _13 = _1.f1;
        _11 = _1.f0;
        _9 = T1_RefSlice { f0: _11, f1: _13 };
        _8 = _0;
        _10 = f282_append_clones(_8, _9);
    }
    return ();
}

/// `core::slice::impl-MutSlice-a-T::get_mut<slab::cases::Written, usize, impl core::slice::index::impl-SliceIndex-a-mut-T-for-usize<slab::cases::Written>>`
pub unsafe fn f143_get_mut(mut _0: T61_MutSlice, mut _1: usize) -> T28_Option {
    let mut _2: T28_Option = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: T61_MutSlice = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    _3 = _1;
    _7 = _0.f1;
    _5 = _0.f0;
    _4 = T61_MutSlice { f0: _5, f1: _7 };
    _2 = f283_get(_3, _4);
    return _2;
}

/// `alloc::vec::impl-DerefSlice-for-Vec-T-A::deref<slab::cases::Written, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f144_deref(mut _0: *mut u8) -> T59_RefSlice {
    let mut _1: T59_RefSlice = rt::zeroed();
    let mut _2: T59_RefSlice = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T59_RefSlice = rt::zeroed();
    let mut _6: T59_RefSlice = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    _4 = _0;
    _3 = _4;
    _8 = _3.cast::<*mut u8>().read();
    _7 = _8;
    _9 = _3.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _6 = f284_from_raw_parts(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T59_RefSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T59_RefSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T59_RefSlice { f0: _10, f1: _12 };
    return _1;
}

/// `core::slice::ends::impl-RefSlice-a-T::last<slab::cases::Written>`
pub unsafe fn f145_last(mut _0: T59_RefSlice) -> T28_Option {
    let mut _1: T28_Option = rt::zeroed();
    let mut _2: usize = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: T28_Option = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    _2 = f278_len(_0);
    _3 = _2 == 0usize;
    if _3 {
        _4 = T28_Option::v0();
        return _4;
    }
    _6 = rt::Int::sub(_2, 1usize);
    _9 = _0.f1;
    _7 = _0.f0;
    _9 = rt::Int::sub(_9, _6);
    _9 = rt::Int::sub(_9, 1usize);
    _13 = _7.cast::<T56_Written>().wrapping_add(_6).cast::<u8>();
    _5 = _13;
    _1 = T28_Option::v1(_5);
    return _1;
}

/// `core::slice::impl-RefSlice-a-T::get<slab::cases::Written, usize, impl core::slice::index::impl-SliceIndex-a-T-for-usize<slab::cases::Written>>`
pub unsafe fn f146_get(mut _0: T59_RefSlice, mut _1: usize) -> T28_Option {
    let mut _2: T28_Option = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: T59_RefSlice = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    _3 = _1;
    _7 = _0.f1;
    _5 = _0.f0;
    _4 = T59_RefSlice { f0: _5, f1: _7 };
    _2 = f285_get(_3, _4);
    return _2;
}

/// `core::num::unsigned::arithmetic::impl-u32::saturating_add`
pub unsafe fn f147_saturating_add(mut _0: u32, mut _1: u32) -> u32 {
    let mut _2: u32 = rt::zeroed();
    _2 = _0.saturating_add(_1);
    return _2;
}

/// `core::option::impl-Option-T::is_none<slab::arena::GroupId>`
pub unsafe fn f148_is_none(mut _0: *mut u8) -> bool {
    let mut _1: bool = rt::zeroed();
    let mut _5: u32 = rt::zeroed();
    _5 = <T3_Option as rt::Enum>::variant(_0);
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

/// `alloc::vec::editing::impl-Vec-T-A::swap_remove<slab::cache::TrackId, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f149_swap_remove(mut _0: *mut u8, mut _1: usize, mut _2: T57_Location) -> T2_TrackId {
    let mut _3: T2_TrackId = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T2_TrackId = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: bool = rt::zeroed();
    let mut _8: T80_RefStr = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: T1_RefSlice = rt::zeroed();
    let mut _11: T81_generated_7f443bcd057b90f4 = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: bool = rt::zeroed();
    let mut _14: usize = rt::zeroed();
    let mut _15: T2_TrackId = rt::zeroed();
    let mut _16: *mut u8 = rt::zeroed();
    let mut _19: usize = rt::zeroed();
    _6 = _0;
    _4 = f286_len(_6);
    _7 = _4 <= _1;
    if _7 {
        _9 = S0_string_0.get();
        _19 = 19usize;
        _10 = T1_RefSlice { f0: _9, f1: _19 };
        _8 = T80_RefStr { f0: _10 };
        _11 = f287_abort(_8, _2);
        rt::unreachable();
    }
    _12 = _0;
    _5 = f288_remove_last(_12);
    _14 = rt::Int::sub(_4, 1usize);
    _13 = _1 == _14;
    if _13 {
        _15 = _5;
        return _15;
    }
    _16 = _0;
    _3 = f289_replace(_16, _1, _5);
    return _3;
}

/// `core::num::unsigned::arithmetic::impl-u64::wrapping_mul`
pub unsafe fn f150_wrapping_mul(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64 = rt::zeroed();
    _2 = _0.wrapping_mul(_1);
    return _2;
}

/// `core::num::unsigned::arithmetic::impl-u64::wrapping_add`
pub unsafe fn f151_wrapping_add(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64 = rt::zeroed();
    _2 = _0.wrapping_add(_1);
    return _2;
}

/// `slab::cases::fold`
pub unsafe fn f152_fold(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64 = rt::zeroed();
    let mut _3: u64 = rt::zeroed();
    _3 = _0 ^ _1;
    _2 = f150_wrapping_mul(_3, 1099511628211u64);
    return _2;
}

/// `alloc::vec::impl-Vec-T-A-2::len<slab::cases::Written, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f153_len(mut _0: *mut u8) -> usize {
    let mut _1: usize = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    _3 = _0;
    _2 = _3;
    _1 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    return _1;
}

/// `alloc::vec::editing::impl-Vec-T-A::swap_remove<slab::cases::Written, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f154_swap_remove(mut _0: *mut u8, mut _1: usize, mut _2: T57_Location) -> T56_Written {
    let mut _3: T56_Written = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T56_Written = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: bool = rt::zeroed();
    let mut _8: T80_RefStr = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: T1_RefSlice = rt::zeroed();
    let mut _11: T81_generated_7f443bcd057b90f4 = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: bool = rt::zeroed();
    let mut _14: usize = rt::zeroed();
    let mut _15: T56_Written = rt::zeroed();
    let mut _16: *mut u8 = rt::zeroed();
    let mut _19: usize = rt::zeroed();
    _6 = _0;
    _4 = f153_len(_6);
    _7 = _4 <= _1;
    if _7 {
        _9 = S0_string_0.get();
        _19 = 19usize;
        _10 = T1_RefSlice { f0: _9, f1: _19 };
        _8 = T80_RefStr { f0: _10 };
        _11 = f287_abort(_8, _2);
        rt::unreachable();
    }
    _12 = _0;
    _5 = f290_remove_last(_12);
    _14 = rt::Int::sub(_4, 1usize);
    _13 = _1 == _14;
    if _13 {
        _15 = _5;
        return _15;
    }
    _16 = _0;
    _3 = f291_replace(_16, _1, _5);
    return _3;
}

/// `slab::cases::Written::impl-Drop::drop`
pub unsafe fn f155_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    _1 = _0.wrapping_add(16);
    _5 = f129_drop(_1);
    return ();
}

/// `core::slice::iter::impl-RefSlice-a-T::iter<slab::cases::Written>`
pub unsafe fn f156_iter(mut _0: T59_RefSlice) -> T58_Iter {
    let mut _1: T58_Iter = rt::zeroed();
    let mut _2: T59_RefSlice = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    _5 = _0.f1;
    _3 = _0.f0;
    _2 = T59_RefSlice { f0: _3, f1: _5 };
    _1 = T58_Iter { f0: _2, f1: 0usize };
    return _1;
}

/// `core::slice::iter::impl-Iterator-for-Iter-a-T::next<slab::cases::Written>`
pub unsafe fn f157_next(mut _0: *mut u8) -> T28_Option {
    let mut _1: T28_Option = rt::zeroed();
    let mut _2: T59_RefSlice = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: T28_Option = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    let mut _16: *mut u8 = rt::zeroed();
    _2 = _0.cast::<T59_RefSlice>().read();
    _3 = _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _5 = _2.f1;
    _4 = _3 >= _5;
    if _4 {
        _6 = T28_Option::v0();
        return _6;
    }
    _7 = rt::Int::add(_3, 1usize);
    _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_7);
    _9 = _3;
    _12 = _2.f1;
    _10 = _2.f0;
    _12 = rt::Int::sub(_12, _9);
    _12 = rt::Int::sub(_12, 1usize);
    _16 = _10.cast::<T56_Written>().wrapping_add(_9).cast::<u8>();
    _8 = _16;
    _1 = T28_Option::v1(_8);
    return _1;
}

/// `slab::cases::matches`
pub unsafe fn f158_matches(mut _0: *mut u8, mut _1: *mut u8) -> T62_Option {
    let mut _2: T62_Option = rt::zeroed();
    let mut _3: T1_RefSlice = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: bool = rt::zeroed();
    let mut _6: T0_GroupId = rt::zeroed();
    let mut _7: T62_Option = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: T26_RangeInclusive = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: T14_Option = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: u32 = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _16: T1_RefSlice = rt::zeroed();
    let mut _17: T4_Option = rt::zeroed();
    let mut _18: T0_GroupId = rt::zeroed();
    let mut _19: T1_RefSlice = rt::zeroed();
    let mut _20: T62_Option = rt::zeroed();
    let mut _21: bool = rt::zeroed();
    let mut _22: bool = rt::zeroed();
    let mut _23: usize = rt::zeroed();
    let mut _24: usize = rt::zeroed();
    let mut _25: T1_RefSlice = rt::zeroed();
    let mut _26: T62_Option = rt::zeroed();
    let mut _27: T46_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _28: T1_RefSlice = rt::zeroed();
    let mut _29: usize = rt::zeroed();
    let mut _30: T1_RefSlice = rt::zeroed();
    let mut _31: T1_RefSlice = rt::zeroed();
    let mut _32: bool = rt::zeroed();
    let mut _33: bool = rt::zeroed();
    let mut _34: *mut u8 = rt::zeroed();
    let mut _35: *mut u8 = rt::zeroed();
    let mut _36: T62_Option = rt::zeroed();
    let mut _37: T1_RefSlice = rt::zeroed();
    let mut _38: *mut u8 = rt::zeroed();
    let mut _40: usize = rt::zeroed();
    let mut _41: u32 = rt::zeroed();
    let mut _42: () = rt::zeroed();
    _6 = _1.cast::<T0_GroupId>().read();
    _5 = f6_contains(_0, _6);
    _4 = !_5;
    if _4 {
        _7 = T62_Option::v0();
        return _7;
    }
    _8 = _1.wrapping_add(16);
    _3 = f118_as_slice(_8);
    _9 = f43_new(0u32, 4294967295u32);
    'b0: {
        'b1: {
            {
                let mut storage = core::mem::MaybeUninit::<T26_RangeInclusive>::uninit();
                _10 = (&raw mut storage).cast::<u8>();
                _10.cast::<T26_RangeInclusive>().write(_9);
                'b2: {
                    'l3: loop {
                        _12 = _10;
                        _11 = f44_next(_12);
                        _41 = rt::Enum::variant_of(&_11);
                        match _41 as u32 {
                            1 => {
                                _13 = rt::field::<_, u32>(&_11, 1, 4);
                                {
                                    let mut storage = core::mem::MaybeUninit::<T1_RefSlice>::uninit();
                                    _14 = (&raw mut storage).cast::<u8>();
                                    {
                                        let mut storage = core::mem::MaybeUninit::<T1_RefSlice>::uninit();
                                        _15 = (&raw mut storage).cast::<u8>();
                                        'b4: {
                                            'b5: {
                                                _18 = _1.cast::<T0_GroupId>().read();
                                                _17 = f4_chunk(_0, _18, _13);
                                                _41 = rt::Enum::variant_of(&_17);
                                                match _41 as u32 {
                                                    1 => {
                                                    }
                                                    _ => {
                                                        break 'b5;
                                                    }
                                                }
                                                _19 = rt::field::<_, T1_RefSlice>(&_17, 1, 0);
                                                _14.cast::<T1_RefSlice>().write(_19);
                                                break 'b4;
                                            }
                                            _21 = f41_is_empty(_3);
                                            _20 = T62_Option::v1(_21);
                                            _38 = _10;
                                            _42 = f46_drop(_38);
                                            return _20;
                                        }
                                        _25 = _14.cast::<T1_RefSlice>().read();
                                        _23 = f95_len(_25);
                                        _24 = f95_len(_3);
                                        _22 = _23 > _24;
                                        if _22 {
                                            _26 = T62_Option::v1(false);
                                            _38 = _10;
                                            _42 = f46_drop(_38);
                                            return _26;
                                        }
                                        _28 = _3;
                                        _30 = _14.cast::<T1_RefSlice>().read();
                                        _29 = f95_len(_30);
                                        _27 = f119_split_at(_28, _29);
                                        _31 = _27.f0;
                                        _15.cast::<T1_RefSlice>().write(_31);
                                        _16 = _27.f1;
                                        _34 = _15;
                                        _35 = _14;
                                        _33 = f178_eq(_34, _35);
                                        _32 = !_33;
                                        if _32 {
                                            _36 = T62_Option::v1(false);
                                            _38 = _10;
                                            _42 = f46_drop(_38);
                                            return _36;
                                        }
                                        _40 = _16.f1;
                                        _38 = _16.f0;
                                        _37 = T1_RefSlice { f0: _38, f1: _40 };
                                        _3 = _37;
                                    }
                                }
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
                _38 = _10;
                _42 = f46_drop(_38);
            }
            break 'b0;
        }
    }
    _2 = T62_Option::v1(false);
    return _2;
}

/// `core::slice::iter::Iter::impl-Drop::drop<slab::cases::Written>`
pub unsafe fn f159_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `core::slice::iter::Iter::impl-Drop::drop<u8>`
pub unsafe fn f160_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `alloc::vec::impl-Drop-for-Vec-T-A::drop<slab::cache::TrackId, alloc::alloc::Global, impl core::ops::impl-Drop-for-T<slab::cache::TrackId>, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<alloc::alloc::Global>>`
pub unsafe fn f161_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: T54_Header = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: () = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: T11_Global = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: () = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: T11_Global = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _19: () = rt::zeroed();
    _1 = _0;
    _3 = _1;
    _4 = f292_truncate(_3, 0usize);
    _2 = _1.cast::<T54_Header>().read();
    {
        let mut storage = core::mem::MaybeUninit::<T11_Global>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _6 = _1.wrapping_add(rt::pick(12, 24));
        _7 = _6.cast::<T11_Global>().read();
        _5.cast::<T11_Global>().write(_7);
        _8 = _5;
        _9 = _2.f0;
        _11 = _2.f1;
        _10 = f293_deallocate_in(_8, _9, _11);
        _12 = _1.wrapping_add(rt::pick(12, 24));
        _14 = _5.cast::<T11_Global>().read();
        _12.cast::<T11_Global>().write(_14);
        _13 = ();
    }
    _15 = _0.wrapping_add(rt::pick(12, 24));
    _19 = f264_drop(_15);
    return ();
}

/// `alloc::vec::impl-Drop-for-Vec-T-A::drop<slab::cases::Written, alloc::alloc::Global, impl slab::cases::Written::impl-Drop, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<alloc::alloc::Global>>`
pub unsafe fn f162_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: T52_Header = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: () = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: T11_Global = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: () = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: T11_Global = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _19: () = rt::zeroed();
    _1 = _0;
    _3 = _1;
    _4 = f294_truncate(_3, 0usize);
    _2 = _1.cast::<T52_Header>().read();
    {
        let mut storage = core::mem::MaybeUninit::<T11_Global>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _6 = _1.wrapping_add(rt::pick(12, 24));
        _7 = _6.cast::<T11_Global>().read();
        _5.cast::<T11_Global>().write(_7);
        _8 = _5;
        _9 = _2.f0;
        _11 = _2.f1;
        _10 = f295_deallocate_in(_8, _9, _11);
        _12 = _1.wrapping_add(rt::pick(12, 24));
        _14 = _5.cast::<T11_Global>().read();
        _12.cast::<T11_Global>().write(_14);
        _13 = ();
    }
    _15 = _0.wrapping_add(rt::pick(12, 24));
    _19 = f264_drop(_15);
    return ();
}

/// `alloc::vec::impl-Vec-T::new<slab::cases::Held>`
pub unsafe fn f163_new() -> T63_Vec {
    let mut _0: T63_Vec = rt::zeroed();
    let mut _1: usize = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T64_Header = rt::zeroed();
    let mut _6: T11_Global = rt::zeroed();
    _1 = f296_dangling_address();
    _4 = core::ptr::without_provenance_mut::<u8>(0usize);
    _3 = _4.with_addr(_1);
    _2 = _3;
    _5 = T64_Header { f0: _2, f1: 0usize, f2: 0usize };
    _6 = T11_Global {  };
    _0 = T63_Vec { f0: _5, f1: _6 };
    return _0;
}

/// `slab::cases::copy`
pub unsafe fn f164_copy(mut _0: T1_RefSlice) -> T48_Vec {
    let mut _1: T48_Vec = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: T48_Vec = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: T1_RefSlice = rt::zeroed();
    let mut _7: () = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T48_Vec>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _3 = f128_new();
        _2.cast::<T48_Vec>().write(_3);
        _10 = _0.f1;
        _8 = _0.f0;
        _6 = T1_RefSlice { f0: _8, f1: _10 };
        _5 = _2;
        _7 = f142_extend_from_slice(_5, _6);
        _1 = _2.cast::<T48_Vec>().read();
    }
    return _1;
}

/// `alloc::vec::impl-Vec-T-A::push<slab::cases::Held, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f165_push(mut _0: *mut u8, mut _1: T65_Held) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: bool = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _14: () = rt::zeroed();
    let mut _15: usize = rt::zeroed();
    _3 = _0;
    _2 = _3;
    _4 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _6 = _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
    _5 = _4 == _6;
    if _5 {
        _8 = size_of::<T65_Held>();
        _7 = f219_doubled(_4, _8);
        _10 = _0.wrapping_add(rt::pick(12, 24));
        _11 = _2.cast::<*mut u8>().read();
        _9 = f297_grow_to(_10, _11, _4, _7);
        _2.cast::<*mut u8>().write(_9);
        _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().write(_7);
    }
    _13 = _2.cast::<*mut u8>().read();
    _12 = f298_slot(_13, _4);
    _12.cast::<T65_Held>().write(_1);
    _14 = ();
    _15 = rt::Int::add(_4, 1usize);
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_15);
    return ();
}

/// `alloc::vec::impl-DerefSliceMut-for-Vec-T-A::deref_mut<slab::cases::Held, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f166_deref_mut(mut _0: *mut u8) -> T68_MutSlice {
    let mut _1: T68_MutSlice = rt::zeroed();
    let mut _2: T68_MutSlice = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T68_MutSlice = rt::zeroed();
    let mut _6: T68_MutSlice = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    _4 = _0;
    _3 = _4;
    _8 = _3.cast::<*mut u8>().read();
    _7 = _8;
    _9 = _3.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _6 = f299_from_raw_parts_mut(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T68_MutSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T68_MutSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T68_MutSlice { f0: _10, f1: _12 };
    return _1;
}

/// `core::slice::ends::impl-MutSlice-a-T::last_mut<slab::cases::Held>`
pub unsafe fn f167_last_mut(mut _0: T68_MutSlice) -> T28_Option {
    let mut _1: T28_Option = rt::zeroed();
    let mut _2: usize = rt::zeroed();
    let mut _3: T67_RefSlice = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: T28_Option = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _8: T68_MutSlice = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    _12 = _0.f1;
    _10 = _0.f0;
    _3 = T67_RefSlice { f0: _10, f1: _12 };
    _2 = f300_len(_3);
    _4 = _2 == 0usize;
    if _4 {
        _5 = T28_Option::v0();
        return _5;
    }
    _9 = rt::Int::sub(_2, 1usize);
    _12 = _0.f1;
    _10 = _0.f0;
    _8 = T68_MutSlice { f0: _10, f1: _12 };
    _6 = f301_index_mut(_8, _9);
    _1 = T28_Option::v1(_6);
    return _1;
}

/// `alloc::vec::impl-DerefSlice-for-Vec-T-A::deref<slab::cases::Held, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f168_deref(mut _0: *mut u8) -> T67_RefSlice {
    let mut _1: T67_RefSlice = rt::zeroed();
    let mut _2: T67_RefSlice = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T67_RefSlice = rt::zeroed();
    let mut _6: T67_RefSlice = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    _4 = _0;
    _3 = _4;
    _8 = _3.cast::<*mut u8>().read();
    _7 = _8;
    _9 = _3.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _6 = f302_from_raw_parts(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T67_RefSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T67_RefSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T67_RefSlice { f0: _10, f1: _12 };
    return _1;
}

/// `core::slice::impl-RefSlice-a-T::get<slab::cases::Held, usize, impl core::slice::index::impl-SliceIndex-a-T-for-usize<slab::cases::Held>>`
pub unsafe fn f169_get(mut _0: T67_RefSlice, mut _1: usize) -> T28_Option {
    let mut _2: T28_Option = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: T67_RefSlice = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    _3 = _1;
    _7 = _0.f1;
    _5 = _0.f0;
    _4 = T67_RefSlice { f0: _5, f1: _7 };
    _2 = f303_get(_3, _4);
    return _2;
}

/// `slab::cases::short`
pub unsafe fn f170_short(mut _0: usize) -> u32 {
    let mut _1: u32 = rt::zeroed();
    let mut _2: T35_Result = rt::zeroed();
    _2 = f80_try_from(_0);
    _1 = f127_unwrap_or(_2, 4294967295u32);
    return _1;
}

/// `core::slice::ends::impl-RefSlice-a-T::first<slab::cases::Held>`
pub unsafe fn f171_first(mut _0: T67_RefSlice) -> T28_Option {
    let mut _1: T28_Option = rt::zeroed();
    let mut _2: bool = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: T28_Option = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    _3 = f300_len(_0);
    _2 = _3 == 0usize;
    if _2 {
        _4 = T28_Option::v0();
        return _4;
    }
    _6 = 0usize;
    _9 = _0.f1;
    _7 = _0.f0;
    _9 = rt::Int::sub(_9, _6);
    _9 = rt::Int::sub(_9, 1usize);
    _13 = _7.cast::<T65_Held>().wrapping_add(_6).cast::<u8>();
    _5 = _13;
    _1 = T28_Option::v1(_5);
    return _1;
}

/// `core::option::impl-Option-T::is_some<slab::store::SliceRef>`
pub unsafe fn f172_is_some(mut _0: *mut u8) -> bool {
    let mut _1: bool = rt::zeroed();
    let mut _5: u32 = rt::zeroed();
    _5 = <T22_Option as rt::Enum>::variant(_0);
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

/// `core::slice::edit::impl-MutSlice-a-T::copy_from_slice<u8>`
pub unsafe fn f173_copy_from_slice(mut _0: T25_MutSlice, mut _1: T1_RefSlice, mut _2: T57_Location) -> () {
    let mut _3: usize = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: T1_RefSlice = rt::zeroed();
    let mut _7: T80_RefStr = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: T1_RefSlice = rt::zeroed();
    let mut _10: T81_generated_7f443bcd057b90f4 = rt::zeroed();
    let mut _11: bool = rt::zeroed();
    let mut _13: T25_MutSlice = rt::zeroed();
    let mut _14: T1_RefSlice = rt::zeroed();
    let mut _15: () = rt::zeroed();
    let mut _16: *mut u8 = rt::zeroed();
    let mut _18: usize = rt::zeroed();
    _3 = f95_len(_1);
    _18 = _0.f1;
    _16 = _0.f0;
    _6 = T1_RefSlice { f0: _16, f1: _18 };
    _5 = f95_len(_6);
    _4 = _5 != _3;
    if _4 {
        _8 = S1_string_0.get();
        _18 = 26usize;
        _9 = T1_RefSlice { f0: _8, f1: _18 };
        _7 = T80_RefStr { f0: _9 };
        _10 = f287_abort(_7, _2);
        rt::unreachable();
    }
    _11 = _3 > 0usize;
    if _11 {
        _18 = _1.f1;
        _16 = _1.f0;
        _14 = T1_RefSlice { f0: _16, f1: _18 };
        _18 = _0.f1;
        _16 = _0.f0;
        _13 = T25_MutSlice { f0: _16, f1: _18 };
        _15 = f304_copy_all(_13, _14);
    }
    return ();
}

/// `alloc::vec::impl-Vec-T-A-2::len<slab::cases::Held, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f174_len(mut _0: *mut u8) -> usize {
    let mut _1: usize = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    _3 = _0;
    _2 = _3;
    _1 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    return _1;
}

/// `alloc::vec::editing::impl-Vec-T-A::swap_remove<slab::cases::Held, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f175_swap_remove(mut _0: *mut u8, mut _1: usize, mut _2: T57_Location) -> T65_Held {
    let mut _3: T65_Held = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T65_Held = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: bool = rt::zeroed();
    let mut _8: T80_RefStr = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: T1_RefSlice = rt::zeroed();
    let mut _11: T81_generated_7f443bcd057b90f4 = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: bool = rt::zeroed();
    let mut _14: usize = rt::zeroed();
    let mut _15: T65_Held = rt::zeroed();
    let mut _16: *mut u8 = rt::zeroed();
    let mut _19: usize = rt::zeroed();
    _6 = _0;
    _4 = f174_len(_6);
    _7 = _4 <= _1;
    if _7 {
        _9 = S0_string_0.get();
        _19 = 19usize;
        _10 = T1_RefSlice { f0: _9, f1: _19 };
        _8 = T80_RefStr { f0: _10 };
        _11 = f287_abort(_8, _2);
        rt::unreachable();
    }
    _12 = _0;
    _5 = f305_remove_last(_12);
    _14 = rt::Int::sub(_4, 1usize);
    _13 = _1 == _14;
    if _13 {
        _15 = _5;
        return _15;
    }
    _16 = _0;
    _3 = f306_replace(_16, _1, _5);
    return _3;
}

/// `core::slice::iter::impl-RefSlice-a-T::iter<slab::cases::Held>`
pub unsafe fn f176_iter(mut _0: T67_RefSlice) -> T66_Iter {
    let mut _1: T66_Iter = rt::zeroed();
    let mut _2: T67_RefSlice = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    _5 = _0.f1;
    _3 = _0.f0;
    _2 = T67_RefSlice { f0: _3, f1: _5 };
    _1 = T66_Iter { f0: _2, f1: 0usize };
    return _1;
}

/// `core::slice::iter::impl-Iterator-for-Iter-a-T::next<slab::cases::Held>`
pub unsafe fn f177_next(mut _0: *mut u8) -> T28_Option {
    let mut _1: T28_Option = rt::zeroed();
    let mut _2: T67_RefSlice = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: T28_Option = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    let mut _16: *mut u8 = rt::zeroed();
    _2 = _0.cast::<T67_RefSlice>().read();
    _3 = _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _5 = _2.f1;
    _4 = _3 >= _5;
    if _4 {
        _6 = T28_Option::v0();
        return _6;
    }
    _7 = rt::Int::add(_3, 1usize);
    _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_7);
    _9 = _3;
    _12 = _2.f1;
    _10 = _2.f0;
    _12 = rt::Int::sub(_12, _9);
    _12 = rt::Int::sub(_12, 1usize);
    _16 = _10.cast::<T65_Held>().wrapping_add(_9).cast::<u8>();
    _8 = _16;
    _1 = T28_Option::v1(_8);
    return _1;
}

/// `core::cmp::impl-PartialEq-for-A-2::eq<u8, impl core::cmp::scalars::impl-PartialEq-for-u8>`
pub unsafe fn f178_eq(mut _0: *mut u8, mut _1: *mut u8) -> bool {
    let mut _2: bool = rt::zeroed();
    let mut _3: T1_RefSlice = rt::zeroed();
    let mut _4: T1_RefSlice = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    _7 = _0.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
    _5 = _0.cast::<*mut u8>().read();
    _3 = T1_RefSlice { f0: _5, f1: _7 };
    _7 = _1.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
    _5 = _1.cast::<*mut u8>().read();
    _4 = T1_RefSlice { f0: _5, f1: _7 };
    _2 = f307_are_equal(_3, _4);
    return _2;
}

/// `core::slice::iter::Iter::impl-Drop::drop<slab::cases::Held>`
pub unsafe fn f179_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `alloc::vec::impl-Drop-for-Vec-T-A::drop<slab::cases::Held, alloc::alloc::Global, impl slab::cases::Held::impl-Drop, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<alloc::alloc::Global>>`
pub unsafe fn f180_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: T64_Header = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: () = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: T11_Global = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: () = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: T11_Global = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _19: () = rt::zeroed();
    _1 = _0;
    _3 = _1;
    _4 = f308_truncate(_3, 0usize);
    _2 = _1.cast::<T64_Header>().read();
    {
        let mut storage = core::mem::MaybeUninit::<T11_Global>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _6 = _1.wrapping_add(rt::pick(12, 24));
        _7 = _6.cast::<T11_Global>().read();
        _5.cast::<T11_Global>().write(_7);
        _8 = _5;
        _9 = _2.f0;
        _11 = _2.f1;
        _10 = f309_deallocate_in(_8, _9, _11);
        _12 = _1.wrapping_add(rt::pick(12, 24));
        _14 = _5.cast::<T11_Global>().read();
        _12.cast::<T11_Global>().write(_14);
        _13 = ();
    }
    _15 = _0.wrapping_add(rt::pick(12, 24));
    _19 = f264_drop(_15);
    return ();
}

/// `slab::cases::fold_all`
pub unsafe fn f181_fold_all(mut _0: u64, mut _1: T1_RefSlice) -> u64 {
    let mut _2: u64 = rt::zeroed();
    let mut _3: u64 = rt::zeroed();
    let mut _4: u64 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: T55_Iter = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: T28_Option = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: u64 = rt::zeroed();
    let mut _12: u64 = rt::zeroed();
    let mut _13: u64 = rt::zeroed();
    let mut _14: u8 = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _18: u32 = rt::zeroed();
    let mut _19: () = rt::zeroed();
    _5 = f95_len(_1);
    _4 = _5 as u64;
    _3 = f152_fold(_0, _4);
    _6 = f133_iter(_1);
    'b0: {
        'b1: {
            {
                let mut storage = core::mem::MaybeUninit::<T55_Iter>::uninit();
                _7 = (&raw mut storage).cast::<u8>();
                _7.cast::<T55_Iter>().write(_6);
                'b2: {
                    'l3: loop {
                        _9 = _7;
                        _8 = f134_next(_9);
                        _18 = rt::Enum::variant_of(&_8);
                        match _18 as u32 {
                            1 => {
                                _10 = rt::field::<_, *mut u8>(&_8, 1, 0);
                                _12 = _3;
                                _14 = _10.read();
                                _13 = _14 as u64;
                                _11 = f152_fold(_12, _13);
                                _3 = _11;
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
                _15 = _7;
                _19 = f160_drop(_15);
            }
            break 'b0;
        }
    }
    _2 = _3;
    return _2;
}

/// `slab::arena::Arena::impl-Drop::drop`
pub unsafe fn f182_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    _1 = _0;
    _5 = f310_drop(_1);
    _1 = _0.wrapping_add(rt::pick(12, 24));
    _5 = f125_drop(_1);
    return ();
}

/// `alloc::vec::impl-Drop-for-Vec-T-A::drop<slab::cache::Track, alloc::alloc::Global, impl slab::cache::Track::impl-Drop, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<alloc::alloc::Global>>`
pub unsafe fn f183_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: T20_Header = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: () = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: T11_Global = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: () = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: T11_Global = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _19: () = rt::zeroed();
    _1 = _0;
    _3 = _1;
    _4 = f311_truncate(_3, 0usize);
    _2 = _1.cast::<T20_Header>().read();
    {
        let mut storage = core::mem::MaybeUninit::<T11_Global>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _6 = _1.wrapping_add(rt::pick(12, 24));
        _7 = _6.cast::<T11_Global>().read();
        _5.cast::<T11_Global>().write(_7);
        _8 = _5;
        _9 = _2.f0;
        _11 = _2.f1;
        _10 = f312_deallocate_in(_8, _9, _11);
        _12 = _1.wrapping_add(rt::pick(12, 24));
        _14 = _5.cast::<T11_Global>().read();
        _12.cast::<T11_Global>().write(_14);
        _13 = ();
    }
    _15 = _0.wrapping_add(rt::pick(12, 24));
    _19 = f264_drop(_15);
    return ();
}

/// `alloc::vec::impl-Drop-for-Vec-T-A::drop<slab::store::Slab, alloc::alloc::Global, impl slab::store::Slab::impl-Drop, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<alloc::alloc::Global>>`
pub unsafe fn f184_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: T10_Header = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: () = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: T11_Global = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: () = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: T11_Global = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _19: () = rt::zeroed();
    _1 = _0;
    _3 = _1;
    _4 = f313_truncate(_3, 0usize);
    _2 = _1.cast::<T10_Header>().read();
    {
        let mut storage = core::mem::MaybeUninit::<T11_Global>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _6 = _1.wrapping_add(rt::pick(12, 24));
        _7 = _6.cast::<T11_Global>().read();
        _5.cast::<T11_Global>().write(_7);
        _8 = _5;
        _9 = _2.f0;
        _11 = _2.f1;
        _10 = f314_deallocate_in(_8, _9, _11);
        _12 = _1.wrapping_add(rt::pick(12, 24));
        _14 = _5.cast::<T11_Global>().read();
        _12.cast::<T11_Global>().write(_14);
        _13 = ();
    }
    _15 = _0.wrapping_add(rt::pick(12, 24));
    _19 = f264_drop(_15);
    return ();
}

/// `slab::policy::impl-Pool::advance`
pub unsafe fn f185_advance(mut _0: *mut u8, mut _1: u64) -> () {
    let mut _2: u64 = rt::zeroed();
    let mut _3: u64 = rt::zeroed();
    _3 = _0.wrapping_add(48).cast::<u64>().read();
    _2 = f103_max(_3, _1);
    _0.wrapping_add(48).cast::<u64>().write(_2);
    return ();
}

/// `alloc::vec::impl-Vec-T-A-2::len<slab::arena::Group, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f186_len(mut _0: *mut u8) -> usize {
    let mut _1: usize = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    _3 = _0;
    _2 = _3;
    _1 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    return _1;
}

/// `core::iter::step::integers::impl-Step-for-u32::is_before`
pub unsafe fn f187_is_before(mut _0: u32, mut _1: u32) -> bool {
    let mut _2: bool = rt::zeroed();
    _2 = _0 < _1;
    return _2;
}

/// `core::iter::step::integers::impl-Step-for-u32::successor`
pub unsafe fn f188_successor(mut _0: u32, mut _1: u32) -> T14_Option {
    let mut _2: T14_Option = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: u32 = rt::zeroed();
    _3 = _0 < _1;
    if _3 {
        _4 = rt::Int::add(_0, 1u32);
        _2 = T14_Option::v1(_4);
    } else {
        _2 = T14_Option::v0();
    }
    return _2;
}

/// `slab::cache::write`
pub unsafe fn f189_write(mut _0: *mut u8, mut _1: *mut u8, mut _2: T1_RefSlice) -> T69_Written {
    let mut _3: T69_Written = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: u32 = rt::zeroed();
    let mut _7: bool = rt::zeroed();
    let mut _8: T69_Written = rt::zeroed();
    let mut _9: u32 = rt::zeroed();
    let mut _10: T14_Option = rt::zeroed();
    let mut _11: T28_Option = rt::zeroed();
    let mut _12: T38_RefSlice = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _14: bool = rt::zeroed();
    let mut _15: usize = rt::zeroed();
    let mut _16: *mut u8 = rt::zeroed();
    let mut _17: T22_Option = rt::zeroed();
    let mut _18: *mut u8 = rt::zeroed();
    let mut _19: *mut u8 = rt::zeroed();
    let mut _20: T23_SliceRef = rt::zeroed();
    let mut _21: u32 = rt::zeroed();
    let mut _23: *mut u8 = rt::zeroed();
    let mut _24: *mut u8 = rt::zeroed();
    let mut _25: T1_RefSlice = rt::zeroed();
    let mut _26: *mut u8 = rt::zeroed();
    let mut _27: () = rt::zeroed();
    let mut _28: T23_SliceRef = rt::zeroed();
    let mut _29: bool = rt::zeroed();
    let mut _30: T69_Written = rt::zeroed();
    let mut _31: u64 = rt::zeroed();
    let mut _32: T22_Option = rt::zeroed();
    let mut _34: *mut u8 = rt::zeroed();
    let mut _35: T1_RefSlice = rt::zeroed();
    let mut _36: T23_SliceRef = rt::zeroed();
    let mut _37: T69_Written = rt::zeroed();
    let mut _38: *mut u8 = rt::zeroed();
    let mut _39: *mut u8 = rt::zeroed();
    let mut _40: () = rt::zeroed();
    let mut _41: T23_SliceRef = rt::zeroed();
    let mut _42: u64 = rt::zeroed();
    let mut _43: u64 = rt::zeroed();
    let mut _44: u64 = rt::zeroed();
    let mut _45: usize = rt::zeroed();
    let mut _46: *mut u8 = rt::zeroed();
    let mut _48: usize = rt::zeroed();
    let mut _49: u32 = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T23_SliceRef>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _7 = f41_is_empty(_2);
        if _7 {
            _8 = T69_Written { f0: 0u32, f1: 0u64 };
            return _8;
        }
        _13 = _1.wrapping_add(rt::pick(12, 24));
        _12 = f82_deref(_13);
        _11 = f315_last(_12);
        _10 = f316_copied(_11);
        _9 = f317_unwrap_or(_10, 0u32);
        _4 = _9 as usize;
        _16 = _1;
        _15 = f79_len(_16);
        _14 = _15 > _4;
        if _14 {
            'b0: {
                'b1: {
                    {
                        let mut storage = core::mem::MaybeUninit::<T23_SliceRef>::uninit();
                        _19 = (&raw mut storage).cast::<u8>();
                        _18 = _1;
                        _17 = f226_pop(_18);
                        _49 = rt::Enum::variant_of(&_17);
                        match _49 as u32 {
                            1 => {
                            }
                            _ => {
                                break 'b1;
                            }
                        }
                        _20 = rt::field::<_, T23_SliceRef>(&_17, 1, 4);
                        _19.cast::<T23_SliceRef>().write(_20);
                        _24 = _19;
                        _48 = _2.f1;
                        _46 = _2.f0;
                        _25 = T1_RefSlice { f0: _46, f1: _48 };
                        _23 = _0;
                        _21 = f27_extend(_23, _24, _25);
                        _26 = _1;
                        _28 = _19.cast::<T23_SliceRef>().read();
                        _27 = f318_push(_26, _28);
                        _29 = _21 > 0u32;
                        if _29 {
                            _31 = _21 as u64;
                            _30 = T69_Written { f0: _21, f1: _31 };
                            return _30;
                        }
                    }
                    break 'b0;
                }
            }
        }
        'b2: {
            'b3: {
                _48 = _2.f1;
                _46 = _2.f0;
                _35 = T1_RefSlice { f0: _46, f1: _48 };
                _34 = _0;
                _32 = f25_append(_34, _35);
                _49 = rt::Enum::variant_of(&_32);
                match _49 as u32 {
                    1 => {
                    }
                    _ => {
                        break 'b3;
                    }
                }
                _36 = rt::field::<_, T23_SliceRef>(&_32, 1, 4);
                _5.cast::<T23_SliceRef>().write(_36);
                break 'b2;
            }
            _37 = T69_Written { f0: 0u32, f1: 0u64 };
            return _37;
        }
        _38 = _5;
        _6 = f23_len(_38);
        _39 = _1;
        _41 = _5.cast::<T23_SliceRef>().read();
        _40 = f318_push(_39, _41);
        _43 = _6 as u64;
        _45 = f319_size_of();
        _44 = _45 as u64;
        _42 = rt::Int::add(_43, _44);
        _3 = T69_Written { f0: _6, f1: _42 };
    }
    return _3;
}

/// `core::ops::impl-Drop-for-T::drop<u32>`
pub unsafe fn f190_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `slab::policy::impl-Pool::average`
pub unsafe fn f191_average(mut _0: *mut u8) -> T40_Option {
    let mut _1: T40_Option = rt::zeroed();
    let mut _2: bool = rt::zeroed();
    let mut _3: u64 = rt::zeroed();
    let mut _4: T40_Option = rt::zeroed();
    let mut _5: u64 = rt::zeroed();
    let mut _6: T82_Result = rt::zeroed();
    let mut _7: u128 = rt::zeroed();
    let mut _8: u128 = rt::zeroed();
    let mut _9: u128 = rt::zeroed();
    let mut _10: u64 = rt::zeroed();
    _3 = _0.wrapping_add(40).cast::<u64>().read();
    _2 = _3 == 0u64;
    if _2 {
        _4 = T40_Option::v0();
        return _4;
    }
    _8 = _0.cast::<u128>().read();
    _10 = _0.wrapping_add(40).cast::<u64>().read();
    _9 = _10 as u128;
    _7 = rt::Int::div(_8, _9);
    _6 = f320_try_from(_7);
    _5 = f321_unwrap_or(_6, 18446744073709551615u64);
    _1 = T40_Option::v1(_5);
    return _1;
}

/// `core::slice::from_raw_parts<slab::cache::Track>`
pub unsafe fn f192_from_raw_parts(mut _0: *mut u8, mut _1: usize) -> T29_RefSlice {
    let mut _2: T29_RefSlice = rt::zeroed();
    let mut _3: T29_RefSlice = rt::zeroed();
    let mut _4: T29_RefSlice = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    _5 = _0;
    _4 = T29_RefSlice { f0: _5, f1: _1 };
    _8 = _4.f1;
    _6 = _4.f0;
    _3 = T29_RefSlice { f0: _6, f1: _8 };
    _8 = _3.f1;
    _6 = _3.f0;
    _2 = T29_RefSlice { f0: _6, f1: _8 };
    return _2;
}

/// `core::slice::index::impl-SliceIndex-a-T-for-usize::get<slab::cache::Track>`
pub unsafe fn f193_get(mut _0: usize, mut _1: T29_RefSlice) -> T28_Option {
    let mut _2: T28_Option = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T28_Option = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    _4 = _1.f1;
    _3 = _0 >= _4;
    if _3 {
        _5 = T28_Option::v0();
        return _5;
    }
    _7 = _0;
    _10 = _1.f1;
    _8 = _1.f0;
    _10 = rt::Int::sub(_10, _7);
    _10 = rt::Int::sub(_10, 1usize);
    _14 = _8.cast::<T39_Track>().wrapping_add(_7).cast::<u8>();
    _6 = _14;
    _2 = T28_Option::v1(_6);
    return _2;
}

/// `alloc::vec::impl-Vec-T::new<slab::store::SliceRef>`
pub unsafe fn f194_new() -> T72_Vec {
    let mut _0: T72_Vec = rt::zeroed();
    let mut _1: usize = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T73_Header = rt::zeroed();
    let mut _6: T11_Global = rt::zeroed();
    _1 = f322_dangling_address();
    _4 = core::ptr::without_provenance_mut::<u8>(0usize);
    _3 = _4.with_addr(_1);
    _2 = _3;
    _5 = T73_Header { f0: _2, f1: 0usize, f2: 0usize };
    _6 = T11_Global {  };
    _0 = T72_Vec { f0: _5, f1: _6 };
    return _0;
}

/// `alloc::vec::impl-DerefSliceMut-for-Vec-T-A::deref_mut<slab::arena::Group, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f195_deref_mut(mut _0: *mut u8) -> T75_MutSlice {
    let mut _1: T75_MutSlice = rt::zeroed();
    let mut _2: T75_MutSlice = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T75_MutSlice = rt::zeroed();
    let mut _6: T75_MutSlice = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    _4 = _0;
    _3 = _4;
    _8 = _3.cast::<*mut u8>().read();
    _7 = _8;
    _9 = _3.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _6 = f323_from_raw_parts_mut(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T75_MutSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T75_MutSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T75_MutSlice { f0: _10, f1: _12 };
    return _1;
}

/// `core::slice::impl-MutSlice-a-T::get_mut<slab::arena::Group, usize, impl core::slice::index::impl-SliceIndex-a-mut-T-for-usize<slab::arena::Group>>`
pub unsafe fn f196_get_mut(mut _0: T75_MutSlice, mut _1: usize) -> T28_Option {
    let mut _2: T28_Option = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: T75_MutSlice = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    _3 = _1;
    _7 = _0.f1;
    _5 = _0.f0;
    _4 = T75_MutSlice { f0: _5, f1: _7 };
    _2 = f324_get(_3, _4);
    return _2;
}

/// `alloc::vec::impl-Vec-T-A::is_empty<slab::store::SliceRef, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f197_is_empty(mut _0: *mut u8) -> bool {
    let mut _1: bool = rt::zeroed();
    let mut _2: usize = rt::zeroed();
    _2 = f79_len(_0);
    _1 = _2 == 0usize;
    return _1;
}

/// `slab::arena::impl-Meta::weight`
pub unsafe fn f198_weight(mut _0: *mut u8) -> T74_Weight {
    let mut _1: T74_Weight = rt::zeroed();
    let mut _2: bool = rt::zeroed();
    let mut _3: T74_Weight = rt::zeroed();
    let mut _4: u64 = rt::zeroed();
    let mut _5: u64 = rt::zeroed();
    let mut _6: u64 = rt::zeroed();
    let mut _7: u64 = rt::zeroed();
    _2 = f249_is_kept(_0);
    if _2 {
        _4 = _0.cast::<u64>().read();
        _5 = _0.cast::<u64>().read();
        _3 = T74_Weight { f0: _4, f1: _5, f2: 0u64, f3: 0u64 };
        return _3;
    }
    _6 = _0.cast::<u64>().read();
    _7 = _0.wrapping_add(8).cast::<u64>().read();
    _1 = T74_Weight { f0: _6, f1: 0u64, f2: _7, f3: 1u64 };
    return _1;
}

/// `slab::policy::impl-Pool::change`
pub unsafe fn f199_change(mut _0: *mut u8, mut _1: T74_Weight, mut _2: T74_Weight) -> bool {
    let mut _3: bool = rt::zeroed();
    let mut _4: u64 = rt::zeroed();
    let mut _5: T40_Option = rt::zeroed();
    let mut _6: u64 = rt::zeroed();
    let mut _7: u64 = rt::zeroed();
    let mut _8: u64 = rt::zeroed();
    let mut _9: u64 = rt::zeroed();
    let mut _10: u64 = rt::zeroed();
    let mut _11: u64 = rt::zeroed();
    let mut _12: u64 = rt::zeroed();
    let mut _13: u64 = rt::zeroed();
    let mut _14: u64 = rt::zeroed();
    let mut _15: u128 = rt::zeroed();
    let mut _16: u128 = rt::zeroed();
    let mut _17: u128 = rt::zeroed();
    let mut _18: u128 = rt::zeroed();
    let mut _19: u128 = rt::zeroed();
    let mut _20: u64 = rt::zeroed();
    let mut _21: u64 = rt::zeroed();
    let mut _22: u64 = rt::zeroed();
    let mut _23: u64 = rt::zeroed();
    let mut _24: u64 = rt::zeroed();
    let mut _25: u64 = rt::zeroed();
    let mut _26: u64 = rt::zeroed();
    let mut _30: u32 = rt::zeroed();
    'b0: {
        'b1: {
            _7 = _0.wrapping_add(24).cast::<u64>().read();
            _8 = _1.f0;
            _6 = rt::Int::sub(_7, _8);
            _9 = _2.f0;
            _5 = f89_checked_add(_6, _9);
            _30 = rt::Enum::variant_of(&_5);
            match _30 as u32 {
                1 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _4 = rt::field::<_, u64>(&_5, 1, 8);
            break 'b0;
        }
        return false;
    }
    _0.wrapping_add(24).cast::<u64>().write(_4);
    _12 = _0.wrapping_add(32).cast::<u64>().read();
    _13 = _1.f1;
    _11 = rt::Int::sub(_12, _13);
    _14 = _2.f1;
    _10 = rt::Int::add(_11, _14);
    _0.wrapping_add(32).cast::<u64>().write(_10);
    _17 = _0.cast::<u128>().read();
    _20 = _1.f2;
    _18 = _20 as u128;
    _16 = rt::Int::sub(_17, _18);
    _21 = _2.f2;
    _19 = _21 as u128;
    _15 = rt::Int::add(_16, _19);
    _0.cast::<u128>().write(_15);
    _24 = _0.wrapping_add(40).cast::<u64>().read();
    _25 = _1.f3;
    _23 = rt::Int::sub(_24, _25);
    _26 = _2.f3;
    _22 = rt::Int::add(_23, _26);
    _0.wrapping_add(40).cast::<u64>().write(_22);
    _3 = true;
    return _3;
}

/// `slab::arena::Group::impl-Drop::drop`
pub unsafe fn f200_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    _1 = _0.wrapping_add(48);
    _5 = f325_drop(_1);
    return ();
}

/// `alloc::vec::impl-Vec-T-A::push<slab::arena::Group, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f201_push(mut _0: *mut u8, mut _1: T70_Group) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: bool = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _14: () = rt::zeroed();
    let mut _15: usize = rt::zeroed();
    _3 = _0;
    _2 = _3;
    _4 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _6 = _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
    _5 = _4 == _6;
    if _5 {
        _8 = size_of::<T70_Group>();
        _7 = f219_doubled(_4, _8);
        _10 = _0.wrapping_add(rt::pick(12, 24));
        _11 = _2.cast::<*mut u8>().read();
        _9 = f326_grow_to(_10, _11, _4, _7);
        _2.cast::<*mut u8>().write(_9);
        _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().write(_7);
    }
    _13 = _2.cast::<*mut u8>().read();
    _12 = f327_slot(_13, _4);
    _12.cast::<T70_Group>().write(_1);
    _14 = ();
    _15 = rt::Int::add(_4, 1usize);
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_15);
    return ();
}

/// `core::slice::from_raw_parts_mut<slab::cache::Track>`
pub unsafe fn f202_from_raw_parts_mut(mut _0: *mut u8, mut _1: usize) -> T30_MutSlice {
    let mut _2: T30_MutSlice = rt::zeroed();
    let mut _3: T30_MutSlice = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T30_MutSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    _4 = size_of::<[T39_Track; 0]>();
    _6 = _0;
    _5 = T30_MutSlice { f0: _6, f1: _1 };
    _9 = _5.f1;
    _7 = _5.f0;
    _3 = T30_MutSlice { f0: _7, f1: _9 };
    _9 = _3.f1;
    _7 = _3.f0;
    _2 = T30_MutSlice { f0: _7, f1: _9 };
    return _2;
}

/// `core::slice::index::impl-SliceIndex-a-mut-T-for-usize::get<slab::cache::Track>`
pub unsafe fn f203_get(mut _0: usize, mut _1: T30_MutSlice) -> T28_Option {
    let mut _2: T28_Option = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T29_RefSlice = rt::zeroed();
    let mut _6: T28_Option = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: T30_MutSlice = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    _11 = _1.f1;
    _9 = _1.f0;
    _5 = T29_RefSlice { f0: _9, f1: _11 };
    _4 = f328_len(_5);
    _3 = _0 >= _4;
    if _3 {
        _6 = T28_Option::v0();
        return _6;
    }
    _11 = _1.f1;
    _9 = _1.f0;
    _8 = T30_MutSlice { f0: _9, f1: _11 };
    _7 = f329_index_mut(_8, _0);
    _2 = T28_Option::v1(_7);
    return _2;
}

/// `core::mem::replace<core::option::Option<slab::arena::GroupId>>`
pub unsafe fn f204_replace(mut _0: *mut u8, mut _1: T3_Option) -> T3_Option {
    let mut _2: T3_Option = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: T3_Option = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: () = rt::zeroed();
    _3 = _0;
    _5 = _3;
    _4 = _5.cast::<T3_Option>().read();
    _3.cast::<T3_Option>().write(_1);
    _6 = ();
    _2 = _4;
    return _2;
}

/// `std::collections::vec_deque::capacity::make_room<slab::arena::GroupId>`
pub unsafe fn f205_make_room(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> () {
    let mut _4: bool = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: T34_Slots = rt::zeroed();
    let mut _9: T34_Slots = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: T34_Slots = rt::zeroed();
    let mut _13: usize = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    let mut _18: () = rt::zeroed();
    _7 = _0;
    _6 = f206_capacity(_7);
    _5 = rt::Int::sub(_6, _2);
    _4 = _3 > _5;
    if _4 {
        _12 = f222_new();
        _11 = _0;
        _9 = f330_replace(_11, _12);
        _13 = _1.cast::<usize>().read();
        _8 = f331_grown(_9, _13, _2, _3);
        _14 = _0;
        _18 = f229_drop(_14);
        _14.cast::<T34_Slots>().write(_8);
        _1.cast::<usize>().write(0usize);
    }
    return ();
}

/// `alloc::vec::block::impl-Slots-T-2::capacity<slab::arena::GroupId>`
pub unsafe fn f206_capacity(mut _0: *mut u8) -> usize {
    let mut _1: usize = rt::zeroed();
    _1 = _0.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
    return _1;
}

/// `std::collections::vec_deque::ring::position`
pub unsafe fn f207_position(mut _0: usize, mut _1: usize, mut _2: usize) -> usize {
    let mut _3: usize = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: bool = rt::zeroed();
    _4 = rt::Int::sub(_0, _1);
    _5 = _2 < _4;
    if _5 {
        _3 = rt::Int::add(_1, _2);
    } else {
        _3 = rt::Int::sub(_2, _4);
    }
    return _3;
}

/// `alloc::vec::block::impl-Slots-T::put<slab::arena::GroupId>`
pub unsafe fn f208_put(mut _0: *mut u8, mut _1: usize, mut _2: T0_GroupId) -> () {
    let mut _3: T84_MutSlice = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: () = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    _4 = _0;
    _3 = f332_as_mut_slice(_4);
    _5 = _1;
    _10 = _3.f1;
    _8 = _3.f0;
    _10 = rt::Int::sub(_10, _5);
    _10 = rt::Int::sub(_10, 1usize);
    _14 = _8.cast::<T83_Slot>().wrapping_add(_5).cast::<u8>();
    _6 = _14;
    _7 = f333_put(_6, _2);
    return ();
}

/// `alloc::vec::impl-DerefSlice-for-Vec-T-A::deref<slab::arena::Group, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f209_deref(mut _0: *mut u8) -> T76_RefSlice {
    let mut _1: T76_RefSlice = rt::zeroed();
    let mut _2: T76_RefSlice = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T76_RefSlice = rt::zeroed();
    let mut _6: T76_RefSlice = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    _4 = _0;
    _3 = _4;
    _8 = _3.cast::<*mut u8>().read();
    _7 = _8;
    _9 = _3.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _6 = f334_from_raw_parts(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T76_RefSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T76_RefSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T76_RefSlice { f0: _10, f1: _12 };
    return _1;
}

/// `core::slice::impl-RefSlice-a-T::get<slab::arena::Group, usize, impl core::slice::index::impl-SliceIndex-a-T-for-usize<slab::arena::Group>>`
pub unsafe fn f210_get(mut _0: T76_RefSlice, mut _1: usize) -> T28_Option {
    let mut _2: T28_Option = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: T76_RefSlice = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    _3 = _1;
    _7 = _0.f1;
    _5 = _0.f0;
    _4 = T76_RefSlice { f0: _5, f1: _7 };
    _2 = f335_get(_3, _4);
    return _2;
}

/// `std::collections::vec_deque::impl-VecDeque-T::len<slab::arena::GroupId>`
pub unsafe fn f211_len(mut _0: *mut u8) -> usize {
    let mut _1: usize = rt::zeroed();
    _1 = _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
    return _1;
}

/// `core::num::unsigned::arithmetic::impl-usize::saturating_mul`
pub unsafe fn f212_saturating_mul(mut _0: usize, mut _1: usize) -> usize {
    let mut _2: usize = rt::zeroed();
    _2 = _0.saturating_mul(_1);
    return _2;
}

/// `core::cmp::impl-usize::max`
pub unsafe fn f213_max(mut _0: usize, mut _1: usize) -> usize {
    let mut _2: usize = rt::zeroed();
    _2 = Ord::max(_0, _1);
    return _2;
}

/// `slab::cache::impl-Cache::is_stale`
pub unsafe fn f214_is_stale(mut _0: *mut u8, mut _1: u32) -> bool {
    let mut _2: bool = rt::zeroed();
    let mut _3: u64 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: T40_Option = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: T28_Option = rt::zeroed();
    let mut _10: T29_RefSlice = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    let mut _13: T28_Option = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    let mut _15: T31_Option = rt::zeroed();
    let mut _16: *mut u8 = rt::zeroed();
    let mut _17: T0_GroupId = rt::zeroed();
    let mut _18: T27_Meta = rt::zeroed();
    let mut _19: u64 = rt::zeroed();
    let mut _23: u32 = rt::zeroed();
    'b0: {
        'b1: {
            _8 = _0.wrapping_add(rt::pick(48, 80));
            _7 = f51_pool(_8);
            _6 = f191_average(_7);
            _23 = rt::Enum::variant_of(&_6);
            match _23 as u32 {
                1 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _3 = rt::field::<_, u64>(&_6, 1, 8);
            break 'b0;
        }
        return false;
    }
    'b2: {
        'b3: {
            _11 = _0.wrapping_add(rt::pick(160, 208));
            _10 = f48_deref(_11);
            _12 = _1 as usize;
            _9 = f49_get(_10, _12);
            _23 = rt::Enum::variant_of(&_9);
            match _23 as u32 {
                1 => {
                }
                _ => {
                    break 'b3;
                }
            }
            _4 = rt::field::<_, *mut u8>(&_9, 1, 0);
            break 'b2;
        }
        return false;
    }
    'b4: {
        'b5: {
            _14 = _4.wrapping_add(40);
            _13 = f336_front(_14);
            _23 = rt::Enum::variant_of(&_13);
            match _23 as u32 {
                1 => {
                }
                _ => {
                    break 'b5;
                }
            }
            _5 = rt::field::<_, *mut u8>(&_13, 1, 0);
            break 'b4;
        }
        return false;
    }
    _16 = _0.wrapping_add(rt::pick(48, 80));
    _17 = _5.cast::<T0_GroupId>().read();
    _15 = f58_meta(_16, _17);
    _23 = rt::Enum::variant_of(&_15);
    match _23 as u32 {
        1 => {
            _18 = rt::field::<_, T27_Meta>(&_15, 1, 0);
            _19 = _18.f5;
            _2 = _19 <= _3;
        }
        0 => {
            _2 = false;
        }
        _ => {
            rt::unreachable();
        }
    }
    return _2;
}

/// `core::mem::replace<u64>`
pub unsafe fn f215_replace(mut _0: *mut u8, mut _1: u64) -> u64 {
    let mut _2: u64 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: u64 = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: () = rt::zeroed();
    _3 = _0;
    _5 = _3;
    _4 = _5.cast::<u64>().read();
    _3.cast::<u64>().write(_1);
    _6 = ();
    _2 = _4;
    return _2;
}

/// `slab::policy::impl-Pool::owed`
pub unsafe fn f216_owed(mut _0: *mut u8, mut _1: u64, mut _2: u64, mut _3: bool) -> u64 {
    let mut _4: u64 = rt::zeroed();
    let mut _5: u128 = rt::zeroed();
    let mut _6: u64 = rt::zeroed();
    let mut _7: u64 = rt::zeroed();
    let mut _8: bool = rt::zeroed();
    let mut _9: u64 = rt::zeroed();
    let mut _10: u64 = rt::zeroed();
    let mut _11: u128 = rt::zeroed();
    let mut _12: u128 = rt::zeroed();
    let mut _13: u64 = rt::zeroed();
    let mut _14: T82_Result = rt::zeroed();
    let mut _15: u128 = rt::zeroed();
    let mut _16: u128 = rt::zeroed();
    let mut _17: u64 = rt::zeroed();
    let mut _18: u64 = rt::zeroed();
    let mut _19: u64 = rt::zeroed();
    let mut _20: u64 = rt::zeroed();
    _9 = _0.wrapping_add(24).cast::<u64>().read();
    _10 = f337_target(_0);
    _8 = _9 <= _10;
    if _8 {
        return 0u64;
    }
    _11 = _2 as u128;
    _13 = _0.wrapping_add(24).cast::<u64>().read();
    _12 = _13 as u128;
    _5 = rt::Int::mul(_11, _12);
    _18 = f337_target(_0);
    _17 = f103_max(_18, 1u64);
    _16 = _17 as u128;
    _15 = rt::Int::div(_5, _16);
    _14 = f320_try_from(_15);
    _6 = f321_unwrap_or(_14, 18446744073709551615u64);
    if _3 {
        _7 = f76_saturating_mul(_6, 2u64);
    } else {
        _7 = _6;
    }
    _19 = f110_saturating_add(_1, _7);
    _20 = f246_reclaimable(_0);
    _4 = f101_min(_19, _20);
    return _4;
}

/// `core::slice::from_raw_parts<slab::store::SliceRef>`
pub unsafe fn f217_from_raw_parts(mut _0: *mut u8, mut _1: usize) -> T32_RefSlice {
    let mut _2: T32_RefSlice = rt::zeroed();
    let mut _3: T32_RefSlice = rt::zeroed();
    let mut _4: T32_RefSlice = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    _5 = _0;
    _4 = T32_RefSlice { f0: _5, f1: _1 };
    _8 = _4.f1;
    _6 = _4.f0;
    _3 = T32_RefSlice { f0: _6, f1: _8 };
    _8 = _3.f1;
    _6 = _3.f0;
    _2 = T32_RefSlice { f0: _6, f1: _8 };
    return _2;
}

/// `core::slice::index::impl-SliceIndex-a-T-for-usize::get<slab::store::SliceRef>`
pub unsafe fn f218_get(mut _0: usize, mut _1: T32_RefSlice) -> T28_Option {
    let mut _2: T28_Option = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T28_Option = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    _4 = _1.f1;
    _3 = _0 >= _4;
    if _3 {
        _5 = T28_Option::v0();
        return _5;
    }
    _7 = _0;
    _10 = _1.f1;
    _8 = _1.f0;
    _10 = rt::Int::sub(_10, _7);
    _10 = rt::Int::sub(_10, 1usize);
    _14 = _8.cast::<T23_SliceRef>().wrapping_add(_7).cast::<u8>();
    _6 = _14;
    _2 = T28_Option::v1(_6);
    return _2;
}

/// `alloc::vec::buffer::doubled`
pub unsafe fn f219_doubled(mut _0: usize, mut _1: usize) -> usize {
    let mut _2: usize = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    _3 = rt::Int::mul(2usize, _0);
    _4 = f338_least_capacity(_1);
    _2 = f213_max(_3, _4);
    return _2;
}

/// `alloc::vec::buffer::grow_to<u32, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f220_grow_to(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> *mut u8 {
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: T11_Global = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: T11_Global = rt::zeroed();
    _5 = size_of::<u32>();
    _6 = align_of::<u32>();
    {
        let mut storage = core::mem::MaybeUninit::<T11_Global>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        _9 = _0;
        _10 = _9.cast::<T11_Global>().read();
        _7.cast::<T11_Global>().write(_10);
        _11 = _7;
        _12 = _1;
        _8 = f339_resize_or_abort(_11, _12, _2, _3, _5, _6);
        _14 = _7.cast::<T11_Global>().read();
        _0.cast::<T11_Global>().write(_14);
        _13 = ();
        _4 = _8;
    }
    return _4;
}

/// `alloc::vec::slot<u32>`
pub unsafe fn f221_slot(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<u32>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _2 = _3.with_addr(_4);
    return _2;
}

/// `alloc::vec::block::impl-Slots-T-2::new<slab::arena::GroupId>`
pub unsafe fn f222_new() -> T34_Slots {
    let mut _0: T34_Slots = rt::zeroed();
    let mut _1: usize = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    _1 = f340_dangling_address();
    _4 = core::ptr::without_provenance_mut::<u8>(0usize);
    _3 = _4.with_addr(_1);
    _2 = _3;
    _0 = T34_Slots { f0: _2, f1: 0usize };
    return _0;
}

/// `std::collections::vec_deque::ring::next`
pub unsafe fn f223_next(mut _0: usize, mut _1: usize) -> usize {
    let mut _2: usize = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    _3 = rt::Int::add(_1, 1usize);
    _4 = _3 == _0;
    if _4 {
        _2 = 0usize;
    } else {
        _2 = _3;
    }
    return _2;
}

/// `alloc::vec::block::impl-Slots-T-2::take<slab::arena::GroupId>`
pub unsafe fn f224_take(mut _0: *mut u8, mut _1: usize) -> T0_GroupId {
    let mut _2: T0_GroupId = rt::zeroed();
    let mut _3: T84_MutSlice = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    _4 = _0;
    _3 = f332_as_mut_slice(_4);
    _5 = _1;
    _9 = _3.f1;
    _7 = _3.f0;
    _9 = rt::Int::sub(_9, _5);
    _9 = rt::Int::sub(_9, 1usize);
    _13 = _7.cast::<T83_Slot>().wrapping_add(_5).cast::<u8>();
    _6 = _13;
    _2 = f341_take(_6);
    return _2;
}

/// `slab::arena::impl-Arena::take`
pub unsafe fn f225_take(mut _0: *mut u8, mut _1: u32) -> T78_Option {
    let mut _2: T78_Option = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: T74_Weight = rt::zeroed();
    let mut _5: T72_Vec = rt::zeroed();
    let mut _6: T28_Option = rt::zeroed();
    let mut _7: T75_MutSlice = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: T78_Option = rt::zeroed();
    let mut _12: bool = rt::zeroed();
    let mut _13: bool = rt::zeroed();
    let mut _14: bool = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _16: T78_Option = rt::zeroed();
    let mut _17: bool = rt::zeroed();
    let mut _18: bool = rt::zeroed();
    let mut _20: *mut u8 = rt::zeroed();
    let mut _21: T74_Weight = rt::zeroed();
    let mut _22: *mut u8 = rt::zeroed();
    let mut _23: T74_Weight = rt::zeroed();
    let mut _24: T78_Option = rt::zeroed();
    let mut _25: T12_Vec = rt::zeroed();
    let mut _26: *mut u8 = rt::zeroed();
    let mut _27: T72_Vec = rt::zeroed();
    let mut _28: *mut u8 = rt::zeroed();
    let mut _29: () = rt::zeroed();
    let mut _30: T77_Taken = rt::zeroed();
    let mut _31: u64 = rt::zeroed();
    let mut _32: *mut u8 = rt::zeroed();
    let mut _35: u32 = rt::zeroed();
    let mut _36: () = rt::zeroed();
    _8 = _0;
    _7 = f195_deref_mut(_8);
    _9 = _1 as usize;
    _6 = f196_get_mut(_7, _9);
    _35 = rt::Enum::variant_of(&_6);
    match _35 as u32 {
        1 => {
            _10 = rt::field::<_, *mut u8>(&_6, 1, 0);
            _3 = _10;
        }
        0 => {
            _11 = T78_Option::v0();
            return _11;
        }
        _ => {
            rt::unreachable();
        }
    }
    'b0: {
        'b1: {
            'b2: {
                'b3: {
                    _14 = _3.wrapping_add(8).cast::<bool>().read();
                    _12 = !_14;
                    if _12 {
                    } else {
                        break 'b3;
                    }
                    break 'b2;
                }
                _15 = _3.wrapping_add(16);
                _13 = f249_is_kept(_15);
                if _13 {
                } else {
                    break 'b1;
                }
            }
            _16 = T78_Option::v0();
            return _16;
        }
    }
    _4 = T74_Weight { f0: 0u64, f1: 0u64, f2: 0u64, f3: 0u64 };
    _22 = _3.wrapping_add(16);
    _21 = f198_weight(_22);
    _23 = _4;
    _20 = _0.wrapping_add(rt::pick(32, 48));
    _18 = f199_change(_20, _21, _23);
    _17 = !_18;
    if _17 {
        _24 = T78_Option::v0();
        return _24;
    }
    _3.wrapping_add(8).cast::<bool>().write(false);
    _25 = f88_new();
    _32 = _3.wrapping_add(rt::pick(60, 72));
    _36 = f125_drop(_32);
    _32.cast::<T12_Vec>().write(_25);
    _26 = _3.wrapping_add(48);
    _27 = f194_new();
    _5 = f342_replace(_26, _27);
    _28 = _0.wrapping_add(rt::pick(12, 24));
    _29 = f66_push(_28, _1);
    _31 = _3.wrapping_add(16).cast::<u64>().read();
    _30 = T77_Taken { f0: _31, f1: _5 };
    _2 = T78_Option::v1(_30);
    return _2;
}

/// `alloc::vec::editing::impl-Vec-T-A::pop<slab::store::SliceRef, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f226_pop(mut _0: *mut u8) -> T22_Option {
    let mut _1: T22_Option = rt::zeroed();
    let mut _2: bool = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T22_Option = rt::zeroed();
    let mut _6: T23_SliceRef = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    _4 = _0;
    _3 = f79_len(_4);
    _2 = _3 == 0usize;
    if _2 {
        _5 = T22_Option::v0();
        return _5;
    }
    _7 = _0;
    _6 = f343_remove_last(_7);
    _1 = T22_Option::v1(_6);
    return _1;
}

/// `alloc::vec::impl-Drop-for-Vec-T-A::drop<slab::store::SliceRef, alloc::alloc::Global, impl slab::store::SliceRef::impl-Drop, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<alloc::alloc::Global>>`
pub unsafe fn f227_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: T73_Header = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: () = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: T11_Global = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: () = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: T11_Global = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _19: () = rt::zeroed();
    _1 = _0;
    _3 = _1;
    _4 = f344_truncate(_3, 0usize);
    _2 = _1.cast::<T73_Header>().read();
    {
        let mut storage = core::mem::MaybeUninit::<T11_Global>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _6 = _1.wrapping_add(rt::pick(12, 24));
        _7 = _6.cast::<T11_Global>().read();
        _5.cast::<T11_Global>().write(_7);
        _8 = _5;
        _9 = _2.f0;
        _11 = _2.f1;
        _10 = f345_deallocate_in(_8, _9, _11);
        _12 = _1.wrapping_add(rt::pick(12, 24));
        _14 = _5.cast::<T11_Global>().read();
        _12.cast::<T11_Global>().write(_14);
        _13 = ();
    }
    _15 = _0.wrapping_add(rt::pick(12, 24));
    _19 = f264_drop(_15);
    return ();
}

/// `std::collections::vec_deque::impl-VecDeque-T-2::clear<slab::arena::GroupId, impl core::ops::impl-Drop-for-T<slab::arena::GroupId>>`
pub unsafe fn f228_clear(mut _0: *mut u8) -> () {
    let mut _1: T84_MutSlice = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _4: T84_MutSlice = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: () = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    _2 = _0;
    _1 = f332_as_mut_slice(_2);
    _5 = _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _6 = _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
    _10 = _1.f1;
    _8 = _1.f0;
    _4 = T84_MutSlice { f0: _8, f1: _10 };
    _7 = f346_drop_range(_4, _5, 0usize, _6);
    _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(0usize);
    _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().write(0usize);
    return ();
}

/// `alloc::vec::block::impl-Drop-for-Slots-T::drop<slab::arena::GroupId>`
pub unsafe fn f229_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: () = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    _1 = _0;
    _4 = _1.cast::<*mut u8>().read();
    _2 = _4;
    _5 = _1.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
    _3 = f347_deallocate_if_any(_2, _5);
    return ();
}

/// `slab::arena::impl-Arena::at`
pub unsafe fn f230_at(mut _0: *mut u8, mut _1: u32) -> T31_Option {
    let mut _2: T31_Option = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: T28_Option = rt::zeroed();
    let mut _5: T76_RefSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: T31_Option = rt::zeroed();
    let mut _10: bool = rt::zeroed();
    let mut _11: T27_Meta = rt::zeroed();
    let mut _15: u32 = rt::zeroed();
    _6 = _0;
    _5 = f209_deref(_6);
    _7 = _1 as usize;
    _4 = f210_get(_5, _7);
    _15 = rt::Enum::variant_of(&_4);
    match _15 as u32 {
        1 => {
            _8 = rt::field::<_, *mut u8>(&_4, 1, 0);
            _3 = _8;
        }
        0 => {
            _9 = T31_Option::v0();
            return _9;
        }
        _ => {
            rt::unreachable();
        }
    }
    _10 = _3.wrapping_add(8).cast::<bool>().read();
    if _10 {
        _11 = _3.wrapping_add(16).cast::<T27_Meta>().read();
        _2 = T31_Option::v1(_11);
    } else {
        _2 = T31_Option::v0();
    }
    return _2;
}

/// `core::num::overflow::impl-Overflow-for-usize::overflow`
pub unsafe fn f231_overflow(mut _0: usize) -> T36_TryFromIntError {
    let mut _1: T36_TryFromIntError = rt::zeroed();
    let mut _2: T37_IntErrorKind = rt::zeroed();
    _2 = T37_IntErrorKind::v2();
    _1 = T36_TryFromIntError { f0: _2 };
    return _1;
}

/// `core::slice::from_raw_parts<u32>`
pub unsafe fn f232_from_raw_parts(mut _0: *mut u8, mut _1: usize) -> T38_RefSlice {
    let mut _2: T38_RefSlice = rt::zeroed();
    let mut _3: T38_RefSlice = rt::zeroed();
    let mut _4: T38_RefSlice = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    _5 = _0;
    _4 = T38_RefSlice { f0: _5, f1: _1 };
    _8 = _4.f1;
    _6 = _4.f0;
    _3 = T38_RefSlice { f0: _6, f1: _8 };
    _8 = _3.f1;
    _6 = _3.f0;
    _2 = T38_RefSlice { f0: _6, f1: _8 };
    return _2;
}

/// `core::slice::index::impl-SliceIndex-a-T-for-usize::get<u32>`
pub unsafe fn f233_get(mut _0: usize, mut _1: T38_RefSlice) -> T28_Option {
    let mut _2: T28_Option = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T28_Option = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    _4 = _1.f1;
    _3 = _0 >= _4;
    if _3 {
        _5 = T28_Option::v0();
        return _5;
    }
    _7 = _0;
    _10 = _1.f1;
    _8 = _1.f0;
    _10 = rt::Int::sub(_10, _7);
    _10 = rt::Int::sub(_10, 1usize);
    _14 = _8.cast::<u32>().wrapping_add(_7).cast::<u8>();
    _6 = _14;
    _2 = T28_Option::v1(_6);
    return _2;
}

/// `core::ops::impl-Drop-for-T::drop<core::num::TryFromIntError>`
pub unsafe fn f234_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `alloc::vec::impl-Vec-T::new<slab::arena::Group>`
pub unsafe fn f235_new() -> T16_Vec {
    let mut _0: T16_Vec = rt::zeroed();
    let mut _1: usize = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T17_Header = rt::zeroed();
    let mut _6: T11_Global = rt::zeroed();
    _1 = f348_dangling_address();
    _4 = core::ptr::without_provenance_mut::<u8>(0usize);
    _3 = _4.with_addr(_1);
    _2 = _3;
    _5 = T17_Header { f0: _2, f1: 0usize, f2: 0usize };
    _6 = T11_Global {  };
    _0 = T16_Vec { f0: _5, f1: _6 };
    return _0;
}

/// `slab::policy::impl-Pool::new`
pub unsafe fn f236_new(mut _0: u64) -> T18_Pool {
    let mut _1: T18_Pool = rt::zeroed();
    _1 = T18_Pool { f0: _0, f1: 0u64, f2: 0u64, f3: 0u128, f4: 0u64, f5: 0u64 };
    return _1;
}

/// `alloc::vec::buffer::dangling_address<slab::cache::Track>`
pub unsafe fn f237_dangling_address() -> usize {
    let mut _0: usize = rt::zeroed();
    let mut _1: usize = rt::zeroed();
    let mut _2: bool = rt::zeroed();
    _1 = align_of::<T39_Track>();
    _2 = _1 < 16usize;
    if _2 {
        _0 = 16usize;
    } else {
        _0 = _1;
    }
    return _0;
}

/// `alloc::vec::buffer::dangling_address<u32>`
pub unsafe fn f238_dangling_address() -> usize {
    let mut _0: usize = rt::zeroed();
    let mut _1: usize = rt::zeroed();
    let mut _2: bool = rt::zeroed();
    _1 = align_of::<u32>();
    _2 = _1 < 16usize;
    if _2 {
        _0 = 16usize;
    } else {
        _0 = _1;
    }
    return _0;
}

/// `alloc::vec::impl-Vec-T-A-2::len<u32, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f239_len(mut _0: *mut u8) -> usize {
    let mut _1: usize = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    _3 = _0;
    _2 = _3;
    _1 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    return _1;
}

/// `alloc::vec::impl-Vec-T-A::remove_last<u32, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f240_remove_last(mut _0: *mut u8) -> u32 {
    let mut _1: u32 = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    _3 = _0;
    _2 = _3;
    _4 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _5 = rt::Int::sub(_4, 1usize);
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_5);
    _8 = _2.cast::<*mut u8>().read();
    _9 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _7 = f221_slot(_8, _9);
    _6 = _7;
    _1 = _6.cast::<u32>().read();
    return _1;
}

/// `alloc::vec::buffer::grow_to<slab::cache::Track, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f241_grow_to(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> *mut u8 {
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: T11_Global = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: T11_Global = rt::zeroed();
    _5 = size_of::<T39_Track>();
    _6 = align_of::<T39_Track>();
    {
        let mut storage = core::mem::MaybeUninit::<T11_Global>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        _9 = _0;
        _10 = _9.cast::<T11_Global>().read();
        _7.cast::<T11_Global>().write(_10);
        _11 = _7;
        _12 = _1;
        _8 = f339_resize_or_abort(_11, _12, _2, _3, _5, _6);
        _14 = _7.cast::<T11_Global>().read();
        _0.cast::<T11_Global>().write(_14);
        _13 = ();
        _4 = _8;
    }
    return _4;
}

/// `alloc::vec::slot<slab::cache::Track>`
pub unsafe fn f242_slot(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T39_Track>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _2 = _3.with_addr(_4);
    return _2;
}

/// `slab::cache::write_whole`
pub unsafe fn f243_write_whole(mut _0: *mut u8, mut _1: *mut u8, mut _2: T1_RefSlice) -> T40_Option {
    let mut _3: T40_Option = rt::zeroed();
    let mut _4: u32 = rt::zeroed();
    let mut _5: u32 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: u64 = rt::zeroed();
    let mut _8: T14_Option = rt::zeroed();
    let mut _9: T35_Result = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: u32 = rt::zeroed();
    let mut _13: T40_Option = rt::zeroed();
    let mut _14: T14_Option = rt::zeroed();
    let mut _15: u32 = rt::zeroed();
    let mut _16: T40_Option = rt::zeroed();
    let mut _17: T22_Option = rt::zeroed();
    let mut _19: *mut u8 = rt::zeroed();
    let mut _20: T1_RefSlice = rt::zeroed();
    let mut _21: T23_SliceRef = rt::zeroed();
    let mut _22: T40_Option = rt::zeroed();
    let mut _23: u64 = rt::zeroed();
    let mut _24: u64 = rt::zeroed();
    let mut _25: u32 = rt::zeroed();
    let mut _26: *mut u8 = rt::zeroed();
    let mut _27: u64 = rt::zeroed();
    let mut _28: usize = rt::zeroed();
    let mut _29: *mut u8 = rt::zeroed();
    let mut _30: () = rt::zeroed();
    let mut _31: T23_SliceRef = rt::zeroed();
    let mut _32: *mut u8 = rt::zeroed();
    let mut _33: () = rt::zeroed();
    let mut _34: *mut u8 = rt::zeroed();
    let mut _36: usize = rt::zeroed();
    let mut _37: u32 = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T23_SliceRef>::uninit();
        _6 = (&raw mut storage).cast::<u8>();
        _11 = _1;
        _10 = f79_len(_11);
        _9 = f80_try_from(_10);
        _8 = f84_ok(_9);
        _37 = rt::Enum::variant_of(&_8);
        match _37 as u32 {
            1 => {
                _12 = rt::field::<_, u32>(&_8, 1, 4);
                _4 = _12;
            }
            0 => {
                _13 = T40_Option::v0();
                return _13;
            }
            _ => {
                rt::unreachable();
            }
        }
        _14 = f94_checked_add(_4, 1u32);
        _37 = rt::Enum::variant_of(&_14);
        match _37 as u32 {
            1 => {
                _15 = rt::field::<_, u32>(&_14, 1, 4);
                _5 = _15;
            }
            0 => {
                _16 = T40_Option::v0();
                return _16;
            }
            _ => {
                rt::unreachable();
            }
        }
        _36 = _2.f1;
        _34 = _2.f0;
        _20 = T1_RefSlice { f0: _34, f1: _36 };
        _19 = _0;
        _17 = f26_append_whole(_19, _20);
        _37 = rt::Enum::variant_of(&_17);
        match _37 as u32 {
            1 => {
                _21 = rt::field::<_, T23_SliceRef>(&_17, 1, 4);
                _6.cast::<T23_SliceRef>().write(_21);
            }
            0 => {
                _22 = T40_Option::v0();
                return _22;
            }
            _ => {
                rt::unreachable();
            }
        }
        _26 = _6;
        _25 = f23_len(_26);
        _24 = _25 as u64;
        _28 = f319_size_of();
        _27 = _28 as u64;
        _23 = rt::Int::add(_24, _27);
        _7 = rt::Int::add(_23, 4u64);
        _29 = _1;
        _31 = _6.cast::<T23_SliceRef>().read();
        _30 = f318_push(_29, _31);
        _32 = _1.wrapping_add(rt::pick(12, 24));
        _33 = f66_push(_32, _5);
        _3 = T40_Option::v1(_7);
    }
    return _3;
}

/// `slab::policy::impl-Pool::resize`
pub unsafe fn f244_resize(mut _0: *mut u8, mut _1: u64) -> () {
    _0.wrapping_add(16).cast::<u64>().write(_1);
    return ();
}

/// `slab::policy::impl-Pool::excess`
pub unsafe fn f245_excess(mut _0: *mut u8) -> u64 {
    let mut _1: u64 = rt::zeroed();
    let mut _2: u64 = rt::zeroed();
    let mut _3: u64 = rt::zeroed();
    _2 = _0.wrapping_add(24).cast::<u64>().read();
    _3 = f337_target(_0);
    _1 = f251_saturating_sub(_2, _3);
    return _1;
}

/// `slab::policy::impl-Pool::reclaimable`
pub unsafe fn f246_reclaimable(mut _0: *mut u8) -> u64 {
    let mut _1: u64 = rt::zeroed();
    let mut _2: u64 = rt::zeroed();
    let mut _3: u64 = rt::zeroed();
    _2 = _0.wrapping_add(24).cast::<u64>().read();
    _3 = _0.wrapping_add(32).cast::<u64>().read();
    _1 = f251_saturating_sub(_2, _3);
    return _1;
}

/// `core::num::unsigned::dividing::impl-u64::div_euclid`
pub unsafe fn f247_div_euclid(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64 = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: T80_RefStr = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: T1_RefSlice = rt::zeroed();
    let mut _7: T81_generated_7f443bcd057b90f4 = rt::zeroed();
    let mut _8: T57_Location = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    _3 = _1 == 0u64;
    if _3 {
        _5 = S2_string_0.get();
        _11 = 25usize;
        _6 = T1_RefSlice { f0: _5, f1: _11 };
        _4 = T80_RefStr { f0: _6 };
        _8 = T57_Location::v0();
        _7 = f287_abort(_4, _8);
        rt::unreachable();
    }
    _2 = f349_over(_0, _1);
    return _2;
}

/// `core::option::impl-Option-T-2::unwrap_or<u64, impl core::ops::impl-Drop-for-T<u64>>`
pub unsafe fn f248_unwrap_or(mut _0: T40_Option, mut _1: u64) -> u64 {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: u64 = rt::zeroed();
    let mut _4: u64 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    let mut _6: bool = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _10: u32 = rt::zeroed();
    let mut _11: () = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T40_Option>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _6 = false;
        _2.cast::<T40_Option>().write(_0);
        _6 = true;
        _10 = <T40_Option as rt::Enum>::variant(_2);
        match _10 as u32 {
            1 => {
                _6 = false;
                _4 = _2.wrapping_add(8).cast::<u64>().read();
                _5 = f350_drop(_1);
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
            _11 = f351_drop(_7);
        }
        _6 = false;
        return _3;
    }
    rt::unreachable()
}

/// `slab::arena::impl-Meta::is_kept`
pub unsafe fn f249_is_kept(mut _0: *mut u8) -> bool {
    let mut _1: bool = rt::zeroed();
    let mut _2: bool = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: u32 = rt::zeroed();
    'b0: {
        'b1: {
            'b2: {
                'b3: {
                    _2 = _0.wrapping_add(24).cast::<bool>().read();
                    if _2 {
                    } else {
                        break 'b3;
                    }
                    break 'b2;
                }
                _4 = _0.wrapping_add(20).cast::<u32>().read();
                _3 = _4 > 0u32;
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

/// `std::collections::vec_deque::impl-VecDeque-T::push_front<slab::arena::GroupId>`
pub unsafe fn f250_push_front(mut _0: *mut u8, mut _1: T0_GroupId) -> () {
    let mut _2: usize = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: () = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: () = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    let mut _13: usize = rt::zeroed();
    _3 = _0;
    _4 = _0.wrapping_add(rt::pick(8, 16));
    _5 = _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
    _6 = f205_make_room(_3, _4, _5, 1usize);
    _8 = _0;
    _7 = f206_capacity(_8);
    _9 = _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _2 = f352_previous(_7, _9);
    _10 = _0;
    _11 = f208_put(_10, _2, _1);
    _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_2);
    _12 = _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
    _13 = rt::Int::add(_12, 1usize);
    _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().write(_13);
    return ();
}

/// `core::num::unsigned::arithmetic::impl-u64::saturating_sub`
pub unsafe fn f251_saturating_sub(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64 = rt::zeroed();
    _2 = _0.saturating_sub(_1);
    return _2;
}

/// `core::slice::from_raw_parts<slab::store::Slab>`
pub unsafe fn f252_from_raw_parts(mut _0: *mut u8, mut _1: usize) -> T43_RefSlice {
    let mut _2: T43_RefSlice = rt::zeroed();
    let mut _3: T43_RefSlice = rt::zeroed();
    let mut _4: T43_RefSlice = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    _5 = _0;
    _4 = T43_RefSlice { f0: _5, f1: _1 };
    _8 = _4.f1;
    _6 = _4.f0;
    _3 = T43_RefSlice { f0: _6, f1: _8 };
    _8 = _3.f1;
    _6 = _3.f0;
    _2 = T43_RefSlice { f0: _6, f1: _8 };
    return _2;
}

/// `slab::store::impl-StreamSlab::open`
pub unsafe fn f253_open(mut _0: *mut u8, mut _1: T44_Lane, mut _2: usize) -> T14_Option {
    let mut _3: T14_Option = rt::zeroed();
    let mut _4: u32 = rt::zeroed();
    let mut _5: bool = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: u32 = rt::zeroed();
    let mut _8: T14_Option = rt::zeroed();
    let mut _9: T14_Option = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: u32 = rt::zeroed();
    let mut _12: T14_Option = rt::zeroed();
    let mut _13: T14_Option = rt::zeroed();
    let mut _14: T14_Option = rt::zeroed();
    let mut _18: u32 = rt::zeroed();
    _7 = _0.wrapping_add(rt::pick(40, 64)).cast::<u32>().read();
    _6 = _7 as usize;
    _5 = _2 > _6;
    if _5 {
        _8 = T14_Option::v0();
        return _8;
    }
    _10 = _0;
    _9 = f353_vacant(_10);
    _18 = rt::Enum::variant_of(&_9);
    match _18 as u32 {
        1 => {
            _11 = rt::field::<_, u32>(&_9, 1, 4);
            _4 = _11;
        }
        0 => {
            _12 = T14_Option::v0();
            return _12;
        }
        _ => {
            rt::unreachable();
        }
    }
    _18 = rt::Enum::variant_of(&_1);
    match _18 as u32 {
        0 => {
            _13 = T14_Option::v1(_4);
            _0.wrapping_add(rt::pick(24, 48)).cast::<T14_Option>().write(_13);
        }
        1 => {
            _14 = T14_Option::v1(_4);
            _0.wrapping_add(rt::pick(32, 56)).cast::<T14_Option>().write(_14);
        }
        _ => {
            rt::unreachable();
        }
    }
    _3 = T14_Option::v1(_4);
    return _3;
}

/// `core::slice::from_raw_parts_mut<slab::store::Slab>`
pub unsafe fn f254_from_raw_parts_mut(mut _0: *mut u8, mut _1: usize) -> T45_MutSlice {
    let mut _2: T45_MutSlice = rt::zeroed();
    let mut _3: T45_MutSlice = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T45_MutSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    _4 = size_of::<[T47_Slab; 0]>();
    _6 = _0;
    _5 = T45_MutSlice { f0: _6, f1: _1 };
    _9 = _5.f1;
    _7 = _5.f0;
    _3 = T45_MutSlice { f0: _7, f1: _9 };
    _9 = _3.f1;
    _7 = _3.f0;
    _2 = T45_MutSlice { f0: _7, f1: _9 };
    return _2;
}

/// `core::slice::index::impl-SliceIndex-a-mut-T-for-usize::get<slab::store::Slab>`
pub unsafe fn f255_get(mut _0: usize, mut _1: T45_MutSlice) -> T28_Option {
    let mut _2: T28_Option = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T43_RefSlice = rt::zeroed();
    let mut _6: T28_Option = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: T45_MutSlice = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    _11 = _1.f1;
    _9 = _1.f0;
    _5 = T43_RefSlice { f0: _9, f1: _11 };
    _4 = f354_len(_5);
    _3 = _0 >= _4;
    if _3 {
        _6 = T28_Option::v0();
        return _6;
    }
    _11 = _1.f1;
    _9 = _1.f0;
    _8 = T45_MutSlice { f0: _9, f1: _11 };
    _7 = f355_index_mut(_8, _0);
    _2 = T28_Option::v1(_7);
    return _2;
}

/// `core::slice::index::impl-SliceIndex-a-T-for-usize::get<slab::store::Slab>`
pub unsafe fn f256_get(mut _0: usize, mut _1: T43_RefSlice) -> T28_Option {
    let mut _2: T28_Option = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T28_Option = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    _4 = _1.f1;
    _3 = _0 >= _4;
    if _3 {
        _5 = T28_Option::v0();
        return _5;
    }
    _7 = _0;
    _10 = _1.f1;
    _8 = _1.f0;
    _10 = rt::Int::sub(_10, _7);
    _10 = rt::Int::sub(_10, 1usize);
    _14 = _8.cast::<T47_Slab>().wrapping_add(_7).cast::<u8>();
    _6 = _14;
    _2 = T28_Option::v1(_6);
    return _2;
}

/// `alloc::vec::impl-DerefSlice-for-Vec-T-A::deref<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f257_deref(mut _0: *mut u8) -> T1_RefSlice {
    let mut _1: T1_RefSlice = rt::zeroed();
    let mut _2: T1_RefSlice = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T1_RefSlice = rt::zeroed();
    let mut _6: T1_RefSlice = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    _4 = _0;
    _3 = _4;
    _8 = _3.cast::<*mut u8>().read();
    _7 = _8;
    _9 = _3.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _6 = f356_from_raw_parts(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T1_RefSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T1_RefSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T1_RefSlice { f0: _10, f1: _12 };
    return _1;
}

/// `core::slice::element<u8>`
pub unsafe fn f258_element(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<u8>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _8 = _3.with_addr(_4);
    _2 = _8;
    return _2;
}

/// `alloc::vec::buffer::dangling_address<slab::store::Slab>`
pub unsafe fn f259_dangling_address() -> usize {
    let mut _0: usize = rt::zeroed();
    let mut _1: usize = rt::zeroed();
    let mut _2: bool = rt::zeroed();
    _1 = align_of::<T47_Slab>();
    _2 = _1 < 16usize;
    if _2 {
        _0 = 16usize;
    } else {
        _0 = _1;
    }
    return _0;
}

/// `core::cmp::scalars::impl-PartialEq-for-u32::eq`
pub unsafe fn f260_eq(mut _0: *mut u8, mut _1: *mut u8) -> bool {
    let mut _2: bool = rt::zeroed();
    let mut _3: u32 = rt::zeroed();
    let mut _4: u32 = rt::zeroed();
    _3 = _0.cast::<u32>().read();
    _4 = _1.cast::<u32>().read();
    _2 = _3 == _4;
    return _2;
}

/// `alloc::vec::impl-DerefSliceMut-for-Vec-T-A::deref_mut<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f261_deref_mut(mut _0: *mut u8) -> T25_MutSlice {
    let mut _1: T25_MutSlice = rt::zeroed();
    let mut _2: T25_MutSlice = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T25_MutSlice = rt::zeroed();
    let mut _6: T25_MutSlice = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    _4 = _0;
    _3 = _4;
    _8 = _3.cast::<*mut u8>().read();
    _7 = _8;
    _9 = _3.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _6 = f357_from_raw_parts_mut(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T25_MutSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T25_MutSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T25_MutSlice { f0: _10, f1: _12 };
    return _1;
}

/// `alloc::vec::impl-Vec-T-A-2::truncate<u32, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<u32>>`
pub unsafe fn f262_truncate(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: bool = rt::zeroed();
    let mut _9: bool = rt::zeroed();
    let mut _10: bool = rt::zeroed();
    let mut _11: bool = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    _7 = _0;
    _2 = _7;
    _3 = f358_drops_nothing();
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
    _5 = _2.cast::<*mut u8>().read();
    _6 = _1;
    'b0: {
        'l1: loop {
            _11 = _6 != _4;
            if _11 {
                _12 = f221_slot(_5, _6);
                _14 = _12;
                _13 = f190_drop(_14);
                _6 = rt::Int::add(_6, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `alloc::vec::buffer::deallocate_in<u32, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f263_deallocate_in(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
    let mut _3: usize = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: () = rt::zeroed();
    _4 = _2 == 0usize;
    if _4 {
        return ();
    }
    _5 = size_of::<u32>();
    _3 = rt::Int::mul(_2, _5);
    _6 = _1;
    _7 = align_of::<u32>();
    _8 = f359_deallocate(_0, _6, _3, _7);
    return ();
}

/// `core::ops::impl-Drop-for-T::drop<alloc::alloc::Global>`
pub unsafe fn f264_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `core::result::Result::impl-Drop::drop<u32, core::num::TryFromIntError, impl core::ops::impl-Drop-for-T<u32>, impl core::ops::impl-Drop-for-T<core::num::TryFromIntError>>`
pub unsafe fn f265_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _4: u32 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    _4 = <T35_Result as rt::Enum>::variant(_0);
    match _4 as u32 {
        0 => {
            _1 = _0.wrapping_add(4);
            _5 = f190_drop(_1);
            return ();
        }
        1 => {
            _1 = _0.wrapping_add(1);
            _5 = f234_drop(_1);
            return ();
        }
        _ => {
            rt::unreachable();
        }
    }
    rt::unreachable()
}

/// `alloc::vec::buffer::dangling_address<u8>`
pub unsafe fn f266_dangling_address() -> usize {
    let mut _0: usize = rt::zeroed();
    let mut _1: usize = rt::zeroed();
    let mut _2: bool = rt::zeroed();
    _1 = align_of::<u8>();
    _2 = _1 < 16usize;
    if _2 {
        _0 = 16usize;
    } else {
        _0 = _1;
    }
    return _0;
}

/// `alloc::vec::impl-Vec-T-A-2::truncate<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<u8>>`
pub unsafe fn f267_truncate(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: bool = rt::zeroed();
    let mut _9: bool = rt::zeroed();
    let mut _10: bool = rt::zeroed();
    let mut _11: bool = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    _7 = _0;
    _2 = _7;
    _3 = f360_drops_nothing();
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
    _5 = _2.cast::<*mut u8>().read();
    _6 = _1;
    'b0: {
        'l1: loop {
            _11 = _6 != _4;
            if _11 {
                _12 = f361_slot(_5, _6);
                _14 = _12;
                _13 = f362_drop(_14);
                _6 = rt::Int::add(_6, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `alloc::vec::buffer::deallocate_in<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f268_deallocate_in(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
    let mut _3: usize = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: () = rt::zeroed();
    _4 = _2 == 0usize;
    if _4 {
        return ();
    }
    _5 = size_of::<u8>();
    _3 = rt::Int::mul(_2, _5);
    _6 = _1;
    _7 = align_of::<u8>();
    _8 = f359_deallocate(_0, _6, _3, _7);
    return ();
}

/// `alloc::vec::buffer::dangling_address<slab::cases::Written>`
pub unsafe fn f269_dangling_address() -> usize {
    let mut _0: usize = rt::zeroed();
    let mut _1: usize = rt::zeroed();
    let mut _2: bool = rt::zeroed();
    _1 = align_of::<T56_Written>();
    _2 = _1 < 16usize;
    if _2 {
        _0 = 16usize;
    } else {
        _0 = _1;
    }
    return _0;
}

/// `alloc::vec::buffer::dangling_address<slab::cache::TrackId>`
pub unsafe fn f270_dangling_address() -> usize {
    let mut _0: usize = rt::zeroed();
    let mut _1: usize = rt::zeroed();
    let mut _2: bool = rt::zeroed();
    _1 = align_of::<T2_TrackId>();
    _2 = _1 < 16usize;
    if _2 {
        _0 = 16usize;
    } else {
        _0 = _1;
    }
    return _0;
}

/// `alloc::vec::buffer::grow_to<slab::cache::TrackId, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f271_grow_to(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> *mut u8 {
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: T11_Global = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: T11_Global = rt::zeroed();
    _5 = size_of::<T2_TrackId>();
    _6 = align_of::<T2_TrackId>();
    {
        let mut storage = core::mem::MaybeUninit::<T11_Global>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        _9 = _0;
        _10 = _9.cast::<T11_Global>().read();
        _7.cast::<T11_Global>().write(_10);
        _11 = _7;
        _12 = _1;
        _8 = f339_resize_or_abort(_11, _12, _2, _3, _5, _6);
        _14 = _7.cast::<T11_Global>().read();
        _0.cast::<T11_Global>().write(_14);
        _13 = ();
        _4 = _8;
    }
    return _4;
}

/// `alloc::vec::slot<slab::cache::TrackId>`
pub unsafe fn f272_slot(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T2_TrackId>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _2 = _3.with_addr(_4);
    return _2;
}

/// `core::slice::from_raw_parts<slab::cache::TrackId>`
pub unsafe fn f273_from_raw_parts(mut _0: *mut u8, mut _1: usize) -> T60_RefSlice {
    let mut _2: T60_RefSlice = rt::zeroed();
    let mut _3: T60_RefSlice = rt::zeroed();
    let mut _4: T60_RefSlice = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    _5 = _0;
    _4 = T60_RefSlice { f0: _5, f1: _1 };
    _8 = _4.f1;
    _6 = _4.f0;
    _3 = T60_RefSlice { f0: _6, f1: _8 };
    _8 = _3.f1;
    _6 = _3.f0;
    _2 = T60_RefSlice { f0: _6, f1: _8 };
    return _2;
}

/// `core::slice::index::impl-SliceIndex-a-T-for-usize::get<slab::cache::TrackId>`
pub unsafe fn f274_get(mut _0: usize, mut _1: T60_RefSlice) -> T28_Option {
    let mut _2: T28_Option = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T28_Option = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    _4 = _1.f1;
    _3 = _0 >= _4;
    if _3 {
        _5 = T28_Option::v0();
        return _5;
    }
    _7 = _0;
    _10 = _1.f1;
    _8 = _1.f0;
    _10 = rt::Int::sub(_10, _7);
    _10 = rt::Int::sub(_10, 1usize);
    _14 = _8.cast::<T2_TrackId>().wrapping_add(_7).cast::<u8>();
    _6 = _14;
    _2 = T28_Option::v1(_6);
    return _2;
}

/// `alloc::vec::buffer::grow_to<slab::cases::Written, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f275_grow_to(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> *mut u8 {
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: T11_Global = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: T11_Global = rt::zeroed();
    _5 = size_of::<T56_Written>();
    _6 = align_of::<T56_Written>();
    {
        let mut storage = core::mem::MaybeUninit::<T11_Global>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        _9 = _0;
        _10 = _9.cast::<T11_Global>().read();
        _7.cast::<T11_Global>().write(_10);
        _11 = _7;
        _12 = _1;
        _8 = f339_resize_or_abort(_11, _12, _2, _3, _5, _6);
        _14 = _7.cast::<T11_Global>().read();
        _0.cast::<T11_Global>().write(_14);
        _13 = ();
        _4 = _8;
    }
    return _4;
}

/// `alloc::vec::slot<slab::cases::Written>`
pub unsafe fn f276_slot(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T56_Written>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _2 = _3.with_addr(_4);
    return _2;
}

/// `core::slice::from_raw_parts_mut<slab::cases::Written>`
pub unsafe fn f277_from_raw_parts_mut(mut _0: *mut u8, mut _1: usize) -> T61_MutSlice {
    let mut _2: T61_MutSlice = rt::zeroed();
    let mut _3: T61_MutSlice = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T61_MutSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    _4 = size_of::<[T56_Written; 0]>();
    _6 = _0;
    _5 = T61_MutSlice { f0: _6, f1: _1 };
    _9 = _5.f1;
    _7 = _5.f0;
    _3 = T61_MutSlice { f0: _7, f1: _9 };
    _9 = _3.f1;
    _7 = _3.f0;
    _2 = T61_MutSlice { f0: _7, f1: _9 };
    return _2;
}

/// `core::slice::impl-RefSlice-a-T-3::len<slab::cases::Written>`
pub unsafe fn f278_len(mut _0: T59_RefSlice) -> usize {
    let mut _1: usize = rt::zeroed();
    _1 = _0.f1;
    return _1;
}

/// `core::slice::impl-MutSlice-a-T-3::index_mut<slab::cases::Written>`
pub unsafe fn f279_index_mut(mut _0: T61_MutSlice, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    _3 = _0.f0;
    _4 = f363_element(_3, _1);
    _2 = _4;
    return _2;
}

/// `core::slice::slots::clones_in_bulk<u8, impl core::clone::impl-Clone-for-T<u8>>`
pub unsafe fn f280_clones_in_bulk() -> bool {
    let mut _0: bool = rt::zeroed();
    let mut _1: T85_MutSlice = rt::zeroed();
    let mut _3: T85_MutSlice = rt::zeroed();
    let mut _4: T1_RefSlice = rt::zeroed();
    let mut _5: T1_RefSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    _1 = f364_empty_mut();
    _5 = f365_empty();
    _8 = _5.f1;
    _6 = _5.f0;
    _4 = T1_RefSlice { f0: _6, f1: _8 };
    _8 = _1.f1;
    _6 = _1.f0;
    _3 = T85_MutSlice { f0: _6, f1: _8 };
    _0 = f366_clone_in_bulk(_3, _4);
    return _0;
}

/// `alloc::vec::gap::replace_with<alloc::vec::Vec<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>, alloc::vec::editing::impl-Vec-T-A::extend_from_slice::closure-1<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::clone::impl-Clone-for-T<u8>, core::slice::RefSlice<u8>>, impl alloc::vec::editing::impl-Vec-T-A::extend_from_slice::closure-1::FnOnce<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::clone::impl-Clone-for-T<u8>>>`
pub unsafe fn f281_replace_with(mut _0: *mut u8, mut _1: T79_closure_1) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: T48_Vec = rt::zeroed();
    let mut _4: T79_closure_1 = rt::zeroed();
    let mut _5: T48_Vec = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: () = rt::zeroed();
    _2 = _0;
    _4 = _1;
    _6 = _2;
    _5 = _6.cast::<T48_Vec>().read();
    _3 = f367_apply(_4, _5);
    _2.cast::<T48_Vec>().write(_3);
    _7 = ();
    return ();
}

/// `alloc::vec::editing::impl-Vec-T-A::append_clones<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::clone::impl-Clone-for-T<u8>>`
pub unsafe fn f282_append_clones(mut _0: *mut u8, mut _1: T1_RefSlice) -> () {
    let mut _2: usize = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T1_RefSlice = rt::zeroed();
    let mut _6: () = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    _2 = f95_len(_1);
    _9 = _1.f1;
    _7 = _1.f0;
    _5 = T1_RefSlice { f0: _7, f1: _9 };
    _4 = _0;
    _6 = f368_clone_into_spare(_4, _5, _2);
    return ();
}

/// `core::slice::index::impl-SliceIndex-a-mut-T-for-usize::get<slab::cases::Written>`
pub unsafe fn f283_get(mut _0: usize, mut _1: T61_MutSlice) -> T28_Option {
    let mut _2: T28_Option = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T59_RefSlice = rt::zeroed();
    let mut _6: T28_Option = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: T61_MutSlice = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    _11 = _1.f1;
    _9 = _1.f0;
    _5 = T59_RefSlice { f0: _9, f1: _11 };
    _4 = f278_len(_5);
    _3 = _0 >= _4;
    if _3 {
        _6 = T28_Option::v0();
        return _6;
    }
    _11 = _1.f1;
    _9 = _1.f0;
    _8 = T61_MutSlice { f0: _9, f1: _11 };
    _7 = f279_index_mut(_8, _0);
    _2 = T28_Option::v1(_7);
    return _2;
}

/// `core::slice::from_raw_parts<slab::cases::Written>`
pub unsafe fn f284_from_raw_parts(mut _0: *mut u8, mut _1: usize) -> T59_RefSlice {
    let mut _2: T59_RefSlice = rt::zeroed();
    let mut _3: T59_RefSlice = rt::zeroed();
    let mut _4: T59_RefSlice = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    _5 = _0;
    _4 = T59_RefSlice { f0: _5, f1: _1 };
    _8 = _4.f1;
    _6 = _4.f0;
    _3 = T59_RefSlice { f0: _6, f1: _8 };
    _8 = _3.f1;
    _6 = _3.f0;
    _2 = T59_RefSlice { f0: _6, f1: _8 };
    return _2;
}

/// `core::slice::index::impl-SliceIndex-a-T-for-usize::get<slab::cases::Written>`
pub unsafe fn f285_get(mut _0: usize, mut _1: T59_RefSlice) -> T28_Option {
    let mut _2: T28_Option = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T28_Option = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    _4 = _1.f1;
    _3 = _0 >= _4;
    if _3 {
        _5 = T28_Option::v0();
        return _5;
    }
    _7 = _0;
    _10 = _1.f1;
    _8 = _1.f0;
    _10 = rt::Int::sub(_10, _7);
    _10 = rt::Int::sub(_10, 1usize);
    _14 = _8.cast::<T56_Written>().wrapping_add(_7).cast::<u8>();
    _6 = _14;
    _2 = T28_Option::v1(_6);
    return _2;
}

/// `alloc::vec::impl-Vec-T-A-2::len<slab::cache::TrackId, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f286_len(mut _0: *mut u8) -> usize {
    let mut _1: usize = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    _3 = _0;
    _2 = _3;
    _1 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    return _1;
}

/// `alloc::vec::editing::impl-Vec-T-A::swap_remove::string-0`
pub static S0_string_0: rt::Static<[u8; 19]> = rt::Static::new(unsafe { *b"index out of bounds" });

/// `core::panicking::abort`
pub unsafe fn f287_abort(mut _0: T80_RefStr, mut _1: T57_Location) -> T81_generated_7f443bcd057b90f4 {
    let mut _2: T81_generated_7f443bcd057b90f4 = rt::zeroed();
    let mut _3: T80_RefStr = rt::zeroed();
    let mut _4: T1_RefSlice = rt::zeroed();
    let mut _5: T1_RefSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: T57_Location = rt::zeroed();
    let mut _11: T86_LocationText = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _14: usize = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T86_LocationText>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T57_Location>::uninit();
            _9 = (&raw mut storage).cast::<u8>();
            _3 = _0;
            _10 = f369_aborting_caller(_1);
            _9.cast::<T57_Location>().write(_10);
            _8 = _9;
            _11 = f370_text(_8);
            _7.cast::<T86_LocationText>().write(_11);
            _6 = _7;
            _5 = f371_as_bytes(_6);
            _14 = _5.f1;
            _12 = _5.f0;
            _4 = T1_RefSlice { f0: _12, f1: _14 };
            _2 = f372_abort_at(_3, _4);
        }
    }
    return _2;
}

/// `alloc::vec::impl-Vec-T-A::remove_last<slab::cache::TrackId, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f288_remove_last(mut _0: *mut u8) -> T2_TrackId {
    let mut _1: T2_TrackId = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    _3 = _0;
    _2 = _3;
    _4 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _5 = rt::Int::sub(_4, 1usize);
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_5);
    _8 = _2.cast::<*mut u8>().read();
    _9 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _7 = f272_slot(_8, _9);
    _6 = _7;
    _1 = _6.cast::<T2_TrackId>().read();
    return _1;
}

/// `alloc::vec::impl-Vec-T-A::replace<slab::cache::TrackId, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f289_replace(mut _0: *mut u8, mut _1: usize, mut _2: T2_TrackId) -> T2_TrackId {
    let mut _3: T2_TrackId = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: T2_TrackId = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: () = rt::zeroed();
    _5 = _0;
    _4 = _5;
    _8 = _4.cast::<*mut u8>().read();
    _6 = f272_slot(_8, _1);
    _9 = _6;
    _7 = _9.cast::<T2_TrackId>().read();
    _6.cast::<T2_TrackId>().write(_2);
    _10 = ();
    _3 = _7;
    return _3;
}

/// `alloc::vec::impl-Vec-T-A::remove_last<slab::cases::Written, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f290_remove_last(mut _0: *mut u8) -> T56_Written {
    let mut _1: T56_Written = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    _3 = _0;
    _2 = _3;
    _4 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _5 = rt::Int::sub(_4, 1usize);
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_5);
    _8 = _2.cast::<*mut u8>().read();
    _9 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _7 = f276_slot(_8, _9);
    _6 = _7;
    _1 = _6.cast::<T56_Written>().read();
    return _1;
}

/// `alloc::vec::impl-Vec-T-A::replace<slab::cases::Written, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f291_replace(mut _0: *mut u8, mut _1: usize, mut _2: T56_Written) -> T56_Written {
    let mut _3: T56_Written = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: T56_Written = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: () = rt::zeroed();
    _5 = _0;
    _4 = _5;
    _8 = _4.cast::<*mut u8>().read();
    _6 = f276_slot(_8, _1);
    _9 = _6;
    _7 = _9.cast::<T56_Written>().read();
    _6.cast::<T56_Written>().write(_2);
    _10 = ();
    _3 = _7;
    return _3;
}

/// `alloc::vec::impl-Vec-T-A-2::truncate<slab::cache::TrackId, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<slab::cache::TrackId>>`
pub unsafe fn f292_truncate(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: bool = rt::zeroed();
    let mut _9: bool = rt::zeroed();
    let mut _10: bool = rt::zeroed();
    let mut _11: bool = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    _7 = _0;
    _2 = _7;
    _3 = f373_drops_nothing();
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
    _5 = _2.cast::<*mut u8>().read();
    _6 = _1;
    'b0: {
        'l1: loop {
            _11 = _6 != _4;
            if _11 {
                _12 = f272_slot(_5, _6);
                _14 = _12;
                _13 = f374_drop(_14);
                _6 = rt::Int::add(_6, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `alloc::vec::buffer::deallocate_in<slab::cache::TrackId, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f293_deallocate_in(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
    let mut _3: usize = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: () = rt::zeroed();
    _4 = _2 == 0usize;
    if _4 {
        return ();
    }
    _5 = size_of::<T2_TrackId>();
    _3 = rt::Int::mul(_2, _5);
    _6 = _1;
    _7 = align_of::<T2_TrackId>();
    _8 = f359_deallocate(_0, _6, _3, _7);
    return ();
}

/// `alloc::vec::impl-Vec-T-A-2::truncate<slab::cases::Written, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl slab::cases::Written::impl-Drop>`
pub unsafe fn f294_truncate(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: bool = rt::zeroed();
    let mut _9: bool = rt::zeroed();
    let mut _10: bool = rt::zeroed();
    let mut _11: bool = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    _7 = _0;
    _2 = _7;
    _3 = f375_drops_nothing();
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
    _5 = _2.cast::<*mut u8>().read();
    _6 = _1;
    'b0: {
        'l1: loop {
            _11 = _6 != _4;
            if _11 {
                _12 = f276_slot(_5, _6);
                _14 = _12;
                _13 = f155_drop(_14);
                _6 = rt::Int::add(_6, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `alloc::vec::buffer::deallocate_in<slab::cases::Written, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f295_deallocate_in(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
    let mut _3: usize = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: () = rt::zeroed();
    _4 = _2 == 0usize;
    if _4 {
        return ();
    }
    _5 = size_of::<T56_Written>();
    _3 = rt::Int::mul(_2, _5);
    _6 = _1;
    _7 = align_of::<T56_Written>();
    _8 = f359_deallocate(_0, _6, _3, _7);
    return ();
}

/// `alloc::vec::buffer::dangling_address<slab::cases::Held>`
pub unsafe fn f296_dangling_address() -> usize {
    let mut _0: usize = rt::zeroed();
    let mut _1: usize = rt::zeroed();
    let mut _2: bool = rt::zeroed();
    _1 = align_of::<T65_Held>();
    _2 = _1 < 16usize;
    if _2 {
        _0 = 16usize;
    } else {
        _0 = _1;
    }
    return _0;
}

/// `alloc::vec::buffer::grow_to<slab::cases::Held, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f297_grow_to(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> *mut u8 {
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: T11_Global = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: T11_Global = rt::zeroed();
    _5 = size_of::<T65_Held>();
    _6 = align_of::<T65_Held>();
    {
        let mut storage = core::mem::MaybeUninit::<T11_Global>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        _9 = _0;
        _10 = _9.cast::<T11_Global>().read();
        _7.cast::<T11_Global>().write(_10);
        _11 = _7;
        _12 = _1;
        _8 = f339_resize_or_abort(_11, _12, _2, _3, _5, _6);
        _14 = _7.cast::<T11_Global>().read();
        _0.cast::<T11_Global>().write(_14);
        _13 = ();
        _4 = _8;
    }
    return _4;
}

/// `alloc::vec::slot<slab::cases::Held>`
pub unsafe fn f298_slot(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T65_Held>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _2 = _3.with_addr(_4);
    return _2;
}

/// `core::slice::from_raw_parts_mut<slab::cases::Held>`
pub unsafe fn f299_from_raw_parts_mut(mut _0: *mut u8, mut _1: usize) -> T68_MutSlice {
    let mut _2: T68_MutSlice = rt::zeroed();
    let mut _3: T68_MutSlice = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T68_MutSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    _4 = size_of::<[T65_Held; 0]>();
    _6 = _0;
    _5 = T68_MutSlice { f0: _6, f1: _1 };
    _9 = _5.f1;
    _7 = _5.f0;
    _3 = T68_MutSlice { f0: _7, f1: _9 };
    _9 = _3.f1;
    _7 = _3.f0;
    _2 = T68_MutSlice { f0: _7, f1: _9 };
    return _2;
}

/// `core::slice::impl-RefSlice-a-T-3::len<slab::cases::Held>`
pub unsafe fn f300_len(mut _0: T67_RefSlice) -> usize {
    let mut _1: usize = rt::zeroed();
    _1 = _0.f1;
    return _1;
}

/// `core::slice::impl-MutSlice-a-T-3::index_mut<slab::cases::Held>`
pub unsafe fn f301_index_mut(mut _0: T68_MutSlice, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    _3 = _0.f0;
    _4 = f376_element(_3, _1);
    _2 = _4;
    return _2;
}

/// `core::slice::from_raw_parts<slab::cases::Held>`
pub unsafe fn f302_from_raw_parts(mut _0: *mut u8, mut _1: usize) -> T67_RefSlice {
    let mut _2: T67_RefSlice = rt::zeroed();
    let mut _3: T67_RefSlice = rt::zeroed();
    let mut _4: T67_RefSlice = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    _5 = _0;
    _4 = T67_RefSlice { f0: _5, f1: _1 };
    _8 = _4.f1;
    _6 = _4.f0;
    _3 = T67_RefSlice { f0: _6, f1: _8 };
    _8 = _3.f1;
    _6 = _3.f0;
    _2 = T67_RefSlice { f0: _6, f1: _8 };
    return _2;
}

/// `core::slice::index::impl-SliceIndex-a-T-for-usize::get<slab::cases::Held>`
pub unsafe fn f303_get(mut _0: usize, mut _1: T67_RefSlice) -> T28_Option {
    let mut _2: T28_Option = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T28_Option = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    _4 = _1.f1;
    _3 = _0 >= _4;
    if _3 {
        _5 = T28_Option::v0();
        return _5;
    }
    _7 = _0;
    _10 = _1.f1;
    _8 = _1.f0;
    _10 = rt::Int::sub(_10, _7);
    _10 = rt::Int::sub(_10, 1usize);
    _14 = _8.cast::<T65_Held>().wrapping_add(_7).cast::<u8>();
    _6 = _14;
    _2 = T28_Option::v1(_6);
    return _2;
}

/// `core::slice::edit::impl-MutSlice-a-T::copy_from_slice::string-0`
pub static S1_string_0: rt::Static<[u8; 26]> = rt::Static::new(unsafe { *b"the slices\' lengths differ" });

/// `core::slice::copying::copy_all<u8>`
pub unsafe fn f304_copy_all(mut _0: T25_MutSlice, mut _1: T1_RefSlice) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _9: () = rt::zeroed();
    _2 = _0.f0;
    _3 = _0.f1;
    _4 = _1.f0;
    _5 = _2;
    _6 = _4;
    _8 = size_of::<u8>();
    _7 = rt::Int::mul(_3, _8);
    _9 = core::ptr::copy_nonoverlapping::<u8>(_6, _5, _7);
    return ();
}

/// `alloc::vec::impl-Vec-T-A::remove_last<slab::cases::Held, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f305_remove_last(mut _0: *mut u8) -> T65_Held {
    let mut _1: T65_Held = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    _3 = _0;
    _2 = _3;
    _4 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _5 = rt::Int::sub(_4, 1usize);
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_5);
    _8 = _2.cast::<*mut u8>().read();
    _9 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _7 = f298_slot(_8, _9);
    _6 = _7;
    _1 = _6.cast::<T65_Held>().read();
    return _1;
}

/// `alloc::vec::impl-Vec-T-A::replace<slab::cases::Held, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f306_replace(mut _0: *mut u8, mut _1: usize, mut _2: T65_Held) -> T65_Held {
    let mut _3: T65_Held = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: T65_Held = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: () = rt::zeroed();
    _5 = _0;
    _4 = _5;
    _8 = _4.cast::<*mut u8>().read();
    _6 = f298_slot(_8, _1);
    _9 = _6;
    _7 = _9.cast::<T65_Held>().read();
    _6.cast::<T65_Held>().write(_2);
    _10 = ();
    _3 = _7;
    return _3;
}

/// `core::cmp::are_equal<u8, impl core::cmp::scalars::impl-PartialEq-for-u8>`
pub unsafe fn f307_are_equal(mut _0: T1_RefSlice, mut _1: T1_RefSlice) -> bool {
    let mut _2: bool = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T87_Result = rt::zeroed();
    let mut _6: T1_RefSlice = rt::zeroed();
    let mut _7: T1_RefSlice = rt::zeroed();
    let mut _8: bool = rt::zeroed();
    let mut _9: bool = rt::zeroed();
    let mut _10: bool = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: bool = rt::zeroed();
    let mut _13: bool = rt::zeroed();
    let mut _14: bool = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _16: usize = rt::zeroed();
    let mut _17: *mut u8 = rt::zeroed();
    let mut _18: usize = rt::zeroed();
    let mut _19: *mut u8 = rt::zeroed();
    let mut _21: usize = rt::zeroed();
    let mut _22: u32 = rt::zeroed();
    let mut _25: *mut u8 = rt::zeroed();
    'b0: {
        'b1: {
            _21 = _0.f1;
            _19 = _0.f0;
            _6 = T1_RefSlice { f0: _19, f1: _21 };
            _21 = _1.f1;
            _19 = _1.f0;
            _7 = T1_RefSlice { f0: _19, f1: _21 };
            _5 = f377_eq_in_bulk(_6, _7);
            _22 = rt::Enum::variant_of(&_5);
            match _22 as u32 {
                0 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _8 = rt::field::<_, bool>(&_5, 0, 1);
            _9 = _8;
            return _9;
        }
    }
    _3 = f95_len(_0);
    _11 = f95_len(_1);
    _10 = _3 != _11;
    if _10 {
        return false;
    }
    _4 = 0usize;
    'b2: {
        'l3: loop {
            _12 = _4 < _3;
            if _12 {
                _16 = _4;
                _21 = _0.f1;
                _19 = _0.f0;
                _21 = rt::Int::sub(_21, _16);
                _21 = rt::Int::sub(_21, 1usize);
                _25 = _19.wrapping_add(_16);
                _15 = _25;
                _18 = _4;
                _21 = _1.f1;
                _19 = _1.f0;
                _21 = rt::Int::sub(_21, _18);
                _21 = rt::Int::sub(_21, 1usize);
                _25 = _19.wrapping_add(_18);
                _17 = _25;
                _14 = f378_eq(_15, _17);
                _13 = !_14;
                if _13 {
                    return false;
                }
                _4 = rt::Int::add(_4, 1usize);
            } else {
                break 'b2;
            }
        }
    }
    _2 = true;
    return _2;
}

/// `alloc::vec::impl-Vec-T-A-2::truncate<slab::cases::Held, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl slab::cases::Held::impl-Drop>`
pub unsafe fn f308_truncate(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: bool = rt::zeroed();
    let mut _9: bool = rt::zeroed();
    let mut _10: bool = rt::zeroed();
    let mut _11: bool = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    _7 = _0;
    _2 = _7;
    _3 = f379_drops_nothing();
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
    _5 = _2.cast::<*mut u8>().read();
    _6 = _1;
    'b0: {
        'l1: loop {
            _11 = _6 != _4;
            if _11 {
                _12 = f298_slot(_5, _6);
                _14 = _12;
                _13 = f380_drop(_14);
                _6 = rt::Int::add(_6, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `alloc::vec::buffer::deallocate_in<slab::cases::Held, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f309_deallocate_in(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
    let mut _3: usize = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: () = rt::zeroed();
    _4 = _2 == 0usize;
    if _4 {
        return ();
    }
    _5 = size_of::<T65_Held>();
    _3 = rt::Int::mul(_2, _5);
    _6 = _1;
    _7 = align_of::<T65_Held>();
    _8 = f359_deallocate(_0, _6, _3, _7);
    return ();
}

/// `alloc::vec::impl-Drop-for-Vec-T-A::drop<slab::arena::Group, alloc::alloc::Global, impl slab::arena::Group::impl-Drop, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<alloc::alloc::Global>>`
pub unsafe fn f310_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: T17_Header = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: () = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: T11_Global = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: () = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: T11_Global = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _19: () = rt::zeroed();
    _1 = _0;
    _3 = _1;
    _4 = f381_truncate(_3, 0usize);
    _2 = _1.cast::<T17_Header>().read();
    {
        let mut storage = core::mem::MaybeUninit::<T11_Global>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _6 = _1.wrapping_add(rt::pick(12, 24));
        _7 = _6.cast::<T11_Global>().read();
        _5.cast::<T11_Global>().write(_7);
        _8 = _5;
        _9 = _2.f0;
        _11 = _2.f1;
        _10 = f382_deallocate_in(_8, _9, _11);
        _12 = _1.wrapping_add(rt::pick(12, 24));
        _14 = _5.cast::<T11_Global>().read();
        _12.cast::<T11_Global>().write(_14);
        _13 = ();
    }
    _15 = _0.wrapping_add(rt::pick(12, 24));
    _19 = f264_drop(_15);
    return ();
}

/// `alloc::vec::impl-Vec-T-A-2::truncate<slab::cache::Track, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl slab::cache::Track::impl-Drop>`
pub unsafe fn f311_truncate(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: bool = rt::zeroed();
    let mut _9: bool = rt::zeroed();
    let mut _10: bool = rt::zeroed();
    let mut _11: bool = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    _7 = _0;
    _2 = _7;
    _3 = f383_drops_nothing();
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
    _5 = _2.cast::<*mut u8>().read();
    _6 = _1;
    'b0: {
        'l1: loop {
            _11 = _6 != _4;
            if _11 {
                _12 = f242_slot(_5, _6);
                _14 = _12;
                _13 = f91_drop(_14);
                _6 = rt::Int::add(_6, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `alloc::vec::buffer::deallocate_in<slab::cache::Track, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f312_deallocate_in(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
    let mut _3: usize = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: () = rt::zeroed();
    _4 = _2 == 0usize;
    if _4 {
        return ();
    }
    _5 = size_of::<T39_Track>();
    _3 = rt::Int::mul(_2, _5);
    _6 = _1;
    _7 = align_of::<T39_Track>();
    _8 = f359_deallocate(_0, _6, _3, _7);
    return ();
}

/// `alloc::vec::impl-Vec-T-A-2::truncate<slab::store::Slab, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl slab::store::Slab::impl-Drop>`
pub unsafe fn f313_truncate(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: bool = rt::zeroed();
    let mut _9: bool = rt::zeroed();
    let mut _10: bool = rt::zeroed();
    let mut _11: bool = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    _7 = _0;
    _2 = _7;
    _3 = f384_drops_nothing();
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
    _5 = _2.cast::<*mut u8>().read();
    _6 = _1;
    'b0: {
        'l1: loop {
            _11 = _6 != _4;
            if _11 {
                _12 = f385_slot(_5, _6);
                _14 = _12;
                _13 = f386_drop(_14);
                _6 = rt::Int::add(_6, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `alloc::vec::buffer::deallocate_in<slab::store::Slab, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f314_deallocate_in(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
    let mut _3: usize = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: () = rt::zeroed();
    _4 = _2 == 0usize;
    if _4 {
        return ();
    }
    _5 = size_of::<T47_Slab>();
    _3 = rt::Int::mul(_2, _5);
    _6 = _1;
    _7 = align_of::<T47_Slab>();
    _8 = f359_deallocate(_0, _6, _3, _7);
    return ();
}

/// `core::slice::ends::impl-RefSlice-a-T::last<u32>`
pub unsafe fn f315_last(mut _0: T38_RefSlice) -> T28_Option {
    let mut _1: T28_Option = rt::zeroed();
    let mut _2: usize = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: T28_Option = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    _2 = f387_len(_0);
    _3 = _2 == 0usize;
    if _3 {
        _4 = T28_Option::v0();
        return _4;
    }
    _6 = rt::Int::sub(_2, 1usize);
    _9 = _0.f1;
    _7 = _0.f0;
    _9 = rt::Int::sub(_9, _6);
    _9 = rt::Int::sub(_9, 1usize);
    _13 = _7.cast::<u32>().wrapping_add(_6).cast::<u8>();
    _5 = _13;
    _1 = T28_Option::v1(_5);
    return _1;
}

/// `core::option::impl-Option-T-5::copied<u32>`
pub unsafe fn f316_copied(mut _0: T28_Option) -> T14_Option {
    let mut _1: T14_Option = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: u32 = rt::zeroed();
    let mut _7: u32 = rt::zeroed();
    _7 = rt::Enum::variant_of(&_0);
    match _7 as u32 {
        1 => {
            _2 = rt::field::<_, *mut u8>(&_0, 1, 0);
            _3 = _2.cast::<u32>().read();
            _1 = T14_Option::v1(_3);
        }
        0 => {
            _1 = T14_Option::v0();
        }
        _ => {
            rt::unreachable();
        }
    }
    return _1;
}

/// `core::option::impl-Option-T-2::unwrap_or<u32, impl core::ops::impl-Drop-for-T<u32>>`
pub unsafe fn f317_unwrap_or(mut _0: T14_Option, mut _1: u32) -> u32 {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: u32 = rt::zeroed();
    let mut _4: u32 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    let mut _6: bool = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _10: u32 = rt::zeroed();
    let mut _11: () = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T14_Option>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _6 = false;
        _2.cast::<T14_Option>().write(_0);
        _6 = true;
        _10 = <T14_Option as rt::Enum>::variant(_2);
        match _10 as u32 {
            1 => {
                _6 = false;
                _4 = _2.wrapping_add(4).cast::<u32>().read();
                _5 = f388_drop(_1);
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
            _11 = f389_drop(_7);
        }
        _6 = false;
        return _3;
    }
    rt::unreachable()
}

/// `alloc::vec::impl-Vec-T-A::push<slab::store::SliceRef, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f318_push(mut _0: *mut u8, mut _1: T23_SliceRef) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: bool = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _14: () = rt::zeroed();
    let mut _15: usize = rt::zeroed();
    _3 = _0;
    _2 = _3;
    _4 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _6 = _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
    _5 = _4 == _6;
    if _5 {
        _8 = size_of::<T23_SliceRef>();
        _7 = f219_doubled(_4, _8);
        _10 = _0.wrapping_add(rt::pick(12, 24));
        _11 = _2.cast::<*mut u8>().read();
        _9 = f390_grow_to(_10, _11, _4, _7);
        _2.cast::<*mut u8>().write(_9);
        _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().write(_7);
    }
    _13 = _2.cast::<*mut u8>().read();
    _12 = f391_slot(_13, _4);
    _12.cast::<T23_SliceRef>().write(_1);
    _14 = ();
    _15 = rt::Int::add(_4, 1usize);
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_15);
    return ();
}

/// `core::mem::size_of<slab::store::SliceRef>`
pub unsafe fn f319_size_of() -> usize {
    let mut _0: usize = rt::zeroed();
    _0 = size_of::<T23_SliceRef>();
    return _0;
}

/// `core::convert::fallible::impl-TryFrom-u128-for-u64::try_from`
pub unsafe fn f320_try_from(mut _0: u128) -> T82_Result {
    let mut _1: T82_Result = rt::zeroed();
    let mut _2: u64 = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: u128 = rt::zeroed();
    let mut _6: T36_TryFromIntError = rt::zeroed();
    _2 = _0 as u64;
    _5 = _2 as u128;
    _4 = _5 == _0;
    _3 = _4 & true;
    if _3 {
        _1 = T82_Result::v0(_2);
    } else {
        _6 = f392_overflow(_0);
        _1 = T82_Result::v1(_6);
    }
    return _1;
}

/// `core::result::impl-Result-T-E::unwrap_or<u64, core::num::TryFromIntError, impl core::ops::impl-Drop-for-T<u64>, impl core::ops::impl-Drop-for-T<core::num::TryFromIntError>>`
pub unsafe fn f321_unwrap_or(mut _0: T82_Result, mut _1: u64) -> u64 {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: u64 = rt::zeroed();
    let mut _5: u64 = rt::zeroed();
    let mut _6: bool = rt::zeroed();
    let mut _7: bool = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _11: u32 = rt::zeroed();
    let mut _12: () = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T82_Result>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<u64>::uninit();
            _3 = (&raw mut storage).cast::<u8>();
            _6 = false;
            _7 = false;
            _2.cast::<T82_Result>().write(_0);
            _7 = true;
            _3.cast::<u64>().write(_1);
            _6 = true;
            _11 = <T82_Result as rt::Enum>::variant(_2);
            match _11 as u32 {
                0 => {
                    _7 = false;
                    _5 = _2.wrapping_add(8).cast::<u64>().read();
                    _4 = _5;
                }
                1 => {
                    _4 = _3.cast::<u64>().read();
                    _6 = false;
                }
                _ => {
                    rt::unreachable();
                }
            }
            if _6 {
                _8 = _3;
                _12 = f393_drop(_8);
            }
            _6 = false;
            if _7 {
                _8 = _2;
                _12 = f394_drop(_8);
            }
            _7 = false;
            return _4;
        }
    }
    rt::unreachable()
}

/// `alloc::vec::buffer::dangling_address<slab::store::SliceRef>`
pub unsafe fn f322_dangling_address() -> usize {
    let mut _0: usize = rt::zeroed();
    let mut _1: usize = rt::zeroed();
    let mut _2: bool = rt::zeroed();
    _1 = align_of::<T23_SliceRef>();
    _2 = _1 < 16usize;
    if _2 {
        _0 = 16usize;
    } else {
        _0 = _1;
    }
    return _0;
}

/// `core::slice::from_raw_parts_mut<slab::arena::Group>`
pub unsafe fn f323_from_raw_parts_mut(mut _0: *mut u8, mut _1: usize) -> T75_MutSlice {
    let mut _2: T75_MutSlice = rt::zeroed();
    let mut _3: T75_MutSlice = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T75_MutSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    _4 = size_of::<[T70_Group; 0]>();
    _6 = _0;
    _5 = T75_MutSlice { f0: _6, f1: _1 };
    _9 = _5.f1;
    _7 = _5.f0;
    _3 = T75_MutSlice { f0: _7, f1: _9 };
    _9 = _3.f1;
    _7 = _3.f0;
    _2 = T75_MutSlice { f0: _7, f1: _9 };
    return _2;
}

/// `core::slice::index::impl-SliceIndex-a-mut-T-for-usize::get<slab::arena::Group>`
pub unsafe fn f324_get(mut _0: usize, mut _1: T75_MutSlice) -> T28_Option {
    let mut _2: T28_Option = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T76_RefSlice = rt::zeroed();
    let mut _6: T28_Option = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: T75_MutSlice = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    _11 = _1.f1;
    _9 = _1.f0;
    _5 = T76_RefSlice { f0: _9, f1: _11 };
    _4 = f395_len(_5);
    _3 = _0 >= _4;
    if _3 {
        _6 = T28_Option::v0();
        return _6;
    }
    _11 = _1.f1;
    _9 = _1.f0;
    _8 = T75_MutSlice { f0: _9, f1: _11 };
    _7 = f396_index_mut(_8, _0);
    _2 = T28_Option::v1(_7);
    return _2;
}

/// `slab::arena::Frames::impl-Drop::drop`
pub unsafe fn f325_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    _1 = _0;
    _5 = f227_drop(_1);
    _1 = _0.wrapping_add(rt::pick(12, 24));
    _5 = f125_drop(_1);
    return ();
}

/// `alloc::vec::buffer::grow_to<slab::arena::Group, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f326_grow_to(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> *mut u8 {
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: T11_Global = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: T11_Global = rt::zeroed();
    _5 = size_of::<T70_Group>();
    _6 = align_of::<T70_Group>();
    {
        let mut storage = core::mem::MaybeUninit::<T11_Global>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        _9 = _0;
        _10 = _9.cast::<T11_Global>().read();
        _7.cast::<T11_Global>().write(_10);
        _11 = _7;
        _12 = _1;
        _8 = f339_resize_or_abort(_11, _12, _2, _3, _5, _6);
        _14 = _7.cast::<T11_Global>().read();
        _0.cast::<T11_Global>().write(_14);
        _13 = ();
        _4 = _8;
    }
    return _4;
}

/// `alloc::vec::slot<slab::arena::Group>`
pub unsafe fn f327_slot(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T70_Group>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _2 = _3.with_addr(_4);
    return _2;
}

/// `core::slice::impl-RefSlice-a-T-3::len<slab::cache::Track>`
pub unsafe fn f328_len(mut _0: T29_RefSlice) -> usize {
    let mut _1: usize = rt::zeroed();
    _1 = _0.f1;
    return _1;
}

/// `core::slice::impl-MutSlice-a-T-3::index_mut<slab::cache::Track>`
pub unsafe fn f329_index_mut(mut _0: T30_MutSlice, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    _3 = _0.f0;
    _4 = f397_element(_3, _1);
    _2 = _4;
    return _2;
}

/// `core::mem::replace<alloc::vec::block::Slots<slab::arena::GroupId>>`
pub unsafe fn f330_replace(mut _0: *mut u8, mut _1: T34_Slots) -> T34_Slots {
    let mut _2: T34_Slots = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: T34_Slots = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: () = rt::zeroed();
    _3 = _0;
    _5 = _3;
    _4 = _5.cast::<T34_Slots>().read();
    _3.cast::<T34_Slots>().write(_1);
    _6 = ();
    _2 = _4;
    return _2;
}

/// `std::collections::vec_deque::capacity::grown<slab::arena::GroupId>`
pub unsafe fn f331_grown(mut _0: T34_Slots, mut _1: usize, mut _2: usize, mut _3: usize) -> T34_Slots {
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T34_Slots = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: T34_Slots = rt::zeroed();
    let mut _8: T88_Option = rt::zeroed();
    let mut _9: T81_generated_7f443bcd057b90f4 = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: usize = rt::zeroed();
    let mut _14: T34_Slots = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _16: () = rt::zeroed();
    let mut _20: u32 = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T34_Slots>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _4.cast::<T34_Slots>().write(_0);
        'b0: {
            'b1: {
                _8 = f398_checked_add(_2, _3);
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
            _9 = f399_out_of_memory();
            rt::unreachable();
        }
        _12 = _4;
        _11 = f206_capacity(_12);
        _13 = f400_size_of();
        _10 = f401_next_capacity(_11, _6, _13);
        _7 = f402_with_capacity(_10);
        _14 = _7;
        _15 = _4;
        _16 = f403_move_to(_14, _15, _1, _2);
        _5 = _4.cast::<T34_Slots>().read();
        return _5;
    }
    rt::unreachable()
}

/// `alloc::vec::block::impl-Slots-T-2::as_mut_slice<slab::arena::GroupId>`
pub unsafe fn f332_as_mut_slice(mut _0: *mut u8) -> T84_MutSlice {
    let mut _1: T84_MutSlice = rt::zeroed();
    let mut _2: T84_MutSlice = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: T84_MutSlice = rt::zeroed();
    let mut _5: T84_MutSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    _3 = size_of::<[T83_Slot; 0]>();
    _7 = _0.cast::<*mut u8>().read();
    _6 = _7;
    _8 = _0.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
    _5 = f404_from_raw_parts_mut(_6, _8);
    _11 = _5.f1;
    _9 = _5.f0;
    _4 = T84_MutSlice { f0: _9, f1: _11 };
    _11 = _4.f1;
    _9 = _4.f0;
    _2 = T84_MutSlice { f0: _9, f1: _11 };
    _11 = _2.f1;
    _9 = _2.f0;
    _1 = T84_MutSlice { f0: _9, f1: _11 };
    return _1;
}

/// `core::slot::impl-Slot-T::put<slab::arena::GroupId>`
pub unsafe fn f333_put(mut _0: *mut u8, mut _1: T0_GroupId) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: () = rt::zeroed();
    _2 = _0;
    _2.cast::<T0_GroupId>().write(_1);
    _3 = ();
    return ();
}

/// `core::slice::from_raw_parts<slab::arena::Group>`
pub unsafe fn f334_from_raw_parts(mut _0: *mut u8, mut _1: usize) -> T76_RefSlice {
    let mut _2: T76_RefSlice = rt::zeroed();
    let mut _3: T76_RefSlice = rt::zeroed();
    let mut _4: T76_RefSlice = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    _5 = _0;
    _4 = T76_RefSlice { f0: _5, f1: _1 };
    _8 = _4.f1;
    _6 = _4.f0;
    _3 = T76_RefSlice { f0: _6, f1: _8 };
    _8 = _3.f1;
    _6 = _3.f0;
    _2 = T76_RefSlice { f0: _6, f1: _8 };
    return _2;
}

/// `core::slice::index::impl-SliceIndex-a-T-for-usize::get<slab::arena::Group>`
pub unsafe fn f335_get(mut _0: usize, mut _1: T76_RefSlice) -> T28_Option {
    let mut _2: T28_Option = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T28_Option = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    _4 = _1.f1;
    _3 = _0 >= _4;
    if _3 {
        _5 = T28_Option::v0();
        return _5;
    }
    _7 = _0;
    _10 = _1.f1;
    _8 = _1.f0;
    _10 = rt::Int::sub(_10, _7);
    _10 = rt::Int::sub(_10, 1usize);
    _14 = _8.cast::<T70_Group>().wrapping_add(_7).cast::<u8>();
    _6 = _14;
    _2 = T28_Option::v1(_6);
    return _2;
}

/// `std::collections::vec_deque::impl-VecDeque-T::front<slab::arena::GroupId>`
pub unsafe fn f336_front(mut _0: *mut u8) -> T28_Option {
    let mut _1: T28_Option = rt::zeroed();
    let mut _2: bool = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    _3 = _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
    _2 = _3 == 0usize;
    if _2 {
        _1 = T28_Option::v0();
    } else {
        _5 = _0;
        _6 = _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
        _4 = f405_at(_5, _6);
        _1 = T28_Option::v1(_4);
    }
    return _1;
}

/// `slab::policy::impl-Pool::target`
pub unsafe fn f337_target(mut _0: *mut u8) -> u64 {
    let mut _1: u64 = rt::zeroed();
    let mut _2: u64 = rt::zeroed();
    let mut _3: u64 = rt::zeroed();
    _2 = _0.wrapping_add(16).cast::<u64>().read();
    _3 = _0.wrapping_add(32).cast::<u64>().read();
    _1 = f103_max(_2, _3);
    return _1;
}

/// `alloc::vec::buffer::least_capacity`
pub unsafe fn f338_least_capacity(mut _0: usize) -> usize {
    let mut _1: usize = rt::zeroed();
    let mut _2: bool = rt::zeroed();
    let mut _3: bool = rt::zeroed();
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

/// `alloc::vec::buffer::resize_or_abort<alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f339_resize_or_abort(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize, mut _4: usize, mut _5: usize) -> *mut u8 {
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: T89_Result = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: T81_generated_7f443bcd057b90f4 = rt::zeroed();
    let mut _13: u32 = rt::zeroed();
    _7 = f406_resize(_0, _1, _2, _3, _4, _5);
    _13 = rt::Enum::variant_of(&_7);
    match _13 as u32 {
        0 => {
            _8 = rt::field::<_, *mut u8>(&_7, 0, rt::pick(4, 8));
            _6 = _8;
        }
        1 => {
            _9 = f399_out_of_memory();
            rt::unreachable();
        }
        _ => {
            rt::unreachable();
        }
    }
    return _6;
}

/// `alloc::vec::buffer::dangling_address<slab::arena::GroupId>`
pub unsafe fn f340_dangling_address() -> usize {
    let mut _0: usize = rt::zeroed();
    let mut _1: usize = rt::zeroed();
    let mut _2: bool = rt::zeroed();
    _1 = align_of::<T0_GroupId>();
    _2 = _1 < 16usize;
    if _2 {
        _0 = 16usize;
    } else {
        _0 = _1;
    }
    return _0;
}

/// `core::slot::impl-Slot-T-2::take<slab::arena::GroupId>`
pub unsafe fn f341_take(mut _0: *mut u8) -> T0_GroupId {
    let mut _1: T0_GroupId = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    _2 = _0;
    _1 = _2.cast::<T0_GroupId>().read();
    return _1;
}

/// `core::mem::replace<alloc::vec::Vec<slab::store::SliceRef, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>>`
pub unsafe fn f342_replace(mut _0: *mut u8, mut _1: T72_Vec) -> T72_Vec {
    let mut _2: T72_Vec = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: T72_Vec = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: () = rt::zeroed();
    _3 = _0;
    _5 = _3;
    _4 = _5.cast::<T72_Vec>().read();
    _3.cast::<T72_Vec>().write(_1);
    _6 = ();
    _2 = _4;
    return _2;
}

/// `alloc::vec::impl-Vec-T-A::remove_last<slab::store::SliceRef, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f343_remove_last(mut _0: *mut u8) -> T23_SliceRef {
    let mut _1: T23_SliceRef = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    _3 = _0;
    _2 = _3;
    _4 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _5 = rt::Int::sub(_4, 1usize);
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_5);
    _8 = _2.cast::<*mut u8>().read();
    _9 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _7 = f391_slot(_8, _9);
    _6 = _7;
    _1 = _6.cast::<T23_SliceRef>().read();
    return _1;
}

/// `alloc::vec::impl-Vec-T-A-2::truncate<slab::store::SliceRef, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl slab::store::SliceRef::impl-Drop>`
pub unsafe fn f344_truncate(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: bool = rt::zeroed();
    let mut _9: bool = rt::zeroed();
    let mut _10: bool = rt::zeroed();
    let mut _11: bool = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    _7 = _0;
    _2 = _7;
    _3 = f407_drops_nothing();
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
    _5 = _2.cast::<*mut u8>().read();
    _6 = _1;
    'b0: {
        'l1: loop {
            _11 = _6 != _4;
            if _11 {
                _12 = f391_slot(_5, _6);
                _14 = _12;
                _13 = f38_drop(_14);
                _6 = rt::Int::add(_6, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `alloc::vec::buffer::deallocate_in<slab::store::SliceRef, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f345_deallocate_in(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
    let mut _3: usize = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: () = rt::zeroed();
    _4 = _2 == 0usize;
    if _4 {
        return ();
    }
    _5 = size_of::<T23_SliceRef>();
    _3 = rt::Int::mul(_2, _5);
    _6 = _1;
    _7 = align_of::<T23_SliceRef>();
    _8 = f359_deallocate(_0, _6, _3, _7);
    return ();
}

/// `std::collections::vec_deque::editing::drop_range<slab::arena::GroupId, impl core::ops::impl-Drop-for-T<slab::arena::GroupId>>`
pub unsafe fn f346_drop_range(mut _0: T84_MutSlice, mut _1: usize, mut _2: usize, mut _3: usize) -> () {
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: bool = rt::zeroed();
    let mut _7: bool = rt::zeroed();
    let mut _8: T91_RefSlice = rt::zeroed();
    let mut _9: bool = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: () = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _15: usize = rt::zeroed();
    let mut _19: *mut u8 = rt::zeroed();
    _7 = f408_needs_drop();
    _6 = !_7;
    if _6 {
        return ();
    }
    _15 = _0.f1;
    _13 = _0.f0;
    _8 = T91_RefSlice { f0: _13, f1: _15 };
    _4 = f409_len(_8);
    _5 = _2;
    'b0: {
        'l1: loop {
            _9 = _5 < _3;
            if _9 {
                _10 = f207_position(_4, _1, _5);
                _15 = _0.f1;
                _13 = _0.f0;
                _15 = rt::Int::sub(_15, _10);
                _15 = rt::Int::sub(_15, 1usize);
                _19 = _13.cast::<T83_Slot>().wrapping_add(_10).cast::<u8>();
                _11 = _19;
                _12 = f410_clear(_11);
                _5 = rt::Int::add(_5, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `alloc::vec::block::deallocate_if_any<slab::arena::GroupId>`
pub unsafe fn f347_deallocate_if_any(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: bool = rt::zeroed();
    let mut _3: () = rt::zeroed();
    _2 = _1 == 0usize;
    if _2 {
        return ();
    }
    _3 = f411_deallocate(_0, _1);
    return ();
}

/// `alloc::vec::buffer::dangling_address<slab::arena::Group>`
pub unsafe fn f348_dangling_address() -> usize {
    let mut _0: usize = rt::zeroed();
    let mut _1: usize = rt::zeroed();
    let mut _2: bool = rt::zeroed();
    _1 = align_of::<T70_Group>();
    _2 = _1 < 16usize;
    if _2 {
        _0 = 16usize;
    } else {
        _0 = _1;
    }
    return _0;
}

/// `core::num::unsigned::dividing::impl-u64::div_euclid::string-0`
pub static S2_string_0: rt::Static<[u8; 25]> = rt::Static::new(unsafe { *b"attempt to divide by zero" });

/// `core::num::unsigned::dividing::impl-u64-2::over`
pub unsafe fn f349_over(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64 = rt::zeroed();
    _2 = rt::Int::div(_0, _1);
    return _2;
}

/// `core::mem::drop<u64, impl core::ops::impl-Drop-for-T<u64>>`
pub unsafe fn f350_drop(mut _0: u64) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _6: () = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<u64>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<u64>().write(_0);
        _2 = _1;
        _6 = f393_drop(_2);
        return ();
    }
    rt::unreachable()
}

/// `core::option::Option::impl-Drop::drop<u64, impl core::ops::impl-Drop-for-T<u64>>`
pub unsafe fn f351_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _4: u32 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    _4 = <T40_Option as rt::Enum>::variant(_0);
    match _4 as u32 {
        0 => {
            return ();
        }
        1 => {
            _1 = _0.wrapping_add(8);
            _5 = f393_drop(_1);
            return ();
        }
        _ => {
            rt::unreachable();
        }
    }
    rt::unreachable()
}

/// `std::collections::vec_deque::ring::previous`
pub unsafe fn f352_previous(mut _0: usize, mut _1: usize) -> usize {
    let mut _2: usize = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    _3 = _1 == 0usize;
    if _3 {
        _2 = rt::Int::sub(_0, 1usize);
    } else {
        _2 = rt::Int::sub(_1, 1usize);
    }
    return _2;
}

/// `slab::store::impl-StreamSlab::vacant`
pub unsafe fn f353_vacant(mut _0: *mut u8) -> T14_Option {
    let mut _1: T14_Option = rt::zeroed();
    let mut _2: usize = rt::zeroed();
    let mut _3: T14_Option = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: u32 = rt::zeroed();
    let mut _6: T28_Option = rt::zeroed();
    let mut _7: T45_MutSlice = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: bool = rt::zeroed();
    let mut _12: u32 = rt::zeroed();
    let mut _13: bool = rt::zeroed();
    let mut _14: usize = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _16: usize = rt::zeroed();
    let mut _17: u32 = rt::zeroed();
    let mut _18: T48_Vec = rt::zeroed();
    let mut _19: usize = rt::zeroed();
    let mut _20: u32 = rt::zeroed();
    let mut _21: T14_Option = rt::zeroed();
    let mut _22: *mut u8 = rt::zeroed();
    let mut _23: bool = rt::zeroed();
    let mut _24: usize = rt::zeroed();
    let mut _25: u32 = rt::zeroed();
    let mut _26: T14_Option = rt::zeroed();
    let mut _28: *mut u8 = rt::zeroed();
    let mut _29: T47_Slab = rt::zeroed();
    let mut _30: () = rt::zeroed();
    let mut _31: u32 = rt::zeroed();
    let mut _32: u32 = rt::zeroed();
    let mut _33: *mut u8 = rt::zeroed();
    let mut _36: u32 = rt::zeroed();
    let mut _37: () = rt::zeroed();
    'b0: {
        'l1: loop {
            'b2: {
                'b3: {
                    _4 = _0.wrapping_add(rt::pick(12, 24));
                    _3 = f90_pop(_4);
                    _36 = rt::Enum::variant_of(&_3);
                    match _36 as u32 {
                        1 => {
                        }
                        _ => {
                            break 'b3;
                        }
                    }
                    _5 = rt::field::<_, u32>(&_3, 1, 4);
                    'b4: {
                        'b5: {
                            _8 = _0;
                            _7 = f114_deref_mut(_8);
                            _9 = _5 as usize;
                            _6 = f115_get_mut(_7, _9);
                            _36 = rt::Enum::variant_of(&_6);
                            match _36 as u32 {
                                1 => {
                                }
                                _ => {
                                    break 'b5;
                                }
                            }
                            _10 = rt::field::<_, *mut u8>(&_6, 1, 0);
                            _12 = _10.wrapping_add(rt::pick(16, 32)).cast::<u32>().read();
                            _11 = _12 == 0u32;
                            if _11 {
                                _15 = _10;
                                _14 = f109_len(_15);
                                _17 = _0.wrapping_add(rt::pick(40, 64)).cast::<u32>().read();
                                _16 = _17 as usize;
                                _13 = _14 < _16;
                                if _13 {
                                    _20 = _0.wrapping_add(rt::pick(40, 64)).cast::<u32>().read();
                                    _19 = _20 as usize;
                                    _18 = f412_zeroed(_19);
                                    _33 = _10;
                                    _37 = f129_drop(_33);
                                    _33.cast::<T48_Vec>().write(_18);
                                }
                                _10.wrapping_add(rt::pick(12, 24)).cast::<usize>().write(0usize);
                                _21 = T14_Option::v1(_5);
                                return _21;
                            }
                            break 'b4;
                        }
                    }
                    break 'b2;
                }
                break 'b0;
            }
        }
    }
    _22 = _0;
    _2 = f126_len(_22);
    _25 = _0.wrapping_add(rt::pick(44, 68)).cast::<u32>().read();
    _24 = _25 as usize;
    _23 = _2 >= _24;
    if _23 {
        _26 = T14_Option::v0();
        return _26;
    }
    _31 = _0.wrapping_add(rt::pick(40, 64)).cast::<u32>().read();
    _29 = f413_new(_31);
    _28 = _0;
    _30 = f414_push(_28, _29);
    _32 = rt::exact!(_2, usize, u32);
    _1 = T14_Option::v1(_32);
    return _1;
}

/// `core::slice::impl-RefSlice-a-T-3::len<slab::store::Slab>`
pub unsafe fn f354_len(mut _0: T43_RefSlice) -> usize {
    let mut _1: usize = rt::zeroed();
    _1 = _0.f1;
    return _1;
}

/// `core::slice::impl-MutSlice-a-T-3::index_mut<slab::store::Slab>`
pub unsafe fn f355_index_mut(mut _0: T45_MutSlice, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    _3 = _0.f0;
    _4 = f415_element(_3, _1);
    _2 = _4;
    return _2;
}

/// `core::slice::from_raw_parts<u8>`
pub unsafe fn f356_from_raw_parts(mut _0: *mut u8, mut _1: usize) -> T1_RefSlice {
    let mut _2: T1_RefSlice = rt::zeroed();
    let mut _3: T1_RefSlice = rt::zeroed();
    let mut _4: T1_RefSlice = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    _5 = _0;
    _4 = T1_RefSlice { f0: _5, f1: _1 };
    _8 = _4.f1;
    _6 = _4.f0;
    _3 = T1_RefSlice { f0: _6, f1: _8 };
    _8 = _3.f1;
    _6 = _3.f0;
    _2 = T1_RefSlice { f0: _6, f1: _8 };
    return _2;
}

/// `core::slice::from_raw_parts_mut<u8>`
pub unsafe fn f357_from_raw_parts_mut(mut _0: *mut u8, mut _1: usize) -> T25_MutSlice {
    let mut _2: T25_MutSlice = rt::zeroed();
    let mut _3: T25_MutSlice = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T25_MutSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    _4 = size_of::<[u8; 0]>();
    _6 = _0;
    _5 = T25_MutSlice { f0: _6, f1: _1 };
    _9 = _5.f1;
    _7 = _5.f0;
    _3 = T25_MutSlice { f0: _7, f1: _9 };
    _9 = _3.f1;
    _7 = _3.f0;
    _2 = T25_MutSlice { f0: _7, f1: _9 };
    return _2;
}

/// `core::ops::impl-Drop-for-T::drops_nothing<u32>`
pub unsafe fn f358_drops_nothing() -> bool {
    let mut _0: bool = rt::zeroed();
    _0 = true;
    return _0;
}

/// `alloc::alloc::impl-Allocator-for-Global::deallocate`
pub unsafe fn f359_deallocate(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> () {
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: () = rt::zeroed();
    _5 = S3_LEDGER.get();
    _4 = _5;
    _6 = f416_give_back(_1, _2, _3);
    return ();
}

/// `core::ops::impl-Drop-for-T::drops_nothing<u8>`
pub unsafe fn f360_drops_nothing() -> bool {
    let mut _0: bool = rt::zeroed();
    _0 = true;
    return _0;
}

/// `alloc::vec::slot<u8>`
pub unsafe fn f361_slot(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<u8>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _2 = _3.with_addr(_4);
    return _2;
}

/// `core::ops::impl-Drop-for-T::drop<u8>`
pub unsafe fn f362_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `core::slice::element<slab::cases::Written>`
pub unsafe fn f363_element(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T56_Written>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _8 = _3.with_addr(_4);
    _2 = _8;
    return _2;
}

/// `core::slice::views::empty_mut<core::slot::Slot<u8>>`
pub unsafe fn f364_empty_mut() -> T85_MutSlice {
    let mut _0: T85_MutSlice = rt::zeroed();
    let mut _1: T85_MutSlice = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T85_MutSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    _3 = core::ptr::without_provenance_mut::<u8>(0usize);
    _4 = align_of::<[T92_Slot; 0]>();
    _2 = _3.with_addr(_4);
    _6 = _2;
    _5 = T85_MutSlice { f0: _6, f1: 0usize };
    _9 = _5.f1;
    _7 = _5.f0;
    _1 = T85_MutSlice { f0: _7, f1: _9 };
    _9 = _1.f1;
    _7 = _1.f0;
    _0 = T85_MutSlice { f0: _7, f1: _9 };
    return _0;
}

/// `core::slice::views::empty<u8>`
pub unsafe fn f365_empty() -> T1_RefSlice {
    let mut _0: T1_RefSlice = rt::zeroed();
    let mut _1: T1_RefSlice = rt::zeroed();
    let mut _2: T25_MutSlice = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    _2 = f417_empty_mut();
    _5 = _2.f1;
    _3 = _2.f0;
    _1 = T1_RefSlice { f0: _3, f1: _5 };
    _5 = _1.f1;
    _3 = _1.f0;
    _0 = T1_RefSlice { f0: _3, f1: _5 };
    return _0;
}

/// `core::clone::impl-Clone-for-T::clone_in_bulk<u8>`
pub unsafe fn f366_clone_in_bulk(mut _0: T85_MutSlice, mut _1: T1_RefSlice) -> bool {
    let mut _2: bool = rt::zeroed();
    let mut _4: T85_MutSlice = rt::zeroed();
    let mut _5: T1_RefSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    _8 = _1.f1;
    _6 = _1.f0;
    _5 = T1_RefSlice { f0: _6, f1: _8 };
    _8 = _0.f1;
    _6 = _0.f0;
    _4 = T85_MutSlice { f0: _6, f1: _8 };
    _2 = f418_copy_in_bulk(_4, _5);
    return _2;
}

/// `alloc::vec::gap::apply<alloc::vec::Vec<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>, alloc::vec::editing::impl-Vec-T-A::extend_from_slice::closure-1<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::clone::impl-Clone-for-T<u8>, core::slice::RefSlice<u8>>, impl alloc::vec::editing::impl-Vec-T-A::extend_from_slice::closure-1::FnOnce<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::clone::impl-Clone-for-T<u8>>>`
pub unsafe fn f367_apply(mut _0: T79_closure_1, mut _1: T48_Vec) -> T48_Vec {
    let mut _2: T48_Vec = rt::zeroed();
    let mut _3: T79_closure_1 = rt::zeroed();
    let mut _4: T93_generated_f8fa5e1c5000811a = rt::zeroed();
    _3 = _0;
    _4 = T93_generated_f8fa5e1c5000811a { f0: _1 };
    _2 = f419_call_once(_3, _4);
    return _2;
}

/// `alloc::vec::impl-Vec-T-A::clone_into_spare<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::clone::impl-Clone-for-T<u8>>`
pub unsafe fn f368_clone_into_spare(mut _0: *mut u8, mut _1: T1_RefSlice, mut _2: usize) -> () {
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: () = rt::zeroed();
    let mut _10: bool = rt::zeroed();
    let mut _11: u8 = rt::zeroed();
    let mut _12: T1_RefSlice = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    let mut _15: usize = rt::zeroed();
    let mut _16: () = rt::zeroed();
    let mut _17: usize = rt::zeroed();
    let mut _18: *mut u8 = rt::zeroed();
    let mut _20: usize = rt::zeroed();
    _4 = _0;
    _3 = _4;
    _8 = _0.wrapping_add(rt::pick(12, 24));
    _9 = f420_make_room(_3, _8, _2);
    _5 = _3.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _6 = _3.cast::<*mut u8>().read();
    _7 = 0usize;
    'b0: {
        'l1: loop {
            _10 = _7 != _2;
            if _10 {
                _20 = _1.f1;
                _18 = _1.f0;
                _12 = T1_RefSlice { f0: _18, f1: _20 };
                _11 = f421_clone_at(_12, _7);
                _14 = _6;
                _15 = rt::Int::add(_5, _7);
                _13 = f361_slot(_14, _15);
                _13.write(_11);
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

/// `core::panicking::aborting_caller`
pub unsafe fn f369_aborting_caller(mut _0: T57_Location) -> T57_Location {
    let mut _1: T57_Location = rt::zeroed();
    _1 = _0;
    return _1;
}

/// `core::panicking::impl-Location::text`
pub unsafe fn f370_text(mut _0: *mut u8) -> T86_LocationText {
    let mut _1: T86_LocationText = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: T94_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _5: [u8; 277] = rt::zeroed();
    let mut _6: [u8; 277] = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: u64 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: T1_RefSlice = rt::zeroed();
    let mut _11: T1_RefSlice = rt::zeroed();
    let mut _12: [u8; 256] = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    let mut _15: T46_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _16: T1_RefSlice = rt::zeroed();
    let mut _17: T46_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _18: usize = rt::zeroed();
    let mut _19: usize = rt::zeroed();
    let mut _20: u8 = rt::zeroed();
    let mut _21: usize = rt::zeroed();
    let mut _22: T25_MutSlice = rt::zeroed();
    let mut _23: *mut u8 = rt::zeroed();
    let mut _24: *mut u8 = rt::zeroed();
    let mut _25: usize = rt::zeroed();
    let mut _26: T1_RefSlice = rt::zeroed();
    let mut _27: usize = rt::zeroed();
    let mut _28: T25_MutSlice = rt::zeroed();
    let mut _29: *mut u8 = rt::zeroed();
    let mut _30: *mut u8 = rt::zeroed();
    let mut _31: usize = rt::zeroed();
    let mut _32: u64 = rt::zeroed();
    let mut _33: u64 = rt::zeroed();
    let mut _34: usize = rt::zeroed();
    let mut _35: T25_MutSlice = rt::zeroed();
    let mut _36: *mut u8 = rt::zeroed();
    let mut _37: *mut u8 = rt::zeroed();
    let mut _38: usize = rt::zeroed();
    let mut _39: u64 = rt::zeroed();
    let mut _40: u64 = rt::zeroed();
    let mut _41: [u8; 277] = rt::zeroed();
    let mut _42: *mut u8 = rt::zeroed();
    let mut _44: usize = rt::zeroed();
    let mut _45: u32 = rt::zeroed();
    let mut _48: *mut u8 = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<[u8; 277]>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _5 = [0u8; 277];
        _4 = T94_generated_5515cc7a453fbe40 { f0: _5, f1: 0usize };
        _6 = _4.f0;
        _2.cast::<[u8; 277]>().write(_6);
        _3 = _4.f1;
        'b0: {
            'b1: {
                _45 = <T57_Location as rt::Enum>::variant(_0);
                match _45 as u32 {
                    1 => {
                    }
                    _ => {
                        break 'b1;
                    }
                }
                _7 = _0.wrapping_add(rt::pick(4, 0)).cast::<*mut u8>().read();
                _8 = _0.wrapping_add(8).cast::<u64>().read();
                {
                    let mut storage = core::mem::MaybeUninit::<[u8; 256]>::uninit();
                    _9 = (&raw mut storage).cast::<u8>();
                    _12 = f422_bytes_of(_7);
                    _9.cast::<[u8; 256]>().write(_12);
                    _14 = _9;
                    _13 = _14;
                    _44 = 256usize;
                    _10 = T1_RefSlice { f0: _13, f1: _44 };
                    _17 = f119_split_at(_10, 1usize);
                    _16 = _17.f1;
                    _19 = 0usize;
                    _48 = _9.wrapping_add(_19);
                    _20 = _48.read();
                    _18 = _20 as usize;
                    _15 = f119_split_at(_16, _18);
                    _11 = _15.f0;
                    _24 = _2;
                    _23 = _24;
                    _44 = 277usize;
                    _22 = T25_MutSlice { f0: _23, f1: _44 };
                    _25 = _3;
                    _44 = _11.f1;
                    _42 = _11.f0;
                    _26 = T1_RefSlice { f0: _42, f1: _44 };
                    _21 = f423_append(_22, _25, _26);
                    _3 = _21;
                    _30 = _2;
                    _29 = _30;
                    _44 = 277usize;
                    _28 = T25_MutSlice { f0: _29, f1: _44 };
                    _31 = _3;
                    _33 = rt::Int::shr(_8, 32i32 as u64);
                    _32 = rt::Int::add(_33, 1u64);
                    _27 = f424_append_number(_28, _31, _32);
                    _3 = _27;
                    _37 = _2;
                    _36 = _37;
                    _44 = 277usize;
                    _35 = T25_MutSlice { f0: _36, f1: _44 };
                    _38 = _3;
                    _40 = _8 & 4294967295u64;
                    _39 = rt::Int::add(_40, 1u64);
                    _34 = f424_append_number(_35, _38, _39);
                    _3 = _34;
                }
                break 'b0;
            }
        }
        _41 = _2.cast::<[u8; 277]>().read();
        _1 = T86_LocationText { f0: _41, f1: _3 };
    }
    return _1;
}

/// `core::panicking::impl-LocationText::as_bytes`
pub unsafe fn f371_as_bytes(mut _0: *mut u8) -> T1_RefSlice {
    let mut _1: T1_RefSlice = rt::zeroed();
    let mut _2: T1_RefSlice = rt::zeroed();
    let mut _3: T1_RefSlice = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: T1_RefSlice = rt::zeroed();
    let mut _7: bool = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: T1_RefSlice = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: T1_RefSlice = rt::zeroed();
    let mut _13: usize = rt::zeroed();
    let mut _14: T46_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _15: T1_RefSlice = rt::zeroed();
    let mut _16: *mut u8 = rt::zeroed();
    let mut _18: usize = rt::zeroed();
    _5 = _0.wrapping_add(rt::pick(4, 8));
    _4 = _5;
    _18 = 277usize;
    _3 = T1_RefSlice { f0: _4, f1: _18 };
    _8 = _0.cast::<usize>().read();
    _9 = f95_len(_3);
    _7 = _8 <= _9;
    if _7 {
        {
            let mut storage = core::mem::MaybeUninit::<T46_generated_5515cc7a453fbe40>::uninit();
            _11 = (&raw mut storage).cast::<u8>();
            _12 = _3;
            _13 = _0.cast::<usize>().read();
            _14 = f119_split_at(_12, _13);
            _11.cast::<T46_generated_5515cc7a453fbe40>().write(_14);
            _18 = _11.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
            _16 = _11.cast::<*mut u8>().read();
            _10 = T1_RefSlice { f0: _16, f1: _18 };
        }
        _18 = _10.f1;
        _16 = _10.f0;
        _6 = T1_RefSlice { f0: _16, f1: _18 };
    } else {
        _18 = _3.f1;
        _16 = _3.f0;
        _15 = T1_RefSlice { f0: _16, f1: _18 };
        _18 = _15.f1;
        _16 = _15.f0;
        _6 = T1_RefSlice { f0: _16, f1: _18 };
    }
    _18 = _6.f1;
    _16 = _6.f0;
    _2 = T1_RefSlice { f0: _16, f1: _18 };
    _18 = _2.f1;
    _16 = _2.f0;
    _1 = T1_RefSlice { f0: _16, f1: _18 };
    return _1;
}

/// `core::panicking::abort_at`
pub unsafe fn f372_abort_at(mut _0: T80_RefStr, mut _1: T1_RefSlice) -> T81_generated_7f443bcd057b90f4 {
    let mut _2: T81_generated_7f443bcd057b90f4 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T1_RefSlice = rt::zeroed();
    let mut _6: [u8; 1024] = rt::zeroed();
    let mut _7: T25_MutSlice = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: T1_RefSlice = rt::zeroed();
    let mut _11: T1_RefSlice = rt::zeroed();
    let mut _12: T80_RefStr = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _14: T1_RefSlice = rt::zeroed();
    let mut _15: bool = rt::zeroed();
    let mut _16: usize = rt::zeroed();
    let mut _17: usize = rt::zeroed();
    let mut _18: T25_MutSlice = rt::zeroed();
    let mut _19: *mut u8 = rt::zeroed();
    let mut _20: *mut u8 = rt::zeroed();
    let mut _21: usize = rt::zeroed();
    let mut _22: T1_RefSlice = rt::zeroed();
    let mut _23: T1_RefSlice = rt::zeroed();
    let mut _24: T80_RefStr = rt::zeroed();
    let mut _25: *mut u8 = rt::zeroed();
    let mut _26: T1_RefSlice = rt::zeroed();
    let mut _27: usize = rt::zeroed();
    let mut _28: T25_MutSlice = rt::zeroed();
    let mut _29: *mut u8 = rt::zeroed();
    let mut _30: *mut u8 = rt::zeroed();
    let mut _31: usize = rt::zeroed();
    let mut _32: T1_RefSlice = rt::zeroed();
    let mut _33: T1_RefSlice = rt::zeroed();
    let mut _34: T80_RefStr = rt::zeroed();
    let mut _35: *mut u8 = rt::zeroed();
    let mut _36: T1_RefSlice = rt::zeroed();
    let mut _37: usize = rt::zeroed();
    let mut _38: T25_MutSlice = rt::zeroed();
    let mut _39: *mut u8 = rt::zeroed();
    let mut _40: *mut u8 = rt::zeroed();
    let mut _41: usize = rt::zeroed();
    let mut _42: T1_RefSlice = rt::zeroed();
    let mut _43: usize = rt::zeroed();
    let mut _44: T25_MutSlice = rt::zeroed();
    let mut _45: *mut u8 = rt::zeroed();
    let mut _46: *mut u8 = rt::zeroed();
    let mut _47: usize = rt::zeroed();
    let mut _48: T1_RefSlice = rt::zeroed();
    let mut _49: T1_RefSlice = rt::zeroed();
    let mut _50: T80_RefStr = rt::zeroed();
    let mut _51: *mut u8 = rt::zeroed();
    let mut _52: T1_RefSlice = rt::zeroed();
    let mut _53: usize = rt::zeroed();
    let mut _54: T25_MutSlice = rt::zeroed();
    let mut _55: *mut u8 = rt::zeroed();
    let mut _56: *mut u8 = rt::zeroed();
    let mut _57: usize = rt::zeroed();
    let mut _58: T1_RefSlice = rt::zeroed();
    let mut _59: T1_RefSlice = rt::zeroed();
    let mut _60: usize = rt::zeroed();
    let mut _61: T25_MutSlice = rt::zeroed();
    let mut _62: *mut u8 = rt::zeroed();
    let mut _63: *mut u8 = rt::zeroed();
    let mut _64: usize = rt::zeroed();
    let mut _65: T1_RefSlice = rt::zeroed();
    let mut _66: T1_RefSlice = rt::zeroed();
    let mut _67: T80_RefStr = rt::zeroed();
    let mut _68: *mut u8 = rt::zeroed();
    let mut _69: T1_RefSlice = rt::zeroed();
    let mut _70: *mut u8 = rt::zeroed();
    let mut _71: *mut u8 = rt::zeroed();
    let mut _72: bool = rt::zeroed();
    let mut _73: bool = rt::zeroed();
    let mut _74: usize = rt::zeroed();
    let mut _75: usize = rt::zeroed();
    let mut _76: T1_RefSlice = rt::zeroed();
    let mut _77: *mut u8 = rt::zeroed();
    let mut _78: T81_generated_7f443bcd057b90f4 = rt::zeroed();
    let mut _79: T46_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _80: *mut u8 = rt::zeroed();
    let mut _82: usize = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<[u8; 1024]>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        _6 = [0u8; 1024];
        _3.cast::<[u8; 1024]>().write(_6);
        _9 = _3;
        _8 = _9;
        _82 = 1024usize;
        _7 = T25_MutSlice { f0: _8, f1: _82 };
        _13 = S4_string_0.get();
        _82 = 8usize;
        _14 = T1_RefSlice { f0: _13, f1: _82 };
        _12 = T80_RefStr { f0: _14 };
        _11 = f425_as_bytes(_12);
        _82 = _11.f1;
        _80 = _11.f0;
        _10 = T1_RefSlice { f0: _80, f1: _82 };
        _4 = f423_append(_7, 0usize, _10);
        _16 = f95_len(_1);
        _15 = _16 == 0usize;
        if _15 {
            _20 = _3;
            _19 = _20;
            _82 = 1024usize;
            _18 = T25_MutSlice { f0: _19, f1: _82 };
            _21 = _4;
            _25 = S5_string_1.get();
            _82 = 2usize;
            _26 = T1_RefSlice { f0: _25, f1: _82 };
            _24 = T80_RefStr { f0: _26 };
            _23 = f425_as_bytes(_24);
            _82 = _23.f1;
            _80 = _23.f0;
            _22 = T1_RefSlice { f0: _80, f1: _82 };
            _17 = f423_append(_18, _21, _22);
            _4 = _17;
        } else {
            _30 = _3;
            _29 = _30;
            _82 = 1024usize;
            _28 = T25_MutSlice { f0: _29, f1: _82 };
            _31 = _4;
            _35 = S6_string_2.get();
            _82 = 4usize;
            _36 = T1_RefSlice { f0: _35, f1: _82 };
            _34 = T80_RefStr { f0: _36 };
            _33 = f425_as_bytes(_34);
            _82 = _33.f1;
            _80 = _33.f0;
            _32 = T1_RefSlice { f0: _80, f1: _82 };
            _27 = f423_append(_28, _31, _32);
            _4 = _27;
            _40 = _3;
            _39 = _40;
            _82 = 1024usize;
            _38 = T25_MutSlice { f0: _39, f1: _82 };
            _41 = _4;
            _82 = _1.f1;
            _80 = _1.f0;
            _42 = T1_RefSlice { f0: _80, f1: _82 };
            _37 = f423_append(_38, _41, _42);
            _4 = _37;
            _46 = _3;
            _45 = _46;
            _82 = 1024usize;
            _44 = T25_MutSlice { f0: _45, f1: _82 };
            _47 = _4;
            _51 = S7_string_3.get();
            _82 = 2usize;
            _52 = T1_RefSlice { f0: _51, f1: _82 };
            _50 = T80_RefStr { f0: _52 };
            _49 = f425_as_bytes(_50);
            _82 = _49.f1;
            _80 = _49.f0;
            _48 = T1_RefSlice { f0: _80, f1: _82 };
            _43 = f423_append(_44, _47, _48);
            _4 = _43;
        }
        _56 = _3;
        _55 = _56;
        _82 = 1024usize;
        _54 = T25_MutSlice { f0: _55, f1: _82 };
        _57 = _4;
        _59 = f425_as_bytes(_0);
        _82 = _59.f1;
        _80 = _59.f0;
        _58 = T1_RefSlice { f0: _80, f1: _82 };
        _53 = f423_append(_54, _57, _58);
        _4 = _53;
        _63 = _3;
        _62 = _63;
        _82 = 1024usize;
        _61 = T25_MutSlice { f0: _62, f1: _82 };
        _64 = _4;
        _68 = S8_string_4.get();
        _82 = 1usize;
        _69 = T1_RefSlice { f0: _68, f1: _82 };
        _67 = T80_RefStr { f0: _69 };
        _66 = f425_as_bytes(_67);
        _82 = _66.f1;
        _80 = _66.f0;
        _65 = T1_RefSlice { f0: _80, f1: _82 };
        _60 = f423_append(_61, _64, _65);
        _4 = _60;
        _71 = _3;
        _70 = _71;
        _82 = 1024usize;
        _5 = T1_RefSlice { f0: _70, f1: _82 };
        'b0: {
            'b1: {
                _72 = 0usize < _4;
                if _72 {
                } else {
                    break 'b1;
                }
                _74 = _4;
                _75 = f95_len(_5);
                _73 = _74 <= _75;
                if _73 {
                } else {
                    break 'b1;
                }
                {
                    let mut storage = core::mem::MaybeUninit::<T46_generated_5515cc7a453fbe40>::uninit();
                    _77 = (&raw mut storage).cast::<u8>();
                    _79 = f119_split_at(_5, _4);
                    _77.cast::<T46_generated_5515cc7a453fbe40>().write(_79);
                    _82 = _77.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
                    _80 = _77.cast::<*mut u8>().read();
                    _76 = T1_RefSlice { f0: _80, f1: _82 };
                    _78 = f426_report(_76);
                }
                rt::unreachable();
            }
        }
        _2 = f427_abort();
    }
    return _2;
}

/// `core::ops::impl-Drop-for-T::drops_nothing<slab::cache::TrackId>`
pub unsafe fn f373_drops_nothing() -> bool {
    let mut _0: bool = rt::zeroed();
    _0 = true;
    return _0;
}

/// `core::ops::impl-Drop-for-T::drop<slab::cache::TrackId>`
pub unsafe fn f374_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `core::ops::Drop::drops_nothing<slab::cases::Written, impl slab::cases::Written::impl-Drop>`
pub unsafe fn f375_drops_nothing() -> bool {
    let mut _0: bool = rt::zeroed();
    _0 = false;
    return _0;
}

/// `core::slice::element<slab::cases::Held>`
pub unsafe fn f376_element(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T65_Held>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _8 = _3.with_addr(_4);
    _2 = _8;
    return _2;
}

/// `core::cmp::scalars::impl-PartialEq-for-u8::eq_in_bulk`
pub unsafe fn f377_eq_in_bulk(mut _0: T1_RefSlice, mut _1: T1_RefSlice) -> T87_Result {
    let mut _2: T87_Result = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: T1_RefSlice = rt::zeroed();
    let mut _5: T1_RefSlice = rt::zeroed();
    let mut _6: T87_Result = rt::zeroed();
    let mut _7: T1_RefSlice = rt::zeroed();
    let mut _8: T1_RefSlice = rt::zeroed();
    let mut _9: bool = rt::zeroed();
    let mut _10: T1_RefSlice = rt::zeroed();
    let mut _11: T1_RefSlice = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _14: usize = rt::zeroed();
    _14 = _0.f1;
    _12 = _0.f0;
    _4 = T1_RefSlice { f0: _12, f1: _14 };
    _14 = _1.f1;
    _12 = _1.f0;
    _5 = T1_RefSlice { f0: _12, f1: _14 };
    _3 = f428_are_long(_4, _5);
    if _3 {
        _14 = _0.f1;
        _12 = _0.f0;
        _7 = T1_RefSlice { f0: _12, f1: _14 };
        _14 = _1.f1;
        _12 = _1.f0;
        _8 = T1_RefSlice { f0: _12, f1: _14 };
        _6 = f429_eq_by_blocks(_7, _8);
        return _6;
    }
    _14 = _0.f1;
    _12 = _0.f0;
    _10 = T1_RefSlice { f0: _12, f1: _14 };
    _14 = _1.f1;
    _12 = _1.f0;
    _11 = T1_RefSlice { f0: _12, f1: _14 };
    _9 = f430_are_equal(_10, _11);
    _2 = T87_Result::v0(_9);
    return _2;
}

/// `core::cmp::scalars::impl-PartialEq-for-u8::eq`
pub unsafe fn f378_eq(mut _0: *mut u8, mut _1: *mut u8) -> bool {
    let mut _2: bool = rt::zeroed();
    let mut _3: u8 = rt::zeroed();
    let mut _4: u8 = rt::zeroed();
    _3 = _0.read();
    _4 = _1.read();
    _2 = _3 == _4;
    return _2;
}

/// `core::ops::Drop::drops_nothing<slab::cases::Held, impl slab::cases::Held::impl-Drop>`
pub unsafe fn f379_drops_nothing() -> bool {
    let mut _0: bool = rt::zeroed();
    _0 = false;
    return _0;
}

/// `slab::cases::Held::impl-Drop::drop`
pub unsafe fn f380_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    _1 = _0.wrapping_add(rt::pick(12, 16));
    _5 = f129_drop(_1);
    return ();
}

/// `alloc::vec::impl-Vec-T-A-2::truncate<slab::arena::Group, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl slab::arena::Group::impl-Drop>`
pub unsafe fn f381_truncate(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: bool = rt::zeroed();
    let mut _9: bool = rt::zeroed();
    let mut _10: bool = rt::zeroed();
    let mut _11: bool = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    _7 = _0;
    _2 = _7;
    _3 = f431_drops_nothing();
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
    _5 = _2.cast::<*mut u8>().read();
    _6 = _1;
    'b0: {
        'l1: loop {
            _11 = _6 != _4;
            if _11 {
                _12 = f327_slot(_5, _6);
                _14 = _12;
                _13 = f200_drop(_14);
                _6 = rt::Int::add(_6, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `alloc::vec::buffer::deallocate_in<slab::arena::Group, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f382_deallocate_in(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
    let mut _3: usize = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: () = rt::zeroed();
    _4 = _2 == 0usize;
    if _4 {
        return ();
    }
    _5 = size_of::<T70_Group>();
    _3 = rt::Int::mul(_2, _5);
    _6 = _1;
    _7 = align_of::<T70_Group>();
    _8 = f359_deallocate(_0, _6, _3, _7);
    return ();
}

/// `core::ops::Drop::drops_nothing<slab::cache::Track, impl slab::cache::Track::impl-Drop>`
pub unsafe fn f383_drops_nothing() -> bool {
    let mut _0: bool = rt::zeroed();
    _0 = false;
    return _0;
}

/// `core::ops::Drop::drops_nothing<slab::store::Slab, impl slab::store::Slab::impl-Drop>`
pub unsafe fn f384_drops_nothing() -> bool {
    let mut _0: bool = rt::zeroed();
    _0 = false;
    return _0;
}

/// `alloc::vec::slot<slab::store::Slab>`
pub unsafe fn f385_slot(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T47_Slab>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _2 = _3.with_addr(_4);
    return _2;
}

/// `slab::store::Slab::impl-Drop::drop`
pub unsafe fn f386_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    _1 = _0;
    _5 = f129_drop(_1);
    return ();
}

/// `core::slice::impl-RefSlice-a-T-3::len<u32>`
pub unsafe fn f387_len(mut _0: T38_RefSlice) -> usize {
    let mut _1: usize = rt::zeroed();
    _1 = _0.f1;
    return _1;
}

/// `core::mem::drop<u32, impl core::ops::impl-Drop-for-T<u32>>`
pub unsafe fn f388_drop(mut _0: u32) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _6: () = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<u32>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<u32>().write(_0);
        _2 = _1;
        _6 = f190_drop(_2);
        return ();
    }
    rt::unreachable()
}

/// `core::option::Option::impl-Drop::drop<u32, impl core::ops::impl-Drop-for-T<u32>>`
pub unsafe fn f389_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _4: u32 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    _4 = <T14_Option as rt::Enum>::variant(_0);
    match _4 as u32 {
        0 => {
            return ();
        }
        1 => {
            _1 = _0.wrapping_add(4);
            _5 = f190_drop(_1);
            return ();
        }
        _ => {
            rt::unreachable();
        }
    }
    rt::unreachable()
}

/// `alloc::vec::buffer::grow_to<slab::store::SliceRef, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f390_grow_to(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> *mut u8 {
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: T11_Global = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: T11_Global = rt::zeroed();
    _5 = size_of::<T23_SliceRef>();
    _6 = align_of::<T23_SliceRef>();
    {
        let mut storage = core::mem::MaybeUninit::<T11_Global>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        _9 = _0;
        _10 = _9.cast::<T11_Global>().read();
        _7.cast::<T11_Global>().write(_10);
        _11 = _7;
        _12 = _1;
        _8 = f339_resize_or_abort(_11, _12, _2, _3, _5, _6);
        _14 = _7.cast::<T11_Global>().read();
        _0.cast::<T11_Global>().write(_14);
        _13 = ();
        _4 = _8;
    }
    return _4;
}

/// `alloc::vec::slot<slab::store::SliceRef>`
pub unsafe fn f391_slot(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T23_SliceRef>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _2 = _3.with_addr(_4);
    return _2;
}

/// `core::num::overflow::impl-Overflow-for-u128::overflow`
pub unsafe fn f392_overflow(mut _0: u128) -> T36_TryFromIntError {
    let mut _1: T36_TryFromIntError = rt::zeroed();
    let mut _2: T37_IntErrorKind = rt::zeroed();
    _2 = T37_IntErrorKind::v2();
    _1 = T36_TryFromIntError { f0: _2 };
    return _1;
}

/// `core::ops::impl-Drop-for-T::drop<u64>`
pub unsafe fn f393_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `core::result::Result::impl-Drop::drop<u64, core::num::TryFromIntError, impl core::ops::impl-Drop-for-T<u64>, impl core::ops::impl-Drop-for-T<core::num::TryFromIntError>>`
pub unsafe fn f394_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _4: u32 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    _4 = <T82_Result as rt::Enum>::variant(_0);
    match _4 as u32 {
        0 => {
            _1 = _0.wrapping_add(8);
            _5 = f393_drop(_1);
            return ();
        }
        1 => {
            _1 = _0.wrapping_add(1);
            _5 = f234_drop(_1);
            return ();
        }
        _ => {
            rt::unreachable();
        }
    }
    rt::unreachable()
}

/// `core::slice::impl-RefSlice-a-T-3::len<slab::arena::Group>`
pub unsafe fn f395_len(mut _0: T76_RefSlice) -> usize {
    let mut _1: usize = rt::zeroed();
    _1 = _0.f1;
    return _1;
}

/// `core::slice::impl-MutSlice-a-T-3::index_mut<slab::arena::Group>`
pub unsafe fn f396_index_mut(mut _0: T75_MutSlice, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    _3 = _0.f0;
    _4 = f432_element(_3, _1);
    _2 = _4;
    return _2;
}

/// `core::slice::element<slab::cache::Track>`
pub unsafe fn f397_element(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T39_Track>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _8 = _3.with_addr(_4);
    _2 = _8;
    return _2;
}

/// `core::num::unsigned::arithmetic::impl-usize::checked_add`
pub unsafe fn f398_checked_add(mut _0: usize, mut _1: usize) -> T88_Option {
    let mut _2: T88_Option = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    _4 = !_0;
    _3 = _1 > _4;
    if _3 {
        _2 = T88_Option::v0();
    } else {
        _5 = rt::Int::add(_0, _1);
        _2 = T88_Option::v1(_5);
    }
    return _2;
}

/// `alloc::alloc::out_of_memory`
pub unsafe fn f399_out_of_memory() -> T81_generated_7f443bcd057b90f4 {
    let mut _0: T81_generated_7f443bcd057b90f4 = rt::zeroed();
    rt::abort();
    return _0;
}

/// `core::mem::size_of<slab::arena::GroupId>`
pub unsafe fn f400_size_of() -> usize {
    let mut _0: usize = rt::zeroed();
    _0 = size_of::<T0_GroupId>();
    return _0;
}

/// `std::collections::vec_deque::capacity::next_capacity`
pub unsafe fn f401_next_capacity(mut _0: usize, mut _1: usize, mut _2: usize) -> usize {
    let mut _3: usize = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: bool = rt::zeroed();
    let mut _6: bool = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: usize = rt::zeroed();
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
    _8 = f433_saturating_add(_0, _0);
    _7 = f213_max(_1, _8);
    _3 = f213_max(_7, _4);
    return _3;
}

/// `alloc::vec::block::impl-Slots-T-2::with_capacity<slab::arena::GroupId>`
pub unsafe fn f402_with_capacity(mut _0: usize) -> T34_Slots {
    let mut _1: T34_Slots = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    _2 = f434_allocate(_0);
    _3 = size_of::<T83_Slot>();
    _4 = _2;
    _1 = T34_Slots { f0: _4, f1: _0 };
    return _1;
}

/// `std::collections::vec_deque::capacity::move_to<slab::arena::GroupId>`
pub unsafe fn f403_move_to(mut _0: T34_Slots, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> () {
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: T84_MutSlice = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _9: T84_MutSlice = rt::zeroed();
    let mut _10: T84_MutSlice = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: T84_MutSlice = rt::zeroed();
    let mut _13: T34_Slots = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    let mut _16: usize = rt::zeroed();
    let mut _18: () = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T34_Slots>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _4.cast::<T34_Slots>().write(_0);
        _7 = _4;
        _6 = f332_as_mut_slice(_7);
        _11 = _1;
        _10 = f332_as_mut_slice(_11);
        _16 = _10.f1;
        _14 = _10.f0;
        _12 = T84_MutSlice { f0: _14, f1: _16 };
        _16 = _6.f1;
        _14 = _6.f0;
        _9 = T84_MutSlice { f0: _14, f1: _16 };
        _5 = f435_move_in(_9, 0usize, 0usize, _12, _2, _3);
        _13 = _4.cast::<T34_Slots>().read();
        _14 = _1;
        _18 = f229_drop(_14);
        _14.cast::<T34_Slots>().write(_13);
        return ();
    }
    rt::unreachable()
}

/// `core::slice::from_raw_parts_mut<core::slot::Slot<slab::arena::GroupId>>`
pub unsafe fn f404_from_raw_parts_mut(mut _0: *mut u8, mut _1: usize) -> T84_MutSlice {
    let mut _2: T84_MutSlice = rt::zeroed();
    let mut _3: T84_MutSlice = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T84_MutSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    _4 = size_of::<[T83_Slot; 0]>();
    _6 = _0;
    _5 = T84_MutSlice { f0: _6, f1: _1 };
    _9 = _5.f1;
    _7 = _5.f0;
    _3 = T84_MutSlice { f0: _7, f1: _9 };
    _9 = _3.f1;
    _7 = _3.f0;
    _2 = T84_MutSlice { f0: _7, f1: _9 };
    return _2;
}

/// `alloc::vec::block::impl-Slots-T::at<slab::arena::GroupId>`
pub unsafe fn f405_at(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: T91_RefSlice = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    _4 = f436_as_slice(_0);
    _5 = _1;
    _8 = _4.f1;
    _6 = _4.f0;
    _8 = rt::Int::sub(_8, _5);
    _8 = rt::Int::sub(_8, 1usize);
    _12 = _6.cast::<T83_Slot>().wrapping_add(_5).cast::<u8>();
    _3 = _12;
    _2 = f437_get(_3);
    return _2;
}

/// `alloc::vec::buffer::resize<alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f406_resize(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize, mut _4: usize, mut _5: usize) -> T89_Result {
    let mut _6: T89_Result = rt::zeroed();
    let mut _7: bool = rt::zeroed();
    let mut _8: bool = rt::zeroed();
    let mut _9: bool = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: bool = rt::zeroed();
    let mut _13: T89_Result = rt::zeroed();
    let mut _14: T90_AllocError = rt::zeroed();
    let mut _15: bool = rt::zeroed();
    let mut _16: bool = rt::zeroed();
    let mut _17: usize = rt::zeroed();
    let mut _18: T89_Result = rt::zeroed();
    let mut _19: T90_AllocError = rt::zeroed();
    let mut _20: bool = rt::zeroed();
    let mut _21: T89_Result = rt::zeroed();
    let mut _22: usize = rt::zeroed();
    let mut _23: usize = rt::zeroed();
    let mut _24: usize = rt::zeroed();
    _8 = _3 > 32768usize;
    _9 = _4 > 32768usize;
    _7 = _8 | _9;
    if _7 {
        _11 = !0usize;
        _10 = rt::Int::shr(_11, 1i32 as u64);
        _12 = _3 > _10;
        if _12 {
            _14 = T90_AllocError {  };
            _13 = T89_Result::v1(_14);
            return _13;
        }
        _15 = _4 != 0usize;
        if _15 {
            _17 = rt::Int::div(_10, _4);
            _16 = _3 > _17;
            if _16 {
                _19 = T90_AllocError {  };
                _18 = T89_Result::v1(_19);
                return _18;
            }
        }
    }
    _20 = _2 == 0usize;
    if _20 {
        _22 = rt::Int::mul(_3, _4);
        _21 = f438_allocate(_0, _22, _5);
        return _21;
    }
    _23 = rt::Int::mul(_2, _4);
    _24 = rt::Int::mul(_3, _4);
    _6 = f439_reallocate(_0, _1, _23, _24, _5);
    return _6;
}

/// `core::ops::Drop::drops_nothing<slab::store::SliceRef, impl slab::store::SliceRef::impl-Drop>`
pub unsafe fn f407_drops_nothing() -> bool {
    let mut _0: bool = rt::zeroed();
    _0 = false;
    return _0;
}

/// `core::mem::needs_drop<slab::arena::GroupId, impl core::ops::impl-Drop-for-T<slab::arena::GroupId>>`
pub unsafe fn f408_needs_drop() -> bool {
    let mut _0: bool = rt::zeroed();
    let mut _1: bool = rt::zeroed();
    _1 = f440_drops_nothing();
    _0 = !_1;
    return _0;
}

/// `core::slice::impl-RefSlice-a-T-3::len<core::slot::Slot<slab::arena::GroupId>>`
pub unsafe fn f409_len(mut _0: T91_RefSlice) -> usize {
    let mut _1: usize = rt::zeroed();
    _1 = _0.f1;
    return _1;
}

/// `core::slot::impl-Slot-T-2::clear<slab::arena::GroupId, impl core::ops::impl-Drop-for-T<slab::arena::GroupId>>`
pub unsafe fn f410_clear(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: () = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    _1 = _0;
    _3 = _1;
    _2 = f441_drop(_3);
    return ();
}

/// `alloc::alloc::deallocate<slab::arena::GroupId>`
pub unsafe fn f411_deallocate(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: usize = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: () = rt::zeroed();
    _3 = size_of::<T0_GroupId>();
    _2 = rt::Int::mul(_1, _3);
    _4 = _0;
    _5 = align_of::<T0_GroupId>();
    _6 = f442_deallocate_bytes(_4, _2, _5);
    return ();
}

/// `alloc::vec::zeroed::impl-Vec-T::zeroed<u8, impl alloc::vec::zeroed::impl-Zeroable-for-u8>`
pub unsafe fn f412_zeroed(mut _0: usize) -> T48_Vec {
    let mut _1: T48_Vec = rt::zeroed();
    _1 = f443_zeroed_vec(_0);
    return _1;
}

/// `slab::store::impl-Slab::new`
pub unsafe fn f413_new(mut _0: u32) -> T47_Slab {
    let mut _1: T47_Slab = rt::zeroed();
    let mut _2: T48_Vec = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    _3 = _0 as usize;
    _2 = f412_zeroed(_3);
    _1 = T47_Slab { f0: _2, f1: 0usize, f2: 0u32 };
    return _1;
}

/// `alloc::vec::impl-Vec-T-A::push<slab::store::Slab, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f414_push(mut _0: *mut u8, mut _1: T47_Slab) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: bool = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _14: () = rt::zeroed();
    let mut _15: usize = rt::zeroed();
    _3 = _0;
    _2 = _3;
    _4 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _6 = _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
    _5 = _4 == _6;
    if _5 {
        _8 = size_of::<T47_Slab>();
        _7 = f219_doubled(_4, _8);
        _10 = _0.wrapping_add(rt::pick(12, 24));
        _11 = _2.cast::<*mut u8>().read();
        _9 = f444_grow_to(_10, _11, _4, _7);
        _2.cast::<*mut u8>().write(_9);
        _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().write(_7);
    }
    _13 = _2.cast::<*mut u8>().read();
    _12 = f385_slot(_13, _4);
    _12.cast::<T47_Slab>().write(_1);
    _14 = ();
    _15 = rt::Int::add(_4, 1usize);
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_15);
    return ();
}

/// `core::slice::element<slab::store::Slab>`
pub unsafe fn f415_element(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T47_Slab>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _8 = _3.with_addr(_4);
    _2 = _8;
    return _2;
}

/// `alloc::alloc::LEDGER`
pub static S3_LEDGER: rt::Static<T95_Ledger> = rt::Static::new(unsafe { T95_Ledger { f0: 0u8 } });

/// `alloc::alloc::give_back`
pub unsafe fn f416_give_back(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> () {
    let mut _3: bool = rt::zeroed();
    let mut _4: () = rt::zeroed();
    _3 = _1 == 0usize;
    if _3 {
        return ();
    }
    _4 = f445_extern_deallocate(_0, _1, _2);
    return ();
}

/// `core::slice::views::empty_mut<u8>`
pub unsafe fn f417_empty_mut() -> T25_MutSlice {
    let mut _0: T25_MutSlice = rt::zeroed();
    let mut _1: T25_MutSlice = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T25_MutSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    _3 = core::ptr::without_provenance_mut::<u8>(0usize);
    _4 = align_of::<[u8; 0]>();
    _2 = _3.with_addr(_4);
    _6 = _2;
    _5 = T25_MutSlice { f0: _6, f1: 0usize };
    _9 = _5.f1;
    _7 = _5.f0;
    _1 = T25_MutSlice { f0: _7, f1: _9 };
    _9 = _1.f1;
    _7 = _1.f0;
    _0 = T25_MutSlice { f0: _7, f1: _9 };
    return _0;
}

/// `core::clone::copy_in_bulk<u8>`
pub unsafe fn f418_copy_in_bulk(mut _0: T85_MutSlice, mut _1: T1_RefSlice) -> bool {
    let mut _2: bool = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T96_RefSlice = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: bool = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _10: T85_MutSlice = rt::zeroed();
    let mut _11: T1_RefSlice = rt::zeroed();
    let mut _12: () = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _15: usize = rt::zeroed();
    _15 = _0.f1;
    _13 = _0.f0;
    _5 = T96_RefSlice { f0: _13, f1: _15 };
    _4 = f446_len(_5);
    _6 = f95_len(_1);
    _3 = _4 != _6;
    if _3 {
        return false;
    }
    _8 = f95_len(_1);
    _7 = _8 == 0usize;
    if _7 {
        return true;
    }
    _15 = _1.f1;
    _13 = _1.f0;
    _11 = T1_RefSlice { f0: _13, f1: _15 };
    _15 = _0.f1;
    _13 = _0.f0;
    _10 = T85_MutSlice { f0: _13, f1: _15 };
    _12 = f447_copy_from(_10, _11);
    _2 = true;
    return _2;
}

/// `alloc::vec::editing::impl-Vec-T-A::extend_from_slice::closure-1::FnOnce::call_once<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::clone::impl-Clone-for-T<u8>>`
pub unsafe fn f419_call_once(mut _0: T79_closure_1, mut _1: T93_generated_f8fa5e1c5000811a) -> T48_Vec {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: T48_Vec = rt::zeroed();
    let mut _4: T48_Vec = rt::zeroed();
    let mut _5: T48_Vec = rt::zeroed();
    let mut _6: T1_RefSlice = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T79_closure_1>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<T79_closure_1>().write(_0);
        _3 = _1.f0;
        _5 = _3;
        _9 = _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
        _7 = _2.cast::<*mut u8>().read();
        _6 = T1_RefSlice { f0: _7, f1: _9 };
        _4 = f448_with_clones(_5, _6);
        return _4;
    }
    rt::unreachable()
}

/// `alloc::vec::buffer::make_room<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f420_make_room(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
    let mut _3: usize = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: bool = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    _3 = _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _4 = _0.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
    _6 = rt::Int::sub(_4, _3);
    _5 = _6 < _2;
    if _5 {
        _8 = size_of::<u8>();
        _7 = f449_larger_capacity(_3, _4, _2, _8);
        _10 = _0.cast::<*mut u8>().read();
        _9 = f450_grow_to(_1, _10, _4, _7);
        _0.cast::<*mut u8>().write(_9);
        _0.wrapping_add(rt::pick(4, 8)).cast::<usize>().write(_7);
    }
    return ();
}

/// `alloc::vec::clone_at<u8, impl core::clone::impl-Clone-for-T<u8>>`
pub unsafe fn f421_clone_at(mut _0: T1_RefSlice, mut _1: usize) -> u8 {
    let mut _2: u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    _4 = _1;
    _7 = _0.f1;
    _5 = _0.f0;
    _7 = rt::Int::sub(_7, _4);
    _7 = rt::Int::sub(_7, 1usize);
    _11 = _5.wrapping_add(_4);
    _3 = _11;
    _2 = f451_clone(_3);
    return _2;
}

/// `core::panicking::bytes_of`
pub unsafe fn f422_bytes_of(mut _0: *mut u8) -> [u8; 256] {
    let mut _1: [u8; 256] = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T97_generated_2ddfb47c19085556 = rt::zeroed();
    let mut _6: [u8; 256] = rt::zeroed();
    let mut _7: [u8; 256] = rt::zeroed();
    let mut _8: bool = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: T25_MutSlice = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: usize = rt::zeroed();
    let mut _14: T1_RefSlice = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _16: *mut u8 = rt::zeroed();
    let mut _17: *mut u8 = rt::zeroed();
    let mut _18: usize = rt::zeroed();
    let mut _19: u64 = rt::zeroed();
    let mut _20: [u8; 8] = rt::zeroed();
    let mut _23: usize = rt::zeroed();
    let mut _27: *mut u8 = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<[u8; 256]>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _6 = [0u8; 256];
        _5 = T97_generated_2ddfb47c19085556 { f0: _6, f1: 0usize, f2: 0usize };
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
                        _10 = T25_MutSlice { f0: _11, f1: _23 };
                        _13 = _3;
                        _18 = _4;
                        _27 = _0.cast::<u64>().wrapping_add(_18).cast::<u8>();
                        _19 = _27.cast::<u64>().read();
                        _20 = f452_to_le_bytes(_19);
                        _17.cast::<[u8; 8]>().write(_20);
                        _16 = _17;
                        _15 = _16;
                        _23 = 8usize;
                        _14 = T1_RefSlice { f0: _15, f1: _23 };
                        _9 = f423_append(_10, _13, _14);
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

/// `core::panicking::append`
pub unsafe fn f423_append(mut _0: T25_MutSlice, mut _1: usize, mut _2: T1_RefSlice) -> usize {
    let mut _3: usize = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: bool = rt::zeroed();
    let mut _6: bool = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    let mut _11: T1_RefSlice = rt::zeroed();
    let mut _12: u8 = rt::zeroed();
    let mut _13: usize = rt::zeroed();
    let mut _14: usize = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _17: usize = rt::zeroed();
    let mut _21: *mut u8 = rt::zeroed();
    _4 = 0usize;
    'b0: {
        'l1: loop {
            'b2: {
                'b3: {
                    _7 = _4;
                    _8 = f95_len(_2);
                    _5 = _7 < _8;
                    if _5 {
                    } else {
                        break 'b3;
                    }
                    _9 = _1;
                    _17 = _0.f1;
                    _15 = _0.f0;
                    _11 = T1_RefSlice { f0: _15, f1: _17 };
                    _10 = f95_len(_11);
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
pub unsafe fn f424_append_number(mut _0: T25_MutSlice, mut _1: usize, mut _2: u64) -> usize {
    let mut _3: usize = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: T1_RefSlice = rt::zeroed();
    let mut _7: T98_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _8: [u8; 11] = rt::zeroed();
    let mut _9: [u8; 11] = rt::zeroed();
    let mut _10: bool = rt::zeroed();
    let mut _11: bool = rt::zeroed();
    let mut _12: bool = rt::zeroed();
    let mut _13: u8 = rt::zeroed();
    let mut _14: u8 = rt::zeroed();
    let mut _15: u64 = rt::zeroed();
    let mut _16: usize = rt::zeroed();
    let mut _17: *mut u8 = rt::zeroed();
    let mut _18: *mut u8 = rt::zeroed();
    let mut _20: T25_MutSlice = rt::zeroed();
    let mut _21: T1_RefSlice = rt::zeroed();
    let mut _22: *mut u8 = rt::zeroed();
    let mut _23: T1_RefSlice = rt::zeroed();
    let mut _24: usize = rt::zeroed();
    let mut _25: T46_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _26: *mut u8 = rt::zeroed();
    let mut _28: usize = rt::zeroed();
    let mut _32: *mut u8 = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<[u8; 11]>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _8 = [58u8; 11];
        _7 = T98_generated_5515cc7a453fbe40 { f0: _8, f1: 11usize };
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
        _6 = T1_RefSlice { f0: _17, f1: _28 };
        {
            let mut storage = core::mem::MaybeUninit::<T46_generated_5515cc7a453fbe40>::uninit();
            _22 = (&raw mut storage).cast::<u8>();
            _23 = _6;
            _24 = rt::Int::sub(_5, 1usize);
            _25 = f119_split_at(_23, _24);
            _22.cast::<T46_generated_5515cc7a453fbe40>().write(_25);
            _28 = _22.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
            _26 = _22.wrapping_add(rt::pick(8, 16)).cast::<*mut u8>().read();
            _21 = T1_RefSlice { f0: _26, f1: _28 };
            _28 = _0.f1;
            _26 = _0.f0;
            _20 = T25_MutSlice { f0: _26, f1: _28 };
            _3 = f423_append(_20, _1, _21);
        }
    }
    return _3;
}

/// `core::panicking::abort_at::string-0`
pub static S4_string_0: rt::Static<[u8; 8]> = rt::Static::new(unsafe { *b"panicked" });

/// `core::str::impl-RefStr-a::as_bytes`
pub unsafe fn f425_as_bytes(mut _0: T80_RefStr) -> T1_RefSlice {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: T1_RefSlice = rt::zeroed();
    let mut _3: T1_RefSlice = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T80_RefStr>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<T80_RefStr>().write(_0);
        _6 = _1.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
        _4 = _1.cast::<*mut u8>().read();
        _3 = T1_RefSlice { f0: _4, f1: _6 };
        _6 = _3.f1;
        _4 = _3.f0;
        _2 = T1_RefSlice { f0: _4, f1: _6 };
        return _2;
    }
    rt::unreachable()
}

/// `core::panicking::abort_at::string-1`
pub static S5_string_1: rt::Static<[u8; 2]> = rt::Static::new(unsafe { *b": " });

/// `core::panicking::abort_at::string-2`
pub static S6_string_2: rt::Static<[u8; 4]> = rt::Static::new(unsafe { *b" at " });

/// `core::panicking::abort_at::string-3`
pub static S7_string_3: rt::Static<[u8; 2]> = rt::Static::new(unsafe { *b":\n" });

/// `core::panicking::abort_at::string-4`
pub static S8_string_4: rt::Static<[u8; 1]> = rt::Static::new(unsafe { *b"\n" });

/// `core::panicking::report`
pub unsafe fn f426_report(mut _0: T1_RefSlice) -> T81_generated_7f443bcd057b90f4 {
    let mut _1: T81_generated_7f443bcd057b90f4 = rt::zeroed();
    let mut _2: isize = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    _4 = _0.f0;
    _3 = _4;
    _5 = _0.f1;
    _2 = rt::write(2, _3, _5);
    rt::abort();
    return _1;
}

/// `core::process::abort`
pub unsafe fn f427_abort() -> T81_generated_7f443bcd057b90f4 {
    let mut _0: T81_generated_7f443bcd057b90f4 = rt::zeroed();
    rt::abort();
    return _0;
}

/// `core::cmp::scalars::are_long`
pub unsafe fn f428_are_long(mut _0: T1_RefSlice, mut _1: T1_RefSlice) -> bool {
    let mut _2: bool = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    'b0: {
        'b1: {
            _5 = f95_len(_0);
            _3 = 256usize <= _5;
            if _3 {
            } else {
                break 'b1;
            }
            _6 = f95_len(_1);
            _4 = 256usize <= _6;
            if _4 {
            } else {
                break 'b1;
            }
            _2 = true;
            break 'b0;
        }
        _2 = false;
    }
    return _2;
}

/// `core::cmp::scalars::eq_by_blocks<u8, impl core::cmp::scalars::impl-Runs-for-u8>`
pub unsafe fn f429_eq_by_blocks(mut _0: T1_RefSlice, mut _1: T1_RefSlice) -> T87_Result {
    let mut _2: T87_Result = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: T87_Result = rt::zeroed();
    let mut _9: bool = rt::zeroed();
    let mut _10: T1_RefSlice = rt::zeroed();
    let mut _11: T1_RefSlice = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _14: usize = rt::zeroed();
    'b0: {
        'b1: {
            'b2: {
                'b3: {
                    _5 = f95_len(_0);
                    _3 = _5 < 16usize;
                    if _3 {
                    } else {
                        break 'b3;
                    }
                    break 'b2;
                }
                _6 = f95_len(_0);
                _7 = f95_len(_1);
                _4 = _6 != _7;
                if _4 {
                } else {
                    break 'b1;
                }
            }
            _8 = T87_Result::v1(true);
            return _8;
        }
    }
    _14 = _0.f1;
    _12 = _0.f0;
    _10 = T1_RefSlice { f0: _12, f1: _14 };
    _14 = _1.f1;
    _12 = _1.f0;
    _11 = T1_RefSlice { f0: _12, f1: _14 };
    _9 = f453_are_equal(_10, _11);
    _2 = T87_Result::v0(_9);
    return _2;
}

/// `core::slice::comparing::are_equal`
pub unsafe fn f430_are_equal(mut _0: T1_RefSlice, mut _1: T1_RefSlice) -> bool {
    let mut _2: bool = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: i8 = rt::zeroed();
    let mut _7: T1_RefSlice = rt::zeroed();
    let mut _8: T1_RefSlice = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    _3 = f95_len(_0);
    _5 = f95_len(_1);
    _4 = _3 != _5;
    if _4 {
        return false;
    }
    _11 = _0.f1;
    _9 = _0.f0;
    _7 = T1_RefSlice { f0: _9, f1: _11 };
    _11 = _1.f1;
    _9 = _1.f0;
    _8 = T1_RefSlice { f0: _9, f1: _11 };
    _6 = f454_compare_starts(_7, _8, _3);
    _2 = _6 == 0i8;
    return _2;
}

/// `core::ops::Drop::drops_nothing<slab::arena::Group, impl slab::arena::Group::impl-Drop>`
pub unsafe fn f431_drops_nothing() -> bool {
    let mut _0: bool = rt::zeroed();
    _0 = false;
    return _0;
}

/// `core::slice::element<slab::arena::Group>`
pub unsafe fn f432_element(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T70_Group>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _8 = _3.with_addr(_4);
    _2 = _8;
    return _2;
}

/// `core::num::unsigned::arithmetic::impl-usize::saturating_add`
pub unsafe fn f433_saturating_add(mut _0: usize, mut _1: usize) -> usize {
    let mut _2: usize = rt::zeroed();
    _2 = _0.saturating_add(_1);
    return _2;
}

/// `alloc::alloc::allocate<slab::arena::GroupId>`
pub unsafe fn f434_allocate(mut _0: usize) -> *mut u8 {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    _3 = f455_checked_size(_0);
    _4 = align_of::<T0_GroupId>();
    _2 = f456_allocate_bytes(_3, _4);
    _1 = _2;
    return _1;
}

/// `std::collections::vec_deque::ring::move_in<slab::arena::GroupId>`
pub unsafe fn f435_move_in(mut _0: T84_MutSlice, mut _1: usize, mut _2: usize, mut _3: T84_MutSlice, mut _4: usize, mut _5: usize) -> usize {
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: T99_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: T91_RefSlice = rt::zeroed();
    let mut _13: usize = rt::zeroed();
    let mut _14: T91_RefSlice = rt::zeroed();
    let mut _15: bool = rt::zeroed();
    let mut _16: usize = rt::zeroed();
    let mut _17: usize = rt::zeroed();
    let mut _18: usize = rt::zeroed();
    let mut _19: usize = rt::zeroed();
    let mut _20: usize = rt::zeroed();
    let mut _21: usize = rt::zeroed();
    let mut _22: usize = rt::zeroed();
    let mut _23: usize = rt::zeroed();
    let mut _25: T84_MutSlice = rt::zeroed();
    let mut _26: T84_MutSlice = rt::zeroed();
    let mut _27: () = rt::zeroed();
    let mut _28: *mut u8 = rt::zeroed();
    let mut _30: usize = rt::zeroed();
    _30 = _0.f1;
    _28 = _0.f0;
    _12 = T91_RefSlice { f0: _28, f1: _30 };
    _11 = f409_len(_12);
    _30 = _3.f1;
    _28 = _3.f0;
    _14 = T91_RefSlice { f0: _28, f1: _30 };
    _13 = f409_len(_14);
    _10 = T99_generated_5515cc7a453fbe40 { f0: _11, f1: _13 };
    _7 = _10.f0;
    _8 = _10.f1;
    _9 = 0usize;
    'b0: {
        'l1: loop {
            _15 = _9 < _5;
            if _15 {
                _16 = f207_position(_8, _4, _9);
                _19 = rt::Int::add(_2, _9);
                _17 = f207_position(_7, _1, _19);
                _20 = rt::Int::sub(_5, _9);
                _22 = rt::Int::sub(_8, _16);
                _23 = rt::Int::sub(_7, _17);
                _21 = f457_least(_22, _23);
                _18 = f457_least(_20, _21);
                _30 = _3.f1;
                _28 = _3.f0;
                _26 = T84_MutSlice { f0: _28, f1: _30 };
                _30 = _0.f1;
                _28 = _0.f0;
                _25 = T84_MutSlice { f0: _28, f1: _30 };
                _27 = f458_move_piece(_25, _17, _26, _16, _18);
                _9 = rt::Int::add(_9, _18);
            } else {
                break 'b0;
            }
        }
    }
    _6 = rt::Int::add(_2, _5);
    return _6;
}

/// `alloc::vec::block::impl-Slots-T::as_slice<slab::arena::GroupId>`
pub unsafe fn f436_as_slice(mut _0: *mut u8) -> T91_RefSlice {
    let mut _1: T91_RefSlice = rt::zeroed();
    let mut _2: T91_RefSlice = rt::zeroed();
    let mut _3: T91_RefSlice = rt::zeroed();
    let mut _4: T91_RefSlice = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    _6 = _0.cast::<*mut u8>().read();
    _5 = _6;
    _7 = _0.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
    _4 = f459_from_raw_parts(_5, _7);
    _10 = _4.f1;
    _8 = _4.f0;
    _3 = T91_RefSlice { f0: _8, f1: _10 };
    _10 = _3.f1;
    _8 = _3.f0;
    _2 = T91_RefSlice { f0: _8, f1: _10 };
    _10 = _2.f1;
    _8 = _2.f0;
    _1 = T91_RefSlice { f0: _8, f1: _10 };
    return _1;
}

/// `core::slot::impl-Slot-T::get<slab::arena::GroupId>`
pub unsafe fn f437_get(mut _0: *mut u8) -> *mut u8 {
    let mut _1: *mut u8 = rt::zeroed();
    _1 = _0;
    return _1;
}

/// `alloc::alloc::impl-Allocator-for-Global::allocate`
pub unsafe fn f438_allocate(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> T89_Result {
    let mut _3: T89_Result = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    _5 = S3_LEDGER.get();
    _4 = _5;
    _3 = f460_take(_1, _2);
    return _3;
}

/// `alloc::alloc::impl-Allocator-for-Global::reallocate`
pub unsafe fn f439_reallocate(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize, mut _4: usize) -> T89_Result {
    let mut _5: T89_Result = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    _7 = S3_LEDGER.get();
    _6 = _7;
    _5 = f461_resize(_1, _2, _3, _4);
    return _5;
}

/// `core::ops::impl-Drop-for-T::drops_nothing<slab::arena::GroupId>`
pub unsafe fn f440_drops_nothing() -> bool {
    let mut _0: bool = rt::zeroed();
    _0 = true;
    return _0;
}

/// `core::ops::impl-Drop-for-T::drop<slab::arena::GroupId>`
pub unsafe fn f441_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `alloc::alloc::deallocate_bytes`
pub unsafe fn f442_deallocate_bytes(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> () {
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    _4 = S3_LEDGER.get();
    _3 = _4;
    _5 = f416_give_back(_0, _1, _2);
    return ();
}

/// `alloc::vec::zeroed::impl-Zeroable-for-u8::zeroed_vec`
pub unsafe fn f443_zeroed_vec(mut _0: usize) -> T48_Vec {
    let mut _1: T48_Vec = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    _2 = f462_allocate_zeroed(_0);
    _1 = f463_from_parts(_2, _0, _0);
    return _1;
}

/// `alloc::vec::buffer::grow_to<slab::store::Slab, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f444_grow_to(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> *mut u8 {
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: T11_Global = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: T11_Global = rt::zeroed();
    _5 = size_of::<T47_Slab>();
    _6 = align_of::<T47_Slab>();
    {
        let mut storage = core::mem::MaybeUninit::<T11_Global>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        _9 = _0;
        _10 = _9.cast::<T11_Global>().read();
        _7.cast::<T11_Global>().write(_10);
        _11 = _7;
        _12 = _1;
        _8 = f339_resize_or_abort(_11, _12, _2, _3, _5, _6);
        _14 = _7.cast::<T11_Global>().read();
        _0.cast::<T11_Global>().write(_14);
        _13 = ();
        _4 = _8;
    }
    return _4;
}

/// `global::extern-deallocate`
pub unsafe fn f445_extern_deallocate(a: *mut u8, b: usize, c: usize) {
    rt::deallocate(a, b, c)
}

/// `core::slice::impl-RefSlice-a-T-3::len<core::slot::Slot<u8>>`
pub unsafe fn f446_len(mut _0: T96_RefSlice) -> usize {
    let mut _1: usize = rt::zeroed();
    _1 = _0.f1;
    return _1;
}

/// `core::slice::slots::copy_from<u8>`
pub unsafe fn f447_copy_from(mut _0: T85_MutSlice, mut _1: T1_RefSlice) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: () = rt::zeroed();
    _5 = size_of::<[u8; 0]>();
    _2 = _0.f0;
    _3 = _0.f1;
    _4 = _1.f0;
    _6 = _2;
    _7 = _4;
    _9 = size_of::<u8>();
    _8 = rt::Int::mul(_3, _9);
    _10 = core::ptr::copy_nonoverlapping::<u8>(_7, _6, _8);
    return ();
}

/// `alloc::vec::editing::with_clones<u8, alloc::alloc::Global, impl core::clone::impl-Clone-for-T<u8>, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f448_with_clones(mut _0: T48_Vec, mut _1: T1_RefSlice) -> T48_Vec {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: T48_Vec = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: T48_Vec = rt::zeroed();
    let mut _9: T100_Vec = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: bool = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _16: T85_MutSlice = rt::zeroed();
    let mut _17: *mut u8 = rt::zeroed();
    let mut _18: T85_MutSlice = rt::zeroed();
    let mut _20: T85_MutSlice = rt::zeroed();
    let mut _21: T1_RefSlice = rt::zeroed();
    let mut _22: T102_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _23: T48_Vec = rt::zeroed();
    let mut _24: T100_Vec = rt::zeroed();
    let mut _25: T100_Vec = rt::zeroed();
    let mut _26: T48_Vec = rt::zeroed();
    let mut _28: *mut u8 = rt::zeroed();
    let mut _29: T1_RefSlice = rt::zeroed();
    let mut _30: () = rt::zeroed();
    let mut _31: *mut u8 = rt::zeroed();
    let mut _33: usize = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T48_Vec>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<T48_Vec>().write(_0);
        {
            let mut storage = core::mem::MaybeUninit::<T100_Vec>::uninit();
            _5 = (&raw mut storage).cast::<u8>();
            {
                let mut storage = core::mem::MaybeUninit::<T48_Vec>::uninit();
                _6 = (&raw mut storage).cast::<u8>();
                _7 = _2;
                _4 = f109_len(_7);
                _8 = _2.cast::<T48_Vec>().read();
                _9 = f464_into_slots(_8);
                _5.cast::<T100_Vec>().write(_9);
                _12 = f95_len(_1);
                _11 = _5;
                _13 = f465_add_slots(_11, _12);
                {
                    let mut storage = core::mem::MaybeUninit::<T102_generated_5515cc7a453fbe40>::uninit();
                    _15 = (&raw mut storage).cast::<u8>();
                    _17 = _5;
                    _16 = f466_deref_mut(_17);
                    _33 = _16.f1;
                    _31 = _16.f0;
                    _18 = T85_MutSlice { f0: _31, f1: _33 };
                    _22 = f467_split_at_mut(_18, _4);
                    _15.cast::<T102_generated_5515cc7a453fbe40>().write(_22);
                    _33 = _1.f1;
                    _31 = _1.f0;
                    _21 = T1_RefSlice { f0: _31, f1: _33 };
                    _33 = _15.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
                    _31 = _15.wrapping_add(rt::pick(8, 16)).cast::<*mut u8>().read();
                    _20 = T85_MutSlice { f0: _31, f1: _33 };
                    _14 = f468_clone_in_bulk(_20, _21);
                }
                if _14 {
                    _24 = _5.cast::<T100_Vec>().read();
                    _23 = f469_into_values(_24);
                    return _23;
                }
                _25 = _5.cast::<T100_Vec>().read();
                _26 = f470_first_values(_25, _4);
                _6.cast::<T48_Vec>().write(_26);
                _33 = _1.f1;
                _31 = _1.f0;
                _29 = T1_RefSlice { f0: _31, f1: _33 };
                _28 = _6;
                _30 = f282_append_clones(_28, _29);
                _3 = _6.cast::<T48_Vec>().read();
            }
        }
        return _3;
    }
    rt::unreachable()
}

/// `alloc::vec::buffer::larger_capacity`
pub unsafe fn f449_larger_capacity(mut _0: usize, mut _1: usize, mut _2: usize, mut _3: usize) -> usize {
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: T88_Option = rt::zeroed();
    let mut _7: T81_generated_7f443bcd057b90f4 = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    let mut _14: u32 = rt::zeroed();
    'b0: {
        'b1: {
            _6 = f398_checked_add(_0, _2);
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
        _7 = f399_out_of_memory();
        rt::unreachable();
    }
    _9 = f433_saturating_add(_1, _1);
    _8 = f213_max(_5, _9);
    _10 = f338_least_capacity(_3);
    _4 = f213_max(_8, _10);
    return _4;
}

/// `alloc::vec::buffer::grow_to<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f450_grow_to(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> *mut u8 {
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: T11_Global = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: T11_Global = rt::zeroed();
    _5 = size_of::<u8>();
    _6 = align_of::<u8>();
    {
        let mut storage = core::mem::MaybeUninit::<T11_Global>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        _9 = _0;
        _10 = _9.cast::<T11_Global>().read();
        _7.cast::<T11_Global>().write(_10);
        _11 = _7;
        _12 = _1;
        _8 = f339_resize_or_abort(_11, _12, _2, _3, _5, _6);
        _14 = _7.cast::<T11_Global>().read();
        _0.cast::<T11_Global>().write(_14);
        _13 = ();
        _4 = _8;
    }
    return _4;
}

/// `core::clone::impl-Clone-for-T::clone<u8>`
pub unsafe fn f451_clone(mut _0: *mut u8) -> u8 {
    let mut _1: u8 = rt::zeroed();
    _1 = _0.read();
    return _1;
}

/// `core::num::bits::impl-u64-3::to_le_bytes`
pub unsafe fn f452_to_le_bytes(mut _0: u64) -> [u8; 8] {
    let mut _1: [u8; 8] = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: [u8; 8] = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: u16 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<[u8; 8]>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _3 = [0u8; 8];
        _2.cast::<[u8; 8]>().write(_3);
        _6 = _2;
        _5 = f471_store_u64(_6, _0);
        _4 = _5 == 1u16;
        if _4 {
            _1 = _2.cast::<[u8; 8]>().read();
        } else {
            _1 = f472_scatter(_0);
        }
    }
    return _1;
}

/// `core::cmp::scalars::impl-Runs-for-u8::are_equal`
pub unsafe fn f453_are_equal(mut _0: T1_RefSlice, mut _1: T1_RefSlice) -> bool {
    let mut _2: bool = rt::zeroed();
    let mut _3: T1_RefSlice = rt::zeroed();
    let mut _4: T1_RefSlice = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    _7 = _0.f1;
    _5 = _0.f0;
    _3 = T1_RefSlice { f0: _5, f1: _7 };
    _7 = _1.f1;
    _5 = _1.f0;
    _4 = T1_RefSlice { f0: _5, f1: _7 };
    _2 = f473_are_equal(_3, _4);
    return _2;
}

/// `core::slice::comparing::compare_starts`
pub unsafe fn f454_compare_starts(mut _0: T1_RefSlice, mut _1: T1_RefSlice, mut _2: usize) -> i8 {
    let mut _3: i8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    _4 = _0.f0;
    _5 = _1.f0;
    _6 = _4;
    _7 = _5;
    _3 = rt::compare_bytes(_6, _7, _2);
    return _3;
}

/// `alloc::alloc::checked_size<slab::arena::GroupId>`
pub unsafe fn f455_checked_size(mut _0: usize) -> usize {
    let mut _1: usize = rt::zeroed();
    let mut _2: bool = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: T81_generated_7f443bcd057b90f4 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    _3 = f474_max_count();
    _2 = _0 > _3;
    if _2 {
        _4 = f399_out_of_memory();
        rt::unreachable();
    }
    _5 = size_of::<T0_GroupId>();
    _1 = rt::Int::mul(_0, _5);
    return _1;
}

/// `alloc::alloc::allocate_bytes`
pub unsafe fn f456_allocate_bytes(mut _0: usize, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T89_Result = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: T81_generated_7f443bcd057b90f4 = rt::zeroed();
    let mut _11: u32 = rt::zeroed();
    _4 = S3_LEDGER.get();
    _3 = _4;
    _5 = f460_take(_0, _1);
    _11 = rt::Enum::variant_of(&_5);
    match _11 as u32 {
        0 => {
            _6 = rt::field::<_, *mut u8>(&_5, 0, rt::pick(4, 8));
            _2 = _6;
        }
        1 => {
            _7 = f399_out_of_memory();
            rt::unreachable();
        }
        _ => {
            rt::unreachable();
        }
    }
    return _2;
}

/// `std::collections::vec_deque::ring::least`
pub unsafe fn f457_least(mut _0: usize, mut _1: usize) -> usize {
    let mut _2: usize = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    _3 = _0 < _1;
    if _3 {
        _2 = _0;
    } else {
        _2 = _1;
    }
    return _2;
}

/// `std::collections::vec_deque::ring::move_piece<slab::arena::GroupId>`
pub unsafe fn f458_move_piece(mut _0: T84_MutSlice, mut _1: usize, mut _2: T84_MutSlice, mut _3: usize, mut _4: usize) -> () {
    let mut _5: T84_MutSlice = rt::zeroed();
    let mut _6: T84_MutSlice = rt::zeroed();
    let mut _8: T84_MutSlice = rt::zeroed();
    let mut _9: T84_MutSlice = rt::zeroed();
    let mut _10: T84_MutSlice = rt::zeroed();
    let mut _11: T84_MutSlice = rt::zeroed();
    let mut _12: () = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _15: usize = rt::zeroed();
    _15 = _0.f1;
    _13 = _0.f0;
    _6 = T84_MutSlice { f0: _13, f1: _15 };
    _5 = f475_part(_6, _1, _4);
    _15 = _2.f1;
    _13 = _2.f0;
    _10 = T84_MutSlice { f0: _13, f1: _15 };
    _9 = f475_part(_10, _3, _4);
    _15 = _9.f1;
    _13 = _9.f0;
    _11 = T84_MutSlice { f0: _13, f1: _15 };
    _15 = _5.f1;
    _13 = _5.f0;
    _8 = T84_MutSlice { f0: _13, f1: _15 };
    _12 = f476_move_from(_8, _11);
    return ();
}

/// `core::slice::from_raw_parts<core::slot::Slot<slab::arena::GroupId>>`
pub unsafe fn f459_from_raw_parts(mut _0: *mut u8, mut _1: usize) -> T91_RefSlice {
    let mut _2: T91_RefSlice = rt::zeroed();
    let mut _3: T91_RefSlice = rt::zeroed();
    let mut _4: T91_RefSlice = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    _5 = _0;
    _4 = T91_RefSlice { f0: _5, f1: _1 };
    _8 = _4.f1;
    _6 = _4.f0;
    _3 = T91_RefSlice { f0: _6, f1: _8 };
    _8 = _3.f1;
    _6 = _3.f0;
    _2 = T91_RefSlice { f0: _6, f1: _8 };
    return _2;
}

/// `alloc::alloc::take`
pub unsafe fn f460_take(mut _0: usize, mut _1: usize) -> T89_Result {
    let mut _2: T89_Result = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: T89_Result = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    _3 = _0 == 0usize;
    if _3 {
        _6 = core::ptr::without_provenance_mut::<u8>(0usize);
        _5 = _6.with_addr(_1);
        _4 = T89_Result::v0(_5);
        return _4;
    }
    _2 = f477_extern_allocate(_0, _1);
    return _2;
}

/// `alloc::alloc::resize`
pub unsafe fn f461_resize(mut _0: *mut u8, mut _1: usize, mut _2: usize, mut _3: usize) -> T89_Result {
    let mut _4: T89_Result = rt::zeroed();
    let mut _5: bool = rt::zeroed();
    let mut _6: T89_Result = rt::zeroed();
    _5 = _1 == 0usize;
    if _5 {
        _6 = f460_take(_2, _3);
        return _6;
    }
    _4 = f478_extern_reallocate(_0, _1, _2, _3);
    return _4;
}

/// `alloc::alloc::allocate_zeroed<u8>`
pub unsafe fn f462_allocate_zeroed(mut _0: usize) -> *mut u8 {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    _3 = f479_checked_size(_0);
    _4 = align_of::<u8>();
    _2 = f480_allocate_zeros(_3, _4);
    _1 = _2;
    return _1;
}

/// `alloc::vec::impl-Vec-T::from_parts<u8>`
pub unsafe fn f463_from_parts(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> T48_Vec {
    let mut _3: T48_Vec = rt::zeroed();
    let mut _4: T49_Header = rt::zeroed();
    let mut _5: T11_Global = rt::zeroed();
    _4 = T49_Header { f0: _0, f1: _2, f2: _1 };
    _5 = T11_Global {  };
    _3 = T48_Vec { f0: _4, f1: _5 };
    return _3;
}

/// `alloc::vec::slots::impl-Vec-T-A::into_slots<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f464_into_slots(mut _0: T48_Vec) -> T100_Vec {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: T100_Vec = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: T11_Global = rt::zeroed();
    let mut _7: T49_Header = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: () = rt::zeroed();
    let mut _11: T48_Vec = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    let mut _13: T101_Header = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T48_Vec>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<T48_Vec>().write(_0);
        _8 = _1;
        _7 = _8.cast::<T49_Header>().read();
        _3 = _7.f0;
        _4 = _7.f1;
        _5 = _7.f2;
        _9 = _1.wrapping_add(rt::pick(12, 24));
        _6 = _9.cast::<T11_Global>().read();
        _11 = _1.cast::<T48_Vec>().read();
        _10 = ();
        _12 = size_of::<T92_Slot>();
        _14 = _3;
        _13 = T101_Header { f0: _14, f1: _4, f2: _5 };
        _2 = T100_Vec { f0: _13, f1: _6 };
        return _2;
    }
    rt::unreachable()
}

/// `alloc::vec::slots::impl-Vec-Slot-T-A::add_slots<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f465_add_slots(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    _3 = _0;
    _2 = _3;
    _4 = _0.wrapping_add(rt::pick(12, 24));
    _5 = f481_make_room(_2, _4, _1);
    _6 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _7 = rt::Int::add(_6, _1);
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_7);
    return ();
}

/// `alloc::vec::impl-DerefSliceMut-for-Vec-T-A::deref_mut<core::slot::Slot<u8>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f466_deref_mut(mut _0: *mut u8) -> T85_MutSlice {
    let mut _1: T85_MutSlice = rt::zeroed();
    let mut _2: T85_MutSlice = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T85_MutSlice = rt::zeroed();
    let mut _6: T85_MutSlice = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    _4 = _0;
    _3 = _4;
    _8 = _3.cast::<*mut u8>().read();
    _7 = _8;
    _9 = _3.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _6 = f482_from_raw_parts_mut(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T85_MutSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T85_MutSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T85_MutSlice { f0: _10, f1: _12 };
    return _1;
}

/// `core::slice::impl-MutSlice-a-T::split_at_mut<core::slot::Slot<u8>>`
pub unsafe fn f467_split_at_mut(mut _0: T85_MutSlice, mut _1: usize) -> T102_generated_5515cc7a453fbe40 {
    let mut _2: T102_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: T85_MutSlice = rt::zeroed();
    let mut _7: T85_MutSlice = rt::zeroed();
    let mut _8: T85_MutSlice = rt::zeroed();
    let mut _9: T85_MutSlice = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _14: usize = rt::zeroed();
    _3 = _0.f0;
    _4 = _0.f1;
    _5 = f483_element(_3, _1);
    _7 = T85_MutSlice { f0: _3, f1: _1 };
    _14 = _7.f1;
    _12 = _7.f0;
    _6 = T85_MutSlice { f0: _12, f1: _14 };
    _10 = _5;
    _11 = rt::Int::sub(_4, _1);
    _9 = T85_MutSlice { f0: _10, f1: _11 };
    _14 = _9.f1;
    _12 = _9.f0;
    _8 = T85_MutSlice { f0: _12, f1: _14 };
    _2 = T102_generated_5515cc7a453fbe40 { f0: _6, f1: _8 };
    return _2;
}

/// `core::slice::slots::clone_in_bulk<u8, impl core::clone::impl-Clone-for-T<u8>>`
pub unsafe fn f468_clone_in_bulk(mut _0: T85_MutSlice, mut _1: T1_RefSlice) -> bool {
    let mut _2: bool = rt::zeroed();
    let mut _4: T85_MutSlice = rt::zeroed();
    let mut _5: T1_RefSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    _8 = _1.f1;
    _6 = _1.f0;
    _5 = T1_RefSlice { f0: _6, f1: _8 };
    _8 = _0.f1;
    _6 = _0.f0;
    _4 = T85_MutSlice { f0: _6, f1: _8 };
    _2 = f366_clone_in_bulk(_4, _5);
    return _2;
}

/// `alloc::vec::slots::impl-Vec-Slot-T-A::into_values<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f469_into_values(mut _0: T100_Vec) -> T48_Vec {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: T48_Vec = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: T11_Global = rt::zeroed();
    let mut _7: T101_Header = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: () = rt::zeroed();
    let mut _11: T100_Vec = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    let mut _13: T49_Header = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T100_Vec>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<T100_Vec>().write(_0);
        _8 = _1;
        _7 = _8.cast::<T101_Header>().read();
        _3 = _7.f0;
        _4 = _7.f1;
        _5 = _7.f2;
        _9 = _1.wrapping_add(rt::pick(12, 24));
        _6 = _9.cast::<T11_Global>().read();
        _11 = _1.cast::<T100_Vec>().read();
        _10 = ();
        _12 = size_of::<T92_Slot>();
        _14 = _3;
        _13 = T49_Header { f0: _14, f1: _4, f2: _5 };
        _2 = T48_Vec { f0: _13, f1: _6 };
        return _2;
    }
    rt::unreachable()
}

/// `alloc::vec::gap::first_values<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f470_first_values(mut _0: T100_Vec, mut _1: usize) -> T48_Vec {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: T48_Vec = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    let mut _6: T100_Vec = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T100_Vec>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<T100_Vec>().write(_0);
        _4 = _2;
        _5 = f484_set_slot_count(_4, _1);
        _6 = _2.cast::<T100_Vec>().read();
        _3 = f469_into_values(_6);
        return _3;
    }
    rt::unreachable()
}

/// `core::slice::loading::store_u64`
pub unsafe fn f471_store_u64(mut _0: *mut u8, mut _1: u64) -> u16 {
    let mut _2: u16 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: () = rt::zeroed();
    let mut _5: [u8; 2] = rt::zeroed();
    _3 = _0;
    _3.cast::<u64>().write_unaligned(_1);
    _4 = ();
    _5 = [1u8, 0u8];
    _2 = rt::transmute::<[u8; 2], u16>(_5);
    return _2;
}

/// `core::num::bits::impl-u64::scatter`
pub unsafe fn f472_scatter(mut _0: u64) -> [u8; 8] {
    let mut _1: [u8; 8] = rt::zeroed();
    let mut _2: u8 = rt::zeroed();
    let mut _3: u8 = rt::zeroed();
    let mut _4: u64 = rt::zeroed();
    let mut _5: u8 = rt::zeroed();
    let mut _6: u64 = rt::zeroed();
    let mut _7: u8 = rt::zeroed();
    let mut _8: u64 = rt::zeroed();
    let mut _9: u8 = rt::zeroed();
    let mut _10: u64 = rt::zeroed();
    let mut _11: u8 = rt::zeroed();
    let mut _12: u64 = rt::zeroed();
    let mut _13: u8 = rt::zeroed();
    let mut _14: u64 = rt::zeroed();
    let mut _15: u8 = rt::zeroed();
    let mut _16: u64 = rt::zeroed();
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

/// `core::cmp::blocks::are_equal<u8, impl core::cmp::scalars::impl-Scalar-for-u8>`
pub unsafe fn f473_are_equal(mut _0: T1_RefSlice, mut _1: T1_RefSlice) -> bool {
    let mut _2: bool = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: T103_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _7: bool = rt::zeroed();
    let mut _8: T1_RefSlice = rt::zeroed();
    let mut _9: T1_RefSlice = rt::zeroed();
    let mut _10: T1_RefSlice = rt::zeroed();
    let mut _11: T1_RefSlice = rt::zeroed();
    let mut _12: bool = rt::zeroed();
    let mut _13: bool = rt::zeroed();
    let mut _14: bool = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _16: usize = rt::zeroed();
    let mut _17: *mut u8 = rt::zeroed();
    let mut _18: usize = rt::zeroed();
    let mut _19: *mut u8 = rt::zeroed();
    let mut _21: usize = rt::zeroed();
    let mut _25: *mut u8 = rt::zeroed();
    _21 = _0.f1;
    _19 = _0.f0;
    _8 = T1_RefSlice { f0: _19, f1: _21 };
    _21 = _1.f1;
    _19 = _1.f0;
    _9 = T1_RefSlice { f0: _19, f1: _21 };
    _7 = f485_start_alike(_8, _9);
    if _7 {
        _21 = _0.f1;
        _19 = _0.f0;
        _10 = T1_RefSlice { f0: _19, f1: _21 };
        _21 = _1.f1;
        _19 = _1.f0;
        _11 = T1_RefSlice { f0: _19, f1: _21 };
        _6 = f486_pass_equal(_10, _11, false);
    } else {
        _6 = T103_generated_5515cc7a453fbe40 { f0: 0usize, f1: false };
    }
    _3 = _6.f0;
    _4 = _6.f1;
    if _4 {
        return false;
    }
    _5 = f95_len(_0);
    'b0: {
        'l1: loop {
            _12 = _3 < _5;
            if _12 {
                _16 = _3;
                _21 = _0.f1;
                _19 = _0.f0;
                _21 = rt::Int::sub(_21, _16);
                _21 = rt::Int::sub(_21, 1usize);
                _25 = _19.wrapping_add(_16);
                _15 = _25;
                _18 = _3;
                _21 = _1.f1;
                _19 = _1.f0;
                _21 = rt::Int::sub(_21, _18);
                _21 = rt::Int::sub(_21, 1usize);
                _25 = _19.wrapping_add(_18);
                _17 = _25;
                _14 = f487_same(_15, _17);
                _13 = !_14;
                if _13 {
                    return false;
                }
                _3 = rt::Int::add(_3, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    _2 = true;
    return _2;
}

/// `alloc::alloc::max_count<slab::arena::GroupId>`
pub unsafe fn f474_max_count() -> usize {
    let mut _0: usize = rt::zeroed();
    let mut _1: usize = rt::zeroed();
    let mut _2: usize = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    _3 = !0usize;
    _1 = rt::Int::shr(_3, 1i32 as u64);
    _2 = size_of::<T0_GroupId>();
    _4 = _2 == 0usize;
    if _4 {
        _0 = _1;
    } else {
        _0 = rt::Int::div(_1, _2);
    }
    return _0;
}

/// `std::collections::vec_deque::ring::part<slab::arena::GroupId>`
pub unsafe fn f475_part(mut _0: T84_MutSlice, mut _1: usize, mut _2: usize) -> T84_MutSlice {
    let mut _3: T84_MutSlice = rt::zeroed();
    let mut _4: T84_MutSlice = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: T84_MutSlice = rt::zeroed();
    let mut _8: T84_MutSlice = rt::zeroed();
    let mut _9: T104_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _10: T104_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _13: usize = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T104_generated_5515cc7a453fbe40>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T104_generated_5515cc7a453fbe40>::uninit();
            _6 = (&raw mut storage).cast::<u8>();
            _13 = _0.f1;
            _11 = _0.f0;
            _7 = T84_MutSlice { f0: _11, f1: _13 };
            _9 = f488_split_at_mut(_7, _1);
            _6.cast::<T104_generated_5515cc7a453fbe40>().write(_9);
            _13 = _6.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
            _11 = _6.wrapping_add(rt::pick(8, 16)).cast::<*mut u8>().read();
            _8 = T84_MutSlice { f0: _11, f1: _13 };
            _10 = f488_split_at_mut(_8, _2);
            _5.cast::<T104_generated_5515cc7a453fbe40>().write(_10);
            _13 = _5.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
            _11 = _5.cast::<*mut u8>().read();
            _4 = T84_MutSlice { f0: _11, f1: _13 };
        }
    }
    _13 = _4.f1;
    _11 = _4.f0;
    _3 = T84_MutSlice { f0: _11, f1: _13 };
    return _3;
}

/// `core::slice::slots::move_from<slab::arena::GroupId>`
pub unsafe fn f476_move_from(mut _0: T84_MutSlice, mut _1: T84_MutSlice) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _9: () = rt::zeroed();
    _2 = _0.f0;
    _3 = _1.f0;
    _4 = _1.f1;
    _5 = _2;
    _6 = _3;
    _8 = size_of::<T83_Slot>();
    _7 = rt::Int::mul(_4, _8);
    _9 = core::ptr::copy_nonoverlapping::<u8>(_6, _5, _7);
    return ();
}

/// `global::extern-allocate`
pub unsafe fn f477_extern_allocate(a: usize, b: usize, ) -> T89_Result {
    let block = rt::allocate(a, b, false);
    if block.is_null() { T89_Result::v1(rt::zeroed()) } else { T89_Result::v0(block) }
}

/// `global::extern-reallocate`
pub unsafe fn f478_extern_reallocate(a: *mut u8, b: usize, c: usize, d: usize, ) -> T89_Result {
    let block = rt::reallocate(a, b, c, d);
    if block.is_null() { T89_Result::v1(rt::zeroed()) } else { T89_Result::v0(block) }
}

/// `alloc::alloc::checked_size<u8>`
pub unsafe fn f479_checked_size(mut _0: usize) -> usize {
    let mut _1: usize = rt::zeroed();
    let mut _2: bool = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: T81_generated_7f443bcd057b90f4 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    _3 = f489_max_count();
    _2 = _0 > _3;
    if _2 {
        _4 = f399_out_of_memory();
        rt::unreachable();
    }
    _5 = size_of::<u8>();
    _1 = rt::Int::mul(_0, _5);
    return _1;
}

/// `alloc::alloc::allocate_zeros`
pub unsafe fn f480_allocate_zeros(mut _0: usize, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T89_Result = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: T81_generated_7f443bcd057b90f4 = rt::zeroed();
    let mut _11: u32 = rt::zeroed();
    _4 = S3_LEDGER.get();
    _3 = _4;
    _5 = f490_take_zeroed(_0, _1);
    _11 = rt::Enum::variant_of(&_5);
    match _11 as u32 {
        0 => {
            _6 = rt::field::<_, *mut u8>(&_5, 0, rt::pick(4, 8));
            _2 = _6;
        }
        1 => {
            _7 = f399_out_of_memory();
            rt::unreachable();
        }
        _ => {
            rt::unreachable();
        }
    }
    return _2;
}

/// `alloc::vec::buffer::make_room<core::slot::Slot<u8>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f481_make_room(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
    let mut _3: usize = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: bool = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    _3 = _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _4 = _0.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
    _6 = rt::Int::sub(_4, _3);
    _5 = _6 < _2;
    if _5 {
        _8 = size_of::<T92_Slot>();
        _7 = f449_larger_capacity(_3, _4, _2, _8);
        _10 = _0.cast::<*mut u8>().read();
        _9 = f491_grow_to(_1, _10, _4, _7);
        _0.cast::<*mut u8>().write(_9);
        _0.wrapping_add(rt::pick(4, 8)).cast::<usize>().write(_7);
    }
    return ();
}

/// `core::slice::from_raw_parts_mut<core::slot::Slot<u8>>`
pub unsafe fn f482_from_raw_parts_mut(mut _0: *mut u8, mut _1: usize) -> T85_MutSlice {
    let mut _2: T85_MutSlice = rt::zeroed();
    let mut _3: T85_MutSlice = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T85_MutSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    _4 = size_of::<[T92_Slot; 0]>();
    _6 = _0;
    _5 = T85_MutSlice { f0: _6, f1: _1 };
    _9 = _5.f1;
    _7 = _5.f0;
    _3 = T85_MutSlice { f0: _7, f1: _9 };
    _9 = _3.f1;
    _7 = _3.f0;
    _2 = T85_MutSlice { f0: _7, f1: _9 };
    return _2;
}

/// `core::slice::element<core::slot::Slot<u8>>`
pub unsafe fn f483_element(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T92_Slot>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _8 = _3.with_addr(_4);
    _2 = _8;
    return _2;
}

/// `alloc::vec::slots::impl-Vec-Slot-T-A-2::set_slot_count<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f484_set_slot_count(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: bool = rt::zeroed();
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

/// `core::cmp::blocks::start_alike<u8, impl core::cmp::scalars::impl-Scalar-for-u8>`
pub unsafe fn f485_start_alike(mut _0: T1_RefSlice, mut _1: T1_RefSlice) -> bool {
    let mut _2: bool = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: bool = rt::zeroed();
    let mut _6: bool = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _14: usize = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _16: usize = rt::zeroed();
    let mut _17: *mut u8 = rt::zeroed();
    let mut _18: usize = rt::zeroed();
    let mut _19: *mut u8 = rt::zeroed();
    let mut _20: usize = rt::zeroed();
    let mut _21: *mut u8 = rt::zeroed();
    let mut _22: usize = rt::zeroed();
    let mut _23: *mut u8 = rt::zeroed();
    let mut _25: usize = rt::zeroed();
    let mut _29: *mut u8 = rt::zeroed();
    'b0: {
        'b1: {
            _8 = 0usize;
            _25 = _0.f1;
            _23 = _0.f0;
            _25 = rt::Int::sub(_25, _8);
            _25 = rt::Int::sub(_25, 1usize);
            _29 = _23.wrapping_add(_8);
            _7 = _29;
            _10 = 0usize;
            _25 = _1.f1;
            _23 = _1.f0;
            _25 = rt::Int::sub(_25, _10);
            _25 = rt::Int::sub(_25, 1usize);
            _29 = _23.wrapping_add(_10);
            _9 = _29;
            _3 = f487_same(_7, _9);
            if _3 {
            } else {
                break 'b1;
            }
            _12 = 1usize;
            _25 = _0.f1;
            _23 = _0.f0;
            _25 = rt::Int::sub(_25, _12);
            _25 = rt::Int::sub(_25, 1usize);
            _29 = _23.wrapping_add(_12);
            _11 = _29;
            _14 = 1usize;
            _25 = _1.f1;
            _23 = _1.f0;
            _25 = rt::Int::sub(_25, _14);
            _25 = rt::Int::sub(_25, 1usize);
            _29 = _23.wrapping_add(_14);
            _13 = _29;
            _4 = f487_same(_11, _13);
            if _4 {
            } else {
                break 'b1;
            }
            _16 = 2usize;
            _25 = _0.f1;
            _23 = _0.f0;
            _25 = rt::Int::sub(_25, _16);
            _25 = rt::Int::sub(_25, 1usize);
            _29 = _23.wrapping_add(_16);
            _15 = _29;
            _18 = 2usize;
            _25 = _1.f1;
            _23 = _1.f0;
            _25 = rt::Int::sub(_25, _18);
            _25 = rt::Int::sub(_25, 1usize);
            _29 = _23.wrapping_add(_18);
            _17 = _29;
            _5 = f487_same(_15, _17);
            if _5 {
            } else {
                break 'b1;
            }
            _20 = 3usize;
            _25 = _0.f1;
            _23 = _0.f0;
            _25 = rt::Int::sub(_25, _20);
            _25 = rt::Int::sub(_25, 1usize);
            _29 = _23.wrapping_add(_20);
            _19 = _29;
            _22 = 3usize;
            _25 = _1.f1;
            _23 = _1.f0;
            _25 = rt::Int::sub(_25, _22);
            _25 = rt::Int::sub(_25, 1usize);
            _29 = _23.wrapping_add(_22);
            _21 = _29;
            _6 = f487_same(_19, _21);
            if _6 {
            } else {
                break 'b1;
            }
            _2 = true;
            break 'b0;
        }
        _2 = false;
    }
    return _2;
}

/// `core::cmp::blocks::pass_equal<u8, impl core::cmp::scalars::impl-Scalar-for-u8>`
pub unsafe fn f486_pass_equal(mut _0: T1_RefSlice, mut _1: T1_RefSlice, mut _2: bool) -> T103_generated_5515cc7a453fbe40 {
    let mut _3: T103_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: bool = rt::zeroed();
    let mut _8: T99_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    let mut _13: T103_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _14: bool = rt::zeroed();
    let mut _15: bool = rt::zeroed();
    let mut _16: bool = rt::zeroed();
    let mut _17: usize = rt::zeroed();
    let mut _18: usize = rt::zeroed();
    let mut _19: usize = rt::zeroed();
    let mut _20: bool = rt::zeroed();
    let mut _21: bool = rt::zeroed();
    let mut _22: usize = rt::zeroed();
    let mut _23: bool = rt::zeroed();
    let mut _24: bool = rt::zeroed();
    let mut _25: T1_RefSlice = rt::zeroed();
    let mut _26: T1_RefSlice = rt::zeroed();
    let mut _27: usize = rt::zeroed();
    let mut _28: usize = rt::zeroed();
    let mut _29: bool = rt::zeroed();
    let mut _30: T103_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _31: usize = rt::zeroed();
    let mut _32: usize = rt::zeroed();
    let mut _33: bool = rt::zeroed();
    let mut _34: T1_RefSlice = rt::zeroed();
    let mut _35: T1_RefSlice = rt::zeroed();
    let mut _36: usize = rt::zeroed();
    let mut _37: T103_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _38: *mut u8 = rt::zeroed();
    let mut _40: usize = rt::zeroed();
    _10 = f95_len(_0);
    _11 = f95_len(_1);
    _9 = f135_min(_10, _11);
    _12 = f492_block_len();
    _8 = T99_generated_5515cc7a453fbe40 { f0: _9, f1: _12 };
    _4 = _8.f0;
    _5 = _8.f1;
    _15 = f493_is_word();
    _14 = !_15;
    _13 = T103_generated_5515cc7a453fbe40 { f0: 0usize, f1: _14 };
    _6 = _13.f0;
    _7 = _13.f1;
    'b0: {
        'l1: loop {
            _17 = rt::Int::div(16usize, 2usize);
            _18 = rt::Int::sub(_4, _6);
            _16 = _17 <= _18;
            if _16 {
                'b2: {
                    'b3: {
                        if _7 {
                        } else {
                            break 'b3;
                        }
                        _20 = _5 <= _6;
                        if _20 {
                        } else {
                            break 'b3;
                        }
                        _22 = rt::Int::sub(_4, _6);
                        _21 = _5 <= _22;
                        if _21 {
                        } else {
                            break 'b3;
                        }
                        _40 = _0.f1;
                        _38 = _0.f0;
                        _25 = T1_RefSlice { f0: _38, f1: _40 };
                        _40 = _1.f1;
                        _38 = _1.f0;
                        _26 = T1_RefSlice { f0: _38, f1: _40 };
                        _27 = _6;
                        _28 = rt::Int::add(_6, _5);
                        _24 = f494_any_differs(_25, _26, _27, _28);
                        _23 = !_24;
                        if _23 {
                            _6 = rt::Int::add(_6, _5);
                            continue 'l1;
                        }
                        _29 = !_2;
                        if _29 {
                            _30 = T103_generated_5515cc7a453fbe40 { f0: _6, f1: true };
                            return _30;
                        }
                        _7 = false;
                        break 'b2;
                    }
                }
                _31 = _6;
                _32 = rt::Int::sub(_4, 16usize);
                _19 = f135_min(_31, _32);
                _40 = _0.f1;
                _38 = _0.f0;
                _34 = T1_RefSlice { f0: _38, f1: _40 };
                _40 = _1.f1;
                _38 = _1.f0;
                _35 = T1_RefSlice { f0: _38, f1: _40 };
                _36 = rt::Int::add(_19, 16usize);
                _33 = f494_any_differs(_34, _35, _19, _36);
                if _33 {
                    _37 = T103_generated_5515cc7a453fbe40 { f0: _6, f1: true };
                    return _37;
                }
                _6 = rt::Int::add(_19, 16usize);
            } else {
                break 'b0;
            }
        }
    }
    _3 = T103_generated_5515cc7a453fbe40 { f0: _6, f1: false };
    return _3;
}

/// `core::cmp::scalars::impl-Scalar-for-u8::same`
pub unsafe fn f487_same(mut _0: *mut u8, mut _1: *mut u8) -> bool {
    let mut _2: bool = rt::zeroed();
    let mut _3: u8 = rt::zeroed();
    let mut _4: u8 = rt::zeroed();
    _3 = _0.read();
    _4 = _1.read();
    _2 = _3 == _4;
    return _2;
}

/// `core::slice::impl-MutSlice-a-T::split_at_mut<core::slot::Slot<slab::arena::GroupId>>`
pub unsafe fn f488_split_at_mut(mut _0: T84_MutSlice, mut _1: usize) -> T104_generated_5515cc7a453fbe40 {
    let mut _2: T104_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: T84_MutSlice = rt::zeroed();
    let mut _7: T84_MutSlice = rt::zeroed();
    let mut _8: T84_MutSlice = rt::zeroed();
    let mut _9: T84_MutSlice = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _14: usize = rt::zeroed();
    _3 = _0.f0;
    _4 = _0.f1;
    _5 = f495_element(_3, _1);
    _7 = T84_MutSlice { f0: _3, f1: _1 };
    _14 = _7.f1;
    _12 = _7.f0;
    _6 = T84_MutSlice { f0: _12, f1: _14 };
    _10 = _5;
    _11 = rt::Int::sub(_4, _1);
    _9 = T84_MutSlice { f0: _10, f1: _11 };
    _14 = _9.f1;
    _12 = _9.f0;
    _8 = T84_MutSlice { f0: _12, f1: _14 };
    _2 = T104_generated_5515cc7a453fbe40 { f0: _6, f1: _8 };
    return _2;
}

/// `alloc::alloc::max_count<u8>`
pub unsafe fn f489_max_count() -> usize {
    let mut _0: usize = rt::zeroed();
    let mut _1: usize = rt::zeroed();
    let mut _2: usize = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    _3 = !0usize;
    _1 = rt::Int::shr(_3, 1i32 as u64);
    _2 = size_of::<u8>();
    _4 = _2 == 0usize;
    if _4 {
        _0 = _1;
    } else {
        _0 = rt::Int::div(_1, _2);
    }
    return _0;
}

/// `alloc::alloc::take_zeroed`
pub unsafe fn f490_take_zeroed(mut _0: usize, mut _1: usize) -> T89_Result {
    let mut _2: T89_Result = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: T89_Result = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    _3 = _0 == 0usize;
    if _3 {
        _6 = core::ptr::without_provenance_mut::<u8>(0usize);
        _5 = _6.with_addr(_1);
        _4 = T89_Result::v0(_5);
        return _4;
    }
    _2 = f496_extern_allocate_zeroed(_0, _1);
    return _2;
}

/// `alloc::vec::buffer::grow_to<core::slot::Slot<u8>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f491_grow_to(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> *mut u8 {
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: T11_Global = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: T11_Global = rt::zeroed();
    _5 = size_of::<T92_Slot>();
    _6 = align_of::<T92_Slot>();
    {
        let mut storage = core::mem::MaybeUninit::<T11_Global>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        _9 = _0;
        _10 = _9.cast::<T11_Global>().read();
        _7.cast::<T11_Global>().write(_10);
        _11 = _7;
        _12 = _1;
        _8 = f339_resize_or_abort(_11, _12, _2, _3, _5, _6);
        _14 = _7.cast::<T11_Global>().read();
        _0.cast::<T11_Global>().write(_14);
        _13 = ();
        _4 = _8;
    }
    return _4;
}

/// `core::cmp::blocks::block_len<u8>`
pub unsafe fn f492_block_len() -> usize {
    let mut _0: usize = rt::zeroed();
    let mut _1: usize = rt::zeroed();
    let mut _2: usize = rt::zeroed();
    _1 = f497_size();
    _2 = _1;
    match _2 as u64 {
        1 => {
            _0 = 128usize;
        }
        2 => {
            _0 = 64usize;
        }
        _ => {
            _0 = 32usize;
        }
    }
    return _0;
}

/// `core::cmp::blocks::is_word<u8>`
pub unsafe fn f493_is_word() -> bool {
    let mut _0: bool = rt::zeroed();
    let mut _1: usize = rt::zeroed();
    _1 = f497_size();
    _0 = _1 == 8usize;
    return _0;
}

/// `core::cmp::blocks::any_differs<u8, impl core::cmp::scalars::impl-Scalar-for-u8>`
pub unsafe fn f494_any_differs(mut _0: T1_RefSlice, mut _1: T1_RefSlice, mut _2: usize, mut _3: usize) -> bool {
    let mut _4: bool = rt::zeroed();
    let mut _5: bool = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: T1_RefSlice = rt::zeroed();
    let mut _8: T1_RefSlice = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    let mut _11: u64 = rt::zeroed();
    let mut _12: T46_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _13: T1_RefSlice = rt::zeroed();
    let mut _14: T46_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _15: T46_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _16: T1_RefSlice = rt::zeroed();
    let mut _17: T105_generated_2ddfb47c19085556 = rt::zeroed();
    let mut _18: usize = rt::zeroed();
    let mut _19: usize = rt::zeroed();
    let mut _20: bool = rt::zeroed();
    let mut _21: bool = rt::zeroed();
    let mut _22: bool = rt::zeroed();
    let mut _23: *mut u8 = rt::zeroed();
    let mut _24: usize = rt::zeroed();
    let mut _25: *mut u8 = rt::zeroed();
    let mut _26: usize = rt::zeroed();
    let mut _27: u64 = rt::zeroed();
    let mut _28: bool = rt::zeroed();
    let mut _29: *mut u8 = rt::zeroed();
    let mut _31: usize = rt::zeroed();
    let mut _35: *mut u8 = rt::zeroed();
    _5 = f493_is_word();
    if _5 {
        _6 = 0usize;
    } else {
        _6 = _2;
    }
    _14 = f119_split_at(_0, _6);
    _13 = _14.f1;
    _15 = f119_split_at(_1, _6);
    _16 = _15.f1;
    _12 = T46_generated_5515cc7a453fbe40 { f0: _13, f1: _16 };
    _7 = _12.f0;
    _8 = _12.f1;
    _18 = rt::Int::sub(_2, _6);
    _19 = rt::Int::sub(_3, _6);
    _17 = T105_generated_2ddfb47c19085556 { f0: _18, f1: _19, f2: 0u64 };
    _9 = _17.f0;
    _10 = _17.f1;
    _11 = _17.f2;
    'b0: {
        'l1: loop {
            _20 = _9 < _10;
            if _20 {
                _24 = _9;
                _31 = _7.f1;
                _29 = _7.f0;
                _31 = rt::Int::sub(_31, _24);
                _31 = rt::Int::sub(_31, 1usize);
                _35 = _29.wrapping_add(_24);
                _23 = _35;
                _26 = _9;
                _31 = _8.f1;
                _29 = _8.f0;
                _31 = rt::Int::sub(_31, _26);
                _31 = rt::Int::sub(_31, 1usize);
                _35 = _29.wrapping_add(_26);
                _25 = _35;
                _22 = f487_same(_23, _25);
                _21 = !_22;
                _28 = !_5;
                if _28 {
                    _27 = _21 as u64;
                } else {
                    if _21 {
                        _27 = 18446744073709551615u64;
                    } else {
                        _27 = 0u64;
                    }
                }
                _11 = _11 | _27;
                _9 = rt::Int::add(_9, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    _4 = _11 != 0u64;
    return _4;
}

/// `core::slice::element<core::slot::Slot<slab::arena::GroupId>>`
pub unsafe fn f495_element(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T83_Slot>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _8 = _3.with_addr(_4);
    _2 = _8;
    return _2;
}

/// `global::extern-allocate_zeroed`
pub unsafe fn f496_extern_allocate_zeroed(a: usize, b: usize, ) -> T89_Result {
    let block = rt::allocate(a, b, true);
    if block.is_null() { T89_Result::v1(rt::zeroed()) } else { T89_Result::v0(block) }
}

/// `core::cmp::blocks::size<u8>`
pub unsafe fn f497_size() -> usize {
    let mut _0: usize = rt::zeroed();
    _0 = size_of::<u8>();
    return _0;
}

