// Written by mir2rs. Don't edit it.
#![allow(clippy::all, dead_code, non_camel_case_types, non_snake_case, non_upper_case_globals, unsafe_op_in_unsafe_fn)]
#![allow(unreachable_code, unused_assignments, unused_braces, unused_labels, unused_mut, unused_parens, unused_unsafe, unused_variables)]

use crate::rt;

#[cfg(not(all(target_endian = "little", any(target_pointer_width = "64", target_arch = "wasm32"))))]
compile_error!("mir2rs translates for little-endian targets with 64 bits, and for wasm32");

/// `boundary::Column`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T0_Column {
    pub f0: u32,
}
const _: () = { rt::check_layout::<T0_Column>(4, 4); assert!(core::mem::offset_of!(T0_Column, f0) == 0); };

/// `core::slice::RefSlice<u8>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T1_RefSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T1_RefSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T1_RefSlice, f0) == 0); assert!(core::mem::offset_of!(T1_RefSlice, f1) == rt::pick(4, 8)); };

/// `core::object::MutDyn<()>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T2_MutDyn {
    pub f0: *mut u8,
    pub f1: *mut u8,
}
const _: () = { rt::check_layout::<T2_MutDyn>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T2_MutDyn, f0) == 0); assert!(core::mem::offset_of!(T2_MutDyn, f1) == rt::pick(4, 8)); };

/// `core::str::RefStr`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T3_RefStr {
    pub f0: T1_RefSlice,
}
const _: () = { rt::check_layout::<T3_RefStr>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T3_RefStr, f0) == 0); };

/// `core::option::Option<u32>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T4_Option(rt::Blob<{ 4 }, { 2 }>);
const _: () = { rt::check_layout::<T4_Option>(8, 4); };

impl T4_Option {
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

impl rt::Enum for T4_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        match rt::tag(start, 0, 4) { 0 => 0, 1 => 1, _ => rt::unreachable() }
    }
}

/// `core::slice::MutSlice<u8>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T5_MutSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T5_MutSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T5_MutSlice, f0) == 0); assert!(core::mem::offset_of!(T5_MutSlice, f1) == rt::pick(4, 8)); };

/// `core::result::Result<boundary::Column, ()>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T6_Result(rt::Blob<{ 4 }, { 2 }>);
const _: () = { rt::check_layout::<T6_Result>(8, 4); };

impl T6_Result {
    #[inline(always)]
    pub const unsafe fn v0(f0: T0_Column) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 4, f0); rt::put_tag(start, 0, 4, 0);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: ()) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 4, f0); rt::put_tag(start, 0, 4, 1);
        it
    }

}

impl rt::Enum for T6_Result {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        match rt::tag(start, 0, 4) { 0 => 0, 1 => 1, _ => rt::unreachable() }
    }
}

/// `generated_f8fa5e1c5000811a<u8>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T7_generated_f8fa5e1c5000811a {
    pub f0: u8,
}
const _: () = { rt::check_layout::<T7_generated_f8fa5e1c5000811a>(1, 1); assert!(core::mem::offset_of!(T7_generated_f8fa5e1c5000811a, f0) == 0); };

/// `std::sync::mutex::MutexGuard<alloc::vec::Vec<u64, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T8_MutexGuard {
    pub f0: *mut u8,
    pub f1: *mut u8,
}
const _: () = { rt::check_layout::<T8_MutexGuard>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T8_MutexGuard, f0) == 0); assert!(core::mem::offset_of!(T8_MutexGuard, f1) == rt::pick(4, 8)); };

/// `core::slice::RefSlice<u64>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T10_RefSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T10_RefSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T10_RefSlice, f0) == 0); assert!(core::mem::offset_of!(T10_RefSlice, f1) == rt::pick(4, 8)); };

/// `core::slice::iter::Iter<u64>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T9_Iter {
    pub f0: T10_RefSlice,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T9_Iter>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T9_Iter, f0) == 0); assert!(core::mem::offset_of!(T9_Iter, f1) == rt::pick(8, 16)); };

/// `core::option::Option<non_null>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T11_Option(rt::Blob<{ rt::pick(4, 8) }, { 1 }>);
const _: () = { rt::check_layout::<T11_Option>(rt::pick(4, 8), rt::pick(4, 8)); };

impl T11_Option {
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

impl rt::Enum for T11_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 4) { 0 => 0, _ => 1 } } else { match rt::tag(start, 0, 8) { 0 => 0, _ => 1 } }
    }
}

/// `core::str::chars::Chars`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T12_Chars {
    pub f0: T3_RefStr,
}
const _: () = { rt::check_layout::<T12_Chars>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T12_Chars, f0) == 0); };

/// `boundary::first_digit::closure-1`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T13_closure_1 {
}
const _: () = { rt::check_layout::<T13_closure_1>(0, 1); };

/// `alloc::vec::Header<alloc::object::BoxDyn<()>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T15_Header {
    pub f0: *mut u8,
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T15_Header>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T15_Header, f0) == 0); assert!(core::mem::offset_of!(T15_Header, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T15_Header, f2) == rt::pick(8, 16)); };

/// `alloc::alloc::Global`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T16_Global {
}
const _: () = { rt::check_layout::<T16_Global>(0, 1); };

/// `alloc::vec::Vec<alloc::object::BoxDyn<()>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T14_Vec {
    pub f0: T15_Header,
    pub f1: T16_Global,
}
const _: () = { rt::check_layout::<T14_Vec>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T14_Vec, f0) == 0); assert!(core::mem::offset_of!(T14_Vec, f1) == rt::pick(12, 24)); };

/// `core::option::Option<u8>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T18_Option(rt::Blob<{ 1 }, { 2 }>);
const _: () = { rt::check_layout::<T18_Option>(2, 1); };

impl T18_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 0);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: u8) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 1, f0); rt::put_tag(start, 0, 1, 1);
        it
    }

}

impl rt::Enum for T18_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        match rt::tag(start, 0, 1) { 0 => 0, 1 => 1, _ => rt::unreachable() }
    }
}

/// `boundary::Step`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T17_Step(rt::Blob<{ rt::pick(4, 8) }, { 3 }>);
const _: () = { rt::check_layout::<T17_Step>(rt::pick(12, 24), rt::pick(4, 8)); };

impl T17_Step {
    #[inline(always)]
    pub const unsafe fn v0(f0: bool) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 1, f0); rt::put_tag(start, 0, 1, 0);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: usize, f1: i32) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put(start, 4, f0); rt::put(start, 8, f1); rt::put_tag(start, 0, 1, 1); } else { rt::put(start, 8, f0); rt::put(start, 16, f1); rt::put_tag(start, 0, 1, 1); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v2(f0: T18_Option) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 1, f0); rt::put_tag(start, 0, 1, 2);
        it
    }

    #[inline(always)]
    pub const unsafe fn v3() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 3);
        it
    }

}

impl rt::Enum for T17_Step {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        match rt::tag(start, 0, 1) { 0 => 0, 1 => 1, 2 => 2, 3 => 3, _ => rt::unreachable() }
    }
}

/// `boundary::Square`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T19_Square {
    pub f0: f64,
}
const _: () = { rt::check_layout::<T19_Square>(8, 8); assert!(core::mem::offset_of!(T19_Square, f0) == 0); };

/// `alloc::boxed::Box<i32, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T21_Box {
    pub f0: *mut u8,
    pub f1: T16_Global,
}
const _: () = { rt::check_layout::<T21_Box>(rt::pick(4, 8), rt::pick(4, 8)); assert!(core::mem::offset_of!(T21_Box, f0) == 0); assert!(core::mem::offset_of!(T21_Box, f1) == rt::pick(4, 8)); };

/// `core::option::Option<alloc::boxed::Box<i32, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T20_Option(rt::Blob<{ rt::pick(4, 8) }, { 1 }>);
const _: () = { rt::check_layout::<T20_Option>(rt::pick(4, 8), rt::pick(4, 8)); };

impl T20_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put_tag(start, 0, 4, 0); } else { rt::put_tag(start, 0, 8, 0); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T21_Box) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T20_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 4) { 0 => 0, _ => 1 } } else { match rt::tag(start, 0, 8) { 0 => 0, _ => 1 } }
    }
}

/// `alloc::vec::Header<i32>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T24_Header {
    pub f0: *mut u8,
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T24_Header>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T24_Header, f0) == 0); assert!(core::mem::offset_of!(T24_Header, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T24_Header, f2) == rt::pick(8, 16)); };

/// `alloc::vec::Vec<i32, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T23_Vec {
    pub f0: T24_Header,
    pub f1: T16_Global,
}
const _: () = { rt::check_layout::<T23_Vec>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T23_Vec, f0) == 0); assert!(core::mem::offset_of!(T23_Vec, f1) == rt::pick(12, 24)); };

/// `boundary::Boxes`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T22_Boxes {
    pub f0: T23_Vec,
    pub f1: T20_Option,
}
const _: () = { rt::check_layout::<T22_Boxes>(rt::pick(16, 32), rt::pick(4, 8)); assert!(core::mem::offset_of!(T22_Boxes, f0) == 0); assert!(core::mem::offset_of!(T22_Boxes, f1) == rt::pick(12, 24)); };

/// `alloc::object::BoxDyn<()>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T26_BoxDyn {
    pub f0: *mut u8,
    pub f1: *mut u8,
}
const _: () = { rt::check_layout::<T26_BoxDyn>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T26_BoxDyn, f0) == 0); assert!(core::mem::offset_of!(T26_BoxDyn, f1) == rt::pick(4, 8)); };

/// `core::option::Option<alloc::object::BoxDyn<()>>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T25_Option(rt::Blob<{ rt::pick(4, 8) }, { 2 }>);
const _: () = { rt::check_layout::<T25_Option>(rt::pick(8, 16), rt::pick(4, 8)); };

impl T25_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put_tag(start, 0, 4, 0); } else { rt::put_tag(start, 0, 8, 0); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T26_BoxDyn) -> Self {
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

/// `core::slice::RefSlice<alloc::object::BoxDyn<()>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T28_RefSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T28_RefSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T28_RefSlice, f0) == 0); assert!(core::mem::offset_of!(T28_RefSlice, f1) == rt::pick(4, 8)); };

/// `core::slice::iter::Iter<alloc::object::BoxDyn<()>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T27_Iter {
    pub f0: T28_RefSlice,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T27_Iter>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T27_Iter, f0) == 0); assert!(core::mem::offset_of!(T27_Iter, f1) == rt::pick(8, 16)); };

/// `alloc::boxed::Box<boundary::Square, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T29_Box {
    pub f0: *mut u8,
    pub f1: T16_Global,
}
const _: () = { rt::check_layout::<T29_Box>(rt::pick(4, 8), rt::pick(4, 8)); assert!(core::mem::offset_of!(T29_Box, f0) == 0); assert!(core::mem::offset_of!(T29_Box, f1) == rt::pick(4, 8)); };

/// `alloc::boxed::Box<boundary::Boxes, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T30_Box {
    pub f0: *mut u8,
    pub f1: T16_Global,
}
const _: () = { rt::check_layout::<T30_Box>(rt::pick(4, 8), rt::pick(4, 8)); assert!(core::mem::offset_of!(T30_Box, f0) == 0); assert!(core::mem::offset_of!(T30_Box, f1) == rt::pick(4, 8)); };

/// `core::slice::MutSlice<alloc::object::BoxDyn<()>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T31_MutSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T31_MutSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T31_MutSlice, f0) == 0); assert!(core::mem::offset_of!(T31_MutSlice, f1) == rt::pick(4, 8)); };

/// `core::object::RefDyn<()>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T32_RefDyn {
    pub f0: *mut u8,
    pub f1: *mut u8,
}
const _: () = { rt::check_layout::<T32_RefDyn>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T32_RefDyn, f0) == 0); assert!(core::mem::offset_of!(T32_RefDyn, f1) == rt::pick(4, 8)); };

/// `boundary::count_cases::closure-1<non_null>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T33_closure_1 {
    pub f0: *mut u8,
}
const _: () = { rt::check_layout::<T33_closure_1>(rt::pick(4, 8), rt::pick(4, 8)); assert!(core::mem::offset_of!(T33_closure_1, f0) == 0); };

/// `core::slice::iter::Iter<u8>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T34_Iter {
    pub f0: T1_RefSlice,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T34_Iter>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T34_Iter, f0) == 0); assert!(core::mem::offset_of!(T34_Iter, f1) == rt::pick(8, 16)); };

/// `boundary::digit_cases::closure-1`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T35_closure_1 {
}
const _: () = { rt::check_layout::<T35_closure_1>(0, 1); };

/// `core::option::Option<usize>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T38_Option(rt::Blob<{ rt::pick(4, 8) }, { 2 }>);
const _: () = { rt::check_layout::<T38_Option>(rt::pick(8, 16), rt::pick(4, 8)); };

impl T38_Option {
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

impl rt::Enum for T38_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 4) { 0 => 0, 1 => 1, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8) { 0 => 0, 1 => 1, _ => rt::unreachable() } }
    }
}

/// `core::str::utf8::Utf8Error`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T37_Utf8Error {
    pub f0: usize,
    pub f1: T38_Option,
}
const _: () = { rt::check_layout::<T37_Utf8Error>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T37_Utf8Error, f0) == 0); assert!(core::mem::offset_of!(T37_Utf8Error, f1) == rt::pick(4, 8)); };

/// `core::result::Result<core::str::RefStr, core::str::utf8::Utf8Error>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T36_Result(rt::Blob<{ rt::pick(4, 8) }, { 4 }>);
const _: () = { rt::check_layout::<T36_Result>(rt::pick(16, 32), rt::pick(4, 8)); };

impl T36_Result {
    #[inline(always)]
    pub const unsafe fn v0(f0: T3_RefStr) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put(start, 4, f0); rt::put_tag(start, 0, 4, 0); } else { rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 0); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T37_Utf8Error) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put(start, 4, f0); rt::put_tag(start, 0, 4, 1); } else { rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 1); }
        it
    }

}

impl rt::Enum for T36_Result {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 4) { 0 => 0, 1 => 1, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8) { 0 => 0, 1 => 1, _ => rt::unreachable() } }
    }
}

/// `alloc::vec::Header<u8>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T40_Header {
    pub f0: *mut u8,
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T40_Header>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T40_Header, f0) == 0); assert!(core::mem::offset_of!(T40_Header, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T40_Header, f2) == rt::pick(8, 16)); };

/// `alloc::vec::Vec<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T39_Vec {
    pub f0: T40_Header,
    pub f1: T16_Global,
}
const _: () = { rt::check_layout::<T39_Vec>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T39_Vec, f0) == 0); assert!(core::mem::offset_of!(T39_Vec, f1) == rt::pick(12, 24)); };

/// `boundary::reverse_cases::closure-1`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T41_closure_1 {
}
const _: () = { rt::check_layout::<T41_closure_1>(0, 1); };

/// `os::lock::RawLock`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T44_RawLock {
    pub f0: u32,
    pub f1: u32,
    pub f2: *mut u8,
}
const _: () = { rt::check_layout::<T44_RawLock>(rt::pick(12, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T44_RawLock, f0) == 0); assert!(core::mem::offset_of!(T44_RawLock, f1) == 4); assert!(core::mem::offset_of!(T44_RawLock, f2) == 8); };

/// `core::cell::UnsafeCell<os::lock::RawLock>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T43_UnsafeCell {
    pub f0: T44_RawLock,
}
const _: () = { rt::check_layout::<T43_UnsafeCell>(rt::pick(12, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T43_UnsafeCell, f0) == 0); };

/// `alloc::vec::Header<u64>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T47_Header {
    pub f0: *mut u8,
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T47_Header>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T47_Header, f0) == 0); assert!(core::mem::offset_of!(T47_Header, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T47_Header, f2) == rt::pick(8, 16)); };

/// `alloc::vec::Vec<u64, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T46_Vec {
    pub f0: T47_Header,
    pub f1: T16_Global,
}
const _: () = { rt::check_layout::<T46_Vec>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T46_Vec, f0) == 0); assert!(core::mem::offset_of!(T46_Vec, f1) == rt::pick(12, 24)); };

/// `core::cell::UnsafeCell<alloc::vec::Vec<u64, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T45_UnsafeCell {
    pub f0: T46_Vec,
}
const _: () = { rt::check_layout::<T45_UnsafeCell>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T45_UnsafeCell, f0) == 0); };

/// `core::marker::PhantomData<core::cell::UnsafeCell<std::sync::mutex::Unleveled>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T48_PhantomData {
}
const _: () = { rt::check_layout::<T48_PhantomData>(0, 1); };

/// `std::sync::mutex::Mutex<alloc::vec::Vec<u64, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>, std::sync::mutex::Unleveled>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T42_Mutex {
    pub f0: T43_UnsafeCell,
    pub f1: T45_UnsafeCell,
    pub f2: T48_PhantomData,
}
const _: () = { rt::check_layout::<T42_Mutex>(rt::pick(24, 40), rt::pick(4, 8)); assert!(core::mem::offset_of!(T42_Mutex, f0) == 0); assert!(core::mem::offset_of!(T42_Mutex, f1) == rt::pick(12, 16)); assert!(core::mem::offset_of!(T42_Mutex, f2) == rt::pick(24, 40)); };

/// `generated_f8fa5e1c5000811a<u32>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T49_generated_f8fa5e1c5000811a {
    pub f0: u32,
}
const _: () = { rt::check_layout::<T49_generated_f8fa5e1c5000811a>(4, 4); assert!(core::mem::offset_of!(T49_generated_f8fa5e1c5000811a, f0) == 0); };

/// `generated_5515cc7a453fbe40<core::slice::RefSlice<u8>, core::slice::RefSlice<u8>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T50_generated_5515cc7a453fbe40 {
    pub f0: T1_RefSlice,
    pub f1: T1_RefSlice,
}
const _: () = { rt::check_layout::<T50_generated_5515cc7a453fbe40>(rt::pick(16, 32), rt::pick(4, 8)); assert!(core::mem::offset_of!(T50_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T50_generated_5515cc7a453fbe40, f1) == rt::pick(8, 16)); };

/// `core::result::Result<u32, usize>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T51_Result(rt::Blob<{ rt::pick(4, 8) }, { 2 }>);
const _: () = { rt::check_layout::<T51_Result>(rt::pick(8, 16), rt::pick(4, 8)); };

impl T51_Result {
    #[inline(always)]
    pub const unsafe fn v0(f0: u32) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 4, f0); rt::put_tag(start, 0, 4, 0);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: usize) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put(start, 4, f0); rt::put_tag(start, 0, 4, 1); } else { rt::put(start, 8, f0); rt::put_tag(start, 0, 4, 1); }
        it
    }

}

impl rt::Enum for T51_Result {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        match rt::tag(start, 0, 4) { 0 => 0, 1 => 1, _ => rt::unreachable() }
    }
}

/// `core::iter::counting::Skip<core::slice::iter::Iter<u8>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T53_Skip {
    pub f0: T34_Iter,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T53_Skip>(rt::pick(16, 32), rt::pick(4, 8)); assert!(core::mem::offset_of!(T53_Skip, f0) == 0); assert!(core::mem::offset_of!(T53_Skip, f1) == rt::pick(12, 24)); };

/// `core::iter::counting::Take<core::iter::counting::Skip<core::slice::iter::Iter<u8>>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T52_Take {
    pub f0: T53_Skip,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T52_Take>(rt::pick(20, 40), rt::pick(4, 8)); assert!(core::mem::offset_of!(T52_Take, f0) == 0); assert!(core::mem::offset_of!(T52_Take, f1) == rt::pick(16, 32)); };

/// `alloc::vec::editing::impl-Vec-T-A::extend_from_slice::closure-1<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::clone::impl-Clone-for-T<u8>, core::slice::RefSlice<u8>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T54_closure_1 {
    pub f0: T1_RefSlice,
}
const _: () = { rt::check_layout::<T54_closure_1>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T54_closure_1, f0) == 0); };

/// `generated_5515cc7a453fbe40<u64, non_null>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T55_generated_5515cc7a453fbe40 {
    pub f0: u64,
    pub f1: *mut u8,
}
const _: () = { rt::check_layout::<T55_generated_5515cc7a453fbe40>(16, 8); assert!(core::mem::offset_of!(T55_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T55_generated_5515cc7a453fbe40, f1) == 8); };

/// `generated_5515cc7a453fbe40<u32, core::str::RefStr>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T56_generated_5515cc7a453fbe40 {
    pub f0: u32,
    pub f1: T3_RefStr,
}
const _: () = { rt::check_layout::<T56_generated_5515cc7a453fbe40>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T56_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T56_generated_5515cc7a453fbe40, f1) == rt::pick(4, 8)); };

/// `generated_5515cc7a453fbe40<core::slice::MutSlice<u8>, core::slice::MutSlice<u8>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T57_generated_5515cc7a453fbe40 {
    pub f0: T5_MutSlice,
    pub f1: T5_MutSlice,
}
const _: () = { rt::check_layout::<T57_generated_5515cc7a453fbe40>(rt::pick(16, 32), rt::pick(4, 8)); assert!(core::mem::offset_of!(T57_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T57_generated_5515cc7a453fbe40, f1) == rt::pick(8, 16)); };

/// `boundary::impl-Shape-for-Boxes::grow::closure-1<non_null>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T58_closure_1 {
    pub f0: *mut u8,
}
const _: () = { rt::check_layout::<T58_closure_1>(rt::pick(4, 8), rt::pick(4, 8)); assert!(core::mem::offset_of!(T58_closure_1, f0) == 0); };

/// `boundary::impl-Shape-for-Boxes::area::closure-1`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T59_closure_1 {
}
const _: () = { rt::check_layout::<T59_closure_1>(0, 1); };

/// `core::slice::RefSlice<i32>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T61_RefSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T61_RefSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T61_RefSlice, f0) == 0); assert!(core::mem::offset_of!(T61_RefSlice, f1) == rt::pick(4, 8)); };

/// `core::slice::iter::Iter<i32>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T60_Iter {
    pub f0: T61_RefSlice,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T60_Iter>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T60_Iter, f0) == 0); assert!(core::mem::offset_of!(T60_Iter, f1) == rt::pick(8, 16)); };

/// `generated_5515cc7a453fbe40<usize, non_null>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T62_generated_5515cc7a453fbe40 {
    pub f0: usize,
    pub f1: *mut u8,
}
const _: () = { rt::check_layout::<T62_generated_5515cc7a453fbe40>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T62_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T62_generated_5515cc7a453fbe40, f1) == rt::pick(4, 8)); };

/// `generated_5515cc7a453fbe40<usize, u64>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T63_generated_5515cc7a453fbe40 {
    pub f0: usize,
    pub f1: u64,
}
const _: () = { rt::check_layout::<T63_generated_5515cc7a453fbe40>(16, 8); assert!(core::mem::offset_of!(T63_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T63_generated_5515cc7a453fbe40, f1) == 8); };

/// `generated_5515cc7a453fbe40<usize, usize>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T64_generated_5515cc7a453fbe40 {
    pub f0: usize,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T64_generated_5515cc7a453fbe40>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T64_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T64_generated_5515cc7a453fbe40, f1) == rt::pick(4, 8)); };

/// `core::slice::MutSlice<core::slot::Slot<u8>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T65_MutSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T65_MutSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T65_MutSlice, f0) == 0); assert!(core::mem::offset_of!(T65_MutSlice, f1) == rt::pick(4, 8)); };

/// `core::alloc::allocator::AllocError`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T67_AllocError {
}
const _: () = { rt::check_layout::<T67_AllocError>(0, 1); };

/// `core::result::Result<raw_pointer, core::alloc::allocator::AllocError>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T66_Result(rt::Blob<{ rt::pick(4, 8) }, { 2 }>);
const _: () = { rt::check_layout::<T66_Result>(rt::pick(8, 16), rt::pick(4, 8)); };

impl T66_Result {
    #[inline(always)]
    pub const unsafe fn v0(f0: *mut u8) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put(start, 4, f0); rt::put_tag(start, 0, 4, 0); } else { rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 0); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T67_AllocError) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put(start, 4, f0); rt::put_tag(start, 0, 4, 1); } else { rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 1); }
        it
    }

}

impl rt::Enum for T66_Result {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 4) { 0 => 0, 1 => 1, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8) { 0 => 0, 1 => 1, _ => rt::unreachable() } }
    }
}

/// `generated_7f443bcd057b90f4`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T68_generated_7f443bcd057b90f4(rt::Blob<{ 1 }, { 0 }>);
const _: () = { rt::check_layout::<T68_generated_7f443bcd057b90f4>(0, 1); };

impl T68_generated_7f443bcd057b90f4 {
}

impl rt::Enum for T68_generated_7f443bcd057b90f4 {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        rt::unreachable()
    }
}

/// `generated_5515cc7a453fbe40<u32, usize>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T69_generated_5515cc7a453fbe40 {
    pub f0: u32,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T69_generated_5515cc7a453fbe40>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T69_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T69_generated_5515cc7a453fbe40, f1) == rt::pick(4, 8)); };

/// `core::panicking::Location`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T70_Location(rt::Blob<{ 8 }, { 2 }>);
const _: () = { rt::check_layout::<T70_Location>(16, 8); };

impl T70_Location {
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

impl rt::Enum for T70_Location {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 4) { 0 => 0, 1 => 1, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8) { 0 => 0, _ => 1 } }
    }
}

/// `generated_f8fa5e1c5000811a<non_null>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T71_generated_f8fa5e1c5000811a {
    pub f0: *mut u8,
}
const _: () = { rt::check_layout::<T71_generated_f8fa5e1c5000811a>(rt::pick(4, 8), rt::pick(4, 8)); assert!(core::mem::offset_of!(T71_generated_f8fa5e1c5000811a, f0) == 0); };

/// `generated_5515cc7a453fbe40<i32, non_null>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T72_generated_5515cc7a453fbe40 {
    pub f0: i32,
    pub f1: *mut u8,
}
const _: () = { rt::check_layout::<T72_generated_5515cc7a453fbe40>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T72_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T72_generated_5515cc7a453fbe40, f1) == rt::pick(4, 8)); };

/// `core::slot::Slot<u8>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T73_Slot {
    pub f0: rt::Blob<{ 1 }, { 1 }>,
}
const _: () = { rt::check_layout::<T73_Slot>(1, 1); assert!(core::mem::offset_of!(T73_Slot, f0) == 0); };

/// `generated_f8fa5e1c5000811a<alloc::vec::Vec<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T74_generated_f8fa5e1c5000811a {
    pub f0: T39_Vec,
}
const _: () = { rt::check_layout::<T74_generated_f8fa5e1c5000811a>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T74_generated_f8fa5e1c5000811a, f0) == 0); };

/// `core::panicking::LocationText`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T75_LocationText {
    pub f1: usize,
    pub f0: [u8; 277],
}
const _: () = { rt::check_layout::<T75_LocationText>(rt::pick(284, 288), rt::pick(4, 8)); assert!(core::mem::offset_of!(T75_LocationText, f1) == 0); assert!(core::mem::offset_of!(T75_LocationText, f0) == rt::pick(4, 8)); };

/// `alloc::alloc::Ledger`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T76_Ledger {
    pub f0: u8,
}
const _: () = { rt::check_layout::<T76_Ledger>(1, 1); assert!(core::mem::offset_of!(T76_Ledger, f0) == 0); };

/// `simd [u8; 32]`
#[derive(Clone, Copy)]
#[repr(C, align(32))]
pub struct V77(pub [u8; 32]);
const _: () = { rt::check_layout::<V77>(32, 32); };

/// `simd [i8; 32]`
#[derive(Clone, Copy)]
#[repr(C, align(32))]
pub struct V78(pub [i8; 32]);
const _: () = { rt::check_layout::<V78>(32, 32); };

/// `generated_5515cc7a453fbe40<u64, u16>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T79_generated_5515cc7a453fbe40 {
    pub f0: u64,
    pub f1: u16,
}
const _: () = { rt::check_layout::<T79_generated_5515cc7a453fbe40>(16, 8); assert!(core::mem::offset_of!(T79_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T79_generated_5515cc7a453fbe40, f1) == 8); };

/// `core::slice::RefSlice<core::slot::Slot<u8>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T80_RefSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T80_RefSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T80_RefSlice, f0) == 0); assert!(core::mem::offset_of!(T80_RefSlice, f1) == rt::pick(4, 8)); };

/// `generated_5515cc7a453fbe40<[u8; 277], usize>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T81_generated_5515cc7a453fbe40 {
    pub f0: [u8; 277],
    pub f1: usize,
}
const _: () = { rt::check_layout::<T81_generated_5515cc7a453fbe40>(rt::pick(284, 288), rt::pick(4, 8)); assert!(core::mem::offset_of!(T81_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T81_generated_5515cc7a453fbe40, f1) == 280); };

/// `core::ops::range::Range<usize>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T82_Range {
    pub f0: usize,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T82_Range>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T82_Range, f0) == 0); assert!(core::mem::offset_of!(T82_Range, f1) == rt::pick(4, 8)); };

/// `alloc::vec::Header<core::slot::Slot<u8>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T84_Header {
    pub f0: *mut u8,
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T84_Header>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T84_Header, f0) == 0); assert!(core::mem::offset_of!(T84_Header, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T84_Header, f2) == rt::pick(8, 16)); };

/// `alloc::vec::Vec<core::slot::Slot<u8>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T83_Vec {
    pub f0: T84_Header,
    pub f1: T16_Global,
}
const _: () = { rt::check_layout::<T83_Vec>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T83_Vec, f0) == 0); assert!(core::mem::offset_of!(T83_Vec, f1) == rt::pick(12, 24)); };

/// `generated_5515cc7a453fbe40<core::slice::MutSlice<core::slot::Slot<u8>>, core::slice::MutSlice<core::slot::Slot<u8>>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T85_generated_5515cc7a453fbe40 {
    pub f0: T65_MutSlice,
    pub f1: T65_MutSlice,
}
const _: () = { rt::check_layout::<T85_generated_5515cc7a453fbe40>(rt::pick(16, 32), rt::pick(4, 8)); assert!(core::mem::offset_of!(T85_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T85_generated_5515cc7a453fbe40, f1) == rt::pick(8, 16)); };

/// `generated_2ddfb47c19085556<[u8; 256], usize, usize>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T86_generated_2ddfb47c19085556 {
    pub f0: [u8; 256],
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T86_generated_2ddfb47c19085556>(rt::pick(264, 272), rt::pick(4, 8)); assert!(core::mem::offset_of!(T86_generated_2ddfb47c19085556, f0) == 0); assert!(core::mem::offset_of!(T86_generated_2ddfb47c19085556, f1) == 256); assert!(core::mem::offset_of!(T86_generated_2ddfb47c19085556, f2) == rt::pick(260, 264)); };

/// `generated_5515cc7a453fbe40<[u8; 11], usize>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T87_generated_5515cc7a453fbe40 {
    pub f0: [u8; 11],
    pub f1: usize,
}
const _: () = { rt::check_layout::<T87_generated_5515cc7a453fbe40>(rt::pick(16, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T87_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T87_generated_5515cc7a453fbe40, f1) == rt::pick(12, 16)); };

/// `boundary::mask`
pub unsafe fn f0_mask(mut _0: T0_Column) -> u8 {
    let mut _1: u8 = rt::zeroed();
    let mut _2: u32 = rt::zeroed();
    _2 = _0.f0;
    _1 = rt::Int::shl(1u8, _2 as u64);
    return _1;
}

/// `boundary::remaining`
pub unsafe fn f1_remaining(mut _0: u64, mut _1: u64, mut _2: u64) -> u64 {
    let mut _3: u64 = rt::zeroed();
    let mut _4: u64 = rt::zeroed();
    _4 = f15_after(_1, _2);
    _3 = f16_since(_4, _0);
    return _3;
}

/// `boundary::count_if`
pub unsafe fn f2_count_if(mut _0: T1_RefSlice, mut _1: T2_MutDyn) -> usize {
    let mut _2: usize = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: bool = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: bool = rt::zeroed();
    let mut _9: T2_MutDyn = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    let mut _11: T7_generated_f8fa5e1c5000811a = rt::zeroed();
    let mut _12: u8 = rt::zeroed();
    let mut _13: usize = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _16: usize = rt::zeroed();
    let mut _20: *mut u8 = rt::zeroed();
    _3 = 0usize;
    _4 = 0usize;
    'b0: {
        'l1: loop {
            _6 = _4;
            _7 = f17_len(_0);
            _5 = _6 < _7;
            if _5 {
                _15 = _1.f1;
                _14 = _1.f0;
                _9 = T2_MutDyn { f0: _14, f1: _15 };
                _10 = _4;
                _16 = _0.f1;
                _14 = _0.f0;
                _16 = rt::Int::sub(_16, _10);
                _16 = rt::Int::sub(_16, 1usize);
                _20 = _14.wrapping_add(_10);
                _12 = _20.read();
                _11 = T7_generated_f8fa5e1c5000811a { f0: _12 };
                _14 = _9.f0;
                _15 = _9.f1;
                _8 = dyn0(_15, _14, _11);
                if _8 {
                    _13 = f18_wrapping_add(_3, 1usize);
                    _3 = _13;
                }
                _4 = rt::Int::add(_4, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    _2 = _3;
    return _2;
}

/// `boundary::deposit`
pub unsafe fn f3_deposit(mut _0: u64) -> u64 {
    let mut _1: u64 = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: u64 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: T8_MutexGuard = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: () = rt::zeroed();
    let mut _11: T9_Iter = rt::zeroed();
    let mut _12: T10_RefSlice = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _16: *mut u8 = rt::zeroed();
    let mut _17: T11_Option = rt::zeroed();
    let mut _18: *mut u8 = rt::zeroed();
    let mut _19: *mut u8 = rt::zeroed();
    let mut _20: u64 = rt::zeroed();
    let mut _21: u64 = rt::zeroed();
    let mut _22: u64 = rt::zeroed();
    let mut _23: *mut u8 = rt::zeroed();
    let mut _26: u32 = rt::zeroed();
    let mut _27: () = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T8_MutexGuard>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _5 = S0_TOTAL.get();
        _4 = _5;
        _6 = f19_lock(_4);
        _2.cast::<T8_MutexGuard>().write(_6);
        _8 = _2;
        _7 = f20_deref_mut(_8);
        _9 = _7;
        _10 = f21_push(_9, _0);
        _3 = 0u64;
        _14 = _2;
        _13 = f22_deref(_14);
        _15 = _13;
        _12 = f23_deref(_15);
        _11 = f24_iter(_12);
        'b0: {
            'b1: {
                {
                    let mut storage = core::mem::MaybeUninit::<T9_Iter>::uninit();
                    _16 = (&raw mut storage).cast::<u8>();
                    _16.cast::<T9_Iter>().write(_11);
                    'b2: {
                        'l3: loop {
                            _18 = _16;
                            _17 = f25_next(_18);
                            _26 = rt::Enum::variant_of(&_17);
                            match _26 as u32 {
                                1 => {
                                    _19 = rt::field::<_, *mut u8>(&_17, 1, 0);
                                    _21 = _3;
                                    _22 = _19.cast::<u64>().read();
                                    _20 = f26_wrapping_add(_21, _22);
                                    _3 = _20;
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
                    _23 = _16;
                    _27 = f27_drop(_23);
                }
                break 'b0;
            }
        }
        _1 = _3;
        _23 = _2;
        _27 = f28_drop(_23);
    }
    return _1;
}

/// `boundary::first_digit`
pub unsafe fn f4_first_digit(mut _0: T3_RefStr) -> T4_Option {
    let mut _1: T4_Option = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T13_closure_1 = rt::zeroed();
    let mut _6: T12_Chars = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _11: () = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T12_Chars>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _6 = f29_chars(_0);
        _2.cast::<T12_Chars>().write(_6);
        _5 = T13_closure_1 {  };
        _4 = _2;
        _1 = f30_find_map(_4, _5);
        _7 = _2;
        _11 = f31_drop(_7);
    }
    return _1;
}

/// `boundary::reverse`
pub unsafe fn f5_reverse(mut _0: T5_MutSlice) -> () {
    let mut _1: T5_MutSlice = rt::zeroed();
    let mut _2: () = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    _5 = _0.f1;
    _3 = _0.f0;
    _1 = T5_MutSlice { f0: _3, f1: _5 };
    _2 = f32_reverse(_1);
    return ();
}

/// `boundary::zoo`
pub unsafe fn f6_zoo(mut _0: T1_RefSlice) -> u64 {
    let mut _1: u64 = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: u64 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T14_Vec = rt::zeroed();
    let mut _6: bool = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _9: u8 = rt::zeroed();
    let mut _10: u8 = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: bool = rt::zeroed();
    let mut _13: usize = rt::zeroed();
    let mut _14: usize = rt::zeroed();
    let mut _15: usize = rt::zeroed();
    let mut _16: *mut u8 = rt::zeroed();
    let mut _17: T17_Step = rt::zeroed();
    let mut _18: bool = rt::zeroed();
    let mut _20: *mut u8 = rt::zeroed();
    let mut _21: T26_BoxDyn = rt::zeroed();
    let mut _22: T29_Box = rt::zeroed();
    let mut _23: T19_Square = rt::zeroed();
    let mut _24: f64 = rt::zeroed();
    let mut _25: f64 = rt::zeroed();
    let mut _26: *mut u8 = rt::zeroed();
    let mut _27: () = rt::zeroed();
    let mut _29: *mut u8 = rt::zeroed();
    let mut _30: T26_BoxDyn = rt::zeroed();
    let mut _31: T30_Box = rt::zeroed();
    let mut _32: T22_Boxes = rt::zeroed();
    let mut _33: T23_Vec = rt::zeroed();
    let mut _34: T20_Option = rt::zeroed();
    let mut _35: *mut u8 = rt::zeroed();
    let mut _36: () = rt::zeroed();
    let mut _37: usize = rt::zeroed();
    let mut _38: i32 = rt::zeroed();
    let mut _39: T11_Option = rt::zeroed();
    let mut _40: T31_MutSlice = rt::zeroed();
    let mut _41: *mut u8 = rt::zeroed();
    let mut _42: *mut u8 = rt::zeroed();
    let mut _43: T2_MutDyn = rt::zeroed();
    let mut _44: *mut u8 = rt::zeroed();
    let mut _45: () = rt::zeroed();
    let mut _46: *mut u8 = rt::zeroed();
    let mut _47: *mut u8 = rt::zeroed();
    let mut _48: T25_Option = rt::zeroed();
    let mut _49: *mut u8 = rt::zeroed();
    let mut _50: () = rt::zeroed();
    let mut _51: T27_Iter = rt::zeroed();
    let mut _52: T28_RefSlice = rt::zeroed();
    let mut _53: *mut u8 = rt::zeroed();
    let mut _54: *mut u8 = rt::zeroed();
    let mut _55: T11_Option = rt::zeroed();
    let mut _56: *mut u8 = rt::zeroed();
    let mut _57: *mut u8 = rt::zeroed();
    let mut _58: f64 = rt::zeroed();
    let mut _59: u64 = rt::zeroed();
    let mut _60: T32_RefDyn = rt::zeroed();
    let mut _61: *mut u8 = rt::zeroed();
    let mut _62: bool = rt::zeroed();
    let mut _63: u64 = rt::zeroed();
    let mut _64: u64 = rt::zeroed();
    let mut _65: *mut u8 = rt::zeroed();
    let mut _66: *mut u8 = rt::zeroed();
    let mut _67: usize = rt::zeroed();
    let mut _68: u32 = rt::zeroed();
    let mut _69: () = rt::zeroed();
    let mut _71: *mut u8 = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T14_Vec>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _5 = f33_new();
        _2.cast::<T14_Vec>().write(_5);
        _3 = 14695981039346656037u64;
        _4 = 0usize;
        'b0: {
            'l1: loop {
                _7 = _4;
                _8 = f17_len(_0);
                _6 = _7 < _8;
                if _6 {
                    _11 = _4;
                    _67 = _0.f1;
                    _65 = _0.f0;
                    _67 = rt::Int::sub(_67, _11);
                    _67 = rt::Int::sub(_67, 1usize);
                    _71 = _65.wrapping_add(_11);
                    _9 = _71.read();
                    _4 = rt::Int::add(_4, 1usize);
                    _13 = _4;
                    _14 = f17_len(_0);
                    _12 = _13 < _14;
                    if _12 {
                        _15 = _4;
                        _67 = _0.f1;
                        _65 = _0.f0;
                        _67 = rt::Int::sub(_67, _15);
                        _67 = rt::Int::sub(_67, 1usize);
                        _71 = _65.wrapping_add(_15);
                        _10 = _71.read();
                    } else {
                        _10 = 255u8;
                    }
                    {
                        let mut storage = core::mem::MaybeUninit::<T17_Step>::uninit();
                        _16 = (&raw mut storage).cast::<u8>();
                        _17 = f34_of(_9, _10);
                        _16.cast::<T17_Step>().write(_17);
                        _68 = <T17_Step as rt::Enum>::variant(_16);
                        match _68 as u32 {
                            0 => {
                                _18 = _16.wrapping_add(1).cast::<bool>().read();
                                if _18 {
                                    _25 = _10 as f64;
                                    _24 = f35_new(_25);
                                    _23 = T19_Square { f0: _24 };
                                    _22 = f36_new(_23);
                                    _26 = rt::table_for::<T19_Square, 0>();
                                    _21 = f37_from_sized(_22, _26);
                                    _20 = _2;
                                    _27 = f38_push(_20, _21);
                                } else {
                                    _33 = f39_new();
                                    _34 = T20_Option::v0();
                                    _32 = T22_Boxes { f0: _33, f1: _34 };
                                    _31 = f40_new(_32);
                                    _35 = rt::table_for::<T22_Boxes, 1>();
                                    _30 = f41_from_sized(_31, _35);
                                    _29 = _2;
                                    _36 = f38_push(_29, _30);
                                }
                            }
                            1 => {
                                _37 = _16.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
                                _38 = _16.wrapping_add(rt::pick(8, 16)).cast::<i32>().read();
                                'b2: {
                                    'b3: {
                                        _41 = _2;
                                        _40 = f42_deref_mut(_41);
                                        _39 = f43_get_mut(_40, _37);
                                        _68 = rt::Enum::variant_of(&_39);
                                        match _68 as u32 {
                                            1 => {
                                            }
                                            _ => {
                                                break 'b3;
                                            }
                                        }
                                        _42 = rt::field::<_, *mut u8>(&_39, 1, 0);
                                        _44 = _42;
                                        _43 = f44_as_mut(_44);
                                        _65 = _43.f0;
                                        _66 = _43.f1;
                                        _45 = dyn1(_66, _65, _38);
                                        break 'b2;
                                    }
                                }
                            }
                            2 => {
                                _68 = <T18_Option as rt::Enum>::variant(_16.wrapping_add(1));
                                match _68 as u32 {
                                    1 => {
                                        {
                                            let mut storage = core::mem::MaybeUninit::<T25_Option>::uninit();
                                            _46 = (&raw mut storage).cast::<u8>();
                                            _47 = _2;
                                            _48 = f45_pop(_47);
                                            _46.cast::<T25_Option>().write(_48);
                                            _65 = _46;
                                            _69 = f46_drop(_65);
                                        }
                                    }
                                    0 => {
                                        _49 = _2;
                                        _50 = f47_clear(_49);
                                    }
                                    _ => {
                                        rt::unreachable();
                                    }
                                }
                            }
                            3 => {
                            }
                            _ => {
                                rt::unreachable();
                            }
                        }
                    }
                    _53 = _2;
                    _52 = f48_deref(_53);
                    _51 = f49_iter(_52);
                    'b4: {
                        'b5: {
                            {
                                let mut storage = core::mem::MaybeUninit::<T27_Iter>::uninit();
                                _54 = (&raw mut storage).cast::<u8>();
                                _54.cast::<T27_Iter>().write(_51);
                                'b6: {
                                    'l7: loop {
                                        _56 = _54;
                                        _55 = f50_next(_56);
                                        _68 = rt::Enum::variant_of(&_55);
                                        match _68 as u32 {
                                            1 => {
                                                _57 = rt::field::<_, *mut u8>(&_55, 1, 0);
                                                _61 = _57;
                                                _60 = f51_as_ref(_61);
                                                _65 = _60.f0;
                                                _66 = _60.f1;
                                                _58 = dyn2(_66, _65);
                                                _62 = f52_is_nan(_58);
                                                if _62 {
                                                    _59 = 1u64;
                                                } else {
                                                    _59 = f53_to_bits(_58);
                                                }
                                                _64 = _3 ^ _59;
                                                _63 = f54_wrapping_mul(_64, 1099511628211u64);
                                                _3 = _63;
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
                                _65 = _54;
                                _69 = f55_drop(_65);
                            }
                            break 'b4;
                        }
                    }
                } else {
                    break 'b0;
                }
            }
        }
        _1 = _3;
        _65 = _2;
        _69 = f56_drop(_65);
    }
    return _1;
}

/// `boundary::count_cases`
pub unsafe fn f7_count_cases(mut _0: T1_RefSlice) -> u64 {
    let mut _1: u64 = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: T1_RefSlice = rt::zeroed();
    let mut _5: T2_MutDyn = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: T33_closure_1 = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _14: usize = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<u8>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.write(0u8);
        {
            let mut storage = core::mem::MaybeUninit::<T33_closure_1>::uninit();
            _8 = (&raw mut storage).cast::<u8>();
            _14 = _0.f1;
            _12 = _0.f0;
            _4 = T1_RefSlice { f0: _12, f1: _14 };
            _9 = _2;
            _11 = T33_closure_1 { f0: _9 };
            _8.cast::<T33_closure_1>().write(_11);
            _7 = _8;
            _6 = _7;
            _10 = rt::table_for::<T33_closure_1, 2>();
            _5 = f57_from_sized(_6, _10);
            _3 = f2_count_if(_4, _5);
        }
        _1 = _3 as u64;
    }
    return _1;
}

/// `boundary::deposit_cases`
pub unsafe fn f8_deposit_cases(mut _0: T1_RefSlice) -> u64 {
    let mut _1: u64 = rt::zeroed();
    let mut _2: u64 = rt::zeroed();
    let mut _3: T34_Iter = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T11_Option = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: u64 = rt::zeroed();
    let mut _9: u64 = rt::zeroed();
    let mut _10: u8 = rt::zeroed();
    let mut _11: u64 = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _15: u32 = rt::zeroed();
    let mut _16: () = rt::zeroed();
    _2 = f3_deposit(0u64);
    _3 = f58_iter(_0);
    'b0: {
        'b1: {
            {
                let mut storage = core::mem::MaybeUninit::<T34_Iter>::uninit();
                _4 = (&raw mut storage).cast::<u8>();
                _4.cast::<T34_Iter>().write(_3);
                'b2: {
                    'l3: loop {
                        _6 = _4;
                        _5 = f59_next(_6);
                        _15 = rt::Enum::variant_of(&_5);
                        match _15 as u32 {
                            1 => {
                                _7 = rt::field::<_, *mut u8>(&_5, 1, 0);
                                _10 = _7.read();
                                _9 = _10 as u64;
                                _8 = f3_deposit(_9);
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
                _16 = f60_drop(_12);
            }
            break 'b0;
        }
    }
    _11 = f3_deposit(0u64);
    _1 = f61_wrapping_sub(_11, _2);
    return _1;
}

/// `boundary::digit_cases`
pub unsafe fn f9_digit_cases(mut _0: T1_RefSlice) -> u64 {
    let mut _1: u64 = rt::zeroed();
    let mut _2: T36_Result = rt::zeroed();
    let mut _3: T1_RefSlice = rt::zeroed();
    let mut _4: T3_RefStr = rt::zeroed();
    let mut _5: T4_Option = rt::zeroed();
    let mut _6: T35_closure_1 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: u32 = rt::zeroed();
    _9 = _0.f1;
    _7 = _0.f0;
    _3 = T1_RefSlice { f0: _7, f1: _9 };
    _2 = f62_from_utf8(_3);
    _10 = rt::Enum::variant_of(&_2);
    match _10 as u32 {
        0 => {
            _4 = rt::field::<_, T3_RefStr>(&_2, 0, rt::pick(4, 8));
            _5 = f4_first_digit(_4);
            _6 = T35_closure_1 {  };
            _1 = f63_map_or(_5, 10u64, _6);
        }
        1 => {
            _1 = 11u64;
        }
        _ => {
            rt::unreachable();
        }
    }
    return _1;
}

/// `boundary::mask_cases`
pub unsafe fn f10_mask_cases(mut _0: T1_RefSlice) -> u64 {
    let mut _1: u64 = rt::zeroed();
    let mut _2: T6_Result = rt::zeroed();
    let mut _3: u32 = rt::zeroed();
    let mut _4: u64 = rt::zeroed();
    let mut _5: u64 = rt::zeroed();
    let mut _6: T1_RefSlice = rt::zeroed();
    let mut _7: T0_Column = rt::zeroed();
    let mut _8: u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: u32 = rt::zeroed();
    _11 = _0.f1;
    _9 = _0.f0;
    _6 = T1_RefSlice { f0: _9, f1: _11 };
    _5 = f64_number(_6, 0usize);
    _4 = rt::Int::rem(_5, 16u64);
    _3 = rt::exact!(_4, u64, u32);
    _2 = f13_try_from(_3);
    _12 = rt::Enum::variant_of(&_2);
    match _12 as u32 {
        0 => {
            _7 = rt::field::<_, T0_Column>(&_2, 0, 4);
            _8 = f0_mask(_7);
            _1 = _8 as u64;
        }
        1 => {
            _1 = 0u64;
        }
        _ => {
            rt::unreachable();
        }
    }
    return _1;
}

/// `boundary::remaining_cases`
pub unsafe fn f11_remaining_cases(mut _0: T1_RefSlice) -> u64 {
    let mut _1: u64 = rt::zeroed();
    let mut _2: u64 = rt::zeroed();
    let mut _3: T1_RefSlice = rt::zeroed();
    let mut _4: u64 = rt::zeroed();
    let mut _5: T1_RefSlice = rt::zeroed();
    let mut _6: u64 = rt::zeroed();
    let mut _7: T1_RefSlice = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    _10 = _0.f1;
    _8 = _0.f0;
    _3 = T1_RefSlice { f0: _8, f1: _10 };
    _2 = f64_number(_3, 0usize);
    _10 = _0.f1;
    _8 = _0.f0;
    _5 = T1_RefSlice { f0: _8, f1: _10 };
    _4 = f64_number(_5, 8usize);
    _10 = _0.f1;
    _8 = _0.f0;
    _7 = T1_RefSlice { f0: _8, f1: _10 };
    _6 = f64_number(_7, 16usize);
    _1 = f1_remaining(_2, _4, _6);
    return _1;
}

/// `boundary::reverse_cases`
pub unsafe fn f12_reverse_cases(mut _0: T1_RefSlice) -> u64 {
    let mut _1: u64 = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: T39_Vec = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: T1_RefSlice = rt::zeroed();
    let mut _7: () = rt::zeroed();
    let mut _8: T5_MutSlice = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: () = rt::zeroed();
    let mut _12: T34_Iter = rt::zeroed();
    let mut _13: T1_RefSlice = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    let mut _15: T41_closure_1 = rt::zeroed();
    let mut _16: *mut u8 = rt::zeroed();
    let mut _18: usize = rt::zeroed();
    let mut _20: () = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T39_Vec>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _3 = f65_new();
        _2.cast::<T39_Vec>().write(_3);
        _18 = _0.f1;
        _16 = _0.f0;
        _6 = T1_RefSlice { f0: _16, f1: _18 };
        _5 = _2;
        _7 = f66_extend_from_slice(_5, _6);
        _9 = _2;
        _10 = _9;
        _8 = f67_deref_mut(_10);
        _11 = f5_reverse(_8);
        _14 = _2;
        _13 = f68_deref(_14);
        _12 = f58_iter(_13);
        _15 = T41_closure_1 {  };
        _1 = f69_fold(_12, 1u64, _15);
        _16 = _2;
        _20 = f70_drop(_16);
    }
    return _1;
}

/// `boundary::impl-TryFrom-u32-for-Column::try_from`
pub unsafe fn f13_try_from(mut _0: u32) -> T6_Result {
    let mut _1: T6_Result = rt::zeroed();
    let mut _2: bool = rt::zeroed();
    let mut _3: T0_Column = rt::zeroed();
    _2 = _0 < 8u32;
    if _2 {
        _3 = T0_Column { f0: _0 };
        _1 = T6_Result::v0(_3);
    } else {
        _1 = T6_Result::v1(());
    }
    return _1;
}

/// `boundary::impl-From-Column-for-u32::from`
pub unsafe fn f14_from(mut _0: T0_Column) -> u32 {
    let mut _1: u32 = rt::zeroed();
    _1 = _0.f0;
    return _1;
}

/// `clock::after`
pub unsafe fn f15_after(a0: u64, a1: u64) -> u64 {
    rt::no_unwind(|| ::stand_ins::clock::after(a0, a1))
}

/// `clock::since`
pub unsafe fn f16_since(a0: u64, a1: u64) -> u64 {
    rt::no_unwind(|| ::stand_ins::clock::since(a0, a1))
}

/// `core::slice::impl-RefSlice-a-T-3::len<u8>`
pub unsafe fn f17_len(mut _0: T1_RefSlice) -> usize {
    let mut _1: usize = rt::zeroed();
    _1 = _0.f1;
    return _1;
}

/// The method 0 of a `dyn` of the trait `#3021f60df3e50959`
pub unsafe fn dyn0(table: *mut u8, a0: *mut u8, a1: T7_generated_f8fa5e1c5000811a) -> bool {
    match rt::table(table).id {
        4294967295 => rt::no_unwind(|| { let result = (*a0.cast::<&mut dyn FnMut(u8) -> bool>())(a1.f0); result }),
        2 => f71_call_mut(a0, a1),
        _ => rt::abort(),
    }
}

/// `core::num::unsigned::arithmetic::impl-usize::wrapping_add`
pub unsafe fn f18_wrapping_add(mut _0: usize, mut _1: usize) -> usize {
    let mut _2: usize = rt::zeroed();
    _2 = _0.wrapping_add(_1);
    return _2;
}

/// `boundary::TOTAL`
pub static S0_TOTAL: rt::Static<T42_Mutex> = rt::Static::new(unsafe { T42_Mutex { f0: T43_UnsafeCell { f0: T44_RawLock { f0: 0u32, f1: 0u32, f2: core::ptr::without_provenance_mut::<u8>(0usize) } }, f1: T45_UnsafeCell { f0: T46_Vec { f0: T47_Header { f0: core::ptr::without_provenance_mut::<u8>(16usize), f1: 0usize, f2: 0usize }, f1: T16_Global {  } } }, f2: T48_PhantomData {  } } });

/// `std::sync::mutex::impl-Mutex-T::lock<alloc::vec::Vec<u64, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>>`
pub unsafe fn f19_lock(mut _0: *mut u8) -> T8_MutexGuard {
    let mut _1: T8_MutexGuard = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: () = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    _3 = _0;
    _2 = _3;
    _4 = f72_acquire(_2);
    _7 = _0.wrapping_add(rt::pick(12, 16));
    _6 = _7;
    _5 = _6;
    _1 = T8_MutexGuard { f0: _2, f1: _5 };
    return _1;
}

/// `std::sync::mutex::impl-DerefMut-for-MutexGuard-T::deref_mut<alloc::vec::Vec<u64, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>>`
pub unsafe fn f20_deref_mut(mut _0: *mut u8) -> *mut u8 {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    _2 = _0.wrapping_add(rt::pick(4, 8)).cast::<*mut u8>().read();
    _1 = _2;
    return _1;
}

/// `alloc::vec::impl-Vec-T-A::push<u64, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f21_push(mut _0: *mut u8, mut _1: u64) -> () {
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
        _8 = size_of::<u64>();
        _7 = f73_doubled(_4, _8);
        _10 = _0.wrapping_add(rt::pick(12, 24));
        _11 = _2.cast::<*mut u8>().read();
        _9 = f74_grow_to(_10, _11, _4, _7);
        _2.cast::<*mut u8>().write(_9);
        _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().write(_7);
    }
    _13 = _2.cast::<*mut u8>().read();
    _12 = f75_slot(_13, _4);
    _12.cast::<u64>().write(_1);
    _14 = ();
    _15 = rt::Int::add(_4, 1usize);
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_15);
    return ();
}

/// `std::sync::mutex::impl-Deref-for-MutexGuard-T::deref<alloc::vec::Vec<u64, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>>`
pub unsafe fn f22_deref(mut _0: *mut u8) -> *mut u8 {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    _2 = _0.wrapping_add(rt::pick(4, 8)).cast::<*mut u8>().read();
    _1 = _2;
    return _1;
}

/// `alloc::vec::impl-DerefSlice-for-Vec-T-A::deref<u64, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f23_deref(mut _0: *mut u8) -> T10_RefSlice {
    let mut _1: T10_RefSlice = rt::zeroed();
    let mut _2: T10_RefSlice = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T10_RefSlice = rt::zeroed();
    let mut _6: T10_RefSlice = rt::zeroed();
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
    _6 = f76_from_raw_parts(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T10_RefSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T10_RefSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T10_RefSlice { f0: _10, f1: _12 };
    return _1;
}

/// `core::slice::iter::impl-RefSlice-a-T::iter<u64>`
pub unsafe fn f24_iter(mut _0: T10_RefSlice) -> T9_Iter {
    let mut _1: T9_Iter = rt::zeroed();
    let mut _2: T10_RefSlice = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    _5 = _0.f1;
    _3 = _0.f0;
    _2 = T10_RefSlice { f0: _3, f1: _5 };
    _1 = T9_Iter { f0: _2, f1: 0usize };
    return _1;
}

/// `core::slice::iter::impl-Iterator-for-Iter-a-T::next<u64>`
pub unsafe fn f25_next(mut _0: *mut u8) -> T11_Option {
    let mut _1: T11_Option = rt::zeroed();
    let mut _2: T10_RefSlice = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: T11_Option = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    let mut _16: *mut u8 = rt::zeroed();
    _2 = _0.cast::<T10_RefSlice>().read();
    _3 = _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _5 = _2.f1;
    _4 = _3 >= _5;
    if _4 {
        _6 = T11_Option::v0();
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
    _1 = T11_Option::v1(_8);
    return _1;
}

/// `core::num::unsigned::arithmetic::impl-u64::wrapping_add`
pub unsafe fn f26_wrapping_add(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64 = rt::zeroed();
    _2 = _0.wrapping_add(_1);
    return _2;
}

/// `core::slice::iter::Iter::impl-Drop::drop<u64>`
pub unsafe fn f27_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `std::sync::mutex::impl-Drop-for-MutexGuard-T::drop<alloc::vec::Vec<u64, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>>`
pub unsafe fn f28_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: () = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    _1 = _0;
    _3 = _1.cast::<*mut u8>().read();
    _2 = f77_release(_3);
    return ();
}

/// `core::str::chars::impl-RefStr-a::chars`
pub unsafe fn f29_chars(mut _0: T3_RefStr) -> T12_Chars {
    let mut _1: T12_Chars = rt::zeroed();
    let mut _2: T1_RefSlice = rt::zeroed();
    _2 = _0.f0;
    _1 = T12_Chars { f0: _0 };
    return _1;
}

/// `core::iter::iterator::Iterator::find_map<core::str::chars::Chars, impl core::str::chars::impl-Iterator-for-Chars, u32, boundary::first_digit::closure-1, impl boundary::first_digit::closure-1::FnMut, impl core::ops::impl-Drop-for-T<boundary::first_digit::closure-1>>`
pub unsafe fn f30_find_map(mut _0: *mut u8, mut _1: T13_closure_1) -> T4_Option {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _4: T4_Option = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: u32 = rt::zeroed();
    let mut _7: T4_Option = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: T49_generated_f8fa5e1c5000811a = rt::zeroed();
    let mut _10: u32 = rt::zeroed();
    let mut _11: T4_Option = rt::zeroed();
    let mut _12: u32 = rt::zeroed();
    let mut _13: T4_Option = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    let mut _17: u32 = rt::zeroed();
    let mut _18: () = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T13_closure_1>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<T13_closure_1>().write(_1);
        'b0: {
            'l1: loop {
                _5 = _2;
                _8 = _0;
                _7 = f78_next(_8);
                _17 = rt::Enum::variant_of(&_7);
                match _17 as u32 {
                    1 => {
                        _10 = rt::field::<_, u32>(&_7, 1, 4);
                        _6 = _10;
                    }
                    0 => {
                        _11 = T4_Option::v0();
                        _14 = _2;
                        _18 = f79_drop(_14);
                        return _11;
                    }
                    _ => {
                        rt::unreachable();
                    }
                }
                _9 = T49_generated_f8fa5e1c5000811a { f0: _6 };
                _4 = f80_call_mut(_5, _9);
                _17 = rt::Enum::variant_of(&_4);
                match _17 as u32 {
                    1 => {
                        _12 = rt::field::<_, u32>(&_4, 1, 4);
                        _13 = T4_Option::v1(_12);
                        _14 = _2;
                        _18 = f79_drop(_14);
                        return _13;
                    }
                    0 => {
                    }
                    _ => {
                        rt::unreachable();
                    }
                }
            }
        }
    }
    rt::unreachable()
}

/// `core::str::chars::Chars::impl-Drop::drop`
pub unsafe fn f31_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `core::slice::edit::impl-MutSlice-a-T::reverse<u8>`
pub unsafe fn f32_reverse(mut _0: T5_MutSlice) -> () {
    let mut _1: usize = rt::zeroed();
    let mut _2: T1_RefSlice = rt::zeroed();
    let mut _3: T5_MutSlice = rt::zeroed();
    let mut _4: () = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    _7 = _0.f1;
    _5 = _0.f0;
    _2 = T1_RefSlice { f0: _5, f1: _7 };
    _1 = f17_len(_2);
    _7 = _0.f1;
    _5 = _0.f0;
    _3 = T5_MutSlice { f0: _5, f1: _7 };
    _4 = f81_swap_ends(_3, _1);
    return ();
}

/// `alloc::vec::impl-Vec-T::new<alloc::object::BoxDyn<()>>`
pub unsafe fn f33_new() -> T14_Vec {
    let mut _0: T14_Vec = rt::zeroed();
    let mut _1: usize = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T15_Header = rt::zeroed();
    let mut _6: T16_Global = rt::zeroed();
    _1 = f82_dangling_address();
    _4 = core::ptr::without_provenance_mut::<u8>(0usize);
    _3 = _4.with_addr(_1);
    _2 = _3;
    _5 = T15_Header { f0: _2, f1: 0usize, f2: 0usize };
    _6 = T16_Global {  };
    _0 = T14_Vec { f0: _5, f1: _6 };
    return _0;
}

/// `boundary::impl-Step::of`
pub unsafe fn f34_of(mut _0: u8, mut _1: u8) -> T17_Step {
    let mut _2: T17_Step = rt::zeroed();
    let mut _3: u8 = rt::zeroed();
    let mut _4: u8 = rt::zeroed();
    let mut _5: bool = rt::zeroed();
    let mut _6: u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: u8 = rt::zeroed();
    let mut _9: i32 = rt::zeroed();
    let mut _10: i32 = rt::zeroed();
    let mut _11: i32 = rt::zeroed();
    let mut _12: i8 = rt::zeroed();
    let mut _13: i32 = rt::zeroed();
    let mut _14: u8 = rt::zeroed();
    let mut _15: T18_Option = rt::zeroed();
    let mut _16: bool = rt::zeroed();
    _3 = rt::Int::rem(_0, 5u8);
    _4 = _3;
    match _4 as u8 {
        0 => {
            _6 = rt::Int::rem(_1, 2u8);
            _5 = _6 == 0u8;
            _2 = T17_Step::v0(_5);
        }
        1 | 2 => {
            _8 = rt::Int::rem(_1, 7u8);
            _7 = _8 as usize;
            _12 = f83_cast_signed(_1);
            _11 = _12 as i32;
            _14 = rt::Int::rem(_1, 30u8);
            _13 = rt::Int::shl(1i32, _14 as u64);
            _10 = f84_wrapping_mul(_11, _13);
            _9 = rt::Int::shr(_10, 3i32 as u64);
            _2 = T17_Step::v1(_7, _9);
        }
        3 => {
            _16 = _1 > 40u8;
            if _16 {
                _15 = T18_Option::v1(_1);
            } else {
                _15 = T18_Option::v0();
            }
            _2 = T17_Step::v2(_15);
        }
        _ => {
            _2 = T17_Step::v3();
        }
    }
    return _2;
}

/// `core::num::impl-MaybeNan-f64::new`
pub unsafe fn f35_new(mut _0: f64) -> f64 {
    let mut _1: f64 = rt::zeroed();
    _1 = _0 as f64;
    return _1;
}

/// `alloc::boxed::impl-Box-T::new<boundary::Square>`
pub unsafe fn f36_new(mut _0: T19_Square) -> T29_Box {
    let mut _1: T29_Box = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: () = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: T16_Global = rt::zeroed();
    _2 = f85_allocate_one();
    _3 = _2;
    _3.cast::<T19_Square>().write(_0);
    _4 = ();
    _5 = _2;
    _6 = T16_Global {  };
    _1 = T29_Box { f0: _5, f1: _6 };
    return _1;
}

/// `alloc::object::impl-FromSized-Box-T-for-BoxDyn-D::from_sized<boundary::Square, ()>`
pub unsafe fn f37_from_sized(mut _0: T29_Box, mut _1: *mut u8) -> T26_BoxDyn {
    let mut _2: T26_BoxDyn = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    _3 = f86_into_raw_linear(_0);
    _4 = _3;
    _5 = _1;
    _2 = T26_BoxDyn { f0: _4, f1: _5 };
    return _2;
}

/// `alloc::vec::impl-Vec-T-A::push<alloc::object::BoxDyn<()>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f38_push(mut _0: *mut u8, mut _1: T26_BoxDyn) -> () {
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
        _8 = size_of::<T26_BoxDyn>();
        _7 = f73_doubled(_4, _8);
        _10 = _0.wrapping_add(rt::pick(12, 24));
        _11 = _2.cast::<*mut u8>().read();
        _9 = f87_grow_to(_10, _11, _4, _7);
        _2.cast::<*mut u8>().write(_9);
        _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().write(_7);
    }
    _13 = _2.cast::<*mut u8>().read();
    _12 = f88_slot(_13, _4);
    _12.cast::<T26_BoxDyn>().write(_1);
    _14 = ();
    _15 = rt::Int::add(_4, 1usize);
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_15);
    return ();
}

/// `alloc::vec::impl-Vec-T::new<i32>`
pub unsafe fn f39_new() -> T23_Vec {
    let mut _0: T23_Vec = rt::zeroed();
    let mut _1: usize = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T24_Header = rt::zeroed();
    let mut _6: T16_Global = rt::zeroed();
    _1 = f89_dangling_address();
    _4 = core::ptr::without_provenance_mut::<u8>(0usize);
    _3 = _4.with_addr(_1);
    _2 = _3;
    _5 = T24_Header { f0: _2, f1: 0usize, f2: 0usize };
    _6 = T16_Global {  };
    _0 = T23_Vec { f0: _5, f1: _6 };
    return _0;
}

/// `alloc::boxed::impl-Box-T::new<boundary::Boxes>`
pub unsafe fn f40_new(mut _0: T22_Boxes) -> T30_Box {
    let mut _1: T30_Box = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: () = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: T16_Global = rt::zeroed();
    _2 = f90_allocate_one();
    _3 = _2;
    _3.cast::<T22_Boxes>().write(_0);
    _4 = ();
    _5 = _2;
    _6 = T16_Global {  };
    _1 = T30_Box { f0: _5, f1: _6 };
    return _1;
}

/// `alloc::object::impl-FromSized-Box-T-for-BoxDyn-D::from_sized<boundary::Boxes, ()>`
pub unsafe fn f41_from_sized(mut _0: T30_Box, mut _1: *mut u8) -> T26_BoxDyn {
    let mut _2: T26_BoxDyn = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    _3 = f91_into_raw_linear(_0);
    _4 = _3;
    _5 = _1;
    _2 = T26_BoxDyn { f0: _4, f1: _5 };
    return _2;
}

/// `alloc::vec::impl-DerefSliceMut-for-Vec-T-A::deref_mut<alloc::object::BoxDyn<()>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f42_deref_mut(mut _0: *mut u8) -> T31_MutSlice {
    let mut _1: T31_MutSlice = rt::zeroed();
    let mut _2: T31_MutSlice = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T31_MutSlice = rt::zeroed();
    let mut _6: T31_MutSlice = rt::zeroed();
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
    _6 = f92_from_raw_parts_mut(_7, _9);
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

/// `core::slice::impl-MutSlice-a-T::get_mut<alloc::object::BoxDyn<()>, usize, impl core::slice::index::impl-SliceIndex-a-mut-T-for-usize<alloc::object::BoxDyn<()>>>`
pub unsafe fn f43_get_mut(mut _0: T31_MutSlice, mut _1: usize) -> T11_Option {
    let mut _2: T11_Option = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: T31_MutSlice = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    _3 = _1;
    _7 = _0.f1;
    _5 = _0.f0;
    _4 = T31_MutSlice { f0: _5, f1: _7 };
    _2 = f93_get(_3, _4);
    return _2;
}

/// `alloc::object::impl-BoxDyn-D::as_mut<()>`
pub unsafe fn f44_as_mut(mut _0: *mut u8) -> T2_MutDyn {
    let mut _1: T2_MutDyn = rt::zeroed();
    let mut _2: T2_MutDyn = rt::zeroed();
    let mut _3: T2_MutDyn = rt::zeroed();
    let mut _4: T2_MutDyn = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    _5 = _0.cast::<*mut u8>().read();
    _6 = _0.wrapping_add(rt::pick(4, 8)).cast::<*mut u8>().read();
    _4 = f94_from_parts(_5, _6);
    _8 = _4.f1;
    _7 = _4.f0;
    _3 = T2_MutDyn { f0: _7, f1: _8 };
    _8 = _3.f1;
    _7 = _3.f0;
    _2 = T2_MutDyn { f0: _7, f1: _8 };
    _8 = _2.f1;
    _7 = _2.f0;
    _1 = T2_MutDyn { f0: _7, f1: _8 };
    return _1;
}

/// The method 1 of a `dyn` of the trait `#104968d9bf569726`
pub unsafe fn dyn1(table: *mut u8, a0: *mut u8, a1: i32) -> () {
    match rt::table(table).id {
        0 => f95_grow(a0, a1),
        1 => f96_grow(a0, a1),
        _ => rt::abort(),
    }
}

/// `alloc::vec::editing::impl-Vec-T-A::pop<alloc::object::BoxDyn<()>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f45_pop(mut _0: *mut u8) -> T25_Option {
    let mut _1: T25_Option = rt::zeroed();
    let mut _2: bool = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T25_Option = rt::zeroed();
    let mut _6: T26_BoxDyn = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    _4 = _0;
    _3 = f97_len(_4);
    _2 = _3 == 0usize;
    if _2 {
        _5 = T25_Option::v0();
        return _5;
    }
    _7 = _0;
    _6 = f98_remove_last(_7);
    _1 = T25_Option::v1(_6);
    return _1;
}

/// `core::option::Option::impl-Drop::drop<alloc::object::BoxDyn<()>, impl alloc::object::impl-Drop-for-BoxDyn-D<()>>`
pub unsafe fn f46_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _4: u32 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    _4 = <T25_Option as rt::Enum>::variant(_0);
    match _4 as u32 {
        0 => {
            return ();
        }
        1 => {
            _1 = _0;
            _5 = f99_drop(_1);
            return ();
        }
        _ => {
            rt::unreachable();
        }
    }
    rt::unreachable()
}

/// `alloc::vec::editing::impl-Vec-T-A::clear<alloc::object::BoxDyn<()>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl alloc::object::impl-Drop-for-BoxDyn-D<()>>`
pub unsafe fn f47_clear(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: () = rt::zeroed();
    _1 = _0;
    _2 = f100_truncate(_1, 0usize);
    return ();
}

/// `alloc::vec::impl-DerefSlice-for-Vec-T-A::deref<alloc::object::BoxDyn<()>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f48_deref(mut _0: *mut u8) -> T28_RefSlice {
    let mut _1: T28_RefSlice = rt::zeroed();
    let mut _2: T28_RefSlice = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T28_RefSlice = rt::zeroed();
    let mut _6: T28_RefSlice = rt::zeroed();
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
    _6 = f101_from_raw_parts(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T28_RefSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T28_RefSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T28_RefSlice { f0: _10, f1: _12 };
    return _1;
}

/// `core::slice::iter::impl-RefSlice-a-T::iter<alloc::object::BoxDyn<()>>`
pub unsafe fn f49_iter(mut _0: T28_RefSlice) -> T27_Iter {
    let mut _1: T27_Iter = rt::zeroed();
    let mut _2: T28_RefSlice = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    _5 = _0.f1;
    _3 = _0.f0;
    _2 = T28_RefSlice { f0: _3, f1: _5 };
    _1 = T27_Iter { f0: _2, f1: 0usize };
    return _1;
}

/// `core::slice::iter::impl-Iterator-for-Iter-a-T::next<alloc::object::BoxDyn<()>>`
pub unsafe fn f50_next(mut _0: *mut u8) -> T11_Option {
    let mut _1: T11_Option = rt::zeroed();
    let mut _2: T28_RefSlice = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: T11_Option = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    let mut _16: *mut u8 = rt::zeroed();
    _2 = _0.cast::<T28_RefSlice>().read();
    _3 = _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _5 = _2.f1;
    _4 = _3 >= _5;
    if _4 {
        _6 = T11_Option::v0();
        return _6;
    }
    _7 = rt::Int::add(_3, 1usize);
    _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_7);
    _9 = _3;
    _12 = _2.f1;
    _10 = _2.f0;
    _12 = rt::Int::sub(_12, _9);
    _12 = rt::Int::sub(_12, 1usize);
    _16 = _10.cast::<T26_BoxDyn>().wrapping_add(_9).cast::<u8>();
    _8 = _16;
    _1 = T11_Option::v1(_8);
    return _1;
}

/// `alloc::object::impl-BoxDyn-D::as_ref<()>`
pub unsafe fn f51_as_ref(mut _0: *mut u8) -> T32_RefDyn {
    let mut _1: T32_RefDyn = rt::zeroed();
    let mut _2: T32_RefDyn = rt::zeroed();
    let mut _3: T32_RefDyn = rt::zeroed();
    let mut _4: T32_RefDyn = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    _5 = _0.cast::<*mut u8>().read();
    _6 = _0.wrapping_add(rt::pick(4, 8)).cast::<*mut u8>().read();
    _4 = f102_from_parts(_5, _6);
    _3 = _4;
    _2 = _3;
    _1 = _2;
    return _1;
}

/// The method 0 of a `dyn` of the trait `#104968d9bf569726`
pub unsafe fn dyn2(table: *mut u8, a0: *mut u8) -> f64 {
    match rt::table(table).id {
        0 => f103_area(a0),
        1 => f104_area(a0),
        _ => rt::abort(),
    }
}

/// `core::num::impl-MaybeNan-f64-2::is_nan`
pub unsafe fn f52_is_nan(mut _0: f64) -> bool {
    let mut _1: bool = rt::zeroed();
    _1 = _0 != _0;
    return _1;
}

/// `core::num::impl-MaybeNan-f64::to_bits`
pub unsafe fn f53_to_bits(mut _0: f64) -> u64 {
    let mut _1: u64 = rt::zeroed();
    let mut _2: f64 = rt::zeroed();
    _2 = _0;
    _1 = _2.to_bits();
    return _1;
}

/// `core::num::unsigned::arithmetic::impl-u64::wrapping_mul`
pub unsafe fn f54_wrapping_mul(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64 = rt::zeroed();
    _2 = _0.wrapping_mul(_1);
    return _2;
}

/// `core::slice::iter::Iter::impl-Drop::drop<alloc::object::BoxDyn<()>>`
pub unsafe fn f55_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `alloc::vec::impl-Drop-for-Vec-T-A::drop<alloc::object::BoxDyn<()>, alloc::alloc::Global, impl alloc::object::impl-Drop-for-BoxDyn-D<()>, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<alloc::alloc::Global>>`
pub unsafe fn f56_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: T15_Header = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: () = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: T16_Global = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: () = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: T16_Global = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _19: () = rt::zeroed();
    _1 = _0;
    _3 = _1;
    _4 = f100_truncate(_3, 0usize);
    _2 = _1.cast::<T15_Header>().read();
    {
        let mut storage = core::mem::MaybeUninit::<T16_Global>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _6 = _1.wrapping_add(rt::pick(12, 24));
        _7 = _6.cast::<T16_Global>().read();
        _5.cast::<T16_Global>().write(_7);
        _8 = _5;
        _9 = _2.f0;
        _11 = _2.f1;
        _10 = f105_deallocate_in(_8, _9, _11);
        _12 = _1.wrapping_add(rt::pick(12, 24));
        _14 = _5.cast::<T16_Global>().read();
        _12.cast::<T16_Global>().write(_14);
        _13 = ();
    }
    _15 = _0.wrapping_add(rt::pick(12, 24));
    _19 = f106_drop(_15);
    return ();
}

/// `core::object::impl-FromSized-a-mut-T-for-MutDyn-a-D::from_sized<boundary::count_cases::closure-1<non_null>, ()>`
pub unsafe fn f57_from_sized(mut _0: *mut u8, mut _1: *mut u8) -> T2_MutDyn {
    let mut _2: T2_MutDyn = rt::zeroed();
    let mut _3: T2_MutDyn = rt::zeroed();
    let mut _4: T2_MutDyn = rt::zeroed();
    let mut _5: T2_MutDyn = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    _6 = _0;
    _7 = _1;
    _5 = T2_MutDyn { f0: _6, f1: _7 };
    _9 = _5.f1;
    _8 = _5.f0;
    _4 = T2_MutDyn { f0: _8, f1: _9 };
    _9 = _4.f1;
    _8 = _4.f0;
    _3 = T2_MutDyn { f0: _8, f1: _9 };
    _9 = _3.f1;
    _8 = _3.f0;
    _2 = T2_MutDyn { f0: _8, f1: _9 };
    return _2;
}

/// `core::slice::iter::impl-RefSlice-a-T::iter<u8>`
pub unsafe fn f58_iter(mut _0: T1_RefSlice) -> T34_Iter {
    let mut _1: T34_Iter = rt::zeroed();
    let mut _2: T1_RefSlice = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    _5 = _0.f1;
    _3 = _0.f0;
    _2 = T1_RefSlice { f0: _3, f1: _5 };
    _1 = T34_Iter { f0: _2, f1: 0usize };
    return _1;
}

/// `core::slice::iter::impl-Iterator-for-Iter-a-T::next<u8>`
pub unsafe fn f59_next(mut _0: *mut u8) -> T11_Option {
    let mut _1: T11_Option = rt::zeroed();
    let mut _2: T1_RefSlice = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: T11_Option = rt::zeroed();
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
        _6 = T11_Option::v0();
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
    _1 = T11_Option::v1(_8);
    return _1;
}

/// `core::slice::iter::Iter::impl-Drop::drop<u8>`
pub unsafe fn f60_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `core::num::unsigned::arithmetic::impl-u64::wrapping_sub`
pub unsafe fn f61_wrapping_sub(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64 = rt::zeroed();
    _2 = _0.wrapping_sub(_1);
    return _2;
}

/// `core::str::utf8::from_utf8`
pub unsafe fn f62_from_utf8(mut _0: T1_RefSlice) -> T36_Result {
    let mut _1: T36_Result = rt::zeroed();
    let mut _2: usize = rt::zeroed();
    let mut _3: T1_RefSlice = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: T1_RefSlice = rt::zeroed();
    let mut _8: bool = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: u8 = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: T1_RefSlice = rt::zeroed();
    let mut _13: usize = rt::zeroed();
    let mut _14: T50_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _15: T51_Result = rt::zeroed();
    let mut _16: T1_RefSlice = rt::zeroed();
    let mut _17: u32 = rt::zeroed();
    let mut _18: usize = rt::zeroed();
    let mut _19: usize = rt::zeroed();
    let mut _20: T36_Result = rt::zeroed();
    let mut _21: T37_Utf8Error = rt::zeroed();
    let mut _22: usize = rt::zeroed();
    let mut _23: usize = rt::zeroed();
    let mut _24: T3_RefStr = rt::zeroed();
    let mut _25: T1_RefSlice = rt::zeroed();
    let mut _26: *mut u8 = rt::zeroed();
    let mut _28: usize = rt::zeroed();
    let mut _29: u32 = rt::zeroed();
    let mut _32: *mut u8 = rt::zeroed();
    _28 = _0.f1;
    _26 = _0.f0;
    _3 = T1_RefSlice { f0: _26, f1: _28 };
    _2 = f107_skip_valid(_3);
    'b0: {
        'l1: loop {
            _5 = _2;
            _6 = f17_len(_0);
            _4 = _5 < _6;
            if _4 {
                _9 = _2;
                _28 = _0.f1;
                _26 = _0.f0;
                _28 = rt::Int::sub(_28, _9);
                _28 = rt::Int::sub(_28, 1usize);
                _32 = _26.wrapping_add(_9);
                _10 = _32.read();
                _8 = _10 < 128u8;
                if _8 {
                    _28 = _0.f1;
                    _26 = _0.f0;
                    _12 = T1_RefSlice { f0: _26, f1: _28 };
                    _13 = rt::Int::add(_2, 1usize);
                    _11 = f108_skip_ascii(_12, _13);
                    _2 = _11;
                    continue 'l1;
                }
                _14 = f109_split_at(_0, _2);
                _7 = _14.f1;
                _28 = _7.f1;
                _26 = _7.f0;
                _16 = T1_RefSlice { f0: _26, f1: _28 };
                _15 = f110_decode(_16);
                _29 = rt::Enum::variant_of(&_15);
                match _29 as u32 {
                    0 => {
                        _17 = rt::field::<_, u32>(&_15, 0, 4);
                        _18 = f111_len_utf8(_17);
                        _2 = rt::Int::add(_2, _18);
                    }
                    1 => {
                        _19 = rt::field::<_, usize>(&_15, 1, rt::pick(4, 8));
                        _22 = _2;
                        _23 = f17_len(_7);
                        _21 = f112_new(_22, _19, _23);
                        _20 = T36_Result::v1(_21);
                        return _20;
                    }
                    _ => {
                        rt::unreachable();
                    }
                }
            } else {
                break 'b0;
            }
        }
    }
    _28 = _0.f1;
    _26 = _0.f0;
    _25 = T1_RefSlice { f0: _26, f1: _28 };
    _24 = T3_RefStr { f0: _25 };
    _1 = T36_Result::v0(_24);
    return _1;
}

/// `core::option::impl-Option-T-3::map_or<u32, u64, boundary::digit_cases::closure-1, impl core::ops::impl-Drop-for-T<u64>, impl boundary::digit_cases::closure-1::FnOnce, impl core::ops::impl-Drop-for-T<boundary::digit_cases::closure-1>>`
pub unsafe fn f63_map_or(mut _0: T4_Option, mut _1: u64, mut _2: T35_closure_1) -> u64 {
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: u64 = rt::zeroed();
    let mut _6: u32 = rt::zeroed();
    let mut _7: T35_closure_1 = rt::zeroed();
    let mut _8: T49_generated_f8fa5e1c5000811a = rt::zeroed();
    let mut _9: bool = rt::zeroed();
    let mut _10: bool = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _14: u32 = rt::zeroed();
    let mut _15: () = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<u64>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T35_closure_1>::uninit();
            _4 = (&raw mut storage).cast::<u8>();
            _9 = false;
            _10 = false;
            _3.cast::<u64>().write(_1);
            _10 = true;
            _4.cast::<T35_closure_1>().write(_2);
            _9 = true;
            _14 = rt::Enum::variant_of(&_0);
            match _14 as u32 {
                1 => {
                    _6 = rt::field::<_, u32>(&_0, 1, 4);
                    _7 = _4.cast::<T35_closure_1>().read();
                    _9 = false;
                    _8 = T49_generated_f8fa5e1c5000811a { f0: _6 };
                    _5 = f113_call_once(_7, _8);
                }
                0 => {
                    _5 = _3.cast::<u64>().read();
                    _10 = false;
                }
                _ => {
                    rt::unreachable();
                }
            }
            if _9 {
                _11 = _4;
                _15 = f114_drop(_11);
            }
            _9 = false;
            if _10 {
                _11 = _3;
                _15 = f115_drop(_11);
            }
            _10 = false;
            return _5;
        }
    }
    rt::unreachable()
}

/// `boundary::number`
pub unsafe fn f64_number(mut _0: T1_RefSlice, mut _1: usize) -> u64 {
    let mut _2: u64 = rt::zeroed();
    let mut _3: u64 = rt::zeroed();
    let mut _4: T52_Take = rt::zeroed();
    let mut _5: T53_Skip = rt::zeroed();
    let mut _6: T34_Iter = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: T11_Option = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: u64 = rt::zeroed();
    let mut _12: u64 = rt::zeroed();
    let mut _13: u8 = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    let mut _17: u32 = rt::zeroed();
    let mut _18: () = rt::zeroed();
    _3 = 0u64;
    _6 = f58_iter(_0);
    _5 = f116_skip(_6, _1);
    _4 = f117_take(_5, 8usize);
    'b0: {
        'b1: {
            {
                let mut storage = core::mem::MaybeUninit::<T52_Take>::uninit();
                _7 = (&raw mut storage).cast::<u8>();
                _7.cast::<T52_Take>().write(_4);
                'b2: {
                    'l3: loop {
                        _9 = _7;
                        _8 = f118_next(_9);
                        _17 = rt::Enum::variant_of(&_8);
                        match _17 as u32 {
                            1 => {
                                _10 = rt::field::<_, *mut u8>(&_8, 1, 0);
                                _11 = f54_wrapping_mul(_3, 256u64);
                                _13 = _10.read();
                                _12 = _13 as u64;
                                _3 = _11 | _12;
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
                _14 = _7;
                _18 = f119_drop(_14);
            }
            break 'b0;
        }
    }
    _2 = _3;
    return _2;
}

/// `alloc::vec::impl-Vec-T::new<u8>`
pub unsafe fn f65_new() -> T39_Vec {
    let mut _0: T39_Vec = rt::zeroed();
    let mut _1: usize = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T40_Header = rt::zeroed();
    let mut _6: T16_Global = rt::zeroed();
    _1 = f120_dangling_address();
    _4 = core::ptr::without_provenance_mut::<u8>(0usize);
    _3 = _4.with_addr(_1);
    _2 = _3;
    _5 = T40_Header { f0: _2, f1: 0usize, f2: 0usize };
    _6 = T16_Global {  };
    _0 = T39_Vec { f0: _5, f1: _6 };
    return _0;
}

/// `alloc::vec::editing::impl-Vec-T-A::extend_from_slice<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::clone::impl-Clone-for-T<u8>>`
pub unsafe fn f66_extend_from_slice(mut _0: *mut u8, mut _1: T1_RefSlice) -> () {
    let mut _2: bool = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T54_closure_1 = rt::zeroed();
    let mut _6: () = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: T1_RefSlice = rt::zeroed();
    let mut _10: () = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _13: usize = rt::zeroed();
    _2 = f121_clones_in_bulk();
    if _2 {
        _5 = T54_closure_1 { f0: _1 };
        _4 = _0;
        _6 = f122_replace_with(_4, _5);
    } else {
        _13 = _1.f1;
        _11 = _1.f0;
        _9 = T1_RefSlice { f0: _11, f1: _13 };
        _8 = _0;
        _10 = f123_append_clones(_8, _9);
    }
    return ();
}

/// `alloc::vec::impl-DerefSliceMut-for-Vec-T-A::deref_mut<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f67_deref_mut(mut _0: *mut u8) -> T5_MutSlice {
    let mut _1: T5_MutSlice = rt::zeroed();
    let mut _2: T5_MutSlice = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T5_MutSlice = rt::zeroed();
    let mut _6: T5_MutSlice = rt::zeroed();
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
    _6 = f124_from_raw_parts_mut(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T5_MutSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T5_MutSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T5_MutSlice { f0: _10, f1: _12 };
    return _1;
}

/// `alloc::vec::impl-DerefSlice-for-Vec-T-A::deref<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f68_deref(mut _0: *mut u8) -> T1_RefSlice {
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
    _6 = f125_from_raw_parts(_7, _9);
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

/// `core::iter::iterator::Iterator::fold<core::slice::iter::Iter<u8>, impl core::slice::iter::impl-Iterator-for-Iter-a-T<u8>, u64, boundary::reverse_cases::closure-1, impl core::slice::iter::Iter::impl-Drop<u8>, impl boundary::reverse_cases::closure-1::FnMut, impl core::ops::impl-Drop-for-T<boundary::reverse_cases::closure-1>>`
pub unsafe fn f69_fold(mut _0: T34_Iter, mut _1: u64, mut _2: T41_closure_1) -> u64 {
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: u64 = rt::zeroed();
    let mut _6: u64 = rt::zeroed();
    let mut _7: T11_Option = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: u64 = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: T55_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _16: u32 = rt::zeroed();
    let mut _17: () = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T34_Iter>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T41_closure_1>::uninit();
            _4 = (&raw mut storage).cast::<u8>();
            _3.cast::<T34_Iter>().write(_0);
            _4.cast::<T41_closure_1>().write(_2);
            _6 = _1;
            'b0: {
                'l1: loop {
                    'b2: {
                        'b3: {
                            _8 = _3;
                            _7 = f59_next(_8);
                            _16 = rt::Enum::variant_of(&_7);
                            match _16 as u32 {
                                1 => {
                                }
                                _ => {
                                    break 'b3;
                                }
                            }
                            _9 = rt::field::<_, *mut u8>(&_7, 1, 0);
                            _11 = _4;
                            _12 = T55_generated_5515cc7a453fbe40 { f0: _6, f1: _9 };
                            _10 = f126_call_mut(_11, _12);
                            _6 = _10;
                            break 'b2;
                        }
                        break 'b0;
                    }
                }
            }
            _5 = _6;
            _13 = _4;
            _17 = f127_drop(_13);
            _13 = _3;
            _17 = f60_drop(_13);
            return _5;
        }
    }
    rt::unreachable()
}

/// `alloc::vec::impl-Drop-for-Vec-T-A::drop<u8, alloc::alloc::Global, impl core::ops::impl-Drop-for-T<u8>, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<alloc::alloc::Global>>`
pub unsafe fn f70_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: T40_Header = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: () = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: T16_Global = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: () = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: T16_Global = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _19: () = rt::zeroed();
    _1 = _0;
    _3 = _1;
    _4 = f128_truncate(_3, 0usize);
    _2 = _1.cast::<T40_Header>().read();
    {
        let mut storage = core::mem::MaybeUninit::<T16_Global>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _6 = _1.wrapping_add(rt::pick(12, 24));
        _7 = _6.cast::<T16_Global>().read();
        _5.cast::<T16_Global>().write(_7);
        _8 = _5;
        _9 = _2.f0;
        _11 = _2.f1;
        _10 = f129_deallocate_in(_8, _9, _11);
        _12 = _1.wrapping_add(rt::pick(12, 24));
        _14 = _5.cast::<T16_Global>().read();
        _12.cast::<T16_Global>().write(_14);
        _13 = ();
    }
    _15 = _0.wrapping_add(rt::pick(12, 24));
    _19 = f106_drop(_15);
    return ();
}

/// `boundary::count_cases::closure-1::FnMut::call_mut`
pub unsafe fn f71_call_mut(mut _0: *mut u8, mut _1: T7_generated_f8fa5e1c5000811a) -> bool {
    let mut _2: u8 = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    _2 = _1.f0;
    _6 = _0.cast::<*mut u8>().read();
    _5 = _6.read();
    _4 = _2 > _5;
    _6 = _0.cast::<*mut u8>().read();
    _6.write(_2);
    _3 = _4;
    return _3;
}

/// `os::lock::acquire`
pub unsafe fn f72_acquire(mut _0: *mut u8) -> () {
    let mut _1: bool = rt::zeroed();
    let mut _2: bool = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: () = rt::zeroed();
    _3 = _0;
    _2 = f130_try_lock(_3);
    _1 = !_2;
    if _1 {
        _4 = f131_contend(_0, 16usize);
    }
    return ();
}

/// `alloc::vec::buffer::doubled`
pub unsafe fn f73_doubled(mut _0: usize, mut _1: usize) -> usize {
    let mut _2: usize = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    _3 = rt::Int::mul(2usize, _0);
    _4 = f132_least_capacity(_1);
    _2 = f133_max(_3, _4);
    return _2;
}

/// `alloc::vec::buffer::grow_to<u64, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f74_grow_to(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> *mut u8 {
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: T16_Global = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: T16_Global = rt::zeroed();
    _5 = size_of::<u64>();
    _6 = align_of::<u64>();
    {
        let mut storage = core::mem::MaybeUninit::<T16_Global>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        _9 = _0;
        _10 = _9.cast::<T16_Global>().read();
        _7.cast::<T16_Global>().write(_10);
        _11 = _7;
        _12 = _1;
        _8 = f134_resize_or_abort(_11, _12, _2, _3, _5, _6);
        _14 = _7.cast::<T16_Global>().read();
        _0.cast::<T16_Global>().write(_14);
        _13 = ();
        _4 = _8;
    }
    return _4;
}

/// `alloc::vec::slot<u64>`
pub unsafe fn f75_slot(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<u64>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _2 = _3.with_addr(_4);
    return _2;
}

/// `core::slice::from_raw_parts<u64>`
pub unsafe fn f76_from_raw_parts(mut _0: *mut u8, mut _1: usize) -> T10_RefSlice {
    let mut _2: T10_RefSlice = rt::zeroed();
    let mut _3: T10_RefSlice = rt::zeroed();
    let mut _4: T10_RefSlice = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    _5 = _0;
    _4 = T10_RefSlice { f0: _5, f1: _1 };
    _8 = _4.f1;
    _6 = _4.f0;
    _3 = T10_RefSlice { f0: _6, f1: _8 };
    _8 = _3.f1;
    _6 = _3.f0;
    _2 = T10_RefSlice { f0: _6, f1: _8 };
    return _2;
}

/// `os::lock::release`
pub unsafe fn f77_release(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: () = rt::zeroed();
    _1 = _0;
    _2 = f135_give(_1);
    return ();
}

/// `core::str::chars::impl-Iterator-for-Chars::next`
pub unsafe fn f78_next(mut _0: *mut u8) -> T4_Option {
    let mut _1: T4_Option = rt::zeroed();
    let mut _2: u32 = rt::zeroed();
    let mut _3: T3_RefStr = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: T3_RefStr = rt::zeroed();
    let mut _6: T4_Option = rt::zeroed();
    let mut _7: T56_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _8: T3_RefStr = rt::zeroed();
    let mut _9: T3_RefStr = rt::zeroed();
    _5 = _0.cast::<T3_RefStr>().read();
    _4 = f136_is_empty(_5);
    if _4 {
        _6 = T4_Option::v0();
        return _6;
    }
    _8 = _0.cast::<T3_RefStr>().read();
    _7 = f137_first_and_rest(_8);
    _2 = _7.f0;
    _3 = _7.f1;
    _9 = _3;
    _0.cast::<T3_RefStr>().write(_9);
    _1 = T4_Option::v1(_2);
    return _1;
}

/// `core::ops::impl-Drop-for-T::drop<boundary::first_digit::closure-1>`
pub unsafe fn f79_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `boundary::first_digit::closure-1::FnMut::call_mut`
pub unsafe fn f80_call_mut(mut _0: *mut u8, mut _1: T49_generated_f8fa5e1c5000811a) -> T4_Option {
    let mut _2: u32 = rt::zeroed();
    let mut _3: T4_Option = rt::zeroed();
    _2 = _1.f0;
    _3 = f138_to_digit(_2, 10u32);
    return _3;
}

/// `core::slice::edit::impl-MutSlice-a-T::swap_ends<u8>`
pub unsafe fn f81_swap_ends(mut _0: T5_MutSlice, mut _1: usize) -> () {
    let mut _2: usize = rt::zeroed();
    let mut _3: T5_MutSlice = rt::zeroed();
    let mut _4: T5_MutSlice = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: T57_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _8: T5_MutSlice = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: bool = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _14: usize = rt::zeroed();
    let mut _15: usize = rt::zeroed();
    let mut _16: () = rt::zeroed();
    let mut _17: *mut u8 = rt::zeroed();
    let mut _19: usize = rt::zeroed();
    let mut _23: *mut u8 = rt::zeroed();
    _2 = rt::Int::div(_1, 2usize);
    _9 = rt::Int::sub(_1, _2);
    _19 = _0.f1;
    _17 = _0.f0;
    _8 = T5_MutSlice { f0: _17, f1: _19 };
    _6 = f139_split_at_mut(_8, _9);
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
                _23 = _17.wrapping_add(_12);
                _11 = _23;
                _15 = rt::Int::sub(_2, 1usize);
                _14 = rt::Int::sub(_15, _5);
                _19 = _4.f1;
                _17 = _4.f0;
                _19 = rt::Int::sub(_19, _14);
                _19 = rt::Int::sub(_19, 1usize);
                _23 = _17.wrapping_add(_14);
                _13 = _23;
                _16 = f140_swap(_11, _13);
                _5 = rt::Int::add(_5, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `alloc::vec::buffer::dangling_address<alloc::object::BoxDyn<()>>`
pub unsafe fn f82_dangling_address() -> usize {
    let mut _0: usize = rt::zeroed();
    let mut _1: usize = rt::zeroed();
    let mut _2: bool = rt::zeroed();
    _1 = align_of::<T26_BoxDyn>();
    _2 = _1 < 16usize;
    if _2 {
        _0 = 16usize;
    } else {
        _0 = _1;
    }
    return _0;
}

/// `core::num::unsigned::mixed::impl-u8::cast_signed`
pub unsafe fn f83_cast_signed(mut _0: u8) -> i8 {
    let mut _1: i8 = rt::zeroed();
    _1 = _0 as i8;
    return _1;
}

/// `core::num::signed::arithmetic::impl-i32::wrapping_mul`
pub unsafe fn f84_wrapping_mul(mut _0: i32, mut _1: i32) -> i32 {
    let mut _2: i32 = rt::zeroed();
    _2 = _0.wrapping_mul(_1);
    return _2;
}

/// `alloc::alloc::allocate_one<boundary::Square>`
pub unsafe fn f85_allocate_one() -> *mut u8 {
    let mut _0: *mut u8 = rt::zeroed();
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: usize = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    _2 = size_of::<T19_Square>();
    _3 = align_of::<T19_Square>();
    _1 = f141_allocate_bytes(_2, _3);
    _0 = _1;
    return _0;
}

/// `alloc::boxed::impl-Box-T::into_raw_linear<boundary::Square>`
pub unsafe fn f86_into_raw_linear(mut _0: T29_Box) -> *mut u8 {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: () = rt::zeroed();
    _2 = _0.f0;
    _3 = ();
    _1 = _2;
    return _1;
}

/// `alloc::vec::buffer::grow_to<alloc::object::BoxDyn<()>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f87_grow_to(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> *mut u8 {
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: T16_Global = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: T16_Global = rt::zeroed();
    _5 = size_of::<T26_BoxDyn>();
    _6 = align_of::<T26_BoxDyn>();
    {
        let mut storage = core::mem::MaybeUninit::<T16_Global>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        _9 = _0;
        _10 = _9.cast::<T16_Global>().read();
        _7.cast::<T16_Global>().write(_10);
        _11 = _7;
        _12 = _1;
        _8 = f134_resize_or_abort(_11, _12, _2, _3, _5, _6);
        _14 = _7.cast::<T16_Global>().read();
        _0.cast::<T16_Global>().write(_14);
        _13 = ();
        _4 = _8;
    }
    return _4;
}

/// `alloc::vec::slot<alloc::object::BoxDyn<()>>`
pub unsafe fn f88_slot(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T26_BoxDyn>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _2 = _3.with_addr(_4);
    return _2;
}

/// `alloc::vec::buffer::dangling_address<i32>`
pub unsafe fn f89_dangling_address() -> usize {
    let mut _0: usize = rt::zeroed();
    let mut _1: usize = rt::zeroed();
    let mut _2: bool = rt::zeroed();
    _1 = align_of::<i32>();
    _2 = _1 < 16usize;
    if _2 {
        _0 = 16usize;
    } else {
        _0 = _1;
    }
    return _0;
}

/// `alloc::alloc::allocate_one<boundary::Boxes>`
pub unsafe fn f90_allocate_one() -> *mut u8 {
    let mut _0: *mut u8 = rt::zeroed();
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: usize = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    _2 = size_of::<T22_Boxes>();
    _3 = align_of::<T22_Boxes>();
    _1 = f141_allocate_bytes(_2, _3);
    _0 = _1;
    return _0;
}

/// `alloc::boxed::impl-Box-T::into_raw_linear<boundary::Boxes>`
pub unsafe fn f91_into_raw_linear(mut _0: T30_Box) -> *mut u8 {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: () = rt::zeroed();
    _2 = _0.f0;
    _3 = ();
    _1 = _2;
    return _1;
}

/// `core::slice::from_raw_parts_mut<alloc::object::BoxDyn<()>>`
pub unsafe fn f92_from_raw_parts_mut(mut _0: *mut u8, mut _1: usize) -> T31_MutSlice {
    let mut _2: T31_MutSlice = rt::zeroed();
    let mut _3: T31_MutSlice = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T31_MutSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    _4 = size_of::<[T26_BoxDyn; 0]>();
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

/// `core::slice::index::impl-SliceIndex-a-mut-T-for-usize::get<alloc::object::BoxDyn<()>>`
pub unsafe fn f93_get(mut _0: usize, mut _1: T31_MutSlice) -> T11_Option {
    let mut _2: T11_Option = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T28_RefSlice = rt::zeroed();
    let mut _6: T11_Option = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: T31_MutSlice = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    _11 = _1.f1;
    _9 = _1.f0;
    _5 = T28_RefSlice { f0: _9, f1: _11 };
    _4 = f142_len(_5);
    _3 = _0 >= _4;
    if _3 {
        _6 = T11_Option::v0();
        return _6;
    }
    _11 = _1.f1;
    _9 = _1.f0;
    _8 = T31_MutSlice { f0: _9, f1: _11 };
    _7 = f143_index_mut(_8, _0);
    _2 = T11_Option::v1(_7);
    return _2;
}

/// `core::object::impl-MutDyn-a-D::from_parts<()>`
pub unsafe fn f94_from_parts(mut _0: *mut u8, mut _1: *mut u8) -> T2_MutDyn {
    let mut _2: T2_MutDyn = rt::zeroed();
    let mut _3: T2_MutDyn = rt::zeroed();
    let mut _4: T2_MutDyn = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    _4 = T2_MutDyn { f0: _0, f1: _1 };
    _6 = _4.f1;
    _5 = _4.f0;
    _3 = T2_MutDyn { f0: _5, f1: _6 };
    _6 = _3.f1;
    _5 = _3.f0;
    _2 = T2_MutDyn { f0: _5, f1: _6 };
    return _2;
}

/// `boundary::impl-Shape-for-Square::grow`
pub unsafe fn f95_grow(mut _0: *mut u8, mut _1: i32) -> () {
    let mut _2: f64 = rt::zeroed();
    let mut _3: f64 = rt::zeroed();
    let mut _4: f64 = rt::zeroed();
    let mut _5: f64 = rt::zeroed();
    _3 = _0.cast::<f64>().read();
    _5 = _1 as f64;
    _4 = f35_new(_5);
    _2 = _3 + _4;
    _0.cast::<f64>().write(_2);
    return ();
}

/// `boundary::impl-Shape-for-Boxes::grow`
pub unsafe fn f96_grow(mut _0: *mut u8, mut _1: i32) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: () = rt::zeroed();
    let mut _5: i32 = rt::zeroed();
    let mut _6: bool = rt::zeroed();
    let mut _7: T11_Option = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: T58_closure_1 = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: T20_Option = rt::zeroed();
    let mut _12: T21_Box = rt::zeroed();
    let mut _13: i32 = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    let mut _18: () = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<i32>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<i32>().write(_1);
        _3 = _0;
        _5 = _2.cast::<i32>().read();
        _4 = f144_push(_3, _5);
        _8 = _0.wrapping_add(rt::pick(12, 24));
        _7 = f145_as_ref(_8);
        _10 = _2;
        _9 = T58_closure_1 { f0: _10 };
        _6 = f146_is_none_or(_7, _9);
        if _6 {
            _13 = _2.cast::<i32>().read();
            _12 = f147_new(_13);
            _11 = T20_Option::v1(_12);
            _14 = _0.wrapping_add(rt::pick(12, 24));
            _18 = f148_drop(_14);
            _14.cast::<T20_Option>().write(_11);
        }
        return ();
    }
    rt::unreachable()
}

/// `alloc::vec::impl-Vec-T-A-2::len<alloc::object::BoxDyn<()>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f97_len(mut _0: *mut u8) -> usize {
    let mut _1: usize = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    _3 = _0;
    _2 = _3;
    _1 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    return _1;
}

/// `alloc::vec::impl-Vec-T-A::remove_last<alloc::object::BoxDyn<()>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f98_remove_last(mut _0: *mut u8) -> T26_BoxDyn {
    let mut _1: T26_BoxDyn = rt::zeroed();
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
    _7 = f88_slot(_8, _9);
    _6 = _7;
    _1 = _6.cast::<T26_BoxDyn>().read();
    return _1;
}

/// `alloc::object::impl-Drop-for-BoxDyn-D::drop<()>`
pub unsafe fn f99_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: () = rt::zeroed();
    let mut _5: () = rt::zeroed();
    _1 = _0;
    _2 = _1.cast::<*mut u8>().read();
    _3 = _1.wrapping_add(rt::pick(4, 8)).cast::<*mut u8>().read();
    _4 = dyn3(_3, _2);
    _5 = f149_free(_2, _3);
    return ();
}

/// `alloc::vec::impl-Vec-T-A-2::truncate<alloc::object::BoxDyn<()>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl alloc::object::impl-Drop-for-BoxDyn-D<()>>`
pub unsafe fn f100_truncate(mut _0: *mut u8, mut _1: usize) -> () {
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
    _3 = f150_drops_nothing();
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
                _12 = f88_slot(_5, _6);
                _14 = _12;
                _13 = f99_drop(_14);
                _6 = rt::Int::add(_6, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `core::slice::from_raw_parts<alloc::object::BoxDyn<()>>`
pub unsafe fn f101_from_raw_parts(mut _0: *mut u8, mut _1: usize) -> T28_RefSlice {
    let mut _2: T28_RefSlice = rt::zeroed();
    let mut _3: T28_RefSlice = rt::zeroed();
    let mut _4: T28_RefSlice = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    _5 = _0;
    _4 = T28_RefSlice { f0: _5, f1: _1 };
    _8 = _4.f1;
    _6 = _4.f0;
    _3 = T28_RefSlice { f0: _6, f1: _8 };
    _8 = _3.f1;
    _6 = _3.f0;
    _2 = T28_RefSlice { f0: _6, f1: _8 };
    return _2;
}

/// `core::object::impl-RefDyn-a-D::from_parts<()>`
pub unsafe fn f102_from_parts(mut _0: *mut u8, mut _1: *mut u8) -> T32_RefDyn {
    let mut _2: T32_RefDyn = rt::zeroed();
    let mut _3: T32_RefDyn = rt::zeroed();
    let mut _4: T32_RefDyn = rt::zeroed();
    _4 = T32_RefDyn { f0: _0, f1: _1 };
    _3 = _4;
    _2 = _3;
    return _2;
}

/// `boundary::impl-Shape-for-Square::area`
pub unsafe fn f103_area(mut _0: *mut u8) -> f64 {
    let mut _1: f64 = rt::zeroed();
    let mut _2: f64 = rt::zeroed();
    let mut _3: f64 = rt::zeroed();
    _2 = _0.cast::<f64>().read();
    _3 = _0.cast::<f64>().read();
    _1 = _2 * _3;
    return _1;
}

/// `boundary::impl-Shape-for-Boxes::area`
pub unsafe fn f104_area(mut _0: *mut u8) -> f64 {
    let mut _1: f64 = rt::zeroed();
    let mut _2: i32 = rt::zeroed();
    let mut _3: i32 = rt::zeroed();
    let mut _4: T60_Iter = rt::zeroed();
    let mut _5: T61_RefSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: T59_closure_1 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: f64 = rt::zeroed();
    let mut _13: f64 = rt::zeroed();
    let mut _14: f64 = rt::zeroed();
    let mut _15: f64 = rt::zeroed();
    let mut _19: u32 = rt::zeroed();
    _6 = _0;
    _5 = f151_deref(_6);
    _4 = f152_iter(_5);
    _7 = T59_closure_1 {  };
    _2 = f153_fold(_4, 0i32, _7);
    _8 = _0.wrapping_add(rt::pick(12, 24));
    _19 = <T20_Option as rt::Enum>::variant(_8);
    match _19 as u32 {
        1 => {
            _9 = _8;
            _11 = _9;
            _10 = f154_deref(_11);
            _3 = _10.cast::<i32>().read();
        }
        0 => {
            _3 = (-1i32);
        }
        _ => {
            rt::unreachable();
        }
    }
    _13 = _2 as f64;
    _12 = f35_new(_13);
    _15 = _3 as f64;
    _14 = f35_new(_15);
    _1 = _12 / _14;
    return _1;
}

/// `alloc::vec::buffer::deallocate_in<alloc::object::BoxDyn<()>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f105_deallocate_in(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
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
    _5 = size_of::<T26_BoxDyn>();
    _3 = rt::Int::mul(_2, _5);
    _6 = _1;
    _7 = align_of::<T26_BoxDyn>();
    _8 = f155_deallocate(_0, _6, _3, _7);
    return ();
}

/// `core::ops::impl-Drop-for-T::drop<alloc::alloc::Global>`
pub unsafe fn f106_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `core::str::utf8::automaton::skip_valid`
pub unsafe fn f107_skip_valid(mut _0: T1_RefSlice) -> usize {
    let mut _1: usize = rt::zeroed();
    let mut _2: usize = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: u64 = rt::zeroed();
    let mut _6: T62_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: T63_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    let mut _11: T1_RefSlice = rt::zeroed();
    let mut _12: bool = rt::zeroed();
    let mut _13: usize = rt::zeroed();
    let mut _14: usize = rt::zeroed();
    let mut _15: u64 = rt::zeroed();
    let mut _16: bool = rt::zeroed();
    let mut _17: bool = rt::zeroed();
    let mut _18: bool = rt::zeroed();
    let mut _19: usize = rt::zeroed();
    let mut _20: T1_RefSlice = rt::zeroed();
    let mut _21: usize = rt::zeroed();
    let mut _22: usize = rt::zeroed();
    let mut _23: u64 = rt::zeroed();
    let mut _24: bool = rt::zeroed();
    let mut _25: bool = rt::zeroed();
    let mut _26: bool = rt::zeroed();
    let mut _27: usize = rt::zeroed();
    let mut _28: u64 = rt::zeroed();
    let mut _29: T1_RefSlice = rt::zeroed();
    let mut _30: usize = rt::zeroed();
    let mut _31: bool = rt::zeroed();
    let mut _32: usize = rt::zeroed();
    let mut _33: usize = rt::zeroed();
    let mut _34: T63_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _35: bool = rt::zeroed();
    let mut _36: u64 = rt::zeroed();
    let mut _37: usize = rt::zeroed();
    let mut _38: usize = rt::zeroed();
    let mut _39: u64 = rt::zeroed();
    let mut _40: u64 = rt::zeroed();
    let mut _41: u8 = rt::zeroed();
    let mut _42: bool = rt::zeroed();
    let mut _43: u64 = rt::zeroed();
    let mut _44: u64 = rt::zeroed();
    let mut _45: u64 = rt::zeroed();
    let mut _46: bool = rt::zeroed();
    let mut _47: u64 = rt::zeroed();
    let mut _48: T1_RefSlice = rt::zeroed();
    let mut _49: *mut u8 = rt::zeroed();
    let mut _51: usize = rt::zeroed();
    let mut _55: *mut u8 = rt::zeroed();
    _7 = f17_len(_0);
    _8 = f156_ROWS();
    _6 = T62_generated_5515cc7a453fbe40 { f0: _7, f1: _8 };
    _2 = _6.f0;
    _3 = _6.f1;
    _51 = _0.f1;
    _49 = _0.f0;
    _11 = T1_RefSlice { f0: _49, f1: _51 };
    _10 = f157_ascii_start(_11);
    _9 = T63_generated_5515cc7a453fbe40 { f0: _10, f1: 6u64 };
    _4 = _9.f0;
    _5 = _9.f1;
    'b0: {
        'l1: loop {
            _12 = _4 < _2;
            if _12 {
                'b2: {
                    'l3: loop {
                        'b4: {
                            'b5: {
                                _19 = rt::Int::sub(_2, _4);
                                _16 = _19 >= 16usize;
                                if _16 {
                                } else {
                                    break 'b5;
                                }
                                _51 = _0.f1;
                                _49 = _0.f0;
                                _20 = T1_RefSlice { f0: _49, f1: _51 };
                                _22 = _4;
                                _21 = rt::Int::add(_22, 16usize);
                                _17 = f158_is_ascii_block(_20, _21);
                                if _17 {
                                } else {
                                    break 'b5;
                                }
                                _23 = _5;
                                _18 = _23 == 6u64;
                                if _18 {
                                } else {
                                    break 'b5;
                                }
                                _4 = rt::Int::add(_4, 16usize);
                                break 'b4;
                            }
                            break 'b2;
                        }
                    }
                }
                'b6: {
                    'b7: {
                        _27 = rt::Int::sub(_2, _4);
                        _24 = _27 < 16usize;
                        if _24 {
                        } else {
                            break 'b7;
                        }
                        _28 = _5;
                        _25 = _28 == 6u64;
                        if _25 {
                        } else {
                            break 'b7;
                        }
                        _51 = _0.f1;
                        _49 = _0.f0;
                        _29 = T1_RefSlice { f0: _49, f1: _51 };
                        _26 = f159_is_ascii_tail(_29, _4);
                        if _26 {
                        } else {
                            break 'b7;
                        }
                        _30 = _2;
                        return _30;
                    }
                }
                _32 = rt::Int::sub(_2, _4);
                _31 = _32 < 16usize;
                if _31 {
                    _13 = _2;
                } else {
                    _33 = _4;
                    _13 = rt::Int::add(_33, 16usize);
                }
                _34 = T63_generated_5515cc7a453fbe40 { f0: _4, f1: _5 };
                _14 = _34.f0;
                _15 = _34.f1;
                'b8: {
                    'l9: loop {
                        _35 = _14 < _13;
                        if _35 {
                            _38 = _14;
                            _51 = _0.f1;
                            _49 = _0.f0;
                            _51 = rt::Int::sub(_51, _38);
                            _51 = rt::Int::sub(_51, 1usize);
                            _55 = _49.wrapping_add(_38);
                            _41 = _55.read();
                            _37 = _41 as usize;
                            _55 = _3.cast::<u64>().wrapping_add(_37).cast::<u8>();
                            _36 = _55.cast::<u64>().read();
                            _40 = _15;
                            _39 = _40 & 63u64;
                            _15 = rt::Int::shr(_36, _39 as u64);
                            _14 = rt::Int::add(_14, 1usize);
                        } else {
                            break 'b8;
                        }
                    }
                }
                _44 = _15;
                _43 = _44 & 63u64;
                _42 = _43 == 0u64;
                if _42 {
                    break 'b0;
                }
                _4 = _13;
                _45 = _15;
                _5 = _45 & 63u64;
            } else {
                break 'b0;
            }
        }
    }
    _47 = _5;
    _46 = _47 == 6u64;
    if _46 {
        _1 = _4;
    } else {
        _51 = _0.f1;
        _49 = _0.f0;
        _48 = T1_RefSlice { f0: _49, f1: _51 };
        _1 = f160_last_start(_48, _4);
    }
    return _1;
}

/// `core::str::scanning::skip_ascii`
pub unsafe fn f108_skip_ascii(mut _0: T1_RefSlice, mut _1: usize) -> usize {
    let mut _2: usize = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: T64_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: bool = rt::zeroed();
    let mut _9: bool = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    let mut _11: T1_RefSlice = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    let mut _13: bool = rt::zeroed();
    let mut _14: bool = rt::zeroed();
    let mut _15: usize = rt::zeroed();
    let mut _16: u8 = rt::zeroed();
    let mut _17: *mut u8 = rt::zeroed();
    let mut _19: usize = rt::zeroed();
    let mut _23: *mut u8 = rt::zeroed();
    _7 = f17_len(_0);
    _6 = T64_generated_5515cc7a453fbe40 { f0: _7, f1: _1 };
    _3 = _6.f0;
    _4 = _6.f1;
    'b0: {
        'l1: loop {
            'b2: {
                'b3: {
                    _10 = rt::Int::sub(_3, _4);
                    _8 = _10 >= 8usize;
                    if _8 {
                    } else {
                        break 'b3;
                    }
                    _19 = _0.f1;
                    _17 = _0.f0;
                    _11 = T1_RefSlice { f0: _17, f1: _19 };
                    _12 = rt::Int::add(_4, 8usize);
                    _9 = f161_is_ascii_word(_11, _12);
                    if _9 {
                    } else {
                        break 'b3;
                    }
                    _4 = rt::Int::add(_4, 8usize);
                    break 'b2;
                }
                break 'b0;
            }
        }
    }
    _5 = _4;
    'b4: {
        'l5: loop {
            'b6: {
                'b7: {
                    _13 = _5 < _3;
                    if _13 {
                    } else {
                        break 'b7;
                    }
                    _15 = _5;
                    _19 = _0.f1;
                    _17 = _0.f0;
                    _19 = rt::Int::sub(_19, _15);
                    _19 = rt::Int::sub(_19, 1usize);
                    _23 = _17.wrapping_add(_15);
                    _16 = _23.read();
                    _14 = _16 < 128u8;
                    if _14 {
                    } else {
                        break 'b7;
                    }
                    _5 = rt::Int::add(_5, 1usize);
                    break 'b6;
                }
                break 'b4;
            }
        }
    }
    _2 = _5;
    return _2;
}

/// `core::slice::impl-RefSlice-a-T::split_at<u8>`
pub unsafe fn f109_split_at(mut _0: T1_RefSlice, mut _1: usize) -> T50_generated_5515cc7a453fbe40 {
    let mut _2: T50_generated_5515cc7a453fbe40 = rt::zeroed();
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
    _5 = f162_element(_3, _1);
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
    _2 = T50_generated_5515cc7a453fbe40 { f0: _6, f1: _8 };
    return _2;
}

/// `core::str::utf8::decode`
pub unsafe fn f110_decode(mut _0: T1_RefSlice) -> T51_Result {
    let mut _1: T51_Result = rt::zeroed();
    let mut _2: u32 = rt::zeroed();
    let mut _3: u32 = rt::zeroed();
    let mut _4: T51_Result = rt::zeroed();
    let mut _5: u32 = rt::zeroed();
    let mut _6: T1_RefSlice = rt::zeroed();
    let mut _7: u32 = rt::zeroed();
    let mut _8: T1_RefSlice = rt::zeroed();
    let mut _9: u32 = rt::zeroed();
    let mut _10: T1_RefSlice = rt::zeroed();
    let mut _11: u32 = rt::zeroed();
    let mut _12: T1_RefSlice = rt::zeroed();
    let mut _13: u32 = rt::zeroed();
    let mut _14: usize = rt::zeroed();
    let mut _15: T51_Result = rt::zeroed();
    let mut _16: T4_Option = rt::zeroed();
    let mut _17: T51_Result = rt::zeroed();
    let mut _18: *mut u8 = rt::zeroed();
    let mut _20: usize = rt::zeroed();
    let mut _21: u32 = rt::zeroed();
    _20 = _0.f1;
    _18 = _0.f0;
    _6 = T1_RefSlice { f0: _18, f1: _20 };
    _5 = f163_byte_at(_6, 0usize);
    _20 = _0.f1;
    _18 = _0.f0;
    _8 = T1_RefSlice { f0: _18, f1: _20 };
    _7 = f163_byte_at(_8, 1usize);
    _20 = _0.f1;
    _18 = _0.f0;
    _10 = T1_RefSlice { f0: _18, f1: _20 };
    _9 = f163_byte_at(_10, 2usize);
    _20 = _0.f1;
    _18 = _0.f0;
    _12 = T1_RefSlice { f0: _18, f1: _20 };
    _11 = f163_byte_at(_12, 3usize);
    _4 = f164_combine(_5, _7, _9, _11);
    _21 = rt::Enum::variant_of(&_4);
    match _21 as u32 {
        0 => {
            _13 = rt::field::<_, u32>(&_4, 0, 4);
            _2 = _13;
        }
        1 => {
            _14 = rt::field::<_, usize>(&_4, 1, rt::pick(4, 8));
            _15 = T51_Result::v1(_14);
            return _15;
        }
        _ => {
            rt::unreachable();
        }
    }
    'b0: {
        'b1: {
            _16 = f165_from_u32(_2);
            _21 = rt::Enum::variant_of(&_16);
            match _21 as u32 {
                1 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _3 = rt::field::<_, u32>(&_16, 1, 4);
            break 'b0;
        }
        _17 = T51_Result::v1(0usize);
        return _17;
    }
    _1 = T51_Result::v0(_3);
    return _1;
}

/// `core::char::impl-char::len_utf8`
pub unsafe fn f111_len_utf8(mut _0: u32) -> usize {
    let mut _1: usize = rt::zeroed();
    let mut _2: u32 = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: bool = rt::zeroed();
    _2 = _0 as u32;
    _3 = _2 < 128u32;
    if _3 {
        _1 = 1usize;
    } else {
        _4 = _2 < 2048u32;
        if _4 {
            _1 = 2usize;
        } else {
            _5 = _2 < 65536u32;
            if _5 {
                _1 = 3usize;
            } else {
                _1 = 4usize;
            }
        }
    }
    return _1;
}

/// `core::str::utf8::impl-Utf8Error::new`
pub unsafe fn f112_new(mut _0: usize, mut _1: usize, mut _2: usize) -> T37_Utf8Error {
    let mut _3: T37_Utf8Error = rt::zeroed();
    let mut _4: T38_Option = rt::zeroed();
    let mut _5: bool = rt::zeroed();
    let mut _6: bool = rt::zeroed();
    _5 = _1 == 0usize;
    if _5 {
        _4 = T38_Option::v1(1usize);
    } else {
        _6 = _1 < _2;
        if _6 {
            _4 = T38_Option::v1(_1);
        } else {
            _4 = T38_Option::v0();
        }
    }
    _3 = T37_Utf8Error { f0: _0, f1: _4 };
    return _3;
}

/// `boundary::digit_cases::closure-1::FnOnce::call_once`
pub unsafe fn f113_call_once(mut _0: T35_closure_1, mut _1: T49_generated_f8fa5e1c5000811a) -> u64 {
    let mut _2: u32 = rt::zeroed();
    let mut _3: u64 = rt::zeroed();
    _2 = _1.f0;
    _3 = _2 as u64;
    return _3;
}

/// `core::ops::impl-Drop-for-T::drop<boundary::digit_cases::closure-1>`
pub unsafe fn f114_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `core::ops::impl-Drop-for-T::drop<u64>`
pub unsafe fn f115_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `core::iter::iterator::Iterator::skip<core::slice::iter::Iter<u8>, impl core::slice::iter::impl-Iterator-for-Iter-a-T<u8>>`
pub unsafe fn f116_skip(mut _0: T34_Iter, mut _1: usize) -> T53_Skip {
    let mut _2: T53_Skip = rt::zeroed();
    _2 = T53_Skip { f0: _0, f1: _1 };
    return _2;
}

/// `core::iter::iterator::Iterator::take<core::iter::counting::Skip<core::slice::iter::Iter<u8>>, impl core::iter::counting::impl-Iterator-for-Skip-I<non_null, core::slice::iter::Iter<u8>, impl core::ops::impl-Drop-for-T<non_null>, impl core::slice::iter::impl-Iterator-for-Iter-a-T<u8>>>`
pub unsafe fn f117_take(mut _0: T53_Skip, mut _1: usize) -> T52_Take {
    let mut _2: T52_Take = rt::zeroed();
    _2 = T52_Take { f0: _0, f1: _1 };
    return _2;
}

/// `core::iter::counting::impl-Iterator-for-Take-I::next<non_null, core::iter::counting::Skip<core::slice::iter::Iter<u8>>, impl core::iter::counting::impl-Iterator-for-Skip-I<non_null, core::slice::iter::Iter<u8>, impl core::ops::impl-Drop-for-T<non_null>, impl core::slice::iter::impl-Iterator-for-Iter-a-T<u8>>>`
pub unsafe fn f118_next(mut _0: *mut u8) -> T11_Option {
    let mut _1: T11_Option = rt::zeroed();
    let mut _2: bool = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: T11_Option = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    _3 = _0.wrapping_add(rt::pick(16, 32)).cast::<usize>().read();
    _2 = _3 == 0usize;
    if _2 {
        _4 = T11_Option::v0();
        return _4;
    }
    _5 = _0.wrapping_add(rt::pick(16, 32)).cast::<usize>().read();
    _6 = rt::Int::sub(_5, 1usize);
    _0.wrapping_add(rt::pick(16, 32)).cast::<usize>().write(_6);
    _7 = _0;
    _1 = f166_next(_7);
    return _1;
}

/// `core::iter::counting::Take::impl-Drop::drop<core::iter::counting::Skip<core::slice::iter::Iter<u8>>, impl core::iter::counting::Skip::impl-Drop<core::slice::iter::Iter<u8>, impl core::slice::iter::Iter::impl-Drop<u8>>>`
pub unsafe fn f119_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    _1 = _0;
    _5 = f167_drop(_1);
    return ();
}

/// `alloc::vec::buffer::dangling_address<u8>`
pub unsafe fn f120_dangling_address() -> usize {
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

/// `core::slice::slots::clones_in_bulk<u8, impl core::clone::impl-Clone-for-T<u8>>`
pub unsafe fn f121_clones_in_bulk() -> bool {
    let mut _0: bool = rt::zeroed();
    let mut _1: T65_MutSlice = rt::zeroed();
    let mut _3: T65_MutSlice = rt::zeroed();
    let mut _4: T1_RefSlice = rt::zeroed();
    let mut _5: T1_RefSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    _1 = f168_empty_mut();
    _5 = f169_empty();
    _8 = _5.f1;
    _6 = _5.f0;
    _4 = T1_RefSlice { f0: _6, f1: _8 };
    _8 = _1.f1;
    _6 = _1.f0;
    _3 = T65_MutSlice { f0: _6, f1: _8 };
    _0 = f170_clone_in_bulk(_3, _4);
    return _0;
}

/// `alloc::vec::gap::replace_with<alloc::vec::Vec<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>, alloc::vec::editing::impl-Vec-T-A::extend_from_slice::closure-1<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::clone::impl-Clone-for-T<u8>, core::slice::RefSlice<u8>>, impl alloc::vec::editing::impl-Vec-T-A::extend_from_slice::closure-1::FnOnce<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::clone::impl-Clone-for-T<u8>>>`
pub unsafe fn f122_replace_with(mut _0: *mut u8, mut _1: T54_closure_1) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: T39_Vec = rt::zeroed();
    let mut _4: T54_closure_1 = rt::zeroed();
    let mut _5: T39_Vec = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: () = rt::zeroed();
    _2 = _0;
    _4 = _1;
    _6 = _2;
    _5 = _6.cast::<T39_Vec>().read();
    _3 = f171_apply(_4, _5);
    _2.cast::<T39_Vec>().write(_3);
    _7 = ();
    return ();
}

/// `alloc::vec::editing::impl-Vec-T-A::append_clones<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::clone::impl-Clone-for-T<u8>>`
pub unsafe fn f123_append_clones(mut _0: *mut u8, mut _1: T1_RefSlice) -> () {
    let mut _2: usize = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T1_RefSlice = rt::zeroed();
    let mut _6: () = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    _2 = f17_len(_1);
    _9 = _1.f1;
    _7 = _1.f0;
    _5 = T1_RefSlice { f0: _7, f1: _9 };
    _4 = _0;
    _6 = f172_clone_into_spare(_4, _5, _2);
    return ();
}

/// `core::slice::from_raw_parts_mut<u8>`
pub unsafe fn f124_from_raw_parts_mut(mut _0: *mut u8, mut _1: usize) -> T5_MutSlice {
    let mut _2: T5_MutSlice = rt::zeroed();
    let mut _3: T5_MutSlice = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T5_MutSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    _4 = size_of::<[u8; 0]>();
    _6 = _0;
    _5 = T5_MutSlice { f0: _6, f1: _1 };
    _9 = _5.f1;
    _7 = _5.f0;
    _3 = T5_MutSlice { f0: _7, f1: _9 };
    _9 = _3.f1;
    _7 = _3.f0;
    _2 = T5_MutSlice { f0: _7, f1: _9 };
    return _2;
}

/// `core::slice::from_raw_parts<u8>`
pub unsafe fn f125_from_raw_parts(mut _0: *mut u8, mut _1: usize) -> T1_RefSlice {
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

/// `boundary::reverse_cases::closure-1::FnMut::call_mut`
pub unsafe fn f126_call_mut(mut _0: *mut u8, mut _1: T55_generated_5515cc7a453fbe40) -> u64 {
    let mut _2: u64 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: u64 = rt::zeroed();
    let mut _5: u64 = rt::zeroed();
    let mut _6: u64 = rt::zeroed();
    let mut _7: u8 = rt::zeroed();
    _2 = _1.f0;
    _3 = _1.f1;
    _5 = f54_wrapping_mul(_2, 31u64);
    _7 = _3.read();
    _6 = _7 as u64;
    _4 = f26_wrapping_add(_5, _6);
    return _4;
}

/// `core::ops::impl-Drop-for-T::drop<boundary::reverse_cases::closure-1>`
pub unsafe fn f127_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `alloc::vec::impl-Vec-T-A-2::truncate<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<u8>>`
pub unsafe fn f128_truncate(mut _0: *mut u8, mut _1: usize) -> () {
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
    _3 = f173_drops_nothing();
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
                _12 = f174_slot(_5, _6);
                _14 = _12;
                _13 = f175_drop(_14);
                _6 = rt::Int::add(_6, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `alloc::vec::buffer::deallocate_in<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f129_deallocate_in(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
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
    _8 = f155_deallocate(_0, _6, _3, _7);
    return ();
}

/// `os::lock::word::try_lock`
pub unsafe fn f130_try_lock(mut _0: *mut u8) -> bool {
    let mut _1: bool = rt::zeroed();
    let mut _2: u32 = rt::zeroed();
    _2 = rt::old(core::sync::atomic::AtomicU32::from_ptr(_0.cast()).compare_exchange(0u32, 1u32, core::sync::atomic::Ordering::AcqRel, core::sync::atomic::Ordering::Acquire));
    _1 = _2 == 0u32;
    return _1;
}

/// `os::lock::contend`
pub unsafe fn f131_contend(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: bool = rt::zeroed();
    let mut _8: bool = rt::zeroed();
    let mut _9: [u32; 2] = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: () = rt::zeroed();
    let mut _12: () = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: () = rt::zeroed();
    let mut _15: () = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<[u32; 2]>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _2 = _0;
        _7 = f176_barge(_2, _1);
        if _7 {
            return ();
        }
        _3 = _0.wrapping_add(4);
        _8 = f177_stand_by(_2, _3, 16usize);
        if _8 {
            return ();
        }
        _4 = _0.wrapping_add(8);
        _9 = [0u32, 0u32];
        _5.cast::<[u32; 2]>().write(_9);
        _10 = _5;
        _6 = _10;
        _11 = f178_enqueue(_4, _6);
        _12 = f179_demand(_3);
        _13 = f180_dequeue(_4, _6);
        _14 = f181_claim(_2, 16usize);
        _15 = f135_give(_3);
    }
    return ();
}

/// `alloc::vec::buffer::least_capacity`
pub unsafe fn f132_least_capacity(mut _0: usize) -> usize {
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
pub unsafe fn f133_max(mut _0: usize, mut _1: usize) -> usize {
    let mut _2: usize = rt::zeroed();
    _2 = Ord::max(_0, _1);
    return _2;
}

/// `alloc::vec::buffer::resize_or_abort<alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f134_resize_or_abort(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize, mut _4: usize, mut _5: usize) -> *mut u8 {
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: T66_Result = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: T68_generated_7f443bcd057b90f4 = rt::zeroed();
    let mut _13: u32 = rt::zeroed();
    _7 = f182_resize(_0, _1, _2, _3, _4, _5);
    _13 = rt::Enum::variant_of(&_7);
    match _13 as u32 {
        0 => {
            _8 = rt::field::<_, *mut u8>(&_7, 0, rt::pick(4, 8));
            _6 = _8;
        }
        1 => {
            _9 = f183_out_of_memory();
            rt::unreachable();
        }
        _ => {
            rt::unreachable();
        }
    }
    return _6;
}

/// `os::lock::word::give`
pub unsafe fn f135_give(mut _0: *mut u8) -> () {
    let mut _1: bool = rt::zeroed();
    let mut _2: u32 = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: u32 = rt::zeroed();
    let mut _5: u32 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: () = rt::zeroed();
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

/// `core::str::impl-RefStr-a::is_empty`
pub unsafe fn f136_is_empty(mut _0: T3_RefStr) -> bool {
    let mut _1: bool = rt::zeroed();
    let mut _2: usize = rt::zeroed();
    let mut _3: T1_RefSlice = rt::zeroed();
    _3 = _0.f0;
    _2 = f17_len(_3);
    _1 = _2 == 0usize;
    return _1;
}

/// `core::str::ends::impl-RefStr-a::first_and_rest`
pub unsafe fn f137_first_and_rest(mut _0: T3_RefStr) -> T56_generated_5515cc7a453fbe40 {
    let mut _1: T56_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _2: T1_RefSlice = rt::zeroed();
    let mut _3: u32 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T69_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _6: T1_RefSlice = rt::zeroed();
    let mut _7: T3_RefStr = rt::zeroed();
    let mut _8: T1_RefSlice = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: T50_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _13: usize = rt::zeroed();
    _2 = _0.f0;
    _13 = _2.f1;
    _11 = _2.f0;
    _6 = T1_RefSlice { f0: _11, f1: _13 };
    _5 = f184_decode_first(_6);
    _3 = _5.f0;
    _4 = _5.f1;
    {
        let mut storage = core::mem::MaybeUninit::<T50_generated_5515cc7a453fbe40>::uninit();
        _9 = (&raw mut storage).cast::<u8>();
        _10 = f109_split_at(_2, _4);
        _9.cast::<T50_generated_5515cc7a453fbe40>().write(_10);
        _13 = _9.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
        _11 = _9.wrapping_add(rt::pick(8, 16)).cast::<*mut u8>().read();
        _8 = T1_RefSlice { f0: _11, f1: _13 };
        _7 = T3_RefStr { f0: _8 };
        _1 = T56_generated_5515cc7a453fbe40 { f0: _3, f1: _7 };
    }
    return _1;
}

/// `core::char::impl-char::to_digit`
pub unsafe fn f138_to_digit(mut _0: u32, mut _1: u32) -> T4_Option {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: T4_Option = rt::zeroed();
    let mut _4: u32 = rt::zeroed();
    let mut _5: bool = rt::zeroed();
    let mut _6: bool = rt::zeroed();
    let mut _7: T3_RefStr = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: T1_RefSlice = rt::zeroed();
    let mut _10: T68_generated_7f443bcd057b90f4 = rt::zeroed();
    let mut _11: T70_Location = rt::zeroed();
    let mut _12: bool = rt::zeroed();
    let mut _13: u8 = rt::zeroed();
    let mut _14: u8 = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _16: bool = rt::zeroed();
    let mut _17: bool = rt::zeroed();
    let mut _18: u32 = rt::zeroed();
    let mut _19: u32 = rt::zeroed();
    let mut _20: u32 = rt::zeroed();
    let mut _21: u32 = rt::zeroed();
    let mut _22: u32 = rt::zeroed();
    let mut _23: bool = rt::zeroed();
    let mut _26: usize = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<u32>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<u32>().write(_0);
        'b0: {
            'b1: {
                'b2: {
                    'b3: {
                        _5 = _1 < 2u32;
                        if _5 {
                        } else {
                            break 'b3;
                        }
                        break 'b2;
                    }
                    _6 = _1 > 36u32;
                    if _6 {
                    } else {
                        break 'b1;
                    }
                }
                _8 = S1_string_0.get();
                _26 = 25usize;
                _9 = T1_RefSlice { f0: _8, f1: _26 };
                _7 = T3_RefStr { f0: _9 };
                _11 = T70_Location::v0();
                _10 = f185_abort(_7, _11);
                rt::unreachable();
            }
        }
        _12 = _1 > 10u32;
        if _12 {
            _15 = _2;
            _14 = f186_clamped(_15);
            _13 = f187_digit_value(_14);
            _4 = _13 as u32;
        } else {
            'b4: {
                'b5: {
                    _18 = _2.cast::<u32>().read();
                    _16 = 48u32 <= _18;
                    if _16 {
                    } else {
                        break 'b5;
                    }
                    _19 = _2.cast::<u32>().read();
                    _17 = _19 <= 57u32;
                    if _17 {
                    } else {
                        break 'b5;
                    }
                    _22 = _2.cast::<u32>().read();
                    _20 = _22 as u32;
                    _21 = 48u32 as u32;
                    _4 = rt::Int::sub(_20, _21);
                    break 'b4;
                }
                _4 = _1;
            }
        }
        _23 = _4 < _1;
        if _23 {
            _3 = T4_Option::v1(_4);
        } else {
            _3 = T4_Option::v0();
        }
        return _3;
    }
    rt::unreachable()
}

/// `core::slice::impl-MutSlice-a-T::split_at_mut<u8>`
pub unsafe fn f139_split_at_mut(mut _0: T5_MutSlice, mut _1: usize) -> T57_generated_5515cc7a453fbe40 {
    let mut _2: T57_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: T5_MutSlice = rt::zeroed();
    let mut _7: T5_MutSlice = rt::zeroed();
    let mut _8: T5_MutSlice = rt::zeroed();
    let mut _9: T5_MutSlice = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _14: usize = rt::zeroed();
    _3 = _0.f0;
    _4 = _0.f1;
    _5 = f162_element(_3, _1);
    _7 = T5_MutSlice { f0: _3, f1: _1 };
    _14 = _7.f1;
    _12 = _7.f0;
    _6 = T5_MutSlice { f0: _12, f1: _14 };
    _10 = _5;
    _11 = rt::Int::sub(_4, _1);
    _9 = T5_MutSlice { f0: _10, f1: _11 };
    _14 = _9.f1;
    _12 = _9.f0;
    _8 = T5_MutSlice { f0: _12, f1: _14 };
    _2 = T57_generated_5515cc7a453fbe40 { f0: _6, f1: _8 };
    return _2;
}

/// `core::mem::swap<u8>`
pub unsafe fn f140_swap(mut _0: *mut u8, mut _1: *mut u8) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: bool = rt::zeroed();
    let mut _6: () = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: () = rt::zeroed();
    _2 = _0;
    _3 = _1;
    _4 = size_of::<u8>();
    _5 = _4 <= 128usize;
    if _5 {
        _6 = f188_swap_values(_2, _3);
    } else {
        _7 = _2;
        _8 = _3;
        _9 = f189_swap_bytes(_7, _8, _4);
    }
    return ();
}

/// `alloc::alloc::allocate_bytes`
pub unsafe fn f141_allocate_bytes(mut _0: usize, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T66_Result = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: T68_generated_7f443bcd057b90f4 = rt::zeroed();
    let mut _11: u32 = rt::zeroed();
    _4 = S2_LEDGER.get();
    _3 = _4;
    _5 = f190_take(_0, _1);
    _11 = rt::Enum::variant_of(&_5);
    match _11 as u32 {
        0 => {
            _6 = rt::field::<_, *mut u8>(&_5, 0, rt::pick(4, 8));
            _2 = _6;
        }
        1 => {
            _7 = f183_out_of_memory();
            rt::unreachable();
        }
        _ => {
            rt::unreachable();
        }
    }
    return _2;
}

/// `core::slice::impl-RefSlice-a-T-3::len<alloc::object::BoxDyn<()>>`
pub unsafe fn f142_len(mut _0: T28_RefSlice) -> usize {
    let mut _1: usize = rt::zeroed();
    _1 = _0.f1;
    return _1;
}

/// `core::slice::impl-MutSlice-a-T-3::index_mut<alloc::object::BoxDyn<()>>`
pub unsafe fn f143_index_mut(mut _0: T31_MutSlice, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    _3 = _0.f0;
    _4 = f191_element(_3, _1);
    _2 = _4;
    return _2;
}

/// `alloc::vec::impl-Vec-T-A::push<i32, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f144_push(mut _0: *mut u8, mut _1: i32) -> () {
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
        _8 = size_of::<i32>();
        _7 = f73_doubled(_4, _8);
        _10 = _0.wrapping_add(rt::pick(12, 24));
        _11 = _2.cast::<*mut u8>().read();
        _9 = f192_grow_to(_10, _11, _4, _7);
        _2.cast::<*mut u8>().write(_9);
        _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().write(_7);
    }
    _13 = _2.cast::<*mut u8>().read();
    _12 = f193_slot(_13, _4);
    _12.cast::<i32>().write(_1);
    _14 = ();
    _15 = rt::Int::add(_4, 1usize);
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_15);
    return ();
}

/// `core::option::impl-Option-T::as_ref<alloc::boxed::Box<i32, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>>`
pub unsafe fn f145_as_ref(mut _0: *mut u8) -> T11_Option {
    let mut _1: T11_Option = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: T11_Option = rt::zeroed();
    let mut _7: u32 = rt::zeroed();
    'b0: {
        'b1: {
            _7 = <T20_Option as rt::Enum>::variant(_0);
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
        _3 = T11_Option::v0();
        return _3;
    }
    _1 = T11_Option::v1(_2);
    return _1;
}

/// `core::option::impl-Option-T-3::is_none_or<non_null, boundary::impl-Shape-for-Boxes::grow::closure-1<non_null>, impl boundary::impl-Shape-for-Boxes::grow::closure-1::FnOnce, impl core::ops::impl-Drop-for-T<boundary::impl-Shape-for-Boxes::grow::closure-1<non_null>>>`
pub unsafe fn f146_is_none_or(mut _0: T11_Option, mut _1: T58_closure_1) -> bool {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T58_closure_1 = rt::zeroed();
    let mut _6: T71_generated_f8fa5e1c5000811a = rt::zeroed();
    let mut _7: bool = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _11: u32 = rt::zeroed();
    let mut _12: () = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T58_closure_1>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _7 = false;
        _2.cast::<T58_closure_1>().write(_1);
        _7 = true;
        _11 = rt::Enum::variant_of(&_0);
        match _11 as u32 {
            1 => {
                _4 = rt::field::<_, *mut u8>(&_0, 1, 0);
                _5 = _2.cast::<T58_closure_1>().read();
                _7 = false;
                _6 = T71_generated_f8fa5e1c5000811a { f0: _4 };
                _3 = f194_call_once(_5, _6);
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
            _12 = f195_drop(_8);
        }
        _7 = false;
        return _3;
    }
    rt::unreachable()
}

/// `alloc::boxed::impl-Box-T::new<i32>`
pub unsafe fn f147_new(mut _0: i32) -> T21_Box {
    let mut _1: T21_Box = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: () = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: T16_Global = rt::zeroed();
    _2 = f196_allocate_one();
    _3 = _2;
    _3.cast::<i32>().write(_0);
    _4 = ();
    _5 = _2;
    _6 = T16_Global {  };
    _1 = T21_Box { f0: _5, f1: _6 };
    return _1;
}

/// `core::option::Option::impl-Drop::drop<alloc::boxed::Box<i32, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>, impl alloc::boxed::impl-Drop-for-Box-T-A<i32, alloc::alloc::Global, impl core::ops::impl-Drop-for-T<i32>, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<alloc::alloc::Global>>>`
pub unsafe fn f148_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _4: u32 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    _4 = <T20_Option as rt::Enum>::variant(_0);
    match _4 as u32 {
        0 => {
            return ();
        }
        1 => {
            _1 = _0;
            _5 = f197_drop(_1);
            return ();
        }
        _ => {
            rt::unreachable();
        }
    }
    rt::unreachable()
}

/// The method 0 of a `dyn` of the trait `#bb6fbcc5043d0a1c`
pub unsafe fn dyn3(table: *mut u8, a0: *mut u8) -> () {
    match rt::table(table).id {
        0 => f198_drop(a0),
        1 => f199_drop(a0),
        2 => f200_drop(a0),
        _ => rt::abort(),
    }
}

/// `alloc::object::free`
pub unsafe fn f149_free(mut _0: *mut u8, mut _1: *mut u8) -> () {
    let mut _2: usize = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    _2 = rt::table(_1).size;
    _3 = rt::table(_1).align;
    _4 = _0;
    _5 = f201_deallocate_bytes(_4, _2, _3);
    return ();
}

/// `core::ops::Drop::drops_nothing<alloc::object::BoxDyn<()>, impl alloc::object::impl-Drop-for-BoxDyn-D<()>>`
pub unsafe fn f150_drops_nothing() -> bool {
    let mut _0: bool = rt::zeroed();
    _0 = false;
    return _0;
}

/// `alloc::vec::impl-DerefSlice-for-Vec-T-A::deref<i32, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f151_deref(mut _0: *mut u8) -> T61_RefSlice {
    let mut _1: T61_RefSlice = rt::zeroed();
    let mut _2: T61_RefSlice = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T61_RefSlice = rt::zeroed();
    let mut _6: T61_RefSlice = rt::zeroed();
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
    _6 = f202_from_raw_parts(_7, _9);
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

/// `core::slice::iter::impl-RefSlice-a-T::iter<i32>`
pub unsafe fn f152_iter(mut _0: T61_RefSlice) -> T60_Iter {
    let mut _1: T60_Iter = rt::zeroed();
    let mut _2: T61_RefSlice = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    _5 = _0.f1;
    _3 = _0.f0;
    _2 = T61_RefSlice { f0: _3, f1: _5 };
    _1 = T60_Iter { f0: _2, f1: 0usize };
    return _1;
}

/// `core::iter::iterator::Iterator::fold<core::slice::iter::Iter<i32>, impl core::slice::iter::impl-Iterator-for-Iter-a-T<i32>, i32, boundary::impl-Shape-for-Boxes::area::closure-1, impl core::slice::iter::Iter::impl-Drop<i32>, impl boundary::impl-Shape-for-Boxes::area::closure-1::FnMut, impl core::ops::impl-Drop-for-T<boundary::impl-Shape-for-Boxes::area::closure-1>>`
pub unsafe fn f153_fold(mut _0: T60_Iter, mut _1: i32, mut _2: T59_closure_1) -> i32 {
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: i32 = rt::zeroed();
    let mut _6: i32 = rt::zeroed();
    let mut _7: T11_Option = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: i32 = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: T72_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _16: u32 = rt::zeroed();
    let mut _17: () = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T60_Iter>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T59_closure_1>::uninit();
            _4 = (&raw mut storage).cast::<u8>();
            _3.cast::<T60_Iter>().write(_0);
            _4.cast::<T59_closure_1>().write(_2);
            _6 = _1;
            'b0: {
                'l1: loop {
                    'b2: {
                        'b3: {
                            _8 = _3;
                            _7 = f203_next(_8);
                            _16 = rt::Enum::variant_of(&_7);
                            match _16 as u32 {
                                1 => {
                                }
                                _ => {
                                    break 'b3;
                                }
                            }
                            _9 = rt::field::<_, *mut u8>(&_7, 1, 0);
                            _11 = _4;
                            _12 = T72_generated_5515cc7a453fbe40 { f0: _6, f1: _9 };
                            _10 = f204_call_mut(_11, _12);
                            _6 = _10;
                            break 'b2;
                        }
                        break 'b0;
                    }
                }
            }
            _5 = _6;
            _13 = _4;
            _17 = f205_drop(_13);
            _13 = _3;
            _17 = f206_drop(_13);
            return _5;
        }
    }
    rt::unreachable()
}

/// `alloc::boxed::impl-Deref-for-Box-T-A::deref<i32, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f154_deref(mut _0: *mut u8) -> *mut u8 {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    _2 = _0;
    _1 = _2.cast::<*mut u8>().read();
    return _1;
}

/// `alloc::alloc::impl-Allocator-for-Global::deallocate`
pub unsafe fn f155_deallocate(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> () {
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: () = rt::zeroed();
    _5 = S2_LEDGER.get();
    _4 = _5;
    _6 = f207_give_back(_1, _2, _3);
    return ();
}

/// `core::str::utf8::automaton::ROWS`
pub unsafe fn f156_ROWS() -> *mut u8 {
    let mut _0: *mut u8 = rt::zeroed();
    let mut _1: *mut u8 = rt::zeroed();
    _1 = S3_promoted_0.get();
    _0 = _1;
    return _0;
}

/// `core::str::utf8::automaton::ascii_start`
pub unsafe fn f157_ascii_start(mut _0: T1_RefSlice) -> usize {
    let mut _1: usize = rt::zeroed();
    let mut _2: usize = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: T1_RefSlice = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    _2 = 0usize;
    'b0: {
        'l1: loop {
            'b2: {
                'b3: {
                    _6 = f17_len(_0);
                    _5 = rt::Int::sub(_6, _2);
                    _3 = _5 >= 128usize;
                    if _3 {
                    } else {
                        break 'b3;
                    }
                    _12 = _0.f1;
                    _10 = _0.f0;
                    _7 = T1_RefSlice { f0: _10, f1: _12 };
                    _9 = _2;
                    _8 = rt::Int::add(_9, 128usize);
                    _4 = f208_is_ascii_stride(_7, _8);
                    if _4 {
                    } else {
                        break 'b3;
                    }
                    _2 = rt::Int::add(_2, 128usize);
                    break 'b2;
                }
                break 'b0;
            }
        }
    }
    _1 = _2;
    return _1;
}

/// `core::str::utf8::automaton::is_ascii_block`
pub unsafe fn f158_is_ascii_block(mut _0: T1_RefSlice, mut _1: usize) -> bool {
    let mut _2: bool = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: T1_RefSlice = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: bool = rt::zeroed();
    let mut _7: T1_RefSlice = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    _10 = _0.f1;
    _8 = _0.f0;
    _4 = T1_RefSlice { f0: _8, f1: _10 };
    _5 = rt::Int::sub(_1, 8usize);
    _3 = f161_is_ascii_word(_4, _5);
    _10 = _0.f1;
    _8 = _0.f0;
    _7 = T1_RefSlice { f0: _8, f1: _10 };
    _6 = f161_is_ascii_word(_7, _1);
    _2 = _3 & _6;
    return _2;
}

/// `core::str::utf8::automaton::is_ascii_tail`
pub unsafe fn f159_is_ascii_tail(mut _0: T1_RefSlice, mut _1: usize) -> bool {
    let mut _2: bool = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: bool = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: bool = rt::zeroed();
    let mut _8: bool = rt::zeroed();
    let mut _9: T1_RefSlice = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    let mut _11: bool = rt::zeroed();
    let mut _12: T1_RefSlice = rt::zeroed();
    let mut _13: bool = rt::zeroed();
    let mut _14: bool = rt::zeroed();
    let mut _15: T1_RefSlice = rt::zeroed();
    let mut _16: bool = rt::zeroed();
    let mut _17: bool = rt::zeroed();
    let mut _18: usize = rt::zeroed();
    let mut _19: u8 = rt::zeroed();
    let mut _20: *mut u8 = rt::zeroed();
    let mut _22: usize = rt::zeroed();
    let mut _26: *mut u8 = rt::zeroed();
    _3 = f17_len(_0);
    _6 = rt::Int::sub(_3, _1);
    _5 = _6 >= 8usize;
    if _5 {
        _22 = _0.f1;
        _20 = _0.f0;
        _9 = T1_RefSlice { f0: _20, f1: _22 };
        _10 = rt::Int::add(_1, 8usize);
        _8 = f161_is_ascii_word(_9, _10);
        _22 = _0.f1;
        _20 = _0.f0;
        _12 = T1_RefSlice { f0: _20, f1: _22 };
        _11 = f161_is_ascii_word(_12, _3);
        _7 = _8 & _11;
        return _7;
    }
    _13 = _3 >= 8usize;
    if _13 {
        _22 = _0.f1;
        _20 = _0.f0;
        _15 = T1_RefSlice { f0: _20, f1: _22 };
        _14 = f161_is_ascii_word(_15, _3);
        return _14;
    }
    _4 = _1;
    'b0: {
        'l1: loop {
            'b2: {
                'b3: {
                    _16 = _4 < _3;
                    if _16 {
                    } else {
                        break 'b3;
                    }
                    _18 = _4;
                    _22 = _0.f1;
                    _20 = _0.f0;
                    _22 = rt::Int::sub(_22, _18);
                    _22 = rt::Int::sub(_22, 1usize);
                    _26 = _20.wrapping_add(_18);
                    _19 = _26.read();
                    _17 = _19 < 128u8;
                    if _17 {
                    } else {
                        break 'b3;
                    }
                    _4 = rt::Int::add(_4, 1usize);
                    break 'b2;
                }
                break 'b0;
            }
        }
    }
    _2 = _4 >= _3;
    return _2;
}

/// `core::str::utf8::automaton::last_start`
pub unsafe fn f160_last_start(mut _0: T1_RefSlice, mut _1: usize) -> usize {
    let mut _2: usize = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: bool = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    _3 = rt::Int::sub(_1, 1usize);
    'b0: {
        'l1: loop {
            'b2: {
                'b3: {
                    _4 = _3 > 0usize;
                    if _4 {
                    } else {
                        break 'b3;
                    }
                    _6 = _3;
                    _10 = _0.f1;
                    _8 = _0.f0;
                    _10 = rt::Int::sub(_10, _6);
                    _10 = rt::Int::sub(_10, 1usize);
                    _14 = _8.wrapping_add(_6);
                    _7 = _14.read();
                    _5 = f209_is_continuation(_7);
                    if _5 {
                    } else {
                        break 'b3;
                    }
                    _3 = rt::Int::sub(_3, 1usize);
                    break 'b2;
                }
                break 'b0;
            }
        }
    }
    _2 = _3;
    return _2;
}

/// `core::str::scanning::is_ascii_word`
pub unsafe fn f161_is_ascii_word(mut _0: T1_RefSlice, mut _1: usize) -> bool {
    let mut _2: bool = rt::zeroed();
    let mut _3: u64 = rt::zeroed();
    let mut _4: u64 = rt::zeroed();
    let mut _5: T1_RefSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    _8 = _0.f1;
    _6 = _0.f0;
    _5 = T1_RefSlice { f0: _6, f1: _8 };
    _4 = f210_read_u64(_5, _1);
    _3 = _4 & 9259542123273814144u64;
    _2 = _3 == 0u64;
    return _2;
}

/// `core::slice::element<u8>`
pub unsafe fn f162_element(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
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

/// `core::str::utf8::byte_at`
pub unsafe fn f163_byte_at(mut _0: T1_RefSlice, mut _1: usize) -> u32 {
    let mut _2: u32 = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    _4 = f17_len(_0);
    _3 = _1 < _4;
    if _3 {
        _5 = _1;
        _9 = _0.f1;
        _7 = _0.f0;
        _9 = rt::Int::sub(_9, _5);
        _9 = rt::Int::sub(_9, 1usize);
        _13 = _7.wrapping_add(_5);
        _6 = _13.read();
        _2 = _6 as u32;
    } else {
        _2 = 255u32;
    }
    return _2;
}

/// `core::str::utf8::combine`
pub unsafe fn f164_combine(mut _0: u32, mut _1: u32, mut _2: u32, mut _3: u32) -> T51_Result {
    let mut _4: T51_Result = rt::zeroed();
    let mut _5: u32 = rt::zeroed();
    let mut _6: u32 = rt::zeroed();
    let mut _7: bool = rt::zeroed();
    let mut _8: T51_Result = rt::zeroed();
    let mut _9: bool = rt::zeroed();
    let mut _10: bool = rt::zeroed();
    let mut _11: T51_Result = rt::zeroed();
    let mut _12: bool = rt::zeroed();
    let mut _13: bool = rt::zeroed();
    let mut _14: bool = rt::zeroed();
    let mut _15: bool = rt::zeroed();
    let mut _16: bool = rt::zeroed();
    let mut _17: bool = rt::zeroed();
    let mut _18: T51_Result = rt::zeroed();
    let mut _19: bool = rt::zeroed();
    let mut _20: T51_Result = rt::zeroed();
    let mut _21: u32 = rt::zeroed();
    let mut _22: u32 = rt::zeroed();
    let mut _23: u32 = rt::zeroed();
    let mut _24: u32 = rt::zeroed();
    let mut _25: bool = rt::zeroed();
    let mut _26: bool = rt::zeroed();
    let mut _27: T51_Result = rt::zeroed();
    let mut _28: bool = rt::zeroed();
    let mut _29: T51_Result = rt::zeroed();
    let mut _30: u32 = rt::zeroed();
    let mut _31: u32 = rt::zeroed();
    let mut _32: u32 = rt::zeroed();
    let mut _33: u32 = rt::zeroed();
    let mut _34: u32 = rt::zeroed();
    let mut _35: u32 = rt::zeroed();
    let mut _36: u32 = rt::zeroed();
    let mut _37: bool = rt::zeroed();
    let mut _38: bool = rt::zeroed();
    let mut _39: T51_Result = rt::zeroed();
    let mut _40: u32 = rt::zeroed();
    let mut _41: u32 = rt::zeroed();
    let mut _42: u32 = rt::zeroed();
    let mut _43: u32 = rt::zeroed();
    let mut _44: u32 = rt::zeroed();
    let mut _45: u32 = rt::zeroed();
    let mut _46: u32 = rt::zeroed();
    let mut _47: u32 = rt::zeroed();
    let mut _48: u32 = rt::zeroed();
    let mut _49: u32 = rt::zeroed();
    _7 = _0 < 128u32;
    if _7 {
        _8 = T51_Result::v0(_0);
        return _8;
    }
    'b0: {
        'b1: {
            'b2: {
                'b3: {
                    _9 = _0 < 194u32;
                    if _9 {
                    } else {
                        break 'b3;
                    }
                    break 'b2;
                }
                _10 = _0 > 244u32;
                if _10 {
                } else {
                    break 'b1;
                }
            }
            _11 = T51_Result::v1(0usize);
            return _11;
        }
    }
    _12 = _0 == 224u32;
    if _12 {
        _5 = 160u32;
    } else {
        _13 = _0 == 240u32;
        if _13 {
            _5 = 144u32;
        } else {
            _5 = 128u32;
        }
    }
    _14 = _0 == 237u32;
    if _14 {
        _6 = 159u32;
    } else {
        _15 = _0 == 244u32;
        if _15 {
            _6 = 143u32;
        } else {
            _6 = 191u32;
        }
    }
    'b4: {
        'b5: {
            'b6: {
                'b7: {
                    _16 = _1 < _5;
                    if _16 {
                    } else {
                        break 'b7;
                    }
                    break 'b6;
                }
                _17 = _1 > _6;
                if _17 {
                } else {
                    break 'b5;
                }
            }
            _18 = T51_Result::v1(1usize);
            return _18;
        }
    }
    _19 = _0 < 224u32;
    if _19 {
        _23 = rt::Int::sub(_0, 192u32);
        _22 = rt::Int::mul(_23, 64u32);
        _24 = rt::Int::sub(_1, 128u32);
        _21 = rt::Int::add(_22, _24);
        _20 = T51_Result::v0(_21);
        return _20;
    }
    'b8: {
        'b9: {
            'b10: {
                'b11: {
                    _25 = _2 < 128u32;
                    if _25 {
                    } else {
                        break 'b11;
                    }
                    break 'b10;
                }
                _26 = _2 > 191u32;
                if _26 {
                } else {
                    break 'b9;
                }
            }
            _27 = T51_Result::v1(2usize);
            return _27;
        }
    }
    _28 = _0 < 240u32;
    if _28 {
        _33 = rt::Int::sub(_0, 224u32);
        _32 = rt::Int::mul(_33, 4096u32);
        _35 = rt::Int::sub(_1, 128u32);
        _34 = rt::Int::mul(_35, 64u32);
        _31 = rt::Int::add(_32, _34);
        _36 = rt::Int::sub(_2, 128u32);
        _30 = rt::Int::add(_31, _36);
        _29 = T51_Result::v0(_30);
        return _29;
    }
    'b12: {
        'b13: {
            'b14: {
                'b15: {
                    _37 = _3 < 128u32;
                    if _37 {
                    } else {
                        break 'b15;
                    }
                    break 'b14;
                }
                _38 = _3 > 191u32;
                if _38 {
                } else {
                    break 'b13;
                }
            }
            _39 = T51_Result::v1(3usize);
            return _39;
        }
    }
    _44 = rt::Int::sub(_0, 240u32);
    _43 = rt::Int::mul(_44, 262144u32);
    _46 = rt::Int::sub(_1, 128u32);
    _45 = rt::Int::mul(_46, 4096u32);
    _42 = rt::Int::add(_43, _45);
    _48 = rt::Int::sub(_2, 128u32);
    _47 = rt::Int::mul(_48, 64u32);
    _41 = rt::Int::add(_42, _47);
    _49 = rt::Int::sub(_3, 128u32);
    _40 = rt::Int::add(_41, _49);
    _4 = T51_Result::v0(_40);
    return _4;
}

/// `core::char::impl-char::from_u32`
pub unsafe fn f165_from_u32(mut _0: u32) -> T4_Option {
    let mut _1: T4_Option = rt::zeroed();
    let mut _2: bool = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: bool = rt::zeroed();
    let mut _6: u32 = rt::zeroed();
    'b0: {
        'b1: {
            'b2: {
                'b3: {
                    _2 = _0 >= 0u32;
                    if _2 {
                    } else {
                        break 'b3;
                    }
                    _3 = _0 <= 55295u32;
                    if _3 {
                    } else {
                        break 'b3;
                    }
                    break 'b2;
                }
                'b4: {
                    _4 = _0 >= 57344u32;
                    if _4 {
                    } else {
                        break 'b1;
                    }
                    _5 = _0 <= 1114111u32;
                    if _5 {
                    } else {
                        break 'b1;
                    }
                    break 'b2;
                }
            }
            _6 = f211_from_u32_unchecked(_0);
            _1 = T4_Option::v1(_6);
            break 'b0;
        }
        'b5: {
            _1 = T4_Option::v0();
            break 'b0;
        }
    }
    return _1;
}

/// `core::iter::counting::impl-Iterator-for-Skip-I::next<non_null, core::slice::iter::Iter<u8>, impl core::ops::impl-Drop-for-T<non_null>, impl core::slice::iter::impl-Iterator-for-Iter-a-T<u8>>`
pub unsafe fn f166_next(mut _0: *mut u8) -> T11_Option {
    let mut _1: T11_Option = rt::zeroed();
    let mut _2: bool = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: T11_Option = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    _3 = _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
    _2 = _3 == 0usize;
    if _2 {
        _5 = _0;
        _4 = f212_first(_5);
        return _4;
    }
    _9 = _0.wrapping_add(rt::pick(12, 24));
    _8 = f213_replace(_9, 0usize);
    _7 = _0;
    _1 = f214_nth(_7, _8);
    return _1;
}

/// `core::iter::counting::Skip::impl-Drop::drop<core::slice::iter::Iter<u8>, impl core::slice::iter::Iter::impl-Drop<u8>>`
pub unsafe fn f167_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    _1 = _0;
    _5 = f60_drop(_1);
    return ();
}

/// `core::slice::views::empty_mut<core::slot::Slot<u8>>`
pub unsafe fn f168_empty_mut() -> T65_MutSlice {
    let mut _0: T65_MutSlice = rt::zeroed();
    let mut _1: T65_MutSlice = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T65_MutSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    _3 = core::ptr::without_provenance_mut::<u8>(0usize);
    _4 = align_of::<[T73_Slot; 0]>();
    _2 = _3.with_addr(_4);
    _6 = _2;
    _5 = T65_MutSlice { f0: _6, f1: 0usize };
    _9 = _5.f1;
    _7 = _5.f0;
    _1 = T65_MutSlice { f0: _7, f1: _9 };
    _9 = _1.f1;
    _7 = _1.f0;
    _0 = T65_MutSlice { f0: _7, f1: _9 };
    return _0;
}

/// `core::slice::views::empty<u8>`
pub unsafe fn f169_empty() -> T1_RefSlice {
    let mut _0: T1_RefSlice = rt::zeroed();
    let mut _1: T1_RefSlice = rt::zeroed();
    let mut _2: T5_MutSlice = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    _2 = f215_empty_mut();
    _5 = _2.f1;
    _3 = _2.f0;
    _1 = T1_RefSlice { f0: _3, f1: _5 };
    _5 = _1.f1;
    _3 = _1.f0;
    _0 = T1_RefSlice { f0: _3, f1: _5 };
    return _0;
}

/// `core::clone::impl-Clone-for-T::clone_in_bulk<u8>`
pub unsafe fn f170_clone_in_bulk(mut _0: T65_MutSlice, mut _1: T1_RefSlice) -> bool {
    let mut _2: bool = rt::zeroed();
    let mut _4: T65_MutSlice = rt::zeroed();
    let mut _5: T1_RefSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    _8 = _1.f1;
    _6 = _1.f0;
    _5 = T1_RefSlice { f0: _6, f1: _8 };
    _8 = _0.f1;
    _6 = _0.f0;
    _4 = T65_MutSlice { f0: _6, f1: _8 };
    _2 = f216_copy_in_bulk(_4, _5);
    return _2;
}

/// `alloc::vec::gap::apply<alloc::vec::Vec<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>, alloc::vec::editing::impl-Vec-T-A::extend_from_slice::closure-1<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::clone::impl-Clone-for-T<u8>, core::slice::RefSlice<u8>>, impl alloc::vec::editing::impl-Vec-T-A::extend_from_slice::closure-1::FnOnce<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::clone::impl-Clone-for-T<u8>>>`
pub unsafe fn f171_apply(mut _0: T54_closure_1, mut _1: T39_Vec) -> T39_Vec {
    let mut _2: T39_Vec = rt::zeroed();
    let mut _3: T54_closure_1 = rt::zeroed();
    let mut _4: T74_generated_f8fa5e1c5000811a = rt::zeroed();
    _3 = _0;
    _4 = T74_generated_f8fa5e1c5000811a { f0: _1 };
    _2 = f217_call_once(_3, _4);
    return _2;
}

/// `alloc::vec::impl-Vec-T-A::clone_into_spare<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::clone::impl-Clone-for-T<u8>>`
pub unsafe fn f172_clone_into_spare(mut _0: *mut u8, mut _1: T1_RefSlice, mut _2: usize) -> () {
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
    _9 = f218_make_room(_3, _8, _2);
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
                _11 = f219_clone_at(_12, _7);
                _14 = _6;
                _15 = rt::Int::add(_5, _7);
                _13 = f174_slot(_14, _15);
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

/// `core::ops::impl-Drop-for-T::drops_nothing<u8>`
pub unsafe fn f173_drops_nothing() -> bool {
    let mut _0: bool = rt::zeroed();
    _0 = true;
    return _0;
}

/// `alloc::vec::slot<u8>`
pub unsafe fn f174_slot(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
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
pub unsafe fn f175_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `os::lock::word::barge`
pub unsafe fn f176_barge(mut _0: *mut u8, mut _1: usize) -> bool {
    let mut _2: bool = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: bool = rt::zeroed();
    let mut _6: () = rt::zeroed();
    let mut _7: bool = rt::zeroed();
    let mut _8: bool = rt::zeroed();
    let mut _9: bool = rt::zeroed();
    let mut _10: u32 = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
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
                        _9 = f130_try_lock(_0);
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
pub unsafe fn f177_stand_by(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> bool {
    let mut _3: bool = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: bool = rt::zeroed();
    let mut _6: bool = rt::zeroed();
    let mut _7: u32 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: bool = rt::zeroed();
    let mut _10: u32 = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: bool = rt::zeroed();
    let mut _15: bool = rt::zeroed();
    let mut _16: bool = rt::zeroed();
    let mut _17: u32 = rt::zeroed();
    let mut _18: *mut u8 = rt::zeroed();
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
                        _16 = f130_try_lock(_0);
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

/// `os::lock::queue::enqueue`
pub unsafe fn f178_enqueue(mut _0: *mut u8, mut _1: *mut u8) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: () = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: () = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    _1.cast::<u32>().write(0u32);
    _3 = ();
    _2 = core::sync::atomic::AtomicPtr::<u8>::from_ptr(_0.cast()).swap(_1, core::sync::atomic::Ordering::AcqRel);
    _6 = _2;
    _5 = _6.addr();
    _4 = _5 == 0usize;
    if _4 {
        return ();
    }
    _7 = f220_wait_for(_2);
    _9 = _2;
    _12 = _2;
    _11 = _12.addr();
    _10 = rt::Int::add(_11, 4usize);
    _8 = _9.with_addr(_10);
    _13 = f221_signal(_8);
    return ();
}

/// `os::lock::word::demand`
pub unsafe fn f179_demand(mut _0: *mut u8) -> () {
    let mut _1: bool = rt::zeroed();
    'b0: {
        'l1: loop {
            _1 = f222_attempt(_0, 4u32);
            if _1 {
                return ();
            }
        }
    }
    rt::unreachable()
}

/// `os::lock::queue::dequeue`
pub unsafe fn f180_dequeue(mut _0: *mut u8, mut _1: *mut u8) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: bool = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _14: () = rt::zeroed();
    let mut _15: () = rt::zeroed();
    let mut _16: () = rt::zeroed();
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
    _15 = f221_signal(_1);
    _16 = f220_wait_for(_3);
    return ();
}

/// `os::lock::word::claim`
pub unsafe fn f181_claim(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: bool = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: () = rt::zeroed();
    'b0: {
        'l1: loop {
            _2 = _1 != 0usize;
            if _2 {
                _1 = rt::Int::sub(_1, 1usize);
                _3 = f222_attempt(_0, 2u32);
                if _3 {
                    return ();
                }
            } else {
                break 'b0;
            }
        }
    }
    _4 = f179_demand(_0);
    return ();
}

/// `alloc::vec::buffer::resize<alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f182_resize(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize, mut _4: usize, mut _5: usize) -> T66_Result {
    let mut _6: T66_Result = rt::zeroed();
    let mut _7: bool = rt::zeroed();
    let mut _8: bool = rt::zeroed();
    let mut _9: bool = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: bool = rt::zeroed();
    let mut _13: T66_Result = rt::zeroed();
    let mut _14: T67_AllocError = rt::zeroed();
    let mut _15: bool = rt::zeroed();
    let mut _16: bool = rt::zeroed();
    let mut _17: usize = rt::zeroed();
    let mut _18: T66_Result = rt::zeroed();
    let mut _19: T67_AllocError = rt::zeroed();
    let mut _20: bool = rt::zeroed();
    let mut _21: T66_Result = rt::zeroed();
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
            _14 = T67_AllocError {  };
            _13 = T66_Result::v1(_14);
            return _13;
        }
        _15 = _4 != 0usize;
        if _15 {
            _17 = rt::Int::div(_10, _4);
            _16 = _3 > _17;
            if _16 {
                _19 = T67_AllocError {  };
                _18 = T66_Result::v1(_19);
                return _18;
            }
        }
    }
    _20 = _2 == 0usize;
    if _20 {
        _22 = rt::Int::mul(_3, _4);
        _21 = f223_allocate(_0, _22, _5);
        return _21;
    }
    _23 = rt::Int::mul(_2, _4);
    _24 = rt::Int::mul(_3, _4);
    _6 = f224_reallocate(_0, _1, _23, _24, _5);
    return _6;
}

/// `alloc::alloc::out_of_memory`
pub unsafe fn f183_out_of_memory() -> T68_generated_7f443bcd057b90f4 {
    let mut _0: T68_generated_7f443bcd057b90f4 = rt::zeroed();
    rt::abort();
    return _0;
}

/// `core::str::ends::decode_first`
pub unsafe fn f184_decode_first(mut _0: T1_RefSlice) -> T69_generated_5515cc7a453fbe40 {
    let mut _1: T69_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _2: u32 = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: T69_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _5: T1_RefSlice = rt::zeroed();
    let mut _6: u32 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    _9 = _0.f1;
    _7 = _0.f0;
    _5 = T1_RefSlice { f0: _7, f1: _9 };
    _4 = f225_assemble(_5);
    _2 = _4.f0;
    _3 = _4.f1;
    _6 = f211_from_u32_unchecked(_2);
    _1 = T69_generated_5515cc7a453fbe40 { f0: _6, f1: _3 };
    return _1;
}

/// `core::char::impl-char::to_digit::string-0`
pub static S1_string_0: rt::Static<[u8; 25]> = rt::Static::new(unsafe { *b"the radix is out of range" });

/// `core::panicking::abort`
pub unsafe fn f185_abort(mut _0: T3_RefStr, mut _1: T70_Location) -> T68_generated_7f443bcd057b90f4 {
    let mut _2: T68_generated_7f443bcd057b90f4 = rt::zeroed();
    let mut _3: T3_RefStr = rt::zeroed();
    let mut _4: T1_RefSlice = rt::zeroed();
    let mut _5: T1_RefSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: T70_Location = rt::zeroed();
    let mut _11: T75_LocationText = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _14: usize = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T75_LocationText>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T70_Location>::uninit();
            _9 = (&raw mut storage).cast::<u8>();
            _3 = _0;
            _10 = f226_aborting_caller(_1);
            _9.cast::<T70_Location>().write(_10);
            _8 = _9;
            _11 = f227_text(_8);
            _7.cast::<T75_LocationText>().write(_11);
            _6 = _7;
            _5 = f228_as_bytes(_6);
            _14 = _5.f1;
            _12 = _5.f0;
            _4 = T1_RefSlice { f0: _12, f1: _14 };
            _2 = f229_abort_at(_3, _4);
        }
    }
    return _2;
}

/// `core::char::ascii::impl-char::clamped`
pub unsafe fn f186_clamped(mut _0: *mut u8) -> u8 {
    let mut _1: u8 = rt::zeroed();
    let mut _2: u32 = rt::zeroed();
    let mut _3: u32 = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    _3 = _0.cast::<u32>().read();
    _2 = _3 as u32;
    _4 = _2 < 128u32;
    if _4 {
        _1 = rt::exact!(_2, u32, u8);
    } else {
        _1 = 128u8;
    }
    return _1;
}

/// `core::char::ascii::digit_value`
pub unsafe fn f187_digit_value(mut _0: u8) -> u8 {
    let mut _1: u8 = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    _2 = f230_DIGIT_VALUES();
    _3 = _0 as usize;
    _10 = _2.wrapping_add(_3);
    _1 = _10.read();
    return _1;
}

/// `core::mem::swapping::swap_values<u8>`
pub unsafe fn f188_swap_values(mut _0: *mut u8, mut _1: *mut u8) -> () {
    let mut _2: u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: u8 = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: () = rt::zeroed();
    let mut _7: () = rt::zeroed();
    _3 = _0;
    _2 = _3.read();
    _5 = _1;
    _4 = _5.read();
    _0.write(_4);
    _6 = ();
    _1.write(_2);
    _7 = ();
    return ();
}

/// `core::mem::swapping::swap_bytes`
pub unsafe fn f189_swap_bytes(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
    let mut _3: usize = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: bool = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: rt::Blob<{ 1 }, { 64 }> = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _14: usize = rt::zeroed();
    let mut _15: usize = rt::zeroed();
    let mut _16: *mut u8 = rt::zeroed();
    let mut _17: *mut u8 = rt::zeroed();
    let mut _18: *mut u8 = rt::zeroed();
    let mut _19: usize = rt::zeroed();
    let mut _20: usize = rt::zeroed();
    let mut _21: *mut u8 = rt::zeroed();
    let mut _22: *mut u8 = rt::zeroed();
    let mut _23: rt::Blob<{ 1 }, { 64 }> = rt::zeroed();
    let mut _24: *mut u8 = rt::zeroed();
    let mut _25: () = rt::zeroed();
    let mut _26: () = rt::zeroed();
    let mut _27: bool = rt::zeroed();
    let mut _28: usize = rt::zeroed();
    let mut _29: *mut u8 = rt::zeroed();
    let mut _30: *mut u8 = rt::zeroed();
    let mut _31: rt::Blob<{ 1 }, { 8 }> = rt::zeroed();
    let mut _32: *mut u8 = rt::zeroed();
    let mut _33: *mut u8 = rt::zeroed();
    let mut _34: usize = rt::zeroed();
    let mut _35: usize = rt::zeroed();
    let mut _36: *mut u8 = rt::zeroed();
    let mut _37: *mut u8 = rt::zeroed();
    let mut _38: *mut u8 = rt::zeroed();
    let mut _39: usize = rt::zeroed();
    let mut _40: usize = rt::zeroed();
    let mut _41: *mut u8 = rt::zeroed();
    let mut _42: *mut u8 = rt::zeroed();
    let mut _43: rt::Blob<{ 1 }, { 8 }> = rt::zeroed();
    let mut _44: *mut u8 = rt::zeroed();
    let mut _45: () = rt::zeroed();
    let mut _46: () = rt::zeroed();
    let mut _47: bool = rt::zeroed();
    let mut _48: usize = rt::zeroed();
    let mut _49: *mut u8 = rt::zeroed();
    let mut _50: *mut u8 = rt::zeroed();
    let mut _51: rt::Blob<{ 1 }, { 1 }> = rt::zeroed();
    let mut _52: *mut u8 = rt::zeroed();
    let mut _53: *mut u8 = rt::zeroed();
    let mut _54: usize = rt::zeroed();
    let mut _55: usize = rt::zeroed();
    let mut _56: *mut u8 = rt::zeroed();
    let mut _57: *mut u8 = rt::zeroed();
    let mut _58: *mut u8 = rt::zeroed();
    let mut _59: usize = rt::zeroed();
    let mut _60: usize = rt::zeroed();
    let mut _61: *mut u8 = rt::zeroed();
    let mut _62: *mut u8 = rt::zeroed();
    let mut _63: rt::Blob<{ 1 }, { 1 }> = rt::zeroed();
    let mut _64: *mut u8 = rt::zeroed();
    let mut _65: () = rt::zeroed();
    let mut _66: () = rt::zeroed();
    _3 = 0usize;
    _4 = size_of::<rt::Blob<{ 1 }, { 64 }>>();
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
                _11 = _22.cast::<rt::Blob<{ 1 }, { 64 }>>().read();
                _24 = _10;
                _23 = _24.cast::<rt::Blob<{ 1 }, { 64 }>>().read();
                _9.cast::<rt::Blob<{ 1 }, { 64 }>>().write(_23);
                _25 = ();
                _10.cast::<rt::Blob<{ 1 }, { 64 }>>().write(_11);
                _26 = ();
                _3 = rt::Int::add(_3, _4);
            } else {
                break 'b0;
            }
        }
    }
    _5 = size_of::<rt::Blob<{ 1 }, { 8 }>>();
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
                _31 = _42.cast::<rt::Blob<{ 1 }, { 8 }>>().read();
                _44 = _30;
                _43 = _44.cast::<rt::Blob<{ 1 }, { 8 }>>().read();
                _29.cast::<rt::Blob<{ 1 }, { 8 }>>().write(_43);
                _45 = ();
                _30.cast::<rt::Blob<{ 1 }, { 8 }>>().write(_31);
                _46 = ();
                _3 = rt::Int::add(_3, _5);
            } else {
                break 'b2;
            }
        }
    }
    _6 = size_of::<rt::Blob<{ 1 }, { 1 }>>();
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
                _51 = _62.cast::<rt::Blob<{ 1 }, { 1 }>>().read();
                _64 = _50;
                _63 = _64.cast::<rt::Blob<{ 1 }, { 1 }>>().read();
                _49.cast::<rt::Blob<{ 1 }, { 1 }>>().write(_63);
                _65 = ();
                _50.cast::<rt::Blob<{ 1 }, { 1 }>>().write(_51);
                _66 = ();
                _3 = rt::Int::add(_3, _6);
            } else {
                break 'b4;
            }
        }
    }
    return ();
}

/// `alloc::alloc::LEDGER`
pub static S2_LEDGER: rt::Static<T76_Ledger> = rt::Static::new(unsafe { T76_Ledger { f0: 0u8 } });

/// `alloc::alloc::take`
pub unsafe fn f190_take(mut _0: usize, mut _1: usize) -> T66_Result {
    let mut _2: T66_Result = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: T66_Result = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    _3 = _0 == 0usize;
    if _3 {
        _6 = core::ptr::without_provenance_mut::<u8>(0usize);
        _5 = _6.with_addr(_1);
        _4 = T66_Result::v0(_5);
        return _4;
    }
    _2 = f231_extern_allocate(_0, _1);
    return _2;
}

/// `core::slice::element<alloc::object::BoxDyn<()>>`
pub unsafe fn f191_element(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T26_BoxDyn>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _8 = _3.with_addr(_4);
    _2 = _8;
    return _2;
}

/// `alloc::vec::buffer::grow_to<i32, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f192_grow_to(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> *mut u8 {
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: T16_Global = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: T16_Global = rt::zeroed();
    _5 = size_of::<i32>();
    _6 = align_of::<i32>();
    {
        let mut storage = core::mem::MaybeUninit::<T16_Global>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        _9 = _0;
        _10 = _9.cast::<T16_Global>().read();
        _7.cast::<T16_Global>().write(_10);
        _11 = _7;
        _12 = _1;
        _8 = f134_resize_or_abort(_11, _12, _2, _3, _5, _6);
        _14 = _7.cast::<T16_Global>().read();
        _0.cast::<T16_Global>().write(_14);
        _13 = ();
        _4 = _8;
    }
    return _4;
}

/// `alloc::vec::slot<i32>`
pub unsafe fn f193_slot(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<i32>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _2 = _3.with_addr(_4);
    return _2;
}

/// `boundary::impl-Shape-for-Boxes::grow::closure-1::FnOnce::call_once`
pub unsafe fn f194_call_once(mut _0: T58_closure_1, mut _1: T71_generated_f8fa5e1c5000811a) -> bool {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: i32 = rt::zeroed();
    let mut _7: i32 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    _2 = _1.f0;
    _5 = _2;
    _4 = f154_deref(_5);
    _6 = _4.cast::<i32>().read();
    _8 = _0.f0;
    _7 = _8.cast::<i32>().read();
    _3 = _6 < _7;
    return _3;
}

/// `core::ops::impl-Drop-for-T::drop<boundary::impl-Shape-for-Boxes::grow::closure-1<non_null>>`
pub unsafe fn f195_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `alloc::alloc::allocate_one<i32>`
pub unsafe fn f196_allocate_one() -> *mut u8 {
    let mut _0: *mut u8 = rt::zeroed();
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: usize = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    _2 = size_of::<i32>();
    _3 = align_of::<i32>();
    _1 = f141_allocate_bytes(_2, _3);
    _0 = _1;
    return _0;
}

/// `alloc::boxed::impl-Drop-for-Box-T-A::drop<i32, alloc::alloc::Global, impl core::ops::impl-Drop-for-T<i32>, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<alloc::alloc::Global>>`
pub unsafe fn f197_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: () = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _9: () = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _14: () = rt::zeroed();
    _1 = _0;
    _2 = _1.cast::<*mut u8>().read();
    _3 = _2;
    _10 = _3;
    _4 = f232_drop(_10);
    _5 = _1.wrapping_add(rt::pick(4, 8));
    _6 = _2;
    _7 = size_of::<i32>();
    _8 = align_of::<i32>();
    _9 = f155_deallocate(_5, _6, _7, _8);
    _10 = _0.wrapping_add(rt::pick(4, 8));
    _14 = f106_drop(_10);
    return ();
}

/// `boundary::Square::impl-Drop::drop`
pub unsafe fn f198_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `boundary::Boxes::impl-Drop::drop`
pub unsafe fn f199_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    _1 = _0;
    _5 = f233_drop(_1);
    _1 = _0.wrapping_add(rt::pick(12, 24));
    _5 = f148_drop(_1);
    return ();
}

/// `boundary::count_cases::closure-1::Drop::drop`
pub unsafe fn f200_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `alloc::alloc::deallocate_bytes`
pub unsafe fn f201_deallocate_bytes(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> () {
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    _4 = S2_LEDGER.get();
    _3 = _4;
    _5 = f207_give_back(_0, _1, _2);
    return ();
}

/// `core::slice::from_raw_parts<i32>`
pub unsafe fn f202_from_raw_parts(mut _0: *mut u8, mut _1: usize) -> T61_RefSlice {
    let mut _2: T61_RefSlice = rt::zeroed();
    let mut _3: T61_RefSlice = rt::zeroed();
    let mut _4: T61_RefSlice = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _8: usize = rt::zeroed();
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

/// `core::slice::iter::impl-Iterator-for-Iter-a-T::next<i32>`
pub unsafe fn f203_next(mut _0: *mut u8) -> T11_Option {
    let mut _1: T11_Option = rt::zeroed();
    let mut _2: T61_RefSlice = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: T11_Option = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    let mut _16: *mut u8 = rt::zeroed();
    _2 = _0.cast::<T61_RefSlice>().read();
    _3 = _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _5 = _2.f1;
    _4 = _3 >= _5;
    if _4 {
        _6 = T11_Option::v0();
        return _6;
    }
    _7 = rt::Int::add(_3, 1usize);
    _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_7);
    _9 = _3;
    _12 = _2.f1;
    _10 = _2.f0;
    _12 = rt::Int::sub(_12, _9);
    _12 = rt::Int::sub(_12, 1usize);
    _16 = _10.cast::<i32>().wrapping_add(_9).cast::<u8>();
    _8 = _16;
    _1 = T11_Option::v1(_8);
    return _1;
}

/// `boundary::impl-Shape-for-Boxes::area::closure-1::FnMut::call_mut`
pub unsafe fn f204_call_mut(mut _0: *mut u8, mut _1: T72_generated_5515cc7a453fbe40) -> i32 {
    let mut _2: i32 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: i32 = rt::zeroed();
    let mut _5: i32 = rt::zeroed();
    _2 = _1.f0;
    _3 = _1.f1;
    _5 = _3.cast::<i32>().read();
    _4 = f234_wrapping_add(_2, _5);
    return _4;
}

/// `core::ops::impl-Drop-for-T::drop<boundary::impl-Shape-for-Boxes::area::closure-1>`
pub unsafe fn f205_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `core::slice::iter::Iter::impl-Drop::drop<i32>`
pub unsafe fn f206_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `alloc::alloc::give_back`
pub unsafe fn f207_give_back(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> () {
    let mut _3: bool = rt::zeroed();
    let mut _4: () = rt::zeroed();
    _3 = _1 == 0usize;
    if _3 {
        return ();
    }
    _4 = f235_extern_deallocate(_0, _1, _2);
    return ();
}

/// `core::str::utf8::automaton::ROWS::promoted-0`
pub static S3_promoted_0: rt::Static<[u64; 256]> = rt::Static::new(unsafe { [384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 5067374519672832u64, 5067374519672832u64, 5067374519672832u64, 5067374519672832u64, 5067374519672832u64, 5067374519672832u64, 5067374519672832u64, 5067374519672832u64, 5067374519672832u64, 5067374519672832u64, 5067374519672832u64, 5067374519672832u64, 5067374519672832u64, 5067374519672832u64, 5067374519672832u64, 5067374519672832u64, 79989776080896u64, 79989776080896u64, 79989776080896u64, 79989776080896u64, 79989776080896u64, 79989776080896u64, 79989776080896u64, 79989776080896u64, 79989776080896u64, 79989776080896u64, 79989776080896u64, 79989776080896u64, 79989776080896u64, 79989776080896u64, 79989776080896u64, 79989776080896u64, 79178027261952u64, 79178027261952u64, 79178027261952u64, 79178027261952u64, 79178027261952u64, 79178027261952u64, 79178027261952u64, 79178027261952u64, 79178027261952u64, 79178027261952u64, 79178027261952u64, 79178027261952u64, 79178027261952u64, 79178027261952u64, 79178027261952u64, 79178027261952u64, 79178027261952u64, 79178027261952u64, 79178027261952u64, 79178027261952u64, 79178027261952u64, 79178027261952u64, 79178027261952u64, 79178027261952u64, 79178027261952u64, 79178027261952u64, 79178027261952u64, 79178027261952u64, 79178027261952u64, 79178027261952u64, 79178027261952u64, 79178027261952u64, 0u64, 0u64, 768u64, 768u64, 768u64, 768u64, 768u64, 768u64, 768u64, 768u64, 768u64, 768u64, 768u64, 768u64, 768u64, 768u64, 768u64, 768u64, 768u64, 768u64, 768u64, 768u64, 768u64, 768u64, 768u64, 768u64, 768u64, 768u64, 768u64, 768u64, 768u64, 768u64, 1920u64, 1152u64, 1152u64, 1152u64, 1152u64, 1152u64, 1152u64, 1152u64, 1152u64, 1152u64, 1152u64, 1152u64, 1152u64, 2304u64, 1152u64, 1152u64, 2688u64, 1536u64, 1536u64, 1536u64, 3072u64, 0u64, 0u64, 0u64, 0u64, 0u64, 0u64, 0u64, 0u64, 0u64, 0u64, 0u64] });

/// `core::slice::ascii::runs::is_ascii_stride`
pub unsafe fn f208_is_ascii_stride(mut _0: T1_RefSlice, mut _1: usize) -> bool {
    let mut _2: bool = rt::zeroed();
    let mut _3: V77 = rt::zeroed();
    let mut _4: V77 = rt::zeroed();
    let mut _5: V78 = rt::zeroed();
    let mut _6: V77 = rt::zeroed();
    let mut _7: T1_RefSlice = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: V77 = rt::zeroed();
    let mut _11: T1_RefSlice = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    let mut _13: usize = rt::zeroed();
    let mut _14: V77 = rt::zeroed();
    let mut _15: T1_RefSlice = rt::zeroed();
    let mut _16: usize = rt::zeroed();
    let mut _17: V77 = rt::zeroed();
    let mut _18: T1_RefSlice = rt::zeroed();
    let mut _19: V77 = rt::zeroed();
    let mut _20: V77 = rt::zeroed();
    let mut _21: u64 = rt::zeroed();
    let mut _22: *mut u8 = rt::zeroed();
    let mut _24: usize = rt::zeroed();
    _24 = _0.f1;
    _22 = _0.f0;
    _7 = T1_RefSlice { f0: _22, f1: _24 };
    _9 = rt::Int::mul(3usize, 32usize);
    _8 = rt::Int::sub(_1, _9);
    _6 = f236_read_lanes(_7, _8);
    _24 = _0.f1;
    _22 = _0.f0;
    _11 = T1_RefSlice { f0: _22, f1: _24 };
    _13 = rt::Int::mul(2usize, 32usize);
    _12 = rt::Int::sub(_1, _13);
    _10 = f236_read_lanes(_11, _12);
    _3 = V77(core::array::from_fn(|i| { _6.0[i] | _10.0[i] }));
    _24 = _0.f1;
    _22 = _0.f0;
    _15 = T1_RefSlice { f0: _22, f1: _24 };
    _16 = rt::Int::sub(_1, 32usize);
    _14 = f236_read_lanes(_15, _16);
    _24 = _0.f1;
    _22 = _0.f0;
    _18 = T1_RefSlice { f0: _22, f1: _24 };
    _17 = f236_read_lanes(_18, _1);
    _4 = V77(core::array::from_fn(|i| { _14.0[i] | _17.0[i] }));
    _19 = V77(core::array::from_fn(|i| { _3.0[i] | _4.0[i] }));
    _20 = V77(core::array::from_fn(|i| { 128u8 }));
    _5 = V78(core::array::from_fn(|i| { if { _19.0[i] >= _20.0[i] } { !(0 as i8) } else { 0 } }));
    _21 = rt::bitmask(_5.0, |it| it.leading_zeros() == 0);
    _2 = _21 == 0u64;
    return _2;
}

/// `core::str::utf8::is_continuation`
pub unsafe fn f209_is_continuation(mut _0: u8) -> bool {
    let mut _1: bool = rt::zeroed();
    let mut _2: u8 = rt::zeroed();
    _2 = rt::Int::shr(_0, 6i32 as u64);
    _1 = _2 == 2u8;
    return _1;
}

/// `core::hash::fold::read_u64`
pub unsafe fn f210_read_u64(mut _0: T1_RefSlice, mut _1: usize) -> u64 {
    let mut _2: u64 = rt::zeroed();
    let mut _3: u64 = rt::zeroed();
    let mut _4: u16 = rt::zeroed();
    let mut _5: T1_RefSlice = rt::zeroed();
    let mut _6: () = rt::zeroed();
    let mut _7: T79_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _8: T1_RefSlice = rt::zeroed();
    let mut _9: bool = rt::zeroed();
    let mut _10: u64 = rt::zeroed();
    let mut _11: T1_RefSlice = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _14: usize = rt::zeroed();
    _14 = _0.f1;
    _12 = _0.f0;
    _5 = T1_RefSlice { f0: _12, f1: _14 };
    _6 = f237_are_bytes(_5);
    _14 = _0.f1;
    _12 = _0.f0;
    _8 = T1_RefSlice { f0: _12, f1: _14 };
    _7 = f238_load_u64(_8, _1);
    _3 = _7.f0;
    _4 = _7.f1;
    _9 = _4 == 1u16;
    if _9 {
        _10 = _3;
        return _10;
    }
    _14 = _0.f1;
    _12 = _0.f0;
    _11 = T1_RefSlice { f0: _12, f1: _14 };
    _2 = f239_gather_u64(_11, _1);
    return _2;
}

/// `core::char::impl-char::from_u32_unchecked`
pub unsafe fn f211_from_u32_unchecked(mut _0: u32) -> u32 {
    let mut _1: u32 = rt::zeroed();
    _1 = _0;
    return _1;
}

/// `core::iter::counting::first<non_null, core::slice::iter::Iter<u8>, impl core::slice::iter::impl-Iterator-for-Iter-a-T<u8>>`
pub unsafe fn f212_first(mut _0: *mut u8) -> T11_Option {
    let mut _1: T11_Option = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    _2 = _0;
    _1 = f59_next(_2);
    return _1;
}

/// `core::mem::replace<usize>`
pub unsafe fn f213_replace(mut _0: *mut u8, mut _1: usize) -> usize {
    let mut _2: usize = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: () = rt::zeroed();
    _3 = _0;
    _5 = _3;
    _4 = _5.cast::<usize>().read();
    _3.cast::<usize>().write(_1);
    _6 = ();
    _2 = _4;
    return _2;
}

/// `core::slice::iter::impl-Iterator-for-Iter-a-T::nth<u8, impl core::ops::impl-Drop-for-T<non_null>>`
pub unsafe fn f214_nth(mut _0: *mut u8, mut _1: usize) -> T11_Option {
    let mut _2: T11_Option = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: () = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    _3 = _0;
    _4 = f240_pass_front(_3, _1);
    _5 = _0;
    _2 = f59_next(_5);
    return _2;
}

/// `core::slice::views::empty_mut<u8>`
pub unsafe fn f215_empty_mut() -> T5_MutSlice {
    let mut _0: T5_MutSlice = rt::zeroed();
    let mut _1: T5_MutSlice = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T5_MutSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    _3 = core::ptr::without_provenance_mut::<u8>(0usize);
    _4 = align_of::<[u8; 0]>();
    _2 = _3.with_addr(_4);
    _6 = _2;
    _5 = T5_MutSlice { f0: _6, f1: 0usize };
    _9 = _5.f1;
    _7 = _5.f0;
    _1 = T5_MutSlice { f0: _7, f1: _9 };
    _9 = _1.f1;
    _7 = _1.f0;
    _0 = T5_MutSlice { f0: _7, f1: _9 };
    return _0;
}

/// `core::clone::copy_in_bulk<u8>`
pub unsafe fn f216_copy_in_bulk(mut _0: T65_MutSlice, mut _1: T1_RefSlice) -> bool {
    let mut _2: bool = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T80_RefSlice = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: bool = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _10: T65_MutSlice = rt::zeroed();
    let mut _11: T1_RefSlice = rt::zeroed();
    let mut _12: () = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _15: usize = rt::zeroed();
    _15 = _0.f1;
    _13 = _0.f0;
    _5 = T80_RefSlice { f0: _13, f1: _15 };
    _4 = f241_len(_5);
    _6 = f17_len(_1);
    _3 = _4 != _6;
    if _3 {
        return false;
    }
    _8 = f17_len(_1);
    _7 = _8 == 0usize;
    if _7 {
        return true;
    }
    _15 = _1.f1;
    _13 = _1.f0;
    _11 = T1_RefSlice { f0: _13, f1: _15 };
    _15 = _0.f1;
    _13 = _0.f0;
    _10 = T65_MutSlice { f0: _13, f1: _15 };
    _12 = f242_copy_from(_10, _11);
    _2 = true;
    return _2;
}

/// `alloc::vec::editing::impl-Vec-T-A::extend_from_slice::closure-1::FnOnce::call_once<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::clone::impl-Clone-for-T<u8>>`
pub unsafe fn f217_call_once(mut _0: T54_closure_1, mut _1: T74_generated_f8fa5e1c5000811a) -> T39_Vec {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: T39_Vec = rt::zeroed();
    let mut _4: T39_Vec = rt::zeroed();
    let mut _5: T39_Vec = rt::zeroed();
    let mut _6: T1_RefSlice = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T54_closure_1>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<T54_closure_1>().write(_0);
        _3 = _1.f0;
        _5 = _3;
        _9 = _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
        _7 = _2.cast::<*mut u8>().read();
        _6 = T1_RefSlice { f0: _7, f1: _9 };
        _4 = f243_with_clones(_5, _6);
        return _4;
    }
    rt::unreachable()
}

/// `alloc::vec::buffer::make_room<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f218_make_room(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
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
        _7 = f244_larger_capacity(_3, _4, _2, _8);
        _10 = _0.cast::<*mut u8>().read();
        _9 = f245_grow_to(_1, _10, _4, _7);
        _0.cast::<*mut u8>().write(_9);
        _0.wrapping_add(rt::pick(4, 8)).cast::<usize>().write(_7);
    }
    return ();
}

/// `alloc::vec::clone_at<u8, impl core::clone::impl-Clone-for-T<u8>>`
pub unsafe fn f219_clone_at(mut _0: T1_RefSlice, mut _1: usize) -> u8 {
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
    _2 = f246_clone(_3);
    return _2;
}

/// `os::lock::queue::wait_for`
pub unsafe fn f220_wait_for(mut _0: *mut u8) -> () {
    let mut _1: bool = rt::zeroed();
    let mut _2: u32 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: () = rt::zeroed();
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
pub unsafe fn f221_signal(mut _0: *mut u8) -> () {
    let mut _1: () = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: () = rt::zeroed();
    _1 = core::sync::atomic::AtomicU32::from_ptr(_0.cast()).store(1u32, core::sync::atomic::Ordering::Release);
    _2 = _0;
    _3 = rt::wake(_2);
    return ();
}

/// `os::lock::word::attempt`
pub unsafe fn f222_attempt(mut _0: *mut u8, mut _1: u32) -> bool {
    let mut _2: bool = rt::zeroed();
    let mut _3: u32 = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: bool = rt::zeroed();
    let mut _6: bool = rt::zeroed();
    let mut _7: u32 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: () = rt::zeroed();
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

/// `alloc::alloc::impl-Allocator-for-Global::allocate`
pub unsafe fn f223_allocate(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> T66_Result {
    let mut _3: T66_Result = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    _5 = S2_LEDGER.get();
    _4 = _5;
    _3 = f190_take(_1, _2);
    return _3;
}

/// `alloc::alloc::impl-Allocator-for-Global::reallocate`
pub unsafe fn f224_reallocate(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize, mut _4: usize) -> T66_Result {
    let mut _5: T66_Result = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    _7 = S2_LEDGER.get();
    _6 = _7;
    _5 = f247_resize(_1, _2, _3, _4);
    return _5;
}

/// `core::str::ends::assemble`
pub unsafe fn f225_assemble(mut _0: T1_RefSlice) -> T69_generated_5515cc7a453fbe40 {
    let mut _1: T69_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _2: u32 = rt::zeroed();
    let mut _3: u32 = rt::zeroed();
    let mut _4: u32 = rt::zeroed();
    let mut _5: T1_RefSlice = rt::zeroed();
    let mut _6: bool = rt::zeroed();
    let mut _7: T69_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _8: u32 = rt::zeroed();
    let mut _9: T1_RefSlice = rt::zeroed();
    let mut _10: bool = rt::zeroed();
    let mut _11: T69_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _12: u32 = rt::zeroed();
    let mut _13: u32 = rt::zeroed();
    let mut _14: u32 = rt::zeroed();
    let mut _15: u32 = rt::zeroed();
    let mut _16: u32 = rt::zeroed();
    let mut _17: u32 = rt::zeroed();
    let mut _18: T1_RefSlice = rt::zeroed();
    let mut _19: bool = rt::zeroed();
    let mut _20: T69_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _21: u32 = rt::zeroed();
    let mut _22: u32 = rt::zeroed();
    let mut _23: u32 = rt::zeroed();
    let mut _24: u32 = rt::zeroed();
    let mut _25: u32 = rt::zeroed();
    let mut _26: u32 = rt::zeroed();
    let mut _27: u32 = rt::zeroed();
    let mut _28: u32 = rt::zeroed();
    let mut _29: u32 = rt::zeroed();
    let mut _30: u32 = rt::zeroed();
    let mut _31: T1_RefSlice = rt::zeroed();
    let mut _32: *mut u8 = rt::zeroed();
    let mut _34: usize = rt::zeroed();
    _34 = _0.f1;
    _32 = _0.f0;
    _5 = T1_RefSlice { f0: _32, f1: _34 };
    _2 = f248_byte(_5, 0usize);
    _6 = _2 < 128u32;
    if _6 {
        _7 = T69_generated_5515cc7a453fbe40 { f0: _2, f1: 1usize };
        return _7;
    }
    _34 = _0.f1;
    _32 = _0.f0;
    _9 = T1_RefSlice { f0: _32, f1: _34 };
    _8 = f248_byte(_9, 1usize);
    _3 = rt::Int::rem(_8, 64u32);
    _10 = _2 < 224u32;
    if _10 {
        _14 = rt::Int::rem(_2, 32u32);
        _13 = rt::Int::mul(_14, 64u32);
        _12 = rt::Int::add(_13, _3);
        _11 = T69_generated_5515cc7a453fbe40 { f0: _12, f1: 2usize };
        return _11;
    }
    _15 = rt::Int::mul(_3, 64u32);
    _34 = _0.f1;
    _32 = _0.f0;
    _18 = T1_RefSlice { f0: _32, f1: _34 };
    _17 = f248_byte(_18, 2usize);
    _16 = rt::Int::rem(_17, 64u32);
    _4 = rt::Int::add(_15, _16);
    _19 = _2 < 240u32;
    if _19 {
        _23 = rt::Int::rem(_2, 16u32);
        _22 = rt::Int::mul(_23, 4096u32);
        _21 = rt::Int::add(_22, _4);
        _20 = T69_generated_5515cc7a453fbe40 { f0: _21, f1: 3usize };
        return _20;
    }
    _27 = rt::Int::rem(_2, 8u32);
    _26 = rt::Int::mul(_27, 262144u32);
    _28 = rt::Int::mul(_4, 64u32);
    _25 = rt::Int::add(_26, _28);
    _34 = _0.f1;
    _32 = _0.f0;
    _31 = T1_RefSlice { f0: _32, f1: _34 };
    _30 = f248_byte(_31, 3usize);
    _29 = rt::Int::rem(_30, 64u32);
    _24 = rt::Int::add(_25, _29);
    _1 = T69_generated_5515cc7a453fbe40 { f0: _24, f1: 4usize };
    return _1;
}

/// `core::panicking::aborting_caller`
pub unsafe fn f226_aborting_caller(mut _0: T70_Location) -> T70_Location {
    let mut _1: T70_Location = rt::zeroed();
    _1 = _0;
    return _1;
}

/// `core::panicking::impl-Location::text`
pub unsafe fn f227_text(mut _0: *mut u8) -> T75_LocationText {
    let mut _1: T75_LocationText = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: T81_generated_5515cc7a453fbe40 = rt::zeroed();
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
    let mut _15: T50_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _16: T1_RefSlice = rt::zeroed();
    let mut _17: T50_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _18: usize = rt::zeroed();
    let mut _19: usize = rt::zeroed();
    let mut _20: u8 = rt::zeroed();
    let mut _21: usize = rt::zeroed();
    let mut _22: T5_MutSlice = rt::zeroed();
    let mut _23: *mut u8 = rt::zeroed();
    let mut _24: *mut u8 = rt::zeroed();
    let mut _25: usize = rt::zeroed();
    let mut _26: T1_RefSlice = rt::zeroed();
    let mut _27: usize = rt::zeroed();
    let mut _28: T5_MutSlice = rt::zeroed();
    let mut _29: *mut u8 = rt::zeroed();
    let mut _30: *mut u8 = rt::zeroed();
    let mut _31: usize = rt::zeroed();
    let mut _32: u64 = rt::zeroed();
    let mut _33: u64 = rt::zeroed();
    let mut _34: usize = rt::zeroed();
    let mut _35: T5_MutSlice = rt::zeroed();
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
        _4 = T81_generated_5515cc7a453fbe40 { f0: _5, f1: 0usize };
        _6 = _4.f0;
        _2.cast::<[u8; 277]>().write(_6);
        _3 = _4.f1;
        'b0: {
            'b1: {
                _45 = <T70_Location as rt::Enum>::variant(_0);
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
                    _12 = f249_bytes_of(_7);
                    _9.cast::<[u8; 256]>().write(_12);
                    _14 = _9;
                    _13 = _14;
                    _44 = 256usize;
                    _10 = T1_RefSlice { f0: _13, f1: _44 };
                    _17 = f109_split_at(_10, 1usize);
                    _16 = _17.f1;
                    _19 = 0usize;
                    _48 = _9.wrapping_add(_19);
                    _20 = _48.read();
                    _18 = _20 as usize;
                    _15 = f109_split_at(_16, _18);
                    _11 = _15.f0;
                    _24 = _2;
                    _23 = _24;
                    _44 = 277usize;
                    _22 = T5_MutSlice { f0: _23, f1: _44 };
                    _25 = _3;
                    _44 = _11.f1;
                    _42 = _11.f0;
                    _26 = T1_RefSlice { f0: _42, f1: _44 };
                    _21 = f250_append(_22, _25, _26);
                    _3 = _21;
                    _30 = _2;
                    _29 = _30;
                    _44 = 277usize;
                    _28 = T5_MutSlice { f0: _29, f1: _44 };
                    _31 = _3;
                    _33 = rt::Int::shr(_8, 32i32 as u64);
                    _32 = rt::Int::add(_33, 1u64);
                    _27 = f251_append_number(_28, _31, _32);
                    _3 = _27;
                    _37 = _2;
                    _36 = _37;
                    _44 = 277usize;
                    _35 = T5_MutSlice { f0: _36, f1: _44 };
                    _38 = _3;
                    _40 = _8 & 4294967295u64;
                    _39 = rt::Int::add(_40, 1u64);
                    _34 = f251_append_number(_35, _38, _39);
                    _3 = _34;
                }
                break 'b0;
            }
        }
        _41 = _2.cast::<[u8; 277]>().read();
        _1 = T75_LocationText { f0: _41, f1: _3 };
    }
    return _1;
}

/// `core::panicking::impl-LocationText::as_bytes`
pub unsafe fn f228_as_bytes(mut _0: *mut u8) -> T1_RefSlice {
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
    let mut _14: T50_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _15: T1_RefSlice = rt::zeroed();
    let mut _16: *mut u8 = rt::zeroed();
    let mut _18: usize = rt::zeroed();
    _5 = _0.wrapping_add(rt::pick(4, 8));
    _4 = _5;
    _18 = 277usize;
    _3 = T1_RefSlice { f0: _4, f1: _18 };
    _8 = _0.cast::<usize>().read();
    _9 = f17_len(_3);
    _7 = _8 <= _9;
    if _7 {
        {
            let mut storage = core::mem::MaybeUninit::<T50_generated_5515cc7a453fbe40>::uninit();
            _11 = (&raw mut storage).cast::<u8>();
            _12 = _3;
            _13 = _0.cast::<usize>().read();
            _14 = f109_split_at(_12, _13);
            _11.cast::<T50_generated_5515cc7a453fbe40>().write(_14);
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
pub unsafe fn f229_abort_at(mut _0: T3_RefStr, mut _1: T1_RefSlice) -> T68_generated_7f443bcd057b90f4 {
    let mut _2: T68_generated_7f443bcd057b90f4 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T1_RefSlice = rt::zeroed();
    let mut _6: [u8; 1024] = rt::zeroed();
    let mut _7: T5_MutSlice = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: T1_RefSlice = rt::zeroed();
    let mut _11: T1_RefSlice = rt::zeroed();
    let mut _12: T3_RefStr = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _14: T1_RefSlice = rt::zeroed();
    let mut _15: bool = rt::zeroed();
    let mut _16: usize = rt::zeroed();
    let mut _17: usize = rt::zeroed();
    let mut _18: T5_MutSlice = rt::zeroed();
    let mut _19: *mut u8 = rt::zeroed();
    let mut _20: *mut u8 = rt::zeroed();
    let mut _21: usize = rt::zeroed();
    let mut _22: T1_RefSlice = rt::zeroed();
    let mut _23: T1_RefSlice = rt::zeroed();
    let mut _24: T3_RefStr = rt::zeroed();
    let mut _25: *mut u8 = rt::zeroed();
    let mut _26: T1_RefSlice = rt::zeroed();
    let mut _27: usize = rt::zeroed();
    let mut _28: T5_MutSlice = rt::zeroed();
    let mut _29: *mut u8 = rt::zeroed();
    let mut _30: *mut u8 = rt::zeroed();
    let mut _31: usize = rt::zeroed();
    let mut _32: T1_RefSlice = rt::zeroed();
    let mut _33: T1_RefSlice = rt::zeroed();
    let mut _34: T3_RefStr = rt::zeroed();
    let mut _35: *mut u8 = rt::zeroed();
    let mut _36: T1_RefSlice = rt::zeroed();
    let mut _37: usize = rt::zeroed();
    let mut _38: T5_MutSlice = rt::zeroed();
    let mut _39: *mut u8 = rt::zeroed();
    let mut _40: *mut u8 = rt::zeroed();
    let mut _41: usize = rt::zeroed();
    let mut _42: T1_RefSlice = rt::zeroed();
    let mut _43: usize = rt::zeroed();
    let mut _44: T5_MutSlice = rt::zeroed();
    let mut _45: *mut u8 = rt::zeroed();
    let mut _46: *mut u8 = rt::zeroed();
    let mut _47: usize = rt::zeroed();
    let mut _48: T1_RefSlice = rt::zeroed();
    let mut _49: T1_RefSlice = rt::zeroed();
    let mut _50: T3_RefStr = rt::zeroed();
    let mut _51: *mut u8 = rt::zeroed();
    let mut _52: T1_RefSlice = rt::zeroed();
    let mut _53: usize = rt::zeroed();
    let mut _54: T5_MutSlice = rt::zeroed();
    let mut _55: *mut u8 = rt::zeroed();
    let mut _56: *mut u8 = rt::zeroed();
    let mut _57: usize = rt::zeroed();
    let mut _58: T1_RefSlice = rt::zeroed();
    let mut _59: T1_RefSlice = rt::zeroed();
    let mut _60: usize = rt::zeroed();
    let mut _61: T5_MutSlice = rt::zeroed();
    let mut _62: *mut u8 = rt::zeroed();
    let mut _63: *mut u8 = rt::zeroed();
    let mut _64: usize = rt::zeroed();
    let mut _65: T1_RefSlice = rt::zeroed();
    let mut _66: T1_RefSlice = rt::zeroed();
    let mut _67: T3_RefStr = rt::zeroed();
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
    let mut _78: T68_generated_7f443bcd057b90f4 = rt::zeroed();
    let mut _79: T50_generated_5515cc7a453fbe40 = rt::zeroed();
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
        _7 = T5_MutSlice { f0: _8, f1: _82 };
        _13 = S4_string_0.get();
        _82 = 8usize;
        _14 = T1_RefSlice { f0: _13, f1: _82 };
        _12 = T3_RefStr { f0: _14 };
        _11 = f252_as_bytes(_12);
        _82 = _11.f1;
        _80 = _11.f0;
        _10 = T1_RefSlice { f0: _80, f1: _82 };
        _4 = f250_append(_7, 0usize, _10);
        _16 = f17_len(_1);
        _15 = _16 == 0usize;
        if _15 {
            _20 = _3;
            _19 = _20;
            _82 = 1024usize;
            _18 = T5_MutSlice { f0: _19, f1: _82 };
            _21 = _4;
            _25 = S5_string_1.get();
            _82 = 2usize;
            _26 = T1_RefSlice { f0: _25, f1: _82 };
            _24 = T3_RefStr { f0: _26 };
            _23 = f252_as_bytes(_24);
            _82 = _23.f1;
            _80 = _23.f0;
            _22 = T1_RefSlice { f0: _80, f1: _82 };
            _17 = f250_append(_18, _21, _22);
            _4 = _17;
        } else {
            _30 = _3;
            _29 = _30;
            _82 = 1024usize;
            _28 = T5_MutSlice { f0: _29, f1: _82 };
            _31 = _4;
            _35 = S6_string_2.get();
            _82 = 4usize;
            _36 = T1_RefSlice { f0: _35, f1: _82 };
            _34 = T3_RefStr { f0: _36 };
            _33 = f252_as_bytes(_34);
            _82 = _33.f1;
            _80 = _33.f0;
            _32 = T1_RefSlice { f0: _80, f1: _82 };
            _27 = f250_append(_28, _31, _32);
            _4 = _27;
            _40 = _3;
            _39 = _40;
            _82 = 1024usize;
            _38 = T5_MutSlice { f0: _39, f1: _82 };
            _41 = _4;
            _82 = _1.f1;
            _80 = _1.f0;
            _42 = T1_RefSlice { f0: _80, f1: _82 };
            _37 = f250_append(_38, _41, _42);
            _4 = _37;
            _46 = _3;
            _45 = _46;
            _82 = 1024usize;
            _44 = T5_MutSlice { f0: _45, f1: _82 };
            _47 = _4;
            _51 = S7_string_3.get();
            _82 = 2usize;
            _52 = T1_RefSlice { f0: _51, f1: _82 };
            _50 = T3_RefStr { f0: _52 };
            _49 = f252_as_bytes(_50);
            _82 = _49.f1;
            _80 = _49.f0;
            _48 = T1_RefSlice { f0: _80, f1: _82 };
            _43 = f250_append(_44, _47, _48);
            _4 = _43;
        }
        _56 = _3;
        _55 = _56;
        _82 = 1024usize;
        _54 = T5_MutSlice { f0: _55, f1: _82 };
        _57 = _4;
        _59 = f252_as_bytes(_0);
        _82 = _59.f1;
        _80 = _59.f0;
        _58 = T1_RefSlice { f0: _80, f1: _82 };
        _53 = f250_append(_54, _57, _58);
        _4 = _53;
        _63 = _3;
        _62 = _63;
        _82 = 1024usize;
        _61 = T5_MutSlice { f0: _62, f1: _82 };
        _64 = _4;
        _68 = S8_string_4.get();
        _82 = 1usize;
        _69 = T1_RefSlice { f0: _68, f1: _82 };
        _67 = T3_RefStr { f0: _69 };
        _66 = f252_as_bytes(_67);
        _82 = _66.f1;
        _80 = _66.f0;
        _65 = T1_RefSlice { f0: _80, f1: _82 };
        _60 = f250_append(_61, _64, _65);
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
                _75 = f17_len(_5);
                _73 = _74 <= _75;
                if _73 {
                } else {
                    break 'b1;
                }
                {
                    let mut storage = core::mem::MaybeUninit::<T50_generated_5515cc7a453fbe40>::uninit();
                    _77 = (&raw mut storage).cast::<u8>();
                    _79 = f109_split_at(_5, _4);
                    _77.cast::<T50_generated_5515cc7a453fbe40>().write(_79);
                    _82 = _77.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
                    _80 = _77.cast::<*mut u8>().read();
                    _76 = T1_RefSlice { f0: _80, f1: _82 };
                    _78 = f253_report(_76);
                }
                rt::unreachable();
            }
        }
        _2 = f254_abort();
    }
    return _2;
}

/// `core::char::ascii::DIGIT_VALUES`
pub unsafe fn f230_DIGIT_VALUES() -> *mut u8 {
    let mut _0: *mut u8 = rt::zeroed();
    let mut _1: *mut u8 = rt::zeroed();
    _1 = S9_promoted_0.get();
    _0 = _1;
    return _0;
}

/// `global::extern-allocate`
pub unsafe fn f231_extern_allocate(a: usize, b: usize, ) -> T66_Result {
    let block = rt::allocate(a, b, false);
    if block.is_null() { T66_Result::v1(rt::zeroed()) } else { T66_Result::v0(block) }
}

/// `core::ops::impl-Drop-for-T::drop<i32>`
pub unsafe fn f232_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `alloc::vec::impl-Drop-for-Vec-T-A::drop<i32, alloc::alloc::Global, impl core::ops::impl-Drop-for-T<i32>, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<alloc::alloc::Global>>`
pub unsafe fn f233_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: T24_Header = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: () = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: T16_Global = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: () = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: T16_Global = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _19: () = rt::zeroed();
    _1 = _0;
    _3 = _1;
    _4 = f255_truncate(_3, 0usize);
    _2 = _1.cast::<T24_Header>().read();
    {
        let mut storage = core::mem::MaybeUninit::<T16_Global>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _6 = _1.wrapping_add(rt::pick(12, 24));
        _7 = _6.cast::<T16_Global>().read();
        _5.cast::<T16_Global>().write(_7);
        _8 = _5;
        _9 = _2.f0;
        _11 = _2.f1;
        _10 = f256_deallocate_in(_8, _9, _11);
        _12 = _1.wrapping_add(rt::pick(12, 24));
        _14 = _5.cast::<T16_Global>().read();
        _12.cast::<T16_Global>().write(_14);
        _13 = ();
    }
    _15 = _0.wrapping_add(rt::pick(12, 24));
    _19 = f106_drop(_15);
    return ();
}

/// `core::num::signed::arithmetic::impl-i32::wrapping_add`
pub unsafe fn f234_wrapping_add(mut _0: i32, mut _1: i32) -> i32 {
    let mut _2: i32 = rt::zeroed();
    _2 = _0.wrapping_add(_1);
    return _2;
}

/// `global::extern-deallocate`
pub unsafe fn f235_extern_deallocate(a: *mut u8, b: usize, c: usize) {
    rt::deallocate(a, b, c)
}

/// `core::slice::words::read_lanes<32>`
pub unsafe fn f236_read_lanes(mut _0: T1_RefSlice, mut _1: usize) -> V77 {
    let mut _2: V77 = rt::zeroed();
    let mut _3: [u8; 32] = rt::zeroed();
    let mut _4: T1_RefSlice = rt::zeroed();
    let mut _5: T1_RefSlice = rt::zeroed();
    let mut _6: T1_RefSlice = rt::zeroed();
    let mut _7: T82_Range = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    _12 = _0.f1;
    _10 = _0.f0;
    _6 = T1_RefSlice { f0: _10, f1: _12 };
    _9 = 32usize;
    _8 = rt::Int::sub(_1, _9);
    _7 = T82_Range { f0: _8, f1: _1 };
    _5 = f257_index(_7, _6);
    _12 = _5.f1;
    _10 = _5.f0;
    _4 = T1_RefSlice { f0: _10, f1: _12 };
    _3 = f258_read_array(_4);
    _2 = V77(_3);
    return _2;
}

/// `core::slice::views::are_bytes`
pub unsafe fn f237_are_bytes(mut _0: T1_RefSlice) -> () {
    return ();
}

/// `core::slice::loading::load_u64`
pub unsafe fn f238_load_u64(mut _0: T1_RefSlice, mut _1: usize) -> T79_generated_5515cc7a453fbe40 {
    let mut _2: T79_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: u64 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    let mut _11: u16 = rt::zeroed();
    let mut _12: [u8; 2] = rt::zeroed();
    _3 = _0.f0;
    _4 = _3;
    _9 = _4.addr();
    _10 = rt::Int::sub(_1, 8usize);
    _8 = rt::Int::add(_9, _10);
    _7 = _4.with_addr(_8);
    _6 = _7;
    _5 = _6.cast::<u64>().read_unaligned();
    _12 = [1u8, 0u8];
    _11 = rt::transmute::<[u8; 2], u16>(_12);
    _2 = T79_generated_5515cc7a453fbe40 { f0: _5, f1: _11 };
    return _2;
}

/// `core::hash::fold::gather_u64`
pub unsafe fn f239_gather_u64(mut _0: T1_RefSlice, mut _1: usize) -> u64 {
    let mut _2: u64 = rt::zeroed();
    let mut _3: u64 = rt::zeroed();
    let mut _4: u64 = rt::zeroed();
    let mut _5: u64 = rt::zeroed();
    let mut _6: u64 = rt::zeroed();
    let mut _7: u64 = rt::zeroed();
    let mut _8: u64 = rt::zeroed();
    let mut _9: u64 = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    let mut _11: u64 = rt::zeroed();
    let mut _12: u64 = rt::zeroed();
    let mut _13: usize = rt::zeroed();
    let mut _14: u64 = rt::zeroed();
    let mut _15: u64 = rt::zeroed();
    let mut _16: usize = rt::zeroed();
    let mut _17: u64 = rt::zeroed();
    let mut _18: u64 = rt::zeroed();
    let mut _19: usize = rt::zeroed();
    let mut _20: u64 = rt::zeroed();
    let mut _21: u64 = rt::zeroed();
    let mut _22: usize = rt::zeroed();
    let mut _23: u64 = rt::zeroed();
    let mut _24: u64 = rt::zeroed();
    let mut _25: usize = rt::zeroed();
    let mut _26: u64 = rt::zeroed();
    let mut _27: u64 = rt::zeroed();
    let mut _28: usize = rt::zeroed();
    let mut _29: u64 = rt::zeroed();
    let mut _30: u64 = rt::zeroed();
    let mut _31: usize = rt::zeroed();
    let mut _32: u8 = rt::zeroed();
    let mut _33: u8 = rt::zeroed();
    let mut _34: u8 = rt::zeroed();
    let mut _35: u8 = rt::zeroed();
    let mut _36: u8 = rt::zeroed();
    let mut _37: u8 = rt::zeroed();
    let mut _38: u8 = rt::zeroed();
    let mut _39: u8 = rt::zeroed();
    let mut _40: *mut u8 = rt::zeroed();
    let mut _42: usize = rt::zeroed();
    let mut _46: *mut u8 = rt::zeroed();
    _10 = rt::Int::sub(_1, 8usize);
    _42 = _0.f1;
    _40 = _0.f0;
    _42 = rt::Int::sub(_42, _10);
    _42 = rt::Int::sub(_42, 1usize);
    _46 = _40.wrapping_add(_10);
    _32 = _46.read();
    _9 = _32 as u64;
    _13 = rt::Int::sub(_1, 7usize);
    _42 = _0.f1;
    _40 = _0.f0;
    _42 = rt::Int::sub(_42, _13);
    _42 = rt::Int::sub(_42, 1usize);
    _46 = _40.wrapping_add(_13);
    _33 = _46.read();
    _12 = _33 as u64;
    _11 = rt::Int::shl(_12, 8i32 as u64);
    _8 = _9 | _11;
    _16 = rt::Int::sub(_1, 6usize);
    _42 = _0.f1;
    _40 = _0.f0;
    _42 = rt::Int::sub(_42, _16);
    _42 = rt::Int::sub(_42, 1usize);
    _46 = _40.wrapping_add(_16);
    _34 = _46.read();
    _15 = _34 as u64;
    _14 = rt::Int::shl(_15, 16i32 as u64);
    _7 = _8 | _14;
    _19 = rt::Int::sub(_1, 5usize);
    _42 = _0.f1;
    _40 = _0.f0;
    _42 = rt::Int::sub(_42, _19);
    _42 = rt::Int::sub(_42, 1usize);
    _46 = _40.wrapping_add(_19);
    _35 = _46.read();
    _18 = _35 as u64;
    _17 = rt::Int::shl(_18, 24i32 as u64);
    _6 = _7 | _17;
    _22 = rt::Int::sub(_1, 4usize);
    _42 = _0.f1;
    _40 = _0.f0;
    _42 = rt::Int::sub(_42, _22);
    _42 = rt::Int::sub(_42, 1usize);
    _46 = _40.wrapping_add(_22);
    _36 = _46.read();
    _21 = _36 as u64;
    _20 = rt::Int::shl(_21, 32i32 as u64);
    _5 = _6 | _20;
    _25 = rt::Int::sub(_1, 3usize);
    _42 = _0.f1;
    _40 = _0.f0;
    _42 = rt::Int::sub(_42, _25);
    _42 = rt::Int::sub(_42, 1usize);
    _46 = _40.wrapping_add(_25);
    _37 = _46.read();
    _24 = _37 as u64;
    _23 = rt::Int::shl(_24, 40i32 as u64);
    _4 = _5 | _23;
    _28 = rt::Int::sub(_1, 2usize);
    _42 = _0.f1;
    _40 = _0.f0;
    _42 = rt::Int::sub(_42, _28);
    _42 = rt::Int::sub(_42, 1usize);
    _46 = _40.wrapping_add(_28);
    _38 = _46.read();
    _27 = _38 as u64;
    _26 = rt::Int::shl(_27, 48i32 as u64);
    _3 = _4 | _26;
    _31 = rt::Int::sub(_1, 1usize);
    _42 = _0.f1;
    _40 = _0.f0;
    _42 = rt::Int::sub(_42, _31);
    _42 = rt::Int::sub(_42, 1usize);
    _46 = _40.wrapping_add(_31);
    _39 = _46.read();
    _30 = _39 as u64;
    _29 = rt::Int::shl(_30, 56i32 as u64);
    _2 = _3 | _29;
    return _2;
}

/// `core::slice::iter::impl-Iter-a-T::pass_front<u8>`
pub unsafe fn f240_pass_front(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: T34_Iter = rt::zeroed();
    let mut _3: T50_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _4: T1_RefSlice = rt::zeroed();
    let mut _5: T1_RefSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: T1_RefSlice = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    _6 = _0;
    _5 = f259_as_slice(_6);
    _10 = _5.f1;
    _8 = _5.f0;
    _4 = T1_RefSlice { f0: _8, f1: _10 };
    _3 = f260_split_at_most(_4, _1);
    _7 = _3.f1;
    _2 = f58_iter(_7);
    _0.cast::<T34_Iter>().write(_2);
    return ();
}

/// `core::slice::impl-RefSlice-a-T-3::len<core::slot::Slot<u8>>`
pub unsafe fn f241_len(mut _0: T80_RefSlice) -> usize {
    let mut _1: usize = rt::zeroed();
    _1 = _0.f1;
    return _1;
}

/// `core::slice::slots::copy_from<u8>`
pub unsafe fn f242_copy_from(mut _0: T65_MutSlice, mut _1: T1_RefSlice) -> () {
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
pub unsafe fn f243_with_clones(mut _0: T39_Vec, mut _1: T1_RefSlice) -> T39_Vec {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: T39_Vec = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: T39_Vec = rt::zeroed();
    let mut _9: T83_Vec = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: bool = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _16: T65_MutSlice = rt::zeroed();
    let mut _17: *mut u8 = rt::zeroed();
    let mut _18: T65_MutSlice = rt::zeroed();
    let mut _20: T65_MutSlice = rt::zeroed();
    let mut _21: T1_RefSlice = rt::zeroed();
    let mut _22: T85_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _23: T39_Vec = rt::zeroed();
    let mut _24: T83_Vec = rt::zeroed();
    let mut _25: T83_Vec = rt::zeroed();
    let mut _26: T39_Vec = rt::zeroed();
    let mut _28: *mut u8 = rt::zeroed();
    let mut _29: T1_RefSlice = rt::zeroed();
    let mut _30: () = rt::zeroed();
    let mut _31: *mut u8 = rt::zeroed();
    let mut _33: usize = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T39_Vec>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<T39_Vec>().write(_0);
        {
            let mut storage = core::mem::MaybeUninit::<T83_Vec>::uninit();
            _5 = (&raw mut storage).cast::<u8>();
            {
                let mut storage = core::mem::MaybeUninit::<T39_Vec>::uninit();
                _6 = (&raw mut storage).cast::<u8>();
                _7 = _2;
                _4 = f261_len(_7);
                _8 = _2.cast::<T39_Vec>().read();
                _9 = f262_into_slots(_8);
                _5.cast::<T83_Vec>().write(_9);
                _12 = f17_len(_1);
                _11 = _5;
                _13 = f263_add_slots(_11, _12);
                {
                    let mut storage = core::mem::MaybeUninit::<T85_generated_5515cc7a453fbe40>::uninit();
                    _15 = (&raw mut storage).cast::<u8>();
                    _17 = _5;
                    _16 = f264_deref_mut(_17);
                    _33 = _16.f1;
                    _31 = _16.f0;
                    _18 = T65_MutSlice { f0: _31, f1: _33 };
                    _22 = f265_split_at_mut(_18, _4);
                    _15.cast::<T85_generated_5515cc7a453fbe40>().write(_22);
                    _33 = _1.f1;
                    _31 = _1.f0;
                    _21 = T1_RefSlice { f0: _31, f1: _33 };
                    _33 = _15.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
                    _31 = _15.wrapping_add(rt::pick(8, 16)).cast::<*mut u8>().read();
                    _20 = T65_MutSlice { f0: _31, f1: _33 };
                    _14 = f266_clone_in_bulk(_20, _21);
                }
                if _14 {
                    _24 = _5.cast::<T83_Vec>().read();
                    _23 = f267_into_values(_24);
                    return _23;
                }
                _25 = _5.cast::<T83_Vec>().read();
                _26 = f268_first_values(_25, _4);
                _6.cast::<T39_Vec>().write(_26);
                _33 = _1.f1;
                _31 = _1.f0;
                _29 = T1_RefSlice { f0: _31, f1: _33 };
                _28 = _6;
                _30 = f123_append_clones(_28, _29);
                _3 = _6.cast::<T39_Vec>().read();
            }
        }
        return _3;
    }
    rt::unreachable()
}

/// `alloc::vec::buffer::larger_capacity`
pub unsafe fn f244_larger_capacity(mut _0: usize, mut _1: usize, mut _2: usize, mut _3: usize) -> usize {
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: T38_Option = rt::zeroed();
    let mut _7: T68_generated_7f443bcd057b90f4 = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    let mut _14: u32 = rt::zeroed();
    'b0: {
        'b1: {
            _6 = f269_checked_add(_0, _2);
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
        _7 = f183_out_of_memory();
        rt::unreachable();
    }
    _9 = f270_saturating_add(_1, _1);
    _8 = f133_max(_5, _9);
    _10 = f132_least_capacity(_3);
    _4 = f133_max(_8, _10);
    return _4;
}

/// `alloc::vec::buffer::grow_to<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f245_grow_to(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> *mut u8 {
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: T16_Global = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: T16_Global = rt::zeroed();
    _5 = size_of::<u8>();
    _6 = align_of::<u8>();
    {
        let mut storage = core::mem::MaybeUninit::<T16_Global>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        _9 = _0;
        _10 = _9.cast::<T16_Global>().read();
        _7.cast::<T16_Global>().write(_10);
        _11 = _7;
        _12 = _1;
        _8 = f134_resize_or_abort(_11, _12, _2, _3, _5, _6);
        _14 = _7.cast::<T16_Global>().read();
        _0.cast::<T16_Global>().write(_14);
        _13 = ();
        _4 = _8;
    }
    return _4;
}

/// `core::clone::impl-Clone-for-T::clone<u8>`
pub unsafe fn f246_clone(mut _0: *mut u8) -> u8 {
    let mut _1: u8 = rt::zeroed();
    _1 = _0.read();
    return _1;
}

/// `alloc::alloc::resize`
pub unsafe fn f247_resize(mut _0: *mut u8, mut _1: usize, mut _2: usize, mut _3: usize) -> T66_Result {
    let mut _4: T66_Result = rt::zeroed();
    let mut _5: bool = rt::zeroed();
    let mut _6: T66_Result = rt::zeroed();
    _5 = _1 == 0usize;
    if _5 {
        _6 = f190_take(_2, _3);
        return _6;
    }
    _4 = f271_extern_reallocate(_0, _1, _2, _3);
    return _4;
}

/// `core::str::ends::byte`
pub unsafe fn f248_byte(mut _0: T1_RefSlice, mut _1: usize) -> u32 {
    let mut _2: u32 = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: u8 = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    _3 = _1;
    _7 = _0.f1;
    _5 = _0.f0;
    _7 = rt::Int::sub(_7, _3);
    _7 = rt::Int::sub(_7, 1usize);
    _11 = _5.wrapping_add(_3);
    _4 = _11.read();
    _2 = _4 as u32;
    return _2;
}

/// `core::panicking::bytes_of`
pub unsafe fn f249_bytes_of(mut _0: *mut u8) -> [u8; 256] {
    let mut _1: [u8; 256] = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T86_generated_2ddfb47c19085556 = rt::zeroed();
    let mut _6: [u8; 256] = rt::zeroed();
    let mut _7: [u8; 256] = rt::zeroed();
    let mut _8: bool = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: T5_MutSlice = rt::zeroed();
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
        _5 = T86_generated_2ddfb47c19085556 { f0: _6, f1: 0usize, f2: 0usize };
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
                        _10 = T5_MutSlice { f0: _11, f1: _23 };
                        _13 = _3;
                        _18 = _4;
                        _27 = _0.cast::<u64>().wrapping_add(_18).cast::<u8>();
                        _19 = _27.cast::<u64>().read();
                        _20 = f272_to_le_bytes(_19);
                        _17.cast::<[u8; 8]>().write(_20);
                        _16 = _17;
                        _15 = _16;
                        _23 = 8usize;
                        _14 = T1_RefSlice { f0: _15, f1: _23 };
                        _9 = f250_append(_10, _13, _14);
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
pub unsafe fn f250_append(mut _0: T5_MutSlice, mut _1: usize, mut _2: T1_RefSlice) -> usize {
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
                    _8 = f17_len(_2);
                    _5 = _7 < _8;
                    if _5 {
                    } else {
                        break 'b3;
                    }
                    _9 = _1;
                    _17 = _0.f1;
                    _15 = _0.f0;
                    _11 = T1_RefSlice { f0: _15, f1: _17 };
                    _10 = f17_len(_11);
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
pub unsafe fn f251_append_number(mut _0: T5_MutSlice, mut _1: usize, mut _2: u64) -> usize {
    let mut _3: usize = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: T1_RefSlice = rt::zeroed();
    let mut _7: T87_generated_5515cc7a453fbe40 = rt::zeroed();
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
    let mut _20: T5_MutSlice = rt::zeroed();
    let mut _21: T1_RefSlice = rt::zeroed();
    let mut _22: *mut u8 = rt::zeroed();
    let mut _23: T1_RefSlice = rt::zeroed();
    let mut _24: usize = rt::zeroed();
    let mut _25: T50_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _26: *mut u8 = rt::zeroed();
    let mut _28: usize = rt::zeroed();
    let mut _32: *mut u8 = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<[u8; 11]>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _8 = [58u8; 11];
        _7 = T87_generated_5515cc7a453fbe40 { f0: _8, f1: 11usize };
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
            let mut storage = core::mem::MaybeUninit::<T50_generated_5515cc7a453fbe40>::uninit();
            _22 = (&raw mut storage).cast::<u8>();
            _23 = _6;
            _24 = rt::Int::sub(_5, 1usize);
            _25 = f109_split_at(_23, _24);
            _22.cast::<T50_generated_5515cc7a453fbe40>().write(_25);
            _28 = _22.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
            _26 = _22.wrapping_add(rt::pick(8, 16)).cast::<*mut u8>().read();
            _21 = T1_RefSlice { f0: _26, f1: _28 };
            _28 = _0.f1;
            _26 = _0.f0;
            _20 = T5_MutSlice { f0: _26, f1: _28 };
            _3 = f250_append(_20, _1, _21);
        }
    }
    return _3;
}

/// `core::panicking::abort_at::string-0`
pub static S4_string_0: rt::Static<[u8; 8]> = rt::Static::new(unsafe { *b"panicked" });

/// `core::str::impl-RefStr-a::as_bytes`
pub unsafe fn f252_as_bytes(mut _0: T3_RefStr) -> T1_RefSlice {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: T1_RefSlice = rt::zeroed();
    let mut _3: T1_RefSlice = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T3_RefStr>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<T3_RefStr>().write(_0);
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
pub unsafe fn f253_report(mut _0: T1_RefSlice) -> T68_generated_7f443bcd057b90f4 {
    let mut _1: T68_generated_7f443bcd057b90f4 = rt::zeroed();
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
pub unsafe fn f254_abort() -> T68_generated_7f443bcd057b90f4 {
    let mut _0: T68_generated_7f443bcd057b90f4 = rt::zeroed();
    rt::abort();
    return _0;
}

/// `core::char::ascii::DIGIT_VALUES::promoted-0`
pub static S9_promoted_0: rt::Static<[u8; 256]> = rt::Static::new(unsafe { [36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 0u8, 1u8, 2u8, 3u8, 4u8, 5u8, 6u8, 7u8, 8u8, 9u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 10u8, 11u8, 12u8, 13u8, 14u8, 15u8, 16u8, 17u8, 18u8, 19u8, 20u8, 21u8, 22u8, 23u8, 24u8, 25u8, 26u8, 27u8, 28u8, 29u8, 30u8, 31u8, 32u8, 33u8, 34u8, 35u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 10u8, 11u8, 12u8, 13u8, 14u8, 15u8, 16u8, 17u8, 18u8, 19u8, 20u8, 21u8, 22u8, 23u8, 24u8, 25u8, 26u8, 27u8, 28u8, 29u8, 30u8, 31u8, 32u8, 33u8, 34u8, 35u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8, 36u8] });

/// `alloc::vec::impl-Vec-T-A-2::truncate<i32, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<i32>>`
pub unsafe fn f255_truncate(mut _0: *mut u8, mut _1: usize) -> () {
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
    _3 = f273_drops_nothing();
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
                _12 = f193_slot(_5, _6);
                _14 = _12;
                _13 = f232_drop(_14);
                _6 = rt::Int::add(_6, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `alloc::vec::buffer::deallocate_in<i32, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f256_deallocate_in(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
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
    _5 = size_of::<i32>();
    _3 = rt::Int::mul(_2, _5);
    _6 = _1;
    _7 = align_of::<i32>();
    _8 = f155_deallocate(_0, _6, _3, _7);
    return ();
}

/// `core::slice::index::impl-SliceIndex-a-T-for-Range-usize::index<u8>`
pub unsafe fn f257_index(mut _0: T82_Range, mut _1: T1_RefSlice) -> T1_RefSlice {
    let mut _2: T1_RefSlice = rt::zeroed();
    let mut _3: T1_RefSlice = rt::zeroed();
    let mut _4: T1_RefSlice = rt::zeroed();
    let mut _5: T1_RefSlice = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    _10 = _1.f1;
    _8 = _1.f0;
    _5 = T1_RefSlice { f0: _8, f1: _10 };
    _6 = _0.f0;
    _7 = _0.f1;
    _4 = f274_between(_5, _6, _7);
    _10 = _4.f1;
    _8 = _4.f0;
    _3 = T1_RefSlice { f0: _8, f1: _10 };
    _10 = _3.f1;
    _8 = _3.f0;
    _2 = T1_RefSlice { f0: _8, f1: _10 };
    return _2;
}

/// `core::slice::copying::read_array<u8, 32>`
pub unsafe fn f258_read_array(mut _0: T1_RefSlice) -> [u8; 32] {
    let mut _1: [u8; 32] = rt::zeroed();
    let mut _2: bool = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T5_MutSlice = rt::zeroed();
    let mut _6: T5_MutSlice = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: T1_RefSlice = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    _3 = 32usize;
    _2 = _3 == 0usize;
    if _2 {
        _5 = f215_empty_mut();
        _11 = _5.f1;
        _9 = _5.f0;
        _6 = T5_MutSlice { f0: _9, f1: _11 };
        _4 = f275_to_mut_array(_6);
        _1 = _4.cast::<[u8; 32]>().read();
    } else {
        _11 = _0.f1;
        _9 = _0.f0;
        _8 = T1_RefSlice { f0: _9, f1: _11 };
        _7 = f276_to_array(_8);
        _1 = _7.cast::<[u8; 32]>().read();
    }
    return _1;
}

/// `core::slice::iter::impl-Iter-a-T::as_slice<u8>`
pub unsafe fn f259_as_slice(mut _0: *mut u8) -> T1_RefSlice {
    let mut _1: T1_RefSlice = rt::zeroed();
    let mut _2: T1_RefSlice = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: T1_RefSlice = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: T50_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T50_generated_5515cc7a453fbe40>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        _9 = _0.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
        _7 = _0.cast::<*mut u8>().read();
        _4 = T1_RefSlice { f0: _7, f1: _9 };
        _5 = _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
        _6 = f260_split_at_most(_4, _5);
        _3.cast::<T50_generated_5515cc7a453fbe40>().write(_6);
        _9 = _3.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
        _7 = _3.wrapping_add(rt::pick(8, 16)).cast::<*mut u8>().read();
        _2 = T1_RefSlice { f0: _7, f1: _9 };
    }
    _9 = _2.f1;
    _7 = _2.f0;
    _1 = T1_RefSlice { f0: _7, f1: _9 };
    return _1;
}

/// `core::slice::iter::split_at_most<u8>`
pub unsafe fn f260_split_at_most(mut _0: T1_RefSlice, mut _1: usize) -> T50_generated_5515cc7a453fbe40 {
    let mut _2: T50_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: T50_generated_5515cc7a453fbe40 = rt::zeroed();
    _3 = f17_len(_0);
    _4 = _3 < _1;
    if _4 {
        _5 = f109_split_at(_0, _3);
        return _5;
    }
    _2 = f109_split_at(_0, _1);
    return _2;
}

/// `alloc::vec::impl-Vec-T-A-2::len<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f261_len(mut _0: *mut u8) -> usize {
    let mut _1: usize = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    _3 = _0;
    _2 = _3;
    _1 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    return _1;
}

/// `alloc::vec::slots::impl-Vec-T-A::into_slots<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f262_into_slots(mut _0: T39_Vec) -> T83_Vec {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: T83_Vec = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: T16_Global = rt::zeroed();
    let mut _7: T40_Header = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: () = rt::zeroed();
    let mut _11: T39_Vec = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    let mut _13: T84_Header = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T39_Vec>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<T39_Vec>().write(_0);
        _8 = _1;
        _7 = _8.cast::<T40_Header>().read();
        _3 = _7.f0;
        _4 = _7.f1;
        _5 = _7.f2;
        _9 = _1.wrapping_add(rt::pick(12, 24));
        _6 = _9.cast::<T16_Global>().read();
        _11 = _1.cast::<T39_Vec>().read();
        _10 = ();
        _12 = size_of::<T73_Slot>();
        _14 = _3;
        _13 = T84_Header { f0: _14, f1: _4, f2: _5 };
        _2 = T83_Vec { f0: _13, f1: _6 };
        return _2;
    }
    rt::unreachable()
}

/// `alloc::vec::slots::impl-Vec-Slot-T-A::add_slots<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f263_add_slots(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    _3 = _0;
    _2 = _3;
    _4 = _0.wrapping_add(rt::pick(12, 24));
    _5 = f277_make_room(_2, _4, _1);
    _6 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _7 = rt::Int::add(_6, _1);
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_7);
    return ();
}

/// `alloc::vec::impl-DerefSliceMut-for-Vec-T-A::deref_mut<core::slot::Slot<u8>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f264_deref_mut(mut _0: *mut u8) -> T65_MutSlice {
    let mut _1: T65_MutSlice = rt::zeroed();
    let mut _2: T65_MutSlice = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T65_MutSlice = rt::zeroed();
    let mut _6: T65_MutSlice = rt::zeroed();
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
    _6 = f278_from_raw_parts_mut(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T65_MutSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T65_MutSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T65_MutSlice { f0: _10, f1: _12 };
    return _1;
}

/// `core::slice::impl-MutSlice-a-T::split_at_mut<core::slot::Slot<u8>>`
pub unsafe fn f265_split_at_mut(mut _0: T65_MutSlice, mut _1: usize) -> T85_generated_5515cc7a453fbe40 {
    let mut _2: T85_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: T65_MutSlice = rt::zeroed();
    let mut _7: T65_MutSlice = rt::zeroed();
    let mut _8: T65_MutSlice = rt::zeroed();
    let mut _9: T65_MutSlice = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _14: usize = rt::zeroed();
    _3 = _0.f0;
    _4 = _0.f1;
    _5 = f279_element(_3, _1);
    _7 = T65_MutSlice { f0: _3, f1: _1 };
    _14 = _7.f1;
    _12 = _7.f0;
    _6 = T65_MutSlice { f0: _12, f1: _14 };
    _10 = _5;
    _11 = rt::Int::sub(_4, _1);
    _9 = T65_MutSlice { f0: _10, f1: _11 };
    _14 = _9.f1;
    _12 = _9.f0;
    _8 = T65_MutSlice { f0: _12, f1: _14 };
    _2 = T85_generated_5515cc7a453fbe40 { f0: _6, f1: _8 };
    return _2;
}

/// `core::slice::slots::clone_in_bulk<u8, impl core::clone::impl-Clone-for-T<u8>>`
pub unsafe fn f266_clone_in_bulk(mut _0: T65_MutSlice, mut _1: T1_RefSlice) -> bool {
    let mut _2: bool = rt::zeroed();
    let mut _4: T65_MutSlice = rt::zeroed();
    let mut _5: T1_RefSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    _8 = _1.f1;
    _6 = _1.f0;
    _5 = T1_RefSlice { f0: _6, f1: _8 };
    _8 = _0.f1;
    _6 = _0.f0;
    _4 = T65_MutSlice { f0: _6, f1: _8 };
    _2 = f170_clone_in_bulk(_4, _5);
    return _2;
}

/// `alloc::vec::slots::impl-Vec-Slot-T-A::into_values<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f267_into_values(mut _0: T83_Vec) -> T39_Vec {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: T39_Vec = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: T16_Global = rt::zeroed();
    let mut _7: T84_Header = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: () = rt::zeroed();
    let mut _11: T83_Vec = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    let mut _13: T40_Header = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T83_Vec>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<T83_Vec>().write(_0);
        _8 = _1;
        _7 = _8.cast::<T84_Header>().read();
        _3 = _7.f0;
        _4 = _7.f1;
        _5 = _7.f2;
        _9 = _1.wrapping_add(rt::pick(12, 24));
        _6 = _9.cast::<T16_Global>().read();
        _11 = _1.cast::<T83_Vec>().read();
        _10 = ();
        _12 = size_of::<T73_Slot>();
        _14 = _3;
        _13 = T40_Header { f0: _14, f1: _4, f2: _5 };
        _2 = T39_Vec { f0: _13, f1: _6 };
        return _2;
    }
    rt::unreachable()
}

/// `alloc::vec::gap::first_values<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f268_first_values(mut _0: T83_Vec, mut _1: usize) -> T39_Vec {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: T39_Vec = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    let mut _6: T83_Vec = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T83_Vec>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<T83_Vec>().write(_0);
        _4 = _2;
        _5 = f280_set_slot_count(_4, _1);
        _6 = _2.cast::<T83_Vec>().read();
        _3 = f267_into_values(_6);
        return _3;
    }
    rt::unreachable()
}

/// `core::num::unsigned::arithmetic::impl-usize::checked_add`
pub unsafe fn f269_checked_add(mut _0: usize, mut _1: usize) -> T38_Option {
    let mut _2: T38_Option = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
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

/// `core::num::unsigned::arithmetic::impl-usize::saturating_add`
pub unsafe fn f270_saturating_add(mut _0: usize, mut _1: usize) -> usize {
    let mut _2: usize = rt::zeroed();
    _2 = _0.saturating_add(_1);
    return _2;
}

/// `global::extern-reallocate`
pub unsafe fn f271_extern_reallocate(a: *mut u8, b: usize, c: usize, d: usize, ) -> T66_Result {
    let block = rt::reallocate(a, b, c, d);
    if block.is_null() { T66_Result::v1(rt::zeroed()) } else { T66_Result::v0(block) }
}

/// `core::num::bits::impl-u64-3::to_le_bytes`
pub unsafe fn f272_to_le_bytes(mut _0: u64) -> [u8; 8] {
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
        _5 = f281_store_u64(_6, _0);
        _4 = _5 == 1u16;
        if _4 {
            _1 = _2.cast::<[u8; 8]>().read();
        } else {
            _1 = f282_scatter(_0);
        }
    }
    return _1;
}

/// `core::ops::impl-Drop-for-T::drops_nothing<i32>`
pub unsafe fn f273_drops_nothing() -> bool {
    let mut _0: bool = rt::zeroed();
    _0 = true;
    return _0;
}

/// `core::slice::index::between<u8>`
pub unsafe fn f274_between(mut _0: T1_RefSlice, mut _1: usize, mut _2: usize) -> T1_RefSlice {
    let mut _3: T1_RefSlice = rt::zeroed();
    let mut _4: T1_RefSlice = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: T1_RefSlice = rt::zeroed();
    let mut _7: T50_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _8: T50_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T50_generated_5515cc7a453fbe40>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _7 = f109_split_at(_0, _2);
        _6 = _7.f0;
        _8 = f109_split_at(_6, _1);
        _5.cast::<T50_generated_5515cc7a453fbe40>().write(_8);
        _11 = _5.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
        _9 = _5.wrapping_add(rt::pick(8, 16)).cast::<*mut u8>().read();
        _4 = T1_RefSlice { f0: _9, f1: _11 };
    }
    _11 = _4.f1;
    _9 = _4.f0;
    _3 = T1_RefSlice { f0: _9, f1: _11 };
    return _3;
}

/// `core::slice::views::to_mut_array<u8, 32>`
pub unsafe fn f275_to_mut_array(mut _0: T5_MutSlice) -> *mut u8 {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    _2 = _0.f0;
    _1 = _2;
    return _1;
}

/// `core::slice::copying::to_array<u8, 32>`
pub unsafe fn f276_to_array(mut _0: T1_RefSlice) -> *mut u8 {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    _3 = size_of::<[u8; 32]>();
    _2 = _0.f0;
    _1 = _2;
    return _1;
}

/// `alloc::vec::buffer::make_room<core::slot::Slot<u8>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f277_make_room(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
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
        _8 = size_of::<T73_Slot>();
        _7 = f244_larger_capacity(_3, _4, _2, _8);
        _10 = _0.cast::<*mut u8>().read();
        _9 = f283_grow_to(_1, _10, _4, _7);
        _0.cast::<*mut u8>().write(_9);
        _0.wrapping_add(rt::pick(4, 8)).cast::<usize>().write(_7);
    }
    return ();
}

/// `core::slice::from_raw_parts_mut<core::slot::Slot<u8>>`
pub unsafe fn f278_from_raw_parts_mut(mut _0: *mut u8, mut _1: usize) -> T65_MutSlice {
    let mut _2: T65_MutSlice = rt::zeroed();
    let mut _3: T65_MutSlice = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T65_MutSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    _4 = size_of::<[T73_Slot; 0]>();
    _6 = _0;
    _5 = T65_MutSlice { f0: _6, f1: _1 };
    _9 = _5.f1;
    _7 = _5.f0;
    _3 = T65_MutSlice { f0: _7, f1: _9 };
    _9 = _3.f1;
    _7 = _3.f0;
    _2 = T65_MutSlice { f0: _7, f1: _9 };
    return _2;
}

/// `core::slice::element<core::slot::Slot<u8>>`
pub unsafe fn f279_element(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T73_Slot>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _8 = _3.with_addr(_4);
    _2 = _8;
    return _2;
}

/// `alloc::vec::slots::impl-Vec-Slot-T-A-2::set_slot_count<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f280_set_slot_count(mut _0: *mut u8, mut _1: usize) -> () {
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

/// `core::slice::loading::store_u64`
pub unsafe fn f281_store_u64(mut _0: *mut u8, mut _1: u64) -> u16 {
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
pub unsafe fn f282_scatter(mut _0: u64) -> [u8; 8] {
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

/// `alloc::vec::buffer::grow_to<core::slot::Slot<u8>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f283_grow_to(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> *mut u8 {
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: T16_Global = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: T16_Global = rt::zeroed();
    _5 = size_of::<T73_Slot>();
    _6 = align_of::<T73_Slot>();
    {
        let mut storage = core::mem::MaybeUninit::<T16_Global>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        _9 = _0;
        _10 = _9.cast::<T16_Global>().read();
        _7.cast::<T16_Global>().write(_10);
        _11 = _7;
        _12 = _1;
        _8 = f134_resize_or_abort(_11, _12, _2, _3, _5, _6);
        _14 = _7.cast::<T16_Global>().read();
        _0.cast::<T16_Global>().write(_14);
        _13 = ();
        _4 = _8;
    }
    return _4;
}

