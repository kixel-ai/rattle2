// Written by mir2rs. Don't edit it.
#![allow(clippy::all, dead_code, non_camel_case_types, non_snake_case, non_upper_case_globals, unsafe_op_in_unsafe_fn)]
#![allow(mismatched_lifetime_syntaxes, unreachable_code, unused_assignments, unused_braces, unused_comparisons, unused_imports, unused_labels, unused_mut, unused_parens, unused_unsafe, unused_variables)]
#![allow(clippy::undocumented_unsafe_blocks)]

use crate::rt;

#[cfg(not(all(target_endian = "little", any(target_pointer_width = "64", target_arch = "wasm32", target_arch = "arm"))))]
compile_error!("mir2rs translates for little-endian targets with 64 bits, and for wasm32 and arm");

const _: () = { rt::check_layout::<u64>(8, 8); rt::check_layout::<f64>(8, 8); };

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
pub struct T3_Option(rt::Blob<{ 8 }, { 3 }, false>);
const _: () = { rt::check_layout::<T3_Option>(24, 8); };

impl T3_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 8, 0, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T0_GroupId) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 1, true);
        it
    }

}

impl rt::Enum for T3_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 8, false) { 0 => 0, 1 => 1, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } }
    }
}

/// `core::option::Option<core::slice::RefSlice<u8>>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T4_Option(rt::Blob<{ rt::pick(4, 8) }, { 2 }, true>);
const _: () = { rt::check_layout::<T4_Option>(rt::pick(8, 16), rt::pick(4, 8)); };

impl T4_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put_tag(start, 0, 4, 0, true); } else { rt::put_tag(start, 0, 8, 0, true); }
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
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, _ => 1 } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, _ => 1 } }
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
pub struct T5_Option(rt::Blob<{ 4 }, { 3 }, false>);
const _: () = { rt::check_layout::<T5_Option>(12, 4); };

impl T5_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 8, 1, 2, true);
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
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 8, 1, is_aligned) { 2 => 0, _ => 1 }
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
pub struct T14_Option(rt::Blob<{ 4 }, { 2 }, false>);
const _: () = { rt::check_layout::<T14_Option>(8, 4); };

impl T14_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 4, 0, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: u32) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 4, f0); rt::put_tag(start, 0, 4, 1, true);
        it
    }

}

impl rt::Enum for T14_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 4, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() }
    }
}

/// `slab::store::Tail`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T16_Tail {
    pub f1: usize,
    pub f0: u32,
}
const _: () = { rt::check_layout::<T16_Tail>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T16_Tail, f1) == 0); assert!(core::mem::offset_of!(T16_Tail, f0) == rt::pick(4, 8)); };

/// `core::option::Option<slab::store::Tail>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T15_Option(rt::Blob<{ rt::pick(4, 8) }, { 3 }, false>);
const _: () = { rt::check_layout::<T15_Option>(rt::pick(12, 24), rt::pick(4, 8)); };

impl T15_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put_tag(start, 0, 4, 0, true); } else { rt::put_tag(start, 0, 8, 0, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T16_Tail) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put(start, 4, f0); rt::put_tag(start, 0, 4, 1, true); } else { rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 1, true); }
        it
    }

}

impl rt::Enum for T15_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } }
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
    pub f4: T15_Option,
    pub f5: u32,
    pub f6: u32,
    pub f7: u32,
}
const _: () = { rt::check_layout::<T8_StreamSlab>(rt::pick(64, 104), rt::pick(4, 8)); assert!(core::mem::offset_of!(T8_StreamSlab, f0) == 0); assert!(core::mem::offset_of!(T8_StreamSlab, f1) == rt::pick(12, 24)); assert!(core::mem::offset_of!(T8_StreamSlab, f2) == rt::pick(24, 48)); assert!(core::mem::offset_of!(T8_StreamSlab, f3) == rt::pick(32, 56)); assert!(core::mem::offset_of!(T8_StreamSlab, f4) == rt::pick(40, 64)); assert!(core::mem::offset_of!(T8_StreamSlab, f5) == rt::pick(52, 88)); assert!(core::mem::offset_of!(T8_StreamSlab, f6) == rt::pick(56, 92)); assert!(core::mem::offset_of!(T8_StreamSlab, f7) == rt::pick(60, 96)); };

/// `alloc::vec::Header<slab::arena::Group>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T19_Header {
    pub f0: *mut u8,
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T19_Header>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T19_Header, f0) == 0); assert!(core::mem::offset_of!(T19_Header, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T19_Header, f2) == rt::pick(8, 16)); };

/// `alloc::vec::Vec<slab::arena::Group, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T18_Vec {
    pub f0: T19_Header,
    pub f1: T11_Global,
}
const _: () = { rt::check_layout::<T18_Vec>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T18_Vec, f0) == 0); assert!(core::mem::offset_of!(T18_Vec, f1) == rt::pick(12, 24)); };

/// `slab::policy::Pool`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T20_Pool {
    pub a3: [rt::Aligned16<()>; 0],
    pub f3: u128,
    pub f0: u64,
    pub f1: u64,
    pub f2: u64,
    pub f4: u64,
    pub f5: u64,
}
const _: () = { rt::check_layout::<T20_Pool>(64, 16); assert!(core::mem::offset_of!(T20_Pool, f3) == 0); assert!(core::mem::offset_of!(T20_Pool, f0) == 16); assert!(core::mem::offset_of!(T20_Pool, f1) == 24); assert!(core::mem::offset_of!(T20_Pool, f2) == 32); assert!(core::mem::offset_of!(T20_Pool, f4) == 40); assert!(core::mem::offset_of!(T20_Pool, f5) == 48); };

/// `slab::arena::Arena`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T17_Arena {
    pub f0: T18_Vec,
    pub f1: T12_Vec,
    pub f2: T20_Pool,
    pub f3: u64,
}
const _: () = { rt::check_layout::<T17_Arena>(rt::pick(112, 128), 16); assert!(core::mem::offset_of!(T17_Arena, f0) == 0); assert!(core::mem::offset_of!(T17_Arena, f1) == rt::pick(12, 24)); assert!(core::mem::offset_of!(T17_Arena, f2) == rt::pick(32, 48)); assert!(core::mem::offset_of!(T17_Arena, f3) == rt::pick(96, 112)); };

/// `alloc::vec::Header<slab::cache::Track>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T22_Header {
    pub f0: *mut u8,
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T22_Header>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T22_Header, f0) == 0); assert!(core::mem::offset_of!(T22_Header, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T22_Header, f2) == rt::pick(8, 16)); };

/// `alloc::vec::Vec<slab::cache::Track, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T21_Vec {
    pub f0: T22_Header,
    pub f1: T11_Global,
}
const _: () = { rt::check_layout::<T21_Vec>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T21_Vec, f0) == 0); assert!(core::mem::offset_of!(T21_Vec, f1) == rt::pick(12, 24)); };

/// `slab::cache::Cache`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T7_Cache {
    pub f0: T8_StreamSlab,
    pub f2: T17_Arena,
    pub f3: T21_Vec,
    pub f4: T12_Vec,
    pub f5: u64,
    pub f1: u32,
    pub f6: u32,
}
const _: () = { rt::check_layout::<T7_Cache>(rt::pick(224, 304), 16); assert!(core::mem::offset_of!(T7_Cache, f0) == 0); assert!(core::mem::offset_of!(T7_Cache, f2) == rt::pick(64, 112)); assert!(core::mem::offset_of!(T7_Cache, f3) == rt::pick(176, 240)); assert!(core::mem::offset_of!(T7_Cache, f4) == rt::pick(188, 264)); assert!(core::mem::offset_of!(T7_Cache, f5) == rt::pick(200, 288)); assert!(core::mem::offset_of!(T7_Cache, f1) == rt::pick(208, 296)); assert!(core::mem::offset_of!(T7_Cache, f6) == rt::pick(212, 300)); };

/// `core::option::Option<slab::cache::TrackId>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T23_Option(rt::Blob<{ 8 }, { 3 }, false>);
const _: () = { rt::check_layout::<T23_Option>(24, 8); };

impl T23_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 8, 0, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T2_TrackId) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 1, true);
        it
    }

}

impl rt::Enum for T23_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 8, false) { 0 => 0, 1 => 1, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } }
    }
}

/// `slab::store::SliceRef`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T25_SliceRef {
    pub f0: u32,
    pub f1: u32,
    pub f2: u32,
}
const _: () = { rt::check_layout::<T25_SliceRef>(12, 4); assert!(core::mem::offset_of!(T25_SliceRef, f0) == 0); assert!(core::mem::offset_of!(T25_SliceRef, f1) == 4); assert!(core::mem::offset_of!(T25_SliceRef, f2) == 8); };

/// `core::option::Option<slab::store::SliceRef>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T24_Option(rt::Blob<{ 4 }, { 4 }, false>);
const _: () = { rt::check_layout::<T24_Option>(16, 4); };

impl T24_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 4, 0, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T25_SliceRef) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 4, f0); rt::put_tag(start, 0, 4, 1, true);
        it
    }

}

impl rt::Enum for T24_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 4, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() }
    }
}

/// `core::slice::MutSlice<u8>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T27_MutSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T27_MutSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T27_MutSlice, f0) == 0); assert!(core::mem::offset_of!(T27_MutSlice, f1) == rt::pick(4, 8)); };

/// `core::option::Option<core::slice::MutSlice<u8>>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T26_Option(rt::Blob<{ rt::pick(4, 8) }, { 2 }, true>);
const _: () = { rt::check_layout::<T26_Option>(rt::pick(8, 16), rt::pick(4, 8)); };

impl T26_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put_tag(start, 0, 4, 0, true); } else { rt::put_tag(start, 0, 8, 0, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T27_MutSlice) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T26_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, _ => 1 } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, _ => 1 } }
    }
}

/// `slab::arena::Meta`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T28_Meta {
    pub f3: u64,
    pub f4: u64,
    pub f0: u32,
    pub f2: u32,
    pub f1: bool,
}
const _: () = { rt::check_layout::<T28_Meta>(32, 8); assert!(core::mem::offset_of!(T28_Meta, f3) == 0); assert!(core::mem::offset_of!(T28_Meta, f4) == 8); assert!(core::mem::offset_of!(T28_Meta, f0) == 16); assert!(core::mem::offset_of!(T28_Meta, f2) == 20); assert!(core::mem::offset_of!(T28_Meta, f1) == 24); };

/// `core::option::Option<non_null>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T29_Option(rt::Blob<{ rt::pick(4, 8) }, { 1 }, true>);
const _: () = { rt::check_layout::<T29_Option>(rt::pick(4, 8), rt::pick(4, 8)); };

impl T29_Option {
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

impl rt::Enum for T29_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, _ => 1 } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, _ => 1 } }
    }
}

/// `core::slice::RefSlice<slab::cache::Track>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T30_RefSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T30_RefSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T30_RefSlice, f0) == 0); assert!(core::mem::offset_of!(T30_RefSlice, f1) == rt::pick(4, 8)); };

/// `core::slice::MutSlice<slab::cache::Track>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T31_MutSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T31_MutSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T31_MutSlice, f0) == 0); assert!(core::mem::offset_of!(T31_MutSlice, f1) == rt::pick(4, 8)); };

/// `core::option::Option<slab::arena::Meta>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T32_Option(rt::Blob<{ 8 }, { 4 }, false>);
const _: () = { rt::check_layout::<T32_Option>(32, 8); };

impl T32_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 24, 1, 2, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T28_Meta) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T32_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 24, 1, is_aligned) { 2 => 0, _ => 1 }
    }
}

/// `core::slice::RefSlice<slab::store::SliceRef>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T33_RefSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T33_RefSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T33_RefSlice, f0) == 0); assert!(core::mem::offset_of!(T33_RefSlice, f1) == rt::pick(4, 8)); };

/// `alloc::vec::block::Slots<slab::arena::GroupId>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T35_Slots {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T35_Slots>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T35_Slots, f0) == 0); assert!(core::mem::offset_of!(T35_Slots, f1) == rt::pick(4, 8)); };

/// `std::collections::vec_deque::VecDeque<slab::arena::GroupId>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T34_VecDeque {
    pub f0: T35_Slots,
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T34_VecDeque>(rt::pick(16, 32), rt::pick(4, 8)); assert!(core::mem::offset_of!(T34_VecDeque, f0) == 0); assert!(core::mem::offset_of!(T34_VecDeque, f1) == rt::pick(8, 16)); assert!(core::mem::offset_of!(T34_VecDeque, f2) == rt::pick(12, 24)); };

/// `core::str::parse::IntErrorKind`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T38_IntErrorKind(rt::Blob<{ 1 }, { 1 }, false>);
const _: () = { rt::check_layout::<T38_IntErrorKind>(1, 1); };

impl T38_IntErrorKind {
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

impl rt::Enum for T38_IntErrorKind {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 1, is_aligned) { 0 => 0, 1 => 1, 2 => 2, 3 => 3, 4 => 4, _ => rt::unreachable() }
    }
}

/// `core::num::TryFromIntError`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T37_TryFromIntError {
    pub f0: T38_IntErrorKind,
}
const _: () = { rt::check_layout::<T37_TryFromIntError>(1, 1); assert!(core::mem::offset_of!(T37_TryFromIntError, f0) == 0); };

/// `core::result::Result<u32, core::num::TryFromIntError>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T36_Result(rt::Blob<{ 4 }, { 2 }, false>);
const _: () = { rt::check_layout::<T36_Result>(8, 4); };

impl T36_Result {
    #[inline(always)]
    pub const unsafe fn v0(f0: u32) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 4, f0); rt::put_tag(start, 0, 1, 0, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T37_TryFromIntError) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 1, f0); rt::put_tag(start, 0, 1, 1, true);
        it
    }

}

impl rt::Enum for T36_Result {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 1, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() }
    }
}

/// `core::slice::RefSlice<u32>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T39_RefSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T39_RefSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T39_RefSlice, f0) == 0); assert!(core::mem::offset_of!(T39_RefSlice, f1) == rt::pick(4, 8)); };

/// `slab::cache::Track`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T40_Track {
    pub f0: u64,
    pub f1: bool,
    pub f2: T3_Option,
    pub f3: T34_VecDeque,
    pub f4: usize,
    pub f5: u64,
    pub f6: u64,
}
const _: () = { rt::check_layout::<T40_Track>(rt::pick(80, 96), 8); assert!(core::mem::offset_of!(T40_Track, f0) == 0); assert!(core::mem::offset_of!(T40_Track, f1) == 8); assert!(core::mem::offset_of!(T40_Track, f2) == 16); assert!(core::mem::offset_of!(T40_Track, f3) == 40); assert!(core::mem::offset_of!(T40_Track, f4) == rt::pick(56, 72)); assert!(core::mem::offset_of!(T40_Track, f5) == rt::pick(64, 80)); assert!(core::mem::offset_of!(T40_Track, f6) == rt::pick(72, 88)); };

/// `core::option::Option<u64>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T41_Option(rt::Blob<{ 8 }, { 2 }, false>);
const _: () = { rt::check_layout::<T41_Option>(16, 8); };

impl T41_Option {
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

impl rt::Enum for T41_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 8, false) { 0 => 0, 1 => 1, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } }
    }
}

/// `slab::cache::Payment`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T42_Payment {
    pub f0: u64,
    pub f1: u64,
}
const _: () = { rt::check_layout::<T42_Payment>(16, 8); assert!(core::mem::offset_of!(T42_Payment, f0) == 0); assert!(core::mem::offset_of!(T42_Payment, f1) == 8); };

/// `core::slice::RefSlice<slab::store::Slab>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T44_RefSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T44_RefSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T44_RefSlice, f0) == 0); assert!(core::mem::offset_of!(T44_RefSlice, f1) == rt::pick(4, 8)); };

/// `core::slice::iter::Iter<slab::store::Slab>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T43_Iter {
    pub f0: T44_RefSlice,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T43_Iter>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T43_Iter, f0) == 0); assert!(core::mem::offset_of!(T43_Iter, f1) == rt::pick(8, 16)); };

/// `slab::store::Lane`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T45_Lane(rt::Blob<{ 1 }, { 1 }, false>);
const _: () = { rt::check_layout::<T45_Lane>(1, 1); };

impl T45_Lane {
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

}

impl rt::Enum for T45_Lane {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 1, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() }
    }
}

/// `core::slice::MutSlice<slab::store::Slab>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T46_MutSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T46_MutSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T46_MutSlice, f0) == 0); assert!(core::mem::offset_of!(T46_MutSlice, f1) == rt::pick(4, 8)); };

/// `generated_5515cc7a453fbe40<core::slice::RefSlice<u8>, core::slice::RefSlice<u8>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T47_generated_5515cc7a453fbe40 {
    pub f0: T1_RefSlice,
    pub f1: T1_RefSlice,
}
const _: () = { rt::check_layout::<T47_generated_5515cc7a453fbe40>(rt::pick(16, 32), rt::pick(4, 8)); assert!(core::mem::offset_of!(T47_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T47_generated_5515cc7a453fbe40, f1) == rt::pick(8, 16)); };

/// `alloc::vec::Header<u8>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T50_Header {
    pub f0: *mut u8,
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T50_Header>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T50_Header, f0) == 0); assert!(core::mem::offset_of!(T50_Header, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T50_Header, f2) == rt::pick(8, 16)); };

/// `alloc::vec::Vec<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T49_Vec {
    pub f0: T50_Header,
    pub f1: T11_Global,
}
const _: () = { rt::check_layout::<T49_Vec>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T49_Vec, f0) == 0); assert!(core::mem::offset_of!(T49_Vec, f1) == rt::pick(12, 24)); };

/// `slab::store::Slab`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T48_Slab {
    pub f0: T49_Vec,
    pub f1: usize,
    pub f2: u32,
}
const _: () = { rt::check_layout::<T48_Slab>(rt::pick(20, 40), rt::pick(4, 8)); assert!(core::mem::offset_of!(T48_Slab, f0) == 0); assert!(core::mem::offset_of!(T48_Slab, f1) == rt::pick(12, 24)); assert!(core::mem::offset_of!(T48_Slab, f2) == rt::pick(16, 32)); };

/// `generated_5515cc7a453fbe40<core::slice::MutSlice<u8>, core::slice::MutSlice<u8>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T51_generated_5515cc7a453fbe40 {
    pub f0: T27_MutSlice,
    pub f1: T27_MutSlice,
}
const _: () = { rt::check_layout::<T51_generated_5515cc7a453fbe40>(rt::pick(16, 32), rt::pick(4, 8)); assert!(core::mem::offset_of!(T51_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T51_generated_5515cc7a453fbe40, f1) == rt::pick(8, 16)); };

/// `alloc::vec::Header<slab::cases::Written>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T53_Header {
    pub f0: *mut u8,
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T53_Header>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T53_Header, f0) == 0); assert!(core::mem::offset_of!(T53_Header, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T53_Header, f2) == rt::pick(8, 16)); };

/// `alloc::vec::Vec<slab::cases::Written, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T52_Vec {
    pub f0: T53_Header,
    pub f1: T11_Global,
}
const _: () = { rt::check_layout::<T52_Vec>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T52_Vec, f0) == 0); assert!(core::mem::offset_of!(T52_Vec, f1) == rt::pick(12, 24)); };

/// `alloc::vec::Header<slab::cache::TrackId>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T55_Header {
    pub f0: *mut u8,
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T55_Header>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T55_Header, f0) == 0); assert!(core::mem::offset_of!(T55_Header, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T55_Header, f2) == rt::pick(8, 16)); };

/// `alloc::vec::Vec<slab::cache::TrackId, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T54_Vec {
    pub f0: T55_Header,
    pub f1: T11_Global,
}
const _: () = { rt::check_layout::<T54_Vec>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T54_Vec, f0) == 0); assert!(core::mem::offset_of!(T54_Vec, f1) == rt::pick(12, 24)); };

/// `core::slice::iter::Iter<u8>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T56_Iter {
    pub f0: T1_RefSlice,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T56_Iter>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T56_Iter, f0) == 0); assert!(core::mem::offset_of!(T56_Iter, f1) == rt::pick(8, 16)); };

/// `slab::cases::Written`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T57_Written {
    pub f0: T0_GroupId,
    pub f1: T49_Vec,
    pub f2: u32,
}
const _: () = { rt::check_layout::<T57_Written>(rt::pick(32, 48), 8); assert!(core::mem::offset_of!(T57_Written, f0) == 0); assert!(core::mem::offset_of!(T57_Written, f1) == 16); assert!(core::mem::offset_of!(T57_Written, f2) == rt::pick(28, 40)); };

/// `core::panicking::Location`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T58_Location(rt::Blob<{ 8 }, { 2 }, true>);
const _: () = { rt::check_layout::<T58_Location>(16, 8); };

impl T58_Location {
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

impl rt::Enum for T58_Location {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, _ => 1 } }
    }
}

/// `core::slice::RefSlice<slab::cases::Written>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T60_RefSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T60_RefSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T60_RefSlice, f0) == 0); assert!(core::mem::offset_of!(T60_RefSlice, f1) == rt::pick(4, 8)); };

/// `core::slice::iter::Iter<slab::cases::Written>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T59_Iter {
    pub f0: T60_RefSlice,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T59_Iter>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T59_Iter, f0) == 0); assert!(core::mem::offset_of!(T59_Iter, f1) == rt::pick(8, 16)); };

/// `core::slice::RefSlice<slab::cache::TrackId>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T61_RefSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T61_RefSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T61_RefSlice, f0) == 0); assert!(core::mem::offset_of!(T61_RefSlice, f1) == rt::pick(4, 8)); };

/// `core::slice::MutSlice<slab::cases::Written>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T62_MutSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T62_MutSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T62_MutSlice, f0) == 0); assert!(core::mem::offset_of!(T62_MutSlice, f1) == rt::pick(4, 8)); };

/// `core::option::Option<bool>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T63_Option(rt::Blob<{ 1 }, { 1 }, false>);
const _: () = { rt::check_layout::<T63_Option>(1, 1); };

impl T63_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 2, true);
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

impl rt::Enum for T63_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 1, is_aligned) { 2 => 0, _ => 1 }
    }
}

/// `alloc::vec::Header<slab::cases::Held>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T65_Header {
    pub f0: *mut u8,
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T65_Header>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T65_Header, f0) == 0); assert!(core::mem::offset_of!(T65_Header, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T65_Header, f2) == rt::pick(8, 16)); };

/// `alloc::vec::Vec<slab::cases::Held, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T64_Vec {
    pub f0: T65_Header,
    pub f1: T11_Global,
}
const _: () = { rt::check_layout::<T64_Vec>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T64_Vec, f0) == 0); assert!(core::mem::offset_of!(T64_Vec, f1) == rt::pick(12, 24)); };

/// `slab::cases::Held`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T66_Held {
    pub f0: T25_SliceRef,
    pub f1: T49_Vec,
}
const _: () = { rt::check_layout::<T66_Held>(rt::pick(24, 40), rt::pick(4, 8)); assert!(core::mem::offset_of!(T66_Held, f0) == 0); assert!(core::mem::offset_of!(T66_Held, f1) == rt::pick(12, 16)); };

/// `core::slice::RefSlice<slab::cases::Held>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T68_RefSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T68_RefSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T68_RefSlice, f0) == 0); assert!(core::mem::offset_of!(T68_RefSlice, f1) == rt::pick(4, 8)); };

/// `core::slice::iter::Iter<slab::cases::Held>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T67_Iter {
    pub f0: T68_RefSlice,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T67_Iter>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T67_Iter, f0) == 0); assert!(core::mem::offset_of!(T67_Iter, f1) == rt::pick(8, 16)); };

/// `core::slice::MutSlice<slab::cases::Held>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T69_MutSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T69_MutSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T69_MutSlice, f0) == 0); assert!(core::mem::offset_of!(T69_MutSlice, f1) == rt::pick(4, 8)); };

/// `slab::cache::Written`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T70_Written {
    pub f1: u64,
    pub f0: u32,
}
const _: () = { rt::check_layout::<T70_Written>(16, 8); assert!(core::mem::offset_of!(T70_Written, f1) == 0); assert!(core::mem::offset_of!(T70_Written, f0) == 8); };

/// `alloc::vec::Header<slab::cache::Tenants>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T72_Header {
    pub f0: *mut u8,
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T72_Header>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T72_Header, f0) == 0); assert!(core::mem::offset_of!(T72_Header, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T72_Header, f2) == rt::pick(8, 16)); };

/// `alloc::vec::Vec<slab::cache::Tenants, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T71_Vec {
    pub f0: T72_Header,
    pub f1: T11_Global,
}
const _: () = { rt::check_layout::<T71_Vec>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T71_Vec, f0) == 0); assert!(core::mem::offset_of!(T71_Vec, f1) == rt::pick(12, 24)); };

/// `alloc::vec::Header<slab::store::SliceRef>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T76_Header {
    pub f0: *mut u8,
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T76_Header>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T76_Header, f0) == 0); assert!(core::mem::offset_of!(T76_Header, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T76_Header, f2) == rt::pick(8, 16)); };

/// `alloc::vec::Vec<slab::store::SliceRef, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T75_Vec {
    pub f0: T76_Header,
    pub f1: T11_Global,
}
const _: () = { rt::check_layout::<T75_Vec>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T75_Vec, f0) == 0); assert!(core::mem::offset_of!(T75_Vec, f1) == rt::pick(12, 24)); };

/// `slab::arena::Frames`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T74_Frames {
    pub f0: T75_Vec,
    pub f1: T12_Vec,
}
const _: () = { rt::check_layout::<T74_Frames>(rt::pick(24, 48), rt::pick(4, 8)); assert!(core::mem::offset_of!(T74_Frames, f0) == 0); assert!(core::mem::offset_of!(T74_Frames, f1) == rt::pick(12, 24)); };

/// `slab::arena::Group`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T73_Group {
    pub f0: u64,
    pub f1: bool,
    pub f2: T28_Meta,
    pub f3: T74_Frames,
}
const _: () = { rt::check_layout::<T73_Group>(rt::pick(72, 96), 8); assert!(core::mem::offset_of!(T73_Group, f0) == 0); assert!(core::mem::offset_of!(T73_Group, f1) == 8); assert!(core::mem::offset_of!(T73_Group, f2) == 16); assert!(core::mem::offset_of!(T73_Group, f3) == 48); };

/// `slab::policy::Weight`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T77_Weight {
    pub f0: u64,
    pub f1: u64,
    pub f2: u64,
    pub f3: u64,
}
const _: () = { rt::check_layout::<T77_Weight>(32, 8); assert!(core::mem::offset_of!(T77_Weight, f0) == 0); assert!(core::mem::offset_of!(T77_Weight, f1) == 8); assert!(core::mem::offset_of!(T77_Weight, f2) == 16); assert!(core::mem::offset_of!(T77_Weight, f3) == 24); };

/// `core::slice::MutSlice<slab::arena::Group>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T78_MutSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T78_MutSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T78_MutSlice, f0) == 0); assert!(core::mem::offset_of!(T78_MutSlice, f1) == rt::pick(4, 8)); };

/// `core::slice::RefSlice<slab::arena::Group>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T79_RefSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T79_RefSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T79_RefSlice, f0) == 0); assert!(core::mem::offset_of!(T79_RefSlice, f1) == rt::pick(4, 8)); };

/// `slab::arena::Taken`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T80_Taken {
    pub f0: u64,
    pub f1: T75_Vec,
}
const _: () = { rt::check_layout::<T80_Taken>(rt::pick(24, 32), 8); assert!(core::mem::offset_of!(T80_Taken, f0) == 0); assert!(core::mem::offset_of!(T80_Taken, f1) == 8); };

/// `core::option::Option<slab::arena::Taken>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T81_Option(rt::Blob<{ 8 }, { rt::pick(3, 4) }, true>);
const _: () = { rt::check_layout::<T81_Option>(rt::pick(24, 32), 8); };

impl T81_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put_tag(start, 8, 4, 0, true); } else { rt::put_tag(start, 8, 8, 0, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T80_Taken) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T81_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 8, 4, is_aligned) { 0 => 0, _ => 1 } } else { match rt::tag(start, 8, 8, is_aligned) { 0 => 0, _ => 1 } }
    }
}

/// `alloc::vec::editing::impl-Vec-T-A::extend_from_slice::closure-1<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::clone::impl-Clone-for-T<u8>, core::slice::RefSlice<u8>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T82_closure_1 {
    pub f0: T1_RefSlice,
}
const _: () = { rt::check_layout::<T82_closure_1>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T82_closure_1, f0) == 0); };

/// `core::str::RefStr`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T83_RefStr {
    pub f0: T1_RefSlice,
}
const _: () = { rt::check_layout::<T83_RefStr>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T83_RefStr, f0) == 0); };

/// `generated_7f443bcd057b90f4`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T84_generated_7f443bcd057b90f4(rt::Blob<{ 1 }, { 0 }, false>);
const _: () = { rt::check_layout::<T84_generated_7f443bcd057b90f4>(0, 1); };

impl T84_generated_7f443bcd057b90f4 {
}

impl rt::Enum for T84_generated_7f443bcd057b90f4 {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        rt::unreachable()
    }
}

/// `core::ops::range::RangeInclusive<u32>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T85_RangeInclusive {
    pub f0: u32,
    pub f1: u32,
    pub f2: bool,
}
const _: () = { rt::check_layout::<T85_RangeInclusive>(12, 4); assert!(core::mem::offset_of!(T85_RangeInclusive, f0) == 0); assert!(core::mem::offset_of!(T85_RangeInclusive, f1) == 4); assert!(core::mem::offset_of!(T85_RangeInclusive, f2) == 8); };

/// `slab::cache::Tenants`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T86_Tenants {
    pub f0: u64,
    pub f1: bool,
    pub f2: bool,
    pub f3: bool,
}
const _: () = { rt::check_layout::<T86_Tenants>(16, 8); assert!(core::mem::offset_of!(T86_Tenants, f0) == 0); assert!(core::mem::offset_of!(T86_Tenants, f1) == 8); assert!(core::mem::offset_of!(T86_Tenants, f2) == 9); assert!(core::mem::offset_of!(T86_Tenants, f3) == 10); };

/// `core::slice::iter::Iter<slab::store::SliceRef>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T87_Iter {
    pub f0: T33_RefSlice,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T87_Iter>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T87_Iter, f0) == 0); assert!(core::mem::offset_of!(T87_Iter, f1) == rt::pick(8, 16)); };

/// `core::slice::MutSlice<slab::cache::Tenants>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T88_MutSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T88_MutSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T88_MutSlice, f0) == 0); assert!(core::mem::offset_of!(T88_MutSlice, f1) == rt::pick(4, 8)); };

/// `core::option::Option<usize>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T89_Option(rt::Blob<{ rt::pick(4, 8) }, { 2 }, false>);
const _: () = { rt::check_layout::<T89_Option>(rt::pick(8, 16), rt::pick(4, 8)); };

impl T89_Option {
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

impl rt::Enum for T89_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } }
    }
}

/// `core::slice::RefSlice<slab::cache::Tenants>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T90_RefSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T90_RefSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T90_RefSlice, f0) == 0); assert!(core::mem::offset_of!(T90_RefSlice, f1) == rt::pick(4, 8)); };

/// `core::slot::Slot<slab::arena::GroupId>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T91_Slot {
    pub f0: rt::Blob<{ 8 }, { 2 }, false>,
}
const _: () = { rt::check_layout::<T91_Slot>(16, 8); assert!(core::mem::offset_of!(T91_Slot, f0) == 0); };

/// `core::slice::MutSlice<core::slot::Slot<slab::arena::GroupId>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T92_MutSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T92_MutSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T92_MutSlice, f0) == 0); assert!(core::mem::offset_of!(T92_MutSlice, f1) == rt::pick(4, 8)); };

/// `core::result::Result<u64, core::num::TryFromIntError>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T93_Result(rt::Blob<{ 8 }, { 2 }, false>);
const _: () = { rt::check_layout::<T93_Result>(16, 8); };

impl T93_Result {
    #[inline(always)]
    pub const unsafe fn v0(f0: u64) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 8, f0); rt::put_tag(start, 0, 1, 0, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T37_TryFromIntError) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 1, f0); rt::put_tag(start, 0, 1, 1, true);
        it
    }

}

impl rt::Enum for T93_Result {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 1, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() }
    }
}

/// `core::slice::MutSlice<core::slot::Slot<u8>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T94_MutSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T94_MutSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T94_MutSlice, f0) == 0); assert!(core::mem::offset_of!(T94_MutSlice, f1) == rt::pick(4, 8)); };

/// `core::panicking::LocationText`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T95_LocationText {
    pub f1: usize,
    pub f0: [u8; 277],
}
const _: () = { rt::check_layout::<T95_LocationText>(rt::pick(284, 288), rt::pick(4, 8)); assert!(core::mem::offset_of!(T95_LocationText, f1) == 0); assert!(core::mem::offset_of!(T95_LocationText, f0) == rt::pick(4, 8)); };

/// `core::result::Result<bool, bool>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T96_Result(rt::Blob<{ 1 }, { 2 }, false>);
const _: () = { rt::check_layout::<T96_Result>(2, 1); };

impl T96_Result {
    #[inline(always)]
    pub const unsafe fn v0(f0: bool) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 1, f0); rt::put_tag(start, 0, 1, 0, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: bool) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 1, f0); rt::put_tag(start, 0, 1, 1, true);
        it
    }

}

impl rt::Enum for T96_Result {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 1, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() }
    }
}

/// `core::alloc::allocator::AllocError`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T98_AllocError {
}
const _: () = { rt::check_layout::<T98_AllocError>(0, 1); };

/// `core::result::Result<raw_pointer, core::alloc::allocator::AllocError>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T97_Result(rt::Blob<{ rt::pick(4, 8) }, { 2 }, true>);
const _: () = { rt::check_layout::<T97_Result>(rt::pick(8, 16), rt::pick(4, 8)); };

impl T97_Result {
    #[inline(always)]
    pub const unsafe fn v0(f0: *mut u8) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put(start, 4, f0); rt::put_tag(start, 0, 4, 0, true); } else { rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 0, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T98_AllocError) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put(start, 4, f0); rt::put_tag(start, 0, 4, 1, true); } else { rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 1, true); }
        it
    }

}

impl rt::Enum for T97_Result {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } }
    }
}

/// `core::slice::RefSlice<core::slot::Slot<slab::arena::GroupId>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T99_RefSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T99_RefSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T99_RefSlice, f0) == 0); assert!(core::mem::offset_of!(T99_RefSlice, f1) == rt::pick(4, 8)); };

/// `core::slot::Slot<u8>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T100_Slot {
    pub f0: rt::Blob<{ 1 }, { 1 }, false>,
}
const _: () = { rt::check_layout::<T100_Slot>(1, 1); assert!(core::mem::offset_of!(T100_Slot, f0) == 0); };

/// `generated_f8fa5e1c5000811a<alloc::vec::Vec<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T101_generated_f8fa5e1c5000811a {
    pub f0: T49_Vec,
}
const _: () = { rt::check_layout::<T101_generated_f8fa5e1c5000811a>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T101_generated_f8fa5e1c5000811a, f0) == 0); };

/// `generated_5515cc7a453fbe40<[u8; 277], usize>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T102_generated_5515cc7a453fbe40 {
    pub f0: [u8; 277],
    pub f1: usize,
}
const _: () = { rt::check_layout::<T102_generated_5515cc7a453fbe40>(rt::pick(284, 288), rt::pick(4, 8)); assert!(core::mem::offset_of!(T102_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T102_generated_5515cc7a453fbe40, f1) == 280); };

/// `alloc::alloc::Ledger`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T103_Ledger {
    pub f0: u8,
}
const _: () = { rt::check_layout::<T103_Ledger>(1, 1); assert!(core::mem::offset_of!(T103_Ledger, f0) == 0); };

/// `core::slice::RefSlice<core::slot::Slot<u8>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T104_RefSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T104_RefSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T104_RefSlice, f0) == 0); assert!(core::mem::offset_of!(T104_RefSlice, f1) == rt::pick(4, 8)); };

/// `generated_2ddfb47c19085556<[u8; 256], usize, usize>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T105_generated_2ddfb47c19085556 {
    pub f0: [u8; 256],
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T105_generated_2ddfb47c19085556>(rt::pick(264, 272), rt::pick(4, 8)); assert!(core::mem::offset_of!(T105_generated_2ddfb47c19085556, f0) == 0); assert!(core::mem::offset_of!(T105_generated_2ddfb47c19085556, f1) == 256); assert!(core::mem::offset_of!(T105_generated_2ddfb47c19085556, f2) == rt::pick(260, 264)); };

/// `generated_5515cc7a453fbe40<[u8; 11], usize>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T106_generated_5515cc7a453fbe40 {
    pub f0: [u8; 11],
    pub f1: usize,
}
const _: () = { rt::check_layout::<T106_generated_5515cc7a453fbe40>(rt::pick(16, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T106_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T106_generated_5515cc7a453fbe40, f1) == rt::pick(12, 16)); };

/// `generated_5515cc7a453fbe40<usize, usize>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T107_generated_5515cc7a453fbe40 {
    pub f0: usize,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T107_generated_5515cc7a453fbe40>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T107_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T107_generated_5515cc7a453fbe40, f1) == rt::pick(4, 8)); };

/// `alloc::vec::Header<core::slot::Slot<u8>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T109_Header {
    pub f0: *mut u8,
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T109_Header>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T109_Header, f0) == 0); assert!(core::mem::offset_of!(T109_Header, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T109_Header, f2) == rt::pick(8, 16)); };

/// `alloc::vec::Vec<core::slot::Slot<u8>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T108_Vec {
    pub f0: T109_Header,
    pub f1: T11_Global,
}
const _: () = { rt::check_layout::<T108_Vec>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T108_Vec, f0) == 0); assert!(core::mem::offset_of!(T108_Vec, f1) == rt::pick(12, 24)); };

/// `generated_5515cc7a453fbe40<core::slice::MutSlice<core::slot::Slot<u8>>, core::slice::MutSlice<core::slot::Slot<u8>>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T110_generated_5515cc7a453fbe40 {
    pub f0: T94_MutSlice,
    pub f1: T94_MutSlice,
}
const _: () = { rt::check_layout::<T110_generated_5515cc7a453fbe40>(rt::pick(16, 32), rt::pick(4, 8)); assert!(core::mem::offset_of!(T110_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T110_generated_5515cc7a453fbe40, f1) == rt::pick(8, 16)); };

/// `generated_5515cc7a453fbe40<usize, bool>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T111_generated_5515cc7a453fbe40 {
    pub f0: usize,
    pub f1: bool,
}
const _: () = { rt::check_layout::<T111_generated_5515cc7a453fbe40>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T111_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T111_generated_5515cc7a453fbe40, f1) == rt::pick(4, 8)); };

/// `generated_5515cc7a453fbe40<core::slice::MutSlice<core::slot::Slot<slab::arena::GroupId>>, core::slice::MutSlice<core::slot::Slot<slab::arena::GroupId>>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T112_generated_5515cc7a453fbe40 {
    pub f0: T92_MutSlice,
    pub f1: T92_MutSlice,
}
const _: () = { rt::check_layout::<T112_generated_5515cc7a453fbe40>(rt::pick(16, 32), rt::pick(4, 8)); assert!(core::mem::offset_of!(T112_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T112_generated_5515cc7a453fbe40, f1) == rt::pick(8, 16)); };

/// `generated_2ddfb47c19085556<usize, usize, u64>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T113_generated_2ddfb47c19085556 {
    pub f0: usize,
    pub f1: usize,
    pub f2: u64,
}
const _: () = { rt::check_layout::<T113_generated_2ddfb47c19085556>(rt::pick(16, 24), 8); assert!(core::mem::offset_of!(T113_generated_2ddfb47c19085556, f0) == 0); assert!(core::mem::offset_of!(T113_generated_2ddfb47c19085556, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T113_generated_2ddfb47c19085556, f2) == rt::pick(8, 16)); };

/// `slab::cache::impl-Cache::advance`
pub unsafe fn f0_advance(mut _0: *mut u8, mut _1: u64) -> () {
    let mut _2: *mut u8;
    let mut _3: ();
    _2 = _0.wrapping_add(rt::pick(64, 112));
    _3 = f40_advance(_2, _1);
    return ();
}

/// `slab::cache::impl-Cache::allocated`
pub unsafe fn f1_allocated(mut _0: *mut u8) -> u64 {
    let mut _1: u64;
    let mut _2: *mut u8;
    _2 = _0;
    _1 = f24_allocated(_2);
    return _1;
}

/// `slab::cache::impl-Cache::append`
pub unsafe fn f2_append(mut _0: *mut u8, mut _1: T0_GroupId, mut _2: T1_RefSlice) -> u32 {
    let mut _3: u32;
    let mut _4: u32;
    let mut _5: u32;
    let mut _6: bool;
    let mut _7: bool;
    let mut _8: bool;
    let mut _9: *mut u8;
    let mut _11: *mut u8;
    let mut _12: T0_GroupId;
    let mut _13: T1_RefSlice;
    let mut _14: bool;
    let mut _15: bool;
    let mut _16: bool;
    let mut _17: *mut u8;
    let mut _18: u32;
    let mut _19: *mut u8;
    let mut _20: ();
    let mut _22: *mut u8;
    let mut _23: T0_GroupId;
    let mut _24: T1_RefSlice;
    let mut _26: *mut u8;
    let mut _27: u32;
    let mut _28: ();
    let mut _29: *mut u8;
    let mut _31: usize;
    'b0: {
        'b1: {
            'b2: {
                'b3: {
                    _6 = f41_is_empty(_2);
                    if _6 {
                    } else {
                        break 'b3;
                    }
                    break 'b2;
                }
                _9 = _0;
                _8 = f42_fits(_9, 1usize);
                _7 = !_8;
                if _7 {
                } else {
                    break 'b1;
                }
            }
            return 0u32;
        }
    }
    _12 = _1;
    _31 = _2.f1;
    _29 = _2.f0;
    _13 = T1_RefSlice { f0: _29, f1: _31 };
    _11 = _0;
    _4 = f43_try_append(_11, _12, _13);
    'b4: {
        'b5: {
            'b6: {
                'b7: {
                    _14 = _4 > 0u32;
                    if _14 {
                    } else {
                        break 'b7;
                    }
                    break 'b6;
                }
                _17 = _0;
                _16 = f6_contains(_17, _1);
                _15 = !_16;
                if _15 {
                } else {
                    break 'b5;
                }
            }
            _18 = _4;
            return _18;
        }
    }
    _19 = _0;
    _20 = f44_make_room(_19, _1);
    _23 = _1;
    _31 = _2.f1;
    _29 = _2.f0;
    _24 = T1_RefSlice { f0: _29, f1: _31 };
    _22 = _0;
    _5 = f43_try_append(_22, _23, _24);
    _27 = _0.wrapping_add(rt::pick(208, 296)).cast::<u32>().read();
    _26 = _0;
    _28 = f45_set_limit(_26, _27);
    _3 = _5;
    return _3;
}

/// `slab::cache::impl-Cache::begin`
pub unsafe fn f3_begin(mut _0: *mut u8, mut _1: T2_TrackId) -> T3_Option {
    let mut _2: T3_Option;
    let mut _3: *mut u8;
    let mut _4: u32;
    let mut _5: u64;
    let mut _6: u64;
    let mut _7: T0_GroupId;
    let mut _8: *mut u8;
    let mut _9: T29_Option;
    let mut _10: T30_RefSlice;
    let mut _11: *mut u8;
    let mut _12: usize;
    let mut _13: u32;
    let mut _14: *mut u8;
    let mut _15: T3_Option;
    let mut _16: bool;
    let mut _17: bool;
    let mut _18: bool;
    let mut _19: u64;
    let mut _20: u64;
    let mut _21: T3_Option;
    let mut _22: *mut u8;
    let mut _23: *mut u8;
    let mut _24: T3_Option;
    let mut _26: *mut u8;
    let mut _27: T28_Meta;
    let mut _28: T0_GroupId;
    let mut _29: T3_Option;
    let mut _30: T29_Option;
    let mut _31: T31_MutSlice;
    let mut _32: *mut u8;
    let mut _33: usize;
    let mut _34: *mut u8;
    let mut _35: T3_Option;
    let mut _36: T3_Option;
    let mut _37: *mut u8;
    let mut _38: T0_GroupId;
    let mut _39: *mut u8;
    let mut _40: ();
    let mut _41: T32_Option;
    let mut _42: *mut u8;
    let mut _43: T28_Meta;
    let mut _44: bool;
    let mut _46: *mut u8;
    let mut _47: T0_GroupId;
    let mut _48: T28_Meta;
    let mut _49: u32;
    let mut _50: u32;
    let mut _51: u64;
    let mut _52: u64;
    let mut _53: *mut u8;
    let mut _54: ();
    let mut _55: u64;
    let mut _56: *mut u8;
    let mut _57: *mut u8;
    let mut _58: ();
    let mut _62: u32;
    _11 = _0.wrapping_add(rt::pick(176, 240));
    _10 = f46_deref(_11);
    _13 = _1.f0;
    _12 = _13 as usize;
    _9 = f47_get(_10, _12);
    _62 = rt::Enum::variant_of(&_9);
    match _62 as u32 {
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
    _5 = f48_overhead();
    _23 = _0.wrapping_add(rt::pick(64, 112));
    _22 = f49_pool(_23);
    _6 = f50_stamp(_22, 0u64);
    _27 = T28_Meta { f0: _4, f1: true, f2: 0u32, f3: _5, f4: _6 };
    _26 = _0.wrapping_add(rt::pick(64, 112));
    _24 = f51_begin(_26, _27);
    _62 = rt::Enum::variant_of(&_24);
    match _62 as u32 {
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
    _32 = _0.wrapping_add(rt::pick(176, 240));
    _31 = f52_deref_mut(_32);
    _33 = _4 as usize;
    _30 = f53_get_mut(_31, _33);
    _62 = rt::Enum::variant_of(&_30);
    match _62 as u32 {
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
            _36 = f54_replace(_37, _7);
            _62 = rt::Enum::variant_of(&_36);
            match _62 as u32 {
                1 => {
                }
                _ => {
                    break 'b5;
                }
            }
            _38 = rt::field::<_, T0_GroupId>(&_36, 1, 8);
            _39 = _8.wrapping_add(40);
            _40 = f55_push_back(_39, _38);
            'b6: {
                'b7: {
                    _42 = _0.wrapping_add(rt::pick(64, 112));
                    _41 = f56_meta(_42, _38);
                    _62 = rt::Enum::variant_of(&_41);
                    match _62 as u32 {
                        1 => {
                        }
                        _ => {
                            break 'b7;
                        }
                    }
                    _43 = rt::field::<_, T28_Meta>(&_41, 1, 0);
                    _47 = _38;
                    _49 = _43.f0;
                    _50 = _43.f2;
                    _51 = _43.f3;
                    _52 = _43.f4;
                    _48 = T28_Meta { f0: _49, f1: false, f2: _50, f3: _51, f4: _52 };
                    _46 = _0.wrapping_add(rt::pick(64, 112));
                    _44 = f57_set(_46, _47, _48);
                    break 'b6;
                }
            }
            break 'b4;
        }
    }
    _53 = _0;
    _54 = f58_forget(_53, _4);
    _56 = _0;
    _55 = f59_wrote(_56, _4, _5);
    _57 = _0;
    _58 = f60_settle(_57, _4);
    _2 = T3_Option::v1(_7);
    return _2;
}

/// `slab::cache::impl-Cache::chunk`
pub unsafe fn f4_chunk(mut _0: *mut u8, mut _1: T0_GroupId, mut _2: u32) -> T4_Option {
    let mut _3: T4_Option;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: T29_Option;
    let mut _7: T33_RefSlice;
    let mut _8: *mut u8;
    let mut _9: T29_Option;
    let mut _10: *mut u8;
    let mut _11: *mut u8;
    let mut _12: usize;
    let mut _13: *mut u8;
    let mut _14: T4_Option;
    let mut _15: *mut u8;
    let mut _16: T4_Option;
    let mut _20: u32;
    _4 = _0;
    _10 = _0.wrapping_add(rt::pick(64, 112));
    _9 = f61_frames(_10, _1);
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
    _7 = f62_deref(_11);
    _12 = _2 as usize;
    _6 = f63_get(_7, _12);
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
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: T29_Option;
    let mut _5: T31_MutSlice;
    let mut _6: *mut u8;
    let mut _7: usize;
    let mut _8: u32;
    let mut _9: bool;
    let mut _10: bool;
    let mut _11: bool;
    let mut _12: u64;
    let mut _13: u64;
    let mut _15: *mut u8;
    let mut _16: u32;
    let mut _17: ();
    let mut _18: T3_Option;
    let mut _19: *mut u8;
    let mut _20: T0_GroupId;
    let mut _21: *mut u8;
    let mut _22: ();
    let mut _23: *mut u8;
    let mut _24: T34_VecDeque;
    let mut _25: T34_VecDeque;
    let mut _26: T3_Option;
    let mut _27: *mut u8;
    let mut _28: *mut u8;
    let mut _29: T0_GroupId;
    let mut _30: T32_Option;
    let mut _31: *mut u8;
    let mut _32: T28_Meta;
    let mut _33: T0_GroupId;
    let mut _34: bool;
    let mut _36: *mut u8;
    let mut _37: T0_GroupId;
    let mut _38: T28_Meta;
    let mut _39: u32;
    let mut _40: u64;
    let mut _41: u64;
    let mut _42: u64;
    let mut _44: *mut u8;
    let mut _45: u32;
    let mut _46: *mut u8;
    let mut _47: *mut u8;
    let mut _50: u32;
    let mut _51: ();
    {
        let mut storage = core::mem::MaybeUninit::<T34_VecDeque>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        'b0: {
            'b1: {
                _6 = _0.wrapping_add(rt::pick(176, 240));
                _5 = f52_deref_mut(_6);
                _8 = _1.f0;
                _7 = _8 as usize;
                _4 = f53_get_mut(_5, _7);
                _50 = rt::Enum::variant_of(&_4);
                match _50 as u32 {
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
        _15 = _0.wrapping_add(rt::pick(188, 264));
        _17 = f64_push(_15, _16);
        'b6: {
            'b7: {
                _19 = _2.wrapping_add(16);
                _18 = f65_take(_19);
                _50 = rt::Enum::variant_of(&_18);
                match _50 as u32 {
                    1 => {
                    }
                    _ => {
                        break 'b7;
                    }
                }
                _20 = rt::field::<_, T0_GroupId>(&_18, 1, 8);
                _21 = _2.wrapping_add(40);
                _22 = f55_push_back(_21, _20);
                break 'b6;
            }
        }
        _23 = _2.wrapping_add(40);
        _24 = f66_new();
        _25 = f67_replace(_23, _24);
        _3.cast::<T34_VecDeque>().write(_25);
        'b8: {
            'l9: loop {
                'b10: {
                    'b11: {
                        {
                            let mut storage = core::mem::MaybeUninit::<T0_GroupId>::uninit();
                            _28 = (&raw mut storage).cast::<u8>();
                            _27 = _3;
                            _26 = f68_pop_front(_27);
                            _50 = rt::Enum::variant_of(&_26);
                            match _50 as u32 {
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
                                    _31 = _0.wrapping_add(rt::pick(64, 112));
                                    _33 = _28.cast::<T0_GroupId>().read();
                                    _30 = f56_meta(_31, _33);
                                    _50 = rt::Enum::variant_of(&_30);
                                    match _50 as u32 {
                                        1 => {
                                        }
                                        _ => {
                                            break 'b13;
                                        }
                                    }
                                    _32 = rt::field::<_, T28_Meta>(&_30, 1, 0);
                                    _37 = _28.cast::<T0_GroupId>().read();
                                    _39 = _32.f0;
                                    _40 = _32.f3;
                                    _41 = _32.f4;
                                    _38 = T28_Meta { f0: _39, f1: false, f2: 0u32, f3: _40, f4: _41 };
                                    _36 = _0.wrapping_add(rt::pick(64, 112));
                                    _34 = f57_set(_36, _37, _38);
                                    _46 = _28;
                                    _45 = f69_slot(_46);
                                    _44 = _0;
                                    _42 = f70_evict(_44, _45);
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
        _47 = _3;
        _51 = f71_drop(_47);
    }
    return ();
}

/// `slab::cache::impl-Cache::contains`
pub unsafe fn f6_contains(mut _0: *mut u8, mut _1: T0_GroupId) -> bool {
    let mut _2: bool;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: T32_Option;
    {
        let mut storage = core::mem::MaybeUninit::<T32_Option>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _5 = _0.wrapping_add(rt::pick(64, 112));
        _6 = f56_meta(_5, _1);
        _4.cast::<T32_Option>().write(_6);
        _3 = _4;
        _2 = f72_is_some(_3);
    }
    return _2;
}

/// `slab::cache::impl-Cache::expire`
pub unsafe fn f7_expire(mut _0: *mut u8, mut _1: u64, mut _2: u32) -> u32 {
    let mut _3: u32;
    let mut _4: u32;
    let mut _5: u32;
    let mut _6: u64;
    let mut _7: u32;
    let mut _8: *mut u8;
    let mut _9: bool;
    let mut _10: bool;
    let mut _11: *mut u8;
    _4 = 0u32;
    _8 = _0.wrapping_add(rt::pick(64, 112));
    _7 = f73_slots(_8);
    _5 = f74_min(_2, _7);
    _6 = f75_saturating_mul(_1, 4u64);
    'b0: {
        'l1: loop {
            _9 = _5 > 0u32;
            if _9 {
                _5 = rt::Int::sub(_5, 1u32);
                _11 = _0;
                _10 = f76_step(_11, _6);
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
    let mut _2: bool;
    let mut _3: *mut u8;
    let mut _4: u32;
    let mut _5: T29_Option;
    let mut _6: *mut u8;
    let mut _7: T36_Result;
    let mut _8: usize;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: ();
    let mut _13: *mut u8;
    let mut _14: T0_GroupId;
    let mut _15: ();
    let mut _19: u32;
    'b0: {
        'b1: {
            _6 = _0.wrapping_add(rt::pick(64, 112));
            _5 = f77_frames_mut(_6, _1);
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
            _8 = f78_len(_9);
            _7 = f79_try_from(_8);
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
    _11 = f64_push(_10, _4);
    _14 = _1;
    _13 = _0;
    _15 = f80_grew(_13, _14, 4u64);
    _2 = true;
    return _2;
}

/// `slab::cache::impl-Cache::frame`
pub unsafe fn f9_frame(mut _0: *mut u8, mut _1: T0_GroupId, mut _2: u32) -> T5_Option {
    let mut _3: T5_Option;
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: u32;
    let mut _7: u32;
    let mut _8: T29_Option;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: T5_Option;
    let mut _12: bool;
    let mut _13: *mut u8;
    let mut _14: T29_Option;
    let mut _15: T39_RefSlice;
    let mut _16: *mut u8;
    let mut _17: usize;
    let mut _18: *mut u8;
    let mut _19: T5_Option;
    let mut _20: T29_Option;
    let mut _21: T39_RefSlice;
    let mut _22: *mut u8;
    let mut _23: *mut u8;
    let mut _24: T5_Option;
    let mut _25: T6_Frame;
    let mut _26: u32;
    let mut _27: T14_Option;
    let mut _28: T36_Result;
    let mut _29: usize;
    let mut _30: *mut u8;
    let mut _31: u32;
    let mut _32: T5_Option;
    let mut _33: bool;
    let mut _34: T6_Frame;
    let mut _38: u32;
    _9 = _0.wrapping_add(rt::pick(64, 112));
    _8 = f61_frames(_9, _1);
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
        _15 = f81_deref(_16);
        _17 = rt::Int::sub(_5, 1usize);
        _14 = f82_get(_15, _17);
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
            _21 = f81_deref(_22);
            _20 = f82_get(_21, _5);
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
    _29 = f78_len(_30);
    _28 = f79_try_from(_29);
    _27 = f83_ok(_28);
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
    let mut _1: u64;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    _3 = _0.wrapping_add(rt::pick(64, 112));
    _2 = f49_pool(_3);
    _1 = f84_kept(_2);
    return _1;
}

/// `slab::cache::impl-Cache::new`
pub unsafe fn f11_new(mut _0: u32, mut _1: u32, mut _2: u64) -> T7_Cache {
    let mut _3: T7_Cache;
    let mut _4: T8_StreamSlab;
    let mut _5: T17_Arena;
    let mut _6: T21_Vec;
    let mut _7: T12_Vec;
    _4 = f29_new(_0, _1);
    _5 = f85_new(_2);
    _6 = f86_new();
    _7 = f87_new();
    _3 = T7_Cache { f0: _4, f1: _1, f2: _5, f3: _6, f4: _7, f5: 0u64, f6: 0u32 };
    return _3;
}

/// `slab::cache::impl-Cache::open`
pub unsafe fn f12_open(mut _0: *mut u8) -> T23_Option {
    let mut _1: T23_Option;
    let mut _2: u64;
    let mut _3: T34_VecDeque;
    let mut _4: *mut u8;
    let mut _5: u32;
    let mut _6: u64;
    let mut _7: T41_Option;
    let mut _8: u64;
    let mut _9: T23_Option;
    let mut _10: T3_Option;
    let mut _11: T34_VecDeque;
    let mut _12: T40_Track;
    let mut _13: T14_Option;
    let mut _14: *mut u8;
    let mut _15: u32;
    let mut _16: T29_Option;
    let mut _17: T31_MutSlice;
    let mut _18: *mut u8;
    let mut _19: usize;
    let mut _20: *mut u8;
    let mut _21: bool;
    let mut _22: bool;
    let mut _23: T40_Track;
    let mut _24: T23_Option;
    let mut _25: T2_TrackId;
    let mut _26: T14_Option;
    let mut _27: T36_Result;
    let mut _28: usize;
    let mut _29: *mut u8;
    let mut _30: u32;
    let mut _31: T23_Option;
    let mut _32: *mut u8;
    let mut _33: ();
    let mut _34: T40_Track;
    let mut _35: T2_TrackId;
    let mut _36: *mut u8;
    let mut _39: u32;
    let mut _40: ();
    {
        let mut storage = core::mem::MaybeUninit::<T40_Track>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _2 = _0.wrapping_add(rt::pick(200, 288)).cast::<u64>().read();
        _7 = f88_checked_add(_2, 1u64);
        _39 = rt::Enum::variant_of(&_7);
        match _39 as u32 {
            1 => {
                _8 = rt::field::<_, u64>(&_7, 1, 8);
                _6 = _8;
            }
            0 => {
                _9 = T23_Option::v0();
                return _9;
            }
            _ => {
                rt::unreachable();
            }
        }
        _0.wrapping_add(rt::pick(200, 288)).cast::<u64>().write(_6);
        _3 = f66_new();
        _10 = T3_Option::v0();
        _11 = _3;
        _12 = T40_Track { f0: _2, f1: true, f2: _10, f3: _11, f4: 16usize, f5: 0u64, f6: 0u64 };
        _4.cast::<T40_Track>().write(_12);
        'b0: {
            'b1: {
                _14 = _0.wrapping_add(rt::pick(188, 264));
                _13 = f89_pop(_14);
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
                        _18 = _0.wrapping_add(rt::pick(176, 240));
                        _17 = f52_deref_mut(_18);
                        _19 = _15 as usize;
                        _16 = f53_get_mut(_17, _19);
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
                            _23 = _4.cast::<T40_Track>().read();
                            _36 = _20;
                            _40 = f90_drop(_36);
                            _36.cast::<T40_Track>().write(_23);
                            _25 = T2_TrackId { f0: _15, f1: _2 };
                            _24 = T23_Option::v1(_25);
                            return _24;
                        }
                        break 'b2;
                    }
                }
                break 'b0;
            }
        }
        _29 = _0.wrapping_add(rt::pick(176, 240));
        _28 = f91_len(_29);
        _27 = f79_try_from(_28);
        _26 = f83_ok(_27);
        _39 = rt::Enum::variant_of(&_26);
        match _39 as u32 {
            1 => {
                _30 = rt::field::<_, u32>(&_26, 1, 4);
                _5 = _30;
            }
            0 => {
                _31 = T23_Option::v0();
                _36 = _4;
                _40 = f90_drop(_36);
                return _31;
            }
            _ => {
                rt::unreachable();
            }
        }
        _32 = _0.wrapping_add(rt::pick(176, 240));
        _34 = _4.cast::<T40_Track>().read();
        _33 = f92_push(_32, _34);
        _35 = T2_TrackId { f0: _5, f1: _2 };
        _1 = T23_Option::v1(_35);
    }
    return _1;
}

/// `slab::cache::impl-Cache::pin`
pub unsafe fn f13_pin(mut _0: *mut u8, mut _1: T0_GroupId) -> bool {
    let mut _2: bool;
    let mut _3: T28_Meta;
    let mut _4: u32;
    let mut _5: T32_Option;
    let mut _6: *mut u8;
    let mut _7: T14_Option;
    let mut _8: u32;
    let mut _10: *mut u8;
    let mut _11: T0_GroupId;
    let mut _12: T28_Meta;
    let mut _13: u32;
    let mut _14: bool;
    let mut _15: u64;
    let mut _16: u64;
    let mut _20: u32;
    'b0: {
        'b1: {
            _6 = _0.wrapping_add(rt::pick(64, 112));
            _5 = f56_meta(_6, _1);
            _20 = rt::Enum::variant_of(&_5);
            match _20 as u32 {
                1 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _3 = rt::field::<_, T28_Meta>(&_5, 1, 0);
            break 'b0;
        }
        return false;
    }
    'b2: {
        'b3: {
            _8 = _3.f2;
            _7 = f93_checked_add(_8, 1u32);
            _20 = rt::Enum::variant_of(&_7);
            match _20 as u32 {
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
    _15 = _3.f3;
    _16 = _3.f4;
    _12 = T28_Meta { f0: _13, f1: _14, f2: _4, f3: _15, f4: _16 };
    _10 = _0.wrapping_add(rt::pick(64, 112));
    _2 = f57_set(_10, _11, _12);
    return _2;
}

/// `slab::cache::impl-Cache::push`
pub unsafe fn f14_push(mut _0: *mut u8, mut _1: T0_GroupId, mut _2: T1_RefSlice) -> bool {
    let mut _3: bool;
    let mut _4: bool;
    let mut _5: bool;
    let mut _6: bool;
    let mut _7: *mut u8;
    let mut _8: usize;
    let mut _9: bool;
    let mut _11: *mut u8;
    let mut _12: T0_GroupId;
    let mut _13: T1_RefSlice;
    let mut _14: bool;
    let mut _15: bool;
    let mut _16: *mut u8;
    let mut _17: *mut u8;
    let mut _18: ();
    let mut _20: *mut u8;
    let mut _21: T0_GroupId;
    let mut _22: T1_RefSlice;
    let mut _24: *mut u8;
    let mut _25: u32;
    let mut _26: ();
    let mut _27: *mut u8;
    let mut _29: usize;
    _7 = _0;
    _8 = f94_len(_2);
    _6 = f42_fits(_7, _8);
    _5 = !_6;
    if _5 {
        return false;
    }
    _12 = _1;
    _29 = _2.f1;
    _27 = _2.f0;
    _13 = T1_RefSlice { f0: _27, f1: _29 };
    _11 = _0;
    _9 = f95_try_push(_11, _12, _13);
    if _9 {
        return true;
    }
    _16 = _0;
    _15 = f6_contains(_16, _1);
    _14 = !_15;
    if _14 {
        return false;
    }
    _17 = _0;
    _18 = f44_make_room(_17, _1);
    _21 = _1;
    _29 = _2.f1;
    _27 = _2.f0;
    _22 = T1_RefSlice { f0: _27, f1: _29 };
    _20 = _0;
    _4 = f95_try_push(_20, _21, _22);
    _25 = _0.wrapping_add(rt::pick(208, 296)).cast::<u32>().read();
    _24 = _0;
    _26 = f45_set_limit(_24, _25);
    _3 = _4;
    return _3;
}

/// `slab::cache::impl-Cache::resize`
pub unsafe fn f15_resize(mut _0: *mut u8, mut _1: u64) -> () {
    let mut _2: usize;
    let mut _3: *mut u8;
    let mut _4: ();
    let mut _5: *mut u8;
    let mut _6: bool;
    let mut _7: bool;
    let mut _8: u64;
    let mut _9: *mut u8;
    let mut _10: u64;
    let mut _11: usize;
    let mut _12: u64;
    let mut _13: *mut u8;
    let mut _14: u64;
    let mut _15: bool;
    let mut _16: usize;
    let mut _17: usize;
    let mut _18: *mut u8;
    let mut _19: u64;
    let mut _20: u64;
    let mut _21: *mut u8;
    let mut _22: bool;
    let mut _23: T42_Payment;
    let mut _24: *mut u8;
    let mut _25: u64;
    let mut _26: *mut u8;
    let mut _27: ();
    _3 = _0.wrapping_add(rt::pick(64, 112));
    _4 = f96_resize(_3, _1);
    _5 = _0.wrapping_add(rt::pick(176, 240));
    _2 = f91_len(_5);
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
                    _8 = f97_owes(_9);
                    _7 = _8 > 0u64;
                    if _7 {
                    } else {
                        break 'b3;
                    }
                    _13 = _0;
                    _12 = f97_owes(_13);
                    _14 = _2 as u64;
                    _10 = f98_div_ceil(_12, _14);
                    _2 = 0usize;
                    _11 = 0usize;
                    'b4: {
                        'l5: loop {
                            _16 = _11;
                            _18 = _0.wrapping_add(rt::pick(176, 240));
                            _17 = f91_len(_18);
                            _15 = _16 < _17;
                            if _15 {
                                _21 = _0;
                                _20 = f97_owes(_21);
                                _19 = f99_min(_20, _10);
                                _24 = _0;
                                _23 = f100_pay(_24, _11, _19, _19, true);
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
    let mut _2: T28_Meta;
    let mut _3: u64;
    let mut _4: T32_Option;
    let mut _5: *mut u8;
    let mut _6: u64;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: u64;
    let mut _10: bool;
    let mut _12: *mut u8;
    let mut _13: T0_GroupId;
    let mut _14: T28_Meta;
    let mut _15: u32;
    let mut _16: bool;
    let mut _17: u32;
    let mut _18: u64;
    let mut _22: u32;
    'b0: {
        'b1: {
            _5 = _0.wrapping_add(rt::pick(64, 112));
            _4 = f56_meta(_5, _1);
            _22 = rt::Enum::variant_of(&_4);
            match _22 as u32 {
                1 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _2 = rt::field::<_, T28_Meta>(&_4, 1, 0);
            break 'b0;
        }
        return ();
    }
    _8 = _0.wrapping_add(rt::pick(64, 112));
    _7 = f49_pool(_8);
    _6 = f50_stamp(_7, 2u64);
    _9 = _2.f4;
    _3 = f101_max(_6, _9);
    _13 = _1;
    _15 = _2.f0;
    _16 = _2.f1;
    _17 = _2.f2;
    _18 = _2.f3;
    _14 = T28_Meta { f0: _15, f1: _16, f2: _17, f3: _18, f4: _3 };
    _12 = _0.wrapping_add(rt::pick(64, 112));
    _10 = f57_set(_12, _13, _14);
    return ();
}

/// `slab::cache::impl-Cache::trim`
pub unsafe fn f17_trim(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: ();
    _1 = _0;
    _2 = f34_trim(_1);
    return ();
}

/// `slab::cache::impl-Cache::unpin`
pub unsafe fn f18_unpin(mut _0: *mut u8, mut _1: T0_GroupId) -> () {
    let mut _2: T28_Meta;
    let mut _3: T32_Option;
    let mut _4: *mut u8;
    let mut _5: bool;
    let mut _7: *mut u8;
    let mut _8: T0_GroupId;
    let mut _9: T28_Meta;
    let mut _10: u32;
    let mut _11: u32;
    let mut _12: u32;
    let mut _13: bool;
    let mut _14: u64;
    let mut _15: u64;
    let mut _19: u32;
    'b0: {
        'b1: {
            _4 = _0.wrapping_add(rt::pick(64, 112));
            _3 = f56_meta(_4, _1);
            _19 = rt::Enum::variant_of(&_3);
            match _19 as u32 {
                1 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _2 = rt::field::<_, T28_Meta>(&_3, 1, 0);
            break 'b0;
        }
        return ();
    }
    _8 = _1;
    _11 = _2.f2;
    _10 = f102_saturating_sub(_11, 1u32);
    _12 = _2.f0;
    _13 = _2.f1;
    _14 = _2.f3;
    _15 = _2.f4;
    _9 = T28_Meta { f0: _12, f1: _13, f2: _10, f3: _14, f4: _15 };
    _7 = _0.wrapping_add(rt::pick(64, 112));
    _5 = f57_set(_7, _8, _9);
    return ();
}

/// `slab::cache::impl-Cache::used`
pub unsafe fn f19_used(mut _0: *mut u8) -> u64 {
    let mut _1: u64;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    _3 = _0.wrapping_add(rt::pick(64, 112));
    _2 = f49_pool(_3);
    _1 = f103_used(_2);
    return _1;
}

/// `slab::cache::impl-Frame::end`
pub unsafe fn f20_end(mut _0: *mut u8) -> u32 {
    let mut _1: u32;
    _1 = _0.wrapping_add(4).cast::<u32>().read();
    return _1;
}

/// `slab::cache::impl-Frame::first`
pub unsafe fn f21_first(mut _0: *mut u8) -> u32 {
    let mut _1: u32;
    _1 = _0.cast::<u32>().read();
    return _1;
}

/// `slab::cache::impl-Frame::is_finished`
pub unsafe fn f22_is_finished(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    _1 = _0.wrapping_add(8).cast::<bool>().read();
    return _1;
}

/// `slab::store::impl-SliceRef::len`
pub unsafe fn f23_len(mut _0: *mut u8) -> u32 {
    let mut _1: u32;
    _1 = _0.wrapping_add(8).cast::<u32>().read();
    return _1;
}

/// `slab::store::impl-StreamSlab::allocated`
pub unsafe fn f24_allocated(mut _0: *mut u8) -> u64 {
    let mut _1: u64;
    let mut _2: u64;
    let mut _3: T43_Iter;
    let mut _4: T44_RefSlice;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: T29_Option;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: u64;
    let mut _11: u64;
    let mut _12: u64;
    let mut _13: usize;
    let mut _14: *mut u8;
    let mut _15: *mut u8;
    let mut _18: u32;
    let mut _19: ();
    _2 = 0u64;
    _5 = _0;
    _4 = f104_deref(_5);
    _3 = f105_iter(_4);
    'b0: {
        'b1: {
            {
                let mut storage = core::mem::MaybeUninit::<T43_Iter>::uninit();
                _6 = (&raw mut storage).cast::<u8>();
                _6.cast::<T43_Iter>().write(_3);
                'b2: {
                    'l3: loop {
                        _8 = _6;
                        _7 = f106_next(_8);
                        _18 = rt::Enum::variant_of(&_7);
                        match _18 as u32 {
                            1 => {
                                _9 = rt::field::<_, *mut u8>(&_7, 1, 0);
                                _11 = _2;
                                _14 = _9;
                                _13 = f107_len(_14);
                                _12 = _13 as u64;
                                _10 = f108_saturating_add(_11, _12);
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
                _19 = f109_drop(_15);
            }
            break 'b0;
        }
    }
    _1 = _2;
    return _1;
}

/// `slab::store::impl-StreamSlab::append`
pub unsafe fn f25_append(mut _0: *mut u8, mut _1: T1_RefSlice) -> T24_Option {
    let mut _2: T24_Option;
    let mut _3: u32;
    let mut _4: T14_Option;
    let mut _6: *mut u8;
    let mut _7: T45_Lane;
    let mut _8: u32;
    let mut _9: T24_Option;
    let mut _10: T25_SliceRef;
    let mut _12: *mut u8;
    let mut _13: T1_RefSlice;
    let mut _14: *mut u8;
    let mut _16: usize;
    let mut _17: u32;
    _7 = T45_Lane::v0();
    _6 = _0;
    _4 = f110_writable(_6, _7, 1usize);
    _17 = rt::Enum::variant_of(&_4);
    match _17 as u32 {
        1 => {
            _8 = rt::field::<_, u32>(&_4, 1, 4);
            _3 = _8;
        }
        0 => {
            _9 = T24_Option::v0();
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
    _10 = f111_write(_12, _3, _13);
    _2 = T24_Option::v1(_10);
    return _2;
}

/// `slab::store::impl-StreamSlab::append_whole`
pub unsafe fn f26_append_whole(mut _0: *mut u8, mut _1: T1_RefSlice) -> T24_Option {
    let mut _2: T24_Option;
    let mut _3: u32;
    let mut _4: T14_Option;
    let mut _6: *mut u8;
    let mut _7: T45_Lane;
    let mut _8: usize;
    let mut _9: u32;
    let mut _10: T24_Option;
    let mut _11: T25_SliceRef;
    let mut _13: *mut u8;
    let mut _14: T1_RefSlice;
    let mut _15: *mut u8;
    let mut _17: usize;
    let mut _18: u32;
    _7 = T45_Lane::v1();
    _8 = f94_len(_1);
    _6 = _0;
    _4 = f110_writable(_6, _7, _8);
    _18 = rt::Enum::variant_of(&_4);
    match _18 as u32 {
        1 => {
            _9 = rt::field::<_, u32>(&_4, 1, 4);
            _3 = _9;
        }
        0 => {
            _10 = T24_Option::v0();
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
    _11 = f111_write(_13, _3, _14);
    _2 = T24_Option::v1(_11);
    return _2;
}

/// `slab::store::impl-StreamSlab::extend`
pub unsafe fn f27_extend(mut _0: *mut u8, mut _1: *mut u8, mut _2: T1_RefSlice) -> u32 {
    let mut _3: u32;
    let mut _4: *mut u8;
    let mut _5: u32;
    let mut _6: T29_Option;
    let mut _7: T46_MutSlice;
    let mut _8: *mut u8;
    let mut _9: usize;
    let mut _10: u32;
    let mut _11: bool;
    let mut _12: bool;
    let mut _13: usize;
    let mut _14: usize;
    let mut _15: u32;
    let mut _16: usize;
    let mut _17: usize;
    let mut _18: usize;
    let mut _19: usize;
    let mut _20: u32;
    let mut _21: u32;
    let mut _23: *mut u8;
    let mut _24: T1_RefSlice;
    let mut _25: u32;
    let mut _26: u32;
    let mut _27: *mut u8;
    let mut _29: usize;
    let mut _30: u32;
    'b0: {
        'b1: {
            _8 = _0;
            _7 = f112_deref_mut(_8);
            _10 = _1.cast::<u32>().read();
            _9 = _10 as usize;
            _6 = f113_get_mut(_7, _9);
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
    _5 = f114_write(_23, _24);
    _25 = _1.wrapping_add(8).cast::<u32>().read();
    _26 = rt::Int::add(_25, _5);
    _1.wrapping_add(8).cast::<u32>().write(_26);
    _3 = _5;
    return _3;
}

/// `slab::store::impl-StreamSlab::get`
#[inline]
pub unsafe fn f28_get(mut _0: *mut u8, mut _1: *mut u8) -> T4_Option {
    let mut _2: T4_Option;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: T29_Option;
    let mut _7: T44_RefSlice;
    let mut _8: *mut u8;
    let mut _9: usize;
    let mut _10: u32;
    let mut _11: *mut u8;
    let mut _12: T4_Option;
    let mut _13: u32;
    let mut _14: u32;
    let mut _15: bool;
    let mut _16: bool;
    let mut _17: usize;
    let mut _18: usize;
    let mut _19: usize;
    let mut _20: T4_Option;
    let mut _21: T1_RefSlice;
    let mut _22: *mut u8;
    let mut _23: T1_RefSlice;
    let mut _24: T47_generated_5515cc7a453fbe40;
    let mut _25: T1_RefSlice;
    let mut _26: *mut u8;
    let mut _27: T47_generated_5515cc7a453fbe40;
    let mut _28: *mut u8;
    let mut _30: usize;
    let mut _31: u32;
    _8 = _0;
    _7 = f104_deref(_8);
    _10 = _1.cast::<u32>().read();
    _9 = _10 as usize;
    _6 = f115_get(_7, _9);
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
        let mut storage = core::mem::MaybeUninit::<T47_generated_5515cc7a453fbe40>::uninit();
        _22 = (&raw mut storage).cast::<u8>();
        _26 = _3;
        _25 = f116_as_slice(_26);
        _24 = f117_split_at(_25, _4);
        _23 = _24.f1;
        _27 = f117_split_at(_23, _5);
        _22.cast::<T47_generated_5515cc7a453fbe40>().write(_27);
        _30 = _22.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
        _28 = rt::non_null(_22.cast::<*mut u8>().read());
        _21 = T1_RefSlice { f0: _28, f1: _30 };
        _2 = T4_Option::v1(_21);
    }
    return _2;
}

/// `slab::store::impl-StreamSlab::new`
pub unsafe fn f29_new(mut _0: u32, mut _1: u32) -> T8_StreamSlab {
    let mut _2: T8_StreamSlab;
    let mut _3: T9_Vec;
    let mut _4: T12_Vec;
    let mut _5: T14_Option;
    let mut _6: T14_Option;
    let mut _7: T15_Option;
    _3 = f118_new();
    _4 = f87_new();
    _5 = T14_Option::v0();
    _6 = T14_Option::v0();
    _7 = T15_Option::v0();
    _2 = T8_StreamSlab { f0: _3, f1: _4, f2: _5, f3: _6, f4: _7, f5: _0, f6: _1, f7: 0u32 };
    return _2;
}

/// `slab::store::impl-StreamSlab::publish`
pub unsafe fn f30_publish(mut _0: *mut u8, mut _1: u32) -> T24_Option {
    let mut _2: T24_Option;
    let mut _3: u32;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: bool;
    let mut _7: u32;
    let mut _8: T16_Tail;
    let mut _9: T16_Tail;
    let mut _10: T24_Option;
    let mut _11: T29_Option;
    let mut _12: T46_MutSlice;
    let mut _13: *mut u8;
    let mut _14: usize;
    let mut _15: *mut u8;
    let mut _16: T24_Option;
    let mut _17: bool;
    let mut _18: bool;
    let mut _19: usize;
    let mut _20: usize;
    let mut _21: *mut u8;
    let mut _22: usize;
    let mut _23: T24_Option;
    let mut _24: u32;
    let mut _25: u32;
    let mut _26: T14_Option;
    let mut _27: u32;
    let mut _28: u32;
    let mut _29: T24_Option;
    let mut _30: usize;
    let mut _31: usize;
    let mut _32: usize;
    let mut _33: usize;
    let mut _34: u32;
    let mut _35: u32;
    let mut _36: T15_Option;
    let mut _37: T25_SliceRef;
    let mut _41: u32;
    _41 = <T15_Option as rt::Enum>::variant(_0.wrapping_add(rt::pick(40, 64)), true);
    match _41 as u32 {
        1 => {
            _9 = _0.wrapping_add(rt::pick(44, 72)).cast::<T16_Tail>().read();
            _8 = _9;
        }
        0 => {
            _10 = T24_Option::v0();
            return _10;
        }
        _ => {
            rt::unreachable();
        }
    }
    _3 = _8.f0;
    _4 = _8.f1;
    _13 = _0;
    _12 = f112_deref_mut(_13);
    _14 = _3 as usize;
    _11 = f113_get_mut(_12, _14);
    _41 = rt::Enum::variant_of(&_11);
    match _41 as u32 {
        1 => {
            _15 = rt::field::<_, *mut u8>(&_11, 1, 0);
            _5 = _15;
        }
        0 => {
            _16 = T24_Option::v0();
            return _16;
        }
        _ => {
            rt::unreachable();
        }
    }
    'b0: {
        'b1: {
            'b2: {
                'b3: {
                    _19 = _5.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
                    _17 = _19 != _4;
                    if _17 {
                    } else {
                        break 'b3;
                    }
                    break 'b2;
                }
                _21 = _5;
                _20 = f119_room(_21);
                _22 = _1 as usize;
                _18 = _20 < _22;
                if _18 {
                } else {
                    break 'b1;
                }
            }
            _23 = T24_Option::v0();
            return _23;
        }
    }
    _24 = _5.wrapping_add(rt::pick(16, 32)).cast::<u32>().read();
    _6 = _24 == 0u32;
    _27 = _5.wrapping_add(rt::pick(16, 32)).cast::<u32>().read();
    _26 = f93_checked_add(_27, 1u32);
    _41 = rt::Enum::variant_of(&_26);
    match _41 as u32 {
        1 => {
            _28 = rt::field::<_, u32>(&_26, 1, 4);
            _25 = _28;
        }
        0 => {
            _29 = T24_Option::v0();
            return _29;
        }
        _ => {
            rt::unreachable();
        }
    }
    _5.wrapping_add(rt::pick(16, 32)).cast::<u32>().write(_25);
    _30 = _5.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
    _7 = rt::exact!(_30, usize, u32);
    _31 = _1 as usize;
    _32 = _5.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
    _33 = rt::Int::add(_32, _31);
    _5.wrapping_add(rt::pick(12, 24)).cast::<usize>().write(_33);
    if _6 {
        _35 = _0.wrapping_add(rt::pick(60, 96)).cast::<u32>().read();
        _34 = f120_saturating_add(_35, 1u32);
        _0.wrapping_add(rt::pick(60, 96)).cast::<u32>().write(_34);
    }
    _36 = T15_Option::v0();
    _0.wrapping_add(rt::pick(40, 64)).cast::<T15_Option>().write(_36);
    _37 = T25_SliceRef { f0: _3, f1: _7, f2: _1 };
    _2 = T24_Option::v1(_37);
    return _2;
}

/// `slab::store::impl-StreamSlab::release`
#[inline]
pub unsafe fn f31_release(mut _0: *mut u8, mut _1: T25_SliceRef) -> () {
    let mut _2: u32;
    let mut _3: *mut u8;
    let mut _4: T29_Option;
    let mut _5: T46_MutSlice;
    let mut _6: *mut u8;
    let mut _7: usize;
    let mut _8: bool;
    let mut _9: u32;
    let mut _10: u32;
    let mut _11: u32;
    let mut _12: u32;
    let mut _13: u32;
    let mut _14: *mut u8;
    let mut _15: ();
    let mut _16: bool;
    let mut _17: bool;
    let mut _18: bool;
    let mut _19: *mut u8;
    let mut _20: *mut u8;
    let mut _21: *mut u8;
    let mut _22: T14_Option;
    let mut _23: bool;
    let mut _24: *mut u8;
    let mut _25: *mut u8;
    let mut _26: *mut u8;
    let mut _27: T14_Option;
    let mut _28: *mut u8;
    let mut _29: ();
    let mut _33: u32;
    _2 = _1.f0;
    'b0: {
        'b1: {
            _6 = _0;
            _5 = f112_deref_mut(_6);
            _7 = _2 as usize;
            _4 = f113_get_mut(_5, _7);
            _33 = rt::Enum::variant_of(&_4);
            match _33 as u32 {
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
        _10 = f102_saturating_sub(_11, 1u32);
        _3.wrapping_add(rt::pick(16, 32)).cast::<u32>().write(_10);
        return ();
    }
    _3.wrapping_add(rt::pick(16, 32)).cast::<u32>().write(0u32);
    _3.wrapping_add(rt::pick(12, 24)).cast::<usize>().write(0usize);
    _13 = _0.wrapping_add(rt::pick(60, 96)).cast::<u32>().read();
    _12 = f102_saturating_sub(_13, 1u32);
    _0.wrapping_add(rt::pick(60, 96)).cast::<u32>().write(_12);
    _14 = _0;
    _15 = f121_forget_tail(_14, _2);
    'b2: {
        'b3: {
            {
                let mut storage = core::mem::MaybeUninit::<T14_Option>::uninit();
                _21 = (&raw mut storage).cast::<u8>();
                _19 = _0.wrapping_add(rt::pick(24, 48));
                _22 = T14_Option::v1(_2);
                _21.cast::<T14_Option>().write(_22);
                _20 = _21;
                _18 = f122_eq(_19, _20);
                _16 = !_18;
            }
            if _16 {
            } else {
                break 'b3;
            }
            {
                let mut storage = core::mem::MaybeUninit::<T14_Option>::uninit();
                _26 = (&raw mut storage).cast::<u8>();
                _24 = _0.wrapping_add(rt::pick(32, 56));
                _27 = T14_Option::v1(_2);
                _26.cast::<T14_Option>().write(_27);
                _25 = _26;
                _23 = f122_eq(_24, _25);
                _17 = !_23;
            }
            if _17 {
            } else {
                break 'b3;
            }
            _28 = _0.wrapping_add(rt::pick(12, 24));
            _29 = f64_push(_28, _2);
            break 'b2;
        }
    }
    return ();
}

/// `slab::store::impl-StreamSlab::slice`
#[inline]
pub unsafe fn f32_slice(mut _0: *mut u8, mut _1: *mut u8, mut _2: u32, mut _3: u32) -> T24_Option {
    let mut _4: T24_Option;
    let mut _5: *mut u8;
    let mut _6: u32;
    let mut _7: bool;
    let mut _8: bool;
    let mut _9: u32;
    let mut _10: u32;
    let mut _11: u32;
    let mut _12: T24_Option;
    let mut _13: T29_Option;
    let mut _14: T46_MutSlice;
    let mut _15: *mut u8;
    let mut _16: usize;
    let mut _17: u32;
    let mut _18: *mut u8;
    let mut _19: T24_Option;
    let mut _20: bool;
    let mut _21: u32;
    let mut _22: T24_Option;
    let mut _23: T14_Option;
    let mut _24: u32;
    let mut _25: u32;
    let mut _26: T24_Option;
    let mut _27: u32;
    let mut _28: T14_Option;
    let mut _29: u32;
    let mut _30: u32;
    let mut _31: T24_Option;
    let mut _32: T25_SliceRef;
    let mut _33: u32;
    let mut _37: u32;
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
            _12 = T24_Option::v0();
            return _12;
        }
    }
    _15 = _0;
    _14 = f112_deref_mut(_15);
    _17 = _1.cast::<u32>().read();
    _16 = _17 as usize;
    _13 = f113_get_mut(_14, _16);
    _37 = rt::Enum::variant_of(&_13);
    match _37 as u32 {
        1 => {
            _18 = rt::field::<_, *mut u8>(&_13, 1, 0);
            _5 = _18;
        }
        0 => {
            _19 = T24_Option::v0();
            return _19;
        }
        _ => {
            rt::unreachable();
        }
    }
    _21 = _5.wrapping_add(rt::pick(16, 32)).cast::<u32>().read();
    _20 = _21 == 0u32;
    if _20 {
        _22 = T24_Option::v0();
        return _22;
    }
    _24 = _1.wrapping_add(4).cast::<u32>().read();
    _23 = f93_checked_add(_24, _2);
    _37 = rt::Enum::variant_of(&_23);
    match _37 as u32 {
        1 => {
            _25 = rt::field::<_, u32>(&_23, 1, 4);
            _6 = _25;
        }
        0 => {
            _26 = T24_Option::v0();
            return _26;
        }
        _ => {
            rt::unreachable();
        }
    }
    _29 = _5.wrapping_add(rt::pick(16, 32)).cast::<u32>().read();
    _28 = f93_checked_add(_29, 1u32);
    _37 = rt::Enum::variant_of(&_28);
    match _37 as u32 {
        1 => {
            _30 = rt::field::<_, u32>(&_28, 1, 4);
            _27 = _30;
        }
        0 => {
            _31 = T24_Option::v0();
            return _31;
        }
        _ => {
            rt::unreachable();
        }
    }
    _5.wrapping_add(rt::pick(16, 32)).cast::<u32>().write(_27);
    _33 = _1.cast::<u32>().read();
    _32 = T25_SliceRef { f0: _33, f1: _6, f2: _3 };
    _4 = T24_Option::v1(_32);
    return _4;
}

/// `slab::store::impl-StreamSlab::tail`
pub unsafe fn f33_tail(mut _0: *mut u8, mut _1: u32) -> T26_Option {
    let mut _2: T26_Option;
    let mut _3: u32;
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: T14_Option;
    let mut _8: *mut u8;
    let mut _9: T45_Lane;
    let mut _10: usize;
    let mut _11: u32;
    let mut _12: T26_Option;
    let mut _13: T46_MutSlice;
    let mut _14: *mut u8;
    let mut _15: usize;
    let mut _16: T15_Option;
    let mut _17: T16_Tail;
    let mut _18: T27_MutSlice;
    let mut _19: *mut u8;
    let mut _20: T27_MutSlice;
    let mut _21: *mut u8;
    let mut _22: T27_MutSlice;
    let mut _23: T51_generated_5515cc7a453fbe40;
    let mut _24: *mut u8;
    let mut _26: usize;
    let mut _27: u32;
    let mut _30: *mut u8;
    _9 = T45_Lane::v0();
    _10 = _1 as usize;
    _8 = _0;
    _6 = f110_writable(_8, _9, _10);
    _27 = rt::Enum::variant_of(&_6);
    match _27 as u32 {
        1 => {
            _11 = rt::field::<_, u32>(&_6, 1, 4);
            _3 = _11;
        }
        0 => {
            _12 = T26_Option::v0();
            return _12;
        }
        _ => {
            rt::unreachable();
        }
    }
    _14 = _0;
    _13 = f112_deref_mut(_14);
    _15 = _3 as usize;
    _26 = _13.f1;
    _24 = _13.f0;
    _26 = rt::Int::sub(_26, _15);
    _26 = rt::Int::sub(_26, 1usize);
    _30 = _24.cast::<T48_Slab>().wrapping_add(_15).cast::<u8>();
    _4 = _30;
    _5 = _4.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
    _17 = T16_Tail { f0: _3, f1: _5 };
    _16 = T15_Option::v1(_17);
    _0.wrapping_add(rt::pick(40, 64)).cast::<T15_Option>().write(_16);
    {
        let mut storage = core::mem::MaybeUninit::<T51_generated_5515cc7a453fbe40>::uninit();
        _19 = (&raw mut storage).cast::<u8>();
        _21 = _4;
        _20 = f123_as_mut_slice(_21);
        _26 = _20.f1;
        _24 = _20.f0;
        _22 = T27_MutSlice { f0: _24, f1: _26 };
        _23 = f124_split_at_mut(_22, _5);
        _19.cast::<T51_generated_5515cc7a453fbe40>().write(_23);
        _26 = _19.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
        _24 = rt::non_null(_19.wrapping_add(rt::pick(8, 16)).cast::<*mut u8>().read());
        _18 = T27_MutSlice { f0: _24, f1: _26 };
        _2 = T26_Option::v1(_18);
    }
    return _2;
}

/// `slab::store::impl-StreamSlab::trim`
pub unsafe fn f34_trim(mut _0: *mut u8) -> () {
    let mut _1: T12_Vec;
    let mut _2: u32;
    let mut _3: u32;
    let mut _4: u32;
    let mut _5: T36_Result;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: u32;
    let mut _9: bool;
    let mut _10: u32;
    let mut _11: u32;
    let mut _12: T29_Option;
    let mut _13: T46_MutSlice;
    let mut _14: *mut u8;
    let mut _15: usize;
    let mut _16: *mut u8;
    let mut _17: bool;
    let mut _18: u32;
    let mut _19: T49_Vec;
    let mut _20: *mut u8;
    let mut _21: ();
    let mut _22: *mut u8;
    let mut _23: ();
    let mut _24: *mut u8;
    let mut _27: u32;
    let mut _28: ();
    _1 = f87_new();
    _24 = _0.wrapping_add(rt::pick(12, 24));
    _28 = f125_drop(_24);
    _24.cast::<T12_Vec>().write(_1);
    _2 = 0u32;
    'b0: {
        'b1: {
            _3 = _2;
            _7 = _0;
            _6 = f126_len(_7);
            _5 = f79_try_from(_6);
            _4 = f127_unwrap_or(_5, 4294967295u32);
            'b2: {
                'b3: {
                    _8 = _4;
                    'b4: {
                        'l5: loop {
                            _9 = _3 < _8;
                            if _9 {
                                _10 = _3;
                                _11 = _3.wrapping_add(1u32);
                                _3 = _11;
                                'b6: {
                                    'b7: {
                                        _14 = _0;
                                        _13 = f112_deref_mut(_14);
                                        _15 = _10 as usize;
                                        _12 = f113_get_mut(_13, _15);
                                        _27 = rt::Enum::variant_of(&_12);
                                        match _27 as u32 {
                                            1 => {
                                            }
                                            _ => {
                                                break 'b7;
                                            }
                                        }
                                        _16 = rt::field::<_, *mut u8>(&_12, 1, 0);
                                        _18 = _16.wrapping_add(rt::pick(16, 32)).cast::<u32>().read();
                                        _17 = _18 == 0u32;
                                        if _17 {
                                            _19 = f128_new();
                                            _24 = _16;
                                            _28 = f129_drop(_24);
                                            _24.cast::<T49_Vec>().write(_19);
                                            _16.wrapping_add(rt::pick(12, 24)).cast::<usize>().write(0usize);
                                            _20 = _0;
                                            _21 = f130_leave(_20, _10);
                                            _22 = _0.wrapping_add(rt::pick(12, 24));
                                            _23 = f64_push(_22, _10);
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
    let mut _1: u64;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: u64;
    let mut _5: u64;
    let mut _6: T1_RefSlice;
    let mut _7: *mut u8;
    let mut _8: T7_Cache;
    let mut _9: T52_Vec;
    let mut _10: T54_Vec;
    let mut _11: i32;
    let mut _12: i32;
    let mut _13: i32;
    let mut _14: i32;
    let mut _15: bool;
    let mut _16: i32;
    let mut _17: i32;
    let mut _18: T23_Option;
    let mut _19: *mut u8;
    let mut _20: T2_TrackId;
    let mut _21: *mut u8;
    let mut _22: ();
    let mut _23: T56_Iter;
    let mut _24: *mut u8;
    let mut _25: T29_Option;
    let mut _26: *mut u8;
    let mut _27: *mut u8;
    let mut _28: usize;
    let mut _29: T1_RefSlice;
    let mut _30: u64;
    let mut _31: u8;
    let mut _32: u8;
    let mut _33: T1_RefSlice;
    let mut _34: *mut u8;
    let mut _35: T1_RefSlice;
    let mut _36: usize;
    let mut _37: usize;
    let mut _38: T47_generated_5515cc7a453fbe40;
    let mut _39: T1_RefSlice;
    let mut _40: usize;
    let mut _41: u8;
    let mut _42: u8;
    let mut _43: u8;
    let mut _44: T29_Option;
    let mut _45: T61_RefSlice;
    let mut _46: *mut u8;
    let mut _47: usize;
    let mut _48: *mut u8;
    let mut _49: T3_Option;
    let mut _51: *mut u8;
    let mut _52: T2_TrackId;
    let mut _53: T0_GroupId;
    let mut _55: *mut u8;
    let mut _56: T57_Written;
    let mut _57: T0_GroupId;
    let mut _58: T49_Vec;
    let mut _59: ();
    let mut _60: T29_Option;
    let mut _61: T62_MutSlice;
    let mut _62: *mut u8;
    let mut _63: *mut u8;
    let mut _64: u32;
    let mut _66: *mut u8;
    let mut _67: T0_GroupId;
    let mut _68: T1_RefSlice;
    let mut _70: *mut u8;
    let mut _71: T1_RefSlice;
    let mut _72: T1_RefSlice;
    let mut _73: T1_RefSlice;
    let mut _74: usize;
    let mut _75: ();
    let mut _76: T29_Option;
    let mut _77: T62_MutSlice;
    let mut _78: *mut u8;
    let mut _79: *mut u8;
    let mut _80: bool;
    let mut _82: *mut u8;
    let mut _83: T0_GroupId;
    let mut _84: T1_RefSlice;
    let mut _86: *mut u8;
    let mut _87: T1_RefSlice;
    let mut _88: ();
    let mut _89: T29_Option;
    let mut _90: T60_RefSlice;
    let mut _91: *mut u8;
    let mut _92: *mut u8;
    let mut _93: bool;
    let mut _95: *mut u8;
    let mut _96: T0_GroupId;
    let mut _97: T29_Option;
    let mut _98: T60_RefSlice;
    let mut _99: *mut u8;
    let mut _100: *mut u8;
    let mut _102: *mut u8;
    let mut _103: T0_GroupId;
    let mut _104: ();
    let mut _105: T29_Option;
    let mut _106: T62_MutSlice;
    let mut _107: *mut u8;
    let mut _108: *mut u8;
    let mut _109: bool;
    let mut _111: *mut u8;
    let mut _112: T0_GroupId;
    let mut _113: u32;
    let mut _114: u32;
    let mut _115: T29_Option;
    let mut _116: T62_MutSlice;
    let mut _117: *mut u8;
    let mut _118: *mut u8;
    let mut _119: bool;
    let mut _120: u32;
    let mut _121: u32;
    let mut _122: u32;
    let mut _124: *mut u8;
    let mut _125: T0_GroupId;
    let mut _126: ();
    let mut _127: u64;
    let mut _128: u64;
    let mut _129: u64;
    let mut _130: *mut u8;
    let mut _131: ();
    let mut _132: u32;
    let mut _134: *mut u8;
    let mut _135: u64;
    let mut _136: u32;
    let mut _137: *mut u8;
    let mut _138: *mut u8;
    let mut _139: ();
    let mut _141: bool;
    let mut _142: T29_Option;
    let mut _143: T61_RefSlice;
    let mut _144: *mut u8;
    let mut _145: usize;
    let mut _146: *mut u8;
    let mut _147: T2_TrackId;
    let mut _148: bool;
    let mut _149: *mut u8;
    let mut _150: ();
    let mut _151: *mut u8;
    let mut _152: *mut u8;
    let mut _153: ();
    let mut _154: *mut u8;
    let mut _155: *mut u8;
    let mut _156: *mut u8;
    let mut _157: T3_Option;
    let mut _158: T23_Option;
    let mut _159: *mut u8;
    let mut _160: T2_TrackId;
    let mut _161: *mut u8;
    let mut _162: ();
    let mut _163: T2_TrackId;
    let mut _165: *mut u8;
    let mut _166: usize;
    let mut _167: T58_Location;
    let mut _169: bool;
    let mut _170: *mut u8;
    let mut _171: ();
    let mut _173: *mut u8;
    let mut _174: u64;
    let mut _175: u64;
    let mut _176: ();
    let mut _177: T29_Option;
    let mut _178: T60_RefSlice;
    let mut _179: *mut u8;
    let mut _180: *mut u8;
    let mut _181: T5_Option;
    let mut _182: *mut u8;
    let mut _183: T0_GroupId;
    let mut _184: *mut u8;
    let mut _185: T6_Frame;
    let mut _186: u64;
    let mut _187: u64;
    let mut _188: u64;
    let mut _189: u32;
    let mut _190: *mut u8;
    let mut _191: u64;
    let mut _192: u32;
    let mut _193: *mut u8;
    let mut _194: u64;
    let mut _195: u64;
    let mut _196: bool;
    let mut _197: *mut u8;
    let mut _198: u64;
    let mut _199: u64;
    let mut _200: u64;
    let mut _201: *mut u8;
    let mut _202: u64;
    let mut _203: u64;
    let mut _204: u64;
    let mut _205: u64;
    let mut _206: *mut u8;
    let mut _207: u64;
    let mut _208: *mut u8;
    let mut _209: bool;
    let mut _210: usize;
    let mut _211: *mut u8;
    let mut _212: *mut u8;
    let mut _213: *mut u8;
    let mut _214: T58_Location;
    let mut _215: T57_Written;
    let mut _216: T59_Iter;
    let mut _217: T60_RefSlice;
    let mut _218: *mut u8;
    let mut _219: *mut u8;
    let mut _220: T29_Option;
    let mut _221: *mut u8;
    let mut _222: *mut u8;
    let mut _223: u64;
    let mut _224: T63_Option;
    let mut _225: *mut u8;
    let mut _226: bool;
    let mut _227: bool;
    let mut _228: u32;
    let mut _229: u64;
    let mut _230: *mut u8;
    let mut _232: usize;
    let mut _233: u32;
    let mut _234: ();
    {
        let mut storage = core::mem::MaybeUninit::<T7_Cache>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T52_Vec>::uninit();
            _3 = (&raw mut storage).cast::<u8>();
            {
                let mut storage = core::mem::MaybeUninit::<T54_Vec>::uninit();
                _7 = (&raw mut storage).cast::<u8>();
                _8 = f11_new(64u32, 4u32, 600u64);
                _2.cast::<T7_Cache>().write(_8);
                _9 = f131_new();
                _3.cast::<T52_Vec>().write(_9);
                _4 = 14695981039346656037u64;
                _5 = 0u64;
                _6 = _0;
                _10 = f132_new();
                _7.cast::<T54_Vec>().write(_10);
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
                                                    _233 = rt::Enum::variant_of(&_18);
                                                    match _233 as u32 {
                                                        1 => {
                                                        }
                                                        _ => {
                                                            break 'b7;
                                                        }
                                                    }
                                                    _20 = rt::field::<_, T2_TrackId>(&_18, 1, 8);
                                                    _21 = _7;
                                                    _22 = f133_push(_21, _20);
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
                _23 = f134_iter(_0);
                'b8: {
                    'b9: {
                        {
                            let mut storage = core::mem::MaybeUninit::<T56_Iter>::uninit();
                            _24 = (&raw mut storage).cast::<u8>();
                            _24.cast::<T56_Iter>().write(_23);
                            'b10: {
                                'l11: loop {
                                    _26 = _24;
                                    _25 = f135_next(_26);
                                    _233 = rt::Enum::variant_of(&_25);
                                    match _233 as u32 {
                                        1 => {
                                            _27 = rt::field::<_, *mut u8>(&_25, 1, 0);
                                            _32 = _27.read();
                                            _31 = rt::Int::div(_32, 16u8);
                                            _28 = _31 as usize;
                                            {
                                                let mut storage = core::mem::MaybeUninit::<T47_generated_5515cc7a453fbe40>::uninit();
                                                _34 = (&raw mut storage).cast::<u8>();
                                                _35 = _6;
                                                _37 = f94_len(_6);
                                                _36 = f136_min(_37, 1usize);
                                                _38 = f117_split_at(_35, _36);
                                                _34.cast::<T47_generated_5515cc7a453fbe40>().write(_38);
                                                _232 = _34.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
                                                _230 = rt::non_null(_34.wrapping_add(rt::pick(8, 16)).cast::<*mut u8>().read());
                                                _33 = T1_RefSlice { f0: _230, f1: _232 };
                                                _6 = _33;
                                            }
                                            _232 = _6.f1;
                                            _230 = _6.f0;
                                            _39 = T1_RefSlice { f0: _230, f1: _232 };
                                            _40 = rt::Int::mul(_28, 5usize);
                                            _29 = f137_payload(_39, _40);
                                            _43 = _27.read();
                                            _41 = rt::Int::rem(_43, 16u8);
                                            'b12: {
                                                _42 = _41;
                                                match _42 as u8 {
                                                    0 | 1 | 2 => {
                                                        'b13: {
                                                            _46 = _7;
                                                            _45 = f138_deref(_46);
                                                            _47 = rt::Int::rem(_28, 4usize);
                                                            _44 = f139_get(_45, _47);
                                                            _233 = rt::Enum::variant_of(&_44);
                                                            match _233 as u32 {
                                                                1 => {
                                                                    _48 = rt::field::<_, *mut u8>(&_44, 1, 0);
                                                                    _52 = _48.cast::<T2_TrackId>().read();
                                                                    _51 = _2;
                                                                    _49 = f3_begin(_51, _52);
                                                                    _233 = rt::Enum::variant_of(&_49);
                                                                    match _233 as u32 {
                                                                        1 => {
                                                                            _53 = rt::field::<_, T0_GroupId>(&_49, 1, 8);
                                                                            _57 = _53;
                                                                            _58 = f128_new();
                                                                            _56 = T57_Written { f0: _57, f1: _58, f2: 0u32 };
                                                                            _55 = _3;
                                                                            _59 = f140_push(_55, _56);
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
                                                            _61 = f141_deref_mut(_62);
                                                            _60 = f142_last_mut(_61);
                                                            _233 = rt::Enum::variant_of(&_60);
                                                            match _233 as u32 {
                                                                1 => {
                                                                    _63 = rt::field::<_, *mut u8>(&_60, 1, 0);
                                                                    _67 = _63.cast::<T0_GroupId>().read();
                                                                    _232 = _29.f1;
                                                                    _230 = _29.f0;
                                                                    _68 = T1_RefSlice { f0: _230, f1: _232 };
                                                                    _66 = _2;
                                                                    _64 = f2_append(_66, _67, _68);
                                                                    _232 = _29.f1;
                                                                    _230 = _29.f0;
                                                                    _73 = T1_RefSlice { f0: _230, f1: _232 };
                                                                    _74 = _64 as usize;
                                                                    _72 = f137_payload(_73, _74);
                                                                    _232 = _72.f1;
                                                                    _230 = _72.f0;
                                                                    _71 = T1_RefSlice { f0: _230, f1: _232 };
                                                                    _70 = _63.wrapping_add(16);
                                                                    _75 = f143_extend_from_slice(_70, _71);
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
                                                            _77 = f141_deref_mut(_78);
                                                            _76 = f144_get_mut(_77, _28);
                                                            _233 = rt::Enum::variant_of(&_76);
                                                            match _233 as u32 {
                                                                1 => {
                                                                    _79 = rt::field::<_, *mut u8>(&_76, 1, 0);
                                                                    _83 = _79.cast::<T0_GroupId>().read();
                                                                    _232 = _29.f1;
                                                                    _230 = _29.f0;
                                                                    _84 = T1_RefSlice { f0: _230, f1: _232 };
                                                                    _82 = _2;
                                                                    _80 = f14_push(_82, _83, _84);
                                                                    if _80 {
                                                                        _232 = _29.f1;
                                                                        _230 = _29.f0;
                                                                        _87 = T1_RefSlice { f0: _230, f1: _232 };
                                                                        _86 = _79.wrapping_add(16);
                                                                        _88 = f143_extend_from_slice(_86, _87);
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
                                                            _90 = f145_deref(_91);
                                                            _89 = f146_last(_90);
                                                            _233 = rt::Enum::variant_of(&_89);
                                                            match _233 as u32 {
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
                                                            _98 = f145_deref(_99);
                                                            _97 = f147_get(_98, _28);
                                                            _233 = rt::Enum::variant_of(&_97);
                                                            match _233 as u32 {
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
                                                            _106 = f141_deref_mut(_107);
                                                            _105 = f144_get_mut(_106, _28);
                                                            _233 = rt::Enum::variant_of(&_105);
                                                            match _233 as u32 {
                                                                1 => {
                                                                    _108 = rt::field::<_, *mut u8>(&_105, 1, 0);
                                                                    _112 = _108.cast::<T0_GroupId>().read();
                                                                    _111 = _2;
                                                                    _109 = f13_pin(_111, _112);
                                                                    if _109 {
                                                                        _114 = _108.wrapping_add(rt::pick(28, 40)).cast::<u32>().read();
                                                                        _113 = f120_saturating_add(_114, 1u32);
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
                                                            _116 = f141_deref_mut(_117);
                                                            _115 = f144_get_mut(_116, _28);
                                                            _233 = rt::Enum::variant_of(&_115);
                                                            match _233 as u32 {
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
                                                            _127 = f108_saturating_add(_128, _129);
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
                                                            _137 = _2;
                                                            _138 = _3;
                                                            _139 = f148_forget_pins(_137, _138);
                                                            _30 = _132 as u64;
                                                            break 'b12;
                                                        }
                                                    }
                                                    14 => {
                                                        'b22: {
                                                            _141 = _28 > 13usize;
                                                            if _141 {
                                                            } else {
                                                                break 'b22;
                                                            }
                                                            _144 = _7;
                                                            _143 = f138_deref(_144);
                                                            _145 = rt::Int::rem(_28, 2usize);
                                                            _142 = f139_get(_143, _145);
                                                            _233 = rt::Enum::variant_of(&_142);
                                                            match _233 as u32 {
                                                                1 => {
                                                                    _146 = rt::field::<_, *mut u8>(&_142, 1, 0);
                                                                    _147 = _146.cast::<T2_TrackId>().read();
                                                                    _149 = _2;
                                                                    _150 = f5_close(_149, _147);
                                                                    _151 = _2;
                                                                    _152 = _3;
                                                                    _153 = f148_forget_pins(_151, _152);
                                                                    {
                                                                        let mut storage = core::mem::MaybeUninit::<T3_Option>::uninit();
                                                                        _155 = (&raw mut storage).cast::<u8>();
                                                                        _156 = _2;
                                                                        _157 = f3_begin(_156, _147);
                                                                        _155.cast::<T3_Option>().write(_157);
                                                                        _154 = _155;
                                                                        _148 = f149_is_none(_154);
                                                                    }
                                                                    'b23: {
                                                                        'b24: {
                                                                            _159 = _2;
                                                                            _158 = f12_open(_159);
                                                                            _233 = rt::Enum::variant_of(&_158);
                                                                            match _233 as u32 {
                                                                                1 => {
                                                                                }
                                                                                _ => {
                                                                                    break 'b24;
                                                                                }
                                                                            }
                                                                            _160 = rt::field::<_, T2_TrackId>(&_158, 1, 8);
                                                                            _161 = _7;
                                                                            _162 = f133_push(_161, _160);
                                                                            _166 = rt::Int::rem(_28, 2usize);
                                                                            _165 = _7;
                                                                            _167 = T58_Location::v0();
                                                                            _163 = f150_swap_remove(_165, _166, _167);
                                                                            break 'b23;
                                                                        }
                                                                    }
                                                                    _30 = _148 as u64;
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
                                                            _169 = _28 == 13usize;
                                                            if _169 {
                                                            } else {
                                                                break 'b25;
                                                            }
                                                            _170 = _2;
                                                            _171 = f17_trim(_170);
                                                            _30 = 0u64;
                                                            break 'b12;
                                                        }
                                                        'b26: {
                                                            _175 = _28 as u64;
                                                            _174 = rt::Int::mul(_175, 100u64);
                                                            _173 = _2;
                                                            _176 = f15_resize(_173, _174);
                                                            _30 = 0u64;
                                                            break 'b12;
                                                        }
                                                    }
                                                    _ => {
                                                    }
                                                }
                                                'b27: {
                                                    _179 = _3;
                                                    _178 = f145_deref(_179);
                                                    _177 = f147_get(_178, _28);
                                                    _233 = rt::Enum::variant_of(&_177);
                                                    match _233 as u32 {
                                                        1 => {
                                                            _180 = rt::field::<_, *mut u8>(&_177, 1, 0);
                                                            _182 = _2;
                                                            _183 = _180.cast::<T0_GroupId>().read();
                                                            _181 = f9_frame(_182, _183, 1u32);
                                                            _233 = rt::Enum::variant_of(&_181);
                                                            match _233 as u32 {
                                                                1 => {
                                                                    {
                                                                        let mut storage = core::mem::MaybeUninit::<T6_Frame>::uninit();
                                                                        _184 = (&raw mut storage).cast::<u8>();
                                                                        _185 = rt::field::<_, T6_Frame>(&_181, 1, 0);
                                                                        _184.cast::<T6_Frame>().write(_185);
                                                                        _190 = _184;
                                                                        _189 = f21_first(_190);
                                                                        _188 = _189 as u64;
                                                                        _187 = f151_wrapping_mul(_188, 1000u64);
                                                                        _193 = _184;
                                                                        _192 = f20_end(_193);
                                                                        _191 = _192 as u64;
                                                                        _186 = f152_wrapping_add(_187, _191);
                                                                        _194 = f151_wrapping_mul(_186, 2u64);
                                                                        _197 = _184;
                                                                        _196 = f22_is_finished(_197);
                                                                        _195 = _196 as u64;
                                                                        _30 = f152_wrapping_add(_194, _195);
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
                                            _199 = f153_fold(_4, _30);
                                            _201 = _2;
                                            _200 = f19_used(_201);
                                            _198 = f153_fold(_199, _200);
                                            _4 = _198;
                                            _204 = _4;
                                            _206 = _2;
                                            _205 = f10_kept(_206);
                                            _203 = f153_fold(_204, _205);
                                            _208 = _2;
                                            _207 = f1_allocated(_208);
                                            _202 = f153_fold(_203, _207);
                                            _4 = _202;
                                            _211 = _3;
                                            _210 = f154_len(_211);
                                            _209 = _210 > 15usize;
                                            if _209 {
                                                {
                                                    let mut storage = core::mem::MaybeUninit::<T57_Written>::uninit();
                                                    _212 = (&raw mut storage).cast::<u8>();
                                                    _213 = _3;
                                                    _214 = T58_Location::v0();
                                                    _215 = f155_swap_remove(_213, 0usize, _214);
                                                    _212.cast::<T57_Written>().write(_215);
                                                    _230 = _212;
                                                    _234 = f156_drop(_230);
                                                }
                                            }
                                            _218 = _3;
                                            _217 = f145_deref(_218);
                                            _216 = f157_iter(_217);
                                            'b28: {
                                                'b29: {
                                                    {
                                                        let mut storage = core::mem::MaybeUninit::<T59_Iter>::uninit();
                                                        _219 = (&raw mut storage).cast::<u8>();
                                                        _219.cast::<T59_Iter>().write(_216);
                                                        'b30: {
                                                            'l31: loop {
                                                                _221 = _219;
                                                                _220 = f158_next(_221);
                                                                _233 = rt::Enum::variant_of(&_220);
                                                                match _233 as u32 {
                                                                    1 => {
                                                                        _222 = rt::field::<_, *mut u8>(&_220, 1, 0);
                                                                        _225 = _2;
                                                                        _224 = f159_matches(_225, _222);
                                                                        _233 = rt::Enum::variant_of(&_224);
                                                                        match _233 as u32 {
                                                                            1 => {
                                                                                _226 = rt::field::<_, bool>(&_224, 1, 0);
                                                                                if _226 {
                                                                                    _223 = 1u64;
                                                                                } else {
                                                                                    _230 = _219;
                                                                                    _234 = f160_drop(_230);
                                                                                    _230 = _24;
                                                                                    _234 = f161_drop(_230);
                                                                                    _230 = _7;
                                                                                    _234 = f162_drop(_230);
                                                                                    _230 = _3;
                                                                                    _234 = f163_drop(_230);
                                                                                    _230 = _2;
                                                                                    _234 = f37_drop(_230);
                                                                                    return 0u64;
                                                                                }
                                                                            }
                                                                            0 => {
                                                                                _228 = _222.wrapping_add(rt::pick(28, 40)).cast::<u32>().read();
                                                                                _227 = _228 > 0u32;
                                                                                if _227 {
                                                                                    _230 = _219;
                                                                                    _234 = f160_drop(_230);
                                                                                    _230 = _24;
                                                                                    _234 = f161_drop(_230);
                                                                                    _230 = _7;
                                                                                    _234 = f162_drop(_230);
                                                                                    _230 = _3;
                                                                                    _234 = f163_drop(_230);
                                                                                    _230 = _2;
                                                                                    _234 = f37_drop(_230);
                                                                                    return 0u64;
                                                                                }
                                                                                _223 = 2u64;
                                                                            }
                                                                            _ => {
                                                                                rt::unreachable();
                                                                            }
                                                                        }
                                                                        _229 = f153_fold(_4, _223);
                                                                        _4 = _229;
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
                                                        _230 = _219;
                                                        _234 = f160_drop(_230);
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
                            _230 = _24;
                            _234 = f161_drop(_230);
                        }
                        break 'b8;
                    }
                }
                _1 = _4 | 1u64;
                _230 = _7;
                _234 = f162_drop(_230);
                _230 = _3;
                _234 = f163_drop(_230);
                _230 = _2;
                _234 = f37_drop(_230);
            }
        }
    }
    return _1;
}

/// `slab::cases::store_cases`
pub unsafe fn f36_store_cases(mut _0: T1_RefSlice) -> u64 {
    let mut _1: u64;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: u64;
    let mut _5: T1_RefSlice;
    let mut _6: T8_StreamSlab;
    let mut _7: T64_Vec;
    let mut _8: T56_Iter;
    let mut _9: *mut u8;
    let mut _10: T29_Option;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: usize;
    let mut _14: T1_RefSlice;
    let mut _15: u64;
    let mut _16: u8;
    let mut _17: u8;
    let mut _18: T1_RefSlice;
    let mut _19: *mut u8;
    let mut _20: T1_RefSlice;
    let mut _21: usize;
    let mut _22: usize;
    let mut _23: T47_generated_5515cc7a453fbe40;
    let mut _24: T1_RefSlice;
    let mut _25: usize;
    let mut _26: u8;
    let mut _27: u8;
    let mut _28: u8;
    let mut _29: T24_Option;
    let mut _31: *mut u8;
    let mut _32: T1_RefSlice;
    let mut _33: *mut u8;
    let mut _34: T25_SliceRef;
    let mut _35: u32;
    let mut _36: *mut u8;
    let mut _38: *mut u8;
    let mut _39: T66_Held;
    let mut _40: T25_SliceRef;
    let mut _41: T49_Vec;
    let mut _42: T1_RefSlice;
    let mut _43: T1_RefSlice;
    let mut _44: T1_RefSlice;
    let mut _45: usize;
    let mut _46: ();
    let mut _47: T24_Option;
    let mut _49: *mut u8;
    let mut _50: T1_RefSlice;
    let mut _51: T25_SliceRef;
    let mut _53: *mut u8;
    let mut _54: T66_Held;
    let mut _55: T25_SliceRef;
    let mut _56: T49_Vec;
    let mut _57: T1_RefSlice;
    let mut _58: ();
    let mut _59: T29_Option;
    let mut _60: T69_MutSlice;
    let mut _61: *mut u8;
    let mut _62: *mut u8;
    let mut _63: u32;
    let mut _65: *mut u8;
    let mut _66: *mut u8;
    let mut _67: T1_RefSlice;
    let mut _69: *mut u8;
    let mut _70: T1_RefSlice;
    let mut _71: T1_RefSlice;
    let mut _72: T1_RefSlice;
    let mut _73: usize;
    let mut _74: ();
    let mut _75: T29_Option;
    let mut _76: T68_RefSlice;
    let mut _77: *mut u8;
    let mut _78: *mut u8;
    let mut _79: usize;
    let mut _80: *mut u8;
    let mut _81: usize;
    let mut _82: *mut u8;
    let mut _83: T1_RefSlice;
    let mut _84: *mut u8;
    let mut _85: T1_RefSlice;
    let mut _86: *mut u8;
    let mut _87: T47_generated_5515cc7a453fbe40;
    let mut _88: T49_Vec;
    let mut _89: T24_Option;
    let mut _91: *mut u8;
    let mut _92: *mut u8;
    let mut _93: u32;
    let mut _94: u32;
    let mut _95: usize;
    let mut _96: *mut u8;
    let mut _97: T25_SliceRef;
    let mut _99: *mut u8;
    let mut _100: T66_Held;
    let mut _101: ();
    let mut _102: T49_Vec;
    let mut _103: T29_Option;
    let mut _104: T68_RefSlice;
    let mut _105: *mut u8;
    let mut _106: *mut u8;
    let mut _107: bool;
    let mut _108: *mut u8;
    let mut _109: *mut u8;
    let mut _111: *mut u8;
    let mut _112: *mut u8;
    let mut _113: u32;
    let mut _114: *mut u8;
    let mut _115: T24_Option;
    let mut _116: T26_Option;
    let mut _118: *mut u8;
    let mut _119: u32;
    let mut _120: T27_MutSlice;
    let mut _121: usize;
    let mut _122: usize;
    let mut _123: T1_RefSlice;
    let mut _124: usize;
    let mut _125: *mut u8;
    let mut _126: T27_MutSlice;
    let mut _128: T27_MutSlice;
    let mut _129: T1_RefSlice;
    let mut _130: *mut u8;
    let mut _131: ();
    let mut _132: T51_generated_5515cc7a453fbe40;
    let mut _133: T47_generated_5515cc7a453fbe40;
    let mut _134: T58_Location;
    let mut _135: T24_Option;
    let mut _137: *mut u8;
    let mut _138: u32;
    let mut _139: T25_SliceRef;
    let mut _141: *mut u8;
    let mut _142: T66_Held;
    let mut _143: T25_SliceRef;
    let mut _144: T49_Vec;
    let mut _145: T1_RefSlice;
    let mut _146: T1_RefSlice;
    let mut _147: T1_RefSlice;
    let mut _148: ();
    let mut _150: bool;
    let mut _151: *mut u8;
    let mut _152: ();
    let mut _153: bool;
    let mut _154: usize;
    let mut _155: *mut u8;
    let mut _157: *mut u8;
    let mut _158: T25_SliceRef;
    let mut _159: *mut u8;
    let mut _160: *mut u8;
    let mut _161: ();
    let mut _162: T58_Location;
    let mut _163: T66_Held;
    let mut _164: bool;
    let mut _165: usize;
    let mut _166: *mut u8;
    let mut _168: *mut u8;
    let mut _169: T25_SliceRef;
    let mut _170: *mut u8;
    let mut _171: *mut u8;
    let mut _172: ();
    let mut _173: T58_Location;
    let mut _174: T66_Held;
    let mut _175: u64;
    let mut _176: u64;
    let mut _177: u64;
    let mut _178: *mut u8;
    let mut _179: T67_Iter;
    let mut _180: T68_RefSlice;
    let mut _181: *mut u8;
    let mut _182: *mut u8;
    let mut _183: T29_Option;
    let mut _184: *mut u8;
    let mut _185: *mut u8;
    let mut _186: T4_Option;
    let mut _187: *mut u8;
    let mut _188: *mut u8;
    let mut _189: *mut u8;
    let mut _190: T1_RefSlice;
    let mut _191: bool;
    let mut _192: bool;
    let mut _193: *mut u8;
    let mut _194: *mut u8;
    let mut _195: *mut u8;
    let mut _196: *mut u8;
    let mut _197: T1_RefSlice;
    let mut _198: u64;
    let mut _199: u64;
    let mut _200: T1_RefSlice;
    let mut _201: bool;
    let mut _202: *mut u8;
    let mut _204: usize;
    let mut _205: u32;
    let mut _206: ();
    {
        let mut storage = core::mem::MaybeUninit::<T8_StreamSlab>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T64_Vec>::uninit();
            _3 = (&raw mut storage).cast::<u8>();
            _6 = f29_new(64u32, 4u32);
            _2.cast::<T8_StreamSlab>().write(_6);
            _7 = f164_new();
            _3.cast::<T64_Vec>().write(_7);
            _4 = 14695981039346656037u64;
            _5 = _0;
            _8 = f134_iter(_0);
            'b0: {
                'b1: {
                    {
                        let mut storage = core::mem::MaybeUninit::<T56_Iter>::uninit();
                        _9 = (&raw mut storage).cast::<u8>();
                        _9.cast::<T56_Iter>().write(_8);
                        'b2: {
                            'l3: loop {
                                _11 = _9;
                                _10 = f135_next(_11);
                                _205 = rt::Enum::variant_of(&_10);
                                match _205 as u32 {
                                    1 => {
                                        _12 = rt::field::<_, *mut u8>(&_10, 1, 0);
                                        _17 = _12.read();
                                        _16 = rt::Int::div(_17, 8u8);
                                        _13 = _16 as usize;
                                        {
                                            let mut storage = core::mem::MaybeUninit::<T47_generated_5515cc7a453fbe40>::uninit();
                                            _19 = (&raw mut storage).cast::<u8>();
                                            _20 = _5;
                                            _22 = f94_len(_5);
                                            _21 = f136_min(_22, 1usize);
                                            _23 = f117_split_at(_20, _21);
                                            _19.cast::<T47_generated_5515cc7a453fbe40>().write(_23);
                                            _204 = _19.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
                                            _202 = rt::non_null(_19.wrapping_add(rt::pick(8, 16)).cast::<*mut u8>().read());
                                            _18 = T1_RefSlice { f0: _202, f1: _204 };
                                            _5 = _18;
                                        }
                                        _204 = _5.f1;
                                        _202 = _5.f0;
                                        _24 = T1_RefSlice { f0: _202, f1: _204 };
                                        _25 = rt::Int::mul(_13, 3usize);
                                        _14 = f137_payload(_24, _25);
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
                                                                    let mut storage = core::mem::MaybeUninit::<T25_SliceRef>::uninit();
                                                                    _33 = (&raw mut storage).cast::<u8>();
                                                                    _34 = rt::field::<_, T25_SliceRef>(&_29, 1, 4);
                                                                    _33.cast::<T25_SliceRef>().write(_34);
                                                                    _36 = _33;
                                                                    _35 = f23_len(_36);
                                                                    _40 = _33.cast::<T25_SliceRef>().read();
                                                                    _204 = _14.f1;
                                                                    _202 = _14.f0;
                                                                    _44 = T1_RefSlice { f0: _202, f1: _204 };
                                                                    _45 = _35 as usize;
                                                                    _43 = f137_payload(_44, _45);
                                                                    _204 = _43.f1;
                                                                    _202 = _43.f0;
                                                                    _42 = T1_RefSlice { f0: _202, f1: _204 };
                                                                    _41 = f165_copy(_42);
                                                                    _39 = T66_Held { f0: _40, f1: _41 };
                                                                    _38 = _3;
                                                                    _46 = f166_push(_38, _39);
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
                                                                _51 = rt::field::<_, T25_SliceRef>(&_47, 1, 4);
                                                                _55 = _51;
                                                                _204 = _14.f1;
                                                                _202 = _14.f0;
                                                                _57 = T1_RefSlice { f0: _202, f1: _204 };
                                                                _56 = f165_copy(_57);
                                                                _54 = T66_Held { f0: _55, f1: _56 };
                                                                _53 = _3;
                                                                _58 = f166_push(_53, _54);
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
                                                        _60 = f167_deref_mut(_61);
                                                        _59 = f168_last_mut(_60);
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
                                                                _71 = f137_payload(_72, _73);
                                                                _204 = _71.f1;
                                                                _202 = _71.f0;
                                                                _70 = T1_RefSlice { f0: _202, f1: _204 };
                                                                _69 = _62.wrapping_add(rt::pick(12, 16));
                                                                _74 = f143_extend_from_slice(_69, _70);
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
                                                        _76 = f169_deref(_77);
                                                        _75 = f170_get(_76, _13);
                                                        _205 = rt::Enum::variant_of(&_75);
                                                        match _205 as u32 {
                                                            1 => {
                                                                _78 = rt::field::<_, *mut u8>(&_75, 1, 0);
                                                                {
                                                                    let mut storage = core::mem::MaybeUninit::<T49_Vec>::uninit();
                                                                    _80 = (&raw mut storage).cast::<u8>();
                                                                    _201 = false;
                                                                    _82 = _78.wrapping_add(rt::pick(12, 16));
                                                                    _81 = f107_len(_82);
                                                                    _79 = f136_min(_13, _81);
                                                                    {
                                                                        let mut storage = core::mem::MaybeUninit::<T47_generated_5515cc7a453fbe40>::uninit();
                                                                        _84 = (&raw mut storage).cast::<u8>();
                                                                        _86 = _78.wrapping_add(rt::pick(12, 16));
                                                                        _85 = f116_as_slice(_86);
                                                                        _87 = f117_split_at(_85, _79);
                                                                        _84.cast::<T47_generated_5515cc7a453fbe40>().write(_87);
                                                                        _204 = _84.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
                                                                        _202 = rt::non_null(_84.wrapping_add(rt::pick(8, 16)).cast::<*mut u8>().read());
                                                                        _83 = T1_RefSlice { f0: _202, f1: _204 };
                                                                        _88 = f165_copy(_83);
                                                                        _80.cast::<T49_Vec>().write(_88);
                                                                        _201 = true;
                                                                    }
                                                                    _92 = _78;
                                                                    _93 = f171_short(_79);
                                                                    _96 = _80;
                                                                    _95 = f107_len(_96);
                                                                    _94 = f171_short(_95);
                                                                    _91 = _2;
                                                                    _89 = f32_slice(_91, _92, _93, _94);
                                                                    _205 = rt::Enum::variant_of(&_89);
                                                                    match _205 as u32 {
                                                                        1 => {
                                                                            _97 = rt::field::<_, T25_SliceRef>(&_89, 1, 4);
                                                                            _102 = _80.cast::<T49_Vec>().read();
                                                                            _201 = false;
                                                                            _100 = T66_Held { f0: _97, f1: _102 };
                                                                            _99 = _3;
                                                                            _101 = f166_push(_99, _100);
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
                                                                _104 = f169_deref(_105);
                                                                _103 = f172_first(_104);
                                                                _205 = rt::Enum::variant_of(&_103);
                                                                match _205 as u32 {
                                                                    1 => {
                                                                        _106 = rt::field::<_, *mut u8>(&_103, 1, 0);
                                                                        {
                                                                            let mut storage = core::mem::MaybeUninit::<T24_Option>::uninit();
                                                                            _109 = (&raw mut storage).cast::<u8>();
                                                                            _112 = _106;
                                                                            _114 = _106;
                                                                            _113 = f23_len(_114);
                                                                            _111 = _2;
                                                                            _115 = f32_slice(_111, _112, 1u32, _113);
                                                                            _109.cast::<T24_Option>().write(_115);
                                                                            _108 = _109;
                                                                            _107 = f173_is_some(_108);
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
                                                                _120 = rt::field::<_, T27_MutSlice>(&_116, 1, 0);
                                                                _204 = _120.f1;
                                                                _202 = _120.f0;
                                                                _123 = T1_RefSlice { f0: _202, f1: _204 };
                                                                _122 = f94_len(_123);
                                                                _124 = f94_len(_14);
                                                                _121 = f136_min(_122, _124);
                                                                {
                                                                    let mut storage = core::mem::MaybeUninit::<T51_generated_5515cc7a453fbe40>::uninit();
                                                                    _125 = (&raw mut storage).cast::<u8>();
                                                                    {
                                                                        let mut storage = core::mem::MaybeUninit::<T47_generated_5515cc7a453fbe40>::uninit();
                                                                        _130 = (&raw mut storage).cast::<u8>();
                                                                        _204 = _120.f1;
                                                                        _202 = _120.f0;
                                                                        _126 = T27_MutSlice { f0: _202, f1: _204 };
                                                                        _132 = f124_split_at_mut(_126, _121);
                                                                        _125.cast::<T51_generated_5515cc7a453fbe40>().write(_132);
                                                                        _133 = f117_split_at(_14, _121);
                                                                        _130.cast::<T47_generated_5515cc7a453fbe40>().write(_133);
                                                                        _204 = _130.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
                                                                        _202 = rt::non_null(_130.cast::<*mut u8>().read());
                                                                        _129 = T1_RefSlice { f0: _202, f1: _204 };
                                                                        _204 = _125.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
                                                                        _202 = rt::non_null(_125.cast::<*mut u8>().read());
                                                                        _128 = T27_MutSlice { f0: _202, f1: _204 };
                                                                        _134 = T58_Location::v0();
                                                                        _131 = f174_copy_from_slice(_128, _129, _134);
                                                                    }
                                                                }
                                                                _138 = f171_short(_121);
                                                                _137 = _2;
                                                                _135 = f30_publish(_137, _138);
                                                                _205 = rt::Enum::variant_of(&_135);
                                                                match _205 as u32 {
                                                                    1 => {
                                                                        _139 = rt::field::<_, T25_SliceRef>(&_135, 1, 4);
                                                                        _143 = _139;
                                                                        _204 = _14.f1;
                                                                        _202 = _14.f0;
                                                                        _147 = T1_RefSlice { f0: _202, f1: _204 };
                                                                        _146 = f137_payload(_147, _121);
                                                                        _204 = _146.f1;
                                                                        _202 = _146.f0;
                                                                        _145 = T1_RefSlice { f0: _202, f1: _204 };
                                                                        _144 = f165_copy(_145);
                                                                        _142 = T66_Held { f0: _143, f1: _144 };
                                                                        _141 = _3;
                                                                        _148 = f166_push(_141, _142);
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
                                                _154 = f175_len(_155);
                                                _153 = _13 < _154;
                                                if _153 {
                                                    {
                                                        let mut storage = core::mem::MaybeUninit::<T66_Held>::uninit();
                                                        _159 = (&raw mut storage).cast::<u8>();
                                                        _160 = _3;
                                                        _162 = T58_Location::v0();
                                                        _163 = f176_swap_remove(_160, _13, _162);
                                                        _159.cast::<T66_Held>().write(_163);
                                                        _158 = _159.cast::<T25_SliceRef>().read();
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
                                        _165 = f175_len(_166);
                                        _164 = _165 > 12usize;
                                        if _164 {
                                            {
                                                let mut storage = core::mem::MaybeUninit::<T66_Held>::uninit();
                                                _170 = (&raw mut storage).cast::<u8>();
                                                _171 = _3;
                                                _173 = T58_Location::v0();
                                                _174 = f176_swap_remove(_171, 0usize, _173);
                                                _170.cast::<T66_Held>().write(_174);
                                                _169 = _170.cast::<T25_SliceRef>().read();
                                                _168 = _2;
                                                _172 = f31_release(_168, _169);
                                                _202 = _170.wrapping_add(rt::pick(12, 16));
                                                _206 = f129_drop(_202);
                                            }
                                        }
                                        _176 = f153_fold(_4, _15);
                                        _178 = _2;
                                        _177 = f24_allocated(_178);
                                        _175 = f153_fold(_176, _177);
                                        _4 = _175;
                                        _181 = _3;
                                        _180 = f169_deref(_181);
                                        _179 = f177_iter(_180);
                                        'b12: {
                                            'b13: {
                                                {
                                                    let mut storage = core::mem::MaybeUninit::<T67_Iter>::uninit();
                                                    _182 = (&raw mut storage).cast::<u8>();
                                                    _182.cast::<T67_Iter>().write(_179);
                                                    'b14: {
                                                        'l15: loop {
                                                            _184 = _182;
                                                            _183 = f178_next(_184);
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
                                                                                    _197 = f116_as_slice(_196);
                                                                                    _195.cast::<T1_RefSlice>().write(_197);
                                                                                    _194 = _195;
                                                                                    _192 = f179_eq(_193, _194);
                                                                                    _191 = !_192;
                                                                                }
                                                                                if _191 {
                                                                                    _202 = _182;
                                                                                    _206 = f180_drop(_202);
                                                                                    _202 = _9;
                                                                                    _206 = f161_drop(_202);
                                                                                    _202 = _3;
                                                                                    _206 = f181_drop(_202);
                                                                                    _202 = _2;
                                                                                    _206 = f39_drop(_202);
                                                                                    return 0u64;
                                                                                }
                                                                                _199 = _4;
                                                                                _204 = _189.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
                                                                                _202 = rt::non_null(_189.cast::<*mut u8>().read());
                                                                                _200 = T1_RefSlice { f0: _202, f1: _204 };
                                                                                _198 = f182_fold_all(_199, _200);
                                                                                _4 = _198;
                                                                            }
                                                                        }
                                                                        0 => {
                                                                            _202 = _182;
                                                                            _206 = f180_drop(_202);
                                                                            _202 = _9;
                                                                            _206 = f161_drop(_202);
                                                                            _202 = _3;
                                                                            _206 = f181_drop(_202);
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
                                                    _206 = f180_drop(_202);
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
                        _206 = f161_drop(_202);
                    }
                    break 'b0;
                }
            }
            _1 = _4 | 1u64;
            _202 = _3;
            _206 = f181_drop(_202);
            _202 = _2;
            _206 = f39_drop(_202);
        }
    }
    return _1;
}

/// `slab::cache::Cache::impl-Drop::drop`
#[inline]
pub unsafe fn f37_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f39_drop(_1);
    _1 = _0.wrapping_add(rt::pick(64, 112));
    _5 = f183_drop(_1);
    _1 = _0.wrapping_add(rt::pick(176, 240));
    _5 = f184_drop(_1);
    _1 = _0.wrapping_add(rt::pick(188, 264));
    _5 = f125_drop(_1);
    return ();
}

/// `slab::store::SliceRef::impl-Drop::drop`
#[inline]
pub unsafe fn f38_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `slab::store::StreamSlab::impl-Drop::drop`
#[inline]
pub unsafe fn f39_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f185_drop(_1);
    _1 = _0.wrapping_add(rt::pick(12, 24));
    _5 = f125_drop(_1);
    return ();
}

/// `slab::arena::impl-Arena::advance`
pub unsafe fn f40_advance(mut _0: *mut u8, mut _1: u64) -> () {
    let mut _2: *mut u8;
    let mut _3: ();
    _2 = _0.wrapping_add(rt::pick(32, 48));
    _3 = f186_advance(_2, _1);
    return ();
}

/// `core::slice::ends::impl-RefSlice-a-T::is_empty<u8>`
#[inline]
pub unsafe fn f41_is_empty(mut _0: T1_RefSlice) -> bool {
    let mut _1: bool;
    let mut _2: usize;
    _2 = f94_len(_0);
    _1 = _2 == 0usize;
    return _1;
}

/// `slab::store::impl-StreamSlab::fits`
pub unsafe fn f42_fits(mut _0: *mut u8, mut _1: usize) -> bool {
    let mut _2: bool;
    let mut _3: usize;
    let mut _4: u32;
    _4 = _0.wrapping_add(rt::pick(52, 88)).cast::<u32>().read();
    _3 = _4 as usize;
    _2 = _1 <= _3;
    return _2;
}

/// `slab::cache::impl-Cache::try_append`
pub unsafe fn f43_try_append(mut _0: *mut u8, mut _1: T0_GroupId, mut _2: T1_RefSlice) -> u32 {
    let mut _3: u32;
    let mut _4: *mut u8;
    let mut _5: T70_Written;
    let mut _6: T29_Option;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _10: *mut u8;
    let mut _11: T1_RefSlice;
    let mut _12: bool;
    let mut _13: u32;
    let mut _15: *mut u8;
    let mut _16: T0_GroupId;
    let mut _17: u64;
    let mut _18: ();
    let mut _19: *mut u8;
    let mut _21: usize;
    let mut _22: u32;
    'b0: {
        'b1: {
            _7 = _0.wrapping_add(rt::pick(64, 112));
            _6 = f77_frames_mut(_7, _1);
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
    _5 = f187_write(_8, _10, _11);
    _13 = _5.f0;
    _12 = _13 > 0u32;
    if _12 {
        _16 = _1;
        _17 = _5.f1;
        _15 = _0;
        _18 = f80_grew(_15, _16, _17);
    }
    _3 = _5.f0;
    return _3;
}

/// `slab::cache::impl-Cache::make_room`
pub unsafe fn f44_make_room(mut _0: *mut u8, mut _1: T0_GroupId) -> () {
    let mut _2: *mut u8;
    let mut _3: bool;
    let mut _4: u32;
    let mut _5: *mut u8;
    let mut _6: u32;
    let mut _7: *mut u8;
    let mut _8: u32;
    let mut _9: *mut u8;
    let mut _10: u32;
    let mut _11: *mut u8;
    let mut _12: T71_Vec;
    let mut _13: u32;
    let mut _14: u32;
    let mut _15: u32;
    let mut _16: *mut u8;
    let mut _17: u32;
    let mut _18: u32;
    let mut _19: u32;
    let mut _20: u32;
    let mut _21: u32;
    let mut _22: u32;
    let mut _23: bool;
    let mut _24: u32;
    let mut _25: u32;
    let mut _26: bool;
    let mut _27: bool;
    let mut _28: *mut u8;
    let mut _29: u32;
    let mut _30: u32;
    let mut _31: u32;
    let mut _32: *mut u8;
    let mut _33: u32;
    let mut _34: bool;
    let mut _35: u32;
    let mut _36: u32;
    let mut _37: bool;
    let mut _38: *mut u8;
    let mut _39: *mut u8;
    let mut _40: u64;
    let mut _41: *mut u8;
    let mut _43: *mut u8;
    let mut _44: u32;
    let mut _45: u32;
    let mut _46: u32;
    let mut _47: u32;
    let mut _48: *mut u8;
    let mut _49: ();
    let mut _50: *mut u8;
    let mut _54: ();
    {
        let mut storage = core::mem::MaybeUninit::<T0_GroupId>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<T0_GroupId>().write(_1);
        _5 = _0;
        _4 = f188_in_use(_5);
        _6 = _0.wrapping_add(rt::pick(208, 296)).cast::<u32>().read();
        _3 = _4 >= _6;
        if _3 {
            {
                let mut storage = core::mem::MaybeUninit::<T71_Vec>::uninit();
                _7 = (&raw mut storage).cast::<u8>();
                _9 = _0;
                _11 = _2;
                _10 = f69_slot(_11);
                _12 = f189_tenants(_9, _10);
                _7.cast::<T71_Vec>().write(_12);
                _16 = _0;
                _15 = f188_in_use(_16);
                _19 = _0.wrapping_add(rt::pick(208, 296)).cast::<u32>().read();
                _14 = f102_saturating_sub(_15, _19);
                _18 = _0.wrapping_add(rt::pick(208, 296)).cast::<u32>().read();
                _17 = rt::Int::div(_18, 16u32);
                _13 = f120_saturating_add(_14, _17);
                _8 = f120_saturating_add(_13, 1u32);
                _20 = 0u32;
                'b0: {
                    'b1: {
                        _21 = _20;
                        'b2: {
                            'b3: {
                                _22 = _8;
                                'b4: {
                                    'l5: loop {
                                        _23 = _21 < _22;
                                        if _23 {
                                            _24 = _21;
                                            _25 = _21.wrapping_add(1u32);
                                            _21 = _25;
                                            _28 = _7;
                                            _27 = f190_mark_oldest(_28);
                                            _26 = !_27;
                                            if _26 {
                                                break 'b4;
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
                _29 = 0u32;
                'b6: {
                    'b7: {
                        _30 = _29;
                        _32 = _0.wrapping_add(rt::pick(64, 112));
                        _31 = f73_slots(_32);
                        'b8: {
                            'b9: {
                                _33 = _31;
                                'b10: {
                                    'l11: loop {
                                        _34 = _30 < _33;
                                        if _34 {
                                            _35 = _30;
                                            _36 = _30.wrapping_add(1u32);
                                            _30 = _36;
                                            _38 = _0;
                                            _39 = _7;
                                            _37 = f191_is_marked(_38, _35, _39);
                                            if _37 {
                                                _41 = _0;
                                                _40 = f70_evict(_41, _35);
                                            }
                                        } else {
                                            break 'b10;
                                        }
                                    }
                                }
                                break 'b8;
                            }
                        }
                        break 'b6;
                    }
                }
                _50 = _7;
                _54 = f192_drop(_50);
            }
        }
        _45 = _0.wrapping_add(rt::pick(208, 296)).cast::<u32>().read();
        _48 = _0;
        _47 = f188_in_use(_48);
        _46 = f120_saturating_add(_47, 1u32);
        _44 = f193_max(_45, _46);
        _43 = _0;
        _49 = f45_set_limit(_43, _44);
        return ();
    }
    rt::unreachable()
}

/// `slab::store::impl-StreamSlab::set_limit`
pub unsafe fn f45_set_limit(mut _0: *mut u8, mut _1: u32) -> () {
    _0.wrapping_add(rt::pick(56, 92)).cast::<u32>().write(_1);
    return ();
}

/// `alloc::vec::impl-DerefSlice-for-Vec-T-A::deref<slab::cache::Track, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f46_deref(mut _0: *mut u8) -> T30_RefSlice {
    let mut _1: T30_RefSlice;
    let mut _2: T30_RefSlice;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T30_RefSlice;
    let mut _6: T30_RefSlice;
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
    _6 = f194_from_raw_parts(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T30_RefSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T30_RefSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T30_RefSlice { f0: _10, f1: _12 };
    return _1;
}

/// `core::slice::impl-RefSlice-a-T::get<slab::cache::Track, usize, impl core::slice::index::impl-SliceIndex-a-T-for-usize<slab::cache::Track>>`
#[inline]
pub unsafe fn f47_get(mut _0: T30_RefSlice, mut _1: usize) -> T29_Option {
    let mut _2: T29_Option;
    let mut _3: usize;
    let mut _4: T30_RefSlice;
    let mut _5: *mut u8;
    let mut _7: usize;
    _3 = _1;
    _7 = _0.f1;
    _5 = _0.f0;
    _4 = T30_RefSlice { f0: _5, f1: _7 };
    _2 = f195_get(_3, _4);
    return _2;
}

/// `slab::arena::impl-Arena::overhead`
pub unsafe fn f48_overhead() -> u64 {
    let mut _0: u64;
    _0 = 96u64;
    return _0;
}

/// `slab::arena::impl-Arena::pool`
pub unsafe fn f49_pool(mut _0: *mut u8) -> *mut u8 {
    let mut _1: *mut u8;
    _1 = _0.wrapping_add(rt::pick(32, 48));
    return _1;
}

/// `slab::policy::impl-Pool::stamp`
pub unsafe fn f50_stamp(mut _0: *mut u8, mut _1: u64) -> u64 {
    let mut _2: u64;
    let mut _3: u64;
    let mut _4: u64;
    _4 = _0.wrapping_add(48).cast::<u64>().read();
    _3 = f75_saturating_mul(_4, 4u64);
    _2 = f108_saturating_add(_3, _1);
    return _2;
}

/// `slab::arena::impl-Arena::begin`
pub unsafe fn f51_begin(mut _0: *mut u8, mut _1: T28_Meta) -> T3_Option {
    let mut _2: *mut u8;
    let mut _3: T3_Option;
    let mut _4: u64;
    let mut _5: u64;
    let mut _6: *mut u8;
    let mut _7: T77_Weight;
    let mut _8: u32;
    let mut _9: T41_Option;
    let mut _10: u64;
    let mut _11: T3_Option;
    let mut _12: T28_Meta;
    let mut _13: T74_Frames;
    let mut _14: T75_Vec;
    let mut _15: T12_Vec;
    let mut _16: T73_Group;
    let mut _17: T14_Option;
    let mut _18: *mut u8;
    let mut _19: u32;
    let mut _20: T29_Option;
    let mut _21: T78_MutSlice;
    let mut _22: *mut u8;
    let mut _23: usize;
    let mut _24: *mut u8;
    let mut _25: bool;
    let mut _26: bool;
    let mut _27: bool;
    let mut _28: *mut u8;
    let mut _29: bool;
    let mut _30: bool;
    let mut _32: *mut u8;
    let mut _33: T77_Weight;
    let mut _34: T77_Weight;
    let mut _35: *mut u8;
    let mut _36: T3_Option;
    let mut _37: T73_Group;
    let mut _38: T3_Option;
    let mut _39: T0_GroupId;
    let mut _40: T14_Option;
    let mut _41: T36_Result;
    let mut _42: usize;
    let mut _43: *mut u8;
    let mut _44: u32;
    let mut _45: T3_Option;
    let mut _46: bool;
    let mut _47: bool;
    let mut _49: *mut u8;
    let mut _50: T77_Weight;
    let mut _51: T77_Weight;
    let mut _52: *mut u8;
    let mut _53: T3_Option;
    let mut _54: *mut u8;
    let mut _55: ();
    let mut _56: T73_Group;
    let mut _57: T0_GroupId;
    let mut _58: *mut u8;
    let mut _61: u32;
    let mut _62: ();
    {
        let mut storage = core::mem::MaybeUninit::<T28_Meta>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<T28_Meta>().write(_1);
        {
            let mut storage = core::mem::MaybeUninit::<T73_Group>::uninit();
            _6 = (&raw mut storage).cast::<u8>();
            _4 = _0.wrapping_add(rt::pick(96, 112)).cast::<u64>().read();
            _9 = f88_checked_add(_4, 1u64);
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
            _12 = _2.cast::<T28_Meta>().read();
            _14 = f196_new();
            _15 = f87_new();
            _13 = T74_Frames { f0: _14, f1: _15 };
            _16 = T73_Group { f0: _4, f1: true, f2: _12, f3: _13 };
            _6.cast::<T73_Group>().write(_16);
            _7 = T77_Weight { f0: 0u64, f1: 0u64, f2: 0u64, f3: 0u64 };
            'b0: {
                'b1: {
                    _18 = _0.wrapping_add(rt::pick(12, 24));
                    _17 = f89_pop(_18);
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
                            _21 = f197_deref_mut(_22);
                            _23 = _19 as usize;
                            _20 = f198_get_mut(_21, _23);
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
                                    _26 = f199_is_empty(_28);
                                    if _26 {
                                    } else {
                                        break 'b5;
                                    }
                                    _33 = _7;
                                    _35 = _2;
                                    _34 = f200_weight(_35);
                                    _32 = _0.wrapping_add(rt::pick(32, 48));
                                    _30 = f201_change(_32, _33, _34);
                                    _29 = !_30;
                                    if _29 {
                                        _36 = T3_Option::v0();
                                        _58 = _6;
                                        _62 = f202_drop(_58);
                                        return _36;
                                    }
                                    _37 = _6.cast::<T73_Group>().read();
                                    _58 = _24;
                                    _62 = f202_drop(_58);
                                    _58.cast::<T73_Group>().write(_37);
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
            _42 = f203_len(_43);
            _41 = f79_try_from(_42);
            _40 = f83_ok(_41);
            _61 = rt::Enum::variant_of(&_40);
            match _61 as u32 {
                1 => {
                    _44 = rt::field::<_, u32>(&_40, 1, 4);
                    _8 = _44;
                }
                0 => {
                    _45 = T3_Option::v0();
                    _58 = _6;
                    _62 = f202_drop(_58);
                    return _45;
                }
                _ => {
                    rt::unreachable();
                }
            }
            _50 = _7;
            _52 = _2;
            _51 = f200_weight(_52);
            _49 = _0.wrapping_add(rt::pick(32, 48));
            _47 = f201_change(_49, _50, _51);
            _46 = !_47;
            if _46 {
                _53 = T3_Option::v0();
                _58 = _6;
                _62 = f202_drop(_58);
                return _53;
            }
            _54 = _0;
            _56 = _6.cast::<T73_Group>().read();
            _55 = f204_push(_54, _56);
            _0.wrapping_add(rt::pick(96, 112)).cast::<u64>().write(_5);
            _57 = T0_GroupId { f0: _8, f1: _4 };
            _3 = T3_Option::v1(_57);
        }
        return _3;
    }
    rt::unreachable()
}

/// `alloc::vec::impl-DerefSliceMut-for-Vec-T-A::deref_mut<slab::cache::Track, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f52_deref_mut(mut _0: *mut u8) -> T31_MutSlice {
    let mut _1: T31_MutSlice;
    let mut _2: T31_MutSlice;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T31_MutSlice;
    let mut _6: T31_MutSlice;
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
    _6 = f205_from_raw_parts_mut(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T31_MutSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T31_MutSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T31_MutSlice { f0: _10, f1: _12 };
    return _1;
}

/// `core::slice::impl-MutSlice-a-T::get_mut<slab::cache::Track, usize, impl core::slice::index::impl-SliceIndex-a-mut-T-for-usize<slab::cache::Track>>`
#[inline]
pub unsafe fn f53_get_mut(mut _0: T31_MutSlice, mut _1: usize) -> T29_Option {
    let mut _2: T29_Option;
    let mut _3: usize;
    let mut _4: T31_MutSlice;
    let mut _5: *mut u8;
    let mut _7: usize;
    _3 = _1;
    _7 = _0.f1;
    _5 = _0.f0;
    _4 = T31_MutSlice { f0: _5, f1: _7 };
    _2 = f206_get(_3, _4);
    return _2;
}

/// `core::option::impl-Option-T::replace<slab::arena::GroupId>`
#[inline]
pub unsafe fn f54_replace(mut _0: *mut u8, mut _1: T0_GroupId) -> T3_Option {
    let mut _2: T3_Option;
    let mut _4: *mut u8;
    let mut _5: T3_Option;
    _5 = T3_Option::v1(_1);
    _4 = _0;
    _2 = f207_replace(_4, _5);
    return _2;
}

/// `std::collections::vec_deque::impl-VecDeque-T::push_back<slab::arena::GroupId>`
#[inline]
pub unsafe fn f55_push_back(mut _0: *mut u8, mut _1: T0_GroupId) -> () {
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
    _6 = f208_make_room(_3, _4, _5, 1usize);
    _8 = _0;
    _7 = f209_capacity(_8);
    _9 = _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _10 = _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
    _2 = f210_position(_7, _9, _10);
    _11 = _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
    _12 = rt::Int::add(_11, 1usize);
    _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().write(_12);
    _13 = _0;
    _14 = f211_put(_13, _2, _1);
    return ();
}

/// `slab::arena::impl-Arena::meta`
pub unsafe fn f56_meta(mut _0: *mut u8, mut _1: T0_GroupId) -> T32_Option {
    let mut _2: T32_Option;
    let mut _3: *mut u8;
    let mut _4: T29_Option;
    let mut _5: T79_RefSlice;
    let mut _6: *mut u8;
    let mut _7: usize;
    let mut _8: u32;
    let mut _9: *mut u8;
    let mut _10: T32_Option;
    let mut _11: bool;
    let mut _12: bool;
    let mut _13: u64;
    let mut _14: u64;
    let mut _15: T28_Meta;
    let mut _19: u32;
    _6 = _0;
    _5 = f212_deref(_6);
    _8 = _1.f0;
    _7 = _8 as usize;
    _4 = f213_get(_5, _7);
    _19 = rt::Enum::variant_of(&_4);
    match _19 as u32 {
        1 => {
            _9 = rt::field::<_, *mut u8>(&_4, 1, 0);
            _3 = _9;
        }
        0 => {
            _10 = T32_Option::v0();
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
            _15 = _3.wrapping_add(16).cast::<T28_Meta>().read();
            _2 = T32_Option::v1(_15);
            break 'b0;
        }
        _2 = T32_Option::v0();
    }
    return _2;
}

/// `slab::arena::impl-Arena::set`
pub unsafe fn f57_set(mut _0: *mut u8, mut _1: T0_GroupId, mut _2: T28_Meta) -> bool {
    let mut _3: *mut u8;
    let mut _4: bool;
    let mut _5: *mut u8;
    let mut _6: T29_Option;
    let mut _7: T78_MutSlice;
    let mut _8: *mut u8;
    let mut _9: usize;
    let mut _10: u32;
    let mut _11: bool;
    let mut _12: bool;
    let mut _13: bool;
    let mut _14: u64;
    let mut _15: u64;
    let mut _16: bool;
    let mut _17: bool;
    let mut _19: *mut u8;
    let mut _20: T77_Weight;
    let mut _21: *mut u8;
    let mut _22: T77_Weight;
    let mut _23: *mut u8;
    let mut _24: T28_Meta;
    let mut _28: u32;
    {
        let mut storage = core::mem::MaybeUninit::<T28_Meta>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        _3.cast::<T28_Meta>().write(_2);
        'b0: {
            'b1: {
                _8 = _0;
                _7 = f197_deref_mut(_8);
                _10 = _1.f0;
                _9 = _10 as usize;
                _6 = f198_get_mut(_7, _9);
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
        _20 = f200_weight(_21);
        _23 = _3;
        _22 = f200_weight(_23);
        _19 = _0.wrapping_add(rt::pick(32, 48));
        _17 = f201_change(_19, _20, _22);
        _16 = !_17;
        if _16 {
            return false;
        }
        _24 = _3.cast::<T28_Meta>().read();
        _5.wrapping_add(16).cast::<T28_Meta>().write(_24);
        _4 = true;
        return _4;
    }
    rt::unreachable()
}

/// `slab::cache::impl-Cache::forget`
pub unsafe fn f58_forget(mut _0: *mut u8, mut _1: u32) -> () {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T29_Option;
    let mut _6: T31_MutSlice;
    let mut _7: *mut u8;
    let mut _8: usize;
    let mut _9: bool;
    let mut _10: usize;
    let mut _11: *mut u8;
    let mut _12: usize;
    let mut _13: *mut u8;
    let mut _14: T34_VecDeque;
    let mut _15: T34_VecDeque;
    let mut _16: T34_VecDeque;
    let mut _17: T3_Option;
    let mut _18: *mut u8;
    let mut _19: T0_GroupId;
    let mut _20: bool;
    let mut _21: *mut u8;
    let mut _22: *mut u8;
    let mut _23: *mut u8;
    let mut _24: T32_Option;
    let mut _25: *mut u8;
    let mut _26: ();
    let mut _27: T29_Option;
    let mut _28: T31_MutSlice;
    let mut _29: *mut u8;
    let mut _30: usize;
    let mut _31: *mut u8;
    let mut _32: usize;
    let mut _33: usize;
    let mut _34: usize;
    let mut _35: *mut u8;
    let mut _36: T34_VecDeque;
    let mut _37: bool;
    let mut _38: *mut u8;
    let mut _41: u32;
    let mut _42: ();
    {
        let mut storage = core::mem::MaybeUninit::<T34_VecDeque>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T34_VecDeque>::uninit();
            _4 = (&raw mut storage).cast::<u8>();
            _37 = false;
            'b0: {
                'b1: {
                    _7 = _0.wrapping_add(rt::pick(176, 240));
                    _6 = f52_deref_mut(_7);
                    _8 = _1 as usize;
                    _5 = f53_get_mut(_6, _8);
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
            _10 = f214_len(_11);
            _12 = _2.wrapping_add(rt::pick(56, 72)).cast::<usize>().read();
            _9 = _10 < _12;
            if _9 {
                return ();
            }
            _13 = _2.wrapping_add(40);
            _14 = f66_new();
            _15 = f67_replace(_13, _14);
            _3.cast::<T34_VecDeque>().write(_15);
            _16 = f66_new();
            _4.cast::<T34_VecDeque>().write(_16);
            _37 = true;
            'b2: {
                'l3: loop {
                    'b4: {
                        'b5: {
                            _18 = _3;
                            _17 = f68_pop_front(_18);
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
                                let mut storage = core::mem::MaybeUninit::<T32_Option>::uninit();
                                _22 = (&raw mut storage).cast::<u8>();
                                _23 = _0.wrapping_add(rt::pick(64, 112));
                                _24 = f56_meta(_23, _19);
                                _22.cast::<T32_Option>().write(_24);
                                _21 = _22;
                                _20 = f72_is_some(_21);
                            }
                            if _20 {
                                _25 = _4;
                                _26 = f55_push_back(_25, _19);
                            }
                            break 'b4;
                        }
                        break 'b2;
                    }
                }
            }
            'b6: {
                'b7: {
                    _29 = _0.wrapping_add(rt::pick(176, 240));
                    _28 = f52_deref_mut(_29);
                    _30 = _1 as usize;
                    _27 = f53_get_mut(_28, _30);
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
                    _34 = f214_len(_35);
                    _33 = f215_saturating_mul(_34, 2usize);
                    _32 = f216_max(_33, 16usize);
                    _31.wrapping_add(rt::pick(56, 72)).cast::<usize>().write(_32);
                    _36 = _4.cast::<T34_VecDeque>().read();
                    _37 = false;
                    _38 = _31.wrapping_add(40);
                    _42 = f71_drop(_38);
                    _38.cast::<T34_VecDeque>().write(_36);
                    break 'b6;
                }
            }
            if _37 {
                _38 = _4;
                _42 = f71_drop(_38);
            }
            _37 = false;
            _38 = _3;
            _42 = f71_drop(_38);
        }
    }
    return ();
}

/// `slab::cache::impl-Cache::wrote`
pub unsafe fn f59_wrote(mut _0: *mut u8, mut _1: u32, mut _2: u64) -> u64 {
    let mut _3: u64;
    let mut _4: *mut u8;
    let mut _5: T29_Option;
    let mut _6: T31_MutSlice;
    let mut _7: *mut u8;
    let mut _8: usize;
    let mut _9: u64;
    let mut _10: u64;
    let mut _14: u32;
    'b0: {
        'b1: {
            _7 = _0.wrapping_add(rt::pick(176, 240));
            _6 = f52_deref_mut(_7);
            _8 = _1 as usize;
            _5 = f53_get_mut(_6, _8);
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
    _9 = f108_saturating_add(_10, _2);
    _4.wrapping_add(rt::pick(72, 88)).cast::<u64>().write(_9);
    _3 = _4.wrapping_add(rt::pick(72, 88)).cast::<u64>().read();
    return _3;
}

/// `slab::cache::impl-Cache::settle`
pub unsafe fn f60_settle(mut _0: *mut u8, mut _1: u32) -> () {
    let mut _2: bool;
    let mut _3: *mut u8;
    let mut _4: u64;
    let mut _5: u64;
    let mut _6: u64;
    let mut _7: *mut u8;
    let mut _8: T29_Option;
    let mut _9: T31_MutSlice;
    let mut _10: *mut u8;
    let mut _11: usize;
    let mut _12: *mut u8;
    let mut _13: *mut u8;
    let mut _14: *mut u8;
    let mut _15: u64;
    let mut _16: T42_Payment;
    let mut _18: *mut u8;
    let mut _19: usize;
    let mut _20: u64;
    let mut _21: T29_Option;
    let mut _22: T31_MutSlice;
    let mut _23: *mut u8;
    let mut _24: usize;
    let mut _25: *mut u8;
    let mut _29: u32;
    _7 = _0;
    _2 = f217_is_stale(_7, _1);
    'b0: {
        'b1: {
            _10 = _0.wrapping_add(rt::pick(176, 240));
            _9 = f52_deref_mut(_10);
            _11 = _1 as usize;
            _8 = f53_get_mut(_9, _11);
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
    _4 = f218_replace(_12, 0u64);
    _14 = _0.wrapping_add(rt::pick(64, 112));
    _13 = f49_pool(_14);
    _15 = _3.wrapping_add(rt::pick(64, 80)).cast::<u64>().read();
    _5 = f219_owed(_13, _15, _4, _2);
    _19 = _1 as usize;
    _20 = f75_saturating_mul(_4, 2u64);
    _18 = _0;
    _16 = f100_pay(_18, _19, _5, _20, false);
    _6 = _16.f0;
    'b2: {
        'b3: {
            _23 = _0.wrapping_add(rt::pick(176, 240));
            _22 = f52_deref_mut(_23);
            _24 = _1 as usize;
            _21 = f53_get_mut(_22, _24);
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
pub unsafe fn f61_frames(mut _0: *mut u8, mut _1: T0_GroupId) -> T29_Option {
    let mut _2: T29_Option;
    let mut _3: *mut u8;
    let mut _4: T29_Option;
    let mut _5: T79_RefSlice;
    let mut _6: *mut u8;
    let mut _7: usize;
    let mut _8: u32;
    let mut _9: *mut u8;
    let mut _10: T29_Option;
    let mut _11: bool;
    let mut _12: bool;
    let mut _13: u64;
    let mut _14: u64;
    let mut _15: *mut u8;
    let mut _19: u32;
    _6 = _0;
    _5 = f212_deref(_6);
    _8 = _1.f0;
    _7 = _8 as usize;
    _4 = f213_get(_5, _7);
    _19 = rt::Enum::variant_of(&_4);
    match _19 as u32 {
        1 => {
            _9 = rt::field::<_, *mut u8>(&_4, 1, 0);
            _3 = _9;
        }
        0 => {
            _10 = T29_Option::v0();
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
            _2 = T29_Option::v1(_15);
            break 'b0;
        }
        _2 = T29_Option::v0();
    }
    return _2;
}

/// `alloc::vec::impl-DerefSlice-for-Vec-T-A::deref<slab::store::SliceRef, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f62_deref(mut _0: *mut u8) -> T33_RefSlice {
    let mut _1: T33_RefSlice;
    let mut _2: T33_RefSlice;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T33_RefSlice;
    let mut _6: T33_RefSlice;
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
    _6 = f220_from_raw_parts(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T33_RefSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T33_RefSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T33_RefSlice { f0: _10, f1: _12 };
    return _1;
}

/// `core::slice::impl-RefSlice-a-T::get<slab::store::SliceRef, usize, impl core::slice::index::impl-SliceIndex-a-T-for-usize<slab::store::SliceRef>>`
#[inline]
pub unsafe fn f63_get(mut _0: T33_RefSlice, mut _1: usize) -> T29_Option {
    let mut _2: T29_Option;
    let mut _3: usize;
    let mut _4: T33_RefSlice;
    let mut _5: *mut u8;
    let mut _7: usize;
    _3 = _1;
    _7 = _0.f1;
    _5 = _0.f0;
    _4 = T33_RefSlice { f0: _5, f1: _7 };
    _2 = f221_get(_3, _4);
    return _2;
}

/// `alloc::vec::impl-Vec-T-A::push<u32, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f64_push(mut _0: *mut u8, mut _1: u32) -> () {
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
        _8 = size_of::<u32>();
        _7 = f222_doubled(_4, _8);
        _10 = _0.wrapping_add(rt::pick(12, 24));
        _11 = rt::non_null(_2.cast::<*mut u8>().read());
        _9 = f223_grow_to(_10, _11, _4, _7);
        _2.cast::<*mut u8>().write(_9);
        _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().write(_7);
    }
    _13 = rt::non_null(_2.cast::<*mut u8>().read());
    _12 = f224_slot(_13, _4);
    _12.cast::<u32>().write(_1);
    _14 = ();
    _15 = rt::Int::add(_4, 1usize);
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_15);
    return ();
}

/// `core::option::impl-Option-T::take<slab::arena::GroupId>`
#[inline]
pub unsafe fn f65_take(mut _0: *mut u8) -> T3_Option {
    let mut _1: T3_Option;
    let mut _3: *mut u8;
    let mut _4: T3_Option;
    _4 = T3_Option::v0();
    _3 = _0;
    _1 = f207_replace(_3, _4);
    return _1;
}

/// `std::collections::vec_deque::impl-VecDeque-T::new<slab::arena::GroupId>`
#[inline]
pub unsafe fn f66_new() -> T34_VecDeque {
    let mut _0: T34_VecDeque;
    let mut _1: T35_Slots;
    _1 = f225_new();
    _0 = T34_VecDeque { f0: _1, f1: 0usize, f2: 0usize };
    return _0;
}

/// `core::mem::replace<std::collections::vec_deque::VecDeque<slab::arena::GroupId>>`
#[inline]
pub unsafe fn f67_replace(mut _0: *mut u8, mut _1: T34_VecDeque) -> T34_VecDeque {
    let mut _2: T34_VecDeque;
    let mut _3: *mut u8;
    let mut _4: T34_VecDeque;
    let mut _5: *mut u8;
    let mut _6: ();
    _3 = _0;
    _5 = _3;
    _4 = _5.cast::<T34_VecDeque>().read();
    _3.cast::<T34_VecDeque>().write(_1);
    _6 = ();
    _2 = _4;
    return _2;
}

/// `std::collections::vec_deque::impl-VecDeque-T::pop_front<slab::arena::GroupId>`
#[inline]
pub unsafe fn f68_pop_front(mut _0: *mut u8) -> T3_Option {
    let mut _1: T3_Option;
    let mut _2: usize;
    let mut _3: bool;
    let mut _4: usize;
    let mut _5: T3_Option;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: *mut u8;
    let mut _9: usize;
    let mut _10: usize;
    let mut _11: T0_GroupId;
    let mut _12: *mut u8;
    _4 = _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
    _3 = _4 == 0usize;
    if _3 {
        _5 = T3_Option::v0();
        return _5;
    }
    _2 = _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _8 = _0;
    _7 = f209_capacity(_8);
    _6 = f226_next(_7, _2);
    _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_6);
    _9 = _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
    _10 = rt::Int::sub(_9, 1usize);
    _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().write(_10);
    _12 = _0;
    _11 = f227_take(_12, _2);
    _1 = T3_Option::v1(_11);
    return _1;
}

/// `slab::arena::impl-GroupId::slot`
pub unsafe fn f69_slot(mut _0: *mut u8) -> u32 {
    let mut _1: u32;
    _1 = _0.wrapping_add(8).cast::<u32>().read();
    return _1;
}

/// `slab::cache::impl-Cache::evict`
pub unsafe fn f70_evict(mut _0: *mut u8, mut _1: u32) -> u64 {
    let mut _2: u64;
    let mut _3: T80_Taken;
    let mut _4: *mut u8;
    let mut _5: T81_Option;
    let mut _6: *mut u8;
    let mut _7: T75_Vec;
    let mut _8: T24_Option;
    let mut _9: *mut u8;
    let mut _10: T25_SliceRef;
    let mut _11: *mut u8;
    let mut _12: ();
    let mut _13: *mut u8;
    let mut _16: u32;
    let mut _17: ();
    {
        let mut storage = core::mem::MaybeUninit::<T75_Vec>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        'b0: {
            'b1: {
                _6 = _0.wrapping_add(rt::pick(64, 112));
                _5 = f228_take(_6, _1);
                _16 = rt::Enum::variant_of(&_5);
                match _16 as u32 {
                    1 => {
                    }
                    _ => {
                        break 'b1;
                    }
                }
                _3 = rt::field::<_, T80_Taken>(&_5, 1, 0);
                break 'b0;
            }
            return 0u64;
        }
        _7 = _3.f1;
        _4.cast::<T75_Vec>().write(_7);
        'b2: {
            'l3: loop {
                'b4: {
                    'b5: {
                        _9 = _4;
                        _8 = f229_pop(_9);
                        _16 = rt::Enum::variant_of(&_8);
                        match _16 as u32 {
                            1 => {
                            }
                            _ => {
                                break 'b5;
                            }
                        }
                        _10 = rt::field::<_, T25_SliceRef>(&_8, 1, 4);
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
        _17 = f230_drop(_13);
    }
    return _2;
}

/// `std::collections::vec_deque::impl-Drop-for-VecDeque-T::drop<slab::arena::GroupId, impl core::ops::impl-Drop-for-T<slab::arena::GroupId>>`
pub unsafe fn f71_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _3: ();
    let mut _4: *mut u8;
    let mut _8: ();
    _1 = _0;
    _2 = _1;
    _3 = f231_clear(_2);
    _4 = _0;
    _8 = f232_drop(_4);
    return ();
}

/// `core::option::impl-Option-T::is_some<slab::arena::Meta>`
#[inline]
pub unsafe fn f72_is_some(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _5: u32;
    _5 = <T32_Option as rt::Enum>::variant(_0, true);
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

/// `slab::arena::impl-Arena::slots`
pub unsafe fn f73_slots(mut _0: *mut u8) -> u32 {
    let mut _1: u32;
    let mut _2: T36_Result;
    let mut _3: usize;
    let mut _4: *mut u8;
    _4 = _0;
    _3 = f203_len(_4);
    _2 = f79_try_from(_3);
    _1 = f127_unwrap_or(_2, 4294967295u32);
    return _1;
}

/// `core::cmp::impl-u32::min`
#[inline]
pub unsafe fn f74_min(mut _0: u32, mut _1: u32) -> u32 {
    let mut _2: u32;
    _2 = Ord::min(_0, _1);
    return _2;
}

/// `core::num::unsigned::arithmetic::impl-u64::saturating_mul`
#[inline]
pub unsafe fn f75_saturating_mul(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64;
    _2 = _0.saturating_mul(_1);
    return _2;
}

/// `slab::cache::impl-Cache::step`
pub unsafe fn f76_step(mut _0: *mut u8, mut _1: u64) -> bool {
    let mut _2: bool;
    let mut _3: u32;
    let mut _4: T0_GroupId;
    let mut _5: T28_Meta;
    let mut _6: bool;
    let mut _7: u32;
    let mut _8: u32;
    let mut _9: *mut u8;
    let mut _10: u32;
    let mut _11: T3_Option;
    let mut _12: *mut u8;
    let mut _13: T32_Option;
    let mut _14: *mut u8;
    let mut _15: bool;
    let mut _16: bool;
    let mut _17: u64;
    let mut _18: bool;
    let mut _20: *mut u8;
    let mut _21: T0_GroupId;
    let mut _22: T28_Meta;
    let mut _23: u32;
    let mut _24: bool;
    let mut _25: u64;
    let mut _26: u64;
    let mut _27: u64;
    let mut _28: *mut u8;
    let mut _32: u32;
    _7 = _0.wrapping_add(rt::pick(212, 300)).cast::<u32>().read();
    _9 = _0.wrapping_add(rt::pick(64, 112));
    _8 = f73_slots(_9);
    _6 = _7 < _8;
    if _6 {
        _3 = _0.wrapping_add(rt::pick(212, 300)).cast::<u32>().read();
    } else {
        _3 = 0u32;
    }
    _10 = f120_saturating_add(_3, 1u32);
    _0.wrapping_add(rt::pick(212, 300)).cast::<u32>().write(_10);
    'b0: {
        'b1: {
            _12 = _0.wrapping_add(rt::pick(64, 112));
            _11 = f233_id_at(_12, _3);
            _32 = rt::Enum::variant_of(&_11);
            match _32 as u32 {
                1 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _4 = rt::field::<_, T0_GroupId>(&_11, 1, 8);
            break 'b0;
        }
        return false;
    }
    'b2: {
        'b3: {
            _14 = _0.wrapping_add(rt::pick(64, 112));
            _13 = f56_meta(_14, _4);
            _32 = rt::Enum::variant_of(&_13);
            match _32 as u32 {
                1 => {
                }
                _ => {
                    break 'b3;
                }
            }
            _5 = rt::field::<_, T28_Meta>(&_13, 1, 0);
            break 'b2;
        }
        return false;
    }
    'b4: {
        'b5: {
            'b6: {
                'b7: {
                    _15 = _5.f1;
                    if _15 {
                    } else {
                        break 'b7;
                    }
                    break 'b6;
                }
                _17 = _5.f4;
                _16 = _17 >= _1;
                if _16 {
                } else {
                    break 'b5;
                }
            }
            return false;
        }
    }
    _21 = _4;
    _23 = _5.f0;
    _24 = _5.f1;
    _25 = _5.f3;
    _26 = _5.f4;
    _22 = T28_Meta { f0: _23, f1: _24, f2: 0u32, f3: _25, f4: _26 };
    _20 = _0.wrapping_add(rt::pick(64, 112));
    _18 = f57_set(_20, _21, _22);
    _28 = _0;
    _27 = f70_evict(_28, _3);
    _2 = _27 > 0u64;
    return _2;
}

/// `slab::arena::impl-Arena::frames_mut`
pub unsafe fn f77_frames_mut(mut _0: *mut u8, mut _1: T0_GroupId) -> T29_Option {
    let mut _2: T29_Option;
    let mut _3: *mut u8;
    let mut _4: T29_Option;
    let mut _5: T78_MutSlice;
    let mut _6: *mut u8;
    let mut _7: usize;
    let mut _8: u32;
    let mut _9: *mut u8;
    let mut _10: T29_Option;
    let mut _11: bool;
    let mut _12: bool;
    let mut _13: u64;
    let mut _14: u64;
    let mut _15: *mut u8;
    let mut _19: u32;
    _6 = _0;
    _5 = f197_deref_mut(_6);
    _8 = _1.f0;
    _7 = _8 as usize;
    _4 = f198_get_mut(_5, _7);
    _19 = rt::Enum::variant_of(&_4);
    match _19 as u32 {
        1 => {
            _9 = rt::field::<_, *mut u8>(&_4, 1, 0);
            _3 = _9;
        }
        0 => {
            _10 = T29_Option::v0();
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
            _2 = T29_Option::v1(_15);
            break 'b0;
        }
        _2 = T29_Option::v0();
    }
    return _2;
}

/// `alloc::vec::impl-Vec-T-A-2::len<slab::store::SliceRef, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f78_len(mut _0: *mut u8) -> usize {
    let mut _1: usize;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    _3 = _0;
    _2 = _3;
    _1 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    return _1;
}

/// `core::convert::fallible::impl-TryFrom-usize-for-u32::try_from`
#[inline]
pub unsafe fn f79_try_from(mut _0: usize) -> T36_Result {
    let mut _1: T36_Result;
    let mut _2: u32;
    let mut _3: bool;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: T37_TryFromIntError;
    _2 = _0 as u32;
    _5 = _2 as usize;
    _4 = _5 == _0;
    _3 = _4 & true;
    if _3 {
        _1 = T36_Result::v0(_2);
    } else {
        _6 = f234_overflow(_0);
        _1 = T36_Result::v1(_6);
    }
    return _1;
}

/// `slab::cache::impl-Cache::grew`
pub unsafe fn f80_grew(mut _0: *mut u8, mut _1: T0_GroupId, mut _2: u64) -> () {
    let mut _3: T28_Meta;
    let mut _4: u64;
    let mut _5: T32_Option;
    let mut _6: *mut u8;
    let mut _7: u64;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: u64;
    let mut _11: bool;
    let mut _13: *mut u8;
    let mut _14: T0_GroupId;
    let mut _15: T28_Meta;
    let mut _16: u64;
    let mut _17: u64;
    let mut _18: u32;
    let mut _19: bool;
    let mut _20: u32;
    let mut _21: bool;
    let mut _22: u64;
    let mut _24: *mut u8;
    let mut _25: u32;
    let mut _27: *mut u8;
    let mut _28: u32;
    let mut _29: ();
    let mut _33: u32;
    'b0: {
        'b1: {
            _6 = _0.wrapping_add(rt::pick(64, 112));
            _5 = f56_meta(_6, _1);
            _33 = rt::Enum::variant_of(&_5);
            match _33 as u32 {
                1 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _3 = rt::field::<_, T28_Meta>(&_5, 1, 0);
            break 'b0;
        }
        return ();
    }
    _9 = _0.wrapping_add(rt::pick(64, 112));
    _8 = f49_pool(_9);
    _7 = f50_stamp(_8, 1u64);
    _10 = _3.f4;
    _4 = f101_max(_7, _10);
    _14 = _1;
    _17 = _3.f3;
    _16 = f108_saturating_add(_17, _2);
    _18 = _3.f0;
    _19 = _3.f1;
    _20 = _3.f2;
    _15 = T28_Meta { f0: _18, f1: _19, f2: _20, f3: _16, f4: _4 };
    _13 = _0.wrapping_add(rt::pick(64, 112));
    _11 = f57_set(_13, _14, _15);
    _25 = _3.f0;
    _24 = _0;
    _22 = f59_wrote(_24, _25, _2);
    _21 = _22 >= 262144u64;
    if _21 {
        _28 = _3.f0;
        _27 = _0;
        _29 = f60_settle(_27, _28);
    }
    return ();
}

/// `alloc::vec::impl-DerefSlice-for-Vec-T-A::deref<u32, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f81_deref(mut _0: *mut u8) -> T39_RefSlice {
    let mut _1: T39_RefSlice;
    let mut _2: T39_RefSlice;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T39_RefSlice;
    let mut _6: T39_RefSlice;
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
    _6 = f235_from_raw_parts(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T39_RefSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T39_RefSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T39_RefSlice { f0: _10, f1: _12 };
    return _1;
}

/// `core::slice::impl-RefSlice-a-T::get<u32, usize, impl core::slice::index::impl-SliceIndex-a-T-for-usize<u32>>`
#[inline]
pub unsafe fn f82_get(mut _0: T39_RefSlice, mut _1: usize) -> T29_Option {
    let mut _2: T29_Option;
    let mut _3: usize;
    let mut _4: T39_RefSlice;
    let mut _5: *mut u8;
    let mut _7: usize;
    _3 = _1;
    _7 = _0.f1;
    _5 = _0.f0;
    _4 = T39_RefSlice { f0: _5, f1: _7 };
    _2 = f236_get(_3, _4);
    return _2;
}

/// `core::result::impl-Result-T-E::ok<u32, core::num::TryFromIntError, impl core::ops::impl-Drop-for-T<core::num::TryFromIntError>>`
#[inline]
pub unsafe fn f83_ok(mut _0: T36_Result) -> T14_Option {
    let mut _1: *mut u8;
    let mut _2: T14_Option;
    let mut _3: u32;
    let mut _4: bool;
    let mut _5: *mut u8;
    let mut _8: u32;
    let mut _9: ();
    {
        let mut storage = core::mem::MaybeUninit::<T36_Result>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _4 = false;
        _1.cast::<T36_Result>().write(_0);
        _8 = <T36_Result as rt::Enum>::variant(_1, true);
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
            _9 = f237_drop(_5);
        }
        _4 = false;
        return _2;
    }
    rt::unreachable()
}

/// `slab::policy::impl-Pool::kept`
pub unsafe fn f84_kept(mut _0: *mut u8) -> u64 {
    let mut _1: u64;
    _1 = _0.wrapping_add(32).cast::<u64>().read();
    return _1;
}

/// `slab::arena::impl-Arena::new`
pub unsafe fn f85_new(mut _0: u64) -> T17_Arena {
    let mut _1: T17_Arena;
    let mut _2: T18_Vec;
    let mut _3: T12_Vec;
    let mut _4: T20_Pool;
    _2 = f238_new();
    _3 = f87_new();
    _4 = f239_new(_0);
    _1 = T17_Arena { f0: _2, f1: _3, f2: _4, f3: 0u64 };
    return _1;
}

/// `alloc::vec::impl-Vec-T::new<slab::cache::Track>`
#[inline]
pub unsafe fn f86_new() -> T21_Vec {
    let mut _0: T21_Vec;
    let mut _1: usize;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T22_Header;
    let mut _6: T11_Global;
    _1 = f240_dangling_address();
    _4 = core::ptr::without_provenance_mut::<u8>(0usize);
    _3 = _4.with_addr(_1);
    _2 = _3;
    _5 = T22_Header { f0: _2, f1: 0usize, f2: 0usize };
    _6 = T11_Global {  };
    _0 = T21_Vec { f0: _5, f1: _6 };
    return _0;
}

/// `alloc::vec::impl-Vec-T::new<u32>`
#[inline]
pub unsafe fn f87_new() -> T12_Vec {
    let mut _0: T12_Vec;
    let mut _1: usize;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T13_Header;
    let mut _6: T11_Global;
    _1 = f241_dangling_address();
    _4 = core::ptr::without_provenance_mut::<u8>(0usize);
    _3 = _4.with_addr(_1);
    _2 = _3;
    _5 = T13_Header { f0: _2, f1: 0usize, f2: 0usize };
    _6 = T11_Global {  };
    _0 = T12_Vec { f0: _5, f1: _6 };
    return _0;
}

/// `core::num::unsigned::arithmetic::impl-u64::checked_add`
#[inline]
pub unsafe fn f88_checked_add(mut _0: u64, mut _1: u64) -> T41_Option {
    let mut _2: T41_Option;
    let mut _3: bool;
    let mut _4: u64;
    let mut _5: u64;
    _4 = !_0;
    _3 = _1 > _4;
    if _3 {
        _2 = T41_Option::v0();
    } else {
        _5 = rt::Int::add(_0, _1);
        _2 = T41_Option::v1(_5);
    }
    return _2;
}

/// `alloc::vec::editing::impl-Vec-T-A::pop<u32, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f89_pop(mut _0: *mut u8) -> T14_Option {
    let mut _1: T14_Option;
    let mut _2: bool;
    let mut _3: usize;
    let mut _4: *mut u8;
    let mut _5: T14_Option;
    let mut _6: u32;
    let mut _7: *mut u8;
    _4 = _0;
    _3 = f242_len(_4);
    _2 = _3 == 0usize;
    if _2 {
        _5 = T14_Option::v0();
        return _5;
    }
    _7 = _0;
    _6 = f243_remove_last(_7);
    _1 = T14_Option::v1(_6);
    return _1;
}

/// `slab::cache::Track::impl-Drop::drop`
#[inline]
pub unsafe fn f90_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0.wrapping_add(40);
    _5 = f71_drop(_1);
    return ();
}

/// `alloc::vec::impl-Vec-T-A-2::len<slab::cache::Track, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f91_len(mut _0: *mut u8) -> usize {
    let mut _1: usize;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    _3 = _0;
    _2 = _3;
    _1 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    return _1;
}

/// `alloc::vec::impl-Vec-T-A::push<slab::cache::Track, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f92_push(mut _0: *mut u8, mut _1: T40_Track) -> () {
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
        _8 = size_of::<T40_Track>();
        _7 = f222_doubled(_4, _8);
        _10 = _0.wrapping_add(rt::pick(12, 24));
        _11 = rt::non_null(_2.cast::<*mut u8>().read());
        _9 = f244_grow_to(_10, _11, _4, _7);
        _2.cast::<*mut u8>().write(_9);
        _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().write(_7);
    }
    _13 = rt::non_null(_2.cast::<*mut u8>().read());
    _12 = f245_slot(_13, _4);
    _12.cast::<T40_Track>().write(_1);
    _14 = ();
    _15 = rt::Int::add(_4, 1usize);
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_15);
    return ();
}

/// `core::num::unsigned::arithmetic::impl-u32::checked_add`
#[inline]
pub unsafe fn f93_checked_add(mut _0: u32, mut _1: u32) -> T14_Option {
    let mut _2: T14_Option;
    let mut _3: bool;
    let mut _4: u32;
    let mut _5: u32;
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
#[inline]
pub unsafe fn f94_len(mut _0: T1_RefSlice) -> usize {
    let mut _1: usize;
    _1 = _0.f1;
    return _1;
}

/// `slab::cache::impl-Cache::try_push`
pub unsafe fn f95_try_push(mut _0: *mut u8, mut _1: T0_GroupId, mut _2: T1_RefSlice) -> bool {
    let mut _3: bool;
    let mut _4: *mut u8;
    let mut _5: u64;
    let mut _6: T29_Option;
    let mut _7: *mut u8;
    let mut _8: T41_Option;
    let mut _9: *mut u8;
    let mut _11: *mut u8;
    let mut _12: T1_RefSlice;
    let mut _13: *mut u8;
    let mut _14: ();
    let mut _15: *mut u8;
    let mut _17: usize;
    let mut _18: u32;
    'b0: {
        'b1: {
            _7 = _0.wrapping_add(rt::pick(64, 112));
            _6 = f77_frames_mut(_7, _1);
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
            _8 = f246_write_whole(_9, _11, _12);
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
    _14 = f80_grew(_13, _1, _5);
    _3 = true;
    return _3;
}

/// `slab::arena::impl-Arena::resize`
pub unsafe fn f96_resize(mut _0: *mut u8, mut _1: u64) -> () {
    let mut _2: *mut u8;
    let mut _3: ();
    _2 = _0.wrapping_add(rt::pick(32, 48));
    _3 = f247_resize(_2, _1);
    return ();
}

/// `slab::cache::impl-Cache::owes`
pub unsafe fn f97_owes(mut _0: *mut u8) -> u64 {
    let mut _1: u64;
    let mut _2: u64;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: u64;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    _4 = _0.wrapping_add(rt::pick(64, 112));
    _3 = f49_pool(_4);
    _2 = f248_excess(_3);
    _7 = _0.wrapping_add(rt::pick(64, 112));
    _6 = f49_pool(_7);
    _5 = f249_reclaimable(_6);
    _1 = f99_min(_2, _5);
    return _1;
}

/// `core::num::unsigned::dividing::impl-u64::div_ceil`
#[inline]
pub unsafe fn f98_div_ceil(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64;
    let mut _3: u64;
    let mut _4: bool;
    let mut _5: u64;
    _3 = f250_div_euclid(_0, _1);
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
#[inline]
pub unsafe fn f99_min(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64;
    _2 = Ord::min(_0, _1);
    return _2;
}

/// `slab::cache::impl-Cache::pay`
pub unsafe fn f100_pay(mut _0: *mut u8, mut _1: usize, mut _2: u64, mut _3: u64, mut _4: bool) -> T42_Payment {
    let mut _5: T42_Payment;
    let mut _6: u64;
    let mut _7: u64;
    let mut _8: u64;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: T41_Option;
    let mut _14: *mut u8;
    let mut _15: *mut u8;
    let mut _16: T29_Option;
    let mut _17: T31_MutSlice;
    let mut _18: *mut u8;
    let mut _19: T42_Payment;
    let mut _20: *mut u8;
    let mut _21: T34_VecDeque;
    let mut _22: T34_VecDeque;
    let mut _23: *mut u8;
    let mut _24: bool;
    let mut _25: bool;
    let mut _26: bool;
    let mut _27: bool;
    let mut _28: *mut u8;
    let mut _29: *mut u8;
    let mut _30: u64;
    let mut _31: T3_Option;
    let mut _32: *mut u8;
    let mut _33: T0_GroupId;
    let mut _34: T32_Option;
    let mut _35: *mut u8;
    let mut _36: T0_GroupId;
    let mut _37: T28_Meta;
    let mut _38: bool;
    let mut _39: bool;
    let mut _40: *mut u8;
    let mut _41: u64;
    let mut _42: *mut u8;
    let mut _43: ();
    let mut _44: T0_GroupId;
    let mut _45: bool;
    let mut _46: bool;
    let mut _47: u64;
    let mut _48: *mut u8;
    let mut _49: ();
    let mut _50: T0_GroupId;
    let mut _52: *mut u8;
    let mut _53: u32;
    let mut _54: *mut u8;
    let mut _55: u64;
    let mut _56: T29_Option;
    let mut _57: T31_MutSlice;
    let mut _58: *mut u8;
    let mut _59: *mut u8;
    let mut _60: T34_VecDeque;
    let mut _61: bool;
    let mut _62: *mut u8;
    let mut _65: u32;
    let mut _66: ();
    {
        let mut storage = core::mem::MaybeUninit::<T34_VecDeque>::uninit();
        _10 = (&raw mut storage).cast::<u8>();
        _61 = false;
        _15 = _0.wrapping_add(rt::pick(64, 112));
        _14 = f49_pool(_15);
        _13 = f251_average(_14);
        _6 = f252_unwrap_or(_13, 0u64);
        _7 = _2;
        _8 = 0u64;
        'b0: {
            'b1: {
                _18 = _0.wrapping_add(rt::pick(176, 240));
                _17 = f52_deref_mut(_18);
                _16 = f53_get_mut(_17, _1);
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
            _19 = T42_Payment { f0: _7, f1: _8 };
            return _19;
        }
        _20 = _9.wrapping_add(40);
        _21 = f66_new();
        _22 = f67_replace(_20, _21);
        _10.cast::<T34_VecDeque>().write(_22);
        _61 = true;
        _23 = _10;
        _11 = f214_len(_23);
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
                                let mut storage = core::mem::MaybeUninit::<T28_Meta>::uninit();
                                _29 = (&raw mut storage).cast::<u8>();
                                _11 = rt::Int::sub(_11, 1usize);
                                'b6: {
                                    'b7: {
                                        _32 = _10;
                                        _31 = f68_pop_front(_32);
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
                                        _35 = _0.wrapping_add(rt::pick(64, 112));
                                        _36 = _28.cast::<T0_GroupId>().read();
                                        _34 = f56_meta(_35, _36);
                                        _65 = rt::Enum::variant_of(&_34);
                                        match _65 as u32 {
                                            1 => {
                                            }
                                            _ => {
                                                break 'b9;
                                            }
                                        }
                                        _37 = rt::field::<_, T28_Meta>(&_34, 1, 0);
                                        _29.cast::<T28_Meta>().write(_37);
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
                                                _38 = f253_is_kept(_40);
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
                                        _43 = f55_push_back(_42, _44);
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
                                        _49 = f254_push_front(_48, _50);
                                        break 'b2;
                                    }
                                }
                                _54 = _28;
                                _53 = f69_slot(_54);
                                _52 = _0;
                                _30 = f70_evict(_52, _53);
                                _55 = f255_saturating_sub(_7, _30);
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
                _58 = _0.wrapping_add(rt::pick(176, 240));
                _57 = f52_deref_mut(_58);
                _56 = f53_get_mut(_57, _1);
                _65 = rt::Enum::variant_of(&_56);
                match _65 as u32 {
                    1 => {
                    }
                    _ => {
                        break 'b17;
                    }
                }
                _59 = rt::field::<_, *mut u8>(&_56, 1, 0);
                _60 = _10.cast::<T34_VecDeque>().read();
                _61 = false;
                _62 = _59.wrapping_add(40);
                _66 = f71_drop(_62);
                _62.cast::<T34_VecDeque>().write(_60);
                break 'b16;
            }
        }
        _5 = T42_Payment { f0: _7, f1: _8 };
        if _61 {
            _62 = _10;
            _66 = f71_drop(_62);
        }
        _61 = false;
    }
    return _5;
}

/// `core::cmp::impl-u64::max`
#[inline]
pub unsafe fn f101_max(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64;
    _2 = Ord::max(_0, _1);
    return _2;
}

/// `core::num::unsigned::arithmetic::impl-u32::saturating_sub`
#[inline]
pub unsafe fn f102_saturating_sub(mut _0: u32, mut _1: u32) -> u32 {
    let mut _2: u32;
    _2 = _0.saturating_sub(_1);
    return _2;
}

/// `slab::policy::impl-Pool::used`
pub unsafe fn f103_used(mut _0: *mut u8) -> u64 {
    let mut _1: u64;
    _1 = _0.wrapping_add(24).cast::<u64>().read();
    return _1;
}

/// `alloc::vec::impl-DerefSlice-for-Vec-T-A::deref<slab::store::Slab, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f104_deref(mut _0: *mut u8) -> T44_RefSlice {
    let mut _1: T44_RefSlice;
    let mut _2: T44_RefSlice;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T44_RefSlice;
    let mut _6: T44_RefSlice;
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
    _6 = f256_from_raw_parts(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T44_RefSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T44_RefSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T44_RefSlice { f0: _10, f1: _12 };
    return _1;
}

/// `core::slice::iter::impl-RefSlice-a-T::iter<slab::store::Slab>`
pub unsafe fn f105_iter(mut _0: T44_RefSlice) -> T43_Iter {
    let mut _1: T43_Iter;
    let mut _2: T44_RefSlice;
    let mut _3: *mut u8;
    let mut _5: usize;
    _5 = _0.f1;
    _3 = _0.f0;
    _2 = T44_RefSlice { f0: _3, f1: _5 };
    _1 = T43_Iter { f0: _2, f1: 0usize };
    return _1;
}

/// `core::slice::iter::impl-Iterator-for-Iter-a-T::next<slab::store::Slab>`
pub unsafe fn f106_next(mut _0: *mut u8) -> T29_Option {
    let mut _1: T29_Option;
    let mut _2: T44_RefSlice;
    let mut _3: usize;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: T29_Option;
    let mut _7: usize;
    let mut _8: *mut u8;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _12: usize;
    let mut _16: *mut u8;
    _2 = _0.cast::<T44_RefSlice>().read();
    _3 = _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _5 = _2.f1;
    _4 = _3 >= _5;
    if _4 {
        _6 = T29_Option::v0();
        return _6;
    }
    _7 = rt::Int::add(_3, 1usize);
    _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_7);
    _9 = _3;
    _12 = _2.f1;
    _10 = _2.f0;
    _12 = rt::Int::sub(_12, _9);
    _12 = rt::Int::sub(_12, 1usize);
    _16 = _10.cast::<T48_Slab>().wrapping_add(_9).cast::<u8>();
    _8 = _16;
    _1 = T29_Option::v1(_8);
    return _1;
}

/// `alloc::vec::impl-Vec-T-A-2::len<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f107_len(mut _0: *mut u8) -> usize {
    let mut _1: usize;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    _3 = _0;
    _2 = _3;
    _1 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    return _1;
}

/// `core::num::unsigned::arithmetic::impl-u64::saturating_add`
#[inline]
pub unsafe fn f108_saturating_add(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64;
    _2 = _0.saturating_add(_1);
    return _2;
}

/// `core::slice::iter::Iter::impl-Drop::drop<slab::store::Slab>`
#[inline]
pub unsafe fn f109_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `slab::store::impl-StreamSlab::writable`
pub unsafe fn f110_writable(mut _0: *mut u8, mut _1: T45_Lane, mut _2: usize) -> T14_Option {
    let mut _3: T14_Option;
    let mut _4: T14_Option;
    let mut _5: u32;
    let mut _6: T29_Option;
    let mut _7: T44_RefSlice;
    let mut _8: *mut u8;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _11: bool;
    let mut _12: bool;
    let mut _13: bool;
    let mut _14: u32;
    let mut _15: u32;
    let mut _16: u32;
    let mut _17: bool;
    let mut _18: bool;
    let mut _19: usize;
    let mut _20: u32;
    let mut _21: T14_Option;
    let mut _22: *mut u8;
    let mut _26: u32;
    _26 = rt::Enum::variant_of(&_1);
    match _26 as u32 {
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
            _26 = rt::Enum::variant_of(&_4);
            match _26 as u32 {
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
                    _7 = f104_deref(_8);
                    _9 = _5 as usize;
                    _6 = f115_get(_7, _9);
                    _26 = rt::Enum::variant_of(&_6);
                    match _26 as u32 {
                        1 => {
                        }
                        _ => {
                            break 'b3;
                        }
                    }
                    _10 = rt::field::<_, *mut u8>(&_6, 1, 0);
                    'b4: {
                        'b5: {
                            'b6: {
                                'b7: {
                                    _14 = _10.wrapping_add(rt::pick(16, 32)).cast::<u32>().read();
                                    _12 = _14 > 0u32;
                                    if _12 {
                                    } else {
                                        break 'b7;
                                    }
                                    break 'b6;
                                }
                                _15 = _0.wrapping_add(rt::pick(60, 96)).cast::<u32>().read();
                                _16 = _0.wrapping_add(rt::pick(56, 92)).cast::<u32>().read();
                                _13 = _15 < _16;
                                if _13 {
                                } else {
                                    break 'b5;
                                }
                            }
                            _11 = true;
                            break 'b4;
                        }
                        _11 = false;
                    }
                    'b8: {
                        'b9: {
                            if _11 {
                            } else {
                                break 'b9;
                            }
                            _19 = f119_room(_10);
                            _17 = _19 >= _2;
                            if _17 {
                            } else {
                                break 'b9;
                            }
                            _20 = _10.wrapping_add(rt::pick(16, 32)).cast::<u32>().read();
                            _18 = _20 < 4294967295u32;
                            if _18 {
                            } else {
                                break 'b9;
                            }
                            _21 = T14_Option::v1(_5);
                            return _21;
                        }
                    }
                    break 'b2;
                }
            }
            break 'b0;
        }
    }
    _22 = _0;
    _3 = f257_open(_22, _1, _2);
    return _3;
}

/// `slab::store::impl-StreamSlab::write`
pub unsafe fn f111_write(mut _0: *mut u8, mut _1: u32, mut _2: T1_RefSlice) -> T25_SliceRef {
    let mut _3: T25_SliceRef;
    let mut _4: *mut u8;
    let mut _5: u32;
    let mut _6: u32;
    let mut _7: T46_MutSlice;
    let mut _8: *mut u8;
    let mut _9: usize;
    let mut _10: usize;
    let mut _11: bool;
    let mut _12: u32;
    let mut _13: u32;
    let mut _14: u32;
    let mut _15: u32;
    let mut _16: u32;
    let mut _18: *mut u8;
    let mut _19: T1_RefSlice;
    let mut _20: *mut u8;
    let mut _22: usize;
    let mut _26: *mut u8;
    _8 = _0;
    _7 = f112_deref_mut(_8);
    _9 = _1 as usize;
    _22 = _7.f1;
    _20 = _7.f0;
    _22 = rt::Int::sub(_22, _9);
    _22 = rt::Int::sub(_22, 1usize);
    _26 = _20.cast::<T48_Slab>().wrapping_add(_9).cast::<u8>();
    _4 = _26;
    _10 = _4.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
    _5 = rt::exact!(_10, usize, u32);
    _12 = _4.wrapping_add(rt::pick(16, 32)).cast::<u32>().read();
    _11 = _12 == 0u32;
    if _11 {
        _14 = _0.wrapping_add(rt::pick(60, 96)).cast::<u32>().read();
        _13 = f120_saturating_add(_14, 1u32);
        _0.wrapping_add(rt::pick(60, 96)).cast::<u32>().write(_13);
    }
    _15 = _4.wrapping_add(rt::pick(16, 32)).cast::<u32>().read();
    _16 = rt::Int::add(_15, 1u32);
    _4.wrapping_add(rt::pick(16, 32)).cast::<u32>().write(_16);
    _22 = _2.f1;
    _20 = _2.f0;
    _19 = T1_RefSlice { f0: _20, f1: _22 };
    _18 = _4;
    _6 = f114_write(_18, _19);
    _3 = T25_SliceRef { f0: _1, f1: _5, f2: _6 };
    return _3;
}

/// `alloc::vec::impl-DerefSliceMut-for-Vec-T-A::deref_mut<slab::store::Slab, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f112_deref_mut(mut _0: *mut u8) -> T46_MutSlice {
    let mut _1: T46_MutSlice;
    let mut _2: T46_MutSlice;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T46_MutSlice;
    let mut _6: T46_MutSlice;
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
    _6 = f258_from_raw_parts_mut(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T46_MutSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T46_MutSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T46_MutSlice { f0: _10, f1: _12 };
    return _1;
}

/// `core::slice::impl-MutSlice-a-T::get_mut<slab::store::Slab, usize, impl core::slice::index::impl-SliceIndex-a-mut-T-for-usize<slab::store::Slab>>`
#[inline]
pub unsafe fn f113_get_mut(mut _0: T46_MutSlice, mut _1: usize) -> T29_Option {
    let mut _2: T29_Option;
    let mut _3: usize;
    let mut _4: T46_MutSlice;
    let mut _5: *mut u8;
    let mut _7: usize;
    _3 = _1;
    _7 = _0.f1;
    _5 = _0.f0;
    _4 = T46_MutSlice { f0: _5, f1: _7 };
    _2 = f259_get(_3, _4);
    return _2;
}

/// `slab::store::impl-Slab::write`
pub unsafe fn f114_write(mut _0: *mut u8, mut _1: T1_RefSlice) -> u32 {
    let mut _2: u32;
    let mut _3: usize;
    let mut _4: T27_MutSlice;
    let mut _5: usize;
    let mut _6: *mut u8;
    let mut _7: usize;
    let mut _8: T51_generated_5515cc7a453fbe40;
    let mut _9: T27_MutSlice;
    let mut _10: *mut u8;
    let mut _12: T27_MutSlice;
    let mut _13: usize;
    let mut _14: *mut u8;
    let mut _15: T27_MutSlice;
    let mut _17: T27_MutSlice;
    let mut _18: T1_RefSlice;
    let mut _19: *mut u8;
    let mut _20: ();
    let mut _21: T51_generated_5515cc7a453fbe40;
    let mut _22: T47_generated_5515cc7a453fbe40;
    let mut _23: T58_Location;
    let mut _24: usize;
    let mut _25: usize;
    let mut _26: *mut u8;
    let mut _28: usize;
    _6 = _0;
    _5 = f119_room(_6);
    _7 = f94_len(_1);
    _3 = f136_min(_5, _7);
    _10 = _0;
    _9 = f123_as_mut_slice(_10);
    _13 = _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
    _28 = _9.f1;
    _26 = _9.f0;
    _12 = T27_MutSlice { f0: _26, f1: _28 };
    _8 = f124_split_at_mut(_12, _13);
    _4 = _8.f1;
    {
        let mut storage = core::mem::MaybeUninit::<T51_generated_5515cc7a453fbe40>::uninit();
        _14 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T47_generated_5515cc7a453fbe40>::uninit();
            _19 = (&raw mut storage).cast::<u8>();
            _28 = _4.f1;
            _26 = _4.f0;
            _15 = T27_MutSlice { f0: _26, f1: _28 };
            _21 = f124_split_at_mut(_15, _3);
            _14.cast::<T51_generated_5515cc7a453fbe40>().write(_21);
            _22 = f117_split_at(_1, _3);
            _19.cast::<T47_generated_5515cc7a453fbe40>().write(_22);
            _28 = _19.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
            _26 = rt::non_null(_19.cast::<*mut u8>().read());
            _18 = T1_RefSlice { f0: _26, f1: _28 };
            _28 = _14.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
            _26 = rt::non_null(_14.cast::<*mut u8>().read());
            _17 = T27_MutSlice { f0: _26, f1: _28 };
            _23 = T58_Location::v0();
            _20 = f174_copy_from_slice(_17, _18, _23);
        }
    }
    _24 = _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
    _25 = rt::Int::add(_24, _3);
    _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().write(_25);
    _2 = rt::exact!(_3, usize, u32);
    return _2;
}

/// `core::slice::impl-RefSlice-a-T::get<slab::store::Slab, usize, impl core::slice::index::impl-SliceIndex-a-T-for-usize<slab::store::Slab>>`
#[inline]
pub unsafe fn f115_get(mut _0: T44_RefSlice, mut _1: usize) -> T29_Option {
    let mut _2: T29_Option;
    let mut _3: usize;
    let mut _4: T44_RefSlice;
    let mut _5: *mut u8;
    let mut _7: usize;
    _3 = _1;
    _7 = _0.f1;
    _5 = _0.f0;
    _4 = T44_RefSlice { f0: _5, f1: _7 };
    _2 = f260_get(_3, _4);
    return _2;
}

/// `alloc::vec::impl-Vec-T-A::as_slice<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f116_as_slice(mut _0: *mut u8) -> T1_RefSlice {
    let mut _1: T1_RefSlice;
    let mut _2: T1_RefSlice;
    let mut _3: T1_RefSlice;
    let mut _4: *mut u8;
    let mut _6: usize;
    _3 = f261_deref(_0);
    _6 = _3.f1;
    _4 = _3.f0;
    _2 = T1_RefSlice { f0: _4, f1: _6 };
    _6 = _2.f1;
    _4 = _2.f0;
    _1 = T1_RefSlice { f0: _4, f1: _6 };
    return _1;
}

/// `core::slice::impl-RefSlice-a-T::split_at<u8>`
#[inline]
pub unsafe fn f117_split_at(mut _0: T1_RefSlice, mut _1: usize) -> T47_generated_5515cc7a453fbe40 {
    let mut _2: T47_generated_5515cc7a453fbe40;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: T1_RefSlice;
    let mut _7: T1_RefSlice;
    let mut _8: T1_RefSlice;
    let mut _9: T1_RefSlice;
    let mut _10: *mut u8;
    let mut _11: usize;
    let mut _12: *mut u8;
    let mut _14: usize;
    _3 = _0.f0;
    _4 = _0.f1;
    _5 = f262_element(_3, _1);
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
    _2 = T47_generated_5515cc7a453fbe40 { f0: _6, f1: _8 };
    return _2;
}

/// `alloc::vec::impl-Vec-T::new<slab::store::Slab>`
#[inline]
pub unsafe fn f118_new() -> T9_Vec {
    let mut _0: T9_Vec;
    let mut _1: usize;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T10_Header;
    let mut _6: T11_Global;
    _1 = f263_dangling_address();
    _4 = core::ptr::without_provenance_mut::<u8>(0usize);
    _3 = _4.with_addr(_1);
    _2 = _3;
    _5 = T10_Header { f0: _2, f1: 0usize, f2: 0usize };
    _6 = T11_Global {  };
    _0 = T9_Vec { f0: _5, f1: _6 };
    return _0;
}

/// `slab::store::impl-Slab::room`
pub unsafe fn f119_room(mut _0: *mut u8) -> usize {
    let mut _1: usize;
    let mut _2: usize;
    let mut _3: *mut u8;
    let mut _4: usize;
    _3 = _0;
    _2 = f107_len(_3);
    _4 = _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
    _1 = rt::Int::sub(_2, _4);
    return _1;
}

/// `core::num::unsigned::arithmetic::impl-u32::saturating_add`
#[inline]
pub unsafe fn f120_saturating_add(mut _0: u32, mut _1: u32) -> u32 {
    let mut _2: u32;
    _2 = _0.saturating_add(_1);
    return _2;
}

/// `slab::store::impl-StreamSlab::forget_tail`
pub unsafe fn f121_forget_tail(mut _0: *mut u8, mut _1: u32) -> () {
    let mut _2: T16_Tail;
    let mut _3: bool;
    let mut _4: u32;
    let mut _5: T15_Option;
    let mut _9: u32;
    'b0: {
        'b1: {
            _9 = <T15_Option as rt::Enum>::variant(_0.wrapping_add(rt::pick(40, 64)), true);
            match _9 as u32 {
                1 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _2 = _0.wrapping_add(rt::pick(44, 72)).cast::<T16_Tail>().read();
            _4 = _2.f0;
            _3 = _4 == _1;
            if _3 {
                _5 = T15_Option::v0();
                _0.wrapping_add(rt::pick(40, 64)).cast::<T15_Option>().write(_5);
            }
            break 'b0;
        }
    }
    return ();
}

/// `core::option::Option::impl-PartialEq::eq<u32, impl core::cmp::scalars::impl-PartialEq-for-u32>`
#[inline]
pub unsafe fn f122_eq(mut _0: *mut u8, mut _1: *mut u8) -> bool {
    let mut _2: bool;
    let mut _3: u32;
    let mut _4: u32;
    let mut _5: bool;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _11: u32;
    _3 = <T14_Option as rt::Enum>::variant(_0, true);
    _4 = <T14_Option as rt::Enum>::variant(_1, true);
    _5 = _3 == _4;
    if _5 {
    } else {
        return false;
    }
    _11 = <T14_Option as rt::Enum>::variant(_0, true);
    match _11 as u32 {
        1 => {
            _6 = _0.wrapping_add(4);
            _7 = _1.wrapping_add(4);
            _2 = f264_eq(_6, _7);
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
#[inline]
pub unsafe fn f123_as_mut_slice(mut _0: *mut u8) -> T27_MutSlice {
    let mut _1: T27_MutSlice;
    let mut _2: T27_MutSlice;
    let mut _3: T27_MutSlice;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _7: usize;
    _4 = _0;
    _3 = f265_deref_mut(_4);
    _7 = _3.f1;
    _5 = _3.f0;
    _2 = T27_MutSlice { f0: _5, f1: _7 };
    _7 = _2.f1;
    _5 = _2.f0;
    _1 = T27_MutSlice { f0: _5, f1: _7 };
    return _1;
}

/// `core::slice::impl-MutSlice-a-T::split_at_mut<u8>`
#[inline]
pub unsafe fn f124_split_at_mut(mut _0: T27_MutSlice, mut _1: usize) -> T51_generated_5515cc7a453fbe40 {
    let mut _2: T51_generated_5515cc7a453fbe40;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: T27_MutSlice;
    let mut _7: T27_MutSlice;
    let mut _8: T27_MutSlice;
    let mut _9: T27_MutSlice;
    let mut _10: *mut u8;
    let mut _11: usize;
    let mut _12: *mut u8;
    let mut _14: usize;
    _3 = _0.f0;
    _4 = _0.f1;
    _5 = f262_element(_3, _1);
    _7 = T27_MutSlice { f0: _3, f1: _1 };
    _14 = _7.f1;
    _12 = _7.f0;
    _6 = T27_MutSlice { f0: _12, f1: _14 };
    _10 = _5;
    _11 = rt::Int::sub(_4, _1);
    _9 = T27_MutSlice { f0: _10, f1: _11 };
    _14 = _9.f1;
    _12 = _9.f0;
    _8 = T27_MutSlice { f0: _12, f1: _14 };
    _2 = T51_generated_5515cc7a453fbe40 { f0: _6, f1: _8 };
    return _2;
}

/// `alloc::vec::impl-Drop-for-Vec-T-A::drop<u32, alloc::alloc::Global, impl core::ops::impl-Drop-for-T<u32>, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<alloc::alloc::Global>>`
pub unsafe fn f125_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: T13_Header;
    let mut _3: *mut u8;
    let mut _4: ();
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: T11_Global;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: ();
    let mut _11: usize;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _14: T11_Global;
    let mut _15: *mut u8;
    let mut _19: ();
    _1 = _0;
    _3 = _1;
    _4 = f266_truncate(_3, 0usize);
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
        _10 = f267_deallocate_in(_8, _9, _11);
        _12 = _1.wrapping_add(rt::pick(12, 24));
        _14 = _5.cast::<T11_Global>().read();
        _12.cast::<T11_Global>().write(_14);
        _13 = ();
    }
    _15 = _0.wrapping_add(rt::pick(12, 24));
    _19 = f268_drop(_15);
    return ();
}

/// `alloc::vec::impl-Vec-T-A-2::len<slab::store::Slab, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f126_len(mut _0: *mut u8) -> usize {
    let mut _1: usize;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    _3 = _0;
    _2 = _3;
    _1 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    return _1;
}

/// `core::result::impl-Result-T-E::unwrap_or<u32, core::num::TryFromIntError, impl core::ops::impl-Drop-for-T<u32>, impl core::ops::impl-Drop-for-T<core::num::TryFromIntError>>`
#[inline]
pub unsafe fn f127_unwrap_or(mut _0: T36_Result, mut _1: u32) -> u32 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: u32;
    let mut _5: u32;
    let mut _6: bool;
    let mut _7: bool;
    let mut _8: *mut u8;
    let mut _11: u32;
    let mut _12: ();
    {
        let mut storage = core::mem::MaybeUninit::<T36_Result>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<u32>::uninit();
            _3 = (&raw mut storage).cast::<u8>();
            _6 = false;
            _7 = false;
            _2.cast::<T36_Result>().write(_0);
            _7 = true;
            _3.cast::<u32>().write(_1);
            _6 = true;
            _11 = <T36_Result as rt::Enum>::variant(_2, true);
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
                _12 = f269_drop(_8);
            }
            _6 = false;
            if _7 {
                _8 = _2;
                _12 = f270_drop(_8);
            }
            _7 = false;
            return _4;
        }
    }
    rt::unreachable()
}

/// `alloc::vec::impl-Vec-T::new<u8>`
#[inline]
pub unsafe fn f128_new() -> T49_Vec {
    let mut _0: T49_Vec;
    let mut _1: usize;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T50_Header;
    let mut _6: T11_Global;
    _1 = f271_dangling_address();
    _4 = core::ptr::without_provenance_mut::<u8>(0usize);
    _3 = _4.with_addr(_1);
    _2 = _3;
    _5 = T50_Header { f0: _2, f1: 0usize, f2: 0usize };
    _6 = T11_Global {  };
    _0 = T49_Vec { f0: _5, f1: _6 };
    return _0;
}

/// `alloc::vec::impl-Drop-for-Vec-T-A::drop<u8, alloc::alloc::Global, impl core::ops::impl-Drop-for-T<u8>, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<alloc::alloc::Global>>`
pub unsafe fn f129_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: T50_Header;
    let mut _3: *mut u8;
    let mut _4: ();
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: T11_Global;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: ();
    let mut _11: usize;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _14: T11_Global;
    let mut _15: *mut u8;
    let mut _19: ();
    _1 = _0;
    _3 = _1;
    _4 = f272_truncate(_3, 0usize);
    _2 = _1.cast::<T50_Header>().read();
    {
        let mut storage = core::mem::MaybeUninit::<T11_Global>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _6 = _1.wrapping_add(rt::pick(12, 24));
        _7 = _6.cast::<T11_Global>().read();
        _5.cast::<T11_Global>().write(_7);
        _8 = _5;
        _9 = _2.f0;
        _11 = _2.f1;
        _10 = f273_deallocate_in(_8, _9, _11);
        _12 = _1.wrapping_add(rt::pick(12, 24));
        _14 = _5.cast::<T11_Global>().read();
        _12.cast::<T11_Global>().write(_14);
        _13 = ();
    }
    _15 = _0.wrapping_add(rt::pick(12, 24));
    _19 = f268_drop(_15);
    return ();
}

/// `slab::store::impl-StreamSlab::leave`
pub unsafe fn f130_leave(mut _0: *mut u8, mut _1: u32) -> () {
    let mut _2: bool;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: T14_Option;
    let mut _7: T14_Option;
    let mut _8: bool;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: *mut u8;
    let mut _12: T14_Option;
    let mut _13: T14_Option;
    let mut _14: *mut u8;
    let mut _15: ();
    {
        let mut storage = core::mem::MaybeUninit::<T14_Option>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _3 = _0.wrapping_add(rt::pick(24, 48));
        _6 = T14_Option::v1(_1);
        _5.cast::<T14_Option>().write(_6);
        _4 = _5;
        _2 = f122_eq(_3, _4);
    }
    if _2 {
        _7 = T14_Option::v0();
        _0.wrapping_add(rt::pick(24, 48)).cast::<T14_Option>().write(_7);
    }
    {
        let mut storage = core::mem::MaybeUninit::<T14_Option>::uninit();
        _11 = (&raw mut storage).cast::<u8>();
        _9 = _0.wrapping_add(rt::pick(32, 56));
        _12 = T14_Option::v1(_1);
        _11.cast::<T14_Option>().write(_12);
        _10 = _11;
        _8 = f122_eq(_9, _10);
    }
    if _8 {
        _13 = T14_Option::v0();
        _0.wrapping_add(rt::pick(32, 56)).cast::<T14_Option>().write(_13);
    }
    _14 = _0;
    _15 = f121_forget_tail(_14, _1);
    return ();
}

/// `alloc::vec::impl-Vec-T::new<slab::cases::Written>`
#[inline]
pub unsafe fn f131_new() -> T52_Vec {
    let mut _0: T52_Vec;
    let mut _1: usize;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T53_Header;
    let mut _6: T11_Global;
    _1 = f274_dangling_address();
    _4 = core::ptr::without_provenance_mut::<u8>(0usize);
    _3 = _4.with_addr(_1);
    _2 = _3;
    _5 = T53_Header { f0: _2, f1: 0usize, f2: 0usize };
    _6 = T11_Global {  };
    _0 = T52_Vec { f0: _5, f1: _6 };
    return _0;
}

/// `alloc::vec::impl-Vec-T::new<slab::cache::TrackId>`
#[inline]
pub unsafe fn f132_new() -> T54_Vec {
    let mut _0: T54_Vec;
    let mut _1: usize;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T55_Header;
    let mut _6: T11_Global;
    _1 = f275_dangling_address();
    _4 = core::ptr::without_provenance_mut::<u8>(0usize);
    _3 = _4.with_addr(_1);
    _2 = _3;
    _5 = T55_Header { f0: _2, f1: 0usize, f2: 0usize };
    _6 = T11_Global {  };
    _0 = T54_Vec { f0: _5, f1: _6 };
    return _0;
}

/// `alloc::vec::impl-Vec-T-A::push<slab::cache::TrackId, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f133_push(mut _0: *mut u8, mut _1: T2_TrackId) -> () {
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
        _8 = size_of::<T2_TrackId>();
        _7 = f222_doubled(_4, _8);
        _10 = _0.wrapping_add(rt::pick(12, 24));
        _11 = rt::non_null(_2.cast::<*mut u8>().read());
        _9 = f276_grow_to(_10, _11, _4, _7);
        _2.cast::<*mut u8>().write(_9);
        _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().write(_7);
    }
    _13 = rt::non_null(_2.cast::<*mut u8>().read());
    _12 = f277_slot(_13, _4);
    _12.cast::<T2_TrackId>().write(_1);
    _14 = ();
    _15 = rt::Int::add(_4, 1usize);
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_15);
    return ();
}

/// `core::slice::iter::impl-RefSlice-a-T::iter<u8>`
pub unsafe fn f134_iter(mut _0: T1_RefSlice) -> T56_Iter {
    let mut _1: T56_Iter;
    let mut _2: T1_RefSlice;
    let mut _3: *mut u8;
    let mut _5: usize;
    _5 = _0.f1;
    _3 = _0.f0;
    _2 = T1_RefSlice { f0: _3, f1: _5 };
    _1 = T56_Iter { f0: _2, f1: 0usize };
    return _1;
}

/// `core::slice::iter::impl-Iterator-for-Iter-a-T::next<u8>`
pub unsafe fn f135_next(mut _0: *mut u8) -> T29_Option {
    let mut _1: T29_Option;
    let mut _2: T1_RefSlice;
    let mut _3: usize;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: T29_Option;
    let mut _7: usize;
    let mut _8: *mut u8;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _12: usize;
    let mut _16: *mut u8;
    _2 = _0.cast::<T1_RefSlice>().read();
    _3 = _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _5 = _2.f1;
    _4 = _3 >= _5;
    if _4 {
        _6 = T29_Option::v0();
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
    _1 = T29_Option::v1(_8);
    return _1;
}

/// `core::cmp::impl-usize::min`
#[inline]
pub unsafe fn f136_min(mut _0: usize, mut _1: usize) -> usize {
    let mut _2: usize;
    _2 = Ord::min(_0, _1);
    return _2;
}

/// `slab::cases::payload`
pub unsafe fn f137_payload(mut _0: T1_RefSlice, mut _1: usize) -> T1_RefSlice {
    let mut _2: T1_RefSlice;
    let mut _3: T1_RefSlice;
    let mut _4: *mut u8;
    let mut _5: T1_RefSlice;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: T47_generated_5515cc7a453fbe40;
    let mut _9: *mut u8;
    let mut _11: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T47_generated_5515cc7a453fbe40>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _5 = _0;
        _7 = f94_len(_0);
        _6 = f136_min(_1, _7);
        _8 = f117_split_at(_5, _6);
        _4.cast::<T47_generated_5515cc7a453fbe40>().write(_8);
        _11 = _4.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
        _9 = rt::non_null(_4.cast::<*mut u8>().read());
        _3 = T1_RefSlice { f0: _9, f1: _11 };
    }
    _11 = _3.f1;
    _9 = _3.f0;
    _2 = T1_RefSlice { f0: _9, f1: _11 };
    return _2;
}

/// `alloc::vec::impl-DerefSlice-for-Vec-T-A::deref<slab::cache::TrackId, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f138_deref(mut _0: *mut u8) -> T61_RefSlice {
    let mut _1: T61_RefSlice;
    let mut _2: T61_RefSlice;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T61_RefSlice;
    let mut _6: T61_RefSlice;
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
    _6 = f278_from_raw_parts(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T61_RefSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T61_RefSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T61_RefSlice { f0: _10, f1: _12 };
    return _1;
}

/// `core::slice::impl-RefSlice-a-T::get<slab::cache::TrackId, usize, impl core::slice::index::impl-SliceIndex-a-T-for-usize<slab::cache::TrackId>>`
#[inline]
pub unsafe fn f139_get(mut _0: T61_RefSlice, mut _1: usize) -> T29_Option {
    let mut _2: T29_Option;
    let mut _3: usize;
    let mut _4: T61_RefSlice;
    let mut _5: *mut u8;
    let mut _7: usize;
    _3 = _1;
    _7 = _0.f1;
    _5 = _0.f0;
    _4 = T61_RefSlice { f0: _5, f1: _7 };
    _2 = f279_get(_3, _4);
    return _2;
}

/// `alloc::vec::impl-Vec-T-A::push<slab::cases::Written, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f140_push(mut _0: *mut u8, mut _1: T57_Written) -> () {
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
        _8 = size_of::<T57_Written>();
        _7 = f222_doubled(_4, _8);
        _10 = _0.wrapping_add(rt::pick(12, 24));
        _11 = rt::non_null(_2.cast::<*mut u8>().read());
        _9 = f280_grow_to(_10, _11, _4, _7);
        _2.cast::<*mut u8>().write(_9);
        _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().write(_7);
    }
    _13 = rt::non_null(_2.cast::<*mut u8>().read());
    _12 = f281_slot(_13, _4);
    _12.cast::<T57_Written>().write(_1);
    _14 = ();
    _15 = rt::Int::add(_4, 1usize);
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_15);
    return ();
}

/// `alloc::vec::impl-DerefSliceMut-for-Vec-T-A::deref_mut<slab::cases::Written, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f141_deref_mut(mut _0: *mut u8) -> T62_MutSlice {
    let mut _1: T62_MutSlice;
    let mut _2: T62_MutSlice;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T62_MutSlice;
    let mut _6: T62_MutSlice;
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
    _6 = f282_from_raw_parts_mut(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T62_MutSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T62_MutSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T62_MutSlice { f0: _10, f1: _12 };
    return _1;
}

/// `core::slice::ends::impl-MutSlice-a-T::last_mut<slab::cases::Written>`
#[inline]
pub unsafe fn f142_last_mut(mut _0: T62_MutSlice) -> T29_Option {
    let mut _1: T29_Option;
    let mut _2: usize;
    let mut _3: T60_RefSlice;
    let mut _4: bool;
    let mut _5: T29_Option;
    let mut _6: *mut u8;
    let mut _8: T62_MutSlice;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _12: usize;
    _12 = _0.f1;
    _10 = _0.f0;
    _3 = T60_RefSlice { f0: _10, f1: _12 };
    _2 = f283_len(_3);
    _4 = _2 == 0usize;
    if _4 {
        _5 = T29_Option::v0();
        return _5;
    }
    _9 = rt::Int::sub(_2, 1usize);
    _12 = _0.f1;
    _10 = _0.f0;
    _8 = T62_MutSlice { f0: _10, f1: _12 };
    _6 = f284_index_mut(_8, _9);
    _1 = T29_Option::v1(_6);
    return _1;
}

/// `alloc::vec::editing::impl-Vec-T-A::extend_from_slice<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::clone::impl-Clone-for-T<u8>>`
pub unsafe fn f143_extend_from_slice(mut _0: *mut u8, mut _1: T1_RefSlice) -> () {
    let mut _2: bool;
    let mut _4: *mut u8;
    let mut _5: T82_closure_1;
    let mut _6: ();
    let mut _8: *mut u8;
    let mut _9: T1_RefSlice;
    let mut _10: ();
    let mut _11: *mut u8;
    let mut _13: usize;
    _2 = f285_clones_in_bulk();
    if _2 {
        _5 = T82_closure_1 { f0: _1 };
        _4 = _0;
        _6 = f286_replace_with(_4, _5);
    } else {
        _13 = _1.f1;
        _11 = _1.f0;
        _9 = T1_RefSlice { f0: _11, f1: _13 };
        _8 = _0;
        _10 = f287_append_clones(_8, _9);
    }
    return ();
}

/// `core::slice::impl-MutSlice-a-T::get_mut<slab::cases::Written, usize, impl core::slice::index::impl-SliceIndex-a-mut-T-for-usize<slab::cases::Written>>`
#[inline]
pub unsafe fn f144_get_mut(mut _0: T62_MutSlice, mut _1: usize) -> T29_Option {
    let mut _2: T29_Option;
    let mut _3: usize;
    let mut _4: T62_MutSlice;
    let mut _5: *mut u8;
    let mut _7: usize;
    _3 = _1;
    _7 = _0.f1;
    _5 = _0.f0;
    _4 = T62_MutSlice { f0: _5, f1: _7 };
    _2 = f288_get(_3, _4);
    return _2;
}

/// `alloc::vec::impl-DerefSlice-for-Vec-T-A::deref<slab::cases::Written, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f145_deref(mut _0: *mut u8) -> T60_RefSlice {
    let mut _1: T60_RefSlice;
    let mut _2: T60_RefSlice;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T60_RefSlice;
    let mut _6: T60_RefSlice;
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
    _6 = f289_from_raw_parts(_7, _9);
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

/// `core::slice::ends::impl-RefSlice-a-T::last<slab::cases::Written>`
#[inline]
pub unsafe fn f146_last(mut _0: T60_RefSlice) -> T29_Option {
    let mut _1: T29_Option;
    let mut _2: usize;
    let mut _3: bool;
    let mut _4: T29_Option;
    let mut _5: *mut u8;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _9: usize;
    let mut _13: *mut u8;
    _2 = f283_len(_0);
    _3 = _2 == 0usize;
    if _3 {
        _4 = T29_Option::v0();
        return _4;
    }
    _6 = rt::Int::sub(_2, 1usize);
    _9 = _0.f1;
    _7 = _0.f0;
    _9 = rt::Int::sub(_9, _6);
    _9 = rt::Int::sub(_9, 1usize);
    _13 = _7.cast::<T57_Written>().wrapping_add(_6).cast::<u8>();
    _5 = _13;
    _1 = T29_Option::v1(_5);
    return _1;
}

/// `core::slice::impl-RefSlice-a-T::get<slab::cases::Written, usize, impl core::slice::index::impl-SliceIndex-a-T-for-usize<slab::cases::Written>>`
#[inline]
pub unsafe fn f147_get(mut _0: T60_RefSlice, mut _1: usize) -> T29_Option {
    let mut _2: T29_Option;
    let mut _3: usize;
    let mut _4: T60_RefSlice;
    let mut _5: *mut u8;
    let mut _7: usize;
    _3 = _1;
    _7 = _0.f1;
    _5 = _0.f0;
    _4 = T60_RefSlice { f0: _5, f1: _7 };
    _2 = f290_get(_3, _4);
    return _2;
}

/// `slab::cases::forget_pins`
pub unsafe fn f148_forget_pins(mut _0: *mut u8, mut _1: *mut u8) -> () {
    let mut _2: usize;
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: usize;
    let mut _7: bool;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: T29_Option;
    let mut _11: T62_MutSlice;
    let mut _12: *mut u8;
    let mut _13: *mut u8;
    let mut _14: bool;
    let mut _15: bool;
    let mut _16: T0_GroupId;
    let mut _20: u32;
    _2 = 0usize;
    'b0: {
        'b1: {
            _3 = _2;
            _5 = _1;
            _4 = f154_len(_5);
            'b2: {
                'b3: {
                    _6 = _4;
                    'b4: {
                        'l5: loop {
                            _7 = _3 < _6;
                            if _7 {
                                _8 = _3;
                                _9 = _3.wrapping_add(1usize);
                                _3 = _9;
                                'b6: {
                                    'b7: {
                                        _12 = _1;
                                        _11 = f141_deref_mut(_12);
                                        _10 = f144_get_mut(_11, _8);
                                        _20 = rt::Enum::variant_of(&_10);
                                        match _20 as u32 {
                                            1 => {
                                            }
                                            _ => {
                                                break 'b7;
                                            }
                                        }
                                        _13 = rt::field::<_, *mut u8>(&_10, 1, 0);
                                        _16 = _13.cast::<T0_GroupId>().read();
                                        _15 = f6_contains(_0, _16);
                                        _14 = !_15;
                                        if _14 {
                                            _13.wrapping_add(rt::pick(28, 40)).cast::<u32>().write(0u32);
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

/// `core::option::impl-Option-T::is_none<slab::arena::GroupId>`
#[inline]
pub unsafe fn f149_is_none(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _5: u32;
    _5 = <T3_Option as rt::Enum>::variant(_0, true);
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
pub unsafe fn f150_swap_remove(mut _0: *mut u8, mut _1: usize, mut _2: T58_Location) -> T2_TrackId {
    let mut _3: T2_TrackId;
    let mut _4: usize;
    let mut _5: T2_TrackId;
    let mut _6: *mut u8;
    let mut _7: bool;
    let mut _8: T83_RefStr;
    let mut _9: *mut u8;
    let mut _10: T1_RefSlice;
    let mut _11: T84_generated_7f443bcd057b90f4;
    let mut _12: *mut u8;
    let mut _13: bool;
    let mut _14: usize;
    let mut _15: T2_TrackId;
    let mut _16: *mut u8;
    let mut _19: usize;
    _6 = _0;
    _4 = f291_len(_6);
    _7 = _4 <= _1;
    if _7 {
        _9 = S0_string_0.get();
        _19 = 19usize;
        _10 = T1_RefSlice { f0: _9, f1: _19 };
        _8 = T83_RefStr { f0: _10 };
        _11 = f292_abort(_8, _2);
        rt::unreachable();
    }
    _12 = _0;
    _5 = f293_remove_last(_12);
    _14 = rt::Int::sub(_4, 1usize);
    _13 = _1 == _14;
    if _13 {
        _15 = _5;
        return _15;
    }
    _16 = _0;
    _3 = f294_replace(_16, _1, _5);
    return _3;
}

/// `core::num::unsigned::arithmetic::impl-u64::wrapping_mul`
#[inline]
pub unsafe fn f151_wrapping_mul(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64;
    _2 = _0.wrapping_mul(_1);
    return _2;
}

/// `core::num::unsigned::arithmetic::impl-u64::wrapping_add`
#[inline]
pub unsafe fn f152_wrapping_add(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64;
    _2 = _0.wrapping_add(_1);
    return _2;
}

/// `slab::cases::fold`
pub unsafe fn f153_fold(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64;
    let mut _3: u64;
    _3 = _0 ^ _1;
    _2 = f151_wrapping_mul(_3, 1099511628211u64);
    return _2;
}

/// `alloc::vec::impl-Vec-T-A-2::len<slab::cases::Written, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f154_len(mut _0: *mut u8) -> usize {
    let mut _1: usize;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    _3 = _0;
    _2 = _3;
    _1 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    return _1;
}

/// `alloc::vec::editing::impl-Vec-T-A::swap_remove<slab::cases::Written, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f155_swap_remove(mut _0: *mut u8, mut _1: usize, mut _2: T58_Location) -> T57_Written {
    let mut _3: T57_Written;
    let mut _4: usize;
    let mut _5: T57_Written;
    let mut _6: *mut u8;
    let mut _7: bool;
    let mut _8: T83_RefStr;
    let mut _9: *mut u8;
    let mut _10: T1_RefSlice;
    let mut _11: T84_generated_7f443bcd057b90f4;
    let mut _12: *mut u8;
    let mut _13: bool;
    let mut _14: usize;
    let mut _15: T57_Written;
    let mut _16: *mut u8;
    let mut _19: usize;
    _6 = _0;
    _4 = f154_len(_6);
    _7 = _4 <= _1;
    if _7 {
        _9 = S0_string_0.get();
        _19 = 19usize;
        _10 = T1_RefSlice { f0: _9, f1: _19 };
        _8 = T83_RefStr { f0: _10 };
        _11 = f292_abort(_8, _2);
        rt::unreachable();
    }
    _12 = _0;
    _5 = f295_remove_last(_12);
    _14 = rt::Int::sub(_4, 1usize);
    _13 = _1 == _14;
    if _13 {
        _15 = _5;
        return _15;
    }
    _16 = _0;
    _3 = f296_replace(_16, _1, _5);
    return _3;
}

/// `slab::cases::Written::impl-Drop::drop`
#[inline]
pub unsafe fn f156_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0.wrapping_add(16);
    _5 = f129_drop(_1);
    return ();
}

/// `core::slice::iter::impl-RefSlice-a-T::iter<slab::cases::Written>`
pub unsafe fn f157_iter(mut _0: T60_RefSlice) -> T59_Iter {
    let mut _1: T59_Iter;
    let mut _2: T60_RefSlice;
    let mut _3: *mut u8;
    let mut _5: usize;
    _5 = _0.f1;
    _3 = _0.f0;
    _2 = T60_RefSlice { f0: _3, f1: _5 };
    _1 = T59_Iter { f0: _2, f1: 0usize };
    return _1;
}

/// `core::slice::iter::impl-Iterator-for-Iter-a-T::next<slab::cases::Written>`
pub unsafe fn f158_next(mut _0: *mut u8) -> T29_Option {
    let mut _1: T29_Option;
    let mut _2: T60_RefSlice;
    let mut _3: usize;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: T29_Option;
    let mut _7: usize;
    let mut _8: *mut u8;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _12: usize;
    let mut _16: *mut u8;
    _2 = _0.cast::<T60_RefSlice>().read();
    _3 = _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _5 = _2.f1;
    _4 = _3 >= _5;
    if _4 {
        _6 = T29_Option::v0();
        return _6;
    }
    _7 = rt::Int::add(_3, 1usize);
    _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_7);
    _9 = _3;
    _12 = _2.f1;
    _10 = _2.f0;
    _12 = rt::Int::sub(_12, _9);
    _12 = rt::Int::sub(_12, 1usize);
    _16 = _10.cast::<T57_Written>().wrapping_add(_9).cast::<u8>();
    _8 = _16;
    _1 = T29_Option::v1(_8);
    return _1;
}

/// `slab::cases::matches`
pub unsafe fn f159_matches(mut _0: *mut u8, mut _1: *mut u8) -> T63_Option {
    let mut _2: T63_Option;
    let mut _3: T1_RefSlice;
    let mut _4: bool;
    let mut _5: bool;
    let mut _6: T0_GroupId;
    let mut _7: T63_Option;
    let mut _8: *mut u8;
    let mut _9: T85_RangeInclusive;
    let mut _10: *mut u8;
    let mut _11: T14_Option;
    let mut _12: *mut u8;
    let mut _13: u32;
    let mut _14: *mut u8;
    let mut _15: *mut u8;
    let mut _16: T1_RefSlice;
    let mut _17: T4_Option;
    let mut _18: T0_GroupId;
    let mut _19: T1_RefSlice;
    let mut _20: T63_Option;
    let mut _21: bool;
    let mut _22: bool;
    let mut _23: usize;
    let mut _24: usize;
    let mut _25: T1_RefSlice;
    let mut _26: T63_Option;
    let mut _27: T47_generated_5515cc7a453fbe40;
    let mut _28: T1_RefSlice;
    let mut _29: usize;
    let mut _30: T1_RefSlice;
    let mut _31: T1_RefSlice;
    let mut _32: bool;
    let mut _33: bool;
    let mut _34: *mut u8;
    let mut _35: *mut u8;
    let mut _36: T63_Option;
    let mut _37: T1_RefSlice;
    let mut _38: *mut u8;
    let mut _40: usize;
    let mut _41: u32;
    let mut _42: ();
    _6 = _1.cast::<T0_GroupId>().read();
    _5 = f6_contains(_0, _6);
    _4 = !_5;
    if _4 {
        _7 = T63_Option::v0();
        return _7;
    }
    _8 = _1.wrapping_add(16);
    _3 = f116_as_slice(_8);
    _9 = f297_new(0u32, 4294967295u32);
    'b0: {
        'b1: {
            {
                let mut storage = core::mem::MaybeUninit::<T85_RangeInclusive>::uninit();
                _10 = (&raw mut storage).cast::<u8>();
                _10.cast::<T85_RangeInclusive>().write(_9);
                'b2: {
                    'l3: loop {
                        _12 = _10;
                        _11 = f298_next(_12);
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
                                            _20 = T63_Option::v1(_21);
                                            _38 = _10;
                                            _42 = f299_drop(_38);
                                            return _20;
                                        }
                                        _25 = _14.cast::<T1_RefSlice>().read();
                                        _23 = f94_len(_25);
                                        _24 = f94_len(_3);
                                        _22 = _23 > _24;
                                        if _22 {
                                            _26 = T63_Option::v1(false);
                                            _38 = _10;
                                            _42 = f299_drop(_38);
                                            return _26;
                                        }
                                        _28 = _3;
                                        _30 = _14.cast::<T1_RefSlice>().read();
                                        _29 = f94_len(_30);
                                        _27 = f117_split_at(_28, _29);
                                        _31 = _27.f0;
                                        _15.cast::<T1_RefSlice>().write(_31);
                                        _16 = _27.f1;
                                        _34 = _15;
                                        _35 = _14;
                                        _33 = f179_eq(_34, _35);
                                        _32 = !_33;
                                        if _32 {
                                            _36 = T63_Option::v1(false);
                                            _38 = _10;
                                            _42 = f299_drop(_38);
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
                _42 = f299_drop(_38);
            }
            break 'b0;
        }
    }
    _2 = T63_Option::v1(false);
    return _2;
}

/// `core::slice::iter::Iter::impl-Drop::drop<slab::cases::Written>`
#[inline]
pub unsafe fn f160_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `core::slice::iter::Iter::impl-Drop::drop<u8>`
#[inline]
pub unsafe fn f161_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `alloc::vec::impl-Drop-for-Vec-T-A::drop<slab::cache::TrackId, alloc::alloc::Global, impl core::ops::impl-Drop-for-T<slab::cache::TrackId>, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<alloc::alloc::Global>>`
pub unsafe fn f162_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: T55_Header;
    let mut _3: *mut u8;
    let mut _4: ();
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: T11_Global;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: ();
    let mut _11: usize;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _14: T11_Global;
    let mut _15: *mut u8;
    let mut _19: ();
    _1 = _0;
    _3 = _1;
    _4 = f300_truncate(_3, 0usize);
    _2 = _1.cast::<T55_Header>().read();
    {
        let mut storage = core::mem::MaybeUninit::<T11_Global>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _6 = _1.wrapping_add(rt::pick(12, 24));
        _7 = _6.cast::<T11_Global>().read();
        _5.cast::<T11_Global>().write(_7);
        _8 = _5;
        _9 = _2.f0;
        _11 = _2.f1;
        _10 = f301_deallocate_in(_8, _9, _11);
        _12 = _1.wrapping_add(rt::pick(12, 24));
        _14 = _5.cast::<T11_Global>().read();
        _12.cast::<T11_Global>().write(_14);
        _13 = ();
    }
    _15 = _0.wrapping_add(rt::pick(12, 24));
    _19 = f268_drop(_15);
    return ();
}

/// `alloc::vec::impl-Drop-for-Vec-T-A::drop<slab::cases::Written, alloc::alloc::Global, impl slab::cases::Written::impl-Drop, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<alloc::alloc::Global>>`
pub unsafe fn f163_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: T53_Header;
    let mut _3: *mut u8;
    let mut _4: ();
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: T11_Global;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: ();
    let mut _11: usize;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _14: T11_Global;
    let mut _15: *mut u8;
    let mut _19: ();
    _1 = _0;
    _3 = _1;
    _4 = f302_truncate(_3, 0usize);
    _2 = _1.cast::<T53_Header>().read();
    {
        let mut storage = core::mem::MaybeUninit::<T11_Global>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _6 = _1.wrapping_add(rt::pick(12, 24));
        _7 = _6.cast::<T11_Global>().read();
        _5.cast::<T11_Global>().write(_7);
        _8 = _5;
        _9 = _2.f0;
        _11 = _2.f1;
        _10 = f303_deallocate_in(_8, _9, _11);
        _12 = _1.wrapping_add(rt::pick(12, 24));
        _14 = _5.cast::<T11_Global>().read();
        _12.cast::<T11_Global>().write(_14);
        _13 = ();
    }
    _15 = _0.wrapping_add(rt::pick(12, 24));
    _19 = f268_drop(_15);
    return ();
}

/// `alloc::vec::impl-Vec-T::new<slab::cases::Held>`
#[inline]
pub unsafe fn f164_new() -> T64_Vec {
    let mut _0: T64_Vec;
    let mut _1: usize;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T65_Header;
    let mut _6: T11_Global;
    _1 = f304_dangling_address();
    _4 = core::ptr::without_provenance_mut::<u8>(0usize);
    _3 = _4.with_addr(_1);
    _2 = _3;
    _5 = T65_Header { f0: _2, f1: 0usize, f2: 0usize };
    _6 = T11_Global {  };
    _0 = T64_Vec { f0: _5, f1: _6 };
    return _0;
}

/// `slab::cases::copy`
pub unsafe fn f165_copy(mut _0: T1_RefSlice) -> T49_Vec {
    let mut _1: T49_Vec;
    let mut _2: *mut u8;
    let mut _3: T49_Vec;
    let mut _5: *mut u8;
    let mut _6: T1_RefSlice;
    let mut _7: ();
    let mut _8: *mut u8;
    let mut _10: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T49_Vec>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _3 = f128_new();
        _2.cast::<T49_Vec>().write(_3);
        _10 = _0.f1;
        _8 = _0.f0;
        _6 = T1_RefSlice { f0: _8, f1: _10 };
        _5 = _2;
        _7 = f143_extend_from_slice(_5, _6);
        _1 = _2.cast::<T49_Vec>().read();
    }
    return _1;
}

/// `alloc::vec::impl-Vec-T-A::push<slab::cases::Held, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f166_push(mut _0: *mut u8, mut _1: T66_Held) -> () {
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
        _8 = size_of::<T66_Held>();
        _7 = f222_doubled(_4, _8);
        _10 = _0.wrapping_add(rt::pick(12, 24));
        _11 = rt::non_null(_2.cast::<*mut u8>().read());
        _9 = f305_grow_to(_10, _11, _4, _7);
        _2.cast::<*mut u8>().write(_9);
        _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().write(_7);
    }
    _13 = rt::non_null(_2.cast::<*mut u8>().read());
    _12 = f306_slot(_13, _4);
    _12.cast::<T66_Held>().write(_1);
    _14 = ();
    _15 = rt::Int::add(_4, 1usize);
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_15);
    return ();
}

/// `alloc::vec::impl-DerefSliceMut-for-Vec-T-A::deref_mut<slab::cases::Held, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f167_deref_mut(mut _0: *mut u8) -> T69_MutSlice {
    let mut _1: T69_MutSlice;
    let mut _2: T69_MutSlice;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T69_MutSlice;
    let mut _6: T69_MutSlice;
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
    _6 = f307_from_raw_parts_mut(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T69_MutSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T69_MutSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T69_MutSlice { f0: _10, f1: _12 };
    return _1;
}

/// `core::slice::ends::impl-MutSlice-a-T::last_mut<slab::cases::Held>`
#[inline]
pub unsafe fn f168_last_mut(mut _0: T69_MutSlice) -> T29_Option {
    let mut _1: T29_Option;
    let mut _2: usize;
    let mut _3: T68_RefSlice;
    let mut _4: bool;
    let mut _5: T29_Option;
    let mut _6: *mut u8;
    let mut _8: T69_MutSlice;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _12: usize;
    _12 = _0.f1;
    _10 = _0.f0;
    _3 = T68_RefSlice { f0: _10, f1: _12 };
    _2 = f308_len(_3);
    _4 = _2 == 0usize;
    if _4 {
        _5 = T29_Option::v0();
        return _5;
    }
    _9 = rt::Int::sub(_2, 1usize);
    _12 = _0.f1;
    _10 = _0.f0;
    _8 = T69_MutSlice { f0: _10, f1: _12 };
    _6 = f309_index_mut(_8, _9);
    _1 = T29_Option::v1(_6);
    return _1;
}

/// `alloc::vec::impl-DerefSlice-for-Vec-T-A::deref<slab::cases::Held, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f169_deref(mut _0: *mut u8) -> T68_RefSlice {
    let mut _1: T68_RefSlice;
    let mut _2: T68_RefSlice;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T68_RefSlice;
    let mut _6: T68_RefSlice;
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
    _6 = f310_from_raw_parts(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T68_RefSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T68_RefSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T68_RefSlice { f0: _10, f1: _12 };
    return _1;
}

/// `core::slice::impl-RefSlice-a-T::get<slab::cases::Held, usize, impl core::slice::index::impl-SliceIndex-a-T-for-usize<slab::cases::Held>>`
#[inline]
pub unsafe fn f170_get(mut _0: T68_RefSlice, mut _1: usize) -> T29_Option {
    let mut _2: T29_Option;
    let mut _3: usize;
    let mut _4: T68_RefSlice;
    let mut _5: *mut u8;
    let mut _7: usize;
    _3 = _1;
    _7 = _0.f1;
    _5 = _0.f0;
    _4 = T68_RefSlice { f0: _5, f1: _7 };
    _2 = f311_get(_3, _4);
    return _2;
}

/// `slab::cases::short`
pub unsafe fn f171_short(mut _0: usize) -> u32 {
    let mut _1: u32;
    let mut _2: T36_Result;
    _2 = f79_try_from(_0);
    _1 = f127_unwrap_or(_2, 4294967295u32);
    return _1;
}

/// `core::slice::ends::impl-RefSlice-a-T::first<slab::cases::Held>`
#[inline]
pub unsafe fn f172_first(mut _0: T68_RefSlice) -> T29_Option {
    let mut _1: T29_Option;
    let mut _2: bool;
    let mut _3: usize;
    let mut _4: T29_Option;
    let mut _5: *mut u8;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _9: usize;
    let mut _13: *mut u8;
    _3 = f308_len(_0);
    _2 = _3 == 0usize;
    if _2 {
        _4 = T29_Option::v0();
        return _4;
    }
    _6 = 0usize;
    _9 = _0.f1;
    _7 = _0.f0;
    _9 = rt::Int::sub(_9, _6);
    _9 = rt::Int::sub(_9, 1usize);
    _13 = _7.cast::<T66_Held>().wrapping_add(_6).cast::<u8>();
    _5 = _13;
    _1 = T29_Option::v1(_5);
    return _1;
}

/// `core::option::impl-Option-T::is_some<slab::store::SliceRef>`
#[inline]
pub unsafe fn f173_is_some(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _5: u32;
    _5 = <T24_Option as rt::Enum>::variant(_0, true);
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
pub unsafe fn f174_copy_from_slice(mut _0: T27_MutSlice, mut _1: T1_RefSlice, mut _2: T58_Location) -> () {
    let mut _3: usize;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: T1_RefSlice;
    let mut _7: T83_RefStr;
    let mut _8: *mut u8;
    let mut _9: T1_RefSlice;
    let mut _10: T84_generated_7f443bcd057b90f4;
    let mut _11: bool;
    let mut _13: T27_MutSlice;
    let mut _14: T1_RefSlice;
    let mut _15: ();
    let mut _16: *mut u8;
    let mut _18: usize;
    _3 = f94_len(_1);
    _18 = _0.f1;
    _16 = _0.f0;
    _6 = T1_RefSlice { f0: _16, f1: _18 };
    _5 = f94_len(_6);
    _4 = _5 != _3;
    if _4 {
        _8 = S1_string_0.get();
        _18 = 26usize;
        _9 = T1_RefSlice { f0: _8, f1: _18 };
        _7 = T83_RefStr { f0: _9 };
        _10 = f292_abort(_7, _2);
        rt::unreachable();
    }
    _11 = _3 > 0usize;
    if _11 {
        _18 = _1.f1;
        _16 = _1.f0;
        _14 = T1_RefSlice { f0: _16, f1: _18 };
        _18 = _0.f1;
        _16 = _0.f0;
        _13 = T27_MutSlice { f0: _16, f1: _18 };
        _15 = f312_copy_all(_13, _14);
    }
    return ();
}

/// `alloc::vec::impl-Vec-T-A-2::len<slab::cases::Held, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f175_len(mut _0: *mut u8) -> usize {
    let mut _1: usize;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    _3 = _0;
    _2 = _3;
    _1 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    return _1;
}

/// `alloc::vec::editing::impl-Vec-T-A::swap_remove<slab::cases::Held, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f176_swap_remove(mut _0: *mut u8, mut _1: usize, mut _2: T58_Location) -> T66_Held {
    let mut _3: T66_Held;
    let mut _4: usize;
    let mut _5: T66_Held;
    let mut _6: *mut u8;
    let mut _7: bool;
    let mut _8: T83_RefStr;
    let mut _9: *mut u8;
    let mut _10: T1_RefSlice;
    let mut _11: T84_generated_7f443bcd057b90f4;
    let mut _12: *mut u8;
    let mut _13: bool;
    let mut _14: usize;
    let mut _15: T66_Held;
    let mut _16: *mut u8;
    let mut _19: usize;
    _6 = _0;
    _4 = f175_len(_6);
    _7 = _4 <= _1;
    if _7 {
        _9 = S0_string_0.get();
        _19 = 19usize;
        _10 = T1_RefSlice { f0: _9, f1: _19 };
        _8 = T83_RefStr { f0: _10 };
        _11 = f292_abort(_8, _2);
        rt::unreachable();
    }
    _12 = _0;
    _5 = f313_remove_last(_12);
    _14 = rt::Int::sub(_4, 1usize);
    _13 = _1 == _14;
    if _13 {
        _15 = _5;
        return _15;
    }
    _16 = _0;
    _3 = f314_replace(_16, _1, _5);
    return _3;
}

/// `core::slice::iter::impl-RefSlice-a-T::iter<slab::cases::Held>`
pub unsafe fn f177_iter(mut _0: T68_RefSlice) -> T67_Iter {
    let mut _1: T67_Iter;
    let mut _2: T68_RefSlice;
    let mut _3: *mut u8;
    let mut _5: usize;
    _5 = _0.f1;
    _3 = _0.f0;
    _2 = T68_RefSlice { f0: _3, f1: _5 };
    _1 = T67_Iter { f0: _2, f1: 0usize };
    return _1;
}

/// `core::slice::iter::impl-Iterator-for-Iter-a-T::next<slab::cases::Held>`
pub unsafe fn f178_next(mut _0: *mut u8) -> T29_Option {
    let mut _1: T29_Option;
    let mut _2: T68_RefSlice;
    let mut _3: usize;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: T29_Option;
    let mut _7: usize;
    let mut _8: *mut u8;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _12: usize;
    let mut _16: *mut u8;
    _2 = _0.cast::<T68_RefSlice>().read();
    _3 = _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _5 = _2.f1;
    _4 = _3 >= _5;
    if _4 {
        _6 = T29_Option::v0();
        return _6;
    }
    _7 = rt::Int::add(_3, 1usize);
    _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_7);
    _9 = _3;
    _12 = _2.f1;
    _10 = _2.f0;
    _12 = rt::Int::sub(_12, _9);
    _12 = rt::Int::sub(_12, 1usize);
    _16 = _10.cast::<T66_Held>().wrapping_add(_9).cast::<u8>();
    _8 = _16;
    _1 = T29_Option::v1(_8);
    return _1;
}

/// `core::cmp::impl-PartialEq-for-A-2::eq<u8, impl core::cmp::scalars::impl-PartialEq-for-u8>`
pub unsafe fn f179_eq(mut _0: *mut u8, mut _1: *mut u8) -> bool {
    let mut _2: bool;
    let mut _3: T1_RefSlice;
    let mut _4: T1_RefSlice;
    let mut _5: *mut u8;
    let mut _7: usize;
    _7 = _0.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
    _5 = rt::non_null(_0.cast::<*mut u8>().read());
    _3 = T1_RefSlice { f0: _5, f1: _7 };
    _7 = _1.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
    _5 = rt::non_null(_1.cast::<*mut u8>().read());
    _4 = T1_RefSlice { f0: _5, f1: _7 };
    _2 = f315_are_equal(_3, _4);
    return _2;
}

/// `core::slice::iter::Iter::impl-Drop::drop<slab::cases::Held>`
#[inline]
pub unsafe fn f180_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `alloc::vec::impl-Drop-for-Vec-T-A::drop<slab::cases::Held, alloc::alloc::Global, impl slab::cases::Held::impl-Drop, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<alloc::alloc::Global>>`
pub unsafe fn f181_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: T65_Header;
    let mut _3: *mut u8;
    let mut _4: ();
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: T11_Global;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: ();
    let mut _11: usize;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _14: T11_Global;
    let mut _15: *mut u8;
    let mut _19: ();
    _1 = _0;
    _3 = _1;
    _4 = f316_truncate(_3, 0usize);
    _2 = _1.cast::<T65_Header>().read();
    {
        let mut storage = core::mem::MaybeUninit::<T11_Global>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _6 = _1.wrapping_add(rt::pick(12, 24));
        _7 = _6.cast::<T11_Global>().read();
        _5.cast::<T11_Global>().write(_7);
        _8 = _5;
        _9 = _2.f0;
        _11 = _2.f1;
        _10 = f317_deallocate_in(_8, _9, _11);
        _12 = _1.wrapping_add(rt::pick(12, 24));
        _14 = _5.cast::<T11_Global>().read();
        _12.cast::<T11_Global>().write(_14);
        _13 = ();
    }
    _15 = _0.wrapping_add(rt::pick(12, 24));
    _19 = f268_drop(_15);
    return ();
}

/// `slab::cases::fold_all`
pub unsafe fn f182_fold_all(mut _0: u64, mut _1: T1_RefSlice) -> u64 {
    let mut _2: u64;
    let mut _3: u64;
    let mut _4: u64;
    let mut _5: usize;
    let mut _6: T56_Iter;
    let mut _7: *mut u8;
    let mut _8: T29_Option;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: u64;
    let mut _12: u64;
    let mut _13: u64;
    let mut _14: u8;
    let mut _15: *mut u8;
    let mut _18: u32;
    let mut _19: ();
    _5 = f94_len(_1);
    _4 = _5 as u64;
    _3 = f153_fold(_0, _4);
    _6 = f134_iter(_1);
    'b0: {
        'b1: {
            {
                let mut storage = core::mem::MaybeUninit::<T56_Iter>::uninit();
                _7 = (&raw mut storage).cast::<u8>();
                _7.cast::<T56_Iter>().write(_6);
                'b2: {
                    'l3: loop {
                        _9 = _7;
                        _8 = f135_next(_9);
                        _18 = rt::Enum::variant_of(&_8);
                        match _18 as u32 {
                            1 => {
                                _10 = rt::field::<_, *mut u8>(&_8, 1, 0);
                                _12 = _3;
                                _14 = _10.read();
                                _13 = _14 as u64;
                                _11 = f153_fold(_12, _13);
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
                _19 = f161_drop(_15);
            }
            break 'b0;
        }
    }
    _2 = _3;
    return _2;
}

/// `slab::arena::Arena::impl-Drop::drop`
#[inline]
pub unsafe fn f183_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f318_drop(_1);
    _1 = _0.wrapping_add(rt::pick(12, 24));
    _5 = f125_drop(_1);
    return ();
}

/// `alloc::vec::impl-Drop-for-Vec-T-A::drop<slab::cache::Track, alloc::alloc::Global, impl slab::cache::Track::impl-Drop, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<alloc::alloc::Global>>`
pub unsafe fn f184_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: T22_Header;
    let mut _3: *mut u8;
    let mut _4: ();
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: T11_Global;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: ();
    let mut _11: usize;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _14: T11_Global;
    let mut _15: *mut u8;
    let mut _19: ();
    _1 = _0;
    _3 = _1;
    _4 = f319_truncate(_3, 0usize);
    _2 = _1.cast::<T22_Header>().read();
    {
        let mut storage = core::mem::MaybeUninit::<T11_Global>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _6 = _1.wrapping_add(rt::pick(12, 24));
        _7 = _6.cast::<T11_Global>().read();
        _5.cast::<T11_Global>().write(_7);
        _8 = _5;
        _9 = _2.f0;
        _11 = _2.f1;
        _10 = f320_deallocate_in(_8, _9, _11);
        _12 = _1.wrapping_add(rt::pick(12, 24));
        _14 = _5.cast::<T11_Global>().read();
        _12.cast::<T11_Global>().write(_14);
        _13 = ();
    }
    _15 = _0.wrapping_add(rt::pick(12, 24));
    _19 = f268_drop(_15);
    return ();
}

/// `alloc::vec::impl-Drop-for-Vec-T-A::drop<slab::store::Slab, alloc::alloc::Global, impl slab::store::Slab::impl-Drop, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<alloc::alloc::Global>>`
pub unsafe fn f185_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: T10_Header;
    let mut _3: *mut u8;
    let mut _4: ();
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: T11_Global;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: ();
    let mut _11: usize;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _14: T11_Global;
    let mut _15: *mut u8;
    let mut _19: ();
    _1 = _0;
    _3 = _1;
    _4 = f321_truncate(_3, 0usize);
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
        _10 = f322_deallocate_in(_8, _9, _11);
        _12 = _1.wrapping_add(rt::pick(12, 24));
        _14 = _5.cast::<T11_Global>().read();
        _12.cast::<T11_Global>().write(_14);
        _13 = ();
    }
    _15 = _0.wrapping_add(rt::pick(12, 24));
    _19 = f268_drop(_15);
    return ();
}

/// `slab::policy::impl-Pool::advance`
pub unsafe fn f186_advance(mut _0: *mut u8, mut _1: u64) -> () {
    let mut _2: u64;
    let mut _3: u64;
    _3 = _0.wrapping_add(48).cast::<u64>().read();
    _2 = f101_max(_3, _1);
    _0.wrapping_add(48).cast::<u64>().write(_2);
    return ();
}

/// `slab::cache::write`
pub unsafe fn f187_write(mut _0: *mut u8, mut _1: *mut u8, mut _2: T1_RefSlice) -> T70_Written {
    let mut _3: T70_Written;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: u32;
    let mut _7: bool;
    let mut _8: T70_Written;
    let mut _9: u32;
    let mut _10: T14_Option;
    let mut _11: T29_Option;
    let mut _12: T39_RefSlice;
    let mut _13: *mut u8;
    let mut _14: bool;
    let mut _15: usize;
    let mut _16: *mut u8;
    let mut _17: T24_Option;
    let mut _18: *mut u8;
    let mut _19: *mut u8;
    let mut _20: T25_SliceRef;
    let mut _21: u32;
    let mut _23: *mut u8;
    let mut _24: *mut u8;
    let mut _25: T1_RefSlice;
    let mut _26: *mut u8;
    let mut _27: ();
    let mut _28: T25_SliceRef;
    let mut _29: bool;
    let mut _30: T70_Written;
    let mut _31: u64;
    let mut _32: T24_Option;
    let mut _34: *mut u8;
    let mut _35: T1_RefSlice;
    let mut _36: T25_SliceRef;
    let mut _37: T70_Written;
    let mut _38: *mut u8;
    let mut _39: *mut u8;
    let mut _40: ();
    let mut _41: T25_SliceRef;
    let mut _42: u64;
    let mut _43: u64;
    let mut _44: u64;
    let mut _45: usize;
    let mut _46: *mut u8;
    let mut _48: usize;
    let mut _49: u32;
    {
        let mut storage = core::mem::MaybeUninit::<T25_SliceRef>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _7 = f41_is_empty(_2);
        if _7 {
            _8 = T70_Written { f0: 0u32, f1: 0u64 };
            return _8;
        }
        _13 = _1.wrapping_add(rt::pick(12, 24));
        _12 = f81_deref(_13);
        _11 = f323_last(_12);
        _10 = f324_copied(_11);
        _9 = f325_unwrap_or(_10, 0u32);
        _4 = _9 as usize;
        _16 = _1;
        _15 = f78_len(_16);
        _14 = _15 > _4;
        if _14 {
            'b0: {
                'b1: {
                    {
                        let mut storage = core::mem::MaybeUninit::<T25_SliceRef>::uninit();
                        _19 = (&raw mut storage).cast::<u8>();
                        _18 = _1;
                        _17 = f229_pop(_18);
                        _49 = rt::Enum::variant_of(&_17);
                        match _49 as u32 {
                            1 => {
                            }
                            _ => {
                                break 'b1;
                            }
                        }
                        _20 = rt::field::<_, T25_SliceRef>(&_17, 1, 4);
                        _19.cast::<T25_SliceRef>().write(_20);
                        _24 = _19;
                        _48 = _2.f1;
                        _46 = _2.f0;
                        _25 = T1_RefSlice { f0: _46, f1: _48 };
                        _23 = _0;
                        _21 = f27_extend(_23, _24, _25);
                        _26 = _1;
                        _28 = _19.cast::<T25_SliceRef>().read();
                        _27 = f326_push(_26, _28);
                        _29 = _21 > 0u32;
                        if _29 {
                            _31 = _21 as u64;
                            _30 = T70_Written { f0: _21, f1: _31 };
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
                _36 = rt::field::<_, T25_SliceRef>(&_32, 1, 4);
                _5.cast::<T25_SliceRef>().write(_36);
                break 'b2;
            }
            _37 = T70_Written { f0: 0u32, f1: 0u64 };
            return _37;
        }
        _38 = _5;
        _6 = f23_len(_38);
        _39 = _1;
        _41 = _5.cast::<T25_SliceRef>().read();
        _40 = f326_push(_39, _41);
        _43 = _6 as u64;
        _45 = f327_size_of();
        _44 = _45 as u64;
        _42 = rt::Int::add(_43, _44);
        _3 = T70_Written { f0: _6, f1: _42 };
    }
    return _3;
}

/// `slab::store::impl-StreamSlab::in_use`
pub unsafe fn f188_in_use(mut _0: *mut u8) -> u32 {
    let mut _1: u32;
    _1 = _0.wrapping_add(rt::pick(60, 96)).cast::<u32>().read();
    return _1;
}

/// `slab::cache::impl-Cache::tenants`
pub unsafe fn f189_tenants(mut _0: *mut u8, mut _1: u32) -> T71_Vec {
    let mut _2: T71_Vec;
    let mut _3: *mut u8;
    let mut _4: T71_Vec;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: *mut u8;
    let mut _9: usize;
    let mut _10: bool;
    let mut _11: usize;
    let mut _12: usize;
    let mut _14: *mut u8;
    let mut _15: T86_Tenants;
    let mut _16: ();
    let mut _17: u32;
    let mut _18: u32;
    let mut _19: u32;
    let mut _20: *mut u8;
    let mut _21: u32;
    let mut _22: bool;
    let mut _23: u32;
    let mut _24: u32;
    let mut _25: *mut u8;
    let mut _26: *mut u8;
    let mut _27: bool;
    let mut _28: T32_Option;
    let mut _29: *mut u8;
    let mut _30: T28_Meta;
    let mut _31: T29_Option;
    let mut _32: *mut u8;
    let mut _33: bool;
    let mut _34: bool;
    let mut _35: *mut u8;
    let mut _36: T87_Iter;
    let mut _37: T33_RefSlice;
    let mut _38: *mut u8;
    let mut _39: *mut u8;
    let mut _40: T29_Option;
    let mut _41: *mut u8;
    let mut _42: *mut u8;
    let mut _43: T29_Option;
    let mut _44: T88_MutSlice;
    let mut _45: *mut u8;
    let mut _46: usize;
    let mut _47: u32;
    let mut _48: *mut u8;
    let mut _49: u64;
    let mut _50: u64;
    let mut _51: u64;
    let mut _52: bool;
    let mut _53: bool;
    let mut _54: *mut u8;
    let mut _57: u32;
    let mut _58: ();
    {
        let mut storage = core::mem::MaybeUninit::<T71_Vec>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        _4 = f328_new();
        _3.cast::<T71_Vec>().write(_4);
        _5 = 0usize;
        'b0: {
            'b1: {
                _6 = _5;
                _8 = _0;
                _7 = f329_slabs(_8);
                'b2: {
                    'b3: {
                        _9 = _7;
                        'b4: {
                            'l5: loop {
                                _10 = _6 < _9;
                                if _10 {
                                    _11 = _6;
                                    _12 = _6.wrapping_add(1usize);
                                    _6 = _12;
                                    _15 = T86_Tenants { f0: 0u64, f1: false, f2: false, f3: false };
                                    _14 = _3;
                                    _16 = f330_push(_14, _15);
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
        _17 = 0u32;
        'b6: {
            'b7: {
                _18 = _17;
                _20 = _0.wrapping_add(rt::pick(64, 112));
                _19 = f73_slots(_20);
                'b8: {
                    'b9: {
                        _21 = _19;
                        'b10: {
                            'l11: loop {
                                _22 = _18 < _21;
                                if _22 {
                                    _23 = _18;
                                    _24 = _18.wrapping_add(1u32);
                                    _18 = _24;
                                    {
                                        let mut storage = core::mem::MaybeUninit::<T28_Meta>::uninit();
                                        _25 = (&raw mut storage).cast::<u8>();
                                        'b12: {
                                            'b13: {
                                                _29 = _0.wrapping_add(rt::pick(64, 112));
                                                _28 = f331_at(_29, _23);
                                                _57 = rt::Enum::variant_of(&_28);
                                                match _57 as u32 {
                                                    1 => {
                                                    }
                                                    _ => {
                                                        break 'b13;
                                                    }
                                                }
                                                _30 = rt::field::<_, T28_Meta>(&_28, 1, 0);
                                                _25.cast::<T28_Meta>().write(_30);
                                                break 'b12;
                                            }
                                            continue 'l11;
                                        }
                                        'b14: {
                                            'b15: {
                                                _32 = _0.wrapping_add(rt::pick(64, 112));
                                                _31 = f332_frames_at(_32, _23);
                                                _57 = rt::Enum::variant_of(&_31);
                                                match _57 as u32 {
                                                    1 => {
                                                    }
                                                    _ => {
                                                        break 'b15;
                                                    }
                                                }
                                                _26 = rt::field::<_, *mut u8>(&_31, 1, 0);
                                                break 'b14;
                                            }
                                            continue 'l11;
                                        }
                                        'b16: {
                                            'b17: {
                                                'b18: {
                                                    'b19: {
                                                        _33 = _23 == _1;
                                                        if _33 {
                                                        } else {
                                                            break 'b19;
                                                        }
                                                        break 'b18;
                                                    }
                                                    _35 = _25;
                                                    _34 = f253_is_kept(_35);
                                                    if _34 {
                                                    } else {
                                                        break 'b17;
                                                    }
                                                }
                                                _27 = true;
                                                break 'b16;
                                            }
                                            _27 = false;
                                        }
                                        _38 = _26;
                                        _37 = f62_deref(_38);
                                        _36 = f333_iter(_37);
                                        'b20: {
                                            'b21: {
                                                {
                                                    let mut storage = core::mem::MaybeUninit::<T87_Iter>::uninit();
                                                    _39 = (&raw mut storage).cast::<u8>();
                                                    _39.cast::<T87_Iter>().write(_36);
                                                    'b22: {
                                                        'l23: loop {
                                                            _41 = _39;
                                                            _40 = f334_next(_41);
                                                            _57 = rt::Enum::variant_of(&_40);
                                                            match _57 as u32 {
                                                                1 => {
                                                                    _42 = rt::field::<_, *mut u8>(&_40, 1, 0);
                                                                    'b24: {
                                                                        'b25: {
                                                                            _45 = _3;
                                                                            _44 = f335_deref_mut(_45);
                                                                            _47 = f336_slab(_42);
                                                                            _46 = _47 as usize;
                                                                            _43 = f337_get_mut(_44, _46);
                                                                            _57 = rt::Enum::variant_of(&_43);
                                                                            match _57 as u32 {
                                                                                1 => {
                                                                                }
                                                                                _ => {
                                                                                    break 'b25;
                                                                                }
                                                                            }
                                                                            _48 = rt::field::<_, *mut u8>(&_43, 1, 0);
                                                                            _50 = _48.cast::<u64>().read();
                                                                            _51 = _25.wrapping_add(8).cast::<u64>().read();
                                                                            _49 = f101_max(_50, _51);
                                                                            _48.cast::<u64>().write(_49);
                                                                            _48.wrapping_add(8).cast::<bool>().write(true);
                                                                            'b26: {
                                                                                'b27: {
                                                                                    'b28: {
                                                                                        'b29: {
                                                                                            _53 = _48.wrapping_add(9).cast::<bool>().read();
                                                                                            if _53 {
                                                                                            } else {
                                                                                                break 'b29;
                                                                                            }
                                                                                            break 'b28;
                                                                                        }
                                                                                        if _27 {
                                                                                        } else {
                                                                                            break 'b27;
                                                                                        }
                                                                                    }
                                                                                    _52 = true;
                                                                                    break 'b26;
                                                                                }
                                                                                _52 = false;
                                                                            }
                                                                            _48.wrapping_add(9).cast::<bool>().write(_52);
                                                                            break 'b24;
                                                                        }
                                                                    }
                                                                }
                                                                0 => {
                                                                    break 'b22;
                                                                }
                                                                _ => {
                                                                    rt::unreachable();
                                                                }
                                                            }
                                                        }
                                                    }
                                                    _54 = _39;
                                                    _58 = f338_drop(_54);
                                                }
                                                break 'b20;
                                            }
                                        }
                                    }
                                } else {
                                    break 'b10;
                                }
                            }
                        }
                        break 'b8;
                    }
                }
                break 'b6;
            }
        }
        _2 = _3.cast::<T71_Vec>().read();
    }
    return _2;
}

/// `slab::cache::mark_oldest`
pub unsafe fn f190_mark_oldest(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _2: u64;
    let mut _3: T89_Option;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: *mut u8;
    let mut _10: usize;
    let mut _11: bool;
    let mut _12: usize;
    let mut _13: usize;
    let mut _14: T29_Option;
    let mut _15: T90_RefSlice;
    let mut _16: *mut u8;
    let mut _17: *mut u8;
    let mut _18: bool;
    let mut _19: bool;
    let mut _20: bool;
    let mut _21: bool;
    let mut _22: bool;
    let mut _23: bool;
    let mut _24: u64;
    let mut _25: u64;
    let mut _26: T89_Option;
    let mut _27: T29_Option;
    let mut _28: T88_MutSlice;
    let mut _29: *mut u8;
    let mut _33: u32;
    _2 = 18446744073709551615u64;
    _3 = T89_Option::v0();
    _6 = 0usize;
    'b0: {
        'b1: {
            _7 = _6;
            _9 = _0;
            _8 = f339_len(_9);
            'b2: {
                'b3: {
                    _10 = _8;
                    'b4: {
                        'l5: loop {
                            _11 = _7 < _10;
                            if _11 {
                                _12 = _7;
                                _13 = _7.wrapping_add(1usize);
                                _7 = _13;
                                'b6: {
                                    'b7: {
                                        _16 = _0;
                                        _15 = f340_deref(_16);
                                        _14 = f341_get(_15, _12);
                                        _33 = rt::Enum::variant_of(&_14);
                                        match _33 as u32 {
                                            1 => {
                                            }
                                            _ => {
                                                break 'b7;
                                            }
                                        }
                                        _17 = rt::field::<_, *mut u8>(&_14, 1, 0);
                                        'b8: {
                                            'b9: {
                                                _18 = _17.wrapping_add(8).cast::<bool>().read();
                                                if _18 {
                                                } else {
                                                    break 'b9;
                                                }
                                                _22 = _17.wrapping_add(9).cast::<bool>().read();
                                                _19 = !_22;
                                                if _19 {
                                                } else {
                                                    break 'b9;
                                                }
                                                _23 = _17.wrapping_add(10).cast::<bool>().read();
                                                _20 = !_23;
                                                if _20 {
                                                } else {
                                                    break 'b9;
                                                }
                                                _24 = _17.cast::<u64>().read();
                                                _21 = _24 <= _2;
                                                if _21 {
                                                } else {
                                                    break 'b9;
                                                }
                                                _25 = _17.cast::<u64>().read();
                                                _2 = _25;
                                                _26 = T89_Option::v1(_12);
                                                _3 = _26;
                                                break 'b8;
                                            }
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
    'b10: {
        'b11: {
            _33 = rt::Enum::variant_of(&_3);
            match _33 as u32 {
                1 => {
                }
                _ => {
                    break 'b11;
                }
            }
            _4 = rt::field::<_, usize>(&_3, 1, rt::pick(4, 8));
            break 'b10;
        }
        return false;
    }
    'b12: {
        'b13: {
            _29 = _0;
            _28 = f335_deref_mut(_29);
            _27 = f337_get_mut(_28, _4);
            _33 = rt::Enum::variant_of(&_27);
            match _33 as u32 {
                1 => {
                }
                _ => {
                    break 'b13;
                }
            }
            _5 = rt::field::<_, *mut u8>(&_27, 1, 0);
            break 'b12;
        }
        return false;
    }
    _5.wrapping_add(10).cast::<bool>().write(true);
    _1 = true;
    return _1;
}

/// `slab::cache::impl-Cache::is_marked`
pub unsafe fn f191_is_marked(mut _0: *mut u8, mut _1: u32, mut _2: *mut u8) -> bool {
    let mut _3: bool;
    let mut _4: *mut u8;
    let mut _5: T29_Option;
    let mut _6: *mut u8;
    let mut _7: T87_Iter;
    let mut _8: T33_RefSlice;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: T29_Option;
    let mut _12: *mut u8;
    let mut _13: *mut u8;
    let mut _14: T29_Option;
    let mut _15: T90_RefSlice;
    let mut _16: *mut u8;
    let mut _17: usize;
    let mut _18: u32;
    let mut _19: *mut u8;
    let mut _20: bool;
    let mut _21: *mut u8;
    let mut _24: u32;
    let mut _25: ();
    'b0: {
        'b1: {
            _6 = _0.wrapping_add(rt::pick(64, 112));
            _5 = f332_frames_at(_6, _1);
            _24 = rt::Enum::variant_of(&_5);
            match _24 as u32 {
                1 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _4 = rt::field::<_, *mut u8>(&_5, 1, 0);
            break 'b0;
        }
        return false;
    }
    _9 = _4;
    _8 = f62_deref(_9);
    _7 = f333_iter(_8);
    'b2: {
        'b3: {
            {
                let mut storage = core::mem::MaybeUninit::<T87_Iter>::uninit();
                _10 = (&raw mut storage).cast::<u8>();
                _10.cast::<T87_Iter>().write(_7);
                'b4: {
                    'l5: loop {
                        _12 = _10;
                        _11 = f334_next(_12);
                        _24 = rt::Enum::variant_of(&_11);
                        match _24 as u32 {
                            1 => {
                                _13 = rt::field::<_, *mut u8>(&_11, 1, 0);
                                'b6: {
                                    'b7: {
                                        _16 = _2;
                                        _15 = f340_deref(_16);
                                        _18 = f336_slab(_13);
                                        _17 = _18 as usize;
                                        _14 = f341_get(_15, _17);
                                        _24 = rt::Enum::variant_of(&_14);
                                        match _24 as u32 {
                                            1 => {
                                            }
                                            _ => {
                                                break 'b7;
                                            }
                                        }
                                        _19 = rt::field::<_, *mut u8>(&_14, 1, 0);
                                        _20 = _19.wrapping_add(10).cast::<bool>().read();
                                        if _20 {
                                            _21 = _10;
                                            _25 = f338_drop(_21);
                                            return true;
                                        }
                                        break 'b6;
                                    }
                                }
                            }
                            0 => {
                                break 'b4;
                            }
                            _ => {
                                rt::unreachable();
                            }
                        }
                    }
                }
                _21 = _10;
                _25 = f338_drop(_21);
            }
            break 'b2;
        }
    }
    _3 = false;
    return _3;
}

/// `alloc::vec::impl-Drop-for-Vec-T-A::drop<slab::cache::Tenants, alloc::alloc::Global, impl core::ops::impl-Drop-for-T<slab::cache::Tenants>, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<alloc::alloc::Global>>`
pub unsafe fn f192_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: T72_Header;
    let mut _3: *mut u8;
    let mut _4: ();
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: T11_Global;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: ();
    let mut _11: usize;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _14: T11_Global;
    let mut _15: *mut u8;
    let mut _19: ();
    _1 = _0;
    _3 = _1;
    _4 = f342_truncate(_3, 0usize);
    _2 = _1.cast::<T72_Header>().read();
    {
        let mut storage = core::mem::MaybeUninit::<T11_Global>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _6 = _1.wrapping_add(rt::pick(12, 24));
        _7 = _6.cast::<T11_Global>().read();
        _5.cast::<T11_Global>().write(_7);
        _8 = _5;
        _9 = _2.f0;
        _11 = _2.f1;
        _10 = f343_deallocate_in(_8, _9, _11);
        _12 = _1.wrapping_add(rt::pick(12, 24));
        _14 = _5.cast::<T11_Global>().read();
        _12.cast::<T11_Global>().write(_14);
        _13 = ();
    }
    _15 = _0.wrapping_add(rt::pick(12, 24));
    _19 = f268_drop(_15);
    return ();
}

/// `core::cmp::impl-u32::max`
#[inline]
pub unsafe fn f193_max(mut _0: u32, mut _1: u32) -> u32 {
    let mut _2: u32;
    _2 = Ord::max(_0, _1);
    return _2;
}

/// `core::slice::from_raw_parts<slab::cache::Track>`
#[inline]
pub unsafe fn f194_from_raw_parts(mut _0: *mut u8, mut _1: usize) -> T30_RefSlice {
    let mut _2: T30_RefSlice;
    let mut _3: T30_RefSlice;
    let mut _4: T30_RefSlice;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _8: usize;
    _5 = _0;
    _4 = T30_RefSlice { f0: _5, f1: _1 };
    _8 = _4.f1;
    _6 = _4.f0;
    _3 = T30_RefSlice { f0: _6, f1: _8 };
    _8 = _3.f1;
    _6 = _3.f0;
    _2 = T30_RefSlice { f0: _6, f1: _8 };
    return _2;
}

/// `core::slice::index::impl-SliceIndex-a-T-for-usize::get<slab::cache::Track>`
#[inline]
pub unsafe fn f195_get(mut _0: usize, mut _1: T30_RefSlice) -> T29_Option {
    let mut _2: T29_Option;
    let mut _3: bool;
    let mut _4: usize;
    let mut _5: T29_Option;
    let mut _6: *mut u8;
    let mut _7: usize;
    let mut _8: *mut u8;
    let mut _10: usize;
    let mut _14: *mut u8;
    _4 = _1.f1;
    _3 = _0 >= _4;
    if _3 {
        _5 = T29_Option::v0();
        return _5;
    }
    _7 = _0;
    _10 = _1.f1;
    _8 = _1.f0;
    _10 = rt::Int::sub(_10, _7);
    _10 = rt::Int::sub(_10, 1usize);
    _14 = _8.cast::<T40_Track>().wrapping_add(_7).cast::<u8>();
    _6 = _14;
    _2 = T29_Option::v1(_6);
    return _2;
}

/// `alloc::vec::impl-Vec-T::new<slab::store::SliceRef>`
#[inline]
pub unsafe fn f196_new() -> T75_Vec {
    let mut _0: T75_Vec;
    let mut _1: usize;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T76_Header;
    let mut _6: T11_Global;
    _1 = f344_dangling_address();
    _4 = core::ptr::without_provenance_mut::<u8>(0usize);
    _3 = _4.with_addr(_1);
    _2 = _3;
    _5 = T76_Header { f0: _2, f1: 0usize, f2: 0usize };
    _6 = T11_Global {  };
    _0 = T75_Vec { f0: _5, f1: _6 };
    return _0;
}

/// `alloc::vec::impl-DerefSliceMut-for-Vec-T-A::deref_mut<slab::arena::Group, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f197_deref_mut(mut _0: *mut u8) -> T78_MutSlice {
    let mut _1: T78_MutSlice;
    let mut _2: T78_MutSlice;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T78_MutSlice;
    let mut _6: T78_MutSlice;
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
    _6 = f345_from_raw_parts_mut(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T78_MutSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T78_MutSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T78_MutSlice { f0: _10, f1: _12 };
    return _1;
}

/// `core::slice::impl-MutSlice-a-T::get_mut<slab::arena::Group, usize, impl core::slice::index::impl-SliceIndex-a-mut-T-for-usize<slab::arena::Group>>`
#[inline]
pub unsafe fn f198_get_mut(mut _0: T78_MutSlice, mut _1: usize) -> T29_Option {
    let mut _2: T29_Option;
    let mut _3: usize;
    let mut _4: T78_MutSlice;
    let mut _5: *mut u8;
    let mut _7: usize;
    _3 = _1;
    _7 = _0.f1;
    _5 = _0.f0;
    _4 = T78_MutSlice { f0: _5, f1: _7 };
    _2 = f346_get(_3, _4);
    return _2;
}

/// `alloc::vec::impl-Vec-T-A::is_empty<slab::store::SliceRef, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f199_is_empty(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _2: usize;
    _2 = f78_len(_0);
    _1 = _2 == 0usize;
    return _1;
}

/// `slab::arena::impl-Meta::weight`
pub unsafe fn f200_weight(mut _0: *mut u8) -> T77_Weight {
    let mut _1: T77_Weight;
    let mut _2: bool;
    let mut _3: T77_Weight;
    let mut _4: u64;
    let mut _5: u64;
    let mut _6: u64;
    let mut _7: u64;
    _2 = f253_is_kept(_0);
    if _2 {
        _4 = _0.cast::<u64>().read();
        _5 = _0.cast::<u64>().read();
        _3 = T77_Weight { f0: _4, f1: _5, f2: 0u64, f3: 0u64 };
        return _3;
    }
    _6 = _0.cast::<u64>().read();
    _7 = _0.wrapping_add(8).cast::<u64>().read();
    _1 = T77_Weight { f0: _6, f1: 0u64, f2: _7, f3: 1u64 };
    return _1;
}

/// `slab::policy::impl-Pool::change`
pub unsafe fn f201_change(mut _0: *mut u8, mut _1: T77_Weight, mut _2: T77_Weight) -> bool {
    let mut _3: bool;
    let mut _4: u64;
    let mut _5: T41_Option;
    let mut _6: u64;
    let mut _7: u64;
    let mut _8: u64;
    let mut _9: u64;
    let mut _10: u64;
    let mut _11: u64;
    let mut _12: u64;
    let mut _13: u64;
    let mut _14: u64;
    let mut _15: u128;
    let mut _16: u128;
    let mut _17: u128;
    let mut _18: u128;
    let mut _19: u128;
    let mut _20: u64;
    let mut _21: u64;
    let mut _22: u64;
    let mut _23: u64;
    let mut _24: u64;
    let mut _25: u64;
    let mut _26: u64;
    let mut _30: u32;
    'b0: {
        'b1: {
            _7 = _0.wrapping_add(24).cast::<u64>().read();
            _8 = _1.f0;
            _6 = rt::Int::sub(_7, _8);
            _9 = _2.f0;
            _5 = f88_checked_add(_6, _9);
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
#[inline]
pub unsafe fn f202_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0.wrapping_add(48);
    _5 = f347_drop(_1);
    return ();
}

/// `alloc::vec::impl-Vec-T-A-2::len<slab::arena::Group, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f203_len(mut _0: *mut u8) -> usize {
    let mut _1: usize;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    _3 = _0;
    _2 = _3;
    _1 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    return _1;
}

/// `alloc::vec::impl-Vec-T-A::push<slab::arena::Group, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f204_push(mut _0: *mut u8, mut _1: T73_Group) -> () {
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
        _8 = size_of::<T73_Group>();
        _7 = f222_doubled(_4, _8);
        _10 = _0.wrapping_add(rt::pick(12, 24));
        _11 = rt::non_null(_2.cast::<*mut u8>().read());
        _9 = f348_grow_to(_10, _11, _4, _7);
        _2.cast::<*mut u8>().write(_9);
        _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().write(_7);
    }
    _13 = rt::non_null(_2.cast::<*mut u8>().read());
    _12 = f349_slot(_13, _4);
    _12.cast::<T73_Group>().write(_1);
    _14 = ();
    _15 = rt::Int::add(_4, 1usize);
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_15);
    return ();
}

/// `core::slice::from_raw_parts_mut<slab::cache::Track>`
#[inline]
pub unsafe fn f205_from_raw_parts_mut(mut _0: *mut u8, mut _1: usize) -> T31_MutSlice {
    let mut _2: T31_MutSlice;
    let mut _3: T31_MutSlice;
    let mut _4: usize;
    let mut _5: T31_MutSlice;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _9: usize;
    _4 = size_of::<[T40_Track; 0]>();
    _6 = _0;
    _5 = T31_MutSlice { f0: _6, f1: _1 };
    _9 = _5.f1;
    _7 = _5.f0;
    _3 = T31_MutSlice { f0: _7, f1: _9 };
    _9 = _3.f1;
    _7 = _3.f0;
    _2 = T31_MutSlice { f0: _7, f1: _9 };
    return _2;
}

/// `core::slice::index::impl-SliceIndex-a-mut-T-for-usize::get<slab::cache::Track>`
#[inline]
pub unsafe fn f206_get(mut _0: usize, mut _1: T31_MutSlice) -> T29_Option {
    let mut _2: T29_Option;
    let mut _3: bool;
    let mut _4: usize;
    let mut _5: T30_RefSlice;
    let mut _6: T29_Option;
    let mut _7: *mut u8;
    let mut _8: T31_MutSlice;
    let mut _9: *mut u8;
    let mut _11: usize;
    _11 = _1.f1;
    _9 = _1.f0;
    _5 = T30_RefSlice { f0: _9, f1: _11 };
    _4 = f350_len(_5);
    _3 = _0 >= _4;
    if _3 {
        _6 = T29_Option::v0();
        return _6;
    }
    _11 = _1.f1;
    _9 = _1.f0;
    _8 = T31_MutSlice { f0: _9, f1: _11 };
    _7 = f351_index_mut(_8, _0);
    _2 = T29_Option::v1(_7);
    return _2;
}

/// `core::mem::replace<core::option::Option<slab::arena::GroupId>>`
#[inline]
pub unsafe fn f207_replace(mut _0: *mut u8, mut _1: T3_Option) -> T3_Option {
    let mut _2: T3_Option;
    let mut _3: *mut u8;
    let mut _4: T3_Option;
    let mut _5: *mut u8;
    let mut _6: ();
    _3 = _0;
    _5 = _3;
    _4 = _5.cast::<T3_Option>().read();
    _3.cast::<T3_Option>().write(_1);
    _6 = ();
    _2 = _4;
    return _2;
}

/// `std::collections::vec_deque::capacity::make_room<slab::arena::GroupId>`
#[inline]
pub unsafe fn f208_make_room(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> () {
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: T35_Slots;
    let mut _9: T35_Slots;
    let mut _11: *mut u8;
    let mut _12: T35_Slots;
    let mut _13: usize;
    let mut _14: *mut u8;
    let mut _18: ();
    _7 = _0;
    _6 = f209_capacity(_7);
    _5 = rt::Int::sub(_6, _2);
    _4 = _3 > _5;
    if _4 {
        _12 = f225_new();
        _11 = _0;
        _9 = f352_replace(_11, _12);
        _13 = _1.cast::<usize>().read();
        _8 = f353_grown(_9, _13, _2, _3);
        _14 = _0;
        _18 = f232_drop(_14);
        _14.cast::<T35_Slots>().write(_8);
        _1.cast::<usize>().write(0usize);
    }
    return ();
}

/// `alloc::vec::block::impl-Slots-T-2::capacity<slab::arena::GroupId>`
#[inline]
pub unsafe fn f209_capacity(mut _0: *mut u8) -> usize {
    let mut _1: usize;
    _1 = _0.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
    return _1;
}

/// `std::collections::vec_deque::ring::position`
#[inline]
pub unsafe fn f210_position(mut _0: usize, mut _1: usize, mut _2: usize) -> usize {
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

/// `alloc::vec::block::impl-Slots-T::put<slab::arena::GroupId>`
#[inline]
pub unsafe fn f211_put(mut _0: *mut u8, mut _1: usize, mut _2: T0_GroupId) -> () {
    let mut _3: T92_MutSlice;
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: *mut u8;
    let mut _7: ();
    let mut _8: *mut u8;
    let mut _10: usize;
    let mut _14: *mut u8;
    _4 = _0;
    _3 = f354_as_mut_slice(_4);
    _5 = _1;
    _10 = _3.f1;
    _8 = _3.f0;
    _10 = rt::Int::sub(_10, _5);
    _10 = rt::Int::sub(_10, 1usize);
    _14 = _8.cast::<T91_Slot>().wrapping_add(_5).cast::<u8>();
    _6 = _14;
    _7 = f355_put(_6, _2);
    return ();
}

/// `alloc::vec::impl-DerefSlice-for-Vec-T-A::deref<slab::arena::Group, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f212_deref(mut _0: *mut u8) -> T79_RefSlice {
    let mut _1: T79_RefSlice;
    let mut _2: T79_RefSlice;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T79_RefSlice;
    let mut _6: T79_RefSlice;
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
    _6 = f356_from_raw_parts(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T79_RefSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T79_RefSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T79_RefSlice { f0: _10, f1: _12 };
    return _1;
}

/// `core::slice::impl-RefSlice-a-T::get<slab::arena::Group, usize, impl core::slice::index::impl-SliceIndex-a-T-for-usize<slab::arena::Group>>`
#[inline]
pub unsafe fn f213_get(mut _0: T79_RefSlice, mut _1: usize) -> T29_Option {
    let mut _2: T29_Option;
    let mut _3: usize;
    let mut _4: T79_RefSlice;
    let mut _5: *mut u8;
    let mut _7: usize;
    _3 = _1;
    _7 = _0.f1;
    _5 = _0.f0;
    _4 = T79_RefSlice { f0: _5, f1: _7 };
    _2 = f357_get(_3, _4);
    return _2;
}

/// `std::collections::vec_deque::impl-VecDeque-T::len<slab::arena::GroupId>`
#[inline]
pub unsafe fn f214_len(mut _0: *mut u8) -> usize {
    let mut _1: usize;
    _1 = _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
    return _1;
}

/// `core::num::unsigned::arithmetic::impl-usize::saturating_mul`
#[inline]
pub unsafe fn f215_saturating_mul(mut _0: usize, mut _1: usize) -> usize {
    let mut _2: usize;
    _2 = _0.saturating_mul(_1);
    return _2;
}

/// `core::cmp::impl-usize::max`
#[inline]
pub unsafe fn f216_max(mut _0: usize, mut _1: usize) -> usize {
    let mut _2: usize;
    _2 = Ord::max(_0, _1);
    return _2;
}

/// `slab::cache::impl-Cache::is_stale`
pub unsafe fn f217_is_stale(mut _0: *mut u8, mut _1: u32) -> bool {
    let mut _2: bool;
    let mut _3: u64;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: T41_Option;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: T29_Option;
    let mut _10: T30_RefSlice;
    let mut _11: *mut u8;
    let mut _12: usize;
    let mut _13: T29_Option;
    let mut _14: *mut u8;
    let mut _15: T32_Option;
    let mut _16: *mut u8;
    let mut _17: T0_GroupId;
    let mut _18: T28_Meta;
    let mut _19: u64;
    let mut _23: u32;
    'b0: {
        'b1: {
            _8 = _0.wrapping_add(rt::pick(64, 112));
            _7 = f49_pool(_8);
            _6 = f251_average(_7);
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
            _11 = _0.wrapping_add(rt::pick(176, 240));
            _10 = f46_deref(_11);
            _12 = _1 as usize;
            _9 = f47_get(_10, _12);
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
            _13 = f358_front(_14);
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
    _16 = _0.wrapping_add(rt::pick(64, 112));
    _17 = _5.cast::<T0_GroupId>().read();
    _15 = f56_meta(_16, _17);
    _23 = rt::Enum::variant_of(&_15);
    match _23 as u32 {
        1 => {
            _18 = rt::field::<_, T28_Meta>(&_15, 1, 0);
            _19 = _18.f4;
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
#[inline]
pub unsafe fn f218_replace(mut _0: *mut u8, mut _1: u64) -> u64 {
    let mut _2: u64;
    let mut _3: *mut u8;
    let mut _4: u64;
    let mut _5: *mut u8;
    let mut _6: ();
    _3 = _0;
    _5 = _3;
    _4 = _5.cast::<u64>().read();
    _3.cast::<u64>().write(_1);
    _6 = ();
    _2 = _4;
    return _2;
}

/// `slab::policy::impl-Pool::owed`
pub unsafe fn f219_owed(mut _0: *mut u8, mut _1: u64, mut _2: u64, mut _3: bool) -> u64 {
    let mut _4: u64;
    let mut _5: u128;
    let mut _6: u64;
    let mut _7: u64;
    let mut _8: bool;
    let mut _9: u64;
    let mut _10: u64;
    let mut _11: u128;
    let mut _12: u128;
    let mut _13: u64;
    let mut _14: T93_Result;
    let mut _15: u128;
    let mut _16: u128;
    let mut _17: u64;
    let mut _18: u64;
    let mut _19: u64;
    let mut _20: u64;
    _9 = _0.wrapping_add(24).cast::<u64>().read();
    _10 = f359_target(_0);
    _8 = _9 <= _10;
    if _8 {
        return 0u64;
    }
    _11 = _2 as u128;
    _13 = _0.wrapping_add(24).cast::<u64>().read();
    _12 = _13 as u128;
    _5 = rt::Int::mul(_11, _12);
    _18 = f359_target(_0);
    _17 = f101_max(_18, 1u64);
    _16 = _17 as u128;
    _15 = rt::Int::div(_5, _16);
    _14 = f360_try_from(_15);
    _6 = f361_unwrap_or(_14, 18446744073709551615u64);
    if _3 {
        _7 = f75_saturating_mul(_6, 2u64);
    } else {
        _7 = _6;
    }
    _19 = f108_saturating_add(_1, _7);
    _20 = f249_reclaimable(_0);
    _4 = f99_min(_19, _20);
    return _4;
}

/// `core::slice::from_raw_parts<slab::store::SliceRef>`
#[inline]
pub unsafe fn f220_from_raw_parts(mut _0: *mut u8, mut _1: usize) -> T33_RefSlice {
    let mut _2: T33_RefSlice;
    let mut _3: T33_RefSlice;
    let mut _4: T33_RefSlice;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _8: usize;
    _5 = _0;
    _4 = T33_RefSlice { f0: _5, f1: _1 };
    _8 = _4.f1;
    _6 = _4.f0;
    _3 = T33_RefSlice { f0: _6, f1: _8 };
    _8 = _3.f1;
    _6 = _3.f0;
    _2 = T33_RefSlice { f0: _6, f1: _8 };
    return _2;
}

/// `core::slice::index::impl-SliceIndex-a-T-for-usize::get<slab::store::SliceRef>`
#[inline]
pub unsafe fn f221_get(mut _0: usize, mut _1: T33_RefSlice) -> T29_Option {
    let mut _2: T29_Option;
    let mut _3: bool;
    let mut _4: usize;
    let mut _5: T29_Option;
    let mut _6: *mut u8;
    let mut _7: usize;
    let mut _8: *mut u8;
    let mut _10: usize;
    let mut _14: *mut u8;
    _4 = _1.f1;
    _3 = _0 >= _4;
    if _3 {
        _5 = T29_Option::v0();
        return _5;
    }
    _7 = _0;
    _10 = _1.f1;
    _8 = _1.f0;
    _10 = rt::Int::sub(_10, _7);
    _10 = rt::Int::sub(_10, 1usize);
    _14 = _8.cast::<T25_SliceRef>().wrapping_add(_7).cast::<u8>();
    _6 = _14;
    _2 = T29_Option::v1(_6);
    return _2;
}

/// `alloc::vec::buffer::doubled`
#[inline]
pub unsafe fn f222_doubled(mut _0: usize, mut _1: usize) -> usize {
    let mut _2: usize;
    let mut _3: usize;
    let mut _4: usize;
    _3 = rt::Int::mul(2usize, _0);
    _4 = f362_least_capacity(_1);
    _2 = f216_max(_3, _4);
    return _2;
}

/// `alloc::vec::buffer::grow_to<u32, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f223_grow_to(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> *mut u8 {
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: T11_Global;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _14: T11_Global;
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
        _8 = f363_resize_or_abort(_11, _12, _2, _3, _5, _6);
        _14 = _7.cast::<T11_Global>().read();
        _0.cast::<T11_Global>().write(_14);
        _13 = ();
        _4 = _8;
    }
    return _4;
}

/// `alloc::vec::slot<u32>`
#[inline]
pub unsafe fn f224_slot(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<u32>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _2 = _3.with_addr(_4);
    return _2;
}

/// `alloc::vec::block::impl-Slots-T-2::new<slab::arena::GroupId>`
#[inline]
pub unsafe fn f225_new() -> T35_Slots {
    let mut _0: T35_Slots;
    let mut _1: usize;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    _1 = f364_dangling_address();
    _4 = core::ptr::without_provenance_mut::<u8>(0usize);
    _3 = _4.with_addr(_1);
    _2 = _3;
    _0 = T35_Slots { f0: _2, f1: 0usize };
    return _0;
}

/// `std::collections::vec_deque::ring::next`
#[inline]
pub unsafe fn f226_next(mut _0: usize, mut _1: usize) -> usize {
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

/// `alloc::vec::block::impl-Slots-T-2::take<slab::arena::GroupId>`
#[inline]
pub unsafe fn f227_take(mut _0: *mut u8, mut _1: usize) -> T0_GroupId {
    let mut _2: T0_GroupId;
    let mut _3: T92_MutSlice;
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _9: usize;
    let mut _13: *mut u8;
    _4 = _0;
    _3 = f354_as_mut_slice(_4);
    _5 = _1;
    _9 = _3.f1;
    _7 = _3.f0;
    _9 = rt::Int::sub(_9, _5);
    _9 = rt::Int::sub(_9, 1usize);
    _13 = _7.cast::<T91_Slot>().wrapping_add(_5).cast::<u8>();
    _6 = _13;
    _2 = f365_take(_6);
    return _2;
}

/// `slab::arena::impl-Arena::take`
pub unsafe fn f228_take(mut _0: *mut u8, mut _1: u32) -> T81_Option {
    let mut _2: T81_Option;
    let mut _3: *mut u8;
    let mut _4: T77_Weight;
    let mut _5: T75_Vec;
    let mut _6: T29_Option;
    let mut _7: T78_MutSlice;
    let mut _8: *mut u8;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _11: T81_Option;
    let mut _12: bool;
    let mut _13: bool;
    let mut _14: bool;
    let mut _15: *mut u8;
    let mut _16: T81_Option;
    let mut _17: bool;
    let mut _18: bool;
    let mut _20: *mut u8;
    let mut _21: T77_Weight;
    let mut _22: *mut u8;
    let mut _23: T77_Weight;
    let mut _24: T81_Option;
    let mut _25: T12_Vec;
    let mut _26: *mut u8;
    let mut _27: T75_Vec;
    let mut _28: *mut u8;
    let mut _29: ();
    let mut _30: T80_Taken;
    let mut _31: u64;
    let mut _32: *mut u8;
    let mut _35: u32;
    let mut _36: ();
    _8 = _0;
    _7 = f197_deref_mut(_8);
    _9 = _1 as usize;
    _6 = f198_get_mut(_7, _9);
    _35 = rt::Enum::variant_of(&_6);
    match _35 as u32 {
        1 => {
            _10 = rt::field::<_, *mut u8>(&_6, 1, 0);
            _3 = _10;
        }
        0 => {
            _11 = T81_Option::v0();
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
                _13 = f253_is_kept(_15);
                if _13 {
                } else {
                    break 'b1;
                }
            }
            _16 = T81_Option::v0();
            return _16;
        }
    }
    _4 = T77_Weight { f0: 0u64, f1: 0u64, f2: 0u64, f3: 0u64 };
    _22 = _3.wrapping_add(16);
    _21 = f200_weight(_22);
    _23 = _4;
    _20 = _0.wrapping_add(rt::pick(32, 48));
    _18 = f201_change(_20, _21, _23);
    _17 = !_18;
    if _17 {
        _24 = T81_Option::v0();
        return _24;
    }
    _3.wrapping_add(8).cast::<bool>().write(false);
    _25 = f87_new();
    _32 = _3.wrapping_add(rt::pick(60, 72));
    _36 = f125_drop(_32);
    _32.cast::<T12_Vec>().write(_25);
    _26 = _3.wrapping_add(48);
    _27 = f196_new();
    _5 = f366_replace(_26, _27);
    _28 = _0.wrapping_add(rt::pick(12, 24));
    _29 = f64_push(_28, _1);
    _31 = _3.wrapping_add(16).cast::<u64>().read();
    _30 = T80_Taken { f0: _31, f1: _5 };
    _2 = T81_Option::v1(_30);
    return _2;
}

/// `alloc::vec::editing::impl-Vec-T-A::pop<slab::store::SliceRef, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f229_pop(mut _0: *mut u8) -> T24_Option {
    let mut _1: T24_Option;
    let mut _2: bool;
    let mut _3: usize;
    let mut _4: *mut u8;
    let mut _5: T24_Option;
    let mut _6: T25_SliceRef;
    let mut _7: *mut u8;
    _4 = _0;
    _3 = f78_len(_4);
    _2 = _3 == 0usize;
    if _2 {
        _5 = T24_Option::v0();
        return _5;
    }
    _7 = _0;
    _6 = f367_remove_last(_7);
    _1 = T24_Option::v1(_6);
    return _1;
}

/// `alloc::vec::impl-Drop-for-Vec-T-A::drop<slab::store::SliceRef, alloc::alloc::Global, impl slab::store::SliceRef::impl-Drop, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<alloc::alloc::Global>>`
pub unsafe fn f230_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: T76_Header;
    let mut _3: *mut u8;
    let mut _4: ();
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: T11_Global;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: ();
    let mut _11: usize;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _14: T11_Global;
    let mut _15: *mut u8;
    let mut _19: ();
    _1 = _0;
    _3 = _1;
    _4 = f368_truncate(_3, 0usize);
    _2 = _1.cast::<T76_Header>().read();
    {
        let mut storage = core::mem::MaybeUninit::<T11_Global>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _6 = _1.wrapping_add(rt::pick(12, 24));
        _7 = _6.cast::<T11_Global>().read();
        _5.cast::<T11_Global>().write(_7);
        _8 = _5;
        _9 = _2.f0;
        _11 = _2.f1;
        _10 = f369_deallocate_in(_8, _9, _11);
        _12 = _1.wrapping_add(rt::pick(12, 24));
        _14 = _5.cast::<T11_Global>().read();
        _12.cast::<T11_Global>().write(_14);
        _13 = ();
    }
    _15 = _0.wrapping_add(rt::pick(12, 24));
    _19 = f268_drop(_15);
    return ();
}

/// `std::collections::vec_deque::impl-VecDeque-T-2::clear<slab::arena::GroupId, impl core::ops::impl-Drop-for-T<slab::arena::GroupId>>`
pub unsafe fn f231_clear(mut _0: *mut u8) -> () {
    let mut _1: T92_MutSlice;
    let mut _2: *mut u8;
    let mut _4: T92_MutSlice;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: ();
    let mut _8: *mut u8;
    let mut _10: usize;
    _2 = _0;
    _1 = f354_as_mut_slice(_2);
    _5 = _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _6 = _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
    _10 = _1.f1;
    _8 = _1.f0;
    _4 = T92_MutSlice { f0: _8, f1: _10 };
    _7 = f370_drop_range(_4, _5, 0usize, _6);
    _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(0usize);
    _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().write(0usize);
    return ();
}

/// `alloc::vec::block::impl-Drop-for-Slots-T::drop<slab::arena::GroupId>`
pub unsafe fn f232_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _3: ();
    let mut _4: *mut u8;
    let mut _5: usize;
    _1 = _0;
    _4 = rt::non_null(_1.cast::<*mut u8>().read());
    _2 = _4;
    _5 = _1.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
    _3 = f371_deallocate_if_any(_2, _5);
    return ();
}

/// `slab::arena::impl-Arena::id_at`
pub unsafe fn f233_id_at(mut _0: *mut u8, mut _1: u32) -> T3_Option {
    let mut _2: T3_Option;
    let mut _3: *mut u8;
    let mut _4: T29_Option;
    let mut _5: T79_RefSlice;
    let mut _6: *mut u8;
    let mut _7: usize;
    let mut _8: *mut u8;
    let mut _9: T3_Option;
    let mut _10: T0_GroupId;
    let mut _11: u64;
    let mut _15: u32;
    _6 = _0;
    _5 = f212_deref(_6);
    _7 = _1 as usize;
    _4 = f213_get(_5, _7);
    _15 = rt::Enum::variant_of(&_4);
    match _15 as u32 {
        1 => {
            _8 = rt::field::<_, *mut u8>(&_4, 1, 0);
            _3 = _8;
        }
        0 => {
            _9 = T3_Option::v0();
            return _9;
        }
        _ => {
            rt::unreachable();
        }
    }
    _11 = _3.cast::<u64>().read();
    _10 = T0_GroupId { f0: _1, f1: _11 };
    _2 = T3_Option::v1(_10);
    return _2;
}

/// `core::num::overflow::impl-Overflow-for-usize::overflow`
#[inline]
pub unsafe fn f234_overflow(mut _0: usize) -> T37_TryFromIntError {
    let mut _1: T37_TryFromIntError;
    let mut _2: T38_IntErrorKind;
    _2 = T38_IntErrorKind::v2();
    _1 = T37_TryFromIntError { f0: _2 };
    return _1;
}

/// `core::slice::from_raw_parts<u32>`
#[inline]
pub unsafe fn f235_from_raw_parts(mut _0: *mut u8, mut _1: usize) -> T39_RefSlice {
    let mut _2: T39_RefSlice;
    let mut _3: T39_RefSlice;
    let mut _4: T39_RefSlice;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _8: usize;
    _5 = _0;
    _4 = T39_RefSlice { f0: _5, f1: _1 };
    _8 = _4.f1;
    _6 = _4.f0;
    _3 = T39_RefSlice { f0: _6, f1: _8 };
    _8 = _3.f1;
    _6 = _3.f0;
    _2 = T39_RefSlice { f0: _6, f1: _8 };
    return _2;
}

/// `core::slice::index::impl-SliceIndex-a-T-for-usize::get<u32>`
#[inline]
pub unsafe fn f236_get(mut _0: usize, mut _1: T39_RefSlice) -> T29_Option {
    let mut _2: T29_Option;
    let mut _3: bool;
    let mut _4: usize;
    let mut _5: T29_Option;
    let mut _6: *mut u8;
    let mut _7: usize;
    let mut _8: *mut u8;
    let mut _10: usize;
    let mut _14: *mut u8;
    _4 = _1.f1;
    _3 = _0 >= _4;
    if _3 {
        _5 = T29_Option::v0();
        return _5;
    }
    _7 = _0;
    _10 = _1.f1;
    _8 = _1.f0;
    _10 = rt::Int::sub(_10, _7);
    _10 = rt::Int::sub(_10, 1usize);
    _14 = _8.cast::<u32>().wrapping_add(_7).cast::<u8>();
    _6 = _14;
    _2 = T29_Option::v1(_6);
    return _2;
}

/// `core::ops::impl-Drop-for-T::drop<core::num::TryFromIntError>`
#[inline]
pub unsafe fn f237_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `alloc::vec::impl-Vec-T::new<slab::arena::Group>`
#[inline]
pub unsafe fn f238_new() -> T18_Vec {
    let mut _0: T18_Vec;
    let mut _1: usize;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T19_Header;
    let mut _6: T11_Global;
    _1 = f372_dangling_address();
    _4 = core::ptr::without_provenance_mut::<u8>(0usize);
    _3 = _4.with_addr(_1);
    _2 = _3;
    _5 = T19_Header { f0: _2, f1: 0usize, f2: 0usize };
    _6 = T11_Global {  };
    _0 = T18_Vec { f0: _5, f1: _6 };
    return _0;
}

/// `slab::policy::impl-Pool::new`
pub unsafe fn f239_new(mut _0: u64) -> T20_Pool {
    let mut _1: T20_Pool;
    _1 = T20_Pool { f0: _0, f1: 0u64, f2: 0u64, a3: [], f3: 0u128, f4: 0u64, f5: 0u64 };
    return _1;
}

/// `alloc::vec::buffer::dangling_address<slab::cache::Track>`
#[inline]
pub unsafe fn f240_dangling_address() -> usize {
    let mut _0: usize;
    let mut _1: usize;
    let mut _2: bool;
    _1 = align_of::<T40_Track>();
    _2 = _1 < 16usize;
    if _2 {
        _0 = 16usize;
    } else {
        _0 = _1;
    }
    return _0;
}

/// `alloc::vec::buffer::dangling_address<u32>`
#[inline]
pub unsafe fn f241_dangling_address() -> usize {
    let mut _0: usize;
    let mut _1: usize;
    let mut _2: bool;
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
#[inline]
pub unsafe fn f242_len(mut _0: *mut u8) -> usize {
    let mut _1: usize;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    _3 = _0;
    _2 = _3;
    _1 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    return _1;
}

/// `alloc::vec::impl-Vec-T-A::remove_last<u32, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f243_remove_last(mut _0: *mut u8) -> u32 {
    let mut _1: u32;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: usize;
    _3 = _0;
    _2 = _3;
    _4 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _5 = rt::Int::sub(_4, 1usize);
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_5);
    _8 = rt::non_null(_2.cast::<*mut u8>().read());
    _9 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _7 = f224_slot(_8, _9);
    _6 = _7;
    _1 = _6.cast::<u32>().read();
    return _1;
}

/// `alloc::vec::buffer::grow_to<slab::cache::Track, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f244_grow_to(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> *mut u8 {
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: T11_Global;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _14: T11_Global;
    _5 = size_of::<T40_Track>();
    _6 = align_of::<T40_Track>();
    {
        let mut storage = core::mem::MaybeUninit::<T11_Global>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        _9 = _0;
        _10 = _9.cast::<T11_Global>().read();
        _7.cast::<T11_Global>().write(_10);
        _11 = _7;
        _12 = _1;
        _8 = f363_resize_or_abort(_11, _12, _2, _3, _5, _6);
        _14 = _7.cast::<T11_Global>().read();
        _0.cast::<T11_Global>().write(_14);
        _13 = ();
        _4 = _8;
    }
    return _4;
}

/// `alloc::vec::slot<slab::cache::Track>`
#[inline]
pub unsafe fn f245_slot(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T40_Track>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _2 = _3.with_addr(_4);
    return _2;
}

/// `slab::cache::write_whole`
pub unsafe fn f246_write_whole(mut _0: *mut u8, mut _1: *mut u8, mut _2: T1_RefSlice) -> T41_Option {
    let mut _3: T41_Option;
    let mut _4: u32;
    let mut _5: u32;
    let mut _6: *mut u8;
    let mut _7: u64;
    let mut _8: T14_Option;
    let mut _9: T36_Result;
    let mut _10: usize;
    let mut _11: *mut u8;
    let mut _12: u32;
    let mut _13: T41_Option;
    let mut _14: T14_Option;
    let mut _15: u32;
    let mut _16: T41_Option;
    let mut _17: T24_Option;
    let mut _19: *mut u8;
    let mut _20: T1_RefSlice;
    let mut _21: T25_SliceRef;
    let mut _22: T41_Option;
    let mut _23: u64;
    let mut _24: u64;
    let mut _25: u32;
    let mut _26: *mut u8;
    let mut _27: u64;
    let mut _28: usize;
    let mut _29: *mut u8;
    let mut _30: ();
    let mut _31: T25_SliceRef;
    let mut _32: *mut u8;
    let mut _33: ();
    let mut _34: *mut u8;
    let mut _36: usize;
    let mut _37: u32;
    {
        let mut storage = core::mem::MaybeUninit::<T25_SliceRef>::uninit();
        _6 = (&raw mut storage).cast::<u8>();
        _11 = _1;
        _10 = f78_len(_11);
        _9 = f79_try_from(_10);
        _8 = f83_ok(_9);
        _37 = rt::Enum::variant_of(&_8);
        match _37 as u32 {
            1 => {
                _12 = rt::field::<_, u32>(&_8, 1, 4);
                _4 = _12;
            }
            0 => {
                _13 = T41_Option::v0();
                return _13;
            }
            _ => {
                rt::unreachable();
            }
        }
        _14 = f93_checked_add(_4, 1u32);
        _37 = rt::Enum::variant_of(&_14);
        match _37 as u32 {
            1 => {
                _15 = rt::field::<_, u32>(&_14, 1, 4);
                _5 = _15;
            }
            0 => {
                _16 = T41_Option::v0();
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
                _21 = rt::field::<_, T25_SliceRef>(&_17, 1, 4);
                _6.cast::<T25_SliceRef>().write(_21);
            }
            0 => {
                _22 = T41_Option::v0();
                return _22;
            }
            _ => {
                rt::unreachable();
            }
        }
        _26 = _6;
        _25 = f23_len(_26);
        _24 = _25 as u64;
        _28 = f327_size_of();
        _27 = _28 as u64;
        _23 = rt::Int::add(_24, _27);
        _7 = rt::Int::add(_23, 4u64);
        _29 = _1;
        _31 = _6.cast::<T25_SliceRef>().read();
        _30 = f326_push(_29, _31);
        _32 = _1.wrapping_add(rt::pick(12, 24));
        _33 = f64_push(_32, _5);
        _3 = T41_Option::v1(_7);
    }
    return _3;
}

/// `slab::policy::impl-Pool::resize`
pub unsafe fn f247_resize(mut _0: *mut u8, mut _1: u64) -> () {
    _0.wrapping_add(16).cast::<u64>().write(_1);
    return ();
}

/// `slab::policy::impl-Pool::excess`
pub unsafe fn f248_excess(mut _0: *mut u8) -> u64 {
    let mut _1: u64;
    let mut _2: u64;
    let mut _3: u64;
    _2 = _0.wrapping_add(24).cast::<u64>().read();
    _3 = f359_target(_0);
    _1 = f255_saturating_sub(_2, _3);
    return _1;
}

/// `slab::policy::impl-Pool::reclaimable`
pub unsafe fn f249_reclaimable(mut _0: *mut u8) -> u64 {
    let mut _1: u64;
    let mut _2: u64;
    let mut _3: u64;
    _2 = _0.wrapping_add(24).cast::<u64>().read();
    _3 = _0.wrapping_add(32).cast::<u64>().read();
    _1 = f255_saturating_sub(_2, _3);
    return _1;
}

/// `core::num::unsigned::dividing::impl-u64::div_euclid`
#[inline]
pub unsafe fn f250_div_euclid(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64;
    let mut _3: bool;
    let mut _4: T83_RefStr;
    let mut _5: *mut u8;
    let mut _6: T1_RefSlice;
    let mut _7: T84_generated_7f443bcd057b90f4;
    let mut _8: T58_Location;
    let mut _11: usize;
    _3 = _1 == 0u64;
    if _3 {
        _5 = S2_string_0.get();
        _11 = 25usize;
        _6 = T1_RefSlice { f0: _5, f1: _11 };
        _4 = T83_RefStr { f0: _6 };
        _8 = T58_Location::v0();
        _7 = f292_abort(_4, _8);
        rt::unreachable();
    }
    _2 = f373_over(_0, _1);
    return _2;
}

/// `slab::policy::impl-Pool::average`
pub unsafe fn f251_average(mut _0: *mut u8) -> T41_Option {
    let mut _1: T41_Option;
    let mut _2: bool;
    let mut _3: u64;
    let mut _4: T41_Option;
    let mut _5: u64;
    let mut _6: T93_Result;
    let mut _7: u128;
    let mut _8: u128;
    let mut _9: u128;
    let mut _10: u64;
    _3 = _0.wrapping_add(40).cast::<u64>().read();
    _2 = _3 == 0u64;
    if _2 {
        _4 = T41_Option::v0();
        return _4;
    }
    _8 = _0.cast::<u128>().read();
    _10 = _0.wrapping_add(40).cast::<u64>().read();
    _9 = _10 as u128;
    _7 = rt::Int::div(_8, _9);
    _6 = f360_try_from(_7);
    _5 = f361_unwrap_or(_6, 18446744073709551615u64);
    _1 = T41_Option::v1(_5);
    return _1;
}

/// `core::option::impl-Option-T-2::unwrap_or<u64, impl core::ops::impl-Drop-for-T<u64>>`
#[inline]
pub unsafe fn f252_unwrap_or(mut _0: T41_Option, mut _1: u64) -> u64 {
    let mut _2: *mut u8;
    let mut _3: u64;
    let mut _4: u64;
    let mut _5: ();
    let mut _6: bool;
    let mut _7: *mut u8;
    let mut _10: u32;
    let mut _11: ();
    {
        let mut storage = core::mem::MaybeUninit::<T41_Option>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _6 = false;
        _2.cast::<T41_Option>().write(_0);
        _6 = true;
        _10 = <T41_Option as rt::Enum>::variant(_2, true);
        match _10 as u32 {
            1 => {
                _6 = false;
                _4 = _2.wrapping_add(8).cast::<u64>().read();
                _5 = f374_drop(_1);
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
            _11 = f375_drop(_7);
        }
        _6 = false;
        return _3;
    }
    rt::unreachable()
}

/// `slab::arena::impl-Meta::is_kept`
pub unsafe fn f253_is_kept(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: u32;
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
#[inline]
pub unsafe fn f254_push_front(mut _0: *mut u8, mut _1: T0_GroupId) -> () {
    let mut _2: usize;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: ();
    let mut _7: usize;
    let mut _8: *mut u8;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _11: ();
    let mut _12: usize;
    let mut _13: usize;
    _3 = _0;
    _4 = _0.wrapping_add(rt::pick(8, 16));
    _5 = _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
    _6 = f208_make_room(_3, _4, _5, 1usize);
    _8 = _0;
    _7 = f209_capacity(_8);
    _9 = _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _2 = f376_previous(_7, _9);
    _10 = _0;
    _11 = f211_put(_10, _2, _1);
    _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_2);
    _12 = _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
    _13 = rt::Int::add(_12, 1usize);
    _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().write(_13);
    return ();
}

/// `core::num::unsigned::arithmetic::impl-u64::saturating_sub`
#[inline]
pub unsafe fn f255_saturating_sub(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64;
    _2 = _0.saturating_sub(_1);
    return _2;
}

/// `core::slice::from_raw_parts<slab::store::Slab>`
#[inline]
pub unsafe fn f256_from_raw_parts(mut _0: *mut u8, mut _1: usize) -> T44_RefSlice {
    let mut _2: T44_RefSlice;
    let mut _3: T44_RefSlice;
    let mut _4: T44_RefSlice;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _8: usize;
    _5 = _0;
    _4 = T44_RefSlice { f0: _5, f1: _1 };
    _8 = _4.f1;
    _6 = _4.f0;
    _3 = T44_RefSlice { f0: _6, f1: _8 };
    _8 = _3.f1;
    _6 = _3.f0;
    _2 = T44_RefSlice { f0: _6, f1: _8 };
    return _2;
}

/// `slab::store::impl-StreamSlab::open`
#[inline(never)]
#[cold]
pub unsafe fn f257_open(mut _0: *mut u8, mut _1: T45_Lane, mut _2: usize) -> T14_Option {
    let mut _3: T14_Option;
    let mut _4: u32;
    let mut _5: bool;
    let mut _6: usize;
    let mut _7: u32;
    let mut _8: T14_Option;
    let mut _9: T14_Option;
    let mut _10: *mut u8;
    let mut _11: u32;
    let mut _12: T14_Option;
    let mut _13: T14_Option;
    let mut _14: T14_Option;
    let mut _18: u32;
    _7 = _0.wrapping_add(rt::pick(52, 88)).cast::<u32>().read();
    _6 = _7 as usize;
    _5 = _2 > _6;
    if _5 {
        _8 = T14_Option::v0();
        return _8;
    }
    _10 = _0;
    _9 = f377_vacant(_10);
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
#[inline]
pub unsafe fn f258_from_raw_parts_mut(mut _0: *mut u8, mut _1: usize) -> T46_MutSlice {
    let mut _2: T46_MutSlice;
    let mut _3: T46_MutSlice;
    let mut _4: usize;
    let mut _5: T46_MutSlice;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _9: usize;
    _4 = size_of::<[T48_Slab; 0]>();
    _6 = _0;
    _5 = T46_MutSlice { f0: _6, f1: _1 };
    _9 = _5.f1;
    _7 = _5.f0;
    _3 = T46_MutSlice { f0: _7, f1: _9 };
    _9 = _3.f1;
    _7 = _3.f0;
    _2 = T46_MutSlice { f0: _7, f1: _9 };
    return _2;
}

/// `core::slice::index::impl-SliceIndex-a-mut-T-for-usize::get<slab::store::Slab>`
#[inline]
pub unsafe fn f259_get(mut _0: usize, mut _1: T46_MutSlice) -> T29_Option {
    let mut _2: T29_Option;
    let mut _3: bool;
    let mut _4: usize;
    let mut _5: T44_RefSlice;
    let mut _6: T29_Option;
    let mut _7: *mut u8;
    let mut _8: T46_MutSlice;
    let mut _9: *mut u8;
    let mut _11: usize;
    _11 = _1.f1;
    _9 = _1.f0;
    _5 = T44_RefSlice { f0: _9, f1: _11 };
    _4 = f378_len(_5);
    _3 = _0 >= _4;
    if _3 {
        _6 = T29_Option::v0();
        return _6;
    }
    _11 = _1.f1;
    _9 = _1.f0;
    _8 = T46_MutSlice { f0: _9, f1: _11 };
    _7 = f379_index_mut(_8, _0);
    _2 = T29_Option::v1(_7);
    return _2;
}

/// `core::slice::index::impl-SliceIndex-a-T-for-usize::get<slab::store::Slab>`
#[inline]
pub unsafe fn f260_get(mut _0: usize, mut _1: T44_RefSlice) -> T29_Option {
    let mut _2: T29_Option;
    let mut _3: bool;
    let mut _4: usize;
    let mut _5: T29_Option;
    let mut _6: *mut u8;
    let mut _7: usize;
    let mut _8: *mut u8;
    let mut _10: usize;
    let mut _14: *mut u8;
    _4 = _1.f1;
    _3 = _0 >= _4;
    if _3 {
        _5 = T29_Option::v0();
        return _5;
    }
    _7 = _0;
    _10 = _1.f1;
    _8 = _1.f0;
    _10 = rt::Int::sub(_10, _7);
    _10 = rt::Int::sub(_10, 1usize);
    _14 = _8.cast::<T48_Slab>().wrapping_add(_7).cast::<u8>();
    _6 = _14;
    _2 = T29_Option::v1(_6);
    return _2;
}

/// `alloc::vec::impl-DerefSlice-for-Vec-T-A::deref<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f261_deref(mut _0: *mut u8) -> T1_RefSlice {
    let mut _1: T1_RefSlice;
    let mut _2: T1_RefSlice;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T1_RefSlice;
    let mut _6: T1_RefSlice;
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
    _6 = f380_from_raw_parts(_7, _9);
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
#[inline]
pub unsafe fn f262_element(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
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

/// `alloc::vec::buffer::dangling_address<slab::store::Slab>`
#[inline]
pub unsafe fn f263_dangling_address() -> usize {
    let mut _0: usize;
    let mut _1: usize;
    let mut _2: bool;
    _1 = align_of::<T48_Slab>();
    _2 = _1 < 16usize;
    if _2 {
        _0 = 16usize;
    } else {
        _0 = _1;
    }
    return _0;
}

/// `core::cmp::scalars::impl-PartialEq-for-u32::eq`
#[inline]
pub unsafe fn f264_eq(mut _0: *mut u8, mut _1: *mut u8) -> bool {
    let mut _2: bool;
    let mut _3: u32;
    let mut _4: u32;
    _3 = _0.cast::<u32>().read();
    _4 = _1.cast::<u32>().read();
    _2 = _3 == _4;
    return _2;
}

/// `alloc::vec::impl-DerefSliceMut-for-Vec-T-A::deref_mut<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f265_deref_mut(mut _0: *mut u8) -> T27_MutSlice {
    let mut _1: T27_MutSlice;
    let mut _2: T27_MutSlice;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T27_MutSlice;
    let mut _6: T27_MutSlice;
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
    _6 = f381_from_raw_parts_mut(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T27_MutSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T27_MutSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T27_MutSlice { f0: _10, f1: _12 };
    return _1;
}

/// `alloc::vec::impl-Vec-T-A-2::truncate<u32, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<u32>>`
pub unsafe fn f266_truncate(mut _0: *mut u8, mut _1: usize) -> () {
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
    _3 = f382_drops_nothing();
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
                _12 = f224_slot(_5, _6);
                _14 = _12;
                _13 = f269_drop(_14);
                _6 = rt::Int::add(_6, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `alloc::vec::buffer::deallocate_in<u32, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f267_deallocate_in(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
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
    _5 = size_of::<u32>();
    _3 = rt::Int::mul(_2, _5);
    _6 = _1;
    _7 = align_of::<u32>();
    _8 = f383_deallocate(_0, _6, _3, _7);
    return ();
}

/// `core::ops::impl-Drop-for-T::drop<alloc::alloc::Global>`
#[inline]
pub unsafe fn f268_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `core::ops::impl-Drop-for-T::drop<u32>`
#[inline]
pub unsafe fn f269_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `core::result::Result::impl-Drop::drop<u32, core::num::TryFromIntError, impl core::ops::impl-Drop-for-T<u32>, impl core::ops::impl-Drop-for-T<core::num::TryFromIntError>>`
#[inline]
pub unsafe fn f270_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _4: u32;
    let mut _5: ();
    _4 = <T36_Result as rt::Enum>::variant(_0, true);
    match _4 as u32 {
        0 => {
            _1 = _0.wrapping_add(4);
            _5 = f269_drop(_1);
            return ();
        }
        1 => {
            _1 = _0.wrapping_add(1);
            _5 = f237_drop(_1);
            return ();
        }
        _ => {
            rt::unreachable();
        }
    }
    rt::unreachable()
}

/// `alloc::vec::buffer::dangling_address<u8>`
#[inline]
pub unsafe fn f271_dangling_address() -> usize {
    let mut _0: usize;
    let mut _1: usize;
    let mut _2: bool;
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
pub unsafe fn f272_truncate(mut _0: *mut u8, mut _1: usize) -> () {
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
    _5 = rt::non_null(_2.cast::<*mut u8>().read());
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

/// `alloc::vec::buffer::deallocate_in<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f273_deallocate_in(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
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
    _5 = size_of::<u8>();
    _3 = rt::Int::mul(_2, _5);
    _6 = _1;
    _7 = align_of::<u8>();
    _8 = f383_deallocate(_0, _6, _3, _7);
    return ();
}

/// `alloc::vec::buffer::dangling_address<slab::cases::Written>`
#[inline]
pub unsafe fn f274_dangling_address() -> usize {
    let mut _0: usize;
    let mut _1: usize;
    let mut _2: bool;
    _1 = align_of::<T57_Written>();
    _2 = _1 < 16usize;
    if _2 {
        _0 = 16usize;
    } else {
        _0 = _1;
    }
    return _0;
}

/// `alloc::vec::buffer::dangling_address<slab::cache::TrackId>`
#[inline]
pub unsafe fn f275_dangling_address() -> usize {
    let mut _0: usize;
    let mut _1: usize;
    let mut _2: bool;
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
#[inline]
pub unsafe fn f276_grow_to(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> *mut u8 {
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: T11_Global;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _14: T11_Global;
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
        _8 = f363_resize_or_abort(_11, _12, _2, _3, _5, _6);
        _14 = _7.cast::<T11_Global>().read();
        _0.cast::<T11_Global>().write(_14);
        _13 = ();
        _4 = _8;
    }
    return _4;
}

/// `alloc::vec::slot<slab::cache::TrackId>`
#[inline]
pub unsafe fn f277_slot(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T2_TrackId>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _2 = _3.with_addr(_4);
    return _2;
}

/// `core::slice::from_raw_parts<slab::cache::TrackId>`
#[inline]
pub unsafe fn f278_from_raw_parts(mut _0: *mut u8, mut _1: usize) -> T61_RefSlice {
    let mut _2: T61_RefSlice;
    let mut _3: T61_RefSlice;
    let mut _4: T61_RefSlice;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _8: usize;
    _5 = _0;
    _4 = T61_RefSlice { f0: _5, f1: _1 };
    _8 = _4.f1;
    _6 = _4.f0;
    _3 = T61_RefSlice { f0: _6, f1: _8 };
    _8 = _3.f1;
    _6 = _3.f0;
    _2 = T61_RefSlice { f0: _6, f1: _8 };
    return _2;
}

/// `core::slice::index::impl-SliceIndex-a-T-for-usize::get<slab::cache::TrackId>`
#[inline]
pub unsafe fn f279_get(mut _0: usize, mut _1: T61_RefSlice) -> T29_Option {
    let mut _2: T29_Option;
    let mut _3: bool;
    let mut _4: usize;
    let mut _5: T29_Option;
    let mut _6: *mut u8;
    let mut _7: usize;
    let mut _8: *mut u8;
    let mut _10: usize;
    let mut _14: *mut u8;
    _4 = _1.f1;
    _3 = _0 >= _4;
    if _3 {
        _5 = T29_Option::v0();
        return _5;
    }
    _7 = _0;
    _10 = _1.f1;
    _8 = _1.f0;
    _10 = rt::Int::sub(_10, _7);
    _10 = rt::Int::sub(_10, 1usize);
    _14 = _8.cast::<T2_TrackId>().wrapping_add(_7).cast::<u8>();
    _6 = _14;
    _2 = T29_Option::v1(_6);
    return _2;
}

/// `alloc::vec::buffer::grow_to<slab::cases::Written, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f280_grow_to(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> *mut u8 {
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: T11_Global;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _14: T11_Global;
    _5 = size_of::<T57_Written>();
    _6 = align_of::<T57_Written>();
    {
        let mut storage = core::mem::MaybeUninit::<T11_Global>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        _9 = _0;
        _10 = _9.cast::<T11_Global>().read();
        _7.cast::<T11_Global>().write(_10);
        _11 = _7;
        _12 = _1;
        _8 = f363_resize_or_abort(_11, _12, _2, _3, _5, _6);
        _14 = _7.cast::<T11_Global>().read();
        _0.cast::<T11_Global>().write(_14);
        _13 = ();
        _4 = _8;
    }
    return _4;
}

/// `alloc::vec::slot<slab::cases::Written>`
#[inline]
pub unsafe fn f281_slot(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T57_Written>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _2 = _3.with_addr(_4);
    return _2;
}

/// `core::slice::from_raw_parts_mut<slab::cases::Written>`
#[inline]
pub unsafe fn f282_from_raw_parts_mut(mut _0: *mut u8, mut _1: usize) -> T62_MutSlice {
    let mut _2: T62_MutSlice;
    let mut _3: T62_MutSlice;
    let mut _4: usize;
    let mut _5: T62_MutSlice;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _9: usize;
    _4 = size_of::<[T57_Written; 0]>();
    _6 = _0;
    _5 = T62_MutSlice { f0: _6, f1: _1 };
    _9 = _5.f1;
    _7 = _5.f0;
    _3 = T62_MutSlice { f0: _7, f1: _9 };
    _9 = _3.f1;
    _7 = _3.f0;
    _2 = T62_MutSlice { f0: _7, f1: _9 };
    return _2;
}

/// `core::slice::impl-RefSlice-a-T-3::len<slab::cases::Written>`
#[inline]
pub unsafe fn f283_len(mut _0: T60_RefSlice) -> usize {
    let mut _1: usize;
    _1 = _0.f1;
    return _1;
}

/// `core::slice::impl-MutSlice-a-T-3::index_mut<slab::cases::Written>`
#[inline]
pub unsafe fn f284_index_mut(mut _0: T62_MutSlice, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    _3 = _0.f0;
    _4 = f387_element(_3, _1);
    _2 = _4;
    return _2;
}

/// `core::slice::slots::clones_in_bulk<u8, impl core::clone::impl-Clone-for-T<u8>>`
#[inline]
pub unsafe fn f285_clones_in_bulk() -> bool {
    let mut _0: bool;
    let mut _1: T94_MutSlice;
    let mut _3: T94_MutSlice;
    let mut _4: T1_RefSlice;
    let mut _5: T1_RefSlice;
    let mut _6: *mut u8;
    let mut _8: usize;
    _1 = f388_empty_mut();
    _5 = f389_empty();
    _8 = _5.f1;
    _6 = _5.f0;
    _4 = T1_RefSlice { f0: _6, f1: _8 };
    _8 = _1.f1;
    _6 = _1.f0;
    _3 = T94_MutSlice { f0: _6, f1: _8 };
    _0 = f390_clone_in_bulk(_3, _4);
    return _0;
}

/// `alloc::vec::gap::replace_with<alloc::vec::Vec<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>, alloc::vec::editing::impl-Vec-T-A::extend_from_slice::closure-1<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::clone::impl-Clone-for-T<u8>, core::slice::RefSlice<u8>>, impl alloc::vec::editing::impl-Vec-T-A::extend_from_slice::closure-1::FnOnce<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::clone::impl-Clone-for-T<u8>>>`
#[inline]
pub unsafe fn f286_replace_with(mut _0: *mut u8, mut _1: T82_closure_1) -> () {
    let mut _2: *mut u8;
    let mut _3: T49_Vec;
    let mut _4: T82_closure_1;
    let mut _5: T49_Vec;
    let mut _6: *mut u8;
    let mut _7: ();
    _2 = _0;
    _4 = _1;
    _6 = _2;
    _5 = _6.cast::<T49_Vec>().read();
    _3 = f391_apply(_4, _5);
    _2.cast::<T49_Vec>().write(_3);
    _7 = ();
    return ();
}

/// `alloc::vec::editing::impl-Vec-T-A::append_clones<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::clone::impl-Clone-for-T<u8>>`
#[inline]
pub unsafe fn f287_append_clones(mut _0: *mut u8, mut _1: T1_RefSlice) -> () {
    let mut _2: usize;
    let mut _4: *mut u8;
    let mut _5: T1_RefSlice;
    let mut _6: ();
    let mut _7: *mut u8;
    let mut _9: usize;
    _2 = f94_len(_1);
    _9 = _1.f1;
    _7 = _1.f0;
    _5 = T1_RefSlice { f0: _7, f1: _9 };
    _4 = _0;
    _6 = f392_clone_into_spare(_4, _5, _2);
    return ();
}

/// `core::slice::index::impl-SliceIndex-a-mut-T-for-usize::get<slab::cases::Written>`
#[inline]
pub unsafe fn f288_get(mut _0: usize, mut _1: T62_MutSlice) -> T29_Option {
    let mut _2: T29_Option;
    let mut _3: bool;
    let mut _4: usize;
    let mut _5: T60_RefSlice;
    let mut _6: T29_Option;
    let mut _7: *mut u8;
    let mut _8: T62_MutSlice;
    let mut _9: *mut u8;
    let mut _11: usize;
    _11 = _1.f1;
    _9 = _1.f0;
    _5 = T60_RefSlice { f0: _9, f1: _11 };
    _4 = f283_len(_5);
    _3 = _0 >= _4;
    if _3 {
        _6 = T29_Option::v0();
        return _6;
    }
    _11 = _1.f1;
    _9 = _1.f0;
    _8 = T62_MutSlice { f0: _9, f1: _11 };
    _7 = f284_index_mut(_8, _0);
    _2 = T29_Option::v1(_7);
    return _2;
}

/// `core::slice::from_raw_parts<slab::cases::Written>`
#[inline]
pub unsafe fn f289_from_raw_parts(mut _0: *mut u8, mut _1: usize) -> T60_RefSlice {
    let mut _2: T60_RefSlice;
    let mut _3: T60_RefSlice;
    let mut _4: T60_RefSlice;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _8: usize;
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

/// `core::slice::index::impl-SliceIndex-a-T-for-usize::get<slab::cases::Written>`
#[inline]
pub unsafe fn f290_get(mut _0: usize, mut _1: T60_RefSlice) -> T29_Option {
    let mut _2: T29_Option;
    let mut _3: bool;
    let mut _4: usize;
    let mut _5: T29_Option;
    let mut _6: *mut u8;
    let mut _7: usize;
    let mut _8: *mut u8;
    let mut _10: usize;
    let mut _14: *mut u8;
    _4 = _1.f1;
    _3 = _0 >= _4;
    if _3 {
        _5 = T29_Option::v0();
        return _5;
    }
    _7 = _0;
    _10 = _1.f1;
    _8 = _1.f0;
    _10 = rt::Int::sub(_10, _7);
    _10 = rt::Int::sub(_10, 1usize);
    _14 = _8.cast::<T57_Written>().wrapping_add(_7).cast::<u8>();
    _6 = _14;
    _2 = T29_Option::v1(_6);
    return _2;
}

/// `alloc::vec::impl-Vec-T-A-2::len<slab::cache::TrackId, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f291_len(mut _0: *mut u8) -> usize {
    let mut _1: usize;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    _3 = _0;
    _2 = _3;
    _1 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    return _1;
}

/// `alloc::vec::editing::impl-Vec-T-A::swap_remove::string-0`
pub static S0_string_0: rt::Static<[u8; 19]> = rt::Static::new(unsafe { *b"index out of bounds" });

/// `core::panicking::abort`
#[inline(never)]
pub unsafe fn f292_abort(mut _0: T83_RefStr, mut _1: T58_Location) -> T84_generated_7f443bcd057b90f4 {
    let mut _2: T84_generated_7f443bcd057b90f4;
    let mut _3: T83_RefStr;
    let mut _4: T1_RefSlice;
    let mut _5: T1_RefSlice;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: T58_Location;
    let mut _11: T95_LocationText;
    let mut _12: *mut u8;
    let mut _14: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T95_LocationText>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T58_Location>::uninit();
            _9 = (&raw mut storage).cast::<u8>();
            _3 = _0;
            _10 = f393_aborting_caller(_1);
            _9.cast::<T58_Location>().write(_10);
            _8 = _9;
            _11 = f394_text(_8);
            _7.cast::<T95_LocationText>().write(_11);
            _6 = _7;
            _5 = f395_as_bytes(_6);
            _14 = _5.f1;
            _12 = _5.f0;
            _4 = T1_RefSlice { f0: _12, f1: _14 };
            _2 = f396_abort_at(_3, _4);
        }
    }
    return _2;
}

/// `alloc::vec::impl-Vec-T-A::remove_last<slab::cache::TrackId, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f293_remove_last(mut _0: *mut u8) -> T2_TrackId {
    let mut _1: T2_TrackId;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: usize;
    _3 = _0;
    _2 = _3;
    _4 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _5 = rt::Int::sub(_4, 1usize);
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_5);
    _8 = rt::non_null(_2.cast::<*mut u8>().read());
    _9 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _7 = f277_slot(_8, _9);
    _6 = _7;
    _1 = _6.cast::<T2_TrackId>().read();
    return _1;
}

/// `alloc::vec::impl-Vec-T-A::replace<slab::cache::TrackId, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f294_replace(mut _0: *mut u8, mut _1: usize, mut _2: T2_TrackId) -> T2_TrackId {
    let mut _3: T2_TrackId;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: T2_TrackId;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: ();
    _5 = _0;
    _4 = _5;
    _8 = rt::non_null(_4.cast::<*mut u8>().read());
    _6 = f277_slot(_8, _1);
    _9 = _6;
    _7 = _9.cast::<T2_TrackId>().read();
    _6.cast::<T2_TrackId>().write(_2);
    _10 = ();
    _3 = _7;
    return _3;
}

/// `alloc::vec::impl-Vec-T-A::remove_last<slab::cases::Written, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f295_remove_last(mut _0: *mut u8) -> T57_Written {
    let mut _1: T57_Written;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: usize;
    _3 = _0;
    _2 = _3;
    _4 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _5 = rt::Int::sub(_4, 1usize);
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_5);
    _8 = rt::non_null(_2.cast::<*mut u8>().read());
    _9 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _7 = f281_slot(_8, _9);
    _6 = _7;
    _1 = _6.cast::<T57_Written>().read();
    return _1;
}

/// `alloc::vec::impl-Vec-T-A::replace<slab::cases::Written, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f296_replace(mut _0: *mut u8, mut _1: usize, mut _2: T57_Written) -> T57_Written {
    let mut _3: T57_Written;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: T57_Written;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: ();
    _5 = _0;
    _4 = _5;
    _8 = rt::non_null(_4.cast::<*mut u8>().read());
    _6 = f281_slot(_8, _1);
    _9 = _6;
    _7 = _9.cast::<T57_Written>().read();
    _6.cast::<T57_Written>().write(_2);
    _10 = ();
    _3 = _7;
    return _3;
}

/// `core::ops::range::impl-RangeInclusive-T::new<u32>`
pub unsafe fn f297_new(mut _0: u32, mut _1: u32) -> T85_RangeInclusive {
    let mut _2: T85_RangeInclusive;
    _2 = T85_RangeInclusive { f0: _0, f1: _1, f2: false };
    return _2;
}

/// `core::iter::step::impl-Iterator-for-RangeInclusive-T::next<u32, impl core::iter::step::integers::impl-Step-for-u32>`
#[inline]
pub unsafe fn f298_next(mut _0: *mut u8) -> T14_Option {
    let mut _1: T14_Option;
    let mut _2: u32;
    let mut _3: u32;
    let mut _4: bool;
    let mut _5: T14_Option;
    let mut _6: T14_Option;
    let mut _7: u32;
    let mut _8: bool;
    let mut _9: T14_Option;
    let mut _10: u32;
    let mut _11: bool;
    let mut _12: T14_Option;
    let mut _16: u32;
    _2 = _0.cast::<u32>().read();
    _3 = _0.wrapping_add(4).cast::<u32>().read();
    _4 = f397_is_before(_3, _2);
    if _4 {
        _5 = T14_Option::v0();
        return _5;
    }
    'b0: {
        'b1: {
            _6 = f398_successor(_2, _3);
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

/// `core::ops::range::RangeInclusive::impl-Drop::drop<u32, impl core::ops::impl-Drop-for-T<u32>>`
#[inline]
pub unsafe fn f299_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f269_drop(_1);
    _1 = _0.wrapping_add(4);
    _5 = f269_drop(_1);
    return ();
}

/// `alloc::vec::impl-Vec-T-A-2::truncate<slab::cache::TrackId, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<slab::cache::TrackId>>`
pub unsafe fn f300_truncate(mut _0: *mut u8, mut _1: usize) -> () {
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
    _3 = f399_drops_nothing();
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
                _12 = f277_slot(_5, _6);
                _14 = _12;
                _13 = f400_drop(_14);
                _6 = rt::Int::add(_6, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `alloc::vec::buffer::deallocate_in<slab::cache::TrackId, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f301_deallocate_in(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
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
    _5 = size_of::<T2_TrackId>();
    _3 = rt::Int::mul(_2, _5);
    _6 = _1;
    _7 = align_of::<T2_TrackId>();
    _8 = f383_deallocate(_0, _6, _3, _7);
    return ();
}

/// `alloc::vec::impl-Vec-T-A-2::truncate<slab::cases::Written, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl slab::cases::Written::impl-Drop>`
pub unsafe fn f302_truncate(mut _0: *mut u8, mut _1: usize) -> () {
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
    _3 = f401_drops_nothing();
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
                _12 = f281_slot(_5, _6);
                _14 = _12;
                _13 = f156_drop(_14);
                _6 = rt::Int::add(_6, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `alloc::vec::buffer::deallocate_in<slab::cases::Written, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f303_deallocate_in(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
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
    _5 = size_of::<T57_Written>();
    _3 = rt::Int::mul(_2, _5);
    _6 = _1;
    _7 = align_of::<T57_Written>();
    _8 = f383_deallocate(_0, _6, _3, _7);
    return ();
}

/// `alloc::vec::buffer::dangling_address<slab::cases::Held>`
#[inline]
pub unsafe fn f304_dangling_address() -> usize {
    let mut _0: usize;
    let mut _1: usize;
    let mut _2: bool;
    _1 = align_of::<T66_Held>();
    _2 = _1 < 16usize;
    if _2 {
        _0 = 16usize;
    } else {
        _0 = _1;
    }
    return _0;
}

/// `alloc::vec::buffer::grow_to<slab::cases::Held, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f305_grow_to(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> *mut u8 {
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: T11_Global;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _14: T11_Global;
    _5 = size_of::<T66_Held>();
    _6 = align_of::<T66_Held>();
    {
        let mut storage = core::mem::MaybeUninit::<T11_Global>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        _9 = _0;
        _10 = _9.cast::<T11_Global>().read();
        _7.cast::<T11_Global>().write(_10);
        _11 = _7;
        _12 = _1;
        _8 = f363_resize_or_abort(_11, _12, _2, _3, _5, _6);
        _14 = _7.cast::<T11_Global>().read();
        _0.cast::<T11_Global>().write(_14);
        _13 = ();
        _4 = _8;
    }
    return _4;
}

/// `alloc::vec::slot<slab::cases::Held>`
#[inline]
pub unsafe fn f306_slot(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T66_Held>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _2 = _3.with_addr(_4);
    return _2;
}

/// `core::slice::from_raw_parts_mut<slab::cases::Held>`
#[inline]
pub unsafe fn f307_from_raw_parts_mut(mut _0: *mut u8, mut _1: usize) -> T69_MutSlice {
    let mut _2: T69_MutSlice;
    let mut _3: T69_MutSlice;
    let mut _4: usize;
    let mut _5: T69_MutSlice;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _9: usize;
    _4 = size_of::<[T66_Held; 0]>();
    _6 = _0;
    _5 = T69_MutSlice { f0: _6, f1: _1 };
    _9 = _5.f1;
    _7 = _5.f0;
    _3 = T69_MutSlice { f0: _7, f1: _9 };
    _9 = _3.f1;
    _7 = _3.f0;
    _2 = T69_MutSlice { f0: _7, f1: _9 };
    return _2;
}

/// `core::slice::impl-RefSlice-a-T-3::len<slab::cases::Held>`
#[inline]
pub unsafe fn f308_len(mut _0: T68_RefSlice) -> usize {
    let mut _1: usize;
    _1 = _0.f1;
    return _1;
}

/// `core::slice::impl-MutSlice-a-T-3::index_mut<slab::cases::Held>`
#[inline]
pub unsafe fn f309_index_mut(mut _0: T69_MutSlice, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    _3 = _0.f0;
    _4 = f402_element(_3, _1);
    _2 = _4;
    return _2;
}

/// `core::slice::from_raw_parts<slab::cases::Held>`
#[inline]
pub unsafe fn f310_from_raw_parts(mut _0: *mut u8, mut _1: usize) -> T68_RefSlice {
    let mut _2: T68_RefSlice;
    let mut _3: T68_RefSlice;
    let mut _4: T68_RefSlice;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _8: usize;
    _5 = _0;
    _4 = T68_RefSlice { f0: _5, f1: _1 };
    _8 = _4.f1;
    _6 = _4.f0;
    _3 = T68_RefSlice { f0: _6, f1: _8 };
    _8 = _3.f1;
    _6 = _3.f0;
    _2 = T68_RefSlice { f0: _6, f1: _8 };
    return _2;
}

/// `core::slice::index::impl-SliceIndex-a-T-for-usize::get<slab::cases::Held>`
#[inline]
pub unsafe fn f311_get(mut _0: usize, mut _1: T68_RefSlice) -> T29_Option {
    let mut _2: T29_Option;
    let mut _3: bool;
    let mut _4: usize;
    let mut _5: T29_Option;
    let mut _6: *mut u8;
    let mut _7: usize;
    let mut _8: *mut u8;
    let mut _10: usize;
    let mut _14: *mut u8;
    _4 = _1.f1;
    _3 = _0 >= _4;
    if _3 {
        _5 = T29_Option::v0();
        return _5;
    }
    _7 = _0;
    _10 = _1.f1;
    _8 = _1.f0;
    _10 = rt::Int::sub(_10, _7);
    _10 = rt::Int::sub(_10, 1usize);
    _14 = _8.cast::<T66_Held>().wrapping_add(_7).cast::<u8>();
    _6 = _14;
    _2 = T29_Option::v1(_6);
    return _2;
}

/// `core::slice::edit::impl-MutSlice-a-T::copy_from_slice::string-0`
pub static S1_string_0: rt::Static<[u8; 26]> = rt::Static::new(unsafe { *b"the slices\' lengths differ" });

/// `core::slice::copying::copy_all<u8>`
#[inline]
pub unsafe fn f312_copy_all(mut _0: T27_MutSlice, mut _1: T1_RefSlice) -> () {
    let mut _2: *mut u8;
    let mut _3: usize;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: ();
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
#[inline]
pub unsafe fn f313_remove_last(mut _0: *mut u8) -> T66_Held {
    let mut _1: T66_Held;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: usize;
    _3 = _0;
    _2 = _3;
    _4 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _5 = rt::Int::sub(_4, 1usize);
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_5);
    _8 = rt::non_null(_2.cast::<*mut u8>().read());
    _9 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _7 = f306_slot(_8, _9);
    _6 = _7;
    _1 = _6.cast::<T66_Held>().read();
    return _1;
}

/// `alloc::vec::impl-Vec-T-A::replace<slab::cases::Held, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f314_replace(mut _0: *mut u8, mut _1: usize, mut _2: T66_Held) -> T66_Held {
    let mut _3: T66_Held;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: T66_Held;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: ();
    _5 = _0;
    _4 = _5;
    _8 = rt::non_null(_4.cast::<*mut u8>().read());
    _6 = f306_slot(_8, _1);
    _9 = _6;
    _7 = _9.cast::<T66_Held>().read();
    _6.cast::<T66_Held>().write(_2);
    _10 = ();
    _3 = _7;
    return _3;
}

/// `core::cmp::are_equal<u8, impl core::cmp::scalars::impl-PartialEq-for-u8>`
#[inline(always)]
pub unsafe fn f315_are_equal(mut _0: T1_RefSlice, mut _1: T1_RefSlice) -> bool {
    let mut _2: bool;
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: T96_Result;
    let mut _6: T1_RefSlice;
    let mut _7: T1_RefSlice;
    let mut _8: bool;
    let mut _9: bool;
    let mut _10: bool;
    let mut _11: usize;
    let mut _12: bool;
    let mut _13: bool;
    let mut _14: bool;
    let mut _15: *mut u8;
    let mut _16: usize;
    let mut _17: *mut u8;
    let mut _18: usize;
    let mut _19: *mut u8;
    let mut _21: usize;
    let mut _22: u32;
    let mut _25: *mut u8;
    'b0: {
        'b1: {
            _21 = _0.f1;
            _19 = _0.f0;
            _6 = T1_RefSlice { f0: _19, f1: _21 };
            _21 = _1.f1;
            _19 = _1.f0;
            _7 = T1_RefSlice { f0: _19, f1: _21 };
            _5 = f403_eq_in_bulk(_6, _7);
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
    _3 = f94_len(_0);
    _11 = f94_len(_1);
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
                _14 = f404_eq(_15, _17);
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
pub unsafe fn f316_truncate(mut _0: *mut u8, mut _1: usize) -> () {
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
    _3 = f405_drops_nothing();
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
                _12 = f306_slot(_5, _6);
                _14 = _12;
                _13 = f406_drop(_14);
                _6 = rt::Int::add(_6, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `alloc::vec::buffer::deallocate_in<slab::cases::Held, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f317_deallocate_in(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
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
    _5 = size_of::<T66_Held>();
    _3 = rt::Int::mul(_2, _5);
    _6 = _1;
    _7 = align_of::<T66_Held>();
    _8 = f383_deallocate(_0, _6, _3, _7);
    return ();
}

/// `alloc::vec::impl-Drop-for-Vec-T-A::drop<slab::arena::Group, alloc::alloc::Global, impl slab::arena::Group::impl-Drop, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<alloc::alloc::Global>>`
pub unsafe fn f318_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: T19_Header;
    let mut _3: *mut u8;
    let mut _4: ();
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: T11_Global;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: ();
    let mut _11: usize;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _14: T11_Global;
    let mut _15: *mut u8;
    let mut _19: ();
    _1 = _0;
    _3 = _1;
    _4 = f407_truncate(_3, 0usize);
    _2 = _1.cast::<T19_Header>().read();
    {
        let mut storage = core::mem::MaybeUninit::<T11_Global>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _6 = _1.wrapping_add(rt::pick(12, 24));
        _7 = _6.cast::<T11_Global>().read();
        _5.cast::<T11_Global>().write(_7);
        _8 = _5;
        _9 = _2.f0;
        _11 = _2.f1;
        _10 = f408_deallocate_in(_8, _9, _11);
        _12 = _1.wrapping_add(rt::pick(12, 24));
        _14 = _5.cast::<T11_Global>().read();
        _12.cast::<T11_Global>().write(_14);
        _13 = ();
    }
    _15 = _0.wrapping_add(rt::pick(12, 24));
    _19 = f268_drop(_15);
    return ();
}

/// `alloc::vec::impl-Vec-T-A-2::truncate<slab::cache::Track, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl slab::cache::Track::impl-Drop>`
pub unsafe fn f319_truncate(mut _0: *mut u8, mut _1: usize) -> () {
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
    _3 = f409_drops_nothing();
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
                _12 = f245_slot(_5, _6);
                _14 = _12;
                _13 = f90_drop(_14);
                _6 = rt::Int::add(_6, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `alloc::vec::buffer::deallocate_in<slab::cache::Track, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f320_deallocate_in(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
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
    _5 = size_of::<T40_Track>();
    _3 = rt::Int::mul(_2, _5);
    _6 = _1;
    _7 = align_of::<T40_Track>();
    _8 = f383_deallocate(_0, _6, _3, _7);
    return ();
}

/// `alloc::vec::impl-Vec-T-A-2::truncate<slab::store::Slab, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl slab::store::Slab::impl-Drop>`
pub unsafe fn f321_truncate(mut _0: *mut u8, mut _1: usize) -> () {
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
    _3 = f410_drops_nothing();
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
                _12 = f411_slot(_5, _6);
                _14 = _12;
                _13 = f412_drop(_14);
                _6 = rt::Int::add(_6, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `alloc::vec::buffer::deallocate_in<slab::store::Slab, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f322_deallocate_in(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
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
    _5 = size_of::<T48_Slab>();
    _3 = rt::Int::mul(_2, _5);
    _6 = _1;
    _7 = align_of::<T48_Slab>();
    _8 = f383_deallocate(_0, _6, _3, _7);
    return ();
}

/// `core::slice::ends::impl-RefSlice-a-T::last<u32>`
#[inline]
pub unsafe fn f323_last(mut _0: T39_RefSlice) -> T29_Option {
    let mut _1: T29_Option;
    let mut _2: usize;
    let mut _3: bool;
    let mut _4: T29_Option;
    let mut _5: *mut u8;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _9: usize;
    let mut _13: *mut u8;
    _2 = f413_len(_0);
    _3 = _2 == 0usize;
    if _3 {
        _4 = T29_Option::v0();
        return _4;
    }
    _6 = rt::Int::sub(_2, 1usize);
    _9 = _0.f1;
    _7 = _0.f0;
    _9 = rt::Int::sub(_9, _6);
    _9 = rt::Int::sub(_9, 1usize);
    _13 = _7.cast::<u32>().wrapping_add(_6).cast::<u8>();
    _5 = _13;
    _1 = T29_Option::v1(_5);
    return _1;
}

/// `core::option::impl-Option-T-5::copied<u32>`
#[inline]
pub unsafe fn f324_copied(mut _0: T29_Option) -> T14_Option {
    let mut _1: T14_Option;
    let mut _2: *mut u8;
    let mut _3: u32;
    let mut _7: u32;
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
#[inline]
pub unsafe fn f325_unwrap_or(mut _0: T14_Option, mut _1: u32) -> u32 {
    let mut _2: *mut u8;
    let mut _3: u32;
    let mut _4: u32;
    let mut _5: ();
    let mut _6: bool;
    let mut _7: *mut u8;
    let mut _10: u32;
    let mut _11: ();
    {
        let mut storage = core::mem::MaybeUninit::<T14_Option>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _6 = false;
        _2.cast::<T14_Option>().write(_0);
        _6 = true;
        _10 = <T14_Option as rt::Enum>::variant(_2, true);
        match _10 as u32 {
            1 => {
                _6 = false;
                _4 = _2.wrapping_add(4).cast::<u32>().read();
                _5 = f414_drop(_1);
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
            _11 = f415_drop(_7);
        }
        _6 = false;
        return _3;
    }
    rt::unreachable()
}

/// `alloc::vec::impl-Vec-T-A::push<slab::store::SliceRef, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f326_push(mut _0: *mut u8, mut _1: T25_SliceRef) -> () {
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
        _8 = size_of::<T25_SliceRef>();
        _7 = f222_doubled(_4, _8);
        _10 = _0.wrapping_add(rt::pick(12, 24));
        _11 = rt::non_null(_2.cast::<*mut u8>().read());
        _9 = f416_grow_to(_10, _11, _4, _7);
        _2.cast::<*mut u8>().write(_9);
        _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().write(_7);
    }
    _13 = rt::non_null(_2.cast::<*mut u8>().read());
    _12 = f417_slot(_13, _4);
    _12.cast::<T25_SliceRef>().write(_1);
    _14 = ();
    _15 = rt::Int::add(_4, 1usize);
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_15);
    return ();
}

/// `core::mem::size_of<slab::store::SliceRef>`
#[inline]
pub unsafe fn f327_size_of() -> usize {
    let mut _0: usize;
    _0 = size_of::<T25_SliceRef>();
    return _0;
}

/// `alloc::vec::impl-Vec-T::new<slab::cache::Tenants>`
#[inline]
pub unsafe fn f328_new() -> T71_Vec {
    let mut _0: T71_Vec;
    let mut _1: usize;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T72_Header;
    let mut _6: T11_Global;
    _1 = f418_dangling_address();
    _4 = core::ptr::without_provenance_mut::<u8>(0usize);
    _3 = _4.with_addr(_1);
    _2 = _3;
    _5 = T72_Header { f0: _2, f1: 0usize, f2: 0usize };
    _6 = T11_Global {  };
    _0 = T71_Vec { f0: _5, f1: _6 };
    return _0;
}

/// `slab::store::impl-StreamSlab::slabs`
pub unsafe fn f329_slabs(mut _0: *mut u8) -> usize {
    let mut _1: usize;
    let mut _2: *mut u8;
    _2 = _0;
    _1 = f126_len(_2);
    return _1;
}

/// `alloc::vec::impl-Vec-T-A::push<slab::cache::Tenants, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f330_push(mut _0: *mut u8, mut _1: T86_Tenants) -> () {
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
        _8 = size_of::<T86_Tenants>();
        _7 = f222_doubled(_4, _8);
        _10 = _0.wrapping_add(rt::pick(12, 24));
        _11 = rt::non_null(_2.cast::<*mut u8>().read());
        _9 = f419_grow_to(_10, _11, _4, _7);
        _2.cast::<*mut u8>().write(_9);
        _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().write(_7);
    }
    _13 = rt::non_null(_2.cast::<*mut u8>().read());
    _12 = f420_slot(_13, _4);
    _12.cast::<T86_Tenants>().write(_1);
    _14 = ();
    _15 = rt::Int::add(_4, 1usize);
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_15);
    return ();
}

/// `slab::arena::impl-Arena::at`
pub unsafe fn f331_at(mut _0: *mut u8, mut _1: u32) -> T32_Option {
    let mut _2: T32_Option;
    let mut _3: *mut u8;
    let mut _4: T29_Option;
    let mut _5: T79_RefSlice;
    let mut _6: *mut u8;
    let mut _7: usize;
    let mut _8: *mut u8;
    let mut _9: T32_Option;
    let mut _10: bool;
    let mut _11: T28_Meta;
    let mut _15: u32;
    _6 = _0;
    _5 = f212_deref(_6);
    _7 = _1 as usize;
    _4 = f213_get(_5, _7);
    _15 = rt::Enum::variant_of(&_4);
    match _15 as u32 {
        1 => {
            _8 = rt::field::<_, *mut u8>(&_4, 1, 0);
            _3 = _8;
        }
        0 => {
            _9 = T32_Option::v0();
            return _9;
        }
        _ => {
            rt::unreachable();
        }
    }
    _10 = _3.wrapping_add(8).cast::<bool>().read();
    if _10 {
        _11 = _3.wrapping_add(16).cast::<T28_Meta>().read();
        _2 = T32_Option::v1(_11);
    } else {
        _2 = T32_Option::v0();
    }
    return _2;
}

/// `slab::arena::impl-Arena::frames_at`
pub unsafe fn f332_frames_at(mut _0: *mut u8, mut _1: u32) -> T29_Option {
    let mut _2: T29_Option;
    let mut _3: *mut u8;
    let mut _4: T29_Option;
    let mut _5: T79_RefSlice;
    let mut _6: *mut u8;
    let mut _7: usize;
    let mut _8: *mut u8;
    let mut _9: T29_Option;
    let mut _10: bool;
    let mut _11: *mut u8;
    let mut _15: u32;
    _6 = _0;
    _5 = f212_deref(_6);
    _7 = _1 as usize;
    _4 = f213_get(_5, _7);
    _15 = rt::Enum::variant_of(&_4);
    match _15 as u32 {
        1 => {
            _8 = rt::field::<_, *mut u8>(&_4, 1, 0);
            _3 = _8;
        }
        0 => {
            _9 = T29_Option::v0();
            return _9;
        }
        _ => {
            rt::unreachable();
        }
    }
    _10 = _3.wrapping_add(8).cast::<bool>().read();
    if _10 {
        _11 = _3.wrapping_add(48);
        _2 = T29_Option::v1(_11);
    } else {
        _2 = T29_Option::v0();
    }
    return _2;
}

/// `core::slice::iter::impl-RefSlice-a-T::iter<slab::store::SliceRef>`
pub unsafe fn f333_iter(mut _0: T33_RefSlice) -> T87_Iter {
    let mut _1: T87_Iter;
    let mut _2: T33_RefSlice;
    let mut _3: *mut u8;
    let mut _5: usize;
    _5 = _0.f1;
    _3 = _0.f0;
    _2 = T33_RefSlice { f0: _3, f1: _5 };
    _1 = T87_Iter { f0: _2, f1: 0usize };
    return _1;
}

/// `core::slice::iter::impl-Iterator-for-Iter-a-T::next<slab::store::SliceRef>`
pub unsafe fn f334_next(mut _0: *mut u8) -> T29_Option {
    let mut _1: T29_Option;
    let mut _2: T33_RefSlice;
    let mut _3: usize;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: T29_Option;
    let mut _7: usize;
    let mut _8: *mut u8;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _12: usize;
    let mut _16: *mut u8;
    _2 = _0.cast::<T33_RefSlice>().read();
    _3 = _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _5 = _2.f1;
    _4 = _3 >= _5;
    if _4 {
        _6 = T29_Option::v0();
        return _6;
    }
    _7 = rt::Int::add(_3, 1usize);
    _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_7);
    _9 = _3;
    _12 = _2.f1;
    _10 = _2.f0;
    _12 = rt::Int::sub(_12, _9);
    _12 = rt::Int::sub(_12, 1usize);
    _16 = _10.cast::<T25_SliceRef>().wrapping_add(_9).cast::<u8>();
    _8 = _16;
    _1 = T29_Option::v1(_8);
    return _1;
}

/// `alloc::vec::impl-DerefSliceMut-for-Vec-T-A::deref_mut<slab::cache::Tenants, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f335_deref_mut(mut _0: *mut u8) -> T88_MutSlice {
    let mut _1: T88_MutSlice;
    let mut _2: T88_MutSlice;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T88_MutSlice;
    let mut _6: T88_MutSlice;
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
    _6 = f421_from_raw_parts_mut(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T88_MutSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T88_MutSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T88_MutSlice { f0: _10, f1: _12 };
    return _1;
}

/// `slab::store::impl-SliceRef::slab`
pub unsafe fn f336_slab(mut _0: *mut u8) -> u32 {
    let mut _1: u32;
    _1 = _0.cast::<u32>().read();
    return _1;
}

/// `core::slice::impl-MutSlice-a-T::get_mut<slab::cache::Tenants, usize, impl core::slice::index::impl-SliceIndex-a-mut-T-for-usize<slab::cache::Tenants>>`
#[inline]
pub unsafe fn f337_get_mut(mut _0: T88_MutSlice, mut _1: usize) -> T29_Option {
    let mut _2: T29_Option;
    let mut _3: usize;
    let mut _4: T88_MutSlice;
    let mut _5: *mut u8;
    let mut _7: usize;
    _3 = _1;
    _7 = _0.f1;
    _5 = _0.f0;
    _4 = T88_MutSlice { f0: _5, f1: _7 };
    _2 = f422_get(_3, _4);
    return _2;
}

/// `core::slice::iter::Iter::impl-Drop::drop<slab::store::SliceRef>`
#[inline]
pub unsafe fn f338_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `alloc::vec::impl-Vec-T-A-2::len<slab::cache::Tenants, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f339_len(mut _0: *mut u8) -> usize {
    let mut _1: usize;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    _3 = _0;
    _2 = _3;
    _1 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    return _1;
}

/// `alloc::vec::impl-DerefSlice-for-Vec-T-A::deref<slab::cache::Tenants, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f340_deref(mut _0: *mut u8) -> T90_RefSlice {
    let mut _1: T90_RefSlice;
    let mut _2: T90_RefSlice;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T90_RefSlice;
    let mut _6: T90_RefSlice;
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
    _6 = f423_from_raw_parts(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T90_RefSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T90_RefSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T90_RefSlice { f0: _10, f1: _12 };
    return _1;
}

/// `core::slice::impl-RefSlice-a-T::get<slab::cache::Tenants, usize, impl core::slice::index::impl-SliceIndex-a-T-for-usize<slab::cache::Tenants>>`
#[inline]
pub unsafe fn f341_get(mut _0: T90_RefSlice, mut _1: usize) -> T29_Option {
    let mut _2: T29_Option;
    let mut _3: usize;
    let mut _4: T90_RefSlice;
    let mut _5: *mut u8;
    let mut _7: usize;
    _3 = _1;
    _7 = _0.f1;
    _5 = _0.f0;
    _4 = T90_RefSlice { f0: _5, f1: _7 };
    _2 = f424_get(_3, _4);
    return _2;
}

/// `alloc::vec::impl-Vec-T-A-2::truncate<slab::cache::Tenants, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<slab::cache::Tenants>>`
pub unsafe fn f342_truncate(mut _0: *mut u8, mut _1: usize) -> () {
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
    _3 = f425_drops_nothing();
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
                _12 = f420_slot(_5, _6);
                _14 = _12;
                _13 = f426_drop(_14);
                _6 = rt::Int::add(_6, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `alloc::vec::buffer::deallocate_in<slab::cache::Tenants, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f343_deallocate_in(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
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
    _5 = size_of::<T86_Tenants>();
    _3 = rt::Int::mul(_2, _5);
    _6 = _1;
    _7 = align_of::<T86_Tenants>();
    _8 = f383_deallocate(_0, _6, _3, _7);
    return ();
}

/// `alloc::vec::buffer::dangling_address<slab::store::SliceRef>`
#[inline]
pub unsafe fn f344_dangling_address() -> usize {
    let mut _0: usize;
    let mut _1: usize;
    let mut _2: bool;
    _1 = align_of::<T25_SliceRef>();
    _2 = _1 < 16usize;
    if _2 {
        _0 = 16usize;
    } else {
        _0 = _1;
    }
    return _0;
}

/// `core::slice::from_raw_parts_mut<slab::arena::Group>`
#[inline]
pub unsafe fn f345_from_raw_parts_mut(mut _0: *mut u8, mut _1: usize) -> T78_MutSlice {
    let mut _2: T78_MutSlice;
    let mut _3: T78_MutSlice;
    let mut _4: usize;
    let mut _5: T78_MutSlice;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _9: usize;
    _4 = size_of::<[T73_Group; 0]>();
    _6 = _0;
    _5 = T78_MutSlice { f0: _6, f1: _1 };
    _9 = _5.f1;
    _7 = _5.f0;
    _3 = T78_MutSlice { f0: _7, f1: _9 };
    _9 = _3.f1;
    _7 = _3.f0;
    _2 = T78_MutSlice { f0: _7, f1: _9 };
    return _2;
}

/// `core::slice::index::impl-SliceIndex-a-mut-T-for-usize::get<slab::arena::Group>`
#[inline]
pub unsafe fn f346_get(mut _0: usize, mut _1: T78_MutSlice) -> T29_Option {
    let mut _2: T29_Option;
    let mut _3: bool;
    let mut _4: usize;
    let mut _5: T79_RefSlice;
    let mut _6: T29_Option;
    let mut _7: *mut u8;
    let mut _8: T78_MutSlice;
    let mut _9: *mut u8;
    let mut _11: usize;
    _11 = _1.f1;
    _9 = _1.f0;
    _5 = T79_RefSlice { f0: _9, f1: _11 };
    _4 = f427_len(_5);
    _3 = _0 >= _4;
    if _3 {
        _6 = T29_Option::v0();
        return _6;
    }
    _11 = _1.f1;
    _9 = _1.f0;
    _8 = T78_MutSlice { f0: _9, f1: _11 };
    _7 = f428_index_mut(_8, _0);
    _2 = T29_Option::v1(_7);
    return _2;
}

/// `slab::arena::Frames::impl-Drop::drop`
#[inline]
pub unsafe fn f347_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f230_drop(_1);
    _1 = _0.wrapping_add(rt::pick(12, 24));
    _5 = f125_drop(_1);
    return ();
}

/// `alloc::vec::buffer::grow_to<slab::arena::Group, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f348_grow_to(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> *mut u8 {
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: T11_Global;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _14: T11_Global;
    _5 = size_of::<T73_Group>();
    _6 = align_of::<T73_Group>();
    {
        let mut storage = core::mem::MaybeUninit::<T11_Global>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        _9 = _0;
        _10 = _9.cast::<T11_Global>().read();
        _7.cast::<T11_Global>().write(_10);
        _11 = _7;
        _12 = _1;
        _8 = f363_resize_or_abort(_11, _12, _2, _3, _5, _6);
        _14 = _7.cast::<T11_Global>().read();
        _0.cast::<T11_Global>().write(_14);
        _13 = ();
        _4 = _8;
    }
    return _4;
}

/// `alloc::vec::slot<slab::arena::Group>`
#[inline]
pub unsafe fn f349_slot(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T73_Group>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _2 = _3.with_addr(_4);
    return _2;
}

/// `core::slice::impl-RefSlice-a-T-3::len<slab::cache::Track>`
#[inline]
pub unsafe fn f350_len(mut _0: T30_RefSlice) -> usize {
    let mut _1: usize;
    _1 = _0.f1;
    return _1;
}

/// `core::slice::impl-MutSlice-a-T-3::index_mut<slab::cache::Track>`
#[inline]
pub unsafe fn f351_index_mut(mut _0: T31_MutSlice, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    _3 = _0.f0;
    _4 = f429_element(_3, _1);
    _2 = _4;
    return _2;
}

/// `core::mem::replace<alloc::vec::block::Slots<slab::arena::GroupId>>`
#[inline]
pub unsafe fn f352_replace(mut _0: *mut u8, mut _1: T35_Slots) -> T35_Slots {
    let mut _2: T35_Slots;
    let mut _3: *mut u8;
    let mut _4: T35_Slots;
    let mut _5: *mut u8;
    let mut _6: ();
    _3 = _0;
    _5 = _3;
    _4 = _5.cast::<T35_Slots>().read();
    _3.cast::<T35_Slots>().write(_1);
    _6 = ();
    _2 = _4;
    return _2;
}

/// `std::collections::vec_deque::capacity::grown<slab::arena::GroupId>`
#[inline(never)]
pub unsafe fn f353_grown(mut _0: T35_Slots, mut _1: usize, mut _2: usize, mut _3: usize) -> T35_Slots {
    let mut _4: *mut u8;
    let mut _5: T35_Slots;
    let mut _6: usize;
    let mut _7: T35_Slots;
    let mut _8: T89_Option;
    let mut _9: T84_generated_7f443bcd057b90f4;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: *mut u8;
    let mut _13: usize;
    let mut _14: T35_Slots;
    let mut _15: *mut u8;
    let mut _16: ();
    let mut _20: u32;
    {
        let mut storage = core::mem::MaybeUninit::<T35_Slots>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _4.cast::<T35_Slots>().write(_0);
        'b0: {
            'b1: {
                _8 = f430_checked_add(_2, _3);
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
            _9 = f431_out_of_memory();
            rt::unreachable();
        }
        _12 = _4;
        _11 = f209_capacity(_12);
        _13 = f432_size_of();
        _10 = f433_next_capacity(_11, _6, _13);
        _7 = f434_with_capacity(_10);
        _14 = _7;
        _15 = _4;
        _16 = f435_move_to(_14, _15, _1, _2);
        _5 = _4.cast::<T35_Slots>().read();
        return _5;
    }
    rt::unreachable()
}

/// `alloc::vec::block::impl-Slots-T-2::as_mut_slice<slab::arena::GroupId>`
#[inline]
pub unsafe fn f354_as_mut_slice(mut _0: *mut u8) -> T92_MutSlice {
    let mut _1: T92_MutSlice;
    let mut _2: T92_MutSlice;
    let mut _3: usize;
    let mut _4: T92_MutSlice;
    let mut _5: T92_MutSlice;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: usize;
    let mut _9: *mut u8;
    let mut _11: usize;
    _3 = size_of::<[T91_Slot; 0]>();
    _7 = rt::non_null(_0.cast::<*mut u8>().read());
    _6 = _7;
    _8 = _0.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
    _5 = f436_from_raw_parts_mut(_6, _8);
    _11 = _5.f1;
    _9 = _5.f0;
    _4 = T92_MutSlice { f0: _9, f1: _11 };
    _11 = _4.f1;
    _9 = _4.f0;
    _2 = T92_MutSlice { f0: _9, f1: _11 };
    _11 = _2.f1;
    _9 = _2.f0;
    _1 = T92_MutSlice { f0: _9, f1: _11 };
    return _1;
}

/// `core::slot::impl-Slot-T::put<slab::arena::GroupId>`
#[inline]
pub unsafe fn f355_put(mut _0: *mut u8, mut _1: T0_GroupId) -> () {
    let mut _2: *mut u8;
    let mut _3: ();
    _2 = _0;
    _2.cast::<T0_GroupId>().write(_1);
    _3 = ();
    return ();
}

/// `core::slice::from_raw_parts<slab::arena::Group>`
#[inline]
pub unsafe fn f356_from_raw_parts(mut _0: *mut u8, mut _1: usize) -> T79_RefSlice {
    let mut _2: T79_RefSlice;
    let mut _3: T79_RefSlice;
    let mut _4: T79_RefSlice;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _8: usize;
    _5 = _0;
    _4 = T79_RefSlice { f0: _5, f1: _1 };
    _8 = _4.f1;
    _6 = _4.f0;
    _3 = T79_RefSlice { f0: _6, f1: _8 };
    _8 = _3.f1;
    _6 = _3.f0;
    _2 = T79_RefSlice { f0: _6, f1: _8 };
    return _2;
}

/// `core::slice::index::impl-SliceIndex-a-T-for-usize::get<slab::arena::Group>`
#[inline]
pub unsafe fn f357_get(mut _0: usize, mut _1: T79_RefSlice) -> T29_Option {
    let mut _2: T29_Option;
    let mut _3: bool;
    let mut _4: usize;
    let mut _5: T29_Option;
    let mut _6: *mut u8;
    let mut _7: usize;
    let mut _8: *mut u8;
    let mut _10: usize;
    let mut _14: *mut u8;
    _4 = _1.f1;
    _3 = _0 >= _4;
    if _3 {
        _5 = T29_Option::v0();
        return _5;
    }
    _7 = _0;
    _10 = _1.f1;
    _8 = _1.f0;
    _10 = rt::Int::sub(_10, _7);
    _10 = rt::Int::sub(_10, 1usize);
    _14 = _8.cast::<T73_Group>().wrapping_add(_7).cast::<u8>();
    _6 = _14;
    _2 = T29_Option::v1(_6);
    return _2;
}

/// `std::collections::vec_deque::impl-VecDeque-T::front<slab::arena::GroupId>`
#[inline]
pub unsafe fn f358_front(mut _0: *mut u8) -> T29_Option {
    let mut _1: T29_Option;
    let mut _2: bool;
    let mut _3: usize;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: usize;
    _3 = _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
    _2 = _3 == 0usize;
    if _2 {
        _1 = T29_Option::v0();
    } else {
        _5 = _0;
        _6 = _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
        _4 = f437_at(_5, _6);
        _1 = T29_Option::v1(_4);
    }
    return _1;
}

/// `slab::policy::impl-Pool::target`
pub unsafe fn f359_target(mut _0: *mut u8) -> u64 {
    let mut _1: u64;
    let mut _2: u64;
    let mut _3: u64;
    _2 = _0.wrapping_add(16).cast::<u64>().read();
    _3 = _0.wrapping_add(32).cast::<u64>().read();
    _1 = f101_max(_2, _3);
    return _1;
}

/// `core::convert::fallible::impl-TryFrom-u128-for-u64::try_from`
#[inline]
pub unsafe fn f360_try_from(mut _0: u128) -> T93_Result {
    let mut _1: T93_Result;
    let mut _2: u64;
    let mut _3: bool;
    let mut _4: bool;
    let mut _5: u128;
    let mut _6: T37_TryFromIntError;
    _2 = _0 as u64;
    _5 = _2 as u128;
    _4 = _5 == _0;
    _3 = _4 & true;
    if _3 {
        _1 = T93_Result::v0(_2);
    } else {
        _6 = f438_overflow(_0);
        _1 = T93_Result::v1(_6);
    }
    return _1;
}

/// `core::result::impl-Result-T-E::unwrap_or<u64, core::num::TryFromIntError, impl core::ops::impl-Drop-for-T<u64>, impl core::ops::impl-Drop-for-T<core::num::TryFromIntError>>`
#[inline]
pub unsafe fn f361_unwrap_or(mut _0: T93_Result, mut _1: u64) -> u64 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: u64;
    let mut _5: u64;
    let mut _6: bool;
    let mut _7: bool;
    let mut _8: *mut u8;
    let mut _11: u32;
    let mut _12: ();
    {
        let mut storage = core::mem::MaybeUninit::<T93_Result>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<u64>::uninit();
            _3 = (&raw mut storage).cast::<u8>();
            _6 = false;
            _7 = false;
            _2.cast::<T93_Result>().write(_0);
            _7 = true;
            _3.cast::<u64>().write(_1);
            _6 = true;
            _11 = <T93_Result as rt::Enum>::variant(_2, true);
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
                _12 = f439_drop(_8);
            }
            _6 = false;
            if _7 {
                _8 = _2;
                _12 = f440_drop(_8);
            }
            _7 = false;
            return _4;
        }
    }
    rt::unreachable()
}

/// `alloc::vec::buffer::least_capacity`
#[inline]
pub unsafe fn f362_least_capacity(mut _0: usize) -> usize {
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

/// `alloc::vec::buffer::resize_or_abort<alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline(never)]
pub unsafe fn f363_resize_or_abort(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize, mut _4: usize, mut _5: usize) -> *mut u8 {
    let mut _6: *mut u8;
    let mut _7: T97_Result;
    let mut _8: *mut u8;
    let mut _9: T84_generated_7f443bcd057b90f4;
    let mut _13: u32;
    _7 = f441_resize(_0, _1, _2, _3, _4, _5);
    _13 = rt::Enum::variant_of(&_7);
    match _13 as u32 {
        0 => {
            _8 = rt::field::<_, *mut u8>(&_7, 0, rt::pick(4, 8));
            _6 = _8;
        }
        1 => {
            _9 = f431_out_of_memory();
            rt::unreachable();
        }
        _ => {
            rt::unreachable();
        }
    }
    return _6;
}

/// `alloc::vec::buffer::dangling_address<slab::arena::GroupId>`
#[inline]
pub unsafe fn f364_dangling_address() -> usize {
    let mut _0: usize;
    let mut _1: usize;
    let mut _2: bool;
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
#[inline]
pub unsafe fn f365_take(mut _0: *mut u8) -> T0_GroupId {
    let mut _1: T0_GroupId;
    let mut _2: *mut u8;
    _2 = _0;
    _1 = _2.cast::<T0_GroupId>().read();
    return _1;
}

/// `core::mem::replace<alloc::vec::Vec<slab::store::SliceRef, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>>`
#[inline]
pub unsafe fn f366_replace(mut _0: *mut u8, mut _1: T75_Vec) -> T75_Vec {
    let mut _2: T75_Vec;
    let mut _3: *mut u8;
    let mut _4: T75_Vec;
    let mut _5: *mut u8;
    let mut _6: ();
    _3 = _0;
    _5 = _3;
    _4 = _5.cast::<T75_Vec>().read();
    _3.cast::<T75_Vec>().write(_1);
    _6 = ();
    _2 = _4;
    return _2;
}

/// `alloc::vec::impl-Vec-T-A::remove_last<slab::store::SliceRef, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f367_remove_last(mut _0: *mut u8) -> T25_SliceRef {
    let mut _1: T25_SliceRef;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: usize;
    _3 = _0;
    _2 = _3;
    _4 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _5 = rt::Int::sub(_4, 1usize);
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_5);
    _8 = rt::non_null(_2.cast::<*mut u8>().read());
    _9 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _7 = f417_slot(_8, _9);
    _6 = _7;
    _1 = _6.cast::<T25_SliceRef>().read();
    return _1;
}

/// `alloc::vec::impl-Vec-T-A-2::truncate<slab::store::SliceRef, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl slab::store::SliceRef::impl-Drop>`
pub unsafe fn f368_truncate(mut _0: *mut u8, mut _1: usize) -> () {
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
    _3 = f442_drops_nothing();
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
                _12 = f417_slot(_5, _6);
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
pub unsafe fn f369_deallocate_in(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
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
    _5 = size_of::<T25_SliceRef>();
    _3 = rt::Int::mul(_2, _5);
    _6 = _1;
    _7 = align_of::<T25_SliceRef>();
    _8 = f383_deallocate(_0, _6, _3, _7);
    return ();
}

/// `std::collections::vec_deque::editing::drop_range<slab::arena::GroupId, impl core::ops::impl-Drop-for-T<slab::arena::GroupId>>`
pub unsafe fn f370_drop_range(mut _0: T92_MutSlice, mut _1: usize, mut _2: usize, mut _3: usize) -> () {
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: bool;
    let mut _7: bool;
    let mut _8: T99_RefSlice;
    let mut _9: bool;
    let mut _10: usize;
    let mut _11: *mut u8;
    let mut _12: ();
    let mut _13: *mut u8;
    let mut _15: usize;
    let mut _19: *mut u8;
    _7 = f443_needs_drop();
    _6 = !_7;
    if _6 {
        return ();
    }
    _15 = _0.f1;
    _13 = _0.f0;
    _8 = T99_RefSlice { f0: _13, f1: _15 };
    _4 = f444_len(_8);
    _5 = _2;
    'b0: {
        'l1: loop {
            _9 = _5 < _3;
            if _9 {
                _10 = f210_position(_4, _1, _5);
                _15 = _0.f1;
                _13 = _0.f0;
                _15 = rt::Int::sub(_15, _10);
                _15 = rt::Int::sub(_15, 1usize);
                _19 = _13.cast::<T91_Slot>().wrapping_add(_10).cast::<u8>();
                _11 = _19;
                _12 = f445_clear(_11);
                _5 = rt::Int::add(_5, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `alloc::vec::block::deallocate_if_any<slab::arena::GroupId>`
#[inline]
pub unsafe fn f371_deallocate_if_any(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: bool;
    let mut _3: ();
    _2 = _1 == 0usize;
    if _2 {
        return ();
    }
    _3 = f446_deallocate(_0, _1);
    return ();
}

/// `alloc::vec::buffer::dangling_address<slab::arena::Group>`
#[inline]
pub unsafe fn f372_dangling_address() -> usize {
    let mut _0: usize;
    let mut _1: usize;
    let mut _2: bool;
    _1 = align_of::<T73_Group>();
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
#[inline]
pub unsafe fn f373_over(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64;
    _2 = rt::Int::div(_0, _1);
    return _2;
}

/// `core::mem::drop<u64, impl core::ops::impl-Drop-for-T<u64>>`
#[inline]
pub unsafe fn f374_drop(mut _0: u64) -> () {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _6: ();
    {
        let mut storage = core::mem::MaybeUninit::<u64>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<u64>().write(_0);
        _2 = _1;
        _6 = f439_drop(_2);
        return ();
    }
    rt::unreachable()
}

/// `core::option::Option::impl-Drop::drop<u64, impl core::ops::impl-Drop-for-T<u64>>`
#[inline]
pub unsafe fn f375_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _4: u32;
    let mut _5: ();
    _4 = <T41_Option as rt::Enum>::variant(_0, true);
    match _4 as u32 {
        0 => {
            return ();
        }
        1 => {
            _1 = _0.wrapping_add(8);
            _5 = f439_drop(_1);
            return ();
        }
        _ => {
            rt::unreachable();
        }
    }
    rt::unreachable()
}

/// `std::collections::vec_deque::ring::previous`
#[inline]
pub unsafe fn f376_previous(mut _0: usize, mut _1: usize) -> usize {
    let mut _2: usize;
    let mut _3: bool;
    _3 = _1 == 0usize;
    if _3 {
        _2 = rt::Int::sub(_0, 1usize);
    } else {
        _2 = rt::Int::sub(_1, 1usize);
    }
    return _2;
}

/// `slab::store::impl-StreamSlab::vacant`
pub unsafe fn f377_vacant(mut _0: *mut u8) -> T14_Option {
    let mut _1: T14_Option;
    let mut _2: usize;
    let mut _3: bool;
    let mut _4: u32;
    let mut _5: u32;
    let mut _6: T14_Option;
    let mut _7: T14_Option;
    let mut _8: *mut u8;
    let mut _9: u32;
    let mut _10: T14_Option;
    let mut _11: u32;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _14: u32;
    let mut _15: *mut u8;
    let mut _16: ();
    let mut _17: T14_Option;
    let mut _18: *mut u8;
    let mut _19: u32;
    let mut _20: T14_Option;
    let mut _21: *mut u8;
    let mut _22: bool;
    let mut _23: usize;
    let mut _24: T14_Option;
    let mut _26: *mut u8;
    let mut _27: T48_Slab;
    let mut _28: ();
    let mut _29: u32;
    let mut _30: u32;
    let mut _34: u32;
    _4 = _0.wrapping_add(rt::pick(60, 96)).cast::<u32>().read();
    _5 = _0.wrapping_add(rt::pick(56, 92)).cast::<u32>().read();
    _3 = _4 >= _5;
    if _3 {
        _6 = T14_Option::v0();
        return _6;
    }
    'b0: {
        'b1: {
            _8 = _0;
            _7 = f447_reuse(_8);
            _34 = rt::Enum::variant_of(&_7);
            match _34 as u32 {
                1 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _9 = rt::field::<_, u32>(&_7, 1, 4);
            _10 = T14_Option::v1(_9);
            return _10;
        }
    }
    'b2: {
        'b3: {
            _34 = <T14_Option as rt::Enum>::variant(_0.wrapping_add(rt::pick(24, 48)), true);
            match _34 as u32 {
                1 => {
                }
                _ => {
                    break 'b3;
                }
            }
            _11 = _0.wrapping_add(rt::pick(28, 52)).cast::<u32>().read();
            _12 = _0.wrapping_add(rt::pick(12, 24));
            _13 = f64_push(_12, _11);
            break 'b2;
        }
    }
    'b4: {
        'b5: {
            _34 = <T14_Option as rt::Enum>::variant(_0.wrapping_add(rt::pick(32, 56)), true);
            match _34 as u32 {
                1 => {
                }
                _ => {
                    break 'b5;
                }
            }
            _14 = _0.wrapping_add(rt::pick(36, 60)).cast::<u32>().read();
            _15 = _0.wrapping_add(rt::pick(12, 24));
            _16 = f64_push(_15, _14);
            break 'b4;
        }
    }
    'b6: {
        'b7: {
            _18 = _0;
            _17 = f447_reuse(_18);
            _34 = rt::Enum::variant_of(&_17);
            match _34 as u32 {
                1 => {
                }
                _ => {
                    break 'b7;
                }
            }
            _19 = rt::field::<_, u32>(&_17, 1, 4);
            _20 = T14_Option::v1(_19);
            return _20;
        }
    }
    _21 = _0;
    _2 = f126_len(_21);
    _23 = 4294967295u32 as usize;
    _22 = _2 >= _23;
    if _22 {
        _24 = T14_Option::v0();
        return _24;
    }
    _29 = _0.wrapping_add(rt::pick(52, 88)).cast::<u32>().read();
    _27 = f448_new(_29);
    _26 = _0;
    _28 = f449_push(_26, _27);
    _30 = rt::exact!(_2, usize, u32);
    _1 = T14_Option::v1(_30);
    return _1;
}

/// `core::slice::impl-RefSlice-a-T-3::len<slab::store::Slab>`
#[inline]
pub unsafe fn f378_len(mut _0: T44_RefSlice) -> usize {
    let mut _1: usize;
    _1 = _0.f1;
    return _1;
}

/// `core::slice::impl-MutSlice-a-T-3::index_mut<slab::store::Slab>`
#[inline]
pub unsafe fn f379_index_mut(mut _0: T46_MutSlice, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    _3 = _0.f0;
    _4 = f450_element(_3, _1);
    _2 = _4;
    return _2;
}

/// `core::slice::from_raw_parts<u8>`
#[inline]
pub unsafe fn f380_from_raw_parts(mut _0: *mut u8, mut _1: usize) -> T1_RefSlice {
    let mut _2: T1_RefSlice;
    let mut _3: T1_RefSlice;
    let mut _4: T1_RefSlice;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _8: usize;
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
#[inline]
pub unsafe fn f381_from_raw_parts_mut(mut _0: *mut u8, mut _1: usize) -> T27_MutSlice {
    let mut _2: T27_MutSlice;
    let mut _3: T27_MutSlice;
    let mut _4: usize;
    let mut _5: T27_MutSlice;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _9: usize;
    _4 = size_of::<[u8; 0]>();
    _6 = _0;
    _5 = T27_MutSlice { f0: _6, f1: _1 };
    _9 = _5.f1;
    _7 = _5.f0;
    _3 = T27_MutSlice { f0: _7, f1: _9 };
    _9 = _3.f1;
    _7 = _3.f0;
    _2 = T27_MutSlice { f0: _7, f1: _9 };
    return _2;
}

/// `core::ops::impl-Drop-for-T::drops_nothing<u32>`
#[inline]
pub unsafe fn f382_drops_nothing() -> bool {
    let mut _0: bool;
    _0 = true;
    return _0;
}

/// `alloc::alloc::impl-Allocator-for-Global::deallocate`
#[inline]
pub unsafe fn f383_deallocate(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> () {
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: ();
    _5 = S3_LEDGER.get();
    _4 = _5;
    _6 = f451_give_back(_1, _2, _3);
    return ();
}

/// `core::ops::impl-Drop-for-T::drops_nothing<u8>`
#[inline]
pub unsafe fn f384_drops_nothing() -> bool {
    let mut _0: bool;
    _0 = true;
    return _0;
}

/// `alloc::vec::slot<u8>`
#[inline]
pub unsafe fn f385_slot(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<u8>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _2 = _3.with_addr(_4);
    return _2;
}

/// `core::ops::impl-Drop-for-T::drop<u8>`
#[inline]
pub unsafe fn f386_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `core::slice::element<slab::cases::Written>`
#[inline]
pub unsafe fn f387_element(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: *mut u8;
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T57_Written>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _8 = _3.with_addr(_4);
    _2 = _8;
    return _2;
}

/// `core::slice::views::empty_mut<core::slot::Slot<u8>>`
#[inline]
pub unsafe fn f388_empty_mut() -> T94_MutSlice {
    let mut _0: T94_MutSlice;
    let mut _1: T94_MutSlice;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: T94_MutSlice;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _9: usize;
    _3 = core::ptr::without_provenance_mut::<u8>(0usize);
    _4 = align_of::<[T100_Slot; 0]>();
    _2 = _3.with_addr(_4);
    _6 = _2;
    _5 = T94_MutSlice { f0: _6, f1: 0usize };
    _9 = _5.f1;
    _7 = _5.f0;
    _1 = T94_MutSlice { f0: _7, f1: _9 };
    _9 = _1.f1;
    _7 = _1.f0;
    _0 = T94_MutSlice { f0: _7, f1: _9 };
    return _0;
}

/// `core::slice::views::empty<u8>`
#[inline]
pub unsafe fn f389_empty() -> T1_RefSlice {
    let mut _0: T1_RefSlice;
    let mut _1: T1_RefSlice;
    let mut _2: T27_MutSlice;
    let mut _3: *mut u8;
    let mut _5: usize;
    _2 = f452_empty_mut();
    _5 = _2.f1;
    _3 = _2.f0;
    _1 = T1_RefSlice { f0: _3, f1: _5 };
    _5 = _1.f1;
    _3 = _1.f0;
    _0 = T1_RefSlice { f0: _3, f1: _5 };
    return _0;
}

/// `core::clone::impl-Clone-for-T::clone_in_bulk<u8>`
#[inline]
pub unsafe fn f390_clone_in_bulk(mut _0: T94_MutSlice, mut _1: T1_RefSlice) -> bool {
    let mut _2: bool;
    let mut _4: T94_MutSlice;
    let mut _5: T1_RefSlice;
    let mut _6: *mut u8;
    let mut _8: usize;
    _8 = _1.f1;
    _6 = _1.f0;
    _5 = T1_RefSlice { f0: _6, f1: _8 };
    _8 = _0.f1;
    _6 = _0.f0;
    _4 = T94_MutSlice { f0: _6, f1: _8 };
    _2 = f453_copy_in_bulk(_4, _5);
    return _2;
}

/// `alloc::vec::gap::apply<alloc::vec::Vec<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>, alloc::vec::editing::impl-Vec-T-A::extend_from_slice::closure-1<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::clone::impl-Clone-for-T<u8>, core::slice::RefSlice<u8>>, impl alloc::vec::editing::impl-Vec-T-A::extend_from_slice::closure-1::FnOnce<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::clone::impl-Clone-for-T<u8>>>`
#[inline]
pub unsafe fn f391_apply(mut _0: T82_closure_1, mut _1: T49_Vec) -> T49_Vec {
    let mut _2: T49_Vec;
    let mut _3: T82_closure_1;
    let mut _4: T101_generated_f8fa5e1c5000811a;
    _3 = _0;
    _4 = T101_generated_f8fa5e1c5000811a { f0: _1 };
    _2 = f454_call_once(_3, _4);
    return _2;
}

/// `alloc::vec::impl-Vec-T-A::clone_into_spare<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::clone::impl-Clone-for-T<u8>>`
pub unsafe fn f392_clone_into_spare(mut _0: *mut u8, mut _1: T1_RefSlice, mut _2: usize) -> () {
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: *mut u8;
    let mut _7: usize;
    let mut _8: *mut u8;
    let mut _9: ();
    let mut _10: bool;
    let mut _11: u8;
    let mut _12: T1_RefSlice;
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
    _9 = f455_make_room(_3, _8, _2);
    _5 = _3.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _6 = rt::non_null(_3.cast::<*mut u8>().read());
    _7 = 0usize;
    'b0: {
        'l1: loop {
            _10 = _7 != _2;
            if _10 {
                _20 = _1.f1;
                _18 = _1.f0;
                _12 = T1_RefSlice { f0: _18, f1: _20 };
                _11 = f456_clone_at(_12, _7);
                _14 = _6;
                _15 = rt::Int::add(_5, _7);
                _13 = f385_slot(_14, _15);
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
#[inline]
pub unsafe fn f393_aborting_caller(mut _0: T58_Location) -> T58_Location {
    let mut _1: T58_Location;
    _1 = _0;
    return _1;
}

/// `core::panicking::impl-Location::text`
pub unsafe fn f394_text(mut _0: *mut u8) -> T95_LocationText {
    let mut _1: T95_LocationText;
    let mut _2: *mut u8;
    let mut _3: usize;
    let mut _4: T102_generated_5515cc7a453fbe40;
    let mut _5: [u8; 277];
    let mut _6: [u8; 277];
    let mut _7: *mut u8;
    let mut _8: u64;
    let mut _9: *mut u8;
    let mut _10: T1_RefSlice;
    let mut _11: T1_RefSlice;
    let mut _12: [u8; 256];
    let mut _13: *mut u8;
    let mut _14: *mut u8;
    let mut _15: T47_generated_5515cc7a453fbe40;
    let mut _16: T1_RefSlice;
    let mut _17: T47_generated_5515cc7a453fbe40;
    let mut _18: usize;
    let mut _19: usize;
    let mut _20: u8;
    let mut _21: usize;
    let mut _22: T27_MutSlice;
    let mut _23: *mut u8;
    let mut _24: *mut u8;
    let mut _25: usize;
    let mut _26: T1_RefSlice;
    let mut _27: usize;
    let mut _28: T27_MutSlice;
    let mut _29: *mut u8;
    let mut _30: *mut u8;
    let mut _31: usize;
    let mut _32: u64;
    let mut _33: u64;
    let mut _34: usize;
    let mut _35: T27_MutSlice;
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
        _4 = T102_generated_5515cc7a453fbe40 { f0: _5, f1: 0usize };
        _6 = _4.f0;
        _2.cast::<[u8; 277]>().write(_6);
        _3 = _4.f1;
        'b0: {
            'b1: {
                _45 = <T58_Location as rt::Enum>::variant(_0, true);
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
                    _12 = f457_bytes_of(_7);
                    _9.cast::<[u8; 256]>().write(_12);
                    _14 = _9;
                    _13 = _14;
                    _44 = 256usize;
                    _10 = T1_RefSlice { f0: _13, f1: _44 };
                    _17 = f117_split_at(_10, 1usize);
                    _16 = _17.f1;
                    _19 = 0usize;
                    _48 = _9.wrapping_add(_19);
                    _20 = _48.read();
                    _18 = _20 as usize;
                    _15 = f117_split_at(_16, _18);
                    _11 = _15.f0;
                    _24 = _2;
                    _23 = _24;
                    _44 = 277usize;
                    _22 = T27_MutSlice { f0: _23, f1: _44 };
                    _25 = _3;
                    _44 = _11.f1;
                    _42 = _11.f0;
                    _26 = T1_RefSlice { f0: _42, f1: _44 };
                    _21 = f458_append(_22, _25, _26);
                    _3 = _21;
                    _30 = _2;
                    _29 = _30;
                    _44 = 277usize;
                    _28 = T27_MutSlice { f0: _29, f1: _44 };
                    _31 = _3;
                    _33 = rt::Int::shr(_8, 32i32 as u64);
                    _32 = rt::Int::add(_33, 1u64);
                    _27 = f459_append_number(_28, _31, _32);
                    _3 = _27;
                    _37 = _2;
                    _36 = _37;
                    _44 = 277usize;
                    _35 = T27_MutSlice { f0: _36, f1: _44 };
                    _38 = _3;
                    _40 = _8 & 4294967295u64;
                    _39 = rt::Int::add(_40, 1u64);
                    _34 = f459_append_number(_35, _38, _39);
                    _3 = _34;
                }
                break 'b0;
            }
        }
        _41 = _2.cast::<[u8; 277]>().read();
        _1 = T95_LocationText { f0: _41, f1: _3 };
    }
    return _1;
}

/// `core::panicking::impl-LocationText::as_bytes`
pub unsafe fn f395_as_bytes(mut _0: *mut u8) -> T1_RefSlice {
    let mut _1: T1_RefSlice;
    let mut _2: T1_RefSlice;
    let mut _3: T1_RefSlice;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: T1_RefSlice;
    let mut _7: bool;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: T1_RefSlice;
    let mut _11: *mut u8;
    let mut _12: T1_RefSlice;
    let mut _13: usize;
    let mut _14: T47_generated_5515cc7a453fbe40;
    let mut _15: T1_RefSlice;
    let mut _16: *mut u8;
    let mut _18: usize;
    _5 = _0.wrapping_add(rt::pick(4, 8));
    _4 = _5;
    _18 = 277usize;
    _3 = T1_RefSlice { f0: _4, f1: _18 };
    _8 = _0.cast::<usize>().read();
    _9 = f94_len(_3);
    _7 = _8 <= _9;
    if _7 {
        {
            let mut storage = core::mem::MaybeUninit::<T47_generated_5515cc7a453fbe40>::uninit();
            _11 = (&raw mut storage).cast::<u8>();
            _12 = _3;
            _13 = _0.cast::<usize>().read();
            _14 = f117_split_at(_12, _13);
            _11.cast::<T47_generated_5515cc7a453fbe40>().write(_14);
            _18 = _11.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
            _16 = rt::non_null(_11.cast::<*mut u8>().read());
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
#[inline(never)]
pub unsafe fn f396_abort_at(mut _0: T83_RefStr, mut _1: T1_RefSlice) -> T84_generated_7f443bcd057b90f4 {
    let mut _2: T84_generated_7f443bcd057b90f4;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: T1_RefSlice;
    let mut _6: [u8; 1024];
    let mut _7: T27_MutSlice;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: T1_RefSlice;
    let mut _11: T1_RefSlice;
    let mut _12: T83_RefStr;
    let mut _13: *mut u8;
    let mut _14: T1_RefSlice;
    let mut _15: bool;
    let mut _16: usize;
    let mut _17: usize;
    let mut _18: T27_MutSlice;
    let mut _19: *mut u8;
    let mut _20: *mut u8;
    let mut _21: usize;
    let mut _22: T1_RefSlice;
    let mut _23: T1_RefSlice;
    let mut _24: T83_RefStr;
    let mut _25: *mut u8;
    let mut _26: T1_RefSlice;
    let mut _27: usize;
    let mut _28: T27_MutSlice;
    let mut _29: *mut u8;
    let mut _30: *mut u8;
    let mut _31: usize;
    let mut _32: T1_RefSlice;
    let mut _33: T1_RefSlice;
    let mut _34: T83_RefStr;
    let mut _35: *mut u8;
    let mut _36: T1_RefSlice;
    let mut _37: usize;
    let mut _38: T27_MutSlice;
    let mut _39: *mut u8;
    let mut _40: *mut u8;
    let mut _41: usize;
    let mut _42: T1_RefSlice;
    let mut _43: usize;
    let mut _44: T27_MutSlice;
    let mut _45: *mut u8;
    let mut _46: *mut u8;
    let mut _47: usize;
    let mut _48: T1_RefSlice;
    let mut _49: T1_RefSlice;
    let mut _50: T83_RefStr;
    let mut _51: *mut u8;
    let mut _52: T1_RefSlice;
    let mut _53: usize;
    let mut _54: T27_MutSlice;
    let mut _55: *mut u8;
    let mut _56: *mut u8;
    let mut _57: usize;
    let mut _58: T1_RefSlice;
    let mut _59: T1_RefSlice;
    let mut _60: usize;
    let mut _61: T27_MutSlice;
    let mut _62: *mut u8;
    let mut _63: *mut u8;
    let mut _64: usize;
    let mut _65: T1_RefSlice;
    let mut _66: T1_RefSlice;
    let mut _67: T83_RefStr;
    let mut _68: *mut u8;
    let mut _69: T1_RefSlice;
    let mut _70: *mut u8;
    let mut _71: *mut u8;
    let mut _72: bool;
    let mut _73: bool;
    let mut _74: usize;
    let mut _75: usize;
    let mut _76: T1_RefSlice;
    let mut _77: *mut u8;
    let mut _78: T84_generated_7f443bcd057b90f4;
    let mut _79: T47_generated_5515cc7a453fbe40;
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
        _7 = T27_MutSlice { f0: _8, f1: _82 };
        _13 = S4_string_0.get();
        _82 = 8usize;
        _14 = T1_RefSlice { f0: _13, f1: _82 };
        _12 = T83_RefStr { f0: _14 };
        _11 = f460_as_bytes(_12);
        _82 = _11.f1;
        _80 = _11.f0;
        _10 = T1_RefSlice { f0: _80, f1: _82 };
        _4 = f458_append(_7, 0usize, _10);
        _16 = f94_len(_1);
        _15 = _16 == 0usize;
        if _15 {
            _20 = _3;
            _19 = _20;
            _82 = 1024usize;
            _18 = T27_MutSlice { f0: _19, f1: _82 };
            _21 = _4;
            _25 = S5_string_1.get();
            _82 = 2usize;
            _26 = T1_RefSlice { f0: _25, f1: _82 };
            _24 = T83_RefStr { f0: _26 };
            _23 = f460_as_bytes(_24);
            _82 = _23.f1;
            _80 = _23.f0;
            _22 = T1_RefSlice { f0: _80, f1: _82 };
            _17 = f458_append(_18, _21, _22);
            _4 = _17;
        } else {
            _30 = _3;
            _29 = _30;
            _82 = 1024usize;
            _28 = T27_MutSlice { f0: _29, f1: _82 };
            _31 = _4;
            _35 = S6_string_2.get();
            _82 = 4usize;
            _36 = T1_RefSlice { f0: _35, f1: _82 };
            _34 = T83_RefStr { f0: _36 };
            _33 = f460_as_bytes(_34);
            _82 = _33.f1;
            _80 = _33.f0;
            _32 = T1_RefSlice { f0: _80, f1: _82 };
            _27 = f458_append(_28, _31, _32);
            _4 = _27;
            _40 = _3;
            _39 = _40;
            _82 = 1024usize;
            _38 = T27_MutSlice { f0: _39, f1: _82 };
            _41 = _4;
            _82 = _1.f1;
            _80 = _1.f0;
            _42 = T1_RefSlice { f0: _80, f1: _82 };
            _37 = f458_append(_38, _41, _42);
            _4 = _37;
            _46 = _3;
            _45 = _46;
            _82 = 1024usize;
            _44 = T27_MutSlice { f0: _45, f1: _82 };
            _47 = _4;
            _51 = S7_string_3.get();
            _82 = 2usize;
            _52 = T1_RefSlice { f0: _51, f1: _82 };
            _50 = T83_RefStr { f0: _52 };
            _49 = f460_as_bytes(_50);
            _82 = _49.f1;
            _80 = _49.f0;
            _48 = T1_RefSlice { f0: _80, f1: _82 };
            _43 = f458_append(_44, _47, _48);
            _4 = _43;
        }
        _56 = _3;
        _55 = _56;
        _82 = 1024usize;
        _54 = T27_MutSlice { f0: _55, f1: _82 };
        _57 = _4;
        _59 = f460_as_bytes(_0);
        _82 = _59.f1;
        _80 = _59.f0;
        _58 = T1_RefSlice { f0: _80, f1: _82 };
        _53 = f458_append(_54, _57, _58);
        _4 = _53;
        _63 = _3;
        _62 = _63;
        _82 = 1024usize;
        _61 = T27_MutSlice { f0: _62, f1: _82 };
        _64 = _4;
        _68 = S8_string_4.get();
        _82 = 1usize;
        _69 = T1_RefSlice { f0: _68, f1: _82 };
        _67 = T83_RefStr { f0: _69 };
        _66 = f460_as_bytes(_67);
        _82 = _66.f1;
        _80 = _66.f0;
        _65 = T1_RefSlice { f0: _80, f1: _82 };
        _60 = f458_append(_61, _64, _65);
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
                _75 = f94_len(_5);
                _73 = _74 <= _75;
                if _73 {
                } else {
                    break 'b1;
                }
                {
                    let mut storage = core::mem::MaybeUninit::<T47_generated_5515cc7a453fbe40>::uninit();
                    _77 = (&raw mut storage).cast::<u8>();
                    _79 = f117_split_at(_5, _4);
                    _77.cast::<T47_generated_5515cc7a453fbe40>().write(_79);
                    _82 = _77.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
                    _80 = rt::non_null(_77.cast::<*mut u8>().read());
                    _76 = T1_RefSlice { f0: _80, f1: _82 };
                    _78 = f461_report(_76);
                }
                rt::unreachable();
            }
        }
        _2 = f462_abort();
    }
    return _2;
}

/// `core::iter::step::integers::impl-Step-for-u32::is_before`
#[inline]
pub unsafe fn f397_is_before(mut _0: u32, mut _1: u32) -> bool {
    let mut _2: bool;
    _2 = _0 < _1;
    return _2;
}

/// `core::iter::step::integers::impl-Step-for-u32::successor`
#[inline]
pub unsafe fn f398_successor(mut _0: u32, mut _1: u32) -> T14_Option {
    let mut _2: T14_Option;
    let mut _3: bool;
    let mut _4: u32;
    _3 = _0 < _1;
    if _3 {
        _4 = rt::Int::add(_0, 1u32);
        _2 = T14_Option::v1(_4);
    } else {
        _2 = T14_Option::v0();
    }
    return _2;
}

/// `core::ops::impl-Drop-for-T::drops_nothing<slab::cache::TrackId>`
#[inline]
pub unsafe fn f399_drops_nothing() -> bool {
    let mut _0: bool;
    _0 = true;
    return _0;
}

/// `core::ops::impl-Drop-for-T::drop<slab::cache::TrackId>`
#[inline]
pub unsafe fn f400_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `core::ops::Drop::drops_nothing<slab::cases::Written, impl slab::cases::Written::impl-Drop>`
#[inline]
pub unsafe fn f401_drops_nothing() -> bool {
    let mut _0: bool;
    _0 = false;
    return _0;
}

/// `core::slice::element<slab::cases::Held>`
#[inline]
pub unsafe fn f402_element(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: *mut u8;
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T66_Held>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _8 = _3.with_addr(_4);
    _2 = _8;
    return _2;
}

/// `core::cmp::scalars::impl-PartialEq-for-u8::eq_in_bulk`
#[inline(always)]
pub unsafe fn f403_eq_in_bulk(mut _0: T1_RefSlice, mut _1: T1_RefSlice) -> T96_Result {
    let mut _2: T96_Result;
    let mut _3: bool;
    let mut _4: T1_RefSlice;
    let mut _5: T1_RefSlice;
    let mut _6: T96_Result;
    let mut _7: T1_RefSlice;
    let mut _8: T1_RefSlice;
    let mut _9: bool;
    let mut _10: T1_RefSlice;
    let mut _11: T1_RefSlice;
    let mut _12: *mut u8;
    let mut _14: usize;
    _14 = _0.f1;
    _12 = _0.f0;
    _4 = T1_RefSlice { f0: _12, f1: _14 };
    _14 = _1.f1;
    _12 = _1.f0;
    _5 = T1_RefSlice { f0: _12, f1: _14 };
    _3 = f463_are_long(_4, _5);
    if _3 {
        _14 = _0.f1;
        _12 = _0.f0;
        _7 = T1_RefSlice { f0: _12, f1: _14 };
        _14 = _1.f1;
        _12 = _1.f0;
        _8 = T1_RefSlice { f0: _12, f1: _14 };
        _6 = f464_eq_by_blocks(_7, _8);
        return _6;
    }
    _14 = _0.f1;
    _12 = _0.f0;
    _10 = T1_RefSlice { f0: _12, f1: _14 };
    _14 = _1.f1;
    _12 = _1.f0;
    _11 = T1_RefSlice { f0: _12, f1: _14 };
    _9 = f465_are_equal(_10, _11);
    _2 = T96_Result::v0(_9);
    return _2;
}

/// `core::cmp::scalars::impl-PartialEq-for-u8::eq`
#[inline]
pub unsafe fn f404_eq(mut _0: *mut u8, mut _1: *mut u8) -> bool {
    let mut _2: bool;
    let mut _3: u8;
    let mut _4: u8;
    _3 = _0.read();
    _4 = _1.read();
    _2 = _3 == _4;
    return _2;
}

/// `core::ops::Drop::drops_nothing<slab::cases::Held, impl slab::cases::Held::impl-Drop>`
#[inline]
pub unsafe fn f405_drops_nothing() -> bool {
    let mut _0: bool;
    _0 = false;
    return _0;
}

/// `slab::cases::Held::impl-Drop::drop`
#[inline]
pub unsafe fn f406_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0.wrapping_add(rt::pick(12, 16));
    _5 = f129_drop(_1);
    return ();
}

/// `alloc::vec::impl-Vec-T-A-2::truncate<slab::arena::Group, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl slab::arena::Group::impl-Drop>`
pub unsafe fn f407_truncate(mut _0: *mut u8, mut _1: usize) -> () {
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
    _3 = f466_drops_nothing();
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
                _12 = f349_slot(_5, _6);
                _14 = _12;
                _13 = f202_drop(_14);
                _6 = rt::Int::add(_6, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `alloc::vec::buffer::deallocate_in<slab::arena::Group, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f408_deallocate_in(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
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
    _5 = size_of::<T73_Group>();
    _3 = rt::Int::mul(_2, _5);
    _6 = _1;
    _7 = align_of::<T73_Group>();
    _8 = f383_deallocate(_0, _6, _3, _7);
    return ();
}

/// `core::ops::Drop::drops_nothing<slab::cache::Track, impl slab::cache::Track::impl-Drop>`
#[inline]
pub unsafe fn f409_drops_nothing() -> bool {
    let mut _0: bool;
    _0 = false;
    return _0;
}

/// `core::ops::Drop::drops_nothing<slab::store::Slab, impl slab::store::Slab::impl-Drop>`
#[inline]
pub unsafe fn f410_drops_nothing() -> bool {
    let mut _0: bool;
    _0 = false;
    return _0;
}

/// `alloc::vec::slot<slab::store::Slab>`
#[inline]
pub unsafe fn f411_slot(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T48_Slab>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _2 = _3.with_addr(_4);
    return _2;
}

/// `slab::store::Slab::impl-Drop::drop`
#[inline]
pub unsafe fn f412_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f129_drop(_1);
    return ();
}

/// `core::slice::impl-RefSlice-a-T-3::len<u32>`
#[inline]
pub unsafe fn f413_len(mut _0: T39_RefSlice) -> usize {
    let mut _1: usize;
    _1 = _0.f1;
    return _1;
}

/// `core::mem::drop<u32, impl core::ops::impl-Drop-for-T<u32>>`
#[inline]
pub unsafe fn f414_drop(mut _0: u32) -> () {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _6: ();
    {
        let mut storage = core::mem::MaybeUninit::<u32>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<u32>().write(_0);
        _2 = _1;
        _6 = f269_drop(_2);
        return ();
    }
    rt::unreachable()
}

/// `core::option::Option::impl-Drop::drop<u32, impl core::ops::impl-Drop-for-T<u32>>`
#[inline]
pub unsafe fn f415_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _4: u32;
    let mut _5: ();
    _4 = <T14_Option as rt::Enum>::variant(_0, true);
    match _4 as u32 {
        0 => {
            return ();
        }
        1 => {
            _1 = _0.wrapping_add(4);
            _5 = f269_drop(_1);
            return ();
        }
        _ => {
            rt::unreachable();
        }
    }
    rt::unreachable()
}

/// `alloc::vec::buffer::grow_to<slab::store::SliceRef, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f416_grow_to(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> *mut u8 {
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: T11_Global;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _14: T11_Global;
    _5 = size_of::<T25_SliceRef>();
    _6 = align_of::<T25_SliceRef>();
    {
        let mut storage = core::mem::MaybeUninit::<T11_Global>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        _9 = _0;
        _10 = _9.cast::<T11_Global>().read();
        _7.cast::<T11_Global>().write(_10);
        _11 = _7;
        _12 = _1;
        _8 = f363_resize_or_abort(_11, _12, _2, _3, _5, _6);
        _14 = _7.cast::<T11_Global>().read();
        _0.cast::<T11_Global>().write(_14);
        _13 = ();
        _4 = _8;
    }
    return _4;
}

/// `alloc::vec::slot<slab::store::SliceRef>`
#[inline]
pub unsafe fn f417_slot(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T25_SliceRef>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _2 = _3.with_addr(_4);
    return _2;
}

/// `alloc::vec::buffer::dangling_address<slab::cache::Tenants>`
#[inline]
pub unsafe fn f418_dangling_address() -> usize {
    let mut _0: usize;
    let mut _1: usize;
    let mut _2: bool;
    _1 = align_of::<T86_Tenants>();
    _2 = _1 < 16usize;
    if _2 {
        _0 = 16usize;
    } else {
        _0 = _1;
    }
    return _0;
}

/// `alloc::vec::buffer::grow_to<slab::cache::Tenants, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f419_grow_to(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> *mut u8 {
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: T11_Global;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _14: T11_Global;
    _5 = size_of::<T86_Tenants>();
    _6 = align_of::<T86_Tenants>();
    {
        let mut storage = core::mem::MaybeUninit::<T11_Global>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        _9 = _0;
        _10 = _9.cast::<T11_Global>().read();
        _7.cast::<T11_Global>().write(_10);
        _11 = _7;
        _12 = _1;
        _8 = f363_resize_or_abort(_11, _12, _2, _3, _5, _6);
        _14 = _7.cast::<T11_Global>().read();
        _0.cast::<T11_Global>().write(_14);
        _13 = ();
        _4 = _8;
    }
    return _4;
}

/// `alloc::vec::slot<slab::cache::Tenants>`
#[inline]
pub unsafe fn f420_slot(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T86_Tenants>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _2 = _3.with_addr(_4);
    return _2;
}

/// `core::slice::from_raw_parts_mut<slab::cache::Tenants>`
#[inline]
pub unsafe fn f421_from_raw_parts_mut(mut _0: *mut u8, mut _1: usize) -> T88_MutSlice {
    let mut _2: T88_MutSlice;
    let mut _3: T88_MutSlice;
    let mut _4: usize;
    let mut _5: T88_MutSlice;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _9: usize;
    _4 = size_of::<[T86_Tenants; 0]>();
    _6 = _0;
    _5 = T88_MutSlice { f0: _6, f1: _1 };
    _9 = _5.f1;
    _7 = _5.f0;
    _3 = T88_MutSlice { f0: _7, f1: _9 };
    _9 = _3.f1;
    _7 = _3.f0;
    _2 = T88_MutSlice { f0: _7, f1: _9 };
    return _2;
}

/// `core::slice::index::impl-SliceIndex-a-mut-T-for-usize::get<slab::cache::Tenants>`
#[inline]
pub unsafe fn f422_get(mut _0: usize, mut _1: T88_MutSlice) -> T29_Option {
    let mut _2: T29_Option;
    let mut _3: bool;
    let mut _4: usize;
    let mut _5: T90_RefSlice;
    let mut _6: T29_Option;
    let mut _7: *mut u8;
    let mut _8: T88_MutSlice;
    let mut _9: *mut u8;
    let mut _11: usize;
    _11 = _1.f1;
    _9 = _1.f0;
    _5 = T90_RefSlice { f0: _9, f1: _11 };
    _4 = f467_len(_5);
    _3 = _0 >= _4;
    if _3 {
        _6 = T29_Option::v0();
        return _6;
    }
    _11 = _1.f1;
    _9 = _1.f0;
    _8 = T88_MutSlice { f0: _9, f1: _11 };
    _7 = f468_index_mut(_8, _0);
    _2 = T29_Option::v1(_7);
    return _2;
}

/// `core::slice::from_raw_parts<slab::cache::Tenants>`
#[inline]
pub unsafe fn f423_from_raw_parts(mut _0: *mut u8, mut _1: usize) -> T90_RefSlice {
    let mut _2: T90_RefSlice;
    let mut _3: T90_RefSlice;
    let mut _4: T90_RefSlice;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _8: usize;
    _5 = _0;
    _4 = T90_RefSlice { f0: _5, f1: _1 };
    _8 = _4.f1;
    _6 = _4.f0;
    _3 = T90_RefSlice { f0: _6, f1: _8 };
    _8 = _3.f1;
    _6 = _3.f0;
    _2 = T90_RefSlice { f0: _6, f1: _8 };
    return _2;
}

/// `core::slice::index::impl-SliceIndex-a-T-for-usize::get<slab::cache::Tenants>`
#[inline]
pub unsafe fn f424_get(mut _0: usize, mut _1: T90_RefSlice) -> T29_Option {
    let mut _2: T29_Option;
    let mut _3: bool;
    let mut _4: usize;
    let mut _5: T29_Option;
    let mut _6: *mut u8;
    let mut _7: usize;
    let mut _8: *mut u8;
    let mut _10: usize;
    let mut _14: *mut u8;
    _4 = _1.f1;
    _3 = _0 >= _4;
    if _3 {
        _5 = T29_Option::v0();
        return _5;
    }
    _7 = _0;
    _10 = _1.f1;
    _8 = _1.f0;
    _10 = rt::Int::sub(_10, _7);
    _10 = rt::Int::sub(_10, 1usize);
    _14 = _8.cast::<T86_Tenants>().wrapping_add(_7).cast::<u8>();
    _6 = _14;
    _2 = T29_Option::v1(_6);
    return _2;
}

/// `core::ops::impl-Drop-for-T::drops_nothing<slab::cache::Tenants>`
#[inline]
pub unsafe fn f425_drops_nothing() -> bool {
    let mut _0: bool;
    _0 = true;
    return _0;
}

/// `core::ops::impl-Drop-for-T::drop<slab::cache::Tenants>`
#[inline]
pub unsafe fn f426_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `core::slice::impl-RefSlice-a-T-3::len<slab::arena::Group>`
#[inline]
pub unsafe fn f427_len(mut _0: T79_RefSlice) -> usize {
    let mut _1: usize;
    _1 = _0.f1;
    return _1;
}

/// `core::slice::impl-MutSlice-a-T-3::index_mut<slab::arena::Group>`
#[inline]
pub unsafe fn f428_index_mut(mut _0: T78_MutSlice, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    _3 = _0.f0;
    _4 = f469_element(_3, _1);
    _2 = _4;
    return _2;
}

/// `core::slice::element<slab::cache::Track>`
#[inline]
pub unsafe fn f429_element(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: *mut u8;
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T40_Track>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _8 = _3.with_addr(_4);
    _2 = _8;
    return _2;
}

/// `core::num::unsigned::arithmetic::impl-usize::checked_add`
#[inline]
pub unsafe fn f430_checked_add(mut _0: usize, mut _1: usize) -> T89_Option {
    let mut _2: T89_Option;
    let mut _3: bool;
    let mut _4: usize;
    let mut _5: usize;
    _4 = !_0;
    _3 = _1 > _4;
    if _3 {
        _2 = T89_Option::v0();
    } else {
        _5 = rt::Int::add(_0, _1);
        _2 = T89_Option::v1(_5);
    }
    return _2;
}

/// `alloc::alloc::out_of_memory`
#[inline(never)]
pub unsafe fn f431_out_of_memory() -> T84_generated_7f443bcd057b90f4 {
    let mut _0: T84_generated_7f443bcd057b90f4;
    rt::abort();
    return _0;
}

/// `core::mem::size_of<slab::arena::GroupId>`
#[inline]
pub unsafe fn f432_size_of() -> usize {
    let mut _0: usize;
    _0 = size_of::<T0_GroupId>();
    return _0;
}

/// `std::collections::vec_deque::capacity::next_capacity`
pub unsafe fn f433_next_capacity(mut _0: usize, mut _1: usize, mut _2: usize) -> usize {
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
    _8 = f470_saturating_add(_0, _0);
    _7 = f216_max(_1, _8);
    _3 = f216_max(_7, _4);
    return _3;
}

/// `alloc::vec::block::impl-Slots-T-2::with_capacity<slab::arena::GroupId>`
pub unsafe fn f434_with_capacity(mut _0: usize) -> T35_Slots {
    let mut _1: T35_Slots;
    let mut _2: *mut u8;
    let mut _3: usize;
    let mut _4: *mut u8;
    _2 = f471_allocate(_0);
    _3 = size_of::<T91_Slot>();
    _4 = _2;
    _1 = T35_Slots { f0: _4, f1: _0 };
    return _1;
}

/// `std::collections::vec_deque::capacity::move_to<slab::arena::GroupId>`
pub unsafe fn f435_move_to(mut _0: T35_Slots, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> () {
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: T92_MutSlice;
    let mut _7: *mut u8;
    let mut _9: T92_MutSlice;
    let mut _10: T92_MutSlice;
    let mut _11: *mut u8;
    let mut _12: T92_MutSlice;
    let mut _13: T35_Slots;
    let mut _14: *mut u8;
    let mut _16: usize;
    let mut _18: ();
    {
        let mut storage = core::mem::MaybeUninit::<T35_Slots>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _4.cast::<T35_Slots>().write(_0);
        _7 = _4;
        _6 = f354_as_mut_slice(_7);
        _11 = _1;
        _10 = f354_as_mut_slice(_11);
        _16 = _10.f1;
        _14 = _10.f0;
        _12 = T92_MutSlice { f0: _14, f1: _16 };
        _16 = _6.f1;
        _14 = _6.f0;
        _9 = T92_MutSlice { f0: _14, f1: _16 };
        _5 = f472_move_in(_9, 0usize, 0usize, _12, _2, _3);
        _13 = _4.cast::<T35_Slots>().read();
        _14 = _1;
        _18 = f232_drop(_14);
        _14.cast::<T35_Slots>().write(_13);
        return ();
    }
    rt::unreachable()
}

/// `core::slice::from_raw_parts_mut<core::slot::Slot<slab::arena::GroupId>>`
#[inline]
pub unsafe fn f436_from_raw_parts_mut(mut _0: *mut u8, mut _1: usize) -> T92_MutSlice {
    let mut _2: T92_MutSlice;
    let mut _3: T92_MutSlice;
    let mut _4: usize;
    let mut _5: T92_MutSlice;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _9: usize;
    _4 = size_of::<[T91_Slot; 0]>();
    _6 = _0;
    _5 = T92_MutSlice { f0: _6, f1: _1 };
    _9 = _5.f1;
    _7 = _5.f0;
    _3 = T92_MutSlice { f0: _7, f1: _9 };
    _9 = _3.f1;
    _7 = _3.f0;
    _2 = T92_MutSlice { f0: _7, f1: _9 };
    return _2;
}

/// `alloc::vec::block::impl-Slots-T::at<slab::arena::GroupId>`
#[inline]
pub unsafe fn f437_at(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: T99_RefSlice;
    let mut _5: usize;
    let mut _6: *mut u8;
    let mut _8: usize;
    let mut _12: *mut u8;
    _4 = f473_as_slice(_0);
    _5 = _1;
    _8 = _4.f1;
    _6 = _4.f0;
    _8 = rt::Int::sub(_8, _5);
    _8 = rt::Int::sub(_8, 1usize);
    _12 = _6.cast::<T91_Slot>().wrapping_add(_5).cast::<u8>();
    _3 = _12;
    _2 = f474_get(_3);
    return _2;
}

/// `core::num::overflow::impl-Overflow-for-u128::overflow`
#[inline]
pub unsafe fn f438_overflow(mut _0: u128) -> T37_TryFromIntError {
    let mut _1: T37_TryFromIntError;
    let mut _2: T38_IntErrorKind;
    _2 = T38_IntErrorKind::v2();
    _1 = T37_TryFromIntError { f0: _2 };
    return _1;
}

/// `core::ops::impl-Drop-for-T::drop<u64>`
#[inline]
pub unsafe fn f439_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `core::result::Result::impl-Drop::drop<u64, core::num::TryFromIntError, impl core::ops::impl-Drop-for-T<u64>, impl core::ops::impl-Drop-for-T<core::num::TryFromIntError>>`
#[inline]
pub unsafe fn f440_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _4: u32;
    let mut _5: ();
    _4 = <T93_Result as rt::Enum>::variant(_0, true);
    match _4 as u32 {
        0 => {
            _1 = _0.wrapping_add(8);
            _5 = f439_drop(_1);
            return ();
        }
        1 => {
            _1 = _0.wrapping_add(1);
            _5 = f237_drop(_1);
            return ();
        }
        _ => {
            rt::unreachable();
        }
    }
    rt::unreachable()
}

/// `alloc::vec::buffer::resize<alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline(never)]
pub unsafe fn f441_resize(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize, mut _4: usize, mut _5: usize) -> T97_Result {
    let mut _6: T97_Result;
    let mut _7: bool;
    let mut _8: bool;
    let mut _9: bool;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: bool;
    let mut _13: T97_Result;
    let mut _14: T98_AllocError;
    let mut _15: bool;
    let mut _16: bool;
    let mut _17: usize;
    let mut _18: T97_Result;
    let mut _19: T98_AllocError;
    let mut _20: bool;
    let mut _21: T97_Result;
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
            _14 = T98_AllocError {  };
            _13 = T97_Result::v1(_14);
            return _13;
        }
        _15 = _4 != 0usize;
        if _15 {
            _17 = rt::Int::div(_10, _4);
            _16 = _3 > _17;
            if _16 {
                _19 = T98_AllocError {  };
                _18 = T97_Result::v1(_19);
                return _18;
            }
        }
    }
    _20 = _2 == 0usize;
    if _20 {
        _22 = rt::Int::mul(_3, _4);
        _21 = f475_allocate(_0, _22, _5);
        return _21;
    }
    _23 = rt::Int::mul(_2, _4);
    _24 = rt::Int::mul(_3, _4);
    _6 = f476_reallocate(_0, _1, _23, _24, _5);
    return _6;
}

/// `core::ops::Drop::drops_nothing<slab::store::SliceRef, impl slab::store::SliceRef::impl-Drop>`
#[inline]
pub unsafe fn f442_drops_nothing() -> bool {
    let mut _0: bool;
    _0 = false;
    return _0;
}

/// `core::mem::needs_drop<slab::arena::GroupId, impl core::ops::impl-Drop-for-T<slab::arena::GroupId>>`
#[inline]
pub unsafe fn f443_needs_drop() -> bool {
    let mut _0: bool;
    let mut _1: bool;
    _1 = f477_drops_nothing();
    _0 = !_1;
    return _0;
}

/// `core::slice::impl-RefSlice-a-T-3::len<core::slot::Slot<slab::arena::GroupId>>`
#[inline]
pub unsafe fn f444_len(mut _0: T99_RefSlice) -> usize {
    let mut _1: usize;
    _1 = _0.f1;
    return _1;
}

/// `core::slot::impl-Slot-T-2::clear<slab::arena::GroupId, impl core::ops::impl-Drop-for-T<slab::arena::GroupId>>`
#[inline]
pub unsafe fn f445_clear(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: ();
    let mut _3: *mut u8;
    _1 = _0;
    _3 = _1;
    _2 = f478_drop(_3);
    return ();
}

/// `alloc::alloc::deallocate<slab::arena::GroupId>`
pub unsafe fn f446_deallocate(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: usize;
    let mut _3: usize;
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: ();
    _3 = size_of::<T0_GroupId>();
    _2 = rt::Int::mul(_1, _3);
    _4 = _0;
    _5 = align_of::<T0_GroupId>();
    _6 = f479_deallocate_bytes(_4, _2, _5);
    return ();
}

/// `slab::store::impl-StreamSlab::reuse`
pub unsafe fn f447_reuse(mut _0: *mut u8) -> T14_Option {
    let mut _1: T14_Option;
    let mut _2: T14_Option;
    let mut _3: *mut u8;
    let mut _4: u32;
    let mut _5: bool;
    let mut _6: *mut u8;
    let mut _7: T14_Option;
    let mut _11: u32;
    'b0: {
        'l1: loop {
            'b2: {
                'b3: {
                    _3 = _0.wrapping_add(rt::pick(12, 24));
                    _2 = f89_pop(_3);
                    _11 = rt::Enum::variant_of(&_2);
                    match _11 as u32 {
                        1 => {
                        }
                        _ => {
                            break 'b3;
                        }
                    }
                    _4 = rt::field::<_, u32>(&_2, 1, 4);
                    _6 = _0;
                    _5 = f480_empty(_6, _4);
                    if _5 {
                        _7 = T14_Option::v1(_4);
                        return _7;
                    }
                    break 'b2;
                }
                break 'b0;
            }
        }
    }
    _1 = T14_Option::v0();
    return _1;
}

/// `slab::store::impl-Slab::new`
pub unsafe fn f448_new(mut _0: u32) -> T48_Slab {
    let mut _1: T48_Slab;
    let mut _2: T49_Vec;
    let mut _3: usize;
    _3 = _0 as usize;
    _2 = f481_zeroed(_3);
    _1 = T48_Slab { f0: _2, f1: 0usize, f2: 0u32 };
    return _1;
}

/// `alloc::vec::impl-Vec-T-A::push<slab::store::Slab, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f449_push(mut _0: *mut u8, mut _1: T48_Slab) -> () {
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
        _8 = size_of::<T48_Slab>();
        _7 = f222_doubled(_4, _8);
        _10 = _0.wrapping_add(rt::pick(12, 24));
        _11 = rt::non_null(_2.cast::<*mut u8>().read());
        _9 = f482_grow_to(_10, _11, _4, _7);
        _2.cast::<*mut u8>().write(_9);
        _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().write(_7);
    }
    _13 = rt::non_null(_2.cast::<*mut u8>().read());
    _12 = f411_slot(_13, _4);
    _12.cast::<T48_Slab>().write(_1);
    _14 = ();
    _15 = rt::Int::add(_4, 1usize);
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_15);
    return ();
}

/// `core::slice::element<slab::store::Slab>`
#[inline]
pub unsafe fn f450_element(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: *mut u8;
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T48_Slab>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _8 = _3.with_addr(_4);
    _2 = _8;
    return _2;
}

/// `alloc::alloc::LEDGER`
pub static S3_LEDGER: rt::Static<T103_Ledger> = rt::Static::new(unsafe { T103_Ledger { f0: 0u8 } });

/// `alloc::alloc::give_back`
#[inline]
pub unsafe fn f451_give_back(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> () {
    let mut _3: bool;
    let mut _4: ();
    _3 = _1 == 0usize;
    if _3 {
        return ();
    }
    _4 = f483_extern_deallocate(_0, _1, _2);
    return ();
}

/// `core::slice::views::empty_mut<u8>`
#[inline]
pub unsafe fn f452_empty_mut() -> T27_MutSlice {
    let mut _0: T27_MutSlice;
    let mut _1: T27_MutSlice;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: T27_MutSlice;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _9: usize;
    _3 = core::ptr::without_provenance_mut::<u8>(0usize);
    _4 = align_of::<[u8; 0]>();
    _2 = _3.with_addr(_4);
    _6 = _2;
    _5 = T27_MutSlice { f0: _6, f1: 0usize };
    _9 = _5.f1;
    _7 = _5.f0;
    _1 = T27_MutSlice { f0: _7, f1: _9 };
    _9 = _1.f1;
    _7 = _1.f0;
    _0 = T27_MutSlice { f0: _7, f1: _9 };
    return _0;
}

/// `core::clone::copy_in_bulk<u8>`
#[inline]
pub unsafe fn f453_copy_in_bulk(mut _0: T94_MutSlice, mut _1: T1_RefSlice) -> bool {
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: usize;
    let mut _5: T104_RefSlice;
    let mut _6: usize;
    let mut _7: bool;
    let mut _8: usize;
    let mut _10: T94_MutSlice;
    let mut _11: T1_RefSlice;
    let mut _12: ();
    let mut _13: *mut u8;
    let mut _15: usize;
    _15 = _0.f1;
    _13 = _0.f0;
    _5 = T104_RefSlice { f0: _13, f1: _15 };
    _4 = f484_len(_5);
    _6 = f94_len(_1);
    _3 = _4 != _6;
    if _3 {
        return false;
    }
    _8 = f94_len(_1);
    _7 = _8 == 0usize;
    if _7 {
        return true;
    }
    _15 = _1.f1;
    _13 = _1.f0;
    _11 = T1_RefSlice { f0: _13, f1: _15 };
    _15 = _0.f1;
    _13 = _0.f0;
    _10 = T94_MutSlice { f0: _13, f1: _15 };
    _12 = f485_copy_from(_10, _11);
    _2 = true;
    return _2;
}

/// `alloc::vec::editing::impl-Vec-T-A::extend_from_slice::closure-1::FnOnce::call_once<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::clone::impl-Clone-for-T<u8>>`
pub unsafe fn f454_call_once(mut _0: T82_closure_1, mut _1: T101_generated_f8fa5e1c5000811a) -> T49_Vec {
    let mut _2: *mut u8;
    let mut _3: T49_Vec;
    let mut _4: T49_Vec;
    let mut _5: T49_Vec;
    let mut _6: T1_RefSlice;
    let mut _7: *mut u8;
    let mut _9: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T82_closure_1>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<T82_closure_1>().write(_0);
        _3 = _1.f0;
        _5 = _3;
        _9 = _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
        _7 = rt::non_null(_2.cast::<*mut u8>().read());
        _6 = T1_RefSlice { f0: _7, f1: _9 };
        _4 = f486_with_clones(_5, _6);
        return _4;
    }
    rt::unreachable()
}

/// `alloc::vec::buffer::make_room<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f455_make_room(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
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
        _8 = size_of::<u8>();
        _7 = f487_larger_capacity(_3, _4, _2, _8);
        _10 = rt::non_null(_0.cast::<*mut u8>().read());
        _9 = f488_grow_to(_1, _10, _4, _7);
        _0.cast::<*mut u8>().write(_9);
        _0.wrapping_add(rt::pick(4, 8)).cast::<usize>().write(_7);
    }
    return ();
}

/// `alloc::vec::clone_at<u8, impl core::clone::impl-Clone-for-T<u8>>`
#[inline]
pub unsafe fn f456_clone_at(mut _0: T1_RefSlice, mut _1: usize) -> u8 {
    let mut _2: u8;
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
    _11 = _5.wrapping_add(_4);
    _3 = _11;
    _2 = f489_clone(_3);
    return _2;
}

/// `core::panicking::bytes_of`
pub unsafe fn f457_bytes_of(mut _0: *mut u8) -> [u8; 256] {
    let mut _1: [u8; 256];
    let mut _2: *mut u8;
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: T105_generated_2ddfb47c19085556;
    let mut _6: [u8; 256];
    let mut _7: [u8; 256];
    let mut _8: bool;
    let mut _9: usize;
    let mut _10: T27_MutSlice;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: usize;
    let mut _14: T1_RefSlice;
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
        _5 = T105_generated_2ddfb47c19085556 { f0: _6, f1: 0usize, f2: 0usize };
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
                        _10 = T27_MutSlice { f0: _11, f1: _23 };
                        _13 = _3;
                        _18 = _4;
                        _27 = _0.cast::<u64>().wrapping_add(_18).cast::<u8>();
                        _19 = _27.cast::<u64>().read();
                        _20 = f490_to_le_bytes(_19);
                        _17.cast::<[u8; 8]>().write(_20);
                        _16 = _17;
                        _15 = _16;
                        _23 = 8usize;
                        _14 = T1_RefSlice { f0: _15, f1: _23 };
                        _9 = f458_append(_10, _13, _14);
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
pub unsafe fn f458_append(mut _0: T27_MutSlice, mut _1: usize, mut _2: T1_RefSlice) -> usize {
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: bool;
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: usize;
    let mut _11: T1_RefSlice;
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
                    _8 = f94_len(_2);
                    _5 = _7 < _8;
                    if _5 {
                    } else {
                        break 'b3;
                    }
                    _9 = _1;
                    _17 = _0.f1;
                    _15 = _0.f0;
                    _11 = T1_RefSlice { f0: _15, f1: _17 };
                    _10 = f94_len(_11);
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
pub unsafe fn f459_append_number(mut _0: T27_MutSlice, mut _1: usize, mut _2: u64) -> usize {
    let mut _3: usize;
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: T1_RefSlice;
    let mut _7: T106_generated_5515cc7a453fbe40;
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
    let mut _20: T27_MutSlice;
    let mut _21: T1_RefSlice;
    let mut _22: *mut u8;
    let mut _23: T1_RefSlice;
    let mut _24: usize;
    let mut _25: T47_generated_5515cc7a453fbe40;
    let mut _26: *mut u8;
    let mut _28: usize;
    let mut _32: *mut u8;
    {
        let mut storage = core::mem::MaybeUninit::<[u8; 11]>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _8 = [58u8; 11];
        _7 = T106_generated_5515cc7a453fbe40 { f0: _8, f1: 11usize };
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
            let mut storage = core::mem::MaybeUninit::<T47_generated_5515cc7a453fbe40>::uninit();
            _22 = (&raw mut storage).cast::<u8>();
            _23 = _6;
            _24 = rt::Int::sub(_5, 1usize);
            _25 = f117_split_at(_23, _24);
            _22.cast::<T47_generated_5515cc7a453fbe40>().write(_25);
            _28 = _22.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
            _26 = rt::non_null(_22.wrapping_add(rt::pick(8, 16)).cast::<*mut u8>().read());
            _21 = T1_RefSlice { f0: _26, f1: _28 };
            _28 = _0.f1;
            _26 = _0.f0;
            _20 = T27_MutSlice { f0: _26, f1: _28 };
            _3 = f458_append(_20, _1, _21);
        }
    }
    return _3;
}

/// `core::panicking::abort_at::string-0`
pub static S4_string_0: rt::Static<[u8; 8]> = rt::Static::new(unsafe { *b"panicked" });

/// `core::str::impl-RefStr-a::as_bytes`
#[inline]
pub unsafe fn f460_as_bytes(mut _0: T83_RefStr) -> T1_RefSlice {
    let mut _1: *mut u8;
    let mut _2: T1_RefSlice;
    let mut _3: T1_RefSlice;
    let mut _4: *mut u8;
    let mut _6: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T83_RefStr>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<T83_RefStr>().write(_0);
        _6 = _1.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
        _4 = rt::non_null(_1.cast::<*mut u8>().read());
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
pub unsafe fn f461_report(mut _0: T1_RefSlice) -> T84_generated_7f443bcd057b90f4 {
    let mut _1: T84_generated_7f443bcd057b90f4;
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
pub unsafe fn f462_abort() -> T84_generated_7f443bcd057b90f4 {
    let mut _0: T84_generated_7f443bcd057b90f4;
    rt::abort();
    return _0;
}

/// `core::cmp::scalars::are_long`
#[inline]
pub unsafe fn f463_are_long(mut _0: T1_RefSlice, mut _1: T1_RefSlice) -> bool {
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: usize;
    'b0: {
        'b1: {
            _5 = f94_len(_0);
            _3 = 256usize <= _5;
            if _3 {
            } else {
                break 'b1;
            }
            _6 = f94_len(_1);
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
#[inline]
pub unsafe fn f464_eq_by_blocks(mut _0: T1_RefSlice, mut _1: T1_RefSlice) -> T96_Result {
    let mut _2: T96_Result;
    let mut _3: bool;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: T96_Result;
    let mut _9: bool;
    let mut _10: T1_RefSlice;
    let mut _11: T1_RefSlice;
    let mut _12: *mut u8;
    let mut _14: usize;
    'b0: {
        'b1: {
            'b2: {
                'b3: {
                    _5 = f94_len(_0);
                    _3 = _5 < 16usize;
                    if _3 {
                    } else {
                        break 'b3;
                    }
                    break 'b2;
                }
                _6 = f94_len(_0);
                _7 = f94_len(_1);
                _4 = _6 != _7;
                if _4 {
                } else {
                    break 'b1;
                }
            }
            _8 = T96_Result::v1(true);
            return _8;
        }
    }
    _14 = _0.f1;
    _12 = _0.f0;
    _10 = T1_RefSlice { f0: _12, f1: _14 };
    _14 = _1.f1;
    _12 = _1.f0;
    _11 = T1_RefSlice { f0: _12, f1: _14 };
    _9 = f491_are_equal(_10, _11);
    _2 = T96_Result::v0(_9);
    return _2;
}

/// `core::slice::comparing::are_equal`
#[inline]
pub unsafe fn f465_are_equal(mut _0: T1_RefSlice, mut _1: T1_RefSlice) -> bool {
    let mut _2: bool;
    let mut _3: usize;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: i8;
    let mut _7: T1_RefSlice;
    let mut _8: T1_RefSlice;
    let mut _9: *mut u8;
    let mut _11: usize;
    _3 = f94_len(_0);
    _5 = f94_len(_1);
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
    _6 = f492_compare_starts(_7, _8, _3);
    _2 = _6 == 0i8;
    return _2;
}

/// `core::ops::Drop::drops_nothing<slab::arena::Group, impl slab::arena::Group::impl-Drop>`
#[inline]
pub unsafe fn f466_drops_nothing() -> bool {
    let mut _0: bool;
    _0 = false;
    return _0;
}

/// `core::slice::impl-RefSlice-a-T-3::len<slab::cache::Tenants>`
#[inline]
pub unsafe fn f467_len(mut _0: T90_RefSlice) -> usize {
    let mut _1: usize;
    _1 = _0.f1;
    return _1;
}

/// `core::slice::impl-MutSlice-a-T-3::index_mut<slab::cache::Tenants>`
#[inline]
pub unsafe fn f468_index_mut(mut _0: T88_MutSlice, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    _3 = _0.f0;
    _4 = f493_element(_3, _1);
    _2 = _4;
    return _2;
}

/// `core::slice::element<slab::arena::Group>`
#[inline]
pub unsafe fn f469_element(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: *mut u8;
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T73_Group>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _8 = _3.with_addr(_4);
    _2 = _8;
    return _2;
}

/// `core::num::unsigned::arithmetic::impl-usize::saturating_add`
#[inline]
pub unsafe fn f470_saturating_add(mut _0: usize, mut _1: usize) -> usize {
    let mut _2: usize;
    _2 = _0.saturating_add(_1);
    return _2;
}

/// `alloc::alloc::allocate<slab::arena::GroupId>`
pub unsafe fn f471_allocate(mut _0: usize) -> *mut u8 {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _3: usize;
    let mut _4: usize;
    _3 = f494_checked_size(_0);
    _4 = align_of::<T0_GroupId>();
    _2 = f495_allocate_bytes(_3, _4);
    _1 = _2;
    return _1;
}

/// `std::collections::vec_deque::ring::move_in<slab::arena::GroupId>`
pub unsafe fn f472_move_in(mut _0: T92_MutSlice, mut _1: usize, mut _2: usize, mut _3: T92_MutSlice, mut _4: usize, mut _5: usize) -> usize {
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: T107_generated_5515cc7a453fbe40;
    let mut _11: usize;
    let mut _12: T99_RefSlice;
    let mut _13: usize;
    let mut _14: T99_RefSlice;
    let mut _15: bool;
    let mut _16: usize;
    let mut _17: usize;
    let mut _18: usize;
    let mut _19: usize;
    let mut _20: usize;
    let mut _21: usize;
    let mut _22: usize;
    let mut _23: usize;
    let mut _25: T92_MutSlice;
    let mut _26: T92_MutSlice;
    let mut _27: ();
    let mut _28: *mut u8;
    let mut _30: usize;
    _30 = _0.f1;
    _28 = _0.f0;
    _12 = T99_RefSlice { f0: _28, f1: _30 };
    _11 = f444_len(_12);
    _30 = _3.f1;
    _28 = _3.f0;
    _14 = T99_RefSlice { f0: _28, f1: _30 };
    _13 = f444_len(_14);
    _10 = T107_generated_5515cc7a453fbe40 { f0: _11, f1: _13 };
    _7 = _10.f0;
    _8 = _10.f1;
    _9 = 0usize;
    'b0: {
        'l1: loop {
            _15 = _9 < _5;
            if _15 {
                _16 = f210_position(_8, _4, _9);
                _19 = rt::Int::add(_2, _9);
                _17 = f210_position(_7, _1, _19);
                _20 = rt::Int::sub(_5, _9);
                _22 = rt::Int::sub(_8, _16);
                _23 = rt::Int::sub(_7, _17);
                _21 = f496_least(_22, _23);
                _18 = f496_least(_20, _21);
                _30 = _3.f1;
                _28 = _3.f0;
                _26 = T92_MutSlice { f0: _28, f1: _30 };
                _30 = _0.f1;
                _28 = _0.f0;
                _25 = T92_MutSlice { f0: _28, f1: _30 };
                _27 = f497_move_piece(_25, _17, _26, _16, _18);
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
#[inline]
pub unsafe fn f473_as_slice(mut _0: *mut u8) -> T99_RefSlice {
    let mut _1: T99_RefSlice;
    let mut _2: T99_RefSlice;
    let mut _3: T99_RefSlice;
    let mut _4: T99_RefSlice;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: usize;
    let mut _8: *mut u8;
    let mut _10: usize;
    _6 = rt::non_null(_0.cast::<*mut u8>().read());
    _5 = _6;
    _7 = _0.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
    _4 = f498_from_raw_parts(_5, _7);
    _10 = _4.f1;
    _8 = _4.f0;
    _3 = T99_RefSlice { f0: _8, f1: _10 };
    _10 = _3.f1;
    _8 = _3.f0;
    _2 = T99_RefSlice { f0: _8, f1: _10 };
    _10 = _2.f1;
    _8 = _2.f0;
    _1 = T99_RefSlice { f0: _8, f1: _10 };
    return _1;
}

/// `core::slot::impl-Slot-T::get<slab::arena::GroupId>`
#[inline]
pub unsafe fn f474_get(mut _0: *mut u8) -> *mut u8 {
    let mut _1: *mut u8;
    _1 = _0;
    return _1;
}

/// `alloc::alloc::impl-Allocator-for-Global::allocate`
#[inline]
pub unsafe fn f475_allocate(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> T97_Result {
    let mut _3: T97_Result;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    _5 = S3_LEDGER.get();
    _4 = _5;
    _3 = f499_take(_1, _2);
    return _3;
}

/// `alloc::alloc::impl-Allocator-for-Global::reallocate`
#[inline]
pub unsafe fn f476_reallocate(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize, mut _4: usize) -> T97_Result {
    let mut _5: T97_Result;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    _7 = S3_LEDGER.get();
    _6 = _7;
    _5 = f500_resize(_1, _2, _3, _4);
    return _5;
}

/// `core::ops::impl-Drop-for-T::drops_nothing<slab::arena::GroupId>`
#[inline]
pub unsafe fn f477_drops_nothing() -> bool {
    let mut _0: bool;
    _0 = true;
    return _0;
}

/// `core::ops::impl-Drop-for-T::drop<slab::arena::GroupId>`
#[inline]
pub unsafe fn f478_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `alloc::alloc::deallocate_bytes`
#[inline]
pub unsafe fn f479_deallocate_bytes(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> () {
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: ();
    _4 = S3_LEDGER.get();
    _3 = _4;
    _5 = f451_give_back(_0, _1, _2);
    return ();
}

/// `slab::store::impl-StreamSlab::empty`
pub unsafe fn f480_empty(mut _0: *mut u8, mut _1: u32) -> bool {
    let mut _2: bool;
    let mut _3: usize;
    let mut _4: *mut u8;
    let mut _5: u32;
    let mut _6: T29_Option;
    let mut _7: T46_MutSlice;
    let mut _8: *mut u8;
    let mut _9: usize;
    let mut _10: bool;
    let mut _11: u32;
    let mut _12: bool;
    let mut _13: usize;
    let mut _14: *mut u8;
    let mut _15: T49_Vec;
    let mut _16: *mut u8;
    let mut _17: ();
    let mut _18: *mut u8;
    let mut _21: u32;
    let mut _22: ();
    _5 = _0.wrapping_add(rt::pick(52, 88)).cast::<u32>().read();
    _3 = _5 as usize;
    'b0: {
        'b1: {
            _8 = _0;
            _7 = f112_deref_mut(_8);
            _9 = _1 as usize;
            _6 = f113_get_mut(_7, _9);
            _21 = rt::Enum::variant_of(&_6);
            match _21 as u32 {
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
    _11 = _4.wrapping_add(rt::pick(16, 32)).cast::<u32>().read();
    _10 = _11 != 0u32;
    if _10 {
        return false;
    }
    _14 = _4;
    _13 = f107_len(_14);
    _12 = _13 < _3;
    if _12 {
        _15 = f481_zeroed(_3);
        _18 = _4;
        _22 = f129_drop(_18);
        _18.cast::<T49_Vec>().write(_15);
    }
    _4.wrapping_add(rt::pick(12, 24)).cast::<usize>().write(0usize);
    _16 = _0;
    _17 = f130_leave(_16, _1);
    _2 = true;
    return _2;
}

/// `alloc::vec::zeroed::impl-Vec-T::zeroed<u8, impl alloc::vec::zeroed::impl-Zeroable-for-u8>`
pub unsafe fn f481_zeroed(mut _0: usize) -> T49_Vec {
    let mut _1: T49_Vec;
    _1 = f501_zeroed_vec(_0);
    return _1;
}

/// `alloc::vec::buffer::grow_to<slab::store::Slab, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f482_grow_to(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> *mut u8 {
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: T11_Global;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _14: T11_Global;
    _5 = size_of::<T48_Slab>();
    _6 = align_of::<T48_Slab>();
    {
        let mut storage = core::mem::MaybeUninit::<T11_Global>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        _9 = _0;
        _10 = _9.cast::<T11_Global>().read();
        _7.cast::<T11_Global>().write(_10);
        _11 = _7;
        _12 = _1;
        _8 = f363_resize_or_abort(_11, _12, _2, _3, _5, _6);
        _14 = _7.cast::<T11_Global>().read();
        _0.cast::<T11_Global>().write(_14);
        _13 = ();
        _4 = _8;
    }
    return _4;
}

/// `global::extern-deallocate`
#[inline(always)]
pub unsafe fn f483_extern_deallocate(a: *mut u8, b: usize, c: usize) {
    rt::deallocate(a, b, c)
}

/// `core::slice::impl-RefSlice-a-T-3::len<core::slot::Slot<u8>>`
#[inline]
pub unsafe fn f484_len(mut _0: T104_RefSlice) -> usize {
    let mut _1: usize;
    _1 = _0.f1;
    return _1;
}

/// `core::slice::slots::copy_from<u8>`
#[inline]
pub unsafe fn f485_copy_from(mut _0: T94_MutSlice, mut _1: T1_RefSlice) -> () {
    let mut _2: *mut u8;
    let mut _3: usize;
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: ();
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
#[inline]
pub unsafe fn f486_with_clones(mut _0: T49_Vec, mut _1: T1_RefSlice) -> T49_Vec {
    let mut _2: *mut u8;
    let mut _3: T49_Vec;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: T49_Vec;
    let mut _9: T108_Vec;
    let mut _11: *mut u8;
    let mut _12: usize;
    let mut _13: ();
    let mut _14: bool;
    let mut _15: *mut u8;
    let mut _16: T94_MutSlice;
    let mut _17: *mut u8;
    let mut _18: T94_MutSlice;
    let mut _20: T94_MutSlice;
    let mut _21: T1_RefSlice;
    let mut _22: T110_generated_5515cc7a453fbe40;
    let mut _23: T49_Vec;
    let mut _24: T108_Vec;
    let mut _25: T108_Vec;
    let mut _26: T49_Vec;
    let mut _28: *mut u8;
    let mut _29: T1_RefSlice;
    let mut _30: ();
    let mut _31: *mut u8;
    let mut _33: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T49_Vec>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<T49_Vec>().write(_0);
        {
            let mut storage = core::mem::MaybeUninit::<T108_Vec>::uninit();
            _5 = (&raw mut storage).cast::<u8>();
            {
                let mut storage = core::mem::MaybeUninit::<T49_Vec>::uninit();
                _6 = (&raw mut storage).cast::<u8>();
                _7 = _2;
                _4 = f107_len(_7);
                _8 = _2.cast::<T49_Vec>().read();
                _9 = f502_into_slots(_8);
                _5.cast::<T108_Vec>().write(_9);
                _12 = f94_len(_1);
                _11 = _5;
                _13 = f503_add_slots(_11, _12);
                {
                    let mut storage = core::mem::MaybeUninit::<T110_generated_5515cc7a453fbe40>::uninit();
                    _15 = (&raw mut storage).cast::<u8>();
                    _17 = _5;
                    _16 = f504_deref_mut(_17);
                    _33 = _16.f1;
                    _31 = _16.f0;
                    _18 = T94_MutSlice { f0: _31, f1: _33 };
                    _22 = f505_split_at_mut(_18, _4);
                    _15.cast::<T110_generated_5515cc7a453fbe40>().write(_22);
                    _33 = _1.f1;
                    _31 = _1.f0;
                    _21 = T1_RefSlice { f0: _31, f1: _33 };
                    _33 = _15.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
                    _31 = rt::non_null(_15.wrapping_add(rt::pick(8, 16)).cast::<*mut u8>().read());
                    _20 = T94_MutSlice { f0: _31, f1: _33 };
                    _14 = f506_clone_in_bulk(_20, _21);
                }
                if _14 {
                    _24 = _5.cast::<T108_Vec>().read();
                    _23 = f507_into_values(_24);
                    return _23;
                }
                _25 = _5.cast::<T108_Vec>().read();
                _26 = f508_first_values(_25, _4);
                _6.cast::<T49_Vec>().write(_26);
                _33 = _1.f1;
                _31 = _1.f0;
                _29 = T1_RefSlice { f0: _31, f1: _33 };
                _28 = _6;
                _30 = f287_append_clones(_28, _29);
                _3 = _6.cast::<T49_Vec>().read();
            }
        }
        return _3;
    }
    rt::unreachable()
}

/// `alloc::vec::buffer::larger_capacity`
pub unsafe fn f487_larger_capacity(mut _0: usize, mut _1: usize, mut _2: usize, mut _3: usize) -> usize {
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: T89_Option;
    let mut _7: T84_generated_7f443bcd057b90f4;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: usize;
    let mut _14: u32;
    'b0: {
        'b1: {
            _6 = f430_checked_add(_0, _2);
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
        _7 = f431_out_of_memory();
        rt::unreachable();
    }
    _9 = f470_saturating_add(_1, _1);
    _8 = f216_max(_5, _9);
    _10 = f362_least_capacity(_3);
    _4 = f216_max(_8, _10);
    return _4;
}

/// `alloc::vec::buffer::grow_to<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f488_grow_to(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> *mut u8 {
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: T11_Global;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _14: T11_Global;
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
        _8 = f363_resize_or_abort(_11, _12, _2, _3, _5, _6);
        _14 = _7.cast::<T11_Global>().read();
        _0.cast::<T11_Global>().write(_14);
        _13 = ();
        _4 = _8;
    }
    return _4;
}

/// `core::clone::impl-Clone-for-T::clone<u8>`
#[inline]
pub unsafe fn f489_clone(mut _0: *mut u8) -> u8 {
    let mut _1: u8;
    _1 = _0.read();
    return _1;
}

/// `core::num::bits::impl-u64-3::to_le_bytes`
#[inline]
pub unsafe fn f490_to_le_bytes(mut _0: u64) -> [u8; 8] {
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
        _5 = f509_store_u64(_6, _0);
        _4 = _5 == 1u16;
        if _4 {
            _1 = _2.cast::<[u8; 8]>().read();
        } else {
            _1 = f510_scatter(_0);
        }
    }
    return _1;
}

/// `core::cmp::scalars::impl-Runs-for-u8::are_equal`
#[inline(never)]
pub unsafe fn f491_are_equal(mut _0: T1_RefSlice, mut _1: T1_RefSlice) -> bool {
    let mut _2: bool;
    let mut _3: T1_RefSlice;
    let mut _4: T1_RefSlice;
    let mut _5: *mut u8;
    let mut _7: usize;
    _7 = _0.f1;
    _5 = _0.f0;
    _3 = T1_RefSlice { f0: _5, f1: _7 };
    _7 = _1.f1;
    _5 = _1.f0;
    _4 = T1_RefSlice { f0: _5, f1: _7 };
    _2 = f511_are_equal(_3, _4);
    return _2;
}

/// `core::slice::comparing::compare_starts`
#[inline]
pub unsafe fn f492_compare_starts(mut _0: T1_RefSlice, mut _1: T1_RefSlice, mut _2: usize) -> i8 {
    let mut _3: i8;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    _4 = _0.f0;
    _5 = _1.f0;
    _6 = _4;
    _7 = _5;
    _3 = rt::compare_bytes(_6, _7, _2);
    return _3;
}

/// `core::slice::element<slab::cache::Tenants>`
#[inline]
pub unsafe fn f493_element(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: *mut u8;
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T86_Tenants>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _8 = _3.with_addr(_4);
    _2 = _8;
    return _2;
}

/// `alloc::alloc::checked_size<slab::arena::GroupId>`
pub unsafe fn f494_checked_size(mut _0: usize) -> usize {
    let mut _1: usize;
    let mut _2: bool;
    let mut _3: usize;
    let mut _4: T84_generated_7f443bcd057b90f4;
    let mut _5: usize;
    _3 = f512_max_count();
    _2 = _0 > _3;
    if _2 {
        _4 = f431_out_of_memory();
        rt::unreachable();
    }
    _5 = size_of::<T0_GroupId>();
    _1 = rt::Int::mul(_0, _5);
    return _1;
}

/// `alloc::alloc::allocate_bytes`
#[inline]
pub unsafe fn f495_allocate_bytes(mut _0: usize, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T97_Result;
    let mut _6: *mut u8;
    let mut _7: T84_generated_7f443bcd057b90f4;
    let mut _11: u32;
    _4 = S3_LEDGER.get();
    _3 = _4;
    _5 = f499_take(_0, _1);
    _11 = rt::Enum::variant_of(&_5);
    match _11 as u32 {
        0 => {
            _6 = rt::field::<_, *mut u8>(&_5, 0, rt::pick(4, 8));
            _2 = _6;
        }
        1 => {
            _7 = f431_out_of_memory();
            rt::unreachable();
        }
        _ => {
            rt::unreachable();
        }
    }
    return _2;
}

/// `std::collections::vec_deque::ring::least`
#[inline]
pub unsafe fn f496_least(mut _0: usize, mut _1: usize) -> usize {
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

/// `std::collections::vec_deque::ring::move_piece<slab::arena::GroupId>`
#[inline]
pub unsafe fn f497_move_piece(mut _0: T92_MutSlice, mut _1: usize, mut _2: T92_MutSlice, mut _3: usize, mut _4: usize) -> () {
    let mut _5: T92_MutSlice;
    let mut _6: T92_MutSlice;
    let mut _8: T92_MutSlice;
    let mut _9: T92_MutSlice;
    let mut _10: T92_MutSlice;
    let mut _11: T92_MutSlice;
    let mut _12: ();
    let mut _13: *mut u8;
    let mut _15: usize;
    _15 = _0.f1;
    _13 = _0.f0;
    _6 = T92_MutSlice { f0: _13, f1: _15 };
    _5 = f513_part(_6, _1, _4);
    _15 = _2.f1;
    _13 = _2.f0;
    _10 = T92_MutSlice { f0: _13, f1: _15 };
    _9 = f513_part(_10, _3, _4);
    _15 = _9.f1;
    _13 = _9.f0;
    _11 = T92_MutSlice { f0: _13, f1: _15 };
    _15 = _5.f1;
    _13 = _5.f0;
    _8 = T92_MutSlice { f0: _13, f1: _15 };
    _12 = f514_move_from(_8, _11);
    return ();
}

/// `core::slice::from_raw_parts<core::slot::Slot<slab::arena::GroupId>>`
#[inline]
pub unsafe fn f498_from_raw_parts(mut _0: *mut u8, mut _1: usize) -> T99_RefSlice {
    let mut _2: T99_RefSlice;
    let mut _3: T99_RefSlice;
    let mut _4: T99_RefSlice;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _8: usize;
    _5 = _0;
    _4 = T99_RefSlice { f0: _5, f1: _1 };
    _8 = _4.f1;
    _6 = _4.f0;
    _3 = T99_RefSlice { f0: _6, f1: _8 };
    _8 = _3.f1;
    _6 = _3.f0;
    _2 = T99_RefSlice { f0: _6, f1: _8 };
    return _2;
}

/// `alloc::alloc::take`
#[inline]
pub unsafe fn f499_take(mut _0: usize, mut _1: usize) -> T97_Result {
    let mut _2: T97_Result;
    let mut _3: bool;
    let mut _4: T97_Result;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    _3 = _0 == 0usize;
    if _3 {
        _6 = core::ptr::without_provenance_mut::<u8>(0usize);
        _5 = _6.with_addr(_1);
        _4 = T97_Result::v0(_5);
        return _4;
    }
    _2 = f515_extern_allocate(_0, _1);
    return _2;
}

/// `alloc::alloc::resize`
#[inline]
pub unsafe fn f500_resize(mut _0: *mut u8, mut _1: usize, mut _2: usize, mut _3: usize) -> T97_Result {
    let mut _4: T97_Result;
    let mut _5: bool;
    let mut _6: T97_Result;
    _5 = _1 == 0usize;
    if _5 {
        _6 = f499_take(_2, _3);
        return _6;
    }
    _4 = f516_extern_reallocate(_0, _1, _2, _3);
    return _4;
}

/// `alloc::vec::zeroed::impl-Zeroable-for-u8::zeroed_vec`
pub unsafe fn f501_zeroed_vec(mut _0: usize) -> T49_Vec {
    let mut _1: T49_Vec;
    let mut _2: *mut u8;
    _2 = f517_allocate_zeroed(_0);
    _1 = f518_from_parts(_2, _0, _0);
    return _1;
}

/// `alloc::vec::slots::impl-Vec-T-A::into_slots<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f502_into_slots(mut _0: T49_Vec) -> T108_Vec {
    let mut _1: *mut u8;
    let mut _2: T108_Vec;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: T11_Global;
    let mut _7: T50_Header;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: ();
    let mut _11: T49_Vec;
    let mut _12: usize;
    let mut _13: T109_Header;
    let mut _14: *mut u8;
    {
        let mut storage = core::mem::MaybeUninit::<T49_Vec>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<T49_Vec>().write(_0);
        _8 = _1;
        _7 = _8.cast::<T50_Header>().read();
        _3 = _7.f0;
        _4 = _7.f1;
        _5 = _7.f2;
        _9 = _1.wrapping_add(rt::pick(12, 24));
        _6 = _9.cast::<T11_Global>().read();
        _11 = _1.cast::<T49_Vec>().read();
        _10 = ();
        _12 = size_of::<T100_Slot>();
        _14 = _3;
        _13 = T109_Header { f0: _14, f1: _4, f2: _5 };
        _2 = T108_Vec { f0: _13, f1: _6 };
        return _2;
    }
    rt::unreachable()
}

/// `alloc::vec::slots::impl-Vec-Slot-T-A::add_slots<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f503_add_slots(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: ();
    let mut _6: usize;
    let mut _7: usize;
    _3 = _0;
    _2 = _3;
    _4 = _0.wrapping_add(rt::pick(12, 24));
    _5 = f519_make_room(_2, _4, _1);
    _6 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _7 = rt::Int::add(_6, _1);
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_7);
    return ();
}

/// `alloc::vec::impl-DerefSliceMut-for-Vec-T-A::deref_mut<core::slot::Slot<u8>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f504_deref_mut(mut _0: *mut u8) -> T94_MutSlice {
    let mut _1: T94_MutSlice;
    let mut _2: T94_MutSlice;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T94_MutSlice;
    let mut _6: T94_MutSlice;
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
    _6 = f520_from_raw_parts_mut(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T94_MutSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T94_MutSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T94_MutSlice { f0: _10, f1: _12 };
    return _1;
}

/// `core::slice::impl-MutSlice-a-T::split_at_mut<core::slot::Slot<u8>>`
#[inline]
pub unsafe fn f505_split_at_mut(mut _0: T94_MutSlice, mut _1: usize) -> T110_generated_5515cc7a453fbe40 {
    let mut _2: T110_generated_5515cc7a453fbe40;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: T94_MutSlice;
    let mut _7: T94_MutSlice;
    let mut _8: T94_MutSlice;
    let mut _9: T94_MutSlice;
    let mut _10: *mut u8;
    let mut _11: usize;
    let mut _12: *mut u8;
    let mut _14: usize;
    _3 = _0.f0;
    _4 = _0.f1;
    _5 = f521_element(_3, _1);
    _7 = T94_MutSlice { f0: _3, f1: _1 };
    _14 = _7.f1;
    _12 = _7.f0;
    _6 = T94_MutSlice { f0: _12, f1: _14 };
    _10 = _5;
    _11 = rt::Int::sub(_4, _1);
    _9 = T94_MutSlice { f0: _10, f1: _11 };
    _14 = _9.f1;
    _12 = _9.f0;
    _8 = T94_MutSlice { f0: _12, f1: _14 };
    _2 = T110_generated_5515cc7a453fbe40 { f0: _6, f1: _8 };
    return _2;
}

/// `core::slice::slots::clone_in_bulk<u8, impl core::clone::impl-Clone-for-T<u8>>`
#[inline]
pub unsafe fn f506_clone_in_bulk(mut _0: T94_MutSlice, mut _1: T1_RefSlice) -> bool {
    let mut _2: bool;
    let mut _4: T94_MutSlice;
    let mut _5: T1_RefSlice;
    let mut _6: *mut u8;
    let mut _8: usize;
    _8 = _1.f1;
    _6 = _1.f0;
    _5 = T1_RefSlice { f0: _6, f1: _8 };
    _8 = _0.f1;
    _6 = _0.f0;
    _4 = T94_MutSlice { f0: _6, f1: _8 };
    _2 = f390_clone_in_bulk(_4, _5);
    return _2;
}

/// `alloc::vec::slots::impl-Vec-Slot-T-A::into_values<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f507_into_values(mut _0: T108_Vec) -> T49_Vec {
    let mut _1: *mut u8;
    let mut _2: T49_Vec;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: T11_Global;
    let mut _7: T109_Header;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: ();
    let mut _11: T108_Vec;
    let mut _12: usize;
    let mut _13: T50_Header;
    let mut _14: *mut u8;
    {
        let mut storage = core::mem::MaybeUninit::<T108_Vec>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<T108_Vec>().write(_0);
        _8 = _1;
        _7 = _8.cast::<T109_Header>().read();
        _3 = _7.f0;
        _4 = _7.f1;
        _5 = _7.f2;
        _9 = _1.wrapping_add(rt::pick(12, 24));
        _6 = _9.cast::<T11_Global>().read();
        _11 = _1.cast::<T108_Vec>().read();
        _10 = ();
        _12 = size_of::<T100_Slot>();
        _14 = _3;
        _13 = T50_Header { f0: _14, f1: _4, f2: _5 };
        _2 = T49_Vec { f0: _13, f1: _6 };
        return _2;
    }
    rt::unreachable()
}

/// `alloc::vec::gap::first_values<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f508_first_values(mut _0: T108_Vec, mut _1: usize) -> T49_Vec {
    let mut _2: *mut u8;
    let mut _3: T49_Vec;
    let mut _4: *mut u8;
    let mut _5: ();
    let mut _6: T108_Vec;
    {
        let mut storage = core::mem::MaybeUninit::<T108_Vec>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<T108_Vec>().write(_0);
        _4 = _2;
        _5 = f522_set_slot_count(_4, _1);
        _6 = _2.cast::<T108_Vec>().read();
        _3 = f507_into_values(_6);
        return _3;
    }
    rt::unreachable()
}

/// `core::slice::loading::store_u64`
#[inline(always)]
pub unsafe fn f509_store_u64(mut _0: *mut u8, mut _1: u64) -> u16 {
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
pub unsafe fn f510_scatter(mut _0: u64) -> [u8; 8] {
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

/// `core::cmp::blocks::are_equal<u8, impl core::cmp::scalars::impl-Scalar-for-u8>`
#[inline]
pub unsafe fn f511_are_equal(mut _0: T1_RefSlice, mut _1: T1_RefSlice) -> bool {
    let mut _2: bool;
    let mut _3: usize;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: T111_generated_5515cc7a453fbe40;
    let mut _7: bool;
    let mut _8: T1_RefSlice;
    let mut _9: T1_RefSlice;
    let mut _10: T1_RefSlice;
    let mut _11: T1_RefSlice;
    let mut _12: bool;
    let mut _13: bool;
    let mut _14: bool;
    let mut _15: *mut u8;
    let mut _16: usize;
    let mut _17: *mut u8;
    let mut _18: usize;
    let mut _19: *mut u8;
    let mut _21: usize;
    let mut _25: *mut u8;
    _21 = _0.f1;
    _19 = _0.f0;
    _8 = T1_RefSlice { f0: _19, f1: _21 };
    _21 = _1.f1;
    _19 = _1.f0;
    _9 = T1_RefSlice { f0: _19, f1: _21 };
    _7 = f523_start_alike(_8, _9);
    if _7 {
        _21 = _0.f1;
        _19 = _0.f0;
        _10 = T1_RefSlice { f0: _19, f1: _21 };
        _21 = _1.f1;
        _19 = _1.f0;
        _11 = T1_RefSlice { f0: _19, f1: _21 };
        _6 = f524_pass_equal(_10, _11, false);
    } else {
        _6 = T111_generated_5515cc7a453fbe40 { f0: 0usize, f1: false };
    }
    _3 = _6.f0;
    _4 = _6.f1;
    if _4 {
        return false;
    }
    _5 = f94_len(_0);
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
                _14 = f525_same(_15, _17);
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
#[inline]
pub unsafe fn f512_max_count() -> usize {
    let mut _0: usize;
    let mut _1: usize;
    let mut _2: usize;
    let mut _3: usize;
    let mut _4: bool;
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
#[inline]
pub unsafe fn f513_part(mut _0: T92_MutSlice, mut _1: usize, mut _2: usize) -> T92_MutSlice {
    let mut _3: T92_MutSlice;
    let mut _4: T92_MutSlice;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: T92_MutSlice;
    let mut _8: T92_MutSlice;
    let mut _9: T112_generated_5515cc7a453fbe40;
    let mut _10: T112_generated_5515cc7a453fbe40;
    let mut _11: *mut u8;
    let mut _13: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T112_generated_5515cc7a453fbe40>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T112_generated_5515cc7a453fbe40>::uninit();
            _6 = (&raw mut storage).cast::<u8>();
            _13 = _0.f1;
            _11 = _0.f0;
            _7 = T92_MutSlice { f0: _11, f1: _13 };
            _9 = f526_split_at_mut(_7, _1);
            _6.cast::<T112_generated_5515cc7a453fbe40>().write(_9);
            _13 = _6.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
            _11 = rt::non_null(_6.wrapping_add(rt::pick(8, 16)).cast::<*mut u8>().read());
            _8 = T92_MutSlice { f0: _11, f1: _13 };
            _10 = f526_split_at_mut(_8, _2);
            _5.cast::<T112_generated_5515cc7a453fbe40>().write(_10);
            _13 = _5.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
            _11 = rt::non_null(_5.cast::<*mut u8>().read());
            _4 = T92_MutSlice { f0: _11, f1: _13 };
        }
    }
    _13 = _4.f1;
    _11 = _4.f0;
    _3 = T92_MutSlice { f0: _11, f1: _13 };
    return _3;
}

/// `core::slice::slots::move_from<slab::arena::GroupId>`
#[inline]
pub unsafe fn f514_move_from(mut _0: T92_MutSlice, mut _1: T92_MutSlice) -> () {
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
    _8 = size_of::<T91_Slot>();
    _7 = rt::Int::mul(_4, _8);
    _9 = core::ptr::copy_nonoverlapping::<u8>(_6, _5, _7);
    return ();
}

/// `global::extern-allocate`
#[inline(always)]
pub unsafe fn f515_extern_allocate(a: usize, b: usize, ) -> T97_Result {
    let block = rt::allocate(a, b, false);
    if block.is_null() { T97_Result::v1(rt::zeroed()) } else { T97_Result::v0(block) }
}

/// `global::extern-reallocate`
#[inline(always)]
pub unsafe fn f516_extern_reallocate(a: *mut u8, b: usize, c: usize, d: usize, ) -> T97_Result {
    let block = rt::reallocate(a, b, c, d);
    if block.is_null() { T97_Result::v1(rt::zeroed()) } else { T97_Result::v0(block) }
}

/// `alloc::alloc::allocate_zeroed<u8>`
pub unsafe fn f517_allocate_zeroed(mut _0: usize) -> *mut u8 {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _3: usize;
    let mut _4: usize;
    _3 = f527_checked_size(_0);
    _4 = align_of::<u8>();
    _2 = f528_allocate_zeros(_3, _4);
    _1 = _2;
    return _1;
}

/// `alloc::vec::impl-Vec-T::from_parts<u8>`
pub unsafe fn f518_from_parts(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> T49_Vec {
    let mut _3: T49_Vec;
    let mut _4: T50_Header;
    let mut _5: T11_Global;
    _4 = T50_Header { f0: _0, f1: _2, f2: _1 };
    _5 = T11_Global {  };
    _3 = T49_Vec { f0: _4, f1: _5 };
    return _3;
}

/// `alloc::vec::buffer::make_room<core::slot::Slot<u8>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f519_make_room(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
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
        _8 = size_of::<T100_Slot>();
        _7 = f487_larger_capacity(_3, _4, _2, _8);
        _10 = rt::non_null(_0.cast::<*mut u8>().read());
        _9 = f529_grow_to(_1, _10, _4, _7);
        _0.cast::<*mut u8>().write(_9);
        _0.wrapping_add(rt::pick(4, 8)).cast::<usize>().write(_7);
    }
    return ();
}

/// `core::slice::from_raw_parts_mut<core::slot::Slot<u8>>`
#[inline]
pub unsafe fn f520_from_raw_parts_mut(mut _0: *mut u8, mut _1: usize) -> T94_MutSlice {
    let mut _2: T94_MutSlice;
    let mut _3: T94_MutSlice;
    let mut _4: usize;
    let mut _5: T94_MutSlice;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _9: usize;
    _4 = size_of::<[T100_Slot; 0]>();
    _6 = _0;
    _5 = T94_MutSlice { f0: _6, f1: _1 };
    _9 = _5.f1;
    _7 = _5.f0;
    _3 = T94_MutSlice { f0: _7, f1: _9 };
    _9 = _3.f1;
    _7 = _3.f0;
    _2 = T94_MutSlice { f0: _7, f1: _9 };
    return _2;
}

/// `core::slice::element<core::slot::Slot<u8>>`
#[inline]
pub unsafe fn f521_element(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: *mut u8;
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T100_Slot>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _8 = _3.with_addr(_4);
    _2 = _8;
    return _2;
}

/// `alloc::vec::slots::impl-Vec-Slot-T-A-2::set_slot_count<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f522_set_slot_count(mut _0: *mut u8, mut _1: usize) -> () {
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

/// `core::cmp::blocks::start_alike<u8, impl core::cmp::scalars::impl-Scalar-for-u8>`
#[inline]
pub unsafe fn f523_start_alike(mut _0: T1_RefSlice, mut _1: T1_RefSlice) -> bool {
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: bool;
    let mut _5: bool;
    let mut _6: bool;
    let mut _7: *mut u8;
    let mut _8: usize;
    let mut _9: *mut u8;
    let mut _10: usize;
    let mut _11: *mut u8;
    let mut _12: usize;
    let mut _13: *mut u8;
    let mut _14: usize;
    let mut _15: *mut u8;
    let mut _16: usize;
    let mut _17: *mut u8;
    let mut _18: usize;
    let mut _19: *mut u8;
    let mut _20: usize;
    let mut _21: *mut u8;
    let mut _22: usize;
    let mut _23: *mut u8;
    let mut _25: usize;
    let mut _29: *mut u8;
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
            _3 = f525_same(_7, _9);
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
            _4 = f525_same(_11, _13);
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
            _5 = f525_same(_15, _17);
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
            _6 = f525_same(_19, _21);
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
#[inline]
pub unsafe fn f524_pass_equal(mut _0: T1_RefSlice, mut _1: T1_RefSlice, mut _2: bool) -> T111_generated_5515cc7a453fbe40 {
    let mut _3: T111_generated_5515cc7a453fbe40;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: bool;
    let mut _8: T107_generated_5515cc7a453fbe40;
    let mut _9: usize;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: T111_generated_5515cc7a453fbe40;
    let mut _14: bool;
    let mut _15: bool;
    let mut _16: bool;
    let mut _17: usize;
    let mut _18: usize;
    let mut _19: usize;
    let mut _20: bool;
    let mut _21: bool;
    let mut _22: usize;
    let mut _23: bool;
    let mut _24: bool;
    let mut _25: T1_RefSlice;
    let mut _26: T1_RefSlice;
    let mut _27: usize;
    let mut _28: usize;
    let mut _29: bool;
    let mut _30: T111_generated_5515cc7a453fbe40;
    let mut _31: usize;
    let mut _32: usize;
    let mut _33: bool;
    let mut _34: T1_RefSlice;
    let mut _35: T1_RefSlice;
    let mut _36: usize;
    let mut _37: T111_generated_5515cc7a453fbe40;
    let mut _38: *mut u8;
    let mut _40: usize;
    _10 = f94_len(_0);
    _11 = f94_len(_1);
    _9 = f136_min(_10, _11);
    _12 = f530_block_len();
    _8 = T107_generated_5515cc7a453fbe40 { f0: _9, f1: _12 };
    _4 = _8.f0;
    _5 = _8.f1;
    _15 = f531_is_word();
    _14 = !_15;
    _13 = T111_generated_5515cc7a453fbe40 { f0: 0usize, f1: _14 };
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
                        _24 = f532_any_differs(_25, _26, _27, _28);
                        _23 = !_24;
                        if _23 {
                            _6 = rt::Int::add(_6, _5);
                            continue 'l1;
                        }
                        _29 = !_2;
                        if _29 {
                            _30 = T111_generated_5515cc7a453fbe40 { f0: _6, f1: true };
                            return _30;
                        }
                        _7 = false;
                        break 'b2;
                    }
                }
                _31 = _6;
                _32 = rt::Int::sub(_4, 16usize);
                _19 = f136_min(_31, _32);
                _40 = _0.f1;
                _38 = _0.f0;
                _34 = T1_RefSlice { f0: _38, f1: _40 };
                _40 = _1.f1;
                _38 = _1.f0;
                _35 = T1_RefSlice { f0: _38, f1: _40 };
                _36 = rt::Int::add(_19, 16usize);
                _33 = f532_any_differs(_34, _35, _19, _36);
                if _33 {
                    _37 = T111_generated_5515cc7a453fbe40 { f0: _6, f1: true };
                    return _37;
                }
                _6 = rt::Int::add(_19, 16usize);
            } else {
                break 'b0;
            }
        }
    }
    _3 = T111_generated_5515cc7a453fbe40 { f0: _6, f1: false };
    return _3;
}

/// `core::cmp::scalars::impl-Scalar-for-u8::same`
#[inline]
pub unsafe fn f525_same(mut _0: *mut u8, mut _1: *mut u8) -> bool {
    let mut _2: bool;
    let mut _3: u8;
    let mut _4: u8;
    _3 = _0.read();
    _4 = _1.read();
    _2 = _3 == _4;
    return _2;
}

/// `core::slice::impl-MutSlice-a-T::split_at_mut<core::slot::Slot<slab::arena::GroupId>>`
#[inline]
pub unsafe fn f526_split_at_mut(mut _0: T92_MutSlice, mut _1: usize) -> T112_generated_5515cc7a453fbe40 {
    let mut _2: T112_generated_5515cc7a453fbe40;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: T92_MutSlice;
    let mut _7: T92_MutSlice;
    let mut _8: T92_MutSlice;
    let mut _9: T92_MutSlice;
    let mut _10: *mut u8;
    let mut _11: usize;
    let mut _12: *mut u8;
    let mut _14: usize;
    _3 = _0.f0;
    _4 = _0.f1;
    _5 = f533_element(_3, _1);
    _7 = T92_MutSlice { f0: _3, f1: _1 };
    _14 = _7.f1;
    _12 = _7.f0;
    _6 = T92_MutSlice { f0: _12, f1: _14 };
    _10 = _5;
    _11 = rt::Int::sub(_4, _1);
    _9 = T92_MutSlice { f0: _10, f1: _11 };
    _14 = _9.f1;
    _12 = _9.f0;
    _8 = T92_MutSlice { f0: _12, f1: _14 };
    _2 = T112_generated_5515cc7a453fbe40 { f0: _6, f1: _8 };
    return _2;
}

/// `alloc::alloc::checked_size<u8>`
pub unsafe fn f527_checked_size(mut _0: usize) -> usize {
    let mut _1: usize;
    let mut _2: bool;
    let mut _3: usize;
    let mut _4: T84_generated_7f443bcd057b90f4;
    let mut _5: usize;
    _3 = f534_max_count();
    _2 = _0 > _3;
    if _2 {
        _4 = f431_out_of_memory();
        rt::unreachable();
    }
    _5 = size_of::<u8>();
    _1 = rt::Int::mul(_0, _5);
    return _1;
}

/// `alloc::alloc::allocate_zeros`
#[inline]
pub unsafe fn f528_allocate_zeros(mut _0: usize, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T97_Result;
    let mut _6: *mut u8;
    let mut _7: T84_generated_7f443bcd057b90f4;
    let mut _11: u32;
    _4 = S3_LEDGER.get();
    _3 = _4;
    _5 = f535_take_zeroed(_0, _1);
    _11 = rt::Enum::variant_of(&_5);
    match _11 as u32 {
        0 => {
            _6 = rt::field::<_, *mut u8>(&_5, 0, rt::pick(4, 8));
            _2 = _6;
        }
        1 => {
            _7 = f431_out_of_memory();
            rt::unreachable();
        }
        _ => {
            rt::unreachable();
        }
    }
    return _2;
}

/// `alloc::vec::buffer::grow_to<core::slot::Slot<u8>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f529_grow_to(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> *mut u8 {
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: T11_Global;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _14: T11_Global;
    _5 = size_of::<T100_Slot>();
    _6 = align_of::<T100_Slot>();
    {
        let mut storage = core::mem::MaybeUninit::<T11_Global>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        _9 = _0;
        _10 = _9.cast::<T11_Global>().read();
        _7.cast::<T11_Global>().write(_10);
        _11 = _7;
        _12 = _1;
        _8 = f363_resize_or_abort(_11, _12, _2, _3, _5, _6);
        _14 = _7.cast::<T11_Global>().read();
        _0.cast::<T11_Global>().write(_14);
        _13 = ();
        _4 = _8;
    }
    return _4;
}

/// `core::cmp::blocks::block_len<u8>`
#[inline]
pub unsafe fn f530_block_len() -> usize {
    let mut _0: usize;
    let mut _1: usize;
    let mut _2: usize;
    _1 = f536_size();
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
#[inline]
pub unsafe fn f531_is_word() -> bool {
    let mut _0: bool;
    let mut _1: usize;
    _1 = f536_size();
    _0 = _1 == 8usize;
    return _0;
}

/// `core::cmp::blocks::any_differs<u8, impl core::cmp::scalars::impl-Scalar-for-u8>`
#[inline]
pub unsafe fn f532_any_differs(mut _0: T1_RefSlice, mut _1: T1_RefSlice, mut _2: usize, mut _3: usize) -> bool {
    let mut _4: bool;
    let mut _5: bool;
    let mut _6: usize;
    let mut _7: T1_RefSlice;
    let mut _8: T1_RefSlice;
    let mut _9: usize;
    let mut _10: usize;
    let mut _11: u64;
    let mut _12: T47_generated_5515cc7a453fbe40;
    let mut _13: T1_RefSlice;
    let mut _14: T47_generated_5515cc7a453fbe40;
    let mut _15: T47_generated_5515cc7a453fbe40;
    let mut _16: T1_RefSlice;
    let mut _17: T113_generated_2ddfb47c19085556;
    let mut _18: usize;
    let mut _19: usize;
    let mut _20: bool;
    let mut _21: bool;
    let mut _22: bool;
    let mut _23: *mut u8;
    let mut _24: usize;
    let mut _25: *mut u8;
    let mut _26: usize;
    let mut _27: u64;
    let mut _28: bool;
    let mut _29: *mut u8;
    let mut _31: usize;
    let mut _35: *mut u8;
    _5 = f531_is_word();
    if _5 {
        _6 = 0usize;
    } else {
        _6 = _2;
    }
    _14 = f117_split_at(_0, _6);
    _13 = _14.f1;
    _15 = f117_split_at(_1, _6);
    _16 = _15.f1;
    _12 = T47_generated_5515cc7a453fbe40 { f0: _13, f1: _16 };
    _7 = _12.f0;
    _8 = _12.f1;
    _18 = rt::Int::sub(_2, _6);
    _19 = rt::Int::sub(_3, _6);
    _17 = T113_generated_2ddfb47c19085556 { f0: _18, f1: _19, f2: 0u64 };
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
                _22 = f525_same(_23, _25);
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
#[inline]
pub unsafe fn f533_element(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: *mut u8;
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T91_Slot>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _8 = _3.with_addr(_4);
    _2 = _8;
    return _2;
}

/// `alloc::alloc::max_count<u8>`
#[inline]
pub unsafe fn f534_max_count() -> usize {
    let mut _0: usize;
    let mut _1: usize;
    let mut _2: usize;
    let mut _3: usize;
    let mut _4: bool;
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
#[inline]
pub unsafe fn f535_take_zeroed(mut _0: usize, mut _1: usize) -> T97_Result {
    let mut _2: T97_Result;
    let mut _3: bool;
    let mut _4: T97_Result;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    _3 = _0 == 0usize;
    if _3 {
        _6 = core::ptr::without_provenance_mut::<u8>(0usize);
        _5 = _6.with_addr(_1);
        _4 = T97_Result::v0(_5);
        return _4;
    }
    _2 = f537_extern_allocate_zeroed(_0, _1);
    return _2;
}

/// `core::cmp::blocks::size<u8>`
#[inline]
pub unsafe fn f536_size() -> usize {
    let mut _0: usize;
    _0 = size_of::<u8>();
    return _0;
}

/// `global::extern-allocate_zeroed`
#[inline(always)]
pub unsafe fn f537_extern_allocate_zeroed(a: usize, b: usize, ) -> T97_Result {
    let block = rt::allocate(a, b, true);
    if block.is_null() { T97_Result::v1(rt::zeroed()) } else { T97_Result::v0(block) }
}

