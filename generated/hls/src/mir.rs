// Written by mir2rs. Don't edit it.
#![allow(clippy::all, dead_code, non_camel_case_types, non_snake_case, non_upper_case_globals, unsafe_op_in_unsafe_fn)]
#![allow(mismatched_lifetime_syntaxes, unreachable_code, unused_assignments, unused_braces, unused_comparisons, unused_imports, unused_labels, unused_mut, unused_parens, unused_unsafe, unused_variables)]
#![allow(clippy::undocumented_unsafe_blocks)]

use crate::rt;

#[cfg(not(all(target_endian = "little", any(target_pointer_width = "64", target_arch = "wasm32", target_arch = "arm"))))]
compile_error!("mir2rs translates for little-endian targets with 64 bits, and for wasm32 and arm");

const _: () = { rt::check_layout::<u64>(8, 8); rt::check_layout::<f64>(8, 8); };

/// `alloc::vec::Header<u64>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T2_Header {
    pub f0: *mut u8,
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T2_Header>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T2_Header, f0) == 0); assert!(core::mem::offset_of!(T2_Header, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T2_Header, f2) == rt::pick(8, 16)); };

/// `alloc::alloc::Global`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T3_Global {
}
const _: () = { rt::check_layout::<T3_Global>(0, 1); };

/// `alloc::vec::Vec<u64, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T1_Vec {
    pub f0: T2_Header,
    pub f1: T3_Global,
}
const _: () = { rt::check_layout::<T1_Vec>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T1_Vec, f0) == 0); assert!(core::mem::offset_of!(T1_Vec, f1) == rt::pick(12, 24)); };

/// `hls::export::Snapshot`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T0_Snapshot {
    pub f0: T1_Vec,
}
const _: () = { rt::check_layout::<T0_Snapshot>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T0_Snapshot, f0) == 0); };

/// `std::sync::arc::Arc<hls::rendition::Rendition>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T6_Arc {
    pub f0: *mut u8,
}
const _: () = { rt::check_layout::<T6_Arc>(rt::pick(4, 8), rt::pick(4, 8)); assert!(core::mem::offset_of!(T6_Arc, f0) == 0); };

/// `hls::export::Cursor`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T5_Cursor {
    pub f0: T6_Arc,
}
const _: () = { rt::check_layout::<T5_Cursor>(rt::pick(4, 8), rt::pick(4, 8)); assert!(core::mem::offset_of!(T5_Cursor, f0) == 0); };

/// `core::option::Option<hls::export::Cursor>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T4_Option(rt::Blob<{ rt::pick(4, 8) }, { 1 }, true>);
const _: () = { rt::check_layout::<T4_Option>(rt::pick(4, 8), rt::pick(4, 8)); };

impl T4_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put_tag(start, 0, 4, 0, true); } else { rt::put_tag(start, 0, 8, 0, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T5_Cursor) -> Self {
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

/// `os::lock::RawLock`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T10_RawLock {
    pub f0: u32,
    pub f1: u32,
    pub f2: *mut u8,
}
const _: () = { rt::check_layout::<T10_RawLock>(rt::pick(12, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T10_RawLock, f0) == 0); assert!(core::mem::offset_of!(T10_RawLock, f1) == 4); assert!(core::mem::offset_of!(T10_RawLock, f2) == 8); };

/// `core::cell::UnsafeCell<os::lock::RawLock>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T9_UnsafeCell {
    pub f0: T10_RawLock,
}
const _: () = { rt::check_layout::<T9_UnsafeCell>(rt::pick(12, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T9_UnsafeCell, f0) == 0); };

/// `alloc::vec::Header<std::sync::arc::Arc<hls::rendition::Rendition>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T13_Header {
    pub f0: *mut u8,
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T13_Header>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T13_Header, f0) == 0); assert!(core::mem::offset_of!(T13_Header, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T13_Header, f2) == rt::pick(8, 16)); };

/// `alloc::vec::Vec<std::sync::arc::Arc<hls::rendition::Rendition>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T12_Vec {
    pub f0: T13_Header,
    pub f1: T3_Global,
}
const _: () = { rt::check_layout::<T12_Vec>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T12_Vec, f0) == 0); assert!(core::mem::offset_of!(T12_Vec, f1) == rt::pick(12, 24)); };

/// `core::cell::UnsafeCell<alloc::vec::Vec<std::sync::arc::Arc<hls::rendition::Rendition>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T11_UnsafeCell {
    pub f0: T12_Vec,
}
const _: () = { rt::check_layout::<T11_UnsafeCell>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T11_UnsafeCell, f0) == 0); };

/// `core::marker::PhantomData<core::cell::UnsafeCell<std::sync::mutex::Leveled>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T14_PhantomData {
}
const _: () = { rt::check_layout::<T14_PhantomData>(0, 1); };

/// `std::sync::mutex::Mutex<alloc::vec::Vec<std::sync::arc::Arc<hls::rendition::Rendition>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>, std::sync::mutex::Leveled>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T8_Mutex {
    pub f0: T9_UnsafeCell,
    pub f1: T11_UnsafeCell,
    pub f2: T14_PhantomData,
}
const _: () = { rt::check_layout::<T8_Mutex>(rt::pick(24, 40), rt::pick(4, 8)); assert!(core::mem::offset_of!(T8_Mutex, f0) == 0); assert!(core::mem::offset_of!(T8_Mutex, f1) == rt::pick(12, 16)); assert!(core::mem::offset_of!(T8_Mutex, f2) == rt::pick(24, 40)); };

/// `std::sync::arc::Arc<hls::fanout::Fanout>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T15_Arc {
    pub f0: *mut u8,
}
const _: () = { rt::check_layout::<T15_Arc>(rt::pick(4, 8), rt::pick(4, 8)); assert!(core::mem::offset_of!(T15_Arc, f0) == 0); };

/// `hls::export::Exporter`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T7_Exporter {
    pub f0: T8_Mutex,
    pub f1: T15_Arc,
}
const _: () = { rt::check_layout::<T7_Exporter>(rt::pick(28, 48), rt::pick(4, 8)); assert!(core::mem::offset_of!(T7_Exporter, f0) == 0); assert!(core::mem::offset_of!(T7_Exporter, f1) == rt::pick(24, 40)); };

/// `core::slice::RefSlice<u64>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T16_RefSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T16_RefSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T16_RefSlice, f0) == 0); assert!(core::mem::offset_of!(T16_RefSlice, f1) == rt::pick(4, 8)); };

/// `core::slice::RefSlice<u8>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T17_RefSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T17_RefSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T17_RefSlice, f0) == 0); assert!(core::mem::offset_of!(T17_RefSlice, f1) == rt::pick(4, 8)); };

/// `hls::rendition::Metadata`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T18_Metadata {
    pub f0: u64,
    pub f1: u64,
}
const _: () = { rt::check_layout::<T18_Metadata>(16, 8); assert!(core::mem::offset_of!(T18_Metadata, f0) == 0); assert!(core::mem::offset_of!(T18_Metadata, f1) == 8); };

/// `std::sync::mutex::MutexGuard<alloc::vec::Vec<std::sync::arc::Arc<hls::rendition::Rendition>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T19_MutexGuard {
    pub f0: *mut u8,
    pub f1: *mut u8,
}
const _: () = { rt::check_layout::<T19_MutexGuard>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T19_MutexGuard, f0) == 0); assert!(core::mem::offset_of!(T19_MutexGuard, f1) == rt::pick(4, 8)); };

/// `core::panicking::Location`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T20_Location(rt::Blob<{ 8 }, { 2 }, true>);
const _: () = { rt::check_layout::<T20_Location>(16, 8); };

impl T20_Location {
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

impl rt::Enum for T20_Location {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, _ => 1 } }
    }
}

/// `core::option::Option<std::sync::arc::Arc<hls::rendition::Rendition>>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T21_Option(rt::Blob<{ rt::pick(4, 8) }, { 1 }, true>);
const _: () = { rt::check_layout::<T21_Option>(rt::pick(4, 8), rt::pick(4, 8)); };

impl T21_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put_tag(start, 0, 4, 0, true); } else { rt::put_tag(start, 0, 8, 0, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T6_Arc) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T21_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, _ => 1 } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, _ => 1 } }
    }
}

/// `core::option::Option<usize>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T22_Option(rt::Blob<{ rt::pick(4, 8) }, { 2 }, false>);
const _: () = { rt::check_layout::<T22_Option>(rt::pick(8, 16), rt::pick(4, 8)); };

impl T22_Option {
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

impl rt::Enum for T22_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } }
    }
}

/// `core::slice::RefSlice<std::sync::arc::Arc<hls::rendition::Rendition>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T23_RefSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T23_RefSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T23_RefSlice, f0) == 0); assert!(core::mem::offset_of!(T23_RefSlice, f1) == rt::pick(4, 8)); };

/// `alloc::vec::Header<std::sync::arc::Arc<hls::fanout::Target>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T29_Header {
    pub f0: *mut u8,
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T29_Header>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T29_Header, f0) == 0); assert!(core::mem::offset_of!(T29_Header, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T29_Header, f2) == rt::pick(8, 16)); };

/// `alloc::vec::Vec<std::sync::arc::Arc<hls::fanout::Target>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T28_Vec {
    pub f0: T29_Header,
    pub f1: T3_Global,
}
const _: () = { rt::check_layout::<T28_Vec>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T28_Vec, f0) == 0); assert!(core::mem::offset_of!(T28_Vec, f1) == rt::pick(12, 24)); };

/// `alloc::vec::Header<hls::fanout::Count>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T31_Header {
    pub f0: *mut u8,
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T31_Header>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T31_Header, f0) == 0); assert!(core::mem::offset_of!(T31_Header, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T31_Header, f2) == rt::pick(8, 16)); };

/// `alloc::vec::Vec<hls::fanout::Count, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T30_Vec {
    pub f0: T31_Header,
    pub f1: T3_Global,
}
const _: () = { rt::check_layout::<T30_Vec>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T30_Vec, f0) == 0); assert!(core::mem::offset_of!(T30_Vec, f1) == rt::pick(12, 24)); };

/// `core::option::Option<u64>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T32_Option(rt::Blob<{ 8 }, { 2 }, false>);
const _: () = { rt::check_layout::<T32_Option>(16, 8); };

impl T32_Option {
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

impl rt::Enum for T32_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 8, false) { 0 => 0, 1 => 1, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } }
    }
}

/// `hls::fanout::Feed`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T27_Feed {
    pub f0: T28_Vec,
    pub f1: T30_Vec,
    pub f2: u64,
    pub f3: T32_Option,
    pub f4: T32_Option,
    pub f5: bool,
}
const _: () = { rt::check_layout::<T27_Feed>(rt::pick(72, 96), 8); assert!(core::mem::offset_of!(T27_Feed, f0) == 0); assert!(core::mem::offset_of!(T27_Feed, f1) == rt::pick(12, 24)); assert!(core::mem::offset_of!(T27_Feed, f2) == rt::pick(24, 48)); assert!(core::mem::offset_of!(T27_Feed, f3) == rt::pick(32, 56)); assert!(core::mem::offset_of!(T27_Feed, f4) == rt::pick(48, 72)); assert!(core::mem::offset_of!(T27_Feed, f5) == rt::pick(64, 88)); };

/// `core::cell::UnsafeCell<hls::fanout::Feed>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T26_UnsafeCell {
    pub f0: T27_Feed,
}
const _: () = { rt::check_layout::<T26_UnsafeCell>(rt::pick(72, 96), 8); assert!(core::mem::offset_of!(T26_UnsafeCell, f0) == 0); };

/// `std::sync::mutex::Mutex<hls::fanout::Feed, std::sync::mutex::Leveled>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T25_Mutex {
    pub f0: T9_UnsafeCell,
    pub f1: T26_UnsafeCell,
    pub f2: T14_PhantomData,
}
const _: () = { rt::check_layout::<T25_Mutex>(rt::pick(88, 112), 8); assert!(core::mem::offset_of!(T25_Mutex, f0) == 0); assert!(core::mem::offset_of!(T25_Mutex, f1) == 16); assert!(core::mem::offset_of!(T25_Mutex, f2) == rt::pick(88, 112)); };

/// `hls::fanout::Fanout`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T24_Fanout {
    pub f0: usize,
    pub f1: T25_Mutex,
}
const _: () = { rt::check_layout::<T24_Fanout>(rt::pick(96, 120), 8); assert!(core::mem::offset_of!(T24_Fanout, f0) == 0); assert!(core::mem::offset_of!(T24_Fanout, f1) == 8); };

/// `core::slice::iter::Iter<std::sync::arc::Arc<hls::rendition::Rendition>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T33_Iter {
    pub f0: T23_RefSlice,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T33_Iter>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T33_Iter, f0) == 0); assert!(core::mem::offset_of!(T33_Iter, f1) == rt::pick(8, 16)); };

/// `core::option::Option<non_null>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T34_Option(rt::Blob<{ rt::pick(4, 8) }, { 1 }, true>);
const _: () = { rt::check_layout::<T34_Option>(rt::pick(4, 8), rt::pick(4, 8)); };

impl T34_Option {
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

impl rt::Enum for T34_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, _ => 1 } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, _ => 1 } }
    }
}

/// `alloc::vec::Header<hls::export::Cursor>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T36_Header {
    pub f0: *mut u8,
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T36_Header>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T36_Header, f0) == 0); assert!(core::mem::offset_of!(T36_Header, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T36_Header, f2) == rt::pick(8, 16)); };

/// `alloc::vec::Vec<hls::export::Cursor, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T35_Vec {
    pub f0: T36_Header,
    pub f1: T3_Global,
}
const _: () = { rt::check_layout::<T35_Vec>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T35_Vec, f0) == 0); assert!(core::mem::offset_of!(T35_Vec, f1) == rt::pick(12, 24)); };

/// `core::slice::iter::Iter<u8>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T37_Iter {
    pub f0: T17_RefSlice,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T37_Iter>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T37_Iter, f0) == 0); assert!(core::mem::offset_of!(T37_Iter, f1) == rt::pick(8, 16)); };

/// `std::sync::rw_lock::guards::RwLockReadGuard<hls::rendition::Metadata>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T38_RwLockReadGuard {
    pub f0: *mut u8,
    pub f1: *mut u8,
}
const _: () = { rt::check_layout::<T38_RwLockReadGuard>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T38_RwLockReadGuard, f0) == 0); assert!(core::mem::offset_of!(T38_RwLockReadGuard, f1) == rt::pick(4, 8)); };

/// `std::sync::mutex::MutexGuard<hls::fanout::Watcher>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T39_MutexGuard {
    pub f0: *mut u8,
    pub f1: *mut u8,
}
const _: () = { rt::check_layout::<T39_MutexGuard>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T39_MutexGuard, f0) == 0); assert!(core::mem::offset_of!(T39_MutexGuard, f1) == rt::pick(4, 8)); };

/// `std::sync::mutex::MutexGuard<hls::rendition::Claim>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T40_MutexGuard {
    pub f0: *mut u8,
    pub f1: *mut u8,
}
const _: () = { rt::check_layout::<T40_MutexGuard>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T40_MutexGuard, f0) == 0); assert!(core::mem::offset_of!(T40_MutexGuard, f1) == rt::pick(4, 8)); };

/// `std::sync::mutex::MutexGuard<alloc::vec::Vec<std::sync::arc::Arc<hls::fanout::Live>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T41_MutexGuard {
    pub f0: *mut u8,
    pub f1: *mut u8,
}
const _: () = { rt::check_layout::<T41_MutexGuard>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T41_MutexGuard, f0) == 0); assert!(core::mem::offset_of!(T41_MutexGuard, f1) == rt::pick(4, 8)); };

/// `hls::fanout::Row`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T42_Row {
    pub f0: u64,
    pub f1: u64,
}
const _: () = { rt::check_layout::<T42_Row>(16, 8); assert!(core::mem::offset_of!(T42_Row, f0) == 0); assert!(core::mem::offset_of!(T42_Row, f1) == 8); };

/// `core::slice::RefSlice<std::sync::arc::Arc<hls::fanout::Live>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T44_RefSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T44_RefSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T44_RefSlice, f0) == 0); assert!(core::mem::offset_of!(T44_RefSlice, f1) == rt::pick(4, 8)); };

/// `core::slice::iter::Iter<std::sync::arc::Arc<hls::fanout::Live>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T43_Iter {
    pub f0: T44_RefSlice,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T43_Iter>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T43_Iter, f0) == 0); assert!(core::mem::offset_of!(T43_Iter, f1) == rt::pick(8, 16)); };

/// `core::str::RefStr`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T45_RefStr {
    pub f0: T17_RefSlice,
}
const _: () = { rt::check_layout::<T45_RefStr>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T45_RefStr, f0) == 0); };

/// `generated_7f443bcd057b90f4`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T46_generated_7f443bcd057b90f4(rt::Blob<{ 1 }, { 0 }, false>);
const _: () = { rt::check_layout::<T46_generated_7f443bcd057b90f4>(0, 1); };

impl T46_generated_7f443bcd057b90f4 {
}

impl rt::Enum for T46_generated_7f443bcd057b90f4 {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        rt::unreachable()
    }
}

/// `std::sync::arc::Arc<hls::fanout::Target>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T47_Arc {
    pub f0: *mut u8,
}
const _: () = { rt::check_layout::<T47_Arc>(rt::pick(4, 8), rt::pick(4, 8)); assert!(core::mem::offset_of!(T47_Arc, f0) == 0); };

/// `alloc::vec::Header<std::sync::arc::Arc<hls::fanout::Live>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T50_Header {
    pub f0: *mut u8,
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T50_Header>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T50_Header, f0) == 0); assert!(core::mem::offset_of!(T50_Header, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T50_Header, f2) == rt::pick(8, 16)); };

/// `alloc::vec::Vec<std::sync::arc::Arc<hls::fanout::Live>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T49_Vec {
    pub f0: T50_Header,
    pub f1: T3_Global,
}
const _: () = { rt::check_layout::<T49_Vec>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T49_Vec, f0) == 0); assert!(core::mem::offset_of!(T49_Vec, f1) == rt::pick(12, 24)); };

/// `hls::rendition::Handoff`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T48_Handoff {
    pub f0: u64,
    pub f1: T49_Vec,
}
const _: () = { rt::check_layout::<T48_Handoff>(rt::pick(24, 32), 8); assert!(core::mem::offset_of!(T48_Handoff, f0) == 0); assert!(core::mem::offset_of!(T48_Handoff, f1) == 8); };

/// `hls::rendition::Claim`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T51_Claim {
    pub f0: u64,
    pub f1: u64,
    pub f2: bool,
}
const _: () = { rt::check_layout::<T51_Claim>(24, 8); assert!(core::mem::offset_of!(T51_Claim, f0) == 0); assert!(core::mem::offset_of!(T51_Claim, f1) == 8); assert!(core::mem::offset_of!(T51_Claim, f2) == 16); };

/// `hls::rendition::Handle`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T52_Handle {
    pub f0: T15_Arc,
}
const _: () = { rt::check_layout::<T52_Handle>(rt::pick(4, 8), rt::pick(4, 8)); assert!(core::mem::offset_of!(T52_Handle, f0) == 0); };

/// `core::cell::UnsafeCell<hls::rendition::Claim>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T55_UnsafeCell {
    pub f0: T51_Claim,
}
const _: () = { rt::check_layout::<T55_UnsafeCell>(24, 8); assert!(core::mem::offset_of!(T55_UnsafeCell, f0) == 0); };

/// `std::sync::mutex::Mutex<hls::rendition::Claim, std::sync::mutex::Leveled>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T54_Mutex {
    pub f0: T9_UnsafeCell,
    pub f1: T55_UnsafeCell,
    pub f2: T14_PhantomData,
}
const _: () = { rt::check_layout::<T54_Mutex>(40, 8); assert!(core::mem::offset_of!(T54_Mutex, f0) == 0); assert!(core::mem::offset_of!(T54_Mutex, f1) == 16); assert!(core::mem::offset_of!(T54_Mutex, f2) == 40); };

/// `core::cell::UnsafeCell<hls::rendition::Metadata>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T57_UnsafeCell {
    pub f0: T18_Metadata,
}
const _: () = { rt::check_layout::<T57_UnsafeCell>(16, 8); assert!(core::mem::offset_of!(T57_UnsafeCell, f0) == 0); };

/// `std::sync::rw_lock::RwLock<hls::rendition::Metadata, std::sync::mutex::Leveled>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T56_RwLock {
    pub f0: T9_UnsafeCell,
    pub f1: T57_UnsafeCell,
    pub f2: T14_PhantomData,
}
const _: () = { rt::check_layout::<T56_RwLock>(32, 8); assert!(core::mem::offset_of!(T56_RwLock, f0) == 0); assert!(core::mem::offset_of!(T56_RwLock, f1) == 16); assert!(core::mem::offset_of!(T56_RwLock, f2) == 32); };

/// `hls::rendition::Rendition`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T53_Rendition {
    pub f0: T47_Arc,
    pub f1: T54_Mutex,
    pub f2: T56_RwLock,
    pub f3: T52_Handle,
}
const _: () = { rt::check_layout::<T53_Rendition>(88, 8); assert!(core::mem::offset_of!(T53_Rendition, f0) == 0); assert!(core::mem::offset_of!(T53_Rendition, f1) == 8); assert!(core::mem::offset_of!(T53_Rendition, f2) == 48); assert!(core::mem::offset_of!(T53_Rendition, f3) == 80); };

/// `hls::fanout::Watcher`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T61_Watcher {
    pub f2: T32_Option,
    pub f1: u64,
    pub f0: bool,
    pub f3: bool,
}
const _: () = { rt::check_layout::<T61_Watcher>(32, 8); assert!(core::mem::offset_of!(T61_Watcher, f2) == 0); assert!(core::mem::offset_of!(T61_Watcher, f1) == 16); assert!(core::mem::offset_of!(T61_Watcher, f0) == 24); assert!(core::mem::offset_of!(T61_Watcher, f3) == 25); };

/// `core::cell::UnsafeCell<hls::fanout::Watcher>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T60_UnsafeCell {
    pub f0: T61_Watcher,
}
const _: () = { rt::check_layout::<T60_UnsafeCell>(32, 8); assert!(core::mem::offset_of!(T60_UnsafeCell, f0) == 0); };

/// `std::sync::mutex::Mutex<hls::fanout::Watcher, std::sync::mutex::Leveled>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T59_Mutex {
    pub f0: T9_UnsafeCell,
    pub f1: T60_UnsafeCell,
    pub f2: T14_PhantomData,
}
const _: () = { rt::check_layout::<T59_Mutex>(48, 8); assert!(core::mem::offset_of!(T59_Mutex, f0) == 0); assert!(core::mem::offset_of!(T59_Mutex, f1) == 16); assert!(core::mem::offset_of!(T59_Mutex, f2) == 48); };

/// `core::cell::UnsafeCell<alloc::vec::Vec<std::sync::arc::Arc<hls::fanout::Live>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T63_UnsafeCell {
    pub f0: T49_Vec,
}
const _: () = { rt::check_layout::<T63_UnsafeCell>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T63_UnsafeCell, f0) == 0); };

/// `std::sync::mutex::Mutex<alloc::vec::Vec<std::sync::arc::Arc<hls::fanout::Live>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>, std::sync::mutex::Leveled>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T62_Mutex {
    pub f0: T9_UnsafeCell,
    pub f1: T63_UnsafeCell,
    pub f2: T14_PhantomData,
}
const _: () = { rt::check_layout::<T62_Mutex>(rt::pick(24, 40), rt::pick(4, 8)); assert!(core::mem::offset_of!(T62_Mutex, f0) == 0); assert!(core::mem::offset_of!(T62_Mutex, f1) == rt::pick(12, 16)); assert!(core::mem::offset_of!(T62_Mutex, f2) == rt::pick(24, 40)); };

/// `std::sync::arc::Arc<hls::fanout::Live>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T64_Arc {
    pub f0: *mut u8,
}
const _: () = { rt::check_layout::<T64_Arc>(rt::pick(4, 8), rt::pick(4, 8)); assert!(core::mem::offset_of!(T64_Arc, f0) == 0); };

/// `hls::fanout::Target`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T58_Target {
    pub f0: u64,
    pub f1: T59_Mutex,
    pub f2: T62_Mutex,
    pub f3: T64_Arc,
}
const _: () = { rt::check_layout::<T58_Target>(rt::pick(88, 104), 8); assert!(core::mem::offset_of!(T58_Target, f0) == 0); assert!(core::mem::offset_of!(T58_Target, f1) == 8); assert!(core::mem::offset_of!(T58_Target, f2) == 56); assert!(core::mem::offset_of!(T58_Target, f3) == rt::pick(80, 96)); };

/// `std::sync::mutex::MutexGuard<hls::fanout::Feed>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T65_MutexGuard {
    pub f0: *mut u8,
    pub f1: *mut u8,
}
const _: () = { rt::check_layout::<T65_MutexGuard>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T65_MutexGuard, f0) == 0); assert!(core::mem::offset_of!(T65_MutexGuard, f1) == rt::pick(4, 8)); };

/// `core::slice::RefSlice<std::sync::arc::Arc<hls::fanout::Target>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T67_RefSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T67_RefSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T67_RefSlice, f0) == 0); assert!(core::mem::offset_of!(T67_RefSlice, f1) == rt::pick(4, 8)); };

/// `core::slice::iter::Iter<std::sync::arc::Arc<hls::fanout::Target>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T66_Iter {
    pub f0: T67_RefSlice,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T66_Iter>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T66_Iter, f0) == 0); assert!(core::mem::offset_of!(T66_Iter, f1) == rt::pick(8, 16)); };

/// `std::sync::rw_lock::guards::RwLockWriteGuard<hls::rendition::Metadata>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T68_RwLockWriteGuard {
    pub f0: *mut u8,
    pub f1: *mut u8,
}
const _: () = { rt::check_layout::<T68_RwLockWriteGuard>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T68_RwLockWriteGuard, f0) == 0); assert!(core::mem::offset_of!(T68_RwLockWriteGuard, f1) == rt::pick(4, 8)); };

/// `std::sync::arc::counts::Observer<hls::rendition::Rendition>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T69_Observer {
    pub f0: *mut u8,
}
const _: () = { rt::check_layout::<T69_Observer>(rt::pick(4, 8), rt::pick(4, 8)); assert!(core::mem::offset_of!(T69_Observer, f0) == 0); };

/// `core::slice::RefSlice<hls::fanout::Count>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T71_RefSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T71_RefSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T71_RefSlice, f0) == 0); assert!(core::mem::offset_of!(T71_RefSlice, f1) == rt::pick(4, 8)); };

/// `core::slice::iter::Iter<hls::fanout::Count>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T70_Iter {
    pub f0: T71_RefSlice,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T70_Iter>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T70_Iter, f0) == 0); assert!(core::mem::offset_of!(T70_Iter, f1) == rt::pick(8, 16)); };

/// `core::slice::iter::Iter<u64>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T72_Iter {
    pub f0: T16_RefSlice,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T72_Iter>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T72_Iter, f0) == 0); assert!(core::mem::offset_of!(T72_Iter, f1) == rt::pick(8, 16)); };

/// `std::sync::arc::counts::Observer<hls::fanout::Fanout>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T73_Observer {
    pub f0: *mut u8,
}
const _: () = { rt::check_layout::<T73_Observer>(rt::pick(4, 8), rt::pick(4, 8)); assert!(core::mem::offset_of!(T73_Observer, f0) == 0); };

/// `std::sync::mutex::MutexGuard<hls::fanout::Window>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T74_MutexGuard {
    pub f0: *mut u8,
    pub f1: *mut u8,
}
const _: () = { rt::check_layout::<T74_MutexGuard>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T74_MutexGuard, f0) == 0); assert!(core::mem::offset_of!(T74_MutexGuard, f1) == rt::pick(4, 8)); };

/// `core::slice::RefSlice<hls::fanout::Row>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T76_RefSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T76_RefSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T76_RefSlice, f0) == 0); assert!(core::mem::offset_of!(T76_RefSlice, f1) == rt::pick(4, 8)); };

/// `core::slice::iter::Iter<hls::fanout::Row>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T75_Iter {
    pub f0: T76_RefSlice,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T75_Iter>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T75_Iter, f0) == 0); assert!(core::mem::offset_of!(T75_Iter, f1) == rt::pick(8, 16)); };

/// `core::panicking::LocationText`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T77_LocationText {
    pub f1: usize,
    pub f0: [u8; 277],
}
const _: () = { rt::check_layout::<T77_LocationText>(rt::pick(284, 288), rt::pick(4, 8)); assert!(core::mem::offset_of!(T77_LocationText, f1) == 0); assert!(core::mem::offset_of!(T77_LocationText, f0) == rt::pick(4, 8)); };

/// `alloc::vec::Header<hls::fanout::Row>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T83_Header {
    pub f0: *mut u8,
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T83_Header>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T83_Header, f0) == 0); assert!(core::mem::offset_of!(T83_Header, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T83_Header, f2) == rt::pick(8, 16)); };

/// `alloc::vec::Vec<hls::fanout::Row, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T82_Vec {
    pub f0: T83_Header,
    pub f1: T3_Global,
}
const _: () = { rt::check_layout::<T82_Vec>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T82_Vec, f0) == 0); assert!(core::mem::offset_of!(T82_Vec, f1) == rt::pick(12, 24)); };

/// `hls::fanout::Window`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T81_Window {
    pub f0: T82_Vec,
    pub f1: bool,
    pub f2: T32_Option,
}
const _: () = { rt::check_layout::<T81_Window>(rt::pick(32, 48), 8); assert!(core::mem::offset_of!(T81_Window, f0) == 0); assert!(core::mem::offset_of!(T81_Window, f1) == rt::pick(12, 24)); assert!(core::mem::offset_of!(T81_Window, f2) == rt::pick(16, 32)); };

/// `core::cell::UnsafeCell<hls::fanout::Window>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T80_UnsafeCell {
    pub f0: T81_Window,
}
const _: () = { rt::check_layout::<T80_UnsafeCell>(rt::pick(32, 48), 8); assert!(core::mem::offset_of!(T80_UnsafeCell, f0) == 0); };

/// `std::sync::mutex::Mutex<hls::fanout::Window, std::sync::mutex::Leveled>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T79_Mutex {
    pub f0: T9_UnsafeCell,
    pub f1: T80_UnsafeCell,
    pub f2: T14_PhantomData,
}
const _: () = { rt::check_layout::<T79_Mutex>(rt::pick(48, 64), 8); assert!(core::mem::offset_of!(T79_Mutex, f0) == 0); assert!(core::mem::offset_of!(T79_Mutex, f1) == 16); assert!(core::mem::offset_of!(T79_Mutex, f2) == rt::pick(48, 64)); };

/// `hls::fanout::Live`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T78_Live {
    pub f0: T79_Mutex,
}
const _: () = { rt::check_layout::<T78_Live>(rt::pick(48, 64), 8); assert!(core::mem::offset_of!(T78_Live, f0) == 0); };

/// `std::sync::arc::ArcInner<hls::fanout::Fanout>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T84_ArcInner {
    pub f0: usize,
    pub f1: usize,
    pub f2: T24_Fanout,
}
const _: () = { rt::check_layout::<T84_ArcInner>(rt::pick(104, 136), 8); assert!(core::mem::offset_of!(T84_ArcInner, f0) == 0); assert!(core::mem::offset_of!(T84_ArcInner, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T84_ArcInner, f2) == rt::pick(8, 16)); };

/// `hls::fanout::Count`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T85_Count {
    pub f0: u64,
    pub f1: u64,
}
const _: () = { rt::check_layout::<T85_Count>(16, 8); assert!(core::mem::offset_of!(T85_Count, f0) == 0); assert!(core::mem::offset_of!(T85_Count, f1) == 8); };

/// `core::slice::MutSlice<hls::fanout::Count>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T86_MutSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T86_MutSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T86_MutSlice, f0) == 0); assert!(core::mem::offset_of!(T86_MutSlice, f1) == rt::pick(4, 8)); };

/// `generated_5515cc7a453fbe40<[u8; 277], usize>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T87_generated_5515cc7a453fbe40 {
    pub f0: [u8; 277],
    pub f1: usize,
}
const _: () = { rt::check_layout::<T87_generated_5515cc7a453fbe40>(rt::pick(284, 288), rt::pick(4, 8)); assert!(core::mem::offset_of!(T87_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T87_generated_5515cc7a453fbe40, f1) == 280); };

/// `core::slice::MutSlice<u8>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T88_MutSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T88_MutSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T88_MutSlice, f0) == 0); assert!(core::mem::offset_of!(T88_MutSlice, f1) == rt::pick(4, 8)); };

/// `generated_5515cc7a453fbe40<core::slice::RefSlice<u8>, core::slice::RefSlice<u8>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T89_generated_5515cc7a453fbe40 {
    pub f0: T17_RefSlice,
    pub f1: T17_RefSlice,
}
const _: () = { rt::check_layout::<T89_generated_5515cc7a453fbe40>(rt::pick(16, 32), rt::pick(4, 8)); assert!(core::mem::offset_of!(T89_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T89_generated_5515cc7a453fbe40, f1) == rt::pick(8, 16)); };

/// `std::sync::arc::ArcInner<hls::fanout::Target>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T90_ArcInner {
    pub f0: usize,
    pub f1: usize,
    pub f2: T58_Target,
}
const _: () = { rt::check_layout::<T90_ArcInner>(rt::pick(96, 120), 8); assert!(core::mem::offset_of!(T90_ArcInner, f0) == 0); assert!(core::mem::offset_of!(T90_ArcInner, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T90_ArcInner, f2) == rt::pick(8, 16)); };

/// `std::sync::arc::ArcInner<hls::rendition::Rendition>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T91_ArcInner {
    pub f0: usize,
    pub f1: usize,
    pub f2: T53_Rendition,
}
const _: () = { rt::check_layout::<T91_ArcInner>(rt::pick(96, 104), 8); assert!(core::mem::offset_of!(T91_ArcInner, f0) == 0); assert!(core::mem::offset_of!(T91_ArcInner, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T91_ArcInner, f2) == rt::pick(8, 16)); };

/// `core::alloc::allocator::AllocError`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T93_AllocError {
}
const _: () = { rt::check_layout::<T93_AllocError>(0, 1); };

/// `core::result::Result<raw_pointer, core::alloc::allocator::AllocError>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T92_Result(rt::Blob<{ rt::pick(4, 8) }, { 2 }, true>);
const _: () = { rt::check_layout::<T92_Result>(rt::pick(8, 16), rt::pick(4, 8)); };

impl T92_Result {
    #[inline(always)]
    pub const unsafe fn v0(f0: *mut u8) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put(start, 4, f0); rt::put_tag(start, 0, 4, 0, true); } else { rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 0, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T93_AllocError) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put(start, 4, f0); rt::put_tag(start, 0, 4, 1, true); } else { rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 1, true); }
        it
    }

}

impl rt::Enum for T92_Result {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } }
    }
}

/// `std::sync::arc::counts::Observer<hls::fanout::Target>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T94_Observer {
    pub f0: *mut u8,
}
const _: () = { rt::check_layout::<T94_Observer>(rt::pick(4, 8), rt::pick(4, 8)); assert!(core::mem::offset_of!(T94_Observer, f0) == 0); };

/// `std::sync::arc::counts::Observer<hls::fanout::Live>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T95_Observer {
    pub f0: *mut u8,
}
const _: () = { rt::check_layout::<T95_Observer>(rt::pick(4, 8), rt::pick(4, 8)); assert!(core::mem::offset_of!(T95_Observer, f0) == 0); };

/// `generated_2ddfb47c19085556<[u8; 256], usize, usize>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T96_generated_2ddfb47c19085556 {
    pub f0: [u8; 256],
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T96_generated_2ddfb47c19085556>(rt::pick(264, 272), rt::pick(4, 8)); assert!(core::mem::offset_of!(T96_generated_2ddfb47c19085556, f0) == 0); assert!(core::mem::offset_of!(T96_generated_2ddfb47c19085556, f1) == 256); assert!(core::mem::offset_of!(T96_generated_2ddfb47c19085556, f2) == rt::pick(260, 264)); };

/// `generated_5515cc7a453fbe40<[u8; 11], usize>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T97_generated_5515cc7a453fbe40 {
    pub f0: [u8; 11],
    pub f1: usize,
}
const _: () = { rt::check_layout::<T97_generated_5515cc7a453fbe40>(rt::pick(16, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T97_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T97_generated_5515cc7a453fbe40, f1) == rt::pick(12, 16)); };

/// `std::sync::arc::ArcInner<hls::fanout::Live>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T98_ArcInner {
    pub f0: usize,
    pub f1: usize,
    pub f2: T78_Live,
}
const _: () = { rt::check_layout::<T98_ArcInner>(rt::pick(56, 80), 8); assert!(core::mem::offset_of!(T98_ArcInner, f0) == 0); assert!(core::mem::offset_of!(T98_ArcInner, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T98_ArcInner, f2) == rt::pick(8, 16)); };

/// `core::marker::PhantomData<non_null>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T100_PhantomData {
}
const _: () = { rt::check_layout::<T100_PhantomData>(0, 1); };

/// `std::sync::arc::counts::Counts<hls::fanout::Target>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T99_Counts {
    pub f0: *mut u8,
    pub f1: T100_PhantomData,
}
const _: () = { rt::check_layout::<T99_Counts>(rt::pick(4, 8), rt::pick(4, 8)); assert!(core::mem::offset_of!(T99_Counts, f0) == 0); assert!(core::mem::offset_of!(T99_Counts, f1) == rt::pick(4, 8)); };

/// `alloc::alloc::Ledger`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T101_Ledger {
    pub f0: u8,
}
const _: () = { rt::check_layout::<T101_Ledger>(1, 1); assert!(core::mem::offset_of!(T101_Ledger, f0) == 0); };

/// `hls::export::impl-Cursor::bandwidth`
pub unsafe fn f0_bandwidth(mut _0: *mut u8) -> u64 {
    let mut _1: u64;
    let mut _2: T18_Metadata;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    _5 = _0;
    _4 = f20_deref(_5);
    _3 = _4;
    _2 = f21_metadata(_3);
    _1 = _2.f0;
    return _1;
}

/// `hls::export::impl-Cursor::demand`
pub unsafe fn f1_demand(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    _4 = _0;
    _3 = f20_deref(_4);
    _2 = _3;
    _1 = f22_demand(_2);
    return _1;
}

/// `hls::export::impl-Cursor::expire`
pub unsafe fn f2_expire(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    _4 = _0;
    _3 = f20_deref(_4);
    _2 = _3;
    _1 = f23_expire(_2);
    return _1;
}

/// `hls::export::impl-Cursor::list`
pub unsafe fn f3_list(mut _0: *mut u8, mut _1: u64, mut _2: bool) -> bool {
    let mut _3: bool;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    _6 = _0;
    _5 = f20_deref(_6);
    _4 = _5;
    _3 = f24_list(_4, _1, _2);
    return _3;
}

/// `hls::export::impl-Cursor::release`
pub unsafe fn f4_release(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: ();
    _3 = _0;
    _2 = f20_deref(_3);
    _1 = _2;
    _4 = f25_release(_1);
    return ();
}

/// `hls::export::impl-Cursor::snapshot`
pub unsafe fn f5_snapshot(mut _0: *mut u8) -> T0_Snapshot {
    let mut _1: T0_Snapshot;
    let mut _2: *mut u8;
    let mut _3: T1_Vec;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: ();
    let mut _9: T1_Vec;
    {
        let mut storage = core::mem::MaybeUninit::<T1_Vec>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _3 = f26_new();
        _2.cast::<T1_Vec>().write(_3);
        _6 = _0;
        _5 = f20_deref(_6);
        _4 = _5;
        _7 = _2;
        _8 = f27_write(_4, _7);
        _9 = _2.cast::<T1_Vec>().read();
        _1 = T0_Snapshot { f0: _9 };
    }
    return _1;
}

/// `hls::export::impl-Exporter::configure`
pub unsafe fn f6_configure(mut _0: *mut u8, mut _1: u64, mut _2: u64, mut _3: u64) -> () {
    let mut _4: *mut u8;
    let mut _5: T21_Option;
    let mut _6: T18_Metadata;
    let mut _7: T6_Arc;
    let mut _8: *mut u8;
    let mut _9: T19_MutexGuard;
    let mut _10: T22_Option;
    let mut _11: T23_RefSlice;
    let mut _12: *mut u8;
    let mut _13: *mut u8;
    let mut _14: *mut u8;
    let mut _15: *mut u8;
    let mut _16: usize;
    let mut _17: T6_Arc;
    let mut _18: *mut u8;
    let mut _19: *mut u8;
    let mut _20: *mut u8;
    let mut _21: T20_Location;
    let mut _22: T15_Arc;
    let mut _23: *mut u8;
    let mut _24: *mut u8;
    let mut _25: *mut u8;
    let mut _26: *mut u8;
    let mut _27: ();
    let mut _28: ();
    let mut _29: T19_MutexGuard;
    let mut _33: u32;
    {
        let mut storage = core::mem::MaybeUninit::<T19_MutexGuard>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _8 = _0;
        _9 = f28_lock(_8);
        _4.cast::<T19_MutexGuard>().write(_9);
        _13 = _4;
        _14 = _13;
        _12 = f29_deref(_14);
        _15 = _12;
        _11 = f30_deref(_15);
        _10 = f31_find(_11, _1);
        _33 = rt::Enum::variant_of(&_10);
        match _33 as u32 {
            1 => {
                _16 = rt::field::<_, usize>(&_10, 1, rt::pick(4, 8));
                _19 = _4;
                _18 = f32_deref_mut(_19);
                _20 = _18;
                _21 = T20_Location::v0();
                _17 = f33_swap_remove(_20, _16, _21);
                _5 = T21_Option::v1(_17);
            }
            0 => {
                _5 = T21_Option::v0();
            }
            _ => {
                rt::unreachable();
            }
        }
        _6 = T18_Metadata { f0: _2, f1: _3 };
        _23 = _0.wrapping_add(rt::pick(24, 40));
        _22 = f34_clone(_23);
        _7 = f35_new(_22, _1, _6, _5);
        _25 = _4;
        _24 = f32_deref_mut(_25);
        _26 = _24;
        _27 = f36_push(_26, _7);
        _29 = _4.cast::<T19_MutexGuard>().read();
        _28 = f37_unlock(_29);
    }
    return ();
}

/// `hls::export::impl-Exporter::cursor`
pub unsafe fn f7_cursor(mut _0: *mut u8, mut _1: u64) -> T4_Option {
    let mut _2: T4_Option;
    let mut _3: *mut u8;
    let mut _4: T4_Option;
    let mut _5: *mut u8;
    let mut _6: T19_MutexGuard;
    let mut _7: T22_Option;
    let mut _8: T23_RefSlice;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: usize;
    let mut _14: T5_Cursor;
    let mut _15: T6_Arc;
    let mut _16: *mut u8;
    let mut _17: T23_RefSlice;
    let mut _18: *mut u8;
    let mut _19: *mut u8;
    let mut _20: *mut u8;
    let mut _21: usize;
    let mut _22: ();
    let mut _23: T19_MutexGuard;
    let mut _24: *mut u8;
    let mut _26: usize;
    let mut _27: u32;
    let mut _30: *mut u8;
    {
        let mut storage = core::mem::MaybeUninit::<T19_MutexGuard>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        _5 = _0;
        _6 = f28_lock(_5);
        _3.cast::<T19_MutexGuard>().write(_6);
        _10 = _3;
        _11 = _10;
        _9 = f29_deref(_11);
        _12 = _9;
        _8 = f30_deref(_12);
        _7 = f31_find(_8, _1);
        _27 = rt::Enum::variant_of(&_7);
        match _27 as u32 {
            1 => {
                _13 = rt::field::<_, usize>(&_7, 1, rt::pick(4, 8));
                _19 = _3;
                _18 = f29_deref(_19);
                _20 = _18;
                _17 = f30_deref(_20);
                _21 = _13;
                _26 = _17.f1;
                _24 = _17.f0;
                _26 = rt::Int::sub(_26, _21);
                _26 = rt::Int::sub(_26, 1usize);
                _30 = _24.cast::<T6_Arc>().wrapping_add(_21).cast::<u8>();
                _16 = _30;
                _15 = f38_clone(_16);
                _14 = T5_Cursor { f0: _15 };
                _4 = T4_Option::v1(_14);
            }
            0 => {
                _4 = T4_Option::v0();
            }
            _ => {
                rt::unreachable();
            }
        }
        _23 = _3.cast::<T19_MutexGuard>().read();
        _22 = f37_unlock(_23);
        _2 = _4;
    }
    return _2;
}

/// `hls::export::impl-Exporter::cut`
pub unsafe fn f8_cut(mut _0: *mut u8) -> () {
    let mut _1: T19_MutexGuard;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: ();
    let mut _7: ();
    _2 = _0;
    _1 = f28_lock(_2);
    _5 = _0.wrapping_add(rt::pick(24, 40));
    _4 = f39_deref(_5);
    _3 = _4;
    _6 = f40_cut(_3);
    _7 = f37_unlock(_1);
    return ();
}

/// `hls::export::impl-Exporter::fail`
pub unsafe fn f9_fail(mut _0: *mut u8, mut _1: u64) -> () {
    let mut _2: T19_MutexGuard;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: ();
    let mut _8: ();
    _3 = _0;
    _2 = f28_lock(_3);
    _6 = _0.wrapping_add(rt::pick(24, 40));
    _5 = f39_deref(_6);
    _4 = _5;
    _7 = f41_fail(_4, _1);
    _8 = f37_unlock(_2);
    return ();
}

/// `hls::export::impl-Exporter::new`
pub unsafe fn f10_new(mut _0: usize) -> T7_Exporter {
    let mut _1: T7_Exporter;
    let mut _2: T8_Mutex;
    let mut _3: T12_Vec;
    let mut _4: T15_Arc;
    let mut _5: T24_Fanout;
    _3 = f42_new();
    _2 = f43_with_level(_3);
    _5 = f44_new(_0);
    _4 = f45_new(_5);
    _1 = T7_Exporter { f0: _2, f1: _4 };
    return _1;
}

/// `hls::export::impl-Exporter::refresh`
pub unsafe fn f11_refresh(mut _0: *mut u8, mut _1: u64, mut _2: u64, mut _3: u64) -> bool {
    let mut _4: bool;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: T19_MutexGuard;
    let mut _9: T23_RefSlice;
    let mut _10: *mut u8;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: *mut u8;
    let mut _14: T22_Option;
    let mut _15: usize;
    let mut _16: *mut u8;
    let mut _17: *mut u8;
    let mut _18: T23_RefSlice;
    let mut _19: *mut u8;
    let mut _20: *mut u8;
    let mut _21: *mut u8;
    let mut _22: usize;
    let mut _23: *mut u8;
    let mut _24: T18_Metadata;
    let mut _25: ();
    let mut _26: ();
    let mut _27: T19_MutexGuard;
    let mut _28: *mut u8;
    let mut _29: *mut u8;
    let mut _31: usize;
    let mut _32: u32;
    let mut _35: *mut u8;
    {
        let mut storage = core::mem::MaybeUninit::<T19_MutexGuard>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T22_Option>::uninit();
            _6 = (&raw mut storage).cast::<u8>();
            _7 = _0;
            _8 = f28_lock(_7);
            _5.cast::<T19_MutexGuard>().write(_8);
            _11 = _5;
            _12 = _11;
            _10 = f29_deref(_12);
            _13 = _10;
            _9 = f30_deref(_13);
            _14 = f31_find(_9, _1);
            _6.cast::<T22_Option>().write(_14);
            'b0: {
                'b1: {
                    _32 = <T22_Option as rt::Enum>::variant(_6, true);
                    match _32 as u32 {
                        1 => {
                        }
                        _ => {
                            break 'b1;
                        }
                    }
                    _15 = _6.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
                    _20 = _5;
                    _19 = f29_deref(_20);
                    _21 = _19;
                    _18 = f30_deref(_21);
                    _22 = _15;
                    _31 = _18.f1;
                    _29 = _18.f0;
                    _31 = rt::Int::sub(_31, _22);
                    _31 = rt::Int::sub(_31, 1usize);
                    _35 = _29.cast::<T6_Arc>().wrapping_add(_22).cast::<u8>();
                    _23 = _35;
                    _17 = f20_deref(_23);
                    _16 = _17;
                    _24 = T18_Metadata { f0: _2, f1: _3 };
                    _25 = f46_refresh(_16, _24);
                    break 'b0;
                }
            }
            _27 = _5.cast::<T19_MutexGuard>().read();
            _26 = f37_unlock(_27);
            _28 = _6;
            _4 = f47_is_some(_28);
        }
    }
    return _4;
}

/// `hls::export::impl-Exporter::remove`
pub unsafe fn f12_remove(mut _0: *mut u8, mut _1: u64) -> bool {
    let mut _2: bool;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: T19_MutexGuard;
    let mut _7: T23_RefSlice;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: *mut u8;
    let mut _12: T22_Option;
    let mut _13: usize;
    let mut _14: *mut u8;
    let mut _15: *mut u8;
    let mut _16: *mut u8;
    let mut _17: *mut u8;
    let mut _18: T20_Location;
    let mut _19: T6_Arc;
    let mut _20: ();
    let mut _21: T19_MutexGuard;
    let mut _22: *mut u8;
    let mut _23: *mut u8;
    let mut _26: u32;
    let mut _27: ();
    {
        let mut storage = core::mem::MaybeUninit::<T19_MutexGuard>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T22_Option>::uninit();
            _4 = (&raw mut storage).cast::<u8>();
            _5 = _0;
            _6 = f28_lock(_5);
            _3.cast::<T19_MutexGuard>().write(_6);
            _9 = _3;
            _10 = _9;
            _8 = f29_deref(_10);
            _11 = _8;
            _7 = f30_deref(_11);
            _12 = f31_find(_7, _1);
            _4.cast::<T22_Option>().write(_12);
            'b0: {
                'b1: {
                    _26 = <T22_Option as rt::Enum>::variant(_4, true);
                    match _26 as u32 {
                        1 => {
                        }
                        _ => {
                            break 'b1;
                        }
                    }
                    _13 = _4.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
                    {
                        let mut storage = core::mem::MaybeUninit::<T6_Arc>::uninit();
                        _14 = (&raw mut storage).cast::<u8>();
                        _16 = _3;
                        _15 = f32_deref_mut(_16);
                        _17 = _15;
                        _18 = T20_Location::v0();
                        _19 = f33_swap_remove(_17, _13, _18);
                        _14.cast::<T6_Arc>().write(_19);
                        _23 = _14;
                        _27 = f48_drop(_23);
                    }
                    break 'b0;
                }
            }
            _21 = _3.cast::<T19_MutexGuard>().read();
            _20 = f37_unlock(_21);
            _22 = _4;
            _2 = f47_is_some(_22);
        }
    }
    return _2;
}

/// `hls::export::impl-Exporter::set_generation`
pub unsafe fn f13_set_generation(mut _0: *mut u8, mut _1: u64) -> () {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T32_Option;
    let mut _6: bool;
    let mut _7: ();
    _4 = _0.wrapping_add(rt::pick(24, 40));
    _3 = f39_deref(_4);
    _2 = _3;
    _6 = _1 == 18446744073709551615u64;
    if _6 {
        _5 = T32_Option::v0();
    } else {
        _5 = T32_Option::v1(_1);
    }
    _7 = f49_set_generation(_2, _5);
    return ();
}

/// `hls::export::impl-Exporter::snapshot`
pub unsafe fn f14_snapshot(mut _0: *mut u8) -> T0_Snapshot {
    let mut _1: T0_Snapshot;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: T1_Vec;
    let mut _5: *mut u8;
    let mut _6: T19_MutexGuard;
    let mut _7: T33_Iter;
    let mut _8: T23_RefSlice;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: T34_Option;
    let mut _14: *mut u8;
    let mut _15: *mut u8;
    let mut _16: *mut u8;
    let mut _17: *mut u8;
    let mut _18: *mut u8;
    let mut _19: *mut u8;
    let mut _20: ();
    let mut _21: *mut u8;
    let mut _22: *mut u8;
    let mut _23: *mut u8;
    let mut _24: *mut u8;
    let mut _25: ();
    let mut _26: ();
    let mut _27: T19_MutexGuard;
    let mut _28: T1_Vec;
    let mut _29: *mut u8;
    let mut _32: u32;
    let mut _33: ();
    {
        let mut storage = core::mem::MaybeUninit::<T1_Vec>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T19_MutexGuard>::uninit();
            _3 = (&raw mut storage).cast::<u8>();
            _4 = f26_new();
            _2.cast::<T1_Vec>().write(_4);
            _5 = _0;
            _6 = f28_lock(_5);
            _3.cast::<T19_MutexGuard>().write(_6);
            _10 = _3;
            _9 = f29_deref(_10);
            _11 = _9;
            _8 = f30_deref(_11);
            _7 = f50_iter(_8);
            'b0: {
                'b1: {
                    {
                        let mut storage = core::mem::MaybeUninit::<T33_Iter>::uninit();
                        _12 = (&raw mut storage).cast::<u8>();
                        _12.cast::<T33_Iter>().write(_7);
                        'b2: {
                            'l3: loop {
                                _14 = _12;
                                _13 = f51_next(_14);
                                _32 = rt::Enum::variant_of(&_13);
                                match _32 as u32 {
                                    1 => {
                                        _15 = rt::field::<_, *mut u8>(&_13, 1, 0);
                                        _18 = _15;
                                        _17 = f20_deref(_18);
                                        _16 = _17;
                                        _19 = _2;
                                        _20 = f27_write(_16, _19);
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
                        _29 = _12;
                        _33 = f52_drop(_29);
                    }
                    break 'b0;
                }
            }
            _23 = _0.wrapping_add(rt::pick(24, 40));
            _22 = f39_deref(_23);
            _21 = _22;
            _24 = _2;
            _25 = f53_write(_21, _24);
            _27 = _3.cast::<T19_MutexGuard>().read();
            _26 = f37_unlock(_27);
            _28 = _2.cast::<T1_Vec>().read();
            _1 = T0_Snapshot { f0: _28 };
        }
    }
    return _1;
}

/// `hls::export::impl-Snapshot::words`
pub unsafe fn f15_words(mut _0: *mut u8) -> T16_RefSlice {
    let mut _1: T16_RefSlice;
    let mut _2: T16_RefSlice;
    let mut _3: T16_RefSlice;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _7: usize;
    _4 = _0;
    _3 = f54_as_slice(_4);
    _7 = _3.f1;
    _5 = _3.f0;
    _2 = T16_RefSlice { f0: _5, f1: _7 };
    _7 = _2.f1;
    _5 = _2.f0;
    _1 = T16_RefSlice { f0: _5, f1: _7 };
    return _1;
}

/// `hls::cases::hls_cases`
pub unsafe fn f16_hls_cases(mut _0: T17_RefSlice) -> u64 {
    let mut _1: u64;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: u64;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: T7_Exporter;
    let mut _9: T35_Vec;
    let mut _10: T37_Iter;
    let mut _11: *mut u8;
    let mut _12: T34_Option;
    let mut _13: *mut u8;
    let mut _14: *mut u8;
    let mut _15: u64;
    let mut _16: u64;
    let mut _17: u64;
    let mut _18: u8;
    let mut _19: u8;
    let mut _20: u8;
    let mut _21: u8;
    let mut _22: u8;
    let mut _23: *mut u8;
    let mut _24: u64;
    let mut _25: ();
    let mut _26: bool;
    let mut _27: *mut u8;
    let mut _28: bool;
    let mut _29: *mut u8;
    let mut _30: T4_Option;
    let mut _31: *mut u8;
    let mut _32: T5_Cursor;
    let mut _33: *mut u8;
    let mut _34: ();
    let mut _35: bool;
    let mut _36: usize;
    let mut _37: *mut u8;
    let mut _38: *mut u8;
    let mut _40: *mut u8;
    let mut _41: usize;
    let mut _42: u64;
    let mut _43: T20_Location;
    let mut _44: T5_Cursor;
    let mut _45: *mut u8;
    let mut _46: u64;
    let mut _47: bool;
    let mut _48: ();
    let mut _50: bool;
    let mut _51: *mut u8;
    let mut _52: ();
    let mut _54: bool;
    let mut _55: *mut u8;
    let mut _56: ();
    let mut _57: u8;
    let mut _58: T4_Option;
    let mut _59: *mut u8;
    let mut _60: *mut u8;
    let mut _61: T5_Cursor;
    let mut _62: u64;
    let mut _63: u8;
    let mut _64: bool;
    let mut _65: *mut u8;
    let mut _66: bool;
    let mut _67: u64;
    let mut _68: bool;
    let mut _69: *mut u8;
    let mut _70: *mut u8;
    let mut _71: ();
    let mut _72: bool;
    let mut _73: *mut u8;
    let mut _74: *mut u8;
    let mut _75: u64;
    let mut _76: *mut u8;
    let mut _77: *mut u8;
    let mut _78: *mut u8;
    let mut _79: T0_Snapshot;
    let mut _80: bool;
    let mut _81: *mut u8;
    let mut _82: ();
    let mut _83: T5_Cursor;
    let mut _84: u64;
    let mut _85: u64;
    let mut _86: *mut u8;
    let mut _87: *mut u8;
    let mut _88: *mut u8;
    let mut _89: T0_Snapshot;
    let mut _90: bool;
    let mut _91: *mut u8;
    let mut _94: u32;
    let mut _95: ();
    {
        let mut storage = core::mem::MaybeUninit::<T7_Exporter>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T35_Vec>::uninit();
            _3 = (&raw mut storage).cast::<u8>();
            _7 = f55_len(_0);
            _6 = rt::Int::rem(_7, 4usize);
            _5 = rt::Int::add(_6, 1usize);
            _8 = f10_new(_5);
            _2.cast::<T7_Exporter>().write(_8);
            _9 = f56_new();
            _3.cast::<T35_Vec>().write(_9);
            _4 = 14695981039346656037u64;
            _10 = f57_into_iter(_0);
            'b0: {
                'b1: {
                    {
                        let mut storage = core::mem::MaybeUninit::<T37_Iter>::uninit();
                        _11 = (&raw mut storage).cast::<u8>();
                        _11.cast::<T37_Iter>().write(_10);
                        'b2: {
                            'l3: loop {
                                _13 = _11;
                                _12 = f58_next(_13);
                                _94 = rt::Enum::variant_of(&_12);
                                match _94 as u32 {
                                    1 => {
                                        _14 = rt::field::<_, *mut u8>(&_12, 1, 0);
                                        _19 = _14.read();
                                        _18 = rt::Int::div(_19, 16u8);
                                        _15 = _18 as u64;
                                        _16 = rt::Int::rem(_15, 3u64);
                                        _22 = _14.read();
                                        _20 = rt::Int::rem(_22, 16u8);
                                        'b4: {
                                            _21 = _20;
                                            match _21 as u8 {
                                                0 | 1 => {
                                                    'b5: {
                                                        _23 = _2;
                                                        _24 = rt::Int::rem(_4, 5u64);
                                                        _25 = f6_configure(_23, _16, _15, _24);
                                                        _17 = 0u64;
                                                        break 'b4;
                                                    }
                                                }
                                                2 => {
                                                    'b6: {
                                                        _27 = _2;
                                                        _26 = f11_refresh(_27, _16, _15, 7u64);
                                                        _17 = _26 as u64;
                                                        break 'b4;
                                                    }
                                                }
                                                3 => {
                                                    'b7: {
                                                        _29 = _2;
                                                        _28 = f12_remove(_29, _16);
                                                        _17 = _28 as u64;
                                                        break 'b4;
                                                    }
                                                }
                                                4 | 5 => {
                                                    'b8: {
                                                        _31 = _2;
                                                        _30 = f7_cursor(_31, _16);
                                                        _94 = rt::Enum::variant_of(&_30);
                                                        match _94 as u32 {
                                                            1 => {
                                                                _32 = rt::field::<_, T5_Cursor>(&_30, 1, 0);
                                                                _33 = _3;
                                                                _34 = f59_push(_33, _32);
                                                                _37 = _3;
                                                                _36 = f60_len(_37);
                                                                _35 = _36 > 4usize;
                                                                if _35 {
                                                                    {
                                                                        let mut storage = core::mem::MaybeUninit::<T5_Cursor>::uninit();
                                                                        _38 = (&raw mut storage).cast::<u8>();
                                                                        _42 = rt::Int::rem(_15, 4u64);
                                                                        _41 = rt::exact!(_42, u64, usize);
                                                                        _40 = _3;
                                                                        _43 = T20_Location::v0();
                                                                        _44 = f61_swap_remove(_40, _41, _43);
                                                                        _38.cast::<T5_Cursor>().write(_44);
                                                                        _91 = _38;
                                                                        _95 = f17_drop(_91);
                                                                    }
                                                                }
                                                                _17 = 1u64;
                                                            }
                                                            0 => {
                                                                _17 = 0u64;
                                                            }
                                                            _ => {
                                                                rt::unreachable();
                                                            }
                                                        }
                                                        break 'b4;
                                                    }
                                                }
                                                6 => {
                                                    'b9: {
                                                        _45 = _2;
                                                        _47 = _15 == 15u64;
                                                        if _47 {
                                                            _46 = 18446744073709551615u64;
                                                        } else {
                                                            _46 = rt::Int::rem(_15, 4u64);
                                                        }
                                                        _48 = f13_set_generation(_45, _46);
                                                        _17 = 0u64;
                                                        break 'b4;
                                                    }
                                                }
                                                7 => {
                                                    'b10: {
                                                        _50 = _15 > 13u64;
                                                        if _50 {
                                                        } else {
                                                            break 'b10;
                                                        }
                                                        _51 = _2;
                                                        _52 = f8_cut(_51);
                                                        _17 = 0u64;
                                                        break 'b4;
                                                    }
                                                    'b11: {
                                                        _54 = _15 > 11u64;
                                                        if _54 {
                                                        } else {
                                                            break 'b11;
                                                        }
                                                        _55 = _2;
                                                        _56 = f9_fail(_55, _15);
                                                        _17 = 0u64;
                                                        break 'b4;
                                                    }
                                                }
                                                _ => {
                                                }
                                            }
                                            'b12: {
                                                _57 = _20;
                                                _59 = _3;
                                                _58 = f62_pop(_59);
                                                _94 = rt::Enum::variant_of(&_58);
                                                match _94 as u32 {
                                                    1 => {
                                                        {
                                                            let mut storage = core::mem::MaybeUninit::<T5_Cursor>::uninit();
                                                            _60 = (&raw mut storage).cast::<u8>();
                                                            _90 = false;
                                                            _61 = rt::field::<_, T5_Cursor>(&_58, 1, 0);
                                                            _60.cast::<T5_Cursor>().write(_61);
                                                            _90 = true;
                                                            _63 = _57;
                                                            match _63 as u8 {
                                                                7 | 8 | 9 | 10 => {
                                                                    _65 = _60;
                                                                    _67 = rt::Int::rem(_15, 4u64);
                                                                    _66 = _67 == 1u64;
                                                                    _64 = f3_list(_65, _15, _66);
                                                                    _62 = _64 as u64;
                                                                }
                                                                11 => {
                                                                    _69 = _60;
                                                                    _68 = f1_demand(_69);
                                                                    _62 = _68 as u64;
                                                                }
                                                                12 => {
                                                                    _70 = _60;
                                                                    _71 = f4_release(_70);
                                                                    _62 = 0u64;
                                                                }
                                                                13 => {
                                                                    _73 = _60;
                                                                    _72 = f2_expire(_73);
                                                                    _62 = _72 as u64;
                                                                }
                                                                14 => {
                                                                    _74 = _60;
                                                                    _62 = f0_bandwidth(_74);
                                                                }
                                                                _ => {
                                                                    {
                                                                        let mut storage = core::mem::MaybeUninit::<T0_Snapshot>::uninit();
                                                                        _77 = (&raw mut storage).cast::<u8>();
                                                                        _75 = _4;
                                                                        _78 = _60;
                                                                        _79 = f5_snapshot(_78);
                                                                        _77.cast::<T0_Snapshot>().write(_79);
                                                                        _76 = _77;
                                                                        _62 = f63_fold_all(_75, _76);
                                                                        _91 = _77;
                                                                        _95 = f18_drop(_91);
                                                                    }
                                                                }
                                                            }
                                                            _80 = _15 < 14u64;
                                                            if _80 {
                                                                _81 = _3;
                                                                _83 = _60.cast::<T5_Cursor>().read();
                                                                _90 = false;
                                                                _82 = f59_push(_81, _83);
                                                            }
                                                            _17 = _62;
                                                            if _90 {
                                                                _91 = _60;
                                                                _95 = f17_drop(_91);
                                                            }
                                                            _90 = false;
                                                        }
                                                    }
                                                    0 => {
                                                        _17 = 1000u64;
                                                    }
                                                    _ => {
                                                        rt::unreachable();
                                                    }
                                                }
                                                break 'b4;
                                            }
                                        }
                                        {
                                            let mut storage = core::mem::MaybeUninit::<T0_Snapshot>::uninit();
                                            _87 = (&raw mut storage).cast::<u8>();
                                            _85 = f64_fold(_4, _17);
                                            _88 = _2;
                                            _89 = f14_snapshot(_88);
                                            _87.cast::<T0_Snapshot>().write(_89);
                                            _86 = _87;
                                            _84 = f63_fold_all(_85, _86);
                                            _4 = _84;
                                            _91 = _87;
                                            _95 = f18_drop(_91);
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
                        _91 = _11;
                        _95 = f65_drop(_91);
                    }
                    break 'b0;
                }
            }
            _1 = _4;
            _91 = _3;
            _95 = f66_drop(_91);
            _91 = _2;
            _95 = f19_drop(_91);
        }
    }
    return _1;
}

/// `hls::export::impl-Drop-for-Cursor::drop`
pub unsafe fn f17_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f48_drop(_1);
    return ();
}

/// `hls::export::Snapshot::impl-Drop::drop`
#[inline]
pub unsafe fn f18_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f67_drop(_1);
    return ();
}

/// `hls::export::impl-Drop-for-Exporter::drop`
pub unsafe fn f19_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f68_drop(_1);
    _1 = _0.wrapping_add(rt::pick(24, 40));
    _5 = f69_drop(_1);
    return ();
}

/// `std::sync::arc::impl-Deref-for-Arc-T::deref<hls::rendition::Rendition>`
pub unsafe fn f20_deref(mut _0: *mut u8) -> *mut u8 {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    _3 = rt::non_null(_0.cast::<*mut u8>().read());
    _2 = _3;
    _1 = _2.wrapping_add(rt::pick(8, 16));
    return _1;
}

/// `hls::rendition::impl-Rendition::metadata`
pub unsafe fn f21_metadata(mut _0: *mut u8) -> T18_Metadata {
    let mut _1: T18_Metadata;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: T38_RwLockReadGuard;
    let mut _7: *mut u8;
    let mut _11: ();
    {
        let mut storage = core::mem::MaybeUninit::<T38_RwLockReadGuard>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        _4 = _0.wrapping_add(48);
        _6 = f70_read(_4);
        _3.cast::<T38_RwLockReadGuard>().write(_6);
        _5 = _3;
        _2 = f71_deref(_5);
        _1 = _2.cast::<T18_Metadata>().read();
        _7 = _3;
        _11 = f72_drop(_7);
    }
    return _1;
}

/// `hls::rendition::impl-Rendition::demand`
pub unsafe fn f22_demand(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _2: *mut u8;
    let mut _3: bool;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: T39_MutexGuard;
    let mut _8: T32_Option;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: u64;
    let mut _12: u64;
    let mut _13: *mut u8;
    let mut _14: *mut u8;
    let mut _15: *mut u8;
    let mut _16: *mut u8;
    let mut _17: bool;
    let mut _18: *mut u8;
    let mut _19: *mut u8;
    let mut _20: bool;
    let mut _21: *mut u8;
    let mut _22: *mut u8;
    let mut _23: *mut u8;
    let mut _24: *mut u8;
    let mut _25: ();
    let mut _26: T39_MutexGuard;
    {
        let mut storage = core::mem::MaybeUninit::<T39_MutexGuard>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _6 = _0;
        _5 = f73_deref(_6);
        _4 = _5.wrapping_add(8);
        _7 = f74_lock(_4);
        _2.cast::<T39_MutexGuard>().write(_7);
        _8 = T32_Option::v0();
        _10 = _2;
        _9 = f75_deref_mut(_10);
        _9.cast::<T32_Option>().write(_8);
        _14 = _2;
        _13 = f76_deref(_14);
        _12 = _13.wrapping_add(16).cast::<u64>().read();
        _11 = f77_saturating_add(_12, 1u64);
        _16 = _2;
        _15 = f75_deref_mut(_16);
        _15.wrapping_add(16).cast::<u64>().write(_11);
        _19 = _2;
        _18 = f76_deref(_19);
        _20 = _18.wrapping_add(25).cast::<bool>().read();
        _17 = !_20;
        if _17 {
            _22 = _2;
            _21 = f75_deref_mut(_22);
            _21.wrapping_add(24).cast::<bool>().write(true);
        }
        _24 = _2;
        _23 = f76_deref(_24);
        _3 = _23.wrapping_add(24).cast::<bool>().read();
        _26 = _2.cast::<T39_MutexGuard>().read();
        _25 = f78_unlock(_26);
        _1 = _3;
    }
    return _1;
}

/// `hls::rendition::impl-Rendition::expire`
pub unsafe fn f23_expire(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: bool;
    let mut _5: *mut u8;
    let mut _6: T40_MutexGuard;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: T39_MutexGuard;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: *mut u8;
    let mut _14: *mut u8;
    let mut _15: T32_Option;
    let mut _16: *mut u8;
    let mut _17: *mut u8;
    let mut _18: *mut u8;
    let mut _19: *mut u8;
    let mut _20: u64;
    let mut _21: *mut u8;
    let mut _22: *mut u8;
    let mut _23: *mut u8;
    let mut _24: *mut u8;
    let mut _25: *mut u8;
    let mut _26: *mut u8;
    let mut _27: *mut u8;
    let mut _28: *mut u8;
    let mut _29: *mut u8;
    let mut _30: ();
    let mut _31: *mut u8;
    let mut _32: *mut u8;
    let mut _33: *mut u8;
    let mut _34: T41_MutexGuard;
    let mut _35: *mut u8;
    let mut _36: *mut u8;
    let mut _37: *mut u8;
    let mut _38: ();
    let mut _39: ();
    let mut _40: T41_MutexGuard;
    let mut _41: ();
    let mut _42: T39_MutexGuard;
    let mut _43: ();
    let mut _44: T40_MutexGuard;
    {
        let mut storage = core::mem::MaybeUninit::<T40_MutexGuard>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T39_MutexGuard>::uninit();
            _3 = (&raw mut storage).cast::<u8>();
            _5 = _0.wrapping_add(8);
            _6 = f79_lock(_5);
            _2.cast::<T40_MutexGuard>().write(_6);
            _9 = _0;
            _8 = f73_deref(_9);
            _7 = _8.wrapping_add(8);
            _10 = f74_lock(_7);
            _3.cast::<T39_MutexGuard>().write(_10);
            _13 = _3;
            _12 = f76_deref(_13);
            _11 = _12;
            _4 = f80_is_some(_11);
            if _4 {
                {
                    let mut storage = core::mem::MaybeUninit::<T41_MutexGuard>::uninit();
                    _14 = (&raw mut storage).cast::<u8>();
                    _15 = T32_Option::v0();
                    _17 = _3;
                    _16 = f75_deref_mut(_17);
                    _16.cast::<T32_Option>().write(_15);
                    _19 = _3;
                    _18 = f75_deref_mut(_19);
                    _18.wrapping_add(24).cast::<bool>().write(false);
                    _22 = _2;
                    _21 = f81_deref(_22);
                    _20 = _21.wrapping_add(8).cast::<u64>().read();
                    _24 = _2;
                    _23 = f82_deref_mut(_24);
                    _23.cast::<u64>().write(_20);
                    _28 = _0;
                    _27 = f73_deref(_28);
                    _29 = _27.wrapping_add(rt::pick(80, 96));
                    _26 = f83_deref(_29);
                    _25 = _26;
                    _30 = f84_clear(_25);
                    _33 = _0;
                    _32 = f73_deref(_33);
                    _31 = _32.wrapping_add(56);
                    _34 = f85_lock(_31);
                    _14.cast::<T41_MutexGuard>().write(_34);
                    _36 = _14;
                    _35 = f86_deref_mut(_36);
                    _37 = _35;
                    _38 = f87_clear(_37);
                    _40 = _14.cast::<T41_MutexGuard>().read();
                    _39 = f88_unlock(_40);
                }
            }
            _42 = _3.cast::<T39_MutexGuard>().read();
            _41 = f78_unlock(_42);
            _44 = _2.cast::<T40_MutexGuard>().read();
            _43 = f89_unlock(_44);
            _1 = _4;
        }
    }
    return _1;
}

/// `hls::rendition::impl-Rendition::list`
pub unsafe fn f24_list(mut _0: *mut u8, mut _1: u64, mut _2: bool) -> bool {
    let mut _3: bool;
    let mut _4: *mut u8;
    let mut _5: bool;
    let mut _6: *mut u8;
    let mut _7: T40_MutexGuard;
    let mut _8: bool;
    let mut _9: bool;
    let mut _10: *mut u8;
    let mut _11: *mut u8;
    let mut _12: bool;
    let mut _13: *mut u8;
    let mut _14: *mut u8;
    let mut _15: u64;
    let mut _16: u64;
    let mut _17: u64;
    let mut _18: *mut u8;
    let mut _19: *mut u8;
    let mut _20: *mut u8;
    let mut _21: *mut u8;
    let mut _22: *mut u8;
    let mut _23: u64;
    let mut _24: *mut u8;
    let mut _25: *mut u8;
    let mut _26: *mut u8;
    let mut _27: *mut u8;
    let mut _28: *mut u8;
    let mut _29: *mut u8;
    let mut _30: *mut u8;
    let mut _31: T42_Row;
    let mut _32: *mut u8;
    let mut _33: *mut u8;
    let mut _34: ();
    let mut _35: usize;
    let mut _36: ();
    let mut _37: T40_MutexGuard;
    {
        let mut storage = core::mem::MaybeUninit::<T40_MutexGuard>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _6 = _0.wrapping_add(8);
        _7 = f79_lock(_6);
        _4.cast::<T40_MutexGuard>().write(_7);
        'b0: {
            'b1: {
                _11 = _4;
                _10 = f81_deref(_11);
                _12 = _10.wrapping_add(16).cast::<bool>().read();
                _8 = !_12;
                if _8 {
                } else {
                    break 'b1;
                }
                _14 = _4;
                _13 = f81_deref(_14);
                _15 = _13.wrapping_add(8).cast::<u64>().read();
                _9 = _1 >= _15;
                if _9 {
                } else {
                    break 'b1;
                }
                _5 = true;
                break 'b0;
            }
            _5 = false;
        }
        if _5 {
            _17 = f77_saturating_add(_1, 1u64);
            _19 = _4;
            _18 = f82_deref_mut(_19);
            _18.wrapping_add(8).cast::<u64>().write(_17);
            _22 = _0.wrapping_add(80);
            _21 = f39_deref(_22);
            _20 = _21;
            _25 = _0;
            _24 = f73_deref(_25);
            _23 = _24.cast::<u64>().read();
            _16 = f90_stamp(_20, _23, _2);
            _29 = _0;
            _28 = f73_deref(_29);
            _30 = _28.wrapping_add(rt::pick(80, 96));
            _27 = f83_deref(_30);
            _26 = _27;
            _31 = T42_Row { f0: _1, f1: _16 };
            _33 = _0.wrapping_add(80);
            _32 = f39_deref(_33);
            _35 = _32.cast::<usize>().read();
            _34 = f91_push(_26, _31, _35);
        }
        _37 = _4.cast::<T40_MutexGuard>().read();
        _36 = f89_unlock(_37);
        _3 = _5;
    }
    return _3;
}

/// `hls::rendition::impl-Rendition::release`
pub unsafe fn f25_release(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T39_MutexGuard;
    let mut _6: u64;
    let mut _7: u64;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: *mut u8;
    let mut _12: bool;
    let mut _13: bool;
    let mut _14: *mut u8;
    let mut _15: *mut u8;
    let mut _16: u64;
    let mut _17: *mut u8;
    let mut _18: *mut u8;
    let mut _19: bool;
    let mut _20: T32_Option;
    let mut _21: u64;
    let mut _22: *mut u8;
    let mut _23: *mut u8;
    let mut _24: *mut u8;
    let mut _25: *mut u8;
    let mut _26: usize;
    let mut _27: ();
    let mut _28: T39_MutexGuard;
    {
        let mut storage = core::mem::MaybeUninit::<T39_MutexGuard>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _4 = _0;
        _3 = f73_deref(_4);
        _2 = _3.wrapping_add(8);
        _5 = f74_lock(_2);
        _1.cast::<T39_MutexGuard>().write(_5);
        _9 = _1;
        _8 = f76_deref(_9);
        _7 = _8.wrapping_add(16).cast::<u64>().read();
        _6 = f92_saturating_sub(_7, 1u64);
        _11 = _1;
        _10 = f75_deref_mut(_11);
        _10.wrapping_add(16).cast::<u64>().write(_6);
        'b0: {
            'b1: {
                _15 = _1;
                _14 = f76_deref(_15);
                _16 = _14.wrapping_add(16).cast::<u64>().read();
                _12 = _16 == 0u64;
                if _12 {
                } else {
                    break 'b1;
                }
                _18 = _1;
                _17 = f76_deref(_18);
                _19 = _17.wrapping_add(25).cast::<bool>().read();
                _13 = !_19;
                if _13 {
                } else {
                    break 'b1;
                }
                _23 = _0.wrapping_add(80);
                _22 = f39_deref(_23);
                _26 = _22.cast::<usize>().read();
                _21 = _26 as u64;
                _20 = T32_Option::v1(_21);
                _25 = _1;
                _24 = f75_deref_mut(_25);
                _24.cast::<T32_Option>().write(_20);
                break 'b0;
            }
        }
        _28 = _1.cast::<T39_MutexGuard>().read();
        _27 = f78_unlock(_28);
    }
    return ();
}

/// `alloc::vec::impl-Vec-T::new<u64>`
#[inline]
pub unsafe fn f26_new() -> T1_Vec {
    let mut _0: T1_Vec;
    let mut _1: usize;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T2_Header;
    let mut _6: T3_Global;
    _1 = f93_dangling_address();
    _4 = core::ptr::without_provenance_mut::<u8>(0usize);
    _3 = _4.with_addr(_1);
    _2 = _3;
    _5 = T2_Header { f0: _2, f1: 0usize, f2: 0usize };
    _6 = T3_Global {  };
    _0 = T1_Vec { f0: _5, f1: _6 };
    return _0;
}

/// `hls::rendition::impl-Rendition::write`
pub unsafe fn f27_write(mut _0: *mut u8, mut _1: *mut u8) -> () {
    let mut _2: T18_Metadata;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _7: *mut u8;
    let mut _8: u64;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: ();
    let mut _13: *mut u8;
    let mut _14: u64;
    let mut _15: ();
    let mut _17: *mut u8;
    let mut _18: u64;
    let mut _19: ();
    let mut _20: *mut u8;
    let mut _21: T40_MutexGuard;
    let mut _23: *mut u8;
    let mut _24: u64;
    let mut _25: *mut u8;
    let mut _26: *mut u8;
    let mut _27: ();
    let mut _29: *mut u8;
    let mut _30: u64;
    let mut _31: *mut u8;
    let mut _32: *mut u8;
    let mut _33: ();
    let mut _35: *mut u8;
    let mut _36: u64;
    let mut _37: *mut u8;
    let mut _38: *mut u8;
    let mut _39: ();
    let mut _40: bool;
    let mut _41: ();
    let mut _42: T40_MutexGuard;
    let mut _43: *mut u8;
    let mut _44: *mut u8;
    let mut _45: *mut u8;
    let mut _46: T39_MutexGuard;
    let mut _48: *mut u8;
    let mut _49: u64;
    let mut _50: *mut u8;
    let mut _51: *mut u8;
    let mut _52: ();
    let mut _53: bool;
    let mut _55: *mut u8;
    let mut _56: u64;
    let mut _57: *mut u8;
    let mut _58: *mut u8;
    let mut _59: ();
    let mut _61: *mut u8;
    let mut _62: u64;
    let mut _63: T32_Option;
    let mut _64: *mut u8;
    let mut _65: *mut u8;
    let mut _66: ();
    let mut _68: *mut u8;
    let mut _69: u64;
    let mut _70: *mut u8;
    let mut _71: *mut u8;
    let mut _72: ();
    let mut _73: bool;
    let mut _74: ();
    let mut _75: T39_MutexGuard;
    let mut _76: *mut u8;
    let mut _77: *mut u8;
    let mut _78: *mut u8;
    let mut _79: T41_MutexGuard;
    let mut _81: *mut u8;
    let mut _82: u64;
    let mut _83: usize;
    let mut _84: *mut u8;
    let mut _85: *mut u8;
    let mut _86: *mut u8;
    let mut _87: ();
    let mut _88: T43_Iter;
    let mut _89: T44_RefSlice;
    let mut _90: *mut u8;
    let mut _91: *mut u8;
    let mut _92: *mut u8;
    let mut _93: *mut u8;
    let mut _94: T34_Option;
    let mut _95: *mut u8;
    let mut _96: *mut u8;
    let mut _97: *mut u8;
    let mut _98: *mut u8;
    let mut _99: *mut u8;
    let mut _100: *mut u8;
    let mut _101: ();
    let mut _102: ();
    let mut _103: T41_MutexGuard;
    let mut _104: *mut u8;
    let mut _105: *mut u8;
    let mut _106: *mut u8;
    let mut _107: *mut u8;
    let mut _108: *mut u8;
    let mut _109: *mut u8;
    let mut _110: ();
    let mut _111: *mut u8;
    let mut _114: u32;
    let mut _115: ();
    {
        let mut storage = core::mem::MaybeUninit::<T40_MutexGuard>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T39_MutexGuard>::uninit();
            _4 = (&raw mut storage).cast::<u8>();
            {
                let mut storage = core::mem::MaybeUninit::<T41_MutexGuard>::uninit();
                _5 = (&raw mut storage).cast::<u8>();
                _10 = _0;
                _9 = f73_deref(_10);
                _8 = _9.cast::<u64>().read();
                _7 = _1;
                _11 = f94_push(_7, _8);
                _2 = f21_metadata(_0);
                _14 = _2.f0;
                _13 = _1;
                _15 = f94_push(_13, _14);
                _18 = _2.f1;
                _17 = _1;
                _19 = f94_push(_17, _18);
                _20 = _0.wrapping_add(8);
                _21 = f79_lock(_20);
                _3.cast::<T40_MutexGuard>().write(_21);
                _26 = _3;
                _25 = f81_deref(_26);
                _24 = _25.cast::<u64>().read();
                _23 = _1;
                _27 = f94_push(_23, _24);
                _32 = _3;
                _31 = f81_deref(_32);
                _30 = _31.wrapping_add(8).cast::<u64>().read();
                _29 = _1;
                _33 = f94_push(_29, _30);
                _38 = _3;
                _37 = f81_deref(_38);
                _40 = _37.wrapping_add(16).cast::<bool>().read();
                _36 = _40 as u64;
                _35 = _1;
                _39 = f94_push(_35, _36);
                _42 = _3.cast::<T40_MutexGuard>().read();
                _41 = f89_unlock(_42);
                _45 = _0;
                _44 = f73_deref(_45);
                _43 = _44.wrapping_add(8);
                _46 = f74_lock(_43);
                _4.cast::<T39_MutexGuard>().write(_46);
                _51 = _4;
                _50 = f76_deref(_51);
                _53 = _50.wrapping_add(24).cast::<bool>().read();
                _49 = _53 as u64;
                _48 = _1;
                _52 = f94_push(_48, _49);
                _58 = _4;
                _57 = f76_deref(_58);
                _56 = _57.wrapping_add(16).cast::<u64>().read();
                _55 = _1;
                _59 = f94_push(_55, _56);
                _65 = _4;
                _64 = f76_deref(_65);
                _63 = _64.cast::<T32_Option>().read();
                _62 = f95_unwrap_or(_63, 18446744073709551615u64);
                _61 = _1;
                _66 = f94_push(_61, _62);
                _71 = _4;
                _70 = f76_deref(_71);
                _73 = _70.wrapping_add(25).cast::<bool>().read();
                _69 = _73 as u64;
                _68 = _1;
                _72 = f94_push(_68, _69);
                _75 = _4.cast::<T39_MutexGuard>().read();
                _74 = f78_unlock(_75);
                _78 = _0;
                _77 = f73_deref(_78);
                _76 = _77.wrapping_add(56);
                _79 = f85_lock(_76);
                _5.cast::<T41_MutexGuard>().write(_79);
                _86 = _5;
                _85 = f96_deref(_86);
                _84 = _85;
                _83 = f97_len(_84);
                _82 = _83 as u64;
                _81 = _1;
                _87 = f94_push(_81, _82);
                _91 = _5;
                _90 = f96_deref(_91);
                _92 = _90;
                _89 = f98_deref(_92);
                _88 = f99_iter(_89);
                'b0: {
                    'b1: {
                        {
                            let mut storage = core::mem::MaybeUninit::<T43_Iter>::uninit();
                            _93 = (&raw mut storage).cast::<u8>();
                            _93.cast::<T43_Iter>().write(_88);
                            'b2: {
                                'l3: loop {
                                    _95 = _93;
                                    _94 = f100_next(_95);
                                    _114 = rt::Enum::variant_of(&_94);
                                    match _114 as u32 {
                                        1 => {
                                            _96 = rt::field::<_, *mut u8>(&_94, 1, 0);
                                            _99 = _96;
                                            _98 = f83_deref(_99);
                                            _97 = _98;
                                            _100 = _1;
                                            _101 = f101_write(_97, _100);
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
                            _111 = _93;
                            _115 = f102_drop(_111);
                        }
                        break 'b0;
                    }
                }
                _103 = _5.cast::<T41_MutexGuard>().read();
                _102 = f88_unlock(_103);
                _107 = _0;
                _106 = f73_deref(_107);
                _108 = _106.wrapping_add(rt::pick(80, 96));
                _105 = f83_deref(_108);
                _104 = _105;
                _109 = _1;
                _110 = f101_write(_104, _109);
            }
        }
    }
    return ();
}

/// `std::sync::mutex::impl-Mutex-T-Leveled::lock<alloc::vec::Vec<std::sync::arc::Arc<hls::rendition::Rendition>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>>`
pub unsafe fn f28_lock(mut _0: *mut u8) -> T19_MutexGuard {
    let mut _1: T19_MutexGuard;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: ();
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    _3 = _0;
    _2 = _3;
    _4 = f103_acquire(_2);
    _7 = _0.wrapping_add(rt::pick(12, 16));
    _6 = _7;
    _5 = _6;
    _1 = T19_MutexGuard { f0: _2, f1: _5 };
    return _1;
}

/// `std::sync::mutex::impl-Deref-for-MutexGuard-T::deref<alloc::vec::Vec<std::sync::arc::Arc<hls::rendition::Rendition>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>>`
pub unsafe fn f29_deref(mut _0: *mut u8) -> *mut u8 {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    _2 = rt::non_null(_0.wrapping_add(rt::pick(4, 8)).cast::<*mut u8>().read());
    _1 = _2;
    return _1;
}

/// `alloc::vec::impl-DerefSlice-for-Vec-T-A::deref<std::sync::arc::Arc<hls::rendition::Rendition>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f30_deref(mut _0: *mut u8) -> T23_RefSlice {
    let mut _1: T23_RefSlice;
    let mut _2: T23_RefSlice;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T23_RefSlice;
    let mut _6: T23_RefSlice;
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
    _6 = f104_from_raw_parts(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T23_RefSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T23_RefSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T23_RefSlice { f0: _10, f1: _12 };
    return _1;
}

/// `hls::export::find`
pub unsafe fn f31_find(mut _0: T23_RefSlice, mut _1: u64) -> T22_Option {
    let mut _2: T22_Option;
    let mut _3: usize;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: bool;
    let mut _8: u64;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: usize;
    let mut _12: *mut u8;
    let mut _13: T22_Option;
    let mut _14: *mut u8;
    let mut _16: usize;
    let mut _20: *mut u8;
    _3 = 0usize;
    'b0: {
        'l1: loop {
            _5 = _3;
            _6 = f105_len(_0);
            _4 = _5 < _6;
            if _4 {
                _11 = _3;
                _16 = _0.f1;
                _14 = _0.f0;
                _16 = rt::Int::sub(_16, _11);
                _16 = rt::Int::sub(_16, 1usize);
                _20 = _14.cast::<T6_Arc>().wrapping_add(_11).cast::<u8>();
                _12 = _20;
                _10 = f20_deref(_12);
                _9 = _10;
                _8 = f106_key(_9);
                _7 = _8 == _1;
                if _7 {
                    _13 = T22_Option::v1(_3);
                    return _13;
                }
                _3 = rt::Int::add(_3, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    _2 = T22_Option::v0();
    return _2;
}

/// `std::sync::mutex::impl-DerefMut-for-MutexGuard-T::deref_mut<alloc::vec::Vec<std::sync::arc::Arc<hls::rendition::Rendition>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>>`
pub unsafe fn f32_deref_mut(mut _0: *mut u8) -> *mut u8 {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    _2 = rt::non_null(_0.wrapping_add(rt::pick(4, 8)).cast::<*mut u8>().read());
    _1 = _2;
    return _1;
}

/// `alloc::vec::editing::impl-Vec-T-A::swap_remove<std::sync::arc::Arc<hls::rendition::Rendition>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f33_swap_remove(mut _0: *mut u8, mut _1: usize, mut _2: T20_Location) -> T6_Arc {
    let mut _3: T6_Arc;
    let mut _4: usize;
    let mut _5: T6_Arc;
    let mut _6: *mut u8;
    let mut _7: bool;
    let mut _8: T45_RefStr;
    let mut _9: *mut u8;
    let mut _10: T17_RefSlice;
    let mut _11: T46_generated_7f443bcd057b90f4;
    let mut _12: *mut u8;
    let mut _13: bool;
    let mut _14: usize;
    let mut _15: T6_Arc;
    let mut _16: *mut u8;
    let mut _19: usize;
    _6 = _0;
    _4 = f107_len(_6);
    _7 = _4 <= _1;
    if _7 {
        _9 = S0_string_0.get();
        _19 = 19usize;
        _10 = T17_RefSlice { f0: _9, f1: _19 };
        _8 = T45_RefStr { f0: _10 };
        _11 = f108_abort(_8, _2);
        rt::unreachable();
    }
    _12 = _0;
    _5 = f109_remove_last(_12);
    _14 = rt::Int::sub(_4, 1usize);
    _13 = _1 == _14;
    if _13 {
        _15 = _5;
        return _15;
    }
    _16 = _0;
    _3 = f110_replace(_16, _1, _5);
    return _3;
}

/// `std::sync::arc::impl-Clone-for-Arc-T::clone<hls::fanout::Fanout>`
pub unsafe fn f34_clone(mut _0: *mut u8) -> T15_Arc {
    let mut _1: T15_Arc;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: ();
    _2 = rt::non_null(_0.cast::<*mut u8>().read());
    _3 = _2;
    _4 = _3;
    _5 = f111_add_one(_4);
    _1 = T15_Arc { f0: _2 };
    return _1;
}

/// `hls::rendition::impl-Rendition::new`
pub unsafe fn f35_new(mut _0: T15_Arc, mut _1: u64, mut _2: T18_Metadata, mut _3: T21_Option) -> T6_Arc {
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: T6_Arc;
    let mut _7: T48_Handoff;
    let mut _8: u64;
    let mut _9: T49_Vec;
    let mut _10: *mut u8;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: *mut u8;
    let mut _14: *mut u8;
    let mut _15: *mut u8;
    let mut _16: T49_Vec;
    let mut _17: T58_Target;
    let mut _18: T47_Arc;
    let mut _19: *mut u8;
    let mut _20: *mut u8;
    let mut _21: *mut u8;
    let mut _22: *mut u8;
    let mut _23: ();
    let mut _24: T21_Option;
    let mut _25: T53_Rendition;
    let mut _26: T47_Arc;
    let mut _27: T54_Mutex;
    let mut _28: T51_Claim;
    let mut _29: T56_RwLock;
    let mut _30: T52_Handle;
    let mut _31: T15_Arc;
    let mut _35: u32;
    {
        let mut storage = core::mem::MaybeUninit::<T15_Arc>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T21_Option>::uninit();
            _5 = (&raw mut storage).cast::<u8>();
            _4.cast::<T15_Arc>().write(_0);
            _5.cast::<T21_Option>().write(_3);
            {
                let mut storage = core::mem::MaybeUninit::<T47_Arc>::uninit();
                _10 = (&raw mut storage).cast::<u8>();
                _11 = _5;
                _35 = <T21_Option as rt::Enum>::variant(_11, true);
                match _35 as u32 {
                    1 => {
                        _12 = _11;
                        _15 = _12;
                        _14 = f20_deref(_15);
                        _13 = _14;
                        _7 = f112_retire(_13);
                    }
                    0 => {
                        _16 = f113_new();
                        _7 = T48_Handoff { f0: 0u64, f1: _16 };
                    }
                    _ => {
                        rt::unreachable();
                    }
                }
                _8 = _7.f0;
                _9 = _7.f1;
                _17 = f114_new(_1, _9);
                _18 = f115_new(_17);
                _10.cast::<T47_Arc>().write(_18);
                _21 = _4;
                _20 = f39_deref(_21);
                _19 = _20;
                _22 = _10;
                _24 = _5.cast::<T21_Option>().read();
                _23 = f116_register(_19, _22, _24);
                _26 = _10.cast::<T47_Arc>().read();
                _28 = T51_Claim { f0: _8, f1: _8, f2: false };
                _27 = f117_with_level(_28);
                _29 = f118_with_level(_2);
                _31 = _4.cast::<T15_Arc>().read();
                _30 = T52_Handle { f0: _31 };
                _25 = T53_Rendition { f0: _26, f1: _27, f2: _29, f3: _30 };
                _6 = f119_new(_25);
            }
            return _6;
        }
    }
    rt::unreachable()
}

/// `alloc::vec::impl-Vec-T-A::push<std::sync::arc::Arc<hls::rendition::Rendition>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f36_push(mut _0: *mut u8, mut _1: T6_Arc) -> () {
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
        _8 = size_of::<T6_Arc>();
        _7 = f120_doubled(_4, _8);
        _10 = _0.wrapping_add(rt::pick(12, 24));
        _11 = rt::non_null(_2.cast::<*mut u8>().read());
        _9 = f121_grow_to(_10, _11, _4, _7);
        _2.cast::<*mut u8>().write(_9);
        _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().write(_7);
    }
    _13 = rt::non_null(_2.cast::<*mut u8>().read());
    _12 = f122_slot(_13, _4);
    _12.cast::<T6_Arc>().write(_1);
    _14 = ();
    _15 = rt::Int::add(_4, 1usize);
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_15);
    return ();
}

/// `std::sync::mutex::impl-MutexGuard-T::unlock<alloc::vec::Vec<std::sync::arc::Arc<hls::rendition::Rendition>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>>`
pub unsafe fn f37_unlock(mut _0: T19_MutexGuard) -> () {
    let mut _1: *mut u8;
    let mut _2: ();
    let mut _3: ();
    _1 = _0.f0;
    _2 = ();
    _3 = f123_release(_1);
    return ();
}

/// `std::sync::arc::impl-Clone-for-Arc-T::clone<hls::rendition::Rendition>`
pub unsafe fn f38_clone(mut _0: *mut u8) -> T6_Arc {
    let mut _1: T6_Arc;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: ();
    _2 = rt::non_null(_0.cast::<*mut u8>().read());
    _3 = _2;
    _4 = _3;
    _5 = f111_add_one(_4);
    _1 = T6_Arc { f0: _2 };
    return _1;
}

/// `std::sync::arc::impl-Deref-for-Arc-T::deref<hls::fanout::Fanout>`
pub unsafe fn f39_deref(mut _0: *mut u8) -> *mut u8 {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    _3 = rt::non_null(_0.cast::<*mut u8>().read());
    _2 = _3;
    _1 = _2.wrapping_add(rt::pick(8, 16));
    return _1;
}

/// `hls::fanout::impl-Fanout::cut`
pub unsafe fn f40_cut(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _3: T65_MutexGuard;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: T66_Iter;
    let mut _7: T67_RefSlice;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: *mut u8;
    let mut _12: T34_Option;
    let mut _13: *mut u8;
    let mut _14: *mut u8;
    let mut _15: *mut u8;
    let mut _16: *mut u8;
    let mut _17: *mut u8;
    let mut _18: ();
    let mut _19: ();
    let mut _20: T65_MutexGuard;
    let mut _21: *mut u8;
    let mut _24: u32;
    let mut _25: ();
    {
        let mut storage = core::mem::MaybeUninit::<T65_MutexGuard>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _2 = _0.wrapping_add(8);
        _3 = f124_lock(_2);
        _1.cast::<T65_MutexGuard>().write(_3);
        _5 = _1;
        _4 = f125_deref_mut(_5);
        _4.wrapping_add(rt::pick(64, 88)).cast::<bool>().write(true);
        _9 = _1;
        _8 = f126_deref(_9);
        _10 = _8;
        _7 = f127_deref(_10);
        _6 = f128_iter(_7);
        'b0: {
            'b1: {
                {
                    let mut storage = core::mem::MaybeUninit::<T66_Iter>::uninit();
                    _11 = (&raw mut storage).cast::<u8>();
                    _11.cast::<T66_Iter>().write(_6);
                    'b2: {
                        'l3: loop {
                            _13 = _11;
                            _12 = f129_next(_13);
                            _24 = rt::Enum::variant_of(&_12);
                            match _24 as u32 {
                                1 => {
                                    _14 = rt::field::<_, *mut u8>(&_12, 1, 0);
                                    _17 = _14;
                                    _16 = f73_deref(_17);
                                    _15 = _16;
                                    _18 = f130_cut(_15);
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
                    _25 = f131_drop(_21);
                }
                break 'b0;
            }
        }
        _20 = _1.cast::<T65_MutexGuard>().read();
        _19 = f132_unlock(_20);
    }
    return ();
}

/// `hls::fanout::impl-Fanout::fail`
pub unsafe fn f41_fail(mut _0: *mut u8, mut _1: u64) -> () {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: T65_MutexGuard;
    let mut _5: bool;
    let mut _6: bool;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: *mut u8;
    let mut _12: bool;
    let mut _13: T32_Option;
    let mut _14: *mut u8;
    let mut _15: *mut u8;
    let mut _16: T66_Iter;
    let mut _17: T67_RefSlice;
    let mut _18: *mut u8;
    let mut _19: *mut u8;
    let mut _20: *mut u8;
    let mut _21: *mut u8;
    let mut _22: T34_Option;
    let mut _23: *mut u8;
    let mut _24: *mut u8;
    let mut _25: *mut u8;
    let mut _26: *mut u8;
    let mut _27: *mut u8;
    let mut _28: *mut u8;
    let mut _29: *mut u8;
    let mut _30: T32_Option;
    let mut _31: ();
    let mut _32: ();
    let mut _33: T65_MutexGuard;
    let mut _34: *mut u8;
    let mut _37: u32;
    let mut _38: ();
    {
        let mut storage = core::mem::MaybeUninit::<T65_MutexGuard>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _3 = _0.wrapping_add(8);
        _4 = f124_lock(_3);
        _2.cast::<T65_MutexGuard>().write(_4);
        'b0: {
            'b1: {
                _9 = _2;
                _8 = f126_deref(_9);
                _7 = _8.wrapping_add(rt::pick(48, 72));
                _5 = f133_is_none(_7);
                if _5 {
                } else {
                    break 'b1;
                }
                _11 = _2;
                _10 = f126_deref(_11);
                _12 = _10.wrapping_add(rt::pick(64, 88)).cast::<bool>().read();
                _6 = !_12;
                if _6 {
                } else {
                    break 'b1;
                }
                _13 = T32_Option::v1(_1);
                _15 = _2;
                _14 = f125_deref_mut(_15);
                _14.wrapping_add(rt::pick(48, 72)).cast::<T32_Option>().write(_13);
                _19 = _2;
                _18 = f126_deref(_19);
                _20 = _18;
                _17 = f127_deref(_20);
                _16 = f128_iter(_17);
                'b2: {
                    'b3: {
                        {
                            let mut storage = core::mem::MaybeUninit::<T66_Iter>::uninit();
                            _21 = (&raw mut storage).cast::<u8>();
                            _21.cast::<T66_Iter>().write(_16);
                            'b4: {
                                'l5: loop {
                                    _23 = _21;
                                    _22 = f129_next(_23);
                                    _37 = rt::Enum::variant_of(&_22);
                                    match _37 as u32 {
                                        1 => {
                                            _24 = rt::field::<_, *mut u8>(&_22, 1, 0);
                                            _28 = _24;
                                            _27 = f73_deref(_28);
                                            _29 = _27.wrapping_add(rt::pick(80, 96));
                                            _26 = f83_deref(_29);
                                            _25 = _26;
                                            _30 = T32_Option::v1(_1);
                                            _31 = f134_close(_25, _30);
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
                            _34 = _21;
                            _38 = f131_drop(_34);
                        }
                        break 'b2;
                    }
                }
                break 'b0;
            }
        }
        _33 = _2.cast::<T65_MutexGuard>().read();
        _32 = f132_unlock(_33);
    }
    return ();
}

/// `alloc::vec::impl-Vec-T::new<std::sync::arc::Arc<hls::rendition::Rendition>>`
#[inline]
pub unsafe fn f42_new() -> T12_Vec {
    let mut _0: T12_Vec;
    let mut _1: usize;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T13_Header;
    let mut _6: T3_Global;
    _1 = f135_dangling_address();
    _4 = core::ptr::without_provenance_mut::<u8>(0usize);
    _3 = _4.with_addr(_1);
    _2 = _3;
    _5 = T13_Header { f0: _2, f1: 0usize, f2: 0usize };
    _6 = T3_Global {  };
    _0 = T12_Vec { f0: _5, f1: _6 };
    return _0;
}

/// `std::sync::mutex::impl-Mutex-T-Leveled::with_level<alloc::vec::Vec<std::sync::arc::Arc<hls::rendition::Rendition>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>>`
pub unsafe fn f43_with_level(mut _0: T12_Vec) -> T8_Mutex {
    let mut _1: T8_Mutex;
    let mut _2: T9_UnsafeCell;
    let mut _3: T10_RawLock;
    let mut _4: T11_UnsafeCell;
    let mut _5: T14_PhantomData;
    _3 = f136_unlocked();
    _2 = f137_new(_3);
    _4 = f138_new(_0);
    _5 = T14_PhantomData {  };
    _1 = T8_Mutex { f0: _2, f1: _4, f2: _5 };
    return _1;
}

/// `hls::fanout::impl-Fanout::new`
pub unsafe fn f44_new(mut _0: usize) -> T24_Fanout {
    let mut _1: T24_Fanout;
    let mut _2: T27_Feed;
    let mut _3: T28_Vec;
    let mut _4: T30_Vec;
    let mut _5: T32_Option;
    let mut _6: T32_Option;
    let mut _7: T25_Mutex;
    _3 = f139_new();
    _4 = f140_new();
    _5 = T32_Option::v0();
    _6 = T32_Option::v0();
    _2 = T27_Feed { f0: _3, f1: _4, f2: 0u64, f3: _5, f4: _6, f5: false };
    _7 = f141_with_level(_2);
    _1 = T24_Fanout { f0: _0, f1: _7 };
    return _1;
}

/// `std::sync::arc::impl-Arc-T::new<hls::fanout::Fanout>`
pub unsafe fn f45_new(mut _0: T24_Fanout) -> T15_Arc {
    let mut _1: T15_Arc;
    let mut _2: *mut u8;
    _2 = f142_with_one_owner(_0);
    _1 = T15_Arc { f0: _2 };
    return _1;
}

/// `hls::rendition::impl-Rendition::refresh`
pub unsafe fn f46_refresh(mut _0: *mut u8, mut _1: T18_Metadata) -> () {
    let mut _2: T18_Metadata;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: T68_RwLockWriteGuard;
    let mut _8: *mut u8;
    let mut _12: ();
    {
        let mut storage = core::mem::MaybeUninit::<T68_RwLockWriteGuard>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _2 = _1;
        _5 = _0.wrapping_add(48);
        _7 = f143_write(_5);
        _4.cast::<T68_RwLockWriteGuard>().write(_7);
        _6 = _4;
        _3 = f144_deref_mut(_6);
        _3.cast::<T18_Metadata>().write(_2);
        _8 = _4;
        _12 = f145_drop(_8);
    }
    return ();
}

/// `core::option::impl-Option-T::is_some<usize>`
#[inline]
pub unsafe fn f47_is_some(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _5: u32;
    _5 = <T22_Option as rt::Enum>::variant(_0, true);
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

/// `std::sync::arc::impl-Drop-for-Arc-T::drop<hls::rendition::Rendition, impl hls::rendition::impl-Drop-for-Rendition>`
pub unsafe fn f48_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: *mut u8;
    let mut _7: usize;
    let mut _8: *mut u8;
    let mut _9: ();
    let mut _10: T69_Observer;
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
        _9 = f146_drop(_12);
        _10 = T69_Observer { f0: _2 };
        _11 = f147_release(_10);
    }
    return ();
}

/// `hls::fanout::impl-Fanout::set_generation`
pub unsafe fn f49_set_generation(mut _0: *mut u8, mut _1: T32_Option) -> () {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T65_MutexGuard;
    let mut _6: bool;
    let mut _7: bool;
    let mut _8: bool;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: *mut u8;
    let mut _14: *mut u8;
    let mut _15: bool;
    let mut _16: bool;
    let mut _17: *mut u8;
    let mut _18: *mut u8;
    let mut _19: *mut u8;
    let mut _20: T32_Option;
    let mut _21: *mut u8;
    let mut _22: *mut u8;
    let mut _23: u64;
    let mut _24: u64;
    let mut _25: *mut u8;
    let mut _26: *mut u8;
    let mut _27: *mut u8;
    let mut _28: *mut u8;
    let mut _29: *mut u8;
    let mut _30: *mut u8;
    let mut _31: *mut u8;
    let mut _32: ();
    let mut _33: T66_Iter;
    let mut _34: T67_RefSlice;
    let mut _35: *mut u8;
    let mut _36: *mut u8;
    let mut _37: *mut u8;
    let mut _38: *mut u8;
    let mut _39: T34_Option;
    let mut _40: *mut u8;
    let mut _41: *mut u8;
    let mut _42: *mut u8;
    let mut _43: *mut u8;
    let mut _44: *mut u8;
    let mut _45: ();
    let mut _46: ();
    let mut _47: T65_MutexGuard;
    let mut _48: *mut u8;
    let mut _51: u32;
    let mut _52: ();
    {
        let mut storage = core::mem::MaybeUninit::<T32_Option>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<T32_Option>().write(_1);
        {
            let mut storage = core::mem::MaybeUninit::<T65_MutexGuard>::uninit();
            _3 = (&raw mut storage).cast::<u8>();
            _4 = _0.wrapping_add(8);
            _5 = f124_lock(_4);
            _3.cast::<T65_MutexGuard>().write(_5);
            'b0: {
                'b1: {
                    _11 = _3;
                    _10 = f126_deref(_11);
                    _9 = _10.wrapping_add(rt::pick(32, 56));
                    _12 = _2;
                    _8 = f148_eq(_9, _12);
                    _6 = !_8;
                    if _6 {
                    } else {
                        break 'b1;
                    }
                    _14 = _3;
                    _13 = f126_deref(_14);
                    _15 = _13.wrapping_add(rt::pick(64, 88)).cast::<bool>().read();
                    _7 = !_15;
                    if _7 {
                    } else {
                        break 'b1;
                    }
                    _19 = _3;
                    _18 = f126_deref(_19);
                    _17 = _18.wrapping_add(rt::pick(32, 56));
                    _16 = f80_is_some(_17);
                    _20 = _2.cast::<T32_Option>().read();
                    _22 = _3;
                    _21 = f125_deref_mut(_22);
                    _21.wrapping_add(rt::pick(32, 56)).cast::<T32_Option>().write(_20);
                    if _16 {
                        _26 = _3;
                        _25 = f126_deref(_26);
                        _24 = _25.wrapping_add(rt::pick(24, 48)).cast::<u64>().read();
                        _23 = f149_wrapping_add(_24, 1u64);
                        _28 = _3;
                        _27 = f125_deref_mut(_28);
                        _27.wrapping_add(rt::pick(24, 48)).cast::<u64>().write(_23);
                        _31 = _3;
                        _30 = f125_deref_mut(_31);
                        _29 = _30.wrapping_add(rt::pick(12, 24));
                        _32 = f150_restart_all(_29);
                        _36 = _3;
                        _35 = f126_deref(_36);
                        _37 = _35;
                        _34 = f127_deref(_37);
                        _33 = f128_iter(_34);
                        'b2: {
                            'b3: {
                                {
                                    let mut storage = core::mem::MaybeUninit::<T66_Iter>::uninit();
                                    _38 = (&raw mut storage).cast::<u8>();
                                    _38.cast::<T66_Iter>().write(_33);
                                    'b4: {
                                        'l5: loop {
                                            _40 = _38;
                                            _39 = f129_next(_40);
                                            _51 = rt::Enum::variant_of(&_39);
                                            match _51 as u32 {
                                                1 => {
                                                    _41 = rt::field::<_, *mut u8>(&_39, 1, 0);
                                                    _44 = _41;
                                                    _43 = f73_deref(_44);
                                                    _42 = _43;
                                                    _45 = f151_restart(_42);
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
                                    _48 = _38;
                                    _52 = f131_drop(_48);
                                }
                                break 'b2;
                            }
                        }
                    }
                    break 'b0;
                }
            }
            _47 = _3.cast::<T65_MutexGuard>().read();
            _46 = f132_unlock(_47);
        }
        return ();
    }
    rt::unreachable()
}

/// `core::slice::iter::impl-RefSlice-a-T::iter<std::sync::arc::Arc<hls::rendition::Rendition>>`
pub unsafe fn f50_iter(mut _0: T23_RefSlice) -> T33_Iter {
    let mut _1: T33_Iter;
    let mut _2: T23_RefSlice;
    let mut _3: *mut u8;
    let mut _5: usize;
    _5 = _0.f1;
    _3 = _0.f0;
    _2 = T23_RefSlice { f0: _3, f1: _5 };
    _1 = T33_Iter { f0: _2, f1: 0usize };
    return _1;
}

/// `core::slice::iter::impl-Iterator-for-Iter-a-T::next<std::sync::arc::Arc<hls::rendition::Rendition>>`
pub unsafe fn f51_next(mut _0: *mut u8) -> T34_Option {
    let mut _1: T34_Option;
    let mut _2: T23_RefSlice;
    let mut _3: usize;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: T34_Option;
    let mut _7: usize;
    let mut _8: *mut u8;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _12: usize;
    let mut _16: *mut u8;
    _2 = _0.cast::<T23_RefSlice>().read();
    _3 = _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _5 = _2.f1;
    _4 = _3 >= _5;
    if _4 {
        _6 = T34_Option::v0();
        return _6;
    }
    _7 = rt::Int::add(_3, 1usize);
    _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_7);
    _9 = _3;
    _12 = _2.f1;
    _10 = _2.f0;
    _12 = rt::Int::sub(_12, _9);
    _12 = rt::Int::sub(_12, 1usize);
    _16 = _10.cast::<T6_Arc>().wrapping_add(_9).cast::<u8>();
    _8 = _16;
    _1 = T34_Option::v1(_8);
    return _1;
}

/// `core::slice::iter::Iter::impl-Drop::drop<std::sync::arc::Arc<hls::rendition::Rendition>>`
#[inline]
pub unsafe fn f52_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `hls::fanout::impl-Fanout::write`
pub unsafe fn f53_write(mut _0: *mut u8, mut _1: *mut u8) -> () {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: T65_MutexGuard;
    let mut _6: *mut u8;
    let mut _7: u64;
    let mut _8: usize;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: *mut u8;
    let mut _12: ();
    let mut _14: *mut u8;
    let mut _15: u64;
    let mut _16: *mut u8;
    let mut _17: *mut u8;
    let mut _18: ();
    let mut _20: *mut u8;
    let mut _21: u64;
    let mut _22: T32_Option;
    let mut _23: *mut u8;
    let mut _24: *mut u8;
    let mut _25: ();
    let mut _27: *mut u8;
    let mut _28: u64;
    let mut _29: T32_Option;
    let mut _30: *mut u8;
    let mut _31: *mut u8;
    let mut _32: ();
    let mut _34: *mut u8;
    let mut _35: u64;
    let mut _36: *mut u8;
    let mut _37: *mut u8;
    let mut _38: ();
    let mut _39: bool;
    let mut _40: T70_Iter;
    let mut _41: T71_RefSlice;
    let mut _42: *mut u8;
    let mut _43: *mut u8;
    let mut _44: *mut u8;
    let mut _45: *mut u8;
    let mut _46: T34_Option;
    let mut _47: *mut u8;
    let mut _48: *mut u8;
    let mut _50: *mut u8;
    let mut _51: u64;
    let mut _52: ();
    let mut _54: *mut u8;
    let mut _55: u64;
    let mut _56: ();
    let mut _57: ();
    let mut _58: T65_MutexGuard;
    let mut _59: *mut u8;
    let mut _62: u32;
    let mut _63: ();
    {
        let mut storage = core::mem::MaybeUninit::<T65_MutexGuard>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _3 = _0.wrapping_add(8);
        _4 = f124_lock(_3);
        _2.cast::<T65_MutexGuard>().write(_4);
        _11 = _2;
        _10 = f126_deref(_11);
        _9 = _10;
        _8 = f152_len(_9);
        _7 = _8 as u64;
        _6 = _1;
        _12 = f94_push(_6, _7);
        _17 = _2;
        _16 = f126_deref(_17);
        _15 = _16.wrapping_add(rt::pick(24, 48)).cast::<u64>().read();
        _14 = _1;
        _18 = f94_push(_14, _15);
        _24 = _2;
        _23 = f126_deref(_24);
        _22 = _23.wrapping_add(rt::pick(32, 56)).cast::<T32_Option>().read();
        _21 = f95_unwrap_or(_22, 18446744073709551615u64);
        _20 = _1;
        _25 = f94_push(_20, _21);
        _31 = _2;
        _30 = f126_deref(_31);
        _29 = _30.wrapping_add(rt::pick(48, 72)).cast::<T32_Option>().read();
        _28 = f95_unwrap_or(_29, 18446744073709551615u64);
        _27 = _1;
        _32 = f94_push(_27, _28);
        _37 = _2;
        _36 = f126_deref(_37);
        _39 = _36.wrapping_add(rt::pick(64, 88)).cast::<bool>().read();
        _35 = _39 as u64;
        _34 = _1;
        _38 = f94_push(_34, _35);
        _43 = _2;
        _42 = f126_deref(_43);
        _44 = _42.wrapping_add(rt::pick(12, 24));
        _41 = f153_deref(_44);
        _40 = f154_iter(_41);
        'b0: {
            'b1: {
                {
                    let mut storage = core::mem::MaybeUninit::<T70_Iter>::uninit();
                    _45 = (&raw mut storage).cast::<u8>();
                    _45.cast::<T70_Iter>().write(_40);
                    'b2: {
                        'l3: loop {
                            _47 = _45;
                            _46 = f155_next(_47);
                            _62 = rt::Enum::variant_of(&_46);
                            match _62 as u32 {
                                1 => {
                                    _48 = rt::field::<_, *mut u8>(&_46, 1, 0);
                                    _51 = _48.cast::<u64>().read();
                                    _50 = _1;
                                    _52 = f94_push(_50, _51);
                                    _55 = _48.wrapping_add(8).cast::<u64>().read();
                                    _54 = _1;
                                    _56 = f94_push(_54, _55);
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
                    _59 = _45;
                    _63 = f156_drop(_59);
                }
                break 'b0;
            }
        }
        _58 = _2.cast::<T65_MutexGuard>().read();
        _57 = f132_unlock(_58);
    }
    return ();
}

/// `alloc::vec::impl-Vec-T-A::as_slice<u64, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f54_as_slice(mut _0: *mut u8) -> T16_RefSlice {
    let mut _1: T16_RefSlice;
    let mut _2: T16_RefSlice;
    let mut _3: T16_RefSlice;
    let mut _4: *mut u8;
    let mut _6: usize;
    _3 = f157_deref(_0);
    _6 = _3.f1;
    _4 = _3.f0;
    _2 = T16_RefSlice { f0: _4, f1: _6 };
    _6 = _2.f1;
    _4 = _2.f0;
    _1 = T16_RefSlice { f0: _4, f1: _6 };
    return _1;
}

/// `core::slice::impl-RefSlice-a-T-3::len<u8>`
#[inline]
pub unsafe fn f55_len(mut _0: T17_RefSlice) -> usize {
    let mut _1: usize;
    _1 = _0.f1;
    return _1;
}

/// `alloc::vec::impl-Vec-T::new<hls::export::Cursor>`
#[inline]
pub unsafe fn f56_new() -> T35_Vec {
    let mut _0: T35_Vec;
    let mut _1: usize;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T36_Header;
    let mut _6: T3_Global;
    _1 = f158_dangling_address();
    _4 = core::ptr::without_provenance_mut::<u8>(0usize);
    _3 = _4.with_addr(_1);
    _2 = _3;
    _5 = T36_Header { f0: _2, f1: 0usize, f2: 0usize };
    _6 = T3_Global {  };
    _0 = T35_Vec { f0: _5, f1: _6 };
    return _0;
}

/// `core::slice::iter::impl-IntoIterator-for-a-T::into_iter<u8>`
pub unsafe fn f57_into_iter(mut _0: T17_RefSlice) -> T37_Iter {
    let mut _1: T37_Iter;
    _1 = f159_iter(_0);
    return _1;
}

/// `core::slice::iter::impl-Iterator-for-Iter-a-T::next<u8>`
pub unsafe fn f58_next(mut _0: *mut u8) -> T34_Option {
    let mut _1: T34_Option;
    let mut _2: T17_RefSlice;
    let mut _3: usize;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: T34_Option;
    let mut _7: usize;
    let mut _8: *mut u8;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _12: usize;
    let mut _16: *mut u8;
    _2 = _0.cast::<T17_RefSlice>().read();
    _3 = _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _5 = _2.f1;
    _4 = _3 >= _5;
    if _4 {
        _6 = T34_Option::v0();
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
    _1 = T34_Option::v1(_8);
    return _1;
}

/// `alloc::vec::impl-Vec-T-A::push<hls::export::Cursor, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f59_push(mut _0: *mut u8, mut _1: T5_Cursor) -> () {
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
        _8 = size_of::<T5_Cursor>();
        _7 = f120_doubled(_4, _8);
        _10 = _0.wrapping_add(rt::pick(12, 24));
        _11 = rt::non_null(_2.cast::<*mut u8>().read());
        _9 = f160_grow_to(_10, _11, _4, _7);
        _2.cast::<*mut u8>().write(_9);
        _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().write(_7);
    }
    _13 = rt::non_null(_2.cast::<*mut u8>().read());
    _12 = f161_slot(_13, _4);
    _12.cast::<T5_Cursor>().write(_1);
    _14 = ();
    _15 = rt::Int::add(_4, 1usize);
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_15);
    return ();
}

/// `alloc::vec::impl-Vec-T-A-2::len<hls::export::Cursor, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f60_len(mut _0: *mut u8) -> usize {
    let mut _1: usize;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    _3 = _0;
    _2 = _3;
    _1 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    return _1;
}

/// `alloc::vec::editing::impl-Vec-T-A::swap_remove<hls::export::Cursor, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f61_swap_remove(mut _0: *mut u8, mut _1: usize, mut _2: T20_Location) -> T5_Cursor {
    let mut _3: T5_Cursor;
    let mut _4: usize;
    let mut _5: T5_Cursor;
    let mut _6: *mut u8;
    let mut _7: bool;
    let mut _8: T45_RefStr;
    let mut _9: *mut u8;
    let mut _10: T17_RefSlice;
    let mut _11: T46_generated_7f443bcd057b90f4;
    let mut _12: *mut u8;
    let mut _13: bool;
    let mut _14: usize;
    let mut _15: T5_Cursor;
    let mut _16: *mut u8;
    let mut _19: usize;
    _6 = _0;
    _4 = f60_len(_6);
    _7 = _4 <= _1;
    if _7 {
        _9 = S0_string_0.get();
        _19 = 19usize;
        _10 = T17_RefSlice { f0: _9, f1: _19 };
        _8 = T45_RefStr { f0: _10 };
        _11 = f108_abort(_8, _2);
        rt::unreachable();
    }
    _12 = _0;
    _5 = f162_remove_last(_12);
    _14 = rt::Int::sub(_4, 1usize);
    _13 = _1 == _14;
    if _13 {
        _15 = _5;
        return _15;
    }
    _16 = _0;
    _3 = f163_replace(_16, _1, _5);
    return _3;
}

/// `alloc::vec::editing::impl-Vec-T-A::pop<hls::export::Cursor, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f62_pop(mut _0: *mut u8) -> T4_Option {
    let mut _1: T4_Option;
    let mut _2: bool;
    let mut _3: usize;
    let mut _4: *mut u8;
    let mut _5: T4_Option;
    let mut _6: T5_Cursor;
    let mut _7: *mut u8;
    _4 = _0;
    _3 = f60_len(_4);
    _2 = _3 == 0usize;
    if _2 {
        _5 = T4_Option::v0();
        return _5;
    }
    _7 = _0;
    _6 = f162_remove_last(_7);
    _1 = T4_Option::v1(_6);
    return _1;
}

/// `hls::cases::fold_all`
pub unsafe fn f63_fold_all(mut _0: u64, mut _1: *mut u8) -> u64 {
    let mut _2: u64;
    let mut _3: T72_Iter;
    let mut _4: T16_RefSlice;
    let mut _5: *mut u8;
    let mut _6: T34_Option;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: u64;
    let mut _10: u64;
    let mut _11: u64;
    let mut _12: *mut u8;
    let mut _15: u32;
    let mut _16: ();
    _4 = f15_words(_1);
    _3 = f164_into_iter(_4);
    'b0: {
        'b1: {
            {
                let mut storage = core::mem::MaybeUninit::<T72_Iter>::uninit();
                _5 = (&raw mut storage).cast::<u8>();
                _5.cast::<T72_Iter>().write(_3);
                'b2: {
                    'l3: loop {
                        _7 = _5;
                        _6 = f165_next(_7);
                        _15 = rt::Enum::variant_of(&_6);
                        match _15 as u32 {
                            1 => {
                                _8 = rt::field::<_, *mut u8>(&_6, 1, 0);
                                _10 = _0;
                                _11 = _8.cast::<u64>().read();
                                _9 = f64_fold(_10, _11);
                                _0 = _9;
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
                _12 = _5;
                _16 = f166_drop(_12);
            }
            break 'b0;
        }
    }
    _2 = _0;
    return _2;
}

/// `hls::cases::fold`
pub unsafe fn f64_fold(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64;
    let mut _3: u64;
    _3 = _0 ^ _1;
    _2 = f167_wrapping_mul(_3, 1099511628211u64);
    return _2;
}

/// `core::slice::iter::Iter::impl-Drop::drop<u8>`
#[inline]
pub unsafe fn f65_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `alloc::vec::impl-Drop-for-Vec-T-A::drop<hls::export::Cursor, alloc::alloc::Global, impl hls::export::impl-Drop-for-Cursor, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<alloc::alloc::Global>>`
pub unsafe fn f66_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: T36_Header;
    let mut _3: *mut u8;
    let mut _4: ();
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: T3_Global;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: ();
    let mut _11: usize;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _14: T3_Global;
    let mut _15: *mut u8;
    let mut _19: ();
    _1 = _0;
    _3 = _1;
    _4 = f168_truncate(_3, 0usize);
    _2 = _1.cast::<T36_Header>().read();
    {
        let mut storage = core::mem::MaybeUninit::<T3_Global>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _6 = _1.wrapping_add(rt::pick(12, 24));
        _7 = _6.cast::<T3_Global>().read();
        _5.cast::<T3_Global>().write(_7);
        _8 = _5;
        _9 = _2.f0;
        _11 = _2.f1;
        _10 = f169_deallocate_in(_8, _9, _11);
        _12 = _1.wrapping_add(rt::pick(12, 24));
        _14 = _5.cast::<T3_Global>().read();
        _12.cast::<T3_Global>().write(_14);
        _13 = ();
    }
    _15 = _0.wrapping_add(rt::pick(12, 24));
    _19 = f170_drop(_15);
    return ();
}

/// `alloc::vec::impl-Drop-for-Vec-T-A::drop<u64, alloc::alloc::Global, impl core::ops::impl-Drop-for-T<u64>, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<alloc::alloc::Global>>`
pub unsafe fn f67_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: T2_Header;
    let mut _3: *mut u8;
    let mut _4: ();
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: T3_Global;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: ();
    let mut _11: usize;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _14: T3_Global;
    let mut _15: *mut u8;
    let mut _19: ();
    _1 = _0;
    _3 = _1;
    _4 = f171_truncate(_3, 0usize);
    _2 = _1.cast::<T2_Header>().read();
    {
        let mut storage = core::mem::MaybeUninit::<T3_Global>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _6 = _1.wrapping_add(rt::pick(12, 24));
        _7 = _6.cast::<T3_Global>().read();
        _5.cast::<T3_Global>().write(_7);
        _8 = _5;
        _9 = _2.f0;
        _11 = _2.f1;
        _10 = f172_deallocate_in(_8, _9, _11);
        _12 = _1.wrapping_add(rt::pick(12, 24));
        _14 = _5.cast::<T3_Global>().read();
        _12.cast::<T3_Global>().write(_14);
        _13 = ();
    }
    _15 = _0.wrapping_add(rt::pick(12, 24));
    _19 = f170_drop(_15);
    return ();
}

/// `std::sync::mutex::impl-Drop-for-Mutex-T-L::drop<alloc::vec::Vec<std::sync::arc::Arc<hls::rendition::Rendition>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>, std::sync::mutex::Leveled, impl alloc::vec::impl-Drop-for-Vec-T-A<std::sync::arc::Arc<hls::rendition::Rendition>, alloc::alloc::Global, impl std::sync::arc::impl-Drop-for-Arc-T<hls::rendition::Rendition, impl hls::rendition::impl-Drop-for-Rendition>, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<alloc::alloc::Global>>>`
pub unsafe fn f68_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f173_drop(_1);
    _1 = _0.wrapping_add(rt::pick(12, 16));
    _5 = f174_drop(_1);
    return ();
}

/// `std::sync::arc::impl-Drop-for-Arc-T::drop<hls::fanout::Fanout, impl hls::fanout::Fanout::impl-Drop>`
pub unsafe fn f69_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: *mut u8;
    let mut _7: usize;
    let mut _8: *mut u8;
    let mut _9: ();
    let mut _10: T73_Observer;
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
        _9 = f175_drop(_12);
        _10 = T73_Observer { f0: _2 };
        _11 = f176_release(_10);
    }
    return ();
}

/// `std::sync::rw_lock::impl-RwLock-T-Leveled::read<hls::rendition::Metadata>`
pub unsafe fn f70_read(mut _0: *mut u8) -> T38_RwLockReadGuard {
    let mut _1: T38_RwLockReadGuard;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: ();
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    _3 = _0;
    _2 = _3;
    _4 = f177_acquire(_2, 1u32, 2147483645u32, 0u32);
    _7 = _0.wrapping_add(16);
    _6 = _7;
    _5 = _6;
    _1 = T38_RwLockReadGuard { f0: _2, f1: _5 };
    return _1;
}

/// `std::sync::rw_lock::guards::impl-Deref-for-RwLockReadGuard-T::deref<hls::rendition::Metadata>`
pub unsafe fn f71_deref(mut _0: *mut u8) -> *mut u8 {
    let mut _1: *mut u8;
    _1 = rt::non_null(_0.wrapping_add(rt::pick(4, 8)).cast::<*mut u8>().read());
    return _1;
}

/// `std::sync::rw_lock::guards::impl-Drop-for-RwLockReadGuard-T::drop<hls::rendition::Metadata>`
pub unsafe fn f72_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _3: ();
    _1 = _0;
    _2 = _1.cast::<*mut u8>().read();
    _3 = f178_release(_2, 4294967295u32);
    return ();
}

/// `std::sync::arc::impl-Deref-for-Arc-T::deref<hls::fanout::Target>`
pub unsafe fn f73_deref(mut _0: *mut u8) -> *mut u8 {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    _3 = rt::non_null(_0.cast::<*mut u8>().read());
    _2 = _3;
    _1 = _2.wrapping_add(rt::pick(8, 16));
    return _1;
}

/// `std::sync::mutex::impl-Mutex-T-Leveled::lock<hls::fanout::Watcher>`
pub unsafe fn f74_lock(mut _0: *mut u8) -> T39_MutexGuard {
    let mut _1: T39_MutexGuard;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: ();
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    _3 = _0;
    _2 = _3;
    _4 = f103_acquire(_2);
    _7 = _0.wrapping_add(16);
    _6 = _7;
    _5 = _6;
    _1 = T39_MutexGuard { f0: _2, f1: _5 };
    return _1;
}

/// `std::sync::mutex::impl-DerefMut-for-MutexGuard-T::deref_mut<hls::fanout::Watcher>`
pub unsafe fn f75_deref_mut(mut _0: *mut u8) -> *mut u8 {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    _2 = rt::non_null(_0.wrapping_add(rt::pick(4, 8)).cast::<*mut u8>().read());
    _1 = _2;
    return _1;
}

/// `std::sync::mutex::impl-Deref-for-MutexGuard-T::deref<hls::fanout::Watcher>`
pub unsafe fn f76_deref(mut _0: *mut u8) -> *mut u8 {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    _2 = rt::non_null(_0.wrapping_add(rt::pick(4, 8)).cast::<*mut u8>().read());
    _1 = _2;
    return _1;
}

/// `core::num::unsigned::arithmetic::impl-u64::saturating_add`
#[inline]
pub unsafe fn f77_saturating_add(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64;
    _2 = _0.saturating_add(_1);
    return _2;
}

/// `std::sync::mutex::impl-MutexGuard-T::unlock<hls::fanout::Watcher>`
pub unsafe fn f78_unlock(mut _0: T39_MutexGuard) -> () {
    let mut _1: *mut u8;
    let mut _2: ();
    let mut _3: ();
    _1 = _0.f0;
    _2 = ();
    _3 = f123_release(_1);
    return ();
}

/// `std::sync::mutex::impl-Mutex-T-Leveled::lock<hls::rendition::Claim>`
pub unsafe fn f79_lock(mut _0: *mut u8) -> T40_MutexGuard {
    let mut _1: T40_MutexGuard;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: ();
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    _3 = _0;
    _2 = _3;
    _4 = f103_acquire(_2);
    _7 = _0.wrapping_add(16);
    _6 = _7;
    _5 = _6;
    _1 = T40_MutexGuard { f0: _2, f1: _5 };
    return _1;
}

/// `core::option::impl-Option-T::is_some<u64>`
#[inline]
pub unsafe fn f80_is_some(mut _0: *mut u8) -> bool {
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

/// `std::sync::mutex::impl-Deref-for-MutexGuard-T::deref<hls::rendition::Claim>`
pub unsafe fn f81_deref(mut _0: *mut u8) -> *mut u8 {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    _2 = rt::non_null(_0.wrapping_add(rt::pick(4, 8)).cast::<*mut u8>().read());
    _1 = _2;
    return _1;
}

/// `std::sync::mutex::impl-DerefMut-for-MutexGuard-T::deref_mut<hls::rendition::Claim>`
pub unsafe fn f82_deref_mut(mut _0: *mut u8) -> *mut u8 {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    _2 = rt::non_null(_0.wrapping_add(rt::pick(4, 8)).cast::<*mut u8>().read());
    _1 = _2;
    return _1;
}

/// `std::sync::arc::impl-Deref-for-Arc-T::deref<hls::fanout::Live>`
pub unsafe fn f83_deref(mut _0: *mut u8) -> *mut u8 {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    _3 = rt::non_null(_0.cast::<*mut u8>().read());
    _2 = _3;
    _1 = _2.wrapping_add(rt::pick(8, 16));
    return _1;
}

/// `hls::fanout::impl-Live::clear`
pub unsafe fn f84_clear(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _3: T74_MutexGuard;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: ();
    let mut _8: ();
    let mut _9: T74_MutexGuard;
    {
        let mut storage = core::mem::MaybeUninit::<T74_MutexGuard>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _2 = _0;
        _3 = f179_lock(_2);
        _1.cast::<T74_MutexGuard>().write(_3);
        _5 = _1;
        _4 = f180_deref_mut(_5);
        _6 = _4;
        _7 = f181_clear(_6);
        _9 = _1.cast::<T74_MutexGuard>().read();
        _8 = f182_unlock(_9);
    }
    return ();
}

/// `std::sync::mutex::impl-Mutex-T-Leveled::lock<alloc::vec::Vec<std::sync::arc::Arc<hls::fanout::Live>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>>`
pub unsafe fn f85_lock(mut _0: *mut u8) -> T41_MutexGuard {
    let mut _1: T41_MutexGuard;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: ();
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    _3 = _0;
    _2 = _3;
    _4 = f103_acquire(_2);
    _7 = _0.wrapping_add(rt::pick(12, 16));
    _6 = _7;
    _5 = _6;
    _1 = T41_MutexGuard { f0: _2, f1: _5 };
    return _1;
}

/// `std::sync::mutex::impl-DerefMut-for-MutexGuard-T::deref_mut<alloc::vec::Vec<std::sync::arc::Arc<hls::fanout::Live>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>>`
pub unsafe fn f86_deref_mut(mut _0: *mut u8) -> *mut u8 {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    _2 = rt::non_null(_0.wrapping_add(rt::pick(4, 8)).cast::<*mut u8>().read());
    _1 = _2;
    return _1;
}

/// `alloc::vec::editing::impl-Vec-T-A::clear<std::sync::arc::Arc<hls::fanout::Live>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl std::sync::arc::impl-Drop-for-Arc-T<hls::fanout::Live, impl hls::fanout::Live::impl-Drop>>`
#[inline]
pub unsafe fn f87_clear(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: ();
    _1 = _0;
    _2 = f183_truncate(_1, 0usize);
    return ();
}

/// `std::sync::mutex::impl-MutexGuard-T::unlock<alloc::vec::Vec<std::sync::arc::Arc<hls::fanout::Live>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>>`
pub unsafe fn f88_unlock(mut _0: T41_MutexGuard) -> () {
    let mut _1: *mut u8;
    let mut _2: ();
    let mut _3: ();
    _1 = _0.f0;
    _2 = ();
    _3 = f123_release(_1);
    return ();
}

/// `std::sync::mutex::impl-MutexGuard-T::unlock<hls::rendition::Claim>`
pub unsafe fn f89_unlock(mut _0: T40_MutexGuard) -> () {
    let mut _1: *mut u8;
    let mut _2: ();
    let mut _3: ();
    _1 = _0.f0;
    _2 = ();
    _3 = f123_release(_1);
    return ();
}

/// `hls::fanout::impl-Fanout::stamp`
pub unsafe fn f90_stamp(mut _0: *mut u8, mut _1: u64, mut _2: bool) -> u64 {
    let mut _3: u64;
    let mut _4: *mut u8;
    let mut _5: u64;
    let mut _6: u64;
    let mut _7: *mut u8;
    let mut _8: T65_MutexGuard;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: *mut u8;
    let mut _14: ();
    let mut _15: T65_MutexGuard;
    {
        let mut storage = core::mem::MaybeUninit::<T65_MutexGuard>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _7 = _0.wrapping_add(8);
        _8 = f124_lock(_7);
        _4.cast::<T65_MutexGuard>().write(_8);
        _10 = _4;
        _9 = f126_deref(_10);
        _5 = _9.wrapping_add(rt::pick(24, 48)).cast::<u64>().read();
        _13 = _4;
        _12 = f125_deref_mut(_13);
        _11 = _12.wrapping_add(rt::pick(12, 24));
        _6 = f184_count(_11, _1, _5, _2);
        _15 = _4.cast::<T65_MutexGuard>().read();
        _14 = f132_unlock(_15);
        _3 = _6;
    }
    return _3;
}

/// `hls::fanout::impl-Live::push`
pub unsafe fn f91_push(mut _0: *mut u8, mut _1: T42_Row, mut _2: usize) -> () {
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T74_MutexGuard;
    let mut _6: bool;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: bool;
    let mut _10: *mut u8;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _14: bool;
    let mut _15: usize;
    let mut _16: *mut u8;
    let mut _17: *mut u8;
    let mut _18: *mut u8;
    let mut _19: T42_Row;
    let mut _20: *mut u8;
    let mut _21: *mut u8;
    let mut _22: *mut u8;
    let mut _23: T20_Location;
    let mut _24: ();
    let mut _25: T74_MutexGuard;
    {
        let mut storage = core::mem::MaybeUninit::<T74_MutexGuard>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        _4 = _0;
        _5 = f179_lock(_4);
        _3.cast::<T74_MutexGuard>().write(_5);
        _8 = _3;
        _7 = f185_deref(_8);
        _9 = _7.wrapping_add(rt::pick(12, 24)).cast::<bool>().read();
        _6 = !_9;
        if _6 {
            _11 = _3;
            _10 = f180_deref_mut(_11);
            _12 = _10;
            _13 = f186_push(_12, _1);
            _18 = _3;
            _17 = f185_deref(_18);
            _16 = _17;
            _15 = f187_len(_16);
            _14 = _15 > _2;
            if _14 {
                _21 = _3;
                _20 = f180_deref_mut(_21);
                _22 = _20;
                _23 = T20_Location::v0();
                _19 = f188_remove(_22, 0usize, _23);
            }
        }
        _25 = _3.cast::<T74_MutexGuard>().read();
        _24 = f182_unlock(_25);
    }
    return ();
}

/// `core::num::unsigned::arithmetic::impl-u64::saturating_sub`
#[inline]
pub unsafe fn f92_saturating_sub(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64;
    _2 = _0.saturating_sub(_1);
    return _2;
}

/// `alloc::vec::buffer::dangling_address<u64>`
#[inline]
pub unsafe fn f93_dangling_address() -> usize {
    let mut _0: usize;
    let mut _1: usize;
    let mut _2: bool;
    _1 = align_of::<u64>();
    _2 = _1 < 16usize;
    if _2 {
        _0 = 16usize;
    } else {
        _0 = _1;
    }
    return _0;
}

/// `alloc::vec::impl-Vec-T-A::push<u64, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f94_push(mut _0: *mut u8, mut _1: u64) -> () {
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
        _8 = size_of::<u64>();
        _7 = f120_doubled(_4, _8);
        _10 = _0.wrapping_add(rt::pick(12, 24));
        _11 = rt::non_null(_2.cast::<*mut u8>().read());
        _9 = f189_grow_to(_10, _11, _4, _7);
        _2.cast::<*mut u8>().write(_9);
        _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().write(_7);
    }
    _13 = rt::non_null(_2.cast::<*mut u8>().read());
    _12 = f190_slot(_13, _4);
    _12.cast::<u64>().write(_1);
    _14 = ();
    _15 = rt::Int::add(_4, 1usize);
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_15);
    return ();
}

/// `core::option::impl-Option-T-2::unwrap_or<u64, impl core::ops::impl-Drop-for-T<u64>>`
#[inline]
pub unsafe fn f95_unwrap_or(mut _0: T32_Option, mut _1: u64) -> u64 {
    let mut _2: *mut u8;
    let mut _3: u64;
    let mut _4: u64;
    let mut _5: ();
    let mut _6: bool;
    let mut _7: *mut u8;
    let mut _10: u32;
    let mut _11: ();
    {
        let mut storage = core::mem::MaybeUninit::<T32_Option>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _6 = false;
        _2.cast::<T32_Option>().write(_0);
        _6 = true;
        _10 = <T32_Option as rt::Enum>::variant(_2, true);
        match _10 as u32 {
            1 => {
                _6 = false;
                _4 = _2.wrapping_add(8).cast::<u64>().read();
                _5 = f191_drop(_1);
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
            _11 = f192_drop(_7);
        }
        _6 = false;
        return _3;
    }
    rt::unreachable()
}

/// `std::sync::mutex::impl-Deref-for-MutexGuard-T::deref<alloc::vec::Vec<std::sync::arc::Arc<hls::fanout::Live>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>>`
pub unsafe fn f96_deref(mut _0: *mut u8) -> *mut u8 {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    _2 = rt::non_null(_0.wrapping_add(rt::pick(4, 8)).cast::<*mut u8>().read());
    _1 = _2;
    return _1;
}

/// `alloc::vec::impl-Vec-T-A-2::len<std::sync::arc::Arc<hls::fanout::Live>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f97_len(mut _0: *mut u8) -> usize {
    let mut _1: usize;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    _3 = _0;
    _2 = _3;
    _1 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    return _1;
}

/// `alloc::vec::impl-DerefSlice-for-Vec-T-A::deref<std::sync::arc::Arc<hls::fanout::Live>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f98_deref(mut _0: *mut u8) -> T44_RefSlice {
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
    _6 = f193_from_raw_parts(_7, _9);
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

/// `core::slice::iter::impl-RefSlice-a-T::iter<std::sync::arc::Arc<hls::fanout::Live>>`
pub unsafe fn f99_iter(mut _0: T44_RefSlice) -> T43_Iter {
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

/// `core::slice::iter::impl-Iterator-for-Iter-a-T::next<std::sync::arc::Arc<hls::fanout::Live>>`
pub unsafe fn f100_next(mut _0: *mut u8) -> T34_Option {
    let mut _1: T34_Option;
    let mut _2: T44_RefSlice;
    let mut _3: usize;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: T34_Option;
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
        _6 = T34_Option::v0();
        return _6;
    }
    _7 = rt::Int::add(_3, 1usize);
    _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_7);
    _9 = _3;
    _12 = _2.f1;
    _10 = _2.f0;
    _12 = rt::Int::sub(_12, _9);
    _12 = rt::Int::sub(_12, 1usize);
    _16 = _10.cast::<T64_Arc>().wrapping_add(_9).cast::<u8>();
    _8 = _16;
    _1 = T34_Option::v1(_8);
    return _1;
}

/// `hls::fanout::impl-Live::write`
pub unsafe fn f101_write(mut _0: *mut u8, mut _1: *mut u8) -> () {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: T74_MutexGuard;
    let mut _5: T75_Iter;
    let mut _6: T76_RefSlice;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: T34_Option;
    let mut _12: *mut u8;
    let mut _13: *mut u8;
    let mut _15: *mut u8;
    let mut _16: u64;
    let mut _17: ();
    let mut _19: *mut u8;
    let mut _20: u64;
    let mut _21: ();
    let mut _23: *mut u8;
    let mut _24: u64;
    let mut _25: *mut u8;
    let mut _26: *mut u8;
    let mut _27: ();
    let mut _28: bool;
    let mut _30: *mut u8;
    let mut _31: u64;
    let mut _32: T32_Option;
    let mut _33: *mut u8;
    let mut _34: *mut u8;
    let mut _35: ();
    let mut _36: ();
    let mut _37: T74_MutexGuard;
    let mut _38: *mut u8;
    let mut _41: u32;
    let mut _42: ();
    {
        let mut storage = core::mem::MaybeUninit::<T74_MutexGuard>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _3 = _0;
        _4 = f179_lock(_3);
        _2.cast::<T74_MutexGuard>().write(_4);
        _8 = _2;
        _7 = f185_deref(_8);
        _9 = _7;
        _6 = f194_deref(_9);
        _5 = f195_iter(_6);
        'b0: {
            'b1: {
                {
                    let mut storage = core::mem::MaybeUninit::<T75_Iter>::uninit();
                    _10 = (&raw mut storage).cast::<u8>();
                    _10.cast::<T75_Iter>().write(_5);
                    'b2: {
                        'l3: loop {
                            _12 = _10;
                            _11 = f196_next(_12);
                            _41 = rt::Enum::variant_of(&_11);
                            match _41 as u32 {
                                1 => {
                                    _13 = rt::field::<_, *mut u8>(&_11, 1, 0);
                                    _16 = _13.cast::<u64>().read();
                                    _15 = _1;
                                    _17 = f94_push(_15, _16);
                                    _20 = _13.wrapping_add(8).cast::<u64>().read();
                                    _19 = _1;
                                    _21 = f94_push(_19, _20);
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
                    _42 = f197_drop(_38);
                }
                break 'b0;
            }
        }
        _26 = _2;
        _25 = f185_deref(_26);
        _28 = _25.wrapping_add(rt::pick(12, 24)).cast::<bool>().read();
        _24 = _28 as u64;
        _23 = _1;
        _27 = f94_push(_23, _24);
        _34 = _2;
        _33 = f185_deref(_34);
        _32 = _33.wrapping_add(rt::pick(16, 32)).cast::<T32_Option>().read();
        _31 = f95_unwrap_or(_32, 18446744073709551615u64);
        _30 = _1;
        _35 = f94_push(_30, _31);
        _37 = _2.cast::<T74_MutexGuard>().read();
        _36 = f182_unlock(_37);
    }
    return ();
}

/// `core::slice::iter::Iter::impl-Drop::drop<std::sync::arc::Arc<hls::fanout::Live>>`
#[inline]
pub unsafe fn f102_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `os::lock::acquire`
pub unsafe fn f103_acquire(mut _0: *mut u8) -> () {
    let mut _1: bool;
    let mut _2: bool;
    let mut _3: *mut u8;
    let mut _4: ();
    _3 = _0;
    _2 = f198_try_lock(_3);
    _1 = !_2;
    if _1 {
        _4 = f199_contend(_0, 16usize);
    }
    return ();
}

/// `core::slice::from_raw_parts<std::sync::arc::Arc<hls::rendition::Rendition>>`
#[inline]
pub unsafe fn f104_from_raw_parts(mut _0: *mut u8, mut _1: usize) -> T23_RefSlice {
    let mut _2: T23_RefSlice;
    let mut _3: T23_RefSlice;
    let mut _4: T23_RefSlice;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _8: usize;
    _5 = _0;
    _4 = T23_RefSlice { f0: _5, f1: _1 };
    _8 = _4.f1;
    _6 = _4.f0;
    _3 = T23_RefSlice { f0: _6, f1: _8 };
    _8 = _3.f1;
    _6 = _3.f0;
    _2 = T23_RefSlice { f0: _6, f1: _8 };
    return _2;
}

/// `core::slice::impl-RefSlice-a-T-3::len<std::sync::arc::Arc<hls::rendition::Rendition>>`
#[inline]
pub unsafe fn f105_len(mut _0: T23_RefSlice) -> usize {
    let mut _1: usize;
    _1 = _0.f1;
    return _1;
}

/// `hls::rendition::impl-Rendition::key`
pub unsafe fn f106_key(mut _0: *mut u8) -> u64 {
    let mut _1: u64;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    _3 = _0;
    _2 = f73_deref(_3);
    _1 = _2.cast::<u64>().read();
    return _1;
}

/// `alloc::vec::impl-Vec-T-A-2::len<std::sync::arc::Arc<hls::rendition::Rendition>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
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

/// `alloc::vec::editing::impl-Vec-T-A::swap_remove::string-0`
pub static S0_string_0: rt::Static<[u8; 19]> = rt::Static::new(unsafe { *b"index out of bounds" });

/// `core::panicking::abort`
#[inline(never)]
pub unsafe fn f108_abort(mut _0: T45_RefStr, mut _1: T20_Location) -> T46_generated_7f443bcd057b90f4 {
    let mut _2: T46_generated_7f443bcd057b90f4;
    let mut _3: T45_RefStr;
    let mut _4: T17_RefSlice;
    let mut _5: T17_RefSlice;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: T20_Location;
    let mut _11: T77_LocationText;
    let mut _12: *mut u8;
    let mut _14: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T77_LocationText>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T20_Location>::uninit();
            _9 = (&raw mut storage).cast::<u8>();
            _3 = _0;
            _10 = f200_aborting_caller(_1);
            _9.cast::<T20_Location>().write(_10);
            _8 = _9;
            _11 = f201_text(_8);
            _7.cast::<T77_LocationText>().write(_11);
            _6 = _7;
            _5 = f202_as_bytes(_6);
            _14 = _5.f1;
            _12 = _5.f0;
            _4 = T17_RefSlice { f0: _12, f1: _14 };
            _2 = f203_abort_at(_3, _4);
        }
    }
    return _2;
}

/// `alloc::vec::impl-Vec-T-A::remove_last<std::sync::arc::Arc<hls::rendition::Rendition>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f109_remove_last(mut _0: *mut u8) -> T6_Arc {
    let mut _1: T6_Arc;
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
    _7 = f122_slot(_8, _9);
    _6 = _7;
    _1 = _6.cast::<T6_Arc>().read();
    return _1;
}

/// `alloc::vec::impl-Vec-T-A::replace<std::sync::arc::Arc<hls::rendition::Rendition>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f110_replace(mut _0: *mut u8, mut _1: usize, mut _2: T6_Arc) -> T6_Arc {
    let mut _3: T6_Arc;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: T6_Arc;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: ();
    _5 = _0;
    _4 = _5;
    _8 = rt::non_null(_4.cast::<*mut u8>().read());
    _6 = f122_slot(_8, _1);
    _9 = _6;
    _7 = _9.cast::<T6_Arc>().read();
    _6.cast::<T6_Arc>().write(_2);
    _10 = ();
    _3 = _7;
    return _3;
}

/// `std::sync::arc::adding::add_one`
#[inline]
pub unsafe fn f111_add_one(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _3: bool;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: T46_generated_7f443bcd057b90f4;
    {
        let mut storage = core::mem::MaybeUninit::<u32>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<u32>().write(0u32);
        _2 = _1;
        _4 = core::sync::atomic::AtomicUsize::from_ptr(_0.cast()).fetch_add(1usize, core::sync::atomic::Ordering::SeqCst);
        _6 = !0usize;
        _5 = rt::Int::shr(_6, 1i32 as u64);
        _3 = _4 > _5;
        if _3 {
            _7 = f204_out_of_memory();
            rt::unreachable();
        }
    }
    return ();
}

/// `hls::rendition::impl-Rendition::retire`
pub unsafe fn f112_retire(mut _0: *mut u8) -> T48_Handoff {
    let mut _1: T48_Handoff;
    let mut _2: *mut u8;
    let mut _3: u64;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: T40_MutexGuard;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: *mut u8;
    let mut _14: *mut u8;
    let mut _15: *mut u8;
    let mut _16: *mut u8;
    let mut _17: T32_Option;
    let mut _18: ();
    let mut _19: ();
    let mut _20: T40_MutexGuard;
    let mut _21: *mut u8;
    let mut _22: *mut u8;
    let mut _23: *mut u8;
    let mut _24: T41_MutexGuard;
    let mut _25: T49_Vec;
    let mut _26: T43_Iter;
    let mut _27: T44_RefSlice;
    let mut _28: *mut u8;
    let mut _29: *mut u8;
    let mut _30: *mut u8;
    let mut _31: *mut u8;
    let mut _32: T34_Option;
    let mut _33: *mut u8;
    let mut _34: *mut u8;
    let mut _36: *mut u8;
    let mut _37: T64_Arc;
    let mut _38: ();
    let mut _39: ();
    let mut _40: T41_MutexGuard;
    let mut _41: bool;
    let mut _42: bool;
    let mut _43: *mut u8;
    let mut _44: *mut u8;
    let mut _45: *mut u8;
    let mut _46: *mut u8;
    let mut _47: *mut u8;
    let mut _49: *mut u8;
    let mut _50: T64_Arc;
    let mut _51: *mut u8;
    let mut _52: *mut u8;
    let mut _53: *mut u8;
    let mut _54: ();
    let mut _55: T49_Vec;
    let mut _56: *mut u8;
    let mut _59: u32;
    let mut _60: ();
    {
        let mut storage = core::mem::MaybeUninit::<T40_MutexGuard>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T41_MutexGuard>::uninit();
            _4 = (&raw mut storage).cast::<u8>();
            {
                let mut storage = core::mem::MaybeUninit::<T49_Vec>::uninit();
                _5 = (&raw mut storage).cast::<u8>();
                _6 = _0.wrapping_add(8);
                _7 = f79_lock(_6);
                _2.cast::<T40_MutexGuard>().write(_7);
                _9 = _2;
                _8 = f82_deref_mut(_9);
                _8.wrapping_add(16).cast::<bool>().write(true);
                _11 = _2;
                _10 = f81_deref(_11);
                _3 = _10.wrapping_add(8).cast::<u64>().read();
                _15 = _0;
                _14 = f73_deref(_15);
                _16 = _14.wrapping_add(rt::pick(80, 96));
                _13 = f83_deref(_16);
                _12 = _13;
                _17 = T32_Option::v0();
                _18 = f134_close(_12, _17);
                _20 = _2.cast::<T40_MutexGuard>().read();
                _19 = f89_unlock(_20);
                _23 = _0;
                _22 = f73_deref(_23);
                _21 = _22.wrapping_add(56);
                _24 = f85_lock(_21);
                _4.cast::<T41_MutexGuard>().write(_24);
                _25 = f113_new();
                _5.cast::<T49_Vec>().write(_25);
                _29 = _4;
                _28 = f96_deref(_29);
                _30 = _28;
                _27 = f98_deref(_30);
                _26 = f99_iter(_27);
                'b0: {
                    'b1: {
                        {
                            let mut storage = core::mem::MaybeUninit::<T43_Iter>::uninit();
                            _31 = (&raw mut storage).cast::<u8>();
                            _31.cast::<T43_Iter>().write(_26);
                            'b2: {
                                'l3: loop {
                                    _33 = _31;
                                    _32 = f100_next(_33);
                                    _59 = rt::Enum::variant_of(&_32);
                                    match _59 as u32 {
                                        1 => {
                                            _34 = rt::field::<_, *mut u8>(&_32, 1, 0);
                                            _37 = f205_clone(_34);
                                            _36 = _5;
                                            _38 = f206_push(_36, _37);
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
                            _56 = _31;
                            _60 = f102_drop(_56);
                        }
                        break 'b0;
                    }
                }
                _40 = _4.cast::<T41_MutexGuard>().read();
                _39 = f88_unlock(_40);
                _46 = _0;
                _45 = f73_deref(_46);
                _47 = _45.wrapping_add(rt::pick(80, 96));
                _44 = f83_deref(_47);
                _43 = _44;
                _42 = f207_is_empty(_43);
                _41 = !_42;
                if _41 {
                    _53 = _0;
                    _52 = f73_deref(_53);
                    _51 = _52.wrapping_add(rt::pick(80, 96));
                    _50 = f205_clone(_51);
                    _49 = _5;
                    _54 = f206_push(_49, _50);
                }
                _55 = _5.cast::<T49_Vec>().read();
                _1 = T48_Handoff { f0: _3, f1: _55 };
            }
        }
    }
    return _1;
}

/// `alloc::vec::impl-Vec-T::new<std::sync::arc::Arc<hls::fanout::Live>>`
#[inline]
pub unsafe fn f113_new() -> T49_Vec {
    let mut _0: T49_Vec;
    let mut _1: usize;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T50_Header;
    let mut _6: T3_Global;
    _1 = f208_dangling_address();
    _4 = core::ptr::without_provenance_mut::<u8>(0usize);
    _3 = _4.with_addr(_1);
    _2 = _3;
    _5 = T50_Header { f0: _2, f1: 0usize, f2: 0usize };
    _6 = T3_Global {  };
    _0 = T49_Vec { f0: _5, f1: _6 };
    return _0;
}

/// `hls::fanout::impl-Target::new`
pub unsafe fn f114_new(mut _0: u64, mut _1: T49_Vec) -> T58_Target {
    let mut _2: T58_Target;
    let mut _3: T61_Watcher;
    let mut _4: T32_Option;
    let mut _5: T59_Mutex;
    let mut _6: T62_Mutex;
    let mut _7: T64_Arc;
    let mut _8: T78_Live;
    _4 = T32_Option::v0();
    _3 = T61_Watcher { f0: true, f1: 0u64, f2: _4, f3: false };
    _5 = f209_with_level(_3);
    _6 = f210_with_level(_1);
    _8 = f211_new();
    _7 = f212_new(_8);
    _2 = T58_Target { f0: _0, f1: _5, f2: _6, f3: _7 };
    return _2;
}

/// `std::sync::arc::impl-Arc-T::new<hls::fanout::Target>`
pub unsafe fn f115_new(mut _0: T58_Target) -> T47_Arc {
    let mut _1: T47_Arc;
    let mut _2: *mut u8;
    _2 = f213_with_one_owner(_0);
    _1 = T47_Arc { f0: _2 };
    return _1;
}

/// `hls::fanout::impl-Fanout::register`
pub unsafe fn f116_register(mut _0: *mut u8, mut _1: *mut u8, mut _2: T21_Option) -> () {
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T65_MutexGuard;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: u64;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: *mut u8;
    let mut _14: T32_Option;
    let mut _15: ();
    let mut _16: *mut u8;
    let mut _17: *mut u8;
    let mut _18: *mut u8;
    let mut _19: ();
    let mut _20: *mut u8;
    let mut _21: *mut u8;
    let mut _23: *mut u8;
    let mut _24: T47_Arc;
    let mut _25: ();
    let mut _26: ();
    let mut _27: ();
    let mut _28: T65_MutexGuard;
    let mut _32: u32;
    {
        let mut storage = core::mem::MaybeUninit::<T65_MutexGuard>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        _4 = _0.wrapping_add(8);
        _5 = f124_lock(_4);
        _3.cast::<T65_MutexGuard>().write(_5);
        'b0: {
            'b1: {
                _7 = _3;
                _6 = f126_deref(_7);
                _32 = <T32_Option as rt::Enum>::variant(_6.wrapping_add(rt::pick(48, 72)), true);
                match _32 as u32 {
                    1 => {
                    }
                    _ => {
                        break 'b1;
                    }
                }
                _8 = _6.wrapping_add(rt::pick(56, 80)).cast::<u64>().read();
                _12 = _1;
                _11 = f73_deref(_12);
                _13 = _11.wrapping_add(rt::pick(80, 96));
                _10 = f83_deref(_13);
                _9 = _10;
                _14 = T32_Option::v1(_8);
                _15 = f134_close(_9, _14);
                break 'b0;
            }
        }
        _18 = _3;
        _17 = f125_deref_mut(_18);
        _16 = _17;
        _19 = f214_prune(_16);
        _21 = _3;
        _20 = f125_deref_mut(_21);
        _24 = f215_clone(_1);
        _23 = _20;
        _25 = f216_push(_23, _24);
        _26 = f217_drop(_2);
        _28 = _3.cast::<T65_MutexGuard>().read();
        _27 = f132_unlock(_28);
    }
    return ();
}

/// `std::sync::mutex::impl-Mutex-T-Leveled::with_level<hls::rendition::Claim>`
pub unsafe fn f117_with_level(mut _0: T51_Claim) -> T54_Mutex {
    let mut _1: T54_Mutex;
    let mut _2: T9_UnsafeCell;
    let mut _3: T10_RawLock;
    let mut _4: T55_UnsafeCell;
    let mut _5: T14_PhantomData;
    _3 = f136_unlocked();
    _2 = f137_new(_3);
    _4 = f218_new(_0);
    _5 = T14_PhantomData {  };
    _1 = T54_Mutex { f0: _2, f1: _4, f2: _5 };
    return _1;
}

/// `std::sync::rw_lock::impl-RwLock-T-Leveled::with_level<hls::rendition::Metadata>`
pub unsafe fn f118_with_level(mut _0: T18_Metadata) -> T56_RwLock {
    let mut _1: T56_RwLock;
    let mut _2: T9_UnsafeCell;
    let mut _3: T10_RawLock;
    let mut _4: T57_UnsafeCell;
    let mut _5: T14_PhantomData;
    _3 = f136_unlocked();
    _2 = f137_new(_3);
    _4 = f219_new(_0);
    _5 = T14_PhantomData {  };
    _1 = T56_RwLock { f0: _2, f1: _4, f2: _5 };
    return _1;
}

/// `std::sync::arc::impl-Arc-T::new<hls::rendition::Rendition>`
pub unsafe fn f119_new(mut _0: T53_Rendition) -> T6_Arc {
    let mut _1: T6_Arc;
    let mut _2: *mut u8;
    _2 = f220_with_one_owner(_0);
    _1 = T6_Arc { f0: _2 };
    return _1;
}

/// `alloc::vec::buffer::doubled`
#[inline]
pub unsafe fn f120_doubled(mut _0: usize, mut _1: usize) -> usize {
    let mut _2: usize;
    let mut _3: usize;
    let mut _4: usize;
    _3 = rt::Int::mul(2usize, _0);
    _4 = f221_least_capacity(_1);
    _2 = f222_max(_3, _4);
    return _2;
}

/// `alloc::vec::buffer::grow_to<std::sync::arc::Arc<hls::rendition::Rendition>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f121_grow_to(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> *mut u8 {
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: T3_Global;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _14: T3_Global;
    _5 = size_of::<T6_Arc>();
    _6 = align_of::<T6_Arc>();
    {
        let mut storage = core::mem::MaybeUninit::<T3_Global>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        _9 = _0;
        _10 = _9.cast::<T3_Global>().read();
        _7.cast::<T3_Global>().write(_10);
        _11 = _7;
        _12 = _1;
        _8 = f223_resize_or_abort(_11, _12, _2, _3, _5, _6);
        _14 = _7.cast::<T3_Global>().read();
        _0.cast::<T3_Global>().write(_14);
        _13 = ();
        _4 = _8;
    }
    return _4;
}

/// `alloc::vec::slot<std::sync::arc::Arc<hls::rendition::Rendition>>`
#[inline]
pub unsafe fn f122_slot(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T6_Arc>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _2 = _3.with_addr(_4);
    return _2;
}

/// `os::lock::release`
pub unsafe fn f123_release(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: ();
    _1 = _0;
    _2 = f224_give(_1);
    return ();
}

/// `std::sync::mutex::impl-Mutex-T-Leveled::lock<hls::fanout::Feed>`
pub unsafe fn f124_lock(mut _0: *mut u8) -> T65_MutexGuard {
    let mut _1: T65_MutexGuard;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: ();
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    _3 = _0;
    _2 = _3;
    _4 = f103_acquire(_2);
    _7 = _0.wrapping_add(16);
    _6 = _7;
    _5 = _6;
    _1 = T65_MutexGuard { f0: _2, f1: _5 };
    return _1;
}

/// `std::sync::mutex::impl-DerefMut-for-MutexGuard-T::deref_mut<hls::fanout::Feed>`
pub unsafe fn f125_deref_mut(mut _0: *mut u8) -> *mut u8 {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    _2 = rt::non_null(_0.wrapping_add(rt::pick(4, 8)).cast::<*mut u8>().read());
    _1 = _2;
    return _1;
}

/// `std::sync::mutex::impl-Deref-for-MutexGuard-T::deref<hls::fanout::Feed>`
pub unsafe fn f126_deref(mut _0: *mut u8) -> *mut u8 {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    _2 = rt::non_null(_0.wrapping_add(rt::pick(4, 8)).cast::<*mut u8>().read());
    _1 = _2;
    return _1;
}

/// `alloc::vec::impl-DerefSlice-for-Vec-T-A::deref<std::sync::arc::Arc<hls::fanout::Target>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f127_deref(mut _0: *mut u8) -> T67_RefSlice {
    let mut _1: T67_RefSlice;
    let mut _2: T67_RefSlice;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T67_RefSlice;
    let mut _6: T67_RefSlice;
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
    _6 = f225_from_raw_parts(_7, _9);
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

/// `core::slice::iter::impl-RefSlice-a-T::iter<std::sync::arc::Arc<hls::fanout::Target>>`
pub unsafe fn f128_iter(mut _0: T67_RefSlice) -> T66_Iter {
    let mut _1: T66_Iter;
    let mut _2: T67_RefSlice;
    let mut _3: *mut u8;
    let mut _5: usize;
    _5 = _0.f1;
    _3 = _0.f0;
    _2 = T67_RefSlice { f0: _3, f1: _5 };
    _1 = T66_Iter { f0: _2, f1: 0usize };
    return _1;
}

/// `core::slice::iter::impl-Iterator-for-Iter-a-T::next<std::sync::arc::Arc<hls::fanout::Target>>`
pub unsafe fn f129_next(mut _0: *mut u8) -> T34_Option {
    let mut _1: T34_Option;
    let mut _2: T67_RefSlice;
    let mut _3: usize;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: T34_Option;
    let mut _7: usize;
    let mut _8: *mut u8;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _12: usize;
    let mut _16: *mut u8;
    _2 = _0.cast::<T67_RefSlice>().read();
    _3 = _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _5 = _2.f1;
    _4 = _3 >= _5;
    if _4 {
        _6 = T34_Option::v0();
        return _6;
    }
    _7 = rt::Int::add(_3, 1usize);
    _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_7);
    _9 = _3;
    _12 = _2.f1;
    _10 = _2.f0;
    _12 = rt::Int::sub(_12, _9);
    _12 = rt::Int::sub(_12, 1usize);
    _16 = _10.cast::<T47_Arc>().wrapping_add(_9).cast::<u8>();
    _8 = _16;
    _1 = T34_Option::v1(_8);
    return _1;
}

/// `hls::fanout::impl-Target::cut`
pub unsafe fn f130_cut(mut _0: *mut u8) -> () {
    let mut _1: ();
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T32_Option;
    let mut _6: ();
    _1 = f226_stop(_0);
    _4 = _0.wrapping_add(rt::pick(80, 96));
    _3 = f83_deref(_4);
    _2 = _3;
    _5 = T32_Option::v0();
    _6 = f134_close(_2, _5);
    return ();
}

/// `core::slice::iter::Iter::impl-Drop::drop<std::sync::arc::Arc<hls::fanout::Target>>`
#[inline]
pub unsafe fn f131_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `std::sync::mutex::impl-MutexGuard-T::unlock<hls::fanout::Feed>`
pub unsafe fn f132_unlock(mut _0: T65_MutexGuard) -> () {
    let mut _1: *mut u8;
    let mut _2: ();
    let mut _3: ();
    _1 = _0.f0;
    _2 = ();
    _3 = f123_release(_1);
    return ();
}

/// `core::option::impl-Option-T::is_none<u64>`
#[inline]
pub unsafe fn f133_is_none(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _5: u32;
    _5 = <T32_Option as rt::Enum>::variant(_0, true);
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

/// `hls::fanout::impl-Live::close`
pub unsafe fn f134_close(mut _0: *mut u8, mut _1: T32_Option) -> () {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: T74_MutexGuard;
    let mut _5: bool;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: bool;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: T32_Option;
    let mut _12: *mut u8;
    let mut _13: *mut u8;
    let mut _14: ();
    let mut _15: T74_MutexGuard;
    {
        let mut storage = core::mem::MaybeUninit::<T74_MutexGuard>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _3 = _0;
        _4 = f179_lock(_3);
        _2.cast::<T74_MutexGuard>().write(_4);
        _7 = _2;
        _6 = f185_deref(_7);
        _8 = _6.wrapping_add(rt::pick(12, 24)).cast::<bool>().read();
        _5 = !_8;
        if _5 {
            _10 = _2;
            _9 = f180_deref_mut(_10);
            _9.wrapping_add(rt::pick(12, 24)).cast::<bool>().write(true);
            _11 = _1;
            _13 = _2;
            _12 = f180_deref_mut(_13);
            _12.wrapping_add(rt::pick(16, 32)).cast::<T32_Option>().write(_11);
        }
        _15 = _2.cast::<T74_MutexGuard>().read();
        _14 = f182_unlock(_15);
    }
    return ();
}

/// `alloc::vec::buffer::dangling_address<std::sync::arc::Arc<hls::rendition::Rendition>>`
#[inline]
pub unsafe fn f135_dangling_address() -> usize {
    let mut _0: usize;
    let mut _1: usize;
    let mut _2: bool;
    _1 = align_of::<T6_Arc>();
    _2 = _1 < 16usize;
    if _2 {
        _0 = 16usize;
    } else {
        _0 = _1;
    }
    return _0;
}

/// `os::lock::unlocked`
pub unsafe fn f136_unlocked() -> T10_RawLock {
    let mut _0: T10_RawLock;
    let mut _1: *mut u8;
    _1 = core::ptr::without_provenance_mut::<u8>(0usize);
    _0 = T10_RawLock { f0: 0u32, f1: 0u32, f2: _1 };
    return _0;
}

/// `core::cell::impl-UnsafeCell-T::new<os::lock::RawLock>`
#[inline]
pub unsafe fn f137_new(mut _0: T10_RawLock) -> T9_UnsafeCell {
    let mut _1: T9_UnsafeCell;
    _1 = T9_UnsafeCell { f0: _0 };
    return _1;
}

/// `core::cell::impl-UnsafeCell-T::new<alloc::vec::Vec<std::sync::arc::Arc<hls::rendition::Rendition>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>>`
#[inline]
pub unsafe fn f138_new(mut _0: T12_Vec) -> T11_UnsafeCell {
    let mut _1: T11_UnsafeCell;
    _1 = T11_UnsafeCell { f0: _0 };
    return _1;
}

/// `alloc::vec::impl-Vec-T::new<std::sync::arc::Arc<hls::fanout::Target>>`
#[inline]
pub unsafe fn f139_new() -> T28_Vec {
    let mut _0: T28_Vec;
    let mut _1: usize;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T29_Header;
    let mut _6: T3_Global;
    _1 = f227_dangling_address();
    _4 = core::ptr::without_provenance_mut::<u8>(0usize);
    _3 = _4.with_addr(_1);
    _2 = _3;
    _5 = T29_Header { f0: _2, f1: 0usize, f2: 0usize };
    _6 = T3_Global {  };
    _0 = T28_Vec { f0: _5, f1: _6 };
    return _0;
}

/// `alloc::vec::impl-Vec-T::new<hls::fanout::Count>`
#[inline]
pub unsafe fn f140_new() -> T30_Vec {
    let mut _0: T30_Vec;
    let mut _1: usize;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T31_Header;
    let mut _6: T3_Global;
    _1 = f228_dangling_address();
    _4 = core::ptr::without_provenance_mut::<u8>(0usize);
    _3 = _4.with_addr(_1);
    _2 = _3;
    _5 = T31_Header { f0: _2, f1: 0usize, f2: 0usize };
    _6 = T3_Global {  };
    _0 = T30_Vec { f0: _5, f1: _6 };
    return _0;
}

/// `std::sync::mutex::impl-Mutex-T-Leveled::with_level<hls::fanout::Feed>`
pub unsafe fn f141_with_level(mut _0: T27_Feed) -> T25_Mutex {
    let mut _1: T25_Mutex;
    let mut _2: T9_UnsafeCell;
    let mut _3: T10_RawLock;
    let mut _4: T26_UnsafeCell;
    let mut _5: T14_PhantomData;
    _3 = f136_unlocked();
    _2 = f137_new(_3);
    _4 = f229_new(_0);
    _5 = T14_PhantomData {  };
    _1 = T25_Mutex { f0: _2, f1: _4, f2: _5 };
    return _1;
}

/// `std::sync::arc::with_one_owner<hls::fanout::Fanout>`
pub unsafe fn f142_with_one_owner(mut _0: T24_Fanout) -> *mut u8 {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: T84_ArcInner;
    let mut _5: ();
    _2 = f230_allocate_one();
    _3 = _2;
    _4 = T84_ArcInner { f0: 1usize, f1: 1usize, f2: _0 };
    _3.cast::<T84_ArcInner>().write(_4);
    _5 = ();
    _1 = _2;
    return _1;
}

/// `std::sync::rw_lock::impl-RwLock-T-Leveled::write<hls::rendition::Metadata>`
pub unsafe fn f143_write(mut _0: *mut u8) -> T68_RwLockWriteGuard {
    let mut _1: T68_RwLockWriteGuard;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: ();
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    _3 = _0;
    _2 = _3;
    _4 = f177_acquire(_2, 2147483647u32, 0u32, 0u32);
    _7 = _0.wrapping_add(16);
    _6 = _7;
    _5 = _6;
    _1 = T68_RwLockWriteGuard { f0: _2, f1: _5 };
    return _1;
}

/// `std::sync::rw_lock::guards::impl-DerefMut-for-RwLockWriteGuard-T::deref_mut<hls::rendition::Metadata>`
pub unsafe fn f144_deref_mut(mut _0: *mut u8) -> *mut u8 {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    _2 = rt::non_null(_0.wrapping_add(rt::pick(4, 8)).cast::<*mut u8>().read());
    _1 = _2;
    return _1;
}

/// `std::sync::rw_lock::guards::impl-Drop-for-RwLockWriteGuard-T::drop<hls::rendition::Metadata>`
pub unsafe fn f145_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _3: ();
    _1 = _0;
    _2 = _1.cast::<*mut u8>().read();
    _3 = f178_release(_2, 2147483649u32);
    return ();
}

/// `hls::rendition::impl-Drop-for-Rendition::drop`
pub unsafe fn f146_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: ();
    let mut _6: *mut u8;
    let mut _10: ();
    _1 = _0;
    _4 = _1;
    _3 = f73_deref(_4);
    _2 = _3;
    _5 = f226_stop(_2);
    _6 = _0;
    _10 = f231_drop(_6);
    _6 = _0.wrapping_add(8);
    _10 = f232_drop(_6);
    _6 = _0.wrapping_add(48);
    _10 = f233_drop(_6);
    _6 = _0.wrapping_add(80);
    _10 = f234_drop(_6);
    return ();
}

/// `std::sync::arc::counts::impl-Observer-T::release<hls::rendition::Rendition>`
#[inline(never)]
pub unsafe fn f147_release(mut _0: T69_Observer) -> () {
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
        _7 = f235_deallocate_one(_1);
        return ();
    }
    _10 = _2.wrapping_add(rt::pick(4, 8));
    _11 = !0usize;
    _9 = core::sync::atomic::AtomicUsize::from_ptr(_10.cast()).fetch_add(_11, core::sync::atomic::Ordering::SeqCst);
    _8 = _9 == 1usize;
    if _8 {
        _12 = f235_deallocate_one(_1);
    }
    return ();
}

/// `core::option::Option::impl-PartialEq::eq<u64, impl core::cmp::scalars::impl-PartialEq-for-u64>`
#[inline]
pub unsafe fn f148_eq(mut _0: *mut u8, mut _1: *mut u8) -> bool {
    let mut _2: bool;
    let mut _3: u32;
    let mut _4: u32;
    let mut _5: bool;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _11: u32;
    _3 = <T32_Option as rt::Enum>::variant(_0, true);
    _4 = <T32_Option as rt::Enum>::variant(_1, true);
    _5 = _3 == _4;
    if _5 {
    } else {
        return false;
    }
    _11 = <T32_Option as rt::Enum>::variant(_0, true);
    match _11 as u32 {
        1 => {
            _6 = _0.wrapping_add(8);
            _7 = _1.wrapping_add(8);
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

/// `core::num::unsigned::arithmetic::impl-u64::wrapping_add`
#[inline]
pub unsafe fn f149_wrapping_add(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64;
    _2 = _0.wrapping_add(_1);
    return _2;
}

/// `hls::fanout::restart_all`
pub unsafe fn f150_restart_all(mut _0: *mut u8) -> () {
    let mut _1: usize;
    let mut _2: bool;
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: u64;
    let mut _7: u64;
    let mut _8: T71_RefSlice;
    let mut _9: *mut u8;
    let mut _10: usize;
    let mut _11: T86_MutSlice;
    let mut _12: *mut u8;
    let mut _13: usize;
    let mut _14: *mut u8;
    let mut _16: usize;
    let mut _20: *mut u8;
    _1 = 0usize;
    'b0: {
        'l1: loop {
            _3 = _1;
            _5 = _0;
            _4 = f237_len(_5);
            _2 = _3 < _4;
            if _2 {
                _9 = _0;
                _8 = f153_deref(_9);
                _10 = _1;
                _16 = _8.f1;
                _14 = _8.f0;
                _16 = rt::Int::sub(_16, _10);
                _16 = rt::Int::sub(_16, 1usize);
                _20 = _14.cast::<T85_Count>().wrapping_add(_10).cast::<u8>();
                _7 = _20.wrapping_add(8).cast::<u64>().read();
                _6 = f149_wrapping_add(_7, 1u64);
                _12 = _0;
                _11 = f238_deref_mut(_12);
                _13 = _1;
                _16 = _11.f1;
                _14 = _11.f0;
                _16 = rt::Int::sub(_16, _13);
                _16 = rt::Int::sub(_16, 1usize);
                _20 = _14.cast::<T85_Count>().wrapping_add(_13).cast::<u8>();
                _20.wrapping_add(8).cast::<u64>().write(_6);
                _1 = rt::Int::add(_1, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `hls::fanout::impl-Target::restart`
pub unsafe fn f151_restart(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: ();
    let mut _6: *mut u8;
    let mut _7: T41_MutexGuard;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: ();
    let mut _12: ();
    let mut _13: T41_MutexGuard;
    {
        let mut storage = core::mem::MaybeUninit::<T41_MutexGuard>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _4 = _0.wrapping_add(rt::pick(80, 96));
        _3 = f83_deref(_4);
        _2 = _3;
        _5 = f84_clear(_2);
        _6 = _0.wrapping_add(56);
        _7 = f85_lock(_6);
        _1.cast::<T41_MutexGuard>().write(_7);
        _9 = _1;
        _8 = f86_deref_mut(_9);
        _10 = _8;
        _11 = f87_clear(_10);
        _13 = _1.cast::<T41_MutexGuard>().read();
        _12 = f88_unlock(_13);
    }
    return ();
}

/// `alloc::vec::impl-Vec-T-A-2::len<std::sync::arc::Arc<hls::fanout::Target>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f152_len(mut _0: *mut u8) -> usize {
    let mut _1: usize;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    _3 = _0;
    _2 = _3;
    _1 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    return _1;
}

/// `alloc::vec::impl-DerefSlice-for-Vec-T-A::deref<hls::fanout::Count, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f153_deref(mut _0: *mut u8) -> T71_RefSlice {
    let mut _1: T71_RefSlice;
    let mut _2: T71_RefSlice;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T71_RefSlice;
    let mut _6: T71_RefSlice;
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
    _6 = f239_from_raw_parts(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T71_RefSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T71_RefSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T71_RefSlice { f0: _10, f1: _12 };
    return _1;
}

/// `core::slice::iter::impl-RefSlice-a-T::iter<hls::fanout::Count>`
pub unsafe fn f154_iter(mut _0: T71_RefSlice) -> T70_Iter {
    let mut _1: T70_Iter;
    let mut _2: T71_RefSlice;
    let mut _3: *mut u8;
    let mut _5: usize;
    _5 = _0.f1;
    _3 = _0.f0;
    _2 = T71_RefSlice { f0: _3, f1: _5 };
    _1 = T70_Iter { f0: _2, f1: 0usize };
    return _1;
}

/// `core::slice::iter::impl-Iterator-for-Iter-a-T::next<hls::fanout::Count>`
pub unsafe fn f155_next(mut _0: *mut u8) -> T34_Option {
    let mut _1: T34_Option;
    let mut _2: T71_RefSlice;
    let mut _3: usize;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: T34_Option;
    let mut _7: usize;
    let mut _8: *mut u8;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _12: usize;
    let mut _16: *mut u8;
    _2 = _0.cast::<T71_RefSlice>().read();
    _3 = _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _5 = _2.f1;
    _4 = _3 >= _5;
    if _4 {
        _6 = T34_Option::v0();
        return _6;
    }
    _7 = rt::Int::add(_3, 1usize);
    _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_7);
    _9 = _3;
    _12 = _2.f1;
    _10 = _2.f0;
    _12 = rt::Int::sub(_12, _9);
    _12 = rt::Int::sub(_12, 1usize);
    _16 = _10.cast::<T85_Count>().wrapping_add(_9).cast::<u8>();
    _8 = _16;
    _1 = T34_Option::v1(_8);
    return _1;
}

/// `core::slice::iter::Iter::impl-Drop::drop<hls::fanout::Count>`
#[inline]
pub unsafe fn f156_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `alloc::vec::impl-DerefSlice-for-Vec-T-A::deref<u64, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f157_deref(mut _0: *mut u8) -> T16_RefSlice {
    let mut _1: T16_RefSlice;
    let mut _2: T16_RefSlice;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T16_RefSlice;
    let mut _6: T16_RefSlice;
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
    _6 = f240_from_raw_parts(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T16_RefSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T16_RefSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T16_RefSlice { f0: _10, f1: _12 };
    return _1;
}

/// `alloc::vec::buffer::dangling_address<hls::export::Cursor>`
#[inline]
pub unsafe fn f158_dangling_address() -> usize {
    let mut _0: usize;
    let mut _1: usize;
    let mut _2: bool;
    _1 = align_of::<T5_Cursor>();
    _2 = _1 < 16usize;
    if _2 {
        _0 = 16usize;
    } else {
        _0 = _1;
    }
    return _0;
}

/// `core::slice::iter::impl-RefSlice-a-T::iter<u8>`
pub unsafe fn f159_iter(mut _0: T17_RefSlice) -> T37_Iter {
    let mut _1: T37_Iter;
    let mut _2: T17_RefSlice;
    let mut _3: *mut u8;
    let mut _5: usize;
    _5 = _0.f1;
    _3 = _0.f0;
    _2 = T17_RefSlice { f0: _3, f1: _5 };
    _1 = T37_Iter { f0: _2, f1: 0usize };
    return _1;
}

/// `alloc::vec::buffer::grow_to<hls::export::Cursor, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f160_grow_to(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> *mut u8 {
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: T3_Global;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _14: T3_Global;
    _5 = size_of::<T5_Cursor>();
    _6 = align_of::<T5_Cursor>();
    {
        let mut storage = core::mem::MaybeUninit::<T3_Global>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        _9 = _0;
        _10 = _9.cast::<T3_Global>().read();
        _7.cast::<T3_Global>().write(_10);
        _11 = _7;
        _12 = _1;
        _8 = f223_resize_or_abort(_11, _12, _2, _3, _5, _6);
        _14 = _7.cast::<T3_Global>().read();
        _0.cast::<T3_Global>().write(_14);
        _13 = ();
        _4 = _8;
    }
    return _4;
}

/// `alloc::vec::slot<hls::export::Cursor>`
#[inline]
pub unsafe fn f161_slot(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T5_Cursor>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _2 = _3.with_addr(_4);
    return _2;
}

/// `alloc::vec::impl-Vec-T-A::remove_last<hls::export::Cursor, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f162_remove_last(mut _0: *mut u8) -> T5_Cursor {
    let mut _1: T5_Cursor;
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
    _7 = f161_slot(_8, _9);
    _6 = _7;
    _1 = _6.cast::<T5_Cursor>().read();
    return _1;
}

/// `alloc::vec::impl-Vec-T-A::replace<hls::export::Cursor, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f163_replace(mut _0: *mut u8, mut _1: usize, mut _2: T5_Cursor) -> T5_Cursor {
    let mut _3: T5_Cursor;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: T5_Cursor;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: ();
    _5 = _0;
    _4 = _5;
    _8 = rt::non_null(_4.cast::<*mut u8>().read());
    _6 = f161_slot(_8, _1);
    _9 = _6;
    _7 = _9.cast::<T5_Cursor>().read();
    _6.cast::<T5_Cursor>().write(_2);
    _10 = ();
    _3 = _7;
    return _3;
}

/// `core::slice::iter::impl-IntoIterator-for-a-T::into_iter<u64>`
pub unsafe fn f164_into_iter(mut _0: T16_RefSlice) -> T72_Iter {
    let mut _1: T72_Iter;
    _1 = f241_iter(_0);
    return _1;
}

/// `core::slice::iter::impl-Iterator-for-Iter-a-T::next<u64>`
pub unsafe fn f165_next(mut _0: *mut u8) -> T34_Option {
    let mut _1: T34_Option;
    let mut _2: T16_RefSlice;
    let mut _3: usize;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: T34_Option;
    let mut _7: usize;
    let mut _8: *mut u8;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _12: usize;
    let mut _16: *mut u8;
    _2 = _0.cast::<T16_RefSlice>().read();
    _3 = _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _5 = _2.f1;
    _4 = _3 >= _5;
    if _4 {
        _6 = T34_Option::v0();
        return _6;
    }
    _7 = rt::Int::add(_3, 1usize);
    _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_7);
    _9 = _3;
    _12 = _2.f1;
    _10 = _2.f0;
    _12 = rt::Int::sub(_12, _9);
    _12 = rt::Int::sub(_12, 1usize);
    _16 = _10.cast::<u64>().wrapping_add(_9).cast::<u8>();
    _8 = _16;
    _1 = T34_Option::v1(_8);
    return _1;
}

/// `core::slice::iter::Iter::impl-Drop::drop<u64>`
#[inline]
pub unsafe fn f166_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `core::num::unsigned::arithmetic::impl-u64::wrapping_mul`
#[inline]
pub unsafe fn f167_wrapping_mul(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64;
    _2 = _0.wrapping_mul(_1);
    return _2;
}

/// `alloc::vec::impl-Vec-T-A-2::truncate<hls::export::Cursor, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl hls::export::impl-Drop-for-Cursor>`
pub unsafe fn f168_truncate(mut _0: *mut u8, mut _1: usize) -> () {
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
    _3 = f242_drops_nothing();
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
                _12 = f161_slot(_5, _6);
                _14 = _12;
                _13 = f17_drop(_14);
                _6 = rt::Int::add(_6, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `alloc::vec::buffer::deallocate_in<hls::export::Cursor, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f169_deallocate_in(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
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
    _5 = size_of::<T5_Cursor>();
    _3 = rt::Int::mul(_2, _5);
    _6 = _1;
    _7 = align_of::<T5_Cursor>();
    _8 = f243_deallocate(_0, _6, _3, _7);
    return ();
}

/// `core::ops::impl-Drop-for-T::drop<alloc::alloc::Global>`
#[inline]
pub unsafe fn f170_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `alloc::vec::impl-Vec-T-A-2::truncate<u64, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<u64>>`
pub unsafe fn f171_truncate(mut _0: *mut u8, mut _1: usize) -> () {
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
    _3 = f244_drops_nothing();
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
                _12 = f190_slot(_5, _6);
                _14 = _12;
                _13 = f245_drop(_14);
                _6 = rt::Int::add(_6, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `alloc::vec::buffer::deallocate_in<u64, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f172_deallocate_in(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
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
    _5 = size_of::<u64>();
    _3 = rt::Int::mul(_2, _5);
    _6 = _1;
    _7 = align_of::<u64>();
    _8 = f243_deallocate(_0, _6, _3, _7);
    return ();
}

/// `core::cell::UnsafeCell::impl-Drop::drop<os::lock::RawLock, impl os::lock::RawLock::impl-Drop>`
#[inline]
pub unsafe fn f173_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f246_drop(_1);
    return ();
}

/// `core::cell::UnsafeCell::impl-Drop::drop<alloc::vec::Vec<std::sync::arc::Arc<hls::rendition::Rendition>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>, impl alloc::vec::impl-Drop-for-Vec-T-A<std::sync::arc::Arc<hls::rendition::Rendition>, alloc::alloc::Global, impl std::sync::arc::impl-Drop-for-Arc-T<hls::rendition::Rendition, impl hls::rendition::impl-Drop-for-Rendition>, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<alloc::alloc::Global>>>`
#[inline]
pub unsafe fn f174_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f247_drop(_1);
    return ();
}

/// `hls::fanout::Fanout::impl-Drop::drop`
#[inline]
pub unsafe fn f175_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0.wrapping_add(8);
    _5 = f248_drop(_1);
    return ();
}

/// `std::sync::arc::counts::impl-Observer-T::release<hls::fanout::Fanout>`
#[inline(never)]
pub unsafe fn f176_release(mut _0: T73_Observer) -> () {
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
        _7 = f249_deallocate_one(_1);
        return ();
    }
    _10 = _2.wrapping_add(rt::pick(4, 8));
    _11 = !0usize;
    _9 = core::sync::atomic::AtomicUsize::from_ptr(_10.cast()).fetch_add(_11, core::sync::atomic::Ordering::SeqCst);
    _8 = _9 == 1usize;
    if _8 {
        _12 = f249_deallocate_one(_1);
    }
    return ();
}

/// `os::semaphore::acquire`
pub unsafe fn f177_acquire(mut _0: *mut u8, mut _1: u32, mut _2: u32, mut _3: u32) -> () {
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: bool;
    let mut _10: bool;
    let mut _11: [u32; 2];
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _14: ();
    let mut _15: ();
    let mut _16: ();
    let mut _17: ();
    {
        let mut storage = core::mem::MaybeUninit::<[u32; 2]>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        _4 = _0;
        _9 = f250_barge(_4, _1, _2, 100usize);
        if _9 {
            return ();
        }
        _10 = f251_enter_if_room(_4, _1, _2, 4294967295usize);
        if _10 {
            return ();
        }
        _5 = _0.wrapping_add(4);
        _6 = _0.wrapping_add(8);
        _11 = [0u32, 0u32];
        _7.cast::<[u32; 2]>().write(_11);
        _12 = _7;
        _8 = _12;
        _13 = f252_enqueue(_6, _8);
        _14 = f253_demand(_5);
        _15 = f254_dequeue(_6, _8);
        _16 = f255_demand(_4, _1, _2, _3);
        _17 = f224_give(_5);
    }
    return ();
}

/// `os::semaphore::release`
pub unsafe fn f178_release(mut _0: *mut u8, mut _1: u32) -> () {
    let mut _2: *mut u8;
    let mut _3: ();
    _2 = _0;
    _3 = f256_leave(_2, _1);
    return ();
}

/// `std::sync::mutex::impl-Mutex-T-Leveled::lock<hls::fanout::Window>`
pub unsafe fn f179_lock(mut _0: *mut u8) -> T74_MutexGuard {
    let mut _1: T74_MutexGuard;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: ();
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    _3 = _0;
    _2 = _3;
    _4 = f103_acquire(_2);
    _7 = _0.wrapping_add(16);
    _6 = _7;
    _5 = _6;
    _1 = T74_MutexGuard { f0: _2, f1: _5 };
    return _1;
}

/// `std::sync::mutex::impl-DerefMut-for-MutexGuard-T::deref_mut<hls::fanout::Window>`
pub unsafe fn f180_deref_mut(mut _0: *mut u8) -> *mut u8 {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    _2 = rt::non_null(_0.wrapping_add(rt::pick(4, 8)).cast::<*mut u8>().read());
    _1 = _2;
    return _1;
}

/// `alloc::vec::editing::impl-Vec-T-A::clear<hls::fanout::Row, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<hls::fanout::Row>>`
#[inline]
pub unsafe fn f181_clear(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: ();
    _1 = _0;
    _2 = f257_truncate(_1, 0usize);
    return ();
}

/// `std::sync::mutex::impl-MutexGuard-T::unlock<hls::fanout::Window>`
pub unsafe fn f182_unlock(mut _0: T74_MutexGuard) -> () {
    let mut _1: *mut u8;
    let mut _2: ();
    let mut _3: ();
    _1 = _0.f0;
    _2 = ();
    _3 = f123_release(_1);
    return ();
}

/// `alloc::vec::impl-Vec-T-A-2::truncate<std::sync::arc::Arc<hls::fanout::Live>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl std::sync::arc::impl-Drop-for-Arc-T<hls::fanout::Live, impl hls::fanout::Live::impl-Drop>>`
pub unsafe fn f183_truncate(mut _0: *mut u8, mut _1: usize) -> () {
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
    _3 = f258_drops_nothing();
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
                _12 = f259_slot(_5, _6);
                _14 = _12;
                _13 = f260_drop(_14);
                _6 = rt::Int::add(_6, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `hls::fanout::count`
pub unsafe fn f184_count(mut _0: *mut u8, mut _1: u64, mut _2: u64, mut _3: bool) -> u64 {
    let mut _4: u64;
    let mut _5: usize;
    let mut _6: u64;
    let mut _7: bool;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _11: bool;
    let mut _12: T71_RefSlice;
    let mut _13: *mut u8;
    let mut _14: usize;
    let mut _15: u64;
    let mut _16: u64;
    let mut _17: u64;
    let mut _18: T71_RefSlice;
    let mut _19: *mut u8;
    let mut _20: usize;
    let mut _21: u64;
    let mut _22: T86_MutSlice;
    let mut _23: *mut u8;
    let mut _24: usize;
    let mut _25: u64;
    let mut _26: u64;
    let mut _28: *mut u8;
    let mut _29: T85_Count;
    let mut _30: ();
    let mut _31: *mut u8;
    let mut _33: usize;
    let mut _37: *mut u8;
    _5 = 0usize;
    'b0: {
        'l1: loop {
            _8 = _5;
            _10 = _0;
            _9 = f237_len(_10);
            _7 = _8 < _9;
            if _7 {
                _13 = _0;
                _12 = f153_deref(_13);
                _14 = _5;
                _33 = _12.f1;
                _31 = _12.f0;
                _33 = rt::Int::sub(_33, _14);
                _33 = rt::Int::sub(_33, 1usize);
                _37 = _31.cast::<T85_Count>().wrapping_add(_14).cast::<u8>();
                _15 = _37.cast::<u64>().read();
                _11 = _15 == _1;
                if _11 {
                    _19 = _0;
                    _18 = f153_deref(_19);
                    _20 = _5;
                    _33 = _18.f1;
                    _31 = _18.f0;
                    _33 = rt::Int::sub(_33, _20);
                    _33 = rt::Int::sub(_33, 1usize);
                    _37 = _31.cast::<T85_Count>().wrapping_add(_20).cast::<u8>();
                    _17 = _37.wrapping_add(8).cast::<u64>().read();
                    _21 = _3 as u64;
                    _16 = f149_wrapping_add(_17, _21);
                    _23 = _0;
                    _22 = f238_deref_mut(_23);
                    _24 = _5;
                    _33 = _22.f1;
                    _31 = _22.f0;
                    _33 = rt::Int::sub(_33, _24);
                    _33 = rt::Int::sub(_33, 1usize);
                    _37 = _31.cast::<T85_Count>().wrapping_add(_24).cast::<u8>();
                    _37.wrapping_add(8).cast::<u64>().write(_16);
                    _25 = _16;
                    return _25;
                }
                _5 = rt::Int::add(_5, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    _26 = _3 as u64;
    _6 = f149_wrapping_add(_2, _26);
    _29 = T85_Count { f0: _1, f1: _6 };
    _28 = _0;
    _30 = f261_push(_28, _29);
    _4 = _6;
    return _4;
}

/// `std::sync::mutex::impl-Deref-for-MutexGuard-T::deref<hls::fanout::Window>`
pub unsafe fn f185_deref(mut _0: *mut u8) -> *mut u8 {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    _2 = rt::non_null(_0.wrapping_add(rt::pick(4, 8)).cast::<*mut u8>().read());
    _1 = _2;
    return _1;
}

/// `alloc::vec::impl-Vec-T-A::push<hls::fanout::Row, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f186_push(mut _0: *mut u8, mut _1: T42_Row) -> () {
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
        _8 = size_of::<T42_Row>();
        _7 = f120_doubled(_4, _8);
        _10 = _0.wrapping_add(rt::pick(12, 24));
        _11 = rt::non_null(_2.cast::<*mut u8>().read());
        _9 = f262_grow_to(_10, _11, _4, _7);
        _2.cast::<*mut u8>().write(_9);
        _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().write(_7);
    }
    _13 = rt::non_null(_2.cast::<*mut u8>().read());
    _12 = f263_slot(_13, _4);
    _12.cast::<T42_Row>().write(_1);
    _14 = ();
    _15 = rt::Int::add(_4, 1usize);
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_15);
    return ();
}

/// `alloc::vec::impl-Vec-T-A-2::len<hls::fanout::Row, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f187_len(mut _0: *mut u8) -> usize {
    let mut _1: usize;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    _3 = _0;
    _2 = _3;
    _1 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    return _1;
}

/// `alloc::vec::editing::impl-Vec-T-A::remove<hls::fanout::Row, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f188_remove(mut _0: *mut u8, mut _1: usize, mut _2: T20_Location) -> T42_Row {
    let mut _3: T42_Row;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: *mut u8;
    let mut _7: T45_RefStr;
    let mut _8: *mut u8;
    let mut _9: T17_RefSlice;
    let mut _10: T46_generated_7f443bcd057b90f4;
    let mut _11: *mut u8;
    let mut _14: usize;
    _6 = _0;
    _5 = f187_len(_6);
    _4 = _5 <= _1;
    if _4 {
        _8 = S1_string_0.get();
        _14 = 19usize;
        _9 = T17_RefSlice { f0: _8, f1: _14 };
        _7 = T45_RefStr { f0: _9 };
        _10 = f108_abort(_7, _2);
        rt::unreachable();
    }
    _11 = _0;
    _3 = f264_remove_at(_11, _1);
    return _3;
}

/// `alloc::vec::buffer::grow_to<u64, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f189_grow_to(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> *mut u8 {
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: T3_Global;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _14: T3_Global;
    _5 = size_of::<u64>();
    _6 = align_of::<u64>();
    {
        let mut storage = core::mem::MaybeUninit::<T3_Global>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        _9 = _0;
        _10 = _9.cast::<T3_Global>().read();
        _7.cast::<T3_Global>().write(_10);
        _11 = _7;
        _12 = _1;
        _8 = f223_resize_or_abort(_11, _12, _2, _3, _5, _6);
        _14 = _7.cast::<T3_Global>().read();
        _0.cast::<T3_Global>().write(_14);
        _13 = ();
        _4 = _8;
    }
    return _4;
}

/// `alloc::vec::slot<u64>`
#[inline]
pub unsafe fn f190_slot(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<u64>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _2 = _3.with_addr(_4);
    return _2;
}

/// `core::mem::drop<u64, impl core::ops::impl-Drop-for-T<u64>>`
#[inline]
pub unsafe fn f191_drop(mut _0: u64) -> () {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _6: ();
    {
        let mut storage = core::mem::MaybeUninit::<u64>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<u64>().write(_0);
        _2 = _1;
        _6 = f245_drop(_2);
        return ();
    }
    rt::unreachable()
}

/// `core::option::Option::impl-Drop::drop<u64, impl core::ops::impl-Drop-for-T<u64>>`
#[inline]
pub unsafe fn f192_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _4: u32;
    let mut _5: ();
    _4 = <T32_Option as rt::Enum>::variant(_0, true);
    match _4 as u32 {
        0 => {
            return ();
        }
        1 => {
            _1 = _0.wrapping_add(8);
            _5 = f245_drop(_1);
            return ();
        }
        _ => {
            rt::unreachable();
        }
    }
    rt::unreachable()
}

/// `core::slice::from_raw_parts<std::sync::arc::Arc<hls::fanout::Live>>`
#[inline]
pub unsafe fn f193_from_raw_parts(mut _0: *mut u8, mut _1: usize) -> T44_RefSlice {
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

/// `alloc::vec::impl-DerefSlice-for-Vec-T-A::deref<hls::fanout::Row, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f194_deref(mut _0: *mut u8) -> T76_RefSlice {
    let mut _1: T76_RefSlice;
    let mut _2: T76_RefSlice;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T76_RefSlice;
    let mut _6: T76_RefSlice;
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
    _6 = f265_from_raw_parts(_7, _9);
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

/// `core::slice::iter::impl-RefSlice-a-T::iter<hls::fanout::Row>`
pub unsafe fn f195_iter(mut _0: T76_RefSlice) -> T75_Iter {
    let mut _1: T75_Iter;
    let mut _2: T76_RefSlice;
    let mut _3: *mut u8;
    let mut _5: usize;
    _5 = _0.f1;
    _3 = _0.f0;
    _2 = T76_RefSlice { f0: _3, f1: _5 };
    _1 = T75_Iter { f0: _2, f1: 0usize };
    return _1;
}

/// `core::slice::iter::impl-Iterator-for-Iter-a-T::next<hls::fanout::Row>`
pub unsafe fn f196_next(mut _0: *mut u8) -> T34_Option {
    let mut _1: T34_Option;
    let mut _2: T76_RefSlice;
    let mut _3: usize;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: T34_Option;
    let mut _7: usize;
    let mut _8: *mut u8;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _12: usize;
    let mut _16: *mut u8;
    _2 = _0.cast::<T76_RefSlice>().read();
    _3 = _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _5 = _2.f1;
    _4 = _3 >= _5;
    if _4 {
        _6 = T34_Option::v0();
        return _6;
    }
    _7 = rt::Int::add(_3, 1usize);
    _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_7);
    _9 = _3;
    _12 = _2.f1;
    _10 = _2.f0;
    _12 = rt::Int::sub(_12, _9);
    _12 = rt::Int::sub(_12, 1usize);
    _16 = _10.cast::<T42_Row>().wrapping_add(_9).cast::<u8>();
    _8 = _16;
    _1 = T34_Option::v1(_8);
    return _1;
}

/// `core::slice::iter::Iter::impl-Drop::drop<hls::fanout::Row>`
#[inline]
pub unsafe fn f197_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `os::lock::word::try_lock`
pub unsafe fn f198_try_lock(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _2: u32;
    _2 = rt::old(core::sync::atomic::AtomicU32::from_ptr(_0.cast()).compare_exchange(0u32, 1u32, core::sync::atomic::Ordering::AcqRel, core::sync::atomic::Ordering::Acquire));
    _1 = _2 == 0u32;
    return _1;
}

/// `os::lock::contend`
pub unsafe fn f199_contend(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: bool;
    let mut _8: bool;
    let mut _9: [u32; 2];
    let mut _10: *mut u8;
    let mut _11: ();
    let mut _12: ();
    let mut _13: ();
    let mut _14: ();
    let mut _15: ();
    {
        let mut storage = core::mem::MaybeUninit::<[u32; 2]>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _2 = _0;
        _7 = f266_barge(_2, _1);
        if _7 {
            return ();
        }
        _3 = _0.wrapping_add(4);
        _8 = f267_stand_by(_2, _3, 16usize);
        if _8 {
            return ();
        }
        _4 = _0.wrapping_add(8);
        _9 = [0u32, 0u32];
        _5.cast::<[u32; 2]>().write(_9);
        _10 = _5;
        _6 = _10;
        _11 = f252_enqueue(_4, _6);
        _12 = f253_demand(_3);
        _13 = f254_dequeue(_4, _6);
        _14 = f268_claim(_2, 16usize);
        _15 = f224_give(_3);
    }
    return ();
}

/// `core::panicking::aborting_caller`
#[inline]
pub unsafe fn f200_aborting_caller(mut _0: T20_Location) -> T20_Location {
    let mut _1: T20_Location;
    _1 = _0;
    return _1;
}

/// `core::panicking::impl-Location::text`
pub unsafe fn f201_text(mut _0: *mut u8) -> T77_LocationText {
    let mut _1: T77_LocationText;
    let mut _2: *mut u8;
    let mut _3: usize;
    let mut _4: T87_generated_5515cc7a453fbe40;
    let mut _5: [u8; 277];
    let mut _6: [u8; 277];
    let mut _7: *mut u8;
    let mut _8: u64;
    let mut _9: *mut u8;
    let mut _10: T17_RefSlice;
    let mut _11: T17_RefSlice;
    let mut _12: [u8; 256];
    let mut _13: *mut u8;
    let mut _14: *mut u8;
    let mut _15: T89_generated_5515cc7a453fbe40;
    let mut _16: T17_RefSlice;
    let mut _17: T89_generated_5515cc7a453fbe40;
    let mut _18: usize;
    let mut _19: usize;
    let mut _20: u8;
    let mut _21: usize;
    let mut _22: T88_MutSlice;
    let mut _23: *mut u8;
    let mut _24: *mut u8;
    let mut _25: usize;
    let mut _26: T17_RefSlice;
    let mut _27: usize;
    let mut _28: T88_MutSlice;
    let mut _29: *mut u8;
    let mut _30: *mut u8;
    let mut _31: usize;
    let mut _32: u64;
    let mut _33: u64;
    let mut _34: usize;
    let mut _35: T88_MutSlice;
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
        _4 = T87_generated_5515cc7a453fbe40 { f0: _5, f1: 0usize };
        _6 = _4.f0;
        _2.cast::<[u8; 277]>().write(_6);
        _3 = _4.f1;
        'b0: {
            'b1: {
                _45 = <T20_Location as rt::Enum>::variant(_0, true);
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
                    _12 = f269_bytes_of(_7);
                    _9.cast::<[u8; 256]>().write(_12);
                    _14 = _9;
                    _13 = _14;
                    _44 = 256usize;
                    _10 = T17_RefSlice { f0: _13, f1: _44 };
                    _17 = f270_split_at(_10, 1usize);
                    _16 = _17.f1;
                    _19 = 0usize;
                    _48 = _9.wrapping_add(_19);
                    _20 = _48.read();
                    _18 = _20 as usize;
                    _15 = f270_split_at(_16, _18);
                    _11 = _15.f0;
                    _24 = _2;
                    _23 = _24;
                    _44 = 277usize;
                    _22 = T88_MutSlice { f0: _23, f1: _44 };
                    _25 = _3;
                    _44 = _11.f1;
                    _42 = _11.f0;
                    _26 = T17_RefSlice { f0: _42, f1: _44 };
                    _21 = f271_append(_22, _25, _26);
                    _3 = _21;
                    _30 = _2;
                    _29 = _30;
                    _44 = 277usize;
                    _28 = T88_MutSlice { f0: _29, f1: _44 };
                    _31 = _3;
                    _33 = rt::Int::shr(_8, 32i32 as u64);
                    _32 = rt::Int::add(_33, 1u64);
                    _27 = f272_append_number(_28, _31, _32);
                    _3 = _27;
                    _37 = _2;
                    _36 = _37;
                    _44 = 277usize;
                    _35 = T88_MutSlice { f0: _36, f1: _44 };
                    _38 = _3;
                    _40 = _8 & 4294967295u64;
                    _39 = rt::Int::add(_40, 1u64);
                    _34 = f272_append_number(_35, _38, _39);
                    _3 = _34;
                }
                break 'b0;
            }
        }
        _41 = _2.cast::<[u8; 277]>().read();
        _1 = T77_LocationText { f0: _41, f1: _3 };
    }
    return _1;
}

/// `core::panicking::impl-LocationText::as_bytes`
pub unsafe fn f202_as_bytes(mut _0: *mut u8) -> T17_RefSlice {
    let mut _1: T17_RefSlice;
    let mut _2: T17_RefSlice;
    let mut _3: T17_RefSlice;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: T17_RefSlice;
    let mut _7: bool;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: T17_RefSlice;
    let mut _11: *mut u8;
    let mut _12: T17_RefSlice;
    let mut _13: usize;
    let mut _14: T89_generated_5515cc7a453fbe40;
    let mut _15: T17_RefSlice;
    let mut _16: *mut u8;
    let mut _18: usize;
    _5 = _0.wrapping_add(rt::pick(4, 8));
    _4 = _5;
    _18 = 277usize;
    _3 = T17_RefSlice { f0: _4, f1: _18 };
    _8 = _0.cast::<usize>().read();
    _9 = f55_len(_3);
    _7 = _8 <= _9;
    if _7 {
        {
            let mut storage = core::mem::MaybeUninit::<T89_generated_5515cc7a453fbe40>::uninit();
            _11 = (&raw mut storage).cast::<u8>();
            _12 = _3;
            _13 = _0.cast::<usize>().read();
            _14 = f270_split_at(_12, _13);
            _11.cast::<T89_generated_5515cc7a453fbe40>().write(_14);
            _18 = _11.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
            _16 = rt::non_null(_11.cast::<*mut u8>().read());
            _10 = T17_RefSlice { f0: _16, f1: _18 };
        }
        _18 = _10.f1;
        _16 = _10.f0;
        _6 = T17_RefSlice { f0: _16, f1: _18 };
    } else {
        _18 = _3.f1;
        _16 = _3.f0;
        _15 = T17_RefSlice { f0: _16, f1: _18 };
        _18 = _15.f1;
        _16 = _15.f0;
        _6 = T17_RefSlice { f0: _16, f1: _18 };
    }
    _18 = _6.f1;
    _16 = _6.f0;
    _2 = T17_RefSlice { f0: _16, f1: _18 };
    _18 = _2.f1;
    _16 = _2.f0;
    _1 = T17_RefSlice { f0: _16, f1: _18 };
    return _1;
}

/// `core::panicking::abort_at`
#[inline(never)]
pub unsafe fn f203_abort_at(mut _0: T45_RefStr, mut _1: T17_RefSlice) -> T46_generated_7f443bcd057b90f4 {
    let mut _2: T46_generated_7f443bcd057b90f4;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: T17_RefSlice;
    let mut _6: [u8; 1024];
    let mut _7: T88_MutSlice;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: T17_RefSlice;
    let mut _11: T17_RefSlice;
    let mut _12: T45_RefStr;
    let mut _13: *mut u8;
    let mut _14: T17_RefSlice;
    let mut _15: bool;
    let mut _16: usize;
    let mut _17: usize;
    let mut _18: T88_MutSlice;
    let mut _19: *mut u8;
    let mut _20: *mut u8;
    let mut _21: usize;
    let mut _22: T17_RefSlice;
    let mut _23: T17_RefSlice;
    let mut _24: T45_RefStr;
    let mut _25: *mut u8;
    let mut _26: T17_RefSlice;
    let mut _27: usize;
    let mut _28: T88_MutSlice;
    let mut _29: *mut u8;
    let mut _30: *mut u8;
    let mut _31: usize;
    let mut _32: T17_RefSlice;
    let mut _33: T17_RefSlice;
    let mut _34: T45_RefStr;
    let mut _35: *mut u8;
    let mut _36: T17_RefSlice;
    let mut _37: usize;
    let mut _38: T88_MutSlice;
    let mut _39: *mut u8;
    let mut _40: *mut u8;
    let mut _41: usize;
    let mut _42: T17_RefSlice;
    let mut _43: usize;
    let mut _44: T88_MutSlice;
    let mut _45: *mut u8;
    let mut _46: *mut u8;
    let mut _47: usize;
    let mut _48: T17_RefSlice;
    let mut _49: T17_RefSlice;
    let mut _50: T45_RefStr;
    let mut _51: *mut u8;
    let mut _52: T17_RefSlice;
    let mut _53: usize;
    let mut _54: T88_MutSlice;
    let mut _55: *mut u8;
    let mut _56: *mut u8;
    let mut _57: usize;
    let mut _58: T17_RefSlice;
    let mut _59: T17_RefSlice;
    let mut _60: usize;
    let mut _61: T88_MutSlice;
    let mut _62: *mut u8;
    let mut _63: *mut u8;
    let mut _64: usize;
    let mut _65: T17_RefSlice;
    let mut _66: T17_RefSlice;
    let mut _67: T45_RefStr;
    let mut _68: *mut u8;
    let mut _69: T17_RefSlice;
    let mut _70: *mut u8;
    let mut _71: *mut u8;
    let mut _72: bool;
    let mut _73: bool;
    let mut _74: usize;
    let mut _75: usize;
    let mut _76: T17_RefSlice;
    let mut _77: *mut u8;
    let mut _78: T46_generated_7f443bcd057b90f4;
    let mut _79: T89_generated_5515cc7a453fbe40;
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
        _7 = T88_MutSlice { f0: _8, f1: _82 };
        _13 = S2_string_0.get();
        _82 = 8usize;
        _14 = T17_RefSlice { f0: _13, f1: _82 };
        _12 = T45_RefStr { f0: _14 };
        _11 = f273_as_bytes(_12);
        _82 = _11.f1;
        _80 = _11.f0;
        _10 = T17_RefSlice { f0: _80, f1: _82 };
        _4 = f271_append(_7, 0usize, _10);
        _16 = f55_len(_1);
        _15 = _16 == 0usize;
        if _15 {
            _20 = _3;
            _19 = _20;
            _82 = 1024usize;
            _18 = T88_MutSlice { f0: _19, f1: _82 };
            _21 = _4;
            _25 = S3_string_1.get();
            _82 = 2usize;
            _26 = T17_RefSlice { f0: _25, f1: _82 };
            _24 = T45_RefStr { f0: _26 };
            _23 = f273_as_bytes(_24);
            _82 = _23.f1;
            _80 = _23.f0;
            _22 = T17_RefSlice { f0: _80, f1: _82 };
            _17 = f271_append(_18, _21, _22);
            _4 = _17;
        } else {
            _30 = _3;
            _29 = _30;
            _82 = 1024usize;
            _28 = T88_MutSlice { f0: _29, f1: _82 };
            _31 = _4;
            _35 = S4_string_2.get();
            _82 = 4usize;
            _36 = T17_RefSlice { f0: _35, f1: _82 };
            _34 = T45_RefStr { f0: _36 };
            _33 = f273_as_bytes(_34);
            _82 = _33.f1;
            _80 = _33.f0;
            _32 = T17_RefSlice { f0: _80, f1: _82 };
            _27 = f271_append(_28, _31, _32);
            _4 = _27;
            _40 = _3;
            _39 = _40;
            _82 = 1024usize;
            _38 = T88_MutSlice { f0: _39, f1: _82 };
            _41 = _4;
            _82 = _1.f1;
            _80 = _1.f0;
            _42 = T17_RefSlice { f0: _80, f1: _82 };
            _37 = f271_append(_38, _41, _42);
            _4 = _37;
            _46 = _3;
            _45 = _46;
            _82 = 1024usize;
            _44 = T88_MutSlice { f0: _45, f1: _82 };
            _47 = _4;
            _51 = S5_string_3.get();
            _82 = 2usize;
            _52 = T17_RefSlice { f0: _51, f1: _82 };
            _50 = T45_RefStr { f0: _52 };
            _49 = f273_as_bytes(_50);
            _82 = _49.f1;
            _80 = _49.f0;
            _48 = T17_RefSlice { f0: _80, f1: _82 };
            _43 = f271_append(_44, _47, _48);
            _4 = _43;
        }
        _56 = _3;
        _55 = _56;
        _82 = 1024usize;
        _54 = T88_MutSlice { f0: _55, f1: _82 };
        _57 = _4;
        _59 = f273_as_bytes(_0);
        _82 = _59.f1;
        _80 = _59.f0;
        _58 = T17_RefSlice { f0: _80, f1: _82 };
        _53 = f271_append(_54, _57, _58);
        _4 = _53;
        _63 = _3;
        _62 = _63;
        _82 = 1024usize;
        _61 = T88_MutSlice { f0: _62, f1: _82 };
        _64 = _4;
        _68 = S6_string_4.get();
        _82 = 1usize;
        _69 = T17_RefSlice { f0: _68, f1: _82 };
        _67 = T45_RefStr { f0: _69 };
        _66 = f273_as_bytes(_67);
        _82 = _66.f1;
        _80 = _66.f0;
        _65 = T17_RefSlice { f0: _80, f1: _82 };
        _60 = f271_append(_61, _64, _65);
        _4 = _60;
        _71 = _3;
        _70 = _71;
        _82 = 1024usize;
        _5 = T17_RefSlice { f0: _70, f1: _82 };
        'b0: {
            'b1: {
                _72 = 0usize < _4;
                if _72 {
                } else {
                    break 'b1;
                }
                _74 = _4;
                _75 = f55_len(_5);
                _73 = _74 <= _75;
                if _73 {
                } else {
                    break 'b1;
                }
                {
                    let mut storage = core::mem::MaybeUninit::<T89_generated_5515cc7a453fbe40>::uninit();
                    _77 = (&raw mut storage).cast::<u8>();
                    _79 = f270_split_at(_5, _4);
                    _77.cast::<T89_generated_5515cc7a453fbe40>().write(_79);
                    _82 = _77.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
                    _80 = rt::non_null(_77.cast::<*mut u8>().read());
                    _76 = T17_RefSlice { f0: _80, f1: _82 };
                    _78 = f274_report(_76);
                }
                rt::unreachable();
            }
        }
        _2 = f275_abort();
    }
    return _2;
}

/// `alloc::alloc::out_of_memory`
#[inline(never)]
pub unsafe fn f204_out_of_memory() -> T46_generated_7f443bcd057b90f4 {
    let mut _0: T46_generated_7f443bcd057b90f4;
    rt::abort();
    return _0;
}

/// `std::sync::arc::impl-Clone-for-Arc-T::clone<hls::fanout::Live>`
pub unsafe fn f205_clone(mut _0: *mut u8) -> T64_Arc {
    let mut _1: T64_Arc;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: ();
    _2 = rt::non_null(_0.cast::<*mut u8>().read());
    _3 = _2;
    _4 = _3;
    _5 = f111_add_one(_4);
    _1 = T64_Arc { f0: _2 };
    return _1;
}

/// `alloc::vec::impl-Vec-T-A::push<std::sync::arc::Arc<hls::fanout::Live>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f206_push(mut _0: *mut u8, mut _1: T64_Arc) -> () {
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
        _8 = size_of::<T64_Arc>();
        _7 = f120_doubled(_4, _8);
        _10 = _0.wrapping_add(rt::pick(12, 24));
        _11 = rt::non_null(_2.cast::<*mut u8>().read());
        _9 = f276_grow_to(_10, _11, _4, _7);
        _2.cast::<*mut u8>().write(_9);
        _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().write(_7);
    }
    _13 = rt::non_null(_2.cast::<*mut u8>().read());
    _12 = f259_slot(_13, _4);
    _12.cast::<T64_Arc>().write(_1);
    _14 = ();
    _15 = rt::Int::add(_4, 1usize);
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_15);
    return ();
}

/// `hls::fanout::impl-Live::is_empty`
pub unsafe fn f207_is_empty(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _2: *mut u8;
    let mut _3: bool;
    let mut _4: *mut u8;
    let mut _5: T74_MutexGuard;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: ();
    let mut _11: T74_MutexGuard;
    {
        let mut storage = core::mem::MaybeUninit::<T74_MutexGuard>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _4 = _0;
        _5 = f179_lock(_4);
        _2.cast::<T74_MutexGuard>().write(_5);
        _9 = _2;
        _8 = f185_deref(_9);
        _7 = _8;
        _6 = f187_len(_7);
        _3 = _6 == 0usize;
        _11 = _2.cast::<T74_MutexGuard>().read();
        _10 = f182_unlock(_11);
        _1 = _3;
    }
    return _1;
}

/// `alloc::vec::buffer::dangling_address<std::sync::arc::Arc<hls::fanout::Live>>`
#[inline]
pub unsafe fn f208_dangling_address() -> usize {
    let mut _0: usize;
    let mut _1: usize;
    let mut _2: bool;
    _1 = align_of::<T64_Arc>();
    _2 = _1 < 16usize;
    if _2 {
        _0 = 16usize;
    } else {
        _0 = _1;
    }
    return _0;
}

/// `std::sync::mutex::impl-Mutex-T-Leveled::with_level<hls::fanout::Watcher>`
pub unsafe fn f209_with_level(mut _0: T61_Watcher) -> T59_Mutex {
    let mut _1: T59_Mutex;
    let mut _2: T9_UnsafeCell;
    let mut _3: T10_RawLock;
    let mut _4: T60_UnsafeCell;
    let mut _5: T14_PhantomData;
    _3 = f136_unlocked();
    _2 = f137_new(_3);
    _4 = f277_new(_0);
    _5 = T14_PhantomData {  };
    _1 = T59_Mutex { f0: _2, f1: _4, f2: _5 };
    return _1;
}

/// `std::sync::mutex::impl-Mutex-T-Leveled::with_level<alloc::vec::Vec<std::sync::arc::Arc<hls::fanout::Live>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>>`
pub unsafe fn f210_with_level(mut _0: T49_Vec) -> T62_Mutex {
    let mut _1: T62_Mutex;
    let mut _2: T9_UnsafeCell;
    let mut _3: T10_RawLock;
    let mut _4: T63_UnsafeCell;
    let mut _5: T14_PhantomData;
    _3 = f136_unlocked();
    _2 = f137_new(_3);
    _4 = f278_new(_0);
    _5 = T14_PhantomData {  };
    _1 = T62_Mutex { f0: _2, f1: _4, f2: _5 };
    return _1;
}

/// `hls::fanout::impl-Live::new`
pub unsafe fn f211_new() -> T78_Live {
    let mut _0: T78_Live;
    let mut _1: T79_Mutex;
    let mut _2: T81_Window;
    let mut _3: T82_Vec;
    let mut _4: T32_Option;
    _3 = f279_new();
    _4 = T32_Option::v0();
    _2 = T81_Window { f0: _3, f1: false, f2: _4 };
    _1 = f280_with_level(_2);
    _0 = T78_Live { f0: _1 };
    return _0;
}

/// `std::sync::arc::impl-Arc-T::new<hls::fanout::Live>`
pub unsafe fn f212_new(mut _0: T78_Live) -> T64_Arc {
    let mut _1: T64_Arc;
    let mut _2: *mut u8;
    _2 = f281_with_one_owner(_0);
    _1 = T64_Arc { f0: _2 };
    return _1;
}

/// `std::sync::arc::with_one_owner<hls::fanout::Target>`
pub unsafe fn f213_with_one_owner(mut _0: T58_Target) -> *mut u8 {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: T90_ArcInner;
    let mut _5: ();
    _2 = f282_allocate_one();
    _3 = _2;
    _4 = T90_ArcInner { f0: 1usize, f1: 1usize, f2: _0 };
    _3.cast::<T90_ArcInner>().write(_4);
    _5 = ();
    _1 = _2;
    return _1;
}

/// `hls::fanout::prune`
pub unsafe fn f214_prune(mut _0: *mut u8) -> () {
    let mut _1: usize;
    let mut _2: bool;
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: *mut u8;
    let mut _9: T67_RefSlice;
    let mut _10: *mut u8;
    let mut _11: usize;
    let mut _12: *mut u8;
    let mut _13: *mut u8;
    let mut _14: T20_Location;
    let mut _15: T47_Arc;
    let mut _16: *mut u8;
    let mut _18: usize;
    let mut _20: ();
    let mut _22: *mut u8;
    _1 = 0usize;
    'b0: {
        'l1: loop {
            _3 = _1;
            _5 = _0;
            _4 = f152_len(_5);
            _2 = _3 < _4;
            if _2 {
                _10 = _0;
                _9 = f127_deref(_10);
                _11 = _1;
                _18 = _9.f1;
                _16 = _9.f0;
                _18 = rt::Int::sub(_18, _11);
                _18 = rt::Int::sub(_18, 1usize);
                _22 = _16.cast::<T47_Arc>().wrapping_add(_11).cast::<u8>();
                _8 = _22;
                _7 = f283_strong_count(_8);
                _6 = _7 == 1usize;
                if _6 {
                    {
                        let mut storage = core::mem::MaybeUninit::<T47_Arc>::uninit();
                        _12 = (&raw mut storage).cast::<u8>();
                        _13 = _0;
                        _14 = T20_Location::v0();
                        _15 = f284_swap_remove(_13, _1, _14);
                        _12.cast::<T47_Arc>().write(_15);
                        _16 = _12;
                        _20 = f231_drop(_16);
                    }
                } else {
                    _1 = rt::Int::add(_1, 1usize);
                }
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `std::sync::arc::impl-Clone-for-Arc-T::clone<hls::fanout::Target>`
pub unsafe fn f215_clone(mut _0: *mut u8) -> T47_Arc {
    let mut _1: T47_Arc;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: ();
    _2 = rt::non_null(_0.cast::<*mut u8>().read());
    _3 = _2;
    _4 = _3;
    _5 = f111_add_one(_4);
    _1 = T47_Arc { f0: _2 };
    return _1;
}

/// `alloc::vec::impl-Vec-T-A::push<std::sync::arc::Arc<hls::fanout::Target>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f216_push(mut _0: *mut u8, mut _1: T47_Arc) -> () {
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
        _8 = size_of::<T47_Arc>();
        _7 = f120_doubled(_4, _8);
        _10 = _0.wrapping_add(rt::pick(12, 24));
        _11 = rt::non_null(_2.cast::<*mut u8>().read());
        _9 = f285_grow_to(_10, _11, _4, _7);
        _2.cast::<*mut u8>().write(_9);
        _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().write(_7);
    }
    _13 = rt::non_null(_2.cast::<*mut u8>().read());
    _12 = f286_slot(_13, _4);
    _12.cast::<T47_Arc>().write(_1);
    _14 = ();
    _15 = rt::Int::add(_4, 1usize);
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_15);
    return ();
}

/// `core::mem::drop<core::option::Option<std::sync::arc::Arc<hls::rendition::Rendition>>, impl core::option::Option::impl-Drop<std::sync::arc::Arc<hls::rendition::Rendition>, impl std::sync::arc::impl-Drop-for-Arc-T<hls::rendition::Rendition, impl hls::rendition::impl-Drop-for-Rendition>>>`
#[inline]
pub unsafe fn f217_drop(mut _0: T21_Option) -> () {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _6: ();
    {
        let mut storage = core::mem::MaybeUninit::<T21_Option>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<T21_Option>().write(_0);
        _2 = _1;
        _6 = f287_drop(_2);
        return ();
    }
    rt::unreachable()
}

/// `core::cell::impl-UnsafeCell-T::new<hls::rendition::Claim>`
#[inline]
pub unsafe fn f218_new(mut _0: T51_Claim) -> T55_UnsafeCell {
    let mut _1: T55_UnsafeCell;
    _1 = T55_UnsafeCell { f0: _0 };
    return _1;
}

/// `core::cell::impl-UnsafeCell-T::new<hls::rendition::Metadata>`
#[inline]
pub unsafe fn f219_new(mut _0: T18_Metadata) -> T57_UnsafeCell {
    let mut _1: T57_UnsafeCell;
    _1 = T57_UnsafeCell { f0: _0 };
    return _1;
}

/// `std::sync::arc::with_one_owner<hls::rendition::Rendition>`
pub unsafe fn f220_with_one_owner(mut _0: T53_Rendition) -> *mut u8 {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: T91_ArcInner;
    let mut _5: ();
    _2 = f288_allocate_one();
    _3 = _2;
    _4 = T91_ArcInner { f0: 1usize, f1: 1usize, f2: _0 };
    _3.cast::<T91_ArcInner>().write(_4);
    _5 = ();
    _1 = _2;
    return _1;
}

/// `alloc::vec::buffer::least_capacity`
#[inline]
pub unsafe fn f221_least_capacity(mut _0: usize) -> usize {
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
pub unsafe fn f222_max(mut _0: usize, mut _1: usize) -> usize {
    let mut _2: usize;
    _2 = Ord::max(_0, _1);
    return _2;
}

/// `alloc::vec::buffer::resize_or_abort<alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline(never)]
pub unsafe fn f223_resize_or_abort(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize, mut _4: usize, mut _5: usize) -> *mut u8 {
    let mut _6: *mut u8;
    let mut _7: T92_Result;
    let mut _8: *mut u8;
    let mut _9: T46_generated_7f443bcd057b90f4;
    let mut _13: u32;
    _7 = f289_resize(_0, _1, _2, _3, _4, _5);
    _13 = rt::Enum::variant_of(&_7);
    match _13 as u32 {
        0 => {
            _8 = rt::field::<_, *mut u8>(&_7, 0, rt::pick(4, 8));
            _6 = _8;
        }
        1 => {
            _9 = f204_out_of_memory();
            rt::unreachable();
        }
        _ => {
            rt::unreachable();
        }
    }
    return _6;
}

/// `os::lock::word::give`
pub unsafe fn f224_give(mut _0: *mut u8) -> () {
    let mut _1: bool;
    let mut _2: u32;
    let mut _3: bool;
    let mut _4: u32;
    let mut _5: u32;
    let mut _6: *mut u8;
    let mut _7: ();
    _2 = rt::old(core::sync::atomic::AtomicU32::from_ptr(_0.cast()).compare_exchange(1u32, 0u32, core::sync::atomic::Ordering::AcqRel, core::sync::atomic::Ordering::Acquire));
    _1 = _2 == 1u32;
    if _1 {
        return ();
    }
    _4 = rt::old(core::sync::atomic::AtomicU32::from_ptr(_0.cast()).compare_exchange(2u32, 0u32, core::sync::atomic::Ordering::AcqRel, core::sync::atomic::Ordering::Acquire));
    _3 = _4 != 2u32;
    if _3 {
        _5 = core::sync::atomic::AtomicU32::from_ptr(_0.cast()).swap(3u32, core::sync::atomic::Ordering::AcqRel);
    }
    _6 = _0;
    _7 = rt::wake(_6);
    return ();
}

/// `core::slice::from_raw_parts<std::sync::arc::Arc<hls::fanout::Target>>`
#[inline]
pub unsafe fn f225_from_raw_parts(mut _0: *mut u8, mut _1: usize) -> T67_RefSlice {
    let mut _2: T67_RefSlice;
    let mut _3: T67_RefSlice;
    let mut _4: T67_RefSlice;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _8: usize;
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

/// `hls::fanout::impl-Target::stop`
pub unsafe fn f226_stop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _3: T39_MutexGuard;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: T32_Option;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: ();
    let mut _12: T39_MutexGuard;
    {
        let mut storage = core::mem::MaybeUninit::<T39_MutexGuard>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _2 = _0.wrapping_add(8);
        _3 = f74_lock(_2);
        _1.cast::<T39_MutexGuard>().write(_3);
        _5 = _1;
        _4 = f75_deref_mut(_5);
        _4.wrapping_add(25).cast::<bool>().write(true);
        _6 = T32_Option::v0();
        _8 = _1;
        _7 = f75_deref_mut(_8);
        _7.cast::<T32_Option>().write(_6);
        _10 = _1;
        _9 = f75_deref_mut(_10);
        _9.wrapping_add(24).cast::<bool>().write(false);
        _12 = _1.cast::<T39_MutexGuard>().read();
        _11 = f78_unlock(_12);
    }
    return ();
}

/// `alloc::vec::buffer::dangling_address<std::sync::arc::Arc<hls::fanout::Target>>`
#[inline]
pub unsafe fn f227_dangling_address() -> usize {
    let mut _0: usize;
    let mut _1: usize;
    let mut _2: bool;
    _1 = align_of::<T47_Arc>();
    _2 = _1 < 16usize;
    if _2 {
        _0 = 16usize;
    } else {
        _0 = _1;
    }
    return _0;
}

/// `alloc::vec::buffer::dangling_address<hls::fanout::Count>`
#[inline]
pub unsafe fn f228_dangling_address() -> usize {
    let mut _0: usize;
    let mut _1: usize;
    let mut _2: bool;
    _1 = align_of::<T85_Count>();
    _2 = _1 < 16usize;
    if _2 {
        _0 = 16usize;
    } else {
        _0 = _1;
    }
    return _0;
}

/// `core::cell::impl-UnsafeCell-T::new<hls::fanout::Feed>`
#[inline]
pub unsafe fn f229_new(mut _0: T27_Feed) -> T26_UnsafeCell {
    let mut _1: T26_UnsafeCell;
    _1 = T26_UnsafeCell { f0: _0 };
    return _1;
}

/// `alloc::alloc::allocate_one<std::sync::arc::ArcInner<hls::fanout::Fanout>>`
pub unsafe fn f230_allocate_one() -> *mut u8 {
    let mut _0: *mut u8;
    let mut _1: *mut u8;
    let mut _2: usize;
    let mut _3: usize;
    _2 = size_of::<T84_ArcInner>();
    _3 = align_of::<T84_ArcInner>();
    _1 = f290_allocate_bytes(_2, _3);
    _0 = _1;
    return _0;
}

/// `std::sync::arc::impl-Drop-for-Arc-T::drop<hls::fanout::Target, impl hls::fanout::Target::impl-Drop>`
pub unsafe fn f231_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: *mut u8;
    let mut _7: usize;
    let mut _8: *mut u8;
    let mut _9: ();
    let mut _10: T94_Observer;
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
        _9 = f291_drop(_12);
        _10 = T94_Observer { f0: _2 };
        _11 = f292_release(_10);
    }
    return ();
}

/// `std::sync::mutex::impl-Drop-for-Mutex-T-L::drop<hls::rendition::Claim, std::sync::mutex::Leveled, impl hls::rendition::Claim::impl-Drop>`
pub unsafe fn f232_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f173_drop(_1);
    _1 = _0.wrapping_add(16);
    _5 = f293_drop(_1);
    return ();
}

/// `std::sync::rw_lock::impl-Drop-for-RwLock-T-L::drop<hls::rendition::Metadata, std::sync::mutex::Leveled, impl core::ops::impl-Drop-for-T<hls::rendition::Metadata>>`
pub unsafe fn f233_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f173_drop(_1);
    _1 = _0.wrapping_add(16);
    _5 = f294_drop(_1);
    return ();
}

/// `hls::rendition::Handle::impl-Drop::drop`
#[inline]
pub unsafe fn f234_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f69_drop(_1);
    return ();
}

/// `alloc::alloc::deallocate_one<std::sync::arc::ArcInner<hls::rendition::Rendition>>`
pub unsafe fn f235_deallocate_one(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: usize;
    let mut _3: usize;
    let mut _4: ();
    _1 = _0;
    _2 = size_of::<T91_ArcInner>();
    _3 = align_of::<T91_ArcInner>();
    _4 = f295_deallocate_bytes(_1, _2, _3);
    return ();
}

/// `core::cmp::scalars::impl-PartialEq-for-u64::eq`
#[inline]
pub unsafe fn f236_eq(mut _0: *mut u8, mut _1: *mut u8) -> bool {
    let mut _2: bool;
    let mut _3: u64;
    let mut _4: u64;
    _3 = _0.cast::<u64>().read();
    _4 = _1.cast::<u64>().read();
    _2 = _3 == _4;
    return _2;
}

/// `alloc::vec::impl-Vec-T-A-2::len<hls::fanout::Count, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f237_len(mut _0: *mut u8) -> usize {
    let mut _1: usize;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    _3 = _0;
    _2 = _3;
    _1 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    return _1;
}

/// `alloc::vec::impl-DerefSliceMut-for-Vec-T-A::deref_mut<hls::fanout::Count, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f238_deref_mut(mut _0: *mut u8) -> T86_MutSlice {
    let mut _1: T86_MutSlice;
    let mut _2: T86_MutSlice;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T86_MutSlice;
    let mut _6: T86_MutSlice;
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
    _6 = f296_from_raw_parts_mut(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T86_MutSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T86_MutSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T86_MutSlice { f0: _10, f1: _12 };
    return _1;
}

/// `core::slice::from_raw_parts<hls::fanout::Count>`
#[inline]
pub unsafe fn f239_from_raw_parts(mut _0: *mut u8, mut _1: usize) -> T71_RefSlice {
    let mut _2: T71_RefSlice;
    let mut _3: T71_RefSlice;
    let mut _4: T71_RefSlice;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _8: usize;
    _5 = _0;
    _4 = T71_RefSlice { f0: _5, f1: _1 };
    _8 = _4.f1;
    _6 = _4.f0;
    _3 = T71_RefSlice { f0: _6, f1: _8 };
    _8 = _3.f1;
    _6 = _3.f0;
    _2 = T71_RefSlice { f0: _6, f1: _8 };
    return _2;
}

/// `core::slice::from_raw_parts<u64>`
#[inline]
pub unsafe fn f240_from_raw_parts(mut _0: *mut u8, mut _1: usize) -> T16_RefSlice {
    let mut _2: T16_RefSlice;
    let mut _3: T16_RefSlice;
    let mut _4: T16_RefSlice;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _8: usize;
    _5 = _0;
    _4 = T16_RefSlice { f0: _5, f1: _1 };
    _8 = _4.f1;
    _6 = _4.f0;
    _3 = T16_RefSlice { f0: _6, f1: _8 };
    _8 = _3.f1;
    _6 = _3.f0;
    _2 = T16_RefSlice { f0: _6, f1: _8 };
    return _2;
}

/// `core::slice::iter::impl-RefSlice-a-T::iter<u64>`
pub unsafe fn f241_iter(mut _0: T16_RefSlice) -> T72_Iter {
    let mut _1: T72_Iter;
    let mut _2: T16_RefSlice;
    let mut _3: *mut u8;
    let mut _5: usize;
    _5 = _0.f1;
    _3 = _0.f0;
    _2 = T16_RefSlice { f0: _3, f1: _5 };
    _1 = T72_Iter { f0: _2, f1: 0usize };
    return _1;
}

/// `core::ops::Drop::drops_nothing<hls::export::Cursor, impl hls::export::impl-Drop-for-Cursor>`
#[inline]
pub unsafe fn f242_drops_nothing() -> bool {
    let mut _0: bool;
    _0 = false;
    return _0;
}

/// `alloc::alloc::impl-Allocator-for-Global::deallocate`
#[inline]
pub unsafe fn f243_deallocate(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> () {
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: ();
    _5 = S7_LEDGER.get();
    _4 = _5;
    _6 = f297_give_back(_1, _2, _3);
    return ();
}

/// `core::ops::impl-Drop-for-T::drops_nothing<u64>`
#[inline]
pub unsafe fn f244_drops_nothing() -> bool {
    let mut _0: bool;
    _0 = true;
    return _0;
}

/// `core::ops::impl-Drop-for-T::drop<u64>`
#[inline]
pub unsafe fn f245_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `os::lock::RawLock::impl-Drop::drop`
#[inline]
pub unsafe fn f246_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `alloc::vec::impl-Drop-for-Vec-T-A::drop<std::sync::arc::Arc<hls::rendition::Rendition>, alloc::alloc::Global, impl std::sync::arc::impl-Drop-for-Arc-T<hls::rendition::Rendition, impl hls::rendition::impl-Drop-for-Rendition>, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<alloc::alloc::Global>>`
pub unsafe fn f247_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: T13_Header;
    let mut _3: *mut u8;
    let mut _4: ();
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: T3_Global;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: ();
    let mut _11: usize;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _14: T3_Global;
    let mut _15: *mut u8;
    let mut _19: ();
    _1 = _0;
    _3 = _1;
    _4 = f298_truncate(_3, 0usize);
    _2 = _1.cast::<T13_Header>().read();
    {
        let mut storage = core::mem::MaybeUninit::<T3_Global>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _6 = _1.wrapping_add(rt::pick(12, 24));
        _7 = _6.cast::<T3_Global>().read();
        _5.cast::<T3_Global>().write(_7);
        _8 = _5;
        _9 = _2.f0;
        _11 = _2.f1;
        _10 = f299_deallocate_in(_8, _9, _11);
        _12 = _1.wrapping_add(rt::pick(12, 24));
        _14 = _5.cast::<T3_Global>().read();
        _12.cast::<T3_Global>().write(_14);
        _13 = ();
    }
    _15 = _0.wrapping_add(rt::pick(12, 24));
    _19 = f170_drop(_15);
    return ();
}

/// `std::sync::mutex::impl-Drop-for-Mutex-T-L::drop<hls::fanout::Feed, std::sync::mutex::Leveled, impl hls::fanout::Feed::impl-Drop>`
pub unsafe fn f248_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f173_drop(_1);
    _1 = _0.wrapping_add(16);
    _5 = f300_drop(_1);
    return ();
}

/// `alloc::alloc::deallocate_one<std::sync::arc::ArcInner<hls::fanout::Fanout>>`
pub unsafe fn f249_deallocate_one(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: usize;
    let mut _3: usize;
    let mut _4: ();
    _1 = _0;
    _2 = size_of::<T84_ArcInner>();
    _3 = align_of::<T84_ArcInner>();
    _4 = f295_deallocate_bytes(_1, _2, _3);
    return ();
}

/// `os::semaphore::count::barge`
pub unsafe fn f250_barge(mut _0: *mut u8, mut _1: u32, mut _2: u32, mut _3: usize) -> bool {
    let mut _4: bool;
    let mut _5: bool;
    let mut _6: u32;
    let mut _7: *mut u8;
    let mut _8: bool;
    let mut _9: bool;
    let mut _10: u32;
    let mut _11: u32;
    let mut _12: ();
    'b0: {
        'l1: loop {
            _5 = _3 != 0usize;
            if _5 {
                _3 = rt::Int::sub(_3, 1usize);
                _7 = _0;
                _6 = core::sync::atomic::AtomicU32::from_ptr(_7.cast()).load(core::sync::atomic::Ordering::Acquire);
                _8 = _6 <= _2;
                if _8 {
                    _11 = rt::Int::add(_6, _1);
                    _10 = rt::old(core::sync::atomic::AtomicU32::from_ptr(_0.cast()).compare_exchange(_6, _11, core::sync::atomic::Ordering::AcqRel, core::sync::atomic::Ordering::Acquire));
                    _9 = _10 == _6;
                    if _9 {
                        return true;
                    }
                }
                _12 = core::hint::spin_loop();
            } else {
                break 'b0;
            }
        }
    }
    _4 = false;
    return _4;
}

/// `os::semaphore::count::enter_if_room`
pub unsafe fn f251_enter_if_room(mut _0: *mut u8, mut _1: u32, mut _2: u32, mut _3: usize) -> bool {
    let mut _4: bool;
    let mut _5: bool;
    let mut _6: u32;
    let mut _7: *mut u8;
    let mut _8: bool;
    let mut _9: bool;
    let mut _10: u32;
    let mut _11: u32;
    let mut _12: ();
    'b0: {
        'l1: loop {
            _5 = _3 != 0usize;
            if _5 {
                _3 = rt::Int::sub(_3, 1usize);
                _7 = _0;
                _6 = core::sync::atomic::AtomicU32::from_ptr(_7.cast()).load(core::sync::atomic::Ordering::Acquire);
                _8 = _6 > _2;
                if _8 {
                    return false;
                }
                _11 = rt::Int::add(_6, _1);
                _10 = rt::old(core::sync::atomic::AtomicU32::from_ptr(_0.cast()).compare_exchange(_6, _11, core::sync::atomic::Ordering::AcqRel, core::sync::atomic::Ordering::Acquire));
                _9 = _10 == _6;
                if _9 {
                    return true;
                }
                _12 = core::hint::spin_loop();
            } else {
                break 'b0;
            }
        }
    }
    _4 = false;
    return _4;
}

/// `os::lock::queue::enqueue`
pub unsafe fn f252_enqueue(mut _0: *mut u8, mut _1: *mut u8) -> () {
    let mut _2: *mut u8;
    let mut _3: ();
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: *mut u8;
    let mut _7: ();
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: *mut u8;
    let mut _13: ();
    _1.cast::<u32>().write(0u32);
    _3 = ();
    _2 = core::sync::atomic::AtomicPtr::<u8>::from_ptr(_0.cast()).swap(_1, core::sync::atomic::Ordering::AcqRel);
    _6 = _2;
    _5 = _6.addr();
    _4 = _5 == 0usize;
    if _4 {
        return ();
    }
    _7 = f301_wait_for(_2);
    _9 = _2;
    _12 = _2;
    _11 = _12.addr();
    _10 = rt::Int::add(_11, 4usize);
    _8 = _9.with_addr(_10);
    _13 = f302_signal(_8);
    return ();
}

/// `os::lock::word::demand`
pub unsafe fn f253_demand(mut _0: *mut u8) -> () {
    let mut _1: bool;
    'b0: {
        'l1: loop {
            _1 = f303_attempt(_0, 4u32);
            if _1 {
                return ();
            }
        }
    }
    rt::unreachable()
}

/// `os::lock::queue::dequeue`
pub unsafe fn f254_dequeue(mut _0: *mut u8, mut _1: *mut u8) -> () {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: bool;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: usize;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: *mut u8;
    let mut _14: ();
    let mut _15: ();
    let mut _16: ();
    _4 = core::ptr::without_provenance_mut::<u8>(0usize);
    _2 = rt::old(core::sync::atomic::AtomicPtr::<u8>::from_ptr(_0.cast()).compare_exchange(_1, _4, core::sync::atomic::Ordering::AcqRel, core::sync::atomic::Ordering::Acquire));
    _7 = _2;
    _6 = _7.addr();
    _9 = _1;
    _8 = _9.addr();
    _5 = _6 == _8;
    if _5 {
        return ();
    }
    _10 = _1;
    _13 = _1;
    _12 = _13.addr();
    _11 = rt::Int::add(_12, 4usize);
    _3 = _10.with_addr(_11);
    _3.cast::<u32>().write(0u32);
    _14 = ();
    _15 = f302_signal(_1);
    _16 = f301_wait_for(_3);
    return ();
}

/// `os::semaphore::count::demand`
pub unsafe fn f255_demand(mut _0: *mut u8, mut _1: u32, mut _2: u32, mut _3: u32) -> () {
    let mut _4: bool;
    let mut _5: u32;
    let mut _6: u32;
    let mut _7: ();
    let mut _8: u32;
    let mut _9: u32;
    _5 = core::sync::atomic::AtomicU32::from_ptr(_0.cast()).fetch_add(2147483648u32, core::sync::atomic::Ordering::AcqRel);
    _4 = _5 > _2;
    if _4 {
        _6 = rt::Int::add(2147483648u32, _3);
        _7 = f304_drain(_0, _6);
    }
    _9 = rt::Int::add(2147483648u32, _1);
    _8 = core::sync::atomic::AtomicU32::from_ptr(_0.cast()).fetch_add(_9, core::sync::atomic::Ordering::AcqRel);
    return ();
}

/// `os::semaphore::count::leave`
pub unsafe fn f256_leave(mut _0: *mut u8, mut _1: u32) -> () {
    let mut _2: bool;
    let mut _3: u32;
    let mut _4: *mut u8;
    let mut _5: ();
    _3 = core::sync::atomic::AtomicU32::from_ptr(_0.cast()).fetch_add(_1, core::sync::atomic::Ordering::AcqRel);
    _2 = _3 >= 2147483648u32;
    if _2 {
        _4 = _0;
        _5 = rt::wake(_4);
    }
    return ();
}

/// `alloc::vec::impl-Vec-T-A-2::truncate<hls::fanout::Row, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<hls::fanout::Row>>`
pub unsafe fn f257_truncate(mut _0: *mut u8, mut _1: usize) -> () {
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
    _3 = f305_drops_nothing();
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
                _12 = f263_slot(_5, _6);
                _14 = _12;
                _13 = f306_drop(_14);
                _6 = rt::Int::add(_6, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `core::ops::Drop::drops_nothing<std::sync::arc::Arc<hls::fanout::Live>, impl std::sync::arc::impl-Drop-for-Arc-T<hls::fanout::Live, impl hls::fanout::Live::impl-Drop>>`
#[inline]
pub unsafe fn f258_drops_nothing() -> bool {
    let mut _0: bool;
    _0 = false;
    return _0;
}

/// `alloc::vec::slot<std::sync::arc::Arc<hls::fanout::Live>>`
#[inline]
pub unsafe fn f259_slot(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T64_Arc>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _2 = _3.with_addr(_4);
    return _2;
}

/// `std::sync::arc::impl-Drop-for-Arc-T::drop<hls::fanout::Live, impl hls::fanout::Live::impl-Drop>`
pub unsafe fn f260_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: *mut u8;
    let mut _7: usize;
    let mut _8: *mut u8;
    let mut _9: ();
    let mut _10: T95_Observer;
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
        _9 = f307_drop(_12);
        _10 = T95_Observer { f0: _2 };
        _11 = f308_release(_10);
    }
    return ();
}

/// `alloc::vec::impl-Vec-T-A::push<hls::fanout::Count, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f261_push(mut _0: *mut u8, mut _1: T85_Count) -> () {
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
        _8 = size_of::<T85_Count>();
        _7 = f120_doubled(_4, _8);
        _10 = _0.wrapping_add(rt::pick(12, 24));
        _11 = rt::non_null(_2.cast::<*mut u8>().read());
        _9 = f309_grow_to(_10, _11, _4, _7);
        _2.cast::<*mut u8>().write(_9);
        _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().write(_7);
    }
    _13 = rt::non_null(_2.cast::<*mut u8>().read());
    _12 = f310_slot(_13, _4);
    _12.cast::<T85_Count>().write(_1);
    _14 = ();
    _15 = rt::Int::add(_4, 1usize);
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_15);
    return ();
}

/// `alloc::vec::buffer::grow_to<hls::fanout::Row, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f262_grow_to(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> *mut u8 {
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: T3_Global;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _14: T3_Global;
    _5 = size_of::<T42_Row>();
    _6 = align_of::<T42_Row>();
    {
        let mut storage = core::mem::MaybeUninit::<T3_Global>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        _9 = _0;
        _10 = _9.cast::<T3_Global>().read();
        _7.cast::<T3_Global>().write(_10);
        _11 = _7;
        _12 = _1;
        _8 = f223_resize_or_abort(_11, _12, _2, _3, _5, _6);
        _14 = _7.cast::<T3_Global>().read();
        _0.cast::<T3_Global>().write(_14);
        _13 = ();
        _4 = _8;
    }
    return _4;
}

/// `alloc::vec::slot<hls::fanout::Row>`
#[inline]
pub unsafe fn f263_slot(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T42_Row>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _2 = _3.with_addr(_4);
    return _2;
}

/// `alloc::vec::editing::impl-Vec-T-A::remove::string-0`
pub static S1_string_0: rt::Static<[u8; 19]> = rt::Static::new(unsafe { *b"index out of bounds" });

/// `alloc::vec::shifting::impl-Vec-T-A::remove_at<hls::fanout::Row, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f264_remove_at(mut _0: *mut u8, mut _1: usize) -> T42_Row {
    let mut _2: T42_Row;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: *mut u8;
    let mut _7: T42_Row;
    let mut _8: usize;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: *mut u8;
    let mut _14: usize;
    let mut _15: usize;
    let mut _16: ();
    _4 = _0;
    _3 = _4;
    _8 = _3.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _5 = rt::Int::sub(_8, 1usize);
    _9 = rt::non_null(_3.cast::<*mut u8>().read());
    _6 = f263_slot(_9, _1);
    _10 = _6;
    _7 = _10.cast::<T42_Row>().read();
    _13 = rt::non_null(_3.cast::<*mut u8>().read());
    _14 = rt::Int::add(_1, 1usize);
    _12 = f263_slot(_13, _14);
    _11 = _12;
    _15 = rt::Int::sub(_5, _1);
    _16 = f311_copy(_11, _6, _15);
    _3.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_5);
    _2 = _7;
    return _2;
}

/// `core::slice::from_raw_parts<hls::fanout::Row>`
#[inline]
pub unsafe fn f265_from_raw_parts(mut _0: *mut u8, mut _1: usize) -> T76_RefSlice {
    let mut _2: T76_RefSlice;
    let mut _3: T76_RefSlice;
    let mut _4: T76_RefSlice;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _8: usize;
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

/// `os::lock::word::barge`
pub unsafe fn f266_barge(mut _0: *mut u8, mut _1: usize) -> bool {
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: usize;
    let mut _5: bool;
    let mut _6: ();
    let mut _7: bool;
    let mut _8: bool;
    let mut _9: bool;
    let mut _10: u32;
    let mut _11: *mut u8;
    'b0: {
        'l1: loop {
            _3 = _1 != 0usize;
            if _3 {
                _1 = rt::Int::sub(_1, 1usize);
                _4 = 128usize;
                'b2: {
                    'l3: loop {
                        _5 = _4 != 0usize;
                        if _5 {
                            _4 = rt::Int::sub(_4, 1usize);
                            _6 = core::hint::spin_loop();
                        } else {
                            break 'b2;
                        }
                    }
                }
                'b4: {
                    'b5: {
                        _11 = _0;
                        _10 = core::sync::atomic::AtomicU32::from_ptr(_11.cast()).load(core::sync::atomic::Ordering::Acquire);
                        _8 = _10 == 0u32;
                        if _8 {
                        } else {
                            break 'b5;
                        }
                        _9 = f198_try_lock(_0);
                        if _9 {
                        } else {
                            break 'b5;
                        }
                        _7 = true;
                        break 'b4;
                    }
                    _7 = false;
                }
                if _7 {
                    return true;
                }
            } else {
                break 'b0;
            }
        }
    }
    _2 = false;
    return _2;
}

/// `os::lock::word::stand_by`
pub unsafe fn f267_stand_by(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> bool {
    let mut _3: bool;
    let mut _4: bool;
    let mut _5: bool;
    let mut _6: bool;
    let mut _7: u32;
    let mut _8: *mut u8;
    let mut _9: bool;
    let mut _10: u32;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _14: bool;
    let mut _15: bool;
    let mut _16: bool;
    let mut _17: u32;
    let mut _18: *mut u8;
    'b0: {
        'l1: loop {
            _4 = _2 != 0usize;
            if _4 {
                _2 = rt::Int::sub(_2, 1usize);
                _8 = _1;
                _7 = core::sync::atomic::AtomicU32::from_ptr(_8.cast()).load(core::sync::atomic::Ordering::Acquire);
                _6 = _7 == 0u32;
                _11 = _0;
                _10 = core::sync::atomic::AtomicU32::from_ptr(_11.cast()).load(core::sync::atomic::Ordering::Acquire);
                _9 = _10 > 1u32;
                _5 = _6 | _9;
                if _5 {
                    return false;
                }
                _12 = _0;
                _13 = rt::wait(_12, 1u32, Some(core::time::Duration::from_nanos(0u64)));
                'b2: {
                    'b3: {
                        _18 = _0;
                        _17 = core::sync::atomic::AtomicU32::from_ptr(_18.cast()).load(core::sync::atomic::Ordering::Acquire);
                        _15 = _17 == 0u32;
                        if _15 {
                        } else {
                            break 'b3;
                        }
                        _16 = f198_try_lock(_0);
                        if _16 {
                        } else {
                            break 'b3;
                        }
                        _14 = true;
                        break 'b2;
                    }
                    _14 = false;
                }
                if _14 {
                    return true;
                }
            } else {
                break 'b0;
            }
        }
    }
    _3 = false;
    return _3;
}

/// `os::lock::word::claim`
pub unsafe fn f268_claim(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: ();
    'b0: {
        'l1: loop {
            _2 = _1 != 0usize;
            if _2 {
                _1 = rt::Int::sub(_1, 1usize);
                _3 = f303_attempt(_0, 2u32);
                if _3 {
                    return ();
                }
            } else {
                break 'b0;
            }
        }
    }
    _4 = f253_demand(_0);
    return ();
}

/// `core::panicking::bytes_of`
pub unsafe fn f269_bytes_of(mut _0: *mut u8) -> [u8; 256] {
    let mut _1: [u8; 256];
    let mut _2: *mut u8;
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: T96_generated_2ddfb47c19085556;
    let mut _6: [u8; 256];
    let mut _7: [u8; 256];
    let mut _8: bool;
    let mut _9: usize;
    let mut _10: T88_MutSlice;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: usize;
    let mut _14: T17_RefSlice;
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
        _5 = T96_generated_2ddfb47c19085556 { f0: _6, f1: 0usize, f2: 0usize };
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
                        _10 = T88_MutSlice { f0: _11, f1: _23 };
                        _13 = _3;
                        _18 = _4;
                        _27 = _0.cast::<u64>().wrapping_add(_18).cast::<u8>();
                        _19 = _27.cast::<u64>().read();
                        _20 = f312_to_le_bytes(_19);
                        _17.cast::<[u8; 8]>().write(_20);
                        _16 = _17;
                        _15 = _16;
                        _23 = 8usize;
                        _14 = T17_RefSlice { f0: _15, f1: _23 };
                        _9 = f271_append(_10, _13, _14);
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
pub unsafe fn f270_split_at(mut _0: T17_RefSlice, mut _1: usize) -> T89_generated_5515cc7a453fbe40 {
    let mut _2: T89_generated_5515cc7a453fbe40;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: T17_RefSlice;
    let mut _7: T17_RefSlice;
    let mut _8: T17_RefSlice;
    let mut _9: T17_RefSlice;
    let mut _10: *mut u8;
    let mut _11: usize;
    let mut _12: *mut u8;
    let mut _14: usize;
    _3 = _0.f0;
    _4 = _0.f1;
    _5 = f313_element(_3, _1);
    _7 = T17_RefSlice { f0: _3, f1: _1 };
    _14 = _7.f1;
    _12 = _7.f0;
    _6 = T17_RefSlice { f0: _12, f1: _14 };
    _10 = _5;
    _11 = rt::Int::sub(_4, _1);
    _9 = T17_RefSlice { f0: _10, f1: _11 };
    _14 = _9.f1;
    _12 = _9.f0;
    _8 = T17_RefSlice { f0: _12, f1: _14 };
    _2 = T89_generated_5515cc7a453fbe40 { f0: _6, f1: _8 };
    return _2;
}

/// `core::panicking::append`
pub unsafe fn f271_append(mut _0: T88_MutSlice, mut _1: usize, mut _2: T17_RefSlice) -> usize {
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: bool;
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: usize;
    let mut _11: T17_RefSlice;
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
                    _8 = f55_len(_2);
                    _5 = _7 < _8;
                    if _5 {
                    } else {
                        break 'b3;
                    }
                    _9 = _1;
                    _17 = _0.f1;
                    _15 = _0.f0;
                    _11 = T17_RefSlice { f0: _15, f1: _17 };
                    _10 = f55_len(_11);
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
pub unsafe fn f272_append_number(mut _0: T88_MutSlice, mut _1: usize, mut _2: u64) -> usize {
    let mut _3: usize;
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: T17_RefSlice;
    let mut _7: T97_generated_5515cc7a453fbe40;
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
    let mut _20: T88_MutSlice;
    let mut _21: T17_RefSlice;
    let mut _22: *mut u8;
    let mut _23: T17_RefSlice;
    let mut _24: usize;
    let mut _25: T89_generated_5515cc7a453fbe40;
    let mut _26: *mut u8;
    let mut _28: usize;
    let mut _32: *mut u8;
    {
        let mut storage = core::mem::MaybeUninit::<[u8; 11]>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _8 = [58u8; 11];
        _7 = T97_generated_5515cc7a453fbe40 { f0: _8, f1: 11usize };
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
        _6 = T17_RefSlice { f0: _17, f1: _28 };
        {
            let mut storage = core::mem::MaybeUninit::<T89_generated_5515cc7a453fbe40>::uninit();
            _22 = (&raw mut storage).cast::<u8>();
            _23 = _6;
            _24 = rt::Int::sub(_5, 1usize);
            _25 = f270_split_at(_23, _24);
            _22.cast::<T89_generated_5515cc7a453fbe40>().write(_25);
            _28 = _22.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
            _26 = rt::non_null(_22.wrapping_add(rt::pick(8, 16)).cast::<*mut u8>().read());
            _21 = T17_RefSlice { f0: _26, f1: _28 };
            _28 = _0.f1;
            _26 = _0.f0;
            _20 = T88_MutSlice { f0: _26, f1: _28 };
            _3 = f271_append(_20, _1, _21);
        }
    }
    return _3;
}

/// `core::panicking::abort_at::string-0`
pub static S2_string_0: rt::Static<[u8; 8]> = rt::Static::new(unsafe { *b"panicked" });

/// `core::str::impl-RefStr-a::as_bytes`
#[inline]
pub unsafe fn f273_as_bytes(mut _0: T45_RefStr) -> T17_RefSlice {
    let mut _1: *mut u8;
    let mut _2: T17_RefSlice;
    let mut _3: T17_RefSlice;
    let mut _4: *mut u8;
    let mut _6: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T45_RefStr>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<T45_RefStr>().write(_0);
        _6 = _1.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
        _4 = rt::non_null(_1.cast::<*mut u8>().read());
        _3 = T17_RefSlice { f0: _4, f1: _6 };
        _6 = _3.f1;
        _4 = _3.f0;
        _2 = T17_RefSlice { f0: _4, f1: _6 };
        return _2;
    }
    rt::unreachable()
}

/// `core::panicking::abort_at::string-1`
pub static S3_string_1: rt::Static<[u8; 2]> = rt::Static::new(unsafe { *b": " });

/// `core::panicking::abort_at::string-2`
pub static S4_string_2: rt::Static<[u8; 4]> = rt::Static::new(unsafe { *b" at " });

/// `core::panicking::abort_at::string-3`
pub static S5_string_3: rt::Static<[u8; 2]> = rt::Static::new(unsafe { *b":\n" });

/// `core::panicking::abort_at::string-4`
pub static S6_string_4: rt::Static<[u8; 1]> = rt::Static::new(unsafe { *b"\n" });

/// `core::panicking::report`
pub unsafe fn f274_report(mut _0: T17_RefSlice) -> T46_generated_7f443bcd057b90f4 {
    let mut _1: T46_generated_7f443bcd057b90f4;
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
pub unsafe fn f275_abort() -> T46_generated_7f443bcd057b90f4 {
    let mut _0: T46_generated_7f443bcd057b90f4;
    rt::abort();
    return _0;
}

/// `alloc::vec::buffer::grow_to<std::sync::arc::Arc<hls::fanout::Live>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f276_grow_to(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> *mut u8 {
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: T3_Global;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _14: T3_Global;
    _5 = size_of::<T64_Arc>();
    _6 = align_of::<T64_Arc>();
    {
        let mut storage = core::mem::MaybeUninit::<T3_Global>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        _9 = _0;
        _10 = _9.cast::<T3_Global>().read();
        _7.cast::<T3_Global>().write(_10);
        _11 = _7;
        _12 = _1;
        _8 = f223_resize_or_abort(_11, _12, _2, _3, _5, _6);
        _14 = _7.cast::<T3_Global>().read();
        _0.cast::<T3_Global>().write(_14);
        _13 = ();
        _4 = _8;
    }
    return _4;
}

/// `core::cell::impl-UnsafeCell-T::new<hls::fanout::Watcher>`
#[inline]
pub unsafe fn f277_new(mut _0: T61_Watcher) -> T60_UnsafeCell {
    let mut _1: T60_UnsafeCell;
    _1 = T60_UnsafeCell { f0: _0 };
    return _1;
}

/// `core::cell::impl-UnsafeCell-T::new<alloc::vec::Vec<std::sync::arc::Arc<hls::fanout::Live>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>>`
#[inline]
pub unsafe fn f278_new(mut _0: T49_Vec) -> T63_UnsafeCell {
    let mut _1: T63_UnsafeCell;
    _1 = T63_UnsafeCell { f0: _0 };
    return _1;
}

/// `alloc::vec::impl-Vec-T::new<hls::fanout::Row>`
#[inline]
pub unsafe fn f279_new() -> T82_Vec {
    let mut _0: T82_Vec;
    let mut _1: usize;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T83_Header;
    let mut _6: T3_Global;
    _1 = f314_dangling_address();
    _4 = core::ptr::without_provenance_mut::<u8>(0usize);
    _3 = _4.with_addr(_1);
    _2 = _3;
    _5 = T83_Header { f0: _2, f1: 0usize, f2: 0usize };
    _6 = T3_Global {  };
    _0 = T82_Vec { f0: _5, f1: _6 };
    return _0;
}

/// `std::sync::mutex::impl-Mutex-T-Leveled::with_level<hls::fanout::Window>`
pub unsafe fn f280_with_level(mut _0: T81_Window) -> T79_Mutex {
    let mut _1: T79_Mutex;
    let mut _2: T9_UnsafeCell;
    let mut _3: T10_RawLock;
    let mut _4: T80_UnsafeCell;
    let mut _5: T14_PhantomData;
    _3 = f136_unlocked();
    _2 = f137_new(_3);
    _4 = f315_new(_0);
    _5 = T14_PhantomData {  };
    _1 = T79_Mutex { f0: _2, f1: _4, f2: _5 };
    return _1;
}

/// `std::sync::arc::with_one_owner<hls::fanout::Live>`
pub unsafe fn f281_with_one_owner(mut _0: T78_Live) -> *mut u8 {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: T98_ArcInner;
    let mut _5: ();
    _2 = f316_allocate_one();
    _3 = _2;
    _4 = T98_ArcInner { f0: 1usize, f1: 1usize, f2: _0 };
    _3.cast::<T98_ArcInner>().write(_4);
    _5 = ();
    _1 = _2;
    return _1;
}

/// `alloc::alloc::allocate_one<std::sync::arc::ArcInner<hls::fanout::Target>>`
pub unsafe fn f282_allocate_one() -> *mut u8 {
    let mut _0: *mut u8;
    let mut _1: *mut u8;
    let mut _2: usize;
    let mut _3: usize;
    _2 = size_of::<T90_ArcInner>();
    _3 = align_of::<T90_ArcInner>();
    _1 = f290_allocate_bytes(_2, _3);
    _0 = _1;
    return _0;
}

/// `std::sync::arc::weak::impl-Arc-T::strong_count<hls::fanout::Target>`
pub unsafe fn f283_strong_count(mut _0: *mut u8) -> usize {
    let mut _1: usize;
    let mut _2: T99_Counts;
    _2 = f317_of_owner(_0);
    _1 = f318_owners(_2);
    return _1;
}

/// `alloc::vec::editing::impl-Vec-T-A::swap_remove<std::sync::arc::Arc<hls::fanout::Target>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f284_swap_remove(mut _0: *mut u8, mut _1: usize, mut _2: T20_Location) -> T47_Arc {
    let mut _3: T47_Arc;
    let mut _4: usize;
    let mut _5: T47_Arc;
    let mut _6: *mut u8;
    let mut _7: bool;
    let mut _8: T45_RefStr;
    let mut _9: *mut u8;
    let mut _10: T17_RefSlice;
    let mut _11: T46_generated_7f443bcd057b90f4;
    let mut _12: *mut u8;
    let mut _13: bool;
    let mut _14: usize;
    let mut _15: T47_Arc;
    let mut _16: *mut u8;
    let mut _19: usize;
    _6 = _0;
    _4 = f152_len(_6);
    _7 = _4 <= _1;
    if _7 {
        _9 = S0_string_0.get();
        _19 = 19usize;
        _10 = T17_RefSlice { f0: _9, f1: _19 };
        _8 = T45_RefStr { f0: _10 };
        _11 = f108_abort(_8, _2);
        rt::unreachable();
    }
    _12 = _0;
    _5 = f319_remove_last(_12);
    _14 = rt::Int::sub(_4, 1usize);
    _13 = _1 == _14;
    if _13 {
        _15 = _5;
        return _15;
    }
    _16 = _0;
    _3 = f320_replace(_16, _1, _5);
    return _3;
}

/// `alloc::vec::buffer::grow_to<std::sync::arc::Arc<hls::fanout::Target>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f285_grow_to(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> *mut u8 {
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: T3_Global;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _14: T3_Global;
    _5 = size_of::<T47_Arc>();
    _6 = align_of::<T47_Arc>();
    {
        let mut storage = core::mem::MaybeUninit::<T3_Global>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        _9 = _0;
        _10 = _9.cast::<T3_Global>().read();
        _7.cast::<T3_Global>().write(_10);
        _11 = _7;
        _12 = _1;
        _8 = f223_resize_or_abort(_11, _12, _2, _3, _5, _6);
        _14 = _7.cast::<T3_Global>().read();
        _0.cast::<T3_Global>().write(_14);
        _13 = ();
        _4 = _8;
    }
    return _4;
}

/// `alloc::vec::slot<std::sync::arc::Arc<hls::fanout::Target>>`
#[inline]
pub unsafe fn f286_slot(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T47_Arc>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _2 = _3.with_addr(_4);
    return _2;
}

/// `core::option::Option::impl-Drop::drop<std::sync::arc::Arc<hls::rendition::Rendition>, impl std::sync::arc::impl-Drop-for-Arc-T<hls::rendition::Rendition, impl hls::rendition::impl-Drop-for-Rendition>>`
#[inline]
pub unsafe fn f287_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _4: u32;
    let mut _5: ();
    _4 = <T21_Option as rt::Enum>::variant(_0, true);
    match _4 as u32 {
        0 => {
            return ();
        }
        1 => {
            _1 = _0;
            _5 = f48_drop(_1);
            return ();
        }
        _ => {
            rt::unreachable();
        }
    }
    rt::unreachable()
}

/// `alloc::alloc::allocate_one<std::sync::arc::ArcInner<hls::rendition::Rendition>>`
pub unsafe fn f288_allocate_one() -> *mut u8 {
    let mut _0: *mut u8;
    let mut _1: *mut u8;
    let mut _2: usize;
    let mut _3: usize;
    _2 = size_of::<T91_ArcInner>();
    _3 = align_of::<T91_ArcInner>();
    _1 = f290_allocate_bytes(_2, _3);
    _0 = _1;
    return _0;
}

/// `alloc::vec::buffer::resize<alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline(never)]
pub unsafe fn f289_resize(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize, mut _4: usize, mut _5: usize) -> T92_Result {
    let mut _6: T92_Result;
    let mut _7: bool;
    let mut _8: bool;
    let mut _9: bool;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: bool;
    let mut _13: T92_Result;
    let mut _14: T93_AllocError;
    let mut _15: bool;
    let mut _16: bool;
    let mut _17: usize;
    let mut _18: T92_Result;
    let mut _19: T93_AllocError;
    let mut _20: bool;
    let mut _21: T92_Result;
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
            _14 = T93_AllocError {  };
            _13 = T92_Result::v1(_14);
            return _13;
        }
        _15 = _4 != 0usize;
        if _15 {
            _17 = rt::Int::div(_10, _4);
            _16 = _3 > _17;
            if _16 {
                _19 = T93_AllocError {  };
                _18 = T92_Result::v1(_19);
                return _18;
            }
        }
    }
    _20 = _2 == 0usize;
    if _20 {
        _22 = rt::Int::mul(_3, _4);
        _21 = f321_allocate(_0, _22, _5);
        return _21;
    }
    _23 = rt::Int::mul(_2, _4);
    _24 = rt::Int::mul(_3, _4);
    _6 = f322_reallocate(_0, _1, _23, _24, _5);
    return _6;
}

/// `alloc::alloc::allocate_bytes`
#[inline]
pub unsafe fn f290_allocate_bytes(mut _0: usize, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T92_Result;
    let mut _6: *mut u8;
    let mut _7: T46_generated_7f443bcd057b90f4;
    let mut _11: u32;
    _4 = S7_LEDGER.get();
    _3 = _4;
    _5 = f323_take(_0, _1);
    _11 = rt::Enum::variant_of(&_5);
    match _11 as u32 {
        0 => {
            _6 = rt::field::<_, *mut u8>(&_5, 0, rt::pick(4, 8));
            _2 = _6;
        }
        1 => {
            _7 = f204_out_of_memory();
            rt::unreachable();
        }
        _ => {
            rt::unreachable();
        }
    }
    return _2;
}

/// `hls::fanout::Target::impl-Drop::drop`
#[inline]
pub unsafe fn f291_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0.wrapping_add(8);
    _5 = f324_drop(_1);
    _1 = _0.wrapping_add(56);
    _5 = f325_drop(_1);
    _1 = _0.wrapping_add(rt::pick(80, 96));
    _5 = f260_drop(_1);
    return ();
}

/// `std::sync::arc::counts::impl-Observer-T::release<hls::fanout::Target>`
#[inline(never)]
pub unsafe fn f292_release(mut _0: T94_Observer) -> () {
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
        _7 = f326_deallocate_one(_1);
        return ();
    }
    _10 = _2.wrapping_add(rt::pick(4, 8));
    _11 = !0usize;
    _9 = core::sync::atomic::AtomicUsize::from_ptr(_10.cast()).fetch_add(_11, core::sync::atomic::Ordering::SeqCst);
    _8 = _9 == 1usize;
    if _8 {
        _12 = f326_deallocate_one(_1);
    }
    return ();
}

/// `core::cell::UnsafeCell::impl-Drop::drop<hls::rendition::Claim, impl hls::rendition::Claim::impl-Drop>`
#[inline]
pub unsafe fn f293_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f327_drop(_1);
    return ();
}

/// `core::cell::UnsafeCell::impl-Drop::drop<hls::rendition::Metadata, impl core::ops::impl-Drop-for-T<hls::rendition::Metadata>>`
#[inline]
pub unsafe fn f294_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f328_drop(_1);
    return ();
}

/// `alloc::alloc::deallocate_bytes`
#[inline]
pub unsafe fn f295_deallocate_bytes(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> () {
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: ();
    _4 = S7_LEDGER.get();
    _3 = _4;
    _5 = f297_give_back(_0, _1, _2);
    return ();
}

/// `core::slice::from_raw_parts_mut<hls::fanout::Count>`
#[inline]
pub unsafe fn f296_from_raw_parts_mut(mut _0: *mut u8, mut _1: usize) -> T86_MutSlice {
    let mut _2: T86_MutSlice;
    let mut _3: T86_MutSlice;
    let mut _4: usize;
    let mut _5: T86_MutSlice;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _9: usize;
    _4 = size_of::<[T85_Count; 0]>();
    _6 = _0;
    _5 = T86_MutSlice { f0: _6, f1: _1 };
    _9 = _5.f1;
    _7 = _5.f0;
    _3 = T86_MutSlice { f0: _7, f1: _9 };
    _9 = _3.f1;
    _7 = _3.f0;
    _2 = T86_MutSlice { f0: _7, f1: _9 };
    return _2;
}

/// `alloc::alloc::LEDGER`
pub static S7_LEDGER: rt::Static<T101_Ledger> = rt::Static::new(unsafe { T101_Ledger { f0: 0u8 } });

/// `alloc::alloc::give_back`
#[inline]
pub unsafe fn f297_give_back(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> () {
    let mut _3: bool;
    let mut _4: ();
    _3 = _1 == 0usize;
    if _3 {
        return ();
    }
    _4 = f329_extern_deallocate(_0, _1, _2);
    return ();
}

/// `alloc::vec::impl-Vec-T-A-2::truncate<std::sync::arc::Arc<hls::rendition::Rendition>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl std::sync::arc::impl-Drop-for-Arc-T<hls::rendition::Rendition, impl hls::rendition::impl-Drop-for-Rendition>>`
pub unsafe fn f298_truncate(mut _0: *mut u8, mut _1: usize) -> () {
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
    _3 = f330_drops_nothing();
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
                _12 = f122_slot(_5, _6);
                _14 = _12;
                _13 = f48_drop(_14);
                _6 = rt::Int::add(_6, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `alloc::vec::buffer::deallocate_in<std::sync::arc::Arc<hls::rendition::Rendition>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f299_deallocate_in(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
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
    _5 = size_of::<T6_Arc>();
    _3 = rt::Int::mul(_2, _5);
    _6 = _1;
    _7 = align_of::<T6_Arc>();
    _8 = f243_deallocate(_0, _6, _3, _7);
    return ();
}

/// `core::cell::UnsafeCell::impl-Drop::drop<hls::fanout::Feed, impl hls::fanout::Feed::impl-Drop>`
#[inline]
pub unsafe fn f300_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f331_drop(_1);
    return ();
}

/// `os::lock::queue::wait_for`
pub unsafe fn f301_wait_for(mut _0: *mut u8) -> () {
    let mut _1: bool;
    let mut _2: u32;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: ();
    'b0: {
        'l1: loop {
            _3 = _0;
            _2 = core::sync::atomic::AtomicU32::from_ptr(_3.cast()).load(core::sync::atomic::Ordering::Acquire);
            _1 = _2 == 0u32;
            if _1 {
                _4 = _0;
                _5 = rt::wait(_4, 0u32, None);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `os::lock::queue::signal`
pub unsafe fn f302_signal(mut _0: *mut u8) -> () {
    let mut _1: ();
    let mut _2: *mut u8;
    let mut _3: ();
    _1 = core::sync::atomic::AtomicU32::from_ptr(_0.cast()).store(1u32, core::sync::atomic::Ordering::Release);
    _2 = _0;
    _3 = rt::wake(_2);
    return ();
}

/// `os::lock::word::attempt`
pub unsafe fn f303_attempt(mut _0: *mut u8, mut _1: u32) -> bool {
    let mut _2: bool;
    let mut _3: u32;
    let mut _4: bool;
    let mut _5: bool;
    let mut _6: bool;
    let mut _7: u32;
    let mut _8: *mut u8;
    let mut _9: ();
    _3 = core::sync::atomic::AtomicU32::from_ptr(_0.cast()).swap(_1, core::sync::atomic::Ordering::AcqRel);
    _5 = _3 == 0u32;
    _6 = _3 == 3u32;
    _4 = _5 | _6;
    if _4 {
        _7 = core::sync::atomic::AtomicU32::from_ptr(_0.cast()).swap(1u32, core::sync::atomic::Ordering::AcqRel);
    } else {
        _8 = _0;
        _9 = rt::wait(_8, _1, None);
    }
    _2 = _4;
    return _2;
}

/// `os::semaphore::count::drain`
pub unsafe fn f304_drain(mut _0: *mut u8, mut _1: u32) -> () {
    let mut _2: u32;
    let mut _3: bool;
    let mut _4: *mut u8;
    let mut _5: ();
    'b0: {
        'l1: loop {
            _2 = core::sync::atomic::AtomicU32::from_ptr(_0.cast()).fetch_add(0u32, core::sync::atomic::Ordering::AcqRel);
            _3 = _2 <= _1;
            if _3 {
                return ();
            }
            _4 = _0;
            _5 = rt::wait(_4, _2, None);
        }
    }
    rt::unreachable()
}

/// `core::ops::impl-Drop-for-T::drops_nothing<hls::fanout::Row>`
#[inline]
pub unsafe fn f305_drops_nothing() -> bool {
    let mut _0: bool;
    _0 = true;
    return _0;
}

/// `core::ops::impl-Drop-for-T::drop<hls::fanout::Row>`
#[inline]
pub unsafe fn f306_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `hls::fanout::Live::impl-Drop::drop`
#[inline]
pub unsafe fn f307_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f332_drop(_1);
    return ();
}

/// `std::sync::arc::counts::impl-Observer-T::release<hls::fanout::Live>`
#[inline(never)]
pub unsafe fn f308_release(mut _0: T95_Observer) -> () {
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
        _7 = f333_deallocate_one(_1);
        return ();
    }
    _10 = _2.wrapping_add(rt::pick(4, 8));
    _11 = !0usize;
    _9 = core::sync::atomic::AtomicUsize::from_ptr(_10.cast()).fetch_add(_11, core::sync::atomic::Ordering::SeqCst);
    _8 = _9 == 1usize;
    if _8 {
        _12 = f333_deallocate_one(_1);
    }
    return ();
}

/// `alloc::vec::buffer::grow_to<hls::fanout::Count, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f309_grow_to(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> *mut u8 {
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: T3_Global;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _14: T3_Global;
    _5 = size_of::<T85_Count>();
    _6 = align_of::<T85_Count>();
    {
        let mut storage = core::mem::MaybeUninit::<T3_Global>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        _9 = _0;
        _10 = _9.cast::<T3_Global>().read();
        _7.cast::<T3_Global>().write(_10);
        _11 = _7;
        _12 = _1;
        _8 = f223_resize_or_abort(_11, _12, _2, _3, _5, _6);
        _14 = _7.cast::<T3_Global>().read();
        _0.cast::<T3_Global>().write(_14);
        _13 = ();
        _4 = _8;
    }
    return _4;
}

/// `alloc::vec::slot<hls::fanout::Count>`
#[inline]
pub unsafe fn f310_slot(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T85_Count>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _2 = _3.with_addr(_4);
    return _2;
}

/// `core::ptr::copy<hls::fanout::Row>`
pub unsafe fn f311_copy(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: ();
    _4 = size_of::<T42_Row>();
    _3 = rt::Int::mul(_2, _4);
    _5 = core::ptr::copy::<u8>(_0, _1, _3);
    return ();
}

/// `core::num::bits::impl-u64-3::to_le_bytes`
#[inline]
pub unsafe fn f312_to_le_bytes(mut _0: u64) -> [u8; 8] {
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
        _5 = f334_store_u64(_6, _0);
        _4 = _5 == 1u16;
        if _4 {
            _1 = _2.cast::<[u8; 8]>().read();
        } else {
            _1 = f335_scatter(_0);
        }
    }
    return _1;
}

/// `core::slice::element<u8>`
#[inline]
pub unsafe fn f313_element(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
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

/// `alloc::vec::buffer::dangling_address<hls::fanout::Row>`
#[inline]
pub unsafe fn f314_dangling_address() -> usize {
    let mut _0: usize;
    let mut _1: usize;
    let mut _2: bool;
    _1 = align_of::<T42_Row>();
    _2 = _1 < 16usize;
    if _2 {
        _0 = 16usize;
    } else {
        _0 = _1;
    }
    return _0;
}

/// `core::cell::impl-UnsafeCell-T::new<hls::fanout::Window>`
#[inline]
pub unsafe fn f315_new(mut _0: T81_Window) -> T80_UnsafeCell {
    let mut _1: T80_UnsafeCell;
    _1 = T80_UnsafeCell { f0: _0 };
    return _1;
}

/// `alloc::alloc::allocate_one<std::sync::arc::ArcInner<hls::fanout::Live>>`
pub unsafe fn f316_allocate_one() -> *mut u8 {
    let mut _0: *mut u8;
    let mut _1: *mut u8;
    let mut _2: usize;
    let mut _3: usize;
    _2 = size_of::<T98_ArcInner>();
    _3 = align_of::<T98_ArcInner>();
    _1 = f290_allocate_bytes(_2, _3);
    _0 = _1;
    return _0;
}

/// `std::sync::arc::counts::impl-Counts-a-T::of_owner<hls::fanout::Target>`
pub unsafe fn f317_of_owner(mut _0: *mut u8) -> T99_Counts {
    let mut _1: T99_Counts;
    let mut _2: *mut u8;
    let mut _3: T100_PhantomData;
    _2 = rt::non_null(_0.cast::<*mut u8>().read());
    _3 = T100_PhantomData {  };
    _1 = T99_Counts { f0: _2, f1: _3 };
    return _1;
}

/// `std::sync::arc::counts::impl-Counts-a-T::owners<hls::fanout::Target>`
pub unsafe fn f318_owners(mut _0: T99_Counts) -> usize {
    let mut _1: usize;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: T99_Counts;
    let mut _5: *mut u8;
    _4 = _0;
    _2 = _4.f0;
    _3 = _2;
    _5 = _3;
    _1 = core::sync::atomic::AtomicUsize::from_ptr(_5.cast()).load(core::sync::atomic::Ordering::SeqCst);
    return _1;
}

/// `alloc::vec::impl-Vec-T-A::remove_last<std::sync::arc::Arc<hls::fanout::Target>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f319_remove_last(mut _0: *mut u8) -> T47_Arc {
    let mut _1: T47_Arc;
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
    _7 = f286_slot(_8, _9);
    _6 = _7;
    _1 = _6.cast::<T47_Arc>().read();
    return _1;
}

/// `alloc::vec::impl-Vec-T-A::replace<std::sync::arc::Arc<hls::fanout::Target>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f320_replace(mut _0: *mut u8, mut _1: usize, mut _2: T47_Arc) -> T47_Arc {
    let mut _3: T47_Arc;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: T47_Arc;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: ();
    _5 = _0;
    _4 = _5;
    _8 = rt::non_null(_4.cast::<*mut u8>().read());
    _6 = f286_slot(_8, _1);
    _9 = _6;
    _7 = _9.cast::<T47_Arc>().read();
    _6.cast::<T47_Arc>().write(_2);
    _10 = ();
    _3 = _7;
    return _3;
}

/// `alloc::alloc::impl-Allocator-for-Global::allocate`
#[inline]
pub unsafe fn f321_allocate(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> T92_Result {
    let mut _3: T92_Result;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    _5 = S7_LEDGER.get();
    _4 = _5;
    _3 = f323_take(_1, _2);
    return _3;
}

/// `alloc::alloc::impl-Allocator-for-Global::reallocate`
#[inline]
pub unsafe fn f322_reallocate(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize, mut _4: usize) -> T92_Result {
    let mut _5: T92_Result;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    _7 = S7_LEDGER.get();
    _6 = _7;
    _5 = f336_resize(_1, _2, _3, _4);
    return _5;
}

/// `alloc::alloc::take`
#[inline]
pub unsafe fn f323_take(mut _0: usize, mut _1: usize) -> T92_Result {
    let mut _2: T92_Result;
    let mut _3: bool;
    let mut _4: T92_Result;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    _3 = _0 == 0usize;
    if _3 {
        _6 = core::ptr::without_provenance_mut::<u8>(0usize);
        _5 = _6.with_addr(_1);
        _4 = T92_Result::v0(_5);
        return _4;
    }
    _2 = f337_extern_allocate(_0, _1);
    return _2;
}

/// `std::sync::mutex::impl-Drop-for-Mutex-T-L::drop<hls::fanout::Watcher, std::sync::mutex::Leveled, impl hls::fanout::Watcher::impl-Drop>`
pub unsafe fn f324_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f173_drop(_1);
    _1 = _0.wrapping_add(16);
    _5 = f338_drop(_1);
    return ();
}

/// `std::sync::mutex::impl-Drop-for-Mutex-T-L::drop<alloc::vec::Vec<std::sync::arc::Arc<hls::fanout::Live>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>, std::sync::mutex::Leveled, impl alloc::vec::impl-Drop-for-Vec-T-A<std::sync::arc::Arc<hls::fanout::Live>, alloc::alloc::Global, impl std::sync::arc::impl-Drop-for-Arc-T<hls::fanout::Live, impl hls::fanout::Live::impl-Drop>, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<alloc::alloc::Global>>>`
pub unsafe fn f325_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f173_drop(_1);
    _1 = _0.wrapping_add(rt::pick(12, 16));
    _5 = f339_drop(_1);
    return ();
}

/// `alloc::alloc::deallocate_one<std::sync::arc::ArcInner<hls::fanout::Target>>`
pub unsafe fn f326_deallocate_one(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: usize;
    let mut _3: usize;
    let mut _4: ();
    _1 = _0;
    _2 = size_of::<T90_ArcInner>();
    _3 = align_of::<T90_ArcInner>();
    _4 = f295_deallocate_bytes(_1, _2, _3);
    return ();
}

/// `hls::rendition::Claim::impl-Drop::drop`
#[inline]
pub unsafe fn f327_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `core::ops::impl-Drop-for-T::drop<hls::rendition::Metadata>`
#[inline]
pub unsafe fn f328_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `global::extern-deallocate`
#[inline(always)]
pub unsafe fn f329_extern_deallocate(a: *mut u8, b: usize, c: usize) {
    rt::deallocate(a, b, c)
}

/// `core::ops::Drop::drops_nothing<std::sync::arc::Arc<hls::rendition::Rendition>, impl std::sync::arc::impl-Drop-for-Arc-T<hls::rendition::Rendition, impl hls::rendition::impl-Drop-for-Rendition>>`
#[inline]
pub unsafe fn f330_drops_nothing() -> bool {
    let mut _0: bool;
    _0 = false;
    return _0;
}

/// `hls::fanout::Feed::impl-Drop::drop`
#[inline]
pub unsafe fn f331_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f340_drop(_1);
    _1 = _0.wrapping_add(rt::pick(12, 24));
    _5 = f341_drop(_1);
    return ();
}

/// `std::sync::mutex::impl-Drop-for-Mutex-T-L::drop<hls::fanout::Window, std::sync::mutex::Leveled, impl hls::fanout::Window::impl-Drop>`
pub unsafe fn f332_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f173_drop(_1);
    _1 = _0.wrapping_add(16);
    _5 = f342_drop(_1);
    return ();
}

/// `alloc::alloc::deallocate_one<std::sync::arc::ArcInner<hls::fanout::Live>>`
pub unsafe fn f333_deallocate_one(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: usize;
    let mut _3: usize;
    let mut _4: ();
    _1 = _0;
    _2 = size_of::<T98_ArcInner>();
    _3 = align_of::<T98_ArcInner>();
    _4 = f295_deallocate_bytes(_1, _2, _3);
    return ();
}

/// `core::slice::loading::store_u64`
#[inline(always)]
pub unsafe fn f334_store_u64(mut _0: *mut u8, mut _1: u64) -> u16 {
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
pub unsafe fn f335_scatter(mut _0: u64) -> [u8; 8] {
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
pub unsafe fn f336_resize(mut _0: *mut u8, mut _1: usize, mut _2: usize, mut _3: usize) -> T92_Result {
    let mut _4: T92_Result;
    let mut _5: bool;
    let mut _6: T92_Result;
    _5 = _1 == 0usize;
    if _5 {
        _6 = f323_take(_2, _3);
        return _6;
    }
    _4 = f343_extern_reallocate(_0, _1, _2, _3);
    return _4;
}

/// `global::extern-allocate`
#[inline(always)]
pub unsafe fn f337_extern_allocate(a: usize, b: usize, ) -> T92_Result {
    let block = rt::allocate(a, b, false);
    if block.is_null() { T92_Result::v1(rt::zeroed()) } else { T92_Result::v0(block) }
}

/// `core::cell::UnsafeCell::impl-Drop::drop<hls::fanout::Watcher, impl hls::fanout::Watcher::impl-Drop>`
#[inline]
pub unsafe fn f338_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f344_drop(_1);
    return ();
}

/// `core::cell::UnsafeCell::impl-Drop::drop<alloc::vec::Vec<std::sync::arc::Arc<hls::fanout::Live>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>, impl alloc::vec::impl-Drop-for-Vec-T-A<std::sync::arc::Arc<hls::fanout::Live>, alloc::alloc::Global, impl std::sync::arc::impl-Drop-for-Arc-T<hls::fanout::Live, impl hls::fanout::Live::impl-Drop>, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<alloc::alloc::Global>>>`
#[inline]
pub unsafe fn f339_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f345_drop(_1);
    return ();
}

/// `alloc::vec::impl-Drop-for-Vec-T-A::drop<std::sync::arc::Arc<hls::fanout::Target>, alloc::alloc::Global, impl std::sync::arc::impl-Drop-for-Arc-T<hls::fanout::Target, impl hls::fanout::Target::impl-Drop>, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<alloc::alloc::Global>>`
pub unsafe fn f340_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: T29_Header;
    let mut _3: *mut u8;
    let mut _4: ();
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: T3_Global;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: ();
    let mut _11: usize;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _14: T3_Global;
    let mut _15: *mut u8;
    let mut _19: ();
    _1 = _0;
    _3 = _1;
    _4 = f346_truncate(_3, 0usize);
    _2 = _1.cast::<T29_Header>().read();
    {
        let mut storage = core::mem::MaybeUninit::<T3_Global>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _6 = _1.wrapping_add(rt::pick(12, 24));
        _7 = _6.cast::<T3_Global>().read();
        _5.cast::<T3_Global>().write(_7);
        _8 = _5;
        _9 = _2.f0;
        _11 = _2.f1;
        _10 = f347_deallocate_in(_8, _9, _11);
        _12 = _1.wrapping_add(rt::pick(12, 24));
        _14 = _5.cast::<T3_Global>().read();
        _12.cast::<T3_Global>().write(_14);
        _13 = ();
    }
    _15 = _0.wrapping_add(rt::pick(12, 24));
    _19 = f170_drop(_15);
    return ();
}

/// `alloc::vec::impl-Drop-for-Vec-T-A::drop<hls::fanout::Count, alloc::alloc::Global, impl core::ops::impl-Drop-for-T<hls::fanout::Count>, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<alloc::alloc::Global>>`
pub unsafe fn f341_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: T31_Header;
    let mut _3: *mut u8;
    let mut _4: ();
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: T3_Global;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: ();
    let mut _11: usize;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _14: T3_Global;
    let mut _15: *mut u8;
    let mut _19: ();
    _1 = _0;
    _3 = _1;
    _4 = f348_truncate(_3, 0usize);
    _2 = _1.cast::<T31_Header>().read();
    {
        let mut storage = core::mem::MaybeUninit::<T3_Global>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _6 = _1.wrapping_add(rt::pick(12, 24));
        _7 = _6.cast::<T3_Global>().read();
        _5.cast::<T3_Global>().write(_7);
        _8 = _5;
        _9 = _2.f0;
        _11 = _2.f1;
        _10 = f349_deallocate_in(_8, _9, _11);
        _12 = _1.wrapping_add(rt::pick(12, 24));
        _14 = _5.cast::<T3_Global>().read();
        _12.cast::<T3_Global>().write(_14);
        _13 = ();
    }
    _15 = _0.wrapping_add(rt::pick(12, 24));
    _19 = f170_drop(_15);
    return ();
}

/// `core::cell::UnsafeCell::impl-Drop::drop<hls::fanout::Window, impl hls::fanout::Window::impl-Drop>`
#[inline]
pub unsafe fn f342_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f350_drop(_1);
    return ();
}

/// `global::extern-reallocate`
#[inline(always)]
pub unsafe fn f343_extern_reallocate(a: *mut u8, b: usize, c: usize, d: usize, ) -> T92_Result {
    let block = rt::reallocate(a, b, c, d);
    if block.is_null() { T92_Result::v1(rt::zeroed()) } else { T92_Result::v0(block) }
}

/// `hls::fanout::Watcher::impl-Drop::drop`
#[inline]
pub unsafe fn f344_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `alloc::vec::impl-Drop-for-Vec-T-A::drop<std::sync::arc::Arc<hls::fanout::Live>, alloc::alloc::Global, impl std::sync::arc::impl-Drop-for-Arc-T<hls::fanout::Live, impl hls::fanout::Live::impl-Drop>, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<alloc::alloc::Global>>`
pub unsafe fn f345_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: T50_Header;
    let mut _3: *mut u8;
    let mut _4: ();
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: T3_Global;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: ();
    let mut _11: usize;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _14: T3_Global;
    let mut _15: *mut u8;
    let mut _19: ();
    _1 = _0;
    _3 = _1;
    _4 = f183_truncate(_3, 0usize);
    _2 = _1.cast::<T50_Header>().read();
    {
        let mut storage = core::mem::MaybeUninit::<T3_Global>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _6 = _1.wrapping_add(rt::pick(12, 24));
        _7 = _6.cast::<T3_Global>().read();
        _5.cast::<T3_Global>().write(_7);
        _8 = _5;
        _9 = _2.f0;
        _11 = _2.f1;
        _10 = f351_deallocate_in(_8, _9, _11);
        _12 = _1.wrapping_add(rt::pick(12, 24));
        _14 = _5.cast::<T3_Global>().read();
        _12.cast::<T3_Global>().write(_14);
        _13 = ();
    }
    _15 = _0.wrapping_add(rt::pick(12, 24));
    _19 = f170_drop(_15);
    return ();
}

/// `alloc::vec::impl-Vec-T-A-2::truncate<std::sync::arc::Arc<hls::fanout::Target>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl std::sync::arc::impl-Drop-for-Arc-T<hls::fanout::Target, impl hls::fanout::Target::impl-Drop>>`
pub unsafe fn f346_truncate(mut _0: *mut u8, mut _1: usize) -> () {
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
    _3 = f352_drops_nothing();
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
                _12 = f286_slot(_5, _6);
                _14 = _12;
                _13 = f231_drop(_14);
                _6 = rt::Int::add(_6, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `alloc::vec::buffer::deallocate_in<std::sync::arc::Arc<hls::fanout::Target>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f347_deallocate_in(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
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
    _5 = size_of::<T47_Arc>();
    _3 = rt::Int::mul(_2, _5);
    _6 = _1;
    _7 = align_of::<T47_Arc>();
    _8 = f243_deallocate(_0, _6, _3, _7);
    return ();
}

/// `alloc::vec::impl-Vec-T-A-2::truncate<hls::fanout::Count, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<hls::fanout::Count>>`
pub unsafe fn f348_truncate(mut _0: *mut u8, mut _1: usize) -> () {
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
    _3 = f353_drops_nothing();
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
                _12 = f310_slot(_5, _6);
                _14 = _12;
                _13 = f354_drop(_14);
                _6 = rt::Int::add(_6, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `alloc::vec::buffer::deallocate_in<hls::fanout::Count, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f349_deallocate_in(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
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
    _5 = size_of::<T85_Count>();
    _3 = rt::Int::mul(_2, _5);
    _6 = _1;
    _7 = align_of::<T85_Count>();
    _8 = f243_deallocate(_0, _6, _3, _7);
    return ();
}

/// `hls::fanout::Window::impl-Drop::drop`
#[inline]
pub unsafe fn f350_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f355_drop(_1);
    return ();
}

/// `alloc::vec::buffer::deallocate_in<std::sync::arc::Arc<hls::fanout::Live>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f351_deallocate_in(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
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
    _5 = size_of::<T64_Arc>();
    _3 = rt::Int::mul(_2, _5);
    _6 = _1;
    _7 = align_of::<T64_Arc>();
    _8 = f243_deallocate(_0, _6, _3, _7);
    return ();
}

/// `core::ops::Drop::drops_nothing<std::sync::arc::Arc<hls::fanout::Target>, impl std::sync::arc::impl-Drop-for-Arc-T<hls::fanout::Target, impl hls::fanout::Target::impl-Drop>>`
#[inline]
pub unsafe fn f352_drops_nothing() -> bool {
    let mut _0: bool;
    _0 = false;
    return _0;
}

/// `core::ops::impl-Drop-for-T::drops_nothing<hls::fanout::Count>`
#[inline]
pub unsafe fn f353_drops_nothing() -> bool {
    let mut _0: bool;
    _0 = true;
    return _0;
}

/// `core::ops::impl-Drop-for-T::drop<hls::fanout::Count>`
#[inline]
pub unsafe fn f354_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `alloc::vec::impl-Drop-for-Vec-T-A::drop<hls::fanout::Row, alloc::alloc::Global, impl core::ops::impl-Drop-for-T<hls::fanout::Row>, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<alloc::alloc::Global>>`
pub unsafe fn f355_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: T83_Header;
    let mut _3: *mut u8;
    let mut _4: ();
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: T3_Global;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: ();
    let mut _11: usize;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _14: T3_Global;
    let mut _15: *mut u8;
    let mut _19: ();
    _1 = _0;
    _3 = _1;
    _4 = f257_truncate(_3, 0usize);
    _2 = _1.cast::<T83_Header>().read();
    {
        let mut storage = core::mem::MaybeUninit::<T3_Global>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _6 = _1.wrapping_add(rt::pick(12, 24));
        _7 = _6.cast::<T3_Global>().read();
        _5.cast::<T3_Global>().write(_7);
        _8 = _5;
        _9 = _2.f0;
        _11 = _2.f1;
        _10 = f356_deallocate_in(_8, _9, _11);
        _12 = _1.wrapping_add(rt::pick(12, 24));
        _14 = _5.cast::<T3_Global>().read();
        _12.cast::<T3_Global>().write(_14);
        _13 = ();
    }
    _15 = _0.wrapping_add(rt::pick(12, 24));
    _19 = f170_drop(_15);
    return ();
}

/// `alloc::vec::buffer::deallocate_in<hls::fanout::Row, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f356_deallocate_in(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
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
    _5 = size_of::<T42_Row>();
    _3 = rt::Int::mul(_2, _5);
    _6 = _1;
    _7 = align_of::<T42_Row>();
    _8 = f243_deallocate(_0, _6, _3, _7);
    return ();
}

