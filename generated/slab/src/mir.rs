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

/// `core::option::Option<slab::arena::GroupId>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T2_Option(rt::Blob<{ 8 }, { 3 }>);
const _: () = { rt::check_layout::<T2_Option>(24, 8); };

impl T2_Option {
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

impl rt::Enum for T2_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        match rt::tag(start, 0, 8) { 0 => 0, 1 => 1, _ => rt::unreachable() }
    }
}

/// `core::option::Option<core::slice::RefSlice<u8>>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T3_Option(rt::Blob<{ rt::pick(4, 8) }, { 2 }>);
const _: () = { rt::check_layout::<T3_Option>(rt::pick(8, 16), rt::pick(4, 8)); };

impl T3_Option {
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

impl rt::Enum for T3_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 4) { 0 => 0, _ => 1 } } else { match rt::tag(start, 0, 8) { 0 => 0, _ => 1 } }
    }
}

/// `slab::cache::Frame`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T5_Frame {
    pub f0: u32,
    pub f1: u32,
}
const _: () = { rt::check_layout::<T5_Frame>(8, 4); assert!(core::mem::offset_of!(T5_Frame, f0) == 0); assert!(core::mem::offset_of!(T5_Frame, f1) == 4); };

/// `core::option::Option<slab::cache::Frame>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T4_Option(rt::Blob<{ 4 }, { 3 }>);
const _: () = { rt::check_layout::<T4_Option>(12, 4); };

impl T4_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 4, 0);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T5_Frame) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 4, f0); rt::put_tag(start, 0, 4, 1);
        it
    }

}

impl rt::Enum for T4_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        match rt::tag(start, 0, 4) { 0 => 0, 1 => 1, _ => rt::unreachable() }
    }
}

/// `alloc::vec::Header<slab::store::Slab>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T9_Header {
    pub f0: *mut u8,
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T9_Header>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T9_Header, f0) == 0); assert!(core::mem::offset_of!(T9_Header, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T9_Header, f2) == rt::pick(8, 16)); };

/// `alloc::alloc::Global`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T10_Global {
}
const _: () = { rt::check_layout::<T10_Global>(0, 1); };

/// `alloc::vec::Vec<slab::store::Slab, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T8_Vec {
    pub f0: T9_Header,
    pub f1: T10_Global,
}
const _: () = { rt::check_layout::<T8_Vec>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T8_Vec, f0) == 0); assert!(core::mem::offset_of!(T8_Vec, f1) == rt::pick(12, 24)); };

/// `alloc::vec::Header<u32>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T12_Header {
    pub f0: *mut u8,
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T12_Header>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T12_Header, f0) == 0); assert!(core::mem::offset_of!(T12_Header, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T12_Header, f2) == rt::pick(8, 16)); };

/// `alloc::vec::Vec<u32, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T11_Vec {
    pub f0: T12_Header,
    pub f1: T10_Global,
}
const _: () = { rt::check_layout::<T11_Vec>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T11_Vec, f0) == 0); assert!(core::mem::offset_of!(T11_Vec, f1) == rt::pick(12, 24)); };

/// `core::option::Option<u32>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T13_Option(rt::Blob<{ 4 }, { 2 }>);
const _: () = { rt::check_layout::<T13_Option>(8, 4); };

impl T13_Option {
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

impl rt::Enum for T13_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        match rt::tag(start, 0, 4) { 0 => 0, 1 => 1, _ => rt::unreachable() }
    }
}

/// `slab::store::StreamSlab`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T7_StreamSlab {
    pub f0: T8_Vec,
    pub f1: T11_Vec,
    pub f2: T13_Option,
    pub f3: T13_Option,
    pub f4: u32,
    pub f5: u32,
}
const _: () = { rt::check_layout::<T7_StreamSlab>(rt::pick(48, 72), rt::pick(4, 8)); assert!(core::mem::offset_of!(T7_StreamSlab, f0) == 0); assert!(core::mem::offset_of!(T7_StreamSlab, f1) == rt::pick(12, 24)); assert!(core::mem::offset_of!(T7_StreamSlab, f2) == rt::pick(24, 48)); assert!(core::mem::offset_of!(T7_StreamSlab, f3) == rt::pick(32, 56)); assert!(core::mem::offset_of!(T7_StreamSlab, f4) == rt::pick(40, 64)); assert!(core::mem::offset_of!(T7_StreamSlab, f5) == rt::pick(44, 68)); };

/// `alloc::vec::Header<slab::arena::Group>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T16_Header {
    pub f0: *mut u8,
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T16_Header>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T16_Header, f0) == 0); assert!(core::mem::offset_of!(T16_Header, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T16_Header, f2) == rt::pick(8, 16)); };

/// `alloc::vec::Vec<slab::arena::Group, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T15_Vec {
    pub f0: T16_Header,
    pub f1: T10_Global,
}
const _: () = { rt::check_layout::<T15_Vec>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T15_Vec, f0) == 0); assert!(core::mem::offset_of!(T15_Vec, f1) == rt::pick(12, 24)); };

/// `slab::policy::Pool`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T17_Pool {
    pub f3: u128,
    pub f0: u64,
    pub f1: u64,
    pub f2: u64,
    pub f4: u64,
    pub f5: u64,
}
const _: () = { rt::check_layout::<T17_Pool>(64, 16); assert!(core::mem::offset_of!(T17_Pool, f3) == 0); assert!(core::mem::offset_of!(T17_Pool, f0) == 16); assert!(core::mem::offset_of!(T17_Pool, f1) == 24); assert!(core::mem::offset_of!(T17_Pool, f2) == 32); assert!(core::mem::offset_of!(T17_Pool, f4) == 40); assert!(core::mem::offset_of!(T17_Pool, f5) == 48); };

/// `slab::arena::Arena`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T14_Arena {
    pub f0: T15_Vec,
    pub f1: T11_Vec,
    pub f2: T17_Pool,
    pub f3: u64,
}
const _: () = { rt::check_layout::<T14_Arena>(rt::pick(112, 128), 16); assert!(core::mem::offset_of!(T14_Arena, f0) == 0); assert!(core::mem::offset_of!(T14_Arena, f1) == rt::pick(12, 24)); assert!(core::mem::offset_of!(T14_Arena, f2) == rt::pick(32, 48)); assert!(core::mem::offset_of!(T14_Arena, f3) == rt::pick(96, 112)); };

/// `alloc::vec::Header<slab::cache::Track>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T19_Header {
    pub f0: *mut u8,
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T19_Header>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T19_Header, f0) == 0); assert!(core::mem::offset_of!(T19_Header, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T19_Header, f2) == rt::pick(8, 16)); };

/// `alloc::vec::Vec<slab::cache::Track, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T18_Vec {
    pub f0: T19_Header,
    pub f1: T10_Global,
}
const _: () = { rt::check_layout::<T18_Vec>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T18_Vec, f0) == 0); assert!(core::mem::offset_of!(T18_Vec, f1) == rt::pick(12, 24)); };

/// `slab::cache::Cache`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T6_Cache {
    pub f0: T7_StreamSlab,
    pub f1: T14_Arena,
    pub f2: T18_Vec,
    pub f3: u32,
}
const _: () = { rt::check_layout::<T6_Cache>(rt::pick(176, 240), 16); assert!(core::mem::offset_of!(T6_Cache, f0) == 0); assert!(core::mem::offset_of!(T6_Cache, f1) == rt::pick(48, 80)); assert!(core::mem::offset_of!(T6_Cache, f2) == rt::pick(160, 208)); assert!(core::mem::offset_of!(T6_Cache, f3) == rt::pick(172, 232)); };

/// `slab::store::SliceRef`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T21_SliceRef {
    pub f0: u32,
    pub f1: u32,
    pub f2: u32,
}
const _: () = { rt::check_layout::<T21_SliceRef>(12, 4); assert!(core::mem::offset_of!(T21_SliceRef, f0) == 0); assert!(core::mem::offset_of!(T21_SliceRef, f1) == 4); assert!(core::mem::offset_of!(T21_SliceRef, f2) == 8); };

/// `core::option::Option<slab::store::SliceRef>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T20_Option(rt::Blob<{ 4 }, { 4 }>);
const _: () = { rt::check_layout::<T20_Option>(16, 4); };

impl T20_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 4, 0);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T21_SliceRef) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 4, f0); rt::put_tag(start, 0, 4, 1);
        it
    }

}

impl rt::Enum for T20_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        match rt::tag(start, 0, 4) { 0 => 0, 1 => 1, _ => rt::unreachable() }
    }
}

/// `core::slice::MutSlice<u8>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T23_MutSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T23_MutSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T23_MutSlice, f0) == 0); assert!(core::mem::offset_of!(T23_MutSlice, f1) == rt::pick(4, 8)); };

/// `core::option::Option<core::slice::MutSlice<u8>>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T22_Option(rt::Blob<{ rt::pick(4, 8) }, { 2 }>);
const _: () = { rt::check_layout::<T22_Option>(rt::pick(8, 16), rt::pick(4, 8)); };

impl T22_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put_tag(start, 0, 4, 0); } else { rt::put_tag(start, 0, 8, 0); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T23_MutSlice) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T22_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 4) { 0 => 0, _ => 1 } } else { match rt::tag(start, 0, 8) { 0 => 0, _ => 1 } }
    }
}

/// `slab::cache::Written`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T24_Written {
    pub f1: u64,
    pub f0: u32,
}
const _: () = { rt::check_layout::<T24_Written>(16, 8); assert!(core::mem::offset_of!(T24_Written, f1) == 0); assert!(core::mem::offset_of!(T24_Written, f0) == 8); };

/// `core::option::Option<non_null>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T25_Option(rt::Blob<{ rt::pick(4, 8) }, { 1 }>);
const _: () = { rt::check_layout::<T25_Option>(rt::pick(4, 8), rt::pick(4, 8)); };

impl T25_Option {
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

impl rt::Enum for T25_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 4) { 0 => 0, _ => 1 } } else { match rt::tag(start, 0, 8) { 0 => 0, _ => 1 } }
    }
}

/// `slab::arena::Meta`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T26_Meta {
    pub f4: u64,
    pub f5: u64,
    pub f0: u32,
    pub f3: u32,
    pub f1: bool,
    pub f2: bool,
}
const _: () = { rt::check_layout::<T26_Meta>(32, 8); assert!(core::mem::offset_of!(T26_Meta, f4) == 0); assert!(core::mem::offset_of!(T26_Meta, f5) == 8); assert!(core::mem::offset_of!(T26_Meta, f0) == 16); assert!(core::mem::offset_of!(T26_Meta, f3) == 20); assert!(core::mem::offset_of!(T26_Meta, f1) == 24); assert!(core::mem::offset_of!(T26_Meta, f2) == 25); };

/// `core::slice::RefSlice<slab::cache::Track>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T27_RefSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T27_RefSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T27_RefSlice, f0) == 0); assert!(core::mem::offset_of!(T27_RefSlice, f1) == rt::pick(4, 8)); };

/// `core::slice::MutSlice<slab::cache::Track>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T28_MutSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T28_MutSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T28_MutSlice, f0) == 0); assert!(core::mem::offset_of!(T28_MutSlice, f1) == rt::pick(4, 8)); };

/// `core::option::Option<slab::arena::Meta>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T29_Option(rt::Blob<{ 8 }, { 4 }>);
const _: () = { rt::check_layout::<T29_Option>(32, 8); };

impl T29_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 25, 1, 2);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T26_Meta) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T29_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        match rt::tag(start, 25, 1) { 2 => 0, _ => 1 }
    }
}

/// `core::slice::RefSlice<slab::store::SliceRef>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T30_RefSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T30_RefSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T30_RefSlice, f0) == 0); assert!(core::mem::offset_of!(T30_RefSlice, f1) == rt::pick(4, 8)); };

/// `alloc::vec::block::Slots<slab::arena::GroupId>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T32_Slots {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T32_Slots>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T32_Slots, f0) == 0); assert!(core::mem::offset_of!(T32_Slots, f1) == rt::pick(4, 8)); };

/// `std::collections::vec_deque::VecDeque<slab::arena::GroupId>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T31_VecDeque {
    pub f0: T32_Slots,
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T31_VecDeque>(rt::pick(16, 32), rt::pick(4, 8)); assert!(core::mem::offset_of!(T31_VecDeque, f0) == 0); assert!(core::mem::offset_of!(T31_VecDeque, f1) == rt::pick(8, 16)); assert!(core::mem::offset_of!(T31_VecDeque, f2) == rt::pick(12, 24)); };

/// `core::str::parse::IntErrorKind`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T35_IntErrorKind(rt::Blob<{ 1 }, { 1 }>);
const _: () = { rt::check_layout::<T35_IntErrorKind>(1, 1); };

impl T35_IntErrorKind {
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

impl rt::Enum for T35_IntErrorKind {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        match rt::tag(start, 0, 1) { 0 => 0, 1 => 1, 2 => 2, 3 => 3, 4 => 4, _ => rt::unreachable() }
    }
}

/// `core::num::TryFromIntError`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T34_TryFromIntError {
    pub f0: T35_IntErrorKind,
}
const _: () = { rt::check_layout::<T34_TryFromIntError>(1, 1); assert!(core::mem::offset_of!(T34_TryFromIntError, f0) == 0); };

/// `core::result::Result<u32, core::num::TryFromIntError>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T33_Result(rt::Blob<{ 4 }, { 2 }>);
const _: () = { rt::check_layout::<T33_Result>(8, 4); };

impl T33_Result {
    #[inline(always)]
    pub const unsafe fn v0(f0: u32) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 4, f0); rt::put_tag(start, 0, 1, 0);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T34_TryFromIntError) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 1, f0); rt::put_tag(start, 0, 1, 1);
        it
    }

}

impl rt::Enum for T33_Result {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        match rt::tag(start, 0, 1) { 0 => 0, 1 => 1, _ => rt::unreachable() }
    }
}

/// `core::slice::RefSlice<u32>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T36_RefSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T36_RefSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T36_RefSlice, f0) == 0); assert!(core::mem::offset_of!(T36_RefSlice, f1) == rt::pick(4, 8)); };

/// `slab::cache::Track`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T37_Track {
    pub f0: bool,
    pub f1: T2_Option,
    pub f2: T31_VecDeque,
    pub f3: u64,
    pub f4: u64,
}
const _: () = { rt::check_layout::<T37_Track>(rt::pick(64, 80), 8); assert!(core::mem::offset_of!(T37_Track, f0) == 0); assert!(core::mem::offset_of!(T37_Track, f1) == 8); assert!(core::mem::offset_of!(T37_Track, f2) == 32); assert!(core::mem::offset_of!(T37_Track, f3) == rt::pick(48, 64)); assert!(core::mem::offset_of!(T37_Track, f4) == rt::pick(56, 72)); };

/// `core::option::Option<u64>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T38_Option(rt::Blob<{ 8 }, { 2 }>);
const _: () = { rt::check_layout::<T38_Option>(16, 8); };

impl T38_Option {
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

impl rt::Enum for T38_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        match rt::tag(start, 0, 8) { 0 => 0, 1 => 1, _ => rt::unreachable() }
    }
}

/// `slab::cache::Payment`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T39_Payment {
    pub f0: u64,
    pub f1: u64,
}
const _: () = { rt::check_layout::<T39_Payment>(16, 8); assert!(core::mem::offset_of!(T39_Payment, f0) == 0); assert!(core::mem::offset_of!(T39_Payment, f1) == 8); };

/// `slab::store::Lane`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T40_Lane(rt::Blob<{ 1 }, { 1 }>);
const _: () = { rt::check_layout::<T40_Lane>(1, 1); };

impl T40_Lane {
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

impl rt::Enum for T40_Lane {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        match rt::tag(start, 0, 1) { 0 => 0, 1 => 1, _ => rt::unreachable() }
    }
}

/// `core::slice::MutSlice<slab::store::Slab>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T41_MutSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T41_MutSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T41_MutSlice, f0) == 0); assert!(core::mem::offset_of!(T41_MutSlice, f1) == rt::pick(4, 8)); };

/// `generated_5515cc7a453fbe40<core::slice::RefSlice<u8>, core::slice::RefSlice<u8>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T42_generated_5515cc7a453fbe40 {
    pub f0: T1_RefSlice,
    pub f1: T1_RefSlice,
}
const _: () = { rt::check_layout::<T42_generated_5515cc7a453fbe40>(rt::pick(16, 32), rt::pick(4, 8)); assert!(core::mem::offset_of!(T42_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T42_generated_5515cc7a453fbe40, f1) == rt::pick(8, 16)); };

/// `core::slice::RefSlice<slab::store::Slab>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T43_RefSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T43_RefSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T43_RefSlice, f0) == 0); assert!(core::mem::offset_of!(T43_RefSlice, f1) == rt::pick(4, 8)); };

/// `alloc::vec::Header<u8>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T46_Header {
    pub f0: *mut u8,
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T46_Header>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T46_Header, f0) == 0); assert!(core::mem::offset_of!(T46_Header, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T46_Header, f2) == rt::pick(8, 16)); };

/// `alloc::vec::Vec<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T45_Vec {
    pub f0: T46_Header,
    pub f1: T10_Global,
}
const _: () = { rt::check_layout::<T45_Vec>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T45_Vec, f0) == 0); assert!(core::mem::offset_of!(T45_Vec, f1) == rt::pick(12, 24)); };

/// `slab::store::Slab`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T44_Slab {
    pub f0: T45_Vec,
    pub f1: usize,
    pub f2: u32,
}
const _: () = { rt::check_layout::<T44_Slab>(rt::pick(20, 40), rt::pick(4, 8)); assert!(core::mem::offset_of!(T44_Slab, f0) == 0); assert!(core::mem::offset_of!(T44_Slab, f1) == rt::pick(12, 24)); assert!(core::mem::offset_of!(T44_Slab, f2) == rt::pick(16, 32)); };

/// `generated_5515cc7a453fbe40<core::slice::MutSlice<u8>, core::slice::MutSlice<u8>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T47_generated_5515cc7a453fbe40 {
    pub f0: T23_MutSlice,
    pub f1: T23_MutSlice,
}
const _: () = { rt::check_layout::<T47_generated_5515cc7a453fbe40>(rt::pick(16, 32), rt::pick(4, 8)); assert!(core::mem::offset_of!(T47_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T47_generated_5515cc7a453fbe40, f1) == rt::pick(8, 16)); };

/// `core::option::Option<slab::store::Slab>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T48_Option(rt::Blob<{ rt::pick(4, 8) }, { 5 }>);
const _: () = { rt::check_layout::<T48_Option>(rt::pick(20, 40), rt::pick(4, 8)); };

impl T48_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put_tag(start, 0, 4, 0); } else { rt::put_tag(start, 0, 8, 0); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T44_Slab) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T48_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 4) { 0 => 0, _ => 1 } } else { match rt::tag(start, 0, 8) { 0 => 0, _ => 1 } }
    }
}

/// `alloc::vec::Header<slab::cases::Written>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T50_Header {
    pub f0: *mut u8,
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T50_Header>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T50_Header, f0) == 0); assert!(core::mem::offset_of!(T50_Header, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T50_Header, f2) == rt::pick(8, 16)); };

/// `alloc::vec::Vec<slab::cases::Written, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T49_Vec {
    pub f0: T50_Header,
    pub f1: T10_Global,
}
const _: () = { rt::check_layout::<T49_Vec>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T49_Vec, f0) == 0); assert!(core::mem::offset_of!(T49_Vec, f1) == rt::pick(12, 24)); };

/// `core::slice::iter::Iter<u8>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T51_Iter {
    pub f0: T1_RefSlice,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T51_Iter>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T51_Iter, f0) == 0); assert!(core::mem::offset_of!(T51_Iter, f1) == rt::pick(8, 16)); };

/// `slab::cases::Written`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T52_Written {
    pub f0: T0_GroupId,
    pub f1: T45_Vec,
    pub f2: u32,
}
const _: () = { rt::check_layout::<T52_Written>(rt::pick(32, 48), 8); assert!(core::mem::offset_of!(T52_Written, f0) == 0); assert!(core::mem::offset_of!(T52_Written, f1) == 16); assert!(core::mem::offset_of!(T52_Written, f2) == rt::pick(28, 40)); };

/// `core::panicking::Location`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T53_Location(rt::Blob<{ 8 }, { 2 }>);
const _: () = { rt::check_layout::<T53_Location>(16, 8); };

impl T53_Location {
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

impl rt::Enum for T53_Location {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 4) { 0 => 0, 1 => 1, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8) { 0 => 0, _ => 1 } }
    }
}

/// `core::slice::RefSlice<slab::cases::Written>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T55_RefSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T55_RefSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T55_RefSlice, f0) == 0); assert!(core::mem::offset_of!(T55_RefSlice, f1) == rt::pick(4, 8)); };

/// `core::slice::iter::Iter<slab::cases::Written>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T54_Iter {
    pub f0: T55_RefSlice,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T54_Iter>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T54_Iter, f0) == 0); assert!(core::mem::offset_of!(T54_Iter, f1) == rt::pick(8, 16)); };

/// `core::slice::MutSlice<slab::cases::Written>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T56_MutSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T56_MutSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T56_MutSlice, f0) == 0); assert!(core::mem::offset_of!(T56_MutSlice, f1) == rt::pick(4, 8)); };

/// `core::option::Option<bool>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T57_Option(rt::Blob<{ 1 }, { 1 }>);
const _: () = { rt::check_layout::<T57_Option>(1, 1); };

impl T57_Option {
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

impl rt::Enum for T57_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        match rt::tag(start, 0, 1) { 2 => 0, _ => 1 }
    }
}

/// `alloc::vec::Header<slab::cases::Held>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T59_Header {
    pub f0: *mut u8,
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T59_Header>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T59_Header, f0) == 0); assert!(core::mem::offset_of!(T59_Header, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T59_Header, f2) == rt::pick(8, 16)); };

/// `alloc::vec::Vec<slab::cases::Held, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T58_Vec {
    pub f0: T59_Header,
    pub f1: T10_Global,
}
const _: () = { rt::check_layout::<T58_Vec>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T58_Vec, f0) == 0); assert!(core::mem::offset_of!(T58_Vec, f1) == rt::pick(12, 24)); };

/// `slab::cases::Held`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T60_Held {
    pub f0: T21_SliceRef,
    pub f1: T45_Vec,
}
const _: () = { rt::check_layout::<T60_Held>(rt::pick(24, 40), rt::pick(4, 8)); assert!(core::mem::offset_of!(T60_Held, f0) == 0); assert!(core::mem::offset_of!(T60_Held, f1) == rt::pick(12, 16)); };

/// `core::slice::RefSlice<slab::cases::Held>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T62_RefSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T62_RefSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T62_RefSlice, f0) == 0); assert!(core::mem::offset_of!(T62_RefSlice, f1) == rt::pick(4, 8)); };

/// `core::slice::iter::Iter<slab::cases::Held>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T61_Iter {
    pub f0: T62_RefSlice,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T61_Iter>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T61_Iter, f0) == 0); assert!(core::mem::offset_of!(T61_Iter, f1) == rt::pick(8, 16)); };

/// `core::slice::MutSlice<slab::cases::Held>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T63_MutSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T63_MutSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T63_MutSlice, f0) == 0); assert!(core::mem::offset_of!(T63_MutSlice, f1) == rt::pick(4, 8)); };

/// `core::slice::MutSlice<slab::arena::Group>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T64_MutSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T64_MutSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T64_MutSlice, f0) == 0); assert!(core::mem::offset_of!(T64_MutSlice, f1) == rt::pick(4, 8)); };

/// `alloc::vec::Header<slab::store::SliceRef>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T68_Header {
    pub f0: *mut u8,
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T68_Header>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T68_Header, f0) == 0); assert!(core::mem::offset_of!(T68_Header, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T68_Header, f2) == rt::pick(8, 16)); };

/// `alloc::vec::Vec<slab::store::SliceRef, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T67_Vec {
    pub f0: T68_Header,
    pub f1: T10_Global,
}
const _: () = { rt::check_layout::<T67_Vec>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T67_Vec, f0) == 0); assert!(core::mem::offset_of!(T67_Vec, f1) == rt::pick(12, 24)); };

/// `slab::arena::Frames`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T66_Frames {
    pub f0: T67_Vec,
    pub f1: T11_Vec,
}
const _: () = { rt::check_layout::<T66_Frames>(rt::pick(24, 48), rt::pick(4, 8)); assert!(core::mem::offset_of!(T66_Frames, f0) == 0); assert!(core::mem::offset_of!(T66_Frames, f1) == rt::pick(12, 24)); };

/// `slab::arena::Group`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T65_Group {
    pub f0: u64,
    pub f1: bool,
    pub f2: T26_Meta,
    pub f3: T66_Frames,
}
const _: () = { rt::check_layout::<T65_Group>(rt::pick(72, 96), 8); assert!(core::mem::offset_of!(T65_Group, f0) == 0); assert!(core::mem::offset_of!(T65_Group, f1) == 8); assert!(core::mem::offset_of!(T65_Group, f2) == 16); assert!(core::mem::offset_of!(T65_Group, f3) == 48); };

/// `slab::policy::Weight`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T69_Weight {
    pub f0: u64,
    pub f1: u64,
    pub f2: u64,
    pub f3: u64,
}
const _: () = { rt::check_layout::<T69_Weight>(32, 8); assert!(core::mem::offset_of!(T69_Weight, f0) == 0); assert!(core::mem::offset_of!(T69_Weight, f1) == 8); assert!(core::mem::offset_of!(T69_Weight, f2) == 16); assert!(core::mem::offset_of!(T69_Weight, f3) == 24); };

/// `core::slice::RefSlice<slab::arena::Group>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T70_RefSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T70_RefSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T70_RefSlice, f0) == 0); assert!(core::mem::offset_of!(T70_RefSlice, f1) == rt::pick(4, 8)); };

/// `slab::arena::Taken`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T71_Taken {
    pub f0: u64,
    pub f1: T67_Vec,
}
const _: () = { rt::check_layout::<T71_Taken>(rt::pick(24, 32), 8); assert!(core::mem::offset_of!(T71_Taken, f0) == 0); assert!(core::mem::offset_of!(T71_Taken, f1) == 8); };

/// `core::option::Option<slab::arena::Taken>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T72_Option(rt::Blob<{ 8 }, { rt::pick(3, 4) }>);
const _: () = { rt::check_layout::<T72_Option>(rt::pick(24, 32), 8); };

impl T72_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put_tag(start, 8, 4, 0); } else { rt::put_tag(start, 8, 8, 0); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T71_Taken) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T72_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 8, 4) { 0 => 0, _ => 1 } } else { match rt::tag(start, 8, 8) { 0 => 0, _ => 1 } }
    }
}

/// `alloc::vec::editing::impl-Vec-T-A::extend_from_slice::closure-1<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::clone::impl-Clone-for-T<u8>, core::slice::RefSlice<u8>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T73_closure_1 {
    pub f0: T1_RefSlice,
}
const _: () = { rt::check_layout::<T73_closure_1>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T73_closure_1, f0) == 0); };

/// `core::str::RefStr`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T74_RefStr {
    pub f0: T1_RefSlice,
}
const _: () = { rt::check_layout::<T74_RefStr>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T74_RefStr, f0) == 0); };

/// `generated_7f443bcd057b90f4`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T75_generated_7f443bcd057b90f4(rt::Blob<{ 1 }, { 0 }>);
const _: () = { rt::check_layout::<T75_generated_7f443bcd057b90f4>(0, 1); };

impl T75_generated_7f443bcd057b90f4 {
}

impl rt::Enum for T75_generated_7f443bcd057b90f4 {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        rt::unreachable()
    }
}

/// `core::ops::range::RangeInclusive<u32>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T76_RangeInclusive {
    pub f0: u32,
    pub f1: u32,
    pub f2: bool,
}
const _: () = { rt::check_layout::<T76_RangeInclusive>(12, 4); assert!(core::mem::offset_of!(T76_RangeInclusive, f0) == 0); assert!(core::mem::offset_of!(T76_RangeInclusive, f1) == 4); assert!(core::mem::offset_of!(T76_RangeInclusive, f2) == 8); };

/// `core::slot::Slot<slab::arena::GroupId>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T77_Slot {
    pub f0: rt::Blob<{ 8 }, { 2 }>,
}
const _: () = { rt::check_layout::<T77_Slot>(16, 8); assert!(core::mem::offset_of!(T77_Slot, f0) == 0); };

/// `core::slice::MutSlice<core::slot::Slot<slab::arena::GroupId>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T78_MutSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T78_MutSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T78_MutSlice, f0) == 0); assert!(core::mem::offset_of!(T78_MutSlice, f1) == rt::pick(4, 8)); };

/// `core::result::Result<u64, core::num::TryFromIntError>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T79_Result(rt::Blob<{ 8 }, { 2 }>);
const _: () = { rt::check_layout::<T79_Result>(16, 8); };

impl T79_Result {
    #[inline(always)]
    pub const unsafe fn v0(f0: u64) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 8, f0); rt::put_tag(start, 0, 1, 0);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T34_TryFromIntError) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 1, f0); rt::put_tag(start, 0, 1, 1);
        it
    }

}

impl rt::Enum for T79_Result {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        match rt::tag(start, 0, 1) { 0 => 0, 1 => 1, _ => rt::unreachable() }
    }
}

/// `core::slice::MutSlice<core::slot::Slot<u8>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T80_MutSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T80_MutSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T80_MutSlice, f0) == 0); assert!(core::mem::offset_of!(T80_MutSlice, f1) == rt::pick(4, 8)); };

/// `core::panicking::LocationText`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T81_LocationText {
    pub f1: usize,
    pub f0: [u8; 277],
}
const _: () = { rt::check_layout::<T81_LocationText>(rt::pick(284, 288), rt::pick(4, 8)); assert!(core::mem::offset_of!(T81_LocationText, f1) == 0); assert!(core::mem::offset_of!(T81_LocationText, f0) == rt::pick(4, 8)); };

/// `core::result::Result<bool, bool>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T82_Result(rt::Blob<{ 1 }, { 2 }>);
const _: () = { rt::check_layout::<T82_Result>(2, 1); };

impl T82_Result {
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

impl rt::Enum for T82_Result {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        match rt::tag(start, 0, 1) { 0 => 0, 1 => 1, _ => rt::unreachable() }
    }
}

/// `core::option::Option<usize>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T83_Option(rt::Blob<{ rt::pick(4, 8) }, { 2 }>);
const _: () = { rt::check_layout::<T83_Option>(rt::pick(8, 16), rt::pick(4, 8)); };

impl T83_Option {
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

impl rt::Enum for T83_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 4) { 0 => 0, 1 => 1, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8) { 0 => 0, 1 => 1, _ => rt::unreachable() } }
    }
}

/// `core::slice::RefSlice<core::slot::Slot<slab::arena::GroupId>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T84_RefSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T84_RefSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T84_RefSlice, f0) == 0); assert!(core::mem::offset_of!(T84_RefSlice, f1) == rt::pick(4, 8)); };

/// `core::alloc::allocator::AllocError`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T86_AllocError {
}
const _: () = { rt::check_layout::<T86_AllocError>(0, 1); };

/// `core::result::Result<raw_pointer, core::alloc::allocator::AllocError>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T85_Result(rt::Blob<{ rt::pick(4, 8) }, { 2 }>);
const _: () = { rt::check_layout::<T85_Result>(rt::pick(8, 16), rt::pick(4, 8)); };

impl T85_Result {
    #[inline(always)]
    pub const unsafe fn v0(f0: *mut u8) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put(start, 4, f0); rt::put_tag(start, 0, 4, 0); } else { rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 0); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T86_AllocError) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put(start, 4, f0); rt::put_tag(start, 0, 4, 1); } else { rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 1); }
        it
    }

}

impl rt::Enum for T85_Result {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 4) { 0 => 0, 1 => 1, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8) { 0 => 0, 1 => 1, _ => rt::unreachable() } }
    }
}

/// `core::slot::Slot<u8>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T87_Slot {
    pub f0: rt::Blob<{ 1 }, { 1 }>,
}
const _: () = { rt::check_layout::<T87_Slot>(1, 1); assert!(core::mem::offset_of!(T87_Slot, f0) == 0); };

/// `generated_f8fa5e1c5000811a<alloc::vec::Vec<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T88_generated_f8fa5e1c5000811a {
    pub f0: T45_Vec,
}
const _: () = { rt::check_layout::<T88_generated_f8fa5e1c5000811a>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T88_generated_f8fa5e1c5000811a, f0) == 0); };

/// `generated_5515cc7a453fbe40<[u8; 277], usize>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T89_generated_5515cc7a453fbe40 {
    pub f0: [u8; 277],
    pub f1: usize,
}
const _: () = { rt::check_layout::<T89_generated_5515cc7a453fbe40>(rt::pick(284, 288), rt::pick(4, 8)); assert!(core::mem::offset_of!(T89_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T89_generated_5515cc7a453fbe40, f1) == 280); };

/// `core::slice::RefSlice<core::slot::Slot<u8>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T90_RefSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T90_RefSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T90_RefSlice, f0) == 0); assert!(core::mem::offset_of!(T90_RefSlice, f1) == rt::pick(4, 8)); };

/// `generated_2ddfb47c19085556<[u8; 256], usize, usize>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T91_generated_2ddfb47c19085556 {
    pub f0: [u8; 256],
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T91_generated_2ddfb47c19085556>(rt::pick(264, 272), rt::pick(4, 8)); assert!(core::mem::offset_of!(T91_generated_2ddfb47c19085556, f0) == 0); assert!(core::mem::offset_of!(T91_generated_2ddfb47c19085556, f1) == 256); assert!(core::mem::offset_of!(T91_generated_2ddfb47c19085556, f2) == rt::pick(260, 264)); };

/// `generated_5515cc7a453fbe40<[u8; 11], usize>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T92_generated_5515cc7a453fbe40 {
    pub f0: [u8; 11],
    pub f1: usize,
}
const _: () = { rt::check_layout::<T92_generated_5515cc7a453fbe40>(rt::pick(16, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T92_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T92_generated_5515cc7a453fbe40, f1) == rt::pick(12, 16)); };

/// `alloc::alloc::Ledger`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T93_Ledger {
    pub f0: u8,
}
const _: () = { rt::check_layout::<T93_Ledger>(1, 1); assert!(core::mem::offset_of!(T93_Ledger, f0) == 0); };

/// `generated_5515cc7a453fbe40<usize, usize>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T94_generated_5515cc7a453fbe40 {
    pub f0: usize,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T94_generated_5515cc7a453fbe40>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T94_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T94_generated_5515cc7a453fbe40, f1) == rt::pick(4, 8)); };

/// `alloc::vec::Header<core::slot::Slot<u8>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T96_Header {
    pub f0: *mut u8,
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T96_Header>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T96_Header, f0) == 0); assert!(core::mem::offset_of!(T96_Header, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T96_Header, f2) == rt::pick(8, 16)); };

/// `alloc::vec::Vec<core::slot::Slot<u8>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T95_Vec {
    pub f0: T96_Header,
    pub f1: T10_Global,
}
const _: () = { rt::check_layout::<T95_Vec>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T95_Vec, f0) == 0); assert!(core::mem::offset_of!(T95_Vec, f1) == rt::pick(12, 24)); };

/// `generated_5515cc7a453fbe40<core::slice::MutSlice<core::slot::Slot<u8>>, core::slice::MutSlice<core::slot::Slot<u8>>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T97_generated_5515cc7a453fbe40 {
    pub f0: T80_MutSlice,
    pub f1: T80_MutSlice,
}
const _: () = { rt::check_layout::<T97_generated_5515cc7a453fbe40>(rt::pick(16, 32), rt::pick(4, 8)); assert!(core::mem::offset_of!(T97_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T97_generated_5515cc7a453fbe40, f1) == rt::pick(8, 16)); };

/// `generated_5515cc7a453fbe40<usize, bool>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T98_generated_5515cc7a453fbe40 {
    pub f0: usize,
    pub f1: bool,
}
const _: () = { rt::check_layout::<T98_generated_5515cc7a453fbe40>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T98_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T98_generated_5515cc7a453fbe40, f1) == rt::pick(4, 8)); };

/// `generated_5515cc7a453fbe40<core::slice::MutSlice<core::slot::Slot<slab::arena::GroupId>>, core::slice::MutSlice<core::slot::Slot<slab::arena::GroupId>>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T99_generated_5515cc7a453fbe40 {
    pub f0: T78_MutSlice,
    pub f1: T78_MutSlice,
}
const _: () = { rt::check_layout::<T99_generated_5515cc7a453fbe40>(rt::pick(16, 32), rt::pick(4, 8)); assert!(core::mem::offset_of!(T99_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T99_generated_5515cc7a453fbe40, f1) == rt::pick(8, 16)); };

/// `generated_2ddfb47c19085556<usize, usize, u64>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T100_generated_2ddfb47c19085556 {
    pub f0: usize,
    pub f1: usize,
    pub f2: u64,
}
const _: () = { rt::check_layout::<T100_generated_2ddfb47c19085556>(rt::pick(16, 24), 8); assert!(core::mem::offset_of!(T100_generated_2ddfb47c19085556, f0) == 0); assert!(core::mem::offset_of!(T100_generated_2ddfb47c19085556, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T100_generated_2ddfb47c19085556, f2) == rt::pick(8, 16)); };

/// `slab::cache::impl-Cache::advance`
pub unsafe fn f0_advance(mut _0: *mut u8, mut _1: u64) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: () = rt::zeroed();
    _2 = _0.wrapping_add(rt::pick(48, 80));
    _3 = f37_advance(_2, _1);
    return ();
}

/// `slab::cache::impl-Cache::allocated`
pub unsafe fn f1_allocated(mut _0: *mut u8) -> u64 {
    let mut _1: u64 = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    _2 = _0;
    _1 = f21_allocated(_2);
    return _1;
}

/// `slab::cache::impl-Cache::append`
pub unsafe fn f2_append(mut _0: *mut u8, mut _1: T0_GroupId, mut _2: T1_RefSlice) -> u32 {
    let mut _3: u32 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T24_Written = rt::zeroed();
    let mut _6: T25_Option = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: T1_RefSlice = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _14: T0_GroupId = rt::zeroed();
    let mut _15: u64 = rt::zeroed();
    let mut _16: () = rt::zeroed();
    let mut _17: *mut u8 = rt::zeroed();
    let mut _19: usize = rt::zeroed();
    let mut _20: u32 = rt::zeroed();
    'b0: {
        'b1: {
            _7 = _0.wrapping_add(rt::pick(48, 80));
            _6 = f38_frames_mut(_7, _1);
            _20 = rt::Enum::variant_of(&_6);
            match _20 as u32 {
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
    _19 = _2.f1;
    _17 = _2.f0;
    _11 = T1_RefSlice { f0: _17, f1: _19 };
    _10 = _4;
    _5 = f39_write(_8, _10, _11);
    _14 = _1;
    _15 = _5.f1;
    _13 = _0;
    _16 = f40_grew(_13, _14, _15);
    _3 = _5.f0;
    return _3;
}

/// `slab::cache::impl-Cache::begin`
pub unsafe fn f3_begin(mut _0: *mut u8, mut _1: u32) -> T2_Option {
    let mut _2: T2_Option = rt::zeroed();
    let mut _3: u64 = rt::zeroed();
    let mut _4: u64 = rt::zeroed();
    let mut _5: T0_GroupId = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: bool = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: T25_Option = rt::zeroed();
    let mut _10: T27_RefSlice = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _14: T2_Option = rt::zeroed();
    let mut _15: bool = rt::zeroed();
    let mut _16: T2_Option = rt::zeroed();
    let mut _17: *mut u8 = rt::zeroed();
    let mut _18: *mut u8 = rt::zeroed();
    let mut _19: T2_Option = rt::zeroed();
    let mut _21: *mut u8 = rt::zeroed();
    let mut _22: T26_Meta = rt::zeroed();
    let mut _23: T0_GroupId = rt::zeroed();
    let mut _24: T2_Option = rt::zeroed();
    let mut _25: T25_Option = rt::zeroed();
    let mut _26: T28_MutSlice = rt::zeroed();
    let mut _27: *mut u8 = rt::zeroed();
    let mut _28: usize = rt::zeroed();
    let mut _29: *mut u8 = rt::zeroed();
    let mut _30: T2_Option = rt::zeroed();
    let mut _31: T2_Option = rt::zeroed();
    let mut _32: *mut u8 = rt::zeroed();
    let mut _33: T0_GroupId = rt::zeroed();
    let mut _34: *mut u8 = rt::zeroed();
    let mut _35: () = rt::zeroed();
    let mut _36: T29_Option = rt::zeroed();
    let mut _37: *mut u8 = rt::zeroed();
    let mut _38: T26_Meta = rt::zeroed();
    let mut _39: bool = rt::zeroed();
    let mut _41: *mut u8 = rt::zeroed();
    let mut _42: T0_GroupId = rt::zeroed();
    let mut _43: T26_Meta = rt::zeroed();
    let mut _44: u32 = rt::zeroed();
    let mut _45: bool = rt::zeroed();
    let mut _46: u32 = rt::zeroed();
    let mut _47: u64 = rt::zeroed();
    let mut _48: u64 = rt::zeroed();
    let mut _49: u64 = rt::zeroed();
    let mut _50: *mut u8 = rt::zeroed();
    let mut _51: *mut u8 = rt::zeroed();
    let mut _52: () = rt::zeroed();
    let mut _56: u32 = rt::zeroed();
    _11 = _0.wrapping_add(rt::pick(160, 208));
    _10 = f41_deref(_11);
    _12 = _1 as usize;
    _9 = f42_get(_10, _12);
    _56 = rt::Enum::variant_of(&_9);
    match _56 as u32 {
        1 => {
            _13 = rt::field::<_, *mut u8>(&_9, 1, 0);
            _8 = _13;
        }
        0 => {
            _14 = T2_Option::v0();
            return _14;
        }
        _ => {
            rt::unreachable();
        }
    }
    _15 = _8.cast::<bool>().read();
    _7 = !_15;
    if _7 {
        _16 = T2_Option::v0();
        return _16;
    }
    _3 = f43_overhead();
    _18 = _0.wrapping_add(rt::pick(48, 80));
    _17 = f44_pool(_18);
    _4 = f45_stamp(_17, 0u64);
    _22 = T26_Meta { f0: _1, f1: true, f2: false, f3: 0u32, f4: _3, f5: _4 };
    _21 = _0.wrapping_add(rt::pick(48, 80));
    _19 = f46_begin(_21, _22);
    _56 = rt::Enum::variant_of(&_19);
    match _56 as u32 {
        1 => {
            _23 = rt::field::<_, T0_GroupId>(&_19, 1, 8);
            _5 = _23;
        }
        0 => {
            _24 = T2_Option::v0();
            return _24;
        }
        _ => {
            rt::unreachable();
        }
    }
    _27 = _0.wrapping_add(rt::pick(160, 208));
    _26 = f47_deref_mut(_27);
    _28 = _1 as usize;
    _25 = f48_get_mut(_26, _28);
    _56 = rt::Enum::variant_of(&_25);
    match _56 as u32 {
        1 => {
            _29 = rt::field::<_, *mut u8>(&_25, 1, 0);
            _6 = _29;
        }
        0 => {
            _30 = T2_Option::v0();
            return _30;
        }
        _ => {
            rt::unreachable();
        }
    }
    'b0: {
        'b1: {
            _32 = _6.wrapping_add(8);
            _31 = f49_replace(_32, _5);
            _56 = rt::Enum::variant_of(&_31);
            match _56 as u32 {
                1 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _33 = rt::field::<_, T0_GroupId>(&_31, 1, 8);
            _34 = _6.wrapping_add(32);
            _35 = f50_push_back(_34, _33);
            'b2: {
                'b3: {
                    _37 = _0.wrapping_add(rt::pick(48, 80));
                    _36 = f51_meta(_37, _33);
                    _56 = rt::Enum::variant_of(&_36);
                    match _56 as u32 {
                        1 => {
                        }
                        _ => {
                            break 'b3;
                        }
                    }
                    _38 = rt::field::<_, T26_Meta>(&_36, 1, 0);
                    _42 = _33;
                    _44 = _38.f0;
                    _45 = _38.f2;
                    _46 = _38.f3;
                    _47 = _38.f4;
                    _48 = _38.f5;
                    _43 = T26_Meta { f0: _44, f1: false, f2: _45, f3: _46, f4: _47, f5: _48 };
                    _41 = _0.wrapping_add(rt::pick(48, 80));
                    _39 = f52_set(_41, _42, _43);
                    break 'b2;
                }
            }
            break 'b0;
        }
    }
    _50 = _0;
    _49 = f53_wrote(_50, _1, _3);
    _51 = _0;
    _52 = f54_settle(_51, _1);
    _2 = T2_Option::v1(_5);
    return _2;
}

/// `slab::cache::impl-Cache::chunk`
pub unsafe fn f4_chunk(mut _0: *mut u8, mut _1: T0_GroupId, mut _2: u32) -> T3_Option {
    let mut _3: T3_Option = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: T25_Option = rt::zeroed();
    let mut _7: T30_RefSlice = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: T25_Option = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _14: T3_Option = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _16: T3_Option = rt::zeroed();
    let mut _20: u32 = rt::zeroed();
    _4 = _0;
    _10 = _0.wrapping_add(rt::pick(48, 80));
    _9 = f55_frames(_10, _1);
    _20 = rt::Enum::variant_of(&_9);
    match _20 as u32 {
        1 => {
            _13 = rt::field::<_, *mut u8>(&_9, 1, 0);
            _8 = _13;
        }
        0 => {
            _14 = T3_Option::v0();
            return _14;
        }
        _ => {
            rt::unreachable();
        }
    }
    _11 = _8;
    _7 = f56_deref(_11);
    _12 = _2 as usize;
    _6 = f57_get(_7, _12);
    _20 = rt::Enum::variant_of(&_6);
    match _20 as u32 {
        1 => {
            _15 = rt::field::<_, *mut u8>(&_6, 1, 0);
            _5 = _15;
        }
        0 => {
            _16 = T3_Option::v0();
            return _16;
        }
        _ => {
            rt::unreachable();
        }
    }
    _3 = f25_get(_4, _5);
    return _3;
}

/// `slab::cache::impl-Cache::close`
pub unsafe fn f5_close(mut _0: *mut u8, mut _1: u32) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: T25_Option = rt::zeroed();
    let mut _5: T28_MutSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: T2_Option = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: T0_GroupId = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: () = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _14: T31_VecDeque = rt::zeroed();
    let mut _15: T31_VecDeque = rt::zeroed();
    let mut _16: T2_Option = rt::zeroed();
    let mut _17: *mut u8 = rt::zeroed();
    let mut _18: *mut u8 = rt::zeroed();
    let mut _19: T0_GroupId = rt::zeroed();
    let mut _20: T29_Option = rt::zeroed();
    let mut _21: *mut u8 = rt::zeroed();
    let mut _22: T26_Meta = rt::zeroed();
    let mut _23: T0_GroupId = rt::zeroed();
    let mut _24: bool = rt::zeroed();
    let mut _26: *mut u8 = rt::zeroed();
    let mut _27: T0_GroupId = rt::zeroed();
    let mut _28: T26_Meta = rt::zeroed();
    let mut _29: u32 = rt::zeroed();
    let mut _30: u32 = rt::zeroed();
    let mut _31: u64 = rt::zeroed();
    let mut _32: u64 = rt::zeroed();
    let mut _33: u64 = rt::zeroed();
    let mut _35: *mut u8 = rt::zeroed();
    let mut _36: u32 = rt::zeroed();
    let mut _37: *mut u8 = rt::zeroed();
    let mut _38: *mut u8 = rt::zeroed();
    let mut _41: u32 = rt::zeroed();
    let mut _42: () = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T31_VecDeque>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        'b0: {
            'b1: {
                _6 = _0.wrapping_add(rt::pick(160, 208));
                _5 = f47_deref_mut(_6);
                _7 = _1 as usize;
                _4 = f48_get_mut(_5, _7);
                _41 = rt::Enum::variant_of(&_4);
                match _41 as u32 {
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
        _2.cast::<bool>().write(false);
        'b2: {
            'b3: {
                _9 = _2.wrapping_add(8);
                _8 = f58_take(_9);
                _41 = rt::Enum::variant_of(&_8);
                match _41 as u32 {
                    1 => {
                    }
                    _ => {
                        break 'b3;
                    }
                }
                _10 = rt::field::<_, T0_GroupId>(&_8, 1, 8);
                _11 = _2.wrapping_add(32);
                _12 = f50_push_back(_11, _10);
                break 'b2;
            }
        }
        _13 = _2.wrapping_add(32);
        _14 = f59_new();
        _15 = f60_replace(_13, _14);
        _3.cast::<T31_VecDeque>().write(_15);
        'b4: {
            'l5: loop {
                'b6: {
                    'b7: {
                        {
                            let mut storage = core::mem::MaybeUninit::<T0_GroupId>::uninit();
                            _18 = (&raw mut storage).cast::<u8>();
                            _17 = _3;
                            _16 = f61_pop_front(_17);
                            _41 = rt::Enum::variant_of(&_16);
                            match _41 as u32 {
                                1 => {
                                }
                                _ => {
                                    break 'b7;
                                }
                            }
                            _19 = rt::field::<_, T0_GroupId>(&_16, 1, 8);
                            _18.cast::<T0_GroupId>().write(_19);
                            'b8: {
                                'b9: {
                                    _21 = _0.wrapping_add(rt::pick(48, 80));
                                    _23 = _18.cast::<T0_GroupId>().read();
                                    _20 = f51_meta(_21, _23);
                                    _41 = rt::Enum::variant_of(&_20);
                                    match _41 as u32 {
                                        1 => {
                                        }
                                        _ => {
                                            break 'b9;
                                        }
                                    }
                                    _22 = rt::field::<_, T26_Meta>(&_20, 1, 0);
                                    _27 = _18.cast::<T0_GroupId>().read();
                                    _29 = _22.f0;
                                    _30 = _22.f3;
                                    _31 = _22.f4;
                                    _32 = _22.f5;
                                    _28 = T26_Meta { f0: _29, f1: false, f2: true, f3: _30, f4: _31, f5: _32 };
                                    _26 = _0.wrapping_add(rt::pick(48, 80));
                                    _24 = f52_set(_26, _27, _28);
                                    _37 = _18;
                                    _36 = f62_slot(_37);
                                    _35 = _0;
                                    _33 = f63_evict(_35, _36);
                                    break 'b8;
                                }
                            }
                        }
                        break 'b6;
                    }
                    break 'b4;
                }
            }
        }
        _38 = _3;
        _42 = f64_drop(_38);
    }
    return ();
}

/// `slab::cache::impl-Cache::expire`
pub unsafe fn f6_expire(mut _0: *mut u8, mut _1: u64, mut _2: u32) -> u32 {
    let mut _3: u32 = rt::zeroed();
    let mut _4: u32 = rt::zeroed();
    let mut _5: u32 = rt::zeroed();
    let mut _6: u64 = rt::zeroed();
    let mut _7: bool = rt::zeroed();
    let mut _8: u32 = rt::zeroed();
    let mut _9: bool = rt::zeroed();
    let mut _10: u32 = rt::zeroed();
    let mut _11: u32 = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: u32 = rt::zeroed();
    let mut _14: T29_Option = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _16: T26_Meta = rt::zeroed();
    let mut _17: bool = rt::zeroed();
    let mut _18: bool = rt::zeroed();
    let mut _19: u64 = rt::zeroed();
    let mut _20: u64 = rt::zeroed();
    let mut _21: *mut u8 = rt::zeroed();
    let mut _25: u32 = rt::zeroed();
    _4 = 0u32;
    _5 = _2;
    _6 = f65_saturating_mul(_1, 4u64);
    'b0: {
        'l1: loop {
            _7 = _5 > 0u32;
            if _7 {
                _5 = rt::Int::sub(_5, 1u32);
                _10 = _0.wrapping_add(rt::pick(172, 232)).cast::<u32>().read();
                _12 = _0.wrapping_add(rt::pick(48, 80));
                _11 = f66_slots(_12);
                _9 = _10 < _11;
                if _9 {
                    _8 = _0.wrapping_add(rt::pick(172, 232)).cast::<u32>().read();
                } else {
                    _8 = 0u32;
                }
                _13 = f67_saturating_add(_8, 1u32);
                _0.wrapping_add(rt::pick(172, 232)).cast::<u32>().write(_13);
                'b2: {
                    'b3: {
                        _15 = _0.wrapping_add(rt::pick(48, 80));
                        _14 = f68_at(_15, _8);
                        _25 = rt::Enum::variant_of(&_14);
                        match _25 as u32 {
                            1 => {
                            }
                            _ => {
                                break 'b3;
                            }
                        }
                        _16 = rt::field::<_, T26_Meta>(&_14, 1, 0);
                        'b4: {
                            'b5: {
                                _19 = _16.f5;
                                _17 = _19 < _6;
                                if _17 {
                                } else {
                                    break 'b5;
                                }
                                _21 = _0;
                                _20 = f63_evict(_21, _8);
                                _18 = _20 > 0u64;
                                if _18 {
                                } else {
                                    break 'b5;
                                }
                                _4 = rt::Int::add(_4, 1u32);
                                break 'b4;
                            }
                        }
                        break 'b2;
                    }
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
pub unsafe fn f7_finish(mut _0: *mut u8, mut _1: T0_GroupId) -> bool {
    let mut _2: bool = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: u32 = rt::zeroed();
    let mut _5: T25_Option = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: T33_Result = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: () = rt::zeroed();
    let mut _15: u32 = rt::zeroed();
    'b0: {
        'b1: {
            _6 = _0.wrapping_add(rt::pick(48, 80));
            _5 = f38_frames_mut(_6, _1);
            _15 = rt::Enum::variant_of(&_5);
            match _15 as u32 {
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
            _8 = f69_len(_9);
            _7 = f70_try_from(_8);
            _15 = rt::Enum::variant_of(&_7);
            match _15 as u32 {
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
    _11 = f71_push(_10, _4);
    _2 = true;
    return _2;
}

/// `slab::cache::impl-Cache::frame`
pub unsafe fn f8_frame(mut _0: *mut u8, mut _1: T0_GroupId, mut _2: u32) -> T4_Option {
    let mut _3: T4_Option = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: u32 = rt::zeroed();
    let mut _7: u32 = rt::zeroed();
    let mut _8: T25_Option = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: T4_Option = rt::zeroed();
    let mut _12: bool = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _14: T25_Option = rt::zeroed();
    let mut _15: T36_RefSlice = rt::zeroed();
    let mut _16: *mut u8 = rt::zeroed();
    let mut _17: usize = rt::zeroed();
    let mut _18: *mut u8 = rt::zeroed();
    let mut _19: T4_Option = rt::zeroed();
    let mut _20: T25_Option = rt::zeroed();
    let mut _21: T36_RefSlice = rt::zeroed();
    let mut _22: *mut u8 = rt::zeroed();
    let mut _23: *mut u8 = rt::zeroed();
    let mut _24: T13_Option = rt::zeroed();
    let mut _25: T33_Result = rt::zeroed();
    let mut _26: usize = rt::zeroed();
    let mut _27: *mut u8 = rt::zeroed();
    let mut _28: u32 = rt::zeroed();
    let mut _29: T4_Option = rt::zeroed();
    let mut _30: T5_Frame = rt::zeroed();
    let mut _34: u32 = rt::zeroed();
    _9 = _0.wrapping_add(rt::pick(48, 80));
    _8 = f55_frames(_9, _1);
    _34 = rt::Enum::variant_of(&_8);
    match _34 as u32 {
        1 => {
            _10 = rt::field::<_, *mut u8>(&_8, 1, 0);
            _4 = _10;
        }
        0 => {
            _11 = T4_Option::v0();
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
        _15 = f72_deref(_16);
        _17 = rt::Int::sub(_5, 1usize);
        _14 = f73_get(_15, _17);
        _34 = rt::Enum::variant_of(&_14);
        match _34 as u32 {
            1 => {
                _18 = rt::field::<_, *mut u8>(&_14, 1, 0);
                _13 = _18;
            }
            0 => {
                _19 = T4_Option::v0();
                return _19;
            }
            _ => {
                rt::unreachable();
            }
        }
        _6 = _13.cast::<u32>().read();
    }
    _22 = _4.wrapping_add(rt::pick(12, 24));
    _21 = f72_deref(_22);
    _20 = f73_get(_21, _5);
    _34 = rt::Enum::variant_of(&_20);
    match _34 as u32 {
        1 => {
            _23 = rt::field::<_, *mut u8>(&_20, 1, 0);
            _7 = _23.cast::<u32>().read();
        }
        0 => {
            _27 = _4;
            _26 = f69_len(_27);
            _25 = f70_try_from(_26);
            _24 = f74_ok(_25);
            _34 = rt::Enum::variant_of(&_24);
            match _34 as u32 {
                1 => {
                    _28 = rt::field::<_, u32>(&_24, 1, 4);
                    _7 = _28;
                }
                0 => {
                    _29 = T4_Option::v0();
                    return _29;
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
    _30 = T5_Frame { f0: _6, f1: _7 };
    _3 = T4_Option::v1(_30);
    return _3;
}

/// `slab::cache::impl-Cache::kept`
pub unsafe fn f9_kept(mut _0: *mut u8) -> u64 {
    let mut _1: u64 = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    _3 = _0.wrapping_add(rt::pick(48, 80));
    _2 = f44_pool(_3);
    _1 = f75_kept(_2);
    return _1;
}

/// `slab::cache::impl-Cache::new`
pub unsafe fn f10_new(mut _0: u32, mut _1: u32, mut _2: u64) -> T6_Cache {
    let mut _3: T6_Cache = rt::zeroed();
    let mut _4: T7_StreamSlab = rt::zeroed();
    let mut _5: T14_Arena = rt::zeroed();
    let mut _6: T18_Vec = rt::zeroed();
    _4 = f26_new(_0, _1);
    _5 = f76_new(_2);
    _6 = f77_new();
    _3 = T6_Cache { f0: _4, f1: _5, f2: _6, f3: 0u32 };
    return _3;
}

/// `slab::cache::impl-Cache::open`
pub unsafe fn f11_open(mut _0: *mut u8) -> T13_Option {
    let mut _1: T13_Option = rt::zeroed();
    let mut _2: u32 = rt::zeroed();
    let mut _3: T13_Option = rt::zeroed();
    let mut _4: T33_Result = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: u32 = rt::zeroed();
    let mut _8: T13_Option = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: T37_Track = rt::zeroed();
    let mut _12: T2_Option = rt::zeroed();
    let mut _13: T31_VecDeque = rt::zeroed();
    let mut _14: () = rt::zeroed();
    let mut _18: u32 = rt::zeroed();
    _6 = _0.wrapping_add(rt::pick(160, 208));
    _5 = f78_len(_6);
    _4 = f70_try_from(_5);
    _3 = f74_ok(_4);
    _18 = rt::Enum::variant_of(&_3);
    match _18 as u32 {
        1 => {
            _7 = rt::field::<_, u32>(&_3, 1, 4);
            _2 = _7;
        }
        0 => {
            _8 = T13_Option::v0();
            return _8;
        }
        _ => {
            rt::unreachable();
        }
    }
    _12 = T2_Option::v0();
    _13 = f59_new();
    _11 = T37_Track { f0: true, f1: _12, f2: _13, f3: 0u64, f4: 0u64 };
    _10 = _0.wrapping_add(rt::pick(160, 208));
    _14 = f79_push(_10, _11);
    _1 = T13_Option::v1(_2);
    return _1;
}

/// `slab::cache::impl-Cache::pin`
pub unsafe fn f12_pin(mut _0: *mut u8, mut _1: T0_GroupId) -> bool {
    let mut _2: bool = rt::zeroed();
    let mut _3: T26_Meta = rt::zeroed();
    let mut _4: u32 = rt::zeroed();
    let mut _5: T29_Option = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: T13_Option = rt::zeroed();
    let mut _8: u32 = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: T0_GroupId = rt::zeroed();
    let mut _12: T26_Meta = rt::zeroed();
    let mut _13: u32 = rt::zeroed();
    let mut _14: bool = rt::zeroed();
    let mut _15: bool = rt::zeroed();
    let mut _16: u64 = rt::zeroed();
    let mut _17: u64 = rt::zeroed();
    let mut _21: u32 = rt::zeroed();
    'b0: {
        'b1: {
            _6 = _0.wrapping_add(rt::pick(48, 80));
            _5 = f51_meta(_6, _1);
            _21 = rt::Enum::variant_of(&_5);
            match _21 as u32 {
                1 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _3 = rt::field::<_, T26_Meta>(&_5, 1, 0);
            break 'b0;
        }
        return false;
    }
    'b2: {
        'b3: {
            _8 = _3.f3;
            _7 = f80_checked_add(_8, 1u32);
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
    _12 = T26_Meta { f0: _13, f1: _14, f2: _15, f3: _4, f4: _16, f5: _17 };
    _10 = _0.wrapping_add(rt::pick(48, 80));
    _2 = f52_set(_10, _11, _12);
    return _2;
}

/// `slab::cache::impl-Cache::push`
pub unsafe fn f13_push(mut _0: *mut u8, mut _1: T0_GroupId, mut _2: T1_RefSlice) -> bool {
    let mut _3: bool = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: u64 = rt::zeroed();
    let mut _6: T25_Option = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: T38_Option = rt::zeroed();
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
            _6 = f38_frames_mut(_7, _1);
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
            _8 = f81_write_whole(_9, _11, _12);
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
    _14 = f40_grew(_13, _1, _5);
    _3 = true;
    return _3;
}

/// `slab::cache::impl-Cache::resize`
pub unsafe fn f14_resize(mut _0: *mut u8, mut _1: u64) -> () {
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
    let mut _23: T39_Payment = rt::zeroed();
    let mut _24: *mut u8 = rt::zeroed();
    let mut _25: u64 = rt::zeroed();
    _3 = _0.wrapping_add(rt::pick(48, 80));
    _4 = f82_resize(_3, _1);
    _5 = _0.wrapping_add(rt::pick(160, 208));
    _2 = f78_len(_5);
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
                    _8 = f83_owes(_9);
                    _7 = _8 > 0u64;
                    if _7 {
                    } else {
                        break 'b3;
                    }
                    _13 = _0;
                    _12 = f83_owes(_13);
                    _14 = _2 as u64;
                    _10 = f84_div_ceil(_12, _14);
                    _2 = 0usize;
                    _11 = 0usize;
                    'b4: {
                        'l5: loop {
                            _16 = _11;
                            _18 = _0.wrapping_add(rt::pick(160, 208));
                            _17 = f78_len(_18);
                            _15 = _16 < _17;
                            if _15 {
                                _21 = _0;
                                _20 = f83_owes(_21);
                                _19 = f85_min(_20, _10);
                                _24 = _0;
                                _23 = f86_pay(_24, _11, _19, _19, true);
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
    return ();
}

/// `slab::cache::impl-Cache::touch`
pub unsafe fn f15_touch(mut _0: *mut u8, mut _1: T0_GroupId) -> () {
    let mut _2: T26_Meta = rt::zeroed();
    let mut _3: u64 = rt::zeroed();
    let mut _4: T29_Option = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: u64 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: u64 = rt::zeroed();
    let mut _10: bool = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: T0_GroupId = rt::zeroed();
    let mut _14: T26_Meta = rt::zeroed();
    let mut _15: u32 = rt::zeroed();
    let mut _16: bool = rt::zeroed();
    let mut _17: bool = rt::zeroed();
    let mut _18: u32 = rt::zeroed();
    let mut _19: u64 = rt::zeroed();
    let mut _23: u32 = rt::zeroed();
    'b0: {
        'b1: {
            _5 = _0.wrapping_add(rt::pick(48, 80));
            _4 = f51_meta(_5, _1);
            _23 = rt::Enum::variant_of(&_4);
            match _23 as u32 {
                1 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _2 = rt::field::<_, T26_Meta>(&_4, 1, 0);
            break 'b0;
        }
        return ();
    }
    _8 = _0.wrapping_add(rt::pick(48, 80));
    _7 = f44_pool(_8);
    _6 = f45_stamp(_7, 2u64);
    _9 = _2.f5;
    _3 = f87_max(_6, _9);
    _13 = _1;
    _15 = _2.f0;
    _16 = _2.f1;
    _17 = _2.f2;
    _18 = _2.f3;
    _19 = _2.f4;
    _14 = T26_Meta { f0: _15, f1: _16, f2: _17, f3: _18, f4: _19, f5: _3 };
    _12 = _0.wrapping_add(rt::pick(48, 80));
    _10 = f52_set(_12, _13, _14);
    return ();
}

/// `slab::cache::impl-Cache::unpin`
pub unsafe fn f16_unpin(mut _0: *mut u8, mut _1: T0_GroupId) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: T26_Meta = rt::zeroed();
    let mut _4: T29_Option = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: T0_GroupId = rt::zeroed();
    let mut _7: bool = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: T0_GroupId = rt::zeroed();
    let mut _11: T26_Meta = rt::zeroed();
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
                _4 = f51_meta(_5, _6);
                _28 = rt::Enum::variant_of(&_4);
                match _28 as u32 {
                    1 => {
                    }
                    _ => {
                        break 'b1;
                    }
                }
                _3 = rt::field::<_, T26_Meta>(&_4, 1, 0);
                break 'b0;
            }
            return ();
        }
        _10 = _2.cast::<T0_GroupId>().read();
        _13 = _3.f3;
        _12 = f88_saturating_sub(_13, 1u32);
        _14 = _3.f0;
        _15 = _3.f1;
        _16 = _3.f2;
        _17 = _3.f4;
        _18 = _3.f5;
        _11 = T26_Meta { f0: _14, f1: _15, f2: _16, f3: _12, f4: _17, f5: _18 };
        _9 = _0.wrapping_add(rt::pick(48, 80));
        _7 = f52_set(_9, _10, _11);
        _19 = _3.f2;
        if _19 {
            _24 = _2;
            _23 = f62_slot(_24);
            _22 = _0;
            _20 = f63_evict(_22, _23);
        }
        return ();
    }
    rt::unreachable()
}

/// `slab::cache::impl-Cache::used`
pub unsafe fn f17_used(mut _0: *mut u8) -> u64 {
    let mut _1: u64 = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    _3 = _0.wrapping_add(rt::pick(48, 80));
    _2 = f44_pool(_3);
    _1 = f89_used(_2);
    return _1;
}

/// `slab::cache::impl-Frame::end`
pub unsafe fn f18_end(mut _0: *mut u8) -> u32 {
    let mut _1: u32 = rt::zeroed();
    _1 = _0.wrapping_add(4).cast::<u32>().read();
    return _1;
}

/// `slab::cache::impl-Frame::first`
pub unsafe fn f19_first(mut _0: *mut u8) -> u32 {
    let mut _1: u32 = rt::zeroed();
    _1 = _0.cast::<u32>().read();
    return _1;
}

/// `slab::store::impl-SliceRef::len`
pub unsafe fn f20_len(mut _0: *mut u8) -> u32 {
    let mut _1: u32 = rt::zeroed();
    _1 = _0.wrapping_add(8).cast::<u32>().read();
    return _1;
}

/// `slab::store::impl-StreamSlab::allocated`
pub unsafe fn f21_allocated(mut _0: *mut u8) -> u64 {
    let mut _1: u64 = rt::zeroed();
    let mut _2: u64 = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: u64 = rt::zeroed();
    let mut _6: u32 = rt::zeroed();
    _4 = _0;
    _3 = f90_len(_4);
    _2 = _3 as u64;
    _6 = _0.wrapping_add(rt::pick(40, 64)).cast::<u32>().read();
    _5 = _6 as u64;
    _1 = f65_saturating_mul(_2, _5);
    return _1;
}

/// `slab::store::impl-StreamSlab::append`
pub unsafe fn f22_append(mut _0: *mut u8, mut _1: T1_RefSlice) -> T20_Option {
    let mut _2: T20_Option = rt::zeroed();
    let mut _3: u32 = rt::zeroed();
    let mut _4: T13_Option = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: T40_Lane = rt::zeroed();
    let mut _8: u32 = rt::zeroed();
    let mut _9: T20_Option = rt::zeroed();
    let mut _10: T21_SliceRef = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: T1_RefSlice = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    let mut _16: usize = rt::zeroed();
    let mut _17: u32 = rt::zeroed();
    _7 = T40_Lane::v0();
    _6 = _0;
    _4 = f91_writable(_6, _7, 1usize);
    _17 = rt::Enum::variant_of(&_4);
    match _17 as u32 {
        1 => {
            _8 = rt::field::<_, u32>(&_4, 1, 4);
            _3 = _8;
        }
        0 => {
            _9 = T20_Option::v0();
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
    _10 = f92_write(_12, _3, _13);
    _2 = T20_Option::v1(_10);
    return _2;
}

/// `slab::store::impl-StreamSlab::append_whole`
pub unsafe fn f23_append_whole(mut _0: *mut u8, mut _1: T1_RefSlice) -> T20_Option {
    let mut _2: T20_Option = rt::zeroed();
    let mut _3: u32 = rt::zeroed();
    let mut _4: T13_Option = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: T40_Lane = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _9: u32 = rt::zeroed();
    let mut _10: T20_Option = rt::zeroed();
    let mut _11: T21_SliceRef = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _14: T1_RefSlice = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _17: usize = rt::zeroed();
    let mut _18: u32 = rt::zeroed();
    _7 = T40_Lane::v1();
    _8 = f93_len(_1);
    _6 = _0;
    _4 = f91_writable(_6, _7, _8);
    _18 = rt::Enum::variant_of(&_4);
    match _18 as u32 {
        1 => {
            _9 = rt::field::<_, u32>(&_4, 1, 4);
            _3 = _9;
        }
        0 => {
            _10 = T20_Option::v0();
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
    _11 = f92_write(_13, _3, _14);
    _2 = T20_Option::v1(_11);
    return _2;
}

/// `slab::store::impl-StreamSlab::extend`
pub unsafe fn f24_extend(mut _0: *mut u8, mut _1: *mut u8, mut _2: T1_RefSlice) -> u32 {
    let mut _3: u32 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: u32 = rt::zeroed();
    let mut _6: T25_Option = rt::zeroed();
    let mut _7: T41_MutSlice = rt::zeroed();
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
            _7 = f94_deref_mut(_8);
            _10 = _1.cast::<u32>().read();
            _9 = _10 as usize;
            _6 = f95_get_mut(_7, _9);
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
    _5 = f96_write(_23, _24);
    _25 = _1.wrapping_add(8).cast::<u32>().read();
    _26 = rt::Int::add(_25, _5);
    _1.wrapping_add(8).cast::<u32>().write(_26);
    _3 = _5;
    return _3;
}

/// `slab::store::impl-StreamSlab::get`
pub unsafe fn f25_get(mut _0: *mut u8, mut _1: *mut u8) -> T3_Option {
    let mut _2: T3_Option = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: T25_Option = rt::zeroed();
    let mut _7: T43_RefSlice = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: u32 = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: T3_Option = rt::zeroed();
    let mut _13: u32 = rt::zeroed();
    let mut _14: u32 = rt::zeroed();
    let mut _15: bool = rt::zeroed();
    let mut _16: bool = rt::zeroed();
    let mut _17: usize = rt::zeroed();
    let mut _18: usize = rt::zeroed();
    let mut _19: usize = rt::zeroed();
    let mut _20: T3_Option = rt::zeroed();
    let mut _21: T1_RefSlice = rt::zeroed();
    let mut _22: *mut u8 = rt::zeroed();
    let mut _23: T1_RefSlice = rt::zeroed();
    let mut _24: T42_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _25: T1_RefSlice = rt::zeroed();
    let mut _26: *mut u8 = rt::zeroed();
    let mut _27: T42_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _28: *mut u8 = rt::zeroed();
    let mut _30: usize = rt::zeroed();
    let mut _31: u32 = rt::zeroed();
    _8 = _0;
    _7 = f97_deref(_8);
    _10 = _1.cast::<u32>().read();
    _9 = _10 as usize;
    _6 = f98_get(_7, _9);
    _31 = rt::Enum::variant_of(&_6);
    match _31 as u32 {
        1 => {
            _11 = rt::field::<_, *mut u8>(&_6, 1, 0);
            _3 = _11;
        }
        0 => {
            _12 = T3_Option::v0();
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
            _20 = T3_Option::v0();
            return _20;
        }
    }
    {
        let mut storage = core::mem::MaybeUninit::<T42_generated_5515cc7a453fbe40>::uninit();
        _22 = (&raw mut storage).cast::<u8>();
        _26 = _3;
        _25 = f99_as_slice(_26);
        _24 = f100_split_at(_25, _4);
        _23 = _24.f1;
        _27 = f100_split_at(_23, _5);
        _22.cast::<T42_generated_5515cc7a453fbe40>().write(_27);
        _30 = _22.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
        _28 = _22.cast::<*mut u8>().read();
        _21 = T1_RefSlice { f0: _28, f1: _30 };
        _2 = T3_Option::v1(_21);
    }
    return _2;
}

/// `slab::store::impl-StreamSlab::new`
pub unsafe fn f26_new(mut _0: u32, mut _1: u32) -> T7_StreamSlab {
    let mut _2: T7_StreamSlab = rt::zeroed();
    let mut _3: T8_Vec = rt::zeroed();
    let mut _4: T11_Vec = rt::zeroed();
    let mut _5: T13_Option = rt::zeroed();
    let mut _6: T13_Option = rt::zeroed();
    _3 = f101_new();
    _4 = f102_new();
    _5 = T13_Option::v0();
    _6 = T13_Option::v0();
    _2 = T7_StreamSlab { f0: _3, f1: _4, f2: _5, f3: _6, f4: _0, f5: _1 };
    return _2;
}

/// `slab::store::impl-StreamSlab::publish`
pub unsafe fn f27_publish(mut _0: *mut u8, mut _1: u32) -> T20_Option {
    let mut _2: T20_Option = rt::zeroed();
    let mut _3: u32 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: u32 = rt::zeroed();
    let mut _6: u32 = rt::zeroed();
    let mut _7: T20_Option = rt::zeroed();
    let mut _8: T25_Option = rt::zeroed();
    let mut _9: T41_MutSlice = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: T20_Option = rt::zeroed();
    let mut _14: bool = rt::zeroed();
    let mut _15: usize = rt::zeroed();
    let mut _16: *mut u8 = rt::zeroed();
    let mut _17: usize = rt::zeroed();
    let mut _18: T20_Option = rt::zeroed();
    let mut _19: u32 = rt::zeroed();
    let mut _20: T13_Option = rt::zeroed();
    let mut _21: u32 = rt::zeroed();
    let mut _22: u32 = rt::zeroed();
    let mut _23: T20_Option = rt::zeroed();
    let mut _24: usize = rt::zeroed();
    let mut _25: usize = rt::zeroed();
    let mut _26: usize = rt::zeroed();
    let mut _27: usize = rt::zeroed();
    let mut _28: T21_SliceRef = rt::zeroed();
    let mut _32: u32 = rt::zeroed();
    _32 = <T13_Option as rt::Enum>::variant(_0.wrapping_add(rt::pick(24, 48)));
    match _32 as u32 {
        1 => {
            _6 = _0.wrapping_add(rt::pick(28, 52)).cast::<u32>().read();
            _3 = _6;
        }
        0 => {
            _7 = T20_Option::v0();
            return _7;
        }
        _ => {
            rt::unreachable();
        }
    }
    _10 = _0;
    _9 = f94_deref_mut(_10);
    _11 = _3 as usize;
    _8 = f95_get_mut(_9, _11);
    _32 = rt::Enum::variant_of(&_8);
    match _32 as u32 {
        1 => {
            _12 = rt::field::<_, *mut u8>(&_8, 1, 0);
            _4 = _12;
        }
        0 => {
            _13 = T20_Option::v0();
            return _13;
        }
        _ => {
            rt::unreachable();
        }
    }
    _16 = _4;
    _15 = f103_room(_16);
    _17 = _1 as usize;
    _14 = _15 < _17;
    if _14 {
        _18 = T20_Option::v0();
        return _18;
    }
    _21 = _4.wrapping_add(rt::pick(16, 32)).cast::<u32>().read();
    _20 = f80_checked_add(_21, 1u32);
    _32 = rt::Enum::variant_of(&_20);
    match _32 as u32 {
        1 => {
            _22 = rt::field::<_, u32>(&_20, 1, 4);
            _19 = _22;
        }
        0 => {
            _23 = T20_Option::v0();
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
    _28 = T21_SliceRef { f0: _3, f1: _5, f2: _1 };
    _2 = T20_Option::v1(_28);
    return _2;
}

/// `slab::store::impl-StreamSlab::release`
pub unsafe fn f28_release(mut _0: *mut u8, mut _1: T21_SliceRef) -> () {
    let mut _2: u32 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: T25_Option = rt::zeroed();
    let mut _5: T41_MutSlice = rt::zeroed();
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
    let mut _18: T13_Option = rt::zeroed();
    let mut _19: bool = rt::zeroed();
    let mut _20: *mut u8 = rt::zeroed();
    let mut _21: *mut u8 = rt::zeroed();
    let mut _22: *mut u8 = rt::zeroed();
    let mut _23: T13_Option = rt::zeroed();
    let mut _24: *mut u8 = rt::zeroed();
    let mut _25: () = rt::zeroed();
    let mut _29: u32 = rt::zeroed();
    _2 = _1.f0;
    'b0: {
        'b1: {
            _6 = _0;
            _5 = f94_deref_mut(_6);
            _7 = _2 as usize;
            _4 = f95_get_mut(_5, _7);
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
        _10 = f88_saturating_sub(_11, 1u32);
        _3.wrapping_add(rt::pick(16, 32)).cast::<u32>().write(_10);
        return ();
    }
    _3.wrapping_add(rt::pick(16, 32)).cast::<u32>().write(0u32);
    _3.wrapping_add(rt::pick(12, 24)).cast::<usize>().write(0usize);
    'b2: {
        'b3: {
            {
                let mut storage = core::mem::MaybeUninit::<T13_Option>::uninit();
                _17 = (&raw mut storage).cast::<u8>();
                _15 = _0.wrapping_add(rt::pick(24, 48));
                _18 = T13_Option::v1(_2);
                _17.cast::<T13_Option>().write(_18);
                _16 = _17;
                _14 = f104_eq(_15, _16);
                _12 = !_14;
            }
            if _12 {
            } else {
                break 'b3;
            }
            {
                let mut storage = core::mem::MaybeUninit::<T13_Option>::uninit();
                _22 = (&raw mut storage).cast::<u8>();
                _20 = _0.wrapping_add(rt::pick(32, 56));
                _23 = T13_Option::v1(_2);
                _22.cast::<T13_Option>().write(_23);
                _21 = _22;
                _19 = f104_eq(_20, _21);
                _13 = !_19;
            }
            if _13 {
            } else {
                break 'b3;
            }
            _24 = _0.wrapping_add(rt::pick(12, 24));
            _25 = f71_push(_24, _2);
            break 'b2;
        }
    }
    return ();
}

/// `slab::store::impl-StreamSlab::slice`
pub unsafe fn f29_slice(mut _0: *mut u8, mut _1: *mut u8, mut _2: u32, mut _3: u32) -> T20_Option {
    let mut _4: T20_Option = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: u32 = rt::zeroed();
    let mut _7: bool = rt::zeroed();
    let mut _8: bool = rt::zeroed();
    let mut _9: u32 = rt::zeroed();
    let mut _10: u32 = rt::zeroed();
    let mut _11: u32 = rt::zeroed();
    let mut _12: T20_Option = rt::zeroed();
    let mut _13: T25_Option = rt::zeroed();
    let mut _14: T41_MutSlice = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _16: usize = rt::zeroed();
    let mut _17: u32 = rt::zeroed();
    let mut _18: *mut u8 = rt::zeroed();
    let mut _19: T20_Option = rt::zeroed();
    let mut _20: T13_Option = rt::zeroed();
    let mut _21: u32 = rt::zeroed();
    let mut _22: u32 = rt::zeroed();
    let mut _23: T20_Option = rt::zeroed();
    let mut _24: u32 = rt::zeroed();
    let mut _25: T13_Option = rt::zeroed();
    let mut _26: u32 = rt::zeroed();
    let mut _27: u32 = rt::zeroed();
    let mut _28: T20_Option = rt::zeroed();
    let mut _29: T21_SliceRef = rt::zeroed();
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
            _12 = T20_Option::v0();
            return _12;
        }
    }
    _15 = _0;
    _14 = f94_deref_mut(_15);
    _17 = _1.cast::<u32>().read();
    _16 = _17 as usize;
    _13 = f95_get_mut(_14, _16);
    _34 = rt::Enum::variant_of(&_13);
    match _34 as u32 {
        1 => {
            _18 = rt::field::<_, *mut u8>(&_13, 1, 0);
            _5 = _18;
        }
        0 => {
            _19 = T20_Option::v0();
            return _19;
        }
        _ => {
            rt::unreachable();
        }
    }
    _21 = _1.wrapping_add(4).cast::<u32>().read();
    _20 = f80_checked_add(_21, _2);
    _34 = rt::Enum::variant_of(&_20);
    match _34 as u32 {
        1 => {
            _22 = rt::field::<_, u32>(&_20, 1, 4);
            _6 = _22;
        }
        0 => {
            _23 = T20_Option::v0();
            return _23;
        }
        _ => {
            rt::unreachable();
        }
    }
    _26 = _5.wrapping_add(rt::pick(16, 32)).cast::<u32>().read();
    _25 = f80_checked_add(_26, 1u32);
    _34 = rt::Enum::variant_of(&_25);
    match _34 as u32 {
        1 => {
            _27 = rt::field::<_, u32>(&_25, 1, 4);
            _24 = _27;
        }
        0 => {
            _28 = T20_Option::v0();
            return _28;
        }
        _ => {
            rt::unreachable();
        }
    }
    _5.wrapping_add(rt::pick(16, 32)).cast::<u32>().write(_24);
    _30 = _1.cast::<u32>().read();
    _29 = T21_SliceRef { f0: _30, f1: _6, f2: _3 };
    _4 = T20_Option::v1(_29);
    return _4;
}

/// `slab::store::impl-StreamSlab::tail`
pub unsafe fn f30_tail(mut _0: *mut u8, mut _1: u32) -> T22_Option {
    let mut _2: T22_Option = rt::zeroed();
    let mut _3: u32 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: T13_Option = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: T40_Lane = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    let mut _11: u32 = rt::zeroed();
    let mut _12: T22_Option = rt::zeroed();
    let mut _13: T41_MutSlice = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    let mut _15: usize = rt::zeroed();
    let mut _16: T23_MutSlice = rt::zeroed();
    let mut _17: *mut u8 = rt::zeroed();
    let mut _18: T23_MutSlice = rt::zeroed();
    let mut _19: *mut u8 = rt::zeroed();
    let mut _20: T23_MutSlice = rt::zeroed();
    let mut _21: T47_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _22: *mut u8 = rt::zeroed();
    let mut _24: usize = rt::zeroed();
    let mut _25: u32 = rt::zeroed();
    let mut _28: *mut u8 = rt::zeroed();
    _9 = T40_Lane::v0();
    _10 = _1 as usize;
    _8 = _0;
    _6 = f91_writable(_8, _9, _10);
    _25 = rt::Enum::variant_of(&_6);
    match _25 as u32 {
        1 => {
            _11 = rt::field::<_, u32>(&_6, 1, 4);
            _3 = _11;
        }
        0 => {
            _12 = T22_Option::v0();
            return _12;
        }
        _ => {
            rt::unreachable();
        }
    }
    _14 = _0;
    _13 = f94_deref_mut(_14);
    _15 = _3 as usize;
    _24 = _13.f1;
    _22 = _13.f0;
    _24 = rt::Int::sub(_24, _15);
    _24 = rt::Int::sub(_24, 1usize);
    _28 = _22.cast::<T44_Slab>().wrapping_add(_15).cast::<u8>();
    _4 = _28;
    _5 = _4.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
    {
        let mut storage = core::mem::MaybeUninit::<T47_generated_5515cc7a453fbe40>::uninit();
        _17 = (&raw mut storage).cast::<u8>();
        _19 = _4;
        _18 = f105_as_mut_slice(_19);
        _24 = _18.f1;
        _22 = _18.f0;
        _20 = T23_MutSlice { f0: _22, f1: _24 };
        _21 = f106_split_at_mut(_20, _5);
        _17.cast::<T47_generated_5515cc7a453fbe40>().write(_21);
        _24 = _17.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
        _22 = _17.wrapping_add(rt::pick(8, 16)).cast::<*mut u8>().read();
        _16 = T23_MutSlice { f0: _22, f1: _24 };
        _2 = T22_Option::v1(_16);
    }
    return _2;
}

/// `slab::store::impl-StreamSlab::trim`
pub unsafe fn f31_trim(mut _0: *mut u8) -> () {
    let mut _1: T25_Option = rt::zeroed();
    let mut _2: T43_RefSlice = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: bool = rt::zeroed();
    let mut _6: u32 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: T48_Option = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _13: u32 = rt::zeroed();
    let mut _14: () = rt::zeroed();
    'b0: {
        'l1: loop {
            'b2: {
                'b3: {
                    _3 = _0;
                    _2 = f97_deref(_3);
                    _1 = f107_last(_2);
                    _13 = rt::Enum::variant_of(&_1);
                    match _13 as u32 {
                        1 => {
                        }
                        _ => {
                            break 'b3;
                        }
                    }
                    _4 = rt::field::<_, *mut u8>(&_1, 1, 0);
                    _6 = _4.wrapping_add(rt::pick(16, 32)).cast::<u32>().read();
                    _5 = _6 > 0u32;
                    if _5 {
                        return ();
                    }
                    {
                        let mut storage = core::mem::MaybeUninit::<T48_Option>::uninit();
                        _7 = (&raw mut storage).cast::<u8>();
                        _8 = _0;
                        _9 = f108_pop(_8);
                        _7.cast::<T48_Option>().write(_9);
                        _10 = _7;
                        _14 = f109_drop(_10);
                    }
                    break 'b2;
                }
                break 'b0;
            }
        }
    }
    return ();
}

/// `slab::cases::cache_cases`
pub unsafe fn f32_cache_cases(mut _0: T1_RefSlice) -> u64 {
    let mut _1: u64 = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: u64 = rt::zeroed();
    let mut _5: u64 = rt::zeroed();
    let mut _6: T1_RefSlice = rt::zeroed();
    let mut _7: T6_Cache = rt::zeroed();
    let mut _8: T49_Vec = rt::zeroed();
    let mut _9: i32 = rt::zeroed();
    let mut _10: i32 = rt::zeroed();
    let mut _11: i32 = rt::zeroed();
    let mut _12: i32 = rt::zeroed();
    let mut _13: bool = rt::zeroed();
    let mut _14: i32 = rt::zeroed();
    let mut _15: i32 = rt::zeroed();
    let mut _16: T13_Option = rt::zeroed();
    let mut _17: *mut u8 = rt::zeroed();
    let mut _18: T51_Iter = rt::zeroed();
    let mut _19: *mut u8 = rt::zeroed();
    let mut _20: T25_Option = rt::zeroed();
    let mut _21: *mut u8 = rt::zeroed();
    let mut _22: *mut u8 = rt::zeroed();
    let mut _23: usize = rt::zeroed();
    let mut _24: T1_RefSlice = rt::zeroed();
    let mut _25: u64 = rt::zeroed();
    let mut _26: u8 = rt::zeroed();
    let mut _27: u8 = rt::zeroed();
    let mut _28: T1_RefSlice = rt::zeroed();
    let mut _29: *mut u8 = rt::zeroed();
    let mut _30: T1_RefSlice = rt::zeroed();
    let mut _31: usize = rt::zeroed();
    let mut _32: usize = rt::zeroed();
    let mut _33: T42_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _34: T1_RefSlice = rt::zeroed();
    let mut _35: usize = rt::zeroed();
    let mut _36: u8 = rt::zeroed();
    let mut _37: u8 = rt::zeroed();
    let mut _38: u8 = rt::zeroed();
    let mut _39: T2_Option = rt::zeroed();
    let mut _41: *mut u8 = rt::zeroed();
    let mut _42: u32 = rt::zeroed();
    let mut _43: u32 = rt::zeroed();
    let mut _44: T0_GroupId = rt::zeroed();
    let mut _46: *mut u8 = rt::zeroed();
    let mut _47: T52_Written = rt::zeroed();
    let mut _48: T0_GroupId = rt::zeroed();
    let mut _49: T45_Vec = rt::zeroed();
    let mut _50: () = rt::zeroed();
    let mut _51: T25_Option = rt::zeroed();
    let mut _52: T56_MutSlice = rt::zeroed();
    let mut _53: *mut u8 = rt::zeroed();
    let mut _54: *mut u8 = rt::zeroed();
    let mut _55: u32 = rt::zeroed();
    let mut _57: *mut u8 = rt::zeroed();
    let mut _58: T0_GroupId = rt::zeroed();
    let mut _59: T1_RefSlice = rt::zeroed();
    let mut _61: *mut u8 = rt::zeroed();
    let mut _62: T1_RefSlice = rt::zeroed();
    let mut _63: T1_RefSlice = rt::zeroed();
    let mut _64: T1_RefSlice = rt::zeroed();
    let mut _65: usize = rt::zeroed();
    let mut _66: () = rt::zeroed();
    let mut _67: T25_Option = rt::zeroed();
    let mut _68: T56_MutSlice = rt::zeroed();
    let mut _69: *mut u8 = rt::zeroed();
    let mut _70: *mut u8 = rt::zeroed();
    let mut _71: bool = rt::zeroed();
    let mut _73: *mut u8 = rt::zeroed();
    let mut _74: T0_GroupId = rt::zeroed();
    let mut _75: T1_RefSlice = rt::zeroed();
    let mut _77: *mut u8 = rt::zeroed();
    let mut _78: T1_RefSlice = rt::zeroed();
    let mut _79: () = rt::zeroed();
    let mut _80: T25_Option = rt::zeroed();
    let mut _81: T55_RefSlice = rt::zeroed();
    let mut _82: *mut u8 = rt::zeroed();
    let mut _83: *mut u8 = rt::zeroed();
    let mut _84: bool = rt::zeroed();
    let mut _86: *mut u8 = rt::zeroed();
    let mut _87: T0_GroupId = rt::zeroed();
    let mut _88: T25_Option = rt::zeroed();
    let mut _89: T55_RefSlice = rt::zeroed();
    let mut _90: *mut u8 = rt::zeroed();
    let mut _91: *mut u8 = rt::zeroed();
    let mut _93: *mut u8 = rt::zeroed();
    let mut _94: T0_GroupId = rt::zeroed();
    let mut _95: () = rt::zeroed();
    let mut _96: T25_Option = rt::zeroed();
    let mut _97: T56_MutSlice = rt::zeroed();
    let mut _98: *mut u8 = rt::zeroed();
    let mut _99: *mut u8 = rt::zeroed();
    let mut _100: bool = rt::zeroed();
    let mut _102: *mut u8 = rt::zeroed();
    let mut _103: T0_GroupId = rt::zeroed();
    let mut _104: u32 = rt::zeroed();
    let mut _105: u32 = rt::zeroed();
    let mut _106: T25_Option = rt::zeroed();
    let mut _107: T56_MutSlice = rt::zeroed();
    let mut _108: *mut u8 = rt::zeroed();
    let mut _109: *mut u8 = rt::zeroed();
    let mut _110: bool = rt::zeroed();
    let mut _111: u32 = rt::zeroed();
    let mut _112: u32 = rt::zeroed();
    let mut _113: u32 = rt::zeroed();
    let mut _115: *mut u8 = rt::zeroed();
    let mut _116: T0_GroupId = rt::zeroed();
    let mut _117: () = rt::zeroed();
    let mut _118: u64 = rt::zeroed();
    let mut _119: u64 = rt::zeroed();
    let mut _120: u64 = rt::zeroed();
    let mut _121: *mut u8 = rt::zeroed();
    let mut _122: () = rt::zeroed();
    let mut _123: u32 = rt::zeroed();
    let mut _125: *mut u8 = rt::zeroed();
    let mut _126: u64 = rt::zeroed();
    let mut _127: u32 = rt::zeroed();
    let mut _129: bool = rt::zeroed();
    let mut _131: *mut u8 = rt::zeroed();
    let mut _132: u32 = rt::zeroed();
    let mut _133: u32 = rt::zeroed();
    let mut _134: () = rt::zeroed();
    let mut _136: *mut u8 = rt::zeroed();
    let mut _137: u64 = rt::zeroed();
    let mut _138: u64 = rt::zeroed();
    let mut _139: () = rt::zeroed();
    let mut _140: T25_Option = rt::zeroed();
    let mut _141: T55_RefSlice = rt::zeroed();
    let mut _142: *mut u8 = rt::zeroed();
    let mut _143: *mut u8 = rt::zeroed();
    let mut _144: T4_Option = rt::zeroed();
    let mut _145: *mut u8 = rt::zeroed();
    let mut _146: T0_GroupId = rt::zeroed();
    let mut _147: *mut u8 = rt::zeroed();
    let mut _148: T5_Frame = rt::zeroed();
    let mut _149: u64 = rt::zeroed();
    let mut _150: u64 = rt::zeroed();
    let mut _151: u32 = rt::zeroed();
    let mut _152: *mut u8 = rt::zeroed();
    let mut _153: u64 = rt::zeroed();
    let mut _154: u32 = rt::zeroed();
    let mut _155: *mut u8 = rt::zeroed();
    let mut _156: u64 = rt::zeroed();
    let mut _157: u64 = rt::zeroed();
    let mut _158: u64 = rt::zeroed();
    let mut _159: *mut u8 = rt::zeroed();
    let mut _160: u64 = rt::zeroed();
    let mut _161: u64 = rt::zeroed();
    let mut _162: u64 = rt::zeroed();
    let mut _163: u64 = rt::zeroed();
    let mut _164: *mut u8 = rt::zeroed();
    let mut _165: u64 = rt::zeroed();
    let mut _166: *mut u8 = rt::zeroed();
    let mut _167: bool = rt::zeroed();
    let mut _168: usize = rt::zeroed();
    let mut _169: *mut u8 = rt::zeroed();
    let mut _170: *mut u8 = rt::zeroed();
    let mut _171: *mut u8 = rt::zeroed();
    let mut _172: T53_Location = rt::zeroed();
    let mut _173: T52_Written = rt::zeroed();
    let mut _174: T54_Iter = rt::zeroed();
    let mut _175: T55_RefSlice = rt::zeroed();
    let mut _176: *mut u8 = rt::zeroed();
    let mut _177: *mut u8 = rt::zeroed();
    let mut _178: T25_Option = rt::zeroed();
    let mut _179: *mut u8 = rt::zeroed();
    let mut _180: *mut u8 = rt::zeroed();
    let mut _181: u64 = rt::zeroed();
    let mut _182: T57_Option = rt::zeroed();
    let mut _183: *mut u8 = rt::zeroed();
    let mut _184: bool = rt::zeroed();
    let mut _185: bool = rt::zeroed();
    let mut _186: u32 = rt::zeroed();
    let mut _187: u64 = rt::zeroed();
    let mut _188: *mut u8 = rt::zeroed();
    let mut _190: usize = rt::zeroed();
    let mut _191: u32 = rt::zeroed();
    let mut _192: () = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T6_Cache>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T49_Vec>::uninit();
            _3 = (&raw mut storage).cast::<u8>();
            _7 = f10_new(64u32, 8u32, 600u64);
            _2.cast::<T6_Cache>().write(_7);
            _8 = f110_new();
            _3.cast::<T49_Vec>().write(_8);
            _4 = 14695981039346656037u64;
            _5 = 0u64;
            _6 = _0;
            _9 = 0i32;
            'b0: {
                'b1: {
                    _10 = _9;
                    _11 = 3i32;
                    'b2: {
                        'b3: {
                            _12 = _11;
                            'b4: {
                                'l5: loop {
                                    _13 = _10 < _12;
                                    if _13 {
                                        _14 = _10;
                                        _15 = _10.wrapping_add(1i32);
                                        _10 = _15;
                                        _17 = _2;
                                        _16 = f11_open(_17);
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
            _18 = f111_iter(_0);
            'b6: {
                'b7: {
                    {
                        let mut storage = core::mem::MaybeUninit::<T51_Iter>::uninit();
                        _19 = (&raw mut storage).cast::<u8>();
                        _19.cast::<T51_Iter>().write(_18);
                        'b8: {
                            'l9: loop {
                                _21 = _19;
                                _20 = f112_next(_21);
                                _191 = rt::Enum::variant_of(&_20);
                                match _191 as u32 {
                                    1 => {
                                        _22 = rt::field::<_, *mut u8>(&_20, 1, 0);
                                        _27 = _22.read();
                                        _26 = rt::Int::div(_27, 16u8);
                                        _23 = _26 as usize;
                                        {
                                            let mut storage = core::mem::MaybeUninit::<T42_generated_5515cc7a453fbe40>::uninit();
                                            _29 = (&raw mut storage).cast::<u8>();
                                            _30 = _6;
                                            _32 = f93_len(_6);
                                            _31 = f113_min(_32, 1usize);
                                            _33 = f100_split_at(_30, _31);
                                            _29.cast::<T42_generated_5515cc7a453fbe40>().write(_33);
                                            _190 = _29.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
                                            _188 = _29.wrapping_add(rt::pick(8, 16)).cast::<*mut u8>().read();
                                            _28 = T1_RefSlice { f0: _188, f1: _190 };
                                            _6 = _28;
                                        }
                                        _190 = _6.f1;
                                        _188 = _6.f0;
                                        _34 = T1_RefSlice { f0: _188, f1: _190 };
                                        _35 = rt::Int::mul(_23, 5usize);
                                        _24 = f114_payload(_34, _35);
                                        _38 = _22.read();
                                        _36 = rt::Int::rem(_38, 16u8);
                                        'b10: {
                                            _37 = _36;
                                            match _37 as u8 {
                                                0 | 1 | 2 => {
                                                    'b11: {
                                                        _43 = rt::exact!(_23, usize, u32);
                                                        _42 = rt::Int::rem(_43, 4u32);
                                                        _41 = _2;
                                                        _39 = f3_begin(_41, _42);
                                                        _191 = rt::Enum::variant_of(&_39);
                                                        match _191 as u32 {
                                                            1 => {
                                                                _44 = rt::field::<_, T0_GroupId>(&_39, 1, 8);
                                                                _48 = _44;
                                                                _49 = f115_new();
                                                                _47 = T52_Written { f0: _48, f1: _49, f2: 0u32 };
                                                                _46 = _3;
                                                                _50 = f116_push(_46, _47);
                                                                _25 = 1u64;
                                                            }
                                                            0 => {
                                                                _25 = 0u64;
                                                            }
                                                            _ => {
                                                                rt::unreachable();
                                                            }
                                                        }
                                                        break 'b10;
                                                    }
                                                }
                                                3 | 4 | 5 => {
                                                    'b12: {
                                                        _53 = _3;
                                                        _52 = f117_deref_mut(_53);
                                                        _51 = f118_last_mut(_52);
                                                        _191 = rt::Enum::variant_of(&_51);
                                                        match _191 as u32 {
                                                            1 => {
                                                                _54 = rt::field::<_, *mut u8>(&_51, 1, 0);
                                                                _58 = _54.cast::<T0_GroupId>().read();
                                                                _190 = _24.f1;
                                                                _188 = _24.f0;
                                                                _59 = T1_RefSlice { f0: _188, f1: _190 };
                                                                _57 = _2;
                                                                _55 = f2_append(_57, _58, _59);
                                                                _190 = _24.f1;
                                                                _188 = _24.f0;
                                                                _64 = T1_RefSlice { f0: _188, f1: _190 };
                                                                _65 = _55 as usize;
                                                                _63 = f114_payload(_64, _65);
                                                                _190 = _63.f1;
                                                                _188 = _63.f0;
                                                                _62 = T1_RefSlice { f0: _188, f1: _190 };
                                                                _61 = _54.wrapping_add(16);
                                                                _66 = f119_extend_from_slice(_61, _62);
                                                                _25 = _55 as u64;
                                                            }
                                                            0 => {
                                                                _25 = 1000u64;
                                                            }
                                                            _ => {
                                                                rt::unreachable();
                                                            }
                                                        }
                                                        break 'b10;
                                                    }
                                                }
                                                6 | 7 => {
                                                    'b13: {
                                                        _69 = _3;
                                                        _68 = f117_deref_mut(_69);
                                                        _67 = f120_get_mut(_68, _23);
                                                        _191 = rt::Enum::variant_of(&_67);
                                                        match _191 as u32 {
                                                            1 => {
                                                                _70 = rt::field::<_, *mut u8>(&_67, 1, 0);
                                                                _74 = _70.cast::<T0_GroupId>().read();
                                                                _190 = _24.f1;
                                                                _188 = _24.f0;
                                                                _75 = T1_RefSlice { f0: _188, f1: _190 };
                                                                _73 = _2;
                                                                _71 = f13_push(_73, _74, _75);
                                                                if _71 {
                                                                    _190 = _24.f1;
                                                                    _188 = _24.f0;
                                                                    _78 = T1_RefSlice { f0: _188, f1: _190 };
                                                                    _77 = _70.wrapping_add(16);
                                                                    _79 = f119_extend_from_slice(_77, _78);
                                                                }
                                                                _25 = _71 as u64;
                                                            }
                                                            0 => {
                                                                _25 = 1000u64;
                                                            }
                                                            _ => {
                                                                rt::unreachable();
                                                            }
                                                        }
                                                        break 'b10;
                                                    }
                                                }
                                                8 => {
                                                    'b14: {
                                                        _82 = _3;
                                                        _81 = f121_deref(_82);
                                                        _80 = f122_last(_81);
                                                        _191 = rt::Enum::variant_of(&_80);
                                                        match _191 as u32 {
                                                            1 => {
                                                                _83 = rt::field::<_, *mut u8>(&_80, 1, 0);
                                                                _87 = _83.cast::<T0_GroupId>().read();
                                                                _86 = _2;
                                                                _84 = f7_finish(_86, _87);
                                                                _25 = _84 as u64;
                                                            }
                                                            0 => {
                                                                _25 = 1000u64;
                                                            }
                                                            _ => {
                                                                rt::unreachable();
                                                            }
                                                        }
                                                        break 'b10;
                                                    }
                                                }
                                                9 => {
                                                    'b15: {
                                                        _90 = _3;
                                                        _89 = f121_deref(_90);
                                                        _88 = f123_get(_89, _23);
                                                        _191 = rt::Enum::variant_of(&_88);
                                                        match _191 as u32 {
                                                            1 => {
                                                                _91 = rt::field::<_, *mut u8>(&_88, 1, 0);
                                                                _94 = _91.cast::<T0_GroupId>().read();
                                                                _93 = _2;
                                                                _95 = f15_touch(_93, _94);
                                                                _25 = 0u64;
                                                            }
                                                            0 => {
                                                                _25 = 1000u64;
                                                            }
                                                            _ => {
                                                                rt::unreachable();
                                                            }
                                                        }
                                                        break 'b10;
                                                    }
                                                }
                                                10 => {
                                                    'b16: {
                                                        _98 = _3;
                                                        _97 = f117_deref_mut(_98);
                                                        _96 = f120_get_mut(_97, _23);
                                                        _191 = rt::Enum::variant_of(&_96);
                                                        match _191 as u32 {
                                                            1 => {
                                                                _99 = rt::field::<_, *mut u8>(&_96, 1, 0);
                                                                _103 = _99.cast::<T0_GroupId>().read();
                                                                _102 = _2;
                                                                _100 = f12_pin(_102, _103);
                                                                if _100 {
                                                                    _105 = _99.wrapping_add(rt::pick(28, 40)).cast::<u32>().read();
                                                                    _104 = f67_saturating_add(_105, 1u32);
                                                                    _99.wrapping_add(rt::pick(28, 40)).cast::<u32>().write(_104);
                                                                }
                                                                _25 = _100 as u64;
                                                            }
                                                            0 => {
                                                                _25 = 1000u64;
                                                            }
                                                            _ => {
                                                                rt::unreachable();
                                                            }
                                                        }
                                                        break 'b10;
                                                    }
                                                }
                                                11 => {
                                                    'b17: {
                                                        _108 = _3;
                                                        _107 = f117_deref_mut(_108);
                                                        _106 = f120_get_mut(_107, _23);
                                                        _191 = rt::Enum::variant_of(&_106);
                                                        match _191 as u32 {
                                                            1 => {
                                                                _109 = rt::field::<_, *mut u8>(&_106, 1, 0);
                                                                _111 = _109.wrapping_add(rt::pick(28, 40)).cast::<u32>().read();
                                                                _110 = _111 > 0u32;
                                                                if _110 {
                                                                    _112 = _109.wrapping_add(rt::pick(28, 40)).cast::<u32>().read();
                                                                    _113 = rt::Int::sub(_112, 1u32);
                                                                    _109.wrapping_add(rt::pick(28, 40)).cast::<u32>().write(_113);
                                                                    _116 = _109.cast::<T0_GroupId>().read();
                                                                    _115 = _2;
                                                                    _117 = f16_unpin(_115, _116);
                                                                }
                                                                _25 = 0u64;
                                                            }
                                                            0 => {
                                                                _25 = 1000u64;
                                                            }
                                                            _ => {
                                                                rt::unreachable();
                                                            }
                                                        }
                                                        break 'b10;
                                                    }
                                                }
                                                12 => {
                                                    'b18: {
                                                        _119 = _5;
                                                        _120 = _23 as u64;
                                                        _118 = f124_saturating_add(_119, _120);
                                                        _5 = _118;
                                                        _121 = _2;
                                                        _122 = f0_advance(_121, _5);
                                                        _25 = 0u64;
                                                        break 'b10;
                                                    }
                                                }
                                                13 => {
                                                    'b19: {
                                                        _126 = _5;
                                                        _127 = rt::exact!(_23, usize, u32);
                                                        _125 = _2;
                                                        _123 = f6_expire(_125, _126, _127);
                                                        _25 = _123 as u64;
                                                        break 'b10;
                                                    }
                                                }
                                                14 => {
                                                    'b20: {
                                                        _129 = _23 > 13usize;
                                                        if _129 {
                                                        } else {
                                                            break 'b20;
                                                        }
                                                        _133 = rt::exact!(_23, usize, u32);
                                                        _132 = rt::Int::rem(_133, 2u32);
                                                        _131 = _2;
                                                        _134 = f5_close(_131, _132);
                                                        _25 = 0u64;
                                                        break 'b10;
                                                    }
                                                    'b21: {
                                                        _138 = _23 as u64;
                                                        _137 = rt::Int::mul(_138, 100u64);
                                                        _136 = _2;
                                                        _139 = f14_resize(_136, _137);
                                                        _25 = 0u64;
                                                        break 'b10;
                                                    }
                                                }
                                                _ => {
                                                }
                                            }
                                            'b22: {
                                                _142 = _3;
                                                _141 = f121_deref(_142);
                                                _140 = f123_get(_141, _23);
                                                _191 = rt::Enum::variant_of(&_140);
                                                match _191 as u32 {
                                                    1 => {
                                                        _143 = rt::field::<_, *mut u8>(&_140, 1, 0);
                                                        _145 = _2;
                                                        _146 = _143.cast::<T0_GroupId>().read();
                                                        _144 = f8_frame(_145, _146, 1u32);
                                                        _191 = rt::Enum::variant_of(&_144);
                                                        match _191 as u32 {
                                                            1 => {
                                                                {
                                                                    let mut storage = core::mem::MaybeUninit::<T5_Frame>::uninit();
                                                                    _147 = (&raw mut storage).cast::<u8>();
                                                                    _148 = rt::field::<_, T5_Frame>(&_144, 1, 4);
                                                                    _147.cast::<T5_Frame>().write(_148);
                                                                    _152 = _147;
                                                                    _151 = f19_first(_152);
                                                                    _150 = _151 as u64;
                                                                    _149 = f125_wrapping_mul(_150, 1000u64);
                                                                    _155 = _147;
                                                                    _154 = f18_end(_155);
                                                                    _153 = _154 as u64;
                                                                    _25 = f126_wrapping_add(_149, _153);
                                                                }
                                                            }
                                                            0 => {
                                                                _25 = 1000u64;
                                                            }
                                                            _ => {
                                                                rt::unreachable();
                                                            }
                                                        }
                                                    }
                                                    0 => {
                                                        _25 = 1001u64;
                                                    }
                                                    _ => {
                                                        rt::unreachable();
                                                    }
                                                }
                                                break 'b10;
                                            }
                                        }
                                        _157 = f127_fold(_4, _25);
                                        _159 = _2;
                                        _158 = f17_used(_159);
                                        _156 = f127_fold(_157, _158);
                                        _4 = _156;
                                        _162 = _4;
                                        _164 = _2;
                                        _163 = f9_kept(_164);
                                        _161 = f127_fold(_162, _163);
                                        _166 = _2;
                                        _165 = f1_allocated(_166);
                                        _160 = f127_fold(_161, _165);
                                        _4 = _160;
                                        _169 = _3;
                                        _168 = f128_len(_169);
                                        _167 = _168 > 15usize;
                                        if _167 {
                                            {
                                                let mut storage = core::mem::MaybeUninit::<T52_Written>::uninit();
                                                _170 = (&raw mut storage).cast::<u8>();
                                                _171 = _3;
                                                _172 = T53_Location::v0();
                                                _173 = f129_swap_remove(_171, 0usize, _172);
                                                _170.cast::<T52_Written>().write(_173);
                                                _188 = _170;
                                                _192 = f130_drop(_188);
                                            }
                                        }
                                        _176 = _3;
                                        _175 = f121_deref(_176);
                                        _174 = f131_iter(_175);
                                        'b23: {
                                            'b24: {
                                                {
                                                    let mut storage = core::mem::MaybeUninit::<T54_Iter>::uninit();
                                                    _177 = (&raw mut storage).cast::<u8>();
                                                    _177.cast::<T54_Iter>().write(_174);
                                                    'b25: {
                                                        'l26: loop {
                                                            _179 = _177;
                                                            _178 = f132_next(_179);
                                                            _191 = rt::Enum::variant_of(&_178);
                                                            match _191 as u32 {
                                                                1 => {
                                                                    _180 = rt::field::<_, *mut u8>(&_178, 1, 0);
                                                                    _183 = _2;
                                                                    _182 = f133_matches(_183, _180);
                                                                    _191 = rt::Enum::variant_of(&_182);
                                                                    match _191 as u32 {
                                                                        1 => {
                                                                            _184 = rt::field::<_, bool>(&_182, 1, 0);
                                                                            if _184 {
                                                                                _181 = 1u64;
                                                                            } else {
                                                                                _188 = _177;
                                                                                _192 = f134_drop(_188);
                                                                                _188 = _19;
                                                                                _192 = f135_drop(_188);
                                                                                _188 = _3;
                                                                                _192 = f136_drop(_188);
                                                                                _188 = _2;
                                                                                _192 = f34_drop(_188);
                                                                                return 0u64;
                                                                            }
                                                                        }
                                                                        0 => {
                                                                            _186 = _180.wrapping_add(rt::pick(28, 40)).cast::<u32>().read();
                                                                            _185 = _186 > 0u32;
                                                                            if _185 {
                                                                                _188 = _177;
                                                                                _192 = f134_drop(_188);
                                                                                _188 = _19;
                                                                                _192 = f135_drop(_188);
                                                                                _188 = _3;
                                                                                _192 = f136_drop(_188);
                                                                                _188 = _2;
                                                                                _192 = f34_drop(_188);
                                                                                return 0u64;
                                                                            }
                                                                            _181 = 2u64;
                                                                        }
                                                                        _ => {
                                                                            rt::unreachable();
                                                                        }
                                                                    }
                                                                    _187 = f127_fold(_4, _181);
                                                                    _4 = _187;
                                                                }
                                                                0 => {
                                                                    break 'b25;
                                                                }
                                                                _ => {
                                                                    rt::unreachable();
                                                                }
                                                            }
                                                        }
                                                    }
                                                    _188 = _177;
                                                    _192 = f134_drop(_188);
                                                }
                                                break 'b23;
                                            }
                                        }
                                    }
                                    0 => {
                                        break 'b8;
                                    }
                                    _ => {
                                        rt::unreachable();
                                    }
                                }
                            }
                        }
                        _188 = _19;
                        _192 = f135_drop(_188);
                    }
                    break 'b6;
                }
            }
            _1 = _4 | 1u64;
            _188 = _3;
            _192 = f136_drop(_188);
            _188 = _2;
            _192 = f34_drop(_188);
        }
    }
    return _1;
}

/// `slab::cases::store_cases`
pub unsafe fn f33_store_cases(mut _0: T1_RefSlice) -> u64 {
    let mut _1: u64 = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: u64 = rt::zeroed();
    let mut _5: T1_RefSlice = rt::zeroed();
    let mut _6: T7_StreamSlab = rt::zeroed();
    let mut _7: T58_Vec = rt::zeroed();
    let mut _8: T51_Iter = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: T25_Option = rt::zeroed();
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
    let mut _23: T42_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _24: T1_RefSlice = rt::zeroed();
    let mut _25: usize = rt::zeroed();
    let mut _26: u8 = rt::zeroed();
    let mut _27: u8 = rt::zeroed();
    let mut _28: u8 = rt::zeroed();
    let mut _29: T20_Option = rt::zeroed();
    let mut _31: *mut u8 = rt::zeroed();
    let mut _32: T1_RefSlice = rt::zeroed();
    let mut _33: *mut u8 = rt::zeroed();
    let mut _34: T21_SliceRef = rt::zeroed();
    let mut _35: u32 = rt::zeroed();
    let mut _36: *mut u8 = rt::zeroed();
    let mut _38: *mut u8 = rt::zeroed();
    let mut _39: T60_Held = rt::zeroed();
    let mut _40: T21_SliceRef = rt::zeroed();
    let mut _41: T45_Vec = rt::zeroed();
    let mut _42: T1_RefSlice = rt::zeroed();
    let mut _43: T1_RefSlice = rt::zeroed();
    let mut _44: T1_RefSlice = rt::zeroed();
    let mut _45: usize = rt::zeroed();
    let mut _46: () = rt::zeroed();
    let mut _47: T20_Option = rt::zeroed();
    let mut _49: *mut u8 = rt::zeroed();
    let mut _50: T1_RefSlice = rt::zeroed();
    let mut _51: T21_SliceRef = rt::zeroed();
    let mut _53: *mut u8 = rt::zeroed();
    let mut _54: T60_Held = rt::zeroed();
    let mut _55: T21_SliceRef = rt::zeroed();
    let mut _56: T45_Vec = rt::zeroed();
    let mut _57: T1_RefSlice = rt::zeroed();
    let mut _58: () = rt::zeroed();
    let mut _59: T25_Option = rt::zeroed();
    let mut _60: T63_MutSlice = rt::zeroed();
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
    let mut _75: T25_Option = rt::zeroed();
    let mut _76: T62_RefSlice = rt::zeroed();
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
    let mut _87: T42_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _88: T45_Vec = rt::zeroed();
    let mut _89: T20_Option = rt::zeroed();
    let mut _91: *mut u8 = rt::zeroed();
    let mut _92: *mut u8 = rt::zeroed();
    let mut _93: u32 = rt::zeroed();
    let mut _94: u32 = rt::zeroed();
    let mut _95: usize = rt::zeroed();
    let mut _96: *mut u8 = rt::zeroed();
    let mut _97: T21_SliceRef = rt::zeroed();
    let mut _99: *mut u8 = rt::zeroed();
    let mut _100: T60_Held = rt::zeroed();
    let mut _101: () = rt::zeroed();
    let mut _102: T45_Vec = rt::zeroed();
    let mut _103: T25_Option = rt::zeroed();
    let mut _104: T62_RefSlice = rt::zeroed();
    let mut _105: *mut u8 = rt::zeroed();
    let mut _106: *mut u8 = rt::zeroed();
    let mut _107: bool = rt::zeroed();
    let mut _108: *mut u8 = rt::zeroed();
    let mut _109: *mut u8 = rt::zeroed();
    let mut _111: *mut u8 = rt::zeroed();
    let mut _112: *mut u8 = rt::zeroed();
    let mut _113: u32 = rt::zeroed();
    let mut _114: *mut u8 = rt::zeroed();
    let mut _115: T20_Option = rt::zeroed();
    let mut _116: T22_Option = rt::zeroed();
    let mut _118: *mut u8 = rt::zeroed();
    let mut _119: u32 = rt::zeroed();
    let mut _120: T23_MutSlice = rt::zeroed();
    let mut _121: usize = rt::zeroed();
    let mut _122: usize = rt::zeroed();
    let mut _123: T1_RefSlice = rt::zeroed();
    let mut _124: usize = rt::zeroed();
    let mut _125: *mut u8 = rt::zeroed();
    let mut _126: T23_MutSlice = rt::zeroed();
    let mut _128: T23_MutSlice = rt::zeroed();
    let mut _129: T1_RefSlice = rt::zeroed();
    let mut _130: *mut u8 = rt::zeroed();
    let mut _131: () = rt::zeroed();
    let mut _132: T47_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _133: T42_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _134: T53_Location = rt::zeroed();
    let mut _135: T20_Option = rt::zeroed();
    let mut _137: *mut u8 = rt::zeroed();
    let mut _138: u32 = rt::zeroed();
    let mut _139: T21_SliceRef = rt::zeroed();
    let mut _141: *mut u8 = rt::zeroed();
    let mut _142: T60_Held = rt::zeroed();
    let mut _143: T21_SliceRef = rt::zeroed();
    let mut _144: T45_Vec = rt::zeroed();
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
    let mut _158: T21_SliceRef = rt::zeroed();
    let mut _159: *mut u8 = rt::zeroed();
    let mut _160: *mut u8 = rt::zeroed();
    let mut _161: () = rt::zeroed();
    let mut _162: T53_Location = rt::zeroed();
    let mut _163: T60_Held = rt::zeroed();
    let mut _164: bool = rt::zeroed();
    let mut _165: usize = rt::zeroed();
    let mut _166: *mut u8 = rt::zeroed();
    let mut _168: *mut u8 = rt::zeroed();
    let mut _169: T21_SliceRef = rt::zeroed();
    let mut _170: *mut u8 = rt::zeroed();
    let mut _171: *mut u8 = rt::zeroed();
    let mut _172: () = rt::zeroed();
    let mut _173: T53_Location = rt::zeroed();
    let mut _174: T60_Held = rt::zeroed();
    let mut _175: u64 = rt::zeroed();
    let mut _176: u64 = rt::zeroed();
    let mut _177: u64 = rt::zeroed();
    let mut _178: *mut u8 = rt::zeroed();
    let mut _179: T61_Iter = rt::zeroed();
    let mut _180: T62_RefSlice = rt::zeroed();
    let mut _181: *mut u8 = rt::zeroed();
    let mut _182: *mut u8 = rt::zeroed();
    let mut _183: T25_Option = rt::zeroed();
    let mut _184: *mut u8 = rt::zeroed();
    let mut _185: *mut u8 = rt::zeroed();
    let mut _186: T3_Option = rt::zeroed();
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
        let mut storage = core::mem::MaybeUninit::<T7_StreamSlab>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T58_Vec>::uninit();
            _3 = (&raw mut storage).cast::<u8>();
            _6 = f26_new(64u32, 4u32);
            _2.cast::<T7_StreamSlab>().write(_6);
            _7 = f137_new();
            _3.cast::<T58_Vec>().write(_7);
            _4 = 14695981039346656037u64;
            _5 = _0;
            _8 = f111_iter(_0);
            'b0: {
                'b1: {
                    {
                        let mut storage = core::mem::MaybeUninit::<T51_Iter>::uninit();
                        _9 = (&raw mut storage).cast::<u8>();
                        _9.cast::<T51_Iter>().write(_8);
                        'b2: {
                            'l3: loop {
                                _11 = _9;
                                _10 = f112_next(_11);
                                _205 = rt::Enum::variant_of(&_10);
                                match _205 as u32 {
                                    1 => {
                                        _12 = rt::field::<_, *mut u8>(&_10, 1, 0);
                                        _17 = _12.read();
                                        _16 = rt::Int::div(_17, 8u8);
                                        _13 = _16 as usize;
                                        {
                                            let mut storage = core::mem::MaybeUninit::<T42_generated_5515cc7a453fbe40>::uninit();
                                            _19 = (&raw mut storage).cast::<u8>();
                                            _20 = _5;
                                            _22 = f93_len(_5);
                                            _21 = f113_min(_22, 1usize);
                                            _23 = f100_split_at(_20, _21);
                                            _19.cast::<T42_generated_5515cc7a453fbe40>().write(_23);
                                            _204 = _19.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
                                            _202 = _19.wrapping_add(rt::pick(8, 16)).cast::<*mut u8>().read();
                                            _18 = T1_RefSlice { f0: _202, f1: _204 };
                                            _5 = _18;
                                        }
                                        _204 = _5.f1;
                                        _202 = _5.f0;
                                        _24 = T1_RefSlice { f0: _202, f1: _204 };
                                        _25 = rt::Int::mul(_13, 3usize);
                                        _14 = f114_payload(_24, _25);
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
                                                        _29 = f22_append(_31, _32);
                                                        _205 = rt::Enum::variant_of(&_29);
                                                        match _205 as u32 {
                                                            1 => {
                                                                {
                                                                    let mut storage = core::mem::MaybeUninit::<T21_SliceRef>::uninit();
                                                                    _33 = (&raw mut storage).cast::<u8>();
                                                                    _34 = rt::field::<_, T21_SliceRef>(&_29, 1, 4);
                                                                    _33.cast::<T21_SliceRef>().write(_34);
                                                                    _36 = _33;
                                                                    _35 = f20_len(_36);
                                                                    _40 = _33.cast::<T21_SliceRef>().read();
                                                                    _204 = _14.f1;
                                                                    _202 = _14.f0;
                                                                    _44 = T1_RefSlice { f0: _202, f1: _204 };
                                                                    _45 = _35 as usize;
                                                                    _43 = f114_payload(_44, _45);
                                                                    _204 = _43.f1;
                                                                    _202 = _43.f0;
                                                                    _42 = T1_RefSlice { f0: _202, f1: _204 };
                                                                    _41 = f138_copy(_42);
                                                                    _39 = T60_Held { f0: _40, f1: _41 };
                                                                    _38 = _3;
                                                                    _46 = f139_push(_38, _39);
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
                                                        _47 = f23_append_whole(_49, _50);
                                                        _205 = rt::Enum::variant_of(&_47);
                                                        match _205 as u32 {
                                                            1 => {
                                                                _51 = rt::field::<_, T21_SliceRef>(&_47, 1, 4);
                                                                _55 = _51;
                                                                _204 = _14.f1;
                                                                _202 = _14.f0;
                                                                _57 = T1_RefSlice { f0: _202, f1: _204 };
                                                                _56 = f138_copy(_57);
                                                                _54 = T60_Held { f0: _55, f1: _56 };
                                                                _53 = _3;
                                                                _58 = f139_push(_53, _54);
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
                                                        _60 = f140_deref_mut(_61);
                                                        _59 = f141_last_mut(_60);
                                                        _205 = rt::Enum::variant_of(&_59);
                                                        match _205 as u32 {
                                                            1 => {
                                                                _62 = rt::field::<_, *mut u8>(&_59, 1, 0);
                                                                _66 = _62;
                                                                _204 = _14.f1;
                                                                _202 = _14.f0;
                                                                _67 = T1_RefSlice { f0: _202, f1: _204 };
                                                                _65 = _2;
                                                                _63 = f24_extend(_65, _66, _67);
                                                                _204 = _14.f1;
                                                                _202 = _14.f0;
                                                                _72 = T1_RefSlice { f0: _202, f1: _204 };
                                                                _73 = _63 as usize;
                                                                _71 = f114_payload(_72, _73);
                                                                _204 = _71.f1;
                                                                _202 = _71.f0;
                                                                _70 = T1_RefSlice { f0: _202, f1: _204 };
                                                                _69 = _62.wrapping_add(rt::pick(12, 16));
                                                                _74 = f119_extend_from_slice(_69, _70);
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
                                                        _76 = f142_deref(_77);
                                                        _75 = f143_get(_76, _13);
                                                        _205 = rt::Enum::variant_of(&_75);
                                                        match _205 as u32 {
                                                            1 => {
                                                                _78 = rt::field::<_, *mut u8>(&_75, 1, 0);
                                                                {
                                                                    let mut storage = core::mem::MaybeUninit::<T45_Vec>::uninit();
                                                                    _80 = (&raw mut storage).cast::<u8>();
                                                                    _201 = false;
                                                                    _82 = _78.wrapping_add(rt::pick(12, 16));
                                                                    _81 = f144_len(_82);
                                                                    _79 = f113_min(_13, _81);
                                                                    {
                                                                        let mut storage = core::mem::MaybeUninit::<T42_generated_5515cc7a453fbe40>::uninit();
                                                                        _84 = (&raw mut storage).cast::<u8>();
                                                                        _86 = _78.wrapping_add(rt::pick(12, 16));
                                                                        _85 = f99_as_slice(_86);
                                                                        _87 = f100_split_at(_85, _79);
                                                                        _84.cast::<T42_generated_5515cc7a453fbe40>().write(_87);
                                                                        _204 = _84.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
                                                                        _202 = _84.wrapping_add(rt::pick(8, 16)).cast::<*mut u8>().read();
                                                                        _83 = T1_RefSlice { f0: _202, f1: _204 };
                                                                        _88 = f138_copy(_83);
                                                                        _80.cast::<T45_Vec>().write(_88);
                                                                        _201 = true;
                                                                    }
                                                                    _92 = _78;
                                                                    _93 = f145_short(_79);
                                                                    _96 = _80;
                                                                    _95 = f144_len(_96);
                                                                    _94 = f145_short(_95);
                                                                    _91 = _2;
                                                                    _89 = f29_slice(_91, _92, _93, _94);
                                                                    _205 = rt::Enum::variant_of(&_89);
                                                                    match _205 as u32 {
                                                                        1 => {
                                                                            _97 = rt::field::<_, T21_SliceRef>(&_89, 1, 4);
                                                                            _102 = _80.cast::<T45_Vec>().read();
                                                                            _201 = false;
                                                                            _100 = T60_Held { f0: _97, f1: _102 };
                                                                            _99 = _3;
                                                                            _101 = f139_push(_99, _100);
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
                                                                        _206 = f146_drop(_202);
                                                                    }
                                                                    _201 = false;
                                                                }
                                                            }
                                                            0 => {
                                                                _105 = _3;
                                                                _104 = f142_deref(_105);
                                                                _103 = f147_first(_104);
                                                                _205 = rt::Enum::variant_of(&_103);
                                                                match _205 as u32 {
                                                                    1 => {
                                                                        _106 = rt::field::<_, *mut u8>(&_103, 1, 0);
                                                                        {
                                                                            let mut storage = core::mem::MaybeUninit::<T20_Option>::uninit();
                                                                            _109 = (&raw mut storage).cast::<u8>();
                                                                            _112 = _106;
                                                                            _114 = _106;
                                                                            _113 = f20_len(_114);
                                                                            _111 = _2;
                                                                            _115 = f29_slice(_111, _112, 1u32, _113);
                                                                            _109.cast::<T20_Option>().write(_115);
                                                                            _108 = _109;
                                                                            _107 = f148_is_some(_108);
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
                                                        _116 = f30_tail(_118, _119);
                                                        _205 = rt::Enum::variant_of(&_116);
                                                        match _205 as u32 {
                                                            1 => {
                                                                _120 = rt::field::<_, T23_MutSlice>(&_116, 1, 0);
                                                                _204 = _120.f1;
                                                                _202 = _120.f0;
                                                                _123 = T1_RefSlice { f0: _202, f1: _204 };
                                                                _122 = f93_len(_123);
                                                                _124 = f93_len(_14);
                                                                _121 = f113_min(_122, _124);
                                                                {
                                                                    let mut storage = core::mem::MaybeUninit::<T47_generated_5515cc7a453fbe40>::uninit();
                                                                    _125 = (&raw mut storage).cast::<u8>();
                                                                    {
                                                                        let mut storage = core::mem::MaybeUninit::<T42_generated_5515cc7a453fbe40>::uninit();
                                                                        _130 = (&raw mut storage).cast::<u8>();
                                                                        _204 = _120.f1;
                                                                        _202 = _120.f0;
                                                                        _126 = T23_MutSlice { f0: _202, f1: _204 };
                                                                        _132 = f106_split_at_mut(_126, _121);
                                                                        _125.cast::<T47_generated_5515cc7a453fbe40>().write(_132);
                                                                        _133 = f100_split_at(_14, _121);
                                                                        _130.cast::<T42_generated_5515cc7a453fbe40>().write(_133);
                                                                        _204 = _130.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
                                                                        _202 = _130.cast::<*mut u8>().read();
                                                                        _129 = T1_RefSlice { f0: _202, f1: _204 };
                                                                        _204 = _125.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
                                                                        _202 = _125.cast::<*mut u8>().read();
                                                                        _128 = T23_MutSlice { f0: _202, f1: _204 };
                                                                        _134 = T53_Location::v0();
                                                                        _131 = f149_copy_from_slice(_128, _129, _134);
                                                                    }
                                                                }
                                                                _138 = f145_short(_121);
                                                                _137 = _2;
                                                                _135 = f27_publish(_137, _138);
                                                                _205 = rt::Enum::variant_of(&_135);
                                                                match _205 as u32 {
                                                                    1 => {
                                                                        _139 = rt::field::<_, T21_SliceRef>(&_135, 1, 4);
                                                                        _143 = _139;
                                                                        _204 = _14.f1;
                                                                        _202 = _14.f0;
                                                                        _147 = T1_RefSlice { f0: _202, f1: _204 };
                                                                        _146 = f114_payload(_147, _121);
                                                                        _204 = _146.f1;
                                                                        _202 = _146.f0;
                                                                        _145 = T1_RefSlice { f0: _202, f1: _204 };
                                                                        _144 = f138_copy(_145);
                                                                        _142 = T60_Held { f0: _143, f1: _144 };
                                                                        _141 = _3;
                                                                        _148 = f139_push(_141, _142);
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
                                                        _152 = f31_trim(_151);
                                                        _15 = 0u64;
                                                        break 'b4;
                                                    }
                                                }
                                                _ => {
                                                }
                                            }
                                            'b11: {
                                                _155 = _3;
                                                _154 = f150_len(_155);
                                                _153 = _13 < _154;
                                                if _153 {
                                                    {
                                                        let mut storage = core::mem::MaybeUninit::<T60_Held>::uninit();
                                                        _159 = (&raw mut storage).cast::<u8>();
                                                        _160 = _3;
                                                        _162 = T53_Location::v0();
                                                        _163 = f151_swap_remove(_160, _13, _162);
                                                        _159.cast::<T60_Held>().write(_163);
                                                        _158 = _159.cast::<T21_SliceRef>().read();
                                                        _157 = _2;
                                                        _161 = f28_release(_157, _158);
                                                        _202 = _159.wrapping_add(rt::pick(12, 16));
                                                        _206 = f146_drop(_202);
                                                    }
                                                    _15 = 1u64;
                                                } else {
                                                    _15 = 0u64;
                                                }
                                                break 'b4;
                                            }
                                        }
                                        _166 = _3;
                                        _165 = f150_len(_166);
                                        _164 = _165 > 12usize;
                                        if _164 {
                                            {
                                                let mut storage = core::mem::MaybeUninit::<T60_Held>::uninit();
                                                _170 = (&raw mut storage).cast::<u8>();
                                                _171 = _3;
                                                _173 = T53_Location::v0();
                                                _174 = f151_swap_remove(_171, 0usize, _173);
                                                _170.cast::<T60_Held>().write(_174);
                                                _169 = _170.cast::<T21_SliceRef>().read();
                                                _168 = _2;
                                                _172 = f28_release(_168, _169);
                                                _202 = _170.wrapping_add(rt::pick(12, 16));
                                                _206 = f146_drop(_202);
                                            }
                                        }
                                        _176 = f127_fold(_4, _15);
                                        _178 = _2;
                                        _177 = f21_allocated(_178);
                                        _175 = f127_fold(_176, _177);
                                        _4 = _175;
                                        _181 = _3;
                                        _180 = f142_deref(_181);
                                        _179 = f152_iter(_180);
                                        'b12: {
                                            'b13: {
                                                {
                                                    let mut storage = core::mem::MaybeUninit::<T61_Iter>::uninit();
                                                    _182 = (&raw mut storage).cast::<u8>();
                                                    _182.cast::<T61_Iter>().write(_179);
                                                    'b14: {
                                                        'l15: loop {
                                                            _184 = _182;
                                                            _183 = f153_next(_184);
                                                            _205 = rt::Enum::variant_of(&_183);
                                                            match _205 as u32 {
                                                                1 => {
                                                                    _185 = rt::field::<_, *mut u8>(&_183, 1, 0);
                                                                    _187 = _2;
                                                                    _188 = _185;
                                                                    _186 = f25_get(_187, _188);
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
                                                                                    _197 = f99_as_slice(_196);
                                                                                    _195.cast::<T1_RefSlice>().write(_197);
                                                                                    _194 = _195;
                                                                                    _192 = f154_eq(_193, _194);
                                                                                    _191 = !_192;
                                                                                }
                                                                                if _191 {
                                                                                    _202 = _182;
                                                                                    _206 = f155_drop(_202);
                                                                                    _202 = _9;
                                                                                    _206 = f135_drop(_202);
                                                                                    _202 = _3;
                                                                                    _206 = f156_drop(_202);
                                                                                    _202 = _2;
                                                                                    _206 = f36_drop(_202);
                                                                                    return 0u64;
                                                                                }
                                                                                _199 = _4;
                                                                                _204 = _189.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
                                                                                _202 = _189.cast::<*mut u8>().read();
                                                                                _200 = T1_RefSlice { f0: _202, f1: _204 };
                                                                                _198 = f157_fold_all(_199, _200);
                                                                                _4 = _198;
                                                                            }
                                                                        }
                                                                        0 => {
                                                                            _202 = _182;
                                                                            _206 = f155_drop(_202);
                                                                            _202 = _9;
                                                                            _206 = f135_drop(_202);
                                                                            _202 = _3;
                                                                            _206 = f156_drop(_202);
                                                                            _202 = _2;
                                                                            _206 = f36_drop(_202);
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
                                                    _206 = f155_drop(_202);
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
                        _206 = f135_drop(_202);
                    }
                    break 'b0;
                }
            }
            _1 = _4 | 1u64;
            _202 = _3;
            _206 = f156_drop(_202);
            _202 = _2;
            _206 = f36_drop(_202);
        }
    }
    return _1;
}

/// `slab::cache::Cache::impl-Drop::drop`
pub unsafe fn f34_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    _1 = _0;
    _5 = f36_drop(_1);
    _1 = _0.wrapping_add(rt::pick(48, 80));
    _5 = f158_drop(_1);
    _1 = _0.wrapping_add(rt::pick(160, 208));
    _5 = f159_drop(_1);
    return ();
}

/// `slab::store::SliceRef::impl-Drop::drop`
pub unsafe fn f35_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `slab::store::StreamSlab::impl-Drop::drop`
pub unsafe fn f36_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    _1 = _0;
    _5 = f160_drop(_1);
    _1 = _0.wrapping_add(rt::pick(12, 24));
    _5 = f161_drop(_1);
    return ();
}

/// `slab::arena::impl-Arena::advance`
pub unsafe fn f37_advance(mut _0: *mut u8, mut _1: u64) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: () = rt::zeroed();
    _2 = _0.wrapping_add(rt::pick(32, 48));
    _3 = f162_advance(_2, _1);
    return ();
}

/// `slab::arena::impl-Arena::frames_mut`
pub unsafe fn f38_frames_mut(mut _0: *mut u8, mut _1: T0_GroupId) -> T25_Option {
    let mut _2: T25_Option = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: T25_Option = rt::zeroed();
    let mut _5: T64_MutSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: u32 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: T25_Option = rt::zeroed();
    let mut _11: bool = rt::zeroed();
    let mut _12: bool = rt::zeroed();
    let mut _13: u64 = rt::zeroed();
    let mut _14: u64 = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _19: u32 = rt::zeroed();
    _6 = _0;
    _5 = f163_deref_mut(_6);
    _8 = _1.f0;
    _7 = _8 as usize;
    _4 = f164_get_mut(_5, _7);
    _19 = rt::Enum::variant_of(&_4);
    match _19 as u32 {
        1 => {
            _9 = rt::field::<_, *mut u8>(&_4, 1, 0);
            _3 = _9;
        }
        0 => {
            _10 = T25_Option::v0();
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
            _2 = T25_Option::v1(_15);
            break 'b0;
        }
        _2 = T25_Option::v0();
    }
    return _2;
}

/// `slab::cache::write`
pub unsafe fn f39_write(mut _0: *mut u8, mut _1: *mut u8, mut _2: T1_RefSlice) -> T24_Written {
    let mut _3: T24_Written = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: u32 = rt::zeroed();
    let mut _7: bool = rt::zeroed();
    let mut _8: T24_Written = rt::zeroed();
    let mut _9: u32 = rt::zeroed();
    let mut _10: T13_Option = rt::zeroed();
    let mut _11: T25_Option = rt::zeroed();
    let mut _12: T36_RefSlice = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _14: bool = rt::zeroed();
    let mut _15: usize = rt::zeroed();
    let mut _16: *mut u8 = rt::zeroed();
    let mut _17: T20_Option = rt::zeroed();
    let mut _18: *mut u8 = rt::zeroed();
    let mut _19: *mut u8 = rt::zeroed();
    let mut _20: T21_SliceRef = rt::zeroed();
    let mut _21: u32 = rt::zeroed();
    let mut _23: *mut u8 = rt::zeroed();
    let mut _24: *mut u8 = rt::zeroed();
    let mut _25: T1_RefSlice = rt::zeroed();
    let mut _26: *mut u8 = rt::zeroed();
    let mut _27: () = rt::zeroed();
    let mut _28: T21_SliceRef = rt::zeroed();
    let mut _29: bool = rt::zeroed();
    let mut _30: T24_Written = rt::zeroed();
    let mut _31: u64 = rt::zeroed();
    let mut _32: T20_Option = rt::zeroed();
    let mut _34: *mut u8 = rt::zeroed();
    let mut _35: T1_RefSlice = rt::zeroed();
    let mut _36: T21_SliceRef = rt::zeroed();
    let mut _37: T24_Written = rt::zeroed();
    let mut _38: *mut u8 = rt::zeroed();
    let mut _39: *mut u8 = rt::zeroed();
    let mut _40: () = rt::zeroed();
    let mut _41: T21_SliceRef = rt::zeroed();
    let mut _42: u64 = rt::zeroed();
    let mut _43: u64 = rt::zeroed();
    let mut _44: u64 = rt::zeroed();
    let mut _45: usize = rt::zeroed();
    let mut _46: *mut u8 = rt::zeroed();
    let mut _48: usize = rt::zeroed();
    let mut _49: u32 = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T21_SliceRef>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _7 = f165_is_empty(_2);
        if _7 {
            _8 = T24_Written { f0: 0u32, f1: 0u64 };
            return _8;
        }
        _13 = _1.wrapping_add(rt::pick(12, 24));
        _12 = f72_deref(_13);
        _11 = f166_last(_12);
        _10 = f167_copied(_11);
        _9 = f168_unwrap_or(_10, 0u32);
        _4 = _9 as usize;
        _16 = _1;
        _15 = f69_len(_16);
        _14 = _15 > _4;
        if _14 {
            'b0: {
                'b1: {
                    {
                        let mut storage = core::mem::MaybeUninit::<T21_SliceRef>::uninit();
                        _19 = (&raw mut storage).cast::<u8>();
                        _18 = _1;
                        _17 = f169_pop(_18);
                        _49 = rt::Enum::variant_of(&_17);
                        match _49 as u32 {
                            1 => {
                            }
                            _ => {
                                break 'b1;
                            }
                        }
                        _20 = rt::field::<_, T21_SliceRef>(&_17, 1, 4);
                        _19.cast::<T21_SliceRef>().write(_20);
                        _24 = _19;
                        _48 = _2.f1;
                        _46 = _2.f0;
                        _25 = T1_RefSlice { f0: _46, f1: _48 };
                        _23 = _0;
                        _21 = f24_extend(_23, _24, _25);
                        _26 = _1;
                        _28 = _19.cast::<T21_SliceRef>().read();
                        _27 = f170_push(_26, _28);
                        _29 = _21 > 0u32;
                        if _29 {
                            _31 = _21 as u64;
                            _30 = T24_Written { f0: _21, f1: _31 };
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
                _32 = f22_append(_34, _35);
                _49 = rt::Enum::variant_of(&_32);
                match _49 as u32 {
                    1 => {
                    }
                    _ => {
                        break 'b3;
                    }
                }
                _36 = rt::field::<_, T21_SliceRef>(&_32, 1, 4);
                _5.cast::<T21_SliceRef>().write(_36);
                break 'b2;
            }
            _37 = T24_Written { f0: 0u32, f1: 0u64 };
            return _37;
        }
        _38 = _5;
        _6 = f20_len(_38);
        _39 = _1;
        _41 = _5.cast::<T21_SliceRef>().read();
        _40 = f170_push(_39, _41);
        _43 = _6 as u64;
        _45 = f171_size_of();
        _44 = _45 as u64;
        _42 = rt::Int::add(_43, _44);
        _3 = T24_Written { f0: _6, f1: _42 };
    }
    return _3;
}

/// `slab::cache::impl-Cache::grew`
pub unsafe fn f40_grew(mut _0: *mut u8, mut _1: T0_GroupId, mut _2: u64) -> () {
    let mut _3: T26_Meta = rt::zeroed();
    let mut _4: u64 = rt::zeroed();
    let mut _5: T29_Option = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: u64 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: u64 = rt::zeroed();
    let mut _11: bool = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _14: T0_GroupId = rt::zeroed();
    let mut _15: T26_Meta = rt::zeroed();
    let mut _16: u64 = rt::zeroed();
    let mut _17: u64 = rt::zeroed();
    let mut _18: u32 = rt::zeroed();
    let mut _19: bool = rt::zeroed();
    let mut _20: bool = rt::zeroed();
    let mut _21: u32 = rt::zeroed();
    let mut _22: bool = rt::zeroed();
    let mut _23: u64 = rt::zeroed();
    let mut _25: *mut u8 = rt::zeroed();
    let mut _26: u32 = rt::zeroed();
    let mut _28: *mut u8 = rt::zeroed();
    let mut _29: u32 = rt::zeroed();
    let mut _30: () = rt::zeroed();
    let mut _34: u32 = rt::zeroed();
    'b0: {
        'b1: {
            _6 = _0.wrapping_add(rt::pick(48, 80));
            _5 = f51_meta(_6, _1);
            _34 = rt::Enum::variant_of(&_5);
            match _34 as u32 {
                1 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _3 = rt::field::<_, T26_Meta>(&_5, 1, 0);
            break 'b0;
        }
        return ();
    }
    _9 = _0.wrapping_add(rt::pick(48, 80));
    _8 = f44_pool(_9);
    _7 = f45_stamp(_8, 1u64);
    _10 = _3.f5;
    _4 = f87_max(_7, _10);
    _14 = _1;
    _17 = _3.f4;
    _16 = f124_saturating_add(_17, _2);
    _18 = _3.f0;
    _19 = _3.f1;
    _20 = _3.f2;
    _21 = _3.f3;
    _15 = T26_Meta { f0: _18, f1: _19, f2: _20, f3: _21, f4: _16, f5: _4 };
    _13 = _0.wrapping_add(rt::pick(48, 80));
    _11 = f52_set(_13, _14, _15);
    _26 = _3.f0;
    _25 = _0;
    _23 = f53_wrote(_25, _26, _2);
    _22 = _23 >= 262144u64;
    if _22 {
        _29 = _3.f0;
        _28 = _0;
        _30 = f54_settle(_28, _29);
    }
    return ();
}

/// `alloc::vec::impl-DerefSlice-for-Vec-T-A::deref<slab::cache::Track, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f41_deref(mut _0: *mut u8) -> T27_RefSlice {
    let mut _1: T27_RefSlice = rt::zeroed();
    let mut _2: T27_RefSlice = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T27_RefSlice = rt::zeroed();
    let mut _6: T27_RefSlice = rt::zeroed();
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
    _6 = f172_from_raw_parts(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T27_RefSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T27_RefSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T27_RefSlice { f0: _10, f1: _12 };
    return _1;
}

/// `core::slice::impl-RefSlice-a-T::get<slab::cache::Track, usize, impl core::slice::index::impl-SliceIndex-a-T-for-usize<slab::cache::Track>>`
pub unsafe fn f42_get(mut _0: T27_RefSlice, mut _1: usize) -> T25_Option {
    let mut _2: T25_Option = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: T27_RefSlice = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    _3 = _1;
    _7 = _0.f1;
    _5 = _0.f0;
    _4 = T27_RefSlice { f0: _5, f1: _7 };
    _2 = f173_get(_3, _4);
    return _2;
}

/// `slab::arena::impl-Arena::overhead`
pub unsafe fn f43_overhead() -> u64 {
    let mut _0: u64 = rt::zeroed();
    _0 = 96u64;
    return _0;
}

/// `slab::arena::impl-Arena::pool`
pub unsafe fn f44_pool(mut _0: *mut u8) -> *mut u8 {
    let mut _1: *mut u8 = rt::zeroed();
    _1 = _0.wrapping_add(rt::pick(32, 48));
    return _1;
}

/// `slab::policy::impl-Pool::stamp`
pub unsafe fn f45_stamp(mut _0: *mut u8, mut _1: u64) -> u64 {
    let mut _2: u64 = rt::zeroed();
    let mut _3: u64 = rt::zeroed();
    let mut _4: u64 = rt::zeroed();
    _4 = _0.wrapping_add(48).cast::<u64>().read();
    _3 = f65_saturating_mul(_4, 4u64);
    _2 = f124_saturating_add(_3, _1);
    return _2;
}

/// `slab::arena::impl-Arena::begin`
pub unsafe fn f46_begin(mut _0: *mut u8, mut _1: T26_Meta) -> T2_Option {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: T2_Option = rt::zeroed();
    let mut _4: u64 = rt::zeroed();
    let mut _5: u64 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: T69_Weight = rt::zeroed();
    let mut _8: u32 = rt::zeroed();
    let mut _9: T38_Option = rt::zeroed();
    let mut _10: u64 = rt::zeroed();
    let mut _11: T2_Option = rt::zeroed();
    let mut _12: T26_Meta = rt::zeroed();
    let mut _13: T66_Frames = rt::zeroed();
    let mut _14: T67_Vec = rt::zeroed();
    let mut _15: T11_Vec = rt::zeroed();
    let mut _16: T65_Group = rt::zeroed();
    let mut _17: T13_Option = rt::zeroed();
    let mut _18: *mut u8 = rt::zeroed();
    let mut _19: u32 = rt::zeroed();
    let mut _20: T25_Option = rt::zeroed();
    let mut _21: T64_MutSlice = rt::zeroed();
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
    let mut _33: T69_Weight = rt::zeroed();
    let mut _34: T69_Weight = rt::zeroed();
    let mut _35: *mut u8 = rt::zeroed();
    let mut _36: T2_Option = rt::zeroed();
    let mut _37: T65_Group = rt::zeroed();
    let mut _38: T2_Option = rt::zeroed();
    let mut _39: T0_GroupId = rt::zeroed();
    let mut _40: T13_Option = rt::zeroed();
    let mut _41: T33_Result = rt::zeroed();
    let mut _42: usize = rt::zeroed();
    let mut _43: *mut u8 = rt::zeroed();
    let mut _44: u32 = rt::zeroed();
    let mut _45: T2_Option = rt::zeroed();
    let mut _46: bool = rt::zeroed();
    let mut _47: bool = rt::zeroed();
    let mut _49: *mut u8 = rt::zeroed();
    let mut _50: T69_Weight = rt::zeroed();
    let mut _51: T69_Weight = rt::zeroed();
    let mut _52: *mut u8 = rt::zeroed();
    let mut _53: T2_Option = rt::zeroed();
    let mut _54: *mut u8 = rt::zeroed();
    let mut _55: () = rt::zeroed();
    let mut _56: T65_Group = rt::zeroed();
    let mut _57: T0_GroupId = rt::zeroed();
    let mut _58: *mut u8 = rt::zeroed();
    let mut _61: u32 = rt::zeroed();
    let mut _62: () = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T26_Meta>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<T26_Meta>().write(_1);
        {
            let mut storage = core::mem::MaybeUninit::<T65_Group>::uninit();
            _6 = (&raw mut storage).cast::<u8>();
            _4 = _0.wrapping_add(rt::pick(96, 112)).cast::<u64>().read();
            _9 = f174_checked_add(_4, 1u64);
            _61 = rt::Enum::variant_of(&_9);
            match _61 as u32 {
                1 => {
                    _10 = rt::field::<_, u64>(&_9, 1, 8);
                    _5 = _10;
                }
                0 => {
                    _11 = T2_Option::v0();
                    return _11;
                }
                _ => {
                    rt::unreachable();
                }
            }
            _12 = _2.cast::<T26_Meta>().read();
            _14 = f175_new();
            _15 = f102_new();
            _13 = T66_Frames { f0: _14, f1: _15 };
            _16 = T65_Group { f0: _4, f1: true, f2: _12, f3: _13 };
            _6.cast::<T65_Group>().write(_16);
            _7 = T69_Weight { f0: 0u64, f1: 0u64, f2: 0u64, f3: 0u64 };
            'b0: {
                'b1: {
                    _18 = _0.wrapping_add(rt::pick(12, 24));
                    _17 = f176_pop(_18);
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
                            _21 = f163_deref_mut(_22);
                            _23 = _19 as usize;
                            _20 = f164_get_mut(_21, _23);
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
                                    _26 = f177_is_empty(_28);
                                    if _26 {
                                    } else {
                                        break 'b5;
                                    }
                                    _33 = _7;
                                    _35 = _2;
                                    _34 = f178_weight(_35);
                                    _32 = _0.wrapping_add(rt::pick(32, 48));
                                    _30 = f179_change(_32, _33, _34);
                                    _29 = !_30;
                                    if _29 {
                                        _36 = T2_Option::v0();
                                        _58 = _6;
                                        _62 = f180_drop(_58);
                                        return _36;
                                    }
                                    _37 = _6.cast::<T65_Group>().read();
                                    _58 = _24;
                                    _62 = f180_drop(_58);
                                    _58.cast::<T65_Group>().write(_37);
                                    _0.wrapping_add(rt::pick(96, 112)).cast::<u64>().write(_5);
                                    _39 = T0_GroupId { f0: _19, f1: _4 };
                                    _38 = T2_Option::v1(_39);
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
            _42 = f181_len(_43);
            _41 = f70_try_from(_42);
            _40 = f74_ok(_41);
            _61 = rt::Enum::variant_of(&_40);
            match _61 as u32 {
                1 => {
                    _44 = rt::field::<_, u32>(&_40, 1, 4);
                    _8 = _44;
                }
                0 => {
                    _45 = T2_Option::v0();
                    _58 = _6;
                    _62 = f180_drop(_58);
                    return _45;
                }
                _ => {
                    rt::unreachable();
                }
            }
            _50 = _7;
            _52 = _2;
            _51 = f178_weight(_52);
            _49 = _0.wrapping_add(rt::pick(32, 48));
            _47 = f179_change(_49, _50, _51);
            _46 = !_47;
            if _46 {
                _53 = T2_Option::v0();
                _58 = _6;
                _62 = f180_drop(_58);
                return _53;
            }
            _54 = _0;
            _56 = _6.cast::<T65_Group>().read();
            _55 = f182_push(_54, _56);
            _0.wrapping_add(rt::pick(96, 112)).cast::<u64>().write(_5);
            _57 = T0_GroupId { f0: _8, f1: _4 };
            _3 = T2_Option::v1(_57);
        }
        return _3;
    }
    rt::unreachable()
}

/// `alloc::vec::impl-DerefSliceMut-for-Vec-T-A::deref_mut<slab::cache::Track, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f47_deref_mut(mut _0: *mut u8) -> T28_MutSlice {
    let mut _1: T28_MutSlice = rt::zeroed();
    let mut _2: T28_MutSlice = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T28_MutSlice = rt::zeroed();
    let mut _6: T28_MutSlice = rt::zeroed();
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
    _6 = f183_from_raw_parts_mut(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T28_MutSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T28_MutSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T28_MutSlice { f0: _10, f1: _12 };
    return _1;
}

/// `core::slice::impl-MutSlice-a-T::get_mut<slab::cache::Track, usize, impl core::slice::index::impl-SliceIndex-a-mut-T-for-usize<slab::cache::Track>>`
pub unsafe fn f48_get_mut(mut _0: T28_MutSlice, mut _1: usize) -> T25_Option {
    let mut _2: T25_Option = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: T28_MutSlice = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    _3 = _1;
    _7 = _0.f1;
    _5 = _0.f0;
    _4 = T28_MutSlice { f0: _5, f1: _7 };
    _2 = f184_get(_3, _4);
    return _2;
}

/// `core::option::impl-Option-T::replace<slab::arena::GroupId>`
pub unsafe fn f49_replace(mut _0: *mut u8, mut _1: T0_GroupId) -> T2_Option {
    let mut _2: T2_Option = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T2_Option = rt::zeroed();
    _5 = T2_Option::v1(_1);
    _4 = _0;
    _2 = f185_replace(_4, _5);
    return _2;
}

/// `std::collections::vec_deque::impl-VecDeque-T::push_back<slab::arena::GroupId>`
pub unsafe fn f50_push_back(mut _0: *mut u8, mut _1: T0_GroupId) -> () {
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
    _6 = f186_make_room(_3, _4, _5, 1usize);
    _8 = _0;
    _7 = f187_capacity(_8);
    _9 = _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _10 = _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
    _2 = f188_position(_7, _9, _10);
    _11 = _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
    _12 = rt::Int::add(_11, 1usize);
    _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().write(_12);
    _13 = _0;
    _14 = f189_put(_13, _2, _1);
    return ();
}

/// `slab::arena::impl-Arena::meta`
pub unsafe fn f51_meta(mut _0: *mut u8, mut _1: T0_GroupId) -> T29_Option {
    let mut _2: T29_Option = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: T25_Option = rt::zeroed();
    let mut _5: T70_RefSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: u32 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: T29_Option = rt::zeroed();
    let mut _11: bool = rt::zeroed();
    let mut _12: bool = rt::zeroed();
    let mut _13: u64 = rt::zeroed();
    let mut _14: u64 = rt::zeroed();
    let mut _15: T26_Meta = rt::zeroed();
    let mut _19: u32 = rt::zeroed();
    _6 = _0;
    _5 = f190_deref(_6);
    _8 = _1.f0;
    _7 = _8 as usize;
    _4 = f191_get(_5, _7);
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
            _15 = _3.wrapping_add(16).cast::<T26_Meta>().read();
            _2 = T29_Option::v1(_15);
            break 'b0;
        }
        _2 = T29_Option::v0();
    }
    return _2;
}

/// `slab::arena::impl-Arena::set`
pub unsafe fn f52_set(mut _0: *mut u8, mut _1: T0_GroupId, mut _2: T26_Meta) -> bool {
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: T25_Option = rt::zeroed();
    let mut _7: T64_MutSlice = rt::zeroed();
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
    let mut _20: T69_Weight = rt::zeroed();
    let mut _21: *mut u8 = rt::zeroed();
    let mut _22: T69_Weight = rt::zeroed();
    let mut _23: *mut u8 = rt::zeroed();
    let mut _24: T26_Meta = rt::zeroed();
    let mut _28: u32 = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T26_Meta>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        _3.cast::<T26_Meta>().write(_2);
        'b0: {
            'b1: {
                _8 = _0;
                _7 = f163_deref_mut(_8);
                _10 = _1.f0;
                _9 = _10 as usize;
                _6 = f164_get_mut(_7, _9);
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
        _20 = f178_weight(_21);
        _23 = _3;
        _22 = f178_weight(_23);
        _19 = _0.wrapping_add(rt::pick(32, 48));
        _17 = f179_change(_19, _20, _22);
        _16 = !_17;
        if _16 {
            return false;
        }
        _24 = _3.cast::<T26_Meta>().read();
        _5.wrapping_add(16).cast::<T26_Meta>().write(_24);
        _4 = true;
        return _4;
    }
    rt::unreachable()
}

/// `slab::cache::impl-Cache::wrote`
pub unsafe fn f53_wrote(mut _0: *mut u8, mut _1: u32, mut _2: u64) -> u64 {
    let mut _3: u64 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T25_Option = rt::zeroed();
    let mut _6: T28_MutSlice = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _9: u64 = rt::zeroed();
    let mut _10: u64 = rt::zeroed();
    let mut _14: u32 = rt::zeroed();
    'b0: {
        'b1: {
            _7 = _0.wrapping_add(rt::pick(160, 208));
            _6 = f47_deref_mut(_7);
            _8 = _1 as usize;
            _5 = f48_get_mut(_6, _8);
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
    _10 = _4.wrapping_add(rt::pick(56, 72)).cast::<u64>().read();
    _9 = f124_saturating_add(_10, _2);
    _4.wrapping_add(rt::pick(56, 72)).cast::<u64>().write(_9);
    _3 = _4.wrapping_add(rt::pick(56, 72)).cast::<u64>().read();
    return _3;
}

/// `slab::cache::impl-Cache::settle`
pub unsafe fn f54_settle(mut _0: *mut u8, mut _1: u32) -> () {
    let mut _2: bool = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: u64 = rt::zeroed();
    let mut _5: u64 = rt::zeroed();
    let mut _6: u64 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: T25_Option = rt::zeroed();
    let mut _9: T28_MutSlice = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    let mut _15: u64 = rt::zeroed();
    let mut _16: T39_Payment = rt::zeroed();
    let mut _18: *mut u8 = rt::zeroed();
    let mut _19: usize = rt::zeroed();
    let mut _20: u64 = rt::zeroed();
    let mut _21: T25_Option = rt::zeroed();
    let mut _22: T28_MutSlice = rt::zeroed();
    let mut _23: *mut u8 = rt::zeroed();
    let mut _24: usize = rt::zeroed();
    let mut _25: *mut u8 = rt::zeroed();
    let mut _29: u32 = rt::zeroed();
    _7 = _0;
    _2 = f192_is_stale(_7, _1);
    'b0: {
        'b1: {
            _10 = _0.wrapping_add(rt::pick(160, 208));
            _9 = f47_deref_mut(_10);
            _11 = _1 as usize;
            _8 = f48_get_mut(_9, _11);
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
    _12 = _3.wrapping_add(rt::pick(56, 72));
    _4 = f193_replace(_12, 0u64);
    _14 = _0.wrapping_add(rt::pick(48, 80));
    _13 = f44_pool(_14);
    _15 = _3.wrapping_add(rt::pick(48, 64)).cast::<u64>().read();
    _5 = f194_owed(_13, _15, _4, _2);
    _19 = _1 as usize;
    _20 = f65_saturating_mul(_4, 2u64);
    _18 = _0;
    _16 = f86_pay(_18, _19, _5, _20, false);
    _6 = _16.f0;
    'b2: {
        'b3: {
            _23 = _0.wrapping_add(rt::pick(160, 208));
            _22 = f47_deref_mut(_23);
            _24 = _1 as usize;
            _21 = f48_get_mut(_22, _24);
            _29 = rt::Enum::variant_of(&_21);
            match _29 as u32 {
                1 => {
                }
                _ => {
                    break 'b3;
                }
            }
            _25 = rt::field::<_, *mut u8>(&_21, 1, 0);
            _25.wrapping_add(rt::pick(48, 64)).cast::<u64>().write(_6);
            break 'b2;
        }
    }
    return ();
}

/// `slab::arena::impl-Arena::frames`
pub unsafe fn f55_frames(mut _0: *mut u8, mut _1: T0_GroupId) -> T25_Option {
    let mut _2: T25_Option = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: T25_Option = rt::zeroed();
    let mut _5: T70_RefSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: u32 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: T25_Option = rt::zeroed();
    let mut _11: bool = rt::zeroed();
    let mut _12: bool = rt::zeroed();
    let mut _13: u64 = rt::zeroed();
    let mut _14: u64 = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _19: u32 = rt::zeroed();
    _6 = _0;
    _5 = f190_deref(_6);
    _8 = _1.f0;
    _7 = _8 as usize;
    _4 = f191_get(_5, _7);
    _19 = rt::Enum::variant_of(&_4);
    match _19 as u32 {
        1 => {
            _9 = rt::field::<_, *mut u8>(&_4, 1, 0);
            _3 = _9;
        }
        0 => {
            _10 = T25_Option::v0();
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
            _2 = T25_Option::v1(_15);
            break 'b0;
        }
        _2 = T25_Option::v0();
    }
    return _2;
}

/// `alloc::vec::impl-DerefSlice-for-Vec-T-A::deref<slab::store::SliceRef, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f56_deref(mut _0: *mut u8) -> T30_RefSlice {
    let mut _1: T30_RefSlice = rt::zeroed();
    let mut _2: T30_RefSlice = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T30_RefSlice = rt::zeroed();
    let mut _6: T30_RefSlice = rt::zeroed();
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
    _6 = f195_from_raw_parts(_7, _9);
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

/// `core::slice::impl-RefSlice-a-T::get<slab::store::SliceRef, usize, impl core::slice::index::impl-SliceIndex-a-T-for-usize<slab::store::SliceRef>>`
pub unsafe fn f57_get(mut _0: T30_RefSlice, mut _1: usize) -> T25_Option {
    let mut _2: T25_Option = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: T30_RefSlice = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    _3 = _1;
    _7 = _0.f1;
    _5 = _0.f0;
    _4 = T30_RefSlice { f0: _5, f1: _7 };
    _2 = f196_get(_3, _4);
    return _2;
}

/// `core::option::impl-Option-T::take<slab::arena::GroupId>`
pub unsafe fn f58_take(mut _0: *mut u8) -> T2_Option {
    let mut _1: T2_Option = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: T2_Option = rt::zeroed();
    _4 = T2_Option::v0();
    _3 = _0;
    _1 = f185_replace(_3, _4);
    return _1;
}

/// `std::collections::vec_deque::impl-VecDeque-T::new<slab::arena::GroupId>`
pub unsafe fn f59_new() -> T31_VecDeque {
    let mut _0: T31_VecDeque = rt::zeroed();
    let mut _1: T32_Slots = rt::zeroed();
    _1 = f197_new();
    _0 = T31_VecDeque { f0: _1, f1: 0usize, f2: 0usize };
    return _0;
}

/// `core::mem::replace<std::collections::vec_deque::VecDeque<slab::arena::GroupId>>`
pub unsafe fn f60_replace(mut _0: *mut u8, mut _1: T31_VecDeque) -> T31_VecDeque {
    let mut _2: T31_VecDeque = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: T31_VecDeque = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: () = rt::zeroed();
    _3 = _0;
    _5 = _3;
    _4 = _5.cast::<T31_VecDeque>().read();
    _3.cast::<T31_VecDeque>().write(_1);
    _6 = ();
    _2 = _4;
    return _2;
}

/// `std::collections::vec_deque::impl-VecDeque-T::pop_front<slab::arena::GroupId>`
pub unsafe fn f61_pop_front(mut _0: *mut u8) -> T2_Option {
    let mut _1: T2_Option = rt::zeroed();
    let mut _2: usize = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T2_Option = rt::zeroed();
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
        _5 = T2_Option::v0();
        return _5;
    }
    _2 = _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _8 = _0;
    _7 = f187_capacity(_8);
    _6 = f198_next(_7, _2);
    _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_6);
    _9 = _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
    _10 = rt::Int::sub(_9, 1usize);
    _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().write(_10);
    _12 = _0;
    _11 = f199_take(_12, _2);
    _1 = T2_Option::v1(_11);
    return _1;
}

/// `slab::arena::impl-GroupId::slot`
pub unsafe fn f62_slot(mut _0: *mut u8) -> u32 {
    let mut _1: u32 = rt::zeroed();
    _1 = _0.wrapping_add(8).cast::<u32>().read();
    return _1;
}

/// `slab::cache::impl-Cache::evict`
pub unsafe fn f63_evict(mut _0: *mut u8, mut _1: u32) -> u64 {
    let mut _2: u64 = rt::zeroed();
    let mut _3: T71_Taken = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T72_Option = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: T67_Vec = rt::zeroed();
    let mut _8: T20_Option = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: T21_SliceRef = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: () = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _16: u32 = rt::zeroed();
    let mut _17: () = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T67_Vec>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        'b0: {
            'b1: {
                _6 = _0.wrapping_add(rt::pick(48, 80));
                _5 = f200_take(_6, _1);
                _16 = rt::Enum::variant_of(&_5);
                match _16 as u32 {
                    1 => {
                    }
                    _ => {
                        break 'b1;
                    }
                }
                _3 = rt::field::<_, T71_Taken>(&_5, 1, 0);
                break 'b0;
            }
            return 0u64;
        }
        _7 = _3.f1;
        _4.cast::<T67_Vec>().write(_7);
        'b2: {
            'l3: loop {
                'b4: {
                    'b5: {
                        _9 = _4;
                        _8 = f169_pop(_9);
                        _16 = rt::Enum::variant_of(&_8);
                        match _16 as u32 {
                            1 => {
                            }
                            _ => {
                                break 'b5;
                            }
                        }
                        _10 = rt::field::<_, T21_SliceRef>(&_8, 1, 4);
                        _11 = _0;
                        _12 = f28_release(_11, _10);
                        break 'b4;
                    }
                    break 'b2;
                }
            }
        }
        _2 = _3.f0;
        _13 = _4;
        _17 = f201_drop(_13);
    }
    return _2;
}

/// `std::collections::vec_deque::impl-Drop-for-VecDeque-T::drop<slab::arena::GroupId, impl core::ops::impl-Drop-for-T<slab::arena::GroupId>>`
pub unsafe fn f64_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: () = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _8: () = rt::zeroed();
    _1 = _0;
    _2 = _1;
    _3 = f202_clear(_2);
    _4 = _0;
    _8 = f203_drop(_4);
    return ();
}

/// `core::num::unsigned::arithmetic::impl-u64::saturating_mul`
pub unsafe fn f65_saturating_mul(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64 = rt::zeroed();
    _2 = _0.saturating_mul(_1);
    return _2;
}

/// `slab::arena::impl-Arena::slots`
pub unsafe fn f66_slots(mut _0: *mut u8) -> u32 {
    let mut _1: u32 = rt::zeroed();
    let mut _2: T33_Result = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    _4 = _0;
    _3 = f181_len(_4);
    _2 = f70_try_from(_3);
    _1 = f204_unwrap_or(_2, 4294967295u32);
    return _1;
}

/// `core::num::unsigned::arithmetic::impl-u32::saturating_add`
pub unsafe fn f67_saturating_add(mut _0: u32, mut _1: u32) -> u32 {
    let mut _2: u32 = rt::zeroed();
    _2 = _0.saturating_add(_1);
    return _2;
}

/// `slab::arena::impl-Arena::at`
pub unsafe fn f68_at(mut _0: *mut u8, mut _1: u32) -> T29_Option {
    let mut _2: T29_Option = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: T25_Option = rt::zeroed();
    let mut _5: T70_RefSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: T29_Option = rt::zeroed();
    let mut _10: bool = rt::zeroed();
    let mut _11: T26_Meta = rt::zeroed();
    let mut _15: u32 = rt::zeroed();
    _6 = _0;
    _5 = f190_deref(_6);
    _7 = _1 as usize;
    _4 = f191_get(_5, _7);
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
        _11 = _3.wrapping_add(16).cast::<T26_Meta>().read();
        _2 = T29_Option::v1(_11);
    } else {
        _2 = T29_Option::v0();
    }
    return _2;
}

/// `alloc::vec::impl-Vec-T-A-2::len<slab::store::SliceRef, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f69_len(mut _0: *mut u8) -> usize {
    let mut _1: usize = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    _3 = _0;
    _2 = _3;
    _1 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    return _1;
}

/// `core::convert::fallible::impl-TryFrom-usize-for-u32::try_from`
pub unsafe fn f70_try_from(mut _0: usize) -> T33_Result {
    let mut _1: T33_Result = rt::zeroed();
    let mut _2: u32 = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: T34_TryFromIntError = rt::zeroed();
    _2 = _0 as u32;
    _5 = _2 as usize;
    _4 = _5 == _0;
    _3 = _4 & true;
    if _3 {
        _1 = T33_Result::v0(_2);
    } else {
        _6 = f205_overflow(_0);
        _1 = T33_Result::v1(_6);
    }
    return _1;
}

/// `alloc::vec::impl-Vec-T-A::push<u32, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f71_push(mut _0: *mut u8, mut _1: u32) -> () {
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
        _7 = f206_doubled(_4, _8);
        _10 = _0.wrapping_add(rt::pick(12, 24));
        _11 = _2.cast::<*mut u8>().read();
        _9 = f207_grow_to(_10, _11, _4, _7);
        _2.cast::<*mut u8>().write(_9);
        _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().write(_7);
    }
    _13 = _2.cast::<*mut u8>().read();
    _12 = f208_slot(_13, _4);
    _12.cast::<u32>().write(_1);
    _14 = ();
    _15 = rt::Int::add(_4, 1usize);
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_15);
    return ();
}

/// `alloc::vec::impl-DerefSlice-for-Vec-T-A::deref<u32, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f72_deref(mut _0: *mut u8) -> T36_RefSlice {
    let mut _1: T36_RefSlice = rt::zeroed();
    let mut _2: T36_RefSlice = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T36_RefSlice = rt::zeroed();
    let mut _6: T36_RefSlice = rt::zeroed();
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
    _6 = f209_from_raw_parts(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T36_RefSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T36_RefSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T36_RefSlice { f0: _10, f1: _12 };
    return _1;
}

/// `core::slice::impl-RefSlice-a-T::get<u32, usize, impl core::slice::index::impl-SliceIndex-a-T-for-usize<u32>>`
pub unsafe fn f73_get(mut _0: T36_RefSlice, mut _1: usize) -> T25_Option {
    let mut _2: T25_Option = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: T36_RefSlice = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    _3 = _1;
    _7 = _0.f1;
    _5 = _0.f0;
    _4 = T36_RefSlice { f0: _5, f1: _7 };
    _2 = f210_get(_3, _4);
    return _2;
}

/// `core::result::impl-Result-T-E::ok<u32, core::num::TryFromIntError, impl core::ops::impl-Drop-for-T<core::num::TryFromIntError>>`
pub unsafe fn f74_ok(mut _0: T33_Result) -> T13_Option {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: T13_Option = rt::zeroed();
    let mut _3: u32 = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _8: u32 = rt::zeroed();
    let mut _9: () = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T33_Result>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _4 = false;
        _1.cast::<T33_Result>().write(_0);
        _8 = <T33_Result as rt::Enum>::variant(_1);
        match _8 as u32 {
            0 => {
                _3 = _1.wrapping_add(4).cast::<u32>().read();
                _2 = T13_Option::v1(_3);
            }
            1 => {
                _4 = true;
                _2 = T13_Option::v0();
            }
            _ => {
                rt::unreachable();
            }
        }
        if _4 {
            _5 = _1.wrapping_add(1);
            _9 = f211_drop(_5);
        }
        _4 = false;
        return _2;
    }
    rt::unreachable()
}

/// `slab::policy::impl-Pool::kept`
pub unsafe fn f75_kept(mut _0: *mut u8) -> u64 {
    let mut _1: u64 = rt::zeroed();
    _1 = _0.wrapping_add(32).cast::<u64>().read();
    return _1;
}

/// `slab::arena::impl-Arena::new`
pub unsafe fn f76_new(mut _0: u64) -> T14_Arena {
    let mut _1: T14_Arena = rt::zeroed();
    let mut _2: T15_Vec = rt::zeroed();
    let mut _3: T11_Vec = rt::zeroed();
    let mut _4: T17_Pool = rt::zeroed();
    _2 = f212_new();
    _3 = f102_new();
    _4 = f213_new(_0);
    _1 = T14_Arena { f0: _2, f1: _3, f2: _4, f3: 0u64 };
    return _1;
}

/// `alloc::vec::impl-Vec-T::new<slab::cache::Track>`
pub unsafe fn f77_new() -> T18_Vec {
    let mut _0: T18_Vec = rt::zeroed();
    let mut _1: usize = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T19_Header = rt::zeroed();
    let mut _6: T10_Global = rt::zeroed();
    _1 = f214_dangling_address();
    _4 = core::ptr::without_provenance_mut::<u8>(0usize);
    _3 = _4.with_addr(_1);
    _2 = _3;
    _5 = T19_Header { f0: _2, f1: 0usize, f2: 0usize };
    _6 = T10_Global {  };
    _0 = T18_Vec { f0: _5, f1: _6 };
    return _0;
}

/// `alloc::vec::impl-Vec-T-A-2::len<slab::cache::Track, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f78_len(mut _0: *mut u8) -> usize {
    let mut _1: usize = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    _3 = _0;
    _2 = _3;
    _1 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    return _1;
}

/// `alloc::vec::impl-Vec-T-A::push<slab::cache::Track, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f79_push(mut _0: *mut u8, mut _1: T37_Track) -> () {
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
        _8 = size_of::<T37_Track>();
        _7 = f206_doubled(_4, _8);
        _10 = _0.wrapping_add(rt::pick(12, 24));
        _11 = _2.cast::<*mut u8>().read();
        _9 = f215_grow_to(_10, _11, _4, _7);
        _2.cast::<*mut u8>().write(_9);
        _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().write(_7);
    }
    _13 = _2.cast::<*mut u8>().read();
    _12 = f216_slot(_13, _4);
    _12.cast::<T37_Track>().write(_1);
    _14 = ();
    _15 = rt::Int::add(_4, 1usize);
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_15);
    return ();
}

/// `core::num::unsigned::arithmetic::impl-u32::checked_add`
pub unsafe fn f80_checked_add(mut _0: u32, mut _1: u32) -> T13_Option {
    let mut _2: T13_Option = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: u32 = rt::zeroed();
    let mut _5: u32 = rt::zeroed();
    _4 = !_0;
    _3 = _1 > _4;
    if _3 {
        _2 = T13_Option::v0();
    } else {
        _5 = rt::Int::add(_0, _1);
        _2 = T13_Option::v1(_5);
    }
    return _2;
}

/// `slab::cache::write_whole`
pub unsafe fn f81_write_whole(mut _0: *mut u8, mut _1: *mut u8, mut _2: T1_RefSlice) -> T38_Option {
    let mut _3: T38_Option = rt::zeroed();
    let mut _4: u32 = rt::zeroed();
    let mut _5: u32 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: u64 = rt::zeroed();
    let mut _8: T13_Option = rt::zeroed();
    let mut _9: T33_Result = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: u32 = rt::zeroed();
    let mut _13: T38_Option = rt::zeroed();
    let mut _14: T13_Option = rt::zeroed();
    let mut _15: u32 = rt::zeroed();
    let mut _16: T38_Option = rt::zeroed();
    let mut _17: T20_Option = rt::zeroed();
    let mut _19: *mut u8 = rt::zeroed();
    let mut _20: T1_RefSlice = rt::zeroed();
    let mut _21: T21_SliceRef = rt::zeroed();
    let mut _22: T38_Option = rt::zeroed();
    let mut _23: u64 = rt::zeroed();
    let mut _24: u32 = rt::zeroed();
    let mut _25: *mut u8 = rt::zeroed();
    let mut _26: u64 = rt::zeroed();
    let mut _27: usize = rt::zeroed();
    let mut _28: *mut u8 = rt::zeroed();
    let mut _29: () = rt::zeroed();
    let mut _30: T21_SliceRef = rt::zeroed();
    let mut _31: *mut u8 = rt::zeroed();
    let mut _32: () = rt::zeroed();
    let mut _33: *mut u8 = rt::zeroed();
    let mut _35: usize = rt::zeroed();
    let mut _36: u32 = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T21_SliceRef>::uninit();
        _6 = (&raw mut storage).cast::<u8>();
        _11 = _1;
        _10 = f69_len(_11);
        _9 = f70_try_from(_10);
        _8 = f74_ok(_9);
        _36 = rt::Enum::variant_of(&_8);
        match _36 as u32 {
            1 => {
                _12 = rt::field::<_, u32>(&_8, 1, 4);
                _4 = _12;
            }
            0 => {
                _13 = T38_Option::v0();
                return _13;
            }
            _ => {
                rt::unreachable();
            }
        }
        _14 = f80_checked_add(_4, 1u32);
        _36 = rt::Enum::variant_of(&_14);
        match _36 as u32 {
            1 => {
                _15 = rt::field::<_, u32>(&_14, 1, 4);
                _5 = _15;
            }
            0 => {
                _16 = T38_Option::v0();
                return _16;
            }
            _ => {
                rt::unreachable();
            }
        }
        _35 = _2.f1;
        _33 = _2.f0;
        _20 = T1_RefSlice { f0: _33, f1: _35 };
        _19 = _0;
        _17 = f23_append_whole(_19, _20);
        _36 = rt::Enum::variant_of(&_17);
        match _36 as u32 {
            1 => {
                _21 = rt::field::<_, T21_SliceRef>(&_17, 1, 4);
                _6.cast::<T21_SliceRef>().write(_21);
            }
            0 => {
                _22 = T38_Option::v0();
                return _22;
            }
            _ => {
                rt::unreachable();
            }
        }
        _25 = _6;
        _24 = f20_len(_25);
        _23 = _24 as u64;
        _27 = f171_size_of();
        _26 = _27 as u64;
        _7 = rt::Int::add(_23, _26);
        _28 = _1;
        _30 = _6.cast::<T21_SliceRef>().read();
        _29 = f170_push(_28, _30);
        _31 = _1.wrapping_add(rt::pick(12, 24));
        _32 = f71_push(_31, _5);
        _3 = T38_Option::v1(_7);
    }
    return _3;
}

/// `slab::arena::impl-Arena::resize`
pub unsafe fn f82_resize(mut _0: *mut u8, mut _1: u64) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: () = rt::zeroed();
    _2 = _0.wrapping_add(rt::pick(32, 48));
    _3 = f217_resize(_2, _1);
    return ();
}

/// `slab::cache::impl-Cache::owes`
pub unsafe fn f83_owes(mut _0: *mut u8) -> u64 {
    let mut _1: u64 = rt::zeroed();
    let mut _2: u64 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: u64 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    _4 = _0.wrapping_add(rt::pick(48, 80));
    _3 = f44_pool(_4);
    _2 = f218_excess(_3);
    _7 = _0.wrapping_add(rt::pick(48, 80));
    _6 = f44_pool(_7);
    _5 = f219_reclaimable(_6);
    _1 = f85_min(_2, _5);
    return _1;
}

/// `core::num::unsigned::dividing::impl-u64::div_ceil`
pub unsafe fn f84_div_ceil(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64 = rt::zeroed();
    let mut _3: u64 = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: u64 = rt::zeroed();
    _3 = f220_div_euclid(_0, _1);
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
pub unsafe fn f85_min(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64 = rt::zeroed();
    _2 = Ord::min(_0, _1);
    return _2;
}

/// `slab::cache::impl-Cache::pay`
pub unsafe fn f86_pay(mut _0: *mut u8, mut _1: usize, mut _2: u64, mut _3: u64, mut _4: bool) -> T39_Payment {
    let mut _5: T39_Payment = rt::zeroed();
    let mut _6: u64 = rt::zeroed();
    let mut _7: u64 = rt::zeroed();
    let mut _8: u64 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    let mut _13: T38_Option = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _16: T25_Option = rt::zeroed();
    let mut _17: T28_MutSlice = rt::zeroed();
    let mut _18: *mut u8 = rt::zeroed();
    let mut _19: T39_Payment = rt::zeroed();
    let mut _20: *mut u8 = rt::zeroed();
    let mut _21: T31_VecDeque = rt::zeroed();
    let mut _22: T31_VecDeque = rt::zeroed();
    let mut _23: *mut u8 = rt::zeroed();
    let mut _24: bool = rt::zeroed();
    let mut _25: bool = rt::zeroed();
    let mut _26: bool = rt::zeroed();
    let mut _27: bool = rt::zeroed();
    let mut _28: *mut u8 = rt::zeroed();
    let mut _29: *mut u8 = rt::zeroed();
    let mut _30: u64 = rt::zeroed();
    let mut _31: T2_Option = rt::zeroed();
    let mut _32: *mut u8 = rt::zeroed();
    let mut _33: T0_GroupId = rt::zeroed();
    let mut _34: T29_Option = rt::zeroed();
    let mut _35: *mut u8 = rt::zeroed();
    let mut _36: T0_GroupId = rt::zeroed();
    let mut _37: T26_Meta = rt::zeroed();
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
    let mut _56: T25_Option = rt::zeroed();
    let mut _57: T28_MutSlice = rt::zeroed();
    let mut _58: *mut u8 = rt::zeroed();
    let mut _59: *mut u8 = rt::zeroed();
    let mut _60: T31_VecDeque = rt::zeroed();
    let mut _61: bool = rt::zeroed();
    let mut _62: *mut u8 = rt::zeroed();
    let mut _65: u32 = rt::zeroed();
    let mut _66: () = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T31_VecDeque>::uninit();
        _10 = (&raw mut storage).cast::<u8>();
        _61 = false;
        _15 = _0.wrapping_add(rt::pick(48, 80));
        _14 = f44_pool(_15);
        _13 = f221_average(_14);
        _6 = f222_unwrap_or(_13, 0u64);
        _7 = _2;
        _8 = 0u64;
        'b0: {
            'b1: {
                _18 = _0.wrapping_add(rt::pick(160, 208));
                _17 = f47_deref_mut(_18);
                _16 = f48_get_mut(_17, _1);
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
            _19 = T39_Payment { f0: _7, f1: _8 };
            return _19;
        }
        _20 = _9.wrapping_add(32);
        _21 = f59_new();
        _22 = f60_replace(_20, _21);
        _10.cast::<T31_VecDeque>().write(_22);
        _61 = true;
        _23 = _10;
        _11 = f223_len(_23);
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
                                let mut storage = core::mem::MaybeUninit::<T26_Meta>::uninit();
                                _29 = (&raw mut storage).cast::<u8>();
                                _11 = rt::Int::sub(_11, 1usize);
                                'b6: {
                                    'b7: {
                                        _32 = _10;
                                        _31 = f61_pop_front(_32);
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
                                        _34 = f51_meta(_35, _36);
                                        _65 = rt::Enum::variant_of(&_34);
                                        match _65 as u32 {
                                            1 => {
                                            }
                                            _ => {
                                                break 'b9;
                                            }
                                        }
                                        _37 = rt::field::<_, T26_Meta>(&_34, 1, 0);
                                        _29.cast::<T26_Meta>().write(_37);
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
                                                _38 = f224_is_kept(_40);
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
                                        _43 = f50_push_back(_42, _44);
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
                                        _49 = f225_push_front(_48, _50);
                                        break 'b2;
                                    }
                                }
                                _54 = _28;
                                _53 = f62_slot(_54);
                                _52 = _0;
                                _30 = f63_evict(_52, _53);
                                _55 = f226_saturating_sub(_7, _30);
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
                _57 = f47_deref_mut(_58);
                _56 = f48_get_mut(_57, _1);
                _65 = rt::Enum::variant_of(&_56);
                match _65 as u32 {
                    1 => {
                    }
                    _ => {
                        break 'b17;
                    }
                }
                _59 = rt::field::<_, *mut u8>(&_56, 1, 0);
                _60 = _10.cast::<T31_VecDeque>().read();
                _61 = false;
                _62 = _59.wrapping_add(32);
                _66 = f64_drop(_62);
                _62.cast::<T31_VecDeque>().write(_60);
                break 'b16;
            }
        }
        _5 = T39_Payment { f0: _7, f1: _8 };
        if _61 {
            _62 = _10;
            _66 = f64_drop(_62);
        }
        _61 = false;
    }
    return _5;
}

/// `core::cmp::impl-u64::max`
pub unsafe fn f87_max(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64 = rt::zeroed();
    _2 = Ord::max(_0, _1);
    return _2;
}

/// `core::num::unsigned::arithmetic::impl-u32::saturating_sub`
pub unsafe fn f88_saturating_sub(mut _0: u32, mut _1: u32) -> u32 {
    let mut _2: u32 = rt::zeroed();
    _2 = _0.saturating_sub(_1);
    return _2;
}

/// `slab::policy::impl-Pool::used`
pub unsafe fn f89_used(mut _0: *mut u8) -> u64 {
    let mut _1: u64 = rt::zeroed();
    _1 = _0.wrapping_add(24).cast::<u64>().read();
    return _1;
}

/// `alloc::vec::impl-Vec-T-A-2::len<slab::store::Slab, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f90_len(mut _0: *mut u8) -> usize {
    let mut _1: usize = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    _3 = _0;
    _2 = _3;
    _1 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    return _1;
}

/// `slab::store::impl-StreamSlab::writable`
pub unsafe fn f91_writable(mut _0: *mut u8, mut _1: T40_Lane, mut _2: usize) -> T13_Option {
    let mut _3: T13_Option = rt::zeroed();
    let mut _4: T13_Option = rt::zeroed();
    let mut _5: u32 = rt::zeroed();
    let mut _6: T25_Option = rt::zeroed();
    let mut _7: T43_RefSlice = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: bool = rt::zeroed();
    let mut _12: bool = rt::zeroed();
    let mut _13: usize = rt::zeroed();
    let mut _14: u32 = rt::zeroed();
    let mut _15: T13_Option = rt::zeroed();
    let mut _16: *mut u8 = rt::zeroed();
    let mut _20: u32 = rt::zeroed();
    _20 = rt::Enum::variant_of(&_1);
    match _20 as u32 {
        0 => {
            _4 = _0.wrapping_add(rt::pick(24, 48)).cast::<T13_Option>().read();
        }
        1 => {
            _4 = _0.wrapping_add(rt::pick(32, 56)).cast::<T13_Option>().read();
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
                    _7 = f97_deref(_8);
                    _9 = _5 as usize;
                    _6 = f98_get(_7, _9);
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
                            _13 = f103_room(_10);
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
                            _15 = T13_Option::v1(_5);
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
    _3 = f227_open(_16, _1, _2);
    return _3;
}

/// `slab::store::impl-StreamSlab::write`
pub unsafe fn f92_write(mut _0: *mut u8, mut _1: u32, mut _2: T1_RefSlice) -> T21_SliceRef {
    let mut _3: T21_SliceRef = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: u32 = rt::zeroed();
    let mut _6: u32 = rt::zeroed();
    let mut _7: T41_MutSlice = rt::zeroed();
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
    _7 = f94_deref_mut(_8);
    _9 = _1 as usize;
    _18 = _7.f1;
    _16 = _7.f0;
    _18 = rt::Int::sub(_18, _9);
    _18 = rt::Int::sub(_18, 1usize);
    _22 = _16.cast::<T44_Slab>().wrapping_add(_9).cast::<u8>();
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
    _6 = f96_write(_14, _15);
    _3 = T21_SliceRef { f0: _1, f1: _5, f2: _6 };
    return _3;
}

/// `core::slice::impl-RefSlice-a-T-3::len<u8>`
pub unsafe fn f93_len(mut _0: T1_RefSlice) -> usize {
    let mut _1: usize = rt::zeroed();
    _1 = _0.f1;
    return _1;
}

/// `alloc::vec::impl-DerefSliceMut-for-Vec-T-A::deref_mut<slab::store::Slab, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f94_deref_mut(mut _0: *mut u8) -> T41_MutSlice {
    let mut _1: T41_MutSlice = rt::zeroed();
    let mut _2: T41_MutSlice = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T41_MutSlice = rt::zeroed();
    let mut _6: T41_MutSlice = rt::zeroed();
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
    _6 = f228_from_raw_parts_mut(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T41_MutSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T41_MutSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T41_MutSlice { f0: _10, f1: _12 };
    return _1;
}

/// `core::slice::impl-MutSlice-a-T::get_mut<slab::store::Slab, usize, impl core::slice::index::impl-SliceIndex-a-mut-T-for-usize<slab::store::Slab>>`
pub unsafe fn f95_get_mut(mut _0: T41_MutSlice, mut _1: usize) -> T25_Option {
    let mut _2: T25_Option = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: T41_MutSlice = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    _3 = _1;
    _7 = _0.f1;
    _5 = _0.f0;
    _4 = T41_MutSlice { f0: _5, f1: _7 };
    _2 = f229_get(_3, _4);
    return _2;
}

/// `slab::store::impl-Slab::write`
pub unsafe fn f96_write(mut _0: *mut u8, mut _1: T1_RefSlice) -> u32 {
    let mut _2: u32 = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: T23_MutSlice = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: T47_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _9: T23_MutSlice = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _12: T23_MutSlice = rt::zeroed();
    let mut _13: usize = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    let mut _15: T23_MutSlice = rt::zeroed();
    let mut _17: T23_MutSlice = rt::zeroed();
    let mut _18: T1_RefSlice = rt::zeroed();
    let mut _19: *mut u8 = rt::zeroed();
    let mut _20: () = rt::zeroed();
    let mut _21: T47_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _22: T42_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _23: T53_Location = rt::zeroed();
    let mut _24: usize = rt::zeroed();
    let mut _25: usize = rt::zeroed();
    let mut _26: *mut u8 = rt::zeroed();
    let mut _28: usize = rt::zeroed();
    _6 = _0;
    _5 = f103_room(_6);
    _7 = f93_len(_1);
    _3 = f113_min(_5, _7);
    _10 = _0;
    _9 = f105_as_mut_slice(_10);
    _13 = _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
    _28 = _9.f1;
    _26 = _9.f0;
    _12 = T23_MutSlice { f0: _26, f1: _28 };
    _8 = f106_split_at_mut(_12, _13);
    _4 = _8.f1;
    {
        let mut storage = core::mem::MaybeUninit::<T47_generated_5515cc7a453fbe40>::uninit();
        _14 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T42_generated_5515cc7a453fbe40>::uninit();
            _19 = (&raw mut storage).cast::<u8>();
            _28 = _4.f1;
            _26 = _4.f0;
            _15 = T23_MutSlice { f0: _26, f1: _28 };
            _21 = f106_split_at_mut(_15, _3);
            _14.cast::<T47_generated_5515cc7a453fbe40>().write(_21);
            _22 = f100_split_at(_1, _3);
            _19.cast::<T42_generated_5515cc7a453fbe40>().write(_22);
            _28 = _19.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
            _26 = _19.cast::<*mut u8>().read();
            _18 = T1_RefSlice { f0: _26, f1: _28 };
            _28 = _14.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
            _26 = _14.cast::<*mut u8>().read();
            _17 = T23_MutSlice { f0: _26, f1: _28 };
            _23 = T53_Location::v0();
            _20 = f149_copy_from_slice(_17, _18, _23);
        }
    }
    _24 = _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
    _25 = rt::Int::add(_24, _3);
    _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().write(_25);
    _2 = rt::exact!(_3, usize, u32);
    return _2;
}

/// `alloc::vec::impl-DerefSlice-for-Vec-T-A::deref<slab::store::Slab, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f97_deref(mut _0: *mut u8) -> T43_RefSlice {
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
    _6 = f230_from_raw_parts(_7, _9);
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

/// `core::slice::impl-RefSlice-a-T::get<slab::store::Slab, usize, impl core::slice::index::impl-SliceIndex-a-T-for-usize<slab::store::Slab>>`
pub unsafe fn f98_get(mut _0: T43_RefSlice, mut _1: usize) -> T25_Option {
    let mut _2: T25_Option = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: T43_RefSlice = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    _3 = _1;
    _7 = _0.f1;
    _5 = _0.f0;
    _4 = T43_RefSlice { f0: _5, f1: _7 };
    _2 = f231_get(_3, _4);
    return _2;
}

/// `alloc::vec::impl-Vec-T-A::as_slice<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f99_as_slice(mut _0: *mut u8) -> T1_RefSlice {
    let mut _1: T1_RefSlice = rt::zeroed();
    let mut _2: T1_RefSlice = rt::zeroed();
    let mut _3: T1_RefSlice = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    _3 = f232_deref(_0);
    _6 = _3.f1;
    _4 = _3.f0;
    _2 = T1_RefSlice { f0: _4, f1: _6 };
    _6 = _2.f1;
    _4 = _2.f0;
    _1 = T1_RefSlice { f0: _4, f1: _6 };
    return _1;
}

/// `core::slice::impl-RefSlice-a-T::split_at<u8>`
pub unsafe fn f100_split_at(mut _0: T1_RefSlice, mut _1: usize) -> T42_generated_5515cc7a453fbe40 {
    let mut _2: T42_generated_5515cc7a453fbe40 = rt::zeroed();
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
    _5 = f233_element(_3, _1);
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
    _2 = T42_generated_5515cc7a453fbe40 { f0: _6, f1: _8 };
    return _2;
}

/// `alloc::vec::impl-Vec-T::new<slab::store::Slab>`
pub unsafe fn f101_new() -> T8_Vec {
    let mut _0: T8_Vec = rt::zeroed();
    let mut _1: usize = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T9_Header = rt::zeroed();
    let mut _6: T10_Global = rt::zeroed();
    _1 = f234_dangling_address();
    _4 = core::ptr::without_provenance_mut::<u8>(0usize);
    _3 = _4.with_addr(_1);
    _2 = _3;
    _5 = T9_Header { f0: _2, f1: 0usize, f2: 0usize };
    _6 = T10_Global {  };
    _0 = T8_Vec { f0: _5, f1: _6 };
    return _0;
}

/// `alloc::vec::impl-Vec-T::new<u32>`
pub unsafe fn f102_new() -> T11_Vec {
    let mut _0: T11_Vec = rt::zeroed();
    let mut _1: usize = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T12_Header = rt::zeroed();
    let mut _6: T10_Global = rt::zeroed();
    _1 = f235_dangling_address();
    _4 = core::ptr::without_provenance_mut::<u8>(0usize);
    _3 = _4.with_addr(_1);
    _2 = _3;
    _5 = T12_Header { f0: _2, f1: 0usize, f2: 0usize };
    _6 = T10_Global {  };
    _0 = T11_Vec { f0: _5, f1: _6 };
    return _0;
}

/// `slab::store::impl-Slab::room`
pub unsafe fn f103_room(mut _0: *mut u8) -> usize {
    let mut _1: usize = rt::zeroed();
    let mut _2: usize = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    _3 = _0;
    _2 = f144_len(_3);
    _4 = _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
    _1 = rt::Int::sub(_2, _4);
    return _1;
}

/// `core::option::Option::impl-PartialEq::eq<u32, impl core::cmp::scalars::impl-PartialEq-for-u32>`
pub unsafe fn f104_eq(mut _0: *mut u8, mut _1: *mut u8) -> bool {
    let mut _2: bool = rt::zeroed();
    let mut _3: u32 = rt::zeroed();
    let mut _4: u32 = rt::zeroed();
    let mut _5: bool = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _11: u32 = rt::zeroed();
    _3 = <T13_Option as rt::Enum>::variant(_0);
    _4 = <T13_Option as rt::Enum>::variant(_1);
    _5 = _3 == _4;
    if _5 {
    } else {
        return false;
    }
    _11 = <T13_Option as rt::Enum>::variant(_0);
    match _11 as u32 {
        1 => {
            _6 = _0.wrapping_add(4);
            _7 = _1.wrapping_add(4);
            _2 = f236_eq(_6, _7);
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
pub unsafe fn f105_as_mut_slice(mut _0: *mut u8) -> T23_MutSlice {
    let mut _1: T23_MutSlice = rt::zeroed();
    let mut _2: T23_MutSlice = rt::zeroed();
    let mut _3: T23_MutSlice = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    _4 = _0;
    _3 = f237_deref_mut(_4);
    _7 = _3.f1;
    _5 = _3.f0;
    _2 = T23_MutSlice { f0: _5, f1: _7 };
    _7 = _2.f1;
    _5 = _2.f0;
    _1 = T23_MutSlice { f0: _5, f1: _7 };
    return _1;
}

/// `core::slice::impl-MutSlice-a-T::split_at_mut<u8>`
pub unsafe fn f106_split_at_mut(mut _0: T23_MutSlice, mut _1: usize) -> T47_generated_5515cc7a453fbe40 {
    let mut _2: T47_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: T23_MutSlice = rt::zeroed();
    let mut _7: T23_MutSlice = rt::zeroed();
    let mut _8: T23_MutSlice = rt::zeroed();
    let mut _9: T23_MutSlice = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _14: usize = rt::zeroed();
    _3 = _0.f0;
    _4 = _0.f1;
    _5 = f233_element(_3, _1);
    _7 = T23_MutSlice { f0: _3, f1: _1 };
    _14 = _7.f1;
    _12 = _7.f0;
    _6 = T23_MutSlice { f0: _12, f1: _14 };
    _10 = _5;
    _11 = rt::Int::sub(_4, _1);
    _9 = T23_MutSlice { f0: _10, f1: _11 };
    _14 = _9.f1;
    _12 = _9.f0;
    _8 = T23_MutSlice { f0: _12, f1: _14 };
    _2 = T47_generated_5515cc7a453fbe40 { f0: _6, f1: _8 };
    return _2;
}

/// `core::slice::ends::impl-RefSlice-a-T::last<slab::store::Slab>`
pub unsafe fn f107_last(mut _0: T43_RefSlice) -> T25_Option {
    let mut _1: T25_Option = rt::zeroed();
    let mut _2: usize = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: T25_Option = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    _2 = f238_len(_0);
    _3 = _2 == 0usize;
    if _3 {
        _4 = T25_Option::v0();
        return _4;
    }
    _6 = rt::Int::sub(_2, 1usize);
    _9 = _0.f1;
    _7 = _0.f0;
    _9 = rt::Int::sub(_9, _6);
    _9 = rt::Int::sub(_9, 1usize);
    _13 = _7.cast::<T44_Slab>().wrapping_add(_6).cast::<u8>();
    _5 = _13;
    _1 = T25_Option::v1(_5);
    return _1;
}

/// `alloc::vec::editing::impl-Vec-T-A::pop<slab::store::Slab, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f108_pop(mut _0: *mut u8) -> T48_Option {
    let mut _1: T48_Option = rt::zeroed();
    let mut _2: bool = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T48_Option = rt::zeroed();
    let mut _6: T44_Slab = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    _4 = _0;
    _3 = f90_len(_4);
    _2 = _3 == 0usize;
    if _2 {
        _5 = T48_Option::v0();
        return _5;
    }
    _7 = _0;
    _6 = f239_remove_last(_7);
    _1 = T48_Option::v1(_6);
    return _1;
}

/// `core::option::Option::impl-Drop::drop<slab::store::Slab, impl slab::store::Slab::impl-Drop>`
pub unsafe fn f109_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _4: u32 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    _4 = <T48_Option as rt::Enum>::variant(_0);
    match _4 as u32 {
        0 => {
            return ();
        }
        1 => {
            _1 = _0;
            _5 = f240_drop(_1);
            return ();
        }
        _ => {
            rt::unreachable();
        }
    }
    rt::unreachable()
}

/// `alloc::vec::impl-Vec-T::new<slab::cases::Written>`
pub unsafe fn f110_new() -> T49_Vec {
    let mut _0: T49_Vec = rt::zeroed();
    let mut _1: usize = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T50_Header = rt::zeroed();
    let mut _6: T10_Global = rt::zeroed();
    _1 = f241_dangling_address();
    _4 = core::ptr::without_provenance_mut::<u8>(0usize);
    _3 = _4.with_addr(_1);
    _2 = _3;
    _5 = T50_Header { f0: _2, f1: 0usize, f2: 0usize };
    _6 = T10_Global {  };
    _0 = T49_Vec { f0: _5, f1: _6 };
    return _0;
}

/// `core::slice::iter::impl-RefSlice-a-T::iter<u8>`
pub unsafe fn f111_iter(mut _0: T1_RefSlice) -> T51_Iter {
    let mut _1: T51_Iter = rt::zeroed();
    let mut _2: T1_RefSlice = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    _5 = _0.f1;
    _3 = _0.f0;
    _2 = T1_RefSlice { f0: _3, f1: _5 };
    _1 = T51_Iter { f0: _2, f1: 0usize };
    return _1;
}

/// `core::slice::iter::impl-Iterator-for-Iter-a-T::next<u8>`
pub unsafe fn f112_next(mut _0: *mut u8) -> T25_Option {
    let mut _1: T25_Option = rt::zeroed();
    let mut _2: T1_RefSlice = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: T25_Option = rt::zeroed();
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
        _6 = T25_Option::v0();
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
    _1 = T25_Option::v1(_8);
    return _1;
}

/// `core::cmp::impl-usize::min`
pub unsafe fn f113_min(mut _0: usize, mut _1: usize) -> usize {
    let mut _2: usize = rt::zeroed();
    _2 = Ord::min(_0, _1);
    return _2;
}

/// `slab::cases::payload`
pub unsafe fn f114_payload(mut _0: T1_RefSlice, mut _1: usize) -> T1_RefSlice {
    let mut _2: T1_RefSlice = rt::zeroed();
    let mut _3: T1_RefSlice = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T1_RefSlice = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: T42_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T42_generated_5515cc7a453fbe40>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _5 = _0;
        _7 = f93_len(_0);
        _6 = f113_min(_1, _7);
        _8 = f100_split_at(_5, _6);
        _4.cast::<T42_generated_5515cc7a453fbe40>().write(_8);
        _11 = _4.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
        _9 = _4.cast::<*mut u8>().read();
        _3 = T1_RefSlice { f0: _9, f1: _11 };
    }
    _11 = _3.f1;
    _9 = _3.f0;
    _2 = T1_RefSlice { f0: _9, f1: _11 };
    return _2;
}

/// `alloc::vec::impl-Vec-T::new<u8>`
pub unsafe fn f115_new() -> T45_Vec {
    let mut _0: T45_Vec = rt::zeroed();
    let mut _1: usize = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T46_Header = rt::zeroed();
    let mut _6: T10_Global = rt::zeroed();
    _1 = f242_dangling_address();
    _4 = core::ptr::without_provenance_mut::<u8>(0usize);
    _3 = _4.with_addr(_1);
    _2 = _3;
    _5 = T46_Header { f0: _2, f1: 0usize, f2: 0usize };
    _6 = T10_Global {  };
    _0 = T45_Vec { f0: _5, f1: _6 };
    return _0;
}

/// `alloc::vec::impl-Vec-T-A::push<slab::cases::Written, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f116_push(mut _0: *mut u8, mut _1: T52_Written) -> () {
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
        _8 = size_of::<T52_Written>();
        _7 = f206_doubled(_4, _8);
        _10 = _0.wrapping_add(rt::pick(12, 24));
        _11 = _2.cast::<*mut u8>().read();
        _9 = f243_grow_to(_10, _11, _4, _7);
        _2.cast::<*mut u8>().write(_9);
        _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().write(_7);
    }
    _13 = _2.cast::<*mut u8>().read();
    _12 = f244_slot(_13, _4);
    _12.cast::<T52_Written>().write(_1);
    _14 = ();
    _15 = rt::Int::add(_4, 1usize);
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_15);
    return ();
}

/// `alloc::vec::impl-DerefSliceMut-for-Vec-T-A::deref_mut<slab::cases::Written, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f117_deref_mut(mut _0: *mut u8) -> T56_MutSlice {
    let mut _1: T56_MutSlice = rt::zeroed();
    let mut _2: T56_MutSlice = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T56_MutSlice = rt::zeroed();
    let mut _6: T56_MutSlice = rt::zeroed();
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
    _6 = f245_from_raw_parts_mut(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T56_MutSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T56_MutSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T56_MutSlice { f0: _10, f1: _12 };
    return _1;
}

/// `core::slice::ends::impl-MutSlice-a-T::last_mut<slab::cases::Written>`
pub unsafe fn f118_last_mut(mut _0: T56_MutSlice) -> T25_Option {
    let mut _1: T25_Option = rt::zeroed();
    let mut _2: usize = rt::zeroed();
    let mut _3: T55_RefSlice = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: T25_Option = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _8: T56_MutSlice = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    _12 = _0.f1;
    _10 = _0.f0;
    _3 = T55_RefSlice { f0: _10, f1: _12 };
    _2 = f246_len(_3);
    _4 = _2 == 0usize;
    if _4 {
        _5 = T25_Option::v0();
        return _5;
    }
    _9 = rt::Int::sub(_2, 1usize);
    _12 = _0.f1;
    _10 = _0.f0;
    _8 = T56_MutSlice { f0: _10, f1: _12 };
    _6 = f247_index_mut(_8, _9);
    _1 = T25_Option::v1(_6);
    return _1;
}

/// `alloc::vec::editing::impl-Vec-T-A::extend_from_slice<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::clone::impl-Clone-for-T<u8>>`
pub unsafe fn f119_extend_from_slice(mut _0: *mut u8, mut _1: T1_RefSlice) -> () {
    let mut _2: bool = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T73_closure_1 = rt::zeroed();
    let mut _6: () = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: T1_RefSlice = rt::zeroed();
    let mut _10: () = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _13: usize = rt::zeroed();
    _2 = f248_clones_in_bulk();
    if _2 {
        _5 = T73_closure_1 { f0: _1 };
        _4 = _0;
        _6 = f249_replace_with(_4, _5);
    } else {
        _13 = _1.f1;
        _11 = _1.f0;
        _9 = T1_RefSlice { f0: _11, f1: _13 };
        _8 = _0;
        _10 = f250_append_clones(_8, _9);
    }
    return ();
}

/// `core::slice::impl-MutSlice-a-T::get_mut<slab::cases::Written, usize, impl core::slice::index::impl-SliceIndex-a-mut-T-for-usize<slab::cases::Written>>`
pub unsafe fn f120_get_mut(mut _0: T56_MutSlice, mut _1: usize) -> T25_Option {
    let mut _2: T25_Option = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: T56_MutSlice = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    _3 = _1;
    _7 = _0.f1;
    _5 = _0.f0;
    _4 = T56_MutSlice { f0: _5, f1: _7 };
    _2 = f251_get(_3, _4);
    return _2;
}

/// `alloc::vec::impl-DerefSlice-for-Vec-T-A::deref<slab::cases::Written, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f121_deref(mut _0: *mut u8) -> T55_RefSlice {
    let mut _1: T55_RefSlice = rt::zeroed();
    let mut _2: T55_RefSlice = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T55_RefSlice = rt::zeroed();
    let mut _6: T55_RefSlice = rt::zeroed();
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
    _5 = T55_RefSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T55_RefSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T55_RefSlice { f0: _10, f1: _12 };
    return _1;
}

/// `core::slice::ends::impl-RefSlice-a-T::last<slab::cases::Written>`
pub unsafe fn f122_last(mut _0: T55_RefSlice) -> T25_Option {
    let mut _1: T25_Option = rt::zeroed();
    let mut _2: usize = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: T25_Option = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    _2 = f246_len(_0);
    _3 = _2 == 0usize;
    if _3 {
        _4 = T25_Option::v0();
        return _4;
    }
    _6 = rt::Int::sub(_2, 1usize);
    _9 = _0.f1;
    _7 = _0.f0;
    _9 = rt::Int::sub(_9, _6);
    _9 = rt::Int::sub(_9, 1usize);
    _13 = _7.cast::<T52_Written>().wrapping_add(_6).cast::<u8>();
    _5 = _13;
    _1 = T25_Option::v1(_5);
    return _1;
}

/// `core::slice::impl-RefSlice-a-T::get<slab::cases::Written, usize, impl core::slice::index::impl-SliceIndex-a-T-for-usize<slab::cases::Written>>`
pub unsafe fn f123_get(mut _0: T55_RefSlice, mut _1: usize) -> T25_Option {
    let mut _2: T25_Option = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: T55_RefSlice = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    _3 = _1;
    _7 = _0.f1;
    _5 = _0.f0;
    _4 = T55_RefSlice { f0: _5, f1: _7 };
    _2 = f253_get(_3, _4);
    return _2;
}

/// `core::num::unsigned::arithmetic::impl-u64::saturating_add`
pub unsafe fn f124_saturating_add(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64 = rt::zeroed();
    _2 = _0.saturating_add(_1);
    return _2;
}

/// `core::num::unsigned::arithmetic::impl-u64::wrapping_mul`
pub unsafe fn f125_wrapping_mul(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64 = rt::zeroed();
    _2 = _0.wrapping_mul(_1);
    return _2;
}

/// `core::num::unsigned::arithmetic::impl-u64::wrapping_add`
pub unsafe fn f126_wrapping_add(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64 = rt::zeroed();
    _2 = _0.wrapping_add(_1);
    return _2;
}

/// `slab::cases::fold`
pub unsafe fn f127_fold(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64 = rt::zeroed();
    let mut _3: u64 = rt::zeroed();
    _3 = _0 ^ _1;
    _2 = f125_wrapping_mul(_3, 1099511628211u64);
    return _2;
}

/// `alloc::vec::impl-Vec-T-A-2::len<slab::cases::Written, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f128_len(mut _0: *mut u8) -> usize {
    let mut _1: usize = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    _3 = _0;
    _2 = _3;
    _1 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    return _1;
}

/// `alloc::vec::editing::impl-Vec-T-A::swap_remove<slab::cases::Written, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f129_swap_remove(mut _0: *mut u8, mut _1: usize, mut _2: T53_Location) -> T52_Written {
    let mut _3: T52_Written = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T52_Written = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: bool = rt::zeroed();
    let mut _8: T74_RefStr = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: T1_RefSlice = rt::zeroed();
    let mut _11: T75_generated_7f443bcd057b90f4 = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: bool = rt::zeroed();
    let mut _14: usize = rt::zeroed();
    let mut _15: T52_Written = rt::zeroed();
    let mut _16: *mut u8 = rt::zeroed();
    let mut _19: usize = rt::zeroed();
    _6 = _0;
    _4 = f128_len(_6);
    _7 = _4 <= _1;
    if _7 {
        _9 = S0_string_0.get();
        _19 = 19usize;
        _10 = T1_RefSlice { f0: _9, f1: _19 };
        _8 = T74_RefStr { f0: _10 };
        _11 = f254_abort(_8, _2);
        rt::unreachable();
    }
    _12 = _0;
    _5 = f255_remove_last(_12);
    _14 = rt::Int::sub(_4, 1usize);
    _13 = _1 == _14;
    if _13 {
        _15 = _5;
        return _15;
    }
    _16 = _0;
    _3 = f256_replace(_16, _1, _5);
    return _3;
}

/// `slab::cases::Written::impl-Drop::drop`
pub unsafe fn f130_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    _1 = _0.wrapping_add(16);
    _5 = f146_drop(_1);
    return ();
}

/// `core::slice::iter::impl-RefSlice-a-T::iter<slab::cases::Written>`
pub unsafe fn f131_iter(mut _0: T55_RefSlice) -> T54_Iter {
    let mut _1: T54_Iter = rt::zeroed();
    let mut _2: T55_RefSlice = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    _5 = _0.f1;
    _3 = _0.f0;
    _2 = T55_RefSlice { f0: _3, f1: _5 };
    _1 = T54_Iter { f0: _2, f1: 0usize };
    return _1;
}

/// `core::slice::iter::impl-Iterator-for-Iter-a-T::next<slab::cases::Written>`
pub unsafe fn f132_next(mut _0: *mut u8) -> T25_Option {
    let mut _1: T25_Option = rt::zeroed();
    let mut _2: T55_RefSlice = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: T25_Option = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    let mut _16: *mut u8 = rt::zeroed();
    _2 = _0.cast::<T55_RefSlice>().read();
    _3 = _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _5 = _2.f1;
    _4 = _3 >= _5;
    if _4 {
        _6 = T25_Option::v0();
        return _6;
    }
    _7 = rt::Int::add(_3, 1usize);
    _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_7);
    _9 = _3;
    _12 = _2.f1;
    _10 = _2.f0;
    _12 = rt::Int::sub(_12, _9);
    _12 = rt::Int::sub(_12, 1usize);
    _16 = _10.cast::<T52_Written>().wrapping_add(_9).cast::<u8>();
    _8 = _16;
    _1 = T25_Option::v1(_8);
    return _1;
}

/// `slab::cases::matches`
pub unsafe fn f133_matches(mut _0: *mut u8, mut _1: *mut u8) -> T57_Option {
    let mut _2: T57_Option = rt::zeroed();
    let mut _3: T1_RefSlice = rt::zeroed();
    let mut _4: T5_Frame = rt::zeroed();
    let mut _5: T4_Option = rt::zeroed();
    let mut _6: T0_GroupId = rt::zeroed();
    let mut _7: T5_Frame = rt::zeroed();
    let mut _8: T57_Option = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: T76_RangeInclusive = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: T13_Option = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _14: u32 = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _16: *mut u8 = rt::zeroed();
    let mut _17: T1_RefSlice = rt::zeroed();
    let mut _18: T3_Option = rt::zeroed();
    let mut _19: T0_GroupId = rt::zeroed();
    let mut _20: T1_RefSlice = rt::zeroed();
    let mut _21: T57_Option = rt::zeroed();
    let mut _22: bool = rt::zeroed();
    let mut _23: bool = rt::zeroed();
    let mut _24: usize = rt::zeroed();
    let mut _25: usize = rt::zeroed();
    let mut _26: T1_RefSlice = rt::zeroed();
    let mut _27: T57_Option = rt::zeroed();
    let mut _28: T42_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _29: T1_RefSlice = rt::zeroed();
    let mut _30: usize = rt::zeroed();
    let mut _31: T1_RefSlice = rt::zeroed();
    let mut _32: T1_RefSlice = rt::zeroed();
    let mut _33: bool = rt::zeroed();
    let mut _34: bool = rt::zeroed();
    let mut _35: *mut u8 = rt::zeroed();
    let mut _36: *mut u8 = rt::zeroed();
    let mut _37: T57_Option = rt::zeroed();
    let mut _38: T1_RefSlice = rt::zeroed();
    let mut _39: *mut u8 = rt::zeroed();
    let mut _41: usize = rt::zeroed();
    let mut _42: u32 = rt::zeroed();
    let mut _43: () = rt::zeroed();
    _6 = _1.cast::<T0_GroupId>().read();
    _5 = f8_frame(_0, _6, 0u32);
    _42 = rt::Enum::variant_of(&_5);
    match _42 as u32 {
        1 => {
            _7 = rt::field::<_, T5_Frame>(&_5, 1, 4);
            _4 = _7;
        }
        0 => {
            _8 = T57_Option::v0();
            return _8;
        }
        _ => {
            rt::unreachable();
        }
    }
    _9 = _1.wrapping_add(16);
    _3 = f99_as_slice(_9);
    _10 = f257_new(0u32, 4294967295u32);
    'b0: {
        'b1: {
            {
                let mut storage = core::mem::MaybeUninit::<T76_RangeInclusive>::uninit();
                _11 = (&raw mut storage).cast::<u8>();
                _11.cast::<T76_RangeInclusive>().write(_10);
                'b2: {
                    'l3: loop {
                        _13 = _11;
                        _12 = f258_next(_13);
                        _42 = rt::Enum::variant_of(&_12);
                        match _42 as u32 {
                            1 => {
                                _14 = rt::field::<_, u32>(&_12, 1, 4);
                                {
                                    let mut storage = core::mem::MaybeUninit::<T1_RefSlice>::uninit();
                                    _15 = (&raw mut storage).cast::<u8>();
                                    {
                                        let mut storage = core::mem::MaybeUninit::<T1_RefSlice>::uninit();
                                        _16 = (&raw mut storage).cast::<u8>();
                                        'b4: {
                                            'b5: {
                                                _19 = _1.cast::<T0_GroupId>().read();
                                                _18 = f4_chunk(_0, _19, _14);
                                                _42 = rt::Enum::variant_of(&_18);
                                                match _42 as u32 {
                                                    1 => {
                                                    }
                                                    _ => {
                                                        break 'b5;
                                                    }
                                                }
                                                _20 = rt::field::<_, T1_RefSlice>(&_18, 1, 0);
                                                _15.cast::<T1_RefSlice>().write(_20);
                                                break 'b4;
                                            }
                                            _22 = f165_is_empty(_3);
                                            _21 = T57_Option::v1(_22);
                                            _39 = _11;
                                            _43 = f259_drop(_39);
                                            return _21;
                                        }
                                        _26 = _15.cast::<T1_RefSlice>().read();
                                        _24 = f93_len(_26);
                                        _25 = f93_len(_3);
                                        _23 = _24 > _25;
                                        if _23 {
                                            _27 = T57_Option::v1(false);
                                            _39 = _11;
                                            _43 = f259_drop(_39);
                                            return _27;
                                        }
                                        _29 = _3;
                                        _31 = _15.cast::<T1_RefSlice>().read();
                                        _30 = f93_len(_31);
                                        _28 = f100_split_at(_29, _30);
                                        _32 = _28.f0;
                                        _16.cast::<T1_RefSlice>().write(_32);
                                        _17 = _28.f1;
                                        _35 = _16;
                                        _36 = _15;
                                        _34 = f154_eq(_35, _36);
                                        _33 = !_34;
                                        if _33 {
                                            _37 = T57_Option::v1(false);
                                            _39 = _11;
                                            _43 = f259_drop(_39);
                                            return _37;
                                        }
                                        _41 = _17.f1;
                                        _39 = _17.f0;
                                        _38 = T1_RefSlice { f0: _39, f1: _41 };
                                        _3 = _38;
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
                _39 = _11;
                _43 = f259_drop(_39);
            }
            break 'b0;
        }
    }
    _2 = T57_Option::v1(false);
    return _2;
}

/// `core::slice::iter::Iter::impl-Drop::drop<slab::cases::Written>`
pub unsafe fn f134_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `core::slice::iter::Iter::impl-Drop::drop<u8>`
pub unsafe fn f135_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `alloc::vec::impl-Drop-for-Vec-T-A::drop<slab::cases::Written, alloc::alloc::Global, impl slab::cases::Written::impl-Drop, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<alloc::alloc::Global>>`
pub unsafe fn f136_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: T50_Header = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: () = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: T10_Global = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: () = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: T10_Global = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _19: () = rt::zeroed();
    _1 = _0;
    _3 = _1;
    _4 = f260_truncate(_3, 0usize);
    _2 = _1.cast::<T50_Header>().read();
    {
        let mut storage = core::mem::MaybeUninit::<T10_Global>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _6 = _1.wrapping_add(rt::pick(12, 24));
        _7 = _6.cast::<T10_Global>().read();
        _5.cast::<T10_Global>().write(_7);
        _8 = _5;
        _9 = _2.f0;
        _11 = _2.f1;
        _10 = f261_deallocate_in(_8, _9, _11);
        _12 = _1.wrapping_add(rt::pick(12, 24));
        _14 = _5.cast::<T10_Global>().read();
        _12.cast::<T10_Global>().write(_14);
        _13 = ();
    }
    _15 = _0.wrapping_add(rt::pick(12, 24));
    _19 = f262_drop(_15);
    return ();
}

/// `alloc::vec::impl-Vec-T::new<slab::cases::Held>`
pub unsafe fn f137_new() -> T58_Vec {
    let mut _0: T58_Vec = rt::zeroed();
    let mut _1: usize = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T59_Header = rt::zeroed();
    let mut _6: T10_Global = rt::zeroed();
    _1 = f263_dangling_address();
    _4 = core::ptr::without_provenance_mut::<u8>(0usize);
    _3 = _4.with_addr(_1);
    _2 = _3;
    _5 = T59_Header { f0: _2, f1: 0usize, f2: 0usize };
    _6 = T10_Global {  };
    _0 = T58_Vec { f0: _5, f1: _6 };
    return _0;
}

/// `slab::cases::copy`
pub unsafe fn f138_copy(mut _0: T1_RefSlice) -> T45_Vec {
    let mut _1: T45_Vec = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: T45_Vec = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: T1_RefSlice = rt::zeroed();
    let mut _7: () = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T45_Vec>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _3 = f115_new();
        _2.cast::<T45_Vec>().write(_3);
        _10 = _0.f1;
        _8 = _0.f0;
        _6 = T1_RefSlice { f0: _8, f1: _10 };
        _5 = _2;
        _7 = f119_extend_from_slice(_5, _6);
        _1 = _2.cast::<T45_Vec>().read();
    }
    return _1;
}

/// `alloc::vec::impl-Vec-T-A::push<slab::cases::Held, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f139_push(mut _0: *mut u8, mut _1: T60_Held) -> () {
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
        _8 = size_of::<T60_Held>();
        _7 = f206_doubled(_4, _8);
        _10 = _0.wrapping_add(rt::pick(12, 24));
        _11 = _2.cast::<*mut u8>().read();
        _9 = f264_grow_to(_10, _11, _4, _7);
        _2.cast::<*mut u8>().write(_9);
        _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().write(_7);
    }
    _13 = _2.cast::<*mut u8>().read();
    _12 = f265_slot(_13, _4);
    _12.cast::<T60_Held>().write(_1);
    _14 = ();
    _15 = rt::Int::add(_4, 1usize);
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_15);
    return ();
}

/// `alloc::vec::impl-DerefSliceMut-for-Vec-T-A::deref_mut<slab::cases::Held, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f140_deref_mut(mut _0: *mut u8) -> T63_MutSlice {
    let mut _1: T63_MutSlice = rt::zeroed();
    let mut _2: T63_MutSlice = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T63_MutSlice = rt::zeroed();
    let mut _6: T63_MutSlice = rt::zeroed();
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
    _6 = f266_from_raw_parts_mut(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T63_MutSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T63_MutSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T63_MutSlice { f0: _10, f1: _12 };
    return _1;
}

/// `core::slice::ends::impl-MutSlice-a-T::last_mut<slab::cases::Held>`
pub unsafe fn f141_last_mut(mut _0: T63_MutSlice) -> T25_Option {
    let mut _1: T25_Option = rt::zeroed();
    let mut _2: usize = rt::zeroed();
    let mut _3: T62_RefSlice = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: T25_Option = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _8: T63_MutSlice = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    _12 = _0.f1;
    _10 = _0.f0;
    _3 = T62_RefSlice { f0: _10, f1: _12 };
    _2 = f267_len(_3);
    _4 = _2 == 0usize;
    if _4 {
        _5 = T25_Option::v0();
        return _5;
    }
    _9 = rt::Int::sub(_2, 1usize);
    _12 = _0.f1;
    _10 = _0.f0;
    _8 = T63_MutSlice { f0: _10, f1: _12 };
    _6 = f268_index_mut(_8, _9);
    _1 = T25_Option::v1(_6);
    return _1;
}

/// `alloc::vec::impl-DerefSlice-for-Vec-T-A::deref<slab::cases::Held, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f142_deref(mut _0: *mut u8) -> T62_RefSlice {
    let mut _1: T62_RefSlice = rt::zeroed();
    let mut _2: T62_RefSlice = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T62_RefSlice = rt::zeroed();
    let mut _6: T62_RefSlice = rt::zeroed();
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
    _6 = f269_from_raw_parts(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T62_RefSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T62_RefSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T62_RefSlice { f0: _10, f1: _12 };
    return _1;
}

/// `core::slice::impl-RefSlice-a-T::get<slab::cases::Held, usize, impl core::slice::index::impl-SliceIndex-a-T-for-usize<slab::cases::Held>>`
pub unsafe fn f143_get(mut _0: T62_RefSlice, mut _1: usize) -> T25_Option {
    let mut _2: T25_Option = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: T62_RefSlice = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    _3 = _1;
    _7 = _0.f1;
    _5 = _0.f0;
    _4 = T62_RefSlice { f0: _5, f1: _7 };
    _2 = f270_get(_3, _4);
    return _2;
}

/// `alloc::vec::impl-Vec-T-A-2::len<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f144_len(mut _0: *mut u8) -> usize {
    let mut _1: usize = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    _3 = _0;
    _2 = _3;
    _1 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    return _1;
}

/// `slab::cases::short`
pub unsafe fn f145_short(mut _0: usize) -> u32 {
    let mut _1: u32 = rt::zeroed();
    let mut _2: T33_Result = rt::zeroed();
    _2 = f70_try_from(_0);
    _1 = f204_unwrap_or(_2, 4294967295u32);
    return _1;
}

/// `alloc::vec::impl-Drop-for-Vec-T-A::drop<u8, alloc::alloc::Global, impl core::ops::impl-Drop-for-T<u8>, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<alloc::alloc::Global>>`
pub unsafe fn f146_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: T46_Header = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: () = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: T10_Global = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: () = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: T10_Global = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _19: () = rt::zeroed();
    _1 = _0;
    _3 = _1;
    _4 = f271_truncate(_3, 0usize);
    _2 = _1.cast::<T46_Header>().read();
    {
        let mut storage = core::mem::MaybeUninit::<T10_Global>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _6 = _1.wrapping_add(rt::pick(12, 24));
        _7 = _6.cast::<T10_Global>().read();
        _5.cast::<T10_Global>().write(_7);
        _8 = _5;
        _9 = _2.f0;
        _11 = _2.f1;
        _10 = f272_deallocate_in(_8, _9, _11);
        _12 = _1.wrapping_add(rt::pick(12, 24));
        _14 = _5.cast::<T10_Global>().read();
        _12.cast::<T10_Global>().write(_14);
        _13 = ();
    }
    _15 = _0.wrapping_add(rt::pick(12, 24));
    _19 = f262_drop(_15);
    return ();
}

/// `core::slice::ends::impl-RefSlice-a-T::first<slab::cases::Held>`
pub unsafe fn f147_first(mut _0: T62_RefSlice) -> T25_Option {
    let mut _1: T25_Option = rt::zeroed();
    let mut _2: bool = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: T25_Option = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    _3 = f267_len(_0);
    _2 = _3 == 0usize;
    if _2 {
        _4 = T25_Option::v0();
        return _4;
    }
    _6 = 0usize;
    _9 = _0.f1;
    _7 = _0.f0;
    _9 = rt::Int::sub(_9, _6);
    _9 = rt::Int::sub(_9, 1usize);
    _13 = _7.cast::<T60_Held>().wrapping_add(_6).cast::<u8>();
    _5 = _13;
    _1 = T25_Option::v1(_5);
    return _1;
}

/// `core::option::impl-Option-T::is_some<slab::store::SliceRef>`
pub unsafe fn f148_is_some(mut _0: *mut u8) -> bool {
    let mut _1: bool = rt::zeroed();
    let mut _5: u32 = rt::zeroed();
    _5 = <T20_Option as rt::Enum>::variant(_0);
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
pub unsafe fn f149_copy_from_slice(mut _0: T23_MutSlice, mut _1: T1_RefSlice, mut _2: T53_Location) -> () {
    let mut _3: usize = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: T1_RefSlice = rt::zeroed();
    let mut _7: T74_RefStr = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: T1_RefSlice = rt::zeroed();
    let mut _10: T75_generated_7f443bcd057b90f4 = rt::zeroed();
    let mut _11: bool = rt::zeroed();
    let mut _13: T23_MutSlice = rt::zeroed();
    let mut _14: T1_RefSlice = rt::zeroed();
    let mut _15: () = rt::zeroed();
    let mut _16: *mut u8 = rt::zeroed();
    let mut _18: usize = rt::zeroed();
    _3 = f93_len(_1);
    _18 = _0.f1;
    _16 = _0.f0;
    _6 = T1_RefSlice { f0: _16, f1: _18 };
    _5 = f93_len(_6);
    _4 = _5 != _3;
    if _4 {
        _8 = S1_string_0.get();
        _18 = 26usize;
        _9 = T1_RefSlice { f0: _8, f1: _18 };
        _7 = T74_RefStr { f0: _9 };
        _10 = f254_abort(_7, _2);
        rt::unreachable();
    }
    _11 = _3 > 0usize;
    if _11 {
        _18 = _1.f1;
        _16 = _1.f0;
        _14 = T1_RefSlice { f0: _16, f1: _18 };
        _18 = _0.f1;
        _16 = _0.f0;
        _13 = T23_MutSlice { f0: _16, f1: _18 };
        _15 = f273_copy_all(_13, _14);
    }
    return ();
}

/// `alloc::vec::impl-Vec-T-A-2::len<slab::cases::Held, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f150_len(mut _0: *mut u8) -> usize {
    let mut _1: usize = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    _3 = _0;
    _2 = _3;
    _1 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    return _1;
}

/// `alloc::vec::editing::impl-Vec-T-A::swap_remove<slab::cases::Held, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f151_swap_remove(mut _0: *mut u8, mut _1: usize, mut _2: T53_Location) -> T60_Held {
    let mut _3: T60_Held = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T60_Held = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: bool = rt::zeroed();
    let mut _8: T74_RefStr = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: T1_RefSlice = rt::zeroed();
    let mut _11: T75_generated_7f443bcd057b90f4 = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: bool = rt::zeroed();
    let mut _14: usize = rt::zeroed();
    let mut _15: T60_Held = rt::zeroed();
    let mut _16: *mut u8 = rt::zeroed();
    let mut _19: usize = rt::zeroed();
    _6 = _0;
    _4 = f150_len(_6);
    _7 = _4 <= _1;
    if _7 {
        _9 = S0_string_0.get();
        _19 = 19usize;
        _10 = T1_RefSlice { f0: _9, f1: _19 };
        _8 = T74_RefStr { f0: _10 };
        _11 = f254_abort(_8, _2);
        rt::unreachable();
    }
    _12 = _0;
    _5 = f274_remove_last(_12);
    _14 = rt::Int::sub(_4, 1usize);
    _13 = _1 == _14;
    if _13 {
        _15 = _5;
        return _15;
    }
    _16 = _0;
    _3 = f275_replace(_16, _1, _5);
    return _3;
}

/// `core::slice::iter::impl-RefSlice-a-T::iter<slab::cases::Held>`
pub unsafe fn f152_iter(mut _0: T62_RefSlice) -> T61_Iter {
    let mut _1: T61_Iter = rt::zeroed();
    let mut _2: T62_RefSlice = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    _5 = _0.f1;
    _3 = _0.f0;
    _2 = T62_RefSlice { f0: _3, f1: _5 };
    _1 = T61_Iter { f0: _2, f1: 0usize };
    return _1;
}

/// `core::slice::iter::impl-Iterator-for-Iter-a-T::next<slab::cases::Held>`
pub unsafe fn f153_next(mut _0: *mut u8) -> T25_Option {
    let mut _1: T25_Option = rt::zeroed();
    let mut _2: T62_RefSlice = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: T25_Option = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    let mut _16: *mut u8 = rt::zeroed();
    _2 = _0.cast::<T62_RefSlice>().read();
    _3 = _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _5 = _2.f1;
    _4 = _3 >= _5;
    if _4 {
        _6 = T25_Option::v0();
        return _6;
    }
    _7 = rt::Int::add(_3, 1usize);
    _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_7);
    _9 = _3;
    _12 = _2.f1;
    _10 = _2.f0;
    _12 = rt::Int::sub(_12, _9);
    _12 = rt::Int::sub(_12, 1usize);
    _16 = _10.cast::<T60_Held>().wrapping_add(_9).cast::<u8>();
    _8 = _16;
    _1 = T25_Option::v1(_8);
    return _1;
}

/// `core::cmp::impl-PartialEq-for-A-2::eq<u8, impl core::cmp::scalars::impl-PartialEq-for-u8>`
pub unsafe fn f154_eq(mut _0: *mut u8, mut _1: *mut u8) -> bool {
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
    _2 = f276_are_equal(_3, _4);
    return _2;
}

/// `core::slice::iter::Iter::impl-Drop::drop<slab::cases::Held>`
pub unsafe fn f155_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `alloc::vec::impl-Drop-for-Vec-T-A::drop<slab::cases::Held, alloc::alloc::Global, impl slab::cases::Held::impl-Drop, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<alloc::alloc::Global>>`
pub unsafe fn f156_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: T59_Header = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: () = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: T10_Global = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: () = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: T10_Global = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _19: () = rt::zeroed();
    _1 = _0;
    _3 = _1;
    _4 = f277_truncate(_3, 0usize);
    _2 = _1.cast::<T59_Header>().read();
    {
        let mut storage = core::mem::MaybeUninit::<T10_Global>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _6 = _1.wrapping_add(rt::pick(12, 24));
        _7 = _6.cast::<T10_Global>().read();
        _5.cast::<T10_Global>().write(_7);
        _8 = _5;
        _9 = _2.f0;
        _11 = _2.f1;
        _10 = f278_deallocate_in(_8, _9, _11);
        _12 = _1.wrapping_add(rt::pick(12, 24));
        _14 = _5.cast::<T10_Global>().read();
        _12.cast::<T10_Global>().write(_14);
        _13 = ();
    }
    _15 = _0.wrapping_add(rt::pick(12, 24));
    _19 = f262_drop(_15);
    return ();
}

/// `slab::cases::fold_all`
pub unsafe fn f157_fold_all(mut _0: u64, mut _1: T1_RefSlice) -> u64 {
    let mut _2: u64 = rt::zeroed();
    let mut _3: u64 = rt::zeroed();
    let mut _4: u64 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: T51_Iter = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: T25_Option = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: u64 = rt::zeroed();
    let mut _12: u64 = rt::zeroed();
    let mut _13: u64 = rt::zeroed();
    let mut _14: u8 = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _18: u32 = rt::zeroed();
    let mut _19: () = rt::zeroed();
    _5 = f93_len(_1);
    _4 = _5 as u64;
    _3 = f127_fold(_0, _4);
    _6 = f111_iter(_1);
    'b0: {
        'b1: {
            {
                let mut storage = core::mem::MaybeUninit::<T51_Iter>::uninit();
                _7 = (&raw mut storage).cast::<u8>();
                _7.cast::<T51_Iter>().write(_6);
                'b2: {
                    'l3: loop {
                        _9 = _7;
                        _8 = f112_next(_9);
                        _18 = rt::Enum::variant_of(&_8);
                        match _18 as u32 {
                            1 => {
                                _10 = rt::field::<_, *mut u8>(&_8, 1, 0);
                                _12 = _3;
                                _14 = _10.read();
                                _13 = _14 as u64;
                                _11 = f127_fold(_12, _13);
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
                _19 = f135_drop(_15);
            }
            break 'b0;
        }
    }
    _2 = _3;
    return _2;
}

/// `slab::arena::Arena::impl-Drop::drop`
pub unsafe fn f158_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    _1 = _0;
    _5 = f279_drop(_1);
    _1 = _0.wrapping_add(rt::pick(12, 24));
    _5 = f161_drop(_1);
    return ();
}

/// `alloc::vec::impl-Drop-for-Vec-T-A::drop<slab::cache::Track, alloc::alloc::Global, impl slab::cache::Track::impl-Drop, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<alloc::alloc::Global>>`
pub unsafe fn f159_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: T19_Header = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: () = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: T10_Global = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: () = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: T10_Global = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _19: () = rt::zeroed();
    _1 = _0;
    _3 = _1;
    _4 = f280_truncate(_3, 0usize);
    _2 = _1.cast::<T19_Header>().read();
    {
        let mut storage = core::mem::MaybeUninit::<T10_Global>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _6 = _1.wrapping_add(rt::pick(12, 24));
        _7 = _6.cast::<T10_Global>().read();
        _5.cast::<T10_Global>().write(_7);
        _8 = _5;
        _9 = _2.f0;
        _11 = _2.f1;
        _10 = f281_deallocate_in(_8, _9, _11);
        _12 = _1.wrapping_add(rt::pick(12, 24));
        _14 = _5.cast::<T10_Global>().read();
        _12.cast::<T10_Global>().write(_14);
        _13 = ();
    }
    _15 = _0.wrapping_add(rt::pick(12, 24));
    _19 = f262_drop(_15);
    return ();
}

/// `alloc::vec::impl-Drop-for-Vec-T-A::drop<slab::store::Slab, alloc::alloc::Global, impl slab::store::Slab::impl-Drop, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<alloc::alloc::Global>>`
pub unsafe fn f160_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: T9_Header = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: () = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: T10_Global = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: () = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: T10_Global = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _19: () = rt::zeroed();
    _1 = _0;
    _3 = _1;
    _4 = f282_truncate(_3, 0usize);
    _2 = _1.cast::<T9_Header>().read();
    {
        let mut storage = core::mem::MaybeUninit::<T10_Global>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _6 = _1.wrapping_add(rt::pick(12, 24));
        _7 = _6.cast::<T10_Global>().read();
        _5.cast::<T10_Global>().write(_7);
        _8 = _5;
        _9 = _2.f0;
        _11 = _2.f1;
        _10 = f283_deallocate_in(_8, _9, _11);
        _12 = _1.wrapping_add(rt::pick(12, 24));
        _14 = _5.cast::<T10_Global>().read();
        _12.cast::<T10_Global>().write(_14);
        _13 = ();
    }
    _15 = _0.wrapping_add(rt::pick(12, 24));
    _19 = f262_drop(_15);
    return ();
}

/// `alloc::vec::impl-Drop-for-Vec-T-A::drop<u32, alloc::alloc::Global, impl core::ops::impl-Drop-for-T<u32>, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<alloc::alloc::Global>>`
pub unsafe fn f161_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: T12_Header = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: () = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: T10_Global = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: () = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: T10_Global = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _19: () = rt::zeroed();
    _1 = _0;
    _3 = _1;
    _4 = f284_truncate(_3, 0usize);
    _2 = _1.cast::<T12_Header>().read();
    {
        let mut storage = core::mem::MaybeUninit::<T10_Global>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _6 = _1.wrapping_add(rt::pick(12, 24));
        _7 = _6.cast::<T10_Global>().read();
        _5.cast::<T10_Global>().write(_7);
        _8 = _5;
        _9 = _2.f0;
        _11 = _2.f1;
        _10 = f285_deallocate_in(_8, _9, _11);
        _12 = _1.wrapping_add(rt::pick(12, 24));
        _14 = _5.cast::<T10_Global>().read();
        _12.cast::<T10_Global>().write(_14);
        _13 = ();
    }
    _15 = _0.wrapping_add(rt::pick(12, 24));
    _19 = f262_drop(_15);
    return ();
}

/// `slab::policy::impl-Pool::advance`
pub unsafe fn f162_advance(mut _0: *mut u8, mut _1: u64) -> () {
    let mut _2: u64 = rt::zeroed();
    let mut _3: u64 = rt::zeroed();
    _3 = _0.wrapping_add(48).cast::<u64>().read();
    _2 = f87_max(_3, _1);
    _0.wrapping_add(48).cast::<u64>().write(_2);
    return ();
}

/// `alloc::vec::impl-DerefSliceMut-for-Vec-T-A::deref_mut<slab::arena::Group, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f163_deref_mut(mut _0: *mut u8) -> T64_MutSlice {
    let mut _1: T64_MutSlice = rt::zeroed();
    let mut _2: T64_MutSlice = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T64_MutSlice = rt::zeroed();
    let mut _6: T64_MutSlice = rt::zeroed();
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
    _6 = f286_from_raw_parts_mut(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T64_MutSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T64_MutSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T64_MutSlice { f0: _10, f1: _12 };
    return _1;
}

/// `core::slice::impl-MutSlice-a-T::get_mut<slab::arena::Group, usize, impl core::slice::index::impl-SliceIndex-a-mut-T-for-usize<slab::arena::Group>>`
pub unsafe fn f164_get_mut(mut _0: T64_MutSlice, mut _1: usize) -> T25_Option {
    let mut _2: T25_Option = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: T64_MutSlice = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    _3 = _1;
    _7 = _0.f1;
    _5 = _0.f0;
    _4 = T64_MutSlice { f0: _5, f1: _7 };
    _2 = f287_get(_3, _4);
    return _2;
}

/// `core::slice::ends::impl-RefSlice-a-T::is_empty<u8>`
pub unsafe fn f165_is_empty(mut _0: T1_RefSlice) -> bool {
    let mut _1: bool = rt::zeroed();
    let mut _2: usize = rt::zeroed();
    _2 = f93_len(_0);
    _1 = _2 == 0usize;
    return _1;
}

/// `core::slice::ends::impl-RefSlice-a-T::last<u32>`
pub unsafe fn f166_last(mut _0: T36_RefSlice) -> T25_Option {
    let mut _1: T25_Option = rt::zeroed();
    let mut _2: usize = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: T25_Option = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    _2 = f288_len(_0);
    _3 = _2 == 0usize;
    if _3 {
        _4 = T25_Option::v0();
        return _4;
    }
    _6 = rt::Int::sub(_2, 1usize);
    _9 = _0.f1;
    _7 = _0.f0;
    _9 = rt::Int::sub(_9, _6);
    _9 = rt::Int::sub(_9, 1usize);
    _13 = _7.cast::<u32>().wrapping_add(_6).cast::<u8>();
    _5 = _13;
    _1 = T25_Option::v1(_5);
    return _1;
}

/// `core::option::impl-Option-T-5::copied<u32>`
pub unsafe fn f167_copied(mut _0: T25_Option) -> T13_Option {
    let mut _1: T13_Option = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: u32 = rt::zeroed();
    let mut _7: u32 = rt::zeroed();
    _7 = rt::Enum::variant_of(&_0);
    match _7 as u32 {
        1 => {
            _2 = rt::field::<_, *mut u8>(&_0, 1, 0);
            _3 = _2.cast::<u32>().read();
            _1 = T13_Option::v1(_3);
        }
        0 => {
            _1 = T13_Option::v0();
        }
        _ => {
            rt::unreachable();
        }
    }
    return _1;
}

/// `core::option::impl-Option-T-2::unwrap_or<u32, impl core::ops::impl-Drop-for-T<u32>>`
pub unsafe fn f168_unwrap_or(mut _0: T13_Option, mut _1: u32) -> u32 {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: u32 = rt::zeroed();
    let mut _4: u32 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    let mut _6: bool = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _10: u32 = rt::zeroed();
    let mut _11: () = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T13_Option>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _6 = false;
        _2.cast::<T13_Option>().write(_0);
        _6 = true;
        _10 = <T13_Option as rt::Enum>::variant(_2);
        match _10 as u32 {
            1 => {
                _6 = false;
                _4 = _2.wrapping_add(4).cast::<u32>().read();
                _5 = f289_drop(_1);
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
            _11 = f290_drop(_7);
        }
        _6 = false;
        return _3;
    }
    rt::unreachable()
}

/// `alloc::vec::editing::impl-Vec-T-A::pop<slab::store::SliceRef, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f169_pop(mut _0: *mut u8) -> T20_Option {
    let mut _1: T20_Option = rt::zeroed();
    let mut _2: bool = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T20_Option = rt::zeroed();
    let mut _6: T21_SliceRef = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    _4 = _0;
    _3 = f69_len(_4);
    _2 = _3 == 0usize;
    if _2 {
        _5 = T20_Option::v0();
        return _5;
    }
    _7 = _0;
    _6 = f291_remove_last(_7);
    _1 = T20_Option::v1(_6);
    return _1;
}

/// `alloc::vec::impl-Vec-T-A::push<slab::store::SliceRef, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f170_push(mut _0: *mut u8, mut _1: T21_SliceRef) -> () {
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
        _8 = size_of::<T21_SliceRef>();
        _7 = f206_doubled(_4, _8);
        _10 = _0.wrapping_add(rt::pick(12, 24));
        _11 = _2.cast::<*mut u8>().read();
        _9 = f292_grow_to(_10, _11, _4, _7);
        _2.cast::<*mut u8>().write(_9);
        _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().write(_7);
    }
    _13 = _2.cast::<*mut u8>().read();
    _12 = f293_slot(_13, _4);
    _12.cast::<T21_SliceRef>().write(_1);
    _14 = ();
    _15 = rt::Int::add(_4, 1usize);
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_15);
    return ();
}

/// `core::mem::size_of<slab::store::SliceRef>`
pub unsafe fn f171_size_of() -> usize {
    let mut _0: usize = rt::zeroed();
    _0 = size_of::<T21_SliceRef>();
    return _0;
}

/// `core::slice::from_raw_parts<slab::cache::Track>`
pub unsafe fn f172_from_raw_parts(mut _0: *mut u8, mut _1: usize) -> T27_RefSlice {
    let mut _2: T27_RefSlice = rt::zeroed();
    let mut _3: T27_RefSlice = rt::zeroed();
    let mut _4: T27_RefSlice = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    _5 = _0;
    _4 = T27_RefSlice { f0: _5, f1: _1 };
    _8 = _4.f1;
    _6 = _4.f0;
    _3 = T27_RefSlice { f0: _6, f1: _8 };
    _8 = _3.f1;
    _6 = _3.f0;
    _2 = T27_RefSlice { f0: _6, f1: _8 };
    return _2;
}

/// `core::slice::index::impl-SliceIndex-a-T-for-usize::get<slab::cache::Track>`
pub unsafe fn f173_get(mut _0: usize, mut _1: T27_RefSlice) -> T25_Option {
    let mut _2: T25_Option = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T25_Option = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    _4 = _1.f1;
    _3 = _0 >= _4;
    if _3 {
        _5 = T25_Option::v0();
        return _5;
    }
    _7 = _0;
    _10 = _1.f1;
    _8 = _1.f0;
    _10 = rt::Int::sub(_10, _7);
    _10 = rt::Int::sub(_10, 1usize);
    _14 = _8.cast::<T37_Track>().wrapping_add(_7).cast::<u8>();
    _6 = _14;
    _2 = T25_Option::v1(_6);
    return _2;
}

/// `core::num::unsigned::arithmetic::impl-u64::checked_add`
pub unsafe fn f174_checked_add(mut _0: u64, mut _1: u64) -> T38_Option {
    let mut _2: T38_Option = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: u64 = rt::zeroed();
    let mut _5: u64 = rt::zeroed();
    _4 = !_0;
    _3 = _1 > _4;
    if _3 {
        _2 = T38_Option::v0();
    } else {
        _5 = rt::Int::add(_0, _1);
        _2 = T38_Option::v1(_5);
    }
    return _2;
}

/// `alloc::vec::impl-Vec-T::new<slab::store::SliceRef>`
pub unsafe fn f175_new() -> T67_Vec {
    let mut _0: T67_Vec = rt::zeroed();
    let mut _1: usize = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T68_Header = rt::zeroed();
    let mut _6: T10_Global = rt::zeroed();
    _1 = f294_dangling_address();
    _4 = core::ptr::without_provenance_mut::<u8>(0usize);
    _3 = _4.with_addr(_1);
    _2 = _3;
    _5 = T68_Header { f0: _2, f1: 0usize, f2: 0usize };
    _6 = T10_Global {  };
    _0 = T67_Vec { f0: _5, f1: _6 };
    return _0;
}

/// `alloc::vec::editing::impl-Vec-T-A::pop<u32, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f176_pop(mut _0: *mut u8) -> T13_Option {
    let mut _1: T13_Option = rt::zeroed();
    let mut _2: bool = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T13_Option = rt::zeroed();
    let mut _6: u32 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    _4 = _0;
    _3 = f295_len(_4);
    _2 = _3 == 0usize;
    if _2 {
        _5 = T13_Option::v0();
        return _5;
    }
    _7 = _0;
    _6 = f296_remove_last(_7);
    _1 = T13_Option::v1(_6);
    return _1;
}

/// `alloc::vec::impl-Vec-T-A::is_empty<slab::store::SliceRef, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f177_is_empty(mut _0: *mut u8) -> bool {
    let mut _1: bool = rt::zeroed();
    let mut _2: usize = rt::zeroed();
    _2 = f69_len(_0);
    _1 = _2 == 0usize;
    return _1;
}

/// `slab::arena::impl-Meta::weight`
pub unsafe fn f178_weight(mut _0: *mut u8) -> T69_Weight {
    let mut _1: T69_Weight = rt::zeroed();
    let mut _2: bool = rt::zeroed();
    let mut _3: T69_Weight = rt::zeroed();
    let mut _4: u64 = rt::zeroed();
    let mut _5: u64 = rt::zeroed();
    let mut _6: u64 = rt::zeroed();
    let mut _7: u64 = rt::zeroed();
    _2 = f224_is_kept(_0);
    if _2 {
        _4 = _0.cast::<u64>().read();
        _5 = _0.cast::<u64>().read();
        _3 = T69_Weight { f0: _4, f1: _5, f2: 0u64, f3: 0u64 };
        return _3;
    }
    _6 = _0.cast::<u64>().read();
    _7 = _0.wrapping_add(8).cast::<u64>().read();
    _1 = T69_Weight { f0: _6, f1: 0u64, f2: _7, f3: 1u64 };
    return _1;
}

/// `slab::policy::impl-Pool::change`
pub unsafe fn f179_change(mut _0: *mut u8, mut _1: T69_Weight, mut _2: T69_Weight) -> bool {
    let mut _3: bool = rt::zeroed();
    let mut _4: u64 = rt::zeroed();
    let mut _5: T38_Option = rt::zeroed();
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
            _5 = f174_checked_add(_6, _9);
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
pub unsafe fn f180_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    _1 = _0.wrapping_add(48);
    _5 = f297_drop(_1);
    return ();
}

/// `alloc::vec::impl-Vec-T-A-2::len<slab::arena::Group, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f181_len(mut _0: *mut u8) -> usize {
    let mut _1: usize = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    _3 = _0;
    _2 = _3;
    _1 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    return _1;
}

/// `alloc::vec::impl-Vec-T-A::push<slab::arena::Group, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f182_push(mut _0: *mut u8, mut _1: T65_Group) -> () {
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
        _8 = size_of::<T65_Group>();
        _7 = f206_doubled(_4, _8);
        _10 = _0.wrapping_add(rt::pick(12, 24));
        _11 = _2.cast::<*mut u8>().read();
        _9 = f298_grow_to(_10, _11, _4, _7);
        _2.cast::<*mut u8>().write(_9);
        _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().write(_7);
    }
    _13 = _2.cast::<*mut u8>().read();
    _12 = f299_slot(_13, _4);
    _12.cast::<T65_Group>().write(_1);
    _14 = ();
    _15 = rt::Int::add(_4, 1usize);
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_15);
    return ();
}

/// `core::slice::from_raw_parts_mut<slab::cache::Track>`
pub unsafe fn f183_from_raw_parts_mut(mut _0: *mut u8, mut _1: usize) -> T28_MutSlice {
    let mut _2: T28_MutSlice = rt::zeroed();
    let mut _3: T28_MutSlice = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T28_MutSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    _4 = size_of::<[T37_Track; 0]>();
    _6 = _0;
    _5 = T28_MutSlice { f0: _6, f1: _1 };
    _9 = _5.f1;
    _7 = _5.f0;
    _3 = T28_MutSlice { f0: _7, f1: _9 };
    _9 = _3.f1;
    _7 = _3.f0;
    _2 = T28_MutSlice { f0: _7, f1: _9 };
    return _2;
}

/// `core::slice::index::impl-SliceIndex-a-mut-T-for-usize::get<slab::cache::Track>`
pub unsafe fn f184_get(mut _0: usize, mut _1: T28_MutSlice) -> T25_Option {
    let mut _2: T25_Option = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T27_RefSlice = rt::zeroed();
    let mut _6: T25_Option = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: T28_MutSlice = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    _11 = _1.f1;
    _9 = _1.f0;
    _5 = T27_RefSlice { f0: _9, f1: _11 };
    _4 = f300_len(_5);
    _3 = _0 >= _4;
    if _3 {
        _6 = T25_Option::v0();
        return _6;
    }
    _11 = _1.f1;
    _9 = _1.f0;
    _8 = T28_MutSlice { f0: _9, f1: _11 };
    _7 = f301_index_mut(_8, _0);
    _2 = T25_Option::v1(_7);
    return _2;
}

/// `core::mem::replace<core::option::Option<slab::arena::GroupId>>`
pub unsafe fn f185_replace(mut _0: *mut u8, mut _1: T2_Option) -> T2_Option {
    let mut _2: T2_Option = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: T2_Option = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: () = rt::zeroed();
    _3 = _0;
    _5 = _3;
    _4 = _5.cast::<T2_Option>().read();
    _3.cast::<T2_Option>().write(_1);
    _6 = ();
    _2 = _4;
    return _2;
}

/// `std::collections::vec_deque::capacity::make_room<slab::arena::GroupId>`
pub unsafe fn f186_make_room(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> () {
    let mut _4: bool = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: T32_Slots = rt::zeroed();
    let mut _9: T32_Slots = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: T32_Slots = rt::zeroed();
    let mut _13: usize = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    let mut _18: () = rt::zeroed();
    _7 = _0;
    _6 = f187_capacity(_7);
    _5 = rt::Int::sub(_6, _2);
    _4 = _3 > _5;
    if _4 {
        _12 = f197_new();
        _11 = _0;
        _9 = f302_replace(_11, _12);
        _13 = _1.cast::<usize>().read();
        _8 = f303_grown(_9, _13, _2, _3);
        _14 = _0;
        _18 = f203_drop(_14);
        _14.cast::<T32_Slots>().write(_8);
        _1.cast::<usize>().write(0usize);
    }
    return ();
}

/// `alloc::vec::block::impl-Slots-T-2::capacity<slab::arena::GroupId>`
pub unsafe fn f187_capacity(mut _0: *mut u8) -> usize {
    let mut _1: usize = rt::zeroed();
    _1 = _0.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
    return _1;
}

/// `std::collections::vec_deque::ring::position`
pub unsafe fn f188_position(mut _0: usize, mut _1: usize, mut _2: usize) -> usize {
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
pub unsafe fn f189_put(mut _0: *mut u8, mut _1: usize, mut _2: T0_GroupId) -> () {
    let mut _3: T78_MutSlice = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: () = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    _4 = _0;
    _3 = f304_as_mut_slice(_4);
    _5 = _1;
    _10 = _3.f1;
    _8 = _3.f0;
    _10 = rt::Int::sub(_10, _5);
    _10 = rt::Int::sub(_10, 1usize);
    _14 = _8.cast::<T77_Slot>().wrapping_add(_5).cast::<u8>();
    _6 = _14;
    _7 = f305_put(_6, _2);
    return ();
}

/// `alloc::vec::impl-DerefSlice-for-Vec-T-A::deref<slab::arena::Group, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f190_deref(mut _0: *mut u8) -> T70_RefSlice {
    let mut _1: T70_RefSlice = rt::zeroed();
    let mut _2: T70_RefSlice = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T70_RefSlice = rt::zeroed();
    let mut _6: T70_RefSlice = rt::zeroed();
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
    _6 = f306_from_raw_parts(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T70_RefSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T70_RefSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T70_RefSlice { f0: _10, f1: _12 };
    return _1;
}

/// `core::slice::impl-RefSlice-a-T::get<slab::arena::Group, usize, impl core::slice::index::impl-SliceIndex-a-T-for-usize<slab::arena::Group>>`
pub unsafe fn f191_get(mut _0: T70_RefSlice, mut _1: usize) -> T25_Option {
    let mut _2: T25_Option = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: T70_RefSlice = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    _3 = _1;
    _7 = _0.f1;
    _5 = _0.f0;
    _4 = T70_RefSlice { f0: _5, f1: _7 };
    _2 = f307_get(_3, _4);
    return _2;
}

/// `slab::cache::impl-Cache::is_stale`
pub unsafe fn f192_is_stale(mut _0: *mut u8, mut _1: u32) -> bool {
    let mut _2: bool = rt::zeroed();
    let mut _3: u64 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: T38_Option = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: T25_Option = rt::zeroed();
    let mut _10: T27_RefSlice = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    let mut _13: T25_Option = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    let mut _15: T29_Option = rt::zeroed();
    let mut _16: *mut u8 = rt::zeroed();
    let mut _17: T0_GroupId = rt::zeroed();
    let mut _18: T26_Meta = rt::zeroed();
    let mut _19: u64 = rt::zeroed();
    let mut _23: u32 = rt::zeroed();
    'b0: {
        'b1: {
            _8 = _0.wrapping_add(rt::pick(48, 80));
            _7 = f44_pool(_8);
            _6 = f221_average(_7);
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
            _10 = f41_deref(_11);
            _12 = _1 as usize;
            _9 = f42_get(_10, _12);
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
            _14 = _4.wrapping_add(32);
            _13 = f308_front(_14);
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
    _15 = f51_meta(_16, _17);
    _23 = rt::Enum::variant_of(&_15);
    match _23 as u32 {
        1 => {
            _18 = rt::field::<_, T26_Meta>(&_15, 1, 0);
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
pub unsafe fn f193_replace(mut _0: *mut u8, mut _1: u64) -> u64 {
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
pub unsafe fn f194_owed(mut _0: *mut u8, mut _1: u64, mut _2: u64, mut _3: bool) -> u64 {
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
    let mut _14: T79_Result = rt::zeroed();
    let mut _15: u128 = rt::zeroed();
    let mut _16: u128 = rt::zeroed();
    let mut _17: u64 = rt::zeroed();
    let mut _18: u64 = rt::zeroed();
    let mut _19: u64 = rt::zeroed();
    let mut _20: u64 = rt::zeroed();
    _9 = _0.wrapping_add(24).cast::<u64>().read();
    _10 = f309_target(_0);
    _8 = _9 <= _10;
    if _8 {
        return 0u64;
    }
    _11 = _2 as u128;
    _13 = _0.wrapping_add(24).cast::<u64>().read();
    _12 = _13 as u128;
    _5 = rt::Int::mul(_11, _12);
    _18 = f309_target(_0);
    _17 = f87_max(_18, 1u64);
    _16 = _17 as u128;
    _15 = rt::Int::div(_5, _16);
    _14 = f310_try_from(_15);
    _6 = f311_unwrap_or(_14, 18446744073709551615u64);
    if _3 {
        _7 = f65_saturating_mul(_6, 2u64);
    } else {
        _7 = _6;
    }
    _19 = f124_saturating_add(_1, _7);
    _20 = f219_reclaimable(_0);
    _4 = f85_min(_19, _20);
    return _4;
}

/// `core::slice::from_raw_parts<slab::store::SliceRef>`
pub unsafe fn f195_from_raw_parts(mut _0: *mut u8, mut _1: usize) -> T30_RefSlice {
    let mut _2: T30_RefSlice = rt::zeroed();
    let mut _3: T30_RefSlice = rt::zeroed();
    let mut _4: T30_RefSlice = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _8: usize = rt::zeroed();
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

/// `core::slice::index::impl-SliceIndex-a-T-for-usize::get<slab::store::SliceRef>`
pub unsafe fn f196_get(mut _0: usize, mut _1: T30_RefSlice) -> T25_Option {
    let mut _2: T25_Option = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T25_Option = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    _4 = _1.f1;
    _3 = _0 >= _4;
    if _3 {
        _5 = T25_Option::v0();
        return _5;
    }
    _7 = _0;
    _10 = _1.f1;
    _8 = _1.f0;
    _10 = rt::Int::sub(_10, _7);
    _10 = rt::Int::sub(_10, 1usize);
    _14 = _8.cast::<T21_SliceRef>().wrapping_add(_7).cast::<u8>();
    _6 = _14;
    _2 = T25_Option::v1(_6);
    return _2;
}

/// `alloc::vec::block::impl-Slots-T-2::new<slab::arena::GroupId>`
pub unsafe fn f197_new() -> T32_Slots {
    let mut _0: T32_Slots = rt::zeroed();
    let mut _1: usize = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    _1 = f312_dangling_address();
    _4 = core::ptr::without_provenance_mut::<u8>(0usize);
    _3 = _4.with_addr(_1);
    _2 = _3;
    _0 = T32_Slots { f0: _2, f1: 0usize };
    return _0;
}

/// `std::collections::vec_deque::ring::next`
pub unsafe fn f198_next(mut _0: usize, mut _1: usize) -> usize {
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
pub unsafe fn f199_take(mut _0: *mut u8, mut _1: usize) -> T0_GroupId {
    let mut _2: T0_GroupId = rt::zeroed();
    let mut _3: T78_MutSlice = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    _4 = _0;
    _3 = f304_as_mut_slice(_4);
    _5 = _1;
    _9 = _3.f1;
    _7 = _3.f0;
    _9 = rt::Int::sub(_9, _5);
    _9 = rt::Int::sub(_9, 1usize);
    _13 = _7.cast::<T77_Slot>().wrapping_add(_5).cast::<u8>();
    _6 = _13;
    _2 = f313_take(_6);
    return _2;
}

/// `slab::arena::impl-Arena::take`
pub unsafe fn f200_take(mut _0: *mut u8, mut _1: u32) -> T72_Option {
    let mut _2: T72_Option = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: T69_Weight = rt::zeroed();
    let mut _5: T67_Vec = rt::zeroed();
    let mut _6: T25_Option = rt::zeroed();
    let mut _7: T64_MutSlice = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: T72_Option = rt::zeroed();
    let mut _12: bool = rt::zeroed();
    let mut _13: bool = rt::zeroed();
    let mut _14: bool = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _16: T72_Option = rt::zeroed();
    let mut _17: bool = rt::zeroed();
    let mut _18: bool = rt::zeroed();
    let mut _20: *mut u8 = rt::zeroed();
    let mut _21: T69_Weight = rt::zeroed();
    let mut _22: *mut u8 = rt::zeroed();
    let mut _23: T69_Weight = rt::zeroed();
    let mut _24: T72_Option = rt::zeroed();
    let mut _25: T11_Vec = rt::zeroed();
    let mut _26: *mut u8 = rt::zeroed();
    let mut _27: T67_Vec = rt::zeroed();
    let mut _28: *mut u8 = rt::zeroed();
    let mut _29: () = rt::zeroed();
    let mut _30: T71_Taken = rt::zeroed();
    let mut _31: u64 = rt::zeroed();
    let mut _32: *mut u8 = rt::zeroed();
    let mut _35: u32 = rt::zeroed();
    let mut _36: () = rt::zeroed();
    _8 = _0;
    _7 = f163_deref_mut(_8);
    _9 = _1 as usize;
    _6 = f164_get_mut(_7, _9);
    _35 = rt::Enum::variant_of(&_6);
    match _35 as u32 {
        1 => {
            _10 = rt::field::<_, *mut u8>(&_6, 1, 0);
            _3 = _10;
        }
        0 => {
            _11 = T72_Option::v0();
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
                _13 = f224_is_kept(_15);
                if _13 {
                } else {
                    break 'b1;
                }
            }
            _16 = T72_Option::v0();
            return _16;
        }
    }
    _4 = T69_Weight { f0: 0u64, f1: 0u64, f2: 0u64, f3: 0u64 };
    _22 = _3.wrapping_add(16);
    _21 = f178_weight(_22);
    _23 = _4;
    _20 = _0.wrapping_add(rt::pick(32, 48));
    _18 = f179_change(_20, _21, _23);
    _17 = !_18;
    if _17 {
        _24 = T72_Option::v0();
        return _24;
    }
    _3.wrapping_add(8).cast::<bool>().write(false);
    _25 = f102_new();
    _32 = _3.wrapping_add(rt::pick(60, 72));
    _36 = f161_drop(_32);
    _32.cast::<T11_Vec>().write(_25);
    _26 = _3.wrapping_add(48);
    _27 = f175_new();
    _5 = f314_replace(_26, _27);
    _28 = _0.wrapping_add(rt::pick(12, 24));
    _29 = f71_push(_28, _1);
    _31 = _3.wrapping_add(16).cast::<u64>().read();
    _30 = T71_Taken { f0: _31, f1: _5 };
    _2 = T72_Option::v1(_30);
    return _2;
}

/// `alloc::vec::impl-Drop-for-Vec-T-A::drop<slab::store::SliceRef, alloc::alloc::Global, impl slab::store::SliceRef::impl-Drop, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<alloc::alloc::Global>>`
pub unsafe fn f201_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: T68_Header = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: () = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: T10_Global = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: () = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: T10_Global = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _19: () = rt::zeroed();
    _1 = _0;
    _3 = _1;
    _4 = f315_truncate(_3, 0usize);
    _2 = _1.cast::<T68_Header>().read();
    {
        let mut storage = core::mem::MaybeUninit::<T10_Global>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _6 = _1.wrapping_add(rt::pick(12, 24));
        _7 = _6.cast::<T10_Global>().read();
        _5.cast::<T10_Global>().write(_7);
        _8 = _5;
        _9 = _2.f0;
        _11 = _2.f1;
        _10 = f316_deallocate_in(_8, _9, _11);
        _12 = _1.wrapping_add(rt::pick(12, 24));
        _14 = _5.cast::<T10_Global>().read();
        _12.cast::<T10_Global>().write(_14);
        _13 = ();
    }
    _15 = _0.wrapping_add(rt::pick(12, 24));
    _19 = f262_drop(_15);
    return ();
}

/// `std::collections::vec_deque::impl-VecDeque-T-2::clear<slab::arena::GroupId, impl core::ops::impl-Drop-for-T<slab::arena::GroupId>>`
pub unsafe fn f202_clear(mut _0: *mut u8) -> () {
    let mut _1: T78_MutSlice = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _4: T78_MutSlice = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: () = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    _2 = _0;
    _1 = f304_as_mut_slice(_2);
    _5 = _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _6 = _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
    _10 = _1.f1;
    _8 = _1.f0;
    _4 = T78_MutSlice { f0: _8, f1: _10 };
    _7 = f317_drop_range(_4, _5, 0usize, _6);
    _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(0usize);
    _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().write(0usize);
    return ();
}

/// `alloc::vec::block::impl-Drop-for-Slots-T::drop<slab::arena::GroupId>`
pub unsafe fn f203_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: () = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    _1 = _0;
    _4 = _1.cast::<*mut u8>().read();
    _2 = _4;
    _5 = _1.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
    _3 = f318_deallocate_if_any(_2, _5);
    return ();
}

/// `core::result::impl-Result-T-E::unwrap_or<u32, core::num::TryFromIntError, impl core::ops::impl-Drop-for-T<u32>, impl core::ops::impl-Drop-for-T<core::num::TryFromIntError>>`
pub unsafe fn f204_unwrap_or(mut _0: T33_Result, mut _1: u32) -> u32 {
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
        let mut storage = core::mem::MaybeUninit::<T33_Result>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<u32>::uninit();
            _3 = (&raw mut storage).cast::<u8>();
            _6 = false;
            _7 = false;
            _2.cast::<T33_Result>().write(_0);
            _7 = true;
            _3.cast::<u32>().write(_1);
            _6 = true;
            _11 = <T33_Result as rt::Enum>::variant(_2);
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
                _12 = f319_drop(_8);
            }
            _6 = false;
            if _7 {
                _8 = _2;
                _12 = f320_drop(_8);
            }
            _7 = false;
            return _4;
        }
    }
    rt::unreachable()
}

/// `core::num::overflow::impl-Overflow-for-usize::overflow`
pub unsafe fn f205_overflow(mut _0: usize) -> T34_TryFromIntError {
    let mut _1: T34_TryFromIntError = rt::zeroed();
    let mut _2: T35_IntErrorKind = rt::zeroed();
    _2 = T35_IntErrorKind::v2();
    _1 = T34_TryFromIntError { f0: _2 };
    return _1;
}

/// `alloc::vec::buffer::doubled`
pub unsafe fn f206_doubled(mut _0: usize, mut _1: usize) -> usize {
    let mut _2: usize = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    _3 = rt::Int::mul(2usize, _0);
    _4 = f321_least_capacity(_1);
    _2 = f322_max(_3, _4);
    return _2;
}

/// `alloc::vec::buffer::grow_to<u32, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f207_grow_to(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> *mut u8 {
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: T10_Global = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: T10_Global = rt::zeroed();
    _5 = size_of::<u32>();
    _6 = align_of::<u32>();
    {
        let mut storage = core::mem::MaybeUninit::<T10_Global>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        _9 = _0;
        _10 = _9.cast::<T10_Global>().read();
        _7.cast::<T10_Global>().write(_10);
        _11 = _7;
        _12 = _1;
        _8 = f323_resize_or_abort(_11, _12, _2, _3, _5, _6);
        _14 = _7.cast::<T10_Global>().read();
        _0.cast::<T10_Global>().write(_14);
        _13 = ();
        _4 = _8;
    }
    return _4;
}

/// `alloc::vec::slot<u32>`
pub unsafe fn f208_slot(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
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

/// `core::slice::from_raw_parts<u32>`
pub unsafe fn f209_from_raw_parts(mut _0: *mut u8, mut _1: usize) -> T36_RefSlice {
    let mut _2: T36_RefSlice = rt::zeroed();
    let mut _3: T36_RefSlice = rt::zeroed();
    let mut _4: T36_RefSlice = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    _5 = _0;
    _4 = T36_RefSlice { f0: _5, f1: _1 };
    _8 = _4.f1;
    _6 = _4.f0;
    _3 = T36_RefSlice { f0: _6, f1: _8 };
    _8 = _3.f1;
    _6 = _3.f0;
    _2 = T36_RefSlice { f0: _6, f1: _8 };
    return _2;
}

/// `core::slice::index::impl-SliceIndex-a-T-for-usize::get<u32>`
pub unsafe fn f210_get(mut _0: usize, mut _1: T36_RefSlice) -> T25_Option {
    let mut _2: T25_Option = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T25_Option = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    _4 = _1.f1;
    _3 = _0 >= _4;
    if _3 {
        _5 = T25_Option::v0();
        return _5;
    }
    _7 = _0;
    _10 = _1.f1;
    _8 = _1.f0;
    _10 = rt::Int::sub(_10, _7);
    _10 = rt::Int::sub(_10, 1usize);
    _14 = _8.cast::<u32>().wrapping_add(_7).cast::<u8>();
    _6 = _14;
    _2 = T25_Option::v1(_6);
    return _2;
}

/// `core::ops::impl-Drop-for-T::drop<core::num::TryFromIntError>`
pub unsafe fn f211_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `alloc::vec::impl-Vec-T::new<slab::arena::Group>`
pub unsafe fn f212_new() -> T15_Vec {
    let mut _0: T15_Vec = rt::zeroed();
    let mut _1: usize = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T16_Header = rt::zeroed();
    let mut _6: T10_Global = rt::zeroed();
    _1 = f324_dangling_address();
    _4 = core::ptr::without_provenance_mut::<u8>(0usize);
    _3 = _4.with_addr(_1);
    _2 = _3;
    _5 = T16_Header { f0: _2, f1: 0usize, f2: 0usize };
    _6 = T10_Global {  };
    _0 = T15_Vec { f0: _5, f1: _6 };
    return _0;
}

/// `slab::policy::impl-Pool::new`
pub unsafe fn f213_new(mut _0: u64) -> T17_Pool {
    let mut _1: T17_Pool = rt::zeroed();
    _1 = T17_Pool { f0: _0, f1: 0u64, f2: 0u64, f3: 0u128, f4: 0u64, f5: 0u64 };
    return _1;
}

/// `alloc::vec::buffer::dangling_address<slab::cache::Track>`
pub unsafe fn f214_dangling_address() -> usize {
    let mut _0: usize = rt::zeroed();
    let mut _1: usize = rt::zeroed();
    let mut _2: bool = rt::zeroed();
    _1 = align_of::<T37_Track>();
    _2 = _1 < 16usize;
    if _2 {
        _0 = 16usize;
    } else {
        _0 = _1;
    }
    return _0;
}

/// `alloc::vec::buffer::grow_to<slab::cache::Track, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f215_grow_to(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> *mut u8 {
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: T10_Global = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: T10_Global = rt::zeroed();
    _5 = size_of::<T37_Track>();
    _6 = align_of::<T37_Track>();
    {
        let mut storage = core::mem::MaybeUninit::<T10_Global>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        _9 = _0;
        _10 = _9.cast::<T10_Global>().read();
        _7.cast::<T10_Global>().write(_10);
        _11 = _7;
        _12 = _1;
        _8 = f323_resize_or_abort(_11, _12, _2, _3, _5, _6);
        _14 = _7.cast::<T10_Global>().read();
        _0.cast::<T10_Global>().write(_14);
        _13 = ();
        _4 = _8;
    }
    return _4;
}

/// `alloc::vec::slot<slab::cache::Track>`
pub unsafe fn f216_slot(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T37_Track>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _2 = _3.with_addr(_4);
    return _2;
}

/// `slab::policy::impl-Pool::resize`
pub unsafe fn f217_resize(mut _0: *mut u8, mut _1: u64) -> () {
    _0.wrapping_add(16).cast::<u64>().write(_1);
    return ();
}

/// `slab::policy::impl-Pool::excess`
pub unsafe fn f218_excess(mut _0: *mut u8) -> u64 {
    let mut _1: u64 = rt::zeroed();
    let mut _2: u64 = rt::zeroed();
    let mut _3: u64 = rt::zeroed();
    _2 = _0.wrapping_add(24).cast::<u64>().read();
    _3 = f309_target(_0);
    _1 = f226_saturating_sub(_2, _3);
    return _1;
}

/// `slab::policy::impl-Pool::reclaimable`
pub unsafe fn f219_reclaimable(mut _0: *mut u8) -> u64 {
    let mut _1: u64 = rt::zeroed();
    let mut _2: u64 = rt::zeroed();
    let mut _3: u64 = rt::zeroed();
    _2 = _0.wrapping_add(24).cast::<u64>().read();
    _3 = _0.wrapping_add(32).cast::<u64>().read();
    _1 = f226_saturating_sub(_2, _3);
    return _1;
}

/// `core::num::unsigned::dividing::impl-u64::div_euclid`
pub unsafe fn f220_div_euclid(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64 = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: T74_RefStr = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: T1_RefSlice = rt::zeroed();
    let mut _7: T75_generated_7f443bcd057b90f4 = rt::zeroed();
    let mut _8: T53_Location = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    _3 = _1 == 0u64;
    if _3 {
        _5 = S2_string_0.get();
        _11 = 25usize;
        _6 = T1_RefSlice { f0: _5, f1: _11 };
        _4 = T74_RefStr { f0: _6 };
        _8 = T53_Location::v0();
        _7 = f254_abort(_4, _8);
        rt::unreachable();
    }
    _2 = f325_over(_0, _1);
    return _2;
}

/// `slab::policy::impl-Pool::average`
pub unsafe fn f221_average(mut _0: *mut u8) -> T38_Option {
    let mut _1: T38_Option = rt::zeroed();
    let mut _2: bool = rt::zeroed();
    let mut _3: u64 = rt::zeroed();
    let mut _4: T38_Option = rt::zeroed();
    let mut _5: u64 = rt::zeroed();
    let mut _6: T79_Result = rt::zeroed();
    let mut _7: u128 = rt::zeroed();
    let mut _8: u128 = rt::zeroed();
    let mut _9: u128 = rt::zeroed();
    let mut _10: u64 = rt::zeroed();
    _3 = _0.wrapping_add(40).cast::<u64>().read();
    _2 = _3 == 0u64;
    if _2 {
        _4 = T38_Option::v0();
        return _4;
    }
    _8 = _0.cast::<u128>().read();
    _10 = _0.wrapping_add(40).cast::<u64>().read();
    _9 = _10 as u128;
    _7 = rt::Int::div(_8, _9);
    _6 = f310_try_from(_7);
    _5 = f311_unwrap_or(_6, 18446744073709551615u64);
    _1 = T38_Option::v1(_5);
    return _1;
}

/// `core::option::impl-Option-T-2::unwrap_or<u64, impl core::ops::impl-Drop-for-T<u64>>`
pub unsafe fn f222_unwrap_or(mut _0: T38_Option, mut _1: u64) -> u64 {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: u64 = rt::zeroed();
    let mut _4: u64 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    let mut _6: bool = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _10: u32 = rt::zeroed();
    let mut _11: () = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T38_Option>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _6 = false;
        _2.cast::<T38_Option>().write(_0);
        _6 = true;
        _10 = <T38_Option as rt::Enum>::variant(_2);
        match _10 as u32 {
            1 => {
                _6 = false;
                _4 = _2.wrapping_add(8).cast::<u64>().read();
                _5 = f326_drop(_1);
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
            _11 = f327_drop(_7);
        }
        _6 = false;
        return _3;
    }
    rt::unreachable()
}

/// `std::collections::vec_deque::impl-VecDeque-T::len<slab::arena::GroupId>`
pub unsafe fn f223_len(mut _0: *mut u8) -> usize {
    let mut _1: usize = rt::zeroed();
    _1 = _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
    return _1;
}

/// `slab::arena::impl-Meta::is_kept`
pub unsafe fn f224_is_kept(mut _0: *mut u8) -> bool {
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
pub unsafe fn f225_push_front(mut _0: *mut u8, mut _1: T0_GroupId) -> () {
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
    _6 = f186_make_room(_3, _4, _5, 1usize);
    _8 = _0;
    _7 = f187_capacity(_8);
    _9 = _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _2 = f328_previous(_7, _9);
    _10 = _0;
    _11 = f189_put(_10, _2, _1);
    _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_2);
    _12 = _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
    _13 = rt::Int::add(_12, 1usize);
    _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().write(_13);
    return ();
}

/// `core::num::unsigned::arithmetic::impl-u64::saturating_sub`
pub unsafe fn f226_saturating_sub(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64 = rt::zeroed();
    _2 = _0.saturating_sub(_1);
    return _2;
}

/// `slab::store::impl-StreamSlab::open`
pub unsafe fn f227_open(mut _0: *mut u8, mut _1: T40_Lane, mut _2: usize) -> T13_Option {
    let mut _3: T13_Option = rt::zeroed();
    let mut _4: u32 = rt::zeroed();
    let mut _5: bool = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: u32 = rt::zeroed();
    let mut _8: T13_Option = rt::zeroed();
    let mut _9: T13_Option = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: u32 = rt::zeroed();
    let mut _12: T13_Option = rt::zeroed();
    let mut _13: T13_Option = rt::zeroed();
    let mut _14: T13_Option = rt::zeroed();
    let mut _18: u32 = rt::zeroed();
    _7 = _0.wrapping_add(rt::pick(40, 64)).cast::<u32>().read();
    _6 = _7 as usize;
    _5 = _2 > _6;
    if _5 {
        _8 = T13_Option::v0();
        return _8;
    }
    _10 = _0;
    _9 = f329_vacant(_10);
    _18 = rt::Enum::variant_of(&_9);
    match _18 as u32 {
        1 => {
            _11 = rt::field::<_, u32>(&_9, 1, 4);
            _4 = _11;
        }
        0 => {
            _12 = T13_Option::v0();
            return _12;
        }
        _ => {
            rt::unreachable();
        }
    }
    _18 = rt::Enum::variant_of(&_1);
    match _18 as u32 {
        0 => {
            _13 = T13_Option::v1(_4);
            _0.wrapping_add(rt::pick(24, 48)).cast::<T13_Option>().write(_13);
        }
        1 => {
            _14 = T13_Option::v1(_4);
            _0.wrapping_add(rt::pick(32, 56)).cast::<T13_Option>().write(_14);
        }
        _ => {
            rt::unreachable();
        }
    }
    _3 = T13_Option::v1(_4);
    return _3;
}

/// `core::slice::from_raw_parts_mut<slab::store::Slab>`
pub unsafe fn f228_from_raw_parts_mut(mut _0: *mut u8, mut _1: usize) -> T41_MutSlice {
    let mut _2: T41_MutSlice = rt::zeroed();
    let mut _3: T41_MutSlice = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T41_MutSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    _4 = size_of::<[T44_Slab; 0]>();
    _6 = _0;
    _5 = T41_MutSlice { f0: _6, f1: _1 };
    _9 = _5.f1;
    _7 = _5.f0;
    _3 = T41_MutSlice { f0: _7, f1: _9 };
    _9 = _3.f1;
    _7 = _3.f0;
    _2 = T41_MutSlice { f0: _7, f1: _9 };
    return _2;
}

/// `core::slice::index::impl-SliceIndex-a-mut-T-for-usize::get<slab::store::Slab>`
pub unsafe fn f229_get(mut _0: usize, mut _1: T41_MutSlice) -> T25_Option {
    let mut _2: T25_Option = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T43_RefSlice = rt::zeroed();
    let mut _6: T25_Option = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: T41_MutSlice = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    _11 = _1.f1;
    _9 = _1.f0;
    _5 = T43_RefSlice { f0: _9, f1: _11 };
    _4 = f238_len(_5);
    _3 = _0 >= _4;
    if _3 {
        _6 = T25_Option::v0();
        return _6;
    }
    _11 = _1.f1;
    _9 = _1.f0;
    _8 = T41_MutSlice { f0: _9, f1: _11 };
    _7 = f330_index_mut(_8, _0);
    _2 = T25_Option::v1(_7);
    return _2;
}

/// `core::slice::from_raw_parts<slab::store::Slab>`
pub unsafe fn f230_from_raw_parts(mut _0: *mut u8, mut _1: usize) -> T43_RefSlice {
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

/// `core::slice::index::impl-SliceIndex-a-T-for-usize::get<slab::store::Slab>`
pub unsafe fn f231_get(mut _0: usize, mut _1: T43_RefSlice) -> T25_Option {
    let mut _2: T25_Option = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T25_Option = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    _4 = _1.f1;
    _3 = _0 >= _4;
    if _3 {
        _5 = T25_Option::v0();
        return _5;
    }
    _7 = _0;
    _10 = _1.f1;
    _8 = _1.f0;
    _10 = rt::Int::sub(_10, _7);
    _10 = rt::Int::sub(_10, 1usize);
    _14 = _8.cast::<T44_Slab>().wrapping_add(_7).cast::<u8>();
    _6 = _14;
    _2 = T25_Option::v1(_6);
    return _2;
}

/// `alloc::vec::impl-DerefSlice-for-Vec-T-A::deref<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f232_deref(mut _0: *mut u8) -> T1_RefSlice {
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
    _6 = f331_from_raw_parts(_7, _9);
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
pub unsafe fn f233_element(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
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
pub unsafe fn f234_dangling_address() -> usize {
    let mut _0: usize = rt::zeroed();
    let mut _1: usize = rt::zeroed();
    let mut _2: bool = rt::zeroed();
    _1 = align_of::<T44_Slab>();
    _2 = _1 < 16usize;
    if _2 {
        _0 = 16usize;
    } else {
        _0 = _1;
    }
    return _0;
}

/// `alloc::vec::buffer::dangling_address<u32>`
pub unsafe fn f235_dangling_address() -> usize {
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

/// `core::cmp::scalars::impl-PartialEq-for-u32::eq`
pub unsafe fn f236_eq(mut _0: *mut u8, mut _1: *mut u8) -> bool {
    let mut _2: bool = rt::zeroed();
    let mut _3: u32 = rt::zeroed();
    let mut _4: u32 = rt::zeroed();
    _3 = _0.cast::<u32>().read();
    _4 = _1.cast::<u32>().read();
    _2 = _3 == _4;
    return _2;
}

/// `alloc::vec::impl-DerefSliceMut-for-Vec-T-A::deref_mut<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f237_deref_mut(mut _0: *mut u8) -> T23_MutSlice {
    let mut _1: T23_MutSlice = rt::zeroed();
    let mut _2: T23_MutSlice = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T23_MutSlice = rt::zeroed();
    let mut _6: T23_MutSlice = rt::zeroed();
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
    _6 = f332_from_raw_parts_mut(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T23_MutSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T23_MutSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T23_MutSlice { f0: _10, f1: _12 };
    return _1;
}

/// `core::slice::impl-RefSlice-a-T-3::len<slab::store::Slab>`
pub unsafe fn f238_len(mut _0: T43_RefSlice) -> usize {
    let mut _1: usize = rt::zeroed();
    _1 = _0.f1;
    return _1;
}

/// `alloc::vec::impl-Vec-T-A::remove_last<slab::store::Slab, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f239_remove_last(mut _0: *mut u8) -> T44_Slab {
    let mut _1: T44_Slab = rt::zeroed();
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
    _7 = f333_slot(_8, _9);
    _6 = _7;
    _1 = _6.cast::<T44_Slab>().read();
    return _1;
}

/// `slab::store::Slab::impl-Drop::drop`
pub unsafe fn f240_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    _1 = _0;
    _5 = f146_drop(_1);
    return ();
}

/// `alloc::vec::buffer::dangling_address<slab::cases::Written>`
pub unsafe fn f241_dangling_address() -> usize {
    let mut _0: usize = rt::zeroed();
    let mut _1: usize = rt::zeroed();
    let mut _2: bool = rt::zeroed();
    _1 = align_of::<T52_Written>();
    _2 = _1 < 16usize;
    if _2 {
        _0 = 16usize;
    } else {
        _0 = _1;
    }
    return _0;
}

/// `alloc::vec::buffer::dangling_address<u8>`
pub unsafe fn f242_dangling_address() -> usize {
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

/// `alloc::vec::buffer::grow_to<slab::cases::Written, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f243_grow_to(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> *mut u8 {
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: T10_Global = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: T10_Global = rt::zeroed();
    _5 = size_of::<T52_Written>();
    _6 = align_of::<T52_Written>();
    {
        let mut storage = core::mem::MaybeUninit::<T10_Global>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        _9 = _0;
        _10 = _9.cast::<T10_Global>().read();
        _7.cast::<T10_Global>().write(_10);
        _11 = _7;
        _12 = _1;
        _8 = f323_resize_or_abort(_11, _12, _2, _3, _5, _6);
        _14 = _7.cast::<T10_Global>().read();
        _0.cast::<T10_Global>().write(_14);
        _13 = ();
        _4 = _8;
    }
    return _4;
}

/// `alloc::vec::slot<slab::cases::Written>`
pub unsafe fn f244_slot(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T52_Written>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _2 = _3.with_addr(_4);
    return _2;
}

/// `core::slice::from_raw_parts_mut<slab::cases::Written>`
pub unsafe fn f245_from_raw_parts_mut(mut _0: *mut u8, mut _1: usize) -> T56_MutSlice {
    let mut _2: T56_MutSlice = rt::zeroed();
    let mut _3: T56_MutSlice = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T56_MutSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    _4 = size_of::<[T52_Written; 0]>();
    _6 = _0;
    _5 = T56_MutSlice { f0: _6, f1: _1 };
    _9 = _5.f1;
    _7 = _5.f0;
    _3 = T56_MutSlice { f0: _7, f1: _9 };
    _9 = _3.f1;
    _7 = _3.f0;
    _2 = T56_MutSlice { f0: _7, f1: _9 };
    return _2;
}

/// `core::slice::impl-RefSlice-a-T-3::len<slab::cases::Written>`
pub unsafe fn f246_len(mut _0: T55_RefSlice) -> usize {
    let mut _1: usize = rt::zeroed();
    _1 = _0.f1;
    return _1;
}

/// `core::slice::impl-MutSlice-a-T-3::index_mut<slab::cases::Written>`
pub unsafe fn f247_index_mut(mut _0: T56_MutSlice, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    _3 = _0.f0;
    _4 = f334_element(_3, _1);
    _2 = _4;
    return _2;
}

/// `core::slice::slots::clones_in_bulk<u8, impl core::clone::impl-Clone-for-T<u8>>`
pub unsafe fn f248_clones_in_bulk() -> bool {
    let mut _0: bool = rt::zeroed();
    let mut _1: T80_MutSlice = rt::zeroed();
    let mut _3: T80_MutSlice = rt::zeroed();
    let mut _4: T1_RefSlice = rt::zeroed();
    let mut _5: T1_RefSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    _1 = f335_empty_mut();
    _5 = f336_empty();
    _8 = _5.f1;
    _6 = _5.f0;
    _4 = T1_RefSlice { f0: _6, f1: _8 };
    _8 = _1.f1;
    _6 = _1.f0;
    _3 = T80_MutSlice { f0: _6, f1: _8 };
    _0 = f337_clone_in_bulk(_3, _4);
    return _0;
}

/// `alloc::vec::gap::replace_with<alloc::vec::Vec<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>, alloc::vec::editing::impl-Vec-T-A::extend_from_slice::closure-1<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::clone::impl-Clone-for-T<u8>, core::slice::RefSlice<u8>>, impl alloc::vec::editing::impl-Vec-T-A::extend_from_slice::closure-1::FnOnce<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::clone::impl-Clone-for-T<u8>>>`
pub unsafe fn f249_replace_with(mut _0: *mut u8, mut _1: T73_closure_1) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: T45_Vec = rt::zeroed();
    let mut _4: T73_closure_1 = rt::zeroed();
    let mut _5: T45_Vec = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: () = rt::zeroed();
    _2 = _0;
    _4 = _1;
    _6 = _2;
    _5 = _6.cast::<T45_Vec>().read();
    _3 = f338_apply(_4, _5);
    _2.cast::<T45_Vec>().write(_3);
    _7 = ();
    return ();
}

/// `alloc::vec::editing::impl-Vec-T-A::append_clones<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::clone::impl-Clone-for-T<u8>>`
pub unsafe fn f250_append_clones(mut _0: *mut u8, mut _1: T1_RefSlice) -> () {
    let mut _2: usize = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T1_RefSlice = rt::zeroed();
    let mut _6: () = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    _2 = f93_len(_1);
    _9 = _1.f1;
    _7 = _1.f0;
    _5 = T1_RefSlice { f0: _7, f1: _9 };
    _4 = _0;
    _6 = f339_clone_into_spare(_4, _5, _2);
    return ();
}

/// `core::slice::index::impl-SliceIndex-a-mut-T-for-usize::get<slab::cases::Written>`
pub unsafe fn f251_get(mut _0: usize, mut _1: T56_MutSlice) -> T25_Option {
    let mut _2: T25_Option = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T55_RefSlice = rt::zeroed();
    let mut _6: T25_Option = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: T56_MutSlice = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    _11 = _1.f1;
    _9 = _1.f0;
    _5 = T55_RefSlice { f0: _9, f1: _11 };
    _4 = f246_len(_5);
    _3 = _0 >= _4;
    if _3 {
        _6 = T25_Option::v0();
        return _6;
    }
    _11 = _1.f1;
    _9 = _1.f0;
    _8 = T56_MutSlice { f0: _9, f1: _11 };
    _7 = f247_index_mut(_8, _0);
    _2 = T25_Option::v1(_7);
    return _2;
}

/// `core::slice::from_raw_parts<slab::cases::Written>`
pub unsafe fn f252_from_raw_parts(mut _0: *mut u8, mut _1: usize) -> T55_RefSlice {
    let mut _2: T55_RefSlice = rt::zeroed();
    let mut _3: T55_RefSlice = rt::zeroed();
    let mut _4: T55_RefSlice = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    _5 = _0;
    _4 = T55_RefSlice { f0: _5, f1: _1 };
    _8 = _4.f1;
    _6 = _4.f0;
    _3 = T55_RefSlice { f0: _6, f1: _8 };
    _8 = _3.f1;
    _6 = _3.f0;
    _2 = T55_RefSlice { f0: _6, f1: _8 };
    return _2;
}

/// `core::slice::index::impl-SliceIndex-a-T-for-usize::get<slab::cases::Written>`
pub unsafe fn f253_get(mut _0: usize, mut _1: T55_RefSlice) -> T25_Option {
    let mut _2: T25_Option = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T25_Option = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    _4 = _1.f1;
    _3 = _0 >= _4;
    if _3 {
        _5 = T25_Option::v0();
        return _5;
    }
    _7 = _0;
    _10 = _1.f1;
    _8 = _1.f0;
    _10 = rt::Int::sub(_10, _7);
    _10 = rt::Int::sub(_10, 1usize);
    _14 = _8.cast::<T52_Written>().wrapping_add(_7).cast::<u8>();
    _6 = _14;
    _2 = T25_Option::v1(_6);
    return _2;
}

/// `alloc::vec::editing::impl-Vec-T-A::swap_remove::string-0`
pub static S0_string_0: rt::Static<[u8; 19]> = rt::Static::new(unsafe { *b"index out of bounds" });

/// `core::panicking::abort`
pub unsafe fn f254_abort(mut _0: T74_RefStr, mut _1: T53_Location) -> T75_generated_7f443bcd057b90f4 {
    let mut _2: T75_generated_7f443bcd057b90f4 = rt::zeroed();
    let mut _3: T74_RefStr = rt::zeroed();
    let mut _4: T1_RefSlice = rt::zeroed();
    let mut _5: T1_RefSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: T53_Location = rt::zeroed();
    let mut _11: T81_LocationText = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _14: usize = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T81_LocationText>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T53_Location>::uninit();
            _9 = (&raw mut storage).cast::<u8>();
            _3 = _0;
            _10 = f340_aborting_caller(_1);
            _9.cast::<T53_Location>().write(_10);
            _8 = _9;
            _11 = f341_text(_8);
            _7.cast::<T81_LocationText>().write(_11);
            _6 = _7;
            _5 = f342_as_bytes(_6);
            _14 = _5.f1;
            _12 = _5.f0;
            _4 = T1_RefSlice { f0: _12, f1: _14 };
            _2 = f343_abort_at(_3, _4);
        }
    }
    return _2;
}

/// `alloc::vec::impl-Vec-T-A::remove_last<slab::cases::Written, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f255_remove_last(mut _0: *mut u8) -> T52_Written {
    let mut _1: T52_Written = rt::zeroed();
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
    _7 = f244_slot(_8, _9);
    _6 = _7;
    _1 = _6.cast::<T52_Written>().read();
    return _1;
}

/// `alloc::vec::impl-Vec-T-A::replace<slab::cases::Written, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f256_replace(mut _0: *mut u8, mut _1: usize, mut _2: T52_Written) -> T52_Written {
    let mut _3: T52_Written = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: T52_Written = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: () = rt::zeroed();
    _5 = _0;
    _4 = _5;
    _8 = _4.cast::<*mut u8>().read();
    _6 = f244_slot(_8, _1);
    _9 = _6;
    _7 = _9.cast::<T52_Written>().read();
    _6.cast::<T52_Written>().write(_2);
    _10 = ();
    _3 = _7;
    return _3;
}

/// `core::ops::range::impl-RangeInclusive-T::new<u32>`
pub unsafe fn f257_new(mut _0: u32, mut _1: u32) -> T76_RangeInclusive {
    let mut _2: T76_RangeInclusive = rt::zeroed();
    _2 = T76_RangeInclusive { f0: _0, f1: _1, f2: false };
    return _2;
}

/// `core::iter::step::impl-Iterator-for-RangeInclusive-T::next<u32, impl core::iter::step::integers::impl-Step-for-u32>`
pub unsafe fn f258_next(mut _0: *mut u8) -> T13_Option {
    let mut _1: T13_Option = rt::zeroed();
    let mut _2: u32 = rt::zeroed();
    let mut _3: u32 = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: T13_Option = rt::zeroed();
    let mut _6: T13_Option = rt::zeroed();
    let mut _7: u32 = rt::zeroed();
    let mut _8: bool = rt::zeroed();
    let mut _9: T13_Option = rt::zeroed();
    let mut _10: u32 = rt::zeroed();
    let mut _11: bool = rt::zeroed();
    let mut _12: T13_Option = rt::zeroed();
    let mut _16: u32 = rt::zeroed();
    _2 = _0.cast::<u32>().read();
    _3 = _0.wrapping_add(4).cast::<u32>().read();
    _4 = f344_is_before(_3, _2);
    if _4 {
        _5 = T13_Option::v0();
        return _5;
    }
    'b0: {
        'b1: {
            _6 = f345_successor(_2, _3);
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
                _9 = T13_Option::v0();
                return _9;
            }
            _10 = _7;
            _0.cast::<u32>().write(_10);
            break 'b0;
        }
        _11 = _0.wrapping_add(8).cast::<bool>().read();
        if _11 {
            _12 = T13_Option::v0();
            return _12;
        } else {
            _0.wrapping_add(8).cast::<bool>().write(true);
        }
    }
    _1 = T13_Option::v1(_2);
    return _1;
}

/// `core::ops::range::RangeInclusive::impl-Drop::drop<u32, impl core::ops::impl-Drop-for-T<u32>>`
pub unsafe fn f259_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    _1 = _0;
    _5 = f319_drop(_1);
    _1 = _0.wrapping_add(4);
    _5 = f319_drop(_1);
    return ();
}

/// `alloc::vec::impl-Vec-T-A-2::truncate<slab::cases::Written, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl slab::cases::Written::impl-Drop>`
pub unsafe fn f260_truncate(mut _0: *mut u8, mut _1: usize) -> () {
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
    _3 = f346_drops_nothing();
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
                _12 = f244_slot(_5, _6);
                _14 = _12;
                _13 = f130_drop(_14);
                _6 = rt::Int::add(_6, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `alloc::vec::buffer::deallocate_in<slab::cases::Written, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f261_deallocate_in(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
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
    _5 = size_of::<T52_Written>();
    _3 = rt::Int::mul(_2, _5);
    _6 = _1;
    _7 = align_of::<T52_Written>();
    _8 = f347_deallocate(_0, _6, _3, _7);
    return ();
}

/// `core::ops::impl-Drop-for-T::drop<alloc::alloc::Global>`
pub unsafe fn f262_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `alloc::vec::buffer::dangling_address<slab::cases::Held>`
pub unsafe fn f263_dangling_address() -> usize {
    let mut _0: usize = rt::zeroed();
    let mut _1: usize = rt::zeroed();
    let mut _2: bool = rt::zeroed();
    _1 = align_of::<T60_Held>();
    _2 = _1 < 16usize;
    if _2 {
        _0 = 16usize;
    } else {
        _0 = _1;
    }
    return _0;
}

/// `alloc::vec::buffer::grow_to<slab::cases::Held, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f264_grow_to(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> *mut u8 {
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: T10_Global = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: T10_Global = rt::zeroed();
    _5 = size_of::<T60_Held>();
    _6 = align_of::<T60_Held>();
    {
        let mut storage = core::mem::MaybeUninit::<T10_Global>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        _9 = _0;
        _10 = _9.cast::<T10_Global>().read();
        _7.cast::<T10_Global>().write(_10);
        _11 = _7;
        _12 = _1;
        _8 = f323_resize_or_abort(_11, _12, _2, _3, _5, _6);
        _14 = _7.cast::<T10_Global>().read();
        _0.cast::<T10_Global>().write(_14);
        _13 = ();
        _4 = _8;
    }
    return _4;
}

/// `alloc::vec::slot<slab::cases::Held>`
pub unsafe fn f265_slot(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T60_Held>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _2 = _3.with_addr(_4);
    return _2;
}

/// `core::slice::from_raw_parts_mut<slab::cases::Held>`
pub unsafe fn f266_from_raw_parts_mut(mut _0: *mut u8, mut _1: usize) -> T63_MutSlice {
    let mut _2: T63_MutSlice = rt::zeroed();
    let mut _3: T63_MutSlice = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T63_MutSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    _4 = size_of::<[T60_Held; 0]>();
    _6 = _0;
    _5 = T63_MutSlice { f0: _6, f1: _1 };
    _9 = _5.f1;
    _7 = _5.f0;
    _3 = T63_MutSlice { f0: _7, f1: _9 };
    _9 = _3.f1;
    _7 = _3.f0;
    _2 = T63_MutSlice { f0: _7, f1: _9 };
    return _2;
}

/// `core::slice::impl-RefSlice-a-T-3::len<slab::cases::Held>`
pub unsafe fn f267_len(mut _0: T62_RefSlice) -> usize {
    let mut _1: usize = rt::zeroed();
    _1 = _0.f1;
    return _1;
}

/// `core::slice::impl-MutSlice-a-T-3::index_mut<slab::cases::Held>`
pub unsafe fn f268_index_mut(mut _0: T63_MutSlice, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    _3 = _0.f0;
    _4 = f348_element(_3, _1);
    _2 = _4;
    return _2;
}

/// `core::slice::from_raw_parts<slab::cases::Held>`
pub unsafe fn f269_from_raw_parts(mut _0: *mut u8, mut _1: usize) -> T62_RefSlice {
    let mut _2: T62_RefSlice = rt::zeroed();
    let mut _3: T62_RefSlice = rt::zeroed();
    let mut _4: T62_RefSlice = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    _5 = _0;
    _4 = T62_RefSlice { f0: _5, f1: _1 };
    _8 = _4.f1;
    _6 = _4.f0;
    _3 = T62_RefSlice { f0: _6, f1: _8 };
    _8 = _3.f1;
    _6 = _3.f0;
    _2 = T62_RefSlice { f0: _6, f1: _8 };
    return _2;
}

/// `core::slice::index::impl-SliceIndex-a-T-for-usize::get<slab::cases::Held>`
pub unsafe fn f270_get(mut _0: usize, mut _1: T62_RefSlice) -> T25_Option {
    let mut _2: T25_Option = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T25_Option = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    _4 = _1.f1;
    _3 = _0 >= _4;
    if _3 {
        _5 = T25_Option::v0();
        return _5;
    }
    _7 = _0;
    _10 = _1.f1;
    _8 = _1.f0;
    _10 = rt::Int::sub(_10, _7);
    _10 = rt::Int::sub(_10, 1usize);
    _14 = _8.cast::<T60_Held>().wrapping_add(_7).cast::<u8>();
    _6 = _14;
    _2 = T25_Option::v1(_6);
    return _2;
}

/// `alloc::vec::impl-Vec-T-A-2::truncate<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<u8>>`
pub unsafe fn f271_truncate(mut _0: *mut u8, mut _1: usize) -> () {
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
    _3 = f349_drops_nothing();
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
                _12 = f350_slot(_5, _6);
                _14 = _12;
                _13 = f351_drop(_14);
                _6 = rt::Int::add(_6, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `alloc::vec::buffer::deallocate_in<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f272_deallocate_in(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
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
    _8 = f347_deallocate(_0, _6, _3, _7);
    return ();
}

/// `core::slice::edit::impl-MutSlice-a-T::copy_from_slice::string-0`
pub static S1_string_0: rt::Static<[u8; 26]> = rt::Static::new(unsafe { *b"the slices\' lengths differ" });

/// `core::slice::copying::copy_all<u8>`
pub unsafe fn f273_copy_all(mut _0: T23_MutSlice, mut _1: T1_RefSlice) -> () {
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
pub unsafe fn f274_remove_last(mut _0: *mut u8) -> T60_Held {
    let mut _1: T60_Held = rt::zeroed();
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
    _7 = f265_slot(_8, _9);
    _6 = _7;
    _1 = _6.cast::<T60_Held>().read();
    return _1;
}

/// `alloc::vec::impl-Vec-T-A::replace<slab::cases::Held, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f275_replace(mut _0: *mut u8, mut _1: usize, mut _2: T60_Held) -> T60_Held {
    let mut _3: T60_Held = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: T60_Held = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: () = rt::zeroed();
    _5 = _0;
    _4 = _5;
    _8 = _4.cast::<*mut u8>().read();
    _6 = f265_slot(_8, _1);
    _9 = _6;
    _7 = _9.cast::<T60_Held>().read();
    _6.cast::<T60_Held>().write(_2);
    _10 = ();
    _3 = _7;
    return _3;
}

/// `core::cmp::are_equal<u8, impl core::cmp::scalars::impl-PartialEq-for-u8>`
pub unsafe fn f276_are_equal(mut _0: T1_RefSlice, mut _1: T1_RefSlice) -> bool {
    let mut _2: bool = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T82_Result = rt::zeroed();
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
            _5 = f352_eq_in_bulk(_6, _7);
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
    _3 = f93_len(_0);
    _11 = f93_len(_1);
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
                _14 = f353_eq(_15, _17);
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
pub unsafe fn f277_truncate(mut _0: *mut u8, mut _1: usize) -> () {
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
    _3 = f354_drops_nothing();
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
                _12 = f265_slot(_5, _6);
                _14 = _12;
                _13 = f355_drop(_14);
                _6 = rt::Int::add(_6, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `alloc::vec::buffer::deallocate_in<slab::cases::Held, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f278_deallocate_in(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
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
    _5 = size_of::<T60_Held>();
    _3 = rt::Int::mul(_2, _5);
    _6 = _1;
    _7 = align_of::<T60_Held>();
    _8 = f347_deallocate(_0, _6, _3, _7);
    return ();
}

/// `alloc::vec::impl-Drop-for-Vec-T-A::drop<slab::arena::Group, alloc::alloc::Global, impl slab::arena::Group::impl-Drop, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<alloc::alloc::Global>>`
pub unsafe fn f279_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: T16_Header = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: () = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: T10_Global = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: () = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: T10_Global = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _19: () = rt::zeroed();
    _1 = _0;
    _3 = _1;
    _4 = f356_truncate(_3, 0usize);
    _2 = _1.cast::<T16_Header>().read();
    {
        let mut storage = core::mem::MaybeUninit::<T10_Global>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _6 = _1.wrapping_add(rt::pick(12, 24));
        _7 = _6.cast::<T10_Global>().read();
        _5.cast::<T10_Global>().write(_7);
        _8 = _5;
        _9 = _2.f0;
        _11 = _2.f1;
        _10 = f357_deallocate_in(_8, _9, _11);
        _12 = _1.wrapping_add(rt::pick(12, 24));
        _14 = _5.cast::<T10_Global>().read();
        _12.cast::<T10_Global>().write(_14);
        _13 = ();
    }
    _15 = _0.wrapping_add(rt::pick(12, 24));
    _19 = f262_drop(_15);
    return ();
}

/// `alloc::vec::impl-Vec-T-A-2::truncate<slab::cache::Track, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl slab::cache::Track::impl-Drop>`
pub unsafe fn f280_truncate(mut _0: *mut u8, mut _1: usize) -> () {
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
                _12 = f216_slot(_5, _6);
                _14 = _12;
                _13 = f359_drop(_14);
                _6 = rt::Int::add(_6, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `alloc::vec::buffer::deallocate_in<slab::cache::Track, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f281_deallocate_in(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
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
    _5 = size_of::<T37_Track>();
    _3 = rt::Int::mul(_2, _5);
    _6 = _1;
    _7 = align_of::<T37_Track>();
    _8 = f347_deallocate(_0, _6, _3, _7);
    return ();
}

/// `alloc::vec::impl-Vec-T-A-2::truncate<slab::store::Slab, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl slab::store::Slab::impl-Drop>`
pub unsafe fn f282_truncate(mut _0: *mut u8, mut _1: usize) -> () {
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
                _12 = f333_slot(_5, _6);
                _14 = _12;
                _13 = f240_drop(_14);
                _6 = rt::Int::add(_6, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `alloc::vec::buffer::deallocate_in<slab::store::Slab, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f283_deallocate_in(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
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
    _5 = size_of::<T44_Slab>();
    _3 = rt::Int::mul(_2, _5);
    _6 = _1;
    _7 = align_of::<T44_Slab>();
    _8 = f347_deallocate(_0, _6, _3, _7);
    return ();
}

/// `alloc::vec::impl-Vec-T-A-2::truncate<u32, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<u32>>`
pub unsafe fn f284_truncate(mut _0: *mut u8, mut _1: usize) -> () {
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
    _3 = f361_drops_nothing();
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
                _12 = f208_slot(_5, _6);
                _14 = _12;
                _13 = f319_drop(_14);
                _6 = rt::Int::add(_6, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `alloc::vec::buffer::deallocate_in<u32, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f285_deallocate_in(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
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
    _8 = f347_deallocate(_0, _6, _3, _7);
    return ();
}

/// `core::slice::from_raw_parts_mut<slab::arena::Group>`
pub unsafe fn f286_from_raw_parts_mut(mut _0: *mut u8, mut _1: usize) -> T64_MutSlice {
    let mut _2: T64_MutSlice = rt::zeroed();
    let mut _3: T64_MutSlice = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T64_MutSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    _4 = size_of::<[T65_Group; 0]>();
    _6 = _0;
    _5 = T64_MutSlice { f0: _6, f1: _1 };
    _9 = _5.f1;
    _7 = _5.f0;
    _3 = T64_MutSlice { f0: _7, f1: _9 };
    _9 = _3.f1;
    _7 = _3.f0;
    _2 = T64_MutSlice { f0: _7, f1: _9 };
    return _2;
}

/// `core::slice::index::impl-SliceIndex-a-mut-T-for-usize::get<slab::arena::Group>`
pub unsafe fn f287_get(mut _0: usize, mut _1: T64_MutSlice) -> T25_Option {
    let mut _2: T25_Option = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T70_RefSlice = rt::zeroed();
    let mut _6: T25_Option = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: T64_MutSlice = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    _11 = _1.f1;
    _9 = _1.f0;
    _5 = T70_RefSlice { f0: _9, f1: _11 };
    _4 = f362_len(_5);
    _3 = _0 >= _4;
    if _3 {
        _6 = T25_Option::v0();
        return _6;
    }
    _11 = _1.f1;
    _9 = _1.f0;
    _8 = T64_MutSlice { f0: _9, f1: _11 };
    _7 = f363_index_mut(_8, _0);
    _2 = T25_Option::v1(_7);
    return _2;
}

/// `core::slice::impl-RefSlice-a-T-3::len<u32>`
pub unsafe fn f288_len(mut _0: T36_RefSlice) -> usize {
    let mut _1: usize = rt::zeroed();
    _1 = _0.f1;
    return _1;
}

/// `core::mem::drop<u32, impl core::ops::impl-Drop-for-T<u32>>`
pub unsafe fn f289_drop(mut _0: u32) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _6: () = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<u32>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<u32>().write(_0);
        _2 = _1;
        _6 = f319_drop(_2);
        return ();
    }
    rt::unreachable()
}

/// `core::option::Option::impl-Drop::drop<u32, impl core::ops::impl-Drop-for-T<u32>>`
pub unsafe fn f290_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _4: u32 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    _4 = <T13_Option as rt::Enum>::variant(_0);
    match _4 as u32 {
        0 => {
            return ();
        }
        1 => {
            _1 = _0.wrapping_add(4);
            _5 = f319_drop(_1);
            return ();
        }
        _ => {
            rt::unreachable();
        }
    }
    rt::unreachable()
}

/// `alloc::vec::impl-Vec-T-A::remove_last<slab::store::SliceRef, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f291_remove_last(mut _0: *mut u8) -> T21_SliceRef {
    let mut _1: T21_SliceRef = rt::zeroed();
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
    _7 = f293_slot(_8, _9);
    _6 = _7;
    _1 = _6.cast::<T21_SliceRef>().read();
    return _1;
}

/// `alloc::vec::buffer::grow_to<slab::store::SliceRef, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f292_grow_to(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> *mut u8 {
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: T10_Global = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: T10_Global = rt::zeroed();
    _5 = size_of::<T21_SliceRef>();
    _6 = align_of::<T21_SliceRef>();
    {
        let mut storage = core::mem::MaybeUninit::<T10_Global>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        _9 = _0;
        _10 = _9.cast::<T10_Global>().read();
        _7.cast::<T10_Global>().write(_10);
        _11 = _7;
        _12 = _1;
        _8 = f323_resize_or_abort(_11, _12, _2, _3, _5, _6);
        _14 = _7.cast::<T10_Global>().read();
        _0.cast::<T10_Global>().write(_14);
        _13 = ();
        _4 = _8;
    }
    return _4;
}

/// `alloc::vec::slot<slab::store::SliceRef>`
pub unsafe fn f293_slot(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T21_SliceRef>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _2 = _3.with_addr(_4);
    return _2;
}

/// `alloc::vec::buffer::dangling_address<slab::store::SliceRef>`
pub unsafe fn f294_dangling_address() -> usize {
    let mut _0: usize = rt::zeroed();
    let mut _1: usize = rt::zeroed();
    let mut _2: bool = rt::zeroed();
    _1 = align_of::<T21_SliceRef>();
    _2 = _1 < 16usize;
    if _2 {
        _0 = 16usize;
    } else {
        _0 = _1;
    }
    return _0;
}

/// `alloc::vec::impl-Vec-T-A-2::len<u32, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f295_len(mut _0: *mut u8) -> usize {
    let mut _1: usize = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    _3 = _0;
    _2 = _3;
    _1 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    return _1;
}

/// `alloc::vec::impl-Vec-T-A::remove_last<u32, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f296_remove_last(mut _0: *mut u8) -> u32 {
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
    _7 = f208_slot(_8, _9);
    _6 = _7;
    _1 = _6.cast::<u32>().read();
    return _1;
}

/// `slab::arena::Frames::impl-Drop::drop`
pub unsafe fn f297_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    _1 = _0;
    _5 = f201_drop(_1);
    _1 = _0.wrapping_add(rt::pick(12, 24));
    _5 = f161_drop(_1);
    return ();
}

/// `alloc::vec::buffer::grow_to<slab::arena::Group, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f298_grow_to(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> *mut u8 {
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: T10_Global = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: T10_Global = rt::zeroed();
    _5 = size_of::<T65_Group>();
    _6 = align_of::<T65_Group>();
    {
        let mut storage = core::mem::MaybeUninit::<T10_Global>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        _9 = _0;
        _10 = _9.cast::<T10_Global>().read();
        _7.cast::<T10_Global>().write(_10);
        _11 = _7;
        _12 = _1;
        _8 = f323_resize_or_abort(_11, _12, _2, _3, _5, _6);
        _14 = _7.cast::<T10_Global>().read();
        _0.cast::<T10_Global>().write(_14);
        _13 = ();
        _4 = _8;
    }
    return _4;
}

/// `alloc::vec::slot<slab::arena::Group>`
pub unsafe fn f299_slot(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T65_Group>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _2 = _3.with_addr(_4);
    return _2;
}

/// `core::slice::impl-RefSlice-a-T-3::len<slab::cache::Track>`
pub unsafe fn f300_len(mut _0: T27_RefSlice) -> usize {
    let mut _1: usize = rt::zeroed();
    _1 = _0.f1;
    return _1;
}

/// `core::slice::impl-MutSlice-a-T-3::index_mut<slab::cache::Track>`
pub unsafe fn f301_index_mut(mut _0: T28_MutSlice, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    _3 = _0.f0;
    _4 = f364_element(_3, _1);
    _2 = _4;
    return _2;
}

/// `core::mem::replace<alloc::vec::block::Slots<slab::arena::GroupId>>`
pub unsafe fn f302_replace(mut _0: *mut u8, mut _1: T32_Slots) -> T32_Slots {
    let mut _2: T32_Slots = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: T32_Slots = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: () = rt::zeroed();
    _3 = _0;
    _5 = _3;
    _4 = _5.cast::<T32_Slots>().read();
    _3.cast::<T32_Slots>().write(_1);
    _6 = ();
    _2 = _4;
    return _2;
}

/// `std::collections::vec_deque::capacity::grown<slab::arena::GroupId>`
pub unsafe fn f303_grown(mut _0: T32_Slots, mut _1: usize, mut _2: usize, mut _3: usize) -> T32_Slots {
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T32_Slots = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: T32_Slots = rt::zeroed();
    let mut _8: T83_Option = rt::zeroed();
    let mut _9: T75_generated_7f443bcd057b90f4 = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: usize = rt::zeroed();
    let mut _14: T32_Slots = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _16: () = rt::zeroed();
    let mut _20: u32 = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T32_Slots>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _4.cast::<T32_Slots>().write(_0);
        'b0: {
            'b1: {
                _8 = f365_checked_add(_2, _3);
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
            _9 = f366_out_of_memory();
            rt::unreachable();
        }
        _12 = _4;
        _11 = f187_capacity(_12);
        _13 = f367_size_of();
        _10 = f368_next_capacity(_11, _6, _13);
        _7 = f369_with_capacity(_10);
        _14 = _7;
        _15 = _4;
        _16 = f370_move_to(_14, _15, _1, _2);
        _5 = _4.cast::<T32_Slots>().read();
        return _5;
    }
    rt::unreachable()
}

/// `alloc::vec::block::impl-Slots-T-2::as_mut_slice<slab::arena::GroupId>`
pub unsafe fn f304_as_mut_slice(mut _0: *mut u8) -> T78_MutSlice {
    let mut _1: T78_MutSlice = rt::zeroed();
    let mut _2: T78_MutSlice = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: T78_MutSlice = rt::zeroed();
    let mut _5: T78_MutSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    _3 = size_of::<[T77_Slot; 0]>();
    _7 = _0.cast::<*mut u8>().read();
    _6 = _7;
    _8 = _0.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
    _5 = f371_from_raw_parts_mut(_6, _8);
    _11 = _5.f1;
    _9 = _5.f0;
    _4 = T78_MutSlice { f0: _9, f1: _11 };
    _11 = _4.f1;
    _9 = _4.f0;
    _2 = T78_MutSlice { f0: _9, f1: _11 };
    _11 = _2.f1;
    _9 = _2.f0;
    _1 = T78_MutSlice { f0: _9, f1: _11 };
    return _1;
}

/// `core::slot::impl-Slot-T::put<slab::arena::GroupId>`
pub unsafe fn f305_put(mut _0: *mut u8, mut _1: T0_GroupId) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: () = rt::zeroed();
    _2 = _0;
    _2.cast::<T0_GroupId>().write(_1);
    _3 = ();
    return ();
}

/// `core::slice::from_raw_parts<slab::arena::Group>`
pub unsafe fn f306_from_raw_parts(mut _0: *mut u8, mut _1: usize) -> T70_RefSlice {
    let mut _2: T70_RefSlice = rt::zeroed();
    let mut _3: T70_RefSlice = rt::zeroed();
    let mut _4: T70_RefSlice = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    _5 = _0;
    _4 = T70_RefSlice { f0: _5, f1: _1 };
    _8 = _4.f1;
    _6 = _4.f0;
    _3 = T70_RefSlice { f0: _6, f1: _8 };
    _8 = _3.f1;
    _6 = _3.f0;
    _2 = T70_RefSlice { f0: _6, f1: _8 };
    return _2;
}

/// `core::slice::index::impl-SliceIndex-a-T-for-usize::get<slab::arena::Group>`
pub unsafe fn f307_get(mut _0: usize, mut _1: T70_RefSlice) -> T25_Option {
    let mut _2: T25_Option = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T25_Option = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    _4 = _1.f1;
    _3 = _0 >= _4;
    if _3 {
        _5 = T25_Option::v0();
        return _5;
    }
    _7 = _0;
    _10 = _1.f1;
    _8 = _1.f0;
    _10 = rt::Int::sub(_10, _7);
    _10 = rt::Int::sub(_10, 1usize);
    _14 = _8.cast::<T65_Group>().wrapping_add(_7).cast::<u8>();
    _6 = _14;
    _2 = T25_Option::v1(_6);
    return _2;
}

/// `std::collections::vec_deque::impl-VecDeque-T::front<slab::arena::GroupId>`
pub unsafe fn f308_front(mut _0: *mut u8) -> T25_Option {
    let mut _1: T25_Option = rt::zeroed();
    let mut _2: bool = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    _3 = _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
    _2 = _3 == 0usize;
    if _2 {
        _1 = T25_Option::v0();
    } else {
        _5 = _0;
        _6 = _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
        _4 = f372_at(_5, _6);
        _1 = T25_Option::v1(_4);
    }
    return _1;
}

/// `slab::policy::impl-Pool::target`
pub unsafe fn f309_target(mut _0: *mut u8) -> u64 {
    let mut _1: u64 = rt::zeroed();
    let mut _2: u64 = rt::zeroed();
    let mut _3: u64 = rt::zeroed();
    _2 = _0.wrapping_add(16).cast::<u64>().read();
    _3 = _0.wrapping_add(32).cast::<u64>().read();
    _1 = f87_max(_2, _3);
    return _1;
}

/// `core::convert::fallible::impl-TryFrom-u128-for-u64::try_from`
pub unsafe fn f310_try_from(mut _0: u128) -> T79_Result {
    let mut _1: T79_Result = rt::zeroed();
    let mut _2: u64 = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: u128 = rt::zeroed();
    let mut _6: T34_TryFromIntError = rt::zeroed();
    _2 = _0 as u64;
    _5 = _2 as u128;
    _4 = _5 == _0;
    _3 = _4 & true;
    if _3 {
        _1 = T79_Result::v0(_2);
    } else {
        _6 = f373_overflow(_0);
        _1 = T79_Result::v1(_6);
    }
    return _1;
}

/// `core::result::impl-Result-T-E::unwrap_or<u64, core::num::TryFromIntError, impl core::ops::impl-Drop-for-T<u64>, impl core::ops::impl-Drop-for-T<core::num::TryFromIntError>>`
pub unsafe fn f311_unwrap_or(mut _0: T79_Result, mut _1: u64) -> u64 {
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
        let mut storage = core::mem::MaybeUninit::<T79_Result>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<u64>::uninit();
            _3 = (&raw mut storage).cast::<u8>();
            _6 = false;
            _7 = false;
            _2.cast::<T79_Result>().write(_0);
            _7 = true;
            _3.cast::<u64>().write(_1);
            _6 = true;
            _11 = <T79_Result as rt::Enum>::variant(_2);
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
                _12 = f374_drop(_8);
            }
            _6 = false;
            if _7 {
                _8 = _2;
                _12 = f375_drop(_8);
            }
            _7 = false;
            return _4;
        }
    }
    rt::unreachable()
}

/// `alloc::vec::buffer::dangling_address<slab::arena::GroupId>`
pub unsafe fn f312_dangling_address() -> usize {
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
pub unsafe fn f313_take(mut _0: *mut u8) -> T0_GroupId {
    let mut _1: T0_GroupId = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    _2 = _0;
    _1 = _2.cast::<T0_GroupId>().read();
    return _1;
}

/// `core::mem::replace<alloc::vec::Vec<slab::store::SliceRef, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>>`
pub unsafe fn f314_replace(mut _0: *mut u8, mut _1: T67_Vec) -> T67_Vec {
    let mut _2: T67_Vec = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: T67_Vec = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: () = rt::zeroed();
    _3 = _0;
    _5 = _3;
    _4 = _5.cast::<T67_Vec>().read();
    _3.cast::<T67_Vec>().write(_1);
    _6 = ();
    _2 = _4;
    return _2;
}

/// `alloc::vec::impl-Vec-T-A-2::truncate<slab::store::SliceRef, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl slab::store::SliceRef::impl-Drop>`
pub unsafe fn f315_truncate(mut _0: *mut u8, mut _1: usize) -> () {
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
    _3 = f376_drops_nothing();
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
                _12 = f293_slot(_5, _6);
                _14 = _12;
                _13 = f35_drop(_14);
                _6 = rt::Int::add(_6, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `alloc::vec::buffer::deallocate_in<slab::store::SliceRef, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f316_deallocate_in(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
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
    _5 = size_of::<T21_SliceRef>();
    _3 = rt::Int::mul(_2, _5);
    _6 = _1;
    _7 = align_of::<T21_SliceRef>();
    _8 = f347_deallocate(_0, _6, _3, _7);
    return ();
}

/// `std::collections::vec_deque::editing::drop_range<slab::arena::GroupId, impl core::ops::impl-Drop-for-T<slab::arena::GroupId>>`
pub unsafe fn f317_drop_range(mut _0: T78_MutSlice, mut _1: usize, mut _2: usize, mut _3: usize) -> () {
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: bool = rt::zeroed();
    let mut _7: bool = rt::zeroed();
    let mut _8: T84_RefSlice = rt::zeroed();
    let mut _9: bool = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: () = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _15: usize = rt::zeroed();
    let mut _19: *mut u8 = rt::zeroed();
    _7 = f377_needs_drop();
    _6 = !_7;
    if _6 {
        return ();
    }
    _15 = _0.f1;
    _13 = _0.f0;
    _8 = T84_RefSlice { f0: _13, f1: _15 };
    _4 = f378_len(_8);
    _5 = _2;
    'b0: {
        'l1: loop {
            _9 = _5 < _3;
            if _9 {
                _10 = f188_position(_4, _1, _5);
                _15 = _0.f1;
                _13 = _0.f0;
                _15 = rt::Int::sub(_15, _10);
                _15 = rt::Int::sub(_15, 1usize);
                _19 = _13.cast::<T77_Slot>().wrapping_add(_10).cast::<u8>();
                _11 = _19;
                _12 = f379_clear(_11);
                _5 = rt::Int::add(_5, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `alloc::vec::block::deallocate_if_any<slab::arena::GroupId>`
pub unsafe fn f318_deallocate_if_any(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: bool = rt::zeroed();
    let mut _3: () = rt::zeroed();
    _2 = _1 == 0usize;
    if _2 {
        return ();
    }
    _3 = f380_deallocate(_0, _1);
    return ();
}

/// `core::ops::impl-Drop-for-T::drop<u32>`
pub unsafe fn f319_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `core::result::Result::impl-Drop::drop<u32, core::num::TryFromIntError, impl core::ops::impl-Drop-for-T<u32>, impl core::ops::impl-Drop-for-T<core::num::TryFromIntError>>`
pub unsafe fn f320_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _4: u32 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    _4 = <T33_Result as rt::Enum>::variant(_0);
    match _4 as u32 {
        0 => {
            _1 = _0.wrapping_add(4);
            _5 = f319_drop(_1);
            return ();
        }
        1 => {
            _1 = _0.wrapping_add(1);
            _5 = f211_drop(_1);
            return ();
        }
        _ => {
            rt::unreachable();
        }
    }
    rt::unreachable()
}

/// `alloc::vec::buffer::least_capacity`
pub unsafe fn f321_least_capacity(mut _0: usize) -> usize {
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

/// `core::cmp::impl-usize::max`
pub unsafe fn f322_max(mut _0: usize, mut _1: usize) -> usize {
    let mut _2: usize = rt::zeroed();
    _2 = Ord::max(_0, _1);
    return _2;
}

/// `alloc::vec::buffer::resize_or_abort<alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f323_resize_or_abort(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize, mut _4: usize, mut _5: usize) -> *mut u8 {
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: T85_Result = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: T75_generated_7f443bcd057b90f4 = rt::zeroed();
    let mut _13: u32 = rt::zeroed();
    _7 = f381_resize(_0, _1, _2, _3, _4, _5);
    _13 = rt::Enum::variant_of(&_7);
    match _13 as u32 {
        0 => {
            _8 = rt::field::<_, *mut u8>(&_7, 0, rt::pick(4, 8));
            _6 = _8;
        }
        1 => {
            _9 = f366_out_of_memory();
            rt::unreachable();
        }
        _ => {
            rt::unreachable();
        }
    }
    return _6;
}

/// `alloc::vec::buffer::dangling_address<slab::arena::Group>`
pub unsafe fn f324_dangling_address() -> usize {
    let mut _0: usize = rt::zeroed();
    let mut _1: usize = rt::zeroed();
    let mut _2: bool = rt::zeroed();
    _1 = align_of::<T65_Group>();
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
pub unsafe fn f325_over(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64 = rt::zeroed();
    _2 = rt::Int::div(_0, _1);
    return _2;
}

/// `core::mem::drop<u64, impl core::ops::impl-Drop-for-T<u64>>`
pub unsafe fn f326_drop(mut _0: u64) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _6: () = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<u64>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<u64>().write(_0);
        _2 = _1;
        _6 = f374_drop(_2);
        return ();
    }
    rt::unreachable()
}

/// `core::option::Option::impl-Drop::drop<u64, impl core::ops::impl-Drop-for-T<u64>>`
pub unsafe fn f327_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _4: u32 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    _4 = <T38_Option as rt::Enum>::variant(_0);
    match _4 as u32 {
        0 => {
            return ();
        }
        1 => {
            _1 = _0.wrapping_add(8);
            _5 = f374_drop(_1);
            return ();
        }
        _ => {
            rt::unreachable();
        }
    }
    rt::unreachable()
}

/// `std::collections::vec_deque::ring::previous`
pub unsafe fn f328_previous(mut _0: usize, mut _1: usize) -> usize {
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
pub unsafe fn f329_vacant(mut _0: *mut u8) -> T13_Option {
    let mut _1: T13_Option = rt::zeroed();
    let mut _2: usize = rt::zeroed();
    let mut _3: T13_Option = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: u32 = rt::zeroed();
    let mut _6: T25_Option = rt::zeroed();
    let mut _7: T41_MutSlice = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: bool = rt::zeroed();
    let mut _12: u32 = rt::zeroed();
    let mut _13: T13_Option = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    let mut _15: bool = rt::zeroed();
    let mut _16: usize = rt::zeroed();
    let mut _17: u32 = rt::zeroed();
    let mut _18: T13_Option = rt::zeroed();
    let mut _20: *mut u8 = rt::zeroed();
    let mut _21: T44_Slab = rt::zeroed();
    let mut _22: () = rt::zeroed();
    let mut _23: u32 = rt::zeroed();
    let mut _24: u32 = rt::zeroed();
    let mut _28: u32 = rt::zeroed();
    'b0: {
        'l1: loop {
            'b2: {
                'b3: {
                    _4 = _0.wrapping_add(rt::pick(12, 24));
                    _3 = f176_pop(_4);
                    _28 = rt::Enum::variant_of(&_3);
                    match _28 as u32 {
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
                            _7 = f94_deref_mut(_8);
                            _9 = _5 as usize;
                            _6 = f95_get_mut(_7, _9);
                            _28 = rt::Enum::variant_of(&_6);
                            match _28 as u32 {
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
                                _10.wrapping_add(rt::pick(12, 24)).cast::<usize>().write(0usize);
                                _13 = T13_Option::v1(_5);
                                return _13;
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
    _14 = _0;
    _2 = f90_len(_14);
    _17 = _0.wrapping_add(rt::pick(44, 68)).cast::<u32>().read();
    _16 = _17 as usize;
    _15 = _2 >= _16;
    if _15 {
        _18 = T13_Option::v0();
        return _18;
    }
    _23 = _0.wrapping_add(rt::pick(40, 64)).cast::<u32>().read();
    _21 = f382_new(_23);
    _20 = _0;
    _22 = f383_push(_20, _21);
    _24 = rt::exact!(_2, usize, u32);
    _1 = T13_Option::v1(_24);
    return _1;
}

/// `core::slice::impl-MutSlice-a-T-3::index_mut<slab::store::Slab>`
pub unsafe fn f330_index_mut(mut _0: T41_MutSlice, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    _3 = _0.f0;
    _4 = f384_element(_3, _1);
    _2 = _4;
    return _2;
}

/// `core::slice::from_raw_parts<u8>`
pub unsafe fn f331_from_raw_parts(mut _0: *mut u8, mut _1: usize) -> T1_RefSlice {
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
pub unsafe fn f332_from_raw_parts_mut(mut _0: *mut u8, mut _1: usize) -> T23_MutSlice {
    let mut _2: T23_MutSlice = rt::zeroed();
    let mut _3: T23_MutSlice = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T23_MutSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    _4 = size_of::<[u8; 0]>();
    _6 = _0;
    _5 = T23_MutSlice { f0: _6, f1: _1 };
    _9 = _5.f1;
    _7 = _5.f0;
    _3 = T23_MutSlice { f0: _7, f1: _9 };
    _9 = _3.f1;
    _7 = _3.f0;
    _2 = T23_MutSlice { f0: _7, f1: _9 };
    return _2;
}

/// `alloc::vec::slot<slab::store::Slab>`
pub unsafe fn f333_slot(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T44_Slab>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _2 = _3.with_addr(_4);
    return _2;
}

/// `core::slice::element<slab::cases::Written>`
pub unsafe fn f334_element(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T52_Written>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _8 = _3.with_addr(_4);
    _2 = _8;
    return _2;
}

/// `core::slice::views::empty_mut<core::slot::Slot<u8>>`
pub unsafe fn f335_empty_mut() -> T80_MutSlice {
    let mut _0: T80_MutSlice = rt::zeroed();
    let mut _1: T80_MutSlice = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T80_MutSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    _3 = core::ptr::without_provenance_mut::<u8>(0usize);
    _4 = align_of::<[T87_Slot; 0]>();
    _2 = _3.with_addr(_4);
    _6 = _2;
    _5 = T80_MutSlice { f0: _6, f1: 0usize };
    _9 = _5.f1;
    _7 = _5.f0;
    _1 = T80_MutSlice { f0: _7, f1: _9 };
    _9 = _1.f1;
    _7 = _1.f0;
    _0 = T80_MutSlice { f0: _7, f1: _9 };
    return _0;
}

/// `core::slice::views::empty<u8>`
pub unsafe fn f336_empty() -> T1_RefSlice {
    let mut _0: T1_RefSlice = rt::zeroed();
    let mut _1: T1_RefSlice = rt::zeroed();
    let mut _2: T23_MutSlice = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    _2 = f385_empty_mut();
    _5 = _2.f1;
    _3 = _2.f0;
    _1 = T1_RefSlice { f0: _3, f1: _5 };
    _5 = _1.f1;
    _3 = _1.f0;
    _0 = T1_RefSlice { f0: _3, f1: _5 };
    return _0;
}

/// `core::clone::impl-Clone-for-T::clone_in_bulk<u8>`
pub unsafe fn f337_clone_in_bulk(mut _0: T80_MutSlice, mut _1: T1_RefSlice) -> bool {
    let mut _2: bool = rt::zeroed();
    let mut _4: T80_MutSlice = rt::zeroed();
    let mut _5: T1_RefSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    _8 = _1.f1;
    _6 = _1.f0;
    _5 = T1_RefSlice { f0: _6, f1: _8 };
    _8 = _0.f1;
    _6 = _0.f0;
    _4 = T80_MutSlice { f0: _6, f1: _8 };
    _2 = f386_copy_in_bulk(_4, _5);
    return _2;
}

/// `alloc::vec::gap::apply<alloc::vec::Vec<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>, alloc::vec::editing::impl-Vec-T-A::extend_from_slice::closure-1<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::clone::impl-Clone-for-T<u8>, core::slice::RefSlice<u8>>, impl alloc::vec::editing::impl-Vec-T-A::extend_from_slice::closure-1::FnOnce<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::clone::impl-Clone-for-T<u8>>>`
pub unsafe fn f338_apply(mut _0: T73_closure_1, mut _1: T45_Vec) -> T45_Vec {
    let mut _2: T45_Vec = rt::zeroed();
    let mut _3: T73_closure_1 = rt::zeroed();
    let mut _4: T88_generated_f8fa5e1c5000811a = rt::zeroed();
    _3 = _0;
    _4 = T88_generated_f8fa5e1c5000811a { f0: _1 };
    _2 = f387_call_once(_3, _4);
    return _2;
}

/// `alloc::vec::impl-Vec-T-A::clone_into_spare<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::clone::impl-Clone-for-T<u8>>`
pub unsafe fn f339_clone_into_spare(mut _0: *mut u8, mut _1: T1_RefSlice, mut _2: usize) -> () {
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
    _9 = f388_make_room(_3, _8, _2);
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
                _11 = f389_clone_at(_12, _7);
                _14 = _6;
                _15 = rt::Int::add(_5, _7);
                _13 = f350_slot(_14, _15);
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
pub unsafe fn f340_aborting_caller(mut _0: T53_Location) -> T53_Location {
    let mut _1: T53_Location = rt::zeroed();
    _1 = _0;
    return _1;
}

/// `core::panicking::impl-Location::text`
pub unsafe fn f341_text(mut _0: *mut u8) -> T81_LocationText {
    let mut _1: T81_LocationText = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: T89_generated_5515cc7a453fbe40 = rt::zeroed();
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
    let mut _15: T42_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _16: T1_RefSlice = rt::zeroed();
    let mut _17: T42_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _18: usize = rt::zeroed();
    let mut _19: usize = rt::zeroed();
    let mut _20: u8 = rt::zeroed();
    let mut _21: usize = rt::zeroed();
    let mut _22: T23_MutSlice = rt::zeroed();
    let mut _23: *mut u8 = rt::zeroed();
    let mut _24: *mut u8 = rt::zeroed();
    let mut _25: usize = rt::zeroed();
    let mut _26: T1_RefSlice = rt::zeroed();
    let mut _27: usize = rt::zeroed();
    let mut _28: T23_MutSlice = rt::zeroed();
    let mut _29: *mut u8 = rt::zeroed();
    let mut _30: *mut u8 = rt::zeroed();
    let mut _31: usize = rt::zeroed();
    let mut _32: u64 = rt::zeroed();
    let mut _33: u64 = rt::zeroed();
    let mut _34: usize = rt::zeroed();
    let mut _35: T23_MutSlice = rt::zeroed();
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
        _4 = T89_generated_5515cc7a453fbe40 { f0: _5, f1: 0usize };
        _6 = _4.f0;
        _2.cast::<[u8; 277]>().write(_6);
        _3 = _4.f1;
        'b0: {
            'b1: {
                _45 = <T53_Location as rt::Enum>::variant(_0);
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
                    _12 = f390_bytes_of(_7);
                    _9.cast::<[u8; 256]>().write(_12);
                    _14 = _9;
                    _13 = _14;
                    _44 = 256usize;
                    _10 = T1_RefSlice { f0: _13, f1: _44 };
                    _17 = f100_split_at(_10, 1usize);
                    _16 = _17.f1;
                    _19 = 0usize;
                    _48 = _9.wrapping_add(_19);
                    _20 = _48.read();
                    _18 = _20 as usize;
                    _15 = f100_split_at(_16, _18);
                    _11 = _15.f0;
                    _24 = _2;
                    _23 = _24;
                    _44 = 277usize;
                    _22 = T23_MutSlice { f0: _23, f1: _44 };
                    _25 = _3;
                    _44 = _11.f1;
                    _42 = _11.f0;
                    _26 = T1_RefSlice { f0: _42, f1: _44 };
                    _21 = f391_append(_22, _25, _26);
                    _3 = _21;
                    _30 = _2;
                    _29 = _30;
                    _44 = 277usize;
                    _28 = T23_MutSlice { f0: _29, f1: _44 };
                    _31 = _3;
                    _33 = rt::Int::shr(_8, 32i32 as u64);
                    _32 = rt::Int::add(_33, 1u64);
                    _27 = f392_append_number(_28, _31, _32);
                    _3 = _27;
                    _37 = _2;
                    _36 = _37;
                    _44 = 277usize;
                    _35 = T23_MutSlice { f0: _36, f1: _44 };
                    _38 = _3;
                    _40 = _8 & 4294967295u64;
                    _39 = rt::Int::add(_40, 1u64);
                    _34 = f392_append_number(_35, _38, _39);
                    _3 = _34;
                }
                break 'b0;
            }
        }
        _41 = _2.cast::<[u8; 277]>().read();
        _1 = T81_LocationText { f0: _41, f1: _3 };
    }
    return _1;
}

/// `core::panicking::impl-LocationText::as_bytes`
pub unsafe fn f342_as_bytes(mut _0: *mut u8) -> T1_RefSlice {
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
    let mut _14: T42_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _15: T1_RefSlice = rt::zeroed();
    let mut _16: *mut u8 = rt::zeroed();
    let mut _18: usize = rt::zeroed();
    _5 = _0.wrapping_add(rt::pick(4, 8));
    _4 = _5;
    _18 = 277usize;
    _3 = T1_RefSlice { f0: _4, f1: _18 };
    _8 = _0.cast::<usize>().read();
    _9 = f93_len(_3);
    _7 = _8 <= _9;
    if _7 {
        {
            let mut storage = core::mem::MaybeUninit::<T42_generated_5515cc7a453fbe40>::uninit();
            _11 = (&raw mut storage).cast::<u8>();
            _12 = _3;
            _13 = _0.cast::<usize>().read();
            _14 = f100_split_at(_12, _13);
            _11.cast::<T42_generated_5515cc7a453fbe40>().write(_14);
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
pub unsafe fn f343_abort_at(mut _0: T74_RefStr, mut _1: T1_RefSlice) -> T75_generated_7f443bcd057b90f4 {
    let mut _2: T75_generated_7f443bcd057b90f4 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T1_RefSlice = rt::zeroed();
    let mut _6: [u8; 1024] = rt::zeroed();
    let mut _7: T23_MutSlice = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: T1_RefSlice = rt::zeroed();
    let mut _11: T1_RefSlice = rt::zeroed();
    let mut _12: T74_RefStr = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _14: T1_RefSlice = rt::zeroed();
    let mut _15: bool = rt::zeroed();
    let mut _16: usize = rt::zeroed();
    let mut _17: usize = rt::zeroed();
    let mut _18: T23_MutSlice = rt::zeroed();
    let mut _19: *mut u8 = rt::zeroed();
    let mut _20: *mut u8 = rt::zeroed();
    let mut _21: usize = rt::zeroed();
    let mut _22: T1_RefSlice = rt::zeroed();
    let mut _23: T1_RefSlice = rt::zeroed();
    let mut _24: T74_RefStr = rt::zeroed();
    let mut _25: *mut u8 = rt::zeroed();
    let mut _26: T1_RefSlice = rt::zeroed();
    let mut _27: usize = rt::zeroed();
    let mut _28: T23_MutSlice = rt::zeroed();
    let mut _29: *mut u8 = rt::zeroed();
    let mut _30: *mut u8 = rt::zeroed();
    let mut _31: usize = rt::zeroed();
    let mut _32: T1_RefSlice = rt::zeroed();
    let mut _33: T1_RefSlice = rt::zeroed();
    let mut _34: T74_RefStr = rt::zeroed();
    let mut _35: *mut u8 = rt::zeroed();
    let mut _36: T1_RefSlice = rt::zeroed();
    let mut _37: usize = rt::zeroed();
    let mut _38: T23_MutSlice = rt::zeroed();
    let mut _39: *mut u8 = rt::zeroed();
    let mut _40: *mut u8 = rt::zeroed();
    let mut _41: usize = rt::zeroed();
    let mut _42: T1_RefSlice = rt::zeroed();
    let mut _43: usize = rt::zeroed();
    let mut _44: T23_MutSlice = rt::zeroed();
    let mut _45: *mut u8 = rt::zeroed();
    let mut _46: *mut u8 = rt::zeroed();
    let mut _47: usize = rt::zeroed();
    let mut _48: T1_RefSlice = rt::zeroed();
    let mut _49: T1_RefSlice = rt::zeroed();
    let mut _50: T74_RefStr = rt::zeroed();
    let mut _51: *mut u8 = rt::zeroed();
    let mut _52: T1_RefSlice = rt::zeroed();
    let mut _53: usize = rt::zeroed();
    let mut _54: T23_MutSlice = rt::zeroed();
    let mut _55: *mut u8 = rt::zeroed();
    let mut _56: *mut u8 = rt::zeroed();
    let mut _57: usize = rt::zeroed();
    let mut _58: T1_RefSlice = rt::zeroed();
    let mut _59: T1_RefSlice = rt::zeroed();
    let mut _60: usize = rt::zeroed();
    let mut _61: T23_MutSlice = rt::zeroed();
    let mut _62: *mut u8 = rt::zeroed();
    let mut _63: *mut u8 = rt::zeroed();
    let mut _64: usize = rt::zeroed();
    let mut _65: T1_RefSlice = rt::zeroed();
    let mut _66: T1_RefSlice = rt::zeroed();
    let mut _67: T74_RefStr = rt::zeroed();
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
    let mut _78: T75_generated_7f443bcd057b90f4 = rt::zeroed();
    let mut _79: T42_generated_5515cc7a453fbe40 = rt::zeroed();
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
        _7 = T23_MutSlice { f0: _8, f1: _82 };
        _13 = S3_string_0.get();
        _82 = 8usize;
        _14 = T1_RefSlice { f0: _13, f1: _82 };
        _12 = T74_RefStr { f0: _14 };
        _11 = f393_as_bytes(_12);
        _82 = _11.f1;
        _80 = _11.f0;
        _10 = T1_RefSlice { f0: _80, f1: _82 };
        _4 = f391_append(_7, 0usize, _10);
        _16 = f93_len(_1);
        _15 = _16 == 0usize;
        if _15 {
            _20 = _3;
            _19 = _20;
            _82 = 1024usize;
            _18 = T23_MutSlice { f0: _19, f1: _82 };
            _21 = _4;
            _25 = S4_string_1.get();
            _82 = 2usize;
            _26 = T1_RefSlice { f0: _25, f1: _82 };
            _24 = T74_RefStr { f0: _26 };
            _23 = f393_as_bytes(_24);
            _82 = _23.f1;
            _80 = _23.f0;
            _22 = T1_RefSlice { f0: _80, f1: _82 };
            _17 = f391_append(_18, _21, _22);
            _4 = _17;
        } else {
            _30 = _3;
            _29 = _30;
            _82 = 1024usize;
            _28 = T23_MutSlice { f0: _29, f1: _82 };
            _31 = _4;
            _35 = S5_string_2.get();
            _82 = 4usize;
            _36 = T1_RefSlice { f0: _35, f1: _82 };
            _34 = T74_RefStr { f0: _36 };
            _33 = f393_as_bytes(_34);
            _82 = _33.f1;
            _80 = _33.f0;
            _32 = T1_RefSlice { f0: _80, f1: _82 };
            _27 = f391_append(_28, _31, _32);
            _4 = _27;
            _40 = _3;
            _39 = _40;
            _82 = 1024usize;
            _38 = T23_MutSlice { f0: _39, f1: _82 };
            _41 = _4;
            _82 = _1.f1;
            _80 = _1.f0;
            _42 = T1_RefSlice { f0: _80, f1: _82 };
            _37 = f391_append(_38, _41, _42);
            _4 = _37;
            _46 = _3;
            _45 = _46;
            _82 = 1024usize;
            _44 = T23_MutSlice { f0: _45, f1: _82 };
            _47 = _4;
            _51 = S6_string_3.get();
            _82 = 2usize;
            _52 = T1_RefSlice { f0: _51, f1: _82 };
            _50 = T74_RefStr { f0: _52 };
            _49 = f393_as_bytes(_50);
            _82 = _49.f1;
            _80 = _49.f0;
            _48 = T1_RefSlice { f0: _80, f1: _82 };
            _43 = f391_append(_44, _47, _48);
            _4 = _43;
        }
        _56 = _3;
        _55 = _56;
        _82 = 1024usize;
        _54 = T23_MutSlice { f0: _55, f1: _82 };
        _57 = _4;
        _59 = f393_as_bytes(_0);
        _82 = _59.f1;
        _80 = _59.f0;
        _58 = T1_RefSlice { f0: _80, f1: _82 };
        _53 = f391_append(_54, _57, _58);
        _4 = _53;
        _63 = _3;
        _62 = _63;
        _82 = 1024usize;
        _61 = T23_MutSlice { f0: _62, f1: _82 };
        _64 = _4;
        _68 = S7_string_4.get();
        _82 = 1usize;
        _69 = T1_RefSlice { f0: _68, f1: _82 };
        _67 = T74_RefStr { f0: _69 };
        _66 = f393_as_bytes(_67);
        _82 = _66.f1;
        _80 = _66.f0;
        _65 = T1_RefSlice { f0: _80, f1: _82 };
        _60 = f391_append(_61, _64, _65);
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
                _75 = f93_len(_5);
                _73 = _74 <= _75;
                if _73 {
                } else {
                    break 'b1;
                }
                {
                    let mut storage = core::mem::MaybeUninit::<T42_generated_5515cc7a453fbe40>::uninit();
                    _77 = (&raw mut storage).cast::<u8>();
                    _79 = f100_split_at(_5, _4);
                    _77.cast::<T42_generated_5515cc7a453fbe40>().write(_79);
                    _82 = _77.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
                    _80 = _77.cast::<*mut u8>().read();
                    _76 = T1_RefSlice { f0: _80, f1: _82 };
                    _78 = f394_report(_76);
                }
                rt::unreachable();
            }
        }
        _2 = f395_abort();
    }
    return _2;
}

/// `core::iter::step::integers::impl-Step-for-u32::is_before`
pub unsafe fn f344_is_before(mut _0: u32, mut _1: u32) -> bool {
    let mut _2: bool = rt::zeroed();
    _2 = _0 < _1;
    return _2;
}

/// `core::iter::step::integers::impl-Step-for-u32::successor`
pub unsafe fn f345_successor(mut _0: u32, mut _1: u32) -> T13_Option {
    let mut _2: T13_Option = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: u32 = rt::zeroed();
    _3 = _0 < _1;
    if _3 {
        _4 = rt::Int::add(_0, 1u32);
        _2 = T13_Option::v1(_4);
    } else {
        _2 = T13_Option::v0();
    }
    return _2;
}

/// `core::ops::Drop::drops_nothing<slab::cases::Written, impl slab::cases::Written::impl-Drop>`
pub unsafe fn f346_drops_nothing() -> bool {
    let mut _0: bool = rt::zeroed();
    _0 = false;
    return _0;
}

/// `alloc::alloc::impl-Allocator-for-Global::deallocate`
pub unsafe fn f347_deallocate(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> () {
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: () = rt::zeroed();
    _5 = S8_LEDGER.get();
    _4 = _5;
    _6 = f396_give_back(_1, _2, _3);
    return ();
}

/// `core::slice::element<slab::cases::Held>`
pub unsafe fn f348_element(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T60_Held>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _8 = _3.with_addr(_4);
    _2 = _8;
    return _2;
}

/// `core::ops::impl-Drop-for-T::drops_nothing<u8>`
pub unsafe fn f349_drops_nothing() -> bool {
    let mut _0: bool = rt::zeroed();
    _0 = true;
    return _0;
}

/// `alloc::vec::slot<u8>`
pub unsafe fn f350_slot(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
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
pub unsafe fn f351_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `core::cmp::scalars::impl-PartialEq-for-u8::eq_in_bulk`
pub unsafe fn f352_eq_in_bulk(mut _0: T1_RefSlice, mut _1: T1_RefSlice) -> T82_Result {
    let mut _2: T82_Result = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: T1_RefSlice = rt::zeroed();
    let mut _5: T1_RefSlice = rt::zeroed();
    let mut _6: T82_Result = rt::zeroed();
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
    _3 = f397_are_long(_4, _5);
    if _3 {
        _14 = _0.f1;
        _12 = _0.f0;
        _7 = T1_RefSlice { f0: _12, f1: _14 };
        _14 = _1.f1;
        _12 = _1.f0;
        _8 = T1_RefSlice { f0: _12, f1: _14 };
        _6 = f398_eq_by_blocks(_7, _8);
        return _6;
    }
    _14 = _0.f1;
    _12 = _0.f0;
    _10 = T1_RefSlice { f0: _12, f1: _14 };
    _14 = _1.f1;
    _12 = _1.f0;
    _11 = T1_RefSlice { f0: _12, f1: _14 };
    _9 = f399_are_equal(_10, _11);
    _2 = T82_Result::v0(_9);
    return _2;
}

/// `core::cmp::scalars::impl-PartialEq-for-u8::eq`
pub unsafe fn f353_eq(mut _0: *mut u8, mut _1: *mut u8) -> bool {
    let mut _2: bool = rt::zeroed();
    let mut _3: u8 = rt::zeroed();
    let mut _4: u8 = rt::zeroed();
    _3 = _0.read();
    _4 = _1.read();
    _2 = _3 == _4;
    return _2;
}

/// `core::ops::Drop::drops_nothing<slab::cases::Held, impl slab::cases::Held::impl-Drop>`
pub unsafe fn f354_drops_nothing() -> bool {
    let mut _0: bool = rt::zeroed();
    _0 = false;
    return _0;
}

/// `slab::cases::Held::impl-Drop::drop`
pub unsafe fn f355_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    _1 = _0.wrapping_add(rt::pick(12, 16));
    _5 = f146_drop(_1);
    return ();
}

/// `alloc::vec::impl-Vec-T-A-2::truncate<slab::arena::Group, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl slab::arena::Group::impl-Drop>`
pub unsafe fn f356_truncate(mut _0: *mut u8, mut _1: usize) -> () {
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
    _3 = f400_drops_nothing();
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
                _12 = f299_slot(_5, _6);
                _14 = _12;
                _13 = f180_drop(_14);
                _6 = rt::Int::add(_6, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `alloc::vec::buffer::deallocate_in<slab::arena::Group, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f357_deallocate_in(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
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
    _5 = size_of::<T65_Group>();
    _3 = rt::Int::mul(_2, _5);
    _6 = _1;
    _7 = align_of::<T65_Group>();
    _8 = f347_deallocate(_0, _6, _3, _7);
    return ();
}

/// `core::ops::Drop::drops_nothing<slab::cache::Track, impl slab::cache::Track::impl-Drop>`
pub unsafe fn f358_drops_nothing() -> bool {
    let mut _0: bool = rt::zeroed();
    _0 = false;
    return _0;
}

/// `slab::cache::Track::impl-Drop::drop`
pub unsafe fn f359_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    _1 = _0.wrapping_add(32);
    _5 = f64_drop(_1);
    return ();
}

/// `core::ops::Drop::drops_nothing<slab::store::Slab, impl slab::store::Slab::impl-Drop>`
pub unsafe fn f360_drops_nothing() -> bool {
    let mut _0: bool = rt::zeroed();
    _0 = false;
    return _0;
}

/// `core::ops::impl-Drop-for-T::drops_nothing<u32>`
pub unsafe fn f361_drops_nothing() -> bool {
    let mut _0: bool = rt::zeroed();
    _0 = true;
    return _0;
}

/// `core::slice::impl-RefSlice-a-T-3::len<slab::arena::Group>`
pub unsafe fn f362_len(mut _0: T70_RefSlice) -> usize {
    let mut _1: usize = rt::zeroed();
    _1 = _0.f1;
    return _1;
}

/// `core::slice::impl-MutSlice-a-T-3::index_mut<slab::arena::Group>`
pub unsafe fn f363_index_mut(mut _0: T64_MutSlice, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    _3 = _0.f0;
    _4 = f401_element(_3, _1);
    _2 = _4;
    return _2;
}

/// `core::slice::element<slab::cache::Track>`
pub unsafe fn f364_element(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T37_Track>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _8 = _3.with_addr(_4);
    _2 = _8;
    return _2;
}

/// `core::num::unsigned::arithmetic::impl-usize::checked_add`
pub unsafe fn f365_checked_add(mut _0: usize, mut _1: usize) -> T83_Option {
    let mut _2: T83_Option = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    _4 = !_0;
    _3 = _1 > _4;
    if _3 {
        _2 = T83_Option::v0();
    } else {
        _5 = rt::Int::add(_0, _1);
        _2 = T83_Option::v1(_5);
    }
    return _2;
}

/// `alloc::alloc::out_of_memory`
pub unsafe fn f366_out_of_memory() -> T75_generated_7f443bcd057b90f4 {
    let mut _0: T75_generated_7f443bcd057b90f4 = rt::zeroed();
    rt::abort();
    return _0;
}

/// `core::mem::size_of<slab::arena::GroupId>`
pub unsafe fn f367_size_of() -> usize {
    let mut _0: usize = rt::zeroed();
    _0 = size_of::<T0_GroupId>();
    return _0;
}

/// `std::collections::vec_deque::capacity::next_capacity`
pub unsafe fn f368_next_capacity(mut _0: usize, mut _1: usize, mut _2: usize) -> usize {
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
    _8 = f402_saturating_add(_0, _0);
    _7 = f322_max(_1, _8);
    _3 = f322_max(_7, _4);
    return _3;
}

/// `alloc::vec::block::impl-Slots-T-2::with_capacity<slab::arena::GroupId>`
pub unsafe fn f369_with_capacity(mut _0: usize) -> T32_Slots {
    let mut _1: T32_Slots = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    _2 = f403_allocate(_0);
    _3 = size_of::<T77_Slot>();
    _4 = _2;
    _1 = T32_Slots { f0: _4, f1: _0 };
    return _1;
}

/// `std::collections::vec_deque::capacity::move_to<slab::arena::GroupId>`
pub unsafe fn f370_move_to(mut _0: T32_Slots, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> () {
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: T78_MutSlice = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _9: T78_MutSlice = rt::zeroed();
    let mut _10: T78_MutSlice = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: T78_MutSlice = rt::zeroed();
    let mut _13: T32_Slots = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    let mut _16: usize = rt::zeroed();
    let mut _18: () = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T32_Slots>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _4.cast::<T32_Slots>().write(_0);
        _7 = _4;
        _6 = f304_as_mut_slice(_7);
        _11 = _1;
        _10 = f304_as_mut_slice(_11);
        _16 = _10.f1;
        _14 = _10.f0;
        _12 = T78_MutSlice { f0: _14, f1: _16 };
        _16 = _6.f1;
        _14 = _6.f0;
        _9 = T78_MutSlice { f0: _14, f1: _16 };
        _5 = f404_move_in(_9, 0usize, 0usize, _12, _2, _3);
        _13 = _4.cast::<T32_Slots>().read();
        _14 = _1;
        _18 = f203_drop(_14);
        _14.cast::<T32_Slots>().write(_13);
        return ();
    }
    rt::unreachable()
}

/// `core::slice::from_raw_parts_mut<core::slot::Slot<slab::arena::GroupId>>`
pub unsafe fn f371_from_raw_parts_mut(mut _0: *mut u8, mut _1: usize) -> T78_MutSlice {
    let mut _2: T78_MutSlice = rt::zeroed();
    let mut _3: T78_MutSlice = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T78_MutSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    _4 = size_of::<[T77_Slot; 0]>();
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

/// `alloc::vec::block::impl-Slots-T::at<slab::arena::GroupId>`
pub unsafe fn f372_at(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: T84_RefSlice = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    _4 = f405_as_slice(_0);
    _5 = _1;
    _8 = _4.f1;
    _6 = _4.f0;
    _8 = rt::Int::sub(_8, _5);
    _8 = rt::Int::sub(_8, 1usize);
    _12 = _6.cast::<T77_Slot>().wrapping_add(_5).cast::<u8>();
    _3 = _12;
    _2 = f406_get(_3);
    return _2;
}

/// `core::num::overflow::impl-Overflow-for-u128::overflow`
pub unsafe fn f373_overflow(mut _0: u128) -> T34_TryFromIntError {
    let mut _1: T34_TryFromIntError = rt::zeroed();
    let mut _2: T35_IntErrorKind = rt::zeroed();
    _2 = T35_IntErrorKind::v2();
    _1 = T34_TryFromIntError { f0: _2 };
    return _1;
}

/// `core::ops::impl-Drop-for-T::drop<u64>`
pub unsafe fn f374_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `core::result::Result::impl-Drop::drop<u64, core::num::TryFromIntError, impl core::ops::impl-Drop-for-T<u64>, impl core::ops::impl-Drop-for-T<core::num::TryFromIntError>>`
pub unsafe fn f375_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _4: u32 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    _4 = <T79_Result as rt::Enum>::variant(_0);
    match _4 as u32 {
        0 => {
            _1 = _0.wrapping_add(8);
            _5 = f374_drop(_1);
            return ();
        }
        1 => {
            _1 = _0.wrapping_add(1);
            _5 = f211_drop(_1);
            return ();
        }
        _ => {
            rt::unreachable();
        }
    }
    rt::unreachable()
}

/// `core::ops::Drop::drops_nothing<slab::store::SliceRef, impl slab::store::SliceRef::impl-Drop>`
pub unsafe fn f376_drops_nothing() -> bool {
    let mut _0: bool = rt::zeroed();
    _0 = false;
    return _0;
}

/// `core::mem::needs_drop<slab::arena::GroupId, impl core::ops::impl-Drop-for-T<slab::arena::GroupId>>`
pub unsafe fn f377_needs_drop() -> bool {
    let mut _0: bool = rt::zeroed();
    let mut _1: bool = rt::zeroed();
    _1 = f407_drops_nothing();
    _0 = !_1;
    return _0;
}

/// `core::slice::impl-RefSlice-a-T-3::len<core::slot::Slot<slab::arena::GroupId>>`
pub unsafe fn f378_len(mut _0: T84_RefSlice) -> usize {
    let mut _1: usize = rt::zeroed();
    _1 = _0.f1;
    return _1;
}

/// `core::slot::impl-Slot-T-2::clear<slab::arena::GroupId, impl core::ops::impl-Drop-for-T<slab::arena::GroupId>>`
pub unsafe fn f379_clear(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: () = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    _1 = _0;
    _3 = _1;
    _2 = f408_drop(_3);
    return ();
}

/// `alloc::alloc::deallocate<slab::arena::GroupId>`
pub unsafe fn f380_deallocate(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: usize = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: () = rt::zeroed();
    _3 = size_of::<T0_GroupId>();
    _2 = rt::Int::mul(_1, _3);
    _4 = _0;
    _5 = align_of::<T0_GroupId>();
    _6 = f409_deallocate_bytes(_4, _2, _5);
    return ();
}

/// `alloc::vec::buffer::resize<alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f381_resize(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize, mut _4: usize, mut _5: usize) -> T85_Result {
    let mut _6: T85_Result = rt::zeroed();
    let mut _7: bool = rt::zeroed();
    let mut _8: bool = rt::zeroed();
    let mut _9: bool = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: bool = rt::zeroed();
    let mut _13: T85_Result = rt::zeroed();
    let mut _14: T86_AllocError = rt::zeroed();
    let mut _15: bool = rt::zeroed();
    let mut _16: bool = rt::zeroed();
    let mut _17: usize = rt::zeroed();
    let mut _18: T85_Result = rt::zeroed();
    let mut _19: T86_AllocError = rt::zeroed();
    let mut _20: bool = rt::zeroed();
    let mut _21: T85_Result = rt::zeroed();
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
            _14 = T86_AllocError {  };
            _13 = T85_Result::v1(_14);
            return _13;
        }
        _15 = _4 != 0usize;
        if _15 {
            _17 = rt::Int::div(_10, _4);
            _16 = _3 > _17;
            if _16 {
                _19 = T86_AllocError {  };
                _18 = T85_Result::v1(_19);
                return _18;
            }
        }
    }
    _20 = _2 == 0usize;
    if _20 {
        _22 = rt::Int::mul(_3, _4);
        _21 = f410_allocate(_0, _22, _5);
        return _21;
    }
    _23 = rt::Int::mul(_2, _4);
    _24 = rt::Int::mul(_3, _4);
    _6 = f411_reallocate(_0, _1, _23, _24, _5);
    return _6;
}

/// `slab::store::impl-Slab::new`
pub unsafe fn f382_new(mut _0: u32) -> T44_Slab {
    let mut _1: T44_Slab = rt::zeroed();
    let mut _2: T45_Vec = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    _3 = _0 as usize;
    _2 = f412_zeroed(_3);
    _1 = T44_Slab { f0: _2, f1: 0usize, f2: 0u32 };
    return _1;
}

/// `alloc::vec::impl-Vec-T-A::push<slab::store::Slab, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f383_push(mut _0: *mut u8, mut _1: T44_Slab) -> () {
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
        _8 = size_of::<T44_Slab>();
        _7 = f206_doubled(_4, _8);
        _10 = _0.wrapping_add(rt::pick(12, 24));
        _11 = _2.cast::<*mut u8>().read();
        _9 = f413_grow_to(_10, _11, _4, _7);
        _2.cast::<*mut u8>().write(_9);
        _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().write(_7);
    }
    _13 = _2.cast::<*mut u8>().read();
    _12 = f333_slot(_13, _4);
    _12.cast::<T44_Slab>().write(_1);
    _14 = ();
    _15 = rt::Int::add(_4, 1usize);
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_15);
    return ();
}

/// `core::slice::element<slab::store::Slab>`
pub unsafe fn f384_element(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T44_Slab>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _8 = _3.with_addr(_4);
    _2 = _8;
    return _2;
}

/// `core::slice::views::empty_mut<u8>`
pub unsafe fn f385_empty_mut() -> T23_MutSlice {
    let mut _0: T23_MutSlice = rt::zeroed();
    let mut _1: T23_MutSlice = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T23_MutSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    _3 = core::ptr::without_provenance_mut::<u8>(0usize);
    _4 = align_of::<[u8; 0]>();
    _2 = _3.with_addr(_4);
    _6 = _2;
    _5 = T23_MutSlice { f0: _6, f1: 0usize };
    _9 = _5.f1;
    _7 = _5.f0;
    _1 = T23_MutSlice { f0: _7, f1: _9 };
    _9 = _1.f1;
    _7 = _1.f0;
    _0 = T23_MutSlice { f0: _7, f1: _9 };
    return _0;
}

/// `core::clone::copy_in_bulk<u8>`
pub unsafe fn f386_copy_in_bulk(mut _0: T80_MutSlice, mut _1: T1_RefSlice) -> bool {
    let mut _2: bool = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T90_RefSlice = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: bool = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _10: T80_MutSlice = rt::zeroed();
    let mut _11: T1_RefSlice = rt::zeroed();
    let mut _12: () = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _15: usize = rt::zeroed();
    _15 = _0.f1;
    _13 = _0.f0;
    _5 = T90_RefSlice { f0: _13, f1: _15 };
    _4 = f414_len(_5);
    _6 = f93_len(_1);
    _3 = _4 != _6;
    if _3 {
        return false;
    }
    _8 = f93_len(_1);
    _7 = _8 == 0usize;
    if _7 {
        return true;
    }
    _15 = _1.f1;
    _13 = _1.f0;
    _11 = T1_RefSlice { f0: _13, f1: _15 };
    _15 = _0.f1;
    _13 = _0.f0;
    _10 = T80_MutSlice { f0: _13, f1: _15 };
    _12 = f415_copy_from(_10, _11);
    _2 = true;
    return _2;
}

/// `alloc::vec::editing::impl-Vec-T-A::extend_from_slice::closure-1::FnOnce::call_once<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::clone::impl-Clone-for-T<u8>>`
pub unsafe fn f387_call_once(mut _0: T73_closure_1, mut _1: T88_generated_f8fa5e1c5000811a) -> T45_Vec {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: T45_Vec = rt::zeroed();
    let mut _4: T45_Vec = rt::zeroed();
    let mut _5: T45_Vec = rt::zeroed();
    let mut _6: T1_RefSlice = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T73_closure_1>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<T73_closure_1>().write(_0);
        _3 = _1.f0;
        _5 = _3;
        _9 = _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
        _7 = _2.cast::<*mut u8>().read();
        _6 = T1_RefSlice { f0: _7, f1: _9 };
        _4 = f416_with_clones(_5, _6);
        return _4;
    }
    rt::unreachable()
}

/// `alloc::vec::buffer::make_room<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f388_make_room(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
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
        _7 = f417_larger_capacity(_3, _4, _2, _8);
        _10 = _0.cast::<*mut u8>().read();
        _9 = f418_grow_to(_1, _10, _4, _7);
        _0.cast::<*mut u8>().write(_9);
        _0.wrapping_add(rt::pick(4, 8)).cast::<usize>().write(_7);
    }
    return ();
}

/// `alloc::vec::clone_at<u8, impl core::clone::impl-Clone-for-T<u8>>`
pub unsafe fn f389_clone_at(mut _0: T1_RefSlice, mut _1: usize) -> u8 {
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
    _2 = f419_clone(_3);
    return _2;
}

/// `core::panicking::bytes_of`
pub unsafe fn f390_bytes_of(mut _0: *mut u8) -> [u8; 256] {
    let mut _1: [u8; 256] = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T91_generated_2ddfb47c19085556 = rt::zeroed();
    let mut _6: [u8; 256] = rt::zeroed();
    let mut _7: [u8; 256] = rt::zeroed();
    let mut _8: bool = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: T23_MutSlice = rt::zeroed();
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
        _5 = T91_generated_2ddfb47c19085556 { f0: _6, f1: 0usize, f2: 0usize };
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
                        _10 = T23_MutSlice { f0: _11, f1: _23 };
                        _13 = _3;
                        _18 = _4;
                        _27 = _0.cast::<u64>().wrapping_add(_18).cast::<u8>();
                        _19 = _27.cast::<u64>().read();
                        _20 = f420_to_le_bytes(_19);
                        _17.cast::<[u8; 8]>().write(_20);
                        _16 = _17;
                        _15 = _16;
                        _23 = 8usize;
                        _14 = T1_RefSlice { f0: _15, f1: _23 };
                        _9 = f391_append(_10, _13, _14);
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
pub unsafe fn f391_append(mut _0: T23_MutSlice, mut _1: usize, mut _2: T1_RefSlice) -> usize {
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
                    _8 = f93_len(_2);
                    _5 = _7 < _8;
                    if _5 {
                    } else {
                        break 'b3;
                    }
                    _9 = _1;
                    _17 = _0.f1;
                    _15 = _0.f0;
                    _11 = T1_RefSlice { f0: _15, f1: _17 };
                    _10 = f93_len(_11);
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
pub unsafe fn f392_append_number(mut _0: T23_MutSlice, mut _1: usize, mut _2: u64) -> usize {
    let mut _3: usize = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: T1_RefSlice = rt::zeroed();
    let mut _7: T92_generated_5515cc7a453fbe40 = rt::zeroed();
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
    let mut _20: T23_MutSlice = rt::zeroed();
    let mut _21: T1_RefSlice = rt::zeroed();
    let mut _22: *mut u8 = rt::zeroed();
    let mut _23: T1_RefSlice = rt::zeroed();
    let mut _24: usize = rt::zeroed();
    let mut _25: T42_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _26: *mut u8 = rt::zeroed();
    let mut _28: usize = rt::zeroed();
    let mut _32: *mut u8 = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<[u8; 11]>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _8 = [58u8; 11];
        _7 = T92_generated_5515cc7a453fbe40 { f0: _8, f1: 11usize };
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
            let mut storage = core::mem::MaybeUninit::<T42_generated_5515cc7a453fbe40>::uninit();
            _22 = (&raw mut storage).cast::<u8>();
            _23 = _6;
            _24 = rt::Int::sub(_5, 1usize);
            _25 = f100_split_at(_23, _24);
            _22.cast::<T42_generated_5515cc7a453fbe40>().write(_25);
            _28 = _22.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
            _26 = _22.wrapping_add(rt::pick(8, 16)).cast::<*mut u8>().read();
            _21 = T1_RefSlice { f0: _26, f1: _28 };
            _28 = _0.f1;
            _26 = _0.f0;
            _20 = T23_MutSlice { f0: _26, f1: _28 };
            _3 = f391_append(_20, _1, _21);
        }
    }
    return _3;
}

/// `core::panicking::abort_at::string-0`
pub static S3_string_0: rt::Static<[u8; 8]> = rt::Static::new(unsafe { *b"panicked" });

/// `core::str::impl-RefStr-a::as_bytes`
pub unsafe fn f393_as_bytes(mut _0: T74_RefStr) -> T1_RefSlice {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: T1_RefSlice = rt::zeroed();
    let mut _3: T1_RefSlice = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T74_RefStr>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<T74_RefStr>().write(_0);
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
pub static S4_string_1: rt::Static<[u8; 2]> = rt::Static::new(unsafe { *b": " });

/// `core::panicking::abort_at::string-2`
pub static S5_string_2: rt::Static<[u8; 4]> = rt::Static::new(unsafe { *b" at " });

/// `core::panicking::abort_at::string-3`
pub static S6_string_3: rt::Static<[u8; 2]> = rt::Static::new(unsafe { *b":\n" });

/// `core::panicking::abort_at::string-4`
pub static S7_string_4: rt::Static<[u8; 1]> = rt::Static::new(unsafe { *b"\n" });

/// `core::panicking::report`
pub unsafe fn f394_report(mut _0: T1_RefSlice) -> T75_generated_7f443bcd057b90f4 {
    let mut _1: T75_generated_7f443bcd057b90f4 = rt::zeroed();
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
pub unsafe fn f395_abort() -> T75_generated_7f443bcd057b90f4 {
    let mut _0: T75_generated_7f443bcd057b90f4 = rt::zeroed();
    rt::abort();
    return _0;
}

/// `alloc::alloc::LEDGER`
pub static S8_LEDGER: rt::Static<T93_Ledger> = rt::Static::new(unsafe { T93_Ledger { f0: 0u8 } });

/// `alloc::alloc::give_back`
pub unsafe fn f396_give_back(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> () {
    let mut _3: bool = rt::zeroed();
    let mut _4: () = rt::zeroed();
    _3 = _1 == 0usize;
    if _3 {
        return ();
    }
    _4 = f421_extern_deallocate(_0, _1, _2);
    return ();
}

/// `core::cmp::scalars::are_long`
pub unsafe fn f397_are_long(mut _0: T1_RefSlice, mut _1: T1_RefSlice) -> bool {
    let mut _2: bool = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    'b0: {
        'b1: {
            _5 = f93_len(_0);
            _3 = 256usize <= _5;
            if _3 {
            } else {
                break 'b1;
            }
            _6 = f93_len(_1);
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
pub unsafe fn f398_eq_by_blocks(mut _0: T1_RefSlice, mut _1: T1_RefSlice) -> T82_Result {
    let mut _2: T82_Result = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: T82_Result = rt::zeroed();
    let mut _9: bool = rt::zeroed();
    let mut _10: T1_RefSlice = rt::zeroed();
    let mut _11: T1_RefSlice = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _14: usize = rt::zeroed();
    'b0: {
        'b1: {
            'b2: {
                'b3: {
                    _5 = f93_len(_0);
                    _3 = _5 < 16usize;
                    if _3 {
                    } else {
                        break 'b3;
                    }
                    break 'b2;
                }
                _6 = f93_len(_0);
                _7 = f93_len(_1);
                _4 = _6 != _7;
                if _4 {
                } else {
                    break 'b1;
                }
            }
            _8 = T82_Result::v1(true);
            return _8;
        }
    }
    _14 = _0.f1;
    _12 = _0.f0;
    _10 = T1_RefSlice { f0: _12, f1: _14 };
    _14 = _1.f1;
    _12 = _1.f0;
    _11 = T1_RefSlice { f0: _12, f1: _14 };
    _9 = f422_are_equal(_10, _11);
    _2 = T82_Result::v0(_9);
    return _2;
}

/// `core::slice::comparing::are_equal`
pub unsafe fn f399_are_equal(mut _0: T1_RefSlice, mut _1: T1_RefSlice) -> bool {
    let mut _2: bool = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: i8 = rt::zeroed();
    let mut _7: T1_RefSlice = rt::zeroed();
    let mut _8: T1_RefSlice = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    _3 = f93_len(_0);
    _5 = f93_len(_1);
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
    _6 = f423_compare_starts(_7, _8, _3);
    _2 = _6 == 0i8;
    return _2;
}

/// `core::ops::Drop::drops_nothing<slab::arena::Group, impl slab::arena::Group::impl-Drop>`
pub unsafe fn f400_drops_nothing() -> bool {
    let mut _0: bool = rt::zeroed();
    _0 = false;
    return _0;
}

/// `core::slice::element<slab::arena::Group>`
pub unsafe fn f401_element(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T65_Group>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _8 = _3.with_addr(_4);
    _2 = _8;
    return _2;
}

/// `core::num::unsigned::arithmetic::impl-usize::saturating_add`
pub unsafe fn f402_saturating_add(mut _0: usize, mut _1: usize) -> usize {
    let mut _2: usize = rt::zeroed();
    _2 = _0.saturating_add(_1);
    return _2;
}

/// `alloc::alloc::allocate<slab::arena::GroupId>`
pub unsafe fn f403_allocate(mut _0: usize) -> *mut u8 {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    _3 = f424_checked_size(_0);
    _4 = align_of::<T0_GroupId>();
    _2 = f425_allocate_bytes(_3, _4);
    _1 = _2;
    return _1;
}

/// `std::collections::vec_deque::ring::move_in<slab::arena::GroupId>`
pub unsafe fn f404_move_in(mut _0: T78_MutSlice, mut _1: usize, mut _2: usize, mut _3: T78_MutSlice, mut _4: usize, mut _5: usize) -> usize {
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: T94_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: T84_RefSlice = rt::zeroed();
    let mut _13: usize = rt::zeroed();
    let mut _14: T84_RefSlice = rt::zeroed();
    let mut _15: bool = rt::zeroed();
    let mut _16: usize = rt::zeroed();
    let mut _17: usize = rt::zeroed();
    let mut _18: usize = rt::zeroed();
    let mut _19: usize = rt::zeroed();
    let mut _20: usize = rt::zeroed();
    let mut _21: usize = rt::zeroed();
    let mut _22: usize = rt::zeroed();
    let mut _23: usize = rt::zeroed();
    let mut _25: T78_MutSlice = rt::zeroed();
    let mut _26: T78_MutSlice = rt::zeroed();
    let mut _27: () = rt::zeroed();
    let mut _28: *mut u8 = rt::zeroed();
    let mut _30: usize = rt::zeroed();
    _30 = _0.f1;
    _28 = _0.f0;
    _12 = T84_RefSlice { f0: _28, f1: _30 };
    _11 = f378_len(_12);
    _30 = _3.f1;
    _28 = _3.f0;
    _14 = T84_RefSlice { f0: _28, f1: _30 };
    _13 = f378_len(_14);
    _10 = T94_generated_5515cc7a453fbe40 { f0: _11, f1: _13 };
    _7 = _10.f0;
    _8 = _10.f1;
    _9 = 0usize;
    'b0: {
        'l1: loop {
            _15 = _9 < _5;
            if _15 {
                _16 = f188_position(_8, _4, _9);
                _19 = rt::Int::add(_2, _9);
                _17 = f188_position(_7, _1, _19);
                _20 = rt::Int::sub(_5, _9);
                _22 = rt::Int::sub(_8, _16);
                _23 = rt::Int::sub(_7, _17);
                _21 = f426_least(_22, _23);
                _18 = f426_least(_20, _21);
                _30 = _3.f1;
                _28 = _3.f0;
                _26 = T78_MutSlice { f0: _28, f1: _30 };
                _30 = _0.f1;
                _28 = _0.f0;
                _25 = T78_MutSlice { f0: _28, f1: _30 };
                _27 = f427_move_piece(_25, _17, _26, _16, _18);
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
pub unsafe fn f405_as_slice(mut _0: *mut u8) -> T84_RefSlice {
    let mut _1: T84_RefSlice = rt::zeroed();
    let mut _2: T84_RefSlice = rt::zeroed();
    let mut _3: T84_RefSlice = rt::zeroed();
    let mut _4: T84_RefSlice = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    _6 = _0.cast::<*mut u8>().read();
    _5 = _6;
    _7 = _0.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
    _4 = f428_from_raw_parts(_5, _7);
    _10 = _4.f1;
    _8 = _4.f0;
    _3 = T84_RefSlice { f0: _8, f1: _10 };
    _10 = _3.f1;
    _8 = _3.f0;
    _2 = T84_RefSlice { f0: _8, f1: _10 };
    _10 = _2.f1;
    _8 = _2.f0;
    _1 = T84_RefSlice { f0: _8, f1: _10 };
    return _1;
}

/// `core::slot::impl-Slot-T::get<slab::arena::GroupId>`
pub unsafe fn f406_get(mut _0: *mut u8) -> *mut u8 {
    let mut _1: *mut u8 = rt::zeroed();
    _1 = _0;
    return _1;
}

/// `core::ops::impl-Drop-for-T::drops_nothing<slab::arena::GroupId>`
pub unsafe fn f407_drops_nothing() -> bool {
    let mut _0: bool = rt::zeroed();
    _0 = true;
    return _0;
}

/// `core::ops::impl-Drop-for-T::drop<slab::arena::GroupId>`
pub unsafe fn f408_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `alloc::alloc::deallocate_bytes`
pub unsafe fn f409_deallocate_bytes(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> () {
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    _4 = S8_LEDGER.get();
    _3 = _4;
    _5 = f396_give_back(_0, _1, _2);
    return ();
}

/// `alloc::alloc::impl-Allocator-for-Global::allocate`
pub unsafe fn f410_allocate(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> T85_Result {
    let mut _3: T85_Result = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    _5 = S8_LEDGER.get();
    _4 = _5;
    _3 = f429_take(_1, _2);
    return _3;
}

/// `alloc::alloc::impl-Allocator-for-Global::reallocate`
pub unsafe fn f411_reallocate(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize, mut _4: usize) -> T85_Result {
    let mut _5: T85_Result = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    _7 = S8_LEDGER.get();
    _6 = _7;
    _5 = f430_resize(_1, _2, _3, _4);
    return _5;
}

/// `alloc::vec::zeroed::impl-Vec-T::zeroed<u8, impl alloc::vec::zeroed::impl-Zeroable-for-u8>`
pub unsafe fn f412_zeroed(mut _0: usize) -> T45_Vec {
    let mut _1: T45_Vec = rt::zeroed();
    _1 = f431_zeroed_vec(_0);
    return _1;
}

/// `alloc::vec::buffer::grow_to<slab::store::Slab, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f413_grow_to(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> *mut u8 {
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: T10_Global = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: T10_Global = rt::zeroed();
    _5 = size_of::<T44_Slab>();
    _6 = align_of::<T44_Slab>();
    {
        let mut storage = core::mem::MaybeUninit::<T10_Global>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        _9 = _0;
        _10 = _9.cast::<T10_Global>().read();
        _7.cast::<T10_Global>().write(_10);
        _11 = _7;
        _12 = _1;
        _8 = f323_resize_or_abort(_11, _12, _2, _3, _5, _6);
        _14 = _7.cast::<T10_Global>().read();
        _0.cast::<T10_Global>().write(_14);
        _13 = ();
        _4 = _8;
    }
    return _4;
}

/// `core::slice::impl-RefSlice-a-T-3::len<core::slot::Slot<u8>>`
pub unsafe fn f414_len(mut _0: T90_RefSlice) -> usize {
    let mut _1: usize = rt::zeroed();
    _1 = _0.f1;
    return _1;
}

/// `core::slice::slots::copy_from<u8>`
pub unsafe fn f415_copy_from(mut _0: T80_MutSlice, mut _1: T1_RefSlice) -> () {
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
pub unsafe fn f416_with_clones(mut _0: T45_Vec, mut _1: T1_RefSlice) -> T45_Vec {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: T45_Vec = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: T45_Vec = rt::zeroed();
    let mut _9: T95_Vec = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: bool = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _16: T80_MutSlice = rt::zeroed();
    let mut _17: *mut u8 = rt::zeroed();
    let mut _18: T80_MutSlice = rt::zeroed();
    let mut _20: T80_MutSlice = rt::zeroed();
    let mut _21: T1_RefSlice = rt::zeroed();
    let mut _22: T97_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _23: T45_Vec = rt::zeroed();
    let mut _24: T95_Vec = rt::zeroed();
    let mut _25: T95_Vec = rt::zeroed();
    let mut _26: T45_Vec = rt::zeroed();
    let mut _28: *mut u8 = rt::zeroed();
    let mut _29: T1_RefSlice = rt::zeroed();
    let mut _30: () = rt::zeroed();
    let mut _31: *mut u8 = rt::zeroed();
    let mut _33: usize = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T45_Vec>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<T45_Vec>().write(_0);
        {
            let mut storage = core::mem::MaybeUninit::<T95_Vec>::uninit();
            _5 = (&raw mut storage).cast::<u8>();
            {
                let mut storage = core::mem::MaybeUninit::<T45_Vec>::uninit();
                _6 = (&raw mut storage).cast::<u8>();
                _7 = _2;
                _4 = f144_len(_7);
                _8 = _2.cast::<T45_Vec>().read();
                _9 = f432_into_slots(_8);
                _5.cast::<T95_Vec>().write(_9);
                _12 = f93_len(_1);
                _11 = _5;
                _13 = f433_add_slots(_11, _12);
                {
                    let mut storage = core::mem::MaybeUninit::<T97_generated_5515cc7a453fbe40>::uninit();
                    _15 = (&raw mut storage).cast::<u8>();
                    _17 = _5;
                    _16 = f434_deref_mut(_17);
                    _33 = _16.f1;
                    _31 = _16.f0;
                    _18 = T80_MutSlice { f0: _31, f1: _33 };
                    _22 = f435_split_at_mut(_18, _4);
                    _15.cast::<T97_generated_5515cc7a453fbe40>().write(_22);
                    _33 = _1.f1;
                    _31 = _1.f0;
                    _21 = T1_RefSlice { f0: _31, f1: _33 };
                    _33 = _15.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
                    _31 = _15.wrapping_add(rt::pick(8, 16)).cast::<*mut u8>().read();
                    _20 = T80_MutSlice { f0: _31, f1: _33 };
                    _14 = f436_clone_in_bulk(_20, _21);
                }
                if _14 {
                    _24 = _5.cast::<T95_Vec>().read();
                    _23 = f437_into_values(_24);
                    return _23;
                }
                _25 = _5.cast::<T95_Vec>().read();
                _26 = f438_first_values(_25, _4);
                _6.cast::<T45_Vec>().write(_26);
                _33 = _1.f1;
                _31 = _1.f0;
                _29 = T1_RefSlice { f0: _31, f1: _33 };
                _28 = _6;
                _30 = f250_append_clones(_28, _29);
                _3 = _6.cast::<T45_Vec>().read();
            }
        }
        return _3;
    }
    rt::unreachable()
}

/// `alloc::vec::buffer::larger_capacity`
pub unsafe fn f417_larger_capacity(mut _0: usize, mut _1: usize, mut _2: usize, mut _3: usize) -> usize {
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: T83_Option = rt::zeroed();
    let mut _7: T75_generated_7f443bcd057b90f4 = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    let mut _14: u32 = rt::zeroed();
    'b0: {
        'b1: {
            _6 = f365_checked_add(_0, _2);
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
        _7 = f366_out_of_memory();
        rt::unreachable();
    }
    _9 = f402_saturating_add(_1, _1);
    _8 = f322_max(_5, _9);
    _10 = f321_least_capacity(_3);
    _4 = f322_max(_8, _10);
    return _4;
}

/// `alloc::vec::buffer::grow_to<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f418_grow_to(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> *mut u8 {
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: T10_Global = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: T10_Global = rt::zeroed();
    _5 = size_of::<u8>();
    _6 = align_of::<u8>();
    {
        let mut storage = core::mem::MaybeUninit::<T10_Global>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        _9 = _0;
        _10 = _9.cast::<T10_Global>().read();
        _7.cast::<T10_Global>().write(_10);
        _11 = _7;
        _12 = _1;
        _8 = f323_resize_or_abort(_11, _12, _2, _3, _5, _6);
        _14 = _7.cast::<T10_Global>().read();
        _0.cast::<T10_Global>().write(_14);
        _13 = ();
        _4 = _8;
    }
    return _4;
}

/// `core::clone::impl-Clone-for-T::clone<u8>`
pub unsafe fn f419_clone(mut _0: *mut u8) -> u8 {
    let mut _1: u8 = rt::zeroed();
    _1 = _0.read();
    return _1;
}

/// `core::num::bits::impl-u64-3::to_le_bytes`
pub unsafe fn f420_to_le_bytes(mut _0: u64) -> [u8; 8] {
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
        _5 = f439_store_u64(_6, _0);
        _4 = _5 == 1u16;
        if _4 {
            _1 = _2.cast::<[u8; 8]>().read();
        } else {
            _1 = f440_scatter(_0);
        }
    }
    return _1;
}

/// `global::extern-deallocate`
pub unsafe fn f421_extern_deallocate(a: *mut u8, b: usize, c: usize) {
    rt::deallocate(a, b, c)
}

/// `core::cmp::scalars::impl-Runs-for-u8::are_equal`
pub unsafe fn f422_are_equal(mut _0: T1_RefSlice, mut _1: T1_RefSlice) -> bool {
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
    _2 = f441_are_equal(_3, _4);
    return _2;
}

/// `core::slice::comparing::compare_starts`
pub unsafe fn f423_compare_starts(mut _0: T1_RefSlice, mut _1: T1_RefSlice, mut _2: usize) -> i8 {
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
pub unsafe fn f424_checked_size(mut _0: usize) -> usize {
    let mut _1: usize = rt::zeroed();
    let mut _2: bool = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: T75_generated_7f443bcd057b90f4 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    _3 = f442_max_count();
    _2 = _0 > _3;
    if _2 {
        _4 = f366_out_of_memory();
        rt::unreachable();
    }
    _5 = size_of::<T0_GroupId>();
    _1 = rt::Int::mul(_0, _5);
    return _1;
}

/// `alloc::alloc::allocate_bytes`
pub unsafe fn f425_allocate_bytes(mut _0: usize, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T85_Result = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: T75_generated_7f443bcd057b90f4 = rt::zeroed();
    let mut _11: u32 = rt::zeroed();
    _4 = S8_LEDGER.get();
    _3 = _4;
    _5 = f429_take(_0, _1);
    _11 = rt::Enum::variant_of(&_5);
    match _11 as u32 {
        0 => {
            _6 = rt::field::<_, *mut u8>(&_5, 0, rt::pick(4, 8));
            _2 = _6;
        }
        1 => {
            _7 = f366_out_of_memory();
            rt::unreachable();
        }
        _ => {
            rt::unreachable();
        }
    }
    return _2;
}

/// `std::collections::vec_deque::ring::least`
pub unsafe fn f426_least(mut _0: usize, mut _1: usize) -> usize {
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
pub unsafe fn f427_move_piece(mut _0: T78_MutSlice, mut _1: usize, mut _2: T78_MutSlice, mut _3: usize, mut _4: usize) -> () {
    let mut _5: T78_MutSlice = rt::zeroed();
    let mut _6: T78_MutSlice = rt::zeroed();
    let mut _8: T78_MutSlice = rt::zeroed();
    let mut _9: T78_MutSlice = rt::zeroed();
    let mut _10: T78_MutSlice = rt::zeroed();
    let mut _11: T78_MutSlice = rt::zeroed();
    let mut _12: () = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _15: usize = rt::zeroed();
    _15 = _0.f1;
    _13 = _0.f0;
    _6 = T78_MutSlice { f0: _13, f1: _15 };
    _5 = f443_part(_6, _1, _4);
    _15 = _2.f1;
    _13 = _2.f0;
    _10 = T78_MutSlice { f0: _13, f1: _15 };
    _9 = f443_part(_10, _3, _4);
    _15 = _9.f1;
    _13 = _9.f0;
    _11 = T78_MutSlice { f0: _13, f1: _15 };
    _15 = _5.f1;
    _13 = _5.f0;
    _8 = T78_MutSlice { f0: _13, f1: _15 };
    _12 = f444_move_from(_8, _11);
    return ();
}

/// `core::slice::from_raw_parts<core::slot::Slot<slab::arena::GroupId>>`
pub unsafe fn f428_from_raw_parts(mut _0: *mut u8, mut _1: usize) -> T84_RefSlice {
    let mut _2: T84_RefSlice = rt::zeroed();
    let mut _3: T84_RefSlice = rt::zeroed();
    let mut _4: T84_RefSlice = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    _5 = _0;
    _4 = T84_RefSlice { f0: _5, f1: _1 };
    _8 = _4.f1;
    _6 = _4.f0;
    _3 = T84_RefSlice { f0: _6, f1: _8 };
    _8 = _3.f1;
    _6 = _3.f0;
    _2 = T84_RefSlice { f0: _6, f1: _8 };
    return _2;
}

/// `alloc::alloc::take`
pub unsafe fn f429_take(mut _0: usize, mut _1: usize) -> T85_Result {
    let mut _2: T85_Result = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: T85_Result = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    _3 = _0 == 0usize;
    if _3 {
        _6 = core::ptr::without_provenance_mut::<u8>(0usize);
        _5 = _6.with_addr(_1);
        _4 = T85_Result::v0(_5);
        return _4;
    }
    _2 = f445_extern_allocate(_0, _1);
    return _2;
}

/// `alloc::alloc::resize`
pub unsafe fn f430_resize(mut _0: *mut u8, mut _1: usize, mut _2: usize, mut _3: usize) -> T85_Result {
    let mut _4: T85_Result = rt::zeroed();
    let mut _5: bool = rt::zeroed();
    let mut _6: T85_Result = rt::zeroed();
    _5 = _1 == 0usize;
    if _5 {
        _6 = f429_take(_2, _3);
        return _6;
    }
    _4 = f446_extern_reallocate(_0, _1, _2, _3);
    return _4;
}

/// `alloc::vec::zeroed::impl-Zeroable-for-u8::zeroed_vec`
pub unsafe fn f431_zeroed_vec(mut _0: usize) -> T45_Vec {
    let mut _1: T45_Vec = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    _2 = f447_allocate_zeroed(_0);
    _1 = f448_from_parts(_2, _0, _0);
    return _1;
}

/// `alloc::vec::slots::impl-Vec-T-A::into_slots<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f432_into_slots(mut _0: T45_Vec) -> T95_Vec {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: T95_Vec = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: T10_Global = rt::zeroed();
    let mut _7: T46_Header = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: () = rt::zeroed();
    let mut _11: T45_Vec = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    let mut _13: T96_Header = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T45_Vec>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<T45_Vec>().write(_0);
        _8 = _1;
        _7 = _8.cast::<T46_Header>().read();
        _3 = _7.f0;
        _4 = _7.f1;
        _5 = _7.f2;
        _9 = _1.wrapping_add(rt::pick(12, 24));
        _6 = _9.cast::<T10_Global>().read();
        _11 = _1.cast::<T45_Vec>().read();
        _10 = ();
        _12 = size_of::<T87_Slot>();
        _14 = _3;
        _13 = T96_Header { f0: _14, f1: _4, f2: _5 };
        _2 = T95_Vec { f0: _13, f1: _6 };
        return _2;
    }
    rt::unreachable()
}

/// `alloc::vec::slots::impl-Vec-Slot-T-A::add_slots<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f433_add_slots(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    _3 = _0;
    _2 = _3;
    _4 = _0.wrapping_add(rt::pick(12, 24));
    _5 = f449_make_room(_2, _4, _1);
    _6 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _7 = rt::Int::add(_6, _1);
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_7);
    return ();
}

/// `alloc::vec::impl-DerefSliceMut-for-Vec-T-A::deref_mut<core::slot::Slot<u8>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f434_deref_mut(mut _0: *mut u8) -> T80_MutSlice {
    let mut _1: T80_MutSlice = rt::zeroed();
    let mut _2: T80_MutSlice = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T80_MutSlice = rt::zeroed();
    let mut _6: T80_MutSlice = rt::zeroed();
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
    _6 = f450_from_raw_parts_mut(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T80_MutSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T80_MutSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T80_MutSlice { f0: _10, f1: _12 };
    return _1;
}

/// `core::slice::impl-MutSlice-a-T::split_at_mut<core::slot::Slot<u8>>`
pub unsafe fn f435_split_at_mut(mut _0: T80_MutSlice, mut _1: usize) -> T97_generated_5515cc7a453fbe40 {
    let mut _2: T97_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: T80_MutSlice = rt::zeroed();
    let mut _7: T80_MutSlice = rt::zeroed();
    let mut _8: T80_MutSlice = rt::zeroed();
    let mut _9: T80_MutSlice = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _14: usize = rt::zeroed();
    _3 = _0.f0;
    _4 = _0.f1;
    _5 = f451_element(_3, _1);
    _7 = T80_MutSlice { f0: _3, f1: _1 };
    _14 = _7.f1;
    _12 = _7.f0;
    _6 = T80_MutSlice { f0: _12, f1: _14 };
    _10 = _5;
    _11 = rt::Int::sub(_4, _1);
    _9 = T80_MutSlice { f0: _10, f1: _11 };
    _14 = _9.f1;
    _12 = _9.f0;
    _8 = T80_MutSlice { f0: _12, f1: _14 };
    _2 = T97_generated_5515cc7a453fbe40 { f0: _6, f1: _8 };
    return _2;
}

/// `core::slice::slots::clone_in_bulk<u8, impl core::clone::impl-Clone-for-T<u8>>`
pub unsafe fn f436_clone_in_bulk(mut _0: T80_MutSlice, mut _1: T1_RefSlice) -> bool {
    let mut _2: bool = rt::zeroed();
    let mut _4: T80_MutSlice = rt::zeroed();
    let mut _5: T1_RefSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    _8 = _1.f1;
    _6 = _1.f0;
    _5 = T1_RefSlice { f0: _6, f1: _8 };
    _8 = _0.f1;
    _6 = _0.f0;
    _4 = T80_MutSlice { f0: _6, f1: _8 };
    _2 = f337_clone_in_bulk(_4, _5);
    return _2;
}

/// `alloc::vec::slots::impl-Vec-Slot-T-A::into_values<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f437_into_values(mut _0: T95_Vec) -> T45_Vec {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: T45_Vec = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: T10_Global = rt::zeroed();
    let mut _7: T96_Header = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: () = rt::zeroed();
    let mut _11: T95_Vec = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    let mut _13: T46_Header = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T95_Vec>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<T95_Vec>().write(_0);
        _8 = _1;
        _7 = _8.cast::<T96_Header>().read();
        _3 = _7.f0;
        _4 = _7.f1;
        _5 = _7.f2;
        _9 = _1.wrapping_add(rt::pick(12, 24));
        _6 = _9.cast::<T10_Global>().read();
        _11 = _1.cast::<T95_Vec>().read();
        _10 = ();
        _12 = size_of::<T87_Slot>();
        _14 = _3;
        _13 = T46_Header { f0: _14, f1: _4, f2: _5 };
        _2 = T45_Vec { f0: _13, f1: _6 };
        return _2;
    }
    rt::unreachable()
}

/// `alloc::vec::gap::first_values<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f438_first_values(mut _0: T95_Vec, mut _1: usize) -> T45_Vec {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: T45_Vec = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    let mut _6: T95_Vec = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T95_Vec>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<T95_Vec>().write(_0);
        _4 = _2;
        _5 = f452_set_slot_count(_4, _1);
        _6 = _2.cast::<T95_Vec>().read();
        _3 = f437_into_values(_6);
        return _3;
    }
    rt::unreachable()
}

/// `core::slice::loading::store_u64`
pub unsafe fn f439_store_u64(mut _0: *mut u8, mut _1: u64) -> u16 {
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
pub unsafe fn f440_scatter(mut _0: u64) -> [u8; 8] {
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
pub unsafe fn f441_are_equal(mut _0: T1_RefSlice, mut _1: T1_RefSlice) -> bool {
    let mut _2: bool = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: T98_generated_5515cc7a453fbe40 = rt::zeroed();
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
    _7 = f453_start_alike(_8, _9);
    if _7 {
        _21 = _0.f1;
        _19 = _0.f0;
        _10 = T1_RefSlice { f0: _19, f1: _21 };
        _21 = _1.f1;
        _19 = _1.f0;
        _11 = T1_RefSlice { f0: _19, f1: _21 };
        _6 = f454_pass_equal(_10, _11, false);
    } else {
        _6 = T98_generated_5515cc7a453fbe40 { f0: 0usize, f1: false };
    }
    _3 = _6.f0;
    _4 = _6.f1;
    if _4 {
        return false;
    }
    _5 = f93_len(_0);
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
                _14 = f455_same(_15, _17);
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
pub unsafe fn f442_max_count() -> usize {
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
pub unsafe fn f443_part(mut _0: T78_MutSlice, mut _1: usize, mut _2: usize) -> T78_MutSlice {
    let mut _3: T78_MutSlice = rt::zeroed();
    let mut _4: T78_MutSlice = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: T78_MutSlice = rt::zeroed();
    let mut _8: T78_MutSlice = rt::zeroed();
    let mut _9: T99_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _10: T99_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _13: usize = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T99_generated_5515cc7a453fbe40>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T99_generated_5515cc7a453fbe40>::uninit();
            _6 = (&raw mut storage).cast::<u8>();
            _13 = _0.f1;
            _11 = _0.f0;
            _7 = T78_MutSlice { f0: _11, f1: _13 };
            _9 = f456_split_at_mut(_7, _1);
            _6.cast::<T99_generated_5515cc7a453fbe40>().write(_9);
            _13 = _6.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
            _11 = _6.wrapping_add(rt::pick(8, 16)).cast::<*mut u8>().read();
            _8 = T78_MutSlice { f0: _11, f1: _13 };
            _10 = f456_split_at_mut(_8, _2);
            _5.cast::<T99_generated_5515cc7a453fbe40>().write(_10);
            _13 = _5.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
            _11 = _5.cast::<*mut u8>().read();
            _4 = T78_MutSlice { f0: _11, f1: _13 };
        }
    }
    _13 = _4.f1;
    _11 = _4.f0;
    _3 = T78_MutSlice { f0: _11, f1: _13 };
    return _3;
}

/// `core::slice::slots::move_from<slab::arena::GroupId>`
pub unsafe fn f444_move_from(mut _0: T78_MutSlice, mut _1: T78_MutSlice) -> () {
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
    _8 = size_of::<T77_Slot>();
    _7 = rt::Int::mul(_4, _8);
    _9 = core::ptr::copy_nonoverlapping::<u8>(_6, _5, _7);
    return ();
}

/// `global::extern-allocate`
pub unsafe fn f445_extern_allocate(a: usize, b: usize, ) -> T85_Result {
    let block = rt::allocate(a, b, false);
    if block.is_null() { T85_Result::v1(rt::zeroed()) } else { T85_Result::v0(block) }
}

/// `global::extern-reallocate`
pub unsafe fn f446_extern_reallocate(a: *mut u8, b: usize, c: usize, d: usize, ) -> T85_Result {
    let block = rt::reallocate(a, b, c, d);
    if block.is_null() { T85_Result::v1(rt::zeroed()) } else { T85_Result::v0(block) }
}

/// `alloc::alloc::allocate_zeroed<u8>`
pub unsafe fn f447_allocate_zeroed(mut _0: usize) -> *mut u8 {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    _3 = f457_checked_size(_0);
    _4 = align_of::<u8>();
    _2 = f458_allocate_zeros(_3, _4);
    _1 = _2;
    return _1;
}

/// `alloc::vec::impl-Vec-T::from_parts<u8>`
pub unsafe fn f448_from_parts(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> T45_Vec {
    let mut _3: T45_Vec = rt::zeroed();
    let mut _4: T46_Header = rt::zeroed();
    let mut _5: T10_Global = rt::zeroed();
    _4 = T46_Header { f0: _0, f1: _2, f2: _1 };
    _5 = T10_Global {  };
    _3 = T45_Vec { f0: _4, f1: _5 };
    return _3;
}

/// `alloc::vec::buffer::make_room<core::slot::Slot<u8>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f449_make_room(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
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
        _8 = size_of::<T87_Slot>();
        _7 = f417_larger_capacity(_3, _4, _2, _8);
        _10 = _0.cast::<*mut u8>().read();
        _9 = f459_grow_to(_1, _10, _4, _7);
        _0.cast::<*mut u8>().write(_9);
        _0.wrapping_add(rt::pick(4, 8)).cast::<usize>().write(_7);
    }
    return ();
}

/// `core::slice::from_raw_parts_mut<core::slot::Slot<u8>>`
pub unsafe fn f450_from_raw_parts_mut(mut _0: *mut u8, mut _1: usize) -> T80_MutSlice {
    let mut _2: T80_MutSlice = rt::zeroed();
    let mut _3: T80_MutSlice = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T80_MutSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    _4 = size_of::<[T87_Slot; 0]>();
    _6 = _0;
    _5 = T80_MutSlice { f0: _6, f1: _1 };
    _9 = _5.f1;
    _7 = _5.f0;
    _3 = T80_MutSlice { f0: _7, f1: _9 };
    _9 = _3.f1;
    _7 = _3.f0;
    _2 = T80_MutSlice { f0: _7, f1: _9 };
    return _2;
}

/// `core::slice::element<core::slot::Slot<u8>>`
pub unsafe fn f451_element(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T87_Slot>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _8 = _3.with_addr(_4);
    _2 = _8;
    return _2;
}

/// `alloc::vec::slots::impl-Vec-Slot-T-A-2::set_slot_count<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f452_set_slot_count(mut _0: *mut u8, mut _1: usize) -> () {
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
pub unsafe fn f453_start_alike(mut _0: T1_RefSlice, mut _1: T1_RefSlice) -> bool {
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
            _3 = f455_same(_7, _9);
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
            _4 = f455_same(_11, _13);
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
            _5 = f455_same(_15, _17);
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
            _6 = f455_same(_19, _21);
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
pub unsafe fn f454_pass_equal(mut _0: T1_RefSlice, mut _1: T1_RefSlice, mut _2: bool) -> T98_generated_5515cc7a453fbe40 {
    let mut _3: T98_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: bool = rt::zeroed();
    let mut _8: T94_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    let mut _13: T98_generated_5515cc7a453fbe40 = rt::zeroed();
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
    let mut _30: T98_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _31: usize = rt::zeroed();
    let mut _32: usize = rt::zeroed();
    let mut _33: bool = rt::zeroed();
    let mut _34: T1_RefSlice = rt::zeroed();
    let mut _35: T1_RefSlice = rt::zeroed();
    let mut _36: usize = rt::zeroed();
    let mut _37: T98_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _38: *mut u8 = rt::zeroed();
    let mut _40: usize = rt::zeroed();
    _10 = f93_len(_0);
    _11 = f93_len(_1);
    _9 = f113_min(_10, _11);
    _12 = f460_block_len();
    _8 = T94_generated_5515cc7a453fbe40 { f0: _9, f1: _12 };
    _4 = _8.f0;
    _5 = _8.f1;
    _15 = f461_is_word();
    _14 = !_15;
    _13 = T98_generated_5515cc7a453fbe40 { f0: 0usize, f1: _14 };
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
                        _24 = f462_any_differs(_25, _26, _27, _28);
                        _23 = !_24;
                        if _23 {
                            _6 = rt::Int::add(_6, _5);
                            continue 'l1;
                        }
                        _29 = !_2;
                        if _29 {
                            _30 = T98_generated_5515cc7a453fbe40 { f0: _6, f1: true };
                            return _30;
                        }
                        _7 = false;
                        break 'b2;
                    }
                }
                _31 = _6;
                _32 = rt::Int::sub(_4, 16usize);
                _19 = f113_min(_31, _32);
                _40 = _0.f1;
                _38 = _0.f0;
                _34 = T1_RefSlice { f0: _38, f1: _40 };
                _40 = _1.f1;
                _38 = _1.f0;
                _35 = T1_RefSlice { f0: _38, f1: _40 };
                _36 = rt::Int::add(_19, 16usize);
                _33 = f462_any_differs(_34, _35, _19, _36);
                if _33 {
                    _37 = T98_generated_5515cc7a453fbe40 { f0: _6, f1: true };
                    return _37;
                }
                _6 = rt::Int::add(_19, 16usize);
            } else {
                break 'b0;
            }
        }
    }
    _3 = T98_generated_5515cc7a453fbe40 { f0: _6, f1: false };
    return _3;
}

/// `core::cmp::scalars::impl-Scalar-for-u8::same`
pub unsafe fn f455_same(mut _0: *mut u8, mut _1: *mut u8) -> bool {
    let mut _2: bool = rt::zeroed();
    let mut _3: u8 = rt::zeroed();
    let mut _4: u8 = rt::zeroed();
    _3 = _0.read();
    _4 = _1.read();
    _2 = _3 == _4;
    return _2;
}

/// `core::slice::impl-MutSlice-a-T::split_at_mut<core::slot::Slot<slab::arena::GroupId>>`
pub unsafe fn f456_split_at_mut(mut _0: T78_MutSlice, mut _1: usize) -> T99_generated_5515cc7a453fbe40 {
    let mut _2: T99_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: T78_MutSlice = rt::zeroed();
    let mut _7: T78_MutSlice = rt::zeroed();
    let mut _8: T78_MutSlice = rt::zeroed();
    let mut _9: T78_MutSlice = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _14: usize = rt::zeroed();
    _3 = _0.f0;
    _4 = _0.f1;
    _5 = f463_element(_3, _1);
    _7 = T78_MutSlice { f0: _3, f1: _1 };
    _14 = _7.f1;
    _12 = _7.f0;
    _6 = T78_MutSlice { f0: _12, f1: _14 };
    _10 = _5;
    _11 = rt::Int::sub(_4, _1);
    _9 = T78_MutSlice { f0: _10, f1: _11 };
    _14 = _9.f1;
    _12 = _9.f0;
    _8 = T78_MutSlice { f0: _12, f1: _14 };
    _2 = T99_generated_5515cc7a453fbe40 { f0: _6, f1: _8 };
    return _2;
}

/// `alloc::alloc::checked_size<u8>`
pub unsafe fn f457_checked_size(mut _0: usize) -> usize {
    let mut _1: usize = rt::zeroed();
    let mut _2: bool = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: T75_generated_7f443bcd057b90f4 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    _3 = f464_max_count();
    _2 = _0 > _3;
    if _2 {
        _4 = f366_out_of_memory();
        rt::unreachable();
    }
    _5 = size_of::<u8>();
    _1 = rt::Int::mul(_0, _5);
    return _1;
}

/// `alloc::alloc::allocate_zeros`
pub unsafe fn f458_allocate_zeros(mut _0: usize, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T85_Result = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: T75_generated_7f443bcd057b90f4 = rt::zeroed();
    let mut _11: u32 = rt::zeroed();
    _4 = S8_LEDGER.get();
    _3 = _4;
    _5 = f465_take_zeroed(_0, _1);
    _11 = rt::Enum::variant_of(&_5);
    match _11 as u32 {
        0 => {
            _6 = rt::field::<_, *mut u8>(&_5, 0, rt::pick(4, 8));
            _2 = _6;
        }
        1 => {
            _7 = f366_out_of_memory();
            rt::unreachable();
        }
        _ => {
            rt::unreachable();
        }
    }
    return _2;
}

/// `alloc::vec::buffer::grow_to<core::slot::Slot<u8>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f459_grow_to(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> *mut u8 {
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: T10_Global = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: T10_Global = rt::zeroed();
    _5 = size_of::<T87_Slot>();
    _6 = align_of::<T87_Slot>();
    {
        let mut storage = core::mem::MaybeUninit::<T10_Global>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        _9 = _0;
        _10 = _9.cast::<T10_Global>().read();
        _7.cast::<T10_Global>().write(_10);
        _11 = _7;
        _12 = _1;
        _8 = f323_resize_or_abort(_11, _12, _2, _3, _5, _6);
        _14 = _7.cast::<T10_Global>().read();
        _0.cast::<T10_Global>().write(_14);
        _13 = ();
        _4 = _8;
    }
    return _4;
}

/// `core::cmp::blocks::block_len<u8>`
pub unsafe fn f460_block_len() -> usize {
    let mut _0: usize = rt::zeroed();
    let mut _1: usize = rt::zeroed();
    let mut _2: usize = rt::zeroed();
    _1 = f466_size();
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
pub unsafe fn f461_is_word() -> bool {
    let mut _0: bool = rt::zeroed();
    let mut _1: usize = rt::zeroed();
    _1 = f466_size();
    _0 = _1 == 8usize;
    return _0;
}

/// `core::cmp::blocks::any_differs<u8, impl core::cmp::scalars::impl-Scalar-for-u8>`
pub unsafe fn f462_any_differs(mut _0: T1_RefSlice, mut _1: T1_RefSlice, mut _2: usize, mut _3: usize) -> bool {
    let mut _4: bool = rt::zeroed();
    let mut _5: bool = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: T1_RefSlice = rt::zeroed();
    let mut _8: T1_RefSlice = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    let mut _11: u64 = rt::zeroed();
    let mut _12: T42_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _13: T1_RefSlice = rt::zeroed();
    let mut _14: T42_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _15: T42_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _16: T1_RefSlice = rt::zeroed();
    let mut _17: T100_generated_2ddfb47c19085556 = rt::zeroed();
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
    _5 = f461_is_word();
    if _5 {
        _6 = 0usize;
    } else {
        _6 = _2;
    }
    _14 = f100_split_at(_0, _6);
    _13 = _14.f1;
    _15 = f100_split_at(_1, _6);
    _16 = _15.f1;
    _12 = T42_generated_5515cc7a453fbe40 { f0: _13, f1: _16 };
    _7 = _12.f0;
    _8 = _12.f1;
    _18 = rt::Int::sub(_2, _6);
    _19 = rt::Int::sub(_3, _6);
    _17 = T100_generated_2ddfb47c19085556 { f0: _18, f1: _19, f2: 0u64 };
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
                _22 = f455_same(_23, _25);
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
pub unsafe fn f463_element(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T77_Slot>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _8 = _3.with_addr(_4);
    _2 = _8;
    return _2;
}

/// `alloc::alloc::max_count<u8>`
pub unsafe fn f464_max_count() -> usize {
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
pub unsafe fn f465_take_zeroed(mut _0: usize, mut _1: usize) -> T85_Result {
    let mut _2: T85_Result = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: T85_Result = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    _3 = _0 == 0usize;
    if _3 {
        _6 = core::ptr::without_provenance_mut::<u8>(0usize);
        _5 = _6.with_addr(_1);
        _4 = T85_Result::v0(_5);
        return _4;
    }
    _2 = f467_extern_allocate_zeroed(_0, _1);
    return _2;
}

/// `core::cmp::blocks::size<u8>`
pub unsafe fn f466_size() -> usize {
    let mut _0: usize = rt::zeroed();
    _0 = size_of::<u8>();
    return _0;
}

/// `global::extern-allocate_zeroed`
pub unsafe fn f467_extern_allocate_zeroed(a: usize, b: usize, ) -> T85_Result {
    let block = rt::allocate(a, b, true);
    if block.is_null() { T85_Result::v1(rt::zeroed()) } else { T85_Result::v0(block) }
}

